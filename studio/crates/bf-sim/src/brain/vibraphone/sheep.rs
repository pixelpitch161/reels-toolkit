//! Its level 2 special, COUNTING SHEEP: the yarn balls at the ropes grow legs. One a beat they jump the rope nearest to
//! the enemy, bounce off its head and out again: 1, 2, 3, each taking more of its speed. Half a beat before it lands a
//! sheep's landing spot stands still ([`LOCK`]). The third or the fourth jumper is a **wolf**: it hangs in the air for a
//! whole beat, two units before the enemy, its shadow on the floor for all to see ([`HANG`]), the fleece comes off, and it
//! bites on the ONE of the bar. Two shakes; then **FETCH**: it trots to the Vibraphone, drops the enemy at its feet,
//! sits, gets its pat, and hops out. An enemy too big to carry ([`BIG`]) it only hangs on to.
//!
//! A sheep that misses, or finds the enemy in somebody's hands, counts for nothing. A sheep the enemy's shots or blade
//! meet while it hangs is shorn and runs off.
//!
//! Events: `vs_start` (when, which jumper is the wolf, when it bites); `vs_jump` (which, 1 if the wolf, from the rope x, y,
//! when it jumps, when it lands); `vs_lock` (which, x, y); `vs_boing` (which, x, y, the count); `vs_dud` (which, x, y);
//! `vs_shorn` (which, x, y); `vs_bite` (x, y, 1 if it bit); `vs_shake` (which, x, y); `vb_fetch` (from x, y to x, y, from
//! when to when); `vs_drop` (x, y); `vs_pat` (x, y); `vs_end`. Hits: `sheep`, `wolf`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::{State, TUNE, U2, bv, clamp, free, fv, inside, iv, lerp, release, smooth, sway, take, take_whole, unit};
use crate::brain::blocks::View;
use crate::brain::tells::{self, Shape};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The beats of the bar it can start on: the third (the fourth jumper is the wolf) and the fourth (the third is).
pub const STARTS: [i64; 2] = [2, 3];
/// Beats from the start to the first jump, a sheep's time in the air, and before its landing that the spot stands still.
pub const FIRST: f64 = 1.0;
pub const AIR: f64 = 1.0;
pub const LOCK: f64 = 0.5;
/// Beats the wolf hangs in the air, its shadow under it.
pub const HANG: f64 = 1.0;
/// Beats from the bite to each shake, to the trot, the longest trot, and from the drop to the pat and to the end.
const SHAKES: [f64; 2] = [0.5, 1.0];
const TROT_AT: f64 = 1.5;
const TROT: f64 = 1.5;
const PAT: f64 = 1.0;
const OUT: f64 = 2.0;
/// The enemy's speed after each sheep.
const SLOW: [f64; 4] = [0.67, 0.45, 0.25, 0.2];
/// How far a sheep, and the wolf, may land beside the ball's own radius.
const NEAR: f64 = 0.35;
const JAWS: f64 = 0.65;
/// An enemy with a bigger radius than this is too big to carry.
pub const BIG: f64 = 0.7;
/// Where the wolf lays the enemy: this far from the Vibraphone.
const FEET: f64 = 1.45;
const DMG_SHEEP: f64 = 0.8;
const DMG_BITE: f64 = 2.6;
const DMG_SHAKE: f64 = 2.2;

/// One jumper on its way.
#[derive(Clone, Copy, Debug)]
struct Jump {
    from: V2,
    t_land: f64,
    to: Option<V2>,
}

/// What the wolf does after its bite.
#[derive(Clone, Copy, Debug)]
struct Bite {
    t0: f64,
    at: V2,
    shaken: usize,
    trot: Option<(V2, V2, f64, f64)>,
    dropped: Option<f64>,
    patted: bool,
    big: bool,
}

/// A COUNTING SHEEP under way.
#[derive(Clone, Debug)]
pub struct Sheep {
    t0: f64,
    wolf: usize,
    next: usize,
    air: Option<Jump>,
    /// Sheep that landed on its head.
    count: usize,
    bite: Option<Bite>,
    /// The wolf missed, or the enemy was gone: over then.
    t_end: Option<f64>,
}

