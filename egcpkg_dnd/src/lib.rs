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
