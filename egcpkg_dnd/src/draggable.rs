//! Content the user can drag, carrying a payload to a [`droppable`](crate::droppable) or
//! [`sortable`](crate::sortable) of the same group.
//!
//! Lifted, the content follows the pointer where it was grabbed, slightly enlarged and
//! with a shadow. In a sortable its place closes and a gap opens where it would land;
//! elsewhere its place stays empty. Let go, it glides into its place.
use egui::{
    CornerRadius, CursorIcon, Id, InnerResponse, LayerId, Order, Rect, Sense, Shadow, Shape, Ui,
    UiBuilder, Vec2, emath::TSTransform, emath::easing,
};
use std::sync::Arc;

use crate::Lifted;

/// How a [`Draggable`] looks while lifted.
#[derive(Clone, Debug, PartialEq)]
pub struct DraggableStyle {
    /// How much larger the content grows while lifted.
    pub lift_scale: f32,
    /// The shadow under the lifted content.
    pub shadow: Shadow,
    /// The shadow's corners: match the content's.
    pub corner_radius: CornerRadius,
    /// Opacity of the lifted content.
    pub opacity: f32,
    /// Seconds it takes to lift.
    pub lift_time: f32,
    /// Seconds it takes to glide into its place once let go. `0.0` drops it in place.
    pub landing_time: f32,
}
impl DraggableStyle {
    /// Starts a [`DraggableStyleBuilder`]; its `build(ui)` gives the theme's `DraggableStyle`, light or dark as `ui` is.
    pub fn builder() -> DraggableStyleBuilder {
        DraggableStyleBuilder::default()
    }
}

/// From the theme `ui` draws with: the shadow's corners are the theme's medium ones.
#[derive(Clone, Debug, Default)]
#[must_use]
pub struct DraggableStyleBuilder {}

impl DraggableStyleBuilder {
    /// The `DraggableStyle` from the theme set with `egui_component::set_theme`, light or dark as `ui` is.
    pub fn build(self, ui: &Ui) -> DraggableStyle {
        let theme = egui_component::theme::current(ui);
        DraggableStyle {
            lift_scale: 1.03,
            shadow: Shadow {
                offset: [0, 6],
                blur: 18,
                spread: 0,
                color: egui::Color32::from_black_alpha(64),
            },
            corner_radius: CornerRadius::same(theme.corner_radius.md as u8),
            opacity: 1.0,
            lift_time: 0.12,
            landing_time: 0.2,
        }
    }
}

/// What the builder passes to the drawing below.
#[derive(Clone, Copy, Debug, Default)]
struct Options<'a> {
    /// Only areas of the same group accept the payload. Default `""`.
    group: &'a str,
    /// Draws the content without letting it be dragged. Inside a sortable it still
    /// counts as an item, so indices stay the list's.
    disabled: bool,
}

/// What a [`Draggable`] did this frame.
pub struct DraggableResponse<R> {
    pub inner: R,
    pub response: egui::Response,
    /// Whether the content is being dragged now.
    pub dragging: bool,
}

/// Content that can be dragged, carrying `payload`.
///
/// `id` identifies it across frames, like egui's [`Ui::dnd_drag_source`]; give each item
/// of a list its own, such as `Id::unique(("card", card.id))`. Dropped on an area of the
/// same [`group`](Self::group) that takes `P`, the area receives the payload.
///
/// The whole content starts a drag, unless it draws a [`handle`]: then only the handle
/// does, so the content may hold other draggables. Its labels cannot be selected, so a
/// press on text starts a drag instead of a selection. In a disabled `Ui`, as with
/// `ui.add_enabled_ui(false, ..)`, it cannot be dragged; inside a sortable it still
/// counts as an item, so indices stay the list's.
///
/// ```ignore
/// Draggable::new(Id::unique(("card", card.id)), card.id)
///     .group("cards")
///     .show(ui, |ui| ui.label(&card.title));
/// ```
pub struct Draggable<P> {
    id: Id,
    payload: P,
    group: String,
    style: Option<DraggableStyle>,
}
impl<P: Send + Sync + 'static> Draggable<P> {
    pub fn new(id: Id, payload: P) -> Self {
        Self {
            id,
            payload,
            group: String::new(),
            style: None,
        }
    }
    /// Only areas of the same group accept the payload. Default `""`.
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = group.into();
        self
    }
    /// The look while lifted; from the theme when not set.
    pub fn style(mut self, style: DraggableStyle) -> Self {
        self.style = Some(style);
        self
    }
    pub fn show<R>(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> DraggableResponse<R> {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| DraggableStyle::builder().build(ui));
        let options = Options {
            group: &self.group,
            disabled: !ui.is_enabled(),
        };
        render(ui, self.id, self.payload, style, options, add_contents)
    }
}

