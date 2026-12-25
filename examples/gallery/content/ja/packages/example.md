---
title: 例
description: egui_component、3 つのパッケージ、egui_plot で作り、状態を 1 つだけ共有するダッシュボード。
---

このダッシュボードは 5 つのクレートでできています。状態を 1 つ共有しているので、どこかで操作するとほかの部分にも反映されます：

- **Memory** をグラフにドラッグすると、その線が現れます。
- スイッチで線を表示したり隠したりできます。
- チャットに `show network` と書いてみてください。
- タイトルをドラッグしてパネルを動かし、右下の角でサイズを変えられます。

<x-package of="mix" />

## それぞれの役割

| クレート | 担当 |
| --- | --- |
| `egui_component` | カード、スイッチ、バッジ、期間の選択、すべてのテキスト |
| `egcpkg_grid_layout` | 動かしたりサイズを変えたりできるパネル |
| `egcpkg_dnd` | 指標をグラフにドラッグする操作 |
| `egcpkg_message_scroll` | チャット |
| [`egui_plot`](https://github.com/emilk/egui_plot) | グラフ。私たちのパッケージではありません |

どれもほかのクレートのことを知りません。それぞれが渡された `Ui` に描画し、何が起きたかを知らせ、`State` がそれらをつなぎます。

## ほかの egui ライブラリと使う

egui の `Ui` に描画するライブラリなら、デスクトップでも Web でも同じように使えます。気を付けることは 2 つです：

- **egui のバージョンを 1 つにそろえる。** 使っている egui に対応するリリースを選びます。egui 0.37 なら egui_plot 0.38 です。
- **ほかのライブラリの色は、別に設定が必要な場合があります。** egui_component は既存の UI に干渉しないので、`set_theme` が効くのは私たちのコンポーネントだけです。ほかのライブラリの色は、そのライブラリの作法に従って設定します。たとえば上の `plot` 関数は、テーマの色を egui_plot に渡しています。

## ECML で書く

テンプレートでは、egui_plot もタグになります。`<x-plot>` は、上と同じ `plot` 関数を呼ぶ [Rust ウィジェット](../ecml/rust-widgets.md)です。テンプレートを編集して、パネルを並べ替えてみてください：

<x-ecml of="mix" />

状態には、3 つのパッケージとこのウィジェットを登録しています：

```rust
#[derive(ecml::Bind)]
#[view(
    package = egcpkg_dnd::package(),
    package = egcpkg_grid_layout::package(),
    package = egcpkg_message_scroll::package()
)]
struct State { /* ... */ }

#[ecml::bind]
impl State {
    #[widget("plot")]
    fn chart(ui: &mut Ui, cx: &mut ecml::Cx<Self>) -> Response {
        let state = cx.state();
        plot(ui, &state.shown(), state.minutes())
    }
}
```
