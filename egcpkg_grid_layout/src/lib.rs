//! A grid of panels that the user moves and resizes, for `egui_component`, from Rust and
//! from ECML templates.
//!
//! A [`GridLayout`] divides its width into columns and draws [`GridItem`]s in the cells a
//! [`Layout`] gives them. Dragging an item, or the corner of one, shows where it would go
//! while the others make room; letting go writes the new places into the `Layout`, which
//! is the application's to keep and save.
//!
//! ```ignore
//! let r = GridLayout::new(Id::unique("dashboard"), &mut state.layout)
//!     .columns(12)
//!     .row_height(40.0)
//!     .show(ui, |ui| {
//!         GridItem::new("cpu").min_size(3, 2).show(ui, |ui| {
//!             handle(ui, |ui| ui.add(Text::new("CPU")));
//!             draw_chart(ui);
//!         });
//!         GridItem::new("log").show(ui, draw_log);
//!     });
//! if r.changed {
//!     save(&state.layout);
//! }
//! ```
//!
//! Dragging is [`egcpkg_dnd`]'s; its [`handle`] makes a part of an item the one that
//! starts a drag.
//!
//! With the `ecml` feature (on by default), [`package`] holds the same as ECML components.
mod grid;
mod layout;
#[cfg(feature = "ecml")]
mod package;

pub use egcpkg_dnd::draggable::handle;
pub use grid::{
    Active, Change, Edge, GridItem, GridItemResponse, GridLayout, GridLayoutResponse,
    GridLayoutStyle, GridLayoutStyleBuilder,
};
pub use layout::{Compact, Layout, Placement};
#[cfg(feature = "ecml")]
pub use package::package;
