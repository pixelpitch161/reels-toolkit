//! PRESS F, the ACOUSTIC's level 3 special from its second form on (form 1's FINGERPICK): the ring's floor is the neck of a guitar and
//! a giant left hand takes the F chord on it, the one every beginner fails at.
//!
//! The hand comes in over one of the two back ropes ([`Hand`]). In its own frame `along` runs from its knuckles to its
//! fingertips, `across` from the nut up the neck. The index finger's lane is at `across` = `c`; middle, ring and little finger stand
//! further up, where the F has them, and are walls while they are down.
//!
//! Beats: 0 he leaps to where one strums, 0.5, 1 and 1.5 the three fingers, 2 the lane is announced, 2.75 it locks, 3
//! the index finger falls flat, 3.5 he strums: BZZT, 4.5 it presses harder, 5 he strums: a clean F, and the enemy squirts out
//! from under it; 5.75 it slides to a stop, short of the ropes; 7 the floor is a floor again. Nobody under it: the F rings at the first try (3.5) and
//! he bows.
//!
//! Events: `agf_start` (which hand, `c`, from x, y, where he stands x, y), `agf_finger` (0 the middle finger, 1 the ring finger, 2 the little one; 1 if it hit), `agf_lane` (`c`,
//! when it falls, 1 once it is locked), `agf_fall` (`c`, 1 if somebody is under it, the enemy's x, y), `agf_buzz`, `agf_press`,
//! `agf_clean` (1 if somebody was under it, from x, y, to x, y, when it stops), `agf_end`. Hits: `finger`, `barre`,
//! `f_chord`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::super::Want;
use super::super::blocks::View;
use super::super::tells::{self, Shape};
use super::{
    bv, carry_me, foe_lost, free, fv, gripped, inside, iv, lerp, lim_of, over, release, seized, set_down, smooth, strike, sway, take,
};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The fingers land in this order (0 middle, 1 ring, 2 little: the longest first), on these beats.
pub const ORDER: [usize; 3] = [1, 0, 2];
pub const FINGERS: [f64; 3] = [0.5, 1.0, 1.5];
pub const LANE: f64 = 2.0;
pub const LOCK: f64 = 2.75;
pub const FALL: f64 = 3.0;
pub const BUZZ: f64 = 3.5;
pub const PRESS: f64 = 4.5;
pub const CLEAN: f64 = 5.0;
pub const STOP: f64 = 5.75;
pub const UP: f64 = 6.25;
pub const END: f64 = 7.0;
/// The same, when nobody is under it.
pub const MISS_UP: f64 = 5.0;
pub const MISS_END: f64 = 6.0;

/// The three other fingers: how far up the neck from the index finger's lane, where the tip stands along the hand, half their
/// width.
pub const OTHERS: [(f64, f64, f64); 3] = [(1.2, -0.35, 0.42), (1.95, 1.5, 0.42), (2.72, 0.4, 0.36)];
/// How far out of its place each of them lands: it slides home from there in [`HOME`] beats, and takes whoever is in its way along,
/// towards the index finger's lane.
const OUTSIDE: [f64; 3] = [0.9, 1.05, 1.2];
const HOME: f64 = 0.9;
/// Half the index finger's width as it hits, and as it is announced.
const HALF: f64 = 0.8;
pub const HALF_SAID: f64 = 0.55;
/// Where its lane may lie.
const C0: f64 = -2.25;
const C1: f64 = 0.4;
/// The lane follows the enemy this far.
const LEASH: f64 = 0.7;
/// How far out of reach the enemy may be when it starts.
const OUT: f64 = 0.8;
/// Where he strums.
const POST: (f64, f64) = (2.15, 2.0);

const DMG_FINGER: f64 = 2.5;
const DMG_BARRE: f64 = 6.0;
const DMG_CLEAN: f64 = 6.0;

/// Over which back rope the hand comes: the right one, its fingers pointing to the lower left; or the left one, a quarter turn on.
/// (Never mirrored: that would be a right hand.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hand {
    Right,
    Left,
}

