use super::*;

fn settle(spring: Spring, steps: usize, dt: f32) -> SpringState {
    let mut state = SpringState::new(0.0);
    for _ in 0..steps {
        state.step(spring, 100.0, dt);
    }
    state
}

#[test]
fn one_long_step_ends_where_many_short_ones_do() {
    for spring in [
        Spring::SMOOTH,
        Spring::SNAPPY,
        Spring::BOUNCY,
        Spring::new(0.3, -0.5),
    ] {
        let one = settle(spring, 1, 0.25);
        let many = settle(spring, 60, 0.25 / 60.0);
        assert!((one.value - many.value).abs() < 1e-3, "{spring:?}");
        assert!((one.velocity - many.velocity).abs() < 1e-2, "{spring:?}");
    }
}

#[test]
fn bounce_decides_whether_it_overshoots() {
    let peak = |spring: Spring| {
        let mut state = SpringState::new(0.0);
        let mut peak: f32 = 0.0;
        for _ in 0..240 {
            state.step(spring, 100.0, 1.0 / 120.0);
            peak = peak.max(state.value);
        }
        peak
    };
    assert!(peak(Spring::SMOOTH) <= 100.0 + 1e-3);
    assert!(peak(Spring::new(0.3, -0.5)) <= 100.0 + 1e-3);
    assert!(peak(Spring::SNAPPY) > 100.5);
    assert!(peak(Spring::BOUNCY) > peak(Spring::SNAPPY));
}

#[test]
fn it_settles_in_about_its_duration() {
    for (duration, bounce) in [(0.3, 0.0), (0.5, 0.15), (0.4, 0.3)] {
        let spring = Spring::new(duration, bounce);
        let state = settle(spring, 1, duration * 2.0);
        assert!(state.is_at_rest(100.0) || (state.value - 100.0).abs() < 0.5);
        let early = settle(spring, 1, duration * 0.25);
        assert!(early.value < 90.0, "{duration} {bounce} {early:?}");
    }
}

#[test]
fn a_velocity_carries_on_when_the_target_changes() {
    let mut state = SpringState::new(0.0);
    state.step(Spring::SMOOTH, 100.0, 0.1);
    assert!(state.velocity > 0.0);
    // Pulled back, it keeps moving forward for a moment.
    let before = state.value;
    state.step(Spring::SMOOTH, 0.0, 1.0 / 120.0);
    assert!(state.value > before);
}

fn frame(ctx: &Context, time: f64, run: impl FnMut(&mut egui::Ui)) -> bool {
    let mut run = run;
    let mut output = ctx.run_ui(
        egui::RawInput {
            time: Some(time),
            ..Default::default()
        },
        |ui| run(ui),
    );
    output.textures_delta.clear();
    output
        .viewport_output
        .values()
        .any(|v| v.repaint_delay == std::time::Duration::ZERO)
}

#[test]
fn animate_starts_at_its_target_and_moves_by_time() {
    let ctx = Context::default();
    let id = Id::unique("value");
    let mut value = 0.0;
    frame(&ctx, 0.0, |ui| {
        value = animate(ui.ctx(), id, 10.0, Spring::SMOOTH);
    });
    assert_eq!(value, 10.0);
    let mut values = vec![];
    for (i, time) in [0.1, 0.1, 0.2, 2.0, 3.0].into_iter().enumerate() {
        let repaint = frame(&ctx, time, |ui| {
            values.push(animate(ui.ctx(), id, 110.0, Spring::SMOOTH));
            // A second call in the same frame does not move it again.
            assert_eq!(animate(ui.ctx(), id, 110.0, Spring::SMOOTH), values[i]);
        });
        // egui itself draws once more after a frame that asked to be drawn again.
        if time != 2.0 {
            assert_eq!(repaint, time < 2.0, "{time}");
        }
    }
    // Starting from rest, the first step is one frame long however long it rested.
    let mut expected = SpringState::new(10.0);
    expected.step(Spring::SMOOTH, 110.0, 1.0 / 60.0);
    assert_eq!(values[0], expected.value);
    assert_eq!(values[1], values[0]);
    assert!(values[2] > values[1] && values[2] < 110.0);
    assert_eq!(values[3], 110.0);
}

