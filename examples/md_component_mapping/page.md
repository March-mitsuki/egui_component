# Component mapping

The mapping function sees every block element before it is drawn, and returns
whether it drew it. This page maps four of them; everything else, like this
paragraph, is drawn the default way.

## Headings

Every `h2` here gets a rule under it. The mapping draws the heading's own text
with `children.show(ui)`, then the rule.

## Code blocks

Code blocks get a bar with their language and a button that copies the code.

```rust
fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}
```

## Callouts

> [!WARNING]
> Warnings become a filled card. What is inside is still Markdown, drawn by
> `children.show(ui)`: **strong**, `code` and [links](https://github.com/March-mitsuki/egui_component) work.

> A plain block quote is not mapped, so it keeps the default look.

## Your own tags

Raw HTML is drawn as its source, unless the mapping gives the tag a meaning. Here
`<counter />` becomes a button that counts its clicks:

<counter />

A tag the mapping does not know stays as text:

<unknown-tag />
