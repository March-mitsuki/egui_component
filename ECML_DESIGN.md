# Contributing to ECML

[English](ECML_DESIGN.md) | [中文](ECML_DESIGN.zh.md)

This guide defines the goals, architectural boundaries, and behavioral contracts
for contributors to the optional `ecml` feature. Read it before changing the
language, binding API, renderer, or reload pipeline. For application integration
see the [ECML user guide](examples/ecml_hello_world/README.md); for supported
syntax, see the gallery's ECML pages (`examples/gallery/content/en/ecml/`). General
repository workflow is documented in [Contributing](CONTRIBUTING.md).

## Goals and boundaries

ECML (egui_component Markup Language) lets developers change supported UI
structure, text, and styling while an application runs, without recompiling Rust
or losing application state. Templates describe UI; Rust owns state and business
behavior. Changes to Rust handlers, registrations, components, or language support
still require compilation.

The runtime must remain host-independent. It accepts `egui::Ui` and this library's
`Theme`, reuses existing components, and leaves windows, input, rendering, and
repaint scheduling to the host. Do not introduce eframe, winit, or a renderer as
ECML runtime dependencies. eframe is only an example launcher. A host such as
bevy_egui must use a compatible egui version and honor repaint requests; the
current callbacks have no Send/Sync bounds, so integration must account for
main-thread storage. A runnable Bevy integration is not currently provided.

Keep ECML optional, with any future parser/watcher dependencies feature-gated and
platform-specific where necessary. Plain Rust component users must not need to
adopt ECML or an additional public layout API.

ECML is a Vue style custom markup language, not XML/HTML/Vue compatibility, CSS layout,
Rust code generation, reflection, or a scripting environment. Do not expose
arbitrary fields or callable Rust functions through strings.

## Module responsibilities

| File | Responsibility |
| --- | --- |
| `src/ecml/mod.rs` | Module declarations and re-exports only; no implementation |
| `src/ecml/runtime/mod.rs` | `Error`, `Builder::load` and the View lifecycle (show per pass, running handlers, the error window) |
| `src/ecml/runtime/value.rs` | Public value types: `Value`, `ValueKind`, `BindingValue` |
| `src/ecml/runtime/builder.rs` | Registrations (bindings, handlers, validators, lists) and `Builder`, `RowBuilder` |
| `src/ecml/runtime/bind.rs` | `Bind` and `Row`, which `#[derive(ecml::Bind)]` and `#[ecml::bind]` (`style_macros/src/bind.rs`) implement |
| `src/ecml/runtime/late.rs` | Registrations naming a list's rows by path, joined to their lists on load |
| `src/ecml/runtime/eval.rs` | One pass's interpreter state: reading bindings and attribute expressions, buffering model writes in loops, queuing handlers |
| `src/ecml/runtime/render.rs` | The tree walk: branches, fragments, loops and layout containers |
| `src/ecml/runtime/controls.rs` | Built-in controls, one function per tag |
| `src/ecml/runtime/form.rs` | `<form>`, fields with `validate`, and `$submit`/`$reset` |
| `src/ecml/runtime/modal.rs` | Dialogs and drawers |
| `src/ecml/runtime/rust_widget.rs` | `x-` tags and the backend behind `Cx` |
| `src/ecml/parser.rs` | Markup and prologue (import, define) parsing, source offsets, grammar and input limits; no application-state access |
| `src/ecml/template/mod.rs` | Declares the submodules and their shared imports |
| `src/ecml/template/node.rs` | The compiled tree the runtime draws: nodes, their kinds and attribute expressions |
| `src/ecml/template/literal.rs` | Literals: numbers, theme colors and scales, and the `Leaf` values expressions are made of |
| `src/ecml/template/registry.rs` | Names registered in Rust, and `Registry::compile`, which turns parsed files into a tree |
| `src/ecml/template/compiler.rs` | Compiler state: frames (the root file or one component instance), loop scopes and ids |
| `src/ecml/template/names.rs` | Resolving names: bindings, props, row values, handlers (including `$close`, `$submit`, `$reset`) and lists |
| `src/ecml/template/attrs.rs` | Attribute values: lengths, numbers, conditions, `:` expressions, text and style fields |
| `src/ecml/template/tree.rs` | Elements and directives: `e-for`, `e-if` chains, children and the checks every element shares |
| `src/ecml/template/tags.rs` | Built-in tags, one arm each |
| `src/ecml/template/containers.rs` | Tags with rules of their own for children: dialog, drawer, form, field and choices |
| `src/ecml/template/components.rs` | Imported components, props and slots, and Rust widgets (`x-` tags) |
| `src/ecml/source.rs` | Sources, import resolution (the application's files and each package's) into a bundle of files, and native background polling of every file |
| `src/ecml/package.rs` | `Package` and flattening the registered packages and their dependencies |
| `src/ecml/markdown.rs` | With `markdown`: reading a `.md` root (front matter imports, ECML elements, previews, `file=` blocks), the elements `markdown_element` maps and their props |
| `src/ecml/template/markdown.rs` | With `markdown`: compiling a `.md` root's ECML and the instances of mapped components |
| `src/ecml/runtime/markdown.rs` | With `markdown`: drawing the document with its ECML in place |
| `style_macros/src/ecml.rs` | `ecml::source!`, `ecml::sources!` and `ecml::package!`: find the files at compile time and embed them in release and WASM builds |
| `src/ecml/tests.rs` | Grammar, binding, layout, interaction, identity and reload regression tests; `tests/bind.rs` has the derive's |

The pipeline is source → parsed files (a bundle: the root and everything it
imports) → schema/binding validation with components expanded → renderable nodes →
existing component calls. Parse on load or replacement, not each frame.
Resolve binding and handler names during validation so drawing uses indices.
Keep the public `egui_component::ecml::*` paths stable when reorganizing internals.

## Language and naming conventions

- Component tags use the exact public component module name, such as `text_edit`.
  Do not add `input` or other aliases. A module's existence does not automatically
  make it a supported ECML component; an explicit adapter is required.
- `layout`, `template` and `slot` are reserved built-in constructs: `layout` maps
  directly to egui, `template` groups elements without a layout, and `slot` marks
  where a component draws its caller's content. Do not add
  public Row/Column components solely to support markup, or accept `row`/`column`
  as aliases.
- An adapter maps styling attributes (`size`, `variant`, `color`, ...) to the
  component's `XStyle`, built with `XStyle::builder()`, and every other attribute
  (`hint_text`, `aria_label`, `loading`) to its builder methods; `disabled` adds
  it with `ui.add_enabled`. This follows the component API conventions
  in [CONTRIBUTING.md](CONTRIBUTING.md#component-api-conventions).
- Preserve egui field names and snake_case. Structured properties use dotted
  paths such as `item_spacing.x`, not `gap_x` or `item_spacing_x`. A field that is an
  array in Rust is indexed as in Rust, such as `shadow.offset[1]`.
- A component's style fields are attributes named by their Rust field path, such
  as `palette.hover_fill` or `popup_frame.stroke.width` (see Style fields). A nested
  `TextStyle` is the exception: `label_style.size` and `:label_style.color` on
  field and checkbox take `<text>`'s attributes, with the same values; their `variant`
  and `size` are options of `TextStyle::builder()`, which pick a style that `font.*` overrides. Written
  fields apply over the style the component's builder built for the tag; the others keep it.
- The parser retains the complete attribute name. The schema explicitly defines
  each supported path, value type, default, and mapping. Dotted UI properties do
  not imply nested application-state binding or automatic Rust reflection.
- Use `e-` for directives, `:` for dynamic properties and `@` for events. Current
  expressions are registered names, text interpolation, conditions (`true`,
  `false`, `!`, `&&`, `||`, comparisons, `$contains_pointer.<id>`,
  `$contains_focus.<id>`), `name.unwrap_or(value)`, and `cond ? value : value` in
  styling attributes (see Dynamic styling). Simple tests belong in the template;
  computations belong in Rust getters.
- Expressions follow Rust in meaning and names, and markup in spelling. As in
  Rust: types are strict with no conversions, nothing is truthy, the one method is
  Rust's `unwrap_or`, and `==` binds tighter than `&&` and `||`. As markup:
  keywords are lowercase (`true`, `false`, `none`), text is in single quotes, and
  a value is chosen with `cond ? a : b`. A value given where an `Option` is
  expected is taken as `Some` of it, so templates never write `Some(...)`. New
  syntax keeps both rules.
- Reject unknown tags/attributes, duplicates, invalid values, unresolved names
  and type/capability mismatches. Never silently ignore unsupported syntax or
  perform lossy conversions.

The custom grammar requires one root and quoted attribute values; only `e-else`,
`e-pre`, `#name` and the bool shorthand (below) are written without a value. Before the root
come only comments, `import` lines and `define` blocks (see Components). It
supports self-closing elements, text, comments, and five named entities
(`amp`, `lt`, `gt`, `quot`, `apos`). As in HTML, an `&` that does not start
`&name;` is literal, so conditions write `a && b` without escaping. `<markdown>`'s
content is raw text, as with HTML's `<script>`: it runs to `</markdown>` with no
elements and no entities. Names use ASCII segments starting with a letter
or underscore, followed by letters, digits, underscores or hyphens; attribute
paths may join segments with dots, with optional `:`/`@`/`#` prefixes. A segment of an
attribute may be followed by `[digits]`, as in `shadow.offset[1]`; that is part of its
name, not an expression, so the brackets hold no name or space. Among tag
names only a Rust widget's `x-alias.name` has dots. `true`, `false` and `none` are
reserved literals: registered bindings, handlers, lists and widgets, and `e-for`
aliases, cannot use them. A file is limited to 256 KiB and 64 element levels, and
a file and everything it imports, packages included, to 256 files. Errors carry file, line and column;
text interpolation errors currently point to the containing element.

### Bool shorthand

```html
<button disabled>Save</button>
<scroll_area framed max_height="240.0">...</scroll_area>
```

- As in HTML and Vue, a bool attribute written by name alone means
  `name="true"`; leaving it out keeps the attribute's default. Attributes that
  default to true (such as `auto_shrink`) still need `="false"` to turn off, and
  `name="true"` and `name="false"` keep working.
- Only bool targets take the shorthand: built-in bool attributes, component props
  declared as `bool` or `Option<bool>`, and Rust widget props declared as `bool`
  or `Option<bool>` (for an `Option<bool>` it means `Some(true)`). On any other attribute a missing value is a load
  error. `:name`, `@event`, `e-model`, `e-for`, `e-if`, `e-else-if` and `id` always
  take a value; `e-else` and `#name` are unchanged.
- The parser records whether a value was written, so the shorthand differs from
  `name=""`, which is still a valid value for text attributes.

## Layout contract

Map layout settings to egui rather than inventing another layout engine. Specify
both child placement and space allocation when adding a property.

Attribute names are egui's field or builder names: `egui::Layout`'s fields, and
the `Ui` setters without their `set_` prefix (`max_width` does what
`Ui::set_max_width` does), as egui's own builders such as `ScrollArea::max_height`
name them.

| Setting | Current behavior |
| --- | --- |
| `main_dir` | `Layout::main_dir`: `top_down` by default; also `bottom_up`, `left_to_right` and `right_to_left` |
| `main_wrap` | `Layout::main_wrap`, bool: start a new row (or column) when the next child does not fit |
| `main_align` | `Layout::main_align`: `min` by default, `center` or `max`. As in egui it only moves a child inside a justified slot, so it pairs with `main_justify`; it does not center a group |
| `main_justify` | `Layout::main_justify`, bool: each child's slot spans the main axis |
| `cross_align` | `Layout::cross_align`: `min` by default, `center` or `max` |
| `cross_justify` | `Layout::cross_justify`, bool: each child's slot spans the cross axis |
| `width`, `height` | `Ui::set_width`/`set_height`: both the minimum and the maximum |
| `min_width`, `min_height` | `Ui::set_min_width`/`set_min_height`: grow the layout to at least this size; never shrink it |
| `max_width`, `max_height` | `Ui::set_max_width`/`set_max_height`: cap the box at `min(max, available)`; the parent's `cross_align` places a narrower box (center it with `cross_align="center"` on the parent). Content wider than the cap still overflows, as in egui |
| `take_available_width`, `take_available_height` | `Ui::take_available_width`/`take_available_height`, bool: fill the rest of that axis |
| `item_spacing.x`, `item_spacing.y` | `Spacing::item_spacing`; omitted axes inherit independently from the parent Ui |
| `disabled` | `Ui::disable`, bool: every child is disabled, whatever its own `disabled` says |
| `opacity` | `Ui::multiply_opacity`, `f32` from `0.0` to `1.0`; nested layouts multiply |
| Scope | Every setting affects the layout and descendants, never siblings or the surrounding Rust Ui |
| Horizontal allocation | Start at `ui.spacing().interact_size.y` height (or `height`/`max_height`) and grow with content, as `Ui::horizontal` does |
| Vertical allocation | Use available width and report the used region to the parent; do not implicitly stretch all children |

Sizes, spacing and `opacity` are `f32` (see Numbers) and the bools take `true`,
`false` or a `:` condition; `main_dir`, `main_align` and `cross_align` stay constant.
Sizes apply in egui's order: `width`/`height`, then the minimums, then the maximums,
then `take_available_*`.

Axes remain physical x/y when direction changes. A `right_to_left` row takes the
remaining width and draws its first child at the right edge, so nesting one at
the end of a `left_to_right` row pushes its children to the end, as egui does.
Drawing order is also Tab order, so a `right_to_left` group is tabbed through
from right to left. `bottom_up` takes the remaining height, like egui's. Layout
adds no scrolling, clipping, or content shrinking; egui overflow and the enclosing
clip apply. A text_edit without an explicit width still uses available width. Do
not accidentally give a horizontal row all the remaining height: this can move
subsequent controls outside the viewport.

Wrapping needs one step beyond egui's `main_wrap`: every element is drawn inside
its own scoped child Ui (for stable IDs), and egui only wraps when a widget asks
the placer for a size, which a scope does not. So in a `main_wrap` layout the
runtime remembers each child's size from the previous pass and calls
`Ui::end_row` before a child that would not fit the rest of a non-empty row, as
egui's placer would; a new or changed size redraws the pass (`request_discard`),
so the first frame already wraps. An `e-for` is one child here, and its rows wrap
inside it.

Justification sizes a child's slot. As with egui's own widgets, a button fills
its slot, so `cross_justify` gives full-width buttons, while text, switch and
checkbox keep their size and the layout's alignment places them in it: so
`main_justify` with `main_align="center"` centers a single text. Scroll areas, grids and panels need their own contracts rather
than implicit behavior in `layout`.

## Frame contract

`layout` and `frame` are the built-in containers. Each maps to one egui child Ui,
and the attributes on the tag apply only to that Ui or frame: `layout` takes
`Layout` fields and Ui settings such as spacing and size, `frame` takes only
`egui::Frame` fields. Neither accepts the other's attributes; when you need both,
nest them, as Rust code does with `Frame::show(ui, |ui| ui.with_layout(...))`.

`<frame>` draws `egui::Frame::new()` with the given fields around its children.
Like egui's, its content Ui keeps the parent's layout, so a frame inside a
`left_to_right` row lays its children out left to right; nest a `layout` to change
that. Each field defaults to `Frame::new()`: no margin, fill, stroke or rounding.

| Attribute | egui field |
| --- | --- |
| `inner_margin`, `inner_margin.left`/`.right`/`.top`/`.bottom` | `inner_margin: Margin`. The bare name sets every side and a side attribute overrides it; integers from -128 to 127, as `Margin` uses `i8` |
| `outer_margin`, `outer_margin.<side>` | `outer_margin: Margin`, the same way |
| `fill`, `:fill` | `fill: Color32`, from a `$theme.colors…` path |
| `stroke.width`, `stroke.color`, `:stroke.color` | `stroke: Stroke`. The width is a finite nonnegative `f32` and egui counts it in the frame's total margin, between the outer and inner margins |
| `corner_radius`, `corner_radius.nw`/`.ne`/`.sw`/`.se` | `corner_radius: CornerRadius`; integers from 0 to 255, as it uses `u8` |
| `shadow`, `:shadow` | `shadow: Shadow` as a whole: one of the theme's, `$theme.shadow.popover` or `$theme.shadow.dialog`, or `none`, which is `Shadow::NONE` |
| `shadow.offset[0]`, `shadow.offset[1]` | `offset: [i8; 2]`, to the right and down; integers from -128 to 127 |
| `shadow.blur`, `shadow.spread` | Integers from 0 to 255, as they use `u8` |
| `shadow.color`, `:shadow.color` | `color: Color32`, from a `$theme.colors…` path |

A single `shadow.*` overrides the whole `shadow`, wherever each is written. `Frame::new()`
has no shadow, and a transparent shadow color, so `shadow.blur` alone on a `<frame>` draws
nothing: pick a whole `shadow` first, or write `shadow.color`. Every field also takes a `:` expression, so a
margin or radius can come from a binding of its egui type (see Numbers).

`layout`, `frame` and `card` with an `id` report their egui response to
`View::response(id)`: the layout's allocated region, and for a frame or card the
whole frame, outer margin included, as `Frame::show` reports it.

`card` and `separator` are components with layout effects:

- `<card size="sm|md|lg">` (default `md`, also `:size`) wraps its children in the
  Rust `card` component's themed frame (padding, corner radius, background and
  border; `frame.*` overrides them, see Style fields) and stacks them top-down; nest a `layout` for another direction or for
  spacing. Like a block element, a card in a vertical parent spans the available
  width, and in a row it fits its content.
