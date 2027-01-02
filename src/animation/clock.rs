use egui::{Context, Id};

/// How a [`clock`] runs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Run {
    /// Without end, as a loading icon does.
    Forever,
    /// Up to this time in seconds, then stops there: an animation that plays once.
    Until(f64),
    /// Up to the next whole multiple of this many seconds, then stops there: a loop that
    /// ends with the turn it is in rather than halfway through.
    ToMultipleOf(f64),
    /// Stays where it is. It also reads the time before you choose how the clock runs in
    /// this frame.
    Paused,
}

/// Seconds that pass while it runs, without egui: what [`clock`] keeps for you, to keep
/// in your own state. Set `time` to start over or to seek, and scale what you give
/// [`Clock::advance`] to change the speed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Clock {
    pub time: f64,
}

impl Clock {
    /// Moves it by `dt` seconds as `run` says, and returns whether it has further to go.
    pub fn advance(&mut self, run: Run, dt: f64) -> bool {
        let end = match run {
            Run::Forever => f64::INFINITY,
            Run::Until(end) => end,
            Run::ToMultipleOf(period) if period > 0.0 => {
                let turns = self.time / period;
                // A clock that stopped at the end of a turn can be a rounding error past it.
                let whole = turns.round();
                if (turns - whole).abs() < 1e-9 * whole.abs().max(1.0) {
                    return false;
                }
                turns.ceil() * period
            }
            Run::ToMultipleOf(_) | Run::Paused => return false,
        };
        if end.is_nan() || self.time >= end {
            return false;
        }
        self.time = (self.time + dt.max(0.0)).min(end);
        self.time < end
    }
}

/// What [`clock`] keeps between frames.
#[derive(Clone, Copy)]
struct Kept {
    clock: Clock,
    /// The time of the last frame that called it.
    now: f64,
    /// What is left of the time since the frame before. A call that runs takes all of it,
    /// so the clock goes on once in a frame however often it is called.
    dt: f64,
    /// Whether any call of that frame left it running.
    running: bool,
}

fn memory_id(id: Id) -> Id {
    id.with("egui_component_clock")
}

/// Seconds since the clock `id` started, counting only while it runs.
///
/// It is the time that the parts of an animation share: give each part its own stretch of
/// it with [`segment`](super::segment). It starts at 0 on the first call and, as long as
/// it runs, asks egui to draw again.
///
/// It does not know what it is for, so a loop asks even while it is scrolled out of view.
/// On a canvas use [`VectorPainter::clock`](crate::vector::VectorPainter::clock), which
/// lets the app rest then; elsewhere pass [`Run::Paused`] if `ui.is_rect_visible(..)` is
/// false.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use egui_component::animation::{self, Run};
///
/// let loading = true;
/// // Once loading is done, the turn it is in still ends.
/// let run = if loading { Run::Forever } else { Run::ToMultipleOf(1.2) };
/// let turns = animation::clock(ui.ctx(), ui.id().with("spinner"), run) / 1.2;
/// # let _ = turns;
/// # });
/// ```
pub fn clock(ctx: &Context, id: Id, run: Run) -> f64 {
    clock_in_view(ctx, id, run, true)
}

/// [`clock`] for something that may be out of view. A loop then does not ask for frames,
/// though its time goes on. Anything else has an end that code may wait for, so it asks.
pub(crate) fn clock_in_view(ctx: &Context, id: Id, run: Run, in_view: bool) -> f64 {
    let (now, predicted_dt) = ctx.input(|i| (i.time, f64::from(i.predicted_dt)));
    let id = memory_id(id);
    let (time, running) = ctx.data_mut(|d| {
        let kept = d.get_temp_mut_or_insert_with(id, || Kept {
            clock: Clock::default(),
            now,
            dt: 0.0,
            running: false,
        });
        if now != kept.now {
            kept.dt = (now - kept.now).max(0.0);
            // Nothing was drawn while it stood still, so the time since can be long; it
            // goes on with a frame's worth.
            if !kept.running {
                kept.dt = kept.dt.min(predicted_dt);
            }
            kept.now = now;
            kept.running = false;
        }
        let dt = match run {
            Run::Paused => 0.0,
            _ => std::mem::take(&mut kept.dt),
        };
        let running = kept.clock.advance(run, dt);
        kept.running |= running;
        (kept.clock.time, running)
    });
    if running && (in_view || run != Run::Forever) {
        ctx.request_repaint();
    }
    time
}

/// Puts the [`clock`] `id` at `time` seconds: 0 plays its animation again, and a slider's
/// value seeks through it.
pub fn set_clock(ctx: &Context, id: Id, time: f64) {
    let now = ctx.input(|i| i.time);
    let kept = Kept {
        clock: Clock { time },
        now,
        dt: 0.0,
        running: false,
    };
    ctx.data_mut(|d| d.insert_temp(memory_id(id), kept));
    ctx.request_repaint();
}
