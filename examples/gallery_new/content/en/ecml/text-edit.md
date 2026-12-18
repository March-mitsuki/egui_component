---
title: text_edit
description: A single or multiline text input bound to a String model.
---

<x-ecml of="text_edit" />

## Usage

`text_edit` edits a `String` model through `e-model` and accepts `size`, `variant` (subtle, `outline`, `flushed`), `color` (a color scale such as `$theme.colors.red`), `width`, `placeholder`, `disabled`, `read_only` and `is_invalid`. A read-only field can be focused, selected and copied but not edited, and fires no events.

`is_invalid` draws the red invalid border, as on select, and tells screen readers the value is invalid. `input_type="password"` hides the text and adds a show/hide toggle; `password_toggle_aria_label` localizes the toggle's screen-reader name (default "Show password"). `size`, `variant`, `color`, `disabled`, `read_only`, `is_invalid` and `input_type` also work with a colon.

Placeholders and the toggle name support interpolation. Without a `width`, a `text_edit` uses the available `width`. It also supports `@submit`, `@cancel`, `@blur` and autofocus; see Events below.

Add `multiline` for a multi-line field: rows sets the rows shown at least (default 4) and `max_rows` how far it grows before scrolling inside (default 5, `none` for no limit); `input_type` and `@submit` are single-line only. `aria_label` names the field for screen readers when no `visible` label does; a `placeholder` is not a name, since it disappears once there is text.

Give editable controls an explicit `id` so focus and cursor survive template edits.

## Events

A focused `text_edit` fires one event whenever it loses focus: `@submit` for Enter, `@cancel` for Escape, and `@blur` for anything else, such as a click elsewhere or Tab. If the specific handler is not registered, `@blur` fires instead, so `@submit="save"` `@blur="save"` saves exactly once.

Handlers take no arguments and may be row handlers such as `todo.save`; they run after drawing, once per frame, and see the text typed in the same frame. A field with `@submit` keeps focus after Enter so the next entry can be typed straight away. `autofocus="true"` focuses a field when it appears: on the first show, when its `e-if` branch is chosen, or when its row is added.

Disabled fields fire no events. A `multiline` field takes no `@submit`, since Enter starts a new line; Escape still fires `@cancel`.

<x-ecml of="text_events" />

<x-attrs of="text_edit" />
