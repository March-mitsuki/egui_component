//! The reference tables on the pages, written out as Markdown before a page loads.
//!
//! `<x-api of="switch" />` on a component page becomes its API, Style and
//! Accessibility sections: each builder's methods with their signatures, the module's
//! own functions, a minimal example from `api_examples.rs`, the data it hands back, and
//! each style's `builder()`, its builder's methods and the style's fields. The build script reads names, types and
//! signatures from the library's source, so only the descriptions are written by hand,
//! in `reference/{locale}.txt`.
//!
//! `<x-attrs of="switch" />` on an ECML page becomes its Attributes section: the tag's
//! attributes, binding, events and `Style` fields, from the compiler's own lists, with
//! values, defaults and descriptions from the same files.
//!
//! It uses `std` and the library only, so the `export-md` tool can include it too.

use std::{collections::HashMap, sync::LazyLock};

pub struct Module {
    pub name: &'static str,
    pub structs: &'static [Struct],
    /// Name and signature of each public function outside an `impl`.
    pub functions: &'static [(&'static str, &'static str)],
}
pub struct Struct {
    pub name: &'static str,
    /// The first line of its `impl` block, such as `impl<'a> Button<'a>`.
    pub header: &'static str,
    /// Name and type of each public field.
    pub fields: &'static [(&'static str, &'static str)],
    /// Name and signature of each public function of its `impl` blocks.
    pub methods: &'static [(&'static str, &'static str)],
}

/// Every module under `src/components`, and `src/toast.rs`.
pub static API: &[Module] = include!(concat!(env!("OUT_DIR"), "/api.rs"));

/// The minimal examples, one function per module, named after it.
const EXAMPLES: &str = include_str!("api_examples.rs");

/// The hand-written descriptions, by locale code.
const TEXT_FILES: [(&str, &str); 3] = [
    ("en", include_str!("../reference/en.txt")),
    ("zh", include_str!("../reference/zh.txt")),
    ("ja", include_str!("../reference/ja.txt")),
];

/// One language's descriptions: `[section]` headers, then `key = value` lines.
struct Texts {
    sections: HashMap<String, HashMap<String, String>>,
}
impl Texts {
    fn parse(text: &str) -> Self {
        let mut sections: HashMap<String, HashMap<String, String>> = HashMap::new();
        let mut section = String::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                section = name.trim().to_owned();
                continue;
            }
            if let Some((key, value)) = line.split_once(" = ") {
                sections
                    .entry(section.clone())
                    .or_default()
                    .insert(key.trim().to_owned(), value.trim().to_owned());
            }
        }
        Self { sections }
    }
    fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.sections.get(section)?.get(key).map(String::as_str)
    }
}

static TEXTS: LazyLock<HashMap<&'static str, Texts>> = LazyLock::new(|| {
    TEXT_FILES
        .iter()
        .map(|(code, text)| (*code, Texts::parse(text)))
        .collect()
});

/// Looks up descriptions for one page, remembering the keys it found missing and the
/// ones it used.
struct Lookup<'t> {
    texts: &'t Texts,
    missing: Vec<String>,
    used: Vec<(String, String)>,
}
impl<'t> Lookup<'t> {
    /// The first of `keys` in `section`, or in its general section (`rust` for
    /// `rust switch`); `—` if none, noted as missing.
    fn find(&mut self, section: &str, keys: &[String]) -> String {
        let general = section.split(' ').next().unwrap_or(section);
        for sec in [section, general] {
            for key in keys {
                if let Some(value) = self.texts.get(sec, key) {
                    self.used.push((sec.to_owned(), key.clone()));
                    return value.to_owned();
                }
            }
            if sec == general {
                break;
            }
        }
        self.missing.push(format!("[{section}] {}", keys[0]));
        "—".to_owned()
    }
    fn label(&mut self, key: &str) -> String {
        self.find("labels", &[key.to_owned()])
    }
    /// An optional entry, not reported when absent.
    fn optional(&mut self, section: &str, key: &str) -> Option<String> {
        let value = self.texts.get(section, key)?.to_owned();
        self.used.push((section.to_owned(), key.to_owned()));
        Some(value)
    }
}