#[test]
fn rects_move_by_their_corners() {
    let ctx = Context::default();
    let id = Id::unique("rect");
    let from = Rect::from_min_size(Pos2::ZERO, Vec2::splat(10.0));
    let to = Rect::from_min_size(Pos2::new(100.0, 0.0), Vec2::splat(30.0));
    frame(&ctx, 0.0, |ui| {
        animate_rect(ui.ctx(), id, from, Spring::SMOOTH);
    });
    let mut rect = Rect::NOTHING;
    frame(&ctx, 0.1, |ui| {
        rect = animate_rect(ui.ctx(), id, to, Spring::SMOOTH)
    });
    assert!(rect.left() > 0.0 && rect.left() < 100.0);
    assert!(rect.width() > 10.0 && rect.width() < 30.0);
    assert_eq!(rect.top(), 0.0);
}

#[test]
fn a_value_that_rested_long_still_moves_when_its_target_changes() {
    let ctx = Context::default();
    let id = Id::unique("rested");
    frame(&ctx, 0.0, |ui| {
        animate(ui.ctx(), id, 0.0, Spring::SMOOTH);
    });
    let mut value = 0.0;
    frame(&ctx, 30.0, |ui| {
        value = animate(ui.ctx(), id, 1.0, Spring::SMOOTH)
    });
    assert!(value > 0.0 && value < 0.5, "{value}");
}

#[test]
fn a_value_that_was_set_moves_on_from_there() {
    let ctx = egui::Context::default();
    let id = egui::Id::unique("set");
    let frame = |set: Option<f32>, target: f32| {
        let mut value = 0.0;
        ctx.run_ui(Default::default(), |ui| {
            if let Some(at) = set {
                super::set(ui.ctx(), id, at);
            }
            value = super::animate(ui.ctx(), id, target, Spring::SMOOTH);
        })
        .drop_without_applying_deltas();
        value
    };
    assert_eq!(frame(None, 0.0), 0.0);
    assert_eq!(frame(Some(50.0), 50.0), 50.0, "at once");
    frame(None, 100.0);
    let moving = frame(None, 100.0);
    assert!(moving > 50.0 && moving < 100.0, "{moving}");
    assert_eq!(frame(Some(20.0), 20.0), 20.0, "and it is at rest there");
    assert_eq!(frame(None, 20.0), 20.0);
}

#[test]
fn a_spring_at_a_time_is_where_the_same_spring_would_be() {
    for spring in [
        Spring::SMOOTH,
        Spring::SNAPPY,
        Spring::BOUNCY,
        Spring::new(0.3, -0.5),
    ] {
        assert_eq!(spring.at(-1.0), 0.0);
        assert_eq!(spring.at(0.0), 0.0);
        assert_eq!(spring.at(f64::NAN), 0.0);
        let mut state = SpringState::new(0.0);
        for _ in 0..6 {
            state.step(spring, 1.0, 1.0 / 60.0);
        }
        assert!((spring.at(0.1) - state.value).abs() < 1e-3, "{spring:?}");
        let end = spring.settle_time();
        assert!((0.1..4.0).contains(&end), "{spring:?} {end}");
        // At 1 from then on, and next to it just before: no visible jump.
        for later in [0.0, 0.01, 0.1, 1.0, 100.0] {
            assert_eq!(spring.at(end + later), 1.0, "{spring:?} {later}");
        }
        assert!((spring.at(end - 0.01) - 1.0).abs() < 0.002, "{spring:?}");
    }
    let endless = Spring {
        stiffness: 100.0,
        damping: 0.0,
        mass: 1.0,
    };
    assert_eq!(endless.settle_time(), f64::INFINITY);
    let slack = Spring {
        stiffness: 0.0,
        damping: 1.0,
        mass: 1.0,
    };
    assert_eq!(slack.settle_time(), f64::INFINITY);
}

