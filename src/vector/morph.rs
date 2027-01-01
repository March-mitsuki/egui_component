use vello_cpu::kurbo::{BezPath, CubicBez, ParamCurve, PathEl, PathSeg, Point, Shape};

use super::{
    Path,
    path::{Contour, arclen, param_at},
};

/// One path turning into another.
///
/// Make it once and keep it, then take the shape for each frame with [`Morph::at`]:
///
/// ```
/// use egui::pos2;
/// use egui_component::vector::{Morph, Path};
///
/// let play = Path::polygon([pos2(6.0, 4.0), pos2(20.0, 12.0), pos2(6.0, 20.0)]);
/// let stop = Path::rect(egui::Rect::from_min_max(pos2(5.0, 5.0), pos2(19.0, 19.0)), 2.0);
/// let morph = Morph::new(&play, &stop);
/// let halfway = morph.at(0.5);
/// assert_eq!(morph.at(1.0), stop);
/// # let _ = halfway;
/// ```
///
/// The shapes need nothing in common. Points are matched by how far along the outline they
/// are, from the start that moves them least, and every corner of both is kept. If one has
/// more contours, an extra outline grows from a point or shrinks to one, and an extra line
/// splits off another or joins it. Holes go to holes, told by the way around they are
/// drawn, as the nonzero fill rule does.
///
/// To change the target on the way, start a new one from the shape of this frame.
#[derive(Clone, Debug)]
pub struct Morph {
    from: Path,
    to: Path,
    contours: Vec<Pair>,
}

/// A contour on both sides, cut into as many curves on each.
#[derive(Clone, Debug)]
struct Pair {
    curves: Vec<(CubicBez, CubicBez)>,
    closed: bool,
}

/// How many points the contours are compared at.
const SAMPLES: usize = 64;

impl Morph {
    pub fn new(from: &Path, to: &Path) -> Self {
        profiling::function_scope!();
        let (a, b) = (upright(from), upright(to));
        let (mut a, mut b) = (sides(&a), sides(&b));
        let mut contours = vec![];
        for kind in [Kind::Outline, Kind::Hole, Kind::Line] {
            pair_up(
                &mut a,
                &mut b,
                |a, b| a.kind == kind && b.kind == kind,
                &mut contours,
            );
        }
        // What is left has no partner of its kind: a line can still become an outline.
        pair_up(
            &mut a,
            &mut b,
            |a, b| (a.kind == Kind::Line) != (b.kind == Kind::Line),
            &mut contours,
        );
        for side in a.iter().filter(|side| !side.paired) {
            let partner = nearest_line(side, &b);
            contours.push(pair(side, partner, false));
        }
        for side in b.iter().filter(|side| !side.paired) {
            let partner = nearest_line(side, &a);
            contours.push(pair(side, partner, true));
        }
        Self {
            from: from.clone(),
            to: to.clone(),
            contours,
        }
    }

    /// The shape at `t`: the first path at 0, the second at 1. Outside of that it goes on
    /// the same way, as for a spring that swings past its target.
    pub fn at(&self, t: f32) -> Path {
        if t == 0.0 || t.is_nan() {
            return self.from.clone();
        }
        if t == 1.0 {
            return self.to.clone();
        }
        let t = f64::from(t);
        let mut bez = BezPath::new();
        for contour in &self.contours {
            for (i, (a, b)) in contour.curves.iter().enumerate() {
                if i == 0 {
                    bez.move_to(a.p0.lerp(b.p0, t));
                }
                bez.push(PathEl::CurveTo(
                    a.p1.lerp(b.p1, t),
                    a.p2.lerp(b.p2, t),
                    a.p3.lerp(b.p3, t),
                ));
            }
            if contour.closed {
                bez.close_path();
            }
        }
        Path::new(bez)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Outline,
    Hole,
    /// A contour that is not closed.
    Line,
}

struct Side<'a> {
    contour: &'a Contour,
    kind: Kind,
    /// To pair large with large: the area of an outline, the length of a line.
    size: f64,
    samples: Vec<Point>,
    center: Point,
    paired: bool,
}

/// `path` with its largest outline clockwise, so that the two sides agree on which way
/// around a hole goes.
fn upright(path: &Path) -> Path {
    let largest = path
        .contours()
        .iter()
        .filter(|contour| contour.is_closed())
        .map(|contour| contour.bez().area())
        .max_by(|a, b| a.abs().total_cmp(&b.abs()));
    match largest {
        Some(area) if area < 0.0 => path.reversed(),
        _ => path.clone(),
    }
}

/// The contours of `path`, the largest first.
fn sides(path: &Path) -> Vec<Side<'_>> {
    let mut sides: Vec<_> = path
        .measure()
        .contours
        .iter()
        .map(|contour| {
            let area: f64 = contour.segs.iter().map(Shape::area).sum();
            let samples = contour.sample(SAMPLES);
            let sum = samples.iter().fold(Point::ZERO, |sum, p| sum + p.to_vec2());
            let n = samples.len() as f64;
            Side {
                contour,
                kind: match contour.closed {
                    false => Kind::Line,
                    true if area < 0.0 => Kind::Hole,
                    true => Kind::Outline,
                },
                size: if contour.closed {
                    area.abs()
                } else {
                    contour.length()
                },
                samples,
                center: Point::new(sum.x / n, sum.y / n),
                paired: false,
            }
        })
        .collect();
    sides.sort_by(|a, b| b.size.total_cmp(&a.size));
    sides
}

