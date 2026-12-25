//! Reads one demo's code out of its module's source, for the code under a live demo
//! and for the Markdown pages written out for AI tools. It uses only `std`, so the
//! `export-md` tool can include it too.

/// The function `name` in `file`, from `pub fn name(` to its closing brace.
pub fn function_source<'a>(file: &'a str, name: &str) -> Option<&'a str> {
    let head = format!("pub fn {name}(");
    let start = file
        .match_indices(&head)
        .map(|(i, _)| i)
        .find(|i| *i == 0 || file.as_bytes()[i - 1] == b'\n')?;
    let end = file[start..].find("\n}\n")? + start + 2;
    Some(&file[start..end])
}

/// What a page shows of a whole `file`: all of it but its tests.
pub fn shown(file: &str) -> &str {
    file.split("\n#[cfg(test)]\n")
        .next()
        .unwrap_or(file)
        .trim_end()
}
