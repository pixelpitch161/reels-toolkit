//! BASS FLUTE's level 3 special, UP AND AWAY: the J has the enemy, a gust fills the canopy, and up they go, the enemy
//! dangling from the handle. It swings into the corner post, CLONK; the gust doubles and carries them out over the edge
//! of the picture, where it goes on, CLONK, CLONK, with nobody to be seen; they come back in over the other edge; the
//! canopy flips inside out; everything stops; and they come down, the enemy underneath. The flute lands beside it a
//! little later. From then on the floor is wet.
//!
//! The clonks never knock out (nobody should go down out of the picture): the crash does.
//!
//! The fight holds both of them all the way (`Ball::held`) and moves them inside the ring; how high they are, and that
//! they leave the picture, is the picture's. The enemy is dazed until just before the next pop. It starts only when
//! nothing else drives the enemy (or when the J already has it). Something that takes hold of either of them breaks it.
//! While the flute is up there nothing on the floor can hit it ([`Flight::aloft`]).
//!
//! Events: `bf_up` (the flute's x, y, the enemy's x, y, 1 when the J already had it, the beat, the post's x, y, where
//! they come down x, y, and where the flute lands x, y); `bf_clonk` (0 to 2, x, y); `bf_gone`; `bf_in`; `bf_flip`;
//! `bf_freeze`; `bf_fall`; `bf_crash` (x, y); `bf_land` (x, y); `bf_up_break`; `bf_up_end`. Hits: `clonk`, `crash`.

use bf_core::event::Value;

use super::super::clamp;
use super::{DAZE, EARLY, TIP, TUNE, U, driven, ease, fv, inside, iv, leaves_standing, mix, release};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Beats from its start: the J has the enemy, they are off the floor, the first post, they are out of the picture, the
/// two clonks out there, they come back in, the canopy flips, everything stops, they fall, they are down, the flute
/// lands, and it is over.
pub const HAS: f64 = 0.25;
pub const LIFT: f64 = 1.0;
pub const POST: f64 = 3.0;
pub const GUST: f64 = 4.0;
pub const GONE: f64 = 4.6;
pub const OUT1: f64 = 5.0;
pub const OUT2: f64 = 6.0;
pub const IN: f64 = 7.0;
pub const FLIP: f64 = 8.0;
pub const FREEZE: f64 = 8.5;
pub const FALL: f64 = 9.6;
pub const CRASH: f64 = 10.0;
pub const LAND: f64 = 11.0;
pub const END: f64 = 12.0;
/// How far the enemy swings from under the flute.
const SWING: f64 = 0.5;
/// Damage: a clonk, and the crash.
const DMG_CLONK: f64 = 2.0 * TUNE;
const DMG_CRASH: f64 = 8.5 * TUNE;

/// One under way.
#[derive(Clone, Debug, PartialEq)]
pub struct Flight {
    t0: f64,
    /// Where the flute and the enemy were.
    me: V2,
    foe: V2,
    /// The way across the screen it goes, the post it swings into, where they come down, where the flute lands.
    way: V2,
    post: V2,
    down: V2,
    land: V2,
    /// The marks handled.
    done: usize,
}

impl Flight {
    /// Whether the flute is up in the air at `t`.
    pub(super) fn aloft(&self, t: f64, beat: f64) -> bool {
        ((LIFT * 0.5)..(LAND - 0.2)).contains(&((t - self.t0) / beat))
    }
}

/// Its marks, in order.
const MARKS: [(f64, &str); 11] = [
    (POST, "bf_clonk"),
    (GONE, "bf_gone"),
    (OUT1, "bf_clonk"),
    (OUT2, "bf_clonk"),
    (IN, "bf_in"),
    (FLIP, "bf_flip"),
    (FREEZE, "bf_freeze"),
    (FALL, "bf_fall"),
    (CRASH, "bf_crash"),
    (LAND, "bf_land"),
    (END - EARLY, "bf_up_end"),
];

/// Starts it: with what the J carries, or it catches the enemy wherever it is.
pub fn start(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let had = f.brain.bflute[k].pull.take().is_some();
    f.brain.bflute[k].kept = 0;
    if f.brain.bflute[k].zip.take().is_some() {
        f.balls[k].air = false;
    }
    let s = &mut f.brain.bflute[k];
    s.open = false;
    s.aiming = false;
    s.lane = None;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let lim = f.rules.a - radius(f, o);
    // the right-hand post on the screen, out of the picture past it, and back in from the left to the middle
    // (the other way round for each one after the first, and for a flute that stands on the right)
    let s = &mut f.brain.bflute[k];
    let way = geom::scale(U, if (s.ups + k).is_multiple_of(2) { 1.0 } else { -1.0 });
    s.ups += 1;
    let post = geom::scale(way, lim * std::f64::consts::SQRT_2);
    let down = [0.0, 0.0];
    let land = geom::scale(way, -TIP);
    for b in &mut f.balls {
        b.held = true;
        b.boost = 0.0;
        b.v = geom::scale(U, 1e-3);
    }
    // the gust takes what the enemy had in the air
    let mask: Vec<bool> = f.keys.iter().map(|key| key.own == o).collect();
    f.kill_keys(&mask, "cleared", k as i64);
    f.brain.bflute[k].flight = Some(Flight {
        t0: f.t,
        me,
        foe,
        way,
        post,
        down,
        land,
        done: 0,
    });
    let beat = f.rules.beat;
    f.ev(
        "bf_up",
        k as i64,
        vec![
            fv(me[0]),
            fv(me[1]),
            fv(foe[0]),
            fv(foe[1]),
            iv(i64::from(had)),
            fv(beat),
            fv(post[0]),
            fv(post[1]),
            fv(down[0]),
            fv(down[1]),
            fv(land[0]),
            fv(land[1]),
        ],
    );
}

