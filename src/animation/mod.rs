//! Animation: springs that follow a target, and a clock for what plays by itself.
//!
//! A [`Spring`] moves a value toward a target the way a weight on a spring would: it
//! keeps its speed when the target changes on the way, and can overshoot a little. It
//! is solved exactly rather than stepped, so it moves the same at any frame rate.
//!
//! [`animate`] and its siblings keep the state in egui's memory, like
//! `Context::animate_value_with_time`:
//!
//! ```
//! # egui::__run_test_ui(|ui| {
//! use egui_component::animation::{self, Spring};
//!
//! let open = true;
//! let target = if open { 200.0 } else { 0.0 };
//! let height = animation::animate(ui.ctx(), ui.id().with("panel"), target, Spring::SNAPPY);
//! # let _ = height;
//! # });
//! ```
//!
//! [`set`] and its siblings put such a value somewhere without moving it there, as where a
//! drag let go of it.
//!
//! [`SpringState`] is the same motion without egui, to keep in your own state.
//!
//! [`clock`] counts the seconds an animation has played. It loops, plays once, ends with
//! its turn or pauses; [`set_clock`] starts it over. What is drawn then follows from the
//! time alone, through [`segment`], [`keyframes`] and [`Spring::at`]:
//!
//! ```
//! # egui::__run_test_ui(|ui| {
//! use egui_component::animation::{self, Run, Spring};
//!
//! let time = animation::clock(ui.ctx(), ui.id().with("intro"), Run::Until(1.0));
//! for i in 0..3 {
//!     // Each a tenth of a second after the one before.
//!     let shown = Spring::SMOOTH.at(time - f64::from(i) * 0.1);
//!     # let _ = shown;
//! }
//! # });
//! ```
//!
//! [`vector`](crate::vector) draws paths with such values.

mod clock;
mod curve;
mod spring;

pub(crate) use clock::clock_in_view;
pub use clock::{Clock, Run, clock, set_clock};
pub use curve::{Interpolate, keyframes, segment};
pub use egui::emath::easing::Easing;
pub use spring::{Spring, SpringState};

use egui::{Context, Id, Pos2, Rect, Vec2};

/// Moves toward `target` with `spring`, and returns where the value is this frame.
///
/// The value starts at the first target it is given, without moving. Each frame it
/// moves by the time since its last call, so several calls in one frame move it once.
/// Until it comes to rest it asks egui to draw again.
pub fn animate(ctx: &Context, id: Id, target: f32, spring: Spring) -> f32 {
    animate_n(ctx, id, [target], spring)[0]
}

/// [`animate`] for a point.
pub fn animate_pos2(ctx: &Context, id: Id, target: Pos2, spring: Spring) -> Pos2 {
    let [x, y] = animate_n(ctx, id, [target.x, target.y], spring);
    Pos2::new(x, y)
}

/// [`animate`] for a vector.
pub fn animate_vec2(ctx: &Context, id: Id, target: Vec2, spring: Spring) -> Vec2 {
    let [x, y] = animate_n(ctx, id, [target.x, target.y], spring);
    Vec2::new(x, y)
}

/// [`animate`] for a rectangle: its corners move each on its own spring.
pub fn animate_rect(ctx: &Context, id: Id, target: Rect, spring: Spring) -> Rect {
    let [left, top, right, bottom] = animate_n(
        ctx,
        id,
        [target.min.x, target.min.y, target.max.x, target.max.y],
        spring,
    );
    Rect::from_min_max(Pos2::new(left, top), Pos2::new(right, bottom))
}

/// Puts the value of [`animate`] at `value`, at rest: the next `animate` moves it from there.
///
/// Use it while something else moves the value, such as the pointer dragging it.
pub fn set(ctx: &Context, id: Id, value: f32) {
    set_n(ctx, id, [value]);
}

/// [`set`] for a point, moved by [`animate_pos2`].
pub fn set_pos2(ctx: &Context, id: Id, value: Pos2) {
    set_n(ctx, id, [value.x, value.y]);
}

/// [`set`] for a vector, moved by [`animate_vec2`].
pub fn set_vec2(ctx: &Context, id: Id, value: Vec2) {
    set_n(ctx, id, [value.x, value.y]);
}

/// [`set`] for a rectangle, moved by [`animate_rect`].
pub fn set_rect(ctx: &Context, id: Id, value: Rect) {
    set_n(
        ctx,
        id,
        [value.min.x, value.min.y, value.max.x, value.max.y],
    );
}

/// What [`animate_n`] keeps between frames.
#[derive(Clone, Copy)]
struct Animated<const N: usize> {
    states: [SpringState; N],
    time: f64,
    /// Where the values are going, and how far that was when it last changed.
    target: [f32; N],
    travel: [f32; N],
}

impl<const N: usize> Animated<N> {
    fn at_rest(values: [f32; N], time: f64) -> Self {
        Self {
            states: values.map(SpringState::new),
            time,
            target: values,
            travel: [0.0; N],
        }
    }
}

fn memory_id(id: Id) -> Id {
    id.with("egui_component_spring")
}

fn set_n<const N: usize>(ctx: &Context, id: Id, value: [f32; N]) {
    let time = ctx.input(|i| i.time);
    ctx.data_mut(|d| d.insert_temp(memory_id(id), Animated::at_rest(value, time)));
}

fn animate_n<const N: usize>(ctx: &Context, id: Id, target: [f32; N], spring: Spring) -> [f32; N] {
    let (time, predicted_dt) = ctx.input(|i| (i.time, i.predicted_dt));
    let id = memory_id(id);
    let (values, moving) = ctx.data_mut(|d| {
        let animated = d.get_temp_mut_or_insert_with(id, || Animated::at_rest(target, time));
        let mut dt = (time - animated.time).max(0.0) as f32;
        // A value at rest asks for no repaints, so the time since its last call can be
        // long; it starts moving with a frame's worth instead of arriving at once.
        if animated.states.iter().all(|state| state.velocity == 0.0) {
            dt = dt.min(predicted_dt);
        }
        animated.time = time;
        for i in 0..N {
            if animated.target[i] != target[i] {
                animated.target[i] = target[i];
                animated.travel[i] = (animated.states[i].value - target[i]).abs();
            }
        }
        let mut moving = false;
        for ((state, target), travel) in animated.states.iter_mut().zip(target).zip(animated.travel)
        {
            state.step(spring, target, dt);
            if state.is_settled(target, travel) {
                *state = SpringState::new(target);
            } else {
                moving = true;
            }
        }
        (animated.states.map(|s| s.value), moving)
    });
    if moving {
        ctx.request_repaint();
    }
    values
}

#[cfg(test)]
mod tests;
