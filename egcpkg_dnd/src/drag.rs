//! The drag going on, and what a component needs to take part in it: the layer
//! [`draggable`](crate::draggable), [`droppable`](crate::droppable) and
//! [`sortable`](crate::sortable) are built on, for containers of your own.
//!
//! - [`current`]: what is being dragged, where it is drawn, and whether it was let go or
//!   cancelled this frame.
//! - [`DropTarget`]: makes any rectangle receive a payload. It draws nothing.
//! - [`auto_scroll`]: scrolls toward the edge an item is held at.
//! - [`cancel`]: ends the drag without a drop, as Escape does.
//!
//! A drag is started by a [`Draggable`](crate::draggable::Draggable), one at a time.
use egui::{Context, Id, Pos2, Rect, Sense, Ui, Vec2, Vec2b, ViewportId};
use std::{any::Any, sync::Arc};

type Payload = Arc<dyn Any + Send + Sync>;

/// Where a [`Drag`] is in its life.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The pointer holds it.
    Dragging,
    /// Let go this frame, the last one the drag is seen in: a target under the pointer
    /// takes the payload.
    Released,
    /// Ended this frame without a drop, by Escape or [`cancel`]; the last one the drag is
    /// seen in. No target takes the payload.
    Cancelled,
}

/// How a drag ended, as [`DraggableResponse::stopped`](crate::draggable::DraggableResponse::stopped)
/// tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A target took the payload.
    Dropped,
    /// Let go where no target takes it.
    Missed,
    /// Ended by Escape or [`cancel`].
    Cancelled,
}

/// What is being dragged. See [`current`].
#[derive(Clone, Debug)]
pub struct Drag {
    /// The id of the draggable it came from.
    pub source: Id,
    /// Only targets of the same group accept it.
    pub group: String,
    /// Where the lifted content is, before the style enlarges it.
    pub rect: Rect,
    /// Where the pointer holds the content, from its top left corner.
    pub grab: Vec2,
    pub pointer: Pos2,
    pub phase: Phase,
    /// It was lifted in this very pass, in which it is still drawn in its place. From the
    /// next pass on it is in the air.
    pub started: bool,
    /// A different number for every drag, so what a component remembers or animates for
    /// one drag never leaks into the next.
    pub serial: u64,
    payload: Payload,
}
impl Drag {
    /// The payload, if it is a `P`.
    pub fn payload<P: Send + Sync + 'static>(&self) -> Option<Arc<P>> {
        self.payload.clone().downcast().ok()
    }
    /// Moves it to the pointer; tells whether that was elsewhere.
    fn follow(&mut self, ctx: &Context) -> bool {
        let Some(pointer) = pointer(ctx).filter(|p| *p != self.pointer) else {
            return false;
        };
        self.pointer = pointer;
        self.rect = Rect::from_min_size(pointer - self.grab, self.rect.size());
        true
    }
}

/// What egui's own drag and drop carries meanwhile: it shows the grabbing cursor, and
/// drops the payload on Escape.
struct InTheAir;

/// The drag as remembered between passes.
#[derive(Clone)]
struct Stored {
    drag: Drag,
    viewport: ViewportId,
    /// The pass `drag` is up to date for.
    pass: u64,
    /// A target took the payload.
    taken: bool,
    /// The target that claimed the pointer in `pass`.
    claimed: Option<Id>,
}
#[derive(Clone, Default)]
struct State {
    serial: u64,
    active: Option<Stored>,
    /// How the last drag ended, until its draggable has been told.
    ended: Option<(Id, Outcome)>,
}
fn state<T>(ctx: &Context, f: impl FnOnce(&mut State) -> T) -> T {
    ctx.data_mut(|d| f(d.get_temp_mut_or_default(Id::unique("egcpkg_dnd::drag"))))
}

