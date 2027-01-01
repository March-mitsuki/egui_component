use std::{fmt, ops::Range};

use egui::{Color32, ImageSource, Pos2, Rect, Vec2};
use usvg::tiny_skia_path::PathSegment;
use vello_cpu::kurbo::{Affine, BezPath};

use super::{
    Brush, FillRule, Gradient, GradientSpread, LineCap, LineJoin, Path, Transform, VectorFill,
    VectorStroke, paint::GradientShape,
};

/// An SVG file as the paths in it, to draw each in its own way.
///
/// egui shows an SVG as a picture, which can only move as a whole. This keeps its parts
/// apart. Parse a file once, for example into a `static`:
///
/// ```
/// use egui_component::vector::VectorImage;
///
/// let image = VectorImage::parse(
///     r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor">
///         <circle id="ring" cx="12" cy="12" r="10"/>
///         <path id="check" d="m9 12 2 2 4-4"/>
///     </svg>"##,
/// )?;
/// let check = image.part("check").unwrap();
/// let half_drawn = check.trim(0.0..0.5);
/// # let _ = half_drawn;
/// # Ok::<(), egui_component::vector::VectorImageError>(())
/// ```
///
/// Every shape in the file, such as `<rect>` or `<circle>`, is a [`Path`] here, already
/// where its groups put it. `currentColor` is white, so that
/// [`VectorCanvas::tint`](super::VectorCanvas::tint) colors it. Parsing fails for files
/// with something these parts cannot hold: pictures, patterns, clip paths, masks, filters
/// and blend modes. Text is left out; turn it into paths in the editor it comes from.
///
/// An icon that is embedded in the program, as all of [`icon`](crate::icon) are, turns
/// into one with `VectorImage::try_from(icon)`.
#[derive(Clone, Debug, PartialEq)]
pub struct VectorImage {
    size: Vec2,
    parts: Vec<VectorPart>,
}

/// A path of a [`VectorImage`] with the way it is painted there. Draw it with
/// [`VectorPainter::draw`](super::VectorPainter::draw), as it is or changed.
#[derive(Clone, Debug, PartialEq)]
pub struct VectorPart {
    /// Its `id` in the file, often empty.
    pub id: String,
    pub path: Path,
    pub fill: Option<VectorFill>,
    pub stroke: Option<VectorStroke>,
    /// Whether the line is drawn first, with the fill over it.
    pub stroke_behind: bool,
}

impl VectorPart {
    /// Only a stretch of its path; see [`Path::trim`]. What is drawn of a filled part is
    /// the shape of that stretch, closed with a straight line.
    pub fn trim(&self, range: Range<f32>) -> Self {
        self.with_path(self.path.trim(range))
    }

    /// Moved, scaled or turned, with its gradients but not the width of its line. To scale
    /// that too use [`VectorPainter::with_transform`](super::VectorPainter::with_transform).
    pub fn transform(&self, transform: Transform) -> Self {
        let mut part = self.with_path(self.path.transform(transform));
        if let Some(fill) = &mut part.fill {
            fill.brush.transform(transform);
        }
        if let Some(stroke) = &mut part.stroke {
            stroke.brush.transform(transform);
        }
        part
    }

    /// Another shape painted the same way, such as one of a [`Morph`](super::Morph).
    pub fn with_path(&self, path: Path) -> Self {
        Self {
            path,
            ..self.clone()
        }
    }
}

impl VectorImage {
    /// Reads the text of an SVG file.
    pub fn parse(svg: impl AsRef<[u8]>) -> Result<Self, VectorImageError> {
        profiling::function_scope!();
        let options = usvg::Options {
            // Without this `currentColor` is black, which no tint can color.
            style_sheet: Some("svg { color: white }".to_owned()),
            ..Default::default()
        };
        let tree = usvg::Tree::from_data(svg.as_ref(), &options)
            .map_err(|error| VectorImageError::Invalid(error.to_string()))?;
        let mut parts = vec![];
        read_group(tree.root(), 1.0, &mut parts)?;
        Ok(Self {
            size: Vec2::new(tree.size().width(), tree.size().height()),
            parts,
        })
    }

