//! The cheers (r01 3.9): as the winners' headline lands, regulars slam their glasses down round the winner's ball, on
//! the one. Their arms come in from the frame's sides over the beat before, the glasses held high; the foam and the
//! fizz fly up as they land; every second bar they lift them and slam them down again, until the next fight's bill
//! covers it all.

use super::super::camera;
use super::super::lit::{World, hash2};
use super::front::{self, HANDS};
use super::hands::{Hand, Move, Pose};
use super::small::each;
use super::{Cam, Layer, SMALL, glasses, hands, tone};
use bf_core::dmath;

/// One of them: where their glass comes down, from the middle of the winner's ball, how their hand is turned and which
/// it is, and what they hold: a mug, its handle turned so, or a short glass.
struct Guest {
    glass: (f64, f64),
    turn: f64,
    left: bool,
    mug: Option<f64>,
}
/// They come from both sides, two above the ball's middle and two below it.
const GUESTS: [Guest; 4] = [
    Guest {
        glass: (-116.0, -26.0),
        turn: 1.35,
        left: false,
        mug: None,
    },
    Guest {
        glass: (116.0, -30.0),
        turn: -1.35,
        left: true,
        mug: Some(dmath::PI + 0.24),
    },
    Guest {
        glass: (-104.0, 106.0),
        turn: 0.72,
        left: false,
        mug: Some(-0.9),
    },
    Guest {
        glass: (104.0, 104.0),
        turn: -0.72,
        left: true,
        mug: None,
    },
];
/// How far behind their glass the middle of their palm lies, and how far back along the arm nothing may stand.
const BEHIND: f64 = 76.0;
const ARM: f64 = 260.0;
/// How far a ball that still stands keeps from a glass and from an arm, beyond its own edge: where one is nearer,
/// nobody comes on that side.
const CLEAR: (f64, f64) = (46.0, 40.0);
/// How high the glasses are held as they come in, how much farther out they start, and how long it takes (beats).
const COMES: (f64, f64, f64) = (150.0, 330.0, 1.0);
/// Every second bar they lift them and bring them down again on its one: how high, and how long before it (beats).
const AGAIN: (f64, f64) = (64.0, 1.4);
/// The bounce as they land: how high and how long (seconds).
const BOUNCE: (f64, f64) = (14.0, 0.16);
/// What flies out of a glass as it lands: how many drops, how long (seconds), how fast up and outward and how fast they
/// fall (the place's lengths a second, and a second squared).
const DROPS: usize = 11;
const FLY: (f64, f64, f64, f64) = (0.7, 520.0, 170.0, 1500.0);

/// Draws the regulars' cheers in the frame of the world `w`, where the winners' headline is on the screen or a beat
/// away.
pub(super) fn draw(layer: &mut Layer, cam: &Cam, w: &World) {
    let (m, beat) = (w.d.m(), w.d.bar() / 4.0);
    let (Some(one), Some(ball)) = (w.d.pic.screen.times.won, camera::winner(m)) else {
        return;
    };
    let since = w.d.p - one;
    if since < -COMES.2 * beat {
        return;
    }
    let middle = (m.balls[ball].x * SMALL, m.balls[ball].y * SMALL);
    // what stands in the way (a ball's radius is in the screen's pixels)
    let z = w.d.z();
    let others: Vec<((f64, f64), f64)> = (w.balls.iter())
        .filter(|b| b.ball != ball)
        .map(|b| ((b.at.0 * SMALL, b.at.1 * SMALL), b.r / z * SMALL))
        .collect();
    let comes = (1.0 + since / (COMES.2 * beat)).clamp(0.0, 1.0);
    let out = (1.0 - comes) * (1.0 - comes);
    // how long ago they came down last, and how far the next lift has come (slowly up, fast down)
    let round = 8.0 * beat;
    let down = if since < 0.0 { since } else { since.rem_euclid(round) };
    let lifts = 1.0 - (round - down) / (AGAIN.1 * beat);
    let up = if since < 0.0 {
        COMES.0 * (1.0 - comes * comes * comes * comes)
    } else if lifts > 0.0 {
        let k = lifts * lifts.sqrt();
        AGAIN.0 * 4.0 * k * (1.0 - k)
    } else {
        BOUNCE.0 * dmath::sin(dmath::PI * (down / BOUNCE.1).min(1.0))
    };
    let ring = ((1.0 - down.max(0.0)).max(0.0), 1.6 * down.max(0.0));
    for (i, guest) in GUESTS.iter().enumerate() {
        // which way the arm comes from
        let back = (-dmath::sin(guest.turn), dmath::cos(guest.turn));
        let glass = (middle.0 + guest.glass.0, middle.1 + guest.glass.1);
        let on_arm = |k: f64| (glass.0 + back.0 * k, glass.1 + back.1 * k);
        let clear = others.iter().all(|&(at, r)| {
            let far = |p: (f64, f64)| dmath::hypot(p.0 - at.0, p.1 - at.1);
            let along = ((at.0 - glass.0) * back.0 + (at.1 - glass.1) * back.1).clamp(BEHIND, ARM);
            far(glass) > r + CLEAR.0 && far(on_arm(along)) > r + CLEAR.1
        });
        if !clear {
            continue;
        }
        let away = COMES.1 * out;
        let (at, hand_at, elbow) = (on_arm(away), on_arm(away + BEHIND), on_arm(away + ARM));
        let [t, on_hand, on_elbow] = [at, hand_at, elbow].map(|(x, y)| w.tint(x / SMALL, y / SMALL));
        let drink = front::fizz(m.seed, i);
        let foam = guest.mug.is_some();
        if (0.0..FLY.0).contains(&down) {
            drops(layer, cam, glass, down, i, if foam { &glasses::FOAM } else { drink });
        }
        match guest.mug {
            Some(turn) => glasses::mug(layer, cam, at, up, turn, &t, 0.0),
            None => glasses::short(layer, cam, at, up, drink, &t, ring),
        }
        let who = &HANDS[front::tonight(m.seed, i + 2, HANDS.len())];
        let hand = Hand {
            at: hand_at,
            turn: guest.turn,
            left: guest.left,
            pose: Pose::Grip,
            ring: false,
            watch: false,
            ..*who
        };
        hands::draw(layer, cam, &hand, Move::Still, up, (&on_hand, &on_elbow));
    }
}

/// The drops that fly out of the glass `i` standing at `at`, `since` seconds after it landed, in the tones `ramp`.
fn drops(layer: &mut Layer, cam: &Cam, at: (f64, f64), since: f64, i: usize, ramp: &[super::Rgb; 4]) {
    for n in 0..DROPS {
        let dice = |k: i64| hash2(n as i64, k + 10 * i as i64, 0xC4EE);
        let (_, rise, spread, fall) = FLY;
        let high = 150.0 + rise * (0.55 + 0.45 * dice(1)) * since - 0.5 * fall * since * since;
        if high < 0.0 {
            continue;
        }
        let turn = dmath::TAU * (n as f64 + dice(2)) / DROPS as f64;
        let far = 34.0 + spread * (0.4 + 0.6 * dice(3)) * since;
        let place = (at.0 + far * dmath::cos(turn), at.1 + far * dmath::sin(turn));
        let r = 3.5 + 4.0 * dice(4);
        layer.thing();
        each(layer, cam, place, high, r, |dx, dy, bayer| {
            (dx * dx + dy * dy < r * r).then(|| tone(ramp, 0.75 - 0.35 * (dx + dy) / r, bayer))
        });
        layer.outline();
    }
}
