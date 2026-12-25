//! The live ECML examples the ECML pages show with `<x-ecml of="button" />`: the
//! template drawn on a canvas, and under it the template itself, which can be edited
//! in place. A valid edit is drawn on the next frame; an invalid one keeps the last
//! valid drawing and says what is wrong.
//!
//! The examples read one shared [`state::State`], as the views of one app would, so
//! the name typed in one example shows in the others. Those of the packages share
//! [`packages::State`] instead.
mod packages;
mod state;

use crate::{i18n::Locale, shell};
use eframe::egui::{self, CornerRadius, Margin, Stroke};
use egui_component::font::{Font, FontWeight};
use egui_component::{
    components::{
        button::{Button, ButtonStyle},
        code::{Code, CodeStyle},
        scroll_area::ScrollArea,
        text::{Text, TextStyle},
    },
    ecml,
    icon::lucide,
    theme::{ButtonSize, ButtonVariant, Theme},
};
use std::{cell::RefCell, collections::HashMap};

/// A state that examples read.
trait Demo: Sized + 'static {
    fn builder() -> ecml::Builder<Self>;
    /// What it is when the examples start.
    fn initial() -> Self;
}

macro_rules! templates {
    ($all:ident: $($name:literal),* $(,)?) => {
        /// Example templates, by file name without `.ecml`.
        const $all: &[(&str, &str)] = &[
            $(($name, include_str!(concat!("templates/", $name, ".ecml"))),)*
        ];
    };
}

templates!(
    TEMPLATES: "avatar",
    "badge",
    "button",
    "card",
    "checkbox",
    "components",
    "conditionals",
    "counter",
    "dialog",
    "drawer",
    "field",
    "form",
    "frame",
    "icon",
    "icon_button",
    "layout",
    "link",
    "navigation",
    "optional",
    "panel",
    "progress",
    "projects",
    "scroll_area",
    "segmented_control",
    "select",
    "separator",
    "slider",
    "slot",
    "styling",
    "switch",
    "template",
    "text",
    "text_edit",
    "text_events",
    "todo_item",
    "todos",
    "tooltip",
    "virtual_list",
    "widgets",
);

templates!(PACKAGE_TEMPLATES: "dnd", "grid_layout", "message_scroll", "mix");

/// The template called `name`, as shipped.
pub fn template(name: &str) -> Option<&'static str> {
    TEMPLATES.iter().find(|(n, _)| *n == name).map(|(_, t)| *t)
}

/// The files an example imports, by the name it imports them as. Only the example's
/// own file can be edited.
fn imports(name: &str) -> Vec<(String, &'static str)> {
    let files: &[&str] = match name {
        "components" => &["todo_item"],
        "slot" => &["panel"],
        _ => &[],
    };
    files
        .iter()
        .filter_map(|f| Some((format!("{f}.ecml"), template(f)?)))
        .collect()
}

fn load<S: Demo>(name: &str, text: &str) -> Result<ecml::View<S>, ecml::Error> {
    let mut source = ecml::Source::inline(format!("{name}.ecml"), text.to_owned());
    for (file, text) in imports(name) {
        source = source.with_import(file, text);
    }
    S::builder()
        // Errors show under the editor instead of in a floating window.
        .error_window(false)
        .load(source)
}

struct Playground<S> {
    /// The template as edited.
    text: String,
    view: Result<ecml::View<S>, ecml::Error>,
}

struct Examples<S> {
    state: S,
    playgrounds: HashMap<&'static str, Playground<S>>,
}
impl<S: Demo> Examples<S> {
    fn new() -> Self {
        Self {
            state: S::initial(),
            playgrounds: HashMap::new(),
        }
    }
}

thread_local! {
    /// The examples' state and their edited templates, kept while the app runs.
    static EXAMPLES: RefCell<Examples<state::State>> = RefCell::new(Examples::new());
    static PACKAGE_EXAMPLES: RefCell<Examples<packages::State>> = RefCell::new(Examples::new());
}

pub fn show(
    ui: &mut egui::Ui,
    theme: &Theme,
    locale: Locale,
    name: &str,
    id: egui::Id,
) -> egui::Response {
    let find = |all: &[(&'static str, &'static str)]| all.iter().find(|(n, _)| *n == name).copied();
    if let Some(template) = find(TEMPLATES) {
        EXAMPLES.with_borrow_mut(|e| show_in(e, ui, theme, locale, template, id))
    } else if let Some(template) = find(PACKAGE_TEMPLATES) {
        PACKAGE_EXAMPLES.with_borrow_mut(|e| show_in(e, ui, theme, locale, template, id))
    } else {
        ui.colored_label(theme.colors.red.l6, format!("No ECML example `{name}`"))
    }
}

fn show_in<S: Demo>(
    examples: &mut Examples<S>,
    ui: &mut egui::Ui,
    theme: &Theme,
    locale: Locale,
    (name, original): (&'static str, &'static str),
    id: egui::Id,
) -> egui::Response {
    let Examples { state, playgrounds } = examples;
    let playground = playgrounds.entry(name).or_insert_with(|| Playground {
        text: original.to_owned(),
        view: load(name, original),
    });
    let line = shell::line(theme);
    let radius = theme.corner_radius.xl as u8;
    egui::Frame::NONE
        .stroke(Stroke::new(1.0, line))
        .corner_radius(CornerRadius::same(radius))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            crate::demos::canvas(ui, theme, id, |ui| match &mut playground.view {
                Ok(view) => view.show(ui, state),
                Err(error) => {
                    ui.colored_label(theme.colors.red.l6, error.to_string());
                }
            });
            let rect = ui.min_rect();
            ui.painter()
                .hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, line));
            editor(ui, theme, locale, name, original, playground, id, radius);
        })
        .response
}

