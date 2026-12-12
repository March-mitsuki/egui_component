# Guide

This page and the [FAQ](faq.md) are two Markdown files. The outline on the left
lists this page's headings from `Doc::headings()`; click one to scroll to it.

## Install

Add the crate with the `markdown` feature. Questions about features are answered
in the FAQ, under [which features to enable](faq.md#which-features-do-i-need).

```toml
egui_component = { version = "0.4", features = ["markdown"] }
```

## Parse

Parse a document once, when it loads or changes:

```rust
let doc = markdown::Doc::parse(source, Default::default())?;
```

Every heading gets a slug, as on GitHub, so `## Parse` becomes `#parse`.

## Draw

Draw the parsed document every frame, inside a scroll area. A link to a heading
of the same page, such as [back to Install](#install), scrolls there by itself.

## Links

This example turns `Options::open_urls` off, so the document opens nothing by
itself, except links to its own headings. It reads `Response::clicked_link` instead:

- a link to another page, such as [the FAQ](faq.md), switches pages;
- `faq.md#slug` switches pages and then scrolls to that heading;
- [an address on the Web](https://github.com/March-mitsuki/egui_component) opens
  in the browser, as the application chooses.

## Long sections

Long pages are where an outline helps. The rest of this section is only here to
make the page long enough to scroll.

Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor
incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud
exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat.

Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu
fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in
culpa qui officia deserunt mollit anim id est laborum.

### A third level

Headings of every level are in the outline, indented by level.

Sed ut perspiciatis unde omnis iste natus error sit voluptatem accusantium
doloremque laudantium, totam rem aperiam, eaque ipsa quae ab illo inventore
veritatis et quasi architecto beatae vitae dicta sunt explicabo.

## The end

[Back to the top](#guide).
