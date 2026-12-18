---
title: ソースとホットリロード
description: テンプレートのテキストの出どころと、編集が実行中のアプリに届く仕組み。
---

## 使い方

`source` マクロは呼び出し側 `crate` の `Cargo.toml` を基準にパスを解決します。debug `assertions` が有効なネイティブビルドはファイルを読み込み、保存後およそ 150 `ms` ごとに確認して再読み込みします。

release と WASM のビルドはコンパイル時にテキストを埋め込みます。テンプレートは読み込み時に検証され、差し替えは次のフレームの境界で適用され、状態と handler は保持されます。Rust のコードや登録内容の変更には再ビルドが必要です。

## Rust 側

```rust
// Debug native: file + hot reload. Release and WASM: embedded.
let source = ecml::source!("ui/form.ecml");
// Explicit overrides:
let source = ecml::Source::inline("form.ecml", text);
let source = ecml::Source::file("ui/form.ecml"); // native only
// Queue a replacement for the next frame:
view.replace(new_text);
```
