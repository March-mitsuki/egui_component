use crate::animation::Run;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use egui::{Color32, Context, ImageSource, Pos2, Rect, Stroke, pos2, vec2};
use vello_cpu::kurbo::Affine;

use super::{
    render::{Command, rasterize},
    *,
};

const BOX: Rect = Rect {
    min: Pos2::ZERO,
    max: Pos2::new(24.0, 24.0),
};

/// How many of a 240 by 240 picture's pixels are painted, and the color at a place of the
/// 24 by 24 drawing.
struct Picture(egui::ColorImage);

impl Picture {
    fn of(add_shapes: impl FnOnce(&mut VectorPainter)) -> Self {
        let mut commands = vec![];
        canvas::tests_commands(BOX, &mut commands, add_shapes);
        Self(rasterize(&commands, [240, 240], Affine::scale(10.0)))
    }

    fn filled(path: &Path) -> Self {
        Self::of(|p| p.fill(path, Color32::WHITE))
    }

    fn at(&self, x: f32, y: f32) -> Color32 {
        self.0.pixels()[(y * 10.0) as usize * 240 + (x * 10.0) as usize]
    }

    fn area(&self) -> usize {
        self.0.pixels().iter().filter(|p| p.a() > 127).count()
    }

    /// The part of the other picture's painted pixels that is not the same here.
    fn difference(&self, other: &Self) -> f32 {
        let different = self.0.pixels().iter().zip(other.0.pixels());
        let different = different.filter(|(a, b)| a.a().abs_diff(b.a()) > 64);
        different.count() as f32 / other.area().max(1) as f32
    }
}

fn close(a: Pos2, b: Pos2) -> bool {
    a.distance(b) < 0.01
}

fn path(d: &str) -> Path {
    Path::parse(d).unwrap()
}

#[test]
fn path_data_is_read_or_refused() {
    assert_eq!(path("M0 0L10 0").length(), 10.0);
    assert!(
        (path("M49 91H74A17 17 0 0 0 91 74V66").length() - (25.0 + 8.5 * PI + 8.0)).abs() < 0.1
    );
    let error = "M0 0 L nowhere".parse::<Path>().unwrap_err();
    assert!(error.to_string().starts_with("invalid SVG path data"));
    assert!(path("").is_empty());
}

#[test]
fn shapes_start_where_svg_starts_them() {
    let circle = Path::circle(pos2(12.0, 12.0), 10.0);
    assert!(circle.is_closed());
    assert!((circle.length() - 20.0 * PI).abs() < 0.05);
    assert!(close(circle.point_at(0.0).pos, pos2(22.0, 12.0)));
    assert!(close(circle.point_at(0.25).pos, pos2(12.0, 22.0)));
    let rect = Path::rect(BOX, 4.0);
    assert!(close(rect.point_at(0.0).pos, pos2(4.0, 0.0)));
    assert!((rect.length() - (64.0 + 8.0 * PI)).abs() < 0.05);
    assert_eq!(rect.bounding_rect(), BOX);
    // A radius too large for it makes a pill, not a knot.
    assert_eq!(Path::rect(BOX, 400.0).bounding_rect(), BOX);
    assert_eq!(Path::rect(BOX, 0.0).length(), 96.0);
    assert!(Path::circle(Pos2::ZERO, 0.0).is_empty());
}

#[test]
fn trim_cuts_by_length_and_stops_at_the_ends_of_a_line() {
    let line = path("M0 0L10 0L10 30");
    let middle = line.trim(0.125..0.5);
    assert!((middle.length() - 15.0).abs() < 1e-3);
    assert!(close(middle.point_at(0.0).pos, pos2(5.0, 0.0)));
    assert!(close(middle.point_at(1.0).pos, pos2(10.0, 10.0)));
    assert!((line.trim(-0.5..0.25).length() - 10.0).abs() < 1e-3);
    assert!((line.trim(0.75..3.0).length() - 10.0).abs() < 1e-3);
    assert_eq!(line.trim(0.0..1.0), line);
    assert_eq!(line.trim(-1.0..2.0), line);
}

