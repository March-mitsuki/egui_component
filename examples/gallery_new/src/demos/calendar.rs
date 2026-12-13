use super::{Draw, with_state};
use eframe::egui;
use egui_component::{
    components::calendar::{
        self, CaptionLayout, Date, Month, RangeSelection, Selection, State, Weekday, YearMonth,
    },
    theme::Theme,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("range", range)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    let today = Date::from_calendar_date(2026, Month::November, 17).unwrap();
    let initial = (Selection::Single(Some(today)), State::new(YearMonth::from_date(today)));
    with_state(ui, initial, |ui, (selection, state)| {
        let options = calendar::Options {
            caption_layout: CaptionLayout::Dropdowns,
            fixed_weeks: true,
            today: Some(today),
            ..Default::default()
        };
        let id = ui.scope_id().with("calendar");
        calendar::render(ui, id, selection, state, calendar::Style::new(theme), options);
    });
}

pub fn range(ui: &mut egui::Ui, theme: &Theme) {
    let today = Date::from_calendar_date(2026, Month::November, 17).unwrap();
    let initial = (
        Selection::Range(RangeSelection::Empty),
        State::new(YearMonth::from_date(today)),
    );
    // Two months side by side, with weekends disabled.
    let weekend = |d: Date| matches!(d.weekday(), Weekday::Saturday | Weekday::Sunday);
    with_state(ui, initial, |ui, (selection, state)| {
        let options = calendar::Options {
            number_of_months: 2,
            is_date_disabled: Some(&weekend),
            today: Some(today),
            ..Default::default()
        };
        let id = ui.scope_id().with("range");
        calendar::render(ui, id, selection, state, calendar::Style::new(theme), options);
    });
}
