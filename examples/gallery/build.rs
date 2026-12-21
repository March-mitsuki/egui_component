//! Reads the library's component modules and writes what the API reference on each
//! component page is built from: every public struct's fields with their types, the
//! public functions of each `impl` block, and the module's own public functions, each
//! with its signature. So the pages list what the code has, and only the descriptions, under
//! `reference/`, are written by hand. Uses only `std`.

use std::{collections::HashMap, env, fmt::Write as _, fs, path::Path};

fn main() {
    let manifest = env::var("CARGO_MANIFEST_DIR").unwrap();
    let root = Path::new(&manifest).join("../../src");
    let dir = root.join("components");
    println!("cargo:rerun-if-changed={}", dir.display());
    println!("cargo:rerun-if-changed={}", root.join("toast.rs").display());
    let mut files: Vec<_> = fs::read_dir(&dir)
        .expect("src/components")
        .map(|entry| entry.expect("a file in src/components").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    files.push(root.join("toast.rs"));
    files.sort();

    let sources: Vec<(String, String)> = files
        .iter()
        .map(|path| {
            println!("cargo:rerun-if-changed={}", path.display());
            let module = path.file_stem().unwrap().to_str().unwrap().to_owned();
            (
                module,
                fs::read_to_string(path).expect("a component module"),
            )
        })
        .collect();
    // Methods that a `macro_rules!` writes into the `impl` blocks that call it.
    let mut macros = HashMap::new();
    for (_, source) in &sources {
        collect_macros(source, &mut macros);
    }

    let mut out = String::from("&[\n");
    for (module, source) in &sources {
        let module_items = parse(source, &macros);
        write!(out, "    Module {{ name: {module:?}, structs: &[").unwrap();
        for s in &module_items.structs {
            let header = module_items
                .impl_headers
                .iter()
                .find(|(of, _)| *of == s.name)
                .map_or_else(|| format!("impl {}", s.name), |(_, h)| h.clone());
            write!(
                out,
                "Struct {{ name: {:?}, header: {header:?}, fields: &[",
                s.name
            )
            .unwrap();
            for (name, ty) in &s.fields {
                write!(out, "({name:?}, {ty:?}), ").unwrap();
            }
            write!(out, "], methods: &[").unwrap();
            for m in module_items
                .impls
                .iter()
                .filter(|(of, _)| *of == s.name)
                .flat_map(|(_, methods)| methods)
            {
                write!(out, "({:?}, {:?}), ", m.0, m.1).unwrap();
            }
            out.push_str("] }, ");
        }
        out.push_str("], functions: &[");
        for (name, signature) in &module_items.functions {
            write!(out, "({name:?}, {signature:?}), ").unwrap();
        }
        out.push_str("] },\n");
    }
    out.push(']');
    let target = Path::new(&env::var("OUT_DIR").unwrap()).join("api.rs");
    fs::write(target, out).unwrap();
}

struct Items {
    structs: Vec<StructItem>,
    /// Each `impl` block: the type it is for, and the name and signature of each of its
    /// public functions.
    impls: Vec<(String, Vec<(String, String)>)>,
    /// The first line of each `impl` block, such as `impl<'a> Button<'a>`, by type.
    impl_headers: Vec<(String, String)>,
    /// Public functions outside any block: name and signature.
    functions: Vec<(String, String)>,
}
struct StructItem {
    name: String,
    fields: Vec<(String, String)>,
}

/// The line with string and character literals and `//` comments blanked, so braces
/// in them are not counted.
fn code_only(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars().peekable();
    let mut in_str = false;
    while let Some(c) = chars.next() {
        if in_str {
            match c {
                '\\' => {
                    chars.next();
                }
                '"' => in_str = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '/' if chars.peek() == Some(&'/') => break,
            // A character literal such as '{' or '\n'; lifetimes ('a) stay.
            '\'' => {
                let rest: String = chars.clone().take(3).collect();
                if rest.starts_with('\\') {
                    for _ in 0..3 {
                        chars.next();
                    }
                } else if rest.chars().nth(1) == Some('\'') {
                    chars.next();
                    chars.next();
                } else {
                    out.push(c);
                }
            }
            _ => out.push(c),
        }
    }
    out
}

/// The public functions inside each `macro_rules!`, by the macro's name.
fn collect_macros(source: &str, macros: &mut HashMap<String, Vec<(String, String)>>) {
    let lines: Vec<&str> = source.lines().collect();
    let mut depth = 0i32;
    let mut current: Option<(String, Vec<(String, String)>)> = None;
    for (i, line) in lines.iter().enumerate() {
        let code = code_only(line);
        let trimmed = code.trim();
        if depth == 0
            && let Some(rest) = trimmed.strip_prefix("macro_rules! ")
        {
            current = Some((ident(rest), vec![]));
        } else if let Some((_, methods)) = &mut current
            && let Some(rest) = trimmed.strip_prefix("pub fn ")
        {
            let signature = signature(&lines[i..], true).replace("$crate::", "crate::");
            methods.push((ident(rest), signature));
        }
        for c in code.chars() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0
                        && let Some((name, methods)) = current.take()
                    {
                        macros.insert(name, methods);
                    }
                }
                _ => {}
            }
        }
    }
}

