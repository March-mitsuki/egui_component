---
title: template
description: Groups elements without drawing anything of its own.
---

<x-ecml of="template" />

## Usage

`template` groups elements without creating a layout: its children are drawn straight into the parent, inheriting its direction and spacing, so a template inside a horizontal layout keeps its children in the row. Use it to apply `e-if`, `e-else-if`, `e-else` or `e-for` to several elements at once. It accepts only `id` and those directives, and no text.

A template may also be the root, letting a file draw several top-level elements. Directly inside a component's tag, `<template #name>` fills the component's slot called name (see slot). Unlike the HTML element, its content is always drawn. There is no <> shorthand.
