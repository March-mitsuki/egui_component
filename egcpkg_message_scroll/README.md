# egcpkg_message_scroll

A chat for `egui_component`, usable from Rust and from
[ECML](../examples/ecml_hello_world/README.md) templates: a message list that follows
the bottom, the layout of a message, a bubble, and a composer.

| Part | Rust | ECML |
|---|---|---|
| Header, message list and footer, filling the space given | `message_scroll::MessageScroll` | `<MessageScroll>` |
| One message: avatar, content, aside and footer, mirrored for your own | `message::Message` | `<Message>` |
| A framed message body with reactions on its edge | `bubble::Bubble` | `<Bubble>` |
| A text field that sends on Enter, with room for your actions | `composer::Composer` | `<MessageComposer>` |

Each part works without the others. A `MessageScroll` takes any rows and a `Message`
any content, so you can keep the list and the message layout and draw the bubble
yourself, or replace the button back to the latest message.

- **Following the bottom.** While the reader is at the bottom, new messages, and a reply
  that grows as it streams in, stay in view in the same frame. Scrolling up stops that;
  scrolling back down starts it again.
- **Back to the latest.** Scrolled up, a round button over the list's bottom edge
  goes back to the latest message, over a fade. Replace it with your own (see below),
  or call `message_scroll::scroll_to_bottom` from any button anywhere.
- **History.** Each time the list reaches its top, `reached_top` (`on_reach_top` in
  ECML) asks for older messages. Insert them before the others: the view stays where
  it is while they come in above.
- **Long chats.** Put the messages in a `virtual_list` (ECML's `MessageScroll` does it
  for you), and only the rows near the view are drawn.
- **Composer.** Enter sends, and Shift+Enter starts a new line. Enter that ends an input
  method's composition, such as picking a word in a Chinese or Japanese IME, only ends
  it. Blank text is not sent. Sending leaves the text as it is: read it, then clear it.

## Installation

```sh
cargo add egcpkg_message_scroll
```

It has the same version as the `egui_component` it is for: use the two at the same
version. Its `ecml` feature is on by default; without ECML, add it with
`--no-default-features`.

## From Rust

[examples/chat_hello_world.rs](examples/chat_hello_world.rs) is the smallest chat, from the
parts as they come: a list of bubbles and a composer.

```sh
cargo run -p egcpkg_message_scroll --example chat_hello_world --no-default-features
```

The parts follow `egui_component`'s convention: a builder, `X::new(id_salt)`, with
settings as methods and `.show(ui, ..)` last. Each one's look is a plain-data
`XStyle`, built from the theme set with `egui_component::set_theme` by
`XStyle::builder().build(ui)` and passed whole with `.style(..)`; without it, the theme's
look is used. A part with several places to draw into calls `draw(ui, part)` once for
each, so a single closure can borrow your state for all of them.

```rust,ignore
use egcpkg_message_scroll::{
    bubble::{self, Bubble}, composer::Composer, message::{self, Message},
    message_scroll::{self, MessageScroll},
};
use egui_component::components::virtual_list::VirtualList;

let r = MessageScroll::new("chat").show(ui, |ui, part| match part {
    message_scroll::Part::Header => { ui.label("New Chat"); }
    message_scroll::Part::Body => {
        VirtualList::new("messages").show(ui, state.messages.iter(), |m| m.id, |ui, m| {
            Message::new(m.id).mine(m.mine).continued(m.continued).show(ui, |ui, part| {
                if part == message::Part::Content {
                    Bubble::new(m.id).mine(m.mine).show(ui, |ui, part| {
                        if part == bubble::Part::Content { ui.label(&m.text); }
                    });
                }
            });
        });
    }
    message_scroll::Part::Footer => {
        let r = Composer::new("composer", &mut state.draft)
            .hint_text("Message")
            .show(ui, |ui| { /* your actions, left of the send button */ });
        if r.sent { send = true; }
    }
    message_scroll::Part::Jump(_) => {}
});
if r.reached_top { state.load_older(); }
```

- `MessageScroll::show` returns the list's `response`, whose id is the same every
  frame, `at_bottom`, and `reached_top`. `message_scroll::scroll_to_bottom(ctx, id)`
  and `message_scroll::at_bottom(ctx, id)` take that id, so any code can use them.
- `.jump_button(false)` hands the place of the built-in button to you, as
  `Part::Jump(id)`: drawn over the list's bottom edge, centered, and only while the
  list is not at the bottom. Draw any button there, and call `scroll_to_bottom` when
  it is clicked.