- `<separator ratio="0.5" />` draws a line across the parent's main axis using
  the Rust `separator` component, `ratio` (0.0 to 1.0, default 1.0) of the available
  length. It takes no children.

## State, interaction and identity

State belongs to the caller. View stores accessors and handlers, not long-lived
mutable field references or a JSON copy of application state. `.model()` registers
a getter returning a value and an owned-value setter; the getter either clones a
field or computes a value (such as "all done", whose setter applies to every row),
so reads cost one clone at most, as before, since a `Value` owns its data; `.bind()` registers a read-only getter;
`.on()` registers an explicit handler. Validate types without evaluating getters.
Current values are String, bool, i8, u8, i32, i64, u64, f32 and icons
(`egui::ImageSource<'static>`, such as `icon::lucide::HEART`; see Icons). Each keeps
its Rust type, with no coercion between them (see Numbers); editable controls accept String for
text_edit, f32 for slider and bool for switch and checkbox. Getters are evaluated on demand without dependency
tracking or caching and must not have business side effects. Setters should only
synchronously update state. External effects belong in explicit handlers, which
must not block rendering with long work.

The theme is not state: the host sets it once with `egui_component::set_theme`,
as for any component, and `View::show` draws with the one the `Ui` is in, light or
dark as egui's visuals are. `$theme` paths read that theme, so switching light and
dark needs no recompilation. A template cannot replace it. To let the interface
switch themes, register a bool (`.model("dark", ...)` for a switch, or a handler
that flips it for a button), and have the host call `ctx.set_theme` with egui's
`Theme::Light` or `Theme::Dark` from that bool. Both examples do this. No runtime
helper is planned: it is one line of application code, and the host already owns
the egui context.

A View represents one mount in one Context/viewport, shown once per pass. Use
separate Views for multiple mounts. Preserve this update contract:

1. At the first show of a new frame, adopt a valid pending template.
2. Render components and write model edits immediately.
3. Collect clicks and run handlers in tree order after traversal; handlers see
   model updates from that traversal.
4. Request repaint after edits or handlers. Later passes show the resulting state
   without resubmitting model writes or handlers. text_edit is read-only on those
   passes to prevent replaying edits.

This is at-most-once submission, not rollback for discarded egui passes. Template
replacement must not change the tree between passes of the same frame.

Explicit IDs must be nonempty and unique within a View. Identity combines an
instance namespace, viewport, explicit ID (or automatic structural path), and tag.
Compatible explicitly identified controls retain focus/editing state across
moves; changing the tag changes identity. Automatic IDs are not stable across
structural edits. Removing and reinserting a node does not guarantee clearing
egui memory. Future numeric editors must preserve intermediate text such as `-`
and `1.` separately from business values. Application-level drafts, save and
cancel remain Rust responsibilities.

## Sources, hot reload and diagnostics

`ecml::source!("path")` resolves against the caller's `CARGO_MANIFEST_DIR` and
selects its branch in the caller's compilation context:

| Caller configuration | Source |
| --- | --- |
| Native with debug assertions | File with hot reload |
| Native without debug assertions | Compile-time `include_str!` embedding of the root and every imported file |
| WASM, with or without debug assertions | Compile-time embedding, likewise |

`source!` is a proc macro in `style_macros`. It reads each file's prologue at
compile time, follows the imports (lexically, as the runtime does), and emits an
inline source with `Source::with_import` per file; every file is an
`include_str!`, so editing any of them rebuilds the crate. It scans only import
lines, so it duplicates no grammar beyond that; a file it cannot read or scan
becomes a `compile_error!` in the embedding branch only, and a native debug build
reports the same problem at load through the usual error path. The macro
packages resources, not semantic validation: `.load()` still parses/validates at
runtime. Initial errors return `Error`; no startup error placeholder exists.

`ecml::package!("dir")` does the same for a package (see "Packages"): it resolves
`dir` against the package crate's own `CARGO_MANIFEST_DIR`, since it expands in
that crate, and names the package `env!("CARGO_CRATE_NAME")`. Native debug builds
get `Package::dir`, read from the folder and hot reloaded like the application's
files, even from Cargo's registry; release and WASM builds get `Package::inline`
with every `.ecml` file under `dir` embedded. `source!` skips `package/path`
imports: each package embeds its own files.

With the `markdown` feature `source!` also takes a `.md` file: it follows the front
matter's `import` lines and embeds the `file=` blocks' files, which it does not
scan.

`ecml::sources!("dir")` is `source!` for every `.ecml` and `.md` file under `dir`,
for applications that load many files by path, such as a documentation site's
pages. Native debug builds get a `Sources` over the folder: `get(path)` returns
`Source::file` when the file exists, so new files need no rebuild. Release and WASM
builds embed every file each of them needs, found as `source!` finds them, once,
with a table of which files each one needs; `get` builds a `Source::inline` with
just those. `paths()` lists the `.ecml` and `.md` files, relative to `dir`.

`Source::inline` (plus `with_import` for the files it imports) and native
`Source::file` provide explicit overrides. Inline names are normalized paths, and
imports resolve against them as against files.

The native worker polls every 150 ms, rereads every file of the last load and,
when any changed, rereads the whole import graph from the root, so newly imported
files are watched too. It
holds only the latest candidate and never accesses State or handlers. The first
show supplies a Context/viewport for wakeup. The UI thread validates a candidate
at the next frame boundary and replaces the tree only on success. Invalid edits
or read failures keep the previous tree and expose an error window and
`last_error()`; a valid replacement clears the error. State and registered
handlers survive. View drop stops and joins the worker. `View::replace(text)`
also stages a replacement of the root file, rereading its imports; parsing that
explicit call is synchronous.

Retain bounded work, idle wakeup, atomic-save recovery and latest-candidate
behavior if replacing polling with an OS watcher. File and embedded sources must
share the same validation/rendering path. Browser hot reload would need a host
transport, not native filesystem polling.

## Loops (e-for)

This section defines the `e-for` contract. The syntax reference and an editable
demo are on the gallery's ECML page; changes to the behavior below must update
this document first.

### Template syntax

```html
<layout e-for="todo in todos" id="todo_row" main_dir="left_to_right" item_spacing.x="8.0">
    <checkbox e-model="todo.done" />
    <text>{{ todo.title }}</text>
    <button variant="ghost" @click="todo.remove">Delete</button>
</layout>
```

- `e-for="<alias> in <list>"` repeats the element itself and is allowed on any
  element except the root. Alias and list names follow the name-segment rules.
- Keys are not declared in templates. Rust provides them when registering the
  list, which keeps the expression language small and prevents position-as-key.
- `alias.name` resolves only to row bindings or row handlers explicitly
  registered for that list; it is not field reflection or a nested state path.
  Unprefixed names still resolve to root registrations.
- Row events are written `@click="todo.remove"`; call syntax such as
  `remove(todo)` is not supported. The alias determines which row a handler gets.
- No index is exposed. Ordinals and other derived values belong in Rust row getters.

### Rust registration

```rust
.list(
    "todos",
    |s| Box::new(s.todos.iter().filter(|t| s.filter.matches(t))), // read: Rust filters and sorts
    |s, id| s.todos.iter_mut().find(|t| t.id == *id),             // write: locate by key
    |t| t.id,                                                     // key: Clone + Eq + Hash + Debug + 'static
    |row| row
        .model("done", |t| t.done, |t, v| t.done = v)
        .bind("title", |_s, t| t.title.clone())
        .bind("selected", |s, t| s.selected == Some(t.id))
        .on("remove", |s, id| s.todos.retain(|t| t.id != *id)),
)
```

- The read accessor returns an iterator borrowing `&S`
  (`Box<dyn Iterator<Item = &T>>`), so Rust can filter and sort and storage need
  not be a Vec. Reads must keep returning an iterator. Keys need `Debug` so that
  duplicate keys can be reported.
- Writes and handlers locate rows only by key: model writes call the lookup
  accessor (`for<'a> Fn(&'a mut S, &K) -> Option<&'a mut T>`); `None` drops the write and
  requests a repaint. Row handlers are `FnMut(&mut S, &K)`. Never locate by
  position, since earlier handlers may have added or removed rows.
- Row `bind` getters receive `(&S, &T)` for values derived from global state; row
  `model` getters return a value borrowed from `&T`, and setters receive only
  `&mut T` and write synchronously.
- Row registration names are unique within their list; list names share the
  namespace of root bindings and handlers and must not collide with them.

### Runtime semantics

- The iterator borrows `&S` during traversal. All model writes inside a loop body
  (row and root models) are buffered and committed in tree order after that loop
  finishes: row writes through the lookup accessor, root writes through root setters.
- Within the same pass, nodes in the same loop after a write therefore still read
  the old value. The write requests a repaint and the next pass shows the new
  value; this is an accepted trade-off that avoids mutable borrow conflicts and
  per-row re-lookup.
- Clicks still run after the whole tree traversal in component-tree order; row
  events carry a cloned key. The at-most-once-per-frame commit and read-only
  later passes are unchanged.
- Duplicate keys cannot be found at compile time. At runtime only the first row
  with a key renders; later duplicates are skipped and reported with the list
  name and key through the error window and `last_error()`, never silently. This
  runtime error is recomputed on every pass and clears once the keys are unique;
  a template error takes precedence in `last_error()`. Rows are type-erased
  internally (`dyn Any`), and keys are cloned into an `Rc` for buffered writes and
  row events.
- A loop inside `<virtual_list>` draws only the rows near the view; see Virtual list.

### Identity

- Row identity = loop node identity (explicit `id` or automatic structural path)
  + hash of the row key; nodes inside a row continue with explicit IDs or
  structural paths within the row template.
- Adding, removing, sorting or inserting rows therefore does not affect focus or
  edit state of other rows.
- Prefer an explicit `id` on the `e-for` element; otherwise hot reload that
  restructures outer nodes changes loop identity and loses focus inside rows.
- Explicit IDs remain unique within the View; an ID in a row template counts once
  and is combined with the row key at runtime. In v1, `View::response(id)` does
  not return nodes inside loops; a list-and-key lookup API may be added later.

### Compile-time errors (v1)

Report with location: unknown list; malformed `e-for` value; alias colliding with
a root registration or outer alias; alias used outside its loop; unregistered
`alias.name` or `alias.list`; `e-model` on a read-only row binding; value type
mismatch; `e-for` on the root; duplicate row registration names; a list name that
collides with a binding or handler at the same level; `e-for` together with a
conditional directive (see below).

### Nested loops

Nesting uses the same explicit registration, not reflection: a row builder
registers a child list, and `e-for="item in group.items"` resolves `group.items`
to that registration exactly as `group.name` resolves to a row binding.

```html
<layout e-for="group in groups" id="group">
    <text variant="heading">{{ group.name }}</text>
    <layout e-for="item in group.items" id="item" main_dir="left_to_right">
        <text>{{ item.label }}</text>
        <button @click="item.remove">Delete</button>
    </layout>
</layout>
```

```rust
.list("groups", |s| Box::new(s.groups.iter()),
      |s, name| s.groups.iter_mut().find(|g| g.name == *name), |g| g.name.clone(),
      |group| group
          .bind("name", |_, g| g.name.clone())
          .list("items",
                |_s, g| Box::new(g.items.iter()),          // read: (&S, &parent row)
                |g, id| g.items.iter_mut().find(|i| i.id == *id), // find: in &mut parent row
                |i| i.id,
                |item| item
                    .bind("label", |_, i| i.label.clone())
                    .on("remove", |s, (group, id)| { /* key path */ })))
```

- A child list's read accessor receives `(&S, &T)` for its parent row `T`; its
  lookup receives `&mut T` and the child key, so writes locate rows level by
  level from the root. The rows of a child list have the key path
  `(ParentPath, ChildKey)` as their key type: row handlers receive
  `(&mut S, &(K1, K2))` at depth two and `&((K1, K2), K3)` at depth three. The
  key function still returns only the child's own key.
- Templates name values explicitly: `{{ item.label }}`, not `{{ item }}`.
- `alias.list` may name any alias in scope, not only the innermost. Inner loops
  keep access to outer aliases (`group.name` inside the item loop); an inner
  alias must not repeat an outer one.
- Writes anywhere inside the outermost loop are buffered until that loop
  finishes. Duplicate keys are checked among the rows of one parent row; the
  same child key may appear under different parents. Row identity chains: loop
  identity + outer key hash + inner loop identity + inner key hash.

## Deriving registrations

`#[derive(ecml::Bind)]` with an `#[ecml::bind]` block on the type's `impl` puts what
templates can use next to the type itself. `View::<State>::derived()` returns a `Builder`
with it all registered.

The derive is a layer over the builder: whatever the builder can register, a mark can, and
the builder has nothing for the derive's sake. What the marks cannot say, the builder it
returns still can.

```rust
#[derive(Default, ecml::Bind)]
#[bind(trash = lucide::TRASH)] // constants, such as icons
struct State {
    #[model]
    draft: String,
    #[list(filter = Self::shows)]
    todos: Vec<Todo>,
    next_id: u64, // not marked, so templates do not see it
}

#[ecml::bind]
impl State {
    #[bind]
    fn can_add(&self) -> bool { !self.draft.trim().is_empty() }
    #[model(set = Self::set_all_done)]
    fn all_done(&self) -> bool { self.todos.iter().all(|t| t.done) }
    #[on]
    fn add(&mut self) { /* ... */ }
    #[on("todos.remove")] // todo.remove in the template
    fn remove(&mut self, id: &u64) { self.todos.retain(|t| t.id != *id) }

    fn shows(&self, todo: &Todo) -> bool { /* ... */ }
    fn set_all_done(&mut self, done: bool) { /* ... */ }
}

#[derive(ecml::Bind)]
struct Todo {
    #[key]
    id: u64,
    #[model]
    done: bool,
    editing: Option<String>,
}

#[ecml::bind]
impl Todo {
    #[bind]
    fn editing(&self) -> bool { self.editing.is_some() }
    #[on]
    fn cancel(&mut self) { self.editing = None }
}

ecml::View::<State>::derived()
    .load(ecml::source!("todos.ecml"))?;
```