#[test]
fn trim_runs_over_the_start_of_a_closed_path_in_one_piece() {
    let square = Path::rect(Rect::from_min_size(Pos2::ZERO, vec2(10.0, 10.0)), 0.0);
    for turn in [-3.0, 0.0, 5.0] {
        let corner = square.trim(turn + 0.875..turn + 1.125);
        assert_eq!(corner.contours().len(), 1, "no gap at the start");
        assert!((corner.length() - 10.0).abs() < 1e-3);
        assert!(close(corner.point_at(0.0).pos, pos2(0.0, 5.0)), "{turn}");
        assert!(close(corner.point_at(0.5).pos, pos2(0.0, 0.0)), "{turn}");
        assert!(close(corner.point_at(1.0).pos, pos2(5.0, 0.0)), "{turn}");
    }
    assert!(!square.trim(0.0..0.999).is_closed());
    assert_eq!(square.trim(0.3..1.3), square);
    assert_eq!(square.trim(-7.0..9.0), square);
}

#[test]
fn trim_takes_several_contours_one_after_the_other() {
    let menu = path("M4 5h16M4 12h16M4 19h16");
    assert_eq!(menu.contours().len(), 3);
    let drawn = menu.trim(0.0..0.5);
    assert_eq!(drawn.contours().len(), 2);
    assert!((drawn.length() - 24.0).abs() < 1e-3);
    assert!(close(drawn.point_at(1.0).pos, pos2(12.0, 12.0)));
    // A whole contour in the range stays closed.
    let two = path("M0 0H4V4H0ZM10 0H14V4H10Z").trim(0.0..0.75);
    assert!(two.contours()[0].is_closed());
    assert!(!two.contours()[1].is_closed());
}

#[test]
fn a_stretch_of_no_length_draws_nothing_even_with_round_caps() {
    let line = path("M4 12H20");
    let round = VectorStroke::new(4.0, Color32::WHITE).cap(LineCap::Round);
    for range in [
        0.0..0.0,
        0.5..0.5,
        1.0..1.0,
        0.7..0.2,
        f32::NAN..1.0,
        0.0..f32::NAN,
    ] {
        assert!(line.trim(range.clone()).is_empty(), "{range:?}");
        let picture = Picture::of(|p| p.stroke(&line.trim(range.clone()), round.clone()));
        assert_eq!(picture.area(), 0, "{range:?}");
    }
    assert!(line.trim(1.5..2.0).is_empty());
    assert!(Picture::of(|p| p.stroke(&line.trim(0.0..0.01), round)).area() > 0);
}

#[test]
fn a_point_knows_the_way_the_path_goes() {
    let corner = path("M0 0L10 0L10 10");
    assert_eq!(corner.point_at(0.25).angle(), 0.0);
    assert!((corner.point_at(0.75).angle() - FRAC_PI_2).abs() < 1e-5);
    assert!(close(corner.point_at(-1.0).pos, Pos2::ZERO));
    assert!(close(corner.point_at(7.0).pos, pos2(10.0, 10.0)));
    let circle = Path::circle(Pos2::ZERO, 5.0);
    assert!(close(circle.point_at(2.25).pos, circle.point_at(0.25).pos));
    // A handle on the start itself leaves no derivative there.
    let eased = path("M0 0C0 0 10 0 10 0");
    assert!((eased.point_at(0.0).tangent - vec2(1.0, 0.0)).length() < 1e-3);
    assert_eq!(Path::default().point_at(0.5).pos, Pos2::ZERO);
    assert!(close(path("M0 0L10 0").point_at(f32::NAN).pos, Pos2::ZERO));
}

