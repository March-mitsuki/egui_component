//! The documentation pages: Markdown files with ECML under `content/{locale}/`, each
//! loaded into an `ecml::View` the first time it is shown.
//!
//! Elements are drawn by the components in `content/elements/`: headings with an anchor,
//! code blocks with a Copy button, block quotes as callouts. Those components see only
//! what they import, so the Rust widgets they need come from the `gallery` package in
//! `ui/`. Pages show live demos with `<x-demo of="Component::Button" />`.
use crate::i18n::Locale;
use eframe::egui;
use egui_component::{
    components::{button, text},
    ecml::{self, Package, Sources, View},
    font::weight::FontWeight,
    icon::lucide,
    markdown::{self, ElementKind},
};
use std::{collections::HashMap, sync::LazyLock};

/// The pages' folder: embedded in release and Web builds, read from disk and reloaded
/// in native debug builds.
static CONTENT: LazyLock<Sources> = LazyLock::new(|| ecml::sources!("content"));

/// A component with a page, `content/{locale}/components/{slug}.md`. Pages name it in
/// `<x-demo of="Component::Button" />`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, ecml::Enum)]
pub enum Component {
    Button,
}
impl Component {
    pub const ALL: &'static [Self] = &[Self::Button];
    pub fn slug(self) -> &'static str {
        match self {
            Self::Button => "button",
        }
    }
    pub fn group(self) -> Group {
        match self {
            Self::Button => Group::Actions,
        }
    }
    fn file(self, locale: Locale) -> String {
        format!("{}/components/{}.md", locale.code(), self.slug())
    }
}

/// The sidebar's sections of components.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Actions,
}
impl Group {
    pub const ALL: &'static [Self] = &[Self::Actions];
    pub fn label(self, locale: Locale) -> &'static str {
        locale.text(match self {
            Self::Actions => "group:actions",
        })
    }
}

/// What the pages' bindings and widgets read.
pub struct DocState {
    pub locale: Locale,
}

/// The loaded pages, by language and component.
#[derive(Default)]
pub struct Pages {
    views: HashMap<(Locale, Component), Result<View<DocState>, ecml::Error>>,
}
impl Pages {
    /// The page of `component` in `locale`, or in English if it has no translation.
    pub fn get(
        &mut self,
        locale: Locale,
        component: Component,
    ) -> &mut Result<View<DocState>, ecml::Error> {
        self.views
            .entry((locale, component))
            .or_insert_with(|| load(locale, component))
    }
    /// The title of a page, from its front matter; the slug until it loads.
    pub fn title(&mut self, locale: Locale, component: Component) -> String {
        match self.get(locale, component) {
            Ok(view) => front_matter(view, "title")
                .unwrap_or(component.slug())
                .to_owned(),
            Err(_) => component.slug().to_owned(),
        }
    }
}

/// A value of a loaded page's front matter.
pub fn front_matter<'v>(view: &'v View<DocState>, key: &str) -> Option<&'v str> {
    view.markdown()?.front_matter_value(key)
}

fn load(locale: Locale, component: Component) -> Result<View<DocState>, ecml::Error> {
    let source = CONTENT
        .get(&component.file(locale))
        .or_else(|| CONTENT.get(&component.file(Locale::En)))
        .ok_or_else(|| ecml::Error {
            file: component.file(Locale::En),
            line: 1,
            column: 1,
            message: "no such page".into(),
        })?;
    builder()?.load_markdown(source)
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
            w.prop::<Component>("of").show(|ui, cx| {
                let of = cx.prop::<Component>("of");
                crate::demos::show(ui, cx.theme(), cx.state().locale, of, cx.id())
            })
        })
        // Links are routed by the app; `#slug` links still scroll.
        .markdown_options(markdown::Options::default().open_urls(None))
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
/// The heading whose anchor was clicked since the last call.
pub fn take_jump(ctx: &egui::Context) -> Option<String> {
    ctx.data_mut(|d| d.remove_temp(jump_id()))
}

/// The ECML files under `ui/` and the widgets they wrap, for the element components.
fn package() -> Package<DocState> {
    let package: Package<DocState> = ecml::package!("ui");
    package
        .widget("anchor", |w| {
            w.prop::<String>("slug").show(|ui, cx| {
                let slug = cx.prop::<String>("slug");
                let theme = cx.theme();
                let response = button::render(
                    ui,
                    "",
                    button::Style::new_ghost_sm(theme)
                        .icon_left(button::ButtonIcon::Some(lucide::HASH)),
                    button::Options::default().aria_label("Link to this section"),
                );
                let top = response.rect.top();
                ui.ctx().data_mut(|d| {
                    d.get_temp_mut_or_default::<HashMap<String, f32>>(headings_id())
                        .insert(slug.clone(), top);
                });
                if response.clicked() {
                    ui.ctx().data_mut(|d| d.insert_temp(jump_id(), slug));
                }
                response
            })
        })
        .widget("code", |w| {
            w.prop::<Option<String>>("lang")
                .prop::<String>("code")
                .show(|ui, cx| {
                    let lang = cx.prop::<Option<String>>("lang");
                    let code = cx.prop::<String>("code");
                    let locale = cx.state().locale;
                    crate::shell::code_card(ui, cx.theme(), locale, lang.as_deref(), &code, cx.id())
                })
        })
        .widget("alert_title", |w| {
            w.prop::<String>("name").show(|ui, cx| {
                let name = cx.prop::<String>("name");
                let theme = cx.theme();
                let color = match name.as_str() {
                    "warning" | "caution" => theme.colors.orange.l6,
                    _ => theme.colors.primary.l6,
                };
                text::render(
                    ui,
                    cx.state().locale.text(&format!("alert:{name}")),
                    text::Style::new(theme)
                        .font_weight(FontWeight::SemiBold)
                        .color(color),
                    text::Options::default().selectable(false),
                )
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every page loads in every language with the gallery's builder, so ECML errors,
    /// imports, `file=` paths and missing front matter fail here, not on the site.
    #[test]
    fn every_page_loads_in_every_language() {
        for locale in Locale::ALL {
            for component in Component::ALL {
                let file = component.file(locale);
                assert!(CONTENT.get(&file).is_some(), "{file} is missing");
                let view = load(locale, *component).unwrap_or_else(|e| panic!("{e}"));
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
                    .any(|locale| Component::ALL.iter().any(|c| c.file(*locale) == path));
                assert!(known, "{path} is not a gallery page");
            }
        }
    }
}
