---
title: Color mode
description: Pick the light or dark theme each frame, follow the system's mode, and keep egui's own widgets in step.
---

## Pick a mode each frame

A theme file holds both modes. Keep a flag in your state and pass the matching `Theme` to components:

```rust
let theme = if self.dark { &self.ui_theme.dark } else { &self.ui_theme.light };
button::render(ui, "Save", button::Style::new_solid_md(theme), Default::default());
```

Nothing else changes: the next frame draws every component in the other mode.

## Follow the system

egui knows the system's mode, and in a browser it reads `prefers-color-scheme`. Read it once when the app starts, and let a button switch it after that:

```rust
if !self.mode_picked {
    self.mode_picked = true;
    self.dark = ui.ctx().system_theme() == Some(egui::Theme::Dark);
}
```

## Keep egui's widgets in step

egui_component never changes egui's `Visuals`, so egui's own widgets and panels keep theirs. Set egui's mode yourself, and give panels the theme's background:

```rust
let mut visuals = if self.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
visuals.panel_fill = theme.colors.bg.base;
ui.ctx().set_visuals(visuals);
```

## A switch in the header

The sun and moon button at the top of this site is an `icon_button`:

```rust
let icon = if self.dark { lucide::SUN } else { lucide::MOON };
if icon_button::render(ui, icon, "Toggle dark mode", icon_button::Style::new_ghost_md(theme)).clicked() {
    self.dark = !self.dark;
}
```
