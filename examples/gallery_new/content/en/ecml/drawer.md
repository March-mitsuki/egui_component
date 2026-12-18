---
title: drawer
description: A panel that slides in from an edge of the window.
---

<x-ecml of="drawer" />

## Usage

`drawer` slides a panel in from the side with the Rust drawer component, and closes with an animation. It works like dialog: `e-model` opens it and every close request writes `false`, title or a #header with `aria_label` names it, its children are the body, which scrolls, and `<template #footer>` stays at the bottom.

`$close`, `close_on_escape`, `close_on_backdrop`, `close_aria_label`, `backdrop_color` and frame.* work as on dialog. side is left or right (default), `width` sets the panel's `width`, and `animation_duration` its slide in seconds (`0.0` turns it off).

<x-attrs of="drawer" />
