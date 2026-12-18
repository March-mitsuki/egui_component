---
title: progress
description: A bar that shows how much of a task is done.
---

<x-ecml of="progress" />

## Usage

`progress` draws a bar with the Rust progress component. value is an `f32` from `0.0` to `1.0`, a literal or a binding; Rust computes the ratio. Without value the bar is indeterminate and animates. Like egui's ProgressBar it fills the available `width`; `width` caps it and `height` sets its thickness. `aria_label` names the bar for screen readers, which read it with the percentage.

<x-attrs of="progress" />
