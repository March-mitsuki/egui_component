use super::{Draw, with_state};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, emath::easing, pos2, vec2};
use egui_component::{
    animation::{self, Easing, Run, Spring, animate, keyframes, segment},
    components::{badge::Badge, button::Button, slider::Slider},
    icon::lucide,
    theme,
    vector::{Gradient, LineCap, LineJoin, Morph, Path, Transform, VectorCanvas, VectorImage, VectorStroke},
};
use std::{
    f32::consts::{PI, TAU},
    sync::{Arc, LazyLock},
};

pub const EXAMPLES: &[(&str, Draw)] = &[
    ("preview", preview),
    ("drawing", drawing),
    ("drag", drag),
    ("looping", looping),
    ("morph", morph),
    ("track", track),
    ("lettering", lettering),
    ("stars", stars),
    ("loading", loading),
];

pub fn preview(ui: &mut egui::Ui) {
    static ICON: LazyLock<VectorImage> = LazyLock::new(|| VectorImage::try_from(lucide::SAILBOAT).unwrap());

    let id = ui.scope_id().with("clock");
    let time = animation::clock(ui.ctx(), id, Run::Until(1.4));
    let icon = VectorCanvas::new(ICON.view_box())
        .size(vec2(120.0, 120.0))
        .tint(theme::current(ui).colors.primary.l6)
        .sense(Sense::click())
        .aria_label("Draw again")
        .show(ui, |p| {
            for (i, part) in ICON.parts().iter().enumerate() {
                let start = i as f64 * 0.3;
                let drawn = segment(time, start..=start + 0.8, Easing::CubicInOut);
                p.draw(&part.trim(0.0..drawn));
            }
        });
    if icon.response.clicked() {
        animation::set_clock(ui.ctx(), id, 0.0);
    }
}

pub fn drawing(ui: &mut egui::Ui) {
    let colors = theme::current(ui).colors;
    let palette = [colors.red.l5, colors.green.l5, colors.blue.l5];
    let id = ui.scope_id().with("clock");
    let spring = Spring::new(1.2, 0.0);
    let time = animation::clock(ui.ctx(), id, Run::Until(1.5 + spring.settle_time()));

    let view_box = Rect::from_min_size(Pos2::ZERO, vec2(300.0, 200.0));
    VectorCanvas::new(view_box).show(ui, |p| {
        for row in 0..2 {
            let y = 50.0 + row as f32 * 100.0;
            let cell = |x: f32| Rect::from_center_size(pos2(x, y), vec2(64.0, 64.0));
            let cross = cell(150.0);
            // Each shape with its column: a later one starts later, and so does the next row.
            let shapes = [
                (0.0, Path::circle(pos2(50.0, y), 32.0)),
                (1.0, Path::line(cross.left_top(), cross.right_bottom())),
                (1.5, Path::line(cross.left_bottom(), cross.right_top())),
                (2.0, Path::rect(cell(250.0), 10.0)),
            ];
            for (column, path) in shapes {
                let drawn = spring.at(time - 0.4 * (column + row as f64 * 0.75));
                let color = palette[(column as usize + row) % palette.len()];
                p.stroke(&path.trim(0.0..drawn), VectorStroke::new(7.0, color).cap(LineCap::Round));
            }
        }
    });
    if ui.add(Button::new("Replay")).clicked() {
        animation::set_clock(ui.ctx(), id, 0.0);
    }
}

