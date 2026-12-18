---
title: カラーモード
description: egui 自身のカラーモードでライトとダークのテーマを切り替え、システムの設定に合わせ、egui のパネルにテーマの背景色を使います。
---

## egui のモードがテーマのモード

テーマファイルには両方のモードが入っていて、コンポーネントは egui の visuals が今いる方で描画されます。egui 標準のウィジェットと同じように切り替えます：

```rust
ui.ctx().set_theme(egui::Theme::Dark);
```

他に変えるものはありません。次のフレームから、すべてのコンポーネントがもう一方のモードで描画されます。コンポーネントの中では、`ui.visuals().dark_mode` がどちらで描いているかを示します。

## システムに合わせる

egui は既定でシステムのモードに合わせ、ブラウザーでは `prefers-color-scheme` を読みます。切り替えた後でシステムに戻すには：

```rust
ui.ctx().set_theme(egui::ThemePreference::System);
```

## パネルにテーマの背景色を使う

egui_component は egui の `Visuals` を書き換えないので、egui 標準のウィジェットやパネルはそのままです。パネルにテーマの背景色を使うには、アプリの起動時にモードごとの egui の visuals を一度だけ設定します：

```rust
for (mode, theme) in [(egui::Theme::Light, &ui_theme.light), (egui::Theme::Dark, &ui_theme.dark)] {
    let mut visuals = mode.default_visuals();
    visuals.panel_fill = theme.colors.bg.base;
    cc.egui_ctx.set_visuals_of(mode, visuals);
}
```

## ヘッダーの切り替えボタン

このサイトの上部にある太陽と月のボタンは `IconButton` です：

```rust
let dark = ui.visuals().dark_mode;
let icon = if dark { lucide::SUN } else { lucide::MOON };
let ghost = IconButtonStyle::from_theme(ui, ButtonVariant::Ghost, None, ButtonSize::Md);
if ui.add(IconButton::new(icon, "Toggle dark mode").style(ghost)).clicked() {
    ui.ctx().set_theme(if dark { egui::Theme::Light } else { egui::Theme::Dark });
}
```
