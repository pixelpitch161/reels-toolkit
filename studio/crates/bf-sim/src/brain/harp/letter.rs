//! SEALED, its level 3 special, 12 beats: from the left corner it slaps the canvas, and the ring's four corners fold to
//! the middle, one a beat: an envelope. An enemy that stands under one is pushed in, and the last one, the top, shuts it
//! in. A drop of golden wax, and the seal jumps on it, belly first (SPLAT); the ropes twang the letter out of the video,
//! something large is under the ice, and it comes back with a bite out of it and bursts. The burst can end the fight.
//!
//! In the engine nobody leaves the ring: while the letter is away the enemy's place is the middle, where it comes back
//! to. An enemy that the last flap cannot take (it is off the floor in a move of its own) bursts out through it
//! ([`EMPTY`]).
//!
//! Events: `hpc_start` (t0, the seal's spot x, y), `hpc_in` (1 if the enemy is in it), `hpc_splat` (x, y), `hpc_burst` (x,
//! y, way x, y, 1 if the enemy was in it), `hpc_end` (1 if it ran to its end). Hits: `flap`, `splat`, `letter`.

use super::{
    AGAIN, D, EDGE, FRAIL, SOON, U, ang, astray, between, clear, done, free, fv, gone, hit, iv, pay, put_down, smooth,
    stand, stares, take,
};
use crate::ball::Slot;
use crate::brain::pacing;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The beats: the first flap, the enemy stares up at the last one, that one shuts, how long it tries; the splat, the seal's jump there and its slide off; the
/// letter leaves; a fish; it bursts; the ring is flat again.
const FOLDS: f64 = 2.0;
const DARK: f64 = 4.5;
const SHUTS: f64 = 5.0;
const TRIES: f64 = 6.5;
const JUMPS: f64 = 6.4;
const SPLAT: f64 = 7.0;
const SLIDES: f64 = 7.3;
const LEAVES: f64 = 8.5;
const FISH: (f64, f64) = (9.0, 9.5);
const BURSTS: f64 = 11.0;
const ENDS: f64 = 12.0;
/// An empty one is over on this beat.
const EMPTY: f64 = 8.0;
/// Units a second a flap pushes, and how far from its crease it leaves the enemy (in radii).
const PUSH: f64 = 7.0;
const CREASE: f64 = 0.9;
/// How far past the middle the tip of a flap still hits a ball.
const TIP: f64 = 0.2;
/// How far from the middle the bump runs about.
const ROAMS: f64 = 0.8;
/// Where the seal sits after the splat: this far left of the middle.
const ASIDE: f64 = 2.3;
/// Damage, of 100 HP.
const DMG_FLAP: f64 = 1.0;
const DMG_SPLAT: f64 = 8.0;
const DMG_BURST: f64 = 11.0;
const DMG_OUT: f64 = 4.0;
const KNOCK_BURST: f64 = 2.8;
/// How much of a hit lands on the seal while the ring folds, and once the enemy is in.
const FOLDING: f64 = 0.6;
const SHUT: f64 = 0.35;

/// The special under way.
#[derive(Clone, Debug)]
pub struct Letter {
    t0: f64,
    /// Where it set out from, and its corner.
    from: V2,
    spot: V2,
    /// Corners folded so far.
    folded: usize,
    /// Whether the enemy is in it (`None`: not decided yet), and where it was taken, when.
    has: Option<bool>,
    at: V2,
    x_in: f64,
    /// The way the bump runs round.
    round: f64,
    splat: bool,
    away: bool,
    fed: bool,
    burst: bool,
}

/// The way from the middle to the corner that folds as number `i`: left, right, bottom, top of the picture.
fn corner(i: usize) -> V2 {
    match i {
        0 => geom::scale(U, -1.0),
        1 => U,
        2 => D,
        _ => geom::scale(D, -1.0),
    }
}