/// What is being dragged now, if anything. It is still there in the frame it is let go
/// or cancelled in, with its [`phase`](Drag::phase) telling so, so that frame lays out
/// like the ones before.
pub fn current(ctx: &Context) -> Option<Drag> {
    let mut stored = state(ctx, |s| s.active.clone())?;
    if stored.viewport != ctx.viewport_id() {
        return None;
    }
    let pass = ctx.cumulative_pass_nr();
    if stored.pass == pass {
        // Asked between frames, it was brought up to date before the frame's input came.
        let late = stored.drag.phase == Phase::Dragging
            && !stored.drag.started
            && ctx.input(|i| i.pointer.any_released());
        if late {
            stored.drag.phase = Phase::Released;
        }
        if !stored.drag.started && stored.drag.follow(ctx) || late {
            let drag = stored.drag.clone();
            state(ctx, |s| s.active = Some(stored));
            return Some(drag);
        }
        return Some(stored.drag);
    }
    let seen_last_pass = stored.pass + 1 == pass;
    let drag = &mut stored.drag;
    let phase = if drag.phase != Phase::Dragging {
        None
    } else if egui::DragAndDrop::payload::<InTheAir>(ctx).is_none() {
        // Without anyone looking, the end of the drag was missed: it is over.
        seen_last_pass.then_some(Phase::Cancelled)
    } else if ctx.input(|i| i.pointer.any_released()) {
        Some(Phase::Released)
    } else if ctx.is_being_dragged(drag.source) {
        Some(Phase::Dragging)
    } else {
        Some(Phase::Cancelled)
    };
    let Some(phase) = phase else {
        let outcome = match drag.phase {
            Phase::Released if stored.taken => Outcome::Dropped,
            Phase::Released => Outcome::Missed,
            Phase::Dragging | Phase::Cancelled => Outcome::Cancelled,
        };
        let source = drag.source;
        state(ctx, |s| {
            s.active = None;
            s.ended = Some((source, outcome));
        });
        return None;
    };
    if phase == Phase::Cancelled {
        egui::DragAndDrop::clear_payload(ctx);
    }
    drag.follow(ctx);
    drag.phase = phase;
    drag.started = false;
    stored.pass = pass;
    stored.claimed = None;
    let drag = stored.drag.clone();
    state(ctx, |s| s.active = Some(stored));
    Some(drag)
}
fn pointer(ctx: &Context) -> Option<Pos2> {
    ctx.pointer_interact_pos()
        .or(ctx.input(|i| i.pointer.latest_pos()))
}

/// Ends the drag without a drop, if there is one. The next frame sees it as
/// [`Phase::Cancelled`], and the content glides back to its place.
pub fn cancel(ctx: &Context) {
    let dragging = |s: &mut State| {
        s.active
            .as_ref()
            .is_some_and(|a| a.drag.phase == Phase::Dragging)
    };
    if state(ctx, dragging) {
        egui::DragAndDrop::clear_payload(ctx);
        ctx.stop_dragging();
        ctx.request_repaint();
    }
}

/// Lifts `source`, drawn at `rect` in this pass.
pub(crate) fn start(ctx: &Context, source: Id, group: &str, payload: Payload, rect: Rect) {
    let pointer = ctx
        .input(|i| i.pointer.press_origin())
        .or(pointer(ctx))
        .unwrap_or(rect.min);
    let pass = ctx.cumulative_pass_nr();
    let viewport = ctx.viewport_id();
    egui::DragAndDrop::set_payload(ctx, InTheAir);
    state(ctx, |s| {
        s.serial += 1;
        s.ended = None;
        s.active = Some(Stored {
            drag: Drag {
                source,
                group: group.to_owned(),
                rect,
                grab: pointer - rect.min,
                pointer,
                phase: Phase::Dragging,
                started: true,
                serial: s.serial,
                payload,
            },
            viewport,
            pass,
            taken: false,
            claimed: None,
        });
    });
}

/// Hands the drag its draggable's payload of this frame, which may have changed.
pub(crate) fn update(ctx: &Context, source: Id, payload: Payload) {
    state(ctx, |s| {
        if let Some(active) = s.active.as_mut().filter(|a| a.drag.source == source) {
            active.drag.payload = payload;
        }
    });
}

/// How the drag of `source` ended, told once.
pub(crate) fn take_outcome(ctx: &Context, source: Id) -> Option<Outcome> {
    // In a frame's first pass only, as a later one may be drawn for nothing but layout.
    if ctx.current_pass_index() != 0 {
        return None;
    }
    current(ctx);
    state(ctx, |s| {
        s.ended.take_if(|(id, _)| *id == source).map(|(_, o)| o)
    })
}

/// A payload over a [`DropTarget`], or dropped on it.
#[derive(Debug)]
pub struct Over<P> {
    pub payload: Arc<P>,
    /// The id of the draggable it came from.
    pub source: Id,
    /// Where the lifted content is.
    pub rect: Rect,
    pub pointer: Pos2,
}
impl<P> Clone for Over<P> {
    fn clone(&self) -> Self {
        Self {
            payload: self.payload.clone(),
            ..*self
        }
    }
}

/// What a [`DropTarget`] saw this frame.
#[derive(Debug)]
pub struct DropTargetResponse<P> {
    pub response: egui::Response,
    /// Something it accepts is being dragged, here or elsewhere.
    pub active: bool,
    /// Something it accepts is over it, the frame it is dropped in included.
    pub over: Option<Over<P>>,
    /// What was dropped on it this frame.
    pub dropped: Option<Over<P>>,
}

