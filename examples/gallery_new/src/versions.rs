//! The library's version, from its manifest, embedded for native and Web builds.
use std::sync::LazyLock;

const MANIFEST: &str = include_str!("../../../Cargo.toml");

pub struct Versions {
    pub component: &'static str,
    /// The egui the library builds on, such as `0.37`.
    pub egui: &'static str,
}

pub static VERSIONS: LazyLock<Versions> = LazyLock::new(|| Versions {
    component: manifest_value("package", "version"),
    egui: inline_version(manifest_value("dependencies", "egui")),
});

/// The version in `"0.37"` or in `{ version = "0.37", ... }`.
fn inline_version(value: &'static str) -> &'static str {
    match value.split_once("version") {
        Some((_, rest)) => rest
            .trim_start_matches([' ', '='])
            .trim_start_matches('"')
            .split('"')
            .next()
            .unwrap_or(rest),
        None => value,
    }
}

// Reads a single-line value of the library manifest, as it is laid out today, rather
// than implementing a general TOML parser.
fn manifest_value(section: &str, key: &str) -> &'static str {
    let mut active = false;
    for line in MANIFEST.lines().map(str::trim) {
        if line.starts_with('[') {
            active = line == format!("[{section}]");
        } else if active
            && let Some((name, value)) = line.split_once('=')
            && name.trim() == key
        {
            return value.trim().trim_matches('"');
        }
    }
    panic!("missing [{section}] {key} in the library manifest");
}
