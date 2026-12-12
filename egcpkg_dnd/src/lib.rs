//! Drag, drop and sort for `egui_component`, from Rust and from ECML templates.
//!
//! - [`draggable`]: content the user can drag, carrying a payload.
//! - [`droppable`]: an area that receives a payload dropped on it.
//! - [`sortable`]: a list whose [`draggable`] items can be reordered, or moved in from
//!   another list. It reports where an item was dropped; moving the data is the caller's.
//!
//! A payload has a type and a `group`: an area accepts only payloads of its type and
//! group, so a board can sort its columns and its cards without mixing them up.
//!
//! With the `ecml` feature (on by default), [`package`] holds the same three as ECML
//! components, `Draggable`, `Droppable` and `Sortable`, whose payloads are `String`s.
use std::sync::Arc;

pub mod draggable;
pub mod droppable;
#[cfg(feature = "ecml")]
mod package;
pub mod sortable;

#[cfg(feature = "ecml")]
pub use package::package;

/// What egui's drag and drop carries while a [`draggable`] is dragged.
struct Dragged<P> {
    group: String,
    value: Arc<P>,
    /// The draggable's id, so a sortable finds the item among its own.
    source: egui::Id,
}
impl<P: Send + Sync + 'static> Dragged<P> {
    /// The payload being dragged now, if it is a `P` of `group`.
    fn current(ctx: &egui::Context, group: &str) -> Option<Arc<Self>> {
        egui::DragAndDrop::payload::<Self>(ctx).filter(|dragged| dragged.group == group)
    }
}
/// Whether a payload was let go this frame.
fn released(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.pointer.any_released())
}

/// The draggable that has been lifted out of its place, while its payload is in the
/// air. It stays lifted for the frame it is let go in, so that frame still lays out
/// like the ones before and the drop lands where the gap was.
#[derive(Clone, Debug)]
struct Lifted {
    id: egui::Id,
    group: String,
    /// Where the pointer holds it, from its top left corner.
    grab: egui::Vec2,
    size: egui::Vec2,
    /// Counts drags, so the animations of one drag never leak into the next.
    generation: u64,
    /// The pass it was lifted in, when it was still drawn in its place.
    since: u64,
    /// Its list and its index there, counted without it: where the gap opens while no
    /// list is under the pointer.
    home: Option<(egui::Id, usize)>,
}
fn lifted_id() -> egui::Id {
    egui::Id::unique("egcpkg_dnd::lifted")
}
impl Lifted {
    fn current(ctx: &egui::Context) -> Option<Self> {
        if !egui::DragAndDrop::has_any_payload(ctx) {
            return None;
        }
        ctx.data(|d| d.get_temp::<Self>(lifted_id()))
    }
    fn generation(ctx: &egui::Context) -> u64 {
        ctx.data(|d| d.get_temp::<Self>(lifted_id()))
            .map_or(0, |l| l.generation)
    }
    fn store(self, ctx: &egui::Context) {
        ctx.data_mut(|d| d.insert_temp(lifted_id(), self));
    }
}
