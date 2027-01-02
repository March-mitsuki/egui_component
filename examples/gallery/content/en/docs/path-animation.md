---
title: Path Animation
description: Draw lines on, turn shapes into each other, send things along a track and move the parts of an SVG.
---

`egui_component::vector` draws SVG paths that move. It has three parts that know nothing of each other: a `Path` is a value, a number says how far along it is, and a `VectorCanvas` draws it. The number can come from a clock or a spring, or from a slider, a download or a scroll offset.

<x-demo of="Component::PathAnimation" />

## Draw a path

Read a path from the `d` of an SVG, or make one with `Path::line`, `polyline`, `polygon`, `rect`, `circle`, `ellipse` or, step by step, `Path::build`. Draw it on a `VectorCanvas`, in coordinates of its own:

```rust
use egui_component::vector::{LineCap, Path, VectorCanvas, VectorStroke};
use std::sync::LazyLock;

static CHECK: LazyLock<Path> = LazyLock::new(|| Path::parse("M20 6 9 17l-5-5").unwrap());

let view_box = Rect::from_min_size(Pos2::ZERO, vec2(24.0, 24.0));
VectorCanvas::new(view_box).size(vec2(48.0, 48.0)).show(ui, |p| {
    p.stroke(&CHECK.trim(0.0..progress), VectorStroke::new(2.0, color).cap(LineCap::Round));
});
```

`trim` is the part of a path between two places along it, from 0 to 1. `0.0..t` draws a line on, `t..1.0` takes it away. A part of no length draws nothing, not even the dot of a round cap.

The painter also has `fill`, `rect_filled`, `with_clip`, `with_transform` and `with_opacity`. Colors can be a `Gradient`.

## Play an animation

In a canvas, `p.clock(run)` gives the seconds its animation has played. `Run::Until(1.2)` plays once, `Run::Forever` loops, `Run::ToMultipleOf(0.96)` ends with the turn it is in, and `Run::Paused` holds. `animation::set_clock(ctx, canvas.response.id, 0.0)` starts it over, and another time seeks.

For anything that is not on a canvas there is `animation::clock`, with an id of your own.

Everything that moves together shares one clock. `Spring::at(time)` and `animation::segment(time, 0.2..=0.6, Easing::CubicOut)` turn it into a number from 0 to 1, and each thing that starts later uses a later time:

<x-demo of="Component::PathAnimation" example="drawing" />

Run the clock for a spring to `Run::Until(spring.settle_time())`. After that nothing is drawn again until something changes.

## Follow a value

No clock is needed when a value is there already. Here it is how far the card was dragged. `animation::keyframes` blends numbers, colors, points and rectangles between as many stops as you like:

<x-demo of="Component::PathAnimation" example="drag" />

## Go around

On a closed path the range can go past the end, and runs on from the start without a gap:

<x-demo of="Component::PathAnimation" example="looping" />

## Turn one shape into another

Make a `Morph` of two paths once and keep it; `at(t)` is the shape in between. The paths need nothing in common. Corners stay sharp, and extra outlines and holes grow from a point:

<x-demo of="Component::PathAnimation" example="morph" />

To change the target on the way, start a new one from the shape of this frame: `Morph::new(&morph.at(t), &next)`. This one picks a new star each time a turn ends, with no callback:

<x-demo of="Component::PathAnimation" example="stars" />

## Move along a path

`point_at` gives a place along the path and the way it goes there. `show` returns `to_screen`, which puts any egui widget where something is in the drawing:

<x-demo of="Component::PathAnimation" example="track" />

egui cannot turn a widget, so draw what has to turn on the canvas.

## Use an SVG file

`VectorImage::parse` reads a whole file into its parts, each with its path, fill and stroke. `part("check")` finds one by its `id`. Icons embedded in your program work too: `VectorImage::try_from(lucide::SAILBOAT)`.

<x-demo of="Component::PathAnimation" example="lettering" />

`currentColor` is white, so that `.tint(color)` colors it. A file with something that is not a path, such as a picture, a mask or a filter, is an error rather than drawn wrong. Text is left out; turn it into paths first.

## Put it together

Three loading icons. Click one to stop it: it ends its turn, then goes back to rest. Each reads its clock with `Run::Paused` first, to see whether a turn is under way, and then runs it.

<x-demo of="Component::PathAnimation" example="loading" />

## What it costs

egui's painter fills only convex shapes and clips only to rectangles, so the canvas draws on the CPU into a texture, and again only when the drawing changed. Out of view it draws nothing, and a `p.clock` on `Run::Forever` asks for no frames, so the app can rest; its time goes on. `animation::clock` does not know where it is used: pass it `Run::Paused` when `ui.is_rect_visible(rect)` is false. Icons and illustrations are cheap. For something that fills the window and always moves, use egui's painter.
