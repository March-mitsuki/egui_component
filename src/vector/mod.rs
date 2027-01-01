//! Paths that move: drawing a line on, turning one shape into another, sending something
//! along a track, or moving the parts of an SVG file.
//!
//! Nothing here knows about time. A [`Path`] is a value, and [`Path::trim`],
//! [`Path::transform`], [`Path::point_at`] and [`Morph::at`] give another from a plain
//! number. That number can come from a clock or a spring of [`animation`](crate::animation),
//! or from a slider, a download or a scroll offset.
//!
//! [`VectorCanvas`] draws the result, in its own coordinates and with smooth edges at any
//! size, including what egui's painter cannot: shapes that are not convex, and clipping to
//! a path.
//!
//! ```
//! use egui_component::{animation::{self, Run}, vector::{Path, VectorCanvas, VectorStroke, LineCap}};
//! use std::sync::LazyLock;
//!
//! static CHECK: LazyLock<Path> = LazyLock::new(|| Path::parse("M20 6 9 17l-5-5").unwrap());
//!
//! # egui::__run_test_ui(|ui| {
//! let view_box = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(24.0, 24.0));
//! let drawn = animation::clock(ui.ctx(), ui.id().with("check"), Run::Until(1.0)) as f32;
//! let color = ui.visuals().text_color();
//! VectorCanvas::new(view_box).show(ui, |p| {
//!     let stroke = VectorStroke::new(2.0, color).cap(LineCap::Round);
//!     p.stroke(&CHECK.trim(0.0..drawn), stroke);
//! });
//! # });
//! ```
//!
//! [`VectorImage`] reads an SVG file, including the icons of [`icon`](crate::icon), into
//! parts to draw this way.

mod canvas;
mod image;
mod morph;
mod paint;
mod path;
mod render;
mod transform;

pub use canvas::{VectorCanvas, VectorCanvasOutput, VectorPainter};
pub use image::{VectorImage, VectorImageError, VectorPart};
pub use morph::Morph;
pub use paint::{
    Brush, FillRule, Gradient, GradientSpread, LineCap, LineJoin, VectorFill, VectorStroke,
};
pub use path::{Path, PathBuilder, PathError, PathPoint};
pub use transform::Transform;

use egui::Pos2;
use vello_cpu::kurbo::Point;

fn point(pos: Pos2) -> Point {
    Point::new(f64::from(pos.x), f64::from(pos.y))
}

fn pos2(point: Point) -> Pos2 {
    Pos2::new(point.x as f32, point.y as f32)
}

#[cfg(test)]
mod tests;
