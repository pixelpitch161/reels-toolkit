//! SHIP AHOY, the CONTRABASS CLARINET's second special in form 2 (in the place of the roster's MOTORBOAT).
//!
//! It heaves, and something heaves back: the tug is dragged up the ring, the side lights in the fog go out, and two big
//! yellow ones come on. They blink. An arm slaps down on either side of the enemy and stays there, the third one has it: slammed
//! left, slammed right, and held up to two bored eyes. The tug sounds its horn, far too big a one for it: the eyes go wide,
//! the enemy flies across the ring into the ropes, and there is nobody in the fog. When it comes again it does not bother
//! with the first two arms.
//!
//! Events: `kcf_start` (when, which visit), `kcf_slap` (the tip, its side: -1 left, 1 right; 1 if it hit, when), `kcf_grab`
//! (where, 1 if it has the enemy), `kcf_slam` (where, 0 or 1), `kcf_horn` (where the tug is: its horn), `kcf_fling` (from, to,
//! when, until), `kcf_end` (1 if it had the enemy to the end).

use super::*;
use crate::brain::{pacing, tells};

/// The tug is dragged from this beat on, and how far.
const DRAGS: f64 = 2.0;
const DRAG: f64 = 1.0;
/// The beats of the first two arms, and of the third: the first time, and later.
const SLAPS: [f64; 2] = [4.0, 5.0];
const GRABS: [f64; 2] = [6.0, 3.0];
/// Until which beat the enemy stares at the lights the first time.
const STARES: f64 = 3.5;
/// From the third arm's beat: the slams, up to the eyes, the horn, the throw, the end; and how long it gropes about.
const SLAMS: [f64; 2] = [1.0, 2.0];
const EYES: f64 = 3.0;
const HORN: f64 = 4.0;
const FLINGS: f64 = 4.3;
const FLIES: f64 = 0.8;
const ENDS: f64 = 6.0;
const GROPES: f64 = 1.5;
/// How far beside the enemy the arms come down, how wide they are, and how early they know where.
const BESIDE: f64 = 1.0;
const ARM: f64 = 0.85;
const KNOWS: f64 = 0.45;
/// How near the tip of the third arm must be.
const REACH: f64 = 1.1;
/// How high it lifts, and how far left and right it slams.
const LIFT: f64 = 3.2;
const SWING: f64 = 1.4;
/// How far from the post it holds the enemy up.
const SHOWS: f64 = 1.7;
/// Damage, of 100 HP.
const DMG_SLAP: f64 = 2.0;
const DMG_SLAM: f64 = 3.6;
const DMG_FLING: f64 = 7.0;
const KNOCK: f64 = 1.0;
/// How much of a hit lands on the tug meanwhile.
pub(super) const GUARD: f64 = 0.5;

/// The special under way.
#[derive(Clone, Debug)]
pub struct Kraken {
    t0: f64,
    from: V2,
    base: V2,
    visit: i64,
    /// The beat of the third arm.
    grab: f64,
    /// Slaps done; where the next one comes down; where the arms lie.
    slaps: usize,
    tip: Option<V2>,
    lie: [Option<V2>; 2],
    /// Where the third arm gropes, and until when it is on its way there.
    gropes: Option<(V2, f64)>,
    /// Whether it has the enemy (`None`: not yet), and where it took it, when.
    has: Option<bool>,
    at: V2,
    x_in: f64,
    slams: usize,
    horn: bool,
    flung: bool,
    way: V2,
}

/// It begins on the beat `t0`.
pub(super) fn start(f: &mut Fight, k: usize, t0: f64) -> Kraken {
    let visit = f.brain.cbclar[k].came[1].min(1);
    let (me, base) = (f.balls[k].p, hauling(f, k));
    f.ev("kcf_start", k as i64, vec![fv(t0), iv(visit)]);
    toot(f, k, 3, t0);
    Kraken {
        t0,
        from: me,
        base,
        visit,
        grab: GRABS[visit as usize],
        slaps: if visit == 0 { 0 } else { SLAPS.len() },
        tip: None,
        lie: [None; 2],
        gropes: None,
        has: None,
        at: [0.0, 0.0],
        x_in: 0.0,
        slams: 0,
        horn: false,
        flung: false,
        way: D,
    }
}