/// Starts it, on a beat of [`STARTS`].
pub(super) fn start(f: &mut Fight, k: usize) {
    let (t, beat) = (super::on_beat(f, k), f.rules.beat);
    let wolf = if super::beat_of_bar(f, k) == Some(STARTS[0]) {
        3
    } else {
        2
    };
    f.brain.vibraphone[k].sheep = Some(Sheep {
        t0: t,
        wolf,
        next: 0,
        air: None,
        count: 0,
        bite: None,
        t_end: None,
    });
    f.brain.vibraphone[k].yarn = 0;
    let bites = t + (FIRST + wolf as f64 + AIR + HANG) * beat;
    f.ev("vs_start", k as i64, vec![fv(t), iv(wolf as i64), fv(bites)]);
}

/// The place on the ropes nearest to `p` that a sheep jumps from, moved along the rope for each jumper.
fn rope_by(p: V2, a: f64, i: usize) -> V2 {
    // the back ropes, unless the enemy is right at a front one: the sheep must be seen coming
    let ax = usize::from(p[1] < p[0]);
    let mut q = [0.0; 2];
    q[ax] = -(a + 0.05);
    q[1 - ax] = clamp(p[1 - ax] + [0.0, 0.7, -0.7, 0.35][i % 4], -a + 0.6, a - 0.6);
    q
}

/// Whether a shot or the blade of fighter `o` meets something small at `p`.
fn cut(f: &Fight, o: usize, p: V2) -> bool {
    if f.keys
        .iter()
        .any(|q| q.own == o && geom::norm(geom::sub(q.p, p)) < 0.45)
    {
        return true;
    }
    let b = &f.balls[o];
    if b.blade_len <= 0.05 {
        return false;
    }
    let u = [dmath::cos(b.th), dmath::sin(b.th)];
    let r = radius(f, o);
    let (a, e) = (
        geom::add(b.p, geom::scale(u, r)),
        geom::add(b.p, geom::scale(u, r + b.blade_len)),
    );
    geom::norm(geom::sub(geom::seg_pt(p, a, e), p)) < 0.3
}

/// Where the Vibraphone stands meanwhile: it strolls on, out of the way; when the wolf comes it waits.
pub(super) fn stand(s: &State, v: &View) -> Option<V2> {
    let sh = s.sheep.as_ref()?;
    if sh.bite.is_some() {
        return Some(v.me);
    }
    let away = geom::scale(v.u, -1.0);
    Some(inside(geom::add(v.foe, geom::scale(away, 2.7)), v.lim))
}

/// Its cap: on the enemy from the last sheep to the drop.
pub(super) fn cap(s: &State, foe: V2) -> Option<(i64, V2, f64)> {
    let sh = s.sheep.as_ref()?;
    let on = sh.count + 1 >= sh.wolf && sh.bite.is_none_or(|b| b.dropped.is_none());
    (on && sh.count > 0 && sh.t_end.is_none()).then_some((2, foe, 1.0))
}

/// What the enemy is doing: awake with some z's, or in the wolf's jaws.
pub(super) fn foe_does(s: &State) -> Option<(i64, i64)> {
    let sh = s.sheep.as_ref()?;
    Some(match sh.bite {
        Some(b) if b.dropped.is_none() => (5, 0),
        Some(_) => (0, 0),
        None => (0, sh.count as i64),
    })
}

