//! Content the user can drag, carrying a payload to a [`droppable`](crate::droppable) or
//! [`sortable`](crate::sortable) of the same group.
//!
//! Lifted, the content follows the pointer where it was grabbed, slightly enlarged and
//! with a shadow, and its place stays empty unless [`Draggable::place`] says otherwise.
//! Let go, or cancelled with Escape, it glides into its place.
use egui::{
    CornerRadius, CursorIcon, Id, InnerResponse, LayerId, Order, Rect, Sense, Shadow, Shape, Ui,
    UiBuilder, Vec2, emath::TSTransform, emath::easing,
};
use egui_component::animation::{self, Spring};
use std::sync::Arc;

use crate::drag::{self, Drag, Outcome, Phase};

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
    /// How it glides into its place once let go; `None` drops it in place.
    pub landing: Option<Spring>,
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
            landing: Some(Spring::SNAPPY),
        }
    }
}

/// What a [`Draggable`] leaves behind while its content is in the air.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Place {
    /// Room as large as the content.
    #[default]
    Keep,
    /// Nothing: its container decides what to do with the room.
    Collapse,
}

/// What a [`Draggable`] did this frame.
pub struct DraggableResponse<R> {
    pub inner: R,
    pub response: egui::Response,
    /// Whether the content is being dragged now.
    pub dragging: bool,
    /// How the drag ended, once, in the frame after it did. Not told if the content is no
    /// longer drawn then, as when the drop deleted it.
    pub stopped: Option<Outcome>,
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
/// `ui.add_enabled_ui(false, ..)`, it cannot be dragged. To make it an item of a sortable
/// list, use a [`SortableItem`](crate::sortable::SortableItem) instead.
///
/// ```ignore
/// Draggable::new(Id::unique(("card", card.id)), card.id)
///     .group("cards")
///     .show(ui, |ui| ui.add(Text::new(&card.title)));
/// ```
pub struct Draggable<P> {
    id: Id,
    payload: P,
    group: String,
    style: Option<DraggableStyle>,
    place: Place,
}
impl<P: Send + Sync + 'static> Draggable<P> {
    pub fn new(id: Id, payload: P) -> Self {
        Self {
            id,
            payload,
            group: String::new(),
            style: None,
            place: Place::Keep,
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
    /// What it leaves behind while lifted. Default [`Place::Keep`].
    pub fn place(mut self, place: Place) -> Self {
        self.place = place;
        self
    }
    pub fn show<R>(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> DraggableResponse<R> {
        let style = self
            .style
            .unwrap_or_else(|| DraggableStyle::builder().build(ui));
        let Self { id, group, .. } = self;
        let disabled = !ui.is_enabled();
        let ctx = ui.ctx().clone();
        // Pressing text to drag it must not select it. Every caller below draws the content
        // in a child Ui, so this does not leak to what comes after.
        let add_contents = |ui: &mut Ui| {
            if !disabled {
                ui.style_mut().interaction.selectable_labels = false;
            }
            add_contents(ui)
        };
        let lifted = drag::current(&ctx).filter(|d| d.source == id && !d.started && !disabled);
        if let Some(lifted) = lifted {
            drag::update(&ctx, id, Arc::new(self.payload));
            if self.place == Place::Keep {
                ui.allocate_exact_size(lifted.rect.size(), Sense::hover());
            }
            let (inner, rect, lift) = float(ui, id, &lifted, &style, add_contents);
            let dragging = lifted.phase == Phase::Dragging;
            if !dragging && style.landing.is_some() {
                // Let go this frame: glide from here to wherever its place is next.
                animation::set_pos2(&ctx, landing_id(id), rect.min);
                animation::set(&ctx, landing_id(id), lift);
                ctx.data_mut(|d| d.insert_temp(landing_id(id), Landing));
                ctx.request_repaint();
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
                stopped: None,
            };
        }

        let stopped = drag::take_outcome(&ctx, id);
        let landing = style
            .landing
            .filter(|_| ctx.data(|d| d.get_temp::<Landing>(landing_id(id)).is_some()));
        let (InnerResponse { inner, response }, handled) =
            with_handles(&ctx, id, disabled, |ctx| match landing {
                Some(spring) => land(ui, ctx, id, spring, &style, add_contents),
                None => ui.scope(add_contents),
            });
        let response = if disabled || handled {
            response
        } else {
            // While landing, the content is on a layer of its own: take hold of it there, so
            // it can be caught on its way.
            let on = ui.new_child(UiBuilder::new().layer_id(response.layer_id));
            let drag = on.interact(response.rect, id, Sense::drag());
            let drag = if ctx.is_being_dragged(id) {
                drag
            } else {
                drag.on_hover_cursor(CursorIcon::Grab)
            };
            drag | response
        };
        let dragging = !disabled && ctx.is_being_dragged(id);
        if dragging {
            // Lift it: from the next frame on it follows the pointer.
            drag::start(&ctx, id, &group, Arc::new(self.payload), response.rect);
            if let Some(drag) = drag::current(&ctx) {
                // Starts the lift animation from the ground.
                ctx.animate_bool_with_time(lift_id(id, drag.serial), false, style.lift_time);
            }
            ctx.data_mut(|d| d.remove::<Landing>(landing_id(id)));
        }
        DraggableResponse {
            inner,
            response,
            dragging,
            stopped,
        }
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
    lifted: &Drag,
    style: &DraggableStyle,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> (R, Rect, f32) {
    let ctx = ui.ctx().clone();
    let size = lifted.rect.size();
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
        .fixed_pos(lifted.rect.min)
        .show(&ctx, |area| {
            area.set_style(style_of_ui);
            if !enabled {
                area.disable();
            }
            area.multiply_opacity(style.opacity);
            let shadow = area.painter().add(Shape::Noop);
            let InnerResponse { inner, response } =
                area.allocate_ui_with_layout(size, layout, |ui| {
                    ui.set_width(size.x);
                    with_handles(&ctx, id, false, |_| add_contents(ui)).0
                });
            (inner, shadow, response.rect)
        });
    let layer = response.layer_id;
    let lift = ctx.animate_bool_with_time_and_easing(
        lift_id(id, lifted.serial),
        true,
        style.lift_time,
        easing::cubic_out,
    );
    raise(&ctx, layer, shadow, rect, Vec2::ZERO, lift, style);
    (inner, rect, lift)
}

/// Marks a draggable let go, gliding from where it was dropped into its place.
#[derive(Clone, Copy, Debug)]
struct Landing;
fn landing_id(id: Id) -> Id {
    id.with("egcpkg_dnd::landing")
}
fn lift_id(id: Id, serial: u64) -> Id {
    id.with(("egcpkg_dnd::lift", serial))
}

/// Lays the content out in its place, and draws it on its way there from the drop.
fn land<R>(
    ui: &mut Ui,
    ctx: &egui::Context,
    id: Id,
    spring: Spring,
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
    let place = response.rect.min;
    let offset = animation::animate_pos2(ctx, landing_id(id), place, spring) - place;
    let lift = animation::animate(ctx, landing_id(id), 0.0, spring).max(0.0);
    raise(ctx, layer, shadow, response.rect, offset, lift, style);
    // Less than can be seen is left of the way.
    if offset.length() < 0.1 && lift < 0.01 {
        ctx.data_mut(|d| d.remove::<Landing>(landing_id(id)));
        ctx.request_repaint();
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