/// A rectangle that accepts a `P` of its [`group`](Self::group). It draws nothing: the
/// response tells what to draw.
///
/// Targets may lie inside one another. Of those under the pointer that accept the
/// payload, only the first one shown gets it, so show a target after what is inside it.
/// In a disabled `Ui` it accepts nothing.
///
/// ```ignore
/// let canvas = ui.available_rect_before_wrap();
/// let t = DropTarget::new(id).group("shapes").show::<Shape>(ui, canvas);
/// if let Some(over) = t.over { draw_preview(ui, over.rect); }
/// if let Some(drop) = t.dropped { shapes.push((*drop.payload).at(drop.rect.min)); }
/// ```
pub struct DropTarget {
    id: Id,
    group: String,
}
impl DropTarget {
    pub fn new(id: Id) -> Self {
        Self {
            id,
            group: String::new(),
        }
    }
    /// Accepts payloads of this group only. Default `""`.
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = group.into();
        self
    }
    pub fn show<P: Send + Sync + 'static>(self, ui: &Ui, rect: Rect) -> DropTargetResponse<P> {
        let ctx = ui.ctx();
        let id = self.id.with("egcpkg_dnd::target");
        let response = ui.interact(rect, id, Sense::hover());
        let accepted = current(ctx)
            .filter(|d| ui.is_enabled() && d.group == self.group && d.phase != Phase::Cancelled)
            .and_then(|d| Some((d.payload::<P>()?, d)));
        let Some((payload, drag)) = accepted else {
            return DropTargetResponse {
                response,
                active: false,
                over: None,
                dropped: None,
            };
        };
        let released = drag.phase == Phase::Released;
        let over = response.contains_pointer()
            && state(ctx, |s| {
                s.active.as_mut().is_some_and(|a| {
                    let mine = *a.claimed.get_or_insert(id) == id;
                    a.taken |= mine && released;
                    mine
                })
            });
        let over = over.then_some(Over {
            payload,
            source: drag.source,
            rect: drag.rect,
            pointer: drag.pointer,
        });
        DropTargetResponse {
            response,
            active: true,
            dropped: over.clone().filter(|_| released),
            over,
        }
    }
}

/// How [`auto_scroll`] scrolls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoScroll {
    /// How near the edge of the view the pointer must be.
    pub edge: f32,
    /// Points per second with the pointer at the edge. `0.0` never scrolls.
    pub speed: f32,
    /// The directions to scroll in.
    pub axes: Vec2b,
}
impl Default for AutoScroll {
    fn default() -> Self {
        Self {
            edge: 48.0,
            speed: 800.0,
            axes: Vec2b::TRUE,
        }
    }
}

/// Scrolls the scroll area around `content` while the pointer is near an edge of its
/// view, or just past it, toward the part of `content` that is hidden there. Call it
/// each frame something is dragged that may go there, from a `Ui` inside the scroll area.
pub fn auto_scroll(ui: &Ui, content: Rect, options: &AutoScroll) {
    let Some(pointer) = ui.ctx().pointer_interact_pos() else {
        return;
    };
    let view = content.intersect(ui.clip_rect());
    if options.speed <= 0.0 || !view.is_positive() {
        return;
    }
    let mut toward = Vec2::ZERO;
    for axis in 0..2 {
        let across = 1 - axis;
        // Across the direction it scrolls in, the pointer must be over the content.
        if options.axes[axis] && (view.min[across]..=view.max[across]).contains(&pointer[across]) {
            toward[axis] = depth(
                pointer[axis],
                (view.min[axis], view.max[axis]),
                (content.min[axis], content.max[axis]),
                options.edge,
            );
        }
    }
    if toward == Vec2::ZERO {
        return;
    }
    let dt = ui.ctx().input(|i| i.stable_dt).min(0.1);
    ui.scroll_with_delta_animation(
        toward * options.speed * dt,
        egui::style::ScrollAnimation::none(),
    );
    ui.ctx().request_repaint();
}
/// How far `p` is into the edge zone of `view`, 0 to 1, where `content` goes on past it:
/// positive toward the start, negative toward the end.
fn depth(p: f32, view: (f32, f32), content: (f32, f32), edge: f32) -> f32 {
    let edge = edge.min((view.1 - view.0) / 3.0);
    let depth = |into: f32| (into / edge).clamp(0.0, 1.0);
    if p < view.0 + edge && p > view.0 - edge && content.0 < view.0 {
        depth(view.0 + edge - p)
    } else if p > view.1 - edge && p < view.1 + edge && content.1 > view.1 {
        -depth(p - (view.1 - edge))
    } else {
        0.0
    }
}