    /// The width and height the file gives.
    pub fn size(&self) -> Vec2 {
        self.size
    }

    /// The coordinates its parts are in: from the origin to its size. Give it to
    /// [`VectorCanvas::new`](super::VectorCanvas::new).
    pub fn view_box(&self) -> Rect {
        Rect::from_min_size(Pos2::ZERO, self.size)
    }

    /// Its parts, the ones behind first.
    pub fn parts(&self) -> &[VectorPart] {
        &self.parts
    }

    /// The first part with this `id` in the file.
    pub fn part(&self, id: &str) -> Option<&VectorPart> {
        self.parts.iter().find(|part| part.id == id)
    }
}

impl TryFrom<&ImageSource<'_>> for VectorImage {
    type Error = VectorImageError;
    fn try_from(source: &ImageSource<'_>) -> Result<Self, VectorImageError> {
        match source {
            ImageSource::Bytes { bytes, .. } => Self::parse(bytes),
            _ => Err(VectorImageError::NotEmbedded),
        }
    }
}

impl TryFrom<ImageSource<'_>> for VectorImage {
    type Error = VectorImageError;
    fn try_from(source: ImageSource<'_>) -> Result<Self, VectorImageError> {
        Self::try_from(&source)
    }
}

/// Why a [`VectorImage`] cannot be read.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum VectorImageError {
    /// It is not a valid SVG file.
    Invalid(String),
    /// It has something in it that is not a path painted with colors.
    Unsupported(&'static str),
    /// The `ImageSource` is an address or a texture, not the bytes of a file.
    NotEmbedded,
}

impl fmt::Display for VectorImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(error) => write!(f, "invalid SVG: {error}"),
            Self::Unsupported(what) => write!(f, "a vector image cannot hold {what}"),
            Self::NotEmbedded => f.write_str("the image is not embedded as bytes"),
        }
    }
}

impl std::error::Error for VectorImageError {}

fn read_group(
    group: &usvg::Group,
    opacity: f32,
    parts: &mut Vec<VectorPart>,
) -> Result<(), VectorImageError> {
    let unsupported = if group.clip_path().is_some() {
        Some("a clip path")
    } else if group.mask().is_some() {
        Some("a mask")
    } else if !group.filters().is_empty() {
        Some("a filter")
    } else if group.blend_mode() != usvg::BlendMode::Normal {
        Some("a blend mode")
    } else {
        None
    };
    if let Some(what) = unsupported {
        return Err(VectorImageError::Unsupported(what));
    }
    let opacity = opacity * group.opacity().get();
    for node in group.children() {
        match node {
            usvg::Node::Group(group) => read_group(group, opacity, parts)?,
            usvg::Node::Path(path) if path.is_visible() => {
                parts.push(read_path(path, opacity)?);
            }
            usvg::Node::Path(_) | usvg::Node::Text(_) => {}
            usvg::Node::Image(_) => return Err(VectorImageError::Unsupported("a picture")),
        }
    }
    Ok(())
}

