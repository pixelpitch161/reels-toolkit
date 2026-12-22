//! RING THE BELL, the GLOCKENSPIEL's low-HP special: the strongman's tower of the fairground, "Hau den Lukas", which is a
//! glockenspiel on end with a gold bell on top. A steel see-saw scoops the enemy up and clips shut; the tower grows behind it.
//! The Glockenspiel, badly hurt, climbs its own stick, wobbles, and topples onto the see-saw's other end: it is the hammer. The
//! enemy flies up past the bars, slower and slower, seven notes of a scale, and hangs one note short of the bell. Silence. One
//! polite tap on the lowest bar. The bars shiver, the bell shakes loose and drops on the enemy's head, the missing eighth
//! note, and both come all the way down. The tower falls apart into bars that lie there ringing, and the bell bursts.
//!
//! While it runs the Glockenspiel takes only [`GUARD`] of what hits it, and nothing at all while the enemy hangs under the bell
//! ([`hushed`]).
//!
//! Events: `gh_start` (when, the beat, 1 if the tower stands on the screen's right or -1, its x, z, the enemy's x, z, the
//! tower's foot x, z, the enemy's end of the see-saw x, z); `gh_smash` (1 if it hurt); `gh_hang`; `gh_tap`; `gh_ding` (1 if it
//! hurt); `gh_crater` (x, z, 1 if it hurt); `gh_burst` (x, z, 1 if it hurt); `gh_break`; `gh_end`; and `gr_lay` for each bar
//! that stays. Hits: `hammer`, `ding`, `bellfall`, `burst`.

use bf_core::event::Value;

use super::{D, TUNE, U, carry, ease, fv, inside, iv, land, lay, mix, place, release, stand, torn, ud};
use crate::brain::unit;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to the low slot.
pub const NAME: &str = "RING THE BELL";
/// Beats from the start: the see-saw has the enemy; the hammer; it hangs; the tap; the bell on its head; the floor; the bell
/// bursts; the end.
pub const CLIP: f64 = 1.0;
pub const SMASH: f64 = 2.0;
pub const HANG: f64 = 4.0;
pub const TAP: f64 = 5.0;
pub const DING: f64 = 6.0;
pub const CRATER: f64 = 7.0;
pub const BURST: f64 = 8.0;
pub const END: f64 = 8.5;
/// Where things stand (across the screen, toward the camera), for a tower on the right: its foot, the enemy, the hammered end of
/// the see-saw, where the Glockenspiel waits, and where it taps from.
pub const FOOT: V2 = [1.45, 0.85];
pub const PLATE: V2 = [1.45, 1.3];
pub const BLOW: V2 = [-1.05, 1.3];
pub const WAIT: V2 = [-2.2, 0.6];
pub const FROM: V2 = [-1.95, 0.95];
/// The bars that stay when the tower falls apart: middle (across, toward), the way into them, length.
const FALLEN: [(V2, V2, f64); 4] = [
    ([0.35, -1.75], [0.25, -1.0], 2.4),
    ([-1.9, -0.75], [-1.0, -0.45], 2.2),
    ([-0.6, 2.35], [-0.2, 1.0], 2.1),
    ([2.35, -0.75], [1.0, -0.5], 1.95),
];
/// What it takes of a hit meanwhile.
pub const GUARD: f64 = 0.5;
/// Damage: the hammer, the bell on its head, the fall with the bell over it, the burst; the burst's knock.
const DMG_HAMMER: f64 = 2.0 * TUNE;
const DMG_DING: f64 = 3.9 * TUNE;
const DMG_FALL: f64 = 8.0 * TUNE;
const DMG_BURST: f64 = 10.0 * TUNE;
const KNOCK_BURST: f64 = 1.3;

/// A RING THE BELL under way.
#[derive(Clone, Debug)]
pub struct Tower {
    t0: f64,
    side: f64,
    me: V2,
    foe: V2,
    /// Which of its moments have been: hammer, hang, tap, ding, crater, burst; and how many bars have landed.
    done: [bool; 6],
    laid: usize,
}

/// Whether one of fighter `k` is under way.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.glock[k].tower.is_some()
}

/// Whether the enemy hangs under the bell: nothing it left flying hurts the Glockenspiel until the bell has rung.
pub fn hushed(f: &Fight, k: usize) -> bool {
    f.brain.glock[k].tower.as_ref().is_some_and(|s| s.done[1] && !s.done[3])
}

/// A spot of the tower's, on its side of the ring.
fn spot(p: V2, side: f64) -> V2 {
    ud(p[0] * side, p[1])
}

