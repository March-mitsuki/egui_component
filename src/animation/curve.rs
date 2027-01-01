use std::ops::RangeInclusive;

use egui::{Color32, Pos2, Rect, Vec2, emath::easing::Easing};

/// How far `time` is through `range`, from 0 before it to 1 after it, eased by `easing`.
///
/// Cut one [`clock`](super::clock) into stretches for the steps of an animation, or shift
/// the stretch for each of several things to start them one after the other.
///
/// ```
/// use egui::emath::easing::Easing;
/// use egui_component::animation::segment;
///
/// let time = 0.5;
/// for i in 0..3 {
///     let start = f64::from(i) * 0.1;
///     let shown = segment(time, start..=start + 0.4, Easing::CubicOut);
///     assert!(shown > 0.0);
/// }
/// ```
pub fn segment(time: f64, range: RangeInclusive<f64>, easing: Easing) -> f32 {
    let (start, end) = (*range.start(), *range.end());
    // The ends are exact, whatever the curve gives there.
    if time >= end {
        1.0
    } else if time > start {
        easing.apply(((time - start) / (end - start)) as f32)
    } else {
        0.0
    }
}

/// A value [`keyframes`] can blend.
pub trait Interpolate: Copy {
    /// `self` at `t` 0, `other` at 1.
    fn interpolate(self, other: Self, t: f32) -> Self;
}

impl Interpolate for f32 {
    fn interpolate(self, other: Self, t: f32) -> Self {
        egui::lerp(self..=other, t)
    }
}

impl Interpolate for Pos2 {
    fn interpolate(self, other: Self, t: f32) -> Self {
        self.lerp(other, t)
    }
}

impl Interpolate for Vec2 {
    fn interpolate(self, other: Self, t: f32) -> Self {
        self + (other - self) * t
    }
}

impl Interpolate for Rect {
    fn interpolate(self, other: Self, t: f32) -> Self {
        self.lerp_towards(&other, t)
    }
}

impl Interpolate for Color32 {
    fn interpolate(self, other: Self, t: f32) -> Self {
        self.lerp_to_gamma(other, t)
    }
}

/// The value at `at` between `stops`, each a position and the value there.
///
/// Before the first stop it is the first value, after the last one the last. The position
/// can be anything: a time, how far something was dragged, a scroll offset.
///
/// ```
/// use egui_component::animation::keyframes;
///
/// let dragged = 50.0;
/// let opacity = keyframes(dragged, &[(-100.0, 0.0), (0.0, 1.0), (100.0, 0.0)]);
/// assert_eq!(opacity, 0.5);
/// ```
///
/// # Panics
/// If `stops` is empty. Their positions have to ascend.
pub fn keyframes<T: Interpolate>(at: f32, stops: &[(f32, T)]) -> T {
    let (first, last) = match stops {
        [] => panic!("keyframes needs at least one stop"),
        [first, .., last] => (first, last),
        [only] => return only.1,
    };
    debug_assert!(
        stops.is_sorted_by(|a, b| a.0 <= b.0),
        "the positions of keyframes have to ascend"
    );
    if at.is_nan() || at <= first.0 {
        return first.1;
    }
    if at >= last.0 {
        return last.1;
    }
    let next = stops.partition_point(|stop| stop.0 <= at);
    let ((from, a), (to, b)) = (stops[next - 1], stops[next]);
    a.interpolate(b, (at - from) / (to - from))
}