/// How much of a hit lands on the seal at `t`.
pub(super) fn guard(s: &Letter, t: f64, beat: f64) -> f64 {
    if (t - s.t0) / beat < SHUTS {
        FOLDING * FRAIL
    } else {
        SHUT
    }
}

/// It begins on the beat `t0`.
pub(super) fn start(f: &mut Fight, k: usize, t0: f64) -> Letter {
    f.brain.harp[k].sealed = true;
    let me = f.balls[k].p;
    let lim = f.rules.a - radius(f, k) - EDGE;
    let spot = [-lim, lim];
    f.ev("hpc_start", k as i64, vec![fv(t0), fv(spot[0]), fv(spot[1])]);
    let round = if f.rng.random() < 0.5 { 1.0 } else { -1.0 };
    Letter {
        t0,
        from: me,
        spot,
        folded: 0,
        has: None,
        at: [0.0, 0.0],
        x_in: 0.0,
        round,
        splat: false,
        away: false,
        fed: false,
        burst: false,
    }
}

/// Its step; `None` when it is over.
pub(super) fn step(f: &mut Fight, k: usize, mut s: Letter, dt: f64, torn: bool) -> Option<Letter> {
    let (o, beat) = (1 - k, f.rules.beat);
    let x = (f.t - s.t0) / beat + 1e-9;
    if torn {
        // before the last flap it can still come back
        let after = if s.has == Some(true) { AGAIN[1] } else { SOON };
        return over(f, k, &s, false, after);
    }
    place(f, k, &s, x);
    while s.folded < 4 && x >= FOLDS + s.folded as f64 {
        fold(f, k, &mut s);
    }
    if s.has.is_none() {
        push(f, k, &s, dt);
        if x >= DARK {
            stares(f, o);
        }
        if s.folded == 4 {
            shut(f, k, &mut s, x);
        }
    }
    if s.has == Some(true) && !s.burst {
        let p = if s.splat {
            between(s.at, [0.0, 0.0], smooth((x - SPLAT) / 0.8))
        } else {
            roam(&s, x)
        };
        take(f, k, p);
        f.brain.harp[k].foe = if x >= LEAVES { 6 } else { 5 };
    }
    if !s.splat && s.has.is_some() && x >= SPLAT {
        s.splat = true;
        s.at = if s.has == Some(true) { f.balls[o].p } else { [0.0, 0.0] };
        let at = s.at;
        f.ev("hpc_splat", k as i64, vec![fv(at[0]), fv(at[1])]);
        if s.has == Some(true) {
            hit(f, k, DMG_SPLAT, "splat", at, false);
        }
    }
    if s.has == Some(false) {
        return if x >= EMPTY {
            over(f, k, &s, true, AGAIN[1])
        } else {
            Some(s)
        };
    }
    if !s.away && x >= LEAVES {
        s.away = true;
        // nothing the enemy left lying in the air flies on without it
        clear(f, k);
    }
    if !s.fed && x >= FISH.0 {
        s.fed = true;
        pay(f, k, s.t0 + FISH.1 * beat);
    }
    if !s.burst && x >= BURSTS {
        s.burst = true;
        // away from the seal, into the ropes on the far side
        let way = astray(f, U, 0.7);
        burst(f, k, way, true);
        hit(f, k, DMG_BURST, "letter", [0.0, 0.0], true);
        put_down(f, k, way, KNOCK_BURST);
    }
    if x >= ENDS {
        return over(f, k, &s, true, AGAIN[1]);
    }
    Some(s)
}

fn burst(f: &mut Fight, k: usize, way: V2, full: bool) {
    let p = f.balls[1 - k].p;
    let data = vec![fv(p[0]), fv(p[1]), fv(way[0]), fv(way[1]), iv(i64::from(full))];
    f.ev("hpc_burst", k as i64, data);
}