impl Hand {
    pub fn code(self) -> i64 {
        match self {
            Hand::Right => 0,
            Hand::Left => 1,
        }
    }

    /// (across, along) of a place in the ring.
    pub fn local(self, p: V2) -> (f64, f64) {
        match self {
            Hand::Right => (p[0], p[1]),
            Hand::Left => (-p[1], p[0]),
        }
    }

    /// The place in the ring.
    pub fn ring(self, across: f64, along: f64) -> V2 {
        match self {
            Hand::Right => [across, along],
            Hand::Left => [along, -across],
        }
    }
}

/// The beat finger `i` (0 middle, 1 ring, 2 little) lands on.
pub fn lands(i: usize) -> f64 {
    ORDER.iter().position(|&j| j == i).map_or(0.0, |n| FINGERS[n])
}

/// How far up the neck from the lane it stands, `b` beats into the F.
pub fn finger_at(i: usize, b: f64) -> f64 {
    OTHERS[i].0 + OUTSIDE[i] * (1.0 - smooth((b - lands(i)) / HOME))
}

/// One F.
#[derive(Clone, Copy, Debug)]
pub struct Grip {
    t0: f64,
    hand: Hand,
    from: V2,
    /// The lane, where it was announced, and what the other fingers' places are measured from.
    c: f64,
    root: f64,
    said: Option<f64>,
    locked: bool,
    down: usize,
    touched: bool,
    fallen: bool,
    under: Option<V2>,
    done: usize,
    /// It squirts out: from, to.
    out: Option<(V2, V2)>,
}

/// On which beats it may start: the finger falls on the bar's first or third.
pub(super) fn starts(kb: i64) -> bool {
    kb.rem_euclid(2) == 1
}

/// The hand whose reach the enemy will be in, or nearest to, and how far out of it.
fn hand(f: &Fight, k: usize) -> (Hand, f64, f64) {
    let o = 1 - k;
    let secs = 2.5 * f.rules.beat;
    // (nobody runs in a straight line that long)
    let to = geom::scale(super::super::lead(f, f.balls[k].p, o, secs), 0.5);
    let q = inside(geom::add(f.balls[o].p, to), lim_of(f, o));
    let one = |h: Hand| {
        let (across, _) = h.local(q);
        // (a little further up than the enemy: the fingers close towards the lane)
        let c = (across + 0.25).clamp(C0, C1);
        (h, c, (across - c).abs())
    };
    let (a, b) = (one(Hand::Right), one(Hand::Left));
    if a.2 < b.2 - 1e-9 || ((a.2 - b.2).abs() < 1e-9 && a.1 <= b.1) { a } else { b }
}

pub(super) fn fits(f: &Fight, k: usize) -> bool {
    let late = f.balls[k].ready[1].is_some_and(|r| f.t - r > 10.0 * f.rules.beat);
    late || hand(f, k).2 <= OUT
}

pub(super) fn start(f: &mut Fight, k: usize) {
    let (hand, c, _) = hand(f, k);
    let from = f.balls[k].p;
    let post = hand.ring(POST.0, POST.1);
    f.ev(
        "agf_start",
        k as i64,
        vec![
            iv(hand.code()),
            fv(c),
            fv(from[0]),
            fv(from[1]),
            fv(post[0]),
            fv(post[1]),
        ],
    );
    f.brain.acoustic[k].grip = Some(Grip {
        t0: f.t,
        hand,
        from,
        c,
        root: c,
        said: None,
        locked: false,
        down: 0,
        touched: false,
        fallen: false,
        under: None,
        done: 0,
        out: None,
    });
}

fn off(f: &mut Fight, k: usize) {
    let p = f.balls[1 - k].p;
    let way = geom::sub(p, f.balls[k].p);
    release(f, k, way, 0.0);
    set_down(f, k);
    f.brain.acoustic[k].grip = None;
    f.ev("agf_end", k as i64, Vec::<Value>::new());
    over(f, k);
}

