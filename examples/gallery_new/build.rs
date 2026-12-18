//! Reads the library's component modules and writes what the API reference on each
//! component page is built from: every public struct's fields with their types, each
//! `impl` block's public functions, and the module's own public functions with their
//! signatures. So the pages list what the code has, and only the descriptions, under
//! `reference/`, are written by hand. Uses only `std`.

use std::{env, fmt::Write as _, fs, path::Path};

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

    let mut out = String::from("&[\n");
    for path in files {
        let module = path.file_stem().unwrap().to_str().unwrap().to_owned();
        println!("cargo:rerun-if-changed={}", path.display());
        let source = fs::read_to_string(&path).expect("a component module");
        let module_items = parse(&source);
        write!(out, "    Module {{ name: {module:?}, structs: &[").unwrap();
        for s in &module_items.structs {
            write!(out, "Struct {{ name: {:?}, fields: &[", s.name).unwrap();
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
                write!(out, "{m:?}, ").unwrap();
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
    /// Each `impl` block: the type it is for, and its public functions.
    impls: Vec<(String, Vec<String>)>,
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

fn parse(source: &str) -> Items {
    let mut items = Items {
        structs: vec![],
        impls: vec![],
        functions: vec![],
    };
    let lines: Vec<&str> = source.lines().collect();
    let mut depth = 0i32;
    // What the block opened at depth 1 is: a struct being read, or an impl.
    let mut current_struct: Option<StructItem> = None;
    let mut current_impl: Option<(String, Vec<String>)> = None;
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
                current_impl = Some((name, vec![]));
            } else if let Some(after) = trimmed.strip_prefix("pub fn ") {
                // The signature runs to the line that opens the body.
                let mut signature = vec![];
                let mut j = i;
                loop {
                    let l = lines[j];
                    let c = code_only(l);
                    if c.trim_end().ends_with('{') {
                        let head = l.trim_end().trim_end_matches('{').trim_end();
                        if !head.is_empty() {
                            signature.push(head.to_owned());
                        }
                        break;
                    }
                    signature.push(l.trim_end().to_owned());
                    j += 1;
                }
                let name: String = after
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                items.functions.push((name, signature.join("\n")));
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
            } else if let Some((_, methods)) = &mut current_impl
                && let Some(rest) = trimmed.strip_prefix("pub fn ")
            {
                methods.push(
                    rest.chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '_')
                        .collect(),
                );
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
    items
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
