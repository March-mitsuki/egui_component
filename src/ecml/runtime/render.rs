//! The tree walk: chains, fragments and loops, and the layout containers; controls are
//! drawn in `controls`, dialogs in `modal` and Rust widgets in `rust_widget`.
use super::builder::{List, list_at};
use super::eval::{Access, Frame, Runtime};
use super::{Error, controls, form, modal, rust_widget};
use crate::ecml::template::{self, Kind, Node, Ref};
use crate::ecml::{stack, style};
use crate::{
    components::{card, scroll_area, separator, virtual_list},
    theme::Theme,
};
use std::{any::Any, rc::Rc};

/// Draws `node` and returns its control's response: what `View::response` records, which
/// a field labels. Chains, fragments and loops have none.
pub(super) fn render<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    stack::grow(|| draw(node, ui, theme, rt, access))
}
fn draw<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    // Chains and fragments are transparent: they draw straight into the parent Ui.
    match &*node.kind {
        Kind::If { branches } => {
            let chosen = branches.iter().find(|(condition, _)| {
                condition
                    .as_ref()
                    .is_none_or(|condition| rt.boolean(access, condition))
            });
            return chosen.and_then(|(_, branch)| render(branch, ui, theme, rt, access));
        }
        Kind::Fragment { children } => {
            let Some(visible) = &node.visible else {
                for child in children {
                    render(child, ui, theme, rt, access);
                }
                return None;
            };
            // Hiding needs a scope, so it does not leak to later siblings.
            let visible = rt.boolean(access, visible);
            ui.scope(|ui| {
                if !visible {
                    ui.set_invisible();
                }
                for child in children {
                    render(child, ui, theme, rt, access);
                }
            });
            return None;
        }
        Kind::Modal(modal) => {
            modal::render_modal(node, modal, ui, theme, rt, access);
            return None;
        }
        _ => {}
    }
    let focus_before = std::mem::take(&mut rt.focus_inside);
    // A loop stays in reach of its `<virtual_list>`; any other element closes it off.
    let window_open = if matches!(*node.kind, Kind::For { .. }) {
        rt.window_open
    } else {
        std::mem::take(&mut rt.window_open)
    };
    let size_id = rt.instance.with(&node.key).with("ecml_wrap_size");
    let wrapping = ui.layout().main_wrap();
    if wrapping {
        wrap_before(ui, size_id);
    }
    // Explicit scope_id keeps auto-allocated IDs inside existing components stable too.
    let scope = ui.scope_builder(
        egui::UiBuilder::new().scope_id(rt.instance.with(&node.key)),
        |ui| {
            if let Some(visible) = &node.visible
                && !rt.boolean(access, visible)
            {
                ui.set_invisible();
            }
            let response = match &*node.kind {
                Kind::If { .. } | Kind::Fragment { .. } | Kind::Modal(_) => {
                    unreachable!("drawn above")
                }
                Kind::Choice { .. } => unreachable!("choices are drawn by their container"),
                Kind::For { .. } => for_each(node, ui, theme, rt, access),
                Kind::Layout(_) => layout(node, ui, theme, rt, access),
                Kind::Frame { .. } => frame(node, ui, theme, rt, access),
                Kind::Card { .. } => card(node, ui, theme, rt, access),
                Kind::ScrollArea { .. } => scroll_area(node, ui, theme, rt, access),
                Kind::VirtualList { .. } => virtual_list(node, ui, theme, rt, access),
                Kind::Separator { .. } => separator(node, ui, theme, rt, access),
                Kind::Text { .. } => controls::text(node, ui, theme, rt, access),
                Kind::Button { .. } => controls::button(node, ui, theme, rt, access),
                Kind::Badge { .. } => controls::badge(node, ui, theme, rt, access),
                Kind::Navigation { .. } => controls::navigation(node, ui, theme, rt, access),
                Kind::IconButton { .. } => controls::icon_button(node, ui, theme, rt, access),
                Kind::Icon { .. } => controls::icon(node, ui, theme, rt, access),
                Kind::Link { .. } => controls::link(node, ui, theme, rt, access),
                Kind::Avatar { .. } => controls::avatar(node, ui, theme, rt, access),
                Kind::Progress { .. } => controls::progress(node, ui, theme, rt, access),
                Kind::SegmentedControl { .. } => {
                    controls::segmented_control(node, ui, theme, rt, access)
                }
                Kind::Select { .. } => controls::select(node, ui, theme, rt, access),
                Kind::TextEdit { .. } => controls::text_edit(node, ui, theme, rt, access),
                Kind::Slider { .. } => controls::slider(node, ui, theme, rt, access),
                Kind::Switch { .. } => controls::switch(node, ui, theme, rt, access),
                Kind::Checkbox { .. } => controls::checkbox(node, ui, theme, rt, access),
                Kind::Field { .. } => controls::field(node, ui, theme, rt, access),
                Kind::Tooltip { text, child } => {
                    let response = render(child, ui, theme, rt, access);
                    if let Some(response) = &response {
                        controls::show_tooltip(response, Some(text), theme, rt, access);
                    }
                    response
                }
                Kind::Form { .. } => form::render_form(node, ui, theme, rt, access),
                Kind::Widget { .. } => rust_widget::render(node, ui, theme, rt, access),
                #[cfg(feature = "markdown")]
                Kind::Markdown(_) => Some(super::markdown::render_markdown(
                    node, ui, theme, rt, access,
                )),
                #[cfg(feature = "markdown")]
                Kind::MarkdownContent(_) => {
                    Some(super::markdown::render_content(node, ui, theme, rt, access))
                }
                #[cfg(feature = "markdown")]
                Kind::MarkdownText(_) => {
                    Some(super::markdown::render_text(node, ui, theme, rt, access))
                }
                #[cfg(feature = "markdown")]
                Kind::MarkdownSlot => Some(super::markdown::render_slot(ui, theme, rt, access)),
            };
            if response.as_ref().is_some_and(egui::Response::has_focus) {
                rt.focus_inside = true;
            }
            if let (Some(id), Some(response)) = (&node.explicit_id, response.clone()) {
                rt.record_response(access, id, response);
            }
            response
        },
    );
    rt.window_open = window_open;
    if wrapping {
        wrap_after(ui, size_id, scope.response.rect.size());
    }
    // A loop's element records each row's area itself, under the row's identity.
    if node.explicit_id.is_some() && !matches!(*node.kind, Kind::For { .. }) {
        let id = rt.instance.with(&node.key);
        rt.rects_now
            .insert(id, (scope.response.rect, ui.layer_id()));
        if rt.focus_inside {
            rt.focus_within_now.insert(id);
        }
    }
    rt.focus_inside |= focus_before;
    scope.inner
}