#[test]
fn a_clock_runs_as_told() {
    let mut clock = Clock::default();
    assert!(clock.advance(Run::Forever, 0.7));
    assert!(!clock.advance(Run::Paused, 1.0));
    assert_eq!(clock.time, 0.7);
    // The turn it is in ends, and it stays at its end.
    assert!(clock.advance(Run::ToMultipleOf(0.3), 0.1));
    assert!(!clock.advance(Run::ToMultipleOf(0.3), 5.0));
    assert!((clock.time - 0.9).abs() < 1e-12);
    for _ in 0..3 {
        assert!(!clock.advance(Run::ToMultipleOf(0.3), 5.0));
        assert!((clock.time - 0.9).abs() < 1e-12);
    }
    assert!(!clock.advance(Run::Until(1.5), 5.0));
    assert_eq!(clock.time, 1.5);
    // It never goes back.
    assert!(!clock.advance(Run::Until(1.0), 0.1));
    assert_eq!(clock.time, 1.5);
    assert!(!clock.advance(Run::ToMultipleOf(0.0), 0.1));
    assert!(!clock.advance(Run::Until(f64::NAN), 0.1));
    assert_eq!(Clock::default(), Clock { time: 0.0 });
    assert!(
        !Clock::default().advance(Run::ToMultipleOf(1.0), 0.1),
        "0 is a whole turn"
    );
}

#[test]
fn a_clock_stops_on_every_whole_turn_it_can_reach() {
    for period in [0.1, 0.3, 0.96, 1.2, 7.0] {
        for turns in 1..2000 {
            let mut clock = Clock {
                time: f64::from(turns) * period,
            };
            let before = clock.time;
            assert!(
                !clock.advance(Run::ToMultipleOf(period), 1.0),
                "{period} {turns}"
            );
            assert_eq!(clock.time, before);
        }
    }
}

/// Runs one frame at `time` and says whether egui was asked for another soon.
fn at<R>(ctx: &egui::Context, time: f64, mut f: impl FnMut(&egui::Context) -> R) -> (R, bool) {
    let input = egui::RawInput {
        time: Some(time),
        ..Default::default()
    };
    let mut result = None;
    let mut output = ctx.run_ui(input, |ui| result = Some(f(ui.ctx())));
    output.textures_delta.clear();
    let delay = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
    (result.unwrap(), delay < std::time::Duration::from_secs(1))
}

#[test]
fn the_clock_of_a_context_repaints_only_while_it_runs() {
    let ctx = egui::Context::default();
    let id = egui::Id::unique("clock");
    let run = |time, run| at(&ctx, time, |ctx| clock(ctx, id, run));
    assert_eq!(run(10.0, Run::Until(0.5)).0, 0.0);
    let (time, _) = run(10.1, Run::Until(0.5));
    assert!((time - 0.1).abs() < 0.02, "{time}");
    for i in 0..5 {
        run(10.2 + f64::from(i) * 0.2, Run::Until(0.5));
    }
    assert_eq!(run(12.0, Run::Until(0.5)).0, 0.5);
    for i in 0..4 {
        run(12.1 + f64::from(i) * 0.1, Run::Paused);
    }
    assert!(!run(12.6, Run::Paused).1, "at rest nothing is drawn again");
    // A minute later it goes on from where it stood, not from a minute on.
    let (time, repaint) = run(72.0, Run::Forever);
    assert!(time < 0.6 && repaint, "{time} {repaint}");
    at(&ctx, 72.1, |ctx| set_clock(ctx, id, 0.0));
    assert!(run(72.2, Run::Forever).0 < 0.05);
}

