//! The documentation pages: Markdown files with ECML under `content/{locale}/`, each
//! loaded into an `ecml::View` the first time it is shown.
//!
//! Elements are drawn by the components in `content/elements/`: headings with an anchor,
//! code blocks with a Copy button, block quotes as callouts. Those components see only
//! what they import, so the Rust widgets they need come from the `gallery` package in
//! `ui/`. Pages show live demos with `<x-demo of="Component::Button" />`, and pick
//! one of a component's examples with `example="sizes"`. ECML pages show an editable
//! template with `<x-ecml of="button" />`, and Packages pages show a Rust file with
//! `<x-package of="dnd" />`.
use crate::{catalog, i18n::Locale};
use eframe::egui::{self, vec2};
use egui_component::{
    components::{
        button::{Button, ButtonStyle},
        text::{Text, TextStyle},
    },
    ecml::{self, Package, Sources, View},
    font::FontWeight,
    icon::lucide,
    markdown::{self, ElementKind},
    theme::ButtonVariant,
};
use std::{collections::HashMap, sync::LazyLock};

/// The pages' folder: embedded in release and Web builds, read from disk and reloaded
/// in native debug builds.
static CONTENT: LazyLock<Sources> = LazyLock::new(|| ecml::sources!("content"));

/// A component with a page, `content/{locale}/components/{slug}.md`. Pages name it in
/// `<x-demo of="Component::Button" />`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, ecml::Enum)]
pub enum Component {
    Accordion,
    Animation,
    Avatar,
    Badge,
    Button,
    Calendar,
    Card,
    Checkbox,
    Code,
    ColorPicker,
    DatePicker,
    Dialog,
    Divider,
    Drawer,
    Field,
    Font,
    Form,
    Icon,
    IconButton,
    IconMenuButton,
    Link,
    MenuButton,
    Navigation,
    PathAnimation,
    Progress,
    ScrollArea,
    SegmentedControl,
    Select,
    Separator,
    Slider,
    Switch,
    Text,
    TextEdit,
    Toast,
    Tooltip,
    VirtualList,
    Window,
}
impl Component {
    pub const ALL: &'static [Self] = &[
        Self::Accordion,
        Self::Animation,
        Self::Avatar,
        Self::Badge,
        Self::Button,
        Self::Calendar,
        Self::Card,
        Self::Checkbox,
        Self::Code,
        Self::ColorPicker,
        Self::DatePicker,
        Self::Dialog,
        Self::Divider,
        Self::Drawer,
        Self::Field,
        Self::Font,
        Self::Form,
        Self::Icon,
        Self::IconButton,
        Self::IconMenuButton,
        Self::Link,
        Self::MenuButton,
        Self::Navigation,
        Self::PathAnimation,
        Self::Progress,
        Self::ScrollArea,
        Self::SegmentedControl,
        Self::Select,
        Self::Separator,
        Self::Slider,
        Self::Switch,
        Self::Text,
        Self::TextEdit,
        Self::Toast,
        Self::Tooltip,
        Self::VirtualList,
        Self::Window,
    ];
    pub fn slug(self) -> &'static str {
        match self {
            Self::Accordion => "accordion",
            Self::Animation => "animation",
            Self::Avatar => "avatar",
            Self::Badge => "badge",
            Self::Button => "button",
            Self::Calendar => "calendar",
            Self::Card => "card",
            Self::Checkbox => "checkbox",
            Self::Code => "code",
            Self::ColorPicker => "color-picker",
            Self::DatePicker => "date-picker",
            Self::Dialog => "dialog",
            Self::Divider => "divider",
            Self::Drawer => "drawer",
            Self::Field => "field",
            Self::Font => "font",
            Self::Form => "form",
            Self::Icon => "icon",
            Self::IconButton => "icon-button",
            Self::IconMenuButton => "icon-menu-button",
            Self::Link => "link",
            Self::MenuButton => "menu-button",
            Self::Navigation => "navigation",
            Self::PathAnimation => "path-animation",
            Self::Progress => "progress",
            Self::ScrollArea => "scroll-area",
            Self::SegmentedControl => "segmented-control",
            Self::Select => "select",
            Self::Separator => "separator",
            Self::Slider => "slider",
            Self::Switch => "switch",
            Self::Text => "text",
            Self::TextEdit => "text-edit",
            Self::Toast => "toast",
            Self::Tooltip => "tooltip",
            Self::VirtualList => "virtual-list",
            Self::Window => "window",
        }
    }
    pub fn group(self) -> Group {
        match self {
            Self::Button
            | Self::IconButton
            | Self::IconMenuButton
            | Self::Link
            | Self::MenuButton => Group::Actions,
            Self::Calendar
            | Self::Checkbox
            | Self::ColorPicker
            | Self::DatePicker
            | Self::Field
            | Self::SegmentedControl
            | Self::Select
            | Self::Slider
            | Self::Switch
            | Self::TextEdit => Group::Inputs,
            Self::Accordion
            | Self::Card
            | Self::Divider
            | Self::Navigation
            | Self::ScrollArea
            | Self::Separator
            | Self::VirtualList => Group::Layout,
            Self::Avatar | Self::Badge | Self::Code | Self::Icon | Self::Progress | Self::Text => {
                Group::Content
            }
            Self::Dialog | Self::Drawer | Self::Tooltip | Self::Window => Group::Overlays,
            Self::Animation | Self::Font | Self::Form | Self::PathAnimation | Self::Toast => {
                Group::System
            }
        }
    }
}

