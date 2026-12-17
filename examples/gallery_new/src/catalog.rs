//! The pages of the sections whose order is set by hand, Docs and ECML, as their
//! slugs in reading order with the sidebar group each belongs to. It uses only `std`,
//! so the `export-md` tool can include it too and list the pages in the same order.

/// A page: its file name under `content/{locale}/{section}/` without `.md`, which is
/// also the last part of its address, and the key of its sidebar group's label.
pub struct Entry {
    pub slug: &'static str,
    pub group: &'static str,
}

const fn entry(slug: &'static str, group: &'static str) -> Entry {
    Entry { slug, group }
}

/// The Docs pages: how the library is put together and how to use it.
pub const DOCS: &[Entry] = &[
    entry("introduction", "group:gettingStarted"),
    entry("installation", "group:gettingStarted"),
    entry("quick-start", "group:gettingStarted"),
    entry("theming", "group:guides"),
    entry("styling", "group:guides"),
    entry("color-mode", "group:guides"),
    entry("fonts", "group:guides"),
    entry("icons", "group:guides"),
    entry("markdown", "group:guides"),
    entry("routing", "group:guides"),
];
