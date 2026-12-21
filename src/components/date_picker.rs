//! Select-like date picker backed by a [`Calendar`](calendar::Calendar). Selection
//! updates immediately; Escape/outside clicks close the popup without rolling back a
//! partial range. On opening, a nonempty selection determines the visible month.
//!
//! ```
//! use egui_component::components::{calendar::{Month, Selection, YearMonth}, date_picker::DatePicker};
//! # fn show(ui: &mut egui::Ui) {
//! // Store selection and month in the application between frames.
//! let mut selection = Selection::Single(None);
//! let mut month = YearMonth::new(2026, Month::November).unwrap();
//! if ui.add(DatePicker::new(&mut selection, &mut month).id_salt("birthday")).changed() {
//!     // Consume the selected date.
//! }
//! # }
//! ```
use super::{
    calendar::{self, Config, RangeSelection, Selection, YearMonth, config_methods},
    select,
};
use crate::theme::{SelectSize, Theme};
use egui::{Id, Response, Ui, Widget};

/// How a [`DatePicker`] looks.
#[derive(Clone, Debug, PartialEq)]
pub struct DatePickerStyle {
    /// Trigger look, and the popup's frame, alignment and gap.
    pub trigger: select::SelectStyle,
    pub calendar: calendar::CalendarStyle,
}
style_builder! {
    /// The theme's date picker.
    DatePickerStyle => DatePickerStyleBuilder {
    }
    |theme, b| DatePickerStyle::of(theme)
}

impl DatePickerStyle {
    pub(crate) fn of(theme: &Theme) -> Self {
        let mut calendar = calendar::CalendarStyle::of(theme);
        // The popup frame owns the outer border.
        calendar.stroke = egui::Stroke::NONE;
        Self {
            trigger: select::SelectStyle {
                width: Some(280.0),
                ..select::SelectStyle::of(theme, Some(theme.colors.primary), SelectSize::Md)
            },
            calendar,
        }
    }
}

/// A select-like trigger showing the selection, opening a [`Calendar`](calendar::Calendar)
/// in a popup. Bound like a calendar to a [`Selection`] and its visible month;
/// `Response::changed` reports selection changes. Disable it with `ui.add_enabled`.
#[must_use = "add it with `ui.add(..)`"]
pub struct DatePicker<'a> {
    selection: &'a mut Selection,
    month: &'a mut YearMonth,
    id_salt: egui::IdSalt,
    style: Option<DatePickerStyle>,
    placeholder: String,
    format_selection: Option<&'a dyn Fn(&Selection) -> String>,
    close_on_selection: bool,
    config: Config<'a>,
}
impl<'a> DatePicker<'a> {
    pub fn new(selection: &'a mut Selection, month: &'a mut YearMonth) -> Self {
        Self {
            selection,
            month,
            id_salt: egui::IdSalt::new("date_picker"),
            style: None,
            placeholder: "Select date".to_owned(),
            format_selection: None,
            close_on_selection: true,
            config: Config::default(),
        }
    }

    /// Tells date pickers in the same `Ui` apart. Defaults to `"date_picker"`.
    pub fn id_salt(mut self, id_salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = egui::IdSalt::new(id_salt);
        self
    }

    /// Defaults to `DatePickerStyle::builder().build(ui)`.
    pub fn style(mut self, style: DatePickerStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Shown while nothing is selected. Defaults to "Select date".
    pub fn hint_text(mut self, hint_text: impl Into<String>) -> Self {
        self.placeholder = hint_text.into();
        self
    }

    /// The trigger text of a nonempty selection, including an unfinished range.
    /// Defaults to [`default_format`].
    pub fn format_selection(mut self, format_selection: &'a dyn Fn(&Selection) -> String) -> Self {
        self.format_selection = Some(format_selection);
        self
    }

    /// Close once a date, or both ends of a range, are chosen. Defaults to `true`.
    pub fn close_on_selection(mut self, close_on_selection: bool) -> Self {
        self.close_on_selection = close_on_selection;
        self
    }

    config_methods!('a);

    /// Whether the date picker with `id_salt` in `ui` is open.
    pub fn is_open(ui: &Ui, id_salt: impl egui::AsIdSalt) -> bool {
        let id = ui.make_persistent_id(egui::IdSalt::new(id_salt));
        ui.data(|d| d.get_temp(open_id(id))).unwrap_or(false)
    }
}
impl Widget for DatePicker<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        show(self, ui).response
    }
}

fn open_id(id: Id) -> Id {
    id.with("open")
}

