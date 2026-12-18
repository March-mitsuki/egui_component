//! A compact choice group composed from themed buttons, on a track with an indicator
//! that slides to the selected choice.
use crate::{
    animation::Spring,
    components::button,
    theme::{Color, Theme},
};
use egui::{Color32, CornerRadius, Sense, Stroke, StrokeKind};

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
    /// The selected choice. Its background and border are drawn as the indicator, which
    /// slides to the choice the user picks; its text color is the selected text's.
    pub selected: button::Style,
    pub unselected: button::Style,
    /// The track behind the choices.
    pub track_fill: Color32,
    pub track_stroke: Stroke,
    pub track_corner_radius: CornerRadius,
    /// Space between the track's edge and the choices.
    pub track_padding: f32,
    /// Space between two choices.
    pub gap: f32,
    /// How the indicator slides to a new choice; `None` moves it at once. It stays on
    /// the track when the spring overshoots.
    pub animation: Option<Spring>,
}
impl Style {
    /// Choices on a muted track, the selected one on a sliding pill in the primary
    /// color.
    pub fn new(theme: &Theme) -> Self {
        Self::new_color(theme, theme.colors.primary)
    }

    /// Like [`Style::new`], with the indicator in `color`.
    pub fn new_color(theme: &Theme, color: Color) -> Self {
        let padding = 3.0;
        let height = (theme.button.md.size - padding * 2.0).max(theme.button.xs.size);
        let item = |style: button::Style| {
            style
                .height(height)
                .text_size(theme.button.md.text_size)
                .icon_size(theme.button.md.icon_size)
                .corner_radius(CornerRadius::same(theme.corner_radius.md as u8))
        };
        let mut unselected = item(button::Style::new_ghost_sm(theme));
        unselected.palette.text_color = theme.colors.fg.subtle;
        unselected.palette.hover_bg = theme.colors.gray.l1;
        unselected.palette.active_bg = theme.colors.gray.l2;
        Self {
            selected: item(button::Style::new_solid_sm_color(theme, color)),
            unselected,
            track_fill: theme.colors.gray.l0,
            track_stroke: Stroke::NONE,
            track_corner_radius: CornerRadius::same(theme.corner_radius.lg as u8),
            track_padding: padding,
            gap: 2.0,
            animation: Some(Spring::SNAPPY),
        }
    }

    pub fn track_fill(mut self, color: Color32) -> Self {
        self.track_fill = color;
        self
    }

    pub fn track_stroke(mut self, stroke: Stroke) -> Self {
        self.track_stroke = stroke;
        self
    }

    pub fn track_corner_radius(mut self, corner_radius: CornerRadius) -> Self {
        self.track_corner_radius = corner_radius;
        self
    }

    pub fn track_padding(mut self, padding: f32) -> Self {
        self.track_padding = padding;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn animation(mut self, animation: Option<Spring>) -> Self {
        self.animation = animation;
        self
    }
}
/// One option of a segmented control: the value choosing it writes, and what it shows.
///
/// Every choice has a label. A text choice shows it, a choice with [`Choice::icon`]
/// shows an icon before it, and an [`Choice::icon_only`] choice shows the icon alone,
/// as a square, and gives screen readers the label. The three may be mixed in one
/// group. A `(value, label)` pair converts into a text choice.
#[derive(Clone)]
pub struct Choice<'a, T> {
    value: T,
    label: &'a str,
    icon: Option<egui::ImageSource<'static>>,
    icon_only: bool,
}
impl<'a, T> Choice<'a, T> {
    /// A choice that shows `label`.
    pub fn new(value: T, label: &'a str) -> Self {
        Self {
            value,
            label,
            icon: None,
            icon_only: false,
        }
    }
    /// A square choice that shows `icon` alone; screen readers announce it by `label`.
    pub fn icon_only(value: T, icon: egui::ImageSource<'static>, label: &'a str) -> Self {
        Self {
            value,
            label,
            icon: Some(icon),
            icon_only: true,
        }
    }
    /// Shows `icon` before the label. On an [`Choice::icon_only`] choice it replaces
    /// the icon.
    pub fn icon(mut self, icon: egui::ImageSource<'static>) -> Self {
        self.icon = Some(icon);
        self
    }
}
impl<'a, T> From<(T, &'a str)> for Choice<'a, T> {
    fn from((value, label): (T, &'a str)) -> Self {
        Self::new(value, label)
    }
}
/// A single-select group, like a WAI-ARIA radio group: the group is one Tab stop (the
/// selected choice, or the first if none is selected), and the arrow keys move the
/// selection, wrapping at the ends. Returns a changed response when a different choice
/// is activated.
///
/// `choices` are [`Choice`]s, or `(value, label)` pairs for text alone:
///
/// ```ignore
/// segmented_control::render(ui, &mut view, &[
///     Choice::new(View::Home, "Home").icon(lucide::HOUSE),
///     Choice::icon_only(View::Grid, lucide::LAYOUT_GRID, "Grid view"),
///     Choice::new(View::List, "List"),
/// ], style, options);
/// segmented_control::render(ui, &mut range, &[(Range::Day, "Day"), (Range::Week, "Week")], style, options);
/// ```
///
/// Icons take the selected text color where the indicator is, as text does.
pub fn render<'a, T: Copy + PartialEq + 'a, C: Clone + Into<Choice<'a, T>>>(
    ui: &mut egui::Ui,
    value: &mut T,
    choices: &[C],
    style: Style,
    options: Options,
) -> egui::Response {
    let choices: Vec<Choice<'a, T>> = choices.iter().cloned().map(Into::into).collect();
    group(ui, value, &choices, style, options)
}