/// It is over, however it ended.
fn end(f: &mut Fight, k: usize) {
    let s = &mut f.brain.vibraphone[k];
    s.sheep = None;
    s.t_free = f.t + 2.0 * f.rules.beat;
    f.ev("vs_end", k as i64, Vec::<Value>::new());
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize, _hurt: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut s) = f.brain.vibraphone[k].sheep.clone() else {
        return;
    };
    let gone = super::rewinding(f, o) || f.balls[o].smashed > 0.0 || f.balls[o].grabbed;
    // (the sheep need nobody to count them: whatever holds the Vibraphone, they come)
    if s.bite.is_some_and(|b| b.dropped.is_none()) && gone {
        if f.brain.vibraphone[k].foe.is_some() {
            let way = geom::sub(f.balls[o].p, f.balls[k].p);
            release(f, k, way, 0.0);
        }
        end(f, k);
        return;
    }
    if let Some(t1) = s.t_end {
        if t + 1e-9 >= t1 {
            end(f, k);
        }
        return;
    }
    if let Some(b) = s.bite {
        s.bite = Some(b);
        if fetch(f, k, &mut s) {
            end(f, k);
        } else {
            f.brain.vibraphone[k].sheep = Some(s);
        }
        return;
    }
    // the counted ones weigh on it
    if s.count > 0 {
        let b = &mut f.balls[o];
        b.slow = b.slow.max(0.05);
        b.slow_mult = SLOW[(s.count - 1).min(3)];
    }
    let foe = f.balls[o].p;
    let wolf = s.next == s.wolf;
    // the next one jumps
    let t_off = s.t0 + (FIRST + s.next as f64) * beat;
    if s.air.is_none() && t + 1e-9 >= t_off {
        let from = rope_by(foe, f.rules.a, s.next);
        let t_land = t_off + (AIR + if wolf { HANG } else { 0.0 }) * beat;
        s.air = Some(Jump { from, t_land, to: None });
        f.ev(
            "vs_jump",
            k as i64,
            vec![
                iv(s.next as i64),
                bv(wolf),
                fv(from[0]),
                fv(from[1]),
                fv(t_off),
                fv(t_land),
            ],
        );
    }
    if let Some(mut j) = s.air {
        let lock = if wolf { HANG } else { LOCK };
        if j.to.is_none() && t + 1e-9 >= j.t_land - lock * beat {
            // where the enemy will be, as well as a sheep can tell
            let ahead = geom::scale(f.balls[o].v, 0.75 * lock * beat);
            let to = inside(geom::add(foe, ahead), f.rules.a - radius(f, o));
            j.to = Some(to);
            f.ev("vs_lock", k as i64, vec![iv(s.next as i64), fv(to[0]), fv(to[1])]);
            tells::publish(
                f,
                k,
                Shape::Circle {
                    c: to,
                    r: if wolf { 0.7 } else { 0.4 },
                },
                j.t_land,
            );
        }
        s.air = Some(j);
        if let Some(to) = j.to {
            // half way it hangs: a shot that meets it there shears it
            if !wolf && t < j.t_land - 0.05 * beat {
                let u = 1.0 - (j.t_land - t) / (AIR * beat);
                let p = lerp(j.from, to, clamp(u, 0.0, 1.0));
                if (0.3..0.9).contains(&u) && cut(f, o, p) {
                    f.ev("vs_shorn", k as i64, vec![iv(s.next as i64), fv(p[0]), fv(p[1])]);
                    s.air = None;
                    s.next += 1;
                }
            } else if t + 1e-9 >= j.t_land {
                land(f, k, &mut s, to, wolf);
            }
        }
    }
    f.brain.vibraphone[k].sheep = Some(s);
}

/// Jumper `s.next` lands at `to`.
fn land(f: &mut Fight, k: usize, s: &mut Sheep, to: V2, wolf: bool) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let foe = f.balls[o].p;
    let off = geom::norm(geom::sub(foe, to));
    s.air = None;
    let i = s.next as i64;
    s.next += 1;
    if off < radius(f, o) + NEAR {
        super::hands_off(f, o);
    }
    if wolf {
        let bit = off < radius(f, o) + JAWS && free(f, o);
        f.ev("vs_bite", k as i64, vec![fv(to[0]), fv(to[1]), bv(bit)]);
        if !bit {
            s.t_end = Some(t + 1.5 * beat);
            return;
        }
        s.bite = Some(Bite {
            t0: t,
            at: foe,
            shaken: 0,
            trot: None,
            dropped: None,
            patted: false,
            big: radius(f, o) > BIG,
        });
        f.balls[o].slow = 0.0;
        let dmg = DMG_BITE * sway(f);
        f.damage(k, o, dmg * TUNE, "wolf", foe, 0);
        take(f, k, foe);
        return;
    }
    if off < radius(f, o) + NEAR && free(f, o) && f.damage(k, o, DMG_SHEEP * TUNE, "sheep", foe, 0) {
        s.count += 1;
        f.ev(
            "vs_boing",
            k as i64,
            vec![iv(i), fv(foe[0]), fv(foe[1]), iv(s.count as i64)],
        );
    } else {
        f.ev("vs_dud", k as i64, vec![iv(i), fv(to[0]), fv(to[1])]);
    }
}