/// Where the seal is: in its corner, on the wax, beside the envelope.
fn place(f: &mut Fight, k: usize, s: &Letter, x: f64) {
    let aside = geom::scale(U, -ASIDE);
    let p = if x < 1.0 {
        between(s.from, s.spot, smooth(x))
    } else if x < JUMPS {
        s.spot
    } else if x < SLIDES {
        between(s.spot, s.at, smooth((x - JUMPS) / (SPLAT - JUMPS)))
    } else {
        between(s.at, aside, smooth((x - SLIDES) / 0.9))
    };
    stand(f, k, p);
    // it looks to the middle all the time
    f.brain.harp[k].look = Some(ang(U));
}

/// The next corner folds over.
fn fold(f: &mut Fight, k: usize, s: &mut Letter) {
    let c = corner(s.folded);
    s.folded += 1;
    let foe = f.balls[1 - k].p;
    // its tip comes down on the middle of the ring: all but the far side is under it
    if s.folded < 4 && geom::dot(foe, c) > -TIP && within_reach(f, 1 - k) {
        hit(f, k, DMG_FLAP, "flap", foe, false);
    }
}

/// How far the enemy stands out over the crease of corner `c` with more than a foot of its ball.
fn deep(f: &Fight, k: usize, c: V2) -> f64 {
    let o = 1 - k;
    let crease = f.rules.a * std::f64::consts::FRAC_1_SQRT_2 - CREASE * radius(f, o);
    geom::dot(f.balls[o].p, c) - crease
}

/// Whether a flap can push fighter `o` at all.
fn within_reach(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    !(b.held || b.carried || gone(f, o))
}

/// The corners that lie folded keep the enemy off what was under them.
fn push(f: &mut Fight, k: usize, s: &Letter, dt: f64) {
    let o = 1 - k;
    if !within_reach(f, o) {
        return;
    }
    for i in 0..s.folded {
        let c = corner(i);
        let over = deep(f, k, c);
        if over <= 0.0 {
            continue;
        }
        let b = &mut f.balls[o];
        b.p = geom::sub(b.p, geom::scale(c, over.min(PUSH * dt)));
        let out = geom::dot(b.v, c);
        if out > 0.0 {
            b.v = geom::sub(b.v, geom::scale(c, 1.5 * out));
        }
        f.brain.harp[k].foe = 4;
    }
}

/// The last corner is over: the enemy is in it as soon as it can be taken, or bursts out.
fn shut(f: &mut Fight, k: usize, s: &mut Letter, x: f64) {
    let o = 1 - k;
    let foe = f.balls[o].p;
    if free(f, o) {
        s.has = Some(true);
        (s.at, s.x_in) = (foe, x);
        take(f, k, foe);
        clear(f, k);
        f.ev("hpc_in", k as i64, vec![iv(1)]);
        hit(f, k, DMG_FLAP, "flap", foe, false);
    } else if x >= TRIES {
        s.has = Some(false);
        f.ev("hpc_in", k as i64, vec![iv(0)]);
        let way = astray(f, U, 0.7);
        burst(f, k, way, false);
        if hit(f, k, DMG_OUT, "letter", foe, false) {
            pacing::flung(f, o);
            f.knock(o, way, 1.5);
        }
    }
}

/// Where the bump under the paper is on beat `x`: about in the envelope, back near the middle for the splat.
fn roam(s: &Letter, x: f64) -> V2 {
    let u = x - s.x_in;
    let a = ang(s.at) + s.round * 4.2 * u;
    let r = ROAMS * (1.0 - 0.6 * smooth((x - SPLAT + 0.6) / 0.6));
    let q = geom::scale(super::dirv(a), r * (0.75 + 0.25 * bf_core::dmath::cos(5.0 * u)));
    between(s.at, q, smooth(u / 0.5))
}

fn over(f: &mut Fight, k: usize, s: &Letter, whole: bool, after: f64) -> Option<Letter> {
    done(f, k, s.t0, Slot::Unlock2, after);
    f.ev("hpc_end", k as i64, vec![iv(i64::from(whole))]);
    None
}
