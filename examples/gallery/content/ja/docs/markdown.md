---
title: Markdown
description: Markdown 文書をテーマに沿って描画し、MDX のように指定した要素を自分のコンポーネントで描きます。
---

## 有効にする

Markdown は `markdown` feature で有効になります：

```toml
egui_component = { version = "0.5.0", features = ["markdown"] }
```

CommonMark に加えて、GitHub の表、タスクリスト、取り消し線、`> [!TIP]` のようなアラートを読み取ります。

## 一度パースして、毎フレーム描く

文章が変わったときに一度パースして結果を保持し、毎フレーム描画します：

```rust
use egui_component::markdown;

let doc = markdown::Doc::parse(include_str!("page.md"), Default::default())?;

// 毎フレーム。ふつうはスクロールエリアの中で：
markdown::render(
    ui,
    "page",
    &doc,
    markdown::Style::new(theme),
    markdown::Options::default(),
    |_, _, _| false, // すべての要素を既定の方法で描く
);
```

## 要素を自分の方法で描く

最後の引数は、各ブロックを描く前に呼ばれます。要素を描いて `true` を返すか、`false` を返して既定の方法で描かせます。`children.show(ui)` は要素の中身を描きます：

```rust
markdown::render(ui, "page", &doc, markdown::Style::new(theme), markdown::Options::default(), |ui, element, children| {
    match element {
        markdown::Element::CodeBlock { lang, code } => {
            my_code_card(ui, theme, *lang, code);
            true
        }
        markdown::Element::BlockQuote { kind: Some(markdown::Alert::Warning) } => {
            my_warning(ui, theme, |ui| children.show(ui));
            true
        }
        _ => false,
    }
});
```

ブロックの中のブロックでも呼ばれるので、割り当ては `Fn` です。変更する状態は `Cell` や `RefCell` に入れてください。

## 見出しとリンク

見出しにはそれぞれスラッグが付き、`doc.headings()` で一覧できます。このページの横にあるような目次が作れます。`#slug` のリンクをクリックするとその見出しまでスクロールします。ほかのリンクはブラウザで開きますが、`Options::default().open_urls(None)` で止めて、戻り値の `clicked_link` から自分でルーティングすることもできます。

## ECML と組み合わせる

`ecml` feature も有効にすると、Markdown ファイルに [ECML](../ecml/quick-start.md) のタグやライブのコンポーネントを書けます。このサイトの各ページがそうです。`Builder::load_markdown` でページを読み込み、`Builder::markdown_element` で指定した要素を ECML コンポーネントで描きます。リポジトリの [ECML Markdown の例](https://github.com/March-mitsuki/egui_component/tree/main/examples)を参照してください。

## リポジトリの例

| 例 | 内容 |
| --- | --- |
| `md_hello_world` | いちばん小さなページ |
| `md_component_mapping` | 自分のコンポーネントで描く要素 |
| `md_live_editor` | 入力に合わせて更新されるプレビュー |
| `md_outline` | 目次とページ間のリンク |
| `md_includes` | コンパイラーが確認したファイルから読むコードブロック |
| `md_ecml` | ECML を含む `.md` ファイル |

```sh
cargo run --features markdown --example md_hello_world
```