/// Pairs the contours that `fits` allows, in order.
fn pair_up(
    a: &mut [Side<'_>],
    b: &mut [Side<'_>],
    fits: impl Fn(&Side<'_>, &Side<'_>) -> bool,
    pairs: &mut Vec<Pair>,
) {
    for a in a.iter_mut().filter(|a| !a.paired) {
        if let Some(b) = b.iter_mut().find(|b| !b.paired && fits(a, b)) {
            pairs.push(pair(a, Some(b), false));
            (a.paired, b.paired) = (true, true);
        }
    }
}

/// For a line without a partner, the closest line on the other side to lie on.
fn nearest_line<'a, 'p>(side: &Side<'_>, others: &'a [Side<'p>]) -> Option<&'a Side<'p>> {
    if side.kind != Kind::Line {
        return None;
    }
    others
        .iter()
        .filter(|other| other.kind == Kind::Line)
        .min_by(|x, y| {
            let distance = |other: &Side<'_>| other.center.distance_squared(side.center);
            distance(x).total_cmp(&distance(y))
        })
}

/// Cuts both contours at the corners of either, `b` standing in as a point if missing.
/// `swapped` puts `b` first.
fn pair(a: &Side<'_>, b: Option<&Side<'_>>, swapped: bool) -> Pair {
    let Some(b) = b else {
        let p = a.center;
        let curves = a.contour.segs.iter().map(|seg| {
            let curve = cubic(seg);
            let point = CubicBez::new(p, p, p, p);
            if swapped {
                (point, curve)
            } else {
                (curve, point)
            }
        });
        return Pair {
            curves: curves.collect(),
            closed: a.contour.closed,
        };
    };
    let segs_a = align(a, b);
    let (a_cuts, b_cuts) = (cuts(&segs_a), cuts(&b.contour.segs));
    let mut at: Vec<f64> = a_cuts.iter().chain(&b_cuts).copied().collect();
    at.sort_by(f64::total_cmp);
    at.dedup_by(|next, kept| *next - *kept < 1e-6);
    let halves =
        cut_at(&segs_a, &a_cuts, &at)
            .into_iter()
            .zip(cut_at(&b.contour.segs, &b_cuts, &at));
    Pair {
        curves: if swapped {
            halves.map(|(a, b)| (b, a)).collect()
        } else {
            halves.collect()
        },
        closed: a.contour.closed && b.contour.closed,
    }
}

/// The segments of `a`, started where and drawn the way around that moves its points least
/// on the way to `b`.
fn align(a: &Side<'_>, b: &Side<'_>) -> Vec<PathSeg> {
    let cost = |place: &dyn Fn(usize) -> usize| -> f64 {
        (0..SAMPLES)
            .map(|i| a.samples[place(i)].distance_squared(b.samples[i]))
            .sum()
    };
    if a.contour.closed {
        let best = (0..SAMPLES)
            .map(|start| (start, cost(&|i| (start + i) % SAMPLES)))
            .min_by(|x, y| x.1.total_cmp(&y.1))
            .map_or(0, |(start, _)| start);
        if best > 0 {
            return a
                .contour
                .started_at(a.contour.length() * best as f64 / SAMPLES as f64);
        }
    } else if cost(&|i| SAMPLES - 1 - i) < cost(&|i| i) {
        return a.contour.segs.iter().rev().map(PathSeg::reverse).collect();
    }
    a.contour.segs.clone()
}

/// Where segments start and end, from 0 to 1 along all of them.
fn cuts(segs: &[PathSeg]) -> Vec<f64> {
    let mut cuts = vec![0.0];
    let mut length = 0.0;
    for seg in segs {
        length += arclen(seg);
        cuts.push(length);
    }
    for cut in &mut cuts {
        *cut /= length;
    }
    // Exactly 1 on both sides, or rounding would leave a sliver behind the last cut.
    if let Some(last) = cuts.last_mut() {
        *last = 1.0;
    }
    cuts
}

/// The stretches between each two of `at`, which has all of `cuts` in it.
fn cut_at(segs: &[PathSeg], cuts: &[f64], at: &[f64]) -> Vec<CubicBez> {
    at.windows(2)
        .map(|stretch| {
            let middle = (stretch[0] + stretch[1]) / 2.0;
            let i = cuts
                .partition_point(|cut| *cut <= middle)
                .clamp(1, segs.len())
                - 1;
            let (seg, from, to) = (&segs[i], cuts[i], cuts[i + 1]);
            let length = arclen(seg);
            let param = |at: f64| {
                let part = (at - from) / (to - from);
                // A cut that is this close to the segment's own end is that end.
                if part < 1e-5 {
                    0.0
                } else if part > 1.0 - 1e-5 {
                    1.0
                } else {
                    param_at(seg, length, part)
                }
            };
            cubic(&seg.subsegment(param(stretch[0])..param(stretch[1])))
        })
        .collect()
}

/// `seg` as a cubic that is passed at the same pace, also for a line.
fn cubic(seg: &PathSeg) -> CubicBez {
    match seg {
        PathSeg::Line(line) => CubicBez::new(
            line.p0,
            line.p0.lerp(line.p1, 1.0 / 3.0),
            line.p0.lerp(line.p1, 2.0 / 3.0),
            line.p1,
        ),
        seg => seg.to_cubic(),
    }
}
