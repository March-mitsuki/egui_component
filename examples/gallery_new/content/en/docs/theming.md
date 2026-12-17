---
title: Theming
description: A theme holds the colors, corners, text sizes and control sizes every component reads, in a light and a dark mode.
---

## Light and dark in one file

`UiTheme` holds two `Theme`s, `light` and `dark`. It is read from JSON, usually a `theme.json` you keep with your app:

```rust
use egui_component::theme::UiTheme;

// Embedded in the binary, which also works on the Web.
let ui_theme = UiTheme::from_json_bytes(include_bytes!("theme.json"))?;
// Or read from disk at run time, on native.
let ui_theme = UiTheme::from_json("assets/theme.json")?;

let theme = &ui_theme.light;
```

Load it once and keep it in your app's state. Components take a `&Theme`, so each frame you pass the mode you are drawing in.

## What a theme holds

| Field | What it is |
| --- | --- |
| `colors.bg` | Backgrounds: `base`, `subtle` and `accent` |
| `colors.fg` | Text: `base`, `subtle` and `accent` |
| `colors.primary` | The brand color, as a scale |
| `colors.gray`, `red`, `green`, `blue`, `yellow`, `orange` | More color scales |
| `focus_ring` | The keyboard focus ring's color and width |
| `corner_radius` | Corner sizes from `xxs` to `xl` |
| `text_size` | Text sizes from `xxs` to `xl` |
| `button` | Height, padding, text and icon size of each button size, `xs` to `lg` |
| `avatar` | The size of each avatar size |

A color scale has ten steps, `l0` (the lightest tint in light mode) to `l9`, and a `foreground` for text drawn on its solid steps `l5` to `l7`. Presets use the same steps in every scale, so a component in `red` looks like the same component in `primary`:

```rust
let save = button::Style::new_solid_md(theme);
let delete = button::Style::new_solid_md_color(theme, theme.colors.red);
```

## Make your own

The easiest way is [the theme generator](../theme-generator): pick a primary color, a neutral tone, a corner size and a focus ring, check the preview, then download `theme.json`.

You can also generate one in code. `theme_gen::generate` keeps the sizes of a base theme and makes new colors, corners and focus rings from a seed color:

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

## Check the contrast

`theme_gen::audit` lists the color pairs components draw together that don't reach the WCAG contrast they need, such as text on a background or the focus ring on a fill. An empty list means every pair passes.

```rust
for issue in theme_gen::audit(&ui_theme.dark) {
    println!("{} on {}: {:.1}:1, needs {}:1", issue.foreground, issue.background, issue.ratio, issue.required);
}
```

## Changing it at run time

A theme is plain data. Clone it, change any field, and pass the new one: the next frame draws with it. The home page of this site does this to switch the primary color.

```rust
let mut theme = ui_theme.light.clone();
theme.corner_radius.md = 12.0;
theme.colors.primary = ui_theme.light.colors.blue;
```
