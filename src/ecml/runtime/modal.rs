//! Dialogs and drawers.
use super::Value;
use super::eval::{Access, Runtime};
use super::render::render;
use crate::ecml::style;
use crate::ecml::template::{ModalKind, ModalNode, Node};
use crate::{
    components::{dialog, drawer},
    theme::Theme,
};

/// A dialog or drawer, drawn over the screen and taking no space in `ui`. Every close
/// request, including `$close` in its content, writes false to its model, whose setter
/// may keep it open instead.
pub(super) fn render_modal<S: 'static>(
    node: &Node,
    modal: &ModalNode,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) {
    let Value::Bool(open) = rt.get(access, modal.model) else {
        unreachable!("validated bool model")
    };
    let id = rt.instance.with(&node.key);
    let title = modal
        .title
        .as_ref()
        .and_then(|t| rt.optional_text(access, Some(t)));
    let close_aria_label = rt.optional_text(access, modal.close_aria_label.as_ref());
    let aria_label = rt.optional_text(access, modal.aria_label.as_ref());
    let close_on_escape = rt.boolean(access, &modal.close_on_escape);
    let close_on_backdrop = rt.boolean(access, &modal.close_on_backdrop);
    let backdrop = modal
        .backdrop_color
        .as_ref()
        .map(|c| rt.value(access, c).get(theme));
    let outer_close = std::mem::replace(&mut rt.close_requested, false);
    let focus_before = std::mem::take(&mut rt.focus_inside);
    // The sections are drawn one after another, each needing the runtime.
    let cell = std::cell::RefCell::new((&mut *rt, &mut *access));
    let draw = |nodes: &[Node], ui: &mut egui::Ui| {
        let mut guard = cell.borrow_mut();
        let (rt, access) = &mut *guard;
        for node in nodes {
            render(node, ui, theme, rt, access);
        }
    };
    let (header, body, footer) = (&modal.header[..], &modal.body[..], &modal.footer[..]);
    let mut still_open = open;
    let response = match &modal.kind {
        ModalKind::Dialog { width, height } => {
            let mut style = dialog::DialogStyle::of(theme);
            if let Some(color) = backdrop {
                style.backdrop_color = color;
            }
            let (dialog, style) = {
                let mut guard = cell.borrow_mut();
                let (rt, access) = &mut *guard;
                let mut dialog = dialog::Dialog::new(id);
                if let Some(width) = width {
                    dialog = dialog.width(rt.optional_float(access, width).unwrap_or(0.0));
                }
                if let Some(height) = height {
                    dialog = dialog.height(rt.optional_float(access, height).unwrap_or(0.0));
                }
                (
                    dialog,
                    rt.style(access, theme, style, &style::DIALOG, &node.style),
                )
            };
            let mut dialog = dialog
                .style(style)
                .open(&mut still_open)
                .close_on_escape(close_on_escape)
                .close_on_backdrop(close_on_backdrop);
            dialog = match &title {
                Some(title) => dialog.title(title.as_str()),
                None if !header.is_empty() => dialog.header(|ui| draw(header, ui)),
                None => dialog,
            };
            if let Some(label) = &close_aria_label {
                dialog = dialog.close_aria_label(label.as_str());
            }
            if let Some(label) = &aria_label {
                dialog = dialog.aria_label(label.as_str());
            }
            if !footer.is_empty() {
                dialog = dialog.footer(|ui| draw(footer, ui));
            }
            dialog.show(ui.ctx(), |ui| draw(body, ui))
        }
        ModalKind::Drawer {
            side,
            width,
            animation_duration,
        } => {
            let mut style = drawer::DrawerStyle::of(theme);
            if let Some(color) = backdrop {
                style.backdrop_color = color;
            }
            let (drawer, style) = {
                let mut guard = cell.borrow_mut();
                let (rt, access) = &mut *guard;
                let mut drawer = drawer::Drawer::new(id).side(rt.value(access, side));
                if let Some(width) = width {
                    drawer = drawer.width(rt.float(access, width));
                }
                if let Some(duration) = animation_duration {
                    style.animation_duration = rt.float(access, duration);
                }
                (
                    drawer,
                    rt.style(access, theme, style, &style::DRAWER, &node.style),
                )
            };
            let mut drawer = drawer
                .style(style)
                .open(&mut still_open)
                .close_on_escape(close_on_escape)
                .close_on_backdrop(close_on_backdrop);
            drawer = match &title {
                Some(title) => drawer.title(title.as_str()),
                None if !header.is_empty() => drawer.header(|ui| draw(header, ui)),
                None => drawer,
            };
            if let Some(label) = &close_aria_label {
                drawer = drawer.close_aria_label(label.as_str());
            }
            if let Some(label) = &aria_label {
                drawer = drawer.aria_label(label.as_str());
            }
            if !footer.is_empty() {
                drawer = drawer.footer(|ui| draw(footer, ui));
            }
            drawer.show(ui.ctx(), |ui| draw(body, ui))
        }
    }
    .map(|r| r.response);
    drop(cell);
    let should_close = open && !still_open;
    let requested = std::mem::replace(&mut rt.close_requested, outer_close);
    if open && (should_close || requested) {
        rt.write(access, modal.model, Value::Bool(false));
    }
    if let (Some(name), Some(response)) = (&node.explicit_id, response) {
        rt.rects_now.insert(id, (response.rect, response.layer_id));
        if rt.focus_inside {
            rt.focus_within_now.insert(id);
        }
        rt.record_response(access, name, response);
    }
    rt.focus_inside |= focus_before;
}
