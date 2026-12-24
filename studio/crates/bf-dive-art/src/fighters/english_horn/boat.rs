//! The swan boat of a fairground pond: a white tub with a blue stripe that somebody sits in, a swan's neck and head at its bow, and
//! her wings at its sides.

use super::set_back;
use super::swan::{BEAK, MASK, SHADE, SWAN};
use crate::fighters::prelude::*;

const STRIPE: V3 = [58.0, 104.0, 214.0];

/// Its hull is so long and so wide to each side.
const HULL: (f64, f64) = (54.0, 46.0);

/// Where it is now, and how.
#[derive(Clone, Copy)]
pub struct Boat {
    pub at: (f64, f64),
    /// Which way its bow looks.
    pub way: f64,
    pub size: f64,
    /// How far it has sunk.
    pub deep: f64,
    /// How far its bow is up, radians.
    pub bow: f64,
    /// How far it leans on the screen, radians.
    pub roll: f64,
}

/// Which way it is drawn when it goes `way`: never straight at the viewer or away from him, or the one who sits in it hides the
/// swan. It lies at least `ASKEW` to one side.
fn shown(way: f64) -> f64 {
    const ASKEW: f64 = 0.72;
    const TURNS: f64 = 0.3;
    let half = 0.5 * dmath::PI;
    let way = dmath::atan2(dmath::sin(way), dmath::cos(way));
    let to = if way < 0.0 { -half } else { half };
    // (how far from there toward the right of the picture)
    let d = if way < 0.0 { way - to } else { to - way };
    let d = if d >= 0.0 {
        lerp(ASKEW, half, d / half)
    } else if d > -TURNS {
        lerp(ASKEW, -ASKEW, -d / TURNS)
    } else {
        -lerp(ASKEW, half, (-d - TURNS) / (half - TURNS))
    };
    if way < 0.0 { to + d } else { to - d }
}

/// Draws it: what is behind whoever sits in it, and what is before that one.
pub fn boat(fx: &mut Fx, s: &Scene, n: &Boat) {
    if n.size < 0.05 {
        return;
    }
    let way = shown(n.way);
    let half = |by: f64| {
        let (at, k) = set_back(s, up(n.at, -n.deep), by);
        let mut c = Critter::new(at, way, k * n.size);
        c.leaning(n.roll, -n.bow);
        c
    };
    let mut two = [half(70.0), half(-66.0)];
    let (co, si) = (dmath::cos(way), dmath::sin(way));
    // the half of the hull's round that is nearer to the viewer, by the angle of its middle
    let mid = dmath::atan2(HULL.1 * co, HULL.0 * si);
    let round = |a: f64, out: f64, h: f64| ((HULL.0 + out) * dmath::cos(a), (HULL.1 + out) * dmath::sin(a), h);
    for (i, c) in two.iter_mut().enumerate() {
        let mid = mid + dmath::PI * (1 - i) as f64;
        let line = |out: f64, h: f64| -> Vec<P3> {
            (0..=8)
                .map(|i| round(mid + dmath::PI * (f64::from(i) / 8.0 - 0.5), out, h))
                .collect()
        };
        c.bend(&line(0.0, 16.0), 16.0, 16.0, SWAN).nearer(-30.0);
        c.bend(&line(9.0, 12.0), 5.0, 5.0, STRIPE).nearer(-29.0);
    }
    // whatever is not before whoever sits in it is behind
    let side = |p: P3| usize::from(p.0 * si + p.1 * co > 4.0);
    for k in [-1.0, 1.0] {
        let wing = [
            (-14.0, 26.0),
            (-20.0, 44.0),
            (-40.0, 58.0),
            (-66.0, 66.0),
            (-60.0, 54.0),
            (-78.0, 50.0),
            (-66.0, 40.0),
            (-78.0, 30.0),
            (-44.0, 18.0),
        ];
        let c = &mut two[side((-34.0, 50.0 * k, 0.0))];
        let at = |(a, u): (f64, f64)| (a, k * (52.0 - 0.0035 * a * a), u);
        c.plate(&wing.map(at), SHADE).nearer(8.0);
        let small = [
            (-20.0, 27.0),
            (-26.0, 42.0),
            (-42.0, 50.0),
            (-56.0, 45.0),
            (-46.0, 25.0),
        ];
        c.plate(&small.map(at).map(|p| (p.0, p.1 + 2.0 * k, p.2)), SWAN)
            .nearer(10.0);
    }
    let stern = (-58.0, 0.0, 24.0);
    two[side(stern)]
        .plate(
            &[
                (-48.0, -14.0, 24.0),
                (-82.0, -9.0, 54.0),
                (-86.0, 0.0, 46.0),
                (-82.0, 9.0, 54.0),
                (-48.0, 14.0, 24.0),
            ],
            SWAN,
        )
        .nearer(-6.0);
    // the neck of a swan at its bow
    let c = &mut two[side((40.0, 0.0, 60.0))];
    let neck = [
        (46.0, 0.0, 22.0),
        (64.0, 0.0, 36.0),
        (68.0, 0.0, 58.0),
        (56.0, 0.0, 78.0),
        (52.0, 0.0, 98.0),
        (62.0, 0.0, 112.0),
    ];
    c.bend(&neck, 15.0, 10.5, SWAN).nearer(4.0);
    c.from(neck[5], 0.0, 0.18)
        .limb((-2.0, 0.0, 0.0), (9.0, 0.0, -1.0), 14.0, 12.0, SWAN)
        .nearer(9.0)
        .limb((18.0, 0.0, -2.0), (22.0, 0.0, -3.0), 9.0, 7.2, MASK)
        .nearer(9.5)
        .limb((23.0, 0.0, -3.0), (42.0, 0.0, -6.0), 7.8, 4.4, BEAK)
        .nearer(10.0)
        .patch((11.0, 11.0, 4.5), 3.2, MASK)
        .patch((11.0, -11.0, 4.5), 3.2, MASK)
        .from((0.0, 0.0, 0.0), 0.0, 0.0);
    for c in &two {
        c.draw(fx);
    }
}
