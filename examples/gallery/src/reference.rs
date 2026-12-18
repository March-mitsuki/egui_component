//! The reference tables on the pages, written out as Markdown before a page loads.
//!
//! `<x-api of="switch" />` on a component page becomes its API, Style and Options
//! sections: the module's public functions with their parameters, a minimal example
//! from `api_examples.rs`, and the fields of its `Style`, `Options` and other public
//! structs. The build script reads names, types and signatures from the library's
//! source, and `Options` defaults come from `Options::default()`, so only the
//! descriptions are written by hand, in `reference/{locale}.txt`.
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
    /// Name and type of each public field.
    pub fields: &'static [(&'static str, &'static str)],
    /// The public functions of its `impl` blocks.
    pub methods: &'static [&'static str],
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

/// Whether `markdown` has an `<x-api>` or `<x-attrs>` to write out.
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

/// The `name: type` parameters of a signature, `mut` dropped.
fn parameters(signature: &str) -> Vec<(String, String)> {
    let Some(open) = signature.find('(') else {
        return vec![];
    };
    let mut depth = 0;
    let mut params = vec![];
    let mut current = String::new();
    for c in signature[open + 1..].chars() {
        match c {
            '(' | '[' | '<' => depth += 1,
            ')' | ']' | '>' if depth > 0 => depth -= 1,
            ')' if depth == 0 => break,
            _ => {}
        }
        if c == ',' && depth == 0 {
            params.push(std::mem::take(&mut current));
        } else {
            current.push(c);
        }
    }
    params.push(current);
    params
        .into_iter()
        .filter_map(|p| {
            let p = p.split_whitespace().collect::<Vec<_>>().join(" ");
            // `->` in a closure's type must not split the pattern from it.
            let (name, ty) = split_param(&p)?;
            let name = name.trim().trim_start_matches("mut ").to_owned();
            Some((name, ty.trim().to_owned()))
        })
        .collect()
}

/// `name: type` at its first top-level colon, which a pattern like `[r, g]` may precede.
fn split_param(param: &str) -> Option<(&str, &str)> {
    let mut depth = 0;
    for (i, c) in param.char_indices() {
        match c {
            '[' | '(' => depth += 1,
            ']' | ')' => depth -= 1,
            ':' if depth == 0 && !param[i + 1..].starts_with(':') && !param[..i].ends_with(':') => {
                return Some((&param[..i], &param[i + 1..]));
            }
            _ => {}
        }
    }
    None
}