fn group<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    value: &mut T,
    choices: &[Choice<'_, T>],
    style: Style,
    options: Options,
) -> egui::Response {
    let mut changed = false;
    let tab_index = choices
        .iter()
        .position(|choice| choice.value == *value)
        .unwrap_or(0);
    let group = ui
        .add_enabled_ui(!options.disabled, |ui| {
            let body = |ui: &mut egui::Ui| {
                ui.spacing_mut().item_spacing.x = style.gap;
                // Painted once the selected choice's place is known, under the choices.
                let indicator = ui.painter().add(egui::Shape::Noop);
                let mut selected_rect = None;
                // Keyed by the choice's own widget ID, so sibling groups cannot
                // take each other's request.
                let pending_key = egui::Id::unique("egui_component_segmented_pending_focus");
                let pending = ui.data(|d| d.get_temp::<egui::Id>(pending_key));
                let mut target = None;
                let mut focus_next = None;
                let mut ids = Vec::with_capacity(choices.len());
                let mut rects = Vec::with_capacity(choices.len());
                // The shapes each choice paints, to recolor its text where the
                // indicator is.
                let layer = ui.layer_id();
                let mut painted = Vec::with_capacity(choices.len());
                for (index, choice) in choices.iter().enumerate() {
                    let label = choice.label;
                    let selected = *value == choice.value;
                    let mut button_style = if selected {
                        // The indicator draws the background and border, and the text
                        // takes the selected color where the indicator is, below.
                        let mut selected = style.selected.clone();
                        selected.palette.normal_bg = Color32::TRANSPARENT;
                        selected.palette.hover_bg = Color32::TRANSPARENT;
                        selected.palette.active_bg = Color32::TRANSPARENT;
                        selected.palette.stroke = Stroke::NONE;
                        selected.palette.text_color = style.unselected.palette.text_color;
                        selected
                    } else {
                        style.unselected.clone()
                    };
                    let state = if ui.is_enabled() {
                        button::ButtonState::None
                    } else {
                        button::ButtonState::Disable
                    };
                    let start = ui
                        .ctx()
                        .graphics(|g| g.get(layer).map_or(0, |list| list.next_idx().0));
                    if let Some(icon) = &choice.icon {
                        button_style.icon_left = button::ButtonIcon::Some(icon.clone());
                    }
                    // An icon-only choice is a square that shows the icon alone.
                    let text = if choice.icon_only {
                        button_style.width = Some(button_style.height);
                        ""
                    } else {
                        label
                    };
                    let response = button::render_inner(
                        ui,
                        text,
                        button_style,
                        button::Options::default().state(state).aria_label(label),
                        index == tab_index,
                    );
                    let end = ui
                        .ctx()
                        .graphics(|g| g.get(layer).map_or(0, |list| list.next_idx().0));
                    painted.push(start..end);
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::Role::RadioButton,
                            ui.is_enabled(),
                            selected,
                            label,
                        )
                    });
                    ids.push(response.id);
                    rects.push(response.rect);
                    if selected {
                        selected_rect = Some(response.rect);
                    }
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
                if let (Some(target), Some(first)) = (selected_rect, ids.first()) {
                    let id = first.with("egui_component_segmented_indicator");
                    let rect = match style.animation {
                        Some(spring) => {
                            let [left, right] = [target.left(), target.right()];
                            let start = rects.first().map_or(left, |r| r.left());
                            let end = rects.last().map_or(right, |r| r.right());
                            // Measured from the track's start, so only a new choice
                            // moves it: when the whole control moves, as when a page
                            // scrolls or centers it, the indicator moves with it.
                            let moved = crate::animation::animate_vec2(
                                ui.ctx(),
                                id,
                                egui::vec2(left - start, right - start),
                                spring,
                            ) + egui::vec2(start, start);
                            // An overshoot stays on the track.
                            let (left, right) = (moved.x.max(start), moved.y.min(end));
                            egui::Rect::from_x_y_ranges(left..=right.max(left), target.y_range())
                        }
                        None => target,
                    };
                    let palette = &style.selected.palette;
                    let fade = |c: Color32| {
                        if ui.is_enabled() {
                            c
                        } else {
                            c.gamma_multiply(0.5)
                        }
                    };
                    // Text changes color only where the indicator has reached: the text
                    // outside it keeps the unselected color, and a copy in the selected
                    // color is drawn inside it.
                    let text_color = if ui.is_enabled() {
                        style.selected.palette.text_color
                    } else {
                        style.selected.palette.text_color.gamma_multiply(0.4)
                    };
                    let clip = ui.clip_rect();
                    let outside = [
                        egui::Rect::from_x_y_ranges(clip.left()..=rect.left(), clip.y_range()),
                        egui::Rect::from_x_y_ranges(rect.right()..=clip.right(), clip.y_range()),
                    ];
                    let inside = clip.intersect(rect);
                    ui.ctx().graphics_mut(|g| {
                        let list = g.entry(layer);
                        for range in &painted {
                            for i in range.clone() {
                                let mut text = None;
                                list.mutate_shape(egui::layers::ShapeIdx(i), |clipped| {
                                    let recolored = match &clipped.shape {
                                        egui::Shape::Text(shape)
                                            if shape.visual_bounding_rect().intersects(rect) =>
                                        {
                                            let mut selected = shape.clone();
                                            selected.override_text_color = Some(text_color);
                                            Some(selected.into())
                                        }
                                        // An icon: an image tinted with the text color.
                                        egui::Shape::Rect(shape)
                                            if shape.brush.is_some()
                                                && shape.rect.intersects(rect) =>
                                        {
                                            let mut selected = shape.clone();
                                            selected.fill = text_color;
                                            Some(egui::Shape::Rect(selected))
                                        }
                                        _ => None,
                                    };
                                    if let Some(selected) = recolored {
                                        text = Some((
                                            clipped.clip_rect,
                                            clipped.shape.clone(),
                                            selected,
                                        ));
                                        clipped.clip_rect = clipped.clip_rect.intersect(outside[0]);
                                    }
                                });
                                let Some((own_clip, shape, selected)) = text else {
                                    continue;
                                };
                                list.add(own_clip.intersect(outside[1]), shape);
                                list.add(own_clip.intersect(inside), selected);
                            }
                        }
                    });
                    ui.painter().set(
                        indicator,
                        egui::epaint::RectShape::new(
                            rect,
                            style.selected.corner_radius,
                            fade(palette.normal_bg),
                            Stroke::new(palette.stroke.width, fade(palette.stroke.color)),
                            StrokeKind::Inside,
                        ),
                    );
                }
                if let Some(next) = focus_next {
                    // The new choice becomes the Tab stop next pass; focus it then.
                    ui.data_mut(|d| d.insert_temp(pending_key, ids[next]));
                    ui.ctx().request_repaint();
                }
                if let Some(index) = target
                    && *value != choices[index].value
                {
                    *value = choices[index].value;
                    changed = true;
                }
            };
            let track = egui::Frame::NONE
                .fill(style.track_fill)
                .stroke(style.track_stroke)
                .corner_radius(style.track_corner_radius)
                .inner_margin(egui::Margin::same(style.track_padding.round() as i8));
            let body = |ui: &mut egui::Ui| {
                let fill = if ui.is_enabled() {
                    style.track_fill
                } else {
                    style.track_fill.gamma_multiply(0.5)
                };
                track.fill(fill).show(ui, |ui| ui.horizontal(body)).response
            };
            if !ui.layout().prefer_right_to_left() {
                return body(ui);
            }
            // egui's horizontal layouts follow a right-to-left parent, which would
            // reverse the choices and their arrow keys. Keep them left to right and
            // place the group at the end with last pass's width, as egui's sizing
            // passes do; a pass whose width changed is discarded.
            let size_id = ui.next_auto_id().with("egui_component_segmented_size");
            let cached = ui.data(|d| d.get_temp::<egui::Vec2>(size_id));
            // Placed as a widget of that size is, so it lines up with its neighbors
            // in the row; a child `Ui` sat lower than buttons beside it.
            let (rect, _) = ui.allocate_exact_size(cached.unwrap_or_default(), Sense::hover());
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(rect)
                    .layout(egui::Layout::left_to_right(egui::Align::Min)),
            );
            let response = body(&mut child);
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

    /// In a right-to-left row, as at the end of a header, the group lines up with a
    /// button of its height beside it.
    #[test]
    fn group_lines_up_with_its_neighbors_at_the_end_of_a_row() {
        let ctx = egui::Context::default();
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let mut value = 0;
        let (mut button, mut group) = (egui::Rect::NOTHING, egui::Rect::NOTHING);
        for _ in 0..3 {
            let mut output = ctx.run_ui(RawInput::default(), |ui| {
                ui.horizontal(|ui| {
                    ui.label("left");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label("link");
                        let height = theme.button.md.size;
                        button = ui
                            .allocate_exact_size(egui::vec2(height, height), Sense::click())
                            .0;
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
            });
            output.textures_delta.clear();
        }
        assert!(
            (group.center().y - button.center().y).abs() < 0.5,
            "{group:?} is centered with {button:?}"
        );
        assert!((group.height() - button.height()).abs() < 0.5);
    }

    /// The indicator's rect and the text shapes drawn at `time`, with `value` selected.
    fn indicator_frame(
        ctx: &egui::Context,
        style: &Style,
        value: i32,
        time: f64,
    ) -> (egui::Rect, Vec<egui::epaint::ClippedShape>) {
        let choices = [(0, "First"), (1, "Second"), (2, "Third")];
        let mut output = ctx.run_ui(
            RawInput {
                time: Some(time),
                ..Default::default()
            },
            |ui| {
                render(
                    ui,
                    &mut { value },
                    &choices,
                    style.clone(),
                    Default::default(),
                );
            },
        );
        output.textures_delta.clear();
        let fill = style.selected.palette.normal_bg;
        let indicator = output
            .shapes
            .iter()
            .find_map(|c| match &c.shape {
                egui::Shape::Rect(r) if r.fill == fill => Some(r.rect),
                _ => None,
            })
            .expect("indicator drawn");
        let texts = output
            .shapes
            .into_iter()
            .filter(|c| matches!(c.shape, egui::Shape::Text(_)))
            .collect();
        (indicator, texts)
    }

    #[test]
    fn the_indicator_springs_to_the_choice_and_recolors_text_on_its_way() {
        let ctx = egui::Context::default();
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let style = Style::new(&theme);
        let selected_color = style.selected.palette.text_color;
        let (start, _) = indicator_frame(&ctx, &style, 0, 0.0);
        let (end_target, _) = indicator_frame(&egui::Context::default(), &style, 2, 0.0);
        // Three frames at 60 per second.
        indicator_frame(&ctx, &style, 2, 1.0 / 60.0);
        indicator_frame(&ctx, &style, 2, 2.0 / 60.0);
        let (mid, texts) = indicator_frame(&ctx, &style, 2, 0.05);
        assert!(
            mid.left() > start.left() && mid.left() < end_target.left(),
            "{mid:?}"
        );
        // Selected-colored text is drawn only inside the indicator, and the rest of the
        // labels keep the unselected color outside it.
        let recolored: Vec<_> = texts
            .iter()
            .filter(|c| match &c.shape {
                egui::Shape::Text(t) => t.override_text_color == Some(selected_color),
                _ => false,
            })
            .collect();
        assert!(!recolored.is_empty());
        for c in &recolored {
            assert!(
                mid.expand(0.5).contains_rect(c.clip_rect),
                "{:?} {mid:?}",
                c.clip_rect
            );
        }
        assert!(texts.iter().any(|c| c.clip_rect.left() >= mid.right() - 0.5
            && match &c.shape {
                egui::Shape::Text(t) => t.visual_bounding_rect().right() > mid.right(),
                _ => false,
            }));
        // It comes to rest on the choice, never past the track's ends.
        let mut time = 0.05;
        let mut last = mid;
        while time < 2.0 {
            time += 1.0 / 60.0;
            last = indicator_frame(&ctx, &style, 2, time).0;
            assert!(last.right() <= end_target.right() + 0.01, "{last:?}");
        }
        assert_eq!(last, end_target);
    }

    /// The indicator's rect with the control drawn by `place`, which puts it somewhere
    /// on a `width`-wide screen, at `time`.
    fn placed_indicator(
        ctx: &egui::Context,
        style: &Style,
        width: f32,
        time: f64,
        place: impl Fn(&mut egui::Ui, &mut dyn FnMut(&mut egui::Ui)),
    ) -> egui::Rect {
        let choices = [(0, "First"), (1, "Second"), (2, "Third")];
        let mut output = ctx.run_ui(
            RawInput {
                time: Some(time),
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, 600.0),
                )),
                ..Default::default()
            },
            |ui| {
                place(ui, &mut |ui| {
                    render(ui, &mut 2, &choices, style.clone(), Default::default());
                })
            },
        );
        output.textures_delta.clear();
        let fill = style.selected.palette.normal_bg;
        output
            .shapes
            .iter()
            .find_map(|c| match &c.shape {
                egui::Shape::Rect(r) if r.fill == fill => Some(r.rect),
                _ => None,
            })
            .expect("indicator drawn")
    }

    #[test]
    fn the_indicator_moves_with_the_control_without_animating() {
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let style = Style::new(&theme);
        // Each case moves the whole control on the second frame, 16 ms later: the
        // indicator must sit on its choice at once, as a fresh control's does.
        type Place = Box<dyn Fn(&mut egui::Ui, &mut dyn FnMut(&mut egui::Ui), usize)>;
        let cases: [(&str, [f32; 2], Place); 3] = [
            // A container that centers its content once it knows its size, as the
            // gallery's demo canvas does.
            (
                "shifted",
                [800.0, 800.0],
                Box::new(|ui, draw, frame| {
                    let dx = if frame == 0 { 0.0 } else { 240.0 };
                    let rect =
                        egui::Rect::from_min_size(egui::pos2(dx, 40.0), egui::vec2(400.0, 100.0));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| draw(ui));
                }),
            ),
            // A page scrolled by 300 points.
            (
                "scrolled",
                [800.0, 800.0],
                Box::new(|ui, draw, frame| {
                    egui::ScrollArea::vertical()
                        .vertical_scroll_offset(if frame == 0 { 0.0 } else { 300.0 })
                        .show(ui, |ui| {
                            ui.add_space(500.0);
                            draw(ui);
                            ui.add_space(1000.0);
                        });
                }),
            ),
            // A control centered in a window made wider.
            (
                "resized",
                [800.0, 1200.0],
                Box::new(|ui, draw, _| {
                    let width = ui.ctx().content_rect().width();
                    let rect = egui::Rect::from_min_size(
                        egui::pos2((width - 400.0) / 2.0, 40.0),
                        egui::vec2(400.0, 100.0),
                    );
                    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| draw(ui));
                }),
            ),
        ];
        for (name, widths, place) in &cases {
            let ctx = egui::Context::default();
            placed_indicator(&ctx, &style, widths[0], 0.0, |ui, draw| place(ui, draw, 0));
            let moved = placed_indicator(&ctx, &style, widths[1], 0.016, |ui, draw| {
                place(ui, draw, 1)
            });
            let fresh = egui::Context::default();
            let target = placed_indicator(&fresh, &style, widths[1], 0.0, |ui, draw| {
                place(ui, draw, 1)
            });
            assert!(
                (moved.min - target.min).length() < 0.01
                    && (moved.max - target.max).length() < 0.01,
                "{name}: {moved:?} should be {target:?}"
            );
        }
    }

    #[test]
    fn without_animation_the_indicator_moves_at_once() {
        let ctx = egui::Context::default();
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let style = Style::new(&theme).animation(None);
        indicator_frame(&ctx, &style, 0, 0.0);
        let (moved, _) = indicator_frame(&ctx, &style, 2, 0.01);
        let (target, _) = indicator_frame(&egui::Context::default(), &style, 2, 0.0);
        assert_eq!(moved, target);
    }

    #[test]
    fn icon_choices_are_squares_whose_icon_takes_the_selected_color() {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let style = Style::new(&theme);
        let selected_color = style.selected.palette.text_color;
        let icon = egui::include_image!("../../assets/icons/close.svg");
        let mut rect = egui::Rect::NOTHING;
        let mut shapes = Vec::new();
        for _ in 0..3 {
            let mut output = ctx.run_ui(RawInput::default(), |ui| {
                rect = render(
                    ui,
                    &mut 1,
                    &[
                        Choice::icon_only(0, icon.clone(), "List"),
                        Choice::icon_only(1, icon.clone(), "Grid"),
                    ],
                    style.clone(),
                    Default::default(),
                )
                .rect;
            });
            output.textures_delta.clear();
            shapes = output.shapes;
        }
        let side = style.selected.height;
        let padding = style.track_padding;
        assert!(
            (rect.width() - (2.0 * side + style.gap + 2.0 * padding)).abs() < 0.5,
            "{rect:?}"
        );
        let tinted: Vec<_> = shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Rect(r) if r.brush.is_some() => Some((c.clip_rect, r.fill)),
                _ => None,
            })
            .collect();
        // The selected icon has a copy in the selected color, drawn inside the indicator.
        assert!(
            tinted
                .iter()
                .any(|(clip, fill)| *fill == selected_color && clip.left() > rect.center().x),
            "{tinted:?}"
        );
    }

    #[test]
    fn icon_text_and_icon_only_choices_mix_in_one_group() {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let style = Style::new(&theme).animation(None);
        let icon = egui::include_image!("../../assets/icons/close.svg");
        let choices = [
            Choice::new(0, "Home").icon(icon.clone()),
            Choice::icon_only(1, icon.clone(), "Grid view"),
            Choice::new(2, "List"),
        ];
        let mut shapes = Vec::new();
        for _ in 0..3 {
            let mut output = ctx.run_ui(RawInput::default(), |ui| {
                render(ui, &mut 2, &choices, style.clone(), Default::default());
            });
            output.textures_delta.clear();
            shapes = output.shapes;
        }
        let text = |label: &str| {
            shapes.iter().find_map(|c| match &c.shape {
                egui::Shape::Text(t) if t.galley.text() == label => Some(t.visual_bounding_rect()),
                _ => None,
            })
        };
        // Home and List show their labels; the icon-only choice shows none.
        let home = text("Home").expect("Home shows its label");
        let list = text("List").expect("List shows its label");
        assert!(text("Grid view").is_none());
        let icons: Vec<egui::Rect> = shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Rect(r) if r.brush.is_some() => Some(r.rect),
                _ => None,
            })
            .collect();
        // Home's icon sits just before its text, and the icon-only choice's between
        // Home and List.
        assert_eq!(icons.len(), 2, "{icons:?}");
        assert!(icons[0].right() <= home.left() && home.left() - icons[0].right() < 12.0);
        assert!(icons[1].left() > home.right() && icons[1].right() < list.left());
    }

    #[test]
    fn an_icon_only_choice_is_named_by_its_label() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        egui_extras::install_image_loaders(&ctx);
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let icon = egui::include_image!("../../assets/icons/close.svg");
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            render(
                ui,
                &mut 0,
                &[
                    Choice::new(0, "Home").icon(icon.clone()),
                    Choice::icon_only(1, icon.clone(), "Grid view"),
                ],
                Style::new(&theme),
                Default::default(),
            );
        });
        output.textures_delta.clear();
        let update = output
            .platform_output
            .accesskit_update
            .expect("accesskit is on");
        let names: Vec<String> = update
            .nodes
            .iter()
            .filter(|(_, node)| node.role() == egui::accesskit::Role::RadioButton)
            .filter_map(|(_, node)| node.label().map(str::to_owned))
            .collect();
        assert_eq!(names, ["Home", "Grid view"]);
    }
}