/// Its step; `None` when it is over.
pub(super) fn step(f: &mut Fight, k: usize, mut s: Kraken, torn: bool) -> Option<Kraken> {
    let (o, beat) = (1 - k, f.rules.beat);
    let x = (f.t - s.t0) / beat + 1e-9;
    if torn {
        let after = if s.slams > 0 { AGAIN[1] } else { SOON };
        return over(f, k, &s, false, after);
    }
    place(f, k, &s, x);
    if x >= DRAGS && x < if s.visit == 0 { STARES } else { s.grab } {
        stares(f, o);
    }
    slaps(f, k, &mut s, x);
    if s.has.is_none() {
        fence(f, k, &s);
        grope(f, k, &mut s, x);
    }
    let y = x - s.grab;
    match s.has {
        None => {}
        Some(false) => {
            if !s.horn && y >= GROPES + 0.5 {
                horn(f, k, &mut s);
            }
            if y >= GROPES + 1.5 {
                return over(f, k, &s, false, SOON);
            }
        }
        Some(true) => {
            if s.slams < SLAMS.len() && y >= SLAMS[s.slams] {
                let at = side_spot(f, k, &s, s.slams);
                take(f, k, at, 4, 0.0);
                f.ev("kcf_slam", k as i64, vec![fv(at[0]), fv(at[1]), iv(s.slams as i64)]);
                s.slams += 1;
                hit(f, k, DMG_SLAM, "kraken_slam", at, false);
            }
            if !s.horn && y >= HORN {
                horn(f, k, &mut s);
            }
            if !s.flung && y < FLINGS {
                carry(f, k, &s, y);
            } else if !s.flung {
                fling(f, k, &mut s);
            } else if y >= ENDS && f.brain.cbclar[k].flight.is_none() {
                return over(f, k, &s, true, AGAIN[1]);
            }
        }
    }
    Some(s)
}

/// The first two arms: on its left, on its right.
fn slaps(f: &mut Fight, k: usize, s: &mut Kraken, x: f64) {
    let o = 1 - k;
    if s.slaps >= SLAPS.len() {
        return;
    }
    let (n, xs) = (s.slaps, SLAPS[s.slaps]);
    let side = if n == 0 { -1.0 } else { 1.0 };
    if s.tip.is_none() && x >= xs - KNOWS {
        let q = geom::add(f.balls[o].p, geom::scale(U, side * BESIDE));
        s.tip = Some(inside(f, q, 0.3));
    }
    if x < xs {
        return;
    }
    let tip = s.tip.take().unwrap_or(f.balls[o].p);
    s.slaps += 1;
    s.lie[n] = Some(tip);
    let foe = f.balls[o].p;
    let there = !(f.balls[o].held || f.balls[o].carried || gone(f, o));
    let hurt = there && dist(foe, tip) < ARM && hit(f, k, DMG_SLAP, "kraken_slap", foe, false);
    let t = s.t0 + xs * f.rules.beat;
    let data = vec![fv(tip[0]), fv(tip[1]), iv(side as i64), iv(i64::from(hurt)), fv(t)];
    f.ev("kcf_slap", k as i64, data);
}

/// The arms that lie there keep the enemy between them.
fn fence(f: &mut Fight, k: usize, s: &Kraken) {
    let o = 1 - k;
    let b = &f.balls[o];
    if b.held || b.carried || b.air || b.walking || gone(f, o) {
        return;
    }
    let r = radius(f, o);
    for (n, tip) in s.lie.iter().enumerate() {
        let Some(tip) = *tip else {
            continue;
        };
        let side = if n == 0 { -1.0 } else { 1.0 };
        let b = &mut f.balls[o];
        let gap = side * geom::dot(geom::sub(tip, b.p), U) - 0.3 - r;
        if gap >= 0.0 || geom::dot(geom::sub(b.p, tip), D) > 0.4 {
            continue;
        }
        let push = (-gap).min(5.0 * f.rules.dt);
        b.p = geom::sub(b.p, geom::scale(U, side * push));
        let out = geom::dot(b.v, U) * side;
        if out > 0.0 {
            b.v = geom::sub(b.v, geom::scale(U, 2.0 * out * side));
        }
    }
}

/// The third arm: down where the enemy is about to be, and again a little later, until it has it or gives up.
fn grope(f: &mut Fight, k: usize, s: &mut Kraken, x: f64) {
    let o = 1 - k;
    if x < s.grab - KNOWS {
        return;
    }
    let foe = f.balls[o].p;
    let Some((at, there)) = s.gropes else {
        let there = (x + KNOWS).max(s.grab);
        let secs = (there - x) * f.rules.beat;
        let ahead = crate::brain::lead(f, foe, o, secs);
        let at = inside(f, geom::add(foe, geom::scale(ahead, 0.8)), radius(f, o));
        s.gropes = Some((at, there));
        tells::publish(
            f,
            k,
            tells::Shape::Circle { c: at, r: 0.6 },
            s.t0 + there * f.rules.beat,
        );
        return;
    };
    if x < there {
        return;
    }
    let got = dist(foe, at) < REACH && free(f, o);
    if got {
        s.has = Some(true);
        (s.at, s.x_in) = (foe, x);
        if x > s.grab + 0.4 {
            // it took a while: everything that follows is a beat later (or two)
            s.grab = (x + 0.6).floor();
        }
        take(f, k, foe, 4, 0.0);
        clear(f, k);
        f.ev("kcf_grab", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(1)]);
    } else if x + KNOWS > s.grab + GROPES {
        s.has = Some(false);
        f.ev("kcf_grab", k as i64, vec![fv(at[0]), fv(at[1]), iv(0)]);
    } else {
        s.gropes = None;
    }
}