fn parse(source: &str, macros: &HashMap<String, Vec<(String, String)>>) -> Items {
    let mut items = Items {
        structs: vec![],
        impls: vec![],
        impl_headers: vec![],
        functions: vec![],
    };
    let lines: Vec<&str> = source.lines().collect();
    let mut depth = 0i32;
    // What the block opened at depth 1 is: a struct being read, or an impl.
    let mut current_struct: Option<StructItem> = None;
    let mut current_impl: Option<(String, Vec<(String, String)>)> = None;
    let mut field = String::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let code = code_only(line);
        let trimmed = code.trim();
        if depth == 0 && trimmed.starts_with("#[cfg(test)]") {
            // Skip the tests module and everything after it at this level.
            break;
        }
        if depth == 0 {
            if let Some(rest) = trimmed.strip_prefix("pub struct ") {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if trimmed.ends_with('{') {
                    current_struct = Some(StructItem {
                        name,
                        fields: vec![],
                    });
                }
            } else if trimmed.starts_with("impl")
                && trimmed.ends_with('{')
                && !trimmed.contains(" for ")
            {
                // `impl<'a> Options<'a> {` is for Options.
                let mut rest = trimmed.trim_start_matches("impl");
                if rest.starts_with('<') {
                    rest = skip_generics(rest);
                }
                let name: String = rest
                    .trim()
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                let header = trimmed.trim_end_matches('{').trim().to_string();
                items.impl_headers.push((name.clone(), header));
                current_impl = Some((name, vec![]));
            } else if let Some(after) = trimmed.strip_prefix("pub fn ") {
                items
                    .functions
                    .push((ident(after), signature(&lines[i..], false)));
            }
        } else if depth == 1 {
            if let Some(s) = &mut current_struct {
                if let Some(rest) = trimmed.strip_prefix("pub ") {
                    field = rest.to_owned();
                } else if !field.is_empty() && !trimmed.is_empty() {
                    field.push(' ');
                    field.push_str(trimmed);
                }
                if !field.is_empty() && field.ends_with(',') {
                    let (name, ty) = field.trim_end_matches(',').split_once(':').unwrap();
                    s.fields
                        .push((name.trim().to_owned(), ty.trim().to_owned()));
                    field.clear();
                }
            } else if let Some((_, methods)) = &mut current_impl {
                if let Some(rest) = trimmed.strip_prefix("pub fn ") {
                    methods.push((ident(rest), signature(&lines[i..], true)));
                } else if let Some((name, args)) = trimmed.split_once("!(")
                    && let Some(written) = macros.get(name)
                {
                    // `config_methods!('a);`: its methods, with `$lt` as the lifetime given.
                    let lifetime = args.trim_end_matches(';').trim_end_matches(')').trim();
                    for (method, signature) in written {
                        methods.push((method.clone(), signature.replace("$lt", lifetime)));
                    }
                }
            }
        }
        for c in code.chars() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        if let Some(s) = current_struct.take() {
                            items.structs.push(s);
                        }
                        if let Some(block) = current_impl.take() {
                            items.impls.push(block);
                        }
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
    style_builders(source, &mut items);
    items
}

