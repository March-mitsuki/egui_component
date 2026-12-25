---
title: パッケージを作る
description: 小さなパッケージを最初から最後まで書いて、crates.io に公開します。
---

このページでは、クリックできる星の列 `egcpkg_rating` を作ります。見つけてもらいやすいように、名前は `egcpkg_<name>` の形にします。

```sh
cargo new --lib egcpkg_rating
```

```text
egcpkg_rating/
├── Cargo.toml
├── ecml/
│   └── rating.ecml
└── src/
    ├── lib.rs
    └── package.rs
```

## Cargo.toml を設定する

```toml
[package]
name = "egcpkg_rating"
version = "0.6.0"
edition = "2024"
description = "Star ratings for egui_component."
license = "MIT"
keywords = ["egui", "egui_component"]

[features]
default = ["ecml"]
ecml = ["egui_component/ecml"]

[dependencies]
egui = "0.37"
egui_component = { version = "0.6.0", features = ["lucide_icon"] }
```

- マイナーバージョンは、対応する egui_component と同じにします。パッチ番号は自由で、修正はいつでも出せます。互換性のない変更は次のマイナーバージョンまで待ちます。
- ECML は feature に入れます。Rust だけを使うアプリがコンパイルせずに済みます。
- キーワード `egui_component` を付けると、見つけてもらいやすくなります。

## Rust の API を書く

まず、任意の `Ui` で使える関数か型を書きます。色は `theme::current(ui)` から取ると、アプリのテーマに従います。

```rust
// src/lib.rs
use egui::{Response, Ui};
use egui_component::{
    components::icon_button::{IconButton, IconButtonStyle},
    icon::lucide,
    theme::{self, ButtonVariant},
};

#[cfg(feature = "ecml")]
mod package;
#[cfg(feature = "ecml")]
pub use package::package;

/// Five stars. A click on one sets `value`, from 1 to 5.
pub fn rating(ui: &mut Ui, value: &mut i32) -> Response {
    let colors = theme::current(ui).colors;
    ui.horizontal(|ui| {
        for star in 1..=5 {
            let color = if star <= *value { colors.orange } else { colors.gray };
            let style = IconButtonStyle::builder()
                .variant(ButtonVariant::Ghost)
                .color(color)
                .build(ui);
            let button = IconButton::new(lucide::STAR, format!("{star} of 5"));
            if ui.add(button.style(style)).clicked() {
                *value = star;
            }
        }
    })
    .response
}
```

Rust の API だけのパッケージなら、これで完成です。[公開する](#公開する)に進んでください。

## ECML の部分を加える

`impl` ブロックに `#[ecml::widgets]` を付け、中のウィジェットに印を付けます。これで `Rating::package()` ができ、ウィジェットとフォルダー内のすべての `.ecml` ファイルが入ります。

```rust
// src/package.rs
use egui::{Response, Ui};
use egui_component::ecml::{self, Cx, Package};
use std::any::Any;

pub fn package<S: 'static>() -> Package<S> {
    Rating::package()
}

struct Rating;

#[ecml::widgets(dir = "ecml")]
impl Rating {
    #[widget(handlers(on_change: Option<fn()>))]
    fn rating(ui: &mut Ui, cx: &mut Cx<impl Any>, #[model] value: i32) -> Response {
        let mut new = value;
        let response = crate::rating(ui, &mut new);
        if new != value {
            cx.set("value", new);
            cx.call("on_change");
        }
        response
    }
}
```

- `cx` より後の引数が prop です。`#[model]` を付けたものは `cx.set` で書き戻せます。
- `Cx<impl Any>` はアプリの状態を表します。その型は知りようがないので、必要なものはすべて prop で受け取ります。
- ほかのパッケージを使う場合は、`dir` の後に `depends = other_package::package()` を加えます。

次に、アプリがインポートするコンポーネントを書きます。prop を宣言し、ウィジェットに渡します：

```ecml
<!-- ecml/rating.ecml -->
define Props {
    value: &mut i32,
    on_change: Option<fn()>,
}
<x-rating :value="value" :on_change="on_change" />
```

`<x-rating>` というタグはパッケージの中でだけ使えます。アプリではこう書きます：

```ecml
import Rating from "egcpkg_rating/rating.ecml"

<Rating :value="stars" :on_change="save" />
```

## 試す

パッケージに example を加えるか、アプリからパスで依存します。デバッグビルドでは、パッケージの `.ecml` ファイルを保存すると実行中のアプリがすぐ更新されます。リリースと Web のビルドにはファイルが埋め込まれます。

## 公開する

```sh
cargo publish
```

公開する前に、次のことを確かめてください：

- `cargo package --list` に `ecml/` のファイルが含まれている。
- `ecml` feature があるなら、`--no-default-features` でもコンパイルできる。
- Web に対応するなら、`wasm32-unknown-unknown` 向けにコンパイルできる。
- README に、対応する egui_component と egui が書いてある。

crates.io に公開したら、[知らせてください](community.md)。ここに掲載します。

完成したパッケージの参考には、[egcpkg_dnd](https://github.com/March-mitsuki/egui_component/tree/main/egcpkg_dnd) のソースをご覧ください。
