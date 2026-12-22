//! The poses SARRUSOPHONE's T. rex moves through (the design's rig sheet). Angles are against the horizon, in degrees;
//! the legs are not here, because feet are planted on the floor and the legs only reach for them.

use super::rig::Pose;

/// The weight on the left foot, the right one leaving: the first STOMP.
pub(super) const STRIDE_L: Pose = Pose {
    dx: 0.0,
    dz: -0.06,
    pitch: -2.0,
    neck: [35.0, 55.0, 10.0],
    nyaw: 0.0,
    skull: [-6.0, 0.0],
    jaw: 14.0,
    arm: [-60.0, 10.0],
    elbow: 0.06,
    tail: [8.0, 3.0, 14.0, 3.0],
    heel: [10.0, 60.0],
};

/// The same with the feet swapped.
pub(super) const STRIDE_R: Pose = Pose {
    tail: [8.0, 3.0, -14.0, -3.0],
    heel: [60.0, 10.0],
    ..STRIDE_L
};

/// Neck drawn back in an S, jaws wide: about to bite.
pub(super) const WIND: Pose = Pose {
    dx: -0.10,
    dz: -0.12,
    pitch: 8.0,
    neck: [118.0, 95.0, 40.0],
    nyaw: 0.0,
    skull: [10.0, 0.0],
    jaw: 62.0,
    arm: [20.0, 70.0],
    elbow: 0.08,
    tail: [2.0, 3.0, 0.0, 0.0],
    heel: [55.0, 10.0],
};

/// The bite: everything in one line from the tail to the teeth.
pub(super) const CHOMP: Pose = Pose {
    dx: 0.25,
    dz: -0.16,
    pitch: -12.0,
    neck: [10.0, 5.0, 0.0],
    nyaw: 0.0,
    skull: [-10.0, 0.0],
    jaw: 0.0,
    arm: [-150.0, -170.0],
    elbow: 0.04,
    tail: [28.0, 0.0, 0.0, 0.0],
    heel: [70.0, 5.0],
};

/// In the air on the way to the bite: as [`CHOMP`], jaws still wide.
pub(super) const LEAP: Pose = Pose {
    skull: [6.0, 0.0],
    jaw: 70.0,
    neck: [22.0, 12.0, 4.0],
    ..CHOMP
};

/// Teeth on teeth: nothing was there.
pub(super) const CLACK: Pose = Pose {
    skull: [-2.0, 0.0],
    jaw: 22.0,
    ..CHOMP
};

/// Letting go with a flick of the neck.
pub(super) const FLUNG: Pose = Pose {
    dx: 0.05,
    dz: -0.10,
    pitch: -6.0,
    neck: [45.0, 50.0, 30.0],
    nyaw: 0.0,
    skull: [14.0, 0.0],
    jaw: 44.0,
    arm: [10.0, 60.0],
    elbow: 0.10,
    tail: [10.0, 2.0, 0.0, 0.0],
    heel: [40.0, 15.0],
};

/// Falling over its own feet.
pub(super) const TRIP: Pose = Pose {
    dx: 0.15,
    dz: -0.16,
    pitch: -24.0,
    neck: [-20.0, -14.0, 0.0],
    nyaw: 0.0,
    skull: [-18.0, 0.0],
    jaw: 12.0,
    arm: [-10.0, 40.0],
    elbow: 0.14,
    tail: [46.0, 6.0, 0.0, 0.0],
    heel: [70.0, 30.0],
};

/// Flying through the air tail first.
pub(super) const FLY: Pose = Pose {
    dx: 0.0,
    dz: 0.0,
    pitch: 18.0,
    neck: [10.0, -4.0, -10.0],
    nyaw: 0.0,
    skull: [-6.0, 0.0],
    jaw: 40.0,
    arm: [0.0, 10.0],
    elbow: 0.12,
    tail: [8.0, 6.0, 0.0, 0.0],
    heel: [50.0, 50.0],
};

/// Spinning on the spot, the tail out.
pub(super) const SPIN: Pose = Pose {
    dx: 0.0,
    dz: -0.08,
    pitch: -6.0,
    neck: [40.0, 50.0, 10.0],
    nyaw: 0.0,
    skull: [-6.0, 0.0],
    jaw: 10.0,
    arm: [-20.0, 30.0],
    elbow: 0.10,
    tail: [6.0, -0.5, 0.0, 0.0],
    heel: [20.0, 20.0],
};