pub fn drag(ui: &mut egui::Ui) {
    let id = ui.scope_id().with("offset");
    with_state(ui, 0.0, |ui, x: &mut f32| {
        let colors = theme::current(ui).colors;
        let stops = |pick: fn(&theme::Color) -> Color32| {
            [(-70.0, pick(&colors.red)), (0.0, pick(&colors.blue)), (70.0, pick(&colors.green))]
        };
        let (top, bottom) = (keyframes(*x, &stops(|c| c.l4)), keyframes(*x, &stops(|c| c.l6)));
        let area = Rect::from_center_size(Pos2::ZERO, vec2(300.0, 180.0));

        let canvas = VectorCanvas::new(area).sense(Sense::drag()).aria_label("Accept or refuse").show(ui, |p| {
            let ground = Gradient::linear(area.center_top(), area.center_bottom(), [(0.0, top), (1.0, bottom)]);
            p.rect_filled(area, 16.0, ground);
            p.with_transform(Transform::translate(vec2(*x, 0.0)), |p| {
                p.rect_filled(Rect::from_center_size(Pos2::ZERO, vec2(100.0, 100.0)), 16.0, Color32::WHITE);
                let line = VectorStroke::new(4.0, bottom).cap(LineCap::Round).join(LineJoin::Round);
                p.stroke(&Path::circle(Pos2::ZERO, 34.0), line.clone());
                // Dragged to the right a check mark is drawn, to the left the two lines of a cross.
                let check = Path::polyline([pos2(-15.0, 1.0), pos2(-4.0, 12.0), pos2(15.0, -11.0)]);
                let (falling, rising) = (
                    Path::line(pos2(-12.0, -12.0), pos2(12.0, 12.0)),
                    Path::line(pos2(12.0, -12.0), pos2(-12.0, 12.0)),
                );
                p.stroke(&check.trim(0.0..egui::remap_clamp(*x, 8.0..=70.0, 0.0..=1.0)), line.clone());
                p.stroke(&falling.trim(0.0..egui::remap_clamp(*x, -8.0..=-40.0, 0.0..=1.0)), line.clone());
                p.stroke(&rising.trim(0.0..egui::remap_clamp(*x, -36.0..=-70.0, 0.0..=1.0)), line);
            });
        });

        if canvas.response.dragged() {
            // It follows half as far as the pointer goes, as if on a rubber band.
            *x = (*x + canvas.response.drag_delta().x * 0.5).clamp(-85.0, 85.0);
            animation::set(ui.ctx(), id, *x);
        } else {
            *x = animate(ui.ctx(), id, 0.0, Spring::BOUNCY);
        }
    });
}

pub fn looping(ui: &mut egui::Ui) {
    static EIGHT: LazyLock<Path> =
        LazyLock::new(|| Path::parse("M150 60C180 15 270 0 270 60S180 105 150 60S30 0 30 60S120 105 150 60Z").unwrap());
    let colors = theme::current(ui).colors;
    with_state(ui, 0.25, |ui, length: &mut f32| {
        let turn = animation::clock(ui.ctx(), ui.scope_id().with("clock"), Run::Forever) / 2.0;
        let start = turn.fract() as f32;
        VectorCanvas::new(Rect::from_min_size(Pos2::ZERO, vec2(300.0, 120.0))).show(ui, |p| {
            p.stroke(&EIGHT, Stroke::new(2.0, colors.gray.l3));
            // Past 1 it goes on from the start, as the path is closed.
            let part = EIGHT.trim(start..start + *length);
            p.stroke(&part, VectorStroke::new(6.0, colors.primary.l6).cap(LineCap::Round));
        });
        ui.add(Slider::new(length, 0.0..=1.0).aria_label("Length"));
    });
}

pub fn morph(ui: &mut egui::Ui) {
    static MORPHS: LazyLock<Vec<Morph>> = LazyLock::new(|| {
        let star = (0..10).map(|i| {
            let radius = if i % 2 == 0 { 44.0 } else { 19.0 };
            pos2(50.0, 53.0) + radius * egui::Vec2::angled(i as f32 * PI / 5.0 - PI / 2.0)
        });
        let shapes = [
            Path::parse("M50 90C14 62 8 44 8 32A21 21 0 0 1 50 26A21 21 0 0 1 92 32C92 44 86 62 50 90Z").unwrap(),
            Path::parse("M58 6L18 56H46L40 94L82 42H54Z").unwrap(),
            Path::polygon(star),
            // With a hole, which opens from a point.
            Path::parse("M50 8A42 42 0 1 1 49.9 8ZM50 32A18 18 0 1 0 50.1 32Z").unwrap(),
            Path::parse("M50 6C64 28 80 42 80 62A30 30 0 0 1 20 62C20 42 36 28 50 6Z").unwrap(),
        ];
        let next = shapes.iter().cycle().skip(1);
        shapes.iter().zip(next).map(|(from, to)| Morph::new(from, to)).collect()
    });
    let colors = theme::current(ui).colors;
    let palette = [colors.red, colors.yellow, colors.orange, colors.green, colors.blue];

    let time = animation::clock(ui.ctx(), ui.scope_id().with("clock"), Run::Forever) / 1.2;
    let shape = time as usize % MORPHS.len();
    // Each turn rests on a shape for a while, then goes on to the next.
    let t = segment(time.fract(), 0.3..=1.0, Easing::CubicInOut);
    let next = palette[(shape + 1) % palette.len()].l4;
    let color = keyframes(t, &[(0.0, palette[shape].l4), (1.0, next)]);
    VectorCanvas::new(Rect::from_min_size(Pos2::ZERO, vec2(100.0, 100.0)))
        .size(vec2(180.0, 180.0))
        .show(ui, |p| p.fill(&MORPHS[shape].at(t), color));
}

