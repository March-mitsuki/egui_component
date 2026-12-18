---
title: Color mode
description: Switch between the light and dark theme with egui's own color mode, follow the system's, and give egui's panels the theme's background.
---

## egui's mode is the theme's mode

A theme file holds both modes, and components draw the one egui's visuals are in. Switch it as you would for egui's own widgets:

```rust
ui.ctx().set_theme(egui::Theme::Dark);
```

Nothing else changes: the next frame draws every component in the other mode. Inside a component, `ui.visuals().dark_mode` says which one it draws.

## Follow the system

egui follows the system's mode by default, and in a browser it reads `prefers-color-scheme`. Go back to it after a switch with:

```rust
ui.ctx().set_theme(egui::ThemePreference::System);
```

## Give panels the theme's background

egui_component never changes egui's `Visuals`, so egui's own widgets and panels keep theirs. To give panels the theme's background, set egui's visuals of each mode once, when the app starts:

```rust
for (mode, theme) in [(egui::Theme::Light, &ui_theme.light), (egui::Theme::Dark, &ui_theme.dark)] {
    let mut visuals = mode.default_visuals();
    visuals.panel_fill = theme.colors.bg.base;
    cc.egui_ctx.set_visuals_of(mode, visuals);
}
```

## A switch in the header

The sun and moon button at the top of this site is an `IconButton`:

```rust
let dark = ui.visuals().dark_mode;
let icon = if dark { lucide::SUN } else { lucide::MOON };
let ghost = IconButtonStyle::from_theme(ui, ButtonVariant::Ghost, None, ButtonSize::Md);
if ui.add(IconButton::new(icon, "Toggle dark mode").style(ghost)).clicked() {
    ui.ctx().set_theme(if dark { egui::Theme::Light } else { egui::Theme::Dark });
}
```