/// Its teeth in the rope, straining.
pub(super) const ROPE: Pose = Pose {
    dx: -0.10,
    dz: 0.0,
    pitch: 10.0,
    neck: [8.0, 0.0, 0.0],
    nyaw: 0.0,
    skull: [0.0, 0.0],
    jaw: 10.0,
    arm: [0.0, 0.0],
    elbow: 0.06,
    tail: [-24.0, -2.0, 0.0, 0.0],
    heel: [50.0, 10.0],
};

/// Chin on the floor, tail in the air.
pub(super) const CHIN: Pose = Pose {
    dx: 0.12,
    dz: -0.14,
    pitch: -42.0,
    neck: [-64.0, -58.0, -20.0],
    nyaw: 0.0,
    skull: [2.0, 0.0],
    jaw: 4.0,
    arm: [-160.0, 170.0],
    elbow: 0.06,
    tail: [76.0, 6.0, 0.0, 0.0],
    heel: [70.0, 80.0],
};

/// Feeling about for its head.
pub(super) const GROPE: Pose = Pose {
    dx: 0.0,
    dz: -0.12,
    pitch: -8.0,
    neck: [40.0, 40.0, 20.0],
    nyaw: 0.0,
    skull: [0.0, 0.0],
    jaw: 0.0,
    arm: [-5.0, 5.0],
    elbow: 0.12,
    tail: [14.0, 4.0, -18.0, -5.0],
    heel: [15.0, 50.0],
};

/// Squatting on the egg it is about to lay, looking back at it.
pub(super) const SQUAT: Pose = Pose {
    dx: 0.0,
    dz: -0.40,
    pitch: 14.0,
    neck: [75.0, 85.0, 60.0],
    nyaw: 60.0,
    skull: [-22.0, 150.0],
    jaw: 10.0,
    arm: [-50.0, 20.0],
    elbow: 0.06,
    tail: [24.0, 8.0, 0.0, 0.0],
    heel: [35.0, 40.0],
};

/// Spitting: the neck thrown forward, the jaws open.
pub(super) const SPIT: Pose = Pose {
    skull: [4.0, 0.0],
    jaw: 52.0,
    neck: [30.0, 14.0, 4.0],
    ..CHOMP
};

/// Pushing harder. Nothing moves.
pub(super) const STRAIN: Pose = Pose {
    dx: 0.10,
    dz: -0.16,
    pitch: -16.0,
    neck: [40.0, 30.0, -10.0],
    skull: [-38.0, 0.0],
    jaw: 0.0,
    heel: [75.0, 60.0],
    ..PUSH
};

/// An arm up for a pat.
pub(super) const PAT: Pose = Pose {
    arm: [55.0, 85.0],
    skull: [-14.0, 0.0],
    jaw: 8.0,
    ..PUSH
};

/// Pushing with its tiny arms.
pub(super) const PUSH: Pose = Pose {
    dx: 0.05,
    dz: -0.10,
    pitch: -10.0,
    neck: [45.0, 40.0, 0.0],
    nyaw: 0.0,
    skull: [-28.0, 0.0],
    jaw: 3.0,
    arm: [0.0, 8.0],
    elbow: 0.03,
    tail: [20.0, 4.0, 0.0, 0.0],
    heel: [65.0, 45.0],
};

/// Its back turned, looking over its shoulder, the tail wound up.
pub(super) const SHOULDER: Pose = Pose {
    dx: 0.0,
    dz: 0.0,
    pitch: 0.0,
    neck: [60.0, 80.0, 60.0],
    nyaw: 50.0,
    skull: [-8.0, 150.0],
    jaw: 5.0,
    arm: [-50.0, 20.0],
    elbow: 0.06,
    tail: [2.0, 1.0, -40.0, -8.0],
    heel: [25.0, 25.0],
};

/// The tail wound all the way up.
pub(super) const COIL: Pose = Pose {
    dz: -0.14,
    pitch: 6.0,
    tail: [8.0, 2.0, -70.0, -13.0],
    jaw: 12.0,
    ..SHOULDER
};

/// It is coming back.
pub(super) const AGHAST: Pose = Pose {
    dz: 0.06,
    skull: [6.0, 150.0],
    jaw: 58.0,
    arm: [40.0, 80.0],
    elbow: 0.14,
    ..SHOULDER
};

