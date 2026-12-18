---
title: ID とエラー診断
description: エラーはファイル、行、列を示し、画面には最後に有効だったツリーが残ります。
---

## 使い方

最初のテンプレートが不正な場合、`load` はエラーを返します。不正な差し替えは最後に有効だった画面を保ち、ファイル、行、列、理由を `last_error` で報告します。無効にしない限り、フローティングのエラーウィンドウも表示されます。有効な差し替えでエラーは消えます。

明示的な `id` は `View` 内で一意である必要があります。`id` を持つコントロールは移動してもフォーカスと編集状態を保ちますが、自動 `id` は構造の変更で変わることがあります。マウントする場所ごとに 1 つの `View` を使います。

どれかのデモのテンプレートをわざと壊して、エラーを確認してみてください。

## Rust 側

```rust
let view = builder
    .error_window(false) // show errors in your own UI
    .load(source)?;
if let Some(error) = view.last_error() {
    // file:line:column: reason; the last valid tree stays visible
}
let focused = view.response("name").is_some_and(|r| r.has_focus());
```
