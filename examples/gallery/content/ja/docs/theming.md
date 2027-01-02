---
title: テーマ
description: テーマには、すべてのコンポーネントが読む色、角丸、影、文字サイズ、コントロールのサイズが、ライトとダークの両方で入っています。
---

## 1 つのファイルにライトとダーク

`UiTheme` は `light` と `dark` の 2 つの `Theme` を持ちます。JSON から読み込み、ふつうはアプリと一緒に置く `theme.json` を使います：

```rust
use egui_component::theme::UiTheme;

// バイナリに埋め込む方法。Web でも使えます。
let ui_theme = UiTheme::from_json_bytes(include_bytes!("theme.json"))?;
// ネイティブなら実行時にディスクから読むこともできます。
let ui_theme = UiTheme::from_json("assets/theme.json")?;

egui_component::set_theme(&cc.egui_ctx, ui_theme);
```

アプリの起動時に一度だけ設定します。コンポーネントは egui のコンテキストからテーマを読み、egui の visuals が今いるモードで描画するので、ライトとダークの切り替えに他の作業はいりません。自分で描くときは、`egui_component::theme::current(ui)` が `ui` の描画に使う `Theme` を返します。

## テーマの中身

| フィールド | 内容 |
| --- | --- |
| `colors.bg` | 背景色：`base`、`subtle`、`accent` |
| `colors.fg` | 文字色：`base`、`subtle`、`accent` |
| `colors.primary` | ブランドカラーのスケール |
| `colors.gray`、`red`、`green`、`blue`、`yellow`、`orange` | ほかのカラースケール |
| `focus_ring` | キーボードフォーカスリングの色と太さ |
| `corner_radius` | `xxs` から `xl` までの角丸 |
| `text_size` | `xxs` から `xl` までの文字サイズ |
| `shadow` | 影。`popover` はポップオーバー、メニュー、ツールチップ、トースト用、`dialog` はダイアログ、ドロワー、ウィンドウ用 |
| `button` | ボタンの各サイズ（`xs` から `lg`）の `min_height`、`inner_margin`、`text_size`、`icon_size`、`icon_spacing` |
| `avatar` | アバターの各サイズの大きさ |

影は `egui::Shadow` で、`offset`（右、下）、`blur`、`spread`、`color` を持ちます。ファイル内の色は egui の内部と同じく、アルファを乗算済みの `[r, g, b, a]` です。半透明の白は `[128, 128, 128, 128]` になります。

カラースケールは `l0`（ライトモードで最も淡い色）から `l9` までの 10 段階と、`l5` から `l7` の塗りの上に描く文字用の `foreground` を持ちます。スタイルはどのスケールでも同じ段階を使うので、`red` のコンポーネントは `primary` の同じコンポーネントと同じ見た目になります：

```rust
let red = theme::current(ui).colors.red;
let save = ButtonStyle::builder().build(ui);
let delete = ButtonStyle::builder().color(red).build(ui);
```

## 自分のテーマを作る

いちばん簡単なのは[テーマジェネレーター](../theme-generator)です。プライマリカラー、ニュートラルの色味、角丸、フォーカスリングを選び、プレビューを確認してから `theme.json` をダウンロードします。

コードで生成することもできます。`theme_gen::generate` はベースのテーマのサイズを保ったまま、シードカラーから新しい色、角丸、フォーカスリングを作ります：

```rust
use egui_component::theme_gen;

let generated = theme_gen::generate(
    &ui_theme,
    theme_gen::Options {
        seed: egui::Color32::from_rgb(0x27, 0x74, 0xda),
        radius: 10.0,
        ..Default::default()
    },
);
```

## コントラストを確認する

`theme_gen::audit` は、背景の上の文字や塗りの上のフォーカスリングなど、コンポーネントが組み合わせて描く色のうち、必要な WCAG コントラストに届かないものを列挙します。空なら全部合格です。

```rust
for issue in theme_gen::audit(&ui_theme.dark) {
    println!("{} on {}: {:.1}:1, needs {}:1", issue.foreground, issue.background, issue.ratio, issue.required);
}
```

## 実行時に変える

テーマはただのデータです。複製してどのフィールドでも変え、新しいものを設定すれば、それ以降のコンポーネントに反映されます。このサイトのホームはこの方法でプライマリカラーを切り替えています。

```rust
let mut changed = ui_theme.clone();
changed.light.corner_radius.md = 12.0;
changed.light.colors.primary = ui_theme.light.colors.blue;
egui_component::set_theme(ui.ctx(), changed);
```
