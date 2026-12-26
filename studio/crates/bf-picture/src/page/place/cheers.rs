//! The winner's round (r01 3.9, without the regulars' arms): as the winners' headline lands, four full glasses come
//! sliding down the counter, two from each side, and stop round the winner's ball, one an eighth: clink, clink, clink,
//! clink. Each spins as it comes, and its foam or fizz slops over as it stops. They stand
//! there until the next fight's bill covers it all.

use super::super::camera;
use super::super::lit::{World, hash2};
use super::front;
use super::small::each;
use super::{Cam, Layer, SMALL, glasses, tone};
use bf_core::dmath;

/// One of them: where it stops, from the middle of the winner's ball, and what it is: a mug, its handle turned so from
/// the left, or a short glass. It comes from the side it stands on.
struct Glass {
    at: (f64, f64),
    mug: Option<f64>,
}
/// In the order they arrive: two above the ball's middle and two below it.
const ROUND: [Glass; 4] = [
    Glass {
        at: (-116.0, -30.0),
        mug: None,
    },
    Glass {
        at: (118.0, -24.0),
        mug: Some(dmath::PI + 0.24),
    },
    Glass {
        at: (-108.0, 104.0),
        mug: Some(-0.5),
    },
    Glass {
        at: (106.0, 108.0),
        mug: None,
    },
];
/// How far a ball that still stands keeps from a glass and from its way, beyond its own edge: where one is nearer, that
/// glass does not come.
const CLEAR: f64 = 46.0;
/// How far it slides (the place's lengths), how long that takes (beats), and how much earlier the first one stops than
/// each next (beats).
const SLIDES: (f64, f64, f64) = (760.0, 1.6, 0.5);
/// How far it still turns about itself as it comes (radians), and how far it rocks once it has stopped, how long
/// (seconds) and how fast.
const SPIN: f64 = 5.2;
const ROCK: (f64, f64, f64) = (5.0, 0.5, 26.0);
/// What slops out of a glass as it stops: how many drops, how long (seconds), how fast up, onward and to the sides, and
/// how fast they fall (the place's lengths a second, and a second squared).
const DROPS: usize = 9;
const FLY: (f64, [f64; 3], f64) = (0.6, [420.0, 330.0, 120.0], 1500.0);

/// Draws the winner's round in the frame of the world `w`, where the winners' headline is on the screen or on its way.
pub(super) fn draw(layer: &mut Layer, cam: &Cam, w: &World) {
    let (m, beat) = (w.d.m(), w.d.bar() / 4.0);
    let (Some(one), Some(ball)) = (w.d.pic.screen.times.won, camera::winner(m)) else {
        return;
    };
    let since = w.d.p - one;
    let (far, long, apart) = SLIDES;
    if since < -long * beat {
        return;
    }
    let [x, y] = m.place(ball, one).map(|v| v * SMALL);
    let middle = (x, y);
    // what stands in the way (a ball's radius is in the screen's pixels)
    let z = w.d.z();
    let others: Vec<((f64, f64), f64)> = (w.balls.iter())
        .filter(|b| b.ball != ball)
        .map(|b| ((b.at.0 * SMALL, b.at.1 * SMALL), b.r / z * SMALL))
        .collect();
    for (i, glass) in ROUND.iter().enumerate() {
        let stops = (middle.0 + glass.at.0, middle.1 + glass.at.1);
        let side = glass.at.0.signum();
        let clear = others.iter().all(|&(at, r)| {
            let along = ((at.0 - stops.0) * side).clamp(0.0, far);
            dmath::hypot(at.0 - stops.0 - side * along, at.1 - stops.1) > r + CLEAR
        });
        if !clear {
            continue;
        }
        // how long ago it stopped, and how much of its way is left: it is let go fast and the wood brakes it evenly
        let stood = since - apart * i as f64 * beat;
        let left = (-stood / (long * beat)).clamp(0.0, 1.0);
        if stood < -long * beat {
            continue;
        }
        let rocks = if stood > 0.0 {
            ROCK.0 * (1.0 - stood / ROCK.1).max(0.0) * dmath::sin(ROCK.2 * stood)
        } else {
            0.0
        };
        let at = (stops.0 + side * (far * left * left - rocks), stops.1);
        let t = w.tint(at.0 / SMALL, at.1 / SMALL);
        let drink = front::fizz(m.seed, i);
        if (0.0..FLY.0).contains(&stood) {
            let ramp = if glass.mug.is_some() { &glasses::FOAM } else { drink };
            slops(layer, cam, stops, -side, stood, i, ramp);
        }
        match glass.mug {
            Some(turn) => glasses::mug(layer, cam, at, 0.0, turn + side * SPIN * left * left, &t, 0.0),
            None => {
                let ring = ((1.0 - stood.max(0.0)).max(0.0), 1.6 * stood.max(0.0));
                glasses::short(layer, cam, at, 0.0, drink, &t, ring);
            }
        }
    }
}

/// The drops that slop out of the glass `i` that has stopped at `at`, `since` seconds after it did, on in the way `on`
/// (-1 or 1) it came, in the tones `ramp`.
fn slops(layer: &mut Layer, cam: &Cam, at: (f64, f64), on: f64, since: f64, i: usize, ramp: &[super::Rgb; 4]) {
    let (_, [rise, onward, beside], fall) = FLY;
    for n in 0..DROPS {
        let dice = |k: i64| hash2(n as i64, k + 10 * i as i64, 0xC4EE);
        let high = 150.0 + rise * (0.35 + 0.65 * dice(1)) * since - 0.5 * fall * since * since;
        if high < 0.0 {
            continue;
        }
        let place = (
            at.0 + on * (30.0 + onward * (0.3 + 0.7 * dice(2)) * since),
            at.1 + 44.0 * (dice(3) - 0.5) + beside * 2.0 * (dice(4) - 0.5) * since,
        );
        let r = 3.5 + 4.0 * dice(5);
        layer.thing();
        each(layer, cam, place, high, r, |dx, dy, bayer| {
            (dx * dx + dy * dy < r * r).then(|| tone(ramp, 0.75 - 0.35 * (dx + dy) / r, bayer))
        });
        layer.outline();
    }
}
