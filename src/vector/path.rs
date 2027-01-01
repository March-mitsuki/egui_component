use std::{
    fmt,
    ops::Range,
    str::FromStr,
    sync::{Arc, LazyLock, OnceLock},
};

use egui::{Pos2, Rect, Vec2};
use vello_cpu::kurbo::{
    BezPath, Ellipse, ParamCurve, ParamCurveArclen, ParamCurveDeriv, PathEl, PathSeg, Point, Shape,
};

use super::{Transform, point, pos2};

/// A shape's outline or a line: what [`VectorPainter`](super::VectorPainter) fills and
/// strokes.
///
/// It is a value. Each operation gives a new path and leaves the old one, so what an
/// animation draws is written as the path it starts from and how far along it is:
///
/// ```
/// use egui_component::vector::Path;
///
/// let check: Path = "M20 6 9 17l-5-5".parse().unwrap();
/// let half_drawn = check.trim(0.0..0.5);
/// assert!((half_drawn.length() - check.length() / 2.0).abs() < 0.01);
/// ```
///
/// Cloning one is cheap, and one that is kept, such as in a `static`, measures its length
/// only once.
#[derive(Clone)]
pub struct Path(Arc<Inner>);

struct Inner {
    bez: BezPath,
    measure: OnceLock<Measure>,
}

/// A point on a path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathPoint {
    pub pos: Pos2,
    /// The way the path goes there, of length 1.
    pub tangent: Vec2,
}

impl PathPoint {
    /// The way the path goes there, in radians clockwise from the right: turn something
    /// by it to have it drive along the path.
    pub fn angle(self) -> f32 {
        self.tangent.angle()
    }
}

impl Path {
    /// Reads SVG path data, the `d` of a `<path>`. `"..".parse::<Path>()` does too.
    pub fn parse(d: &str) -> Result<Self, PathError> {
        BezPath::from_svg(d)
            .map(Self::new)
            .map_err(|error| PathError(error.to_string()))
    }

    pub(super) fn new(bez: BezPath) -> Self {
        Self(Arc::new(Inner {
            bez,
            measure: OnceLock::new(),
        }))
    }

    /// A path drawn step by step.
    ///
    /// ```
    /// use egui::pos2;
    /// use egui_component::vector::Path;
    ///
    /// let drop = Path::build(|path| {
    ///     path.move_to(pos2(12.0, 2.0));
    ///     path.cubic_to(pos2(22.0, 14.0), pos2(18.0, 22.0), pos2(12.0, 22.0));
    ///     path.cubic_to(pos2(6.0, 22.0), pos2(2.0, 14.0), pos2(12.0, 2.0));
    ///     path.close();
    /// });
    /// assert!(drop.is_closed());
    /// ```
    pub fn build(add_steps: impl FnOnce(&mut PathBuilder)) -> Self {
        let mut builder = PathBuilder::default();
        add_steps(&mut builder);
        Self::new(builder.0)
    }

    pub fn line(from: Pos2, to: Pos2) -> Self {
        Self::polyline([from, to])
    }

    /// Straight lines from point to point, left open.
    pub fn polyline(points: impl IntoIterator<Item = Pos2>) -> Self {
        Self::build(|path| {
            for (i, pos) in points.into_iter().enumerate() {
                if i == 0 {
                    path.move_to(pos);
                } else {
                    path.line_to(pos);
                }
            }
        })
    }

    /// Straight lines from point to point and back to the first.
    pub fn polygon(points: impl IntoIterator<Item = Pos2>) -> Self {
        let mut bez = Self::polyline(points).0.bez.clone();
        // `BezPath::is_empty` is also true of a lone `M`.
        if !bez.elements().is_empty() {
            bez.close_path();
        }
        Self::new(bez)
    }

    /// It starts at the top left and goes clockwise, as SVG's does.
    pub fn rect(rect: Rect, corner_radius: f32) -> Self {
        // How far a curve's handles reach to look like a quarter of a circle.
        const ARC: f32 = 0.552_284_8;
        let (left, top, right, bottom) = (rect.left(), rect.top(), rect.right(), rect.bottom());
        let r = corner_radius
            .min(rect.width() / 2.0)
            .min(rect.height() / 2.0);
        if r.is_nan() || r <= 0.0 {
            return Self::polygon([
                rect.left_top(),
                rect.right_top(),
                rect.right_bottom(),
                rect.left_bottom(),
            ]);
        }
        let h = r * (1.0 - ARC);
        let at = egui::pos2;
        Self::build(|path| {
            path.move_to(at(left + r, top));
            path.line_to(at(right - r, top));
            path.cubic_to(at(right - h, top), at(right, top + h), at(right, top + r));
            path.line_to(at(right, bottom - r));
            path.cubic_to(
                at(right, bottom - h),
                at(right - h, bottom),
                at(right - r, bottom),
            );
            path.line_to(at(left + r, bottom));
            path.cubic_to(
                at(left + h, bottom),
                at(left, bottom - h),
                at(left, bottom - r),
            );
            path.line_to(at(left, top + r));
            path.cubic_to(at(left, top + h), at(left + h, top), at(left + r, top));
            path.close();
        })
    }