#[test]
fn transforms_apply_from_right_to_left() {
    let turned = Transform::rotate(FRAC_PI_2).around(pos2(10.0, 10.0));
    assert!(close(turned * pos2(20.0, 10.0), pos2(10.0, 20.0)));
    let both = Transform::translate(vec2(1.0, 0.0)) * Transform::scale(vec2(3.0, 2.0));
    assert!(close(both * pos2(1.0, 1.0), pos2(4.0, 2.0)));
    let line = path("M0 0L1 1").transform(both);
    assert!(close(line.point_at(1.0).pos, pos2(4.0, 2.0)));
}

const LIGHTNING: &str = "M7 2v11h3v9l7-12h-4l4-8z";
const HEART: &str = "M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z";

#[test]
fn a_morph_starts_and_ends_with_the_shapes_and_keeps_their_corners() {
    let shapes = [
        path(LIGHTNING),
        path(HEART),
        Path::circle(pos2(12.0, 12.0), 9.0),
        // Drawn the other way around.
        path("M4 4V20H20V4Z"),
    ];
    for from in &shapes {
        for to in &shapes {
            let morph = Morph::new(from, to);
            assert_eq!(morph.at(0.0), *from);
            assert_eq!(morph.at(1.0), *to);
            // No jump next to the ends, where the blended curves take over.
            for (t, end) in [(1e-4, from), (1.0 - 1e-4, to)] {
                let difference = Picture::filled(&morph.at(t)).difference(&Picture::filled(end));
                assert!(difference < 0.005, "{difference} at {t}: {from:?} {to:?}");
            }
            let halfway = Picture::filled(&morph.at(0.5)).area();
            assert!(halfway > 5000, "{halfway} {from:?} {to:?}");
        }
    }
}

#[test]
fn a_morph_of_a_shape_into_itself_moves_nothing() {
    let heart = path(HEART);
    let moved = Morph::new(&heart, &heart.translate(vec2(1.0, 0.0))).at(0.5);
    let expected = Picture::filled(&heart.translate(vec2(0.5, 0.0)));
    assert!(Picture::filled(&moved).difference(&expected) < 0.005);
}

#[test]
fn a_morph_goes_on_past_its_ends_for_springs() {
    let (from, to) = (path("M0 0H10"), path("M0 10H10"));
    let past = Morph::new(&from, &to).at(1.1);
    assert!((past.bounding_rect().top() - 11.0).abs() < 1e-3);
}

#[test]
fn holes_stay_holes_and_new_ones_open_from_a_point() {
    let ring = path("M2 2H22V22H2ZM8 8V16H16V8Z");
    let other = path("M4 4H20V20H4ZM10 10V14H14V10Z");
    let between = Picture::filled(&Morph::new(&ring, &other).at(0.5));
    assert_eq!(between.at(12.0, 12.0), Color32::TRANSPARENT);
    assert_eq!(between.at(5.0, 12.0), Color32::WHITE);

    let solid = Path::rect(Rect::from_min_max(pos2(2.0, 2.0), pos2(22.0, 22.0)), 0.0);
    let opening = Morph::new(&solid, &ring);
    let early = Picture::filled(&opening.at(0.1));
    assert_eq!(early.at(12.0, 12.0), Color32::TRANSPARENT);
    assert_eq!(early.at(9.0, 9.0), Color32::WHITE);
    assert_eq!(
        Picture::filled(&opening.at(0.9)).at(9.0, 9.0),
        Color32::TRANSPARENT
    );
}

#[test]
fn a_line_without_a_partner_lies_on_another() {
    let (menu, cross) = (
        path("M4 5h16M4 12h16M4 19h16"),
        path("M18 6 6 18M6 6 18 18"),
    );
    for (from, to) in [(&menu, &cross), (&cross, &menu)] {
        let morph = Morph::new(from, to);
        assert_eq!(morph.at(0.5).contours().len(), 3);
        let near = |t, end: &Path| {
            let line =
                |path: &Path| Picture::of(|p| p.stroke(path, Stroke::new(2.0, Color32::WHITE)));
            line(&morph.at(t)).difference(&line(end))
        };
        // No line or dot is left over. Where two lines lie on each other, their smooth
        // edges add up, so those pixels are a little stronger than at the end.
        for (t, end) in [(1e-3, from), (1.0 - 1e-3, to)] {
            assert!(near(t, end) < 0.05, "{} at {t}", near(t, end));
        }
    }
}

