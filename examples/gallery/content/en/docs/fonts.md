---
title: Fonts
description: Use egui's default fonts, or add your own with every weight, fallbacks for other scripts, and fonts fetched at run time.
---

## Fonts live in the context

Fonts belong to an egui `Context`, as the theme does. egui's own font table is the only catalog: put fonts in with `font::add`, or with egui's `ctx.set_fonts` and `ctx.add_font`, and pick the ones components draw with by name. A change takes effect at the start of the next pass; there is nothing to call every frame. Without any fonts, components use egui's default fonts.

```rust
use egui_component::font::{self, FontFace};

font::add(ctx, "Inter", FontFace::new(inter_bytes))?;
font::add(ctx, "Noto Sans SC", FontFace::new(cjk_bytes).index(2))?;
font::set_default(ctx, ["Inter", "Noto Sans SC"]);
```

## Add a family

You read the font file yourself, from disk, from the binary or from the network, and hand over its bytes: a `Vec<u8>`, `include_bytes!(..)` or a shared `Blob`. The bytes are shared, never copied. Each `add` puts one face into a family, under the weight and style the file declares; `set_family` replaces every face of a family at once:

```rust
font::set_family(ctx, "Inter", [
    FontFace::new(regular_bytes),
    FontFace::new(bold_bytes),
])?;
ctx.request_repaint(); // wakes an idle app after loading in the background
```

A variable font with a `wght` axis draws every weight, so one file is a whole family from Thin to Black. Adding the same face again changes nothing, so calling `add` every frame is cheap. `font::remove(ctx, "Inter")` takes a family out.

## The default fonts and fallbacks

`set_default` lists the fonts components draw with, first to last: where one lacks a character, such as Chinese or Japanese, the next one draws it.

```rust
// A collection file is read once; its faces share the bytes. Native only.
let cjk = FontFace::from_path("/fonts/NotoSansCJK-VF.otf.ttc")?;
font::add(ctx, "Noto Sans SC", cjk.clone().index(2))?; // face 2: Simplified Chinese
font::set_default(ctx, ["Inter", "Noto Sans SC"]);
```

Without `set_default`, components use every family added with `add`, in the order added. A name can also be the key of a font your app put in egui's table itself, such as egui's own `"Hack"`: `set_default(ctx, ["MyFont", "Noto Sans SC"])`.

The faces of a CJK collection cover the same characters in each region's glyph shapes (in Noto Sans CJK: 0 Japanese, 1 Korean, 2 Simplified Chinese, 3 Traditional Chinese, 4 Hong Kong). Use the one that matches the UI's language; this site switches with the page's language.

## Using a family

A text style names a family, or `None` for the default fonts:

```rust
let mut style = TextStyle::builder().build(ui);
style.font_family = Some("Noto Sans SC".into());
ui.add(Text::new("你好").style(style));
```

The family draws first and the default fonts fill in what it lacks; a name that is not loaded draws with the default fonts. For text you lay out with egui yourself, get the family during the UI pass:

```rust
let family = font::egui_family(ui.ctx(), Some("Inter"), FontWeight::Bold, false);
let font = egui::FontId::new(16.0, family);
```

## egui's own widgets

egui's `Proportional` and `Monospace` families stay as they are, so `ui.label` keeps egui's fonts. To have egui's widgets use yours too, put them first in egui's family; egui's own fonts stay after them for the characters yours lack:

```rust
font::set_egui_family(ctx, egui::FontFamily::Proportional, ["Inter", "Noto Sans SC"]);
font::set_egui_family(ctx, egui::FontFamily::Monospace, ["JetBrains Mono", "Noto Sans SC"]);
```

egui's families have no weights, so they get each font's regular face. Code in Markdown and the `code` component use egui's `Monospace` followed by the default fonts, so Chinese in a comment draws even when you leave `Monospace` alone.

## Your own `ctx.set_fonts`

If your app replaces egui's table with `ctx.set_fonts` later, its table wins: faces added with `font::add` that it leaves out are gone, and so are changes from `set_egui_family`. The default fonts still apply to components, picked from the new table. Call `ctx.set_fonts` when your fonts change rather than every frame, or it and the components keep replacing each other's work.

## On the Web

Reading files and system fonts (`FontFace::from_path`, `FontFace::system`) is native only. In a browser, download the font bytes yourself, for example with `ehttp`, and hand them to `FontFace::new` when they arrive.

> [!NOTE]
> A font with a tall ascent, as many CJK fonts have, sits low next to icons. `FontFace::new(bytes).y_offset(-0.1)` moves its glyphs up without changing line heights.
