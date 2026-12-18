---
title: フォント
description: egui の既定フォントを使うか、自分のフォントを読み込みます。すべての太さ、ほかの文字のフォールバック、実行時に取得するフォントに対応します。
---

## フォントマネージャー

コンポーネントは Regular や SemiBold のようにファミリーと太さを指定し、`FONT_MANAGER` が描画するフェイスを選びます。何も読み込まなければ egui の既定フォントが使われます。前のフレーム以降に読み込んだフォントを反映させるため、コンポーネントを描く前に毎フレーム一度 `apply` を呼びます：

```rust
use egui_component::consts::FONT_MANAGER;

fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    FONT_MANAGER.apply(ui.ctx());
    // ...コンポーネント
}
```

## ファミリーを読み込む

フォントファイルはディスク、バイナリ、ネットワークなどから自分で読み、バイト列を渡します。バイト列はコピーされず共有されます：

```rust
use egui_component::consts::{DEFAULT_FONT_FAMILY_ALIAS, FONT_MANAGER};
use std::sync::Arc;

FONT_MANAGER.replace_family(DEFAULT_FONT_FAMILY_ALIAS, &[
    (Arc::new(regular_bytes), 0),
    (Arc::new(bold_bytes), 0),
])?;
ctx.request_repaint(); // バックグラウンドで読み込んだあと、待機中のアプリを起こす
```

`wght` 軸を持つバリアブルフォントはすべての太さを描けるので、1 ファイルで Thin から Black までのファミリーになります。

## ほかの文字のフォールバック

中国語や日本語など、メインのフォントにない文字は、フォールバックチェーンのファミリーで描かれます：

```rust
// コレクションファイルは一度だけ読み、中のフェイスでバイト列を共有します。ネイティブのみ。
let cjk = FontManager::read_file("NotoSansCJK-VF.otf.ttc")?;
FONT_MANAGER.load_from_bytes("cjk", cjk.clone(), 2)?; // フェイス 2：簡体字中国語
FONT_MANAGER.set_fallback_chain(&["cjk"]);
```

CJK コレクションの各フェイスは同じ文字を収録していますが、地域ごとの字形で描きます（Noto Sans CJK では 0 日本語、1 韓国語、2 簡体字中国語、3 繁体字中国語、4 香港）。UI の言語に合うフェイスを先に置いてください。このサイトはページの言語に合わせて切り替えています。

## ファミリーを使う

テキストのスタイルはファミリーを指定します。変えなければ既定のファミリーです：

```rust
let style = TextStyle {
    font_family: "cjk".into(),
    ..TextStyle::from_theme(ui, TextVariant::Body)
};
ui.add(Text::new("你好").style(style));
```

egui で直接描くときは、UI パスの中でファミリーを取得します：

```rust
let family = FONT_MANAGER.get_egui_font_family(ctx, DEFAULT_FONT_FAMILY_ALIAS, FontWeight::Bold, false);
```

## Web では

ファイルやシステムフォントの読み込みはネイティブのみです。ブラウザでは `ehttp` などでフォントのバイト列を取得し、届いたら `replace_family` や `load_from_bytes` に渡します。

> [!NOTE]
> 多くの CJK フォントのようにアセントが高いフォントは、アイコンの横で低く見えることがあります。`FONT_MANAGER.set_y_offset_factor(family, -0.1)` で、行の高さを変えずに字形を上に移せます。