/// Starts it.
pub fn start(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let side = if geom::dot(geom::sub(foe, me), U) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    carry(f, o, foe);
    place(f, k, me);
    f.brain.glock[k].tower = Some(Tower {
        t0: t,
        side,
        me,
        foe,
        done: [false; 6],
        laid: 0,
    });
    // the bars of its last phrase make room
    f.brain.glock[k].bars.clear();
    let (foot, plate) = (spot(FOOT, side), spot(PLATE, side));
    f.ev(
        "gh_start",
        k as i64,
        vec![
            fv(t),
            fv(beat),
            iv(side as i64),
            fv(me[0]),
            fv(me[1]),
            fv(foe[0]),
            fv(foe[1]),
            fv(foot[0]),
            fv(foot[1]),
            fv(plate[0]),
            fv(plate[1]),
        ],
    );
}

fn stop(f: &mut Fight, k: usize, why: &str) {
    if f.balls[1 - k].held {
        release(f, 1 - k, D);
    }
    stand(f, k);
    f.ev(why, k as i64, Vec::<Value>::new());
}

/// Where the Glockenspiel is at `b` beats.
fn mine(s: &Tower, b: f64) -> V2 {
    let (wait, blow, from) = (spot(WAIT, s.side), spot(BLOW, s.side), spot(FROM, s.side));
    if b < SMASH - 0.35 {
        mix(s.me, wait, ease(b / 0.8))
    } else if b < SMASH {
        let u = (b - SMASH + 0.35) / 0.35;
        mix(wait, blow, u * u)
    } else {
        mix(blow, from, ease((b - SMASH - 0.4) / 1.0))
    }
}

/// Its step.
pub fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut s) = f.brain.glock[k].tower.take() else {
        return;
    };
    if torn(f, k) {
        stop(f, k, "gh_break");
        return;
    }
    let b = (t - s.t0) / beat + 1e-9;
    let plate = spot(PLATE, s.side);
    if b < BURST {
        carry(f, o, mix(s.foe, plate, ease(b / 0.85)));
    }
    let at = mine(&s, b);
    place(f, k, at);
    let hurts = |f: &mut Fight, dmg: f64, how: &str| -> i64 {
        let hurt = land(f, k, dmg, how, plate);
        f.balls[o].boost = 0.0;
        i64::from(hurt)
    };
    if !s.done[0] && b >= SMASH {
        s.done[0] = true;
        let h = hurts(f, DMG_HAMMER, "hammer");
        f.ev("gh_smash", k as i64, vec![iv(h)]);
    }
    if !s.done[1] && b >= HANG {
        s.done[1] = true;
        f.ev("gh_hang", k as i64, Vec::<Value>::new());
    }
    if !s.done[2] && b >= TAP {
        s.done[2] = true;
        f.ev("gh_tap", k as i64, Vec::<Value>::new());
    }
    if !s.done[3] && b >= DING {
        s.done[3] = true;
        let h = hurts(f, DMG_DING, "ding");
        f.ev("gh_ding", k as i64, vec![iv(h)]);
    }
    if !s.done[4] && b >= CRATER {
        s.done[4] = true;
        let h = hurts(f, DMG_FALL, "bellfall");
        f.ev("gh_crater", k as i64, vec![fv(plate[0]), fv(plate[1]), iv(h)]);
    }
    if f.winner.is_some() || f.balls[o].hp <= 0.0 {
        stop(f, k, "gh_end");
        return;
    }
    // the tower falls apart: some of its bars stay, ringing
    while s.laid < FALLEN.len() && b >= CRATER + 0.25 + 0.2 * s.laid as f64 {
        let (c, m, len) = FALLEN[s.laid];
        s.laid += 1;
        let m = unit(ud(m[0] * s.side, m[1]));
        let c = spot(c, s.side);
        lay(f, k, geom::sub(c, geom::scale(m, super::OFF)), m, len);
    }
    if !s.done[5] && b >= BURST {
        s.done[5] = true;
        let away = geom::sub(ud(0.0, -0.3), plate);
        let lim = f.rules.a - radius(f, o);
        f.balls[o].p = inside(plate, lim);
        release(f, o, away);
        let hurt = land(f, k, DMG_BURST, "burst", plate);
        if hurt {
            f.balls[o].boost = 0.0;
            f.knock(o, away, KNOCK_BURST);
        }
        f.ev(
            "gh_burst",
            k as i64,
            vec![fv(plate[0]), fv(plate[1]), iv(i64::from(hurt))],
        );
    }
    if b >= END {
        stand(f, k);
        f.ev("gh_end", k as i64, Vec::<Value>::new());
        return;
    }
    f.brain.glock[k].tower = Some(s);
}
