---
title: Animation
description: Spring animations that keep their speed when the target moves, the same at any frame rate.
---

Springs move a value toward a target the way a physical spring would: they ease in and out, may overshoot a little, and when the target changes on the way, they keep their speed instead of starting over. Components use them for the segmented control's indicator and the toasts' stacking.

<x-demo of="Component::Animation" />

## Animate a value

`animation::animate` works like egui's `Context::animate_value_with_time`: call it every frame with the target, and it returns the value for this frame. It keeps the position and speed in egui's memory under the id, and asks for repaints until the value comes to rest:

```rust
use egui_component::animation::{Spring, animate};

let x = animate(ui.ctx(), ui.scope_id().with("panel"), if open { 240.0 } else { 0.0 }, Spring::SNAPPY);
```

The first call starts at its target, so nothing moves when a view first appears. `animate_pos2`, `animate_vec2` and `animate_rect` do the same for points, vectors and rectangles.

`animation::set` puts such a value somewhere at once, at rest, and the next `animate` moves it from there. Use it while something else moves the value, such as the pointer dragging it: let go, it glides to its target from where it was. `set_pos2`, `set_vec2` and `set_rect` match the functions above.

## Springs

A `Spring` is its stiffness, damping and mass. Three presets cover most uses:

- `Spring::SMOOTH`: no overshoot.
- `Spring::SNAPPY`: a slight overshoot; the default for components.
- `Spring::BOUNCY`: a visible bounce.

`Spring::new(duration, bounce)` makes one from how long it takes to settle, in seconds, and a bounce from -1 to 1, as SwiftUI and Motion do.

## Keep the motion yourself

`SpringState` holds a value and its speed, for when the motion belongs in your own state rather than egui's memory. `step(spring, target, dt)` moves it by one frame, and `is_at_rest(target)` says when to stop repainting. The motion is solved exactly, not step by step, so it looks the same at 30 and at 144 frames per second.

## Play something once or in a loop

`animation::clock` counts the seconds something has played, and `Spring::at(time)`, `animation::segment` and `animation::keyframes` turn them into what to draw. [Path Animation](path-animation.md) shows them at work.