pub fn track(ui: &mut egui::Ui) {
    static TRACK: LazyLock<Path> = LazyLock::new(|| {
        Path::parse("M60 130C10 130 10 60 50 60S90 20 130 20H250C300 20 300 70 260 70S200 80 210 105S160 130 130 130Z")
            .unwrap()
    });
    let colors = theme::current(ui).colors;
    let time = animation::clock(ui.ctx(), ui.scope_id().with("clock"), Run::Forever) / 5.0;
    let along = time.fract() as f32;
    let car = TRACK.point_at(along);

    let canvas = VectorCanvas::new(Rect::from_min_size(Pos2::ZERO, vec2(310.0, 150.0))).show(ui, |p| {
        p.stroke(&TRACK, Stroke::new(3.0, colors.gray.l3));
        p.stroke(&TRACK.trim(0.0..along), Stroke::new(3.0, colors.primary.l6));
        // Drawn around the origin, turned the way the track goes, then put on it.
        p.with_transform(Transform::translate(car.pos.to_vec2()) * Transform::rotate(car.angle()), |p| {
            p.rect_filled(Rect::from_center_size(Pos2::ZERO, vec2(20.0, 11.0)), 3.5, colors.fg.base);
            p.rect_filled(Rect::from_center_size(pos2(3.0, 0.0), vec2(5.0, 8.0)), 1.5, colors.bg.base);
        });
    });
    // Any widget can go along too: the canvas tells where the car is on screen.
    let above = canvas.to_screen * car.pos - vec2(0.0, 20.0);
    ui.place(Rect::from_center_size(above, vec2(60.0, 20.0)), Badge::new(format!("{:.0}%", along * 100.0)));
}

pub fn lettering(ui: &mut egui::Ui) {
    static LETTERS: LazyLock<VectorImage> = LazyLock::new(|| {
        VectorImage::parse(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 250 110" fill="none"
                stroke="currentColor" stroke-width="5" stroke-linecap="round" stroke-linejoin="round">
                <path d="M14 50H60A23 23 0 1 0 52 67"/>
                <circle cx="102" cy="50" r="23"/>
                <path d="M125 27V76A23 23 0 0 1 84 90"/>
                <path d="M146 27V53A20 20 0 0 0 186 53V27V73"/>
                <path d="M214 27V73"/>
                <circle cx="214" cy="12" r="2"/>
            </svg>"#,
        )
        .unwrap()
    });
    let time = animation::clock(ui.ctx(), ui.scope_id().with("clock"), Run::Forever);
    VectorCanvas::new(LETTERS.view_box()).tint(theme::current(ui).colors.fg.base).show(ui, |p| {
        for (i, part) in LETTERS.parts().iter().enumerate() {
            // One second to draw it on, one to take it away from where it started.
            let time = (time - i as f64 * 0.1).max(0.0) % 2.0;
            let end = segment(time, 0.0..=1.0, Easing::QuadraticInOut);
            let start = segment(time, 1.0..=2.0, Easing::QuadraticInOut);
            p.draw(&part.trim(start..end));
        }
    });
}

pub fn stars(ui: &mut egui::Ui) {
    fn star(turn: u64) -> Path {
        // As good as random, but the same each time.
        let random = egui::Id::unique(("star", turn)).value();
        let points = 4 + 2 * (random % 30);
        let inner = 10.0 + (random / 64 % 40) as f32;
        Path::polygon((0..points).map(|i| {
            let angle = TAU * i as f32 / points as f32 - PI / 2.0;
            (if i % 2 == 0 { 56.0 } else { inner } * egui::Vec2::angled(angle)).to_pos2()
        }))
    }
    let time = animation::clock(ui.ctx(), ui.scope_id().with("clock"), Run::Forever) / 0.8;
    let turn = time as u64;
    with_state(ui, (0, Arc::new(Morph::new(&star(0), &star(1)))), |ui, (of, morph)| {
        if *of != turn {
            // The last turn has ended: go on from the shape it came to.
            *morph = Arc::new(Morph::new(&morph.at(1.0), &star(turn + 1)));
            *of = turn;
        }
        let t = Easing::CircularInOut.apply(time.fract() as f32);
        let line = VectorStroke::new(2.0, theme::current(ui).colors.primary.l6).join(LineJoin::Round);
        VectorCanvas::new(Rect::from_center_size(Pos2::ZERO, vec2(124.0, 124.0)))
            .size(vec2(180.0, 180.0))
            .show(ui, |p| p.stroke(&morph.at(t), line));
    });
}

