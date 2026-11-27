//! A compact choice group composed from themed buttons.
use crate::{components::button, theme::Theme};

/// Behavior of [`render`], separate from visual styling.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    pub disabled: bool,
}
impl Options {
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Clone)]
pub struct Style {
    pub selected: button::Style,
    pub unselected: button::Style,
}
impl Style {
    pub fn new(theme: &Theme) -> Self {
        Self {
            selected: button::Style::new_surface_sm_color(theme, theme.colors.primary),
            unselected: button::Style::new_ghost_sm(theme),
        }
    }
}
/// A single-select group, like a WAI-ARIA radio group: the group is one Tab
/// stop (the selected choice, or the first if none is selected), and the arrow
/// keys move the selection, wrapping at the ends. Returns a changed response
/// when a different choice is activated.
pub fn render<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    value: &mut T,
    choices: &[(T, &str)],
    style: Style,
    options: Options,
) -> egui::Response {
    let mut changed = false;
    let tab_index = choices
        .iter()
        .position(|(choice, _)| *choice == *value)
        .unwrap_or(0);
    let group = ui
        .add_enabled_ui(!options.disabled, |ui| {
            let body = |ui: &mut egui::Ui| {
                // Keyed by the choice's own widget ID, so sibling groups cannot
                // take each other's request.
                let pending_key = egui::Id::unique("egui_component_segmented_pending_focus");
                let pending = ui.data(|d| d.get_temp::<egui::Id>(pending_key));
                let mut target = None;
                let mut focus_next = None;
                let mut ids = Vec::with_capacity(choices.len());
                for (index, (choice, label)) in choices.iter().enumerate() {
                    let selected = *value == *choice;
                    let button_style = if selected {
                        style.selected.clone()
                    } else {
                        style.unselected.clone()
                    };
                    let state = if ui.is_enabled() {
                        button::ButtonState::None
                    } else {
                        button::ButtonState::Disable
                    };
                    let response = button::render_inner(
                        ui,
                        label,
                        button_style,
                        button::Options::default().state(state),
                        index == tab_index,
                    );
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::Role::RadioButton,
                            ui.is_enabled(),
                            selected,
                            *label,
                        )
                    });
                    ids.push(response.id);
                    if pending == Some(response.id) {
                        response.request_focus();
                        ui.data_mut(|d| d.remove::<egui::Id>(pending_key));
                    }
                    if response.clicked() {
                        // Like clicking a radio button, a click also focuses the
                        // choice so the arrow keys work afterwards.
                        ui.data_mut(|d| d.insert_temp(pending_key, response.id));
                        ui.ctx().request_repaint();
                        if !selected {
                            target = Some(index);
                        }
                    }
                    if response.has_focus() {
                        let step = ui.input_mut(|i| {
                            let mut step = 0isize;
                            for (key, delta) in [
                                (egui::Key::ArrowRight, 1),
                                (egui::Key::ArrowDown, 1),
                                (egui::Key::ArrowLeft, -1),
                                (egui::Key::ArrowUp, -1),
                            ] {
                                if i.consume_key(egui::Modifiers::NONE, key) {
                                    step += delta;
                                }
                            }
                            step
                        });
                        if step != 0 {
                            let len = choices.len() as isize;
                            let next = (index as isize + step).rem_euclid(len) as usize;
                            target = Some(next);
                            // egui also moves focus with the arrow keys; cancel that move.
                            ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
                            focus_next = Some(next);
                        }
                    }
                }
                if let Some(next) = focus_next {
                    // The new choice becomes the Tab stop next pass; focus it then.
                    ui.data_mut(|d| d.insert_temp(pending_key, ids[next]));
                    ui.ctx().request_repaint();
                }
                if let Some(index) = target
                    && *value != choices[index].0
                {
                    *value = choices[index].0;
                    changed = true;
                }
            };
            if !ui.layout().prefer_right_to_left() {
                return ui.horizontal_wrapped(body).response;
            }
            // egui's horizontal layouts follow a right-to-left parent, which would
            // reverse the choices and their arrow keys. Keep them left to right and
            // place the group at the end with last pass's width, as egui's sizing
            // passes do; a pass whose width changed is discarded. Choices do not
            // wrap here, so a pass that starts too narrow still measures them all.
            let size_id = ui.next_auto_id().with("egui_component_segmented_size");
            let cached = ui.data(|d| d.get_temp::<egui::Vec2>(size_id));
            let layout = egui::Layout::left_to_right(egui::Align::Center);
            let response = ui
                .allocate_ui_with_layout(cached.unwrap_or_default(), layout, body)
                .response;
            let size = response.rect.size();
            if cached != Some(size) {
                ui.data_mut(|d| d.insert_temp(size_id, size));
                ui.ctx()
                    .request_discard("segmented control measured its width");
            }
            response
        })
        .inner;
    ui.ctx()
        .accesskit_node_builder(group.id, |node| node.set_role(egui::Role::RadioGroup));
    let mut response = group;
    if changed {
        response.mark_changed();
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::UiTheme;
    use egui::{Event, Key, Modifiers, RawInput};

    #[test]
    fn group_is_one_tab_stop_and_arrows_move_selection() {
        let ctx = egui::Context::default();
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let key = |key, modifiers| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let mut value = 1;
        // Returns which widget has focus: Some(choice index), or None for the
        // button after the group.
        let run = |events: Vec<Event>, value: &mut i32| {
            let mut after = egui::Id::NULL;
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    ui.horizontal(|ui| {
                        render(
                            ui,
                            value,
                            &[(0, "A"), (1, "B"), (2, "C")],
                            Style::new(&theme),
                            Default::default(),
                        );
                    });
                    // A disabled sibling must not take the group's focus requests.
                    render(
                        ui,
                        &mut value.clone(),
                        &[(0, "A"), (1, "B"), (2, "C")],
                        Style::new(&theme),
                        Options::default().disabled(true),
                    );
                    after = button::render(
                        ui,
                        "After",
                        button::Style::new_ghost_sm(&theme),
                        Default::default(),
                    )
                    .id;
                },
            )
            .textures_delta
            .clear();
            let focused = ctx.memory(|m| m.focused());
            (focused, after)
        };
        let tab = |m| key(Key::Tab, m);
        run(vec![], &mut value);
        run(vec![tab(Modifiers::NONE)], &mut value);
        let (selected_b, after) = run(vec![], &mut value);
        assert!(
            selected_b.is_some() && selected_b != Some(after),
            "Tab lands on B"
        );
        run(vec![key(Key::ArrowRight, Modifiers::NONE)], &mut value);
        assert_eq!(value, 2, "ArrowRight selects C");
        let (focused_c, _) = run(vec![], &mut value);
        assert!(
            focused_c.is_some() && focused_c != selected_b,
            "focus follows selection"
        );
        run(vec![key(Key::ArrowRight, Modifiers::NONE)], &mut value);
        assert_eq!(value, 0, "wraps to A");
        run(vec![], &mut value);
        run(vec![tab(Modifiers::NONE)], &mut value);
        let (focused, after) = run(vec![], &mut value);
        assert_eq!(focused, Some(after), "Tab leaves the group in one step");
    }

    #[test]
    fn pointer_click_focuses_choice_so_arrows_work() {
        let ctx = egui::Context::default();
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let choices = [(0, "Light"), (1, "Dark"), (2, "Compare")];
        let mut value = 0;
        let rect = std::cell::Cell::new(egui::Rect::NOTHING);
        let run = |events: Vec<Event>, value: &mut i32| {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    rect.set(
                        render(ui, value, &choices, Style::new(&theme), Default::default()).rect,
                    );
                    render(
                        ui,
                        &mut value.clone(),
                        &choices,
                        Style::new(&theme),
                        Options::default().disabled(true),
                    );
                },
            )
            .textures_delta
            .clear();
        };
        run(vec![], &mut value);
        let pos = egui::pos2(rect.get().left() + 8.0, rect.get().center().y);
        let button = |pressed| Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        // Browsers can deliver press and release in the same frame.
        for events in [
            vec![Event::PointerMoved(pos)],
            vec![button(true), button(false)],
            vec![],
        ] {
            run(events, &mut value);
        }
        let right = Event::Key {
            key: Key::ArrowRight,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        run(vec![right], &mut value);
        assert_eq!(value, 1);
    }

    #[test]
    fn choices_keep_their_order_at_the_end_of_a_right_to_left_row() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let mut value = 0;
        let (mut row, mut group) = (egui::Rect::NOTHING, egui::Rect::NOTHING);
        let mut order = vec![];
        for _ in 0..2 {
            let output = ctx.run_ui(RawInput::default(), |ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    row = ui.max_rect();
                    let choices = [(0, "A"), (1, "B"), (2, "C")];
                    group = render(
                        ui,
                        &mut value,
                        &choices,
                        Style::new(&theme),
                        Default::default(),
                    )
                    .rect;
                });
            });
            let mut output = output;
            output.textures_delta.clear();
            let mut radios: Vec<_> = output
                .platform_output
                .accesskit_update
                .unwrap()
                .nodes
                .into_iter()
                .filter(|(_, n)| n.role() == egui::accesskit::Role::RadioButton)
                .map(|(_, n)| (n.bounds().unwrap().x0, n.label().unwrap().to_owned()))
                .collect();
            radios.sort_by(|a, b| a.0.total_cmp(&b.0));
            order = radios.into_iter().map(|(_, label)| label).collect();
        }
        assert_eq!(order, ["A", "B", "C"], "drawn left to right");
        assert!(
            (group.right() - row.right()).abs() < 0.5,
            "{group:?} ends the row {row:?}"
        );
    }
}
