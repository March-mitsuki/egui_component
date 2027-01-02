use std::ops::Mul;

use egui::{Pos2, Vec2, emath::TSTransform};
use vello_cpu::kurbo::Affine;

use super::{point, pos2};

/// Moves, scales and turns what is drawn, in any combination.
///
/// egui's own `TSTransform` cannot turn. As there, `a * b` does `b` first, then `a`:
///
/// ```
/// use egui::{pos2, vec2};
/// use egui_component::vector::Transform;
///
/// // Turned around its own origin, then put in place.
/// let placed = Transform::translate(vec2(10.0, 0.0)) * Transform::rotate(std::f32::consts::PI);
/// assert!((placed * pos2(2.0, 0.0)).distance(pos2(8.0, 0.0)) < 1e-5);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform(pub(super) Affine);

impl Transform {
    /// Leaves everything as it is.
    pub const IDENTITY: Self = Self(Affine::IDENTITY);

    pub fn translate(by: Vec2) -> Self {
        Self(Affine::translate((f64::from(by.x), f64::from(by.y))))
    }

    /// Scales from the origin, by one factor or by one for each axis.
    pub fn scale(factor: impl Into<Vec2>) -> Self {
        let factor = factor.into();
        Self(Affine::scale_non_uniform(
            f64::from(factor.x),
            f64::from(factor.y),
        ))
    }

    /// Turns around the origin by `angle` radians, clockwise.
    pub fn rotate(angle: f32) -> Self {
        Self(Affine::rotate(f64::from(angle)))
    }

    /// Does this transform as if `center` were the origin: turning or scaling something
    /// around its middle.
    pub fn around(self, center: Pos2) -> Self {
        let center = center.to_vec2();
        Self::translate(center) * self * Self::translate(-center)
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl From<TSTransform> for Transform {
    fn from(transform: TSTransform) -> Self {
        Self::translate(transform.translation) * Self::scale(Vec2::splat(transform.scaling))
    }
}

impl Mul for Transform {
    type Output = Self;
    fn mul(self, first: Self) -> Self {
        Self(self.0 * first.0)
    }
}

impl Mul<Pos2> for Transform {
    type Output = Pos2;
    fn mul(self, pos: Pos2) -> Pos2 {
        pos2(self.0 * point(pos))
    }
}
