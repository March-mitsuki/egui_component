---
title: パッケージ
description: 大きめのコンポーネントを別のクレートとして追加します。Rust からも ECML からも使え、自分のパッケージも公開できます。
---

パッケージは、egui_component にコンポーネントを追加するクレートです。本体のクレートには、ほとんどのアプリに必要なものだけを入れています。ドラッグ＆ドロップやチャットのように一部のアプリだけが必要とするものはパッケージにし、使うものだけをコンパイルできるようにしています。

```rust
use egcpkg_grid_layout::{GridItem, GridLayout};

GridLayout::new(Id::unique("panels"), &mut state.layout).show(ui, |ui| {
    GridItem::new("cpu").show(ui, |ui| ui.add(Text::new("CPU")));
    GridItem::new("log").show(ui, |ui| ui.add(Text::new("Log")));
});
```

パネルをドラッグしたり、右下の角を引っ張ったりしてみてください：

<x-package of="grid_layout" />

## なぜ使うのか

- **ふつうのクレートです。** `cargo add` で追加し、バージョンは Cargo が管理します。
- **Rust からも ECML からも使えます。** Rust の API だけで使うことも、同じコンポーネントをテンプレートのタグとして書くこともできます。
- **組み合わせられます。** 自分のウィジェット、ほかのパッケージ、ほかの egui ライブラリと同じウィンドウで一緒に使えます。

このリポジトリには公式パッケージが 3 つあります：[ドラッグ＆ドロップ](../packages/drag-and-drop.md)、[グリッドレイアウト](../packages/grid-layout.md)、[メッセージスクロール](../packages/message-scroll.md)。

<x-actions primary="概要を見る" primary_href="../packages/introduction.md" secondary="組み合わせの例" secondary_href="../packages/example.md" />