fn render<P, R>(
    ui: &mut Ui,
    id: Id,
    payload: P,
    style: DraggableStyle,
    options: Options<'_>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> DraggableResponse<R>
where
    P: Send + Sync + 'static,
{
    let ctx = ui.ctx().clone();
    // Pressing text to drag it must not select it. Every caller below draws the content
    // in a child Ui, so this does not leak to what comes after.
    let add_contents = |ui: &mut Ui| {
        if !options.disabled {
            ui.style_mut().interaction.selectable_labels = false;
        }
        add_contents(ui)
    };
    let dragged = |payload| crate::Dragged {
        group: options.group.to_owned(),
        value: Arc::new(payload),
        source: id,
    };
    let lifted = Lifted::current(&ctx).filter(|l| l.id == id && !options.disabled);
    if let Some(lifted) = lifted {
        let dragging = ctx.is_being_dragged(id);
        if dragging {
            egui::DragAndDrop::set_payload(&ctx, dragged(payload));
        }
        // Its place: closed in a list, where the gaps take over; empty elsewhere.
        if !crate::sortable::hidden(ui, options.group, id, &lifted) {
            ui.allocate_exact_size(lifted.size, Sense::hover());
        }
        let (inner, rect, lift) = float(ui, id, &lifted, &style, add_contents);
        if !dragging {
            // Let go this frame: glide from here to wherever its place is next.
            let start = ctx.input(|i| i.time);
            ctx.data_mut(|d| d.insert_temp(landing_id(id), Landing { rect, lift, start }));
        }
        let response = ui.interact(
            Rect::from_min_size(ui.cursor().min, Vec2::ZERO),
            id.with("egcpkg_dnd::place"),
            Sense::hover(),
        );
        return DraggableResponse {
            inner,
            response,
            dragging,
        };
    }

    let item = crate::sortable::item_start(ui, options.group, id);
    let landing = ctx.data(|d| d.get_temp::<Landing>(landing_id(id)));
    let (InnerResponse { inner, response }, handled) =
        with_handles(&ctx, id, options.disabled, |ctx| match landing {
            Some(landing) => land(ui, ctx, id, landing, &style, add_contents),
            None => ui.scope(add_contents),
        });
    let response = if options.disabled || handled {
        response
    } else {
        let drag = ui.interact(response.rect, id, Sense::drag());
        let drag = if ctx.is_being_dragged(id) {
            drag
        } else {
            drag.on_hover_cursor(CursorIcon::Grab)
        };
        // While landing, the content is drawn on a layer of its own.
        if drag.layer_id == response.layer_id {
            drag | response
        } else {
            drag
        }
    };
    let dragging = !options.disabled && ctx.is_being_dragged(id);
    if dragging {
        // Lift it: from the next frame on it follows the pointer.
        egui::DragAndDrop::set_payload(&ctx, dragged(payload));
        let pointer = ctx
            .input(|i| i.pointer.press_origin().or(i.pointer.latest_pos()))
            .unwrap_or(response.rect.min);
        let generation = Lifted::generation(&ctx) + 1;
        // Starts the lift animation from the ground.
        ctx.animate_bool_with_time(lift_id(id, generation), false, style.lift_time);
        ctx.data_mut(|d| d.remove::<Landing>(landing_id(id)));
        Lifted {
            id,
            group: options.group.to_owned(),
            grab: pointer - response.rect.min,
            size: response.rect.size(),
            generation,
            since: ctx.cumulative_pass_nr(),
            home: item.as_ref().map(|item| (item.list, item.index)),
        }
        .store(&ctx);
    }
    if let Some(item) = item {
        crate::sortable::item_end(ui, item, id, response.rect);
    }
    DraggableResponse {
        inner,
        response,
        dragging,
    }
}

/// Draws `add_contents` as the part of a [`Draggable`] that starts a drag. Use it
/// when the rest of the draggable should stay usable, such as a column whose cards can be
/// dragged on their own: only the handle lifts the column.
pub fn handle<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    let InnerResponse { inner, response } = ui.scope(add_contents);
    let owner = ui.ctx().data_mut(|d| {
        let stack = d.get_temp_mut_or_default::<Vec<Handled>>(handles_id());
        let top = stack.last_mut()?;
        top.claimed = true;
        (!top.disabled).then_some(top.id)
    });
    let Some(owner) = owner else {
        return InnerResponse { inner, response };
    };
    let drag = ui.interact(response.rect, owner, Sense::drag());
    let drag = if ui.ctx().is_being_dragged(owner) {
        drag
    } else {
        drag.on_hover_cursor(CursorIcon::Grab)
    };
    InnerResponse {
        inner,
        response: drag | response,
    }
}

