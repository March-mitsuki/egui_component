use super::{Error, parser};
use std::{collections::HashMap, path::PathBuf, sync::Arc};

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

/// The `.ecml` and `.md` files of a folder, each as the [`Source`] that
/// [`crate::ecml::source!`] would give it, from [`crate::ecml::sources!`]: for an
/// application that loads many files by path, such as a documentation site's pages.
///
/// ```ignore
/// let pages = ecml::sources!("content");
/// let view = builder.load_markdown(pages.get("en/getting-started.md").unwrap())?;
/// ```
pub struct Sources(SourcesInner);
enum SourcesInner {
    /// The folder on disk, in native debug builds: files are read when asked for and
    /// reloaded after saves.
    #[cfg(not(target_arch = "wasm32"))]
    Dir(PathBuf),
    /// The embedded files, in release and WASM builds.
    Embedded {
        /// The folder, relative to the crate.
        dir: &'static str,
        /// Every file any of `roots` needs, by name relative to the crate.
        files: &'static [(&'static str, &'static str)],
        /// Each `.ecml` and `.md` file, by path relative to `dir`, and the indices into
        /// `files` of itself and what it imports or shows.
        roots: &'static [(&'static str, &'static [usize])],
    },
}
impl Sources {
    #[doc(hidden)]
    #[cfg(not(target_arch = "wasm32"))]
    pub fn dir(path: impl Into<PathBuf>) -> Self {
        Self(SourcesInner::Dir(path.into()))
    }
    #[doc(hidden)]
    pub const fn embedded(
        dir: &'static str,
        files: &'static [(&'static str, &'static str)],
        roots: &'static [(&'static str, &'static [usize])],
    ) -> Self {
        Self(SourcesInner::Embedded { dir, files, roots })
    }
    /// The file at `path`, relative to the folder, such as `"en/getting-started.md"`.
    /// `None` if the folder has no such `.ecml` or `.md` file.
    pub fn get(&self, path: &str) -> Option<Source> {
        let path = normalize(path);
        if !(path.ends_with(".ecml") || path.ends_with(".md")) || path.starts_with("..") {
            return None;
        }
        match &self.0 {
            #[cfg(not(target_arch = "wasm32"))]
            SourcesInner::Dir(dir) => {
                let file = dir.join(&path);
                file.is_file().then(|| Source::file(file))
            }
            SourcesInner::Embedded { dir, files, roots } => {
                let (_, deps) = roots.iter().find(|(root, _)| *root == path)?;
                let (name, text) = files[deps[0]];
                let mut source = Source::inline(name, text);
                for &dep in &deps[1..] {
                    let (name, text) = files[dep];
                    source = source.with_import(name, text);
                }
                debug_assert_eq!(normalize(&format!("{dir}/{path}")), name);
                Some(source)
            }
        }
    }
    /// Every `.ecml` and `.md` file in the folder, by path relative to it, sorted.
    pub fn paths(&self) -> Vec<String> {
        match &self.0 {
            #[cfg(not(target_arch = "wasm32"))]
            SourcesInner::Dir(dir) => {
                let mut found = vec![];
                walk(dir, "", &mut found);
                found.sort();
                found
            }
            SourcesInner::Embedded { roots, .. } => {
                roots.iter().map(|(path, _)| (*path).to_owned()).collect()
            }
        }
    }
}
/// Every `.ecml` and `.md` file under `dir`, after `prefix`; unreadable folders are
/// skipped.
#[cfg(not(target_arch = "wasm32"))]
fn walk(dir: &std::path::Path, prefix: &str, found: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = format!("{prefix}{name}");
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            walk(&entry.path(), &format!("{path}/"), found);
        } else if name.ends_with(".ecml") || name.ends_with(".md") {
            found.push(path);
        }
    }
}

