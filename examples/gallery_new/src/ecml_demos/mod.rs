//! The live ECML examples the ECML pages show with `<x-ecml of="button" />`: the
//! template drawn on a canvas, and under it the template itself, which can be edited
//! in place. A valid edit is drawn on the next frame; an invalid one keeps the last
//! valid drawing and says what is wrong.
//!
//! Every example reads one shared [`state::State`], as the views of one app would, so
//! the name typed in one example shows in the others.
mod state;

use crate::{i18n::Locale, shell};
use eframe::egui::{self, CornerRadius, Margin, Stroke};
use egui_component::{
    components::{button, code, scroll_area, text},
    ecml,
    icon::lucide,
    theme::Theme,
};
use std::{cell::RefCell, collections::HashMap};

macro_rules! templates {
    ($($name:literal),* $(,)?) => {
        /// The example templates, by file name without `.ecml`.
        const TEMPLATES: &[(&str, &str)] = &[
            $(($name, include_str!(concat!("templates/", $name, ".ecml"))),)*
        ];
    };
}

templates!(
    "avatar",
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

fn load(name: &str, text: &str) -> Result<ecml::View<state::State>, ecml::Error> {
    let mut source = ecml::Source::inline(format!("{name}.ecml"), text.to_owned());
    for (file, text) in imports(name) {
        source = source.with_import(file, text);
    }
    state::builder()
        // Errors show under the editor instead of in a floating window.
        .error_window(false)
        .load(source)
}

struct Playground {
    /// The template as edited.
    text: String,
    view: Result<ecml::View<state::State>, ecml::Error>,
}

struct Examples {
    state: state::State,
    playgrounds: HashMap<&'static str, Playground>,
}
impl Examples {
    fn new() -> Self {
        Self {
            state: state::initial(),
            playgrounds: HashMap::new(),
        }
    }
}

thread_local! {
    /// The examples' state and their edited templates, kept while the app runs.
    static EXAMPLES: RefCell<Examples> = RefCell::new(Examples::new());
}

pub fn show(
    ui: &mut egui::Ui,
    theme: &Theme,
    locale: Locale,
    name: &str,
    id: egui::Id,
) -> egui::Response {
    let Some((name, original)) = TEMPLATES.iter().find(|(n, _)| *n == name).copied() else {
        return ui.colored_label(theme.colors.red.l6, format!("No ECML example `{name}`"));
    };
    EXAMPLES.with_borrow_mut(|examples| {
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
                crate::demos::canvas(ui, theme, id, |ui, theme| match &mut playground.view {
                    Ok(view) => view.show(ui, theme, state),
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
    })
}

/// The template under the drawing: its file name, Reset and Copy, then the code to edit.
#[allow(clippy::too_many_arguments)]
fn editor(
    ui: &mut egui::Ui,
    theme: &Theme,
    locale: Locale,
    name: &str,
    original: &str,
    playground: &mut Playground,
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
                        ui.set_min_height(theme.button.sm.size);
                        ui.spacing_mut().item_spacing.x = 6.0;
                        text::render(
                            ui,
                            &format!("{name}.ecml"),
                            text::Style::new(theme)
                                .size(12.0)
                                .color(theme.colors.fg.subtle),
                            text::Options::default().selectable(false),
                        );
                        text::render(
                            ui,
                            locale.text("ecml:editable"),
                            text::Style::new(theme)
                                .size(12.0)
                                .color(theme.colors.primary.l6),
                            text::Options::default().selectable(false),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            shell::copy_button(
                                ui,
                                theme,
                                locale,
                                &playground.text,
                                id.with("copy"),
                            );
                            let edited = playground.text != original;
                            let reset = button::render(
                                ui,
                                locale.text("ecml:reset"),
                                button::Style::new_ghost_sm(theme)
                                    .icon_left(button::ButtonIcon::Some(lucide::ROTATE_CCW)),
                                button::Options::default().state(if edited {
                                    button::ButtonState::None
                                } else {
                                    button::ButtonState::Disable
                                }),
                            );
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
                    scroll_area::render(
                        ui,
                        id.with("code"),
                        scroll_area::ScrollAxes::Horizontal,
                        |ui| {
                            changed = code::render(
                                ui,
                                &mut playground.text,
                                "html",
                                code::Style::new(theme).size(13.5),
                                code::Options::default()
                                    .aria_label(locale.text("ecml:editorLabel")),
                            )
                            .changed();
                        },
                        scroll_area::Style::new(theme),
                        Default::default(),
                    );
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
                        text::render(
                            ui,
                            &error,
                            text::Style::new(theme)
                                .size(12.5)
                                .color(theme.colors.red.l6),
                            Default::default(),
                        );
                        text::render(
                            ui,
                            locale.text("ecml:keptLastValid"),
                            text::Style::new(theme)
                                .size(12.5)
                                .color(theme.colors.fg.subtle),
                            Default::default(),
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
            load(name, text).unwrap_or_else(|e| panic!("{name}.ecml is invalid: {e}"));
        }
    }

    /// The fields as a tag page lists them: one line each, with the parts a corner
    /// radius or margin can also take after it.
    fn listed(fields: &[&str]) -> String {
        const PARTS: [&str; 8] = ["nw", "ne", "sw", "se", "left", "right", "top", "bottom"];
        let mut lines = vec![];
        for field in fields {
            if let Some((head, last)) = field.rsplit_once('.')
                && PARTS.contains(&last)
                && fields.contains(&head)
            {
                continue;
            }
            let parts: Vec<String> = PARTS
                .iter()
                .filter(|p| fields.contains(&format!("{field}.{p}").as_str()))
                .map(|p| format!(".{p}"))
                .collect();
            if parts.is_empty() {
                lines.push(field.to_string());
            } else {
                lines.push(format!("{field} ({})", parts.join(", ")));
            }
        }
        lines.join("\n")
    }

    #[test]
    fn tag_pages_list_their_style_fields() {
        for entry in crate::catalog::ECML
            .iter()
            .filter(|e| e.group == "group:tags")
        {
            let tag = entry.slug.replace('-', "_");
            let fields = ecml::style_attributes(&tag);
            for locale in ["en", "zh", "ja"] {
                let path = format!(
                    "{}/content/{locale}/ecml/{}.md",
                    env!("CARGO_MANIFEST_DIR"),
                    entry.slug
                );
                let page = std::fs::read_to_string(&path).unwrap();
                if fields.is_empty() {
                    assert!(!page.contains("```text"), "{path} lists fields");
                } else {
                    let block = format!("```text\n{}\n```", listed(&fields));
                    assert!(page.contains(&block), "{path} should list:\n{block}");
                }
            }
        }
    }
}