/// Whether `markdown` has an `<x-api>` or `<x-attrs>` to write out. Only native builds
/// read pages from disk, where one without is kept as a file.
#[cfg(not(target_arch = "wasm32"))]
pub fn has_tables(markdown: &str) -> bool {
    markdown.contains("<x-api ") || markdown.contains("<x-attrs ")
}

/// `markdown` with each `<x-api ... />` and `<x-attrs ... />` written out for `locale`.
pub fn expand(markdown: &str, locale: &str) -> Result<String, String> {
    expand_noting(markdown, locale).map(|(text, _)| text)
}

/// [`expand`], with the descriptions it could not find and the ones it used.
fn expand_noting(markdown: &str, locale: &str) -> Result<(String, Lookup<'static>), String> {
    let texts = TEXTS
        .get(locale)
        .or_else(|| TEXTS.get("en"))
        .ok_or("no reference texts")?;
    let mut lookup = Lookup {
        texts,
        missing: vec![],
        used: vec![],
    };
    let mut out = String::new();
    let mut rest = markdown;
    loop {
        let next = ["<x-api ", "<x-attrs "]
            .iter()
            .filter_map(|t| rest.find(t))
            .min();
        let Some(start) = next else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..start]);
        let end = rest[start..]
            .find("/>")
            .ok_or("an `<x-api` or `<x-attrs` that never closes with `/>`")?
            + start
            + 2;
        let tag = &rest[start..end];
        let of = attribute(tag, "of").ok_or(format!("`{tag}` has no `of`"))?;
        if tag.starts_with("<x-api") {
            let module = API
                .iter()
                .find(|m| m.name == of)
                .ok_or(format!("no component module `{of}`"))?;
            out.push_str(&api(module, &mut lookup));
        } else {
            let heading = attribute(tag, "heading");
            out.push_str(&attrs(of, heading, &mut lookup)?);
        }
        rest = &rest[end..];
    }
    Ok((out, lookup))
}

fn attribute<'t>(tag: &'t str, name: &str) -> Option<&'t str> {
    let start = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    let end = tag[start..].find('"')? + start;
    Some(&tag[start..end])
}

/// A cell that may not hold `|`.
fn cell(text: &str) -> String {
    text.replace('|', "\\|")
}
fn code(text: &str) -> String {
    format!("`{}`", cell(text))
}

/// A type as the page shows it: the library's own paths shortened.
fn type_name(ty: &str) -> String {
    ty.replace("crate::theme::", "")
        .replace("crate::", "egui_component::")
}

fn table(headers: &[String], rows: &[Vec<String>]) -> String {
    let mut out = format!("| {} |\n|", headers.join(" | "));
    for _ in headers {
        out.push_str(" --- |");
    }
    out.push('\n');
    for row in rows {
        out.push_str(&format!("| {} |\n", row.join(" | ")));
    }
    out
}

// ---------------------------------------------------------------------------------
// Rust components

/// What a struct is on the page: a builder with methods, a style, or plain data.
enum Kind {
    Builder,
    Style,
    Data,
}
fn kind(s: &Struct) -> Option<Kind> {
    if s.name.ends_with("StyleBuilder") {
        // Shown under its style.
        None
    } else if s.name.ends_with("Style") {
        Some(Kind::Style)
    } else if !s.fields.is_empty() {
        Some(Kind::Data)
    } else if !s.methods.is_empty() {
        Some(Kind::Builder)
    } else {
        None
    }
}

/// The signatures of `s`'s methods as an `impl` block.
fn impl_block(s: &Struct) -> String {
    let mut out = format!("{} {{\n", s.header);
    for (_, signature) in s.methods {
        out.push_str(&format!("    {}\n", type_name(signature)));
    }
    out.push('}');
    out
}

/// Structs that live in a module without a page of its own, shown on the pages of the
/// components that use them: page, module and struct.
const SHARED: &[(&str, &str, &str)] = &[
    ("dialog", "modal", "ModalResponse"),
    ("dialog", "modal", "ModalHeaderStyle"),
    ("drawer", "modal", "ModalResponse"),
    ("drawer", "modal", "ModalHeaderStyle"),
];