/// Where the flute and the enemy are `into` beats from the start.
fn places(s: &Flight, into: f64) -> (V2, V2) {
    let u = |a: f64, b: f64| ease(clamp((into - a) / (b - a), 0.0, 1.0));
    // the flute flies toward the post, stops short of it, and after the trip out of the picture comes in to the middle
    let near = geom::scale(s.post, 0.62);
    let far = geom::scale(s.post, -0.8);
    let mut me = mix(s.me, near, u(LIFT * 0.6, POST - 0.2));
    if into > GONE {
        me = far;
    }
    if into > IN {
        me = mix(far, s.down, u(IN, FLIP));
    }
    if into > FALL {
        me = mix(s.down, s.land, u(FALL + 0.2, LAND));
    }
    // the enemy comes to the handle, dangles from it, and swings out into the post and back
    let hang = geom::add(me, geom::scale(super::D, 0.1));
    let mut foe = mix(s.foe, hang, u(HAS, LIFT));
    if into > POST - 1.0 && into < GONE {
        let back = geom::add(hang, geom::scale(s.way, -SWING));
        let out = u(POST - 0.45, POST);
        let home = u(POST, POST + 0.9);
        foe = mix(mix(hang, back, u(POST - 1.0, POST - 0.45)), s.post, out);
        foe = mix(foe, hang, home);
    }
    if into > FALL {
        foe = s.down;
    }
    (me, foe)
}

/// The fight is over, or something broke it: both are let go where they are.
pub fn over(f: &mut Fight, k: usize) {
    if f.brain.bflute[k].flight.take().is_some() {
        let o = 1 - k;
        let to = geom::sub(f.balls[o].p, f.balls[k].p);
        if f.balls[o].held {
            release(f, o, to);
        }
        release(f, k, geom::scale(to, -1.0));
        f.ev("bf_up_break", k as i64, Vec::<Value>::new());
    }
}

/// Its step.
pub fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    if f.brain.bflute[k].flight.is_none() {
        return;
    }
    if f.winner.is_some() || driven(f, k) || (driven(f, o) && f.balls[o].held) {
        over(f, k);
        return;
    }
    let Some(mut s) = f.brain.bflute[k].flight.take() else {
        return;
    };
    let beat = f.rules.beat;
    let into = (f.t - s.t0) / beat + 1e-6;
    let (me, foe) = places(&s, into);
    let lim = f.rules.a - radius(f, o);
    f.balls[k].p = inside(me, lim);
    if into < LAND {
        // (a move of the enemy's that let go of it does not bring it down)
        f.balls[k].held = true;
        f.balls[k].boost = 0.0;
    }
    if into < CRASH {
        let b = &mut f.balls[o];
        b.held = true;
        b.p = inside(foe, lim);
        b.stun = b.stun.max(DAZE);
    }
    while s.done < MARKS.len() && into >= MARKS[s.done].0 {
        let (_, what) = MARKS[s.done];
        s.done += 1;
        let p = f.balls[o].p;
        match what {
            "bf_clonk" => {
                let n = MARKS[..s.done].iter().filter(|m| m.1 == what).count() as i64 - 1;
                f.ev(what, k as i64, vec![iv(n), fv(p[0]), fv(p[1])]);
                if leaves_standing(f, k, DMG_CLONK) {
                    f.damage(k, o, DMG_CLONK, "clonk", p, 0);
                }
            }
            "bf_crash" => {
                let q = s.down;
                f.balls[o].p = q;
                f.brain.bflute[k].wet = true;
                f.ev(what, k as i64, vec![fv(q[0]), fv(q[1])]);
                // (a hit this big would send it flying: it lies there until the next pop does)
                let flown = f.brain.pacing.t_flown[o];
                f.damage(k, o, DMG_CRASH, "crash", q, 0);
                f.brain.pacing.t_flown[o] = flown;
                release(f, o, geom::scale(U, 1.0));
                let b = &mut f.balls[o];
                b.boost = 0.0;
                b.stun = b.stun.max((END + 0.1 - CRASH) * beat);
            }
            "bf_land" => {
                let q = s.land;
                f.balls[k].p = q;
                release(f, k, geom::scale(U, 1.0));
                f.ev(what, k as i64, vec![fv(q[0]), fv(q[1])]);
            }
            _ => f.ev(what, k as i64, Vec::<Value>::new()),
        }
    }
    if into >= END - EARLY {
        return;
    }
    f.brain.bflute[k].flight = Some(s);
}
