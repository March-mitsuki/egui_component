---
title: navigation
description: Sidebar and outline links, with the current one marked.
---

<x-ecml of="navigation" />

## Usage

`navigation` draws a list of navigation items with the Rust navigation component, as a navigation landmark that screen readers announce by its required `aria_label`. Each `<nav_item>` inside it is one full-width row, read as a link named by its text.

`e-model` takes a `String` model, as on [select](select.md). The current item is the one whose `value` equals the model, and clicking another item writes its value, so routing happens in the model's Rust setter. `current_kind` says how the current item is announced: `page` (the default) for a sidebar, `location` for a table of contents, or `step` for the steps of a process.

`<nav_item>` follows the same rules as [select's choices](select.md): `value` or `:value`, its text as the label, `e-for` and `e-if`, and `<template>` to group items; an item needs text. Section headings are not items: write a `<text>` heading and one `navigation` per section, all on the same model, as in the example.

<x-attrs of="navigation" />

<x-attrs of="nav_item" heading="Attributes of `<nav_item>`" />
