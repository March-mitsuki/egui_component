//! The minimal example under each component page's API section, one function per
//! module and named after it. They are compiled with the gallery, so they keep up
//! with the library; the page shows each function as written.

#![allow(dead_code)]

use eframe::egui::{self, Color32, Ui};
use egui_component::{
    components::{
        accordion, avatar, badge, button, calendar, card, checkbox, code, color_picker,
        date_picker, dialog, divider, drawer, field, icon, icon_button, icon_menu_button, link,
        menu_button, modal, navigation, progress, scroll_area, segmented_control, select,
        separator, slider, switch, text, text_edit, tooltip, virtual_list, window,
    },
    icon::lucide,
    theme::{CardSize, Theme},
    toast,
};

pub fn accordion(ui: &mut Ui, theme: &Theme, open: &mut bool) {
    accordion::render(
        ui,
        ui.scope_id().with("faq"),
        "Is it accessible?",
        Some(open),
        |ui| ui.label("Yes. Enter or Space toggles it."),
        accordion::Style::new(theme),
        accordion::Options::default(),
    );
}

pub fn avatar(ui: &mut Ui, theme: &Theme) {
    let url = "https://example.com/ada.png";
    avatar::render(
        ui,
        url,
        "Ada Lovelace",
        avatar::Style::new_md(theme),
        avatar::Options::default(),
    );
}

pub fn badge(ui: &mut Ui, theme: &Theme) {
    let style = badge::Style::new_solid_color(theme, theme.colors.green);
    badge::render(ui, "Active", style, badge::Options::default());
}

pub fn button(ui: &mut Ui, theme: &Theme) {
    let style = button::Style::new_solid_md(theme);
    if button::render(ui, "Save", style, button::Options::default()).clicked() {
        // Save.
    }
}

pub fn calendar(
    ui: &mut Ui,
    theme: &Theme,
    selection: &mut calendar::Selection,
    state: &mut calendar::State,
) {
    let id = ui.scope_id().with("calendar");
    let style = calendar::Style::new(theme);
    calendar::render(
        ui,
        id,
        selection,
        state,
        style,
        calendar::Options::default(),
    );
}

pub fn card(ui: &mut Ui, theme: &Theme) {
    card::render(
        ui,
        |ui| ui.label("Inside a card"),
        card::Style::new(theme, CardSize::Md),
    );
}

pub fn checkbox(ui: &mut Ui, theme: &Theme, agreed: &mut bool) {
    let options = checkbox::Options::default().label("I agree to the terms");
    checkbox::render(ui, agreed, checkbox::Style::new_md(theme), options);
}

pub fn code(ui: &mut Ui, theme: &Theme, source: &mut String) {
    // A `String` is edited; pass `&mut "..."` for code that only shows.
    let options = code::Options::default().rows(6);
    code::render(ui, source, "rust", code::Style::new(theme), options);
}

pub fn color_picker(ui: &mut Ui, theme: &Theme, color: &mut Color32) {
    let id = ui.scope_id().with("brand");
    let style = color_picker::Style::new(theme);
    color_picker::render(ui, id, color, style, color_picker::Options::default());
}

pub fn date_picker(
    ui: &mut Ui,
    theme: &Theme,
    selection: &mut calendar::Selection,
    state: &mut date_picker::State,
) {
    let id = ui.scope_id().with("due");
    let options = date_picker::Options::default().placeholder("Pick a date");
    date_picker::render(
        ui,
        id,
        selection,
        state,
        date_picker::Style::new(theme),
        options,
    );
}

pub fn dialog(ui: &mut Ui, theme: &Theme, open: &mut bool) {
    let response = dialog::render(
        ui.ctx(),
        "confirm",
        *open,
        |slots| {
            slots.header(|ui| {
                modal::render_header(ui, theme, "Delete file?", Default::default());
            });
            slots.body(|ui| {
                ui.label("This cannot be undone.");
            });
        },
        dialog::Style::new(theme),
        dialog::Options::default(),
    );
    if response.should_close() {
        *open = false;
    }
}

pub fn divider(ui: &mut Ui) {
    divider::render(ui, |ui| ui.label("or"), divider::Style::new());
}

pub fn drawer(ui: &mut Ui, theme: &Theme, open: &mut bool) {
    let response = drawer::render(
        ui.ctx(),
        "filters",
        *open,
        |slots| {
            slots.header(|ui| {
                modal::render_header(ui, theme, "Filters", Default::default());
            });
            slots.body(|ui| {
                ui.label("Drawer content");
            });
        },
        drawer::Style::new(theme),
        drawer::Options::default(),
    );
    if response.should_close() {
        *open = false;
    }
}

pub fn field(ui: &mut Ui, theme: &Theme, name: &mut String) {
    field::render(
        ui,
        "Name",
        |ui| {
            text_edit::render(
                ui,
                name,
                text_edit::Style::new_outline_md(theme),
                Default::default(),
            )
        },
        field::Style::new(theme),
    );
}

pub fn icon(ui: &mut Ui, theme: &Theme) {
    let options = icon::Options::default().aria_label("Favorite");
    icon::render(ui, lucide::HEART, icon::Style::new(theme), options);
}

pub fn icon_button(ui: &mut Ui, theme: &Theme) {
    let style = icon_button::Style::new_ghost_md(theme);
    if icon_button::render(ui, lucide::TRASH, "Delete", style).clicked() {
        // Delete.
    }
}