/// The wolf has it: the shakes, the trot, the drop, the pat. Says whether it is over.
fn fetch(f: &mut Fight, k: usize, s: &mut Sheep) -> bool {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut b) = s.bite else {
        return true;
    };
    let since = (t - b.t0) / beat;
    if let Some(t1) = b.dropped {
        if !b.patted && t + 1e-9 >= t1 + PAT * beat {
            b.patted = true;
            let p = f.balls[k].p;
            f.ev("vs_pat", k as i64, vec![fv(p[0]), fv(p[1])]);
        }
        s.bite = Some(b);
        return t + 1e-9 >= t1 + OUT * beat;
    }
    if b.shaken < SHAKES.len() && since + 1e-9 >= SHAKES[b.shaken] {
        b.shaken += 1;
        let p = f.balls[o].p;
        f.ev("vs_shake", k as i64, vec![iv(b.shaken as i64), fv(p[0]), fv(p[1])]);
        let dmg = DMG_SHAKE * sway(f);
        f.damage(k, o, dmg * TUNE, "wolf", p, 0);
    }
    if since < TROT_AT {
        // shaken from side to side in its jaws
        let w = 0.3 * dmath::sin(2.0 * PI * since) * smooth(since / 0.3);
        let p = inside(geom::add(b.at, geom::scale(U2, w)), f.rules.a - radius(f, o));
        f.brain.vibraphone[k].foe_z = 0.25 * smooth(since / 0.25);
        take(f, k, p);
        s.bite = Some(b);
        return false;
    }
    if b.big {
        // too big to carry: it lets go
        let p = f.balls[o].p;
        release(f, k, geom::sub(p, f.balls[k].p), 0.2);
        f.ev("vs_drop", k as i64, vec![fv(p[0]), fv(p[1])]);
        b.dropped = Some(t);
        s.bite = Some(b);
        return false;
    }
    let (a, e, t0, t1) = *b.trot.get_or_insert_with(|| {
        let (from, me) = (f.balls[o].p, f.balls[k].p);
        let way = geom::sub(from, me);
        let u = if geom::norm(way) > 0.1 { unit(way) } else { U2 };
        let to = inside(geom::add(me, geom::scale(u, FEET)), f.rules.a - radius(f, o));
        // to a half beat, as long as the way asks
        let far = geom::norm(geom::sub(to, from));
        let len = clamp((far / 1.3 * 2.0).ceil() * 0.5, 0.5, TROT);
        let t0 = b.t0 + TROT_AT * beat;
        f.ev(
            "vb_fetch",
            k as i64,
            vec![
                fv(from[0]),
                fv(from[1]),
                fv(to[0]),
                fv(to[1]),
                fv(t0),
                fv(t0 + len * beat),
            ],
        );
        (from, to, t0, t0 + len * beat)
    });
    let u = clamp((t - t0) / (t1 - t0), 0.0, 1.0);
    f.brain.vibraphone[k].foe_z = 0.25;
    take_whole(f, k, lerp(a, e, u));
    if t + 1e-9 >= t1 {
        f.ev("vs_drop", k as i64, vec![fv(e[0]), fv(e[1])]);
        let way = geom::sub(e, f.balls[k].p);
        release(f, k, way, 0.0);
        // it lies there a moment before it knows where it is
        let foe = &mut f.balls[o];
        foe.stun = foe.stun.max(0.5 * beat);
        b.dropped = Some(t1);
    }
    s.bite = Some(b);
    false
}