/// One parsed file of a template.
pub(super) struct Unit {
    /// The file's name as shown in errors: its path, or `package/path` in a package.
    pub name: String,
    /// The package the file belongs to (an index into [`Resolver::packages`]), or `None`
    /// for the application's own files.
    pub package: Option<usize>,
    /// The file's path within its loader, from which its relative imports resolve.
    pub path: String,
    pub text: String,
    pub doc: parser::Document,
    /// The unit each of `doc.imports` names, in order.
    pub imports: Vec<usize>,
    /// What each of `doc.type_imports` names, in order.
    pub type_imports: Vec<TypeSource>,
    /// A Markdown root file's document, ECML blocks and previews; `doc` then holds only
    /// its imports.
    #[cfg(feature = "markdown")]
    pub markdown: Option<super::markdown::MarkdownUnit>,
}
/// Where an `import type` line takes its types from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum TypeSource {
    /// A type file, by unit.
    File(usize),
    /// A package's registered enums, by index into [`Resolver::packages`]; egui_component's
    /// own are the package `"egui_component"`.
    Package(usize),
}
/// The package of egui_component's own enums and type files, which every file sees.
pub(super) const BUILT_IN: &str = "egui_component";
/// A root file and every file it imports, directly or not; `units[0]` is the root. Each
/// file appears once, so imports may form cycles.
pub(super) struct Bundle {
    pub units: Vec<Unit>,
    /// The units of the mapped Markdown elements, by kind.
    #[cfg(feature = "markdown")]
    pub elements: Vec<(crate::markdown::ElementKind, usize)>,
}
/// Where one set of files comes from: the application's, or one package's.
#[derive(Clone, PartialEq)]
pub(super) enum Loader {
    /// Files held in memory, by path.
    Inline(HashMap<String, String>),
    /// The application's files on disk; paths are disk paths.
    #[cfg(not(target_arch = "wasm32"))]
    File,
    /// A package's files on disk, by path within this folder.
    #[cfg(not(target_arch = "wasm32"))]
    Dir(PathBuf),
}
const MAX_FILES: usize = 256;
/// Every file read while loading, with what reading it gave, so a watcher can compare.
/// Files read from disk carry their disk path; files held in memory never change.
pub(super) type Files = Vec<(Option<PathBuf>, Result<String, String>)>;
impl Loader {
    /// The file at `path`, and its disk path if it was read from disk.
    pub(super) fn read(&self, path: &str) -> (Option<PathBuf>, Result<String, String>) {
        match self {
            Self::Inline(files) => (
                None,
                files.get(path).cloned().ok_or_else(|| {
                    "no such inline file; add it with Source::with_import or Package::with_file, or use ecml::source! or ecml::package!, which embed every file".into()
                }),
            ),
            #[cfg(not(target_arch = "wasm32"))]
            Self::File => {
                let disk = PathBuf::from(path);
                let result = native::read(&disk);
                (Some(disk), result)
            }
            #[cfg(not(target_arch = "wasm32"))]
            Self::Dir(dir) => {
                let disk = dir.join(path);
                let result = native::read(&disk);
                (Some(disk), result)
            }
        }
    }
}
/// A package's files, as imports reach them.
#[derive(Clone)]
pub(super) struct PackageFiles {
    pub name: String,
    pub loader: Loader,
    /// The packages this one's files may import, as indices into [`Resolver::packages`].
    pub depends: Vec<usize>,
    /// The file of a Markdown element mapping (`Builder::markdown_element`): scoped like
    /// a package, but its file is named by its path alone, and its relative imports may
    /// reach any file its loader reads.
    pub anonymous: bool,
}
/// Finds every file a template imports: the application's through `app`, and each
/// package's through its own loader.
#[derive(Clone)]
pub(super) struct Resolver {
    pub app: Loader,
    /// The packages the application's files may import: those registered on the View.
    pub depends: Vec<usize>,
    pub packages: Arc<[PackageFiles]>,
    /// The root file is Markdown, loaded with `Builder::load_markdown`.
    #[cfg(feature = "markdown")]
    pub markdown: bool,
    /// The Markdown elements mapped to ECML components: the kind, and the
    /// component file's anonymous package and path in it.
    #[cfg(feature = "markdown")]
    pub elements: Vec<(crate::markdown::ElementKind, usize, String)>,
}
impl Resolver {
    /// Parses `text` as the application's root file `root`, then every file it imports.
    /// `read` lists every file read, so a watcher can notice changes to any of them.
    pub fn bundle(&self, root: &str, text: String, read: &mut Files) -> Result<Bundle, Error> {
        let mut units: Vec<Unit> = vec![];
        let mut index: HashMap<(Option<usize>, String), usize> = HashMap::new();
        index.insert((None, root.to_owned()), 0);
        units.push(self.root_unit(root, text, read)?);
        #[cfg(feature = "markdown")]
        let mut elements = vec![];
        // Mapped elements are loaded for every root: `.md` files map their elements,
        // and so does a template's `<markdown>`.
        #[cfg(feature = "markdown")]
        {
            for (element, package, path) in &self.elements {
                let (disk, result) = self.packages[*package].loader.read(path);
                read.push((disk, result.clone()));
                let text = result.map_err(|m| {
                    Error::at(
                        path,
                        "",
                        0,
                        format!("cannot read the {element:?} mapping: {m}"),
                    )
                })?;
                index.insert((Some(*package), path.clone()), units.len());
                elements.push((*element, units.len()));
                units.push(Unit {
                    name: path.clone(),
                    package: Some(*package),
                    path: path.clone(),
                    doc: parser::parse(&text, path)?,
                    text,
                    imports: vec![],
                    type_imports: vec![],
                    markdown: None,
                });
            }
        }
        let mut next = 0;
        while next < units.len() {
            let mut resolved = vec![];
            for import in units[next].doc.imports.clone() {
                resolved.push(self.file(
                    &mut units,
                    &mut index,
                    next,
                    &import.path,
                    import.offset,
                    read,
                )?);
            }
            let mut types = vec![];
            for import in units[next].doc.type_imports.clone() {
                let unit = &units[next];
                let at =
                    |message: String| Error::at(&unit.name, &unit.text, import.offset, message);
                types.push(if import.path.contains('/') {
                    TypeSource::File(self.file(
                        &mut units,
                        &mut index,
                        next,
                        &import.path,
                        import.offset,
                        read,
                    )?)
                } else {
                    TypeSource::Package(self.package(unit, &import.path).map_err(at)?)
                });
            }
            units[next].imports = resolved;
            units[next].type_imports = types;
            next += 1;
        }
        Ok(Bundle {
            units,
            #[cfg(feature = "markdown")]
            elements,
        })
    }
    /// The unit of the file `spec` names, an import written at `offset` in unit `from`,
    /// reading and parsing it the first time.
    fn file(
        &self,
        units: &mut Vec<Unit>,
        index: &mut HashMap<(Option<usize>, String), usize>,
        from: usize,
        spec: &str,
        offset: usize,
        read: &mut Files,
    ) -> Result<usize, Error> {
        let unit = &units[from];
        let at = |message: String| Error::at(&unit.name, &unit.text, offset, message);
        let (package, path) = self.locate(unit, spec).map_err(at)?;
        if let Some(&i) = index.get(&(package, path.clone())) {
            return Ok(i);
        }
        if units.len() == MAX_FILES {
            return Err(at(format!("a template imports at most {MAX_FILES} files")));
        }
        let (loader, name) = match package {
            None => (&self.app, path.clone()),
            Some(p) if self.packages[p].anonymous => (&self.packages[p].loader, path.clone()),
            Some(p) => (
                &self.packages[p].loader,
                format!("{}/{path}", self.packages[p].name),
            ),
        };
        let (disk, result) = loader.read(&path);
        read.push((disk, result.clone()));
        let text = result.map_err(|m| at(format!("cannot read '{spec}' ({name}): {m}")))?;
        let doc = parser::parse(&text, &name)?;
        index.insert((package, path.clone()), units.len());
        units.push(Unit {
            name,
            package,
            path,
            text,
            doc,
            imports: vec![],
            type_imports: vec![],
            #[cfg(feature = "markdown")]
            markdown: None,
        });
        Ok(units.len() - 1)
    }
    /// The root file: an ECML file, or with `markdown` a Markdown file.
    fn root_unit(&self, root: &str, text: String, read: &mut Files) -> Result<Unit, Error> {
        #[cfg(feature = "markdown")]
        if self.markdown {
            let (imports, markdown) = super::markdown::unit(&text, root, &self.app, read)?;
            // Only the imports: the compiler draws the document from `markdown`.
            let doc = parser::Document {
                imports,
                type_imports: vec![],
                props: None,
                slots: None,
                types: vec![],
                root: Some(parser::Element {
                    tag: "template".into(),
                    attrs: Default::default(),
                    children: vec![],
                    text: String::new(),
                    offset: 0,
                    text_offset: 0,
                }),
            };
            return Ok(Unit {
                name: root.to_owned(),
                package: None,
                path: root.to_owned(),
                text,
                doc,
                imports: vec![],
                type_imports: vec![],
                markdown: Some(markdown),
            });
        }
        #[cfg(not(feature = "markdown"))]
        let _ = read;
        Ok(Unit {
            name: root.to_owned(),
            package: None,
            path: root.to_owned(),
            doc: parser::parse(&text, root)?,
            text,
            imports: vec![],
            type_imports: vec![],
            #[cfg(feature = "markdown")]
            markdown: None,
        })
    }
    /// The package and path an import in `unit` names: a relative path stays in the
    /// unit's own package (or the application), and `name/path` names a package the
    /// unit's package depends on (or the application registered).
    fn locate(&self, unit: &Unit, spec: &str) -> Result<(Option<usize>, String), String> {
        if spec.starts_with("./") || spec.starts_with("../") {
            let path = resolve(&unit.path, spec);
            if let Some(p) = unit.package
                && !self.packages[p].anonymous
                && (path == ".." || path.starts_with("../") || path.starts_with('/'))
            {
                return Err(format!(
                    "'{spec}' leaves package '{}'; a package imports only its own files and the packages it depends on",
                    self.packages[p].name
                ));
            }
            return Ok((unit.package, path));
        }
        let (name, rest) = spec.split_once('/').expect("the parser checked the path");
        Ok((Some(self.package(unit, name)?), normalize(rest)))
    }
    /// The package named `name` that `unit` may import from: one the application
    /// registered, or one the unit's package depends on.
    fn package(&self, unit: &Unit, name: &str) -> Result<usize, String> {
        if name == BUILT_IN {
            let found = self.packages.iter().position(|p| p.name == BUILT_IN);
            return Ok(found.expect("the View registers the built-in package"));
        }
        let visible = match unit.package {
            None => &self.depends,
            Some(p) => &self.packages[p].depends,
        };
        match visible.iter().find(|&&i| self.packages[i].name == name) {
            Some(&i) => Ok(i),
            None => Err(match unit.package {
                None => format!(
                    "package '{name}' is not registered; add .package({name}::package()) to the View's builder"
                ),
                Some(p) => format!(
                    "package '{}' does not depend on '{name}'; its Package needs .depends({name}::package())",
                    self.packages[p].name
                ),
            }),
        }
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
        path::Path,
        sync::{Mutex, mpsc},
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
    fn snapshot(root: &Path, resolver: &Resolver) -> (Files, Result<Bundle, Error>) {
        let name = root.display().to_string();
        let first = read(root);
        let mut files = vec![(Some(root.to_owned()), first.clone())];
        let bundle = first
            .map_err(|m| Error::at(&name, "", 0, m))
            .and_then(|text| resolver.bundle(&name, text, &mut files));
        (files, bundle)
    }
    impl Watcher {
        /// Watches `root` and the files it imported when loaded (`files`), from the
        /// application or a package read from disk.
        pub fn start(root: PathBuf, resolver: Resolver, files: Files) -> Self {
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
                        .all(|(disk, text)| disk.as_ref().is_none_or(|disk| read(disk) == *text));
                    if unchanged {
                        continue;
                    }
                    // Any file changed: reread the graph, which may now import other files.
                    let (files, parsed) = snapshot(&root, &resolver);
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
