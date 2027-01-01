use egui::{Color32, Pos2};

use super::Transform;

/// What a shape is painted with: one color or a [`Gradient`].
#[derive(Clone, Debug, PartialEq)]
pub enum Brush {
    Solid(Color32),
    Gradient(Gradient),
}

impl From<Color32> for Brush {
    fn from(color: Color32) -> Self {
        Self::Solid(color)
    }
}

impl From<Gradient> for Brush {
    fn from(gradient: Gradient) -> Self {
        Self::Gradient(gradient)
    }
}

impl Brush {
    pub(super) fn transform(&mut self, transform: Transform) {
        if let Self::Gradient(gradient) = self {
            gradient.transform = transform * gradient.transform;
        }
    }
}

/// Colors that run into each other, in the coordinates of the shapes painted with it.
///
/// ```
/// use egui::{Color32, pos2};
/// use egui_component::vector::Gradient;
///
/// let sky = Gradient::linear(
///     pos2(0.0, 0.0),
///     pos2(0.0, 100.0),
///     [(0.0, Color32::BLUE), (1.0, Color32::WHITE)],
/// );
/// # let _ = sky;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Gradient {
    pub(super) shape: GradientShape,
    pub(super) stops: Vec<(f32, Color32)>,
    pub(super) spread: GradientSpread,
    pub(super) transform: Transform,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum GradientShape {
    Linear {
        start: Pos2,
        end: Pos2,
    },
    Radial {
        center: Pos2,
        radius: f32,
        focus: Pos2,
        focus_radius: f32,
    },
}

/// What a [`Gradient`] paints past its ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GradientSpread {
    /// The color at the end.
    #[default]
    Pad,
    /// The gradient again from its start.
    Repeat,
    /// The gradient back and forth.
    Reflect,
}

impl Gradient {
    fn new(shape: GradientShape, stops: impl IntoIterator<Item = (f32, Color32)>) -> Self {
        Self {
            shape,
            stops: stops.into_iter().collect(),
            spread: GradientSpread::default(),
            transform: Transform::IDENTITY,
        }
    }

    /// From `start` to `end`. Each stop is a place between them, from 0 to 1, and the
    /// color there, in order.
    pub fn linear(start: Pos2, end: Pos2, stops: impl IntoIterator<Item = (f32, Color32)>) -> Self {
        Self::new(GradientShape::Linear { start, end }, stops)
    }

    /// From `center` out to `radius`.
    pub fn radial(
        center: Pos2,
        radius: f32,
        stops: impl IntoIterator<Item = (f32, Color32)>,
    ) -> Self {
        let shape = GradientShape::Radial {
            center,
            radius,
            focus: center,
            focus_radius: 0.0,
        };
        Self::new(shape, stops)
    }

    pub fn spread(mut self, spread: GradientSpread) -> Self {
        self.spread = spread;
        self
    }
}

/// Which parts of a path that crosses or contains itself are inside.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FillRule {
    /// Where the path goes around in one direction more often than in the other. A hole
    /// is drawn the other way around than the shape it is in.
    #[default]
    NonZero,
    /// Where the path goes around an odd number of times, in either direction.
    EvenOdd,
}

/// How the inside of a path is painted. A color or a [`Gradient`] turns into one.
#[derive(Clone, Debug, PartialEq)]
pub struct VectorFill {
    pub brush: Brush,
    pub rule: FillRule,
}

impl VectorFill {
    pub fn new(brush: impl Into<Brush>) -> Self {
        Self {
            brush: brush.into(),
            rule: FillRule::default(),
        }
    }

    pub fn rule(mut self, rule: FillRule) -> Self {
        self.rule = rule;
        self
    }
}

impl<T: Into<Brush>> From<T> for VectorFill {
    fn from(brush: T) -> Self {
        Self::new(brush)
    }
}

/// How a line ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineCap {
    /// Right at its end.
    #[default]
    Butt,
    /// With half a circle past its end.
    Round,
    /// With half a square past its end.
    Square,
}

/// How a line turns a corner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineJoin {
    /// To a point, unless that would reach further than [`VectorStroke::miter_limit`].
    #[default]
    Miter,
    Round,
    /// Cut off.
    Bevel,
}

/// How a line is drawn. An `egui::Stroke` turns into one, with SVG's defaults for the rest.
#[derive(Clone, Debug, PartialEq)]
pub struct VectorStroke {
    pub width: f32,
    pub brush: Brush,
    pub cap: LineCap,
    pub join: LineJoin,
    /// How far a [`LineJoin::Miter`] corner may reach, in half widths of the line.
    pub miter_limit: f32,
    /// The lengths of dashes and the gaps between them, in turn; empty for a solid line.
    /// To draw only a part of a path use [`Path::trim`](super::Path::trim) instead.
    pub dashes: Vec<f32>,
    /// How far into `dashes` the line starts. Change it to have them move along.
    pub dash_offset: f32,
}

impl VectorStroke {
    pub fn new(width: f32, brush: impl Into<Brush>) -> Self {
        Self {
            width,
            brush: brush.into(),
            cap: LineCap::default(),
            join: LineJoin::default(),
            miter_limit: 4.0,
            dashes: vec![],
            dash_offset: 0.0,
        }
    }

    pub fn cap(mut self, cap: LineCap) -> Self {
        self.cap = cap;
        self
    }

    pub fn join(mut self, join: LineJoin) -> Self {
        self.join = join;
        self
    }

    /// Dashes and the gaps between them, in turn, starting `offset` into them.
    pub fn dashes(mut self, dashes: impl Into<Vec<f32>>, offset: f32) -> Self {
        self.dashes = dashes.into();
        self.dash_offset = offset;
        self
    }
}

impl From<egui::Stroke> for VectorStroke {
    fn from(stroke: egui::Stroke) -> Self {
        Self::new(stroke.width, stroke.color)
    }
}
