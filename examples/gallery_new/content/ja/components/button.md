---
title: Button
description: 操作を実行するボタン。4 つのバリアントと 3 つのサイズがあり、無効状態と読み込み中の状態、左右どちらかのアイコンに対応します。
---

<x-demo of="Component::Button" />

## バリアント

どのバリアントにも `sm`、`md`、`lg` のプリセットがあり、色はテーマの primary スケールから取ります。

```rust
let solid = button::Style::new_solid_md(theme);
let outline = button::Style::new_outline_md(theme);
let quiet = button::Style::new_ghost_sm(theme);
```

> [!TIP]
> `Style` が決めるのは見た目だけです。状態とスクリーンリーダーが読み上げる名前は `Options` に入れるので、読み込み中・無効・通常のどれでも同じ `Style` を使えます。

## Options

| フィールド | 型 | 説明 |
| --- | --- | --- |
| `state` | `ButtonState` | `None`、`Disable`、`Loading` のいずれか |
| `aria_label` | `Option<&str>` | スクリーンリーダーが読み上げる名前。既定はボタンの文字 |

## ECML では

`<button>` は同じ選択肢を属性で受け取ります：`variant`、`size`、`disabled`、`loading`、そしてハンドラーは `@click` です。

```html
<button variant="outline" :disabled="!dirty" @click="save">Save</button>
```