/// The structs a module's page lists: its own, then the shared ones it uses.
fn structs_of(module: &Module) -> Vec<&'static Struct> {
    let mut structs: Vec<&Struct> = module.structs.iter().collect();
    for (page, from, name) in SHARED {
        if *page == module.name
            && let Some(s) = API
                .iter()
                .find(|m| m.name == *from)
                .and_then(|m| m.structs.iter().find(|s| s.name == *name))
        {
            structs.push(s);
        }
    }
    structs
}

fn api(module: &Module, lookup: &mut Lookup) -> String {
    let section = format!("rust {}", module.name);
    let mut out = String::new();
    let structs = structs_of(module);

    // API: each builder's methods, then an example, then the data it hands back.
    out.push_str(&format!("## {}\n\n", lookup.label("api")));
    for s in structs
        .iter()
        .filter(|s| matches!(kind(s), Some(Kind::Builder)))
    {
        out.push_str(&format!("### `{}`\n\n", s.name));
        if let Some(intro) = lookup.optional(&section, &format!("{}.intro", s.name)) {
            out.push_str(&format!("{intro}\n\n"));
        }
        out.push_str(&format!("```rust\n{}\n```\n\n", impl_block(s)));
        out.push_str(&methods_table(&section, s, lookup));
        out.push('\n');
    }
    if !module.functions.is_empty() {
        out.push_str(&format!("### {}\n\n", lookup.label("functions")));
        let signatures: Vec<&str> = module.functions.iter().map(|(_, s)| *s).collect();
        out.push_str(&format!("```rust\n{}\n```\n\n", signatures.join("\n\n")));
        let rows: Vec<Vec<String>> = module
            .functions
            .iter()
            .map(|(name, _)| vec![code(name), lookup.find(&section, &[format!("fn.{name}")])])
            .collect();
        out.push_str(&table(
            &[lookup.label("function"), lookup.label("description")],
            &rows,
        ));
        out.push('\n');
    }
    if let Some(example) = crate::demo_source::function_source(EXAMPLES, module.name) {
        out.push_str(&format!("{}\n\n", lookup.label("example")));
        out.push_str(&format!("```rust\n{example}\n```\n\n"));
    }
    // Plain data, such as what `show` returns.
    for s in structs
        .iter()
        .filter(|s| matches!(kind(s), Some(Kind::Data)))
    {
        out.push_str(&format!("### `{}`\n\n", s.name));
        if let Some(intro) = lookup.optional(&section, &format!("{}.intro", s.name)) {
            out.push_str(&format!("{intro}\n\n"));
        }
        out.push_str(&fields_table(&section, s, lookup));
        out.push('\n');
        if !s.methods.is_empty() {
            out.push_str(&format!("```rust\n{}\n```\n\n", impl_block(s)));
            out.push_str(&methods_table(&section, s, lookup));
            out.push('\n');
        }
    }

    // Each style: how to build it from the theme, then its fields.
    let styles: Vec<&Struct> = structs
        .iter()
        .copied()
        .filter(|s| matches!(kind(s), Some(Kind::Style)))
        .collect();
    if !styles.is_empty() {
        out.push_str(&format!("## {}\n\n", lookup.label("style")));
        out.push_str(&format!("{}\n\n", lookup.label("style_intro")));
        for s in styles {
            out.push_str(&format!("### `{}`\n\n", s.name));
            let builder = structs
                .iter()
                .find(|b| b.name.strip_suffix("Builder") == Some(s.name));
            if !s.methods.is_empty() {
                let mut block = impl_block(s);
                if let Some(b) = builder {
                    block = format!("{block}\n\n{}", impl_block(b));
                }
                out.push_str(&format!("```rust\n{block}\n```\n\n"));
                let mut with_builder = vec![s];
                with_builder.extend(builder.copied());
                out.push_str(&methods_table_of(&section, &with_builder, lookup));
                out.push('\n');
            }
            if !s.fields.is_empty() {
                out.push_str(&fields_table(&section, s, lookup));
                out.push('\n');
            }
        }
    }
    // What a screen reader hears, which keys it takes, and where its name comes from.
    out.push_str(&format!("## {}\n\n", lookup.label("accessibility")));
    for part in ["role", "keyboard", "name"] {
        let text = lookup.find(&section, &[format!("a11y.{part}")]);
        let lead = lookup.label(&format!("a11y.{part}"));
        out.push_str(&format!("- **{lead}** {text}\n"));
    }
    out.push('\n');
    out
}

