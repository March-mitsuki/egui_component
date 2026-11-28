use super::{Error, parser};
use std::collections::HashMap;

/// Explicit sources override the platform/build-mode defaults of [`crate::ecml::source!`].
pub enum Source {
    /// Text provided by the application. `imports` are the other files its imports may
    /// name, by path relative to `name` (see [`Source::with_import`]).
    Inline {
        name: String,
        text: String,
        imports: Vec<(String, String)>,
    },
    /// A file read from disk and reloaded after saves, with the files it imports.
    #[cfg(not(target_arch = "wasm32"))]
    File(std::path::PathBuf),
}
impl Source {
    pub fn inline(name: impl Into<String>, text: impl Into<String>) -> Self {
        Self::Inline {
            name: name.into(),
            text: text.into(),
            imports: vec![],
        }
    }
    /// Adds a file an inline source's imports may name. `name` is a path as seen from the
    /// inline file's own `name`: with `Source::inline("ui/todos.ecml", ..)`, the file
    /// `import TodoRow from "./todo_row.ecml"` reads is `"ui/todo_row.ecml"`.
    ///
    /// # Panics
    ///
    /// On a [`Source::File`], which reads its imports from disk.
    pub fn with_import(mut self, name: impl Into<String>, text: impl Into<String>) -> Self {
        match &mut self {
            Self::Inline { imports, .. } => imports.push((normalize(&name.into()), text.into())),
            #[cfg(not(target_arch = "wasm32"))]
            Self::File(_) => panic!(
                "Source::with_import is for inline sources; files read their imports from disk"
            ),
        }
        self
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn file(path: impl Into<std::path::PathBuf>) -> Self {
        Self::File(path.into())
    }
}

/// One parsed file of a template.
pub(super) struct Unit {
    /// The file's path, as shown in errors and used to resolve its imports.
    pub name: String,
    pub text: String,
    pub doc: parser::Document,
    /// The unit each of `doc.imports` names, in order.
    pub imports: Vec<usize>,
}
/// A root file and every file it imports, directly or not; `units[0]` is the root. Each
/// file appears once, so imports may form cycles.
pub(super) struct Bundle {
    pub units: Vec<Unit>,
}
/// Where the files a template imports come from.
pub(super) enum Loader {
    Inline(HashMap<String, String>),
    #[cfg(not(target_arch = "wasm32"))]
    File,
}
const MAX_FILES: usize = 256;
/// Every file read while loading, with what reading it gave, so a watcher can compare.
pub(super) type Files = Vec<(String, Result<String, String>)>;
impl Loader {
    fn read(&self, name: &str) -> Result<String, String> {
        match self {
            Self::Inline(files) => files.get(name).cloned().ok_or_else(|| {
                "no such inline file; add it with Source::with_import, or use ecml::source!, which embeds every imported file".into()
            }),
            #[cfg(not(target_arch = "wasm32"))]
            Self::File => native::read(std::path::Path::new(name)),
        }
    }
    /// Parses `text` as the root file `root`, then every file it imports. `read` lists
    /// every file read, so a watcher can notice changes to any of them.
    pub fn bundle(&self, root: &str, text: String, read: &mut Files) -> Result<Bundle, Error> {
        let mut units: Vec<Unit> = vec![];
        let mut index: HashMap<String, usize> = HashMap::new();
        let mut total = text.len();
        index.insert(root.to_owned(), 0);
        units.push(Unit {
            name: root.to_owned(),
            doc: parser::parse(&text, root)?,
            text,
            imports: vec![],
        });
        let mut next = 0;
        while next < units.len() {
            let mut resolved = vec![];
            for import in units[next].doc.imports.clone() {
                let unit = &units[next];
                let at =
                    |message: String| Error::at(&unit.name, &unit.text, import.offset, message);
                let name = resolve(&unit.name, &import.path);
                if let Some(&i) = index.get(&name) {
                    resolved.push(i);
                    continue;
                }
                if units.len() == MAX_FILES {
                    return Err(at(format!("a template imports at most {MAX_FILES} files")));
                }
                let result = self.read(&name);
                read.push((name.clone(), result.clone()));
                let text = result
                    .map_err(|m| at(format!("cannot read '{}' ({name}): {m}", import.path)))?;
                total += text.len();
                if total > parser::MAX_BYTES {
                    return Err(at(
                        "the template and its imports exceed 256 KiB together".into()
                    ));
                }
                let doc = parser::parse(&text, &name)?;
                index.insert(name.clone(), units.len());
                resolved.push(units.len());
                units.push(Unit {
                    name,
                    text,
                    doc,
                    imports: vec![],
                });
            }
            units[next].imports = resolved;
            next += 1;
        }
        Ok(Bundle { units })
    }
}
/// `spec` (`./a.ecml`, `../b/c.ecml`) as seen from the file `base`, normalized.
pub(super) fn resolve(base: &str, spec: &str) -> String {
    let base = base.replace('\\', "/");
    let dir = base.rsplit_once('/').map_or("", |(dir, _)| dir);
    if dir.is_empty() {
        normalize(spec)
    } else {
        normalize(&format!("{dir}/{spec}"))
    }
}
/// Drops `.` segments and folds `..` into the segment before it, without touching the disk.
pub(super) fn normalize(path: &str) -> String {
    let path = path.replace('\\', "/");
    let absolute = path.starts_with('/');
    let mut parts: Vec<&str> = vec![];
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|p| *p != "..") => {
                parts.pop();
            }
            ".." if absolute => {}
            part => parts.push(part),
        }
    }
    let joined = parts.join("/");
    if absolute {
        format!("/{joined}")
    } else {
        joined
    }
}

