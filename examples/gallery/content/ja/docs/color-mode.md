---
title: カラーモード
description: フレームごとにライトかダークのテーマを選び、システムの設定に合わせ、egui 標準のウィジェットもそろえます。
---

## フレームごとにモードを選ぶ

テーマファイルには両方のモードが入っています。状態にフラグを持ち、対応する `Theme` をコンポーネントに渡します：

```rust
let theme = if self.dark { &self.ui_theme.dark } else { &self.ui_theme.light };
button::render(ui, "Save", button::Style::new_solid_md(theme), Default::default());
```

ほかに変えるものはありません。次のフレームから、すべてのコンポーネントがもう一方のモードで描かれます。

## システムに合わせる

egui はシステムのカラーモードを知っていて、ブラウザでは `prefers-color-scheme` を読みます。起動時に一度読み取り、その後はボタンで切り替えます：

```rust
if !self.mode_picked {
    self.mode_picked = true;
    self.dark = ui.ctx().system_theme() == Some(egui::Theme::Dark);
}
```

## egui のウィジェットもそろえる

egui_component は egui の `Visuals` を変えないので、egui 標準のウィジェットやパネルはそのままです。egui のモードは自分で設定し、パネルにはテーマの背景色を使います：

```rust
let mut visuals = if self.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
visuals.panel_fill = theme.colors.bg.base;
ui.ctx().set_visuals(visuals);
```

## ヘッダーの切り替えボタン

このサイト上部の太陽と月のボタンは `icon_button` です：

```rust
let icon = if self.dark { lucide::SUN } else { lucide::MOON };
if icon_button::render(ui, icon, "Toggle dark mode", icon_button::Style::new_ghost_md(theme)).clicked() {
    self.dark = !self.dark;
}
```