/// A draggable being drawn, so a [`handle`] inside it knows whose it is.
#[derive(Clone)]
struct Handled {
    id: Id,
    disabled: bool,
    claimed: bool,
}
fn handles_id() -> Id {
    Id::unique("egcpkg_dnd::handles")
}
/// Runs `draw` as draggable `id`'s content, and tells whether a handle claimed it.
fn with_handles<T>(
    ctx: &egui::Context,
    id: Id,
    disabled: bool,
    draw: impl FnOnce(&egui::Context) -> T,
) -> (T, bool) {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Vec<Handled>>(handles_id())
            .push(Handled {
                id,
                disabled,
                claimed: false,
            })
    });
    let out = draw(ctx);
    let claimed = ctx
        .data_mut(|d| {
            d.get_temp_mut_or_default::<Vec<Handled>>(handles_id())
                .pop()
        })
        .is_some_and(|h| h.claimed);
    (out, claimed)
}

/// Draws the lifted content at the pointer, on top of everything. Returns where it is
/// drawn, unscaled, and how far the lift has gone.
fn float<R>(
    ui: &mut Ui,
    id: Id,
    lifted: &Lifted,
    style: &DraggableStyle,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> (R, Rect, f32) {
    let ctx = ui.ctx().clone();
    let pointer = ctx
        .pointer_interact_pos()
        .or(ctx.input(|i| i.pointer.latest_pos()))
        .unwrap_or_default();
    // A click-through area: the content must not hide the drop areas under the pointer.
    let style_of_ui = ui.style().clone();
    let layout = *ui.layout();
    let enabled = ui.is_enabled();
    let egui::InnerResponse {
        inner: (inner, shadow, rect),
        response,
    } = egui::Area::new(id.with("egcpkg_dnd::lifted"))
        .order(Order::Tooltip)
        .interactable(false)
        .constrain(false)
        .fixed_pos(pointer - lifted.grab)
        .show(&ctx, |area| {
            area.set_style(style_of_ui);
            if !enabled {
                area.disable();
            }
            area.multiply_opacity(style.opacity);
            let shadow = area.painter().add(Shape::Noop);
            let InnerResponse { inner, response } =
                area.allocate_ui_with_layout(lifted.size, layout, |ui| {
                    ui.set_width(lifted.size.x);
                    with_handles(&ctx, id, false, |_| add_contents(ui)).0
                });
            (inner, shadow, response.rect)
        });
    let layer = response.layer_id;
    let lift = ctx.animate_bool_with_time_and_easing(
        lift_id(id, lifted.generation),
        true,
        style.lift_time,
        easing::cubic_out,
    );
    raise(&ctx, layer, shadow, rect, Vec2::ZERO, lift, style);
    (inner, rect, lift)
}

/// A draggable let go, gliding from where it was dropped into its place.
#[derive(Clone, Copy, Debug)]
struct Landing {
    /// Where it was let go, unscaled.
    rect: Rect,
    /// How far it was lifted then.
    lift: f32,
    start: f64,
}
fn landing_id(id: Id) -> Id {
    id.with("egcpkg_dnd::landing")
}
fn lift_id(id: Id, generation: u64) -> Id {
    id.with(("egcpkg_dnd::lift", generation))
}

/// Lays the content out in its place, and draws it on its way there from the drop.
fn land<R>(
    ui: &mut Ui,
    ctx: &egui::Context,
    id: Id,
    landing: Landing,
    style: &DraggableStyle,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let layer = LayerId::new(Order::Tooltip, landing_id(id));
    let InnerResponse {
        inner: (shadow, inner),
        response,
    } = ui.scope_builder(UiBuilder::new().layer_id(layer), |ui| {
        (ui.painter().add(Shape::Noop), add_contents(ui))
    });
    let t = if style.landing_time > 0.0 {
        ((ctx.input(|i| i.time) - landing.start) as f32 / style.landing_time).clamp(0.0, 1.0)
    } else {
        1.0
    };
    // How much of the way is left.
    let left = 1.0 - easing::cubic_out(t);
    let offset = (landing.rect.min - response.rect.min) * left;
    raise(
        ctx,
        layer,
        shadow,
        response.rect,
        offset,
        landing.lift * left,
        style,
    );
    if t < 1.0 {
        ctx.request_repaint();
    } else {
        ctx.data_mut(|d| d.remove::<Landing>(landing_id(id)));
    }
    InnerResponse::new(inner, response)
}

/// Moves `layer`'s content at `rect` by `offset`, lifted by `lift` (0 on the ground, 1
/// lifted): enlarged around its centre, over a shadow drawn at `shadow`.
fn raise(
    ctx: &egui::Context,
    layer: LayerId,
    shadow: egui::layers::ShapeIdx,
    rect: Rect,
    offset: Vec2,
    lift: f32,
    style: &DraggableStyle,
) {
    let mut drop = style.shadow;
    drop.color = drop.color.gamma_multiply(lift);
    ctx.layer_painter(layer)
        .set(shadow, drop.as_shape(rect, style.corner_radius));
    let scale = 1.0 + (style.lift_scale - 1.0) * lift;
    let center = rect.center().to_vec2();
    ctx.transform_layer_shapes(
        layer,
        TSTransform::from_translation(center + offset)
            * TSTransform::from_scaling(scale)
            * TSTransform::from_translation(-center),
    );
}
