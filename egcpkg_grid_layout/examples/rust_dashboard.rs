//! egcpkg_grid_layout from Rust alone: a dashboard whose number of columns can be changed,
//! and whose panels can be moved, resized, added and closed. Runs without the `ecml`
//! feature.
#[path = "shared/cjk_font.rs"]
mod cjk_font;
use egcpkg_grid_layout::{Compact, Edge, GridItem, GridLayout, Layout, Placement, handle};
use egui::{Id, Ui, vec2};
use egui_component::{
    components::{
        button::Button,
        card::{Card, CardStyle},
        icon_button::{IconButton, IconButtonStyle},
        scroll_area::ScrollArea,
        slider::Slider,
        switch::Switch,
        text::{Text, TextStyle},
    },
    font::FontWeight,
    icon::lucide,
    theme::{ButtonSize, ButtonVariant, CardSize, UiTheme},
};

struct State {
    layout: Layout,
    columns: u32,
    compact: bool,
    locked: bool,
    panels: Vec<String>,
    /// Numbers the panels added.
    next: u32,
}
impl Default for State {
    fn default() -> Self {
        Self {
            layout: Layout::new()
                .with("CPU", Placement::new(0, 0, 4, 4))
                .with("Memory", Placement::new(4, 0, 4, 4))
                .with("Network", Placement::new(8, 0, 4, 7))
                .with("Log", Placement::new(0, 4, 8, 3)),
            columns: 12,
            compact: true,
            locked: false,
            panels: ["CPU", "Memory", "Network", "Log"].map(Into::into).to_vec(),
            next: 1,
        }
    }
}

fn show(ui: &mut Ui, state: &mut State) {
    ui.horizontal(|ui| {
        // As high as the button, so all is centred on one line.
        ui.set_min_height(32.0);
        ui.add(Text::new(format!("Columns: {}", state.columns)));
        let mut columns = state.columns as f32;
        ui.add(Slider::new(&mut columns, 1.0..=24.0).step(1.0));
        state.columns = columns as u32;
        ui.add(Text::new("Compact"));
        ui.add(Switch::new(&mut state.compact));
        ui.add(Text::new("Locked"));
        ui.add(Switch::new(&mut state.locked));
        if ui.add(Button::new("Add a panel")).clicked() {
            state.panels.push(format!("Panel {}", state.next));
            state.next += 1;
        }
    });
    ui.add_space(8.0);
    let State {
        layout,
        panels,
        columns,
        compact,
        locked,
        ..
    } = state;
    let mut closed = None;
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_enabled_ui(!*locked, |ui| {
                let r = GridLayout::new(Id::unique("dashboard"), layout)
                    .columns(*columns)
                    .compact(if *compact {
                        Compact::Vertical
                    } else {
                        Compact::None
                    })
                    .show(ui, |ui| {
                        for name in panels.iter() {
                            GridItem::new(name)
                                .min_size(2, 2)
                                .resize_edges([Edge::Right, Edge::Bottom, Edge::BottomRight])
                                .show(ui, |ui| {
                                    if panel(ui, name) {
                                        closed = Some(name.clone());
                                    }
                                });
                        }
                    });
                if r.changed {
                    // Where an application would save it.
                    println!("{}", layout.to_json());
                }
            });
        });
    if let Some(name) = closed {
        state.panels.retain(|n| *n != name);
        state.layout.remove(&name);
    }
}

/// A card that fills its cells, dragged by its title. Tells whether to close it.
fn panel(ui: &mut Ui, name: &str) -> bool {
    let mut style = CardStyle::builder().size(CardSize::Sm).build(ui);
    style.frame = style.frame.inner_margin(egui::Margin::symmetric(12, 8));
    Card::new()
        .style(style)
        .show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            let closed = ui.horizontal(|ui| title_bar(ui, name)).inner;
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .min_height(0.0)
                .show(ui, |ui| {
                    for line in 1..=12 {
                        ui.add(Text::new(format!("{name}, line {line}")));
                    }
                });
            closed
        })
        .inner
}

/// The title, which moves the panel, and a button that closes it.
fn title_bar(ui: &mut Ui, name: &str) -> bool {
    let close = IconButtonStyle::builder()
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Xs)
        .build(ui);
    let mut title = TextStyle::builder().build(ui);
    title.font.weight = FontWeight::SemiBold;
    title.truncate = true;
    let room = ui.available_width() - close.width - ui.spacing().item_spacing.x;
    let size = vec2(room.max(0.0), close.height);
    handle(ui, |ui| {
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        ui.allocate_ui_with_layout(size, layout, |ui| {
            ui.set_min_size(size);
            ui.add(Text::new(name).style(title));
        })
    });
    ui.add(IconButton::new(lucide::X, format!("Close {name}")).style(close))
        .clicked()
}

fn theme() -> UiTheme {
    UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap()
}

fn main() -> eframe::Result {
    let mut state = State::default();
    let mut ui_theme = Some(theme());
    eframe::run_ui_native(
        "egcpkg_grid_layout from Rust",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 560.0]),
            ..Default::default()
        },
        move |ui, _frame| {
            if let Some(theme) = ui_theme.take() {
                cjk_font::install(ui.ctx());
                egui_extras::install_image_loaders(ui.ctx());
                egui_component::set_theme(ui.ctx(), theme);
            }
            let theme = &egui_component::theme::current(ui);
            ui.ctx()
                .global_style_mut(|style| style.visuals.panel_fill = theme.colors.bg.subtle);
            egui::CentralPanel::default().show(ui, |ui| show(ui, &mut state));
        },
    )
}
