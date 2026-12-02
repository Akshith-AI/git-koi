use crate::leetcode::{Availability, LeetCodeSnapshot};
use chrono::Days;
use std::f64::consts::TAU;

/// Eight seconds at the common 15 FPS export rate, allowing glides and inspection pauses.
pub const BETTA_FRAMES: u32 = 120;
/// Atlas columns keep a five-state loop within a 5120 by 7680 image.
pub const ATLAS_COLUMNS: u32 = 20;
/// Five geometrically distinct fin/gill states for interactive transitions.
pub const FLARE_LEVELS: u32 = 5;

/// Activity influences energy without interpreting missing observations as inactivity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BettaActivity {
    /// Recent accepted submissions or calendar activity were observed.
    Active,
    /// Available calendar observations confirm no activity in a complete seven-day window.
    Quiet,
    /// A complete recent window is unavailable; use neutral swimming.
    Unknown,
}

/// Choose a movement signal as of the snapshot date, never from the current clock.
pub fn betta_activity(snapshot: &LeetCodeSnapshot) -> BettaActivity {
    let Some(start) = snapshot.observed_on.checked_sub_days(Days::new(6)) else {
        return BettaActivity::Unknown;
    };
    if let Availability::Available { data } = &snapshot.recent_accepted
        && data.iter().any(|entry| {
            chrono::DateTime::from_timestamp(entry.timestamp, 0)
                .is_some_and(|stamp| (start..=snapshot.observed_on).contains(&stamp.date_naive()))
        })
    {
        return BettaActivity::Active;
    }
    if let Availability::Available { data } = &snapshot.calendar {
        use chrono::Datelike;
        if data.year == snapshot.observed_on.year() && start.year() == data.year {
            return if data
                .submissions
                .range(start..=snapshot.observed_on)
                .any(|(_, &count)| count > 0)
            {
                BettaActivity::Active
            } else {
                BettaActivity::Quiet
            };
        }
    }
    BettaActivity::Unknown
}

/// A periodic pose. Frame indices wrap and the spread is clamped to zero through one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BettaPose {
    /// Fin wave phase in radians.
    pub phase: f64,
    /// Relative activity amplitude.
    pub energy: f64,
    /// Fin and operculum opening, zero relaxed and one fully flared.
    pub flare: f64,
    /// Horizontal position on the swimming course, in scene pixels.
    pub dx: f64,
    /// Vertical position on the swimming course, in scene pixels.
    pub dy: f64,
    /// Signed horizontal side profile; negative faces left during the return.
    pub projection: f64,
    /// Tangent heading in radians around the swimming course.
    pub pitch: f64,
    /// Camera scale that leaves room to swim around the scene.
    pub scene_scale: f64,
    /// Signed scene-space turn radius; zero selects a straight detail pose.
    pub curve_radius: f64,
}

/// Derive a loop-closing pose without random state or wall-clock reads.
pub fn betta_pose(frame: u32, activity: BettaActivity, flare: f64) -> BettaPose {
    let phase = f64::from(frame % BETTA_FRAMES) / f64::from(BETTA_FRAMES) * TAU;
    let energy = match activity {
        BettaActivity::Active => 1.,
        BettaActivity::Quiet => 0.4,
        BettaActivity::Unknown => 0.7,
    };
    // Three gradual near-stops keep the fish curious without freezing its fins.
    let travel = phase - 0.92 * (3. * phase).sin() / 3.;
    let (position, velocity, acceleration) = exploration_course(travel / TAU);
    let speed = velocity[0].hypot(velocity[1]);
    let curvature = (velocity[0] * acceleration[1] - velocity[1] * acceleration[0]) / speed.powi(3);
    let radius = if curvature.abs() < 1e-6 {
        1e6
    } else {
        curvature.signum() * (1. / curvature.abs()).clamp(60., 1e6)
    };
    BettaPose {
        phase,
        energy,
        flare: if flare.is_finite() {
            flare.clamp(0., 1.)
        } else {
            0.
        },
        dx: position[0],
        dy: position[1],
        projection: 1.,
        pitch: velocity[1].atan2(velocity[0]),
        scene_scale: 0.48,
        curve_radius: radius,
    }
}

// A periodic C2-continuous B-spline visits edges and interior inspection points.
// Analytic derivatives keep heading and body curvature smooth through every turn.
fn exploration_course(progress: f64) -> ([f64; 2], [f64; 2], [f64; 2]) {
    const POINTS: [[f64; 2]; 8] = [
        [-50., -32.],
        [-6., -49.],
        [48., -22.],
        [14., 8.],
        [45., 42.],
        [-8., 45.],
        [-49., 20.],
        [0., -2.],
    ];
    let parameter = progress.rem_euclid(1.) * POINTS.len() as f64;
    let segment = parameter.floor() as usize;
    let t = parameter - parameter.floor();
    let u = 1. - t;
    let points = [0, 1, 2, 3].map(|i| POINTS[(segment + i) % POINTS.len()]);
    let weights = [
        u * u * u,
        3. * t * t * t - 6. * t * t + 4.,
        -3. * t * t * t + 3. * t * t + 3. * t + 1.,
        t * t * t,
    ];
    let derivative = [
        -3. * u * u,
        9. * t * t - 12. * t,
        -9. * t * t + 6. * t + 3.,
        3. * t * t,
    ];
    let second = [6. * u, 18. * t - 12., -18. * t + 6., 6. * t];
    let evaluate = |weights: [f64; 4]| {
        [0, 1].map(|axis| {
            points
                .iter()
                .zip(weights)
                .map(|(p, w)| p[axis] * w / 6.)
                .sum()
        })
    };
    (evaluate(weights), evaluate(derivative), evaluate(second))
}

/// A brief, smooth display once per exported swim loop; relaxed at the seam.
/// Interactive callers can instead use explicit flare levels in `betta_pose`.
pub fn betta_flare(frame: u32) -> f64 {
    let seconds = f64::from(frame % BETTA_FRAMES) / 15.;
    if !(5.0..6.8).contains(&seconds) {
        return 0.;
    }
    let opening = ((seconds - 5.) / 0.4).clamp(0., 1.);
    let closing = ((6.8 - seconds) / 0.7).clamp(0., 1.);
    let amount = opening.min(closing);
    amount * amount * (3. - 2. * amount)
}
