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