/// The fingers that stand on the floor push the enemy aside.
fn walls(f: &mut Fight, k: usize, s: &mut Grip) {
    let o = 1 - k;
    if !free(f, o) {
        return;
    }
    let rad = radius(f, o);
    let b = (f.t - s.t0) / f.rules.beat;
    for &i in &ORDER[..s.down] {
        let (_, tip, half) = OTHERS[i];
        let (ac, al) = s.hand.local(f.balls[o].p);
        let x = s.root + finger_at(i, b);
        let end = tip - half;
        let near = al.min(end);
        let (dx, dy) = (ac - x, al - near);
        let d = dmath::hypot(dx, dy);
        let most = half + 0.85 * rad;
        if d >= most {
            continue;
        }
        let just = b - lands(i) < 0.15;
        let (nx, ny) = if d < 0.05 || (just && dy.abs() < 0.3) { (-1.0, 0.0) } else { (dx / d, dy / d) };
        let to = s.hand.ring(x + nx * most, near + ny * most);
        let lim = lim_of(f, o);
        let to = inside(to, lim);
        let n = s.hand.ring(nx, ny);
        let b = &mut f.balls[o];
        b.p = to;
        let into = geom::dot(b.v, n);
        if into < 0.0 {
            b.v = geom::sub(b.v, geom::scale(n, 1.6 * into));
        }
        if just && !s.touched {
            s.touched = true;
            let at = f.balls[o].p;
            strike(f, k, DMG_FINGER, "finger", at, 0);
        }
    }
}

