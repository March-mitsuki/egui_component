//! The minimal example under each component page's API section, one function per
//! module and named after it. They are compiled with the gallery, so they keep up
//! with the library; the page shows each function as written.

#![allow(dead_code)]

use eframe::egui::{self, Color32, Ui};
use egui_component::{
    components::{
        accordion::Accordion,
        avatar::Avatar,
        badge::{Badge, BadgeStyle},
        button::{Button, ButtonStyle},
        calendar::{Calendar, Selection, YearMonth},
        card::{Card, CardStyle},
        checkbox::Checkbox,
        code::Code,
        color_picker::ColorPicker,
        date_picker::DatePicker,
        dialog::Dialog,
        divider::Divider,
        drawer::Drawer,
        field::Field,
        icon::Icon,
        icon_button::IconButton,
        icon_menu_button::{IconMenuButton, IconWithTooltip},
        link::Link,
        menu_button::MenuButton,
        navigation::{Navigation, NavigationItem},
        progress::Progress,
        scroll_area::ScrollArea,
        segmented_control::SegmentedControl,
        select::{Select, SelectItem},
        separator::Separator,
        slider::Slider,
        switch::Switch,
        text::Text,
        text_edit::TextEdit,
        tooltip::Tooltip,
        virtual_list::VirtualList,
        window::Window,
    },
    icon::lucide,
    theme::{BadgeVariant, ButtonVariant},
    toast::{Toast, ToastKind},
};

pub fn accordion(ui: &mut Ui, open: &mut bool) {
    Accordion::new("Is it accessible?")
        .open(open)
        .show(ui, |ui| ui.label("Yes. Enter or Space toggles it."));
}

pub fn avatar(ui: &mut Ui) {
    let url = "https://example.com/ada.png";
    ui.add(Avatar::new("Ada Lovelace").image(url));
}

pub fn badge(ui: &mut Ui) {
    let green = egui_component::theme::current(ui).colors.green;
    let style = BadgeStyle::builder()
        .variant(BadgeVariant::Solid)
        .color(green)
        .build(ui);
    ui.add(Badge::new("Active").style(style));
}

pub fn button(ui: &mut Ui) {
    if ui.add(Button::new("Save")).clicked() {
        // Save.
    }
}

pub fn calendar(ui: &mut Ui, selection: &mut Selection, month: &mut YearMonth) {
    ui.add(Calendar::new(selection, month));
}

pub fn card(ui: &mut Ui) {
    Card::new()
        .style(CardStyle::builder().build(ui))
        .show(ui, |ui| ui.label("Inside a card"));
}

pub fn checkbox(ui: &mut Ui, agreed: &mut bool) {
    ui.add(Checkbox::new(agreed, "I agree to the terms"));
}

pub fn code(ui: &mut Ui, source: &mut String) {
    // A `String` is edited; pass `&mut "..."` for code that only shows.
    ui.add(Code::new(source, "rust").desired_rows(6));
}

pub fn color_picker(ui: &mut Ui, color: &mut Color32) {
    ui.add(ColorPicker::new(color).id_salt("brand"));
}

pub fn date_picker(ui: &mut Ui, selection: &mut Selection, month: &mut YearMonth) {
    ui.add(
        DatePicker::new(selection, month)
            .id_salt("due")
            .hint_text("Pick a date"),
    );
}

pub fn dialog(ui: &mut Ui, open: &mut bool) {
    Dialog::new(ui.scope_id().with("confirm"))
        .open(open)
        .title("Delete file?")
        .show(ui.ctx(), |ui| {
            ui.label("This cannot be undone.");
        });
}

pub fn divider(ui: &mut Ui) {
    Divider::new().show(ui, |ui| ui.label("or"));
}

pub fn drawer(ui: &mut Ui, open: &mut bool) {
    Drawer::new(ui.scope_id().with("filters"))
        .open(open)
        .title("Filters")
        .show(ui.ctx(), |ui| {
            ui.label("Drawer content");
        });
}

