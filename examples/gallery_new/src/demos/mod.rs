//! The live demos pages show with `<x-demo of="Component::Button" />`: the demo drawn by
//! Rust, its Rust source, and the same UI in ECML, in one card with tabs.
mod button;

use crate::{i18n::Locale, pages::Component, shell};
use eframe::egui::{self, CornerRadius, Margin, Stroke};
use egui_component::{
    components::{button as button_component, segmented_control, text},
    theme::Theme,
};

/// What a demo draws, and the sources its tabs show.
struct Demo {
    preview: fn(&mut egui::Ui, &Theme),
    rust: &'static str,
    ecml: &'static str,
}

fn demo(component: Component) -> Demo {
    match component {
        Component::Button => Demo {
            preview: button::preview,
            rust: include_str!("button.rs"),
            ecml: include_str!("../../content/demos/button.ecml"),
        },
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Tab {
    #[default]
    Preview,
    Rust,
    Ecml,
}

pub fn show(
    ui: &mut egui::Ui,
    theme: &Theme,
    locale: Locale,
    component: Component,
    id: egui::Id,
) -> egui::Response {
    let demo = demo(component);
    let tab_id = id.with("tab");
    let mut tab: Tab = ui.data(|d| d.get_temp(tab_id)).unwrap_or_default();
    let line = shell::line(theme);
    egui::Frame::NONE
        .stroke(Stroke::new(1.0, line))
        .corner_radius(CornerRadius::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            egui::Frame::NONE
                .fill(theme.colors.bg.subtle)
                .corner_radius(CornerRadius {
                    nw: 16,
                    ne: 16,
                    sw: 0,
                    se: 0,
                })
                .inner_margin(Margin::same(6))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let mut style = segmented_control::Style::new(theme);
                        style.selected = button_component::Style::new_outline_sm(theme);
                        style.unselected = button_component::Style::new_ghost_sm(theme);
                        let choices = [
                            (Tab::Preview, locale.text("demo:preview")),
                            (Tab::Rust, "Rust"),
                            (Tab::Ecml, "ECML"),
                        ];
                        if segmented_control::render(
                            ui,
                            &mut tab,
                            &choices,
                            style,
                            Default::default(),
                        )
                        .changed()
                        {
                            ui.data_mut(|d| d.insert_temp(tab_id, tab));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            match tab {
                                Tab::Preview => {
                                    text::render(
                                        ui,
                                        locale.text("demo:live"),
                                        text::Style::new(theme)
                                            .size(12.0)
                                            .color(theme.colors.fg.subtle),
                                        text::Options::default().selectable(false),
                                    );
                                }
                                Tab::Rust => {
                                    shell::copy_button(
                                        ui,
                                        theme,
                                        locale,
                                        demo.rust,
                                        id.with("rust"),
                                    );
                                }
                                Tab::Ecml => {
                                    shell::copy_button(
                                        ui,
                                        theme,
                                        locale,
                                        demo.ecml,
                                        id.with("ecml"),
                                    );
                                }
                            }
                        });
                    });
                });
            let rect = ui.min_rect();
            ui.painter()
                .hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, line));
            match tab {
                Tab::Preview => preview(ui, theme, id, demo.preview),
                Tab::Rust => shell::code_body(ui, theme, "rs", demo.rust, id.with("rust")),
                Tab::Ecml => shell::code_body(ui, theme, "html", demo.ecml, id.with("ecml")),
            }
        })
        .response
}

/// The demo on a dotted ground, centered by the width it took on the last frame.
fn preview(ui: &mut egui::Ui, theme: &Theme, id: egui::Id, draw: fn(&mut egui::Ui, &Theme)) {
    let dots = ui.painter().add(egui::Shape::Noop);
    let width_id = id.with("width");
    let frame = egui::Frame::NONE
        .inner_margin(Margin::symmetric(32, 44))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let available = ui.available_width();
            let width = ui
                .data(|d| d.get_temp::<f32>(width_id))
                .unwrap_or(available);
            ui.horizontal(|ui| {
                ui.add_space(((available - width) / 2.0).max(0.0));
                let drawn = ui.vertical(|ui| draw(ui, theme)).response.rect.width();
                if (drawn - width).abs() > 0.5 {
                    ui.data_mut(|d| d.insert_temp(width_id, drawn));
                    ui.ctx().request_repaint();
                }
            });
        });
    let rect = frame.response.rect;
    let color = theme.colors.gray.l1;
    let mut shapes = vec![];
    let step = 16.0;
    let mut y = rect.top() + step / 2.0;
    while y < rect.bottom() {
        let mut x = rect.left() + step / 2.0;
        while x < rect.right() {
            shapes.push(egui::Shape::circle_filled(egui::pos2(x, y), 1.0, color));
            x += step;
        }
        y += step;
    }
    ui.painter().set(dots, egui::Shape::Vec(shapes));
}