struct DatePickerResponse {
    response: Response,
    #[cfg_attr(not(test), allow(dead_code))]
    selection_finished: bool,
    #[cfg_attr(not(test), allow(dead_code))]
    open_changed: bool,
}
pub fn default_format(selection: &Selection) -> String {
    match selection {
        Selection::Single(Some(d)) => d.to_string(),
        Selection::Range(RangeSelection::Start(d)) => format!("{d} – …"),
        Selection::Range(RangeSelection::Complete { start, end }) => {
            format!("{} – {}", start.min(end), start.max(end))
        }
        _ => String::new(),
    }
}
fn anchor(selection: &Selection) -> Option<calendar::Date> {
    match selection {
        Selection::Single(d) => *d,
        Selection::Range(RangeSelection::Start(d)) => Some(*d),
        Selection::Range(RangeSelection::Complete { start, end }) => Some(*start.min(end)),
        _ => None,
    }
}
fn show(picker: DatePicker<'_>, ui: &mut Ui) -> DatePickerResponse {
    let DatePicker {
        selection,
        month,
        id_salt,
        style,
        placeholder,
        format_selection,
        close_on_selection,
        config,
    } = picker;
    let style = style.unwrap_or_else(|| DatePickerStyle::builder().build(ui));
    let id = ui.make_persistent_id(id_salt);
    let before = *selection;
    let was_open = ui
        .data(|d| d.get_temp(id.with("was_open")))
        .unwrap_or(false);
    let mut open = ui.data(|d| d.get_temp(open_id(id))).unwrap_or(false);
    let enabled = ui.is_enabled();
    if !enabled {
        open = false;
    }
    let trigger = select::Trigger {
        placeholder: &placeholder,
        invalid: false,
        aria_label: None,
    };
    let label = if anchor(selection).is_some() {
        format_selection.map_or_else(|| default_format(selection), |f| f(selection))
    } else {
        String::new()
    };
    let mut response = ui
        .push_id(id, |ui| {
            select::render_trigger(ui, &label, &style.trigger, &trigger, open)
        })
        .inner;
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_has_popup(egui::accesskit::HasPopup::Dialog);
    });
    if enabled && response.clicked() {
        open = !open;
    }
    if open
        && !was_open
        && let Some(date) = anchor(selection)
    {
        *month = YearMonth::from_date(date);
    }
    let mut finished = false;
    // A Calendar select opens a separate foreground popup. Its clicks are not
    // outside-clicks for the containing date picker, even when it closes this frame.
    let child_popup_open = ui
        .data(|d| d.get_temp(id.with("caption_popup_open")))
        .unwrap_or(false);
    let mut caption_popup_open = false;
    egui::Popup::from_response(&response)
        .id(id.with("popup"))
        .open_bool(&mut open)
        .align(style.trigger.popup_align)
        .gap(style.trigger.popup_gap)
        .frame(style.trigger.popup_frame)
        // Interior clicks (including range starts and navigation) must not close the picker.
        .close_behavior(if child_popup_open {
            egui::PopupCloseBehavior::IgnoreClicks
        } else {
            egui::PopupCloseBehavior::CloseOnClickOutside
        })
        .show(|ui| {
            // Like `aria-haspopup="dialog"` on the trigger: the calendar is a
            // non-modal dialog. egui already gives the popup's area that role.
            let popup = super::utils::area_node(ui, &[egui::UiKind::Popup]);
            ui.ctx().accesskit_node_builder(popup, |node| {
                node.set_role(egui::Role::Dialog);
            });
            let mut state = calendar::State::new(*month);
            let result = calendar::render(
                ui,
                id.with("calendar"),
                selection,
                &mut state,
                style.calendar,
                config,
            );
            *month = state.visible_month;
            caption_popup_open = state.caption_popup_open;
            finished = result.selection_finished;
        });
    if finished && close_on_selection {
        open = false;
    }
    if was_open && !open {
        response.request_focus();
    }
    if before != *selection {
        response.mark_changed();
    }
    ui.data_mut(|d| {
        d.insert_temp(open_id(id), open);
        d.insert_temp(id.with("was_open"), open);
        d.insert_temp(id.with("caption_popup_open"), caption_popup_open);
    });
    DatePickerResponse {
        response,
        selection_finished: finished,
        open_changed: was_open != open,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use calendar::{Date, Month};
    use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
    struct Harness {
        ctx: egui::Context,
        month: YearMonth,
        selection: Selection,
        disabled: bool,
        close: bool,
        open: bool,
        id: Id,
    }
    impl Harness {
        fn new(range: bool) -> Self {
            Self {
                ctx: Default::default(),
                month: YearMonth::new(2026, Month::November).unwrap(),
                selection: if range {
                    Selection::Range(RangeSelection::Empty)
                } else {
                    Selection::Single(None)
                },
                disabled: false,
                close: true,
                open: false,
                id: Id::NULL,
            }
        }
        fn frame(&mut self, events: Vec<Event>) -> (DatePickerResponse, egui::FullOutput) {
            let theme =
                crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                    .unwrap();
            let mut result = None;
            let Self {
                ctx,
                month,
                selection,
                disabled,
                close,
                open,
                id,
            } = self;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 800.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    ui.add_enabled_ui(!*disabled, |ui| {
                        let picker = DatePicker::new(selection, month)
                            .id_salt("picker")
                            .style(DatePickerStyle::of(&theme.light))
                            .close_on_selection(*close)
                            .caption_layout(calendar::CaptionLayout::Dropdowns)
                            .year_range(2026..=2028);
                        result = Some(show(picker, ui));
                        *open = DatePicker::is_open(ui, "picker");
                        *id = ui.make_persistent_id(egui::IdSalt::new("picker"));
                    });
                },
            );
            output.textures_delta.clear();
            (result.unwrap(), output)
        }
        fn click(&mut self, pos: Pos2) -> (DatePickerResponse, egui::FullOutput) {
            self.frame(vec![Event::PointerMoved(pos)]);
            self.frame(vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            }]);
            self.frame(vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }])
        }
        fn open(&mut self) -> egui::FullOutput {
            let (r, _) = self.frame(vec![]);
            let (r, _) = self.click(r.response.rect.center());
            assert!(r.open_changed && self.open);
            self.frame(vec![]).1
        }
    }
    fn position(output: &egui::FullOutput, label: &str) -> Pos2 {
        output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::epaint::Shape::Text(t) if t.galley.text() == label => {
                    Some(t.pos + t.galley.size() / 2.0)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing label {label}"))
    }
    #[test]
    fn single_commits_closes_and_reopens_at_selection() {
        let mut h = Harness::new(false);
        let output = h.open();
        let (r, _) = h.click(position(&output, "17"));
        assert!(r.response.changed() && r.selection_finished && r.open_changed);
        assert!(!h.open);
        h.month = YearMonth::new(2020, Month::January).unwrap();
        h.open();
        assert_eq!(h.month, YearMonth::new(2026, Month::November).unwrap());
    }
    #[test]
    fn range_navigation_does_not_close_parent_and_escape_keeps_start() {
        let mut h = Harness::new(true);
        let output = h.open();
        let (r, _) = h.click(position(&output, "17"));
        assert!(r.response.changed() && !r.selection_finished && h.open);
        let output = h.frame(vec![]).1;
        h.click(position(&output, "November"));
        let output = h.frame(vec![]).1;
        h.click(position(&output, "January"));
        h.frame(vec![]);
        assert!(h.open, "month selection must not close the picker");
        assert_eq!(h.month.month(), Month::January);
        let (r, _) = h.frame(vec![Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        assert!(r.open_changed && !h.open);
        assert_eq!(
            h.selection,
            Selection::Range(RangeSelection::Start(
                Date::from_calendar_date(2026, Month::November, 17).unwrap()
            ))
        );
    }
    #[test]
    fn range_finishes_on_second_click_and_can_stay_open() {
        let mut h = Harness::new(true);
        h.close = false;
        let output = h.open();
        h.click(position(&output, "17"));
        let output = h.frame(vec![]).1;
        let (r, _) = h.click(position(&output, "20"));
        assert!(r.selection_finished && r.response.changed() && h.open);
        h.click(Pos2::new(900.0, 700.0));
        assert!(!h.open);
    }
    #[test]
    fn disabled_trigger_cannot_open() {
        let mut h = Harness::new(false);
        h.disabled = true;
        let (r, _) = h.frame(vec![]);
        h.click(r.response.rect.center());
        assert!(!h.open);
        let id = h.id;
        h.ctx.data_mut(|d| d.insert_temp(open_id(id), true));
        h.frame(vec![]);
        assert!(!h.open);
    }
    #[test]
    fn range_default_closes_only_on_completion() {
        let mut h = Harness::new(true);
        let output = h.open();
        h.click(position(&output, "17"));
        assert!(h.open);
        let output = h.frame(vec![]).1;
        let (r, _) = h.click(position(&output, "20"));
        assert!(r.selection_finished && r.open_changed && !h.open);
    }
    #[test]
    fn keyboard_opens_and_escape_closes_without_changing_value() {
        let mut h = Harness::new(false);
        let (r, _) = h.frame(vec![]);
        r.response.request_focus();
        h.frame(vec![]);
        let event = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let (r, _) = h.frame(vec![event(egui::Key::Enter)]);
        assert!(h.open && r.open_changed && !r.response.changed());
        let (r, _) = h.frame(vec![event(egui::Key::Escape)]);
        assert!(!h.open && r.open_changed && !r.response.changed());
    }
}
