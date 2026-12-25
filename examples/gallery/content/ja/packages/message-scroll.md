---
title: メッセージスクロール
description: チャットの部品：最新のメッセージに追従するリスト、吹き出し、入力欄。
---

`egcpkg_message_scroll` はチャットの部品をまとめたものです。読み手が一番下にいる間は、リストが最新のメッセージに追従し、上のほうを読んでいる間は動きません。いくつか送ってから、上にスクロールしてみてください：

<x-package of="message_scroll" />

## 追加する

```sh
cargo add egcpkg_message_scroll
```

## 構成

| 部品 | Rust | ECML |
| --- | --- | --- |
| リスト。ヘッダーとフッター付き | `message_scroll::MessageScroll` | `<MessageScroll>` |
| 1 つのメッセージ。左か右に寄る | `message::Message` | `<Message>` |
| テキストを囲む吹き出し | `bubble::Bubble` | `<Bubble>` |
| 送信する入力欄 | `composer::Composer` | `<MessageComposer>` |

## 知っておくこと

- **渡された場所いっぱいに広がります。** パネルに入れるか、例のようにサイズを制限します。
- **長いチャットでも速いままです。** メッセージを egui_component の `VirtualList` に入れると、見えているものだけを描画します。ECML のコンポーネントは常にそうします。
- **古いメッセージを必要なときに読み込めます。** 一番上に着いたことが `reached_top` でわかります。古いメッセージを前に挿入しても、表示は動きません。
- **Enter で送信、Shift+Enter で改行です。** 日本語入力の変換を確定する Enter では送信されません。
- **どの部品も置き換えられます。** 吹き出しや、最新のメッセージに戻るボタンなどです。

## ECML から使う

メッセージの中身はスロットで渡すので、吹き出しには何でも入れられます：

<x-ecml of="message_scroll" />

すべてのオプションは [README](https://github.com/March-mitsuki/egui_component/tree/main/egcpkg_message_scroll) にあります。
