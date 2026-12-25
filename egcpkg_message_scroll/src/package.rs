//! The ECML package: `MessageScroll`, `Message`, `Bubble` and `MessageComposer` over the
//! Rust modules.
use crate::{bubble, composer, message, message_scroll};
use egui::{Response, Ui};
use egui_component::ecml::{self, Cx, Package};
use std::any::Any;

/// The package, for [`Builder::package`](egui_component::ecml::Builder::package).
///
/// ```ignore
/// let view = View::<State>::builder()
///     .package(egcpkg_message_scroll::package())
///     .load(ecml::source!("ui/chat.ecml"))?;
/// ```
///
/// ```html
/// import MessageScroll from "egcpkg_message_scroll/message_scroll.ecml"
/// import Message from "egcpkg_message_scroll/message.ecml"
/// import Bubble from "egcpkg_message_scroll/bubble.ecml"
/// import MessageComposer from "egcpkg_message_scroll/message_composer.ecml"
/// ```
///
/// - `<MessageScroll :on_reach_top="..." jump_label="...">` with `#header`, the
///   messages and `#footer`, and `#jump` to replace the button back to the latest
///   message. Its response, by its `id` through `View::response`, takes
///   [`message_scroll::scroll_to_bottom`] and [`message_scroll::at_bottom`].
/// - `<Message mine continued>` with `#avatar`, the content, `#aside` and `#footer`.
/// - `<Bubble mine>` with the content and `#reaction`.
/// - `<MessageComposer :model="..." :on_send="..." hint_text="..." disabled>` with
///   `#actions`.
pub fn package<S: 'static>() -> Package<S> {
    Chat::package()
}

struct Chat;

#[ecml::widgets(dir = "ecml")]
impl Chat {
    #[widget(
        slots("default", "header", "footer", "jump"),
        handlers(on_reach_top: Option<fn()>)
    )]
    fn message_scroll(
        ui: &mut Ui,
        cx: &mut Cx<impl Any>,
        jump_label: String,
        inner_margin_x: i32,
        inner_margin_y: i32,
    ) -> Response {
        let margin = |points: i32| points.clamp(0, 127) as i8;
        let mut style = message_scroll::MessageScrollStyle::builder().build(ui);
        style.scroll.inner_frame.inner_margin =
            egui::Margin::symmetric(margin(inner_margin_x), margin(inner_margin_y));
        let r = message_scroll::MessageScroll::new(cx.id())
            .style(style)
            .jump_button(!cx.has_slot("jump"))
            .jump_label(jump_label)
            .show(ui, |ui, part| {
                let slot = match part {
                    message_scroll::Part::Header => "header",
                    message_scroll::Part::Body => "default",
                    message_scroll::Part::Footer => "footer",
                    message_scroll::Part::Jump(_) => "jump",
                };
                cx.slot(slot, ui);
            });
        if r.reached_top {
            cx.call("on_reach_top");
        }
        r.response
    }

    #[widget(slots("default", "avatar", "aside", "footer"))]
    fn message(ui: &mut Ui, cx: &mut Cx<impl Any>, mine: bool, continued: bool) -> Response {
        message::Message::new(cx.id())
            .mine(mine)
            .continued(continued)
            .avatar(cx.has_slot("avatar"))
            .show(ui, |ui, part| {
                let slot = match part {
                    message::Part::Avatar => "avatar",
                    message::Part::Content => "default",
                    message::Part::Aside => "aside",
                    message::Part::Footer => "footer",
                };
                cx.slot(slot, ui);
            })
    }

    #[widget(slots("default", "reaction"))]
    fn bubble(ui: &mut Ui, cx: &mut Cx<impl Any>, mine: bool) -> Response {
        bubble::Bubble::new(cx.id())
            .mine(mine)
            .show(ui, |ui, part| {
                let slot = match part {
                    bubble::Part::Content => "default",
                    bubble::Part::Reaction => "reaction",
                };
                cx.slot(slot, ui);
            })
    }

    #[widget(slots("actions"), handlers(on_send: fn()))]
    fn message_composer(
        ui: &mut Ui,
        cx: &mut Cx<impl Any>,
        #[model] model: String,
        hint_text: String,
        send_label: String,
    ) -> Response {
        let mut text = model.clone();
        let r = composer::Composer::new(cx.id(), &mut text)
            .hint_text(hint_text)
            .send_label(send_label)
            .show(ui, |ui| {
                cx.slot("actions", ui);
            });
        if text != model {
            cx.set("model", text);
        }
        if r.sent {
            cx.call("on_send");
        }
        r.response
    }
}