/// Draws `body` once per row of `list` for one parent; returns a duplicate key, if any.
#[allow(clippy::too_many_arguments)]
pub(super) fn repeat<'s, S: 'static>(
    node: &Node,
    body: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    list: &List<S>,
    path: &Rc<[usize]>,
    parent: Option<usize>,
    state: &'s S,
    parent_item: &'s dyn Any,
    parent_path: Option<&dyn Any>,
    frames: &[Frame<'s>],
) -> Option<String> {
    let base = rt.instance;
    // In a `<virtual_list>`, rows away from the view only take their space.
    let windowed = std::mem::take(&mut rt.window_open);
    let looped = base.with(&node.key);
    let duplicate = (list.rows)(state, parent_item, parent_path, &mut |item, id, key| {
        // Row identity: loop identity plus key, so rows keep state when moved.
        rt.instance = looped.with(id);
        let row = rt.instance;
        if windowed && window(rt).skip(ui, row) {
            return;
        }
        rt.rows.push(rt.instance);
        let mut frames = frames.to_vec();
        frames.push(Frame {
            item,
            key: key(),
            lists: path.clone(),
            parent,
        });
        render(body, ui, theme, rt, &mut Access::Rows { state, frames });
        rt.rows.pop();
        if windowed {
            window(rt).drawn(ui, row);
        }
    });
    rt.instance = base;
    if windowed {
        window(rt).finish_rows(ui);
    }
    rt.window_open = windowed;
    duplicate
}

pub(super) fn for_each<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::For {
        list,
        body,
        file,
        line,
        column,
    } = &*node.kind
    else {
        unreachable!()
    };
    let lists = rt.lists;
    let (path, parent): (Rc<[usize]>, _) = match *list {
        Ref::Root(i) => (Rc::from([i]), None),
        Ref::Row { depth, index } => {
            let mut path = access.frame(depth).lists.to_vec();
            path.push(index);
            (path.into(), Some(depth))
        }
        Ref::Close | Ref::Form { .. } => unreachable!("lists are never built-ins"),
        #[cfg(feature = "markdown")]
        Ref::Element(_) => unreachable!("element props are values"),
    };
    let target = list_at(lists, &path);
    let duplicate = match access {
        Access::Root(state) => {
            let shared: &S = state;
            let duplicate = repeat(
                node,
                body,
                ui,
                theme,
                rt,
                target,
                &path,
                None,
                shared,
                shared,
                None,
                &[],
            );
            // Only the outermost loop can write; inner loops buffer into it.
            rt.commit(state);
            duplicate
        }
        Access::Rows { state, frames } => {
            let state: &S = state;
            let parent_frame = &frames[parent.expect("child list")];
            repeat(
                node,
                body,
                ui,
                theme,
                rt,
                target,
                &path,
                parent,
                state,
                parent_frame.item,
                Some(&*parent_frame.key.path),
                frames,
            )
        }
    };
    if let Some(key) = duplicate
        && rt.runtime_error.is_none()
    {
        rt.runtime_error = Some(Error {
            file: file.to_string(),
            line: *line,
            column: *column,
            message: format!(
                "list '{}' has duplicate key {key}; later rows with it are skipped",
                target.name
            ),
        });
    }
    None
}
pub(super) fn layout<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Layout(layout_node) = &*node.kind else {
        unreachable!()
    };
    let template::LayoutNode {
        layout,
        main_wrap,
        main_justify,
        cross_justify,
        width,
        min_width,
        max_width,
        height,
        min_height,
        max_height,
        take_available_width,
        take_available_height,
        item_spacing_x,
        item_spacing_y,
        disabled,
        opacity,
        children,
    } = &**layout_node;
    let mut float = |f: &Option<template::Float>| f.as_ref().map(|f| rt.float(access, f));
    let (width, min_width, max_width) = (float(width), float(min_width), float(max_width));
    let (height, min_height, max_height) = (float(height), float(min_height), float(max_height));
    let (spacing_x, spacing_y, opacity) =
        (float(item_spacing_x), float(item_spacing_y), float(opacity));
    let layout = layout
        .with_main_wrap(rt.boolean(access, main_wrap))
        .with_main_justify(rt.boolean(access, main_justify))
        .with_cross_justify(rt.boolean(access, cross_justify));
    let take_width = rt.boolean(access, take_available_width);
    let take_height = rt.boolean(access, take_available_height);
    let disabled = rt.boolean(access, disabled);
    // This Ui is already scoped to the node. Overrides inherit into descendants,
    // never into siblings or the parent. Missing axes retain host spacing.
    if let Some(x) = spacing_x {
        ui.spacing_mut().item_spacing.x = x;
    }
    if let Some(y) = spacing_y {
        ui.spacing_mut().item_spacing.y = y;
    }
    let available = ui.available_size_before_wrap();
    let horizontal = layout.main_dir().is_horizontal();
    // egui places a row's children one by one, each aligned on the cross axis within
    // the height the row has so far, so a child before a taller one is not centered
    // on the whole row. A row of one line therefore starts as tall as its tallest
    // child was in the previous pass, and a change discards the pass.
    let fits_tallest = horizontal
        && height.is_none()
        && max_height.is_none()
        && !layout.main_wrap
        && layout.cross_align != egui::Align::Min;
    let tallest_id = ui.scope_id().with("ecml_row_height");
    let tallest_before = fits_tallest
        .then(|| ui.data(|d| d.get_temp::<f32>(tallest_id)))
        .flatten();
    // The box the parent places (by its cross_align), capped by width or max_width.
    let cap_width = width.or(max_width).map(|w| w.min(available.x));
    let box_height = match height.or(max_height) {
        Some(h) => Some(h.min(available.y)),
        // Match Ui::horizontal's initial height, not all remaining height.
        None if horizontal => Some(
            tallest_before
                .unwrap_or(0.0)
                .max(ui.spacing().interact_size.y),
        ),
        None => None,
    };
    let contents = |ui: &mut egui::Ui| {
        // egui's own calls, in this order: set_width, set_min_*, set_max_*.
        if let Some(w) = width {
            ui.set_width(w);
        }
        if let Some(h) = height {
            ui.set_height(h);
        }
        if let Some(w) = min_width {
            ui.set_min_width(w);
        }
        if let Some(h) = min_height {
            ui.set_min_height(h);
        }
        if let Some(w) = max_width {
            ui.set_max_width(w);
        }
        if let Some(h) = max_height {
            ui.set_max_height(h);
        }
        if take_width {
            ui.take_available_width();
        }
        if take_height {
            ui.take_available_height();
        }
        if disabled {
            ui.disable();
        }
        if let Some(opacity) = opacity {
            ui.multiply_opacity(opacity);
        }
        let mut tallest = 0.0_f32;
        for child in children {
            if let Some(response) = render(child, ui, theme, rt, access) {
                tallest = tallest.max(response.rect.height());
            }
        }
        tallest
    };
    let inner = if cap_width.is_some() || box_height.is_some() {
        let size = egui::vec2(
            cap_width.unwrap_or(available.x),
            box_height.unwrap_or(available.y),
        );
        ui.allocate_ui_with_layout(size, layout, contents)
    } else {
        ui.with_layout(layout, contents)
    };
    if fits_tallest && tallest_before.is_none_or(|before| (before - inner.inner).abs() > 0.5) {
        ui.data_mut(|d| d.insert_temp(tallest_id, inner.inner));
        ui.ctx()
            .request_discard("an ECML row's tallest child changed");
    }
    Some(inner.response)
}
pub(super) fn frame<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Frame { children } = &*node.kind else {
        unreachable!()
    };
    let frame = rt.style(
        access,
        theme,
        egui::Frame::new(),
        &style::FRAME,
        &node.style,
    );
    // Frame's content Ui keeps the parent's layout, as in egui.
    let inner = frame.show(ui, |ui| {
        for child in children {
            render(child, ui, theme, rt, access);
        }
    });
    Some(inner.response)
}
pub(super) fn card<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Card { size, children } = &*node.kind else {
        unreachable!()
    };
    // Like a block element: in a vertical parent the card spans the width;
    // in a row it fits its content.
    let fill = ui.layout().main_dir().is_vertical();
    let style = card::CardStyle::of(theme, rt.value(access, size));
    let style = rt.style(access, theme, style, &style::CARD, &node.style);
    let inner = card::Card::new().style(style).show(ui, |ui| {
        if fill {
            ui.set_min_width(ui.available_width());
        }
        ui.vertical(|ui| {
            for child in children {
                render(child, ui, theme, rt, access);
            }
        });
    });
    Some(inner.response)
}
pub(super) fn scroll_area<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::ScrollArea {
        with_frame,
        scroll_axes,
        max_height,
        min_height,
        auto_shrink,
        stick_to_bottom,
        children,
    } = &*node.kind
    else {
        unreachable!()
    };
    let style = rt.style(
        access,
        theme,
        scroll_area::ScrollAreaStyle::of(theme, *with_frame),
        &style::SCROLL_AREA,
        &node.style,
    );
    let mut area = match *scroll_axes {
        "horizontal" => scroll_area::ScrollArea::horizontal(),
        "both" => scroll_area::ScrollArea::both(),
        _ => scroll_area::ScrollArea::vertical(),
    };
    if let Some(h) = max_height
        .as_ref()
        .and_then(|h| rt.optional_float(access, h))
    {
        area = area.max_height(h);
    }
    if let Some(h) = min_height
        .as_ref()
        .and_then(|h| rt.optional_float(access, h))
    {
        area = area.min_height(h);
    }
    // The element's identity keeps the scroll position with the element.
    let id = rt.instance.with(&node.key).with("ecml_scroll_area");
    // Its response keeps one id, so Rust can send it requests such as
    // `scroll_area::scroll_to_bottom`.
    let area = area
        .id_salt(id)
        .style(style)
        .auto_shrink(auto_shrink.each_ref().map(|b| rt.boolean(access, b)))
        .stick_to_bottom(rt.boolean(access, stick_to_bottom));
    Some(
        area.show(ui, |ui| {
            for child in children {
                render(child, ui, theme, rt, access);
            }
        })
        .response,
    )
}
/// The innermost `<virtual_list>` being drawn.
fn window<'a, S>(rt: &'a mut Runtime<'_, S>) -> &'a mut virtual_list::Window {
    rt.windows
        .last_mut()
        .expect("loops reach a window only in a virtual_list")
}

