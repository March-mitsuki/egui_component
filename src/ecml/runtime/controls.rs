//! The built-in controls, one function per tag.
use super::eval::{Access, Runtime};
use super::form;
use super::render::render;
use super::{Error, Value};
use crate::ecml::style;
use crate::ecml::template::{Kind, LinkOpen, LinkVariant, Node, OptIcon, OptText};
use crate::{
    components::button::ButtonStyle,
    components::{
        avatar, badge, button, checkbox, field, icon, icon_button, link, navigation, progress,
        segmented_control, select, slider, switch, text, text_edit, tooltip,
    },
    theme::{CheckboxSize, SwitchSize, Theme},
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
    } = &*node.kind
    else {
        unreachable!()
    };
    let base = text::TextStyle::of(theme, text::TextVariant::Body);
    let style = rt.text_style(access, theme, base, style);
    let mut widget = text::Text::new(rt.text(access, parts)).style(style);
    if let Some(selectable) = selectable {
        widget = widget.selectable(rt.boolean(access, selectable));
    }
    if click.is_some() || double_click.is_some() {
        // A double click would otherwise also select a word.
        widget = widget.selectable(false).sense(egui::Sense::click());
    }
    let response = ui.add(widget);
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
        click,
    } = &*node.kind
    else {
        unreachable!()
    };
    let icon = |expr: &Option<OptIcon>| {
        expr.as_ref()
            .and_then(|expr| rt.optional_icon(access, expr))
    };
    let (icon_left, icon_right) = (icon(icon_left), icon(icon_right));
    let base = style::ButtonLook {
        style: ButtonStyle::of(
            theme,
            rt.value(access, variant),
            color.as_ref().map(|c| *(rt.value(access, c).0)(theme)),
            rt.value(access, size),
        ),
        content_align: egui::Align::Center,
    };
    let look = rt.style(access, theme, base, &style::BUTTON, &node.style);
    let mut button = button::Button::new(rt.text(access, text))
        .style(look.style)
        .content_align(look.content_align)
        .loading(rt.boolean(access, loading))
        .spinner_side(rt.value(access, spinner_side));
    if let Some(icon) = icon_left {
        button = button.icon_left(icon);
    }
    if let Some(icon) = icon_right {
        button = button.icon_right(icon);
    }
    if let Some(width) = width.as_ref().and_then(|w| rt.optional_float(access, w)) {
        button = button.width(width);
    }
    if let Some(label) = rt.optional_text(access, aria_label.as_ref()) {
        button = button.aria_label(label);
    }
    // Disabled wins over loading: neither can be activated, but only a loading button
    // keeps focus.
    let response = ui.add_enabled(!rt.boolean(access, disabled), button);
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
    } = &*node.kind
    else {
        unreachable!()
    };
    let icon = |expr: &Option<OptIcon>| {
        expr.as_ref()
            .and_then(|expr| rt.optional_icon(access, expr))
    };
    let style = badge::BadgeStyle::of(
        theme,
        rt.value(access, variant),
        color.as_ref().map(|c| *(rt.value(access, c).0)(theme)),
    );
    let (icon_left, icon_right) = (icon(icon_left), icon(icon_right));
    let style = rt.style(access, theme, style, &style::BADGE, &node.style);
    let mut badge = badge::Badge::new(rt.text(access, text))
        .style(style)
        .loading(rt.boolean(access, loading))
        .spinner_side(rt.value(access, spinner_side));
    if let Some(icon) = icon_left {
        badge = badge.icon_left(icon);
    }
    if let Some(icon) = icon_right {
        badge = badge.icon_right(icon);
    }
    if let Some(label) = rt.optional_text(access, aria_label.as_ref()) {
        badge = badge.aria_label(label);
    }
    // An avatar's rule: @click makes the badge a button that Tab reaches.
    if click.is_some() {
        badge = badge.sense(egui::Sense::click());
    }
    let response = ui.add(badge);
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
        click,
    } = &*node.kind
    else {
        unreachable!()
    };
    let style = icon_button::IconButtonStyle::of(
        theme,
        rt.value(access, variant),
        color.as_ref().map(|c| *(rt.value(access, c).0)(theme)),
        rt.value(access, size),
    );
    let style = rt.style(access, theme, style, &style::ICON_BUTTON, &node.style);
    let source = rt.icon(access, icon);
    let aria_label = rt.text_expr(access, aria_label);
    let response = ui.add(icon_button::IconButton::new(source, aria_label).style(style));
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
    } = &*node.kind
    else {
        unreachable!()
    };
    let mut style = icon::IconStyle::of(theme);
    if let Some(size) = box_size {
        style.box_size = rt.float(access, size);
    }
    if let Some(size) = icon_size {
        style.icon_size = rt.float(access, size);
    }
    if let Some(color) = color {
        style.color = rt.value(access, color).get(theme);
    }
    let mut widget = icon::Icon::new(rt.icon(access, icon)).style(style);
    if let Some(label) = rt.optional_text(access, aria_label.as_ref()) {
        widget = widget.aria_label(label);
    }
    Some(ui.add(widget))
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
    } = &*node.kind
    else {
        unreachable!()
    };
    let scale = color.as_ref().map(|c| *(rt.value(access, c).0)(theme));
    let icon = icon_right
        .as_ref()
        .and_then(|expr| rt.optional_icon(access, expr));
    let mut link = link::Link::new(rt.text(access, text), rt.text_expr(access, href));
    link = match rt.value(access, variant) {
        LinkVariant::Button(variant) => {
            let size = rt.value(access, size);
            let mut style = ButtonStyle::of(theme, variant, scale, size);
            style.font = rt.style(access, theme, style.font, &style::LINK, &node.style);
            link.button(style)
        }
        text_variant => {
            let variant = if text_variant == LinkVariant::Subtle {
                link::LinkVariant::Subtle
            } else {
                link::LinkVariant::Text
            };
            let mut style = link::LinkStyle::of(theme, variant);
            style.font = rt.style(access, theme, style.font, &style::LINK, &node.style);
            // A theme scale colors the link as `button` colors its text.
            if let Some(scale) = scale {
                style.color = scale.normal();
                style.hover_color = scale.l7;
            }
            link.style(style)
        }
    };
    if let Some(icon) = icon {
        link = link.icon_right(icon);
    }
    if let Some(label) = rt.optional_text(access, aria_label.as_ref()) {
        link = link.aria_label(label);
    }
    let open = match rt.value(access, open) {
        LinkOpen::SameTab => Some(link::Target::SameTab),
        LinkOpen::NewTab => Some(link::Target::NewTab),
        LinkOpen::None => None,
    };
    let response = ui.add(link.open(open));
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
    } = &*node.kind
    else {
        unreachable!()
    };
    let style = avatar::AvatarStyle::of(theme, rt.value(access, size));
    let style = rt.style(access, theme, style, &style::AVATAR, &node.style);
    let mut avatar = avatar::Avatar::new(rt.text_expr(access, name)).style(style);
    if let Some(url) = rt.optional_text(access, url.as_ref())
        && !url.is_empty()
    {
        avatar = avatar.image(url);
    }
    if click.is_some() {
        avatar = avatar.sense(egui::Sense::click());
    }
    let response = ui.add(avatar);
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
    } = &*node.kind
    else {
        unreachable!()
    };
    let mut style = progress::ProgressStyle::of(theme);
    if let Some(width) = width {
        style.width = rt.float(access, width);
    }
    if let Some(height) = height {
        style.height = rt.float(access, height);
    }
    let style = rt.style(access, theme, style, &style::PROGRESS, &node.style);
    let value = value.as_ref().and_then(|v| rt.optional_float(access, v));
    let mut progress = progress::Progress::new(value).style(style);
    if let Some(label) = rt.optional_text(access, aria_label.as_ref()) {
        progress = progress.aria_label(label);
    }
    Some(ui.add(progress))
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
    } = &*node.kind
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
                segmented_control::Choice::icon_only(i, icon.clone(), c.label.as_str())
            }
            Some(icon) => segmented_control::Choice::new(i, c.label.as_str()).icon(icon.clone()),
            None => segmented_control::Choice::new(i, c.label.as_str()),
        })
        .collect();
    let color = color
        .as_ref()
        .map(|color| *(rt.value(access, color).0)(theme));
    let mut base = segmented_control::SegmentedControlStyle::of(theme, color);
    if let Some(animation) = animation {
        base.animation = rt.value(access, animation);
    }
    let style = rt.style(access, theme, base, &style::SEGMENTED_CONTROL, &node.style);
    let response = ui.add_enabled(
        !rt.boolean(access, disabled),
        segmented_control::SegmentedControl::new(&mut selected, items).style(style),
    );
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
    } = &*node.kind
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
    let size = rt.value(access, size);
    let mut style = select::SelectStyle::of(
        theme,
        color.as_ref().map(|c| *(rt.value(access, c).0)(theme)),
        size,
    );
    style.width = width.as_ref().and_then(|w| rt.optional_float(access, w));
    if let Some(height) = popup_max_height {
        style.popup_max_height = rt.float(access, height);
    }
    let style = rt.style(access, theme, style, &style::SELECT, &node.style);
    let placeholder = rt.optional_text(access, placeholder.as_ref());
    let aria_label = rt.optional_text(access, aria_label.as_ref());
    let invalid = rt.boolean(access, is_invalid) || std::mem::take(&mut rt.invalid);
    // The popup belongs to this element, so selects never share one.
    let id = rt.instance.with(&node.key).with("ecml_select");
    let label = selected.map_or("", |i| choices[i].label.as_str());
    let mut select = select::Select::new(id, label).style(style).invalid(invalid);
    if let Some(placeholder) = placeholder {
        select = select.hint_text(placeholder);
    }
    if let Some(aria_label) = aria_label {
        select = select.aria_label(aria_label);
    }
    let mut chosen = None;
    let response = ui
        .add_enabled_ui(!rt.boolean(access, disabled), |ui| {
            select
                .show(ui, |ui| {
                    for (i, label) in choices.iter().map(|c| &c.label).enumerate() {
                        if ui
                            .add(select::SelectItem::new(label, selected == Some(i)))
                            .clicked()
                        {
                            chosen = Some(i);
                            ui.close();
                        }
                    }
                })
                .response
        })
        .inner;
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
    } = &*node.kind
    else {
        unreachable!()
    };
    let items = rt.choices(access, items, (file, *line, *column), "nav_item");
    let current = match rt.get(access, *model) {
        Value::String(value) => Some(value),
        _ => None,
    };
    let mut style = navigation::NavigationItemStyle::of(theme);
    let base = std::mem::replace(
        &mut style.text,
        text::TextStyle::of(theme, text::TextVariant::Body),
    );
    style.text = rt.text_style(access, theme, base, text_style);
    let style = rt.style(access, theme, style, &style::NAVIGATION, &node.style);
    let current_kind = rt.value(access, current_kind);
    let label = rt.text_expr(access, aria_label);
    let mut chosen = None;
    // Items are full-width rows, stacked whatever the parent's direction.
    let response = navigation::Navigation::new(label)
        .show(ui, |ui| {
            ui.vertical(|ui| {
                for (i, item) in items.iter().enumerate() {
                    let is_current = current.as_ref() == Some(&item.value);
                    let item = navigation::NavigationItem::new(item.label.as_str())
                        .current(is_current)
                        .current_kind(current_kind)
                        .style(style.clone());
                    if ui.add(item).clicked() {
                        chosen = Some(i);
                    }
                }
            })
            .response
        })
        .inner;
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
        password,
        password_toggle_aria_label,
        aria_label,
        multiline,
        autofocus,
        submit,
        cancel,
        blur,
    } = &*node.kind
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
    let mut style = text_edit::TextEditStyle::of(
        theme,
        rt.value(access, variant),
        color.as_ref().map(|c| *(rt.value(access, c).0)(theme)),
        rt.value(access, size),
    );
    style.width = width.as_ref().and_then(|w| rt.optional_float(access, w));
    let mut style = rt.style(access, theme, style, &style::TEXT_EDIT, &node.style);
    let read_only = rt.boolean(access, read_only);
    let placeholder = rt
        .optional_text(access, placeholder.as_ref())
        .unwrap_or_default();
    let toggle_label = rt.optional_text(access, password_toggle_aria_label.as_ref());
    let aria_label = rt.optional_text(access, aria_label.as_ref());
    let invalid = rt.boolean(access, is_invalid) || std::mem::take(&mut rt.invalid);
    let password = rt.boolean(access, password);
    let rows = multiline.as_ref().map(|lines| {
        if let Some(max) = &lines.max_rows {
            style.max_rows = rt.optional_number(access, max).map(usize::from);
        }
        usize::from(rt.number(access, &lines.rows))
    });
    let mut edit = match rows {
        Some(rows) => text_edit::TextEdit::multiline(&mut value).desired_rows(rows),
        None => text_edit::TextEdit::singleline(&mut value),
    }
    .style(style)
    .hint_text(placeholder)
    .password(password)
    .invalid(invalid)
    // Later passes of a frame must not apply the same typing again.
    .read_only(read_only || !rt.first);
    if let Some(label) = toggle_label {
        edit = edit.password_toggle_aria_label(label);
    }
    if let Some(label) = aria_label {
        edit = edit.aria_label(label);
    }
    let response = ui.add_enabled(!disabled, edit);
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
    } = &*node.kind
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
    let mut style = slider::SliderStyle::of(theme);
    if let Some(width) = width {
        style.width = rt.float(access, width);
    }
    let style = rt.style(access, theme, style, &style::SLIDER, &node.style);
    let aria_label = rt.optional_text(access, aria_label.as_ref());
    let disabled = rt.boolean(access, disabled);
    let mut slider = slider::Slider::new(&mut value, lo..=hi).style(style);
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
            slider = slider.step(step);
        }
    }
    if let Some(label) = aria_label {
        slider = slider.aria_label(label);
    }
    let response = ui.add_enabled(!disabled, slider);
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
    } = &*node.kind
    else {
        unreachable!()
    };
    let Value::Bool(mut value) = rt.get(access, *model) else {
        unreachable!()
    };
    let color = color.as_ref().map(|c| *(rt.value(access, c).0)(theme));
    let size = match rt.value(access, size) {
        "sm" => SwitchSize::Sm,
        "lg" => SwitchSize::Lg,
        _ => SwitchSize::Md,
    };
    let style = switch::SwitchStyle::of(theme, size, color);
    let style = rt.style(access, theme, style, &style::SWITCH, &node.style);
    let mut switch = switch::Switch::new(&mut value).style(style);
    if let Some(label) = rt.optional_text(access, aria_label.as_ref()) {
        switch = switch.aria_label(label);
    }
    let response = ui.add_enabled(!rt.boolean(access, disabled), switch);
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
    } = &*node.kind
    else {
        unreachable!()
    };
    let Value::Bool(mut value) = rt.get(access, *model) else {
        unreachable!()
    };
    let color = color.as_ref().map(|c| *(rt.value(access, c).0)(theme));
    let size = match rt.value(access, size) {
        "sm" => CheckboxSize::Sm,
        "lg" => CheckboxSize::Lg,
        _ => CheckboxSize::Md,
    };
    let mut style = checkbox::CheckboxStyle::of(theme, size, color);
    let base = std::mem::replace(
        &mut style.label_style,
        text::TextStyle::of(theme, text::TextVariant::Body),
    );
    style.label_style = rt.text_style(access, theme, base, label_style);
    let style = rt.style(access, theme, style, &style::CHECKBOX, &node.style);
    let mut checkbox = checkbox::Checkbox::new(&mut value, rt.text(access, label))
        .style(style)
        .indeterminate(rt.boolean(access, indeterminate));
    if let Some(label) = rt.optional_text(access, aria_label.as_ref()) {
        checkbox = checkbox.aria_label(label);
    }
    let response = ui.add_enabled(!rt.boolean(access, disabled), checkbox);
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
    } = &*node.kind
    else {
        unreachable!()
    };
    let label = rt.optional_text(access, Some(label)).unwrap_or_default();
    let mut style = field::FieldStyle::of(theme);
    style.direction = rt.value(access, direction);
    if let Some(width) = label_width {
        style.label_width = rt.float(access, width);
    }
    let base = std::mem::replace(
        &mut style.label_style,
        text::TextStyle::of(theme, text::TextVariant::Body),
    );
    style.label_style = rt.text_style(access, theme, base, label_style);
    let style = rt.style(access, theme, style, &style::FIELD, &node.style);
    let draw = |ui: &mut egui::Ui, rt: &mut Runtime<'_, S>, access: &mut Access<'_, S>| {
        field::Field::new(label.clone())
            .style(style.clone())
            .show(ui, |ui| {
                render(control, ui, theme, rt, access)
                    .expect("a field's control is always drawn and has a response")
            })
    };
    if let Some(validate) = validate
        && !rt.forms.is_empty()
    {
        let key = rt.instance.with(&node.key);
        return form::render_field(ui, theme, rt, access, key, *validate, draw);
    }
    Some(draw(ui, rt, access).response)
}
/// Shows a `<tooltip>`'s text while `target` is hovered or keyboard-focused.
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
    tooltip::Tooltip::new(target)
        .style(tooltip::TooltipStyle::of(theme))
        .show(|ui| {
            ui.add(
                text::Text::new(&content)
                    .style(text::TextStyle::of(theme, text::TextVariant::Body)),
            );
        });
}