/// How a `style_builder!` setter takes its value: `?` fields take `impl Into<Option<T>>`,
/// `~` fields `impl Into<T>`.
enum Kind {
    Optional,
    Into,
}

/// What each `style_builder!` writes: `XStyle::builder()`, and the builder's setters
/// and `build`.
fn style_builders(source: &str, items: &mut Items) {
    let mut lines = source.lines().map(str::trim).peekable();
    while let Some(line) = lines.next() {
        if line != "style_builder! {" {
            continue;
        }
        let mut style = String::new();
        let mut builder = String::new();
        let mut methods = vec![];
        let mut optional = None;
        for line in lines.by_ref() {
            if let Some((left, right)) = line.split_once(" => ") {
                style = left.trim().to_owned();
                builder = ident(right.trim());
            } else if line.starts_with('?') {
                optional = Some(Kind::Optional);
            } else if line.starts_with('~') {
                optional = Some(Kind::Into);
            } else if line.starts_with("///") || line.is_empty() {
            } else if line == "}" {
                break;
            } else if let Some((name, rest)) = line.split_once(':')
                && !builder.is_empty()
            {
                let name = name.trim();
                let ty = rest
                    .split(" = ")
                    .next()
                    .unwrap()
                    .trim()
                    .trim_end_matches(',');
                let ty = match optional {
                    Some(Kind::Optional) => format!("impl Into<Option<{ty}>>"),
                    Some(Kind::Into) => format!("impl Into<{ty}>"),
                    None => ty.to_owned(),
                };
                methods.push((
                    name.to_owned(),
                    format!("pub fn {name}(mut self, {name}: {ty}) -> Self"),
                ));
                optional = None;
            }
        }
        methods.push((
            "build".to_owned(),
            format!("pub fn build(self, ui: &Ui) -> {style}"),
        ));
        items.impls.push((
            style.clone(),
            vec![(
                "builder".to_owned(),
                format!("pub fn builder() -> {builder}"),
            )],
        ));
        items.structs.push(StructItem {
            name: builder.clone(),
            fields: vec![],
        });
        items
            .impl_headers
            .push((builder.clone(), format!("impl {builder}")));
        items.impls.push((builder, methods));
    }
}

/// The name at the start of `text`.
fn ident(text: &str) -> String {
    text.chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect()
}

/// The signature that starts on the first of `lines` and runs to the `{` that opens the
/// body. A method's is put on one line; a free function keeps its own lines.
fn signature(lines: &[&str], one_line: bool) -> String {
    let mut parts = vec![];
    for line in lines {
        let code = code_only(line);
        let done = code.trim_end().ends_with('{');
        let text = if done {
            line.trim_end().trim_end_matches('{').trim_end()
        } else {
            line.trim_end()
        };
        if !text.is_empty() {
            parts.push(text.to_owned());
        }
        if done {
            break;
        }
    }
    if !one_line {
        return parts.join("\n");
    }
    let joined = parts.iter().map(|p| p.trim()).collect::<Vec<_>>().join(" ");
    joined
        .replace("( ", "(")
        .replace(", )", ")")
        .replace(",)", ")")
}

/// `rest` after the `<...>` it starts with.
fn skip_generics(rest: &str) -> &str {
    let mut depth = 0;
    for (i, c) in rest.char_indices() {
        match c {
            '<' => depth += 1,
            '>' => {
                depth -= 1;
                if depth == 0 {
                    return &rest[i + 1..];
                }
            }
            _ => {}
        }
    }
    rest
}