/// Draws the children; their loops draw only the rows near the view (see `repeat`).
pub(super) fn virtual_list<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::VirtualList {
        overscan,
        estimated_height,
        anchor,
        children,
    } = &*node.kind
    else {
        unreachable!()
    };
    let mut options = virtual_list::Options {
        anchor: rt.boolean(access, anchor),
        ..Default::default()
    };
    if let Some(overscan) = overscan.as_ref().and_then(|v| rt.optional_float(access, v)) {
        options.overscan = overscan.max(0.0);
    }
    if let Some(height) = estimated_height
        .as_ref()
        .and_then(|v| rt.optional_float(access, v))
    {
        options.estimated_height = height.max(0.0);
    }
    rt.windows.push(virtual_list::Window::begin(ui, options));
    rt.window_open = true;
    for child in children {
        render(child, ui, theme, rt, access);
    }
    rt.window_open = false;
    let window = rt.windows.pop().expect("pushed above");
    window.end(ui);
    None
}
pub(super) fn separator<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    _theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Separator { ratio } = &*node.kind else {
        unreachable!()
    };
    let ratio = ratio.as_ref().map_or(1.0, |r| rt.float(access, r));
    ui.add(separator::Separator::new().ratio(ratio));
    None
}

/// Each node draws in its own child Ui (for stable IDs), and egui wraps only what is
/// allocated straight into a `main_wrap` Ui. So, as egui's placer would, start a new row
/// with `Ui::end_row` when the node's size from the previous pass does not fit the rest
/// of this row and the row already holds something.
fn wrap_before(ui: &mut egui::Ui, size_id: egui::Id) {
    let Some(size) = ui.ctx().data(|d| d.get_temp::<egui::Vec2>(size_id)) else {
        return;
    };
    let available = ui.available_size_before_wrap();
    let full = ui.max_rect().size();
    let (needed, left, row) = if ui.layout().is_horizontal() {
        (size.x, available.x, full.x)
    } else {
        (size.y, available.y, full.y)
    };
    if needed > left && left < row {
        ui.end_row();
    }
}
/// Remembers the node's size for the next pass; a new or changed size redraws the
/// pass so the first frame already wraps.
fn wrap_after(ui: &egui::Ui, size_id: egui::Id, size: egui::Vec2) {
    let before = ui.ctx().data_mut(|d| {
        let before = d.get_temp::<egui::Vec2>(size_id);
        d.insert_temp(size_id, size);
        before
    });
    if before != Some(size) {
        ui.ctx().request_discard("ECML main_wrap measured a node");
    }
}