#[test]
fn a_segment_is_exact_at_its_ends_and_outside() {
    for easing in Easing::ALL {
        assert_eq!(segment(-1.0, 0.5..=1.0, easing), 0.0, "{easing:?}");
        assert_eq!(segment(0.5, 0.5..=1.0, easing), 0.0, "{easing:?}");
        assert_eq!(segment(1.0, 0.5..=1.0, easing), 1.0, "{easing:?}");
        assert_eq!(segment(9.0, 0.5..=1.0, easing), 1.0, "{easing:?}");
    }
    assert_eq!(segment(0.75, 0.5..=1.0, Easing::Linear), 0.5);
    assert_eq!(segment(0.5, 1.0..=1.0, Easing::Linear), 0.0);
    assert_eq!(segment(1.0, 1.0..=1.0, Easing::Linear), 1.0);
}

#[test]
fn keyframes_blend_between_neighbors() {
    use egui::{Color32, pos2};
    let stops = [(-100.0, 0.0), (0.0, 1.0), (100.0, 5.0)];
    for (at, value) in [
        (-200.0, 0.0),
        (-50.0, 0.5),
        (0.0, 1.0),
        (25.0, 2.0),
        (100.0, 5.0),
        (1e9, 5.0),
    ] {
        assert_eq!(keyframes(at, &stops), value, "{at}");
    }
    assert_eq!(keyframes(f32::NAN, &stops), 0.0);
    assert_eq!(keyframes(3.0, &[(0.0, 7.0)]), 7.0);
    // Two stops in one place are a jump.
    let jump = [(0.0, 0.0), (1.0, 1.0), (1.0, 3.0), (2.0, 4.0)];
    assert_eq!(keyframes(1.0, &jump), 3.0);
    let gray = keyframes(0.5, &[(0.0, Color32::BLACK), (1.0, Color32::WHITE)]);
    assert!(gray.r().abs_diff(128) <= 1);
    assert_eq!(
        keyframes(0.5, &[(0.0, pos2(0.0, 2.0)), (1.0, pos2(4.0, 4.0))]),
        pos2(2.0, 3.0)
    );
}

#[test]
fn a_short_way_ends_without_a_jump() {
    // From 0 to 1, as the part of a path that is drawn: the last step before it rests
    // must be too small to see.
    let ctx = egui::Context::default();
    let id = egui::Id::unique("progress");
    at(&ctx, 0.0, |ctx| animate(ctx, id, 0.0, Spring::SMOOTH));
    let mut before = 0.0;
    for frame in 1..600 {
        let time = f64::from(frame) / 120.0;
        let (value, _) = at(&ctx, time, |ctx| animate(ctx, id, 1.0, Spring::SMOOTH));
        if value == 1.0 {
            assert!(1.0 - before < 0.001, "{before}");
            assert!(time < 1.5, "{time}");
            return;
        }
        before = value;
    }
    panic!("it never came to rest");
}

#[test]
fn a_clock_can_be_read_before_it_runs_in_a_frame() {
    let ctx = egui::Context::default();
    let id = egui::Id::unique("clock");
    let read_first = |time| {
        at(&ctx, time, |ctx| {
            let before = clock(ctx, id, Run::Paused);
            (before, clock(ctx, id, Run::Forever))
        })
    };
    let run_first = |time| {
        at(&ctx, time, |ctx| {
            clock(ctx, id, Run::Forever);
            (clock(ctx, id, Run::Forever), clock(ctx, id, Run::Paused))
        })
    };
    let close = |(a, b): (f64, f64), to: (f64, f64)| {
        assert!(
            (a - to.0).abs() < 1e-9 && (b - to.1).abs() < 1e-9,
            "{a} {b}, not {to:?}"
        );
    };
    close(read_first(1.0).0, (0.0, 0.0));
    close(read_first(1.1).0, (0.0, 0.1));
    close(read_first(1.3).0, (0.1, 0.3));
    // The order does not matter, and it goes on once a frame.
    close(run_first(1.4).0, (0.4, 0.4));
    close(run_first(1.6).0, (0.6, 0.6));
}