pub fn loading(ui: &mut egui::Ui) {
    const INK: Color32 = Color32::from_rgb(27, 28, 30);
    const PAPER: Color32 = Color32::from_rgb(250, 250, 248);
    const ORANGE: Color32 = Color32::from_rgb(255, 96, 47);
    const TURN: f64 = 0.96;
    static U: LazyLock<Path> = LazyLock::new(|| {
        Path::parse(
            "M17 30H29V52C29 57.8 31.7 60.5 36.5 60.5C41.6 60.5 45 56.8 45 51V30H57V69H45.7V64.2\
             C43 68 38.7 70 33 70C22.8 70 17 63.8 17 53.5Z",
        )
        .unwrap()
    });
    static EDGE: LazyLock<Path> = LazyLock::new(|| {
        Path::parse(
            "M49 91H74A17 17 0 0 0 91 74V26A17 17 0 0 0 74 9H26A17 17 0 0 0 9 26V74\
             A17 17 0 0 0 26 91Z",
        )
        .unwrap()
    });
    static PEN: LazyLock<Path> = LazyLock::new(|| Path::parse("M51 26V51C51 60 45 65 36 65Q23 65 23 52V26").unwrap());

    ui.horizontal(|ui| {
        for (mark, name) in ["Around the edge", "Along the letter", "Three bars"].into_iter().enumerate() {
            let (clock, lead) = (ui.scope_id().with(("clock", mark)), ui.scope_id().with(("lead", mark)));
            with_state(ui, true, |ui, busy: &mut bool| {
                // It leads in, goes around while busy, ends the turn it is in and leads out.
                let turns = animation::clock(ui.ctx(), clock, Run::Paused) / TURN;
                let turning = (turns - turns.round()).abs() > 1e-6;
                let q = ui.ctx().animate_bool_with_time_and_easing(lead, *busy || turning, 0.24, easing::sin_in_out);
                let run = match *busy {
                    true if q < 1.0 => Run::Paused,
                    true => Run::Forever,
                    false => Run::ToMultipleOf(TURN),
                };
                let turn = (animation::clock(ui.ctx(), clock, run) / TURN).fract() as f32;
                let wave = |turns: f32| 0.5 - 0.5 * (turns * TAU).cos();

                let canvas = VectorCanvas::new(Rect::from_min_size(Pos2::ZERO, vec2(100.0, 100.0)))
                    .size(vec2(72.0, 72.0))
                    .sense(Sense::click())
                    .aria_label(name);
                let response = canvas.show(ui, |p| {
                    p.rect_filled(p.view_box(), 24.0, INK);
                    let u = U.translate(vec2(if mark == 2 { 0.0 } else { 13.0 * q }, 0.0));
                    p.fill(&u, PAPER);
                    match mark {
                        0 => {
                            let length = 21.0 - 5.0 * q + 78.0 * wave(turn);
                            let from = -(length - 21.0 + 5.0 * q) * 0.44 / EDGE.length();
                            let start = turn - 0.26 * (turn * TAU).sin() / TAU + from;
                            let line = EDGE.trim(start..start + length / EDGE.length());
                            let line = line.translate(vec2(14.0 * (1.0 - q * q), -27.0 * (1.0 - q)));
                            p.stroke(&line, Stroke::new(10.0 - 2.8 * q, ORANGE));
                        }
                        1 => {
                            let length = (27.0 + 11.0 * (turn * TAU).sin().powi(2)) / PEN.length();
                            let start = (-17.0 + 91.0 * wave(turn)) / PEN.length();
                            let ink = PEN.trim(start..start + length).translate(vec2(13.0 * q, 0.0));
                            p.with_clip(&u, |p| p.stroke(&ink, Stroke::new(15.0, ORANGE.gamma_multiply(q))));
                            let rest = Path::line(pos2(63.0 + 6.0 * q, 64.0), pos2(84.0 - 15.0 * q, 64.0));
                            p.stroke(&rest, Stroke::new(10.0, ORANGE));
                        }
                        _ => {
                            for i in 0..3 {
                                let i = i as f32;
                                let height = 10.0 + 19.0 * q * wave(turn * 2.0 - i * 0.21).powf(1.65);
                                let left = 63.0 + 7.0 * i + q * (i - 1.0);
                                let size = vec2(7.0 - 1.4 * q, height);
                                p.rect_filled(Rect::from_min_size(pos2(left, 69.0 - height), size), 0.0, ORANGE);
                            }
                        }
                    }
                });
                if response.response.clicked() {
                    *busy = !*busy;
                }
            });
        }
    });
}
