//! The built-in controls, one function per tag.
use super::eval::{Access, Runtime};
use super::form;
use super::render::render;
use super::{Error, Value};
use crate::ecml::style;
use crate::ecml::template::{Kind, LinkOpen, LinkVariant, Node, OptIcon, OptText};
use crate::{
    components::{
        avatar, badge, button, checkbox, field, icon, icon_button, link, navigation, progress,
        segmented_control, select, slider, switch, text, text_edit, tooltip,
    },
    theme::Theme,
};

pub(super) fn text<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Text {
        text: parts,
        style,
        selectable,
        click,
        double_click,
    } = &node.kind
    else {
        unreachable!()
    };
    let style = rt.text_style(access, theme, text::Style::new(theme), style);
    let mut options = text::Options::default();
    if let Some(selectable) = selectable {
        options = options.selectable(rt.boolean(access, selectable));
    }
    if click.is_some() || double_click.is_some() {
        // A double click would otherwise also select a word.
        options = options.selectable(false).sense(egui::Sense::click());
    }
    let response = text::render(ui, &rt.text(access, parts), style, options);
    if rt.first {
        // egui reports the second release of a double click as a click too,
        // as browsers do; the click handler runs first.
        if let (true, Some(click)) = (response.clicked(), click) {
            rt.handle(access, *click);
        }
        if let (true, Some(double_click)) = (response.double_clicked(), double_click) {
            rt.handle(access, *double_click);
        }
    }
    Some(response)
}
pub(super) fn button<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Button {
        text,
        size,
        variant,
        color,
        icon_left,
        icon_right,
        width,
        disabled,
        loading,
        spinner_side,
        aria_label,
        tooltip,
        click,
    } = &node.kind
    else {
        unreachable!()
    };
    let icon = |expr: &Option<OptIcon>| match expr
        .as_ref()
        .and_then(|expr| rt.optional_icon(access, expr))
    {
        Some(source) => button::ButtonIcon::Some(source),
        None => button::ButtonIcon::None,
    };
    let style = button::Style::new(
        theme,
        color.as_ref().map(|c| *(rt.value(access, c).0)(theme)),
        rt.value(access, size),
        rt.value(access, variant),
        icon(icon_left),
        icon(icon_right),
    );
    let style = style.width(width.as_ref().and_then(|w| rt.optional_float(access, w)));
    let style = rt.style(access, theme, style, &style::BUTTON, &node.style);
    let aria_label = rt.optional_text(access, aria_label.as_ref());
    let options = button::Options {
        // Disabled wins over loading: neither can be activated, but only a
        // loading button keeps focus.
        state: if rt.boolean(access, disabled) {
            button::ButtonState::Disable
        } else if rt.boolean(access, loading) {
            button::ButtonState::Loading
        } else {
            button::ButtonState::None
        },
        spinner_side: rt.value(access, spinner_side),
        aria_label: aria_label.as_deref(),
    };
    let response = button::render(ui, &rt.text(access, text), style, options);
    show_tooltip(&response, tooltip.as_ref(), theme, rt, access);
    if rt.first
        && response.clicked()
        && let Some(click) = click
    {
        rt.handle(access, *click);
    }
    Some(response)
}
pub(super) fn badge<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Badge {
        text,
        variant,
        color,
        icon_left,
        icon_right,
        loading,
        spinner_side,
        aria_label,
        click,
    } = &node.kind
    else {
        unreachable!()
    };
    let icon = |expr: &Option<OptIcon>| match expr
        .as_ref()
        .and_then(|expr| rt.optional_icon(access, expr))
    {
        Some(source) => button::ButtonIcon::Some(source),
        None => button::ButtonIcon::None,
    };
    let style = badge::Style::new(
        theme,
        color.as_ref().map(|c| *(rt.value(access, c).0)(theme)),
        rt.value(access, variant),
        icon(icon_left),
        icon(icon_right),
    );
    let style = rt.style(access, theme, style, &style::BADGE, &node.style);
    let aria_label = rt.optional_text(access, aria_label.as_ref());
    let options = badge::Options {
        loading: rt.boolean(access, loading),
        spinner_side: rt.value(access, spinner_side),
        aria_label: aria_label.as_deref(),
        // An avatar's rule: @click makes the badge a button that Tab reaches.
        sense: if click.is_some() {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    };
    let response = badge::render(ui, &rt.text(access, text), style, options);
    if rt.first
        && response.clicked()
        && let Some(click) = click
    {
        rt.handle(access, *click);
    }
    Some(response)
}
pub(super) fn icon_button<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::IconButton {
        icon,
        size,
        variant,
        color,
        aria_label,
        tooltip,
        click,
    } = &node.kind
    else {
        unreachable!()
    };
    let style = icon_button::Style::new(
        theme,
        color.as_ref().map(|c| *(rt.value(access, c).0)(theme)),
        rt.value(access, size),
        rt.value(access, variant),
    );
    let style = rt.style(access, theme, style, &style::ICON_BUTTON, &node.style);
    let source = rt.icon(access, icon);
    let aria_label = rt.text_expr(access, aria_label);
    let response = icon_button::render(ui, source, &aria_label, style);
    show_tooltip(&response, tooltip.as_ref(), theme, rt, access);
    if rt.first
        && response.clicked()
        && let Some(click) = click
    {
        rt.handle(access, *click);
    }
    Some(response)
}
pub(super) fn icon<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Icon {
        icon,
        box_size,
        icon_size,
        color,
        aria_label,
    } = &node.kind
    else {
        unreachable!()
    };
    let mut style = icon::Style::new(theme);
    if let Some(size) = box_size {
        style = style.box_size(rt.float(access, size));
    }
    if let Some(size) = icon_size {
        style = style.icon_size(rt.float(access, size));
    }
    if let Some(color) = color {
        style = style.color(rt.value(access, color).get(theme));
    }
    let aria_label = rt.optional_text(access, aria_label.as_ref());
    let mut options = icon::Options::default();
    if let Some(label) = &aria_label {
        options = options.aria_label(label);
    }
    Some(icon::render(ui, rt.icon(access, icon), style, options))
}
pub(super) fn link<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Link {
        text,
        href,
        open,
        variant,
        size,
        color,
        icon_right,
        aria_label,
        click,
    } = &node.kind
    else {
        unreachable!()
    };
    let scale = color.as_ref().map(|c| *(rt.value(access, c).0)(theme));
    let icon = icon_right
        .as_ref()
        .and_then(|expr| rt.optional_icon(access, expr));
    let style = match rt.value(access, variant) {
        LinkVariant::Button(variant) => {
            let icon = match icon {
                Some(source) => button::ButtonIcon::Some(source),
                None => button::ButtonIcon::None,
            };
            let size = rt.value(access, size);
            let style =
                button::Style::new(theme, scale, size, variant, button::ButtonIcon::None, icon);
            link::Style::button(style)
        }
        text_variant => {
            let mut style = if text_variant == LinkVariant::Subtle {
                link::Style::new_subtle(theme)
            } else {
                link::Style::new(theme)
            };
            // A theme scale colors the link as `button` colors its text.
            if let Some(scale) = scale {
                style = style.color(scale.normal()).hover_color(scale.l7);
            }
            if let Some(icon) = icon {
                style = style.icon_right(icon);
            }
            style
        }
    };
    let aria_label = rt.optional_text(access, aria_label.as_ref());
    let open = match rt.value(access, open) {
        LinkOpen::SameTab => Some(link::Target::SameTab),
        LinkOpen::NewTab => Some(link::Target::NewTab),
        LinkOpen::None => None,
    };
    let options = link::Options {
        open,
        aria_label: aria_label.as_deref(),
    };
    let href = rt.text_expr(access, href);
    let response = link::render(ui, &rt.text(access, text), &href, style, options);
    if rt.first
        && response.clicked()
        && let Some(click) = click
    {
        rt.handle(access, *click);
    }
    Some(response)
}
pub(super) fn avatar<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Avatar {
        name,
        url,
        size,
        click,
    } = &node.kind
    else {
        unreachable!()
    };
    let style = avatar::Style::new(theme, rt.value(access, size));
    let style = rt.style(access, theme, style, &style::AVATAR, &node.style);
    let url = rt.optional_text(access, url.as_ref()).unwrap_or_default();
    let mut options = avatar::Options::default();
    if click.is_some() {
        options = options.sense(egui::Sense::click());
    }
    let response = avatar::render(ui, url, rt.text_expr(access, name), style, options);
    if rt.first
        && response.clicked()
        && let Some(click) = click
    {
        rt.handle(access, *click);
    }
    Some(response)
}
pub(super) fn progress<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Progress {
        value,
        width,
        height,
        aria_label,
    } = &node.kind
    else {
        unreachable!()
    };
    let mut style = progress::Style::new(theme);
    if let Some(width) = width {
        style = style.width(rt.float(access, width));
    }
    if let Some(height) = height {
        style = style.height(rt.float(access, height));
    }
    let style = rt.style(access, theme, style, &style::PROGRESS, &node.style);
    let value = value.as_ref().and_then(|v| rt.optional_float(access, v));
    let aria_label = rt.optional_text(access, aria_label.as_ref());
    let mut options = progress::Options::default();
    if let Some(label) = &aria_label {
        options = options.aria_label(label);
    }
    Some(progress::render(ui, value, style, options))
}
pub(super) fn segmented_control<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::SegmentedControl {
        model,
        choices,
        color,
        animation,
        disabled,
        file,
        line,
        column,
    } = &node.kind
    else {
        unreachable!()
    };
    let choices = rt.choices(access, choices, (file, *line, *column), "choice");
    let Value::String(current) = rt.get(access, *model) else {
        unreachable!()
    };
    // Choices are told apart by index; a model matching none selects none.
    let mut selected = choices
        .iter()
        .position(|c| c.value == current)
        .unwrap_or(usize::MAX);
    let items: Vec<_> = choices
        .iter()
        .enumerate()
        .map(|(i, c)| match &c.icon {
            Some(icon) if c.icon_only => {
                segmented_control::Choice::icon_only(i, icon.clone(), &c.label)
            }
            Some(icon) => segmented_control::Choice::new(i, &c.label).icon(icon.clone()),
            None => segmented_control::Choice::new(i, &c.label),
        })
        .collect();
    let options = segmented_control::Options::default().disabled(rt.boolean(access, disabled));
    let mut base = match color {
        Some(color) => {
            segmented_control::Style::new_color(theme, *(rt.value(access, color).0)(theme))
        }
        None => segmented_control::Style::new(theme),
    };
    if let Some(animation) = animation {
        base = base.animation(rt.value(access, animation));
    }
    let style = rt.style(access, theme, base, &style::SEGMENTED_CONTROL, &node.style);
    let response = segmented_control::render(ui, &mut selected, &items, style, options);
    if response.changed()
        && let Some(value) = choices.get(selected).map(|c| &c.value)
    {
        rt.write(access, *model, Value::String(value.clone()));
    }
    Some(response)
}
pub(super) fn select<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Select {
        model,
        choices,
        size,
        color,
        width,
        popup_max_height,
        placeholder,
        disabled,
        is_invalid,
        aria_label,
        file,
        line,
        column,
    } = &node.kind
    else {
        unreachable!()
    };
    let choices = rt.choices(access, choices, (file, *line, *column), "choice");
    let current = match rt.get(access, *model) {
        Value::String(value) => Some(value),
        _ => None,
    };
    let selected = choices
        .iter()
        .position(|c| Some(&c.value) == current.as_ref());
    let mut style = select::Style::new(
        theme,
        color.as_ref().map(|c| *(rt.value(access, c).0)(theme)),
        rt.value(access, size),
    );
    style = style.width(width.as_ref().and_then(|w| rt.optional_float(access, w)));
    if let Some(height) = popup_max_height {
        style = style.popup_max_height(rt.float(access, height));
    }
    let style = rt.style(access, theme, style, &style::SELECT, &node.style);
    let placeholder = rt.optional_text(access, placeholder.as_ref());
    let aria_label = rt.optional_text(access, aria_label.as_ref());
    let mut options = select::Options::default()
        .disabled(rt.boolean(access, disabled))
        .is_invalid(rt.boolean(access, is_invalid) || std::mem::take(&mut rt.invalid));
    options.aria_label = aria_label.as_deref();
    if let Some(placeholder) = &placeholder {
        options = options.placeholder(placeholder);
    }
    // The popup belongs to this element, so selects never share one.
    let id = rt.instance.with(&node.key).with("ecml_select");
    let label = selected.map_or("", |i| choices[i].label.as_str());
    let mut chosen = None;
    let item_style = style.clone();
    let response = select::render(ui, id, label, style, options, |ui| {
        for (i, label) in choices.iter().map(|c| &c.label).enumerate() {
            if select::render_item(ui, label, selected == Some(i), &item_style, theme).clicked() {
                chosen = Some(i);
                egui::Popup::close_id(ui.ctx(), id);
            }
        }
    });
    if let Some(i) = chosen
        && selected != Some(i)
    {
        rt.write(access, *model, Value::String(choices[i].value.clone()));
    }
    Some(response)
}
pub(super) fn navigation<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Navigation {
        model,
        items,
        aria_label,
        current_kind,
        text_style,
        file,
        line,
        column,
    } = &node.kind
    else {
        unreachable!()
    };
    let items = rt.choices(access, items, (file, *line, *column), "nav_item");
    let current = match rt.get(access, *model) {
        Value::String(value) => Some(value),
        _ => None,
    };
    let mut style = navigation::Style::new(theme);
    let base = std::mem::replace(&mut style.text, text::Style::new(theme));
    style.text = rt.text_style(access, theme, base, text_style);
    let style = rt.style(access, theme, style, &style::NAVIGATION, &node.style);
    let options = navigation::Options::default().current_kind(rt.value(access, current_kind));
    let label = rt.text_expr(access, aria_label);
    let mut chosen = None;
    // Items are full-width rows, stacked whatever the parent's direction.
    let response = navigation::group(ui, &label, |ui| {
        ui.vertical(|ui| {
            for (i, item) in items.iter().enumerate() {
                let is_current = current.as_ref() == Some(&item.value);
                if navigation::render(ui, &item.label, is_current, style.clone(), options).clicked()
                {
                    chosen = Some(i);
                }
            }
        })
        .response
    });
    if let Some(i) = chosen
        && current.as_ref() != Some(&items[i].value)
    {
        rt.write(access, *model, Value::String(items[i].value.clone()));
    }
    Some(response)
}
pub(super) fn text_edit<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::TextEdit {
        model,
        size,
        variant,
        color,
        width,
        placeholder,
        disabled,
        read_only,
        is_invalid,
        input_type,
        password_toggle_aria_label,
        aria_label,
        multiline,
        autofocus,
        submit,
        cancel,
        blur,
    } = &node.kind
    else {
        unreachable!()
    };
    let Value::String(mut value) = rt.get(access, *model) else {
        unreachable!()
    };
    let disabled = rt.boolean(access, disabled);
    // Repeat the focus request of the frame it appeared in, before drawing:
    // on the web a field that draws unfocused can lose a late request.
    let node_id = rt.instance.with(&node.key);
    if rt.first
        && !disabled
        && let Some(widget) = rt.autofocus_retry.get(&node_id)
    {
        ui.memory_mut(|m| m.request_focus(*widget));
    }
    let style = text_edit::Style::new(
        theme,
        color.as_ref().map(|c| *(rt.value(access, c).0)(theme)),
        rt.value(access, size),
        rt.value(access, variant),
    );
    let style = style.width(width.as_ref().and_then(|w| rt.optional_float(access, w)));
    let style = rt.style(access, theme, style, &style::TEXT_EDIT, &node.style);
    let read_only = rt.boolean(access, read_only);
    let placeholder = rt
        .optional_text(access, placeholder.as_ref())
        .unwrap_or_default();
    let toggle_label = rt.optional_text(access, password_toggle_aria_label.as_ref());
    let aria_label = rt.optional_text(access, aria_label.as_ref());
    let mut options = text_edit::Options::default()
        .placeholder(&placeholder)
        .input_type(rt.value(access, input_type))
        .disabled(disabled)
        .is_invalid(rt.boolean(access, is_invalid) || std::mem::take(&mut rt.invalid))
        // Later passes of a frame must not apply the same typing again.
        .read_only(read_only || !rt.first);
    if let Some(label) = &toggle_label {
        options = options.password_toggle_aria_label(label);
    }
    options.aria_label = aria_label.as_deref();
    let response = match multiline {
        Some(lines) => {
            let rows = rt.number(access, &lines.rows);
            let style = match &lines.max_rows {
                Some(max) => style.max_rows(rt.optional_number(access, max).map(usize::from)),
                None => style,
            };
            text_edit::render_multiline(ui, &mut value, usize::from(rows), style, options)
        }
        None => text_edit::render(ui, &mut value, style, options),
    };
    if response.changed() {
        rt.write(access, *model, Value::String(value));
    }
    if rt.first && !disabled {
        if *autofocus {
            // Focus only when the control appears, not on every frame.
            if !rt.autofocused.contains(&response.id) {
                response.request_focus();
                rt.autofocus_retry_now.insert(node_id, response.id);
            }
            rt.autofocus_now.insert(response.id);
        }
        // egui keeps lost_focus() true for two frames, so with one pass per
        // frame one loss would fire twice. Skip a loss already reported on
        // the previous frame, unless the field was focused again since.
        let id = response.id;
        if response.has_focus() {
            rt.text_focus_now.insert(id);
        }
        if response.lost_focus() && (rt.text_focus.contains(&id) || !rt.lost_reported.contains(&id))
        {
            rt.lost_now.insert(id);
            // egui ends single-line editing on Enter and Escape; each focus
            // loss fires exactly one handler.
            let (enter, escape) = ui.input(|i| {
                (
                    i.key_pressed(egui::Key::Enter),
                    i.key_pressed(egui::Key::Escape),
                )
            });
            let handler = match (enter, escape) {
                (true, _) if submit.is_some() => {
                    // Keep typing in an entry field after submitting.
                    response.request_focus();
                    rt.text_focus_now.insert(response.id);
                    *submit
                }
                (false, true) if cancel.is_some() => *cancel,
                _ => *blur,
            };
            // A read-only field reports nothing, like a disabled one.
            if let (false, Some(handler)) = (read_only, handler) {
                rt.handle(access, handler);
            }
        }
    }
    Some(response)
}
pub(super) fn slider<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Slider {
        model,
        min,
        max,
        step,
        width,
        disabled,
        aria_label,
        file,
        line,
        column,
    } = &node.kind
    else {
        unreachable!()
    };
    let Value::F32(mut value) = rt.get(access, *model) else {
        unreachable!()
    };
    let (lo, hi) = (rt.float(access, min), rt.float(access, max));
    if hi <= lo && rt.runtime_error.is_none() {
        rt.runtime_error = Some(Error {
            file: file.to_string(),
            line: *line,
            column: *column,
            message: format!(
                "'max' is {hi:?}, but must be greater than 'min' ({lo:?}); the slider does not respond"
            ),
        });
    }
    let mut style = slider::Style::new(theme);
    if let Some(width) = width {
        style = style.width(rt.float(access, width));
    }
    let style = rt.style(access, theme, style, &style::SLIDER, &node.style);
    let aria_label = rt.optional_text(access, aria_label.as_ref());
    let mut options = slider::Options::default().disabled(rt.boolean(access, disabled));
    if let Some(step) = step {
        let step = rt.float(access, step);
        if step == 0.0 && rt.runtime_error.is_none() {
            rt.runtime_error = Some(Error {
                file: file.to_string(),
                line: *line,
                column: *column,
                message:
                    "'step' is 0.0, but must be greater than 0; one hundredth of the range is used"
                        .into(),
            });
        }
        if step > 0.0 {
            options = options.step(step);
        }
    }
    options.aria_label = aria_label.as_deref();
    let response = slider::render(ui, &mut value, lo..=hi, style, options);
    if response.changed() {
        rt.write(access, *model, Value::F32(value));
    }
    Some(response)
}
pub(super) fn switch<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Switch {
        model,
        size,
        color,
        disabled,
        aria_label,
    } = &node.kind
    else {
        unreachable!()
    };
    let Value::Bool(mut value) = rt.get(access, *model) else {
        unreachable!()
    };
    let color = color
        .as_ref()
        .map_or(theme.colors.primary, |c| *(rt.value(access, c).0)(theme));
    let style = match rt.value(access, size) {
        "sm" => switch::Style::new_sm_color(theme, color),
        "lg" => switch::Style::new_lg_color(theme, color),
        _ => switch::Style::new_md_color(theme, color),
    };
    let style = rt.style(access, theme, style, &style::SWITCH, &node.style);
    let aria_label = rt.optional_text(access, aria_label.as_ref());
    let options = switch::Options {
        disabled: rt.boolean(access, disabled),
        aria_label: aria_label.as_deref(),
    };
    let response = switch::render(ui, &mut value, style, options);
    if response.changed() {
        rt.write(access, *model, Value::Bool(value));
    }
    Some(response)
}
pub(super) fn checkbox<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Checkbox {
        model,
        label,
        label_style,
        size,
        color,
        disabled,
        indeterminate,
        aria_label,
    } = &node.kind
    else {
        unreachable!()
    };
    let Value::Bool(mut value) = rt.get(access, *model) else {
        unreachable!()
    };
    let color = color
        .as_ref()
        .map_or(theme.colors.primary, |c| *(rt.value(access, c).0)(theme));
    let mut style = match rt.value(access, size) {
        "sm" => checkbox::Style::new_sm_color(theme, color),
        "lg" => checkbox::Style::new_lg_color(theme, color),
        _ => checkbox::Style::new_md_color(theme, color),
    };
    let base = std::mem::replace(&mut style.label_style, text::Style::new(theme));
    style.label_style = rt.text_style(access, theme, base, label_style);
    let style = rt.style(access, theme, style, &style::CHECKBOX, &node.style);
    let aria_label = rt.optional_text(access, aria_label.as_ref());
    let options = checkbox::Options {
        disabled: rt.boolean(access, disabled),
        indeterminate: rt.boolean(access, indeterminate),
        aria_label: aria_label.as_deref(),
    };
    let label = rt.text(access, label);
    let response = if label.is_empty() {
        checkbox::render(ui, &mut value, style, options)
    } else {
        checkbox::render_with_label(ui, &mut value, &label, style, options)
    };
    if response.changed() {
        rt.write(access, *model, Value::Bool(value));
    }
    Some(response)
}
pub(super) fn field<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Field {
        validate,
        label,
        direction,
        label_width,
        label_style,
        control,
    } = &node.kind
    else {
        unreachable!()
    };
    let label = rt.optional_text(access, Some(label)).unwrap_or_default();
    let mut style = field::Style::new(theme).direction(rt.value(access, direction));
    if let Some(width) = label_width {
        style = style.label_width(rt.float(access, width));
    }
    let base = std::mem::replace(&mut style.label_style, text::Style::new(theme));
    style.label_style = rt.text_style(access, theme, base, label_style);
    let style = rt.style(access, theme, style, &style::FIELD, &node.style);
    let draw = |ui: &mut egui::Ui, rt: &mut Runtime<'_, S>, access: &mut Access<'_, S>| {
        field::render(
            ui,
            &label,
            |ui| {
                render(control, ui, theme, rt, access)
                    .expect("a field's control is always drawn and has a response")
            },
            style,
        )
    };
    if let Some(validate) = validate
        && !rt.forms.is_empty()
    {
        let key = rt.instance.with(&node.key);
        return form::render_field(ui, theme, rt, access, key, *validate, draw);
    }
    Some(draw(ui, rt, access).response)
}
/// Shows a `tooltip` attribute's text while `target` is hovered or keyboard-focused.
pub(super) fn show_tooltip<S: 'static>(
    target: &egui::Response,
    tooltip: Option<&OptText>,
    theme: &Theme,
    rt: &Runtime<'_, S>,
    access: &Access<'_, S>,
) {
    let Some(content) = rt.optional_text(access, tooltip) else {
        return;
    };
    tooltip::render(
        target,
        |ui| {
            text::render(ui, &content, text::Style::new(theme), Default::default());
        },
        &tooltip::Style::new(theme),
        Default::default(),
    );
}