/// The template under the drawing: its file name, Reset and Copy, then the code to edit.
#[allow(clippy::too_many_arguments)]
fn editor<S: Demo>(
    ui: &mut egui::Ui,
    theme: &Theme,
    locale: Locale,
    name: &str,
    original: &str,
    playground: &mut Playground<S>,
    id: egui::Id,
    radius: u8,
) {
    let line = shell::line(theme);
    egui::Frame::NONE
        .fill(theme.colors.bg.subtle)
        .corner_radius(CornerRadius {
            nw: 0,
            ne: 0,
            sw: radius,
            se: radius,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::Frame::NONE
                .inner_margin(Margin {
                    left: 20,
                    right: 8,
                    top: 6,
                    bottom: 6,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        // As tall as the buttons, so the name centers on them.
                        ui.set_min_height(theme.button.sm.min_height);
                        ui.spacing_mut().item_spacing.x = 6.0;
                        ui.add(
                            Text::new(format!("{name}.ecml"))
                                .style(TextStyle {
                                    font: Font::new(12.0, FontWeight::Regular),
                                    color: theme.colors.fg.subtle,
                                    ..TextStyle::builder().build(ui)
                                })
                                .selectable(false),
                        );
                        ui.add(
                            Text::new(locale.text("ecml:editable"))
                                .style(TextStyle {
                                    font: Font::new(12.0, FontWeight::Regular),
                                    color: theme.colors.primary.l6,
                                    ..TextStyle::builder().build(ui)
                                })
                                .selectable(false),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            shell::copy_button(ui, locale, &playground.text, id.with("copy"));
                            let edited = playground.text != original;
                            let ghost = ButtonStyle::builder()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .build(ui);
                            let button = Button::new(locale.text("ecml:reset"))
                                .style(ghost)
                                .icon_left(lucide::ROTATE_CCW);
                            let reset = ui.add_enabled(edited, button);
                            if reset.clicked() {
                                playground.text = original.to_owned();
                                playground.view = load(name, original);
                            }
                        });
                    });
                });
            let rect = ui.min_rect();
            ui.painter()
                .hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, line));
            egui::Frame::NONE
                .inner_margin(Margin::symmetric(20, 16))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    let mut changed = false;
                    let style = CodeStyle {
                        size: 13.5,
                        ..CodeStyle::builder().build(ui)
                    };
                    ScrollArea::horizontal()
                        .id_salt(id.with("code"))
                        .show(ui, |ui| {
                            let code = Code::new(&mut playground.text, "html")
                                .style(style)
                                .aria_label(locale.text("ecml:editorLabel"));
                            changed = ui.add(code).changed();
                        });
                    if changed {
                        match &mut playground.view {
                            Ok(view) => view.replace(playground.text.clone()),
                            Err(_) => playground.view = load(name, &playground.text),
                        }
                    }
                    let error = match &playground.view {
                        Ok(view) => view.last_error().map(|e| e.to_string()),
                        Err(error) => Some(error.to_string()),
                    };
                    if let Some(error) = error {
                        ui.add_space(12.0);
                        ui.add(Text::new(error).style(TextStyle {
                            font: Font::new(12.5, FontWeight::Regular),
                            color: theme.colors.red.l6,
                            ..TextStyle::builder().build(ui)
                        }));
                        ui.add(
                            Text::new(locale.text("ecml:keptLastValid")).style(TextStyle {
                                font: Font::new(12.5, FontWeight::Regular),
                                color: theme.colors.fg.subtle,
                                ..TextStyle::builder().build(ui)
                            }),
                        );
                    }
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_template_loads() {
        // Files that are only imported take props, which a root cannot.
        for (name, text) in TEMPLATES
            .iter()
            .filter(|(n, _)| !["panel", "todo_item"].contains(n))
        {
            load::<state::State>(name, text)
                .unwrap_or_else(|e| panic!("{name}.ecml is invalid: {e}"));
        }
        for (name, text) in PACKAGE_TEMPLATES {
            load::<packages::State>(name, text)
                .unwrap_or_else(|e| panic!("{name}.ecml is invalid: {e}"));
        }
    }

    #[test]
    fn tag_pages_write_out_their_attributes() {
        for entry in crate::catalog::ECML
            .iter()
            .filter(|e| e.group == "group:tags")
        {
            let tag = entry.slug.replace('-', "_");
            // `template` and `slot` take no attributes of their own.
            if ecml::tag_attributes(&tag).is_none_or(|a| a.is_empty()) {
                continue;
            }
            for locale in ["en", "zh", "ja"] {
                let path = format!(
                    "{}/content/{locale}/ecml/{}.md",
                    env!("CARGO_MANIFEST_DIR"),
                    entry.slug
                );
                let page = std::fs::read_to_string(&path).unwrap();
                let table = format!("<x-attrs of=\"{tag}\" />");
                assert!(page.contains(&table), "{path} should end with {table}");
                assert!(
                    !page.contains("```text"),
                    "{path} still lists fields by hand"
                );
            }
        }
    }
}