/// The sidebar's sections of components.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Actions,
    Inputs,
    Layout,
    Content,
    Overlays,
    System,
}
impl Group {
    pub const ALL: &'static [Self] = &[
        Self::Actions,
        Self::Inputs,
        Self::Layout,
        Self::Content,
        Self::Overlays,
        Self::System,
    ];
    /// The key of its label.
    pub fn key(self) -> &'static str {
        match self {
            Self::Actions => "group:actions",
            Self::Inputs => "group:inputs",
            Self::Layout => "group:layout",
            Self::Content => "group:content",
            Self::Overlays => "group:overlays",
            Self::System => "group:system",
        }
    }
}

/// A part of the site with its own sidebar: its pages are under
/// `content/{locale}/{dir}/` and at `/{locale}/{dir}/{slug}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Section {
    Docs,
    Components,
    Ecml,
    Packages,
}
impl Section {
    pub const ALL: [Self; 4] = [Self::Docs, Self::Components, Self::Ecml, Self::Packages];
    pub fn dir(self) -> &'static str {
        match self {
            Self::Docs => "docs",
            Self::Components => "components",
            Self::Ecml => "ecml",
            Self::Packages => "packages",
        }
    }
    /// The key of its name in the header.
    pub fn key(self) -> &'static str {
        match self {
            Self::Docs => "nav:docs",
            Self::Components => "nav:components",
            Self::Ecml => "nav:ecml",
            Self::Packages => "nav:packages",
        }
    }
    /// The pages listed in [`catalog`], for the sections whose order is set by hand.
    fn entries(self) -> &'static [catalog::Entry] {
        match self {
            Self::Docs => catalog::DOCS,
            Self::Ecml => catalog::ECML,
            Self::Packages => catalog::PACKAGES,
            Self::Components => &[],
        }
    }
    /// Its pages in reading order.
    pub fn docs(self) -> Vec<Doc> {
        match self {
            Self::Components => Component::ALL.iter().map(|c| Doc::Component(*c)).collect(),
            _ => (0..self.entries().len())
                .map(|i| Doc::Guide(self, i))
                .collect(),
        }
    }
    /// The first page, where the header's link goes: the top of the sidebar, which
    /// lists the pages by group.
    pub fn first(self) -> Doc {
        let docs = self.docs();
        self.groups()
            .first()
            .and_then(|group| docs.iter().find(|d| d.group() == *group))
            .copied()
            .unwrap_or(docs[0])
    }
    /// The keys of its sidebar groups' labels, in order.
    pub fn groups(self) -> Vec<&'static str> {
        match self {
            Self::Components => Group::ALL.iter().map(|g| g.key()).collect(),
            _ => {
                let mut groups: Vec<&'static str> = vec![];
                for doc in self.docs() {
                    if !groups.contains(&doc.group()) {
                        groups.push(doc.group());
                    }
                }
                groups
            }
        }
    }
}

