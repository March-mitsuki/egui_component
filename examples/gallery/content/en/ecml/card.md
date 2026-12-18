---
title: card
description: A surface that groups related content.
---

<x-ecml of="card" />

## Usage

`card` wraps its children in the Rust card component's themed frame: the theme sets its padding, corner radius, background and border. `size` is `sm`, `md` (default) or `lg`, or with a colon an expression such as `:size="enabled ? 'lg' : 'sm'"`. A card stacks its children top-down; nest a layout for spacing or another direction.

Like a block element, a card in a vertical parent spans the available `width`, and in a row it fits its content. With an `id`, a card reports its response to `View::response` in Rust; its rect covers the whole card.

<x-attrs of="card" />