    /// It starts at the right and goes clockwise, as SVG's does.
    pub fn circle(center: Pos2, radius: f32) -> Self {
        Self::ellipse(center, Vec2::splat(radius))
    }

    /// It starts at the right and goes clockwise, as SVG's does.
    pub fn ellipse(center: Pos2, radius: Vec2) -> Self {
        let radius = (f64::from(radius.x), f64::from(radius.y));
        let size = radius.0.abs().max(radius.1.abs());
        if size.is_nan() || size <= 0.0 {
            return Self::default();
        }
        let mut bez = Ellipse::new(point(center), radius, 0.0).to_path(size * 1e-4);
        if bez.elements().last() != Some(&PathEl::ClosePath) {
            bez.close_path();
        }
        Self::new(bez)
    }

    pub(super) fn bez(&self) -> &BezPath {
        &self.0.bez
    }

    pub(super) fn measure(&self) -> &Measure {
        self.0
            .measure
            .get_or_init(|| Measure::new(self.0.bez.elements()))
    }

    /// Whether there is nothing to draw.
    pub fn is_empty(&self) -> bool {
        self.0.bez.elements().len() < 2
    }

    /// Whether it is one contour that ends where it starts, with a `Z` in SVG.
    pub fn is_closed(&self) -> bool {
        matches!(self.measure().contours.as_slice(), [only] if only.closed)
    }

    pub fn length(&self) -> f32 {
        self.measure().length as f32
    }

    /// The smallest rectangle around it, without the width of a stroke. It is
    /// `Rect::NOTHING` for an empty path.
    pub fn bounding_rect(&self) -> Rect {
        if self.is_empty() {
            return Rect::NOTHING;
        }
        let bounds = self.0.bez.bounding_box();
        Rect::from_min_max(
            pos2(bounds.origin()),
            pos2(Point::new(bounds.x1, bounds.y1)),
        )
    }

    /// Its contours, each a path: a new one starts where the pen is lifted.
    pub fn contours(&self) -> Vec<Self> {
        split(self.0.bez.elements())
            .into_iter()
            .map(Self::new)
            .collect()
    }

    /// The same shape drawn the other way around.
    pub fn reversed(&self) -> Self {
        Self::new(self.0.bez.reverse_subpaths())
    }

    pub fn transform(&self, transform: Transform) -> Self {
        let mut bez = self.0.bez.clone();
        bez.apply_affine(transform.0);
        Self::new(bez)
    }

    pub fn translate(&self, by: Vec2) -> Self {
        self.transform(Transform::translate(by))
    }

    /// The part of the path from one place along it to another, 0 being its start and 1
    /// its end. `0.0..t` draws a line on as `t` grows, and `t..1.0` takes it away.
    ///
    /// A closed path ([`Path::is_closed`]) has no end, so there the range can go past it:
    /// `0.9..1.2` runs over the start without a gap, and a part of fixed length can circle
    /// forever. On any other path the range stops at the ends. One with several contours
    /// is cut as if they followed each other.
    ///
    /// A range of no length gives an empty path, which draws nothing, not even the dot of
    /// a round cap.
    pub fn trim(&self, range: Range<f32>) -> Self {
        let (start, end) = (f64::from(range.start), f64::from(range.end));
        let part = end - start;
        if part.is_nan() || part < 1e-6 {
            return Self::default();
        }
        let measure = self.measure();
        let length = measure.length;
        let mut bez = BezPath::new();
        if self.is_closed() {
            // A turn that is only short of whole by rounding.
            if part > 1.0 - 1e-6 {
                return self.clone();
            }
            let contour = &measure.contours[0];
            let turn = start.floor();
            let (start, end) = (start - turn, end - turn);
            contour.cut(start * length, end.min(1.0) * length, &mut bez, false);
            if end > 1.0 {
                let joined = !bez.elements().is_empty();
                contour.cut(0.0, (end - 1.0) * length, &mut bez, joined);
            }
        } else {
            if start <= 0.0 && end >= 1.0 {
                return self.clone();
            }
            let (start, end) = (start.max(0.0) * length, end.min(1.0) * length);
            for contour in &measure.contours {
                if start <= contour.start && end >= contour.end() {
                    contour.copy(&mut bez);
                } else {
                    contour.cut(start, end, &mut bez, false);
                }
            }
        }
        Self::new(bez)
    }

