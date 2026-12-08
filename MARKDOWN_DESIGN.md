# Contributing to Markdown

[English](MARKDOWN_DESIGN.md) | [中文](MARKDOWN_DESIGN.zh.md)

This guide defines the goals, architectural boundaries, and behavioral contracts
for contributors to the optional `markdown` feature and its ECML integration. Read
it before changing the parser, the renderer, the ECML blocks, or the gallery's
content pipeline. General repository workflow is documented in
[Contributing](CONTRIBUTING.md); the ECML language is in the
[ECML design guide](ECML_DESIGN.md).

> **Status:** layers 1 (`markdown`) and 2 (ECML in Markdown) are implemented;
> layer 3 is planned. Update the sections as each phase lands.

## Goals and boundaries

Markdown is how documentation is written: in the repository, on GitHub, in
editors, and in what AI tools read and write. The `markdown` feature draws Markdown
documents in egui with this library's theme and components, and lets a document
embed ECML, the way MDX embeds JSX, so a page can show live, editable examples
between its paragraphs. As with MDX's `components`, an application can also map
Markdown's own elements, such as headings, code blocks or block quotes, to drawing
of its own.

- Files stay plain `.md`. There is no new extension or dialect name: the embedded
  components are ECML elements, which Markdown already allows as raw HTML, so
  GitHub, editors and AI tools read the files as they are, and show the tags they
  do not understand as text.
- Three layers, each usable without the ones above it:
  1. `markdown`: parse and draw Markdown, with no ECML;
  2. ECML in Markdown: ECML elements and live examples inside a document;
  3. the gallery, rewritten as Markdown pages served both drawn and as raw `.md`.
- The renderer is host-independent, like ECML: it takes `egui::Ui` and `Theme`,
  reuses the existing components, and leaves windows, input and repaints to the
  host.
- Not a goal: HTML or CSS rendering, MDX's JavaScript expressions, mapping inline
  elements to components (see Component mapping), or arbitrary Rust called from a
  document. Anything a document runs comes from what the
  application registered, as in ECML.

## Naming and placement

- The feature is `markdown` and the module `src/markdown`, beside `src/ecml` and
  `src/components`. It is not a single component: it has a document model, a
  heading outline and front matter as well as a renderer. Only `markdown::render`
  follows the component conventions (`Style`, `Options`,
  `render(ui, id_salt, ..., style, options)`).
- The ECML integration lives in `src/ecml/markdown.rs`, compiled when both `ecml`
  and `markdown` are enabled. It needs the ECML compiler's internals (registry,
  imports, diagnostics, hot reload), so the dependency runs one way: `markdown`
  knows nothing about ECML, and `ecml` uses `markdown`.
- `full` enables `markdown`.

## Layer 1: `markdown`

```rust
use egui_component::markdown;

let doc = markdown::Doc::parse(source, markdown::ParseOptions::default())?;
markdown::render(
    ui, "doc", &doc, markdown::Style::new(theme), markdown::Options::default(),
    |_, _, _| false, // draw every element the default way
);
```

### Parsing