/// The tail has struck.
pub(super) const WHACK: Pose = Pose {
    dx: 0.0,
    dz: -0.14,
    pitch: -10.0,
    neck: [35.0, 40.0, 10.0],
    nyaw: 0.0,
    skull: [-6.0, -40.0],
    jaw: 25.0,
    arm: [30.0, 70.0],
    elbow: 0.10,
    tail: [10.0, 0.0, 60.0, -14.0],
    heel: [12.0, 50.0],
};

/// Feet planted, jaws as wide as they go: come on then.
pub(super) const BRACE: Pose = Pose {
    dx: -0.06,
    dz: -0.30,
    pitch: 16.0,
    neck: [95.0, 85.0, 40.0],
    nyaw: 0.0,
    skull: [28.0, 0.0],
    jaw: 80.0,
    arm: [60.0, 80.0],
    elbow: 0.12,
    tail: [-30.0, 4.0, 0.0, 0.0],
    heel: [5.0, 65.0],
};

/// The burning meteor in its teeth: the picture this fighter is about.
pub(super) const CAUGHT: Pose = Pose {
    dx: -0.08,
    dz: -0.26,
    pitch: 14.0,
    neck: [80.0, 60.0, 20.0],
    nyaw: 0.0,
    skull: [16.0, 0.0],
    jaw: 70.0,
    arm: [20.0, 60.0],
    elbow: 0.10,
    tail: [-28.0, 4.0, 0.0, 0.0],
    heel: [5.0, 65.0],
};

/// The jaws shut on the rock.
pub(super) const CHEW: Pose = Pose {
    neck: [70.0, 55.0, 15.0],
    skull: [-4.0, 0.0],
    jaw: 0.0,
    ..CAUGHT
};

/// Between two bites of it.
pub(super) const MUNCH: Pose = Pose {
    neck: [74.0, 60.0, 20.0],
    skull: [8.0, 0.0],
    jaw: 30.0,
    ..CAUGHT
};

/// Tiny arms, back again, and proud of them.
pub(super) const ARMS: Pose = Pose {
    pitch: 12.0,
    neck: [70.0, 70.0, 20.0],
    skull: [-6.0, 0.0],
    jaw: 10.0,
    arm: [40.0, 95.0],
    elbow: 0.18,
    ..super::rig::IDLE
};

/// Snout to the sky, swallowing.
pub(super) const GULP: Pose = Pose {
    dx: 0.0,
    dz: 0.0,
    pitch: 12.0,
    neck: [75.0, 85.0, 80.0],
    nyaw: 0.0,
    skull: [72.0, 0.0],
    jaw: 0.0,
    arm: [-70.0, -40.0],
    elbow: 0.06,
    tail: [-20.0, 4.0, 0.0, 0.0],
    heel: [25.0, 25.0],
};

/// The roar.
pub(super) const ROAR: Pose = Pose {
    dx: 0.0,
    dz: -0.06,
    pitch: 14.0,
    neck: [60.0, 45.0, 35.0],
    nyaw: 0.0,
    skull: [24.0, 0.0],
    jaw: 72.0,
    arm: [-20.0, 60.0],
    elbow: 0.10,
    tail: [4.0, 5.0, 0.0, 0.0],
    heel: [10.0, 55.0],
};

/// Out of breath, tongue out if it had one.
pub(super) const PANT: Pose = Pose {
    dx: 0.05,
    dz: -0.14,
    pitch: -10.0,
    neck: [10.0, -5.0, -20.0],
    nyaw: 0.0,
    skull: [-20.0, 0.0],
    jaw: 26.0,
    arm: [-80.0, -60.0],
    elbow: 0.06,
    tail: [-10.0, -2.0, 0.0, 0.0],
    heel: [25.0, 25.0],
};

/// Knocked about: legs braced, head thrown back, arms out.
pub(super) const REEL: Pose = Pose {
    dx: -0.06,
    dz: -0.10,
    pitch: 12.0,
    neck: [85.0, 95.0, 70.0],
    nyaw: 0.0,
    skull: [26.0, 0.0],
    jaw: 34.0,
    arm: [40.0, 60.0],
    elbow: 0.14,
    tail: [-10.0, -3.0, 0.0, 0.0],
    heel: [20.0, 30.0],
};

/// Sat down, jaw on the floor: dazed.
pub(super) const SIT: Pose = Pose {
    dx: -0.04,
    dz: -0.42,
    pitch: 6.0,
    neck: [30.0, 10.0, -30.0],
    nyaw: 0.0,
    skull: [-24.0, 0.0],
    jaw: 30.0,
    arm: [-70.0, -60.0],
    elbow: 0.10,
    tail: [6.0, 0.0, 0.0, 0.0],
    heel: [30.0, 30.0],
};

