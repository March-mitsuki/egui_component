//! Dialogs and drawers.
use super::Value;
use super::eval::{Access, Runtime};
use super::render::render;
use crate::ecml::style;
use crate::ecml::template::{ModalKind, ModalNode, Node};
use crate::{
    components::{dialog, drawer, modal},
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
    enum Style {
        Dialog(dialog::Style),
        Drawer(drawer::Style),
    }
    let style = match &modal.kind {
        ModalKind::Dialog { width, height } => {
            let mut style = dialog::Style::new(theme);
            if let Some(width) = width {
                style.size.0 = rt.optional_float(access, width).unwrap_or(0.0);
            }
            if let Some(height) = height {
                style.size.1 = rt.optional_float(access, height).unwrap_or(0.0);
            }
            if let Some(color) = backdrop {
                style.backdrop_color = color;
            }
            Style::Dialog(rt.style(access, theme, style, &style::DIALOG, &node.style))
        }
        ModalKind::Drawer {
            side,
            width,
            animation_duration,
        } => {
            let mut style = drawer::Style::new(theme).side(rt.value(access, side));
            if let Some(width) = width {
                style.width = rt.float(access, width);
            }
            if let Some(duration) = animation_duration {
                style.animation_duration = rt.float(access, duration);
            }
            if let Some(color) = backdrop {
                style.backdrop_color = color;
            }
            Style::Drawer(rt.style(access, theme, style, &style::DRAWER, &node.style))
        }
    };
    let outer_close = std::mem::replace(&mut rt.close_requested, false);
    let focus_before = std::mem::take(&mut rt.focus_inside);
    // The slots are drawn one after another, each needing the runtime.
    let cell = std::cell::RefCell::new((&mut *rt, &mut *access));
    let draw = |nodes: &[Node], ui: &mut egui::Ui| {
        let mut guard = cell.borrow_mut();
        let (rt, access) = &mut *guard;
        for node in nodes {
            render(node, ui, theme, rt, access);
        }
    };
    let header = title.as_deref().map(|title| {
        let options = modal::HeaderOptions {
            close_aria_label: close_aria_label.as_deref().unwrap_or("Close"),
        };
        (title, options)
    });
    let sections = [&modal.header[..], &modal.body[..], &modal.footer[..]];
    let (should_close, response) = match style {
        Style::Dialog(style) => {
            let options = dialog::Options {
                aria_label: aria_label.as_deref(),
                close_on_escape,
                close_on_backdrop,
            };
            let r = dialog::render(
                ui.ctx(),
                id,
                open,
                |slots| fill_slots(slots, theme, header, sections, &draw),
                style,
                options,
            );
            (r.should_close(), r.response)
        }
        Style::Drawer(style) => {
            let options = drawer::Options {
                aria_label: aria_label.as_deref(),
                close_on_escape,
                close_on_backdrop,
            };
            let r = drawer::render(
                ui.ctx(),
                id,
                open,
                |slots| fill_slots(slots, theme, header, sections, &draw),
                style,
                options,
            );
            (r.should_close(), r.response)
        }
    };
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
/// The standard header from a title, or the `#header` slot's nodes; then the body
/// and footer, each registered only when it has content.
fn fill_slots<'a>(
    slots: &mut modal::Slots<'a>,
    theme: &'a Theme,
    title: Option<(&'a str, modal::HeaderOptions<'a>)>,
    [header, body, footer]: [&'a [Node]; 3],
    draw: &'a dyn Fn(&[Node], &mut egui::Ui),
) {
    if let Some((title, options)) = title {
        slots.header(move |ui| {
            modal::render_header(ui, theme, title, options);
        });
    } else if !header.is_empty() {
        slots.header(move |ui| draw(header, ui));
    }
    if !body.is_empty() {
        slots.body(move |ui| draw(body, ui));
    }
    if !footer.is_empty() {
        slots.footer(move |ui| draw(footer, ui));
    }
}