    /// The point this far along the path, 0 being its start and 1 its end, and the way the
    /// path goes there. Closed paths go round, others stop at their ends, as in
    /// [`Path::trim`]. On an empty path it is the origin.
    pub fn point_at(&self, along: f32) -> PathPoint {
        let along = f64::from(along);
        let along = if self.is_closed() {
            along - along.floor()
        } else {
            along.clamp(0.0, 1.0)
        };
        let measure = self.measure();
        let at = if along.is_nan() {
            0.0
        } else {
            along * measure.length
        };
        let contour = measure
            .contours
            .iter()
            .find(|contour| at <= contour.end())
            .or(measure.contours.last());
        match contour {
            Some(contour) => contour.point_at(at),
            None => PathPoint {
                pos: self
                    .0
                    .bez
                    .elements()
                    .first()
                    .and_then(PathEl::end_point)
                    .map_or(Pos2::ZERO, pos2),
                tangent: Vec2::RIGHT,
            },
        }
    }
}

/// Without anything to draw. All empty paths are one.
impl Default for Path {
    fn default() -> Self {
        static EMPTY: LazyLock<Path> = LazyLock::new(|| Path::new(BezPath::new()));
        EMPTY.clone()
    }
}

impl PartialEq for Path {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0.bez == other.0.bez
    }
}

impl fmt::Debug for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Path").field(&self.0.bez.to_svg()).finish()
    }
}

impl FromStr for Path {
    type Err = PathError;
    fn from_str(d: &str) -> Result<Self, PathError> {
        Self::parse(d)
    }
}

/// Why text is not SVG path data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathError(String);

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid SVG path data: {}", self.0)
    }
}

impl std::error::Error for PathError {}

/// The steps of [`Path::build`]. A step before the first [`PathBuilder::move_to`] starts
/// at the origin.
#[derive(Default)]
pub struct PathBuilder(BezPath);

impl PathBuilder {
    fn started(&mut self) -> &mut BezPath {
        if self.0.elements().is_empty() {
            self.0.move_to((0.0, 0.0));
        }
        &mut self.0
    }

    /// Lifts the pen and starts a new contour at `pos`.
    pub fn move_to(&mut self, pos: Pos2) {
        self.0.move_to(point(pos));
    }

    pub fn line_to(&mut self, pos: Pos2) {
        self.started().line_to(point(pos));
    }

    /// A curve to `pos` that leans toward `control`.
    pub fn quadratic_to(&mut self, control: Pos2, pos: Pos2) {
        self.started().quad_to(point(control), point(pos));
    }

    /// A curve to `pos` that leaves toward `control1` and arrives from `control2`.
    pub fn cubic_to(&mut self, control1: Pos2, control2: Pos2, pos: Pos2) {
        self.started()
            .curve_to(point(control1), point(control2), point(pos));
    }

    /// Closes the contour with a line to where it started.
    pub fn close(&mut self) {
        self.started().close_path();
    }
}

/// One `BezPath` per contour, each starting with its own `MoveTo`.
fn split(elements: &[PathEl]) -> Vec<BezPath> {
    let mut contours: Vec<BezPath> = vec![];
    let mut start = Point::ZERO;
    let mut open = false;
    for el in elements {
        if let PathEl::MoveTo(at) = el {
            start = *at;
            contours.push(BezPath::from_vec(vec![*el]));
            open = true;
            continue;
        }
        // After a `Z` the pen is where the contour started.
        if !open {
            contours.push(BezPath::from_vec(vec![PathEl::MoveTo(start)]));
            open = true;
        }
        if let Some(contour) = contours.last_mut() {
            contour.push(*el);
        }
        if matches!(el, PathEl::ClosePath) {
            open = false;
        }
    }
    contours.retain(|contour| contour.elements().len() > 1);
    contours
}

/// A path's segments and how far along it each of them ends.
pub(super) struct Measure {
    pub contours: Vec<Contour>,
    pub length: f64,
}

pub(super) struct Contour {
    pub segs: Vec<PathSeg>,
    /// How far along the whole path each segment ends.
    ends: Vec<f64>,
    start: f64,
    pub closed: bool,
}

/// How exactly lengths are measured, as a part of them.
const ACCURACY: f64 = 1e-4;

/// `seg`'s length, to a small part of it.
pub(super) fn arclen(seg: &PathSeg) -> f64 {
    let bounds = match seg {
        PathSeg::Line(line) => return line.arclen(0.0),
        PathSeg::Quad(quad) => (quad.p1 - quad.p0).hypot() + (quad.p2 - quad.p1).hypot(),
        PathSeg::Cubic(cubic) => {
            (cubic.p1 - cubic.p0).hypot()
                + (cubic.p2 - cubic.p1).hypot()
                + (cubic.p3 - cubic.p2).hypot()
        }
    };
    if bounds > 0.0 {
        seg.arclen(bounds * ACCURACY)
    } else {
        0.0
    }
}