- `Message::avatar(true)` keeps a column for the avatar, `Part::Avatar`: add
  `egui_component`'s `Avatar` there, or anything else. A `continued` message, one of
  several from the same sender, leaves it empty so its content lines up. Parts that
  draw nothing take no room.
- `Bubble::mine` only picks the colors and the side reactions hang on: the message
  places the bubble. Pass the message's own `mine`.
- To disable the composer, put it in `ui.add_enabled_ui(false, ..)`.

[examples/rust_chat.rs](examples/rust_chat.rs) uses its own bubble, in the primary
color, and its own "Latest" button in place of the built-in one. It runs without the
`ecml` feature:

```sh
cargo run -p egcpkg_message_scroll --example rust_chat --no-default-features
```

## From ECML

[examples/ecml_chat_hello_world/](examples/ecml_chat_hello_world/hello.ecml) is the same smallest
chat in a template of a dozen lines.

```sh
cargo run -p egcpkg_message_scroll --example ecml_chat_hello_world
```

```rust,ignore
let view = View::<State>::builder()
    .package(egcpkg_message_scroll::package())
    .load(ecml::source!("ui/chat.ecml"))?;
```

```html
import MessageScroll from "egcpkg_message_scroll/message_scroll.ecml"
import Message from "egcpkg_message_scroll/message.ecml"
import Bubble from "egcpkg_message_scroll/bubble.ecml"
import MessageComposer from "egcpkg_message_scroll/message_composer.ecml"

<MessageScroll id="chat" :on_reach_top="load_older">
    <template #header><text>New Chat</text></template>
    <Message e-for="m in messages" :mine="m.mine" :continued="m.continued">
        <Bubble :mine="m.mine"><text>{{ m.text }}</text></Bubble>
    </Message>
    <template #footer>
        <MessageComposer :model="draft" :on_send="send" hint_text="Message" />
    </template>
</MessageScroll>
```

| Component | Props | Slots |
|---|---|---|
| `<MessageScroll>` | `on_reach_top: Option<fn()>`, `jump_label: String`, `inner_margin_x: i32 = 20`, `inner_margin_y: i32 = 16` | default (the messages), `#header`, `#footer`, `#jump` |
| `<Message>` | `mine: bool = false`, `continued: bool = false` | default (the content), `#avatar`, `#aside`, `#footer` |
| `<Bubble>` | `mine: bool = false` | default, `#reaction` |
| `<MessageComposer>` | `model: &mut String`, `on_send: fn()`, `hint_text: String`, `send_label: String`, `disabled: bool = false` | `#actions` |

- `MessageScroll` puts its default slot in a `<virtual_list>`: write the messages with
  `e-for` directly in it, not inside another element, or every message is drawn.
  Other content there, such as an empty state under `e-if`, is drawn in full.
- `#jump` replaces the button back to the latest message, in its place and only while
  the list is not at the bottom. Its `@click` handler runs in Rust: there, call
  `message_scroll::scroll_to_bottom(ctx, view.response("chat").unwrap().id)`.
  `message_scroll::at_bottom` takes the same id.
- `#avatar` takes the built-in `<avatar :image="m.avatar" name="{{ m.sender }}" />`, or
  anything else. Left out, or drawing nothing for a message, as under
  `<avatar e-if="!m.mine" ... />`, it keeps no avatar column.

```sh
cargo run -p egcpkg_message_scroll --example chat
```

The [chat example](examples/chat/chat.ecml) is styled after shadcn/ui's message
scroll: your messages in bubbles, replies as plain text that streams in, an empty
state, and a composer with an attach button. Its empty state can open a chat with
10,000 messages, which loads older ones as you reach the top.
`cargo test -p egcpkg_message_scroll --examples` sends a message through the
composer and jumps back to the latest message.

## How the package is built

[src/package.rs](src/package.rs) makes the package with `#[ecml::widgets(dir = "ecml")]`:
the files in [ecml/](ecml/), and four Rust widgets: `x-message_scroll`, `x-message`, `x-bubble`
and `x-message_composer`, each calling the Rust function of its module. Each
`#name` slot of a component is passed on to its widget, which draws it as the part of
the same name; `Cx::has_slot` tells the widget which ones the caller filled, so an
unfilled `#avatar` takes no column and an unfilled `#jump` keeps the built-in button.
