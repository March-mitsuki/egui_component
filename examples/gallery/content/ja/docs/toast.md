---
title: Toast
description: アプリの上に浮かび、自然に消える短い通知。context を持つコードならどこからでも出せます。
---

Toast は作業を止めずに出来事を伝えます。保存できた、ファイルのアップロードに失敗した、などです。Toast は `egui::Context` の中にあるので、context を持つコードならどこからでも出せます。context のクローンを持つバックグラウンドタスクからも出せます。

<x-demo of="Component::Toast" />

## Toast を描く

フレームごとに、パネルのあとで `toast::draw` を 1 回呼ぶと、toast がその上に浮かびます：

```rust
use egui_component::toast;

fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    // ...パネルとコンポーネント
    toast::draw(ui.ctx());
}
```

## Toast を出す

`Toast::new` は種類（`Info`、`Success`、`Warning`、`Error`。アイコンが決まります）とメッセージを取ります。`show` でキューに入り、id が返ります：

```rust
use egui_component::toast::{Toast, ToastKind};

Toast::new(ToastKind::Success, "Changes saved").show(ui.ctx());
```

## 表示時間

Toast は既定で 3 秒表示され、ポインターが上にあるときやフォーカスを持つときはタイマーが止まります。`.duration(None)` にすると、`toast::dismiss` で消すまで残ります：

```rust
use std::time::Duration;

let id = Toast::new(ToastKind::Info, "Uploading…").duration(None).show(ui.ctx());
// アップロードが終わったら：
toast::dismiss(ui.ctx(), id);
```

## 独自の中身

`.content` はメッセージの代わりに任意の UI を描きます。たとえば進捗バーです。スクリーンリーダーが読み上げるのはメッセージのままなので、その toast を説明するメッセージを渡してください：

```rust
Toast::new(ToastKind::Info, "Upload progress")
    .content(move |ui| {
        ui.add(Progress::new(Some(0.4)));
    })
    .show(ui.ctx());
```

Toast が再描画されるのは、動いている間と時間が来たときだけです。ダウンロードの進み具合など、中身が変わったときは、ほかの egui の UI と同じように `ctx.request_repaint()` を呼んでください。

## 位置

Toast は既定で右下に積み重なります。`toast::set_position` で context 全体の位置を変えられます：

```rust
toast::set_position(ui.ctx(), ToastPosition::TopCenter);
```

<x-api of="toast" />