#[test]
fn a_morph_from_or_to_nothing_grows_from_a_point() {
    let heart = path(HEART);
    let morph = Morph::new(&Path::default(), &heart);
    assert!(morph.at(0.0).is_empty());
    let (small, large) = (
        Picture::filled(&morph.at(0.2)).area(),
        Picture::filled(&morph.at(0.9)).area(),
    );
    assert!(small > 0 && small * 4 < large);
    assert!(Morph::new(&heart, &Path::default()).at(1.0).is_empty());
}

#[test]
fn concave_shapes_rules_and_clips_are_drawn_right() {
    let u = path("M4 4H9V15H15V4H20V20H4Z");
    let picture = Picture::filled(&u);
    assert_eq!(picture.at(12.0, 8.0), Color32::TRANSPARENT);
    assert_eq!(picture.at(6.0, 8.0), Color32::WHITE);

    let nested = path("M2 2H22V22H2ZM8 8H16V16H8Z");
    assert_eq!(Picture::filled(&nested).at(12.0, 12.0), Color32::WHITE);
    let even_odd = Picture::of(|p| {
        p.fill(
            &nested,
            VectorFill::new(Color32::WHITE).rule(FillRule::EvenOdd),
        );
    });
    assert_eq!(even_odd.at(12.0, 12.0), Color32::TRANSPARENT);

    let clipped = Picture::of(|p| {
        p.with_clip(&u, |p| p.rect_filled(BOX, 0.0, Color32::RED));
        p.rect_filled(
            Rect::from_min_max(pos2(0.0, 0.0), pos2(2.0, 2.0)),
            0.0,
            Color32::GREEN,
        );
    });
    assert_eq!(clipped.at(6.0, 8.0), Color32::RED);
    assert_eq!(clipped.at(12.0, 8.0), Color32::TRANSPARENT);
    assert_eq!(clipped.at(1.0, 1.0), Color32::GREEN, "the clip has ended");
}

#[test]
fn groups_fade_as_one_and_transforms_nest() {
    let faded = Picture::of(|p| {
        p.with_opacity(0.5, |p| {
            p.rect_filled(BOX, 0.0, Color32::RED);
            p.rect_filled(BOX, 0.0, Color32::WHITE);
        });
    });
    let middle = faded.at(12.0, 12.0);
    assert!(
        middle.r().abs_diff(128) < 3 && middle.g() == middle.r(),
        "{middle:?}"
    );

    let small = Rect::from_min_size(Pos2::ZERO, vec2(2.0, 2.0));
    let moved = Picture::of(|p| {
        p.with_transform(Transform::translate(vec2(10.0, 0.0)), |p| {
            p.with_transform(Transform::scale(vec2(2.0, 2.0)), |p| {
                p.rect_filled(small, 0.0, Color32::WHITE);
            });
        });
        p.rect_filled(small, 0.0, Color32::RED);
    });
    assert_eq!(moved.at(13.0, 3.0), Color32::WHITE);
    assert_eq!(moved.at(15.0, 1.0), Color32::TRANSPARENT);
    assert_eq!(moved.at(1.0, 1.0), Color32::RED);
}

