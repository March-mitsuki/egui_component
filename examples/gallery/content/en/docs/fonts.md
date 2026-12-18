---
title: Fonts
description: Use egui's default fonts, or load your own with every weight, fallbacks for other scripts, and fonts fetched at run time.
---

## The font manager

Components ask for a family and a weight, such as Regular or SemiBold, and `FONT_MANAGER` finds the face to draw. With nothing loaded, egui's default fonts are used. Call `apply` once per frame, before drawing components, so fonts loaded since the last frame reach egui:

```rust
use egui_component::consts::FONT_MANAGER;

fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    FONT_MANAGER.apply(ui.ctx());
    // ...components
}
```

## Load a family

Read the font files yourself, from disk, the binary or the network, then hand the bytes over. Bytes are shared, not copied:

```rust
use egui_component::consts::{DEFAULT_FONT_FAMILY_ALIAS, FONT_MANAGER};
use std::sync::Arc;

FONT_MANAGER.replace_family(DEFAULT_FONT_FAMILY_ALIAS, &[
    (Arc::new(regular_bytes), 0),
    (Arc::new(bold_bytes), 0),
])?;
ctx.request_repaint(); // wakes an idle app after loading in the background
```

A variable font with a `wght` axis draws every weight, so one file gives a family from Thin to Black.

## Fallbacks for other scripts

Text in a script the main font lacks, such as Chinese or Japanese, is drawn with the families in the fallback chain:

```rust
// One collection file, read once: its faces share the bytes. Native only.
let cjk = FontManager::read_file("NotoSansCJK-VF.otf.ttc")?;
FONT_MANAGER.load_from_bytes("cjk", cjk.clone(), 2)?; // face 2: Simplified Chinese
FONT_MANAGER.set_fallback_chain(&["cjk"]);
```

The faces of a CJK collection cover the same characters but draw them the way each region does (in Noto Sans CJK: 0 Japanese, 1 Korean, 2 Simplified Chinese, 3 Traditional Chinese, 4 Hong Kong). Put the face that matches your UI's language first. This site switches it with the page's language.

## Using a family

Text styles name their family, the default one unless you change it:

```rust
let style = TextStyle {
    font_family: "cjk".into(),
    ..TextStyle::from_theme(ui, TextVariant::Body)
};
ui.add(Text::new("你好").style(style));
```

To draw with egui directly, ask for the family during the UI pass:

```rust
let family = FONT_MANAGER.get_egui_font_family(ctx, DEFAULT_FONT_FAMILY_ALIAS, FontWeight::Bold, false);
```

## On the Web

Reading files and system fonts works on native only. In a browser, fetch the font bytes, for example with `ehttp`, and pass them to `replace_family` or `load_from_bytes` when they arrive.

> [!NOTE]
> Fonts with tall ascents, as many CJK fonts have, can sit low next to icons. `FONT_MANAGER.set_y_offset_factor(family, -0.1)` moves the glyphs up without changing line heights.
