---
title: slider
description: Picks a number from a range by dragging.
---

<x-ecml of="slider" />

## Usage

`slider` edits an `f32` model through `e-model` with the Rust slider component. min and max are required and form its range, like egui's `Slider::new`; they are `f32`, so write `0.0` rather than 0. `step` is the distance between the values that dragging and the arrow keys can pick, `width` sets its `width`, and `disabled` and `aria_label` work as on other controls.

A slider fires no events: like switch, it only writes its model, so show the value with text interpolation. A constant max that is not greater than min is a load error; a bound range like that is reported while drawing, and the slider stops responding.

<x-attrs of="slider" />