#[test]
fn gradients_run_along_their_line_and_from_their_center() {
    let stops = [(0.0, Color32::BLACK), (1.0, Color32::WHITE)];
    let linear = Gradient::linear(pos2(0.0, 0.0), pos2(0.0, 24.0), stops);
    let picture = Picture::of(|p| p.rect_filled(BOX, 0.0, linear));
    assert!(picture.at(12.0, 1.0).r() < 30);
    assert!(picture.at(12.0, 12.0).r().abs_diff(128) < 4);
    assert!(picture.at(12.0, 23.0).r() > 225);

    let radial = Gradient::radial(pos2(12.0, 12.0), 12.0, stops);
    let picture = Picture::of(|p| p.rect_filled(BOX, 0.0, radial));
    assert!(picture.at(12.0, 12.0).r() < 10);
    assert!(picture.at(12.0, 6.0).r().abs_diff(128) < 6);
    // One stop, or none, is no gradient but must not panic.
    let one = Gradient::linear(Pos2::ZERO, pos2(1.0, 0.0), [(0.5, Color32::RED)]);
    assert_eq!(
        Picture::of(|p| p.rect_filled(BOX, 0.0, one)).at(5.0, 5.0),
        Color32::RED
    );
    let none = Gradient::linear(Pos2::ZERO, pos2(1.0, 0.0), []);
    assert_eq!(Picture::of(|p| p.rect_filled(BOX, 0.0, none)).area(), 0);
}

#[test]
fn dashes_leave_gaps_and_bad_ones_are_ignored() {
    let line = path("M0 12H24");
    let dashed = |dashes: Vec<f32>, offset| {
        let stroke = VectorStroke::new(4.0, Color32::WHITE).dashes(dashes, offset);
        Picture::of(|p| p.stroke(&line, stroke))
    };
    let picture = dashed(vec![4.0, 4.0], 0.0);
    assert_eq!(picture.at(2.0, 12.0), Color32::WHITE);
    assert_eq!(picture.at(6.0, 12.0), Color32::TRANSPARENT);
    assert_eq!(
        dashed(vec![4.0, 4.0], 4.0).at(2.0, 12.0),
        Color32::TRANSPARENT
    );
    for bad in [vec![0.0, 0.0], vec![-1.0, 2.0], vec![f32::NAN]] {
        assert_eq!(dashed(bad, 0.0).at(6.0, 12.0), Color32::WHITE);
    }
}

#[test]
fn an_svg_file_becomes_parts_where_its_groups_put_them() {
    let image = VectorImage::parse(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round">
            <defs><linearGradient id="g" x1="0" x2="1"><stop stop-color="#f00"/><stop offset="1" stop-color="#00f"/></linearGradient></defs>
            <g transform="translate(2 0) scale(2)" opacity="0.5">
                <circle id="ring" cx="5" cy="6" r="3" stroke-width="1.5"/>
            </g>
            <rect id="sky" width="24" height="12" fill="url(#g)" stroke="none"/>
            <path id="check" d="m9 12 2 2 4-4" stroke="#00ff00"/>
        </svg>"##,
    )
    .unwrap();
    assert_eq!(image.view_box(), BOX);
    assert_eq!(image.parts().len(), 3);

    let ring = image.part("ring").unwrap();
    assert_eq!(ring.path.bounding_rect().center().round(), pos2(12.0, 12.0));
    let stroke = ring.stroke.as_ref().unwrap();
    assert_eq!((stroke.width, stroke.cap), (3.0, LineCap::Round));
    // Half of white, for the tint to color.
    assert_eq!(
        stroke.brush,
        Brush::Solid(Color32::from_rgba_unmultiplied(255, 255, 255, 128))
    );

    let sky = Picture::of(|p| p.draw(image.part("sky").unwrap()));
    assert!(sky.at(1.0, 6.0).r() > 230 && sky.at(23.0, 6.0).b() > 230);
    let moved = image.part("sky").unwrap().transform(
        Transform::translate(vec2(0.0, 12.0)) * Transform::rotate(PI).around(pos2(12.0, 6.0)),
    );
    let moved = Picture::of(|p| p.draw(&moved));
    assert!(moved.at(1.0, 18.0).b() > 230, "the gradient turns along");

    let check = image.part("check").unwrap();
    assert!(check.trim(0.0..0.5).path.length() < check.path.length());
    assert!(image.part("nothing").is_none());
}