fn api(module: &Module, lookup: &mut Lookup) -> String {
    let section = format!("rust {}", module.name);
    let mut out = String::new();

    // API: signatures, what each function is for, render's parameters, an example.
    out.push_str(&format!("## {}\n\n", lookup.label("api")));
    if !module.functions.is_empty() {
        let signatures: Vec<&str> = module.functions.iter().map(|(_, s)| *s).collect();
        out.push_str(&format!("```rust\n{}\n```\n\n", signatures.join("\n\n")));
    }
    if module.functions.len() > 1 {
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
    // The parameters of `render`, or of the module's only function.
    let main = module
        .functions
        .iter()
        .find(|(name, _)| *name == "render")
        .or(match module.functions {
            [only] => Some(only),
            _ => None,
        });
    if let Some((name, signature)) = main {
        let rows: Vec<Vec<String>> = parameters(signature)
            .into_iter()
            .map(|(param, ty)| {
                let description = lookup.find(
                    &section,
                    &[format!("param.{name}.{param}"), format!("param.{param}")],
                );
                vec![code(&param), code(&ty), description]
            })
            .collect();
        out.push_str(&format!(
            "{}\n\n",
            lookup
                .label("parameters")
                .replace("{fn}", &format!("`{name}`"))
        ));
        out.push_str(&table(
            &[
                lookup.label("parameter"),
                lookup.label("type"),
                lookup.label("description"),
            ],
            &rows,
        ));
        out.push('\n');
    }
    if let Some(example) = crate::demo_source::function_source(EXAMPLES, module.name) {
        out.push_str(&format!("{}\n\n", lookup.label("example")));
        out.push_str(&format!("```rust\n{example}\n```\n\n"));
    }
    // Other public structs, such as a response or a state, under the API.
    for s in module
        .structs
        .iter()
        .filter(|s| !matches!(s.name, "Style" | "Options") && !s.fields.is_empty())
    {
        out.push_str(&format!("### `{}`\n\n", s.name));
        if let Some(intro) = lookup.optional(&section, &format!("{}.intro", s.name)) {
            out.push_str(&format!("{intro}\n\n"));
        }
        out.push_str(&fields_table(&section, s, None, lookup));
        out.push('\n');
    }

    if let Some(style) = module.structs.iter().find(|s| s.name == "Style") {
        out.push_str("## Style\n\n");
        // A preset whose `_color` twin exists is listed once, with a note on the twins.
        let names: Vec<&str> = style
            .methods
            .iter()
            .copied()
            .filter(|m| m.starts_with("new"))
            .collect();
        let twin = |m: &str| names.contains(&format!("{m}_color").as_str());
        let has_twins = names.iter().any(|m| twin(m));
        let presets: Vec<String> = names
            .iter()
            .filter(|m| !(has_twins && m.strip_suffix("_color").is_some_and(&twin)))
            .map(|m| format!("`{m}`"))
            .collect();
        if !presets.is_empty() {
            let mut line = lookup
                .label("presets")
                .replace("{presets}", &presets.join(" "));
            if has_twins {
                line.push(' ');
                let example = names.iter().find(|m| m.ends_with("_color")).unwrap_or(&"");
                line.push_str(
                    &lookup
                        .label("color_presets")
                        .replace("{example}", &format!("`{example}`")),
                );
            }
            out.push_str(&format!("{line}\n\n"));
        }
        if !style.fields.is_empty() {
            out.push_str(&fields_table(&section, style, None, lookup));
            out.push('\n');
        }
    }
    if let Some(options) = module.structs.iter().find(|s| s.name == "Options") {
        out.push_str("## Options\n\n");
        let defaults = options_defaults(module.name);
        out.push_str(&fields_table(&section, options, Some(&defaults), lookup));
        out.push('\n');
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

/// The fields of `s`: name, type, the default where `defaults` is given, description.
fn fields_table(
    section: &str,
    s: &Struct,
    defaults: Option<&HashMap<String, String>>,
    lookup: &mut Lookup,
) -> String {
    let rows: Vec<Vec<String>> = s
        .fields
        .iter()
        .map(|(name, ty)| {
            let description =
                lookup.find(section, &[format!("{}.{name}", s.name), (*name).to_owned()]);
            let mut row = vec![code(name), code(&type_name(ty))];
            if let Some(defaults) = defaults {
                let default = lookup
                    .optional(section, &format!("default.{}.{name}", s.name))
                    .or_else(|| defaults.get(*name).map(|d| code(&default_value(d, ty))))
                    .unwrap_or_else(|| "—".to_owned());
                row.push(default);
            }
            row.push(description);
            row
        })
        .collect();
    let mut headers = vec![lookup.label("field"), lookup.label("type")];
    if defaults.is_some() {
        headers.push(lookup.label("default"));
    }
    headers.push(lookup.label("description"));
    table(&headers, &rows)
}

/// A field's default as Rust: an enum variant gets its type's name, so `ButtonState`'s
/// `None` is not read as `Option`'s.
fn default_value(debug: &str, ty: &str) -> String {
    let ty = type_name(ty);
    // `Debug` texts that read wrong as Rust.
    if debug == "Sense { }" {
        return "Sense::hover()".to_owned();
    }
    if let (Some(inner), Some(inner_ty)) = (
        debug
            .strip_prefix("Some(")
            .and_then(|d| d.strip_suffix(')')),
        ty.strip_prefix("Option<").and_then(|t| t.strip_suffix('>')),
    ) {
        return format!("Some({})", default_value(inner, inner_ty));
    }
    if (ty.ends_with("Pos2") || ty.ends_with("Vec2"))
        && let Some(parts) = debug.strip_prefix('[').and_then(|d| d.strip_suffix(']'))
    {
        let call = if ty.ends_with("Pos2") { "pos2" } else { "vec2" };
        let parts: Vec<&str> = parts.split_whitespace().collect();
        return format!("{call}({})", parts.join(", "));
    }
    let plain = ty
        .chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == ':');
    let variant = debug.chars().all(|c| c.is_alphanumeric() || c == '_')
        && debug.starts_with(|c: char| c.is_uppercase());
    if plain && variant && !ty.starts_with("Option") {
        let short = ty.rsplit("::").next().unwrap_or(&ty);
        format!("{short}::{debug}")
    } else {
        debug.to_owned()
    }
}

/// Each field of the module's `Options::default()`, by its `Debug` text.
fn options_defaults(module: &str) -> HashMap<String, String> {
    use egui_component::components::*;
    let debug = match module {
        "accordion" => format!("{:?}", accordion::Options::default()),
        "avatar" => format!("{:?}", avatar::Options::default()),
        "badge" => format!("{:?}", badge::Options::default()),
        "button" => format!("{:?}", button::Options::default()),
        "checkbox" => format!("{:?}", checkbox::Options::default()),
        "code" => format!("{:?}", code::Options::default()),
        "dialog" => format!("{:?}", dialog::Options::default()),
        "drawer" => format!("{:?}", drawer::Options::default()),
        "icon" => format!("{:?}", icon::Options::default()),
        "icon_menu_button" => format!("{:?}", icon_menu_button::Options::default()),
        "link" => format!("{:?}", link::Options::default()),
        "menu_button" => format!("{:?}", menu_button::Options::default()),
        "navigation" => format!("{:?}", navigation::Options::default()),
        "progress" => format!("{:?}", progress::Options::default()),
        "scroll_area" => format!("{:?}", scroll_area::Options::default()),
        "segmented_control" => format!("{:?}", segmented_control::Options::default()),
        "select" => format!("{:?}", select::Options::default()),
        "slider" => format!("{:?}", slider::Options::default()),
        "switch" => format!("{:?}", switch::Options::default()),
        "text" => format!("{:?}", text::Options::default()),
        "text_edit" => format!("{:?}", text_edit::Options::default()),
        "tooltip" => format!("{:?}", tooltip::Options::default()),
        "virtual_list" => format!("{:?}", virtual_list::Options::default()),
        "window" => format!("{:?}", window::Options::default()),
        // These have fields that cannot be printed, such as callbacks, so their
        // defaults are listed here; a test checks they match the fields.
        _ => {
            return MANUAL_DEFAULTS
                .iter()
                .filter(|(m, ..)| *m == module)
                .map(|(_, field, value)| ((*field).to_owned(), (*value).to_owned()))
                .collect();
        }
    };
    debug_fields(&debug)
}

/// Module, field and default of the `Options` that have no `Debug`.
const MANUAL_DEFAULTS: &[(&str, &str, &str)] = &[
    ("calendar", "first_weekday", "Sunday"),
    ("calendar", "number_of_months", "1"),
    ("calendar", "fixed_weeks", "false"),
    ("calendar", "show_outside_days", "true"),
    ("calendar", "caption_layout", "Label"),
    ("calendar", "caption_order", "MonthYear"),
    ("calendar", "year_range", "None"),
    ("calendar", "min_date", "None"),
    ("calendar", "max_date", "None"),
    ("calendar", "is_date_disabled", "None"),
    ("calendar", "today", "None"),
    ("calendar", "labels", "None"),
    ("calendar", "disabled", "false"),
    ("color_picker", "alpha", "false"),
    ("color_picker", "disabled", "false"),
    ("color_picker", "error_message", "None"),
    ("color_picker", "aria_labels", "AriaLabels::default()"),
    ("date_picker", "calendar", "calendar::Options::default()"),
    ("date_picker", "placeholder", "\"Select date\""),
    ("date_picker", "format_selection", "None"),
    ("date_picker", "close_on_selection", "true"),
    ("date_picker", "disabled", "false"),
];

/// The top-level fields of a struct's `Debug` text, `Options { a: 1, b: Some("x") }`.
fn debug_fields(debug: &str) -> HashMap<String, String> {
    let Some(open) = debug.find('{') else {
        return HashMap::new();
    };
    let body = debug[open + 1..].trim_end().trim_end_matches('}');
    let mut fields = HashMap::new();
    let (mut depth, mut in_str, mut escaped) = (0, false, false);
    let mut current = String::new();
    let mut push = |current: &mut String| {
        if let Some((name, value)) = current.split_once(": ") {
            fields.insert(name.trim().to_owned(), value.trim().to_owned());
        }
        current.clear();
    };
    for c in body.chars() {
        if in_str {
            current.push(c);
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => in_str = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                push(&mut current);
                continue;
            }
            _ => {}
        }
        current.push(c);
    }
    push(&mut current);
    fields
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

    #[test]
    fn parameters_split_at_top_level_commas() {
        let params = parameters(
            "pub fn render<R>(\n    ui: &mut Ui,\n    body: impl FnOnce(&mut Ui, u8) -> R,\n    [r, g]: [u8; 2],\n    mut open: Option<&mut bool>,\n) -> R",
        );
        assert_eq!(
            params,
            [
                ("ui".into(), "&mut Ui".into()),
                ("body".into(), "impl FnOnce(&mut Ui, u8) -> R".into()),
                ("[r, g]".into(), "[u8; 2]".into()),
                ("open".into(), "Option<&mut bool>".into()),
            ]
        );
    }

    /// The listed defaults name each field of their `Options`, and a type with its
    /// own `Debug` is not listed.
    #[test]
    fn manual_defaults_cover_their_options() {
        for module in ["calendar", "color_picker", "date_picker"] {
            let options = API
                .iter()
                .find(|m| m.name == module)
                .and_then(|m| m.structs.iter().find(|s| s.name == "Options"))
                .unwrap();
            let listed: Vec<&str> = MANUAL_DEFAULTS
                .iter()
                .filter(|(m, ..)| *m == module)
                .map(|(_, field, _)| *field)
                .collect();
            let fields: Vec<&str> = options.fields.iter().map(|(name, _)| *name).collect();
            assert_eq!(listed, fields, "{module}");
        }
    }

    #[test]
    fn options_defaults_come_from_debug() {
        let defaults = options_defaults("button");
        assert_eq!(
            default_value(&defaults["state"], "ButtonState"),
            "ButtonState::None"
        );
        assert_eq!(defaults["aria_label"], "None");
    }
}
