---
title: クイックスタート
description: eframe アプリで ECML を使う：テンプレート、それが読む状態、描画の呼び出し 1 つ。
---

新しい eframe プロジェクトで ECML を使います。依存関係を追加し、テンプレートを書き、状態を登録して表示します。このガイドの各デモは編集でき、入力するとすぐに再描画されます。

## インストール

`egui_component` の `ecml` feature を有効にします。ECML は任意の egui `Ui` に描画でき、eframe には依存しません。このガイドではホストに eframe を使います。

`theme.json` はリポジトリの `examples` フォルダからコピーするか、[テーマジェネレーター](../theme-generator)で作成します。

```bash
cargo add egui_component --features ecml
cargo add eframe egui
```

## テンプレートを書く

`Cargo.toml` の隣に `ui/counter.ecml` を作成します。テンプレートのルート要素は 1 つです。二重の波括弧（下のテンプレートを参照）は値を埋め込み、`e-model` は入力を編集可能な値に結び付け、`@click` は handler を呼び出します。

編集可能なコントロールには `id` を付けると、テンプレートを編集してもフォーカスとカーソルが保たれます。

```ecml
<!-- ui/counter.ecml -->
<layout item_spacing.y="8.0">
    <text size="heading">Hello, {{ name }}</text>
    <text_edit id="name" e-model="name" hint_text="Your name" />
    <layout main_dir="left_to_right" item_spacing.x="8.0" cross_align="center">
        <button id="increment" @click="increment">Increment</button>
        <text>{{ count }}</text>
    </layout>
</layout>
```

## 状態を登録して View を読み込む

状態は Rust が持ちます。テンプレートが読み書きできるフィールドには `#[model]` を、読み取り専用のフィールドには `#[bind]` を付けます。`#[ecml::bind]` ブロックで `#[on]` を付けたメソッドは handler になります。`derived` がこれらを登録します。テンプレートはそれ以外を使えません。`source!` はパスを `Cargo.toml` からの相対パスとして解決します。

ネイティブのデバッグビルドはファイルを読み込んで保存時に再読み込みし、リリースビルドと WASM ビルドはテンプレートを埋め込みます。`load` は登録内容と照らしてテンプレートを検査し、エラーにはファイル・行・列が含まれます。

```rust
use egui_component::ecml;

#[derive(Default, ecml::Bind)]
struct State {
    #[model]
    name: String,
    #[bind]
    count: i64,
}

#[ecml::bind]
impl State {
    #[on]
    fn increment(&mut self) {
        self.count += 1;
    }
}

let view = ecml::View::<State>::builder()
    .derived()
    .load(ecml::source!("ui/counter.ecml"))?;
```

## 表示する

`View` と状態は毎フレーム作り直さずアプリケーション側で保持し、パスごとに `Ui` と状態を渡して `show` を一度呼び出します。テーマは他のコンポーネントと同じく `egui_component::set_theme` で一度だけ設定します。

`cargo` `run` でアプリを起動し、`ui/counter.ecml` を編集して保存すると、再起動せずにウィンドウが更新され、入力した名前とカウントもそのまま残ります。Rust のコードや登録内容の変更には再ビルドが必要です。

```rust
use egui_component::{ecml, theme::UiTheme};

struct App {
    state: State,
    view: ecml::View<State>,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            self.view.show(ui, &mut self.state);
        });
    }
}

fn main() -> eframe::Result {
    let app = App {
        state: State::default(),
        view, // built as above
    };
    let ui_theme = UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap();
    eframe::run_native(
        "My app",
        Default::default(),
        Box::new(|cc| {
            egui_component::set_theme(&cc.egui_ctx, ui_theme);
            Ok(Box::new(app))
        }),
    )
}
```

## 試してみる

これらのページの例はすべて編集できます。プレビューの下のテンプレートを変えると、入力に合わせてプレビューが変わります。

<x-ecml of="counter" />