/// The methods of `s` and what each does.
fn methods_table(section: &str, s: &Struct, lookup: &mut Lookup) -> String {
    methods_table_of(section, &[s], lookup)
}

/// The methods of each of `structs`, in one table.
fn methods_table_of(section: &str, structs: &[&Struct], lookup: &mut Lookup) -> String {
    let rows: Vec<Vec<String>> = structs
        .iter()
        .flat_map(|s| s.methods.iter().map(move |m| (*s, m)))
        .map(|(s, (name, _))| {
            let mut keys = vec![format!("{}.{name}", s.name)];
            if s.name.ends_with("StyleBuilder") {
                // A style builder's setters, such as `variant`, are not the fields
                // of the same name.
                keys.push(format!("builder.{name}"));
            } else {
                keys.push((*name).to_owned());
            }
            let description = lookup.find(section, &keys);
            vec![code(name), description]
        })
        .collect();
    table(
        &[lookup.label("method"), lookup.label("description")],
        &rows,
    )
}

/// The fields of `s`: name, type and description.
fn fields_table(section: &str, s: &Struct, lookup: &mut Lookup) -> String {
    let rows: Vec<Vec<String>> = s
        .fields
        .iter()
        .map(|(name, ty)| {
            let description =
                lookup.find(section, &[format!("{}.{name}", s.name), (*name).to_owned()]);
            vec![code(name), code(&type_name(ty)), description]
        })
        .collect();
    table(
        &[
            lookup.label("field"),
            lookup.label("type"),
            lookup.label("description"),
        ],
        &rows,
    )
}

// ---------------------------------------------------------------------------------
// ECML tags