/// Where the slam number `n` comes down: left of the middle of its swing, then right of it.
fn side_spot(f: &Fight, k: usize, s: &Kraken, n: usize) -> V2 {
    let mid = geom::scale(s.at, 0.45);
    let side = if n == 0 { -SWING } else { SWING };
    inside(f, geom::add(mid, geom::scale(U, side)), radius(f, 1 - k) + 0.15)
}

/// In the third arm: up and down on one side, over to the other, and up to the eyes.
fn carry(f: &mut Fight, k: usize, s: &Kraken, y: f64) {
    let show = geom::add(post(f), geom::scale(D, SHOWS));
    let (y0, y1, a, b) = if y < SLAMS[0] {
        (s.x_in - s.grab, SLAMS[0], s.at, side_spot(f, k, s, 0))
    } else if y < SLAMS[1] {
        (SLAMS[0], SLAMS[1], side_spot(f, k, s, 0), side_spot(f, k, s, 1))
    } else {
        (SLAMS[1], EYES, side_spot(f, k, s, 1), show)
    };
    let u = clamp((y - y0) / (y1 - y0).max(1e-6), 0.0, 1.0);
    let (p, z) = if y < SLAMS[1] {
        // up at leisure, down at once
        let drop = clamp((u - 0.72) / 0.28, 0.0, 1.0);
        let up = LIFT * smooth(u / 0.62);
        (between(a, b, smooth((u - 0.1) / 0.75)), up * (1.0 - drop * drop))
    } else {
        // held up, and shaken a little
        let sway = bf_core::dmath::sin((y - EYES) * std::f64::consts::TAU);
        let p = between(a, b, smooth(u));
        let still = smooth((y - EYES) / 0.3);
        (
            geom::add(p, geom::scale(U, 0.12 * sway * still)),
            0.8 * LIFT * smooth(u),
        )
    };
    take(f, k, p, 4, z);
    let turn = if y < SLAMS[1] { 0.6 } else { 0.15 };
    f.brain.cbclar[k].foe_turn += turn * f.rules.dt / f.rules.beat;
}

/// The tug's horn.
fn horn(f: &mut Fight, k: usize, s: &mut Kraken) {
    s.horn = true;
    let me = f.balls[k].p;
    f.ev("kcf_horn", k as i64, vec![fv(me[0]), fv(me[1])]);
}

/// It throws what it has across the ring.
fn fling(f: &mut Fight, k: usize, s: &mut Kraken) {
    let o = 1 - k;
    s.flung = true;
    let from = f.balls[o].p;
    let way = astray(f, D, 0.55);
    s.way = way;
    let to = geom::add(from, geom::scale(way, to_rope(f, from, way, radius(f, o))));
    let (t, secs) = (f.t, FLIES * f.rules.beat);
    pacing::flung(f, o);
    launch(f, k, to, secs, 0.5 * LIFT, 5, 1.5, DMG_FLING, KNOCK);
    let data = vec![fv(from[0]), fv(from[1]), fv(to[0]), fv(to[1]), fv(t), fv(t + secs)];
    f.ev("kcf_fling", k as i64, data);
}

/// The tug: it heaves, it is heaved at, and it pulls against that all the time.
fn place(f: &mut Fight, k: usize, s: &Kraken, x: f64) {
    if x < HEAVES {
        heave(f, k, x, s.from, s.base);
        return;
    }
    let g = unit(geom::sub(s.base, post(f)));
    let y = x - s.grab;
    let let_go = if s.has == Some(true) { FLINGS } else { GROPES + 0.6 };
    let dragged = ease_out((x - DRAGS) / 0.6) * (1.0 - smooth((y - let_go) / 1.2));
    // a little way made in every beat, and lost again on the next
    let beat = x - x.floor();
    let pull = 0.3 * smooth((beat - 0.1) / 0.7) * (1.0 - smooth((beat - 0.86) / 0.14));
    let far = hauled(HEAVES) - DRAG * dragged + if x > 3.0 && y < let_go { pull } else { 0.0 };
    // from side to side it sways as well: there is no holding it
    let sway = 0.35 * bf_core::dmath::sin(1.3 * (x - HEAVES)) * smooth((x - HEAVES) / 1.0);
    let p = geom::add(s.base, geom::add(geom::scale(g, far), geom::scale(rot(g, 1.571), sway)));
    stand(f, k, p);
    let st = &mut f.brain.cbclar[k];
    st.look = Some(ang(g));
    st.slack = if y > let_go { smooth((y - let_go) / 0.8) } else { 0.0 };
}

fn over(f: &mut Fight, k: usize, s: &Kraken, whole: bool, after: f64) -> Option<Kraken> {
    done(f, k, s.t0, Slot::Unlock2, after);
    f.ev("kcf_end", k as i64, vec![iv(i64::from(whole))]);
    None
}
