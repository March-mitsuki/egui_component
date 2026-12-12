# Hello, Markdown!

This window draws a plain `.md` file with **egui_component**: the theme's text
sizes and colors, and the crate's own components for code, checkboxes and rules.

## What it understands

- *Emphasis*, **strong**, ~~strikethrough~~ and `inline code`
- [Links](https://github.com/March-mitsuki/egui_component), which open when clicked
- Task lists:
  - [x] parse once
  - [ ] draw every frame

```rust
let doc = markdown::Doc::parse(source, Default::default())?;
markdown::render(ui, "doc", &doc, markdown::Style::new(theme), Default::default(), |_, _, _| false);
```

> [!TIP]
> GitHub alerts are block quotes with a kind, so GitHub shows them too.

| Element | Drawn with |
| :-- | :-- |
| Code blocks | `code` |
| Task items | `checkbox` |
| Rules | `separator` |

---

Edit `examples/md_hello_world/hello.md` and run the example again to see your changes.