/// A page with a sidebar: a component, or a page of another section.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Doc {
    /// A page of a section listed in [`catalog`], by its place there.
    Guide(Section, usize),
    Component(Component),
}
impl Doc {
    /// Every page, in each section's reading order.
    #[cfg(test)]
    pub fn all() -> Vec<Self> {
        Section::ALL.iter().flat_map(|s| s.docs()).collect()
    }
    pub fn section(self) -> Section {
        match self {
            Self::Guide(section, _) => section,
            Self::Component(_) => Section::Components,
        }
    }
    pub fn slug(self) -> &'static str {
        match self {
            Self::Guide(section, i) => section.entries()[i].slug,
            Self::Component(component) => component.slug(),
        }
    }
    /// The key of its sidebar group's label.
    pub fn group(self) -> &'static str {
        match self {
            Self::Guide(section, i) => section.entries()[i].group,
            Self::Component(component) => component.group().key(),
        }
    }
    /// The page in `section` called `slug`.
    pub fn find(section: Section, slug: &str) -> Option<Self> {
        section.docs().into_iter().find(|d| d.slug() == slug)
    }
    fn file(self, locale: Locale) -> String {
        format!(
            "{}/{}/{}.md",
            locale.code(),
            self.section().dir(),
            self.slug()
        )
    }
}

/// What the pages' bindings and widgets read.
pub struct DocState {
    pub locale: Locale,
}

/// The loaded pages, by language and page.
#[derive(Default)]
pub struct Pages {
    views: HashMap<(Locale, Doc), Result<View<DocState>, ecml::Error>>,
}
impl Pages {
    /// The page `doc` in `locale`, or in English if it has no translation.
    pub fn get(&mut self, locale: Locale, doc: Doc) -> &mut Result<View<DocState>, ecml::Error> {
        self.views
            .entry((locale, doc))
            .or_insert_with(|| load(locale, doc))
    }
    /// The title of a page, from its front matter; the slug until it loads.
    pub fn title(&mut self, locale: Locale, doc: Doc) -> String {
        match self.get(locale, doc) {
            Ok(view) => front_matter(view, "title").unwrap_or(doc.slug()).to_owned(),
            Err(_) => doc.slug().to_owned(),
        }
    }
}

/// A value of a loaded page's front matter.
pub fn front_matter<'v>(view: &'v View<DocState>, key: &str) -> Option<&'v str> {
    view.markdown()?.front_matter_value(key)
}

fn load(locale: Locale, doc: Doc) -> Result<View<DocState>, ecml::Error> {
    let source = CONTENT
        .get(&doc.file(locale))
        .or_else(|| CONTENT.get(&doc.file(Locale::En)))
        .ok_or_else(|| ecml::Error {
            file: doc.file(Locale::En),
            line: 1,
            column: 1,
            message: "no such page".into(),
        })?;
    builder()?.load_markdown(with_reference(source, locale)?)
}

/// `source` with its `<x-api>` and `<x-attrs>` tables written out, as an inline source.
fn with_reference(source: ecml::Source, locale: Locale) -> Result<ecml::Source, ecml::Error> {
    let (name, text, imports) = match source {
        ecml::Source::Inline {
            name,
            text,
            imports,
        } => (name, text, imports),
        #[cfg(not(target_arch = "wasm32"))]
        ecml::Source::File(path) => {
            let text = std::fs::read_to_string(&path).map_err(|e| ecml::Error {
                file: path.display().to_string(),
                line: 1,
                column: 1,
                message: e.to_string(),
            })?;
            if !crate::reference::has_tables(&text) {
                // Kept as a file, so it reloads after saves.
                return Ok(ecml::Source::File(path));
            }
            (path.display().to_string(), text, vec![])
        }
    };
    let text = crate::reference::expand(&text, locale.code()).map_err(|message| ecml::Error {
        file: name.clone(),
        line: 1,
        column: 1,
        message,
    })?;
    let mut source = ecml::Source::inline(name, text);
    for (import, text) in imports {
        source = source.with_import(import, text);
    }
    Ok(source)
}

fn element(path: &str) -> Result<ecml::Source, ecml::Error> {
    CONTENT.get(path).ok_or_else(|| ecml::Error {
        file: path.into(),
        line: 1,
        column: 1,
        message: "missing element component".into(),
    })
}

