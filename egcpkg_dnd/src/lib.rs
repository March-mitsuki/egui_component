//! Drag, drop and sort for `egui_component`, from Rust and from ECML templates.
//!
//! - [`draggable`]: content the user can drag, carrying a payload.
//! - [`droppable`]: an area that receives a payload dropped on it.
//! - [`sortable`]: a list whose items can be reordered, or moved in from another list. It
//!   reports where an item was dropped; moving the data is the caller's.
//! - [`drag`]: the layer under them, to build other containers on: what is being dragged,
//!   drop targets of any shape, and scrolling at the edges.
//!
//! A payload has a type and a `group`: an area accepts only payloads of its type and
//! group, so a board can sort its columns and its cards without mixing them up.
//!
//! With the `ecml` feature (on by default), [`package`] holds the first three as ECML
//! components, whose payloads are `String`s.
pub mod drag;
pub mod draggable;
pub mod droppable;
#[cfg(feature = "ecml")]
mod package;
pub mod sortable;

#[cfg(feature = "ecml")]
pub use package::package;
