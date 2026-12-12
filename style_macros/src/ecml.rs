//! `ecml::source!`: the root file in native debug builds, and in release and WASM builds the
//! root and every file it imports, embedded. `ecml::package!`: the same for a package's
//! folder, whose files are all embedded. `ecml::sources!`: `ecml::source!` for every
//! `.ecml` and `.md` file in a folder.
//!
//! The macro reads only the import lines before each file's root element, enough to find
//! every file to embed. The runtime parser checks everything else, including those lines,
//! when the View loads.
use proc_macro::TokenStream;
use quote::quote;
use std::collections::HashSet;
use syn::{LitStr, parse_macro_input};

pub fn source(input: TokenStream) -> TokenStream {
    let root = parse_macro_input!(input as LitStr);
    let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let root_name = normalize(&root.value());
    let absolute = |name: &str| format!("{manifest}/{name}");
    let root_path = absolute(&root_name);
    let embedded = match collect(&root_name, &absolute) {
        Ok(files) => {
            let imports = files[1..].iter().map(|name| {
                let path = absolute(name);
                quote! { .with_import(#name, include_str!(#path)) }
            });
            quote! {
                ::egui_component::ecml::Source::inline(#root_name, include_str!(#root_path))
                    #(#imports)*
            }
        }
        // Only release and WASM builds need the files now; a native debug build reads them
        // when it loads and reports problems in its error window.
        Err(message) => quote! { compile_error!(#message) },
    };
    quote! {{
        #[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
        let source = ::egui_component::ecml::Source::file(#root_path);
        #[cfg(any(not(debug_assertions), target_arch = "wasm32"))]
        let source = { #embedded };
        source
    }}
    .into()
}

pub fn sources(input: TokenStream) -> TokenStream {
    let dir = parse_macro_input!(input as LitStr);
    let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let dir_name = normalize(&dir.value());
    let dir_path = format!("{manifest}/{dir_name}");
    let absolute = |name: &str| format!("{manifest}/{name}");
    let embedded = match embed_dir(&dir_name, &dir_path, &absolute) {
        Ok((files, roots)) => {
            let files = files.iter().map(|name| {
                let path = absolute(name);
                quote! { (#name, include_str!(#path)) }
            });
            let roots = roots
                .iter()
                .map(|(path, deps)| quote! { (#path, &[#(#deps),*]) });
            quote! {
                ::egui_component::ecml::Sources::embedded(
                    #dir_name,
                    &[#(#files),*],
                    &[#(#roots),*],
                )
            }
        }
        Err(message) => quote! { compile_error!(#message) },
    };
    quote! {{
        #[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
        let sources = ::egui_component::ecml::Sources::dir(#dir_path);
        #[cfg(any(not(debug_assertions), target_arch = "wasm32"))]
        let sources = { #embedded };
        sources
    }}
    .into()
}
/// Every file the `.ecml` and `.md` files under `dir_name` need, as `ecml::source!` finds
/// them, each once, and each of those files with the indices of what it needs, itself
/// first.
#[allow(clippy::type_complexity)]
fn embed_dir(
    dir_name: &str,
    dir_path: &str,
    absolute: &dyn Fn(&str) -> String,
) -> Result<(Vec<String>, Vec<(String, Vec<usize>)>), String> {
    let mut found = vec![];
    files_with(
        std::path::Path::new(dir_path),
        "",
        &[".ecml", ".md"],
        &mut found,
    )
    .map_err(|e| format!("ecml::sources!: cannot read {dir_name}: {e}"))?;
    found.sort();
    let mut files: Vec<String> = vec![];
    let mut roots = vec![];
    for path in found {
        let deps = collect(&format!("{dir_name}/{path}"), absolute)?
            .into_iter()
            .map(|name| match files.iter().position(|f| *f == name) {
                Some(index) => index,
                None => {
                    files.push(name);
                    files.len() - 1
                }
            })
            .collect();
        roots.push((path, deps));
    }
    Ok((files, roots))
}

pub fn package(input: TokenStream) -> TokenStream {
    let dir = parse_macro_input!(input as LitStr);
    let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let dir_name = normalize(&dir.value());
    let dir_path = format!("{manifest}/{dir_name}");
    let mut files = vec![];
    if let Err(message) = ecml_files(std::path::Path::new(&dir_path), "", &mut files) {
        let message = format!("ecml::package!: cannot read {dir_name}: {message}");
        return quote! { compile_error!(#message) }.into();
    }
    files.sort();
    let embedded = files.iter().map(|name| {
        let path = format!("{dir_path}/{name}");
        quote! { .with_file(#name, include_str!(#path)) }
    });
    quote! {{
        #[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
        let package = ::egui_component::ecml::Package::dir(env!("CARGO_CRATE_NAME"), #dir_path);
        #[cfg(any(not(debug_assertions), target_arch = "wasm32"))]
        let package = ::egui_component::ecml::Package::inline(env!("CARGO_CRATE_NAME"))
            #(#embedded)*;
        package
    }}
    .into()
}
/// Every `.ecml` file under `dir`, as paths relative to the package folder.
fn ecml_files(dir: &std::path::Path, prefix: &str, found: &mut Vec<String>) -> std::io::Result<()> {
    files_with(dir, prefix, &[".ecml"], found)
}
/// Every file under `dir` whose name ends with one of `endings`, as paths relative to it
/// after `prefix`.
fn files_with(
    dir: &std::path::Path,
    prefix: &str,
    endings: &[&str],
    found: &mut Vec<String>,
) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = format!("{prefix}{name}");
        if entry.file_type()?.is_dir() {
            files_with(&entry.path(), &format!("{path}/"), endings, found)?;
        } else if endings.iter().any(|e| name.ends_with(e)) {
            found.push(path);
        }
    }
    Ok(())
}

/// The root and every file it imports, directly or not, each once, root first.
fn collect(root: &str, absolute: &dyn Fn(&str) -> String) -> Result<Vec<String>, String> {
    let mut files = vec![root.to_owned()];
    // Files a Markdown file shows with `file=`, embedded but not read for imports.
    let mut files_only = vec![];
    let mut seen: HashSet<String> = files.iter().cloned().collect();
    let mut next = 0;
    while next < files.len() {
        let name = files[next].clone();
        let text = std::fs::read_to_string(absolute(&name))
            .map_err(|e| format!("ecml::source!: cannot read {name}: {e}"))?;
        let (specs, shown) = if name.ends_with(".md") {
            markdown_refs(&text).map_err(|m| format!("ecml::source!: {name}: {m}"))?
        } else {
            let specs = imports(&text).map_err(|m| format!("ecml::source!: {name}: {m}"))?;
            (specs, vec![])
        };
        // A Markdown file's `file=` paths are always its own files.
        for spec in shown {
            let found = resolve(&name, &spec);
            if seen.insert(found.clone()) {
                files_only.push(found);
            }
        }
        for spec in specs {
            // `package/path` is the package's to embed, through its own `ecml::package!`.
            if !(spec.starts_with("./") || spec.starts_with("../")) {
                continue;
            }
            let found = resolve(&name, &spec);
            if seen.insert(found.clone()) {
                files.push(found);
            }
        }
        next += 1;
    }
    files.extend(files_only);
    Ok(files)
}

/// A Markdown file's front matter import paths, and the paths of its ```` file= ````
/// code blocks.
fn markdown_refs(text: &str) -> Result<(Vec<String>, Vec<String>), String> {
    let (mut imports, mut files) = (vec![], vec![]);
    let mut lines = text.lines().peekable();
    if lines.peek().map(|l| l.trim_end()) == Some("---") {
        lines.next();
        for line in lines.by_ref() {
            let line = line.trim();
            if line == "---" {
                break;
            }
            if let Some(rest) = keyword(line, "import") {
                let quote = rest
                    .find(['"', '\''])
                    .ok_or("expected a quoted import path")?;
                let mark = rest.as_bytes()[quote] as char;
                let path = &rest[quote + 1..];
                let end = path.find(mark).ok_or("unterminated import path")?;
                imports.push(path[..end].to_owned());
            }
        }
    }
    let mut fence: Option<(char, usize)> = None;
    for line in lines {
        let line = line.trim();
        let mark = line.chars().next().filter(|c| *c == '`' || *c == '~');
        let count = mark.map_or(0, |m| line.chars().take_while(|c| *c == m).count());
        match (fence, mark) {
            (Some((open, len)), Some(m)) if m == open && count >= len && line.len() == count => {
                fence = None;
            }
            (None, Some(m)) if count >= 3 => {
                fence = Some((m, count));
                let file = line[count..]
                    .split_whitespace()
                    .find_map(|w| w.strip_prefix("file="));
                if let Some(path) = file {
                    files.push(path.trim_matches('"').to_owned());
                }
            }
            _ => {}
        }
    }
    Ok((imports, files))
}

/// The paths of `import Name from "./path"` and `import type { ... } from "./path"`
/// lines before the root element, or in a type file.
fn imports(text: &str) -> Result<Vec<String>, String> {
    let mut found = vec![];
    let mut rest = text;
    loop {
        rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix("<!--") {
            let end = after.find("-->").ok_or("unterminated comment")?;
            rest = &after[end + 3..];
        } else if let Some(mut after) = keyword(rest, "import") {
            // `import type { A, B }` may break its names across lines; the path follows `}`.
            if let Some(names) = keyword(after.trim_start(), "type")
                .map(str::trim_start)
                .filter(|names| names.starts_with('{'))
            {
                let end = names.find('}').ok_or("unterminated import type")?;
                after = &names[end + 1..];
            }
            let line_end = after.find('\n').unwrap_or(after.len());
            let line = &after[..line_end];
            let quote = line
                .find(['"', '\''])
                .ok_or("expected a quoted import path")?;
            let mark = line.as_bytes()[quote] as char;
            let path = &line[quote + 1..];
            let end = path.find(mark).ok_or("unterminated import path")?;
            found.push(path[..end].to_owned());
            rest = &after[line_end..];
        } else if let Some(after) = keyword(rest, "define") {
            rest = skip_block(after)?;
        } else {
            return Ok(found);
        }
    }
}
fn keyword<'a>(text: &'a str, word: &str) -> Option<&'a str> {
    text.strip_prefix(word)
        .filter(|after| after.starts_with(char::is_whitespace))
}
/// Skips to just after the `}` closing a define block, stepping over quoted defaults and
/// comments.
fn skip_block(text: &str) -> Result<&str, String> {
    let mut rest = text;
    let mut quote: Option<char> = None;
    while let Some(c) = rest.chars().next() {
        if quote.is_none() && rest.starts_with("<!--") {
            let end = rest.find("-->").ok_or("unterminated comment")?;
            rest = &rest[end + 3..];
            continue;
        }
        rest = &rest[c.len_utf8()..];
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '}') => return Ok(rest),
            _ => {}
        }
    }
    Err("unterminated define block".into())
}
/// The same lexical resolution as the runtime's: relative to the importing file's folder.
fn resolve(base: &str, spec: &str) -> String {
    match base.rsplit_once('/') {
        Some((dir, _)) => normalize(&format!("{dir}/{spec}")),
        None => normalize(spec),
    }
}
fn normalize(path: &str) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_include_type_files() {
        let text = "import A from \"./a.ecml\"\nimport type {\n  P,\n  Q as R,\n} from \"./types.ecml\"\nimport type { Tone } from \"egcpkg_badge\"\ndefine type T { n: u64 = 0, }\n";
        assert_eq!(
            imports(text).unwrap(),
            ["./a.ecml", "./types.ecml", "egcpkg_badge"]
        );
    }

    #[test]
    fn a_folder_embeds_each_file_once_with_what_it_needs() {
        let dir = std::env::temp_dir().join(format!("ecml_sources_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("content/en")).unwrap();
        let write = |path: &str, text: &str| std::fs::write(dir.join(path), text).unwrap();
        write(
            "content/en/a.md",
            "---\nimport Demo from \"../demo.ecml\"\n---\n\n```rust file=../../main.rs\n```\n",
        );
        write(
            "content/en/b.md",
            "---\nimport Demo from \"../demo.ecml\"\n---\n",
        );
        write("content/demo.ecml", "<text>x</text>");
        write("content/notes.txt", "skipped");
        write("main.rs", "fn main() {}");
        let base = dir.display().to_string();
        let absolute = |name: &str| format!("{base}/{name}");
        let (files, roots) = embed_dir("content", &absolute("content"), &absolute).unwrap();
        assert_eq!(
            files,
            [
                "content/demo.ecml",
                "content/en/a.md",
                "main.rs",
                "content/en/b.md"
            ]
        );
        assert_eq!(
            roots,
            [
                ("demo.ecml".to_owned(), vec![0]),
                ("en/a.md".to_owned(), vec![1, 0, 2]),
                ("en/b.md".to_owned(), vec![3, 0]),
            ]
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