- Only what is marked is registered, so a template still reaches nothing Rust did not
  name. The marks are the builder's methods: `#[model]`, `#[bind]` and `#[list]` on
  fields; `#[model(set = f)]`, `#[bind]`, `#[on]`, `#[validator]`, `#[list(find = f)]` and
  `#[widget]` on methods; and `#[bind(name = CONSTANT)]` and `#[view(...)]` on the struct.
  A field or method has at most one, and its string, `#[model("title")]`, is another name
  to register it under. `set = f` on a field's `#[model]` replaces the assignment.
- A method's `self` is what its `impl` is for. In a row type's, it is the row: an `#[on]`
  method there changes only its row, which is found by key once the pass is over, as
  model writes find theirs. If the row was removed by then, the handler does not run.
- A row's method that needs more than its row goes on the type holding the list, named
  by path: `#[on("todos.remove")] fn(&mut self, &Key)`,
  `#[bind("todos.selected")] fn(&self, &Todo) -> V`, and `#[validator("todos.title_ok")]`.
  That type can be a row type too. The state reaches rows of rows,
  `"projects.tasks.remove"`, whose handler receives the key path `&(ProjectKey, TaskKey)`;
  a row type reaches its own lists' rows only.
- Paths are resolved when the template loads, after every registration, so a list
  registered by hand can be named too. A path to no list, or a method that takes another
  row or key type, is a load error.
- `#[key]` marks what identifies a row and implements `ecml::Row`; a type that is not a
  list's row needs none. Several fields make a tuple, in their order. It is not a
  registration: add `#[bind]` for templates to read it. It cannot be a `#[model]`, as
  editing it would make it another row.
- A `#[list]` field is a `Vec`, or anything else whose `iter()` and `iter_mut()` yield its
  rows. Model writes find the row by comparing keys from the first row on, unless `find = f`
  finds it another way. `filter = f`, with `f: fn(&Self, &Row) -> bool`, picks the rows to
  show; in a nested list `Self` is the parent row. A row type cannot hold a list of itself.
- A `#[list(find = f)]` method, `fn(&self) -> impl Iterator<Item = &Row>`, is a list that
  is sorted or not in one field; any `IntoIterator` of references does. `f` is a
  `fn(&mut self, &Key) -> Option<&mut Row>`. A row type's may also take the state,
  `fn(&self, &State)`, which must be the view's own, or loading fails.
- `key = f` on a list is for rows that have no marks, such as numbers: `f: fn(&Row) -> Key`
  is their key, and their values are marked by path, `#[bind("numbers.even")]`.
- A `#[widget]` is a `fn(ui: &mut Ui, cx: &mut Cx<Self>, ...) -> Response` without `self`:
  it changes the state through `cx.update`, as every Rust widget does. The parameters after
  `cx` are its props, so each is named and typed once; `#[model]` marks one the widget
  writes with `cx.set`, and one it does not read may start with `_`, which is not part of
  the prop's name. Slots and handlers have no value to pass, so the mark lists them:
  `#[widget(slots("default"), handlers(on_pick: fn()))]`. With a path,
  `#[widget("todos.avatar")]`, it takes a `RowCx<Self, Todo, Key>`. Row widgets go on the
  state's type as well, since a row type does not know the state it is in.
- `#[view(package = ..., enum_type = ..., error_window = ...)]`, with `markdown_options` and
  `markdown_element = (kind, source)`, are the builder's methods for the whole view.
- Only the state can register widgets and `#[view]`. On a type that is a list's row they
  are a load error, rather than ignored.
- The derive takes a struct with named fields. A type has one `#[ecml::bind]` block and any
  number of others. A field of a nested struct is not registered; give it a method.
- A method captures nothing, so a handler that needs more than the state, such as a
  channel, keeps it in the state, or is registered with `.on()`.
- How the two find each other: the block adds an associated function
  `__ecml_bind_block`, which the derive calls. Without a block, that name resolves to the
  trait `NoMethods`, which registers nothing. A block with bounds its struct lacks would be
  passed over the same way, without an error, so a type with generic parameters does not
  get that fallback: it needs a block, if only an empty one, and its bounds on the struct.

## Conditionals (e-if) and templates

```html
<layout main_dir="left_to_right" item_spacing.x="8.0">
    <checkbox e-model="todo.done" />
    <template e-if="todo.editing">
        <text_edit id="edit" e-model="todo.draft" />
        <button @click="todo.save">Save</button>
    </template>
    <text e-else-if="todo.done">{{ todo.title }} (done)</text>
    <text e-else>{{ todo.title }}</text>
</layout>
```

- `e-if` and `e-else-if` take a condition, exactly like `:disabled`:
  `cond := all ("||" all)*`, `all := term ("&&" term)*`, where a term is `true`,
  `false`, a registered bool (root or `alias.name`), `name.unwrap_or(false)` on an
  `Option<bool>`, `$contains_pointer.<id>` or `$contains_focus.<id>`, optionally
  negated with `!`, or a comparison (see "Comparisons and unwrap_or"). Literals let `e-if="false"`
  switch a branch off while editing, and make `:disabled="true"` equal to
  `disabled="true"`. `&&` binds tighter and
  there are no parentheses; `!` applies to one term, not to a comparison (write
  `!=`). Other computations belong in Rust `bind` getters. `e-else` is the only bare attribute in the
  grammar and takes no value.
- `e-else-if` and `e-else` must directly follow an `e-if` or `e-else-if` sibling
  element; comments may sit between them. A chain renders at most its first true
  branch, and `e-else` ends a chain.
- Conditions are evaluated once per pass when the chain is drawn. Outside loops
  earlier writes are immediate, so a later condition sees them in the same pass;
  inside loops writes are buffered, so conditions see them on the next pass. The
  tree's structure stays fixed between passes; only branch selection changes.
- A hidden branch draws nothing and allocates no space; `View::response(id)`
  returns `None` for its nodes. Each branch is its own template element with its
  own structural path, so switching branches never changes siblings' automatic
  IDs. Hiding does not guarantee clearing egui memory (like removal), and a
  focused control loses focus when hidden. Explicit IDs remain unique within
  their file, across branches too.
- `e-if` is allowed on the root (a false root draws nothing); `e-else` and
  `e-else-if` are not, since the root has no siblings.
- An element carries at most one of `e-if`, `e-else-if` and `e-else`. A
  conditional directive and `e-for` on the same element are rejected; nest them
  instead, with a template when no layout is wanted. Filtering rows belongs in the
  list's read accessor.

`template` is a reserved built-in like `layout`: it groups elements without
creating a layout. Its children are drawn directly into the parent Ui and inherit
its direction and spacing, so a template inside a horizontal layout keeps its
children in the row. It accepts only `id` and the directives `e-if`,
`e-else-if`, `e-else` and `e-for`, and no text content. An `id` identifies the
template for loops (row identity = template identity + key); its children keep
their own explicit IDs or structural paths. A template may be the root, so a
file can draw several top-level elements into the host Ui. Directly inside a
component's tag, `<template #name>` fills that component's slot instead (see
Components). Unlike HTML's `<template>`, its content is always drawn. There is no
`<>` shorthand.

## Comparisons and unwrap_or

```html
<frame e-if="kind == 'warning'" ...><slot /></frame>
<text e-if="count >= 10 && name != ''">{{ name }}: {{ count }}</text>
<text e-if="task == none">{{ title.unwrap_or('Untitled') }}</text>
<button :width="width.unwrap_or(96.0)">Open</button>
```

- A comparison is `a op b` with `op` one of `==`, `!=`, `<`, `<=`, `>`, `>=`. Each
  side is a name (a binding, row binding or prop, `unwrap_or` included) or a
  literal: `'text'`, a number, `true`, `false` or `none`; at least one side is a
  name. Like Rust, `a < b < c` is an error (join with `&&`), and quoted text may
  hold `||`, `&&`, `?` and the operators.
- Both sides have one type, with no conversions: `String` with `String`, a number
  with the same number type (a literal takes the other side's type, `count == 5`
  for an `i32`, and must fit it), `bool` with `bool`. Icons are not compared.
- `==` and `!=` take an `Option` side: against `none`, or a value of its type,
  which is taken as `Some` of it (`kind == 'tip'` is false while `kind` is none),
  or another `Option`. `none` against a side that is not an `Option` is an error:
  it is never none.
- `<`, `<=`, `>` and `>=` take numbers and `String`s, ordered as Rust orders them
  (text by bytes; `NaN` compares false). An `Option` side is an error rather than
  Rust's "none is least": write `limit.unwrap_or(0) < 3`. Bools have no order here.
- `name.unwrap_or(value)` is `Option::unwrap_or`: the value, or `value` while it is
  none, with the `Option`'s type. `value` is a literal of that type; computed
  defaults belong in a Rust getter. It goes wherever a value of that type goes:
  interpolation, `:` attributes, props, comparisons, and conditions for an
  `Option<bool>`. On a name that is not an `Option` it is an error, and it is
  ECML's only method: any other call is an error.

Compile-time errors, with location: `e-else`/`e-else-if` without a preceding
conditional sibling, or on the root; a value on `e-else`; an empty, unknown or
non-bool condition; several conditional directives on one element; a
conditional directive together with `e-for`; any other attribute or text on a
template.

## Escaping interpolation and e-pre

```html
<text>Write \{{ name }} to show a name</text>    <!-- Write {{ name }} to show a name -->
<text>C:\\{{ dir }}</text>                       <!-- C:\ and then dir -->
<text e-pre>{{ not interpolated }}</text>
```

- Backslashes right before `{{` escape it, as in Handlebars: each pair is one
  backslash, and an odd one left over makes the `{{` literal. So `\{{` is `{{`
  and `\\{{ x }}` is a backslash and then `x`. Backslashes anywhere else are
  text. This holds wherever text interpolates: text content, text attributes,
  String prop constants, `<markdown>` content, and `'text'` in `:` attributes,
  where the quotes unescape first, so `'\\{{'` is `{{`.
- `e-pre`, like Vue's `v-pre`, keeps an element's text content as written: no
  interpolation and no escapes. It takes no value and only goes on elements with
  text content (`text`, `button`, `badge`, `link`, `checkbox`, `choice`, `nav_item`, `markdown`); its
  attributes and directives still work.

## Components (import, props and slots)

A file's prologue, before its single root element, holds comments, `import` lines
and `define` blocks. A file is a component: its root is what its tag draws.

```html
<!-- todo_row.ecml -->
import Badge from "./badge.ecml"
define Props {
    todo: Row<todos>,
    tint: Color = $theme.colors.red,
}
define Slots {
    default,
    actions,
}
<layout main_dir="left_to_right">
    <checkbox e-model="todo.done" />
    <slot />
    <slot name="actions"><text>No actions</text></slot>
</layout>
```

- `import Name from "./path.ecml"`: one per line, no semicolon. Paths are relative
  to the importing file and start with `./` or `../`; they are resolved
  lexically (no symlink resolution), so each file has one name. A path that
  starts with a package name instead, as in `"egcpkg_dnd/draggable.ecml"`, names
  a file of a registered package (see "Packages"). The name is the
  author's choice, any tag name not built in (`BUILT_INS` in `template/registry.rs`), and
  is not normalized or tied to the file name. A name imported twice in one file is
  an error.
- `define Props { ... }` and `define Slots { ... }`: at most one of each, in any
  order with the imports; other `define` names are errors, keeping the keyword
  free for later blocks. Entries are comma-separated, with an optional trailing
  comma, and blocks may hold comments. The root file declares neither, since
  `View::show` passes no props and fills no slots.
- A prop is `name: Type` with an optional `= literal` default; props without one
  are required. Types are explicit, as in Rust: `String`, `bool`, `i8`, `u8`,
  `i32`, `i64`, `u64`, `f32`, `icon`, `Color` (a `$theme.colors.<scale>`, as button's
  `color` takes; `theme::Color` in Rust), `Color32` (one `$theme` color), `&mut T`
  (a writable value for `e-model`), `fn()` (a handler), `Validator` (a validator,
  for `<field validate>`), `Row<list>` and `List<list>` (a row of, or a whole,
  registered list; child lists are written `Row<projects.tasks>`), and `Option<T>`
  (see below). Defaults are literals of scalar and color types only.
  `:` is reserved for types; a later optional annotation form needs no new syntax.
- Callers pass a constant with `name="..."` (text interpolates) and anything else
  with `:name="..."`. A `:` value is one name (`unwrap_or` included) or literal:
  conditions are accepted for `bool` and `Option<bool>` props, and other
  computations belong in Rust binds. `@` attributes on
  an instance are errors; handlers are `fn()` props.
- Props are aliases resolved at compile time, not copies. A `&mut` prop is the
  caller's writable path, a `fn()` prop the caller's handler, a `Row` prop the
  caller's loop row (its `Ref::Row` depth), and a `bool` prop the caller's
  condition. Passing a writable path to a `T` prop is allowed, like `&mut` to `&`;
  passing anything else to `&mut T` is not. Types are checked exactly where a prop
  is passed (against the caller's registrations) and where it is used (against the
  declared type). `Row`/`List` types compare by the registered list, so a row of
  `projects.tasks` is not a `Row<todos>`.
