---
title: パッケージを使う
description: パッケージを追加し、バージョンを合わせ、Rust または ECML から使います。
---

## 追加する

```sh
cargo add egcpkg_dnd
```

使っている egui_component とマイナーバージョンが同じパッケージを選びます。公式パッケージは本体と一緒にリリースするので、まったく同じバージョンを使ってください。

```toml
[dependencies]
egui = "0.37"
egui_component = { version = "0.6.1", features = ["ecml"] }
egcpkg_dnd = "0.6.1"
```

> [!WARNING]
> 描画するクレートは、すべて同じ egui を使う必要があります。`egui::Ui` が必要なのに別の `egui::Ui` が渡された、とコンパイラーに言われたら、ビルドに 2 つのバージョンの egui が入っています。`cargo tree -d` で、2 つ目を持ち込んだクレートがわかります。

## Rust から使う

egui_component のコンポーネントと同じように、任意の egui `Ui` で呼び出します。`egui_component::set_theme` で設定したテーマで描画されます。

```rust
use egcpkg_dnd::{draggable::Draggable, droppable::Droppable};

Draggable::new(Id::unique("report"), "report.pdf".to_owned())
    .show(ui, |ui| ui.add(Text::new("report.pdf")));

let trash = Droppable::new().show::<String, _>(ui, |ui| ui.add(Text::new("Trash")));
if let Some(file) = trash.dropped {
    state.delete(&file.payload);
}
```

ECML を使わない場合は、パッケージのデフォルト feature を無効にすると、ECML 関連は一切コンパイルされません：

```sh
cargo add egcpkg_dnd --no-default-features
```

## ECML から使う

egui_component の `ecml` feature を有効にし、`View` にパッケージを登録します。derive では `#[view]` に書きます：

```rust
#[derive(ecml::Bind)]
#[view(package = egcpkg_dnd::package())]
struct State {
    /// What was dropped last.
    #[model]
    dropped: String,
}

#[ecml::bind]
impl State {
    #[on]
    fn delete(&mut self) {
        println!("Deleted {}", self.dropped);
    }
}

let view = ecml::View::<State>::derived().load(ecml::source!("ui/files.ecml"))?;
```

ビルダーでも同じことができます：

```rust
let view = ecml::View::<State>::builder()
    .package(egcpkg_dnd::package())
    .model("dropped", |s| s.dropped.clone(), |s, v| s.dropped = v)
    .on("delete", |s| s.delete())
    .load(ecml::source!("ui/files.ecml"))?;
```

これでテンプレートからパッケージのファイルをインポートできます。`./` か `../` で始まるものは自分のファイルで、それ以外はパッケージ名で始まります：

```ecml
import Draggable from "egcpkg_dnd/draggable.ecml"
import Droppable from "egcpkg_dnd/droppable.ecml"

<layout item_spacing.y="8.0">
    <Draggable payload="report.pdf"><text>report.pdf</text></Draggable>
    <Droppable :dropped="dropped" :on_drop="delete"><text>Trash</text></Droppable>
</layout>
```

## 必要なものはすべて渡す

パッケージのファイルからは、登録した名前は見えません。見えるのは渡された prop だけです。上のテンプレートで `Droppable` が payload を `dropped` に書き、続けて `delete` を実行するのは、その 2 つを渡しているからです。

ほかのパッケージを使うパッケージは、それらも一緒に持ってきます。たとえば `egcpkg_grid_layout` は `egcpkg_dnd` を使っていますが、登録するのは前者だけです。`egcpkg_dnd` のファイルを自分でもインポートするなら、それも登録します。

<x-actions primary="例を見る" primary_href="example.md" secondary="パッケージを作る" secondary_href="create.md" />