pub fn icon_menu_button(ui: &mut Ui, theme: &Theme) {
    let icons = vec![
        icon_menu_button::IconWithTooltip {
            icon: lucide::COPY,
            tooltip: "Copy".into(),
        },
        icon_menu_button::IconWithTooltip {
            icon: lucide::SCISSORS,
            tooltip: "Cut".into(),
        },
    ];
    let id = ui.scope_id().with("edit");
    let style = icon_menu_button::Style::new(theme);
    icon_menu_button::render(ui, id, icons, |_index| {}, theme, style, Default::default());
}

pub fn link(ui: &mut Ui, theme: &Theme) {
    let href = "https://github.com/emilk/egui";
    link::render(
        ui,
        "egui on GitHub",
        href,
        link::Style::new(theme),
        link::Options::default(),
    );
}

pub fn menu_button(ui: &mut Ui, theme: &Theme) {
    menu_button::render(
        ui,
        ui.scope_id().with("actions"),
        |ui| {
            button::render(
                ui,
                "Actions",
                button::Style::new_outline_md(theme),
                Default::default(),
            )
        },
        |ui| {
            ui.label("Menu items");
        },
        menu_button::Style::new(theme),
        menu_button::Options::default(),
    );
}

pub fn navigation(ui: &mut Ui, theme: &Theme, page: &mut usize) {
    for (index, label) in ["Home", "Settings"].into_iter().enumerate() {
        let style = navigation::Style::new(theme);
        if navigation::render(ui, label, *page == index, style, Default::default()).clicked() {
            *page = index;
        }
    }
}

pub fn progress(ui: &mut Ui, theme: &Theme) {
    let options = progress::Options::default().aria_label("Upload");
    progress::render(ui, Some(0.4), progress::Style::new(theme), options);
}

pub fn scroll_area(ui: &mut Ui, theme: &Theme) {
    scroll_area::render(
        ui,
        "log",
        scroll_area::ScrollAxes::Vertical,
        |ui| {
            for line in 1..=100 {
                ui.label(format!("Line {line}"));
            }
        },
        scroll_area::Style::new_with_frame(theme).max_height(200.0),
        scroll_area::Options::default(),
    );
}

pub fn segmented_control(ui: &mut Ui, theme: &Theme, view: &mut u8) {
    let choices = [(0, "List"), (1, "Board")];
    let style = segmented_control::Style::new(theme);
    segmented_control::render(ui, view, &choices, style, Default::default());
}

pub fn select(ui: &mut Ui, theme: &Theme, picked: &mut usize) {
    let fruits = ["Apple", "Banana"];
    let id = ui.scope_id().with("fruit");
    let style = select::Style::new(theme, None, select::SelectSize::Md);
    select::render(
        ui,
        id,
        fruits[*picked],
        style.clone(),
        Default::default(),
        |ui| {
            for (index, fruit) in fruits.into_iter().enumerate() {
                if select::render_item(ui, fruit, *picked == index, &style, theme).clicked() {
                    *picked = index;
                    egui::Popup::close_id(ui.ctx(), id);
                }
            }
        },
    );
}

pub fn separator(ui: &mut Ui) {
    separator::render(ui, 1.0);
}

pub fn slider(ui: &mut Ui, theme: &Theme, volume: &mut f32) {
    let options = slider::Options::default().aria_label("Volume");
    slider::render(ui, volume, 0.0..=100.0, slider::Style::new(theme), options);
}

pub fn switch(ui: &mut Ui, theme: &Theme, dark_mode: &mut bool) {
    let options = switch::Options::default().aria_label("Dark mode");
    switch::render(ui, dark_mode, switch::Style::new_md(theme), options);
}

pub fn text(ui: &mut Ui, theme: &Theme) {
    text::render(
        ui,
        "Hello",
        text::Style::new(theme),
        text::Options::default(),
    );
}

pub fn text_edit(ui: &mut Ui, theme: &Theme, email: &mut String) {
    let options = text_edit::Options::default().placeholder("you@example.com");
    text_edit::render(ui, email, text_edit::Style::new_outline_md(theme), options);
}

pub fn toast(ui: &mut Ui) {
    if ui.button("Save").clicked() {
        toast::success(ui.ctx(), "Changes saved");
    }
}

pub fn tooltip(ui: &mut Ui, theme: &Theme) {
    let response = button::render(
        ui,
        "Hover",
        button::Style::new_outline_md(theme),
        Default::default(),
    );
    tooltip::render(
        &response,
        |ui| {
            ui.label("Add to library");
        },
        &tooltip::Style::new(theme),
        Default::default(),
    );
}

pub fn virtual_list(ui: &mut Ui) {
    let options = virtual_list::Options::default();
    virtual_list::render(
        ui,
        "rows",
        options,
        1..=10_000,
        |i| *i,
        |ui, i| {
            ui.label(format!("Row {i}"));
        },
    );
}

pub fn window(ctx: &egui::Context, theme: &Theme, open: &mut bool) {
    window::render(
        ctx,
        egui::Id::unique("inspector"),
        Some(open),
        |ui, _| {
            ui.label("Inspector");
        },
        |ui, _| {
            ui.label("Window content");
        },
        window::Style::new(theme),
        window::Options::default(),
    );
}
