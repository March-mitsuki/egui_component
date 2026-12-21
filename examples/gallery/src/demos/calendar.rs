use super::{Draw, with_state};
use eframe::egui;
use egui_component::components::calendar::{
    Calendar, CaptionLayout, Date, Month, RangeSelection, Selection, Weekday, YearMonth,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("range", range)];

pub fn preview(ui: &mut egui::Ui) {
    let today = Date::from_calendar_date(2026, Month::November, 17).unwrap();
    let initial = (Selection::Single(Some(today)), YearMonth::from_date(today));
    with_state(ui, initial, |ui, (selection, month)| {
        let calendar = Calendar::new(selection, month)
            .caption_layout(CaptionLayout::Dropdowns)
            .fixed_weeks(true)
            .today(today);
        ui.add(calendar);
    });
}

pub fn range(ui: &mut egui::Ui) {
    let today = Date::from_calendar_date(2026, Month::November, 17).unwrap();
    let initial = (
        Selection::Range(RangeSelection::Empty),
        YearMonth::from_date(today),
    );
    // Two months side by side, with weekends disabled.
    let weekend = |d: Date| matches!(d.weekday(), Weekday::Saturday | Weekday::Sunday);
    with_state(ui, initial, |ui, (selection, month)| {
        let calendar = Calendar::new(selection, month)
            .number_of_months(2)
            .is_date_disabled(&weekend)
            .today(today);
        ui.add(calendar);
    });
}