pub fn field(ui: &mut Ui, name: &mut String) {
    Field::new("Name").show(ui, |ui| ui.add(TextEdit::singleline(name)));
}

pub fn icon(ui: &mut Ui) {
    ui.add(Icon::new(lucide::HEART).aria_label("Favorite"));
}

pub fn icon_button(ui: &mut Ui) {
    if ui.add(IconButton::new(lucide::TRASH, "Delete")).clicked() {
        // Delete.
    }
}

pub fn icon_menu_button(ui: &mut Ui) {
    let icons = [
        IconWithTooltip::new(lucide::COPY, "Copy"),
        IconWithTooltip::new(lucide::SCISSORS, "Cut"),
    ];
    let clicked = IconMenuButton::new(icons).id_salt("edit").show(ui).inner;
    if let Some(_index) = clicked {
        // Run the action at `_index`.
    }
}

pub fn link(ui: &mut Ui) {
    ui.add(Link::new("egui on GitHub", "https://github.com/emilk/egui"));
}

pub fn menu_button(ui: &mut Ui) {
    let style = ButtonStyle::builder()
        .variant(ButtonVariant::Outline)
        .build(ui);
    let response = ui.add(Button::new("Actions").style(style));
    MenuButton::new(&response).show(|ui| {
        ui.label("Menu items");
    });
}

pub fn navigation(ui: &mut Ui, page: &mut usize) {
    Navigation::new("Main").show(ui, |ui| {
        for (index, label) in ["Home", "Settings"].into_iter().enumerate() {
            let item = NavigationItem::new(label).current(*page == index);
            if ui.add(item).clicked() {
                *page = index;
            }
        }
    });
}

pub fn progress(ui: &mut Ui) {
    ui.add(Progress::new(Some(0.4)).aria_label("Upload"));
}

pub fn scroll_area(ui: &mut Ui) {
    ScrollArea::vertical()
        .id_salt("log")
        .max_height(200.0)
        .show(ui, |ui| {
            for line in 1..=100 {
                ui.label(format!("Line {line}"));
            }
        });
}

pub fn segmented_control(ui: &mut Ui, view: &mut u8) {
    ui.add(SegmentedControl::new(view, [(0, "List"), (1, "Board")]));
}

pub fn select(ui: &mut Ui, picked: &mut usize) {
    let fruits = ["Apple", "Banana"];
    Select::new("fruit", fruits[*picked]).show(ui, |ui| {
        for (index, fruit) in fruits.into_iter().enumerate() {
            if ui.add(SelectItem::new(fruit, *picked == index)).clicked() {
                *picked = index;
            }
        }
    });
}

pub fn separator(ui: &mut Ui) {
    ui.add(Separator::new());
}

pub fn slider(ui: &mut Ui, volume: &mut f32) {
    ui.add(Slider::new(volume, 0.0..=100.0).aria_label("Volume"));
}

pub fn switch(ui: &mut Ui, dark_mode: &mut bool) {
    ui.add(Switch::new(dark_mode).aria_label("Dark mode"));
}

pub fn text(ui: &mut Ui) {
    ui.add(Text::new("Hello"));
}

pub fn text_edit(ui: &mut Ui, email: &mut String) {
    ui.add(TextEdit::singleline(email).hint_text("you@example.com"));
}

pub fn toast(ui: &mut Ui) {
    if ui.add(Button::new("Save")).clicked() {
        Toast::new(ToastKind::Success, "Changes saved").show(ui.ctx());
    }
}

pub fn tooltip(ui: &mut Ui) {
    let response = ui.add(Button::new("Hover"));
    Tooltip::new(&response).show(|ui| {
        ui.label("Add to library");
    });
}

pub fn virtual_list(ui: &mut Ui) {
    VirtualList::new("rows").show(
        ui,
        1..=10_000,
        |i| *i,
        |ui, i| {
            ui.label(format!("Row {i}"));
        },
    );
}

pub fn window(ctx: &egui::Context, open: &mut bool) {
    Window::new("Inspector").open(open).show(ctx, |ui| {
        ui.label("Window content");
    });
}