/// What every page sees.
fn builder() -> Result<ecml::Builder<DocState>, ecml::Error> {
    Ok(View::<DocState>::builder()
        .enum_type::<Component>()
        .package(package())
        .widget("demo", |w| {
            w.prop::<Component>("of")
                .prop::<Option<String>>("example")
                .show(|ui, cx| {
                    let of = cx.prop::<Component>("of");
                    let example = cx.prop::<Option<String>>("example");
                    let locale = cx.state().locale;
                    let theme = egui_component::theme::current(ui);
                    crate::demos::show(ui, &theme, locale, of, example.as_deref(), cx.id())
                })
        })
        .widget("ecml", |w| {
            w.prop::<String>("of").show(|ui, cx| {
                let of = cx.prop::<String>("of");
                let locale = cx.state().locale;
                let theme = egui_component::theme::current(ui);
                crate::ecml_demos::show(ui, &theme, locale, &of, cx.id())
            })
        })
        .widget("package", |w| {
            w.prop::<String>("of").show(|ui, cx| {
                let of = cx.prop::<String>("of");
                let locale = cx.state().locale;
                let theme = egui_component::theme::current(ui);
                crate::package_demos::show(ui, &theme, locale, &of, cx.id())
            })
        })
        // One or two buttons that go to other pages, as `[label](href)` links do.
        .widget("actions", |w| {
            w.prop::<String>("primary")
                .prop::<String>("primary_href")
                .prop::<Option<String>>("secondary")
                .prop::<Option<String>>("secondary_href")
                .show(|ui, cx| {
                    let mut buttons = vec![(
                        cx.prop::<String>("primary"),
                        cx.prop::<String>("primary_href"),
                        true,
                    )];
                    if let (Some(label), Some(href)) = (
                        cx.prop::<Option<String>>("secondary"),
                        cx.prop::<Option<String>>("secondary_href"),
                    ) {
                        buttons.push((label, href, false));
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        for (label, href, primary) in buttons {
                            let variant = if primary {
                                ButtonVariant::Solid
                            } else {
                                ButtonVariant::Outline
                            };
                            let style = ButtonStyle::builder().variant(variant).build(ui);
                            let mut button = Button::new(label).style(style);
                            if primary {
                                button = button.icon_right(lucide::ARROW_RIGHT);
                            }
                            if ui.add(button).clicked() {
                                ui.ctx().data_mut(|d| d.insert_temp(action_id(), href));
                            }
                        }
                    })
                    .response
                })
        })
        // Links are routed by the app; `#slug` links still scroll.
        .markdown_options(markdown::Options {
            open_urls: None,
            ..Default::default()
        })
        .markdown_element(ElementKind::Heading, element("elements/heading.ecml")?)
        .markdown_element(ElementKind::CodeBlock, element("elements/code_block.ecml")?)
        .markdown_element(ElementKind::BlockQuote, element("elements/callout.ecml")?)
        .error_window(false))
}

/// Where each heading's anchor was drawn on the last frame, in screen space, for the
/// outline's current section.
fn headings_id() -> egui::Id {
    egui::Id::unique("gallery-heading-tops")
}
/// The heading whose anchor was clicked, for the app to scroll to.
fn jump_id() -> egui::Id {
    egui::Id::unique("gallery-heading-jump")
}

/// The top of each heading drawn on the last frame, by slug.
pub fn heading_tops(ctx: &egui::Context) -> HashMap<String, f32> {
    ctx.data(|d| d.get_temp(headings_id())).unwrap_or_default()
}
fn action_id() -> egui::Id {
    egui::Id::unique("gallery-action-link")
}
/// The link of the `<x-actions>` button clicked since the last call.
pub fn take_action(ctx: &egui::Context) -> Option<String> {
    ctx.data_mut(|d| d.remove_temp(action_id()))
}
/// The heading whose anchor was clicked since the last call.
pub fn take_jump(ctx: &egui::Context) -> Option<String> {
    ctx.data_mut(|d| d.remove_temp(jump_id()))
}

/// The ECML files under `ui/` and the widgets they wrap, for the element components.
fn package() -> Package<DocState> {
    let package: Package<DocState> = ecml::package!("ui");
    package
        .widget("heading", |w| {
            w.prop::<String>("slug")
                .prop::<u8>("level")
                .slots(["default"])
                .show(|ui, cx| {
                    let slug = cx.prop::<String>("slug");
                    if cx.prop::<u8>("level") < 2 {
                        return cx.slot("default", ui);
                    }
                    let theme = egui_component::theme::current(ui);
                    let (fg, subtle, ring) = (
                        theme.colors.fg.base,
                        theme.colors.fg.subtle,
                        theme.focus_ring.stroke(),
                    );
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let text = cx.slot("default", ui).rect;
                        heading_link(ui, &slug, text, fg, subtle, ring);
                    })
                    .response
                })
        })
        .widget("code", |w| {
            w.prop::<Option<String>>("lang")
                .prop::<String>("code")
                .show(|ui, cx| {
                    let lang = cx.prop::<Option<String>>("lang");
                    let code = cx.prop::<String>("code");
                    let locale = cx.state().locale;
                    let theme = egui_component::theme::current(ui);
                    crate::shell::code_card(ui, &theme, locale, lang.as_deref(), &code, cx.id())
                })
        })
        .widget("alert_title", |w| {
            w.prop::<String>("name").show(|ui, cx| {
                let name = cx.prop::<String>("name");
                let theme = egui_component::theme::current(ui);
                let color = match name.as_str() {
                    "warning" | "caution" => theme.colors.orange.l6,
                    _ => theme.colors.primary.l6,
                };
                let mut style = TextStyle {
                    color,
                    ..TextStyle::builder().build(ui)
                };
                style.font.weight = FontWeight::SemiBold;
                ui.add(
                    Text::new(cx.state().locale.text(&format!("alert:{name}")))
                        .style(style)
                        .selectable(false),
                )
            })
        })
}