pub(super) fn step(f: &mut Fight, k: usize) {
    let Some(mut s) = f.brain.acoustic[k].grip else { return };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let b = (t - s.t0) / beat;
    if seized(f, k) || foe_lost(f, k) {
        off(f, k);
        return;
    }
    let up = if s.under.is_some() || !s.fallen { UP } else { MISS_UP };
    let post = inside(s.hand.ring(POST.0, POST.1), lim_of(f, k));
    if b < up {
        let u = b.clamp(0.0, 1.0);
        let far = geom::norm(geom::sub(post, s.from));
        carry_me(
            f,
            k,
            lerp(s.from, post, smooth(u)),
            (0.35 * far).min(1.1) * dmath::sin(PI * u),
        );
    } else {
        set_down(f, k);
    }
    while s.down < 3 && b + 1e-9 >= FINGERS[s.down] {
        s.down += 1;
        let was = s.touched;
        walls(f, k, &mut s);
        f.ev("agf_finger", k as i64, vec![iv(ORDER[s.down - 1] as i64), bv(s.touched && !was)]);
    }
    if b < up {
        walls(f, k, &mut s);
    }
    if !s.fallen && b + 1e-9 >= LANE {
        let (ac, _) = s.hand.local(f.balls[o].p);
        if s.said.is_none() {
            // where the other three have left the enemy, if the hand can still reach that far from where it stands
            s.c = ac.clamp((s.root - 0.8).max(C0), s.root + 0.4);
            s.said = Some(s.c);
            let p0 = s.hand.ring(s.c, -f.rules.a);
            let u = s.hand.ring(0.0, 1.0);
            let len = 2.0 * f.rules.a;
            tells::publish(
                f,
                k,
                Shape::Line {
                    p0,
                    u,
                    len,
                    half: HALF_SAID,
                },
                s.t0 + FALL * beat,
            );
            f.ev("agf_lane", k as i64, vec![fv(s.c), fv(s.t0 + FALL * beat), iv(0)]);
        }
        let said = s.said.unwrap_or(s.c);
        if b < LOCK {
            let want = ac.clamp(said - LEASH, said + LEASH).clamp(C0 - 0.1, s.root + 0.45);
            let most = 4.0 * f.rules.dt;
            s.c += (want - s.c).clamp(-most, most);
        } else if !s.locked {
            s.locked = true;
            f.ev("agf_lane", k as i64, vec![fv(s.c), fv(s.t0 + FALL * beat), iv(1)]);
        }
        if b + 1e-9 >= FALL {
            s.fallen = true;
            let foe = f.balls[o].p;
            let (ac, al) = s.hand.local(foe);
            let half = HALF + (radius(f, o) - f.rules.r).max(0.0);
            let much = sway(f);
            let hit = (ac - s.c).abs() < half && free(f, o) && strike(f, k, DMG_BARRE * much, "barre", foe, 0);
            if hit {
                // (it is wedged in the middle of the lane, not in the ropes)
                let p = inside(s.hand.ring(s.c, al.clamp(-1.3, 1.5)), lim_of(f, o));
                s.under = Some(p);
                take(f, k, foe, 0.0);
            }
            f.ev("agf_fall", k as i64, vec![fv(s.c), bv(hit), fv(foe[0]), fv(foe[1])]);
        }
    }
    let marks: &[(f64, &str)] = if s.under.is_some() {
        &[(BUZZ, "agf_buzz"), (PRESS, "agf_press")]
    } else {
        &[]
    };
    if let Some(&(at, name)) = marks.get(s.done)
        && s.fallen
        && b + 1e-9 >= at
    {
        s.done += 1;
        f.ev(name, k as i64, Vec::<Value>::new());
    }
    if let (Some(p), None) = (s.under, s.out) {
        let was = f.balls[o].p;
        take(f, k, lerp(was, p, 0.3), 0.0);
        if b + 1e-9 >= CLEAN {
            let much = sway(f);
            strike(f, k, DMG_CLEAN * much, "f_chord", p, 0);
            // like wet soap: past the fingertip or away from the other fingers, wherever there is room
            let lim = lim_of(f, o);
            let (ac, al) = s.hand.local(p);
            let mut best = (f64::NEG_INFINITY, p);
            for (dc, da) in [(-1.0, 0.0), (-0.8, 0.6), (-0.8, -0.6), (0.0, 1.0), (-0.35, 0.94)] {
                let to = s.hand.ring(ac + 2.4 * dc, al + 2.4 * da);
                let to = inside(to, (lim - 0.25).max(0.0));
                let score = geom::norm(geom::sub(to, p)) + f.rng.uniform(0.0, 0.5);
                if score > best.0 {
                    best = (score, to);
                }
            }
            s.out = Some((p, best.1));
            let to = best.1;
            f.ev(
                "agf_clean",
                k as i64,
                vec![
                    iv(1),
                    fv(p[0]),
                    fv(p[1]),
                    fv(to[0]),
                    fv(to[1]),
                    fv(s.t0 + STOP * beat),
                ],
            );
        }
    } else if let Some((p, to)) = s.out {
        if f.brain.acoustic[k].foe.is_some() {
            let u = ((b - CLEAN) / (STOP - CLEAN)).clamp(0.0, 1.0);
            take(f, k, lerp(p, to, 1.0 - (1.0 - u) * (1.0 - u)), 0.3 * dmath::sin(PI * u));
            if u >= 1.0 {
                release(f, k, geom::sub(to, p), 0.0);
            }
        }
    } else if s.fallen && s.under.is_none() && s.done == 0 && b + 1e-9 >= BUZZ {
        // the first try rings, for once
        s.done = 1;
        let foe = f.balls[o].p;
        f.ev(
            "agf_clean",
            k as i64,
            vec![iv(0), fv(foe[0]), fv(foe[1]), fv(foe[0]), fv(foe[1]), fv(t)],
        );
    }
    f.brain.acoustic[k].grip = Some(s);
    let end = if s.fallen && s.under.is_none() { MISS_END } else { END };
    if b + 1e-9 >= end || (gripped(f, o) && s.under.is_some()) {
        off(f, k);
    }
}

pub(super) fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    f.brain.acoustic[k].grip?;
    Some(super::super::blocks::circle(v, super::STALK, 0.8))
}