- [pulldown-cmark](https://crates.io/crates/pulldown-cmark), an optional
  dependency of the feature: pure Rust, small, and builds for wasm. CommonMark
  plus the GitHub extensions: tables, task lists, strikethrough, autolinks and
  alerts. An alert, `> [!NOTE]` and its siblings `TIP`, `IMPORTANT`, `WARNING`
  and `CAUTION`, is a block quote with a `kind`, so callouts need no syntax of our
  own and GitHub shows them too.
- Parse once, draw every frame: `Doc` owns the parsed blocks. Applications keep it
  and parse again only when the source changes.
- `Doc::headings()` lists every heading with its level, text and a slug, unique
  within the document, made as GitHub makes them. Hosts use it for anchors and an
  "On this page" outline.
- Front matter: an optional block between `---` lines at the very top, read as
  `key: value` lines. `Doc::front_matter()` returns them, as strings. This is a
  small subset of YAML, not YAML: no nesting, lists or types, and no YAML
  dependency. ECML's `import` lines also go there (see Layer 2).
- Includes: a fenced code block whose info string has `file=PATH` takes its text
  from `ParseOptions::include`, a function `|path| -> Option<&'static str>`.
  Applications fill it with `include_str!`, so the code shown is the file the
  compiler checked. A path the function does not know is an error naming the line.
  The block's own text is ignored.

  ````md
  ```rust file=pages/icon_button.rs
  ```
  ````

### Rendering

| Markdown | Drawn with |
| --- | --- |
| Paragraphs, emphasis, strong, strikethrough, inline code | `text`, the theme's text styles |
| Headings | `text`, the theme's heading sizes |
| Fenced and indented code | `code` with the `code` feature; monospace `text` without it |
| Lists and task lists | `text` with markers; task items show a read-only checkbox |
| Block quotes | `frame` with an accent border; alerts in their kind's color, with its title ("Note", "Tip", ...) |
| Tables | egui's grid, with the theme's colors |
| Code blocks and tables wider than the document | `scroll_area`, scrolling sideways (`Style::scroll_area`) |
| Thematic breaks | `separator` |
| Images | `egui::Image`, through the loaders the application installed |
| Links | `link`'s colors and underline (`Style::link`), drawn among the text; see below |
| Raw HTML | its source as text in layer 1; ECML in layer 2 |

- Links: the target of a clicked link is in `Response::clicked_link`. Two switches,
  both on by default, decide what else happens: with `Options::open_anchors` a link
  to `#slug` scrolls to that heading, and `Options::open_urls`, an
  `Option<link::Target>`, opens any other in the same or a new tab, as the `link`
  component's `Options::open` does. `open_urls(None)` alone keeps in-page links
  working while the application routes the rest, such as relative links to its other pages. `markdown::scroll_to_heading(ctx, response.id, slug)` scrolls
  the same way from Rust, for an outline; the document must be in a scroll area.
- Text is selectable, like `text`'s default.
- `Style::new(theme)` builds every size and color from the theme; fields are public
  like other components' `Style`s.

### Component mapping

The last parameter of `render` maps elements to the caller's own drawing, as MDX's
`components` does. It is called once for each block element before the default
drawing, and returns whether it drew the element; `false` falls back to the
default.

```rust
markdown::render(ui, "doc", &doc, style, options, |ui, element, children| match element {
    markdown::Element::Heading { level: 2, slug, .. } => {
        my_heading(ui, slug, children);
        true
    }
    markdown::Element::BlockQuote { kind: Some(markdown::Alert::Warning) } => {
        my_callout(ui, |ui| children.show(ui));
        true
    }
    _ => false,
});
```

- Elements take MDX's and HTML's names, and `Element`'s variants follow them:

  | Name | `Element` | Carries |
  | --- | --- | --- |
  | `h1`–`h6` | `Heading` | `level`, `slug`, `text` |
  | `p` | `Paragraph` | |
  | `pre` | `CodeBlock` | `lang`, `code` (after includes) |
  | `blockquote` | `BlockQuote` | `kind: Option<Alert>` |
  | `img` | `Image` | `src`, `alt`, `title` |
  | `hr` | `Rule` | |
  | `table` | `Table` | the column alignments |
  | `ul`, `ol` | `List` | `ordered`, `start` |
  | `li` | `Item` | `task: Option<bool>`, the checkbox of a task item |
  | raw HTML | `Html` | `source` |

  `Element` is `#[non_exhaustive]`, so new kinds can be added without breaking
  callers.
- `children.show(ui)` draws what the element contains: a heading's or a
  paragraph's text, a quote's or an item's blocks, a table's rows. A mapped
  container can wrap the original content, like `children` in MDX. Elements
  without children, `pre`, `img` and `hr`, get an empty `children`.
- The mapping is a `Fn`, not `FnMut`: `children.show` calls it again for the blocks
  inside. State it changes goes in a `Cell` or `RefCell`.
- Only block elements are mapped. egui lays out a paragraph as one galley, so a
  widget inside it would break the line wrapping; inline elements (links,
  emphasis, inline code) are styled through `Style`, and link clicks go to
  `Response::clicked_link`.
- In layer 1, raw HTML is drawn as its source unless the mapping draws it, so Rust
  applications can give their own meaning to a tag without ECML.

### Uses beyond the gallery

The renderer stands on its own, for example for assistant replies in
`egcpkg_message_scroll`'s chat example.

## Layer 2: ECML in Markdown

````md
---
title: icon_button
import IconButtonDemo from "./demos/icon_button.ecml"
---

# icon_button

A button with only an icon. `aria_label` is required.

<IconButtonDemo />

```ecml preview
<icon_button :icon="heart" aria_label="Like" @click="like" />
```
````

- Entry point: `Builder::load_markdown(source)` returns an ordinary `View`, so the
  bindings, handlers, lists, components, packages and `x-` Rust widgets registered
  on the builder are what a document can use, and nothing else.
- Front matter `import` lines follow ECML's import rules, paths relative to the
  `.md` file.
- An element that starts a line, outside code blocks and HTML comments, is ECML:
  one root element, as in an `.ecml` file, drawn where it stands. It may contain
  blank lines; nothing else may follow it on its last line. It is found before
  Markdown parses the file, so lines indented in a list item count, while a line
  inside a block quote starts with `>` and does not. Other HTML, such as comments,
  is not drawn.
- Errors point at the line and column in the `.md` file, for ECML and Markdown
  alike.
- A ` ```ecml preview ` block shows its code and, below it, the live result of the
  same code. Without `preview` it is only highlighted code. A preview is not
  mapped as `pre`.
- `file=` blocks are read like imports, relative to the `.md` file, through the
  source's own files; `ParseOptions::include` is not used.
- Sources work like `ecml::source!`, which also takes `.md` files: embedded in
  release and wasm builds, reloaded on save in native debug builds, with imports,
  `file=` files and mapped components.
- The other way round, a template draws Markdown with the `<markdown>` element,
  written inside it or interpolated, as in `<markdown>{{ m.text }}</markdown>`; see
  "The markdown element" in [ECML_DESIGN.md](ECML_DESIGN.md). It has no ECML
  inside, but maps elements like a document.
- Not in the first version: `{{ }}` interpolation in prose, inline elements inside
  a paragraph, ECML inside `<markdown>`, and registering components on the builder
  for documents to use without an import (MDX's provider also does that; ECML
  components come from imports and packages only).

### Component mapping in ECML

The builder maps elements to ECML components for every document it loads, like
MDX's `MDXProvider`. Documents write nothing for it, so the raw `.md` stays plain
Markdown.

```rust
View::<State>::builder()
    .markdown_element("h2", ecml::source!("docs/heading.ecml"))
    .markdown_element("blockquote", ecml::source!("docs/callout.ecml"))
    .load_markdown(ecml::source!("content/en/components/icon-button.md"))
```

```html
<!-- docs/callout.ecml -->
define Props { kind: Option<String> }
define Slots { default }
<frame inner_margin="12"
       :fill="kind == 'warning' ? $theme.colors.yellow.l1 : $theme.colors.bg.accent">
  <text font_weight="bold">{{ kind.unwrap_or('note') }}</text>
  <slot />
</frame>
```

- The names are those of the Rust mapping. An unknown name, or mapping one twice,
  is an error.
- Each element passes fixed props, and its content to the default slot when the
  component declares one (`define Slots { default }`); without it the content is
  not drawn:

  | Name | Props |
  | --- | --- |
  | `h1`–`h6` | `level: i32`, `slug: String` |
  | `p`, `hr`, `table`, `ul` | none |
  | `ol` | `start: i64` |
  | `li` | `task: Option<bool>`: none for an item that is not a task, else whether it is checked |
  | `pre` | `lang: Option<String>`, `code: String` |
  | `blockquote` | `kind: Option<String>` (`note`, `tip`, `important`, `warning`, `caution`) |
  | `img` | `src: String`, `alt: String`, `title: Option<String>` |

  A component declares the props it uses, a subset of these. A prop outside the
  element's list, or of another type, is an error when the builder loads, naming
  the component's file. A component tests the `Option` props with ECML's
  comparisons, as in `e-if="kind == 'warning'"` or `e-if="task == true"`, and
  shows them with `unwrap_or`.
- A mapped component is an ordinary ECML component: it sees only its props and
  `$theme`, like a package's file, and may import others. Errors inside it name
  the element in the document, as `(in <li> at docs/page.md:3:3)`.
- ECML inside a mapped element's content, such as an element in a list item, runs
  as anywhere else in the document.
- ECML elements and HTML are not mapped.
- A template's `<markdown>` element maps its elements the same way, written or
  interpolated, as in a chat drawing `<markdown>{{ m.text }}</markdown>`. Its
  content is only known while drawing, so the component's props read the element
  being drawn instead of being fixed when the template loads.

### Planned: mapping by element kind

Phase 3 of the ECML type design (see "Types: enums and type files" in
[ECML_DESIGN.md](ECML_DESIGN.md)) replaces the names above with the Rust shape, so
the ECML and Rust mappings select and describe elements alike:

```rust
.markdown_element(markdown::ElementKind::Heading, ecml::source!("docs/heading.ecml"))
```

```html
<!-- docs/heading.ecml -->
import type { Heading } from "egui_component/markdown.ecml"
define Props { ..Heading }
define Slots { default }
<layout main_dir="left_to_right" item_spacing.x="8.0">
  <text e-if="level == 2">§</text>
  <slot />
</layout>
```

- `markdown::ElementKind` is `markdown::Element` without its data, as `io::ErrorKind`
  is to `io::Error`, and `Element::kind()` gives it: `Heading`, `Paragraph`,
  `CodeBlock`, `BlockQuote`, `Image`, `Rule`, `Table`, `List`, `Item`. One mapping
  takes every level or list type; the default slot keeps each level's typography
  and each list's markers, so `<slot />` alone draws an element as before.
- The props follow `Element`'s fields, as built-in types of the same names in
  `egui_component/markdown.ecml`: `Heading { level: u8, slug: String, text: String }`,
  `List { ordered: bool, start: u64 }`, `Item { task: Option<bool> }`,
  `CodeBlock { lang: Option<String>, code: String }`,
  `BlockQuote { kind: Option<Alert> }`, and
  `Image { src: String, alt: String, title: Option<String> }`. `Paragraph`, `Rule`
  and `Table` pass none (ECML has no type for a table's alignments). A component
  still declares only the props it uses, or spreads the whole type.
- `Alert` is the Rust `markdown::Alert`, which derives `ecml::Enum` with the
  `ecml` feature; egui_component exports it as `import type { Alert } from
  "egui_component"`. Spreading `..BlockQuote` gives a `kind: Option<Alert>` prop
  without that import; a component imports `Alert` only to write it, as in
  `kind == Alert::Warning`. Mapped components see no application or package names,
  so they import every type they write.

## Layer 3: the gallery

- Pages become files under `examples/gallery/content/{en,zh,ja}/`, such as
  `content/en/components/icon-button.md`. They replace the long `:body` strings in
  `locales/*.json` and the `Section` tables; short UI strings stay in the locale
  files.
- URLs gain a language prefix: `/en/components/icon-button` draws the page, and
  `/en/components/icon-button.md` is the raw file. The old URLs, without a prefix,
  redirect to the current language's page.
- Raw files need no application code: the gallery is a static site, so the build
  copies the Markdown into `dist/` and the host serves it. A Trunk `pre_build`
  hook runs a script that expands every `file=` block while copying, so the served
  `.md` contains the real code, not an empty block.
- The build also writes `llms.txt`, an index of every page's `.md` URL, the
  convention for pointing AI tools at documentation.
- Relative links between pages, such as `./button.md`, map to gallery routes, such
  as `/en/components/button`.
- The gallery maps elements to its own look: headings with anchor links, code
  blocks with a Copy button, alerts as callouts.
- A test walks every `.md` file and checks that each `file=` path resolves in the
  gallery's include table, so the drawn and the served pages cannot differ.
- Migration order: the Docs pages, then the ECML guide, then the component pages.

## Phases

1. Done: `src/markdown` and the `markdown` feature: parsing, `Doc`, rendering,
   includes, component mapping, tests and a CHANGELOG entry. The `rust_chat` example
   of `egcpkg_message_scroll` draws replies with it.
2. Done: `src/ecml/markdown.rs`: front matter imports, ECML blocks, `ecml preview`
   and `Builder::markdown_element`, documented in [ECML_DESIGN.md](ECML_DESIGN.md).
   The `md_ecml` example draws a page with them.
3. The gallery: language prefixes and redirects, `content/`, raw `.md` with
   expanded includes, `llms.txt`, then the page migration.
