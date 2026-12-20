use super::{Draw, with_state};
use eframe::egui;
use egui_component::components::{
    calendar::{CaptionLayout, Date, Month, RangeSelection, Selection, YearMonth},
    date_picker::{DatePicker, DatePickerStyle},
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("range", range)];

pub fn preview(ui: &mut egui::Ui) {
    let today = Date::from_calendar_date(2026, Month::November, 17).unwrap();
    let initial = (Selection::Single(None), YearMonth::from_date(today));
    with_state(ui, initial, |ui, (selection, month)| {
        let picker = DatePicker::new(selection, month)
            .id_salt("date")
            .hint_text("Pick a date")
            .caption_layout(CaptionLayout::Dropdowns)
            .today(today);
        ui.add(picker);
    });
}

pub fn range(ui: &mut egui::Ui) {
    let today = Date::from_calendar_date(2026, Month::November, 17).unwrap();
    let initial = (
        Selection::Range(RangeSelection::Empty),
        YearMonth::from_date(today),
    );
    let format = |selection: &Selection| match selection {
        Selection::Range(RangeSelection::Start(start)) => format!("{start} – …"),
        Selection::Range(RangeSelection::Complete { start, end }) => format!("{start} – {end}"),
        _ => String::new(),
    };
    with_state(ui, initial, |ui, (selection, month)| {
        let mut style = DatePickerStyle::builder().build(ui);
        style.trigger.width = Some(320.0);
        let picker = DatePicker::new(selection, month)
            .id_salt("range")
            .style(style)
            .hint_text("Pick a range")
            .format_selection(&format)
            .number_of_months(2)
            .today(today);
        ui.add(picker);
    });
}
