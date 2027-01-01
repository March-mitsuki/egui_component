//! The pages of the sections whose order is set by hand, all but Components, as their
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
    entry("ai-ready", "group:gettingStarted"),
    entry("theming", "group:guides"),
    entry("styling", "group:guides"),
    entry("color-mode", "group:guides"),
    entry("icons", "group:guides"),
    entry("markdown", "group:guides"),
    entry("ecml", "group:guides"),
    entry("packages", "group:guides"),
    entry("routing", "group:guides"),
    entry("fonts", "group:system"),
    entry("toast", "group:system"),
    entry("form", "group:system"),
    entry("animation", "group:system"),
    entry("path-animation", "group:system"),
];

/// The ECML pages: the language first, then one page per tag.
pub const ECML: &[Entry] = &[
    entry("introduction", "group:basics"),
    entry("quick-start", "group:basics"),
    entry("syntax", "group:basics"),
    entry("bindings", "group:basics"),
    entry("loops", "group:basics"),
    entry("nested-loops", "group:basics"),
    entry("conditionals", "group:basics"),
    entry("dynamic-styling", "group:basics"),
    entry("optional-values", "group:basics"),
    entry("components", "group:basics"),
    entry("rust-widgets", "group:basics"),
    entry("hot-reload", "group:basics"),
    entry("diagnostics", "group:basics"),
    entry("avatar", "group:tags"),
    entry("badge", "group:tags"),
    entry("button", "group:tags"),
    entry("card", "group:tags"),
    entry("checkbox", "group:tags"),
    entry("dialog", "group:tags"),
    entry("drawer", "group:tags"),
    entry("field", "group:tags"),
    entry("form", "group:tags"),
    entry("frame", "group:tags"),
    entry("icon", "group:tags"),
    entry("icon-button", "group:tags"),
    entry("layout", "group:tags"),
    entry("link", "group:tags"),
    entry("navigation", "group:tags"),
    entry("progress", "group:tags"),
    entry("scroll-area", "group:tags"),
    entry("segmented-control", "group:tags"),
    entry("select", "group:tags"),
    entry("separator", "group:tags"),
    entry("slider", "group:tags"),
    entry("slot", "group:tags"),
    entry("switch", "group:tags"),
    entry("template", "group:tags"),
    entry("text", "group:tags"),
    entry("text-edit", "group:tags"),
    entry("tooltip", "group:tags"),
    entry("virtual-list", "group:tags"),
];

/// The Packages pages: how they work, then this repository's, then everyone else's.
pub const PACKAGES: &[Entry] = &[
    entry("introduction", "group:basics"),
    entry("use", "group:basics"),
    entry("create", "group:basics"),
    entry("example", "group:basics"),
    entry("drag-and-drop", "group:official"),
    entry("grid-layout", "group:official"),
    entry("message-scroll", "group:official"),
    entry("community", "group:thirdParty"),
];