fn read_path(path: &usvg::Path, opacity: f32) -> Result<VectorPart, VectorImageError> {
    let mut bez = BezPath::new();
    let at = |p: usvg::tiny_skia_path::Point| (f64::from(p.x), f64::from(p.y));
    for segment in path.data().segments() {
        match segment {
            PathSegment::MoveTo(p) => bez.move_to(at(p)),
            PathSegment::LineTo(p) => bez.line_to(at(p)),
            PathSegment::QuadTo(p1, p) => bez.quad_to(at(p1), at(p)),
            PathSegment::CubicTo(p1, p2, p) => bez.curve_to(at(p1), at(p2), at(p)),
            PathSegment::Close => bez.close_path(),
        }
    }
    let placed = transform(path.abs_transform());
    let fill = path
        .fill()
        .map(|fill| {
            let mut brush = read_paint(fill.paint(), opacity * fill.opacity().get())?;
            brush.transform(placed);
            Ok(VectorFill {
                brush,
                rule: match fill.rule() {
                    usvg::FillRule::NonZero => FillRule::NonZero,
                    usvg::FillRule::EvenOdd => FillRule::EvenOdd,
                },
            })
        })
        .transpose()?;
    // A line has one width here, so one that its groups scale unevenly gets the average.
    let scale = placed.0.determinant().abs().sqrt() as f32;
    let stroke = path
        .stroke()
        .map(|stroke| {
            let mut brush = read_paint(stroke.paint(), opacity * stroke.opacity().get())?;
            brush.transform(placed);
            Ok(VectorStroke {
                width: stroke.width().get() * scale,
                brush,
                cap: match stroke.linecap() {
                    usvg::LineCap::Butt => LineCap::Butt,
                    usvg::LineCap::Round => LineCap::Round,
                    usvg::LineCap::Square => LineCap::Square,
                },
                join: match stroke.linejoin() {
                    usvg::LineJoin::Miter | usvg::LineJoin::MiterClip => LineJoin::Miter,
                    usvg::LineJoin::Round => LineJoin::Round,
                    usvg::LineJoin::Bevel => LineJoin::Bevel,
                },
                miter_limit: stroke.miterlimit().get(),
                dashes: stroke
                    .dasharray()
                    .unwrap_or_default()
                    .iter()
                    .map(|dash| dash * scale)
                    .collect(),
                dash_offset: stroke.dashoffset() * scale,
            })
        })
        .transpose()?;
    Ok(VectorPart {
        id: path.id().to_owned(),
        path: Path::new(bez).transform(placed),
        fill,
        stroke,
        stroke_behind: path.paint_order() == usvg::PaintOrder::StrokeAndFill,
    })
}

fn read_paint(paint: &usvg::Paint, opacity: f32) -> Result<Brush, VectorImageError> {
    let (shape, base): (_, &usvg::BaseGradient) = match paint {
        usvg::Paint::Color(c) => return Ok(Brush::Solid(color(*c, opacity))),
        usvg::Paint::LinearGradient(linear) => (
            GradientShape::Linear {
                start: Pos2::new(linear.x1(), linear.y1()),
                end: Pos2::new(linear.x2(), linear.y2()),
            },
            linear,
        ),
        usvg::Paint::RadialGradient(radial) => (
            GradientShape::Radial {
                center: Pos2::new(radial.cx(), radial.cy()),
                radius: radial.r().get(),
                focus: Pos2::new(radial.fx(), radial.fy()),
                focus_radius: radial.fr().get(),
            },
            radial,
        ),
        usvg::Paint::Pattern(_) => return Err(VectorImageError::Unsupported("a pattern")),
    };
    let stops = base.stops().iter().map(|stop| {
        (
            stop.offset().get(),
            color(stop.color(), opacity * stop.opacity().get()),
        )
    });
    Ok(Brush::Gradient(Gradient {
        shape,
        stops: stops.collect(),
        spread: match base.spread_method() {
            usvg::SpreadMethod::Pad => GradientSpread::Pad,
            usvg::SpreadMethod::Repeat => GradientSpread::Repeat,
            usvg::SpreadMethod::Reflect => GradientSpread::Reflect,
        },
        transform: transform(base.transform()),
    }))
}

fn color(color: usvg::Color, opacity: f32) -> Color32 {
    let alpha = (opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(color.red, color.green, color.blue, alpha)
}

fn transform(t: usvg::Transform) -> Transform {
    Transform(Affine::new(
        [t.sx, t.ky, t.kx, t.sy, t.tx, t.ty].map(f64::from),
    ))
}
