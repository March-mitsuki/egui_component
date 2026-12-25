---
title: 消息列表
description: 聊天界面：跟随最新消息的列表、气泡和输入框。
---

`egcpkg_message_scroll` 提供聊天界面的各个部分。读者在底部时，列表会跟随最新消息；往上翻看时，列表保持不动。试试发几条消息，再往上滚动：

<x-package of="message_scroll" />

## 安装

```sh
cargo add egcpkg_message_scroll
```

## 组成部分

| 部分 | Rust | ECML |
| --- | --- | --- |
| 列表，带页眉和页脚 | `message_scroll::MessageScroll` | `<MessageScroll>` |
| 一条消息，靠左或靠右 | `message::Message` | `<Message>` |
| 文字外面的气泡 | `bubble::Bubble` | `<Bubble>` |
| 发送消息的输入框 | `composer::Composer` | `<MessageComposer>` |

## 使用须知

- **它会填满拿到的空间。** 放进一个面板里，或者像示例那样限制它的大小。
- **很长的聊天也流畅。** 把消息画在 egui_component 的 `VirtualList` 里，就只绘制看得见的消息。ECML 组件总是这样做。
- **可以按需加载更早的消息。** `reached_top` 告诉你读者到了顶部。把更早的消息插到前面，画面不会跳动。
- **Enter 发送，Shift+Enter 换行。** 用输入法时，确认候选词的 Enter 不会发送。
- **每个部分都能换掉**，比如气泡，或者回到最新消息的按钮。

## 在 ECML 里使用

消息内容通过插槽传入，所以气泡里可以放任何东西：

<x-ecml of="message_scroll" />

全部选项见 [README](https://github.com/March-mitsuki/egui_component/tree/main/egcpkg_message_scroll)。