/// Where on `seg`, from 0 to 1, it is `part` of its `length` long.
pub(super) fn param_at(seg: &PathSeg, length: f64, part: f64) -> f64 {
    if part <= 0.0 {
        0.0
    } else if part >= 1.0 {
        1.0
    } else if let PathSeg::Line(_) = seg {
        part
    } else {
        seg.inv_arclen(part * length, length * ACCURACY)
            .clamp(0.0, 1.0)
    }
}

impl Measure {
    fn new(elements: &[PathEl]) -> Self {
        let mut length = 0.0;
        let mut contours = vec![];
        for bez in split(elements) {
            let start = length;
            let (mut segs, mut ends) = (vec![], vec![]);
            for seg in bez.segments() {
                let seg_length = arclen(&seg);
                if seg_length.is_finite() && seg_length > 0.0 {
                    length += seg_length;
                    segs.push(seg);
                    ends.push(length);
                }
            }
            if !segs.is_empty() {
                contours.push(Contour {
                    segs,
                    ends,
                    start,
                    closed: bez.elements().last() == Some(&PathEl::ClosePath),
                });
            }
        }
        Self { contours, length }
    }
}

impl Contour {
    fn end(&self) -> f64 {
        *self.ends.last().unwrap_or(&self.start)
    }

    pub fn length(&self) -> f64 {
        self.end() - self.start
    }

    /// Which segment `at` is in, and where in it, from 0 to 1.
    fn locate(&self, at: f64) -> (usize, f64) {
        let i = self
            .ends
            .partition_point(|end| *end < at)
            .min(self.segs.len() - 1);
        let from = if i == 0 { self.start } else { self.ends[i - 1] };
        let length = self.ends[i] - from;
        (i, param_at(&self.segs[i], length, (at - from) / length))
    }

    fn point_at(&self, at: f64) -> PathPoint {
        let (i, t) = self.locate(at);
        let seg = &self.segs[i];
        let mut way = match seg {
            PathSeg::Line(line) => line.p1 - line.p0,
            PathSeg::Quad(quad) => quad.deriv().eval(t).to_vec2(),
            PathSeg::Cubic(cubic) => cubic.deriv().eval(t).to_vec2(),
        };
        if way.hypot2() < 1e-12 {
            // A handle that lies on its end has no direction of its own there.
            way = seg.eval((t + 1e-3).min(1.0)) - seg.eval((t - 1e-3).max(0.0));
        }
        PathPoint {
            pos: pos2(seg.eval(t)),
            tangent: Vec2::new(way.x as f32, way.y as f32).normalized(),
        }
    }

    /// Adds the whole contour.
    fn copy(&self, bez: &mut BezPath) {
        bez.move_to(self.segs[0].start());
        for seg in &self.segs {
            bez.push(seg.as_path_el());
        }
        if self.closed {
            bez.close_path();
        }
    }

    /// Adds the part between two places along the path, as far as it is in this contour.
    /// It goes on from what is there already if `joined`.
    fn cut(&self, from: f64, to: f64, bez: &mut BezPath, mut joined: bool) {
        let (from, to) = (from.max(self.start), to.min(self.end()));
        if from >= to {
            return;
        }
        let ((first, start), (last, end)) = (self.locate(from), self.locate(to));
        for (i, seg) in self.segs.iter().enumerate().take(last + 1).skip(first) {
            let range = if i == first { start } else { 0.0 }..if i == last { end } else { 1.0 };
            if range.start >= range.end {
                continue;
            }
            let seg = seg.subsegment(range);
            if !joined {
                bez.move_to(seg.start());
                joined = true;
            }
            bez.push(seg.as_path_el());
        }
    }

    /// The contour started `at` this far along it instead, for a closed one.
    pub fn started_at(&self, at: f64) -> Vec<PathSeg> {
        let mut bez = BezPath::new();
        self.cut(self.start + at, self.end(), &mut bez, false);
        let joined = !bez.elements().is_empty();
        self.cut(self.start, self.start + at, &mut bez, joined);
        bez.segments().collect()
    }

    /// `count` points spread evenly along it: from its start to its end, or all around it.
    pub fn sample(&self, count: usize) -> Vec<Point> {
        let steps = if self.closed { count } else { count - 1 };
        (0..count)
            .map(|i| {
                let (i, t) =
                    self.locate(self.start + self.length() * i as f64 / steps.max(1) as f64);
                self.segs[i].eval(t)
            })
            .collect()
    }
}
