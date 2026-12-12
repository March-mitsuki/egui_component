//! One-time requests to a component, such as "scroll to the bottom".
//!
//! A component that takes requests returns a `Response` whose id stays the same every
//! frame. A caller sends a request to that id, from Rust or from an ECML handler through
//! `View::response`; the component takes it the next time it is drawn, acts on it once
//! and forgets it. egui's `Response::request_focus` and `scroll_to_me` work the same way.
//!
//! Each component offers its own request functions, such as
//! [`scroll_area::scroll_to_bottom`](super::scroll_area::scroll_to_bottom); this module
//! is what they share.
//!
//! - A request is kept per component id and request type: requests of different types
//!   never replace each other, and of one type the last one sent wins.
//! - A request that is not taken by the end of the next frame is dropped, so a component
//!   hidden meanwhile does not act on an old request when it is shown again.
//! - Sending a request asks for a repaint, so the next frame comes.
use egui::{Context, Id};

#[derive(Clone)]
struct Pending<T> {
    request: T,
    /// The frame it was sent in.
    frame: u64,
}

fn key<T: 'static>(id: Id) -> Id {
    id.with(("egui_component_request", std::any::type_name::<T>()))
}

/// Sends `request` to the component whose `Response` has `id`.
pub(crate) fn send<T: Clone + Send + Sync + 'static>(ctx: &Context, id: Id, request: T) {
    let frame = ctx.cumulative_frame_nr();
    ctx.data_mut(|d| d.insert_temp(key::<T>(id), Pending { request, frame }));
    ctx.request_repaint();
}

/// Takes the request of type `T` sent to `id`, if one was sent this frame or the one
/// before.
pub(crate) fn take<T: Clone + Send + Sync + 'static>(ctx: &Context, id: Id) -> Option<T> {
    let key = key::<T>(id);
    let pending = ctx.data_mut(|d| {
        let pending = d.get_temp::<Pending<T>>(key);
        d.remove::<Pending<T>>(key);
        pending
    })?;
    (ctx.cumulative_frame_nr() <= pending.frame + 1).then_some(pending.request)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    struct Jump(u32);
    #[derive(Clone, Debug, PartialEq)]
    struct Other;

    fn frame(ctx: &Context, run: impl FnMut(&mut egui::Ui)) {
        ctx.run_ui(Default::default(), run)
            .drop_without_applying_deltas();
    }

    #[test]
    fn a_request_is_taken_once_and_the_last_one_sent_wins() {
        let ctx = Context::default();
        let id = Id::unique("target");
        frame(&ctx, |_| {});
        send(&ctx, id, Jump(1));
        send(&ctx, id, Jump(2));
        send(&ctx, id, Other);
        frame(&ctx, |ui| {
            assert_eq!(take::<Jump>(ui.ctx(), id), Some(Jump(2)));
            assert_eq!(take::<Jump>(ui.ctx(), id), None, "taken once");
            assert_eq!(take::<Other>(ui.ctx(), id), Some(Other), "types are apart");
            assert_eq!(take::<Jump>(ui.ctx(), Id::unique("elsewhere")), None);
        });
    }

    #[test]
    fn a_request_not_taken_by_the_next_frame_is_dropped() {
        let ctx = Context::default();
        let id = Id::unique("target");
        frame(&ctx, |ui| send(ui.ctx(), id, Jump(1)));
        frame(&ctx, |_| {});
        frame(&ctx, |ui| assert_eq!(take::<Jump>(ui.ctx(), id), None));
    }
}
