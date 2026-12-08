# FAQ

Back to the [guide](guide.md).

## Which features do I need?

`markdown` for documents. Add `code` for highlighted code blocks if you map them
to the `code` component, as `md_component_mapping` does.

## Why parse once?

Parsing reads the whole text. Drawing a parsed document only lays out what is on
screen, so keep the `Doc` and parse again only when the text changes; see
`md_live_editor`.

## Can links open other pages of my app?

Yes: turn `Options::open_urls` off and read `Response::clicked_link`, as this
example does. The guide's [Links](guide.md#links) section shows how it behaves.
