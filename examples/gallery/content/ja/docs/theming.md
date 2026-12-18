---
title: テーマ
description: テーマには、すべてのコンポーネントが読む色、角丸、文字サイズ、コントロールのサイズが、ライトとダークの両方で入っています。
---

## 1 つのファイルにライトとダーク

`UiTheme` は `light` と `dark` の 2 つの `Theme` を持ちます。JSON から読み込み、ふつうはアプリと一緒に置く `theme.json` を使います：

```rust
use egui_component::theme::UiTheme;

// バイナリに埋め込む方法。Web でも使えます。
let ui_theme = UiTheme::from_json_bytes(include_bytes!("theme.json"))?;
// ネイティブなら実行時にディスクから読むこともできます。
let ui_theme = UiTheme::from_json("assets/theme.json")?;

let theme = &ui_theme.light;
```

一度だけ読み込み、アプリの状態に保持します。コンポーネントは `&Theme` を受け取るので、フレームごとに描画中のモードを渡します。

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
| `button` | ボタンの各サイズ（`xs` から `lg`）の高さ、余白、文字とアイコンのサイズ |
| `avatar` | アバターの各サイズの大きさ |

カラースケールは `l0`（ライトモードで最も淡い色）から `l9` までの 10 段階と、`l5` から `l7` の塗りの上に描く文字用の `foreground` を持ちます。プリセットはどのスケールでも同じ段階を使うので、`red` のコンポーネントは `primary` の同じコンポーネントと同じ見た目になります：

```rust
let save = button::Style::new_solid_md(theme);
let delete = button::Style::new_solid_md_color(theme, theme.colors.red);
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

テーマはただのデータです。複製してどのフィールドでも変え、新しいものを渡せば、次のフレームから反映されます。このサイトのホームはこの方法でプライマリカラーを切り替えています。

```rust
let mut theme = ui_theme.light.clone();
theme.corner_radius.md = 12.0;
theme.colors.primary = ui_theme.light.colors.blue;
```