/// A replacement found by the watcher or queued by [`crate::ecml::View::replace`].
pub(super) struct Candidate {
    pub parsed: Result<Bundle, Error>,
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::*;
    use std::{
        fs::File,
        io::Read,
        path::{Path, PathBuf},
        sync::{Arc, Mutex, mpsc},
        thread,
        time::Duration,
    };

    pub(super) fn read(path: &Path) -> Result<String, String> {
        let mut text = String::new();
        File::open(path)
            .and_then(|file| {
                file.take((parser::MAX_BYTES + 1) as u64)
                    .read_to_string(&mut text)
            })
            .map_err(|e| e.to_string())?;
        if text.len() > parser::MAX_BYTES {
            return Err("template exceeds 256 KiB".into());
        }
        Ok(text)
    }

    #[derive(Default)]
    struct Shared {
        latest: Option<Candidate>,
        context: Option<(egui::Context, egui::ViewportId)>,
    }
    pub(crate) struct Watcher {
        shared: Arc<Mutex<Shared>>,
        stop: mpsc::Sender<()>,
        worker: Option<thread::JoinHandle<()>>,
    }
    /// Reads the root and everything it imports, recording every file read.
    fn snapshot(root: &Path) -> (Files, Result<Bundle, Error>) {
        let name = root.display().to_string();
        let first = read(root);
        let mut files = vec![(name.clone(), first.clone())];
        let bundle = first
            .map_err(|m| Error::at(&name, "", 0, m))
            .and_then(|text| Loader::File.bundle(&name, text, &mut files));
        (files, bundle)
    }
    impl Watcher {
        /// Watches `root` and the files it imported when loaded (`files`).
        pub fn start(root: PathBuf, files: Files) -> Self {
            let shared = Arc::new(Mutex::new(Shared::default()));
            let work = shared.clone();
            let (stop, rx) = mpsc::channel();
            let worker = thread::spawn(move || {
                let mut previous = files;
                while rx.recv_timeout(Duration::from_millis(150))
                    == Err(mpsc::RecvTimeoutError::Timeout)
                {
                    let unchanged = previous
                        .iter()
                        .all(|(name, text)| read(Path::new(name)) == *text);
                    if unchanged {
                        continue;
                    }
                    // Any file changed: reread the graph, which may now import other files.
                    let (files, parsed) = snapshot(&root);
                    previous = files;
                    let context = {
                        let mut shared = work.lock().unwrap();
                        shared.latest = Some(Candidate { parsed });
                        shared.context.clone()
                    };
                    if let Some((ctx, viewport)) = context {
                        ctx.request_repaint_of(viewport);
                    }
                }
            });
            Self {
                shared,
                stop,
                worker: Some(worker),
            }
        }
        pub fn poll(&self, ctx: &egui::Context) -> Option<Candidate> {
            let mut shared = self.shared.lock().unwrap();
            shared.context = Some((ctx.clone(), ctx.viewport_id()));
            shared.latest.take()
        }
    }
    impl Drop for Watcher {
        fn drop(&mut self) {
            let _ = self.stop.send(());
            if let Some(worker) = self.worker.take() {
                let _ = worker.join();
            }
        }
    }
    pub(crate) fn load(path: &Path) -> Result<String, Error> {
        read(path).map_err(|message| Error::at(&path.display().to_string(), "", 0, message))
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub(super) use native::{Watcher, load};
