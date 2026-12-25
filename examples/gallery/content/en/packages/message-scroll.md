---
title: Message Scroll
description: A chat: a message list that follows the latest message, bubbles, and a composer.
---

`egcpkg_message_scroll` holds the parts of a chat. The list follows the latest message while the reader is at the bottom, and stays put while they read further up. Send a few messages, then scroll up:

<x-package of="message_scroll" />

## Install

```sh
cargo add egcpkg_message_scroll
```

## The parts

| Part | Rust | ECML |
| --- | --- | --- |
| The list, with a header and a footer | `message_scroll::MessageScroll` | `<MessageScroll>` |
| One message, on the left or the right | `message::Message` | `<Message>` |
| The frame around its text | `bubble::Bubble` | `<Bubble>` |
| The text field that sends | `composer::Composer` | `<MessageComposer>` |

## Good to know

- **It fills the space it is given.** Put it in a panel, or limit its size as the example does.
- **Long chats stay fast.** Draw the messages in egui_component's `VirtualList`, so only those in view are drawn. The ECML component always does.
- **Older messages can load on demand.** `reached_top` tells you when the reader gets to the top. Insert older messages before the others, and the view does not jump.
- **Enter sends, Shift+Enter starts a new line.** The Enter that confirms Chinese or Japanese input does not send.
- **Every part can be replaced**, such as the bubble or the button back to the latest message.

## From ECML

The components pass the message in as slots, so you can put anything in a bubble:

<x-ecml of="message_scroll" />

All options are in the [README](https://github.com/March-mitsuki/egui_component/tree/main/egcpkg_message_scroll).