- A `Validator` prop is the caller's validator: a registered one, a row's
  (`:rule="todo.title_ok"`, checked against the caller's row) or another
  `Validator` prop, always passed by name with `:rule="..."`. The component uses
  it only in `<field validate="rule">` or passes it on. Its signature is fixed,
  `Result<(), String>` as `.validator` and `FormField::validate` take, so the type is a
  name rather than a function type the author could vary.
- `Option<T>` props follow "Optional values and none": the prop is an optional
  target for its caller and an `Option` value inside the component. `T` is
  `String`, `bool`, a number type, `icon`, `fn()` or `Validator`; colors (use a
  default), `&mut`, `Row` and `List` are rejected.
  - The caller may leave it out or pass `:name="none"`; it takes no `= default`,
    since left out it is none. A `T` value, literal or binding is wrapped in
    `Some`, and an `Option<T>` binding passes as it is. An `Option<bool>` takes a
    condition, or written alone (`<Item task />`) means `Some(true)`.
  - Inside, it goes only where an `Option` binding may: optional attributes, Rust
    widget `Option<T>` props and other `Option` props. An `Option<fn()>` goes on
    events (`@click="on_click"`; none draws no handler) and an `Option<Validator>`
    on `validate` (none leaves the field unvalidated, so it need not be inside a
    `<form>`). Interpolation, conditions, required attributes, Rust widget
    handlers and `Validator` props reject them as they are: compare one with
    `none` or a value, or give it a value with `unwrap_or` (see "Comparisons and
    unwrap_or"). An `Option<bool>` is none, true or false, so it is never a
    condition itself: write `task == true` or `task.unwrap_or(false)`.
  - Unset props are known at compile time, so they cost nothing at runtime: the
    attribute, event or `validate` is simply absent. Only an `Option` binding is
    decided per pass, as on any optional attribute.

```html
define Props {
    label: String,
    value: &mut String,
    rule: Option<Validator>,
    placeholder: Option<String>,
}
<field :label="label" validate="rule">
    <text_edit e-model="value" :hint_text="placeholder" />
</field>
```
- Scope: a frame (the root file, or one instance) sees its own props, then the
  View's registrations. Props shadow registrations; loop aliases may not collide
  with either. Loop aliases and `$contains_*` ids resolve only in the frame that
  writes them; a component cannot see its caller's loop variables except through
  props.
- Identity: every instance prefixes the ids written in it, so instances never
  clash; with an id on the tag, the prefix is `<id>.` and the component's root
  takes the tag's id, so the caller's `$contains_pointer.<id>` and
  `View::response("<id>")` see the root, and `View::response("<id>.<inner>")` an
  element inside it. Without an id the prefix is the instance's structural path.
  Structural paths extend the instance's path, so automatic IDs follow it as
  they follow any element. A component whose root is a template, slot, loop, or
  such a component has no area of its own.
- Slots: `<slot />` draws the default slot and `<slot name="x">` slot `x`, both
  declared in `define Slots`. The caller's loose children fill `default`;
  `<template #x>` directly inside the tag fills `x` and takes no other attribute.
  Filling an undeclared slot, filling one twice, or mixing loose content with
  `<template #default>` is an error. Slot content is compiled in the caller's
  frame, with the caller's names, aliases and ids, at the caller's loop depth;
  `<slot>` children are the fallback, compiled in the component's frame. Each slot
  is drawn at most once and not inside the component's `e-for`, so caller ids stay
  unique and slot content never repeats per row. Scoped slots (data from the
  component to the content) are future work; they would add parameters to
  `define Slots` entries.
- Cycles: each file is read once, so imports may form cycles, as in TypeScript.
  Drawing may not recurse: an instance whose file is already being drawn in its
  chain is an error naming the chain (`a.ecml → b.ecml → a.ecml`). Slot content
  uses its caller's chain, so a caller may nest a component inside its own slot.
  Recursive components wait for recursive list registrations, since registered
  list depth is finite. Expansion is bounded to 32 nested and 4096 instances.
- Nesting is bounded, and past a bound is a load error, never a stack overflow: 64
  levels in one file, and 128 in all once components are expanded. Compiling and
  drawing recurse per level and move to a new piece of stack (`stacker`) when little is
  left. The Web cannot grow its stack: release builds hold 128 levels in the default
  1 MB, but debug builds overflow at about 70 to 90. Give those more with
  `-C link-arg=-zstack-size=4194304` in the target's `rustflags`.
- Errors inside a component point at its file and append each enclosing instance:
  `(in <TodoRow> at todos.ecml:12:9)`. Components no file draws are compiled once
  with placeholder props, so their mistakes surface before first use.
- `e-for` is allowed on a component's root (the View root still rejects it), and
  instances take `e-for`, the conditional directives, `id` and `visible`.


## Types: enums and type files

Templates name types the way Rust does. Enums are always Rust enums: the
application, a package or egui_component registers them. Type files, written in
ECML, hold named sets of props. A type is resolved where it is defined; a name a
file writes is resolved in that file, as Rust's `use` works.

```rust
// In the package crate egcpkg_badge
#[derive(Clone, Copy, PartialEq, ecml::Enum)]
pub enum Tone { Neutral, Info, Warning, Danger }

pub fn package<S: 'static>() -> Package<S> {
    ecml::package!("ui").enum_type::<Tone>()
}
```

```html
<!-- egcpkg_badge/ui/types.ecml: a type file, with no root element -->
define type BadgeProps {
  tone: Tone = Tone::Neutral,
  label: String,
  icon: Option<icon>,
  on_dismiss: Option<fn()>,
}
```

```html
<!-- egcpkg_badge/ui/badge.ecml: the package's files see Tone without an import -->
import type { BadgeProps } from "./types.ecml"
define Props { ..BadgeProps }
<frame :fill="tone == Tone::Danger ? $theme.colors.red.l1 : $theme.colors.bg.accent">
  <text>{{ label }}</text>
</frame>
```

```rust
// In the application
#[derive(Clone, Copy, PartialEq, ecml::Enum)]
enum Status { Draft, Published, Archived }

struct State { status: Status, level: egcpkg_badge::Tone, count: u64 }

View::<State>::builder()
    .enum_type::<Status>()
    .package(egcpkg_badge::package())
    .bind("status", |s| s.status)
    .bind("level", |s| s.level) // Tone is exported by a registered package
```

```html
<!-- ui/alert_badge.ecml, in the application -->
import Badge from "egcpkg_badge/badge.ecml"
import type { BadgeProps } from "egcpkg_badge/types.ecml"
import type { Tone } from "egcpkg_badge"
define Props { ..BadgeProps, count: u64 }
<layout>
  <Badge :tone="tone" :label="label" :icon="icon" :on_dismiss="on_dismiss" />
  <text e-if="tone == Tone::Danger">{{ count }}</text>
</layout>
```

**Rust enums**

- `#[derive(ecml::Enum)]` accepts an enum whose variants have no fields, without
  generics, and implements the `ecml::Enum` trait: the type's name, its variant
  names, and the conversion to and from a variant. The type then works wherever a
  value type does: `bind`, `model`, row bindings, `Option<T>`, Rust widget props
  and models (`.prop::<Status>("status")`, `cx.prop::<Status>("status")`).
- Templates cannot define enums. A variant set that only templates use, such as a
  component's tone, is a Rust enum too, so every enum is one type that bindings,
  Rust widgets and templates share. `define enum` is an error that says so.
- `Builder::enum_type::<T>()` registers an enum under its Rust name for the
  application's files, which see it without an import, as a prelude.
- `Package::enum_type::<T>()` registers one for a package: the package's files see
  it without an import, and it is the package's export, which other files import
  with `import type { T } from "<package>"`.
- egui_component registers its own enums, such as `Alert` with the `markdown`
  feature, as the package `egui_component`: `import type { Alert } from
  "egui_component"`.
- A binding, row binding or widget whose type is an enum must use one the
  application registers or a registered package exports; otherwise loading fails
  with an error naming `enum_type`. A package's widgets use the package's own
  enums. Two different enums of one name in one scope are an error, and so is
  registering one twice.

**Names in scope**

- A file sees: its scope's registered enums (the application's, or its package's),
  the types it imports with `import type`, and nothing else. Mapped Markdown
  components are files of their own scope, which registers no enums, so they
  import what they name.
- `import type { A, B } from "path"`: with a file path (relative, or
  `"<package>/path.ecml"`), the `define type`s of a type file; with a package name
  alone (`"egcpkg_badge"`, `"egui_component"`), the enums that package registers.
  `import type { Size as BadgeSize } from "egcpkg_badge"` renames one, as Rust's
  `use a::Size as BadgeSize` does, when two packages export one name. Importing a
  name the target does not define or export, a type into a component's tag
  position, or a component with `import type` is an error. The braces may span
  lines; the path follows on the line of `}`. No package may be named
  `egui_component`.
- Types are resolved where they are defined. A `define type` field's type, and a
  component's prop type, are the defining file's, so `..BadgeProps` gives a prop of
  type `Tone` to a file that never names `Tone`, and passing `:tone="tone"` on
  needs no import. A file imports `Tone` only to write it: `Tone::Danger`, `tone:
  Tone`, `Option<Tone>`.

**Type files**

- A type file is an `.ecml` file without a root element: only comments, `import
  type` lines and `define type` blocks. Every type in it is exported. A `define
  type` in a file with a root element is an error, so a component file is always
  just a component, and type files need no `export` keyword.
- `define type Name { field: Type, ... }`: a named set of props, written like
  `define Props`, with the same types and defaults. It is a shape, not a value:
  there are no struct values, and `item.field` is never a type's field.

**Props**

- `define Props { ..BadgeProps, count: u64 }` spreads a `define type` into the
  props, as Rust's struct update syntax writes `..base`; spreads and fields may
  mix, and a name that appears twice is an error. A whole type is used the same
  way, `define Props { ..BadgeProps }`; there is no `define Props = T`.
- A prop's type may be any enum in scope, and `Option` or `&mut` of it.
- A caller still passes props one by one; passing all of a component's props on at
  once, as Vue's `v-bind="$props"`, is not planned for now.

**Values**

- A variant is written as in Rust, `Status::Published`, and has its enum's type:
  `Status` and `Tone` never compare, and `Status::Pending` for a variant that does
  not exist is an error listing the variants.
- Enums take `==` and `!=`, with no order. `Option<E>` compares with `none` and a
  variant, and `unwrap_or(E::X)` gives a default. Variants go wherever a value of
  their type does: props (`tone="Tone::Warning"`, or `:tone="..."` for a name or
  `none`) and Rust widget props. Like other props, an enum prop takes one value;
  choose between values in a Rust getter.
- An enum is never shown as text: `{{ status }}` is an error, as an icon is. Branch
  with `e-if`, or return text from a Rust getter.
- Built-in attributes keep their words: `size="sm"` is not an enum.

**Built-in types**

- With the `markdown` feature, egui_component exports the Rust enum
  `markdown::Alert` (`Note`, `Tip`, `Important`, `Warning`, `Caution`) as
  `import type { Alert } from "egui_component"`, and the type file
  `egui_component/markdown.ecml` holds the props of each mapped Markdown element;
  see MARKDOWN_DESIGN.md.

**Not planned for now**: enums defined in templates, `match`, enum variants with
fields, struct values, generics, ordering enums, enums for built-in attributes,
and passing all props on at once.

**Phases.** All three are implemented. 1: Rust enums (derive,
`Builder::enum_type`, `Package::enum_type`, values, comparisons, props and widget
props). 2: type files, `define type`, `import type` (type files, package exports,
`as`), spreads, and the built-in `Alert`. 3: Markdown mapping by
`markdown::ElementKind`, with props that follow `markdown::Element` and the type
file `egui_component/markdown.ecml` that holds them (see MARKDOWN_DESIGN.md).

## Dynamic styling

```html
<text :color="todo.done ? $theme.colors.gray.l6 : $theme.colors.fg.base"
      :strikethrough="todo.done">{{ todo.title }}</text>
<button :variant="showing_all ? 'outline' : 'ghost'" color="$theme.colors.red">All</button>
<button :variant="!enabled ? 'ghost' : at_limit ? 'surface' : 'solid'">Chained</button>
```

- A styling attribute is a constant or, with a `:` prefix, an expression. A
  constant is a bare word (`variant="ghost"`), a theme path
  (`color="$theme.colors.gray.l6"`) or a number (`width="120.0"`). An element cannot carry both `name` and
  `:name`.
- The expression grammar is deliberately small:
  `expr := value | cond "?" value ":" expr`, where `value` is a quoted word
  (`'ghost'`, single quotes because the attribute uses double quotes), a theme
  path, a number (`4`, `8.0`), or a registered binding of the attribute's type
  (`my_icon`, `todo.indent`), and
  `cond` is a condition as in `e-if` (terms joined with `&&` and `||`). An
  expression without `?` is one value; with `?`, the condition goes first and may
  start with a `$` name such as `$contains_pointer`. The value chosen when a condition holds is a single value;
  chaining happens in the else position and the first true condition wins. Bool
  attributes (`underline`, `strikethrough`, `disabled`) take `true`/`false` or,
  as `:name`, a condition directly. Conditions may compare and values may be
  `name.unwrap_or(value)` (see "Comparisons and unwrap_or"); there is no
  arithmetic or other call, and computations belong in Rust `bind` getters.
- `$theme` is reserved. Its paths mirror the Rust `Theme` fields:
  `$theme.colors.<scale>.<foreground|l0..l9>` and
  `$theme.colors.<bg|fg>.<base|subtle|accent>` are colors, and
  `$theme.colors.<scale>` is a whole scale (button `color`). Scales are primary,
  gray, red, green, blue, yellow and orange. Paths are matched against a fixed
  table when the template compiles (no reflection) and looked up in the theme
  the `Ui` draws with, so a light/dark switch restyles without recompiling.
  `$theme.text_size.<xxs|xs|sm|md|lg|xl>` is an `f32`, which only `font.size` takes, and
  `$theme.shadow.<popover|dialog>` a whole shadow, which only `shadow` takes.
  Other `Theme` fields are not exposed yet.
- Every value is type-checked at compile time against its attribute: words must
  be one of the attribute's choices, colors must be color paths and scales must
  be scale paths, numbers must have the attribute's egui type, and a binding must
  have the attribute's value type. Icons, numbers and text can come from
  bindings; Rust bindings cannot return colors, shadows or variants yet.
- Supported now, each as a constant or a `:` expression:
  - text `variant` (`body`, the default, or `heading`, the large bold preset), `size`
    (the theme text sizes `xxs`–`xl`), `font.size` (an `f32` or `$theme.text_size.*`),
    `font.weight` (`thin` … `black`), `color`, `underline`, `strikethrough`, `truncate`, `selectable`;
  - button `size`, `variant`, `color`, `disabled`, `loading` (disabled wins when
    both hold), `spinner_side` (`start`, `end`, default `start`: where the loading
    spinner goes, in place of the icon on that side);
  - badge `variant` (`solid`, `surface`, `outline`, default `solid`), `color`,
    `loading`, `spinner_side`, as on button; a badge has one size;
  - text_edit `size`, `variant`, `color`, `disabled`, `read_only`, `invalid`,
    `password`, and on a multiline one `desired_rows`, `max_rows`;
  - select `size`, `color`, `disabled`, `invalid`; slider `disabled`;
  - icon_button `size`, `variant`, `color`;
  - switch `size`, `color`, `disabled`; checkbox `size`, `color`, `disabled`,
    `indeterminate`, and `label_style.` with text's `variant`, `size`, `font.size`, `font.weight`, `color`,
    `underline`, `strikethrough`; segmented_control `disabled`;
  - field `direction`, `label_width`, and `label_style.` with the same attributes as
    checkbox's plus `truncate`;
  - dialog and drawer `close_on_escape`, `close_on_backdrop`, `backdrop_color` and
    `frame.` with frame's attributes; dialog `width`, `height`; drawer `side`,
    `width`, `animation_duration`;
  - icon `color`, a theme color like text's;
  - avatar `size` (`sm`, `md`, `lg`, default `md`);
  - link `open` (`same_tab`, `new_tab`, `none`, default `same_tab`), `variant`
    (`text`, `subtle`, or a button's `solid`, `surface`, `outline`, `ghost`, default
    `text`), `color`, a color scale, and for button variants `size`;
  - layout `main_wrap`, `main_justify`, `cross_justify`,
    `take_available_width`, `take_available_height` and `disabled`;
  - the numeric attributes: layout sizes, `item_spacing.x`, `item_spacing.y` and
    `opacity`; frame margins, `corner_radius` and `stroke.width`; button and
    text_edit `width`; separator `ratio`; progress `value`, `width`, `height`;
    icon `box_size`, `icon_size`; select `width`, `popup_max_height`; slider
    `min`, `max`, `step`, `width`;
  - the text attributes `hint_text`, `aria_label`, tooltip's `text`,
    `password_toggle_aria_label`, field's `label`, avatar's `name` and `image`, link's `href`,
    and text's `font.family`
    (also `label_style.font.family`);
  - every style field attribute (see Style fields), and so a component's
    `font.family`;

  `color` on button, badge, icon_button, text_edit, switch and checkbox is a color scale, passed to
  the component's `XStyle::builder()` as `Some(scale)`. Text's `variant`
  and `size` are the options of `TextStyle::builder()`: `variant` sets the size and the
  weight, `size` then overrides the size, and `font.*` the field it names, wherever each is
  written. `size` takes only the names of the theme's text sizes; any other size goes on
  `font.size`. The same holds under `label_style.` and `text.`. Text lines are 1 point wide in the text
  color, mapping to `TextStyle::underline`/`strikethrough`. `main_dir`,
  `main_align` and `cross_align` stay constant. In a text attribute a static value is text as
  written, with `{{ }}` interpolation, so it may start with `$` or a digit; in
  `:hint_text="busy ? 'Saving {{ name }}' : 'Name'"` each quoted value is such
  text, and a bare name shows one binding as text. `\'` and `\\` write a quote and
  a backslash inside quotes; `&apos;` cannot, since the parser decodes entities
  before the expression is read. `font.family` names a font as
  `font::set_default` takes it; an unknown one draws in the default fonts, as in Rust,
  since fonts may be added after the template loads.
- ECML has no `class` or style sheet, and none is planned. To reuse styling, wrap
  the styled elements in a component and import it: props pass values, `&mut`
  props models, `fn()` props handlers and slots content, so a component covers what a
  class would, and an element's style comes only from its own attributes or the
  component it is written in. App-wide defaults belong to the Rust `Theme` set with
  `egui_component::set_theme`, not to templates.
- Expressions are evaluated each pass when the element is drawn, with the same
  read rules as `:disabled`: inside loops, buffered writes show on the next pass.
  Styling never changes identity.

## Style fields

```html
<button metrics.min_height="40.0" metrics.corner_radius="20" palette.fill="$theme.colors.red.l6"
        :palette.text_color="busy ? $theme.colors.gray.l6 : $theme.colors.red.foreground">Delete</button>
<select e-model="project" popup_frame.fill="$theme.colors.bg.accent" palette.focus_stroke.width="2.0">...</select>
<card frame.inner_margin="24" frame.inner_margin.top="8">...</card>
```

- Each built-in tag whose component has a style struct takes that struct's fields
  as attributes named by their Rust field path, joined with dots. The component's
  the style's builder (with `size`, `variant`, `color`, `framed`) builds the style first, then
  the tag's other attributes, then the written fields replace theirs; unwritten
  fields keep the theme's. Every field also takes `:` with an expression.
- egui value types expand the same way everywhere: a `Stroke` is `.width` and
  `.color`; a `CornerRadius` or `Margin` is the whole value (every corner or
  side) and `.nw`/`.ne`/`.sw`/`.se` or `.left`/`.right`/`.top`/`.bottom` for one,
  where a part overrides the whole wherever each is written; a `Shadow` is likewise the
  whole (`$theme.shadow.*` or `none`) and `.offset[0]`, `.offset[1]`, `.blur`, `.spread`
  and `.color`; a `Frame` is `inner_margin`, `outer_margin`, `fill`, `stroke`,
  `corner_radius` and `shadow`, as on `<frame>`. Colors are `$theme` colors or `Color32` props, lengths `f32`, radii
  and a shadow's `blur` and `spread` `u8`, margins and a shadow's `offset` `i8` (see Numbers), and `egui::Align` is `min`, `center` or `max`.
  A `font::Font` is `font.family`, `font.size` and `font.weight`: the family is text,
  interpolated as a text attribute is, naming a font as `font::set_default` does
  (`font.family="Inter"`, `:font.family="family"`), the size a length or `$theme.text_size.*`, and the weight a
  name such as `semi_bold`. A family not loaded draws with the default fonts.
- The fields are listed explicitly per component in `src/ecml/style.rs`, and
  `ecml::style_attributes(tag)` returns them; a new Rust field is not exposed
  until it is added there. Left out on purpose: `focus_ring`, which the theme sets
  for accessibility; select's `popup_align`; text's `underline`
  and `strikethrough`, which stay bools; and fields a tag already takes under the
  same name with other rules, such as button's `width`, `icon_left` or `variant`.
  Button's `content_align` is a builder method in Rust, written here among its
  style fields.
- What each tag takes:
  - frame: all of `Frame`, over `Frame::new()`; card, field, dialog and drawer:
    `frame.*`; scroll_area: `outer_frame.*` and `inner_frame.*` (the content
    margin is `inner_frame.inner_margin`);
  - button: `metrics.*` (`ButtonMetrics`: `min_height`, `inner_margin`,
    `icon_size`, `corner_radius`, `icon_spacing`), `palette.*` (`ButtonPalette`: `fill`,
    `hover_fill`, `active_fill`, `text_color`, `stroke`), `font.*` and
    `content_align`; badge: `min_height`, `inner_margin`, `font.*`,
    `icon_size`, `icon_spacing`, `corner_radius` and `palette.*` (`fill`, `text_color`,
    `stroke`); icon_button: `width`, `height`, `icon_size`,
    `corner_radius`, `palette.*`; segmented_control: `selected.*` and
    `unselected.*`, each a button's, `track_fill`, `track_stroke`,
    `track_corner_radius`, `track_inner_margin` and `item_spacing`, where a button's is
    `metrics.*`, `palette.*` and `font.*`; link: `font.*`, the text's whatever the
    variant;
  - text_edit: `inner_margin`, `min_height`, `corner_radius`, `font.*`, `palette.*`
    (`InputPalette`: `fill`, `hover_fill`, `focus_fill`, `text_color`,
    `hint_text_color`, `stroke`, `hover_stroke`, `focus_stroke`,
    `invalid_stroke`) and `password_toggle_style.*`, an icon_button's; select:
    `min_height`, `inner_margin`, `corner_radius`, `font.*`, `icon_size`, `icon_spacing`,
    `palette.*` (an `InputPalette`, where focus is the open popup),
    `arrow_icon_size`, `arrow_icon_color`, `popup_gap`, `popup_frame.*`,
    `item_hover_fill` and `item_corner_radius`;
  - avatar: `fill`, `text_color`; progress: `track_fill`, `fill`; slider: `height`, `track_height`,
    `thumb_radius`, `track_fill`, `fill`, `thumb_fill`, `thumb_stroke`; switch: `height`,
    `width`, `on_fill`, `off_fill`, `knob_color`; checkbox: `icon_width`,
    `corner_radius`, `checked_fill`, `stroke`, `check_color`, `icon_spacing`.
- Style fields are not a style sheet: they style one element. Reuse them through
  a component (see Dynamic styling), and set app-wide defaults in the `Theme`.

## Numbers

Numeric attributes set egui fields and take exactly those fields' Rust types, as
Rust code would:

| Type | Attributes |
| --- | --- |
| `i8` | every margin among the Style fields and its sides (`egui::Margin`), such as frame `inner_margin` or card `frame.outer_margin.top`; every `shadow.offset[0]` and `shadow.offset[1]` (`egui::Shadow`) |
| `u8` | every `corner_radius` among the Style fields and its corners (`egui::CornerRadius`), and every `shadow.blur` and `shadow.spread`; multiline text_edit `desired_rows`, `max_rows` |
| `f32` | layout `width`, `min_width`, `max_width`, `height`, `min_height`, `max_height`, `item_spacing.x`, `item_spacing.y`, `opacity`; button and text_edit `width`; separator `ratio`; progress `value`, `width`, `height`; icon `box_size`, `icon_size`; select `width`, `popup_max_height`; slider `min`, `max`, `step`, `width`; field `label_width`; dialog `width`, `height`; drawer `width`, `animation_duration`; text `font.size`; every length among the Style fields, such as `height`, `gap` or a `stroke.width` |

- Literals are Rust decimal literals: `4`, `-4`, `1_000`, `8.0`, `8.`, `1.5e2`.
  A suffix is optional and must match the field (`4_i8`, `4i8`, `8.0_f32`), so
  `4_i32` on a margin is an error. As in Rust, an `f32` field needs a float
  literal (`8.0`, not `8`) and an integer field an integer. Hex, octal and binary
  literals are not supported.
- A binding must have the field's type exactly: register a margin as `i8`, a
  radius as `u8` and a width as `f32`. An `i32` or `i64` binding on a margin is a
  load error naming the expected type. Convert and clamp in the Rust getter
  (`(h / 2.0).clamp(-128.0, 127.0) as i8`).
- Fields egui restricts further are checked as well: sizes, spacing and the
  Style field lengths, `stroke.width` among them, must be finite and nonnegative, and `ratio`, `opacity` and
  progress `value` from 0.0 to 1.0. Literals outside the range fail to load. A binding outside it is
  clamped when drawn (NaN to the minimum) and reported through `last_error()` at
  the attribute, until a later pass reads a valid value.
- There is no arithmetic. Compute values in Rust and bind the result; a template
  only picks between literals and bindings with conditions.
- No built-in attribute takes `i32`, `i64` or `u64`. They are value types for
  bindings, props and Rust widget props, which interpolate, compare and pass them
  on; a `u64` literal is nonnegative, so `-1` where one is expected fails to load.

## Text input events and focus

```html
<text_edit id="new" e-model="draft" autofocus="true" @submit="add" />
<text_edit e-if="todo.editing" id="edit" e-model="todo.draft" autofocus="true"
           @submit="todo.save" @blur="todo.save" @cancel="todo.cancel" />
```

| Event | Fires when the focused text_edit loses focus because of |
| --- | --- |
| `@submit` | Enter (single-line only) |
| `@cancel` | Escape |
| `@blur` | anything else, such as a click elsewhere or Tab |

- Every focus loss fires exactly one handler: the specific one when it is
  registered, otherwise `@blur`. So `@submit="save" @blur="save"` saves once, and
  Escape never runs a `@blur` save when `@cancel` is registered. In egui, Enter
  and Escape end editing, unlike in a browser. Detection follows egui's idiom
  (`lost_focus()` plus the key pressed this frame), as in `Form`; Enter that
  confirms an IME composition does not submit. egui keeps `lost_focus()` true for
  two frames, so with one pass per frame (as on the web) a View skips a loss it
  already reported on the previous frame unless the field was focused again in
  between; keep the single-pass regression test.
- Handlers take no arguments, like `@click`; root and row handlers
  (`todo.save`) are allowed. They run with clicks after the traversal, in tree
  order, on the first pass of a frame only; edits typed in the same frame (and
  buffered loop writes) are committed first. Disabled and read-only fields fire
  nothing.
- A text_edit with `@submit` keeps focus after Enter (focus is requested again),
  so an entry field can add several items in a row. If the handler hides the
  field, it is gone on the next pass and focus ends there. Without `@submit`,
  egui's behavior is unchanged.
- `autofocus="true"` requests focus when the control appears: on the View's
  first show, when an `e-if` branch switches to it, or when its loop row is
  added. A View remembers which autofocus controls it drew on the previous frame;
  hot reload that keeps their identity does not refocus. If several appear in
  one frame, the last one drawn gets focus. Disabled fields are not focused. The
  request is repeated once on the next frame, before the field is drawn: a field
  first drawn unfocused can lose a late request on the web, where the text agent
  only takes keyboard input for a field that draws focused.
- On a multiline text_edit Enter inserts a newline, so `@submit` is rejected
  there; Escape still ends editing (egui drops focus on Escape for multiline
  editors too), so `@cancel` and `@blur` keep their meaning.

## Multiline text_edit

```html
<text_edit e-model="note" multiline desired_rows="3" max_rows="8" hint_text="Notes" @blur="save" />
<text_edit e-model="log" multiline :max_rows="none" read_only />
```

- `multiline` builds the input with `TextEdit::multiline` instead of
  `TextEdit::singleline`. It is an attribute rather than a separate tag because
  Rust draws both with one `TextEdit` and one `TextEditStyle`, as egui does. It takes only a constant (the shorthand or `"true"`),
  since it decides which other attributes are valid.
- `desired_rows` maps to `TextEdit::desired_rows`, the rows shown at least; it defaults to 4,
  egui's `desired_rows` default, and must be at least 1. `max_rows` maps to
  `TextEditStyle::max_rows`: left out it keeps the style's default (5), and `none` lets
  the field grow with its text without a limit. Past the limit the text scrolls
  inside the frame. Both are `u8`, since ECML has no `usize`; when both are
  constants, `max_rows` below `desired_rows` is a load error (Rust silently uses the
  larger one).
- `password`, `password_toggle_aria_label` and `@submit` are rejected on a
  multiline text_edit (passwords are single-line in Rust; Enter starts a new
  line), and `desired_rows` and `max_rows` on a single-line one. Every other attribute,
  including `autofocus` and the other events, works in both modes.

## Pointer state and visibility

```html
<layout e-for="todo in todos" id="todo" main_dir="left_to_right">
    <text>{{ todo.title }}</text>
    <button :visible="$contains_pointer.todo || $contains_focus.todo"
            aria_label="Delete {{ todo.title }}" @click="todo.remove">Delete</button>
</layout>
```

- `$contains_pointer.<id>` is a built-in condition, usable wherever a bool name is
  (`e-if`, `:disabled`, `:visible`, bool attributes and `cond ?` in styling), and
  negatable with `!`. It follows egui's `Response::contains_pointer()`: true while
  the pointer is over the element's area, even over a child widget. egui's
  `hovered()` is false over a child, so it would hide a row's button as soon as
  the pointer reached it.
- In immediate mode an element's area is known only after it is drawn, so the
  View records the area of every element with an id on each show and the
  condition compares the last recorded area with this frame's pointer
  (`Context::rect_contains_pointer`). Ancestors, earlier and later elements all
  work the same way, a frame late; egui repaints on pointer movement, so the lag
  is not visible. An element not drawn on the last show (new, hidden by `e-if`)
  reads false.
- The id must name one element where the condition is used: an element outside
  loops, or one in a loop that also encloses the condition (the same row; outer
  rows of nested loops too). A row element referenced from outside its loop, or
  from another loop, is a compile-time error, as are unknown ids, templates and
  slots (no area of their own) and other `$` names.
- Feedback loops: if a change driven by `$contains_pointer` moves or resizes the
  element it reads (for example `e-if` inserting an element before it, or a
  wider variant), the element can leave the pointer, the condition turns false,
  the layout returns and the pointer is over it again, flickering every frame.
  Keep such changes layout-neutral: use `:visible` instead of `e-if`, and colors
  or same-size variants.
- `visible`/`:visible` is accepted on every element, templates included. When
  false the element keeps its space but is not drawn and does not respond, like
  egui's `Ui::set_invisible` (CSS `visibility: hidden`); `e-if` removes it (CSS
  `display: none`). An invisible control is also disabled, so it cannot take
  focus; a control shown only on hover is unreachable by keyboard unless its
  condition also uses `$contains_focus`.
- `$contains_focus.<id>` is true while keyboard focus is on a control inside the
  element, like CSS `:focus-within`, with the same id rules as
  `$contains_pointer`. While drawing, the View notes whether a control inside each
  element with an id `has_focus()`, and the condition reads the last show's
  result, a frame late. With
  `:visible="$contains_pointer.row || $contains_focus.row"`, tabbing onto the
  row's first control shows the hidden one, and the next Tab reaches it; Tabbing
  out of the row hides it again. The hidden control must not be the row's only
  focusable control, or focus can never enter the row.
- An invisible control still has an AccessKit node, marked disabled: egui gives
  every focusable widget one and offers no way to leave it out of the tree.
  Screen readers that list controls may show the hidden ones as unavailable.
- Applications can also read the last show's responses in Rust: `View::response(id)`
  for elements outside loops, copied into state before `show` and exposed with
  `.bind`. Row responses are not public yet.

## Text click events

```html
<text id="title" @double_click="todo.edit">{{ todo.title }}</text>
```

- `@click` and `@double_click` on text map to egui's `Response::clicked()` and
  `double_clicked()`; the names follow egui, not HTML's `dblclick`. Handlers take
  no arguments and run like `@click` on buttons: root or row handlers, after the
  traversal, on the first pass of a frame.
- A text with either event is drawn with `Text::selectable(false)` and
  `.sense(Sense::click())`, so a double click does not also select a word. Text
  without events keeps egui's defaults: `Sense::hover()`, and selectable as the `ui`'s
  `style.interaction.selectable_labels` says (on by default) unless `selectable` is
  written. So a Rust widget that turns `selectable_labels` off in its own `Ui` gets the
  clicks on the text in its slots. `selectable` together with an event is
  a compile-time error, since clickable text is never selectable. ECML exposes no
  `sense` attribute: the events decide it.
- egui reports the second release of a double click as a click as well, so a double
  click fires `@click` twice and `@double_click` once, like browsers' click, click,
  dblclick. In one frame `@click` runs first. Single clicks are not delayed to tell
  them apart; bind only `@double_click` when a click must do nothing.
- Clickable text is a Tab stop: Space or Enter fires `@click` (egui's fake click),
  and egui marks focus with an underline. A double click has no keyboard
  equivalent, so pair it with another control, as the todo app's Edit button does.
- Triple and secondary clicks and other events are not supported yet; add them
  the same way, under egui's names.

## Icons

```rust
View::<State>::builder()
    .bind("heart", |_| icon::lucide::HEART)
    .bind("heart_off", |_| icon::lucide::HEART_OFF)
    .list("todos", read, find, key, |row| row.bind("icon", |_, t| t.icon.clone()))
```

```html
<button :icon_left="liked ? heart : heart_off" @click="toggle_like">Like</button>
<button variant="ghost" :icon_left="settings" aria_label="Settings" />
```

- An icon is a value type like String or bool: `.bind()` (or a row's `.bind()`)
  returning `egui::ImageSource<'static>` registers one, so the built-in `ICONS`,
  Lucide constants, and an app's own `include_image!` SVGs all work. Templates
  name icons; they cannot construct them.
- button's and badge's `:icon_left` and `:icon_right` take an icon binding or a `cond ? a : b`
  expression choosing between them, mapping to `Button::icon_left`/
  `icon_right` (and `Badge`'s). The static form (`icon_left="heart"`) is rejected, since icons come
  only from bindings, as are non-icon bindings and quoted words.
- icon_button and icon take their image from a required `:icon`, with the same
  rules, mapping to the `icon` argument of `IconButton::new` and
  `Icon::new`.
- Templates do not get a built-in `$icons` path like `$theme`: a table naming every
  Lucide icon would link all of them into the binary, while bindings link only the
  icons an app uses.
- Icons are never shown as text: `{{ heart }}` is a compile-time error.
- A button whose label is empty needs `aria_label`, or screen readers could not
  name it; this is checked when the template compiles. A label that is only
  interpolation counts as text.
- `Value::Icon` compares icons by URI, as egui loads them. `Value` no longer
  implements `Eq`, since `ImageSource` does not.

## Accessible names

```html
<checkbox e-model="todo.done" aria_label="{{ todo.title }}" />
<button aria_label="Delete {{ todo.title }}" @click="todo.remove">Delete</button>
<switch e-model="dark" aria_label="Dark mode" />
```

- `aria_label` on button, badge, checkbox, switch, icon, progress, select, slider and
  text_edit maps to the components' `aria_label` method, and on icon_button to the `aria_label`
  argument of `IconButton::new`, which is why it is required there: the name screen readers announce, replacing the visible
  text, like HTML `aria-label`. It is never drawn. Use it when the visible text
  alone is unclear (many rows' "Delete") or missing (a checkbox without content, a
  switch, an input without a visible label). A text_edit's `hint_text` is not a
  name: it is exposed as the placeholder and disappears once there is text. A
  select's name is read with its selected text, which stays its value.
- Like `hint_text` it interpolates, and `:aria_label` picks between texts with a
  condition (see Dynamic styling).
- An icon without `aria_label` is decorative and skipped by screen readers; with
  one it is read as an image. A progress bar's name is read with its percentage.
- An avatar names itself with its required `name`, which maps to the `name`
  argument of `Avatar::new`: read as an image, or as a button when `@click`
  handles it. Its first letter is drawn until the optional `image`, any image URI
  egui's loaders take, loads, or in place of an image that does not:

  ```html
  <avatar :image="m.avatar" name="{{ m.sender }}" size="sm" @click="m.open_profile" />
  ```
- A badge is read as its text, or as `aria_label`, which is required when it shows
  only an icon, as on a button. It is text unless `@click` handles it; then, as an
  avatar, it is a button that Tab reaches (see Badge).
- A navigation is a navigation landmark named by its required `aria_label`, and each
  `<nav_item>` a link named by its text (see Navigation).
- A link is read as a link named by its text, or by `aria_label`, which is required
  when it has none. Its required `href` maps to `Link::new`'s `href`, and `open`
  to `Link::open`: `none` opens nothing, for `@click` to route it. Without
  `none`, `@click` runs as well as the link opens:

  ```html
  <link href="https://docs.rs/egui" open="new_tab" :icon_right="external_link">egui docs</link>
  ```
- Other elements reject it: text is read as itself, and layouts and templates
  draw no control. A visible label names its control through `<field>` (see Field),
  which also names a segmented_control's group; outside a field the group has no
  name and each choice is read with its own text. Other ARIA properties are future
  work.

## Tooltips

```html
<tooltip text="Delete">
    <icon_button :icon="trash" aria_label="Delete {{ todo.title }}" @click="todo.remove" />
</tooltip>
<tooltip :text="enabled ? 'Turn off' : none">
    <switch e-model="enabled" aria_label="Enabled" />
</tooltip>
```

- `<tooltip>` wraps exactly one element and draws it in its place. It then calls
  `Tooltip::new` with that element's response and shows `text` in it, drawn with
  the theme's default text style and `TooltipStyle::builder()`. It shows while the element
  is hovered or has keyboard focus, and Escape hides it, as the Rust component
  does. The element keeps its id, events and accessible name.
- It is a wrapper rather than an attribute so that any element can have a
  tooltip (a button, a badge, a text or a Rust widget) without every tag taking
  the attribute, and so that richer content can later come as a slot. Because the
  Rust tooltip attaches to one response and takes no space of its own, it wraps
  exactly one element. `template`, `slot`, `dialog` and `drawer` take no place of
  their own and cannot be wrapped. The element takes no `e-if`, `e-else-if`,
  `e-else` or `e-for`; they go on the `<tooltip>`.
- `text` is required and supports interpolation. It is an optional target, so
  `:text` may be `none` or a `None` binding, and the element then has no tooltip.
  Content is text only for now; richer content would be a slot, future work.
- It replaces the `tooltip` attribute that button, icon_button and Rust widgets
  took before; the attribute is gone, not deprecated.

## Badge

```html
<badge variant="surface" color="$theme.colors.green" :icon_left="check">Done</badge>
<badge variant="outline" :loading="syncing" spinner_side="end">Syncing</badge>
<badge variant="outline" @click="clear_filter">Status: {{ status }}</badge>
```

- `<badge>` maps to `Badge`. Its text content, with interpolation, is the
  text; `variant` (`solid`, the default, `surface` or `outline`) and `color`, a color
  scale, build `BadgeStyle::builder()`, as on a button. `:icon_left` and `:icon_right`
  take icons as on a button, and a badge with only an icon needs `aria_label`.
- `loading` and `spinner_side` (`start`, the default, or `end`) map to the
  `Badge` methods of the same names. Badges come in one size, so there is no `size`; the style fields
  (see Style fields) change height, padding and text.
- A badge only shows something: its `sense` stays `Sense::hover()`. As on
  avatar, `@click` makes it a button: it sets `Sense::click()`, so Tab reaches it,
  screen readers read it as a button, and the handler runs when it is clicked.
- Wrap it in a `<tooltip>` (see Tooltips) to give it a tooltip.

## Navigation

```html
<text size="xs" color="$theme.colors.fg.subtle">Getting started</text>
<navigation e-model="page" aria_label="Getting started">
    <nav_item value="intro">Introduction</nav_item>
    <nav_item e-for="p in guides" :value="p.slug">{{ p.title }}</nav_item>
</navigation>
```

- `<navigation>` maps to `Navigation`, named by its required `aria_label`,
  holding one `NavigationItem` per `<nav_item>`. Items stack as full-width rows
  whatever the parent's direction.
- `e-model` takes a `String` model, as select's does. The current item is the one
  whose `value` equals the model; clicking another writes its value. Routing
  happens in the model's Rust setter. `current_kind` (`page`, the default,
  `location` or `step`) maps to `NavigationItem::current_kind`, read like HTML
  `aria-current`.
- `<nav_item>` follows the Choices rules: `value` or `:value`, text content as the
  label (required), `e-for`, `e-if` and `<template>` grouping, duplicate checks. It
  is a separate tag from `<choice>` because a navigation item is read as a link,
  not a form option, and is valid only in a navigation.
- Section headings are not items: write a `<text>` heading and one `<navigation>`
  per section, all on the same model.
- Style fields are `min_height`, `inner_margin`, `corner_radius`, `selected_fill`,
  `hover_fill`, `selected_hover_fill` and `selected_text_color`; the item
  text takes `<text>`'s attributes under `text.` (`text.variant`, `text.size`, `text.font.size`,
  `text.font.weight`, `text.color`, `text.font.family`), as `label_style.` does on field.

## Segmented control

```html
<segmented_control e-model="filter">
    <choice value="all">All {{ total }}</choice>
    <choice value="active">Active</choice>
</segmented_control>
```

- `e-model` takes a `String` model. Each choice maps to one entry of the
  `choices` argument of `SegmentedControl::new`; see Choices for how they
  are written. Choices are told apart by position when drawing.
- A model matching no value selects nothing; the group's Tab stop is then its
  first choice, as in Rust. The model is written only when a choice is activated.
- Rust enums are mapped in the binding's getter and setter; ECML has no enum
  values.
- A choice may carry `:icon`, an icon binding or `cond ? a : b`, which maps to
  `Choice::icon`: the icon is drawn before the text. With an icon and no text
  it maps to `Choice::icon_only`, a square, and must carry `aria_label`, its
  name for screen readers; when the icon is `none` in a pass, the label is
  shown as text. A choice with text is named by its text and takes no
  `aria_label`. Icon, icon-and-text and text choices mix in one group.
- `color` takes the indicator's color scale
  (`SegmentedControlStyle::builder()`; default primary), and `animation` sets
  `SegmentedControlStyle::animation`: `smooth`, `snappy` (the
  default), `bouncy` or `none`. Both also take a colon expression.

## Choices

```html
<select e-model="project" hint_text="Pick a project">
    <choice value="">All projects</choice>
    <choice e-for="p in projects" :value="p.id">{{ p.name }}</choice>
    <template e-for="m in members">
        <choice e-if="m.active" :value="m.id">{{ m.name }}</choice>
    </template>
</select>
```

segmented_control and select share these rules for their choices:

- `<choice>` is not a component and is valid only in segmented_control or select.
  `value` is the String written to the model when it is chosen: a constant (with
  interpolation), or with `:value` a String binding or `cond ? 'a' : 'b'`. Its
  text content, with interpolation, is the label. A `<choice>` holds only text
  and takes no `id` or `visible`. Only a segmented_control's choices take
  `:icon` and `aria_label`; see Segmented control.
- A `<choice>` may carry `e-for`, `e-if`, `e-else-if` and `e-else`, as Vue's
  `<option v-for>`: `e-for` repeats the `<choice>` itself, and the alias is
  available in its attributes and text. As on any element, `e-for` and a
  conditional cannot share an element; to filter rows, filter in the Rust list
  reader, or wrap a `<choice e-if>` in a `<template e-for>`.
- The container holds only `<choice>` elements and `<template>` elements that
  hold only choices (they may nest). Such a `<template>` only groups and carries
  directives; it takes no `id` or `visible`. The container must contain at least
  one `<choice>` element, but may have no choices at run time (an empty list).
- Duplicate constant values among unconditional choices at one level are load
  errors. Other duplicates (from loops, bindings or branches) only show at run
  time: the first one is kept, the rest are skipped and reported through the
  error window and `last_error()`, as duplicate list keys are.

## Select

```html
<select e-model="priority" size="sm" width="200.0" hint_text="Choose a priority" :invalid="missing_priority">
    <choice value="low">Low</choice>
    <choice value="high">High</choice>
</select>
```

- It maps to `Select`, and draws each popup entry with
  `SelectItem`. See Choices for how choices are written.
- `e-model` takes a `String` or `Option<String>` model. The trigger shows the
  label of the choice matching the model, or the placeholder when none matches
  (or the model is `None`). Choosing writes the choice's value (as `Some` for an
  `Option<String>`) and closes the popup. select never writes `None` itself;
  clear it from a handler or another control.
- `size` (`xs`, `sm`, `md`, `lg`, mapping to `SelectSize`) and `color` (a color
  scale) go to `SelectStyle::builder()`. `width` maps to `SelectStyle::width` and is
  an optional attribute that takes `none`; `popup_max_height` is an f32 that maps
  to `SelectStyle::popup_max_height`.
- `hint_text` (text with interpolation, defaulting to Rust's "Select..."),
  `disabled` (through `ui.add_enabled`) and `invalid` (`Select::invalid`) take
  `:` expressions; the bool ones take the shorthand. `popup_close_behavior`
  is not exposed yet: choosing always closes the popup.
- The popup id derives from the element's ECML identity, so several selects,
  including ones in loops, never interfere. Keyboard navigation is the Rust
  component's.
- `aria_label` maps to `Select::aria_label`; see Accessible names.

## Slider

```html
<slider e-model="volume" min="0.0" max="100.0" step="1.0" width="200.0" aria_label="Volume" />
<slider e-model="ratio" :min="lo" :max="hi" :disabled="locked" />
```

- It maps to `Slider`. `e-model` takes an `f32` model only, as
  `Slider::new` takes `&mut f32`; convert other number types in the model's getter
  and setter.
- `min` and `max` are required f32 attributes forming the `range` parameter, like
  egui's `Slider::new`. Constants where `max` is not greater than `min` fail to
  load; bound values that are not are reported through `last_error()`, and the
  slider then does not respond, as in Rust. Drawing clamps the model into the
  range and writes it back, as Rust does.
- `step` maps to `Slider::step`, the distance between the values that dragging and
  the arrow keys can pick: an f32 greater than 0 (a bound 0 is reported, and the
  slider draws as without a step). As in Rust, a model set elsewhere is not
  snapped to it. `width` maps to `SliderStyle::width`, which is not an `Option`, so
  it does not take `none`; left out it keeps the style's default.
- `disabled` adds it with `ui.add_enabled`, and `aria_label` maps to
  `Slider::aria_label`. The slider fires no
  events: like switch and checkbox it only writes its model. Show the value with
  `{{ }}` text.

## Field

```html
<field label="Name"><text_edit e-model="name" /></field>
<field label="Volume" direction="vertical" label_style.size="sm">
    <slider e-model="volume" min="0.0" max="1.0" />
</field>
<field label="Notify {{ user }}" label_width="160.0"><switch e-model="notify" /></field>
```

- It maps to `Field`: a label, then one control. The label names the
  control for screen readers (`labelled_by`, like `<label for>`), and clicking it
  focuses the control; a switch or checkbox also toggles, on the next frame's first
  pass, so the write lands where ECML applies interactions.
- `label` is required text, interpolated like `aria_label`, or `:label` choosing
  between texts. `direction` is `horizontal` (default, label on the left) or
  `vertical` (label above), Rust's `FieldDirection`. `label_width` is an f32 mapping
  to `Style::label_width`, default 120.0; with a constant vertical direction it is
  a load error, since only a horizontal label has a width. `label_style.*` styles
  the label (see Language and naming conventions); `selectable` is not among them,
  as the label is never selectable, so its clicks reach the control.
- The child is exactly one control: text_edit, select, slider, switch, checkbox,
  segmented_control or a Rust widget (`x-` tag), whose returned response is the
  one labelled. Field draws it every pass, so it takes no `e-if`, `e-else-if`,
  `e-else` or `e-for`; put those on the `<field>`. `visible` is allowed, since a
  hidden control still has its response. Other tags, imported components, slots and
  text content are load errors.
- As in HTML, a control's own name wins: an `aria_label` on it, or a checkbox's text,
  replaces the field label as the announced name.

## Form

```html
<form id="signup" @submit="sign_up" @reset="clear">
    <field label="Email" validate="email_valid"><text_edit e-model="email" /></field>
    <button @click="$submit">Sign up</button>
</form>
<button @click="$submit.signup">Sign up</button>
```

- It maps to `crate::form` as `Form::show` does: the state is the draft.
  Controls write it through `e-model` as usual, and the View keeps no copy of it.
  Restoring the draft on reset is Rust's job, so `@reset` hands it to the
  application. `FormState` lives in egui memory, keyed by the form's ECML identity
  (plus the row key inside loops) and `"ecml_form"`. `FormUi` owns its
  `FormState`, so the runtime keeps the forms being drawn on a stack during the
  traversal.
- Validators are registered with `.validator(name, |s| -> Result<(), String>)`, and
  a row's with `RowBuilder::validator(name, |s, row| ...)`. They have their own
  namespace, are used only by `validate`, and reach components as `Validator`
  props. Like getters, they run every pass and must not have side effects.
- `<field validate="...">` must be inside a `<form>` (component expansions and slot
  contents count), or loading fails. The field goes through
  `FormUi::field` with `validate` and `error_ui`: the control is drawn, then the state is validated on
  the same pass. The key is the field's ECML identity, so each row of a loop
  validates on its own. While the field shows its error, the message is drawn below
  it, and its text_edit or select is drawn invalid, OR-ed with the template's
  `invalid`; a Rust widget learns it from `cx.invalid()`. Fields hidden by `e-if`
  take no part.
- `$submit` and `$reset` are built-in handlers used like `$close`. Written directly
  on an `@` attribute, the bare form must be inside a `<form>` and acts on it. The
  forms `$submit.<id>` and `$reset.<id>` may be written anywhere, but the id must
  name a `<form>` in the same frame (file), under the same rule as
  `$contains_pointer.<id>`: inside loops, only one in the same row. The handler
  runs during the traversal. If the target form is being drawn (the button is
  inside it), the request applies on this pass; otherwise it is written to the
  form's `FormState` in memory and applies the next time the form is shown.
- Only the frame's first pass writes `FormState` back to memory, and `@submit` and
  `@reset` are only queued on that pass. A request made at the end of the first
  pass is therefore handled on the next frame's first pass, instead of being taken
  by a later pass that runs no handlers. `submit_on_enter` maps to
  `Form::submit_on_enter` and defaults to `true`. Forms do not nest.

## Dialog and drawer

```html
<dialog e-model="confirm_open" title="Delete {{ todo.title }}?" width="360.0">
    <text>This cannot be undone.</text>
    <template #footer>
        <layout main_dir="right_to_left" item_spacing.x="8.0">
            <button color="$theme.colors.red" @click="delete">Delete</button>
            <button variant="ghost" @click="$close">Cancel</button>
        </layout>
    </template>
</dialog>

<drawer e-model="filters_open" side="left" aria_label="Filters">
    <template #header><text variant="heading">Filters</text></template>
    <field label="Done"><switch e-model="hide_done" /></field>
</drawer>
```

- `<dialog>` maps to `Dialog` and `<drawer>` to `Drawer`, with the body, header
  and footer as their closures. The runtime calls them on every pass with the model's value, so a
  drawer's exit animation needs nothing from the template.
- `e-model` is required and takes a writable bool. Every close request (Escape, a
  backdrop click, the header's close button, `$close`) writes `false` once, on the
  frame's first pass, like any model write. A setter that ignores `false` keeps the
  modal open, which is how a template vetoes closing, for example while there are
  unsaved changes; the setter only sees `false`, not the reason. Opening is any
  write of `true`, usually from a handler.
- Slots, written like a component's: loose children are the body, which scrolls;
  `<template #footer>` the footer; `<template #header>` the header. `title`
  (interpolated, or `:title`) draws the modal's own header (`Dialog::title`) instead, which also
  names the modal for screen readers; `title` together with `#header` is a load
  error. Without `title` the modal needs `aria_label`, mapping to
  `Dialog::aria_label`, so it is never unnamed: a modal with neither is a load
  error. `close_aria_label` maps to `Dialog::close_aria_label` and needs `title`; a `#header`
  draws its own buttons. Other slot names are load errors.
- `close_on_escape` and `close_on_backdrop` map to the builder methods of the
  same names, default `true`, and
  take the bool shorthand and `:`. `backdrop_color` is one `$theme` color.
  `frame.*` takes `<frame>`'s attributes (see Style fields): written fields apply
  over the theme's frame. A dialog's
  `width` and `height` set `Dialog::width` and `Dialog::height` and take `none`, which is 0.0, sized by
  its content. A drawer's `side` is `left` or `right` (default), `width` the panel's
  width and `animation_duration` its slide in seconds.
- `$close` is a built-in handler, valid wherever a handler is (`@click` and the
  other `@` attributes, a `fn()` prop): it closes the innermost dialog or drawer it
  is drawn in, through the same `false` write. Written directly as an `@`
  attribute, it must be inside a `<dialog>` or `<drawer>` in the template
  (component expansion and slot content count); passed to a `fn()` prop it is not
  checked, since the component may draw it inside its own modal. Outside any modal
  it does nothing.
- Neither takes space where it is written, so `visible` is rejected; `e-if`,
  `e-for` and `id` work as on any element. With an `id`, `View::response(id)` and
  `$contains_*` see the modal's area while it is shown. Content keeps its own
  identity, so ids inside are written as anywhere else.

## Scroll area

```html
<scroll_area id="todo_list" max_height="240.0" inner_frame.inner_margin="8">
    <layout e-for="todo in todos" id="row" main_dir="left_to_right" item_spacing.x="8.0">
        <checkbox e-model="todo.done" aria_label="{{ todo.title }}" />
        <text>{{ todo.title }}</text>
    </layout>
</scroll_area>
<scroll_area framed scroll_axes="both" :max_height="compact ? 160.0 : none">...</scroll_area>
```

- It maps to `ScrollArea`. By default it uses `ScrollAreaStyle::builder().build(ui)`, with no frame or padding; `framed` uses `builder().framed(true).build(ui)`, the
  card frame with 4 points of padding. `framed` takes only a constant, since it
  picks the constructor.
- `scroll_axes` maps to `ScrollAxes`: `vertical` (default), `horizontal` or
  `both`. Like `main_dir`, it takes only a constant.
- `max_height` and `min_height` are f32 and map to the `Option<f32>` fields of
  the same name on `ScrollArea`, so they are optional attributes that take `none` or
  an `Option<f32>` binding. Without `max_height`, the area grows at most to the
  parent's remaining height.
- `auto_shrink` sets both axes and `auto_shrink.x` and `auto_shrink.y` override
  one, mapping to `ScrollArea::auto_shrink([bool; 2])`, which defaults to true; all
  take `:` conditions.
- `outer_frame.*` and `inner_frame.*` are its two frames (see Style fields): the
  outer one draws the border and background, and `inner_frame.inner_margin` is
  the margin around the content, as `ScrollAreaStyle::inner_frame` in Rust. Fields not
  written keep the theme's (no margin without a frame, 4 with
  `framed`).
- Children are drawn in the scrolled content, top-down as egui lays them out by
  default; write a `<layout>` inside for another direction.
- Identity: egui memory keeps the scroll position, and the `id_salt` is the
  element's ECML identity (explicit id or structural path, plus the row key in
  loops), so the position follows the element. An explicit id keeps it when the
  template's structure changes.
- It returns the Response of the whole area, frame included, for
  `View::response`, `$contains_pointer` and `visible`. It has no events.
- `stick_to_bottom` maps to `ScrollArea::stick_to_bottom` and defaults to false;
  it takes `:` conditions. While the view is at the bottom it stays there as the
  content grows, in the same frame; scrolling up stops following and scrolling
  back to the bottom resumes it. While following, a `<virtual_list>` inside does
  not anchor: the bottom stays in view instead.
- Wherever the area sets its offset itself (following, a request, a correction,
  `ScrollArea::scroll_offset`), it stops egui's kinetic scrolling first, which would
  otherwise carry the view away from that offset after a fling.
- Its Response keeps one id every frame, so Rust can send it one-time requests
  through `View::response(id)`: `scroll_area::scroll_to_bottom(ctx, response.id)`
  scrolls it to the bottom the next time it is drawn. A template button runs a
  handler, and the Rust handler code sends the request; ECML has no attribute
  for it. Requests (`components::request`) are kept per id and request type, the
  last one sent wins, and one not taken by the end of the next frame is dropped.
- Scrolling to an offset (`ScrollArea::scroll_offset`) is not an attribute: as a
  bound value it would force the position every frame. Like scrolling to the
  bottom, it belongs in a request when it is needed.

## Virtual list

```html
<scroll_area id="messages" max_height="480.0">
    <virtual_list overscan="200.0" estimated_height="40.0">
        <x-message e-for="message in messages" :text="message.text" />
    </virtual_list>
</scroll_area>
```

- It maps to `VirtualList`: the list reads the view from the
  clip rect and draws only the rows near it; the rows out of view take their
  space in one `add_space`, so the scrollbar spans them all. It is vertical only
  and stacks rows top-down.
- It virtualizes the `e-for` loops among its children, reached directly or
  through transparent nodes: `template`, `slot` (so a component can wrap the
  caller's loop) and `e-if`. Any other element between the list and a loop
  takes the window, and that loop is drawn in full, as are children that are
  not loops.
- Rows are told apart by the loop's identity plus the row key. Each row's
  height (cursor advance, item spacing included) is measured when drawn and
  kept by that id; a row never drawn is estimated from the average of measured
  rows, or `estimated_height` before any. Rows that leave the list are dropped
  from the cache.
- `overscan` (f32, default 120.0, at least 0.0) is how far past each edge of the
  view rows are still drawn; `estimated_height` (f32, default 24.0). Both take
  only constants.
- `anchor` (default true, takes `:` conditions) keeps what is in view still when
  rows above it change height, as CSS scroll anchoring does: a row measured for
  the first time, or rows inserted at the top. Corrections inside the frame
  move later rows; the rest scroll the surrounding `scroll_area` by whole
  pixels, which applies it at the start of its next pass. Only this crate's
  scroll area can be moved within a frame, so inside other scroll areas the
  list does not anchor. When earlier rows were already drawn over the view, the
  pass is discarded and redrawn with the correction.
- The row holding keyboard focus is drawn even out of view, so it keeps focus.
- A skipped row costs its key's identity hash and a cache lookup; it builds no
  key, scope or widgets. It returns no Response and has no events.
- Inside a `<scroll_area stick_to_bottom>` that follows the bottom, the list does
  not anchor; while following it keeps the average of measured rows, so the
  bottom the scroll area goes to stays where this pass found it.
- Not supported: horizontal lists and `egcpkg_dnd`
  sortables, which need every item drawn.

## Optional values and none

```rust
View::<State>::builder()
    .bind("selected_name", |s| s.selected.as_ref().map(|p| p.name.clone())) // Option<String>
    .bind("limit", |s| s.limit)                                              // f32
```

```html
<tooltip :text="selected_name">
    <button :icon_left="loading ? none : save_icon">Save</button>
</tooltip>
<button :width="compact ? 96.0 : none">Open</button>
```

- Optionality belongs to the target, not to a new kind of value. Attributes that
  are `Option` in Rust (such as button's `icon_left`, `icon_right` and `width`,
  tooltip's `text`, the controls' `aria_label`, and text_edit's `hint_text`) and Rust
  widget props declared as `Option<T>` are optional targets. The exact list is
  the schema's, and each attribute's description says so.
- `none` is a reserved word valid only in the value position of an expression.
  It means "no value", the same as leaving the attribute out. It is valid only on
  optional targets; on a required one it is a load error. The constant
  `aria_label="none"` is still the text "none": only a bare `none` inside a `:`
  expression is reserved.
- `.bind()` and the row `.bind()` may return `Option<T>`, where `T` is one of the
  existing value types. `BindingValue` is implemented for `Option<T>`, and
  `ValueKind` records whether a kind is optional.
- Typing stays strict and widens in one direction only:
  - A `T` binding or literal may be used on an optional target and is wrapped in
    `Some`, just as a writable path may be passed to a `T` prop.
  - An `Option<T>` binding may be used only on an optional target; it is never
    unwrapped, and using it on a required target is an error.
  - `{{ }}` interpolation, `e-if` and condition terms reject an `Option` as it
    is. ECML defines no implicit rule such as "none is false": the template says
    what none means, with `== none`, a comparison with a value, or `unwrap_or`
    (see "Comparisons and unwrap_or"), or the Rust getter decides. This is why
    `Option<bool>` is allowed: none, true and false stay three values.
- `.model()` may register an `Option<T>` too, but for now only select's
  `e-model` takes an `Option<String>` model (see Select); any other `e-model` or
  `&mut` prop rejects an Option model. ECML components declare `Option<T>` props
  under the same rules (see "Components").

## Rust widgets (x- tags)

Rust widgets are ECML's escape hatch: any component ECML has no adapter for yet,
or the application's own egui code, can be registered as a widget and drawn from
a template with an `x-` prefixed tag.

```rust
View::<State>::builder()
    // A leaf widget returns the Response it drew
    .widget("chart", |w| w
        .prop::<f32>("max")
        .prop::<Option<String>>("title")
        .show(|ui, cx| {
            let max = cx.prop::<f32>("max");
            let title = cx.prop::<Option<String>>("title");
            my_chart(ui, &cx.state().points, max, title.as_deref())
        }))
    // A container declares slots; Rust decides where the ECML content goes
    .widget("panel", |w| w
        .slots(["default", "header"])
        .show(|ui, cx| {
            egui::Frame::group(ui.style())
                .show(ui, |ui| {
                    cx.slot("header", ui);
                    ui.separator();
                    cx.slot("default", ui);
                })
                .response
        }))
    // Changing state: copy, edit, then submit with cx.update
    .widget("volume", |w| w.show(|ui, cx| {
        let mut volume = cx.state().volume;
        let response = ui.add(egui::Slider::new(&mut volume, 0.0..=1.0));
        if response.changed() {
            cx.update(move |s| s.volume = volume);
        }
        response
    }))
    // A row widget: cx.row() is the row's data and cx.key() its key, as in the row .on()
    .list("todos", read, find, key, |rows| rows
        .widget("avatar", |w| w.show(|ui, cx| avatar(ui, &cx.row().owner))))
```

```html
<tooltip text="Click to expand">
    <x-chart id="chart" :max="limit" title="Sales"
             @click="open_detail" @secondary_click="open_menu" />
</tooltip>

<x-panel :disabled="busy">
    <template #header><text>Settings</text></template>
    <switch e-model="dark" />
</x-panel>

<layout e-for="todo in todos" main_dir="left_to_right">
    <x-todo.avatar />
    <text>{{ todo.title }}</text>
</layout>
```

### Naming

- The tag is `x-<name>`, where the name is the registered name (snake_case, as in
  `x-line_chart`); a row widget is `x-<alias>.<name>`, as in
  `@click="todo.remove"`. `x-` is a prefix, not part of the name.
- Built-in tags contain no `-`. Import names may contain `-` today, so a new rule
  makes an import name starting with `x-` a load error; the `x-` prefix then
  belongs to Rust widgets alone and cannot collide with a built-in or a
  component. The parser must accept `.` in tag names (today only attribute names
  allow it).
- Names are unique within a scope (the root, the rows of one list, or one
  package); a duplicate registration fails in `build`.

### Rust registration

- `.widget(name, |w| w ... .show(f))`: `w` is a declaration builder.
  `.prop::<T>(name)`, `.model::<T>(name)`, `.handler::<H>(name)` and `.slots([...])`
  declare the interface and `.show(f)` supplies the drawing function, returning
  the finished declaration. Without props or slots, write `|w| w.show(f)`.
  - `.prop::<T>` is a value, an ECML component's `T`.
  - `.model::<T>` is a writable path, an ECML component's `&mut T`: `T` is a
    String, bool or number, never an `Option`.
  - `.handler::<H>` is the caller's handler: `H` is `fn()` or `Option<fn()>`, as
    in an ECML component's `define Props`. A tag must pass a `fn()` and may leave
    out an `Option<fn()>` or pass it `none`; a component's `Option<fn()>` prop
    passes through, set or not.

  Model and handler props let a widget change the caller's data without knowing
  the state type, which a package's widgets need (see "Packages").
- `f: Fn(&mut egui::Ui, &mut Cx<S>) -> egui::Response`. It is `Fn` rather than
  `FnMut`, so one widget may nest inside its own slot; use `Cell`/`RefCell` or egui
  memory for inner mutable state. `Cx` provides:
  - `state() -> &S`: reads state. Inside loops the lists' iterators borrow the
    state, so it is read-only everywhere.
  - `update(impl FnOnce(&mut S) + 'static)`: changes state. Changes are queued
    and run with the event handlers after the traversal, in tree order, only in
    each frame's first pass, so a multi-pass frame never repeats them.
  - `prop::<T>(name) -> T`: the value the template passed, for a value or model
    prop. `T` must match the declaration exactly (compared by `TypeId`); an
    undeclared name or a wrong type is a bug in the Rust code and panics, naming
    the declared type.
  - `set::<T>(name, value)`: writes a model prop, as an `e-model` control writes
    its binding: at once outside loops, buffered until the loop ends inside one,
    and only in each frame's first pass.
  - `call(name)`: runs a handler prop, like `@click`: after the traversal, in tree
    order, only in each frame's first pass. An unset `Option<fn()>` runs nothing.
  - `has_handler(name) -> bool`: whether the tag passed a handler; always true for
    a `fn()`. A widget leaves out work only the handler needs.
  - `slot(name, ui) -> egui::Response`: draws the content the caller filled in,
    inside `ui`; an unfilled slot draws nothing and returns an empty Response.
  - `has_slot(name) -> bool`: whether the caller filled the slot, so the widget
    can leave out the room around an empty one. A component's `<slot>` passed on
    to the widget counts as filled only if the component's own caller filled it,
    and content under `e-if` only while its branch for the current values draws
    something. Undeclared names panic, as in `slot`.
  - `invalid() -> bool`: true while the widget is the control of a
    `<field validate="...">` that shows its error, like the `invalid` that
    `FormField::show` passes to its closure; false otherwise. Controls in its slots
    do not inherit it.
  - `id() -> egui::Id`: an id for the tag, the same every frame, unique within
    the View and per row inside `e-for`, for egui state the widget keeps (a drag
    source, a popup). It is derived from the element's ECML identity but differs
    from the id of the `Ui` the widget is drawn in.
- A row widget's drawing function receives a `RowCx<S, T, K>`, which works as a
  `Cx<S>` and adds `row() -> &T` (the row's data) and `key() -> &K` (the same key
  path the row `.on()` receives).
- The borrow returned by `state()` cannot coexist with `slot()`, which the borrow
  checker enforces.
- A prop type `T` is one of the existing value types or its `Option` (see
  "Optional values and none"). It may also be `egui::Color32` or its `Option`: like a
  component's `Color32` prop, it takes a `$theme` color path, the caller's `Color32` prop
  and `cond ? a : b`, and reads as the color in the theme `ui` draws with. Rust bindings
  cannot return colors, so a `model` cannot be one. Scales and variants cannot be props;
  a widget that needs them reads `egui_component::theme::current(ui)` itself. An `Option<bool>` prop takes
  a condition (`Some` of it), `none`, or an `Option<bool>` name as it is.

### Template attributes

- Common: `id`, `visible`/`:visible`, and the `e-if`, `e-else-if`, `e-else` and
  `e-for` directives.
- `disabled`/`:disabled` wraps the whole widget in `ui.add_enabled_ui`, so slot
  content is disabled with it.
- A wrapping `<tooltip>` gives `Tooltip::new` the returned Response (see
  Tooltips).
- Events: `@click`, `@double_click` and `@secondary_click` map to the returned
  Response's `clicked()`, `double_clicked()` and `secondary_clicked()`, named
  after egui. Handlers take no arguments, may be root or row handlers, and run
  like every other event: after the traversal, in tree order, only in each
  frame's first pass.
- Props: `name="..."` is a constant and `:name="..."` an expression, with the
  grammar and type checks of "Dynamic styling"; optional props accept `none`. A
  missing required prop or an undeclared prop is a load error. Constants of
  String props support `{{ }}` interpolation. Model and handler props are always
  written `:name="..."` with a name, as on an ECML component: a writable binding,
  row binding or `&mut` prop, or a handler, row handler or `fn()` prop.
- Slots follow the ECML component rules: direct children fill `default` and
  `<template #x>` fills `x`; only declared slots may be filled. A widget that
  declares no slots takes no children.
- `$contains_pointer.<id>`, `$contains_focus.<id>` and `View::response("<id>")`
  use the returned Response.

### Runtime semantics

- The drawing function receives the current `ui` at the element's position,
  without an extra layout around it, and egui decides its size, so the parent
  layout's direction and spacing apply to it as usual.
- Identity: like every element, the widget is drawn in a Ui whose `scope_id` is
  its ECML identity (explicit id or structural path, plus the row key in loops),
  so when one widget appears in many rows, the state it keeps in egui memory stays
  separate per row.
- egui may run the drawing function several times in a multi-pass frame, but it
  only reads state, and `cx.update` queues only in the first pass, so "at most
  one commit per frame" still holds. Changes apply after the traversal: later
  elements in the same frame still read the old value, and the next frame shows
  the new one (a change requests a repaint).
- Slot content is compiled in the caller's frame, with the caller's names,
  aliases, ids and loop depth; its `e-model` writes and handlers follow the usual
  ECML contract. Each slot is drawn at most once per frame to keep ids unique;
  drawing a slot twice or drawing an undeclared slot is a bug in the Rust code and
  panics.
- Hot reload replaces only the template tree; registered widgets and their
  closures are kept.

## Packages

A package is ECML components published in a crate of their own, with the Rust
widgets they use. Applications mix packages from several crates with their own
files, as React and Vue applications mix npm packages. Package crates are named
`egcpkg_<name>` (`egcpkg_dnd`) so they are easy to find; `egcpkg_dnd` in this
repository is the reference package, and `e2e/ecml_packages` tests packages
across crates.

```rust
// In the package crate: its .ecml files live in ecml/.
struct Dnd;

#[ecml::widgets(dir = "ecml", depends = other_package::package())] // its files may import other_package/...
impl Dnd {
    #[widget(slots("default"), handlers(on_drop: fn()))]
    fn droppable(
        ui: &mut Ui,
        cx: &mut Cx<impl Any>, // it does not know the application's state
        #[model] _dropped: String,
        group: String,
    ) -> Response { /* ... */ }
}

pub fn package<S: 'static>() -> Package<S> {
    Dnd::package()
}

// In the application.
View::<State>::builder()
    .package(egcpkg_dnd::package())
    .load(ecml::source!("ui/board.ecml"))
```

```html
import Draggable from "egcpkg_dnd/draggable.ecml"
```

- `#[ecml::widgets]` goes on the `impl` of a type that only names the package, and adds a
  `package()` to it: `ecml::package!(dir)` with the block's `#[widget]` functions,
  `depends = ...` and `enum_type = ...`, which are `Package`'s own methods. The functions
  are those of "Deriving registrations", except that their `Cx` is of any state, as
  `Cx<impl Any>` or `fn name<S: 'static>(.., cx: &mut Cx<S>, ..)`. No other mark, row
  widget or view option has a meaning in a package. A package whose files are not a folder
  of its crate is made by hand, from `Package::inline` or `Package::dir`.
- Resolution: Cargo already finds, versions and builds the crate, and
  `.package(...)` hands its files to the View, so the runtime never searches the
  disk. An import path that does not start with `./` or `../` is
  `package/path`: the first segment is a package name, and the rest a path inside
  it. Error names show package files as `package/path`.
- Names: a package is named after its crate's `CARGO_CRATE_NAME`, the spelling
  `use` takes (`egcpkg_dnd`, even when the crate is published as `egcpkg-dnd`).
- Versions: a package has the minor version of the `egui_component` it is built for,
  0.8.x for 0.8.x, so its version tells which `egui_component` and egui it works with.
  The patch number is the package's own, for fixes at any time; breaking changes wait
  for the next minor version. This repository's packages go further and always have
  exactly the main crate's version.
- Scope: a package's files see their own props, the package's own widgets, its
  dependencies' files and `$theme`; never the application's bindings, handlers,
  validators, lists, enums or widgets, which an unknown-name error points out. Callers
  pass data in as props, validators included (`Validator` props, so a package's
  inputs take part in the application's forms), so a package works in any
  application, and its widgets
  are generic over the state type and reach the caller through model and handler
  props. Widget names are per package, so two packages, or a package and the
  application, may each register `x-droppable`.
- Visibility: the application's files import the packages it registers;
  a package's files import their own files (relative paths may not leave the
  package) and the packages it `.depends` on, as Rust code `use`s only declared
  dependencies.
- Dependencies come with their package. The View flattens them, keeping one copy
  of each name: the same files, widget names and dependencies are the same
  package; anything else is a load error, which usually means Cargo builds two
  versions of it. Registering one package twice is an error.
- Not in v1: packages registering bindings, handlers, validators or lists (they
  depend on the state type), and package component props of type `Row<list>` or
  `List<list>` (they name the application's lists). Generic row props can come
  later.

## Markdown

With the `markdown` feature, `Builder::load_markdown(source)` loads a `.md` file as
the root instead of an `.ecml` file, and `Builder::markdown_element(kind, source)`
maps a kind of Markdown element (`markdown::ElementKind`) to an ECML component for
it. The contracts are in
[Contributing to Markdown](MARKDOWN_DESIGN.md), layer 2; in short:

```rust
View::<State>::builder()
    .bind("count", |s| s.count)
    .markdown_element(markdown::ElementKind::Heading, ecml::source!("docs/heading.ecml"))
    .load_markdown(ecml::source!("docs/page.md"))
```

- The document is one root file: its ECML elements, previews and imported
  components use the builder's names and share one id space, so two elements
  anywhere in it may not take the same `id`. The document itself is drawn by
  `markdown`, with its `MarkdownStyle::builder().build(ui)`.
- ECML elements are found by a scan before Markdown parses the file. Each is
  replaced by a comment of the same lines, so Markdown's lines and ECML's line and
  column stay those of the file; errors from either point into it.
- A mapped component is registered like an anonymous package with the
  application's packages as dependencies: it sees its props, `$theme` and what it
  imports (such as `egui_component/markdown.ecml` and `Alert`), not the
  application's names, and its own import paths resolve next to it. Its props are
  checked against the element's when the builder loads, before any document uses
  them. Instances are created per element at compile time and count toward the
  instance limit; the content goes to the default slot as an internal node that
  draws that block's children with a Markdown pass of its own.
- Hot reload covers the `.md` file, its imports, its `file=` files and the mapped
  components; `View::replace` replaces the `.md` text.
- An application reads the document through the View, so it follows reloads:
  `View::markdown()` is the compiled root's `Doc` (headings for an outline, front
  matter for a title), `View::clicked_link()` the link clicked on the last show in
  any Markdown the View draws (the root, mapped content and `<markdown>`), and
  `View::scroll_to_heading` sends `markdown::scroll_to_heading` to the root's id.
  `Builder::markdown_options` is passed to every Markdown draw; with
  `open_urls: None` the application routes links itself.

### The markdown element

`<markdown>` draws Markdown written in a template, with `markdown`'s
`MarkdownStyle::builder().build(ui)`:

```html
<markdown>{{ m.text }}</markdown>
<markdown>
  ## Shortcuts

  Press `Ctrl` + `S` to save {{ name }}.
</markdown>
```

- Its content is raw text up to `</markdown>`, so `<`, `&` and comments are
  Markdown's. The indent every nonblank line shares and blank lines at either end
  go, as with `indoc!`.
- `{{ }}` interpolates, and the values are Markdown: `{{ m.text }}` draws a
  message's Markdown, not its source. `\{{` and `e-pre` escape as in text.
- Content without interpolation is parsed when the template loads; its errors (a
  `file=` code block, which `<markdown>` does not show, or a bad front matter)
  point into the template. Content with interpolation is parsed again only when
  the text it makes changes, and if it cannot be parsed it shows as plain text.
- HTML inside is not ECML, but the elements `markdown_element` maps are drawn by
  their components, as in a `.md` root, whether the content is written or
  interpolated. Mappings are loaded and checked for every root the builder loads.
- The content is only known while drawing, so each `<markdown>` compiles one
  instance of each mapped component, counted toward the instance limit, and draws it
  for every such element: its props read the element being drawn, and its default
  slot draws that element's content. Each element drawn gets an identity of its
  own, from its block, for the egui state inside.

## Extending ECML

For a new component/property, define its name, type, defaults, supported dynamic
bindings/events, scope, and identity implications. Add schema validation and a
renderer mapping to an existing component or native layout operation. A component's style fields go in its schema in `src/ecml/style.rs`, which the
compiler, the runtime and `style_attributes` share. Include a
positive test and a meaningful failure/behavior regression. Document new syntax
on the gallery's ECML page with an editable demo (a template in
`examples/gallery/src/ecml_demos/templates/` plus en/zh/ja copy), and update both
language versions of this design guide when contracts change. New syntax is
designed here first and moves to the gallery once implemented; runtime contracts
and invariants stay here. New ECML examples are only for complete application
scenarios and are named `ecml_*`.

Current adapters are layout, frame, template, slot, card, scroll_area,
virtual_list, separator, text, button, badge, icon_button, icon, avatar, link, progress,
segmented_control, select, navigation, slider, text_edit (single-line and multiline),
switch, checkbox, field, tooltip, form, dialog and drawer,
plus the `e-for`, `e-if`, `e-else-if` and `e-else` directives, imported
components and Rust widgets as `x-` tags. Events are `@click`, the text_edit
events, the text click events, and `@click`, `@double_click` and
`@secondary_click` on Rust widgets; the built-in handler `$close` closes a dialog
or drawer, and `$submit` and `$reset` submit or reset a form. Optional attributes take `none` and
read-only `Option` bindings. Other events,
Rust-computed style values, other `$theme` fields, nested state
paths, scoped slots, recursive components, more types/components, derive helpers, lazy models and browser hot reload are
future work, not accepted syntax. A derive helper must remain optional and
generate the same explicit registration model.

## Validation before submitting

Run from the repository root:

```sh
cargo fmt --all --check
cargo test --features ecml --lib
cargo check --features ecml --example ecml_hello_world
cargo check --release --features ecml --example ecml_hello_world
cargo test --features ecml --example ecml_todo_app
cargo check --features ecml --lib --target wasm32-unknown-unknown
```

Install the WASM target if needed. For UI changes, also run the example and check
that controls fit its default window, not just that responses exist. Preserve
regressions for multipass input/clicks, focus/cursor retention, isolated instances,
spacing inheritance and scope, invalid-template recovery, and idle file wakeup.
Also run `cargo test -p egui-component-gallery`, which checks every gallery ECML demo.
Update English and Chinese design documents together; keep contracts and
implementation details here, syntax reference and demos in the gallery, and
application setup in the user guide.
