//! A chat for `egui_component`, from Rust and from ECML templates.
//!
//! Four parts, each usable without the others:
//!
//! - [`message_scroll`]: a header, a message list that follows the bottom, and a footer.
//!   It shows a button back to the latest message while scrolled up, and reports when the
//!   top is reached so older messages can be loaded.
//! - [`message`]: the layout of one message: avatar, content, aside and footer, mirrored
//!   for the user's own messages.
//! - [`bubble`]: a framed message body, with reactions on its edge.
//! - [`composer`]: a growing text field that sends on Enter and adds a line on
//!   Shift+Enter, with room for the caller's own actions.
//!
//! None of them knows about the others: a [`message_scroll`] takes any rows, a
//! [`message`] any content, so each can be replaced by the caller's own.
//!
//! With the `ecml` feature (on by default), [`package`] holds the same four as ECML
//! components: `MessageScroll`, `Message`, `Bubble` and `MessageComposer`.
use egui::{Id, Pos2, Rect, Ui, UiBuilder, Vec2};

pub mod bubble;
pub mod composer;
pub mod message;
pub mod message_scroll;
#[cfg(feature = "ecml")]
mod package;
#[cfg(test)]
mod tests;

#[cfg(feature = "ecml")]
pub use package::package;

/// Draws `add` with at most `max` room, at the place `at` gives for the size it had the
/// last time it was drawn, and returns where it went.
///
/// Content placed by its own size, such as on the right or at the bottom, needs that size
/// before it is drawn. A change of size draws the frame again, so it is never seen out of
/// place; the first time, it is hidden until its size is known.
fn placed<R>(
    ui: &mut Ui,
    id: Id,
    max: Vec2,
    at: impl FnOnce(Vec2) -> Pos2,
    add: impl FnOnce(&mut Ui) -> R,
) -> (Rect, R) {
    let last = ui.data(|d| d.get_temp::<Vec2>(id));
    let min = at(last.unwrap_or(Vec2::ZERO));
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(Rect::from_min_size(min, max))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    if last.is_none() {
        // Not seen where it would be drawn without its size: shown once it is known.
        child.set_invisible();
    }
    let inner = add(&mut child);
    let rect = child.min_rect();
    let size = if rect.is_positive() {
        rect.size()
    } else {
        Vec2::ZERO
    };
    if last.is_none_or(|last| (last - size).abs().max_elem() > 0.5) {
        ui.data_mut(|d| d.insert_temp(id, size));
        if last.is_some() || size != Vec2::ZERO {
            ui.ctx()
                .request_discard("egcpkg_message_scroll: content changed size");
        }
    }
    (Rect::from_min_size(min, size), inner)
}

/// A pass that asked to be drawn again when egui already drew the frame as many times as
/// it allows is shown as it is: draw the next frame soon, so it is right then.
fn repaint_if_discard_denied(ctx: &egui::Context) {
    if ctx.output(|o| o.requested_discard()) && !ctx.will_discard() {
        ctx.request_repaint();
    }
}
