---
title: Dynamic styling
description: Attributes take constants or, with a colon, expressions chosen while drawing.
---

<x-ecml of="styling" />

## Usage

Styling attributes take a constant or, with a colon, an expression. A constant is a word, as in `variant="ghost"`, or a theme path, as in `color="$theme.colors.gray.l6"`.

`$theme` is reserved: its paths mirror the Rust `Theme` fields (`$theme.colors.<scale>.<foreground|l0..l9>`, `$theme.colors.<bg|fg>.<base|subtle|accent>`, and `$theme.colors.<scale>` where a whole scale is wanted; `$theme.text_size.<xxs..xl>` on `font.size` and `$theme.shadow.<popover|dialog>` on `shadow`) and are checked when the template compiles; nothing is reflected.

In a `:attribute`, words are quoted and the value can be chosen with `cond ? value : value`, where cond is a condition as in `e-if`: `true`, `false` or registered bools, optionally negated with `!`, joined with `&&` and `||`. Conditions chain, as in `:variant="a ? 'solid' : b ? 'surface' : 'ghost'"`, and the first `true` one wins. Bool attributes such as `:strikethrough` take a condition directly.

Numeric attributes such as `width`, `item_spacing.y` and `inner_margin` take a Rust literal of the egui field's type: `f32` fields need `8.0` rather than 8, and margins take `i8` integers such as 4 or `4_i8`, where a suffix must match.

With a colon they also take a binding of exactly that type, as in `:inner_margin.left="indent"` with indent registered as `i8`, so Rust computes a value and the template uses it. A binding outside the range egui allows, such as a negative `width`, is clamped and reported.

Text attributes (`hint_text`, `aria_label`, `password_toggle_aria_label`, and `font.family` on any tag with a font) take quoted text, interpolated as in a text element, as in `:hint_text="enabled ? 'Your name' : 'Typing is off'"`; write `\'` for a quote inside. There is no arithmetic, comparison or function call: compute in a Rust `bind` getter. A constant and its `:attribute` cannot be combined on one element.

Conditions may also be `$contains_pointer.<id>`: `true` while the pointer is over that element, as egui's `contains_pointer()`, so a child button still counts. It reads the element's area from the last frame, so an element may follow a later one, a frame late. The `id` must name one element here: one outside loops, or one in the same loop row.

`$contains_focus.<id>` is `true` while keyboard focus is on a control inside that element, like CSS `:focus-within`. Write `:visible="$contains_pointer.row || $contains_focus.row"` for a control shown on hover, so Tab reaches it too: focusing the row's first control shows it, and the next Tab lands on it.

Every element also takes `visible` or `:visible`: when `false` it keeps its space but is not drawn and does not respond, unlike `e-if`, which removes it. Hover-driven changes should not move the hovered element (use `visible` rather than `e-if`, and keep sizes fixed), or it can leave the pointer and flicker every frame.
