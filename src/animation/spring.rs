/// How a value moves toward its target: a weight of `mass` on a spring of `stiffness`,
/// slowed by `damping`.
///
/// With `damping` below `2 * sqrt(stiffness * mass)` the value overshoots and swings
/// back; at or above it, it comes to rest without passing the target. [`Spring::new`]
/// sets the three from a duration and a bounce, which are easier to pick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
}

impl Spring {
    /// No overshoot, settling in about 0.4 s.
    pub const SMOOTH: Self = Self::from_duration_bounce(0.4, 0.0);
    /// A slight overshoot, settling in about 0.3 s. Good for controls.
    pub const SNAPPY: Self = Self::from_duration_bounce(0.3, 0.15);
    /// A visible bounce, settling in about 0.5 s.
    pub const BOUNCY: Self = Self::from_duration_bounce(0.5, 0.3);

    /// A spring of `mass` 1 that takes about `duration` seconds to settle, as SwiftUI's
    /// and Motion's `duration` and `bounce`.
    ///
    /// `bounce` 0 comes to rest without overshooting; toward 1 it bounces more. Below 0
    /// it is slower than that, without overshooting either. It is kept within -1 to 1,
    /// exclusive, and `duration` above 0.
    pub fn new(duration: f32, bounce: f32) -> Self {
        Self::from_duration_bounce(duration.max(0.001), bounce.clamp(-0.999, 0.999))
    }

    const fn from_duration_bounce(duration: f32, bounce: f32) -> Self {
        let omega = 2.0 * std::f32::consts::PI / duration;
        let damping = if bounce >= 0.0 {
            2.0 * omega * (1.0 - bounce)
        } else {
            2.0 * omega / (1.0 + bounce)
        };
        Self {
            stiffness: omega * omega,
            damping,
            mass: 1.0,
        }
    }
}

impl Default for Spring {
    fn default() -> Self {
        Self::SNAPPY
    }
}

/// A value moving with a [`Spring`]: where it is and how fast it moves.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpringState {
    pub value: f32,
    /// In units of `value` per second.
    pub velocity: f32,
}

/// How close to the target counts as at rest, and how slow, per second.
const REST_DISTANCE: f32 = 0.01;
const REST_SPEED: f32 = 0.1;

impl SpringState {
    /// At rest at `value`.
    pub fn new(value: f32) -> Self {
        Self {
            value,
            velocity: 0.0,
        }
    }

    /// Moves `dt` seconds toward `target`. The motion is solved exactly, so one step of
    /// a second ends where sixty steps of a sixtieth do.
    pub fn step(&mut self, spring: Spring, target: f32, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        let mass = f64::from(spring.mass.max(f32::EPSILON));
        let stiffness = f64::from(spring.stiffness.max(0.0));
        let damping = f64::from(spring.damping.max(0.0));
        let t = f64::from(dt);
        let x0 = f64::from(self.value - target);
        let v0 = f64::from(self.velocity);
        if stiffness == 0.0 {
            // No pull toward the target: only damping slows it.
            let decay = (-damping / mass * t).exp();
            let travel = if damping == 0.0 {
                v0 * t
            } else {
                v0 * mass / damping * (1.0 - decay)
            };
            self.value += travel as f32;
            self.velocity = (v0 * decay) as f32;
            return;
        }
        let omega = (stiffness / mass).sqrt();
        let zeta = damping / (2.0 * (stiffness * mass).sqrt());
        let (x, v) = if (zeta - 1.0).abs() < 1e-6 {
            // Critically damped.
            let b = v0 + omega * x0;
            let decay = (-omega * t).exp();
            (decay * (x0 + b * t), decay * (v0 - omega * b * t))
        } else if zeta < 1.0 {
            let a = zeta * omega;
            let omega_d = omega * (1.0 - zeta * zeta).sqrt();
            let b = (v0 + a * x0) / omega_d;
            let (sin, cos) = (omega_d * t).sin_cos();
            let decay = (-a * t).exp();
            (
                decay * (x0 * cos + b * sin),
                decay * ((b * omega_d - a * x0) * cos - (x0 * omega_d + a * b) * sin),
            )
        } else {
            let root = (zeta * zeta - 1.0).sqrt();
            let r1 = -omega * (zeta - root);
            let r2 = -omega * (zeta + root);
            let c2 = (v0 - r1 * x0) / (r2 - r1);
            let c1 = x0 - c2;
            let (e1, e2) = ((r1 * t).exp(), (r2 * t).exp());
            (c1 * e1 + c2 * e2, c1 * r1 * e1 + c2 * r2 * e2)
        };
        self.value = target + x as f32;
        self.velocity = v as f32;
    }

    /// Whether it is within 0.01 of `target` and moves slower than 0.1 a second.
    pub fn is_at_rest(&self, target: f32) -> bool {
        (self.value - target).abs() < REST_DISTANCE && self.velocity.abs() < REST_SPEED
    }
}