/// A level 2 or deeper heading as a link to itself: pointing at it underlines its
/// text and shows a "#" after it, and a click scrolls to it. Records where the
/// heading is, for the outline.
fn heading_link(
    ui: &mut egui::Ui,
    slug: &str,
    text: egui::Rect,
    fg: egui::Color32,
    subtle: egui::Color32,
    ring: egui::Stroke,
) {
    let size = (text.height() * 0.62).clamp(14.0, 22.0);
    let font = egui::FontId::new(
        size,
        egui_component::font::egui_family(ui.ctx(), None, FontWeight::SemiBold, false),
    );
    let hash = ui.painter().layout_no_wrap("#".into(), font, subtle);
    let (hash_rect, hash_response) = ui.allocate_exact_size(
        vec2(hash.size().x + 4.0, text.height()),
        egui::Sense::click(),
    );
    let id = ui.scope_id().with(("heading-link", slug));
    let text_response = ui.interact(text, id, egui::Sense::click());
    let row = text.union(hash_rect);
    let pointed = ui.rect_contains_pointer(row);
    let focused = hash_response.has_focus();
    if pointed {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        let y = text.bottom() - 2.0;
        ui.painter()
            .hline(text.x_range(), y, egui::Stroke::new(1.5, fg));
    }
    if pointed || focused {
        let at = egui::pos2(
            hash_rect.left() + 2.0,
            hash_rect.center().y - hash.size().y / 2.0,
        );
        ui.painter().galley(at, hash, subtle);
    }
    if focused {
        ui.painter().rect_stroke(
            hash_rect.expand(2.0),
            egui::CornerRadius::same(4),
            ring,
            egui::StrokeKind::Outside,
        );
    }
    hash_response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, "Link to this section"));
    ui.ctx().data_mut(|d| {
        d.get_temp_mut_or_default::<HashMap<String, f32>>(headings_id())
            .insert(slug.to_owned(), row.top());
    });
    if hash_response.clicked() || text_response.clicked() {
        ui.ctx()
            .data_mut(|d| d.insert_temp(jump_id(), slug.to_owned()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The header opens the page at the top of the sidebar, not the first by name.
    #[test]
    fn the_header_opens_the_first_page_in_the_sidebar() {
        assert_eq!(
            Section::Components.first(),
            Doc::Component(Component::Button)
        );
        assert_eq!(Section::Docs.first(), Doc::Guide(Section::Docs, 0));
        assert_eq!(Section::Ecml.first(), Doc::Guide(Section::Ecml, 0));
        assert_eq!(Section::Packages.first(), Doc::Guide(Section::Packages, 0));
    }

    /// Every page loads in every language with the gallery's builder, so ECML errors,
    /// imports, `file=` paths and missing front matter fail here, not on the site.
    #[test]
    fn every_page_loads_in_every_language() {
        for locale in Locale::ALL {
            for doc in Doc::all() {
                let file = doc.file(locale);
                assert!(CONTENT.get(&file).is_some(), "{file} is missing");
                let view = load(locale, doc).unwrap_or_else(|e| panic!("{e}"));
                for key in ["title", "description"] {
                    assert!(front_matter(&view, key).is_some(), "{file} has no {key}");
                }
            }
        }
    }

    /// Every Markdown file under a language folder is a page the gallery routes to.
    #[test]
    fn every_markdown_file_is_a_page() {
        for path in CONTENT.paths() {
            if path.ends_with(".md") {
                let known = Locale::ALL
                    .iter()
                    .any(|locale| Doc::all().iter().any(|d| d.file(*locale) == path));
                assert!(known, "{path} is not a gallery page");
            }
        }
    }
}