#[test]
fn files_that_paths_cannot_show_are_refused() {
    let svg = |body: &str| {
        VectorImage::parse(format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9">{body}</svg>"#
        ))
    };
    assert!(matches!(
        VectorImage::parse("<svg"),
        Err(VectorImageError::Invalid(_))
    ));
    for body in [
        r#"<clipPath id="c"><path d="M0 0H4V4Z"/></clipPath><path clip-path="url(#c)" d="M0 0H9V9Z"/>"#,
        r#"<mask id="c"><path d="M0 0H4V4Z"/></mask><path mask="url(#c)" d="M0 0H9V9Z"/>"#,
        r#"<filter id="c"><feGaussianBlur stdDeviation="2"/></filter><path filter="url(#c)" d="M0 0H9V9Z"/>"#,
        r#"<pattern id="c" width="2" height="2" patternUnits="userSpaceOnUse"><path d="M0 0H1V1Z"/></pattern><path fill="url(#c)" d="M0 0H9V9Z"/>"#,
        r#"<path style="mix-blend-mode: multiply" d="M0 0H9V9Z"/>"#,
    ] {
        assert!(
            matches!(svg(body), Err(VectorImageError::Unsupported(_))),
            "{body}"
        );
    }
    assert!(
        svg("<path visibility='hidden' d='M0 0H9V9Z'/>")
            .unwrap()
            .parts()
            .is_empty()
    );
}

#[test]
fn icons_turn_into_parts() {
    let close = VectorImage::try_from(&crate::icon::ICONS.close).unwrap();
    assert_eq!(close.parts().len(), 2);
    assert_eq!(close.size(), vec2(24.0, 24.0));
    assert_eq!(
        VectorImage::try_from(ImageSource::Uri("file://a.svg".into())),
        Err(VectorImageError::NotEmbedded)
    );
}

fn frame(ctx: &Context, draw: impl FnMut(&mut egui::Ui)) -> egui::FullOutput {
    ctx.run_ui(Default::default(), draw)
}

#[test]
fn a_canvas_uploads_only_what_changed_and_lets_go_of_what_is_gone() {
    let ctx = Context::default();
    let circle = Path::circle(pos2(12.0, 12.0), 10.0);
    let run = |drawn: f32, tint: Color32, shown: bool| {
        let mut output = frame(&ctx, |ui| {
            if shown {
                VectorCanvas::new(BOX).tint(tint).show(ui, |p| {
                    p.stroke(&circle.trim(0.0..drawn), Stroke::new(2.0, Color32::WHITE));
                });
            }
        });
        let fonts = egui::TextureId::default();
        let set = output
            .textures_delta
            .set
            .iter()
            .filter(|(id, _)| **id != fonts)
            .count();
        let freed = output.textures_delta.free.len();
        output.textures_delta.clear();
        (set, freed)
    };
    assert_eq!(run(0.5, Color32::WHITE, true), (1, 0));
    assert_eq!(run(0.5, Color32::WHITE, true), (0, 0), "nothing changed");
    assert_eq!(
        run(0.5, Color32::RED, true),
        (0, 0),
        "a tint needs no new one"
    );
    assert_eq!(run(0.6, Color32::RED, true), (1, 0));
    assert_eq!(render::kept_textures(&ctx), 1);
    assert_eq!(run(0.6, Color32::RED, false), (0, 1));
    assert_eq!(render::kept_textures(&ctx), 0);
}

