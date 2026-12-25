//! Panels that the user moves by their titles and resizes by their edges.
use crate::demos::with_state;
use eframe::egui::{Id, Margin, Ui};
use egcpkg_grid_layout::{Edge, GridItem, GridLayout, Layout, Placement, handle};
use egui_component::{
    components::{
        card::{Card, CardStyle},
        slider::Slider,
        text::{Text, TextStyle},
    },
    font::FontWeight,
};

const PANELS: [&str; 4] = ["Visitors", "Orders", "Map", "Log"];

#[derive(Clone)]
struct State {
    /// Where each panel is, in cells. `layout.to_json()` is what to save.
    layout: Layout,
    columns: f32,
}
impl Default for State {
    fn default() -> Self {
        Self {
            layout: Layout::new()
                .with("Visitors", Placement::new(0, 0, 4, 3))
                .with("Orders", Placement::new(4, 0, 4, 3))
                .with("Map", Placement::new(8, 0, 4, 6))
                .with("Log", Placement::new(0, 3, 8, 3)),
            columns: 12.0,
        }
    }
}

pub fn preview(ui: &mut Ui) {
    // Keeps the state between frames, as your app would.
    with_state(ui, State::default(), show);
}

fn show(ui: &mut Ui, state: &mut State) {
    ui.horizontal(|ui| {
        ui.set_min_height(32.0);
        ui.add(Text::new(format!("Columns: {}", state.columns)));
        ui.add(Slider::new(&mut state.columns, 1.0..=24.0).step(1.0));
    });
    GridLayout::new(Id::unique("site-panels"), &mut state.layout)
        .columns(state.columns as u32)
        .show(ui, |ui| PANELS.iter().for_each(|name| panel(ui, name)));
}

fn panel(ui: &mut Ui, name: &str) {
    GridItem::new(name)
        .min_size(2, 2)
        .resize_edges([Edge::Right, Edge::Bottom, Edge::BottomRight])
        .show(ui, |ui| {
            let mut style = CardStyle::builder().build(ui);
            style.frame = style.frame.inner_margin(Margin::symmetric(12, 8));
            Card::new().style(style).show(ui, |ui| {
                // Fill the cells the panel has.
                ui.set_min_size(ui.available_size());
                let mut title = TextStyle::builder().build(ui);
                title.font.weight = FontWeight::SemiBold;
                // With a handle, only the title starts a drag.
                handle(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(Text::new(name).style(title));
                });
                ui.add(Text::new("Drag the title, or pull an edge."));
            });
        });
}