/// Resting on its museum plinth.
pub(super) const MUSEUM: Pose = Pose {
    dx: 0.0,
    dz: 0.0,
    pitch: 4.0,
    neck: [50.0, 60.0, 25.0],
    nyaw: 0.0,
    skull: [2.0, 0.0],
    jaw: 24.0,
    arm: [-40.0, 30.0],
    elbow: 0.06,
    tail: [6.0, 3.0, 0.0, 0.0],
    heel: [15.0, 45.0],
};

#[cfg(test)]
mod tests {
    use super::super::canvas::Canvas;
    use super::super::rig::{Built, IDLE, Part, Stand, floor_z};
    use super::*;

    /// Draws `st` on a floor 34 px under the ball's middle.
    fn draw(cv: &mut Canvas, st: &Stand, c: (f64, f64)) {
        let b = Built::new(st, 1.0);
        for part in [Part::Tail, Part::Body, Part::Head] {
            b.draw(cv, c, part, Some(true), 0.0);
        }
        cv.disc(c, 21.6, [92, 134, 0]);
        cv.disc(c, 19.6, [36, 60, 4]);
        for part in [Part::Tail, Part::Body, Part::Head] {
            b.draw(cv, c, part, Some(false), 0.0);
        }
    }

    /// Writes the pose sheet to the file `SX_POSES` names (a PPM), for the eye.
    #[test]
    fn pose_sheet() {
        let all: [(Pose, [f64; 2]); 20] = [
            (IDLE, [0.25, 0.0]),
            (STRIDE_L, [0.62, -0.35]),
            (WIND, [-0.30, 0.60]),
            (CHOMP, [-0.55, 0.70]),
            (SPIN, [0.05, 0.45]),
            (ROPE, [-0.5, 0.35]),
            (CHIN, [-0.25, -0.55]),
            (GROPE, [0.40, -0.15]),
            (SQUAT, [0.30, 0.12]),
            (PUSH, [-0.45, -0.10]),
            (SHOULDER, [0.25, 0.0]),
            (WHACK, [0.50, -0.15]),
            (BRACE, [0.70, -0.55]),
            (CAUGHT, [0.70, -0.55]),
            (GULP, [0.25, 0.0]),
            (ROAR, [0.55, -0.30]),
            (PANT, [0.25, 0.0]),
            (REEL, [0.45, -0.25]),
            (SIT, [0.40, 0.2]),
            (MUSEUM, [0.45, -0.25]),
        ];
        let (w, h) = (150, 130);
        let mut cv = Canvas::round((w as f64 * 2.5, h as f64 * 6.0), w * 5 / 2, h * 6);
        for alive in [false, true] {
            for (i, (p, feet)) in all.iter().enumerate() {
                let yaw = if i % 7 == 6 { -0.6 } else { 0.0 };
                let mut st = Stand::new();
                st.pose = *p;
                st.yaw = yaw;
                st.skull_yaw = yaw + super::super::rig::rad(p.skull[1]);
                st.tail_yaw = [yaw + bf_core::dmath::PI; 8];
                st.head = i != 7;
                st.rock = if i == 13 { 0.40 } else { 0.0 };
                if alive {
                    st.skin = [1.0; 6];
                }
                let r = p.ball();
                let down = 34.0;
                for f in 0..2 {
                    let y = if f == 0 { 0.16 } else { -0.16 };
                    let q = super::super::rig::yawed([-0.62 + feet[f] - r.0, y, 0.0], yaw);
                    st.feet[f] = [q[0], q[1], floor_z(q[1], down + r.1 * -31.0 * -1.0)];
                }
                let c = (
                    f64::from(w) * ((i % 5) as f64 + 0.5),
                    f64::from(h) * ((i / 5) as f64 + 0.55 + if alive { 4.5 } else { 0.0 }),
                );
                draw(&mut cv, &st, c);
            }
        }
        assert!(cv.get(w / 2, h / 2).is_some());
        if let Ok(out) = std::env::var("SX_POSES") {
            let mut b = format!("P6\n{} {}\n255\n", cv.w, cv.h).into_bytes();
            for y in 0..cv.h {
                for x in 0..cv.w {
                    b.extend(cv.get(cv.x0 + x, cv.y0 + y).unwrap_or([54, 58, 84]));
                }
            }
            std::fs::write(out, b).unwrap();
        }
    }
}