#[test]
fn a_loop_out_of_view_lets_the_app_rest_and_its_time_goes_on() {
    let ctx = Context::default();
    // The time of the clock, and whether egui is asked to draw again.
    let run = |time: f64, run: Run, in_view: bool| {
        let input = egui::RawInput {
            time: Some(time),
            ..Default::default()
        };
        let mut played = 0.0;
        let mut output = ctx.run_ui(input, |ui| {
            if !in_view {
                ui.set_clip_rect(Rect::from_min_size(pos2(5000.0, 5000.0), vec2(9.0, 9.0)));
            }
            played = VectorCanvas::new(BOX).show(ui, |p| p.clock(run)).inner;
        });
        output.textures_delta.clear();
        let delay = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        (played, delay.is_zero())
    };
    assert_eq!(run(1.0, Run::Forever, true), (0.0, true));
    assert_eq!(run(1.5, Run::Forever, true), (0.5, true));
    // Each request draws twice, so the one before still counts here.
    run(2.0, Run::Forever, false);
    assert_eq!(run(2.5, Run::Forever, false), (1.5, false));
    assert_eq!(run(9.0, Run::Forever, true), (8.0, true), "back in view");
    // An end that code may wait for comes out of view too.
    assert_eq!(run(9.5, Run::Until(9.0), false), (8.5, true));
    run(10.5, Run::Until(9.0), false);
    assert_eq!(run(11.0, Run::Until(9.0), false), (9.0, false));
}

#[test]
fn canvases_with_one_id_keep_their_own_pictures() {
    let ctx = Context::default();
    for _ in 0..2 {
        let mut output = frame(&ctx, |ui| {
            for width in [1.0, 2.0] {
                ui.scope_builder(
                    egui::UiBuilder::new().scope_id(egui::Id::unique("same")),
                    |ui| {
                        VectorCanvas::new(BOX).show(ui, |p| {
                            p.stroke(&path("M0 0L9 9"), Stroke::new(width, Color32::WHITE));
                        });
                    },
                );
            }
        });
        output.textures_delta.clear();
    }
    assert_eq!(render::kept_textures(&ctx), 2);
}

#[test]
fn a_canvas_fits_its_view_box_in_the_middle_and_maps_to_the_screen() {
    let ctx = Context::default();
    let mut output = frame(&ctx, |ui| {
        let canvas = VectorCanvas::new(Rect::from_min_max(pos2(-50.0, 0.0), pos2(50.0, 50.0)))
            .size(vec2(200.0, 200.0))
            .show(ui, |p| p.view_box().width());
        assert_eq!(canvas.inner, 100.0);
        let rect = canvas.response.rect;
        assert_eq!(rect.size(), vec2(200.0, 200.0));
        assert!((canvas.to_screen * pos2(0.0, 25.0)).distance(rect.center()) <= 1.0);
        assert!((canvas.to_screen * pos2(50.0, 25.0)).distance(rect.right_center()) <= 1.0);
        let back = canvas.to_screen.inverse() * (canvas.to_screen * pos2(7.0, 9.0));
        assert!(close(back, pos2(7.0, 9.0)));
    });
    output.textures_delta.clear();
}

#[test]
fn odd_sizes_draw_nothing_and_do_not_panic() {
    let ctx = Context::default();
    let mut output = frame(&ctx, |ui| {
        for view_box in [Rect::NOTHING, Rect::ZERO, Rect::NAN, Rect::EVERYTHING] {
            VectorCanvas::new(view_box).show(ui, |p| p.fill(&path(HEART), Color32::WHITE));
        }
        VectorCanvas::new(BOX)
            .size(vec2(0.0, 10.0))
            .show(ui, |p| p.fill(&path(HEART), Color32::WHITE));
        VectorCanvas::new(BOX)
            .size(vec2(0.2, 0.2))
            .show(ui, |p| p.fill(&path(HEART), Color32::WHITE));
    });
    output.textures_delta.clear();
}

#[test]
fn the_same_drawing_is_equal_even_when_made_again() {
    let command = |turn: f32| {
        Command::Fill(
            path(HEART).transform(Transform::rotate(turn)),
            Transform::IDENTITY,
            Color32::RED.into(),
        )
    };
    assert_eq!(command(0.5), command(0.5));
    assert_ne!(command(0.5), command(0.5 + TAU / 2.0));
}
