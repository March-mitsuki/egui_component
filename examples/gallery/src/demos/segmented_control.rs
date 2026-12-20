use super::{Draw, with_state};
use eframe::egui;
use egui_component::{
    components::segmented_control::{Choice, SegmentedControl, SegmentedControlStyle},
    icon::lucide,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("colors", colors), ("icons", icons)];

#[derive(Clone, Copy, PartialEq)]
enum Range {
    Day,
    Week,
    Month,
    Year,
}

pub fn preview(ui: &mut egui::Ui) {
    let choices = [
        (Range::Day, "Day"),
        (Range::Week, "Week"),
        (Range::Month, "Month"),
        (Range::Year, "Year"),
    ];
    // The selected block slides to the new choice.
    with_state(ui, Range::Week, |ui, range| {
        ui.add(SegmentedControl::new(range, choices));
    });
    let mut range = Range::Month;
    ui.add_enabled(false, SegmentedControl::new(&mut range, choices));
}

pub fn colors(ui: &mut egui::Ui) {
    let colors = egui_component::theme::current(ui).colors;
    let choices = [(0, "List"), (1, "Board"), (2, "Calendar")];
    with_state(ui, 1, |ui, view: &mut i32| {
        let style = SegmentedControlStyle::builder().color(colors.gray).build(ui);
        ui.add(SegmentedControl::new(view, choices).style(style));
    });
    with_state(ui, 0, |ui, view: &mut i32| {
        let style = SegmentedControlStyle::builder().color(colors.green).build(ui);
        ui.add(SegmentedControl::new(view, choices).style(style));
    });
}

pub fn icons(ui: &mut egui::Ui) {
    // An icon before the text, or an icon alone that screen readers name by its label.
    with_state(ui, 0, |ui, page: &mut i32| {
        let choices = [
            Choice::new(0, "Home").icon(lucide::HOUSE),
            Choice::new(1, "Profile").icon(lucide::USER),
            Choice::new(2, "Settings").icon(lucide::SETTINGS),
        ];
        ui.add(SegmentedControl::new(page, choices));
    });
    // The kinds mix in one group.
    with_state(ui, 0, |ui, view: &mut i32| {
        let choices = [
            Choice::icon_only(0, lucide::LAYOUT_GRID, "Grid"),
            Choice::icon_only(1, lucide::LIST, "List"),
            Choice::new(2, "Timeline"),
        ];
        ui.add(SegmentedControl::new(view, choices));
    });
}
