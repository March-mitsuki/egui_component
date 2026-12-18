---
title: Markdown
description: Draw Markdown documents with the theme, and draw chosen elements with your own components, as MDX does.
---

## Turn it on

Markdown is behind the `markdown` feature:

```toml
egui_component = { version = "0.5.0", features = ["markdown"] }
```

It reads CommonMark with GitHub's tables, task lists, strikethrough and alerts such as `> [!TIP]`.

## Parse once, draw every frame

Parse a document when its text changes, keep the result, and draw it each frame:

```rust
use egui_component::markdown;

let doc = markdown::Doc::parse(include_str!("page.md"), Default::default())?;

// Each frame, usually inside a scroll area:
markdown::render(
    ui,
    "page",
    &doc,
    markdown::Style::new(theme),
    markdown::Options::default(),
    |_, _, _| false, // draw every element the default way
);
```

## Draw elements your own way

The last argument is called for each block before it is drawn. Draw the element and return `true`, or return `false` to draw it the default way. `children.show(ui)` draws what the element contains:

```rust
markdown::render(ui, "page", &doc, markdown::Style::new(theme), markdown::Options::default(), |ui, element, children| {
    match element {
        markdown::Element::CodeBlock { lang, code } => {
            my_code_card(ui, theme, *lang, code);
            true
        }
        markdown::Element::BlockQuote { kind: Some(markdown::Alert::Warning) } => {
            my_warning(ui, theme, |ui| children.show(ui));
            true
        }
        _ => false,
    }
});
```

The mapping is a `Fn`, because it is called again for blocks inside other blocks. Keep state it changes in a `Cell` or `RefCell`.

## Headings and links

Every heading gets a slug, and `doc.headings()` lists them, which is enough for an outline like the one beside this page. A clicked `#slug` link scrolls to its heading. Other links open in the browser, unless you turn that off with `Options::default().open_urls(None)` and route them yourself from the response's `clicked_link`.

## With ECML

With the `ecml` feature too, a Markdown file can hold [ECML](../ecml/quick-start.md) tags and live components. Every page of this site is one: `Builder::load_markdown` loads it, and `Builder::markdown_element` draws chosen elements with ECML components. See the [ECML Markdown example](https://github.com/March-mitsuki/egui_component/tree/main/examples) in the repository.

## Examples in the repository

| Example | Shows |
| --- | --- |
| `md_hello_world` | The smallest page |
| `md_component_mapping` | Elements drawn by your own components |
| `md_live_editor` | A preview that follows the text as it is typed |
| `md_outline` | An outline and links between pages |
| `md_includes` | Code blocks read from files the compiler checks |
| `md_ecml` | A `.md` file with ECML in it |

```sh
cargo run --features markdown --example md_hello_world
```