fn attrs(tag: &str, heading: Option<&str>, lookup: &mut Lookup) -> Result<String, String> {
    use egui_component::ecml;
    let list = ecml::tag_attributes(tag).ok_or(format!("no built-in tag `{tag}`"))?;
    let section = format!("ecml {tag}");
    // Each attribute once, in order, with whether it takes a literal and a `:` form.
    let mut names: Vec<(String, bool, bool)> = vec![];
    for raw in list {
        let (name, colon) = match raw.strip_prefix(':') {
            Some(name) => (name, true),
            None => (*raw, false),
        };
        match names.iter_mut().find(|(n, ..)| n == name) {
            Some(entry) if colon => entry.2 = true,
            Some(entry) => entry.1 = true,
            None => names.push((name.to_owned(), !colon, colon)),
        }
    }
    let (mut basic, mut binding, mut events) = (vec![], vec![], vec![]);
    for (name, literal, colon) in &names {
        let value = lookup.find(&section, std::slice::from_ref(name));
        let mut parts = value.splitn(3, " | ");
        let (values, default, description) = (
            parts.next().unwrap_or(""),
            parts.next().unwrap_or(""),
            parts.next().unwrap_or(""),
        );
        let or_dash = |s: &str| {
            if s.is_empty() {
                "—".to_owned()
            } else {
                s.to_owned()
            }
        };
        if name.starts_with('@') {
            events.push(vec![code(name), or_dash(values)]);
        } else if name.starts_with("e-") {
            // A binding is `type | description`.
            binding.push(vec![code(name), or_dash(values), or_dash(default)]);
        } else {
            let shown = if *literal {
                name.clone()
            } else {
                format!(":{name}")
            };
            let mut description = or_dash(description);
            if *literal && !colon {
                description.push(' ');
                description.push_str(&lookup.label("literal_only"));
            }
            basic.push(vec![
                code(&shown),
                or_dash(values),
                or_dash(default),
                description,
            ]);
        }
    }
    let style = ecml::style_fields(tag);

    let mut out = String::new();
    // A second table on a page, such as `<choice>`'s, has its own heading and leaves
    // the note on shared attributes to the first.
    match heading {
        Some(heading) => out.push_str(&format!("## {heading}\n\n")),
        None => {
            out.push_str(&format!("## {}\n\n", lookup.label("attributes")));
            out.push_str(&format!("{}\n\n", lookup.label("attributes_intro")));
        }
    }
    if let Some(intro) = lookup.optional(&section, "intro") {
        out.push_str(&format!("{intro}\n\n"));
    }
    if !basic.is_empty() {
        out.push_str(&format!("### {}\n\n", lookup.label("basic")));
        out.push_str(&table(
            &[
                lookup.label("attribute"),
                lookup.label("values"),
                lookup.label("default"),
                lookup.label("description"),
            ],
            &basic,
        ));
        out.push('\n');
    }
    if !binding.is_empty() {
        out.push_str(&format!("### {}\n\n", lookup.label("binding")));
        out.push_str(&table(
            &[
                lookup.label("attribute"),
                lookup.label("type"),
                lookup.label("description"),
            ],
            &binding,
        ));
        out.push('\n');
    }
    if !events.is_empty() {
        out.push_str(&format!("### {}\n\n", lookup.label("events")));
        out.push_str(&table(
            &[lookup.label("event"), lookup.label("when")],
            &events,
        ));
        out.push('\n');
    }
    if !style.is_empty() {
        out.push_str(&format!("### {}\n\n", lookup.label("style_fields")));
        out.push_str(&format!("{}\n\n", lookup.label("style_fields_intro")));
        let mut rows: Vec<Vec<String>> = vec![];
        let mut i = 0;
        while i < style.len() {
            let (name, kind) = style[i];
            // A whole corner radius or margin, then its parts, make one row.
            let mut parts = vec![];
            while let Some((part, _)) = style.get(i + 1 + parts.len())
                && matches!(kind, "u8" | "i8")
                && let Some(p) = part.strip_prefix(name).and_then(|p| p.strip_prefix('.'))
            {
                parts.push(format!("`.{p}`"));
            }
            let mut shown = code(name);
            if !parts.is_empty() {
                shown.push_str(&format!(" ({})", parts.join(" ")));
            }
            rows.push(vec![shown, lookup.label(&format!("kind.{kind}"))]);
            i += 1 + parts.len();
        }
        out.push_str(&table(
            &[lookup.label("field"), lookup.label("type")],
            &rows,
        ));
        out.push('\n');
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every component page and ECML page written out in every language, with each
    /// description it needs, and none the files hold that no page uses.
    #[test]
    fn every_description_is_written_and_used() {
        let mut problems = vec![];
        for (locale, _) in TEXT_FILES {
            let mut used = vec![];
            let mut pages = String::new();
            for module in API.iter().filter(|m| has_page(m.name)) {
                pages.push_str(&format!("<x-api of=\"{}\" />\n", module.name));
            }
            for tag in ECML_TAGS {
                pages.push_str(&format!("<x-attrs of=\"{tag}\" />\n"));
            }
            let (_, lookup) = expand_noting(&pages, locale).unwrap();
            problems.extend(
                lookup
                    .missing
                    .iter()
                    .map(|m| format!("{locale}: missing {m}")),
            );
            used.extend(lookup.used);
            for (section, keys) in &TEXTS[locale].sections {
                for key in keys.keys() {
                    if !used.iter().any(|(s, k)| s == section && k == key) {
                        problems.push(format!("{locale}: unused [{section}] {key}"));
                    }
                }
            }
        }
        problems.sort();
        problems.dedup();
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    /// The modules with a page of their own.
    fn has_page(module: &str) -> bool {
        !matches!(
            module,
            "a11y_tests"
                | "activation"
                | "content"
                | "focus"
                | "menu_nav"
                | "mod"
                | "modal"
                | "modal_focus"
                | "request"
                | "utils"
        )
    }

    /// The tags an ECML page lists.
    const ECML_TAGS: &[&str] = &[
        "layout",
        "frame",
        "card",
        "scroll_area",
        "virtual_list",
        "separator",
        "text",
        "button",
        "badge",
        "icon_button",
        "icon",
        "link",
        "avatar",
        "progress",
        "segmented_control",
        "choice",
        "navigation",
        "nav_item",
        "select",
        "slider",
        "text_edit",
        "switch",
        "checkbox",
        "form",
        "field",
        "tooltip",
        "dialog",
        "drawer",
    ];
}
