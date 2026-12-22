//! Its level 3 special, PULLED INTO A MEETING: a box of paperclips tips over above the enemy, and three of them bite
//! ([`BOX`]; the box's shadow stops first, so it can be dodged). A red horseshoe magnet taller than a ball stands up at
//! the middle of a rope behind ([`UP`]). The loose clips on the floor turn to it, crawl, and fly. For one beat
//! ([`POINT`]) the enemy's chain lifts and points at the magnet like a compass needle; then the enemy flies, chain first
//! ([`FLY`]), and hits the poles: CLANG ([`CLANG`]). Silence. The fighter turns to tiptoe away, but the steel clip it
//! carries turns round and drags it back ([`DRAG0`]), into the enemy: CLONK ([`CLONK`]). The magnet lets go ([`END`]).
//! An enemy that got away from the box without a clip on it gets them now: the two nearest on the floor leap at it as
//! the magnet pulls ([`LEAP`]). Only one that something of its own moves just then stays out of it: the magnet gets
//! nothing but clips and the fighter.
//!
//! Events: `cm_start` (when, the beat, the magnet x, y, its way into the ring x, y); `cm_lock` (the box's x, y);
//! `cm_box` (x, y, clips that bit); `ca_pick` with 4 (a clip of the floor leaps at the enemy, there at [`POINT`]);
//! `cm_point` (1 if it has the enemy, x, y); `cm_fly` (from x, y, to x, y); `cm_clang`
//! (x, y, clips, 1 if it hurt); `cm_drag` (from x, y, to x, y); `cm_clonk` (x, y, 1 if it hurt); `cm_end` (1 if it ran
//! through). Hits: `clip` (the box), `clang`, `clonk`.

use super::{
    CAP, DAZE, LINK, State, TUNE, bv, clamp, driven, free, fv, hang, inside, iv, lerp, lost, release, smooth, unit,
};
use crate::brain::Want;
use crate::brain::blocks::{self, View};
use crate::brain::tells::{self, Shape};
use crate::fight::{Fight, radius, stunned};
use crate::geom::{self, V2};

/// Beats from the start: the box empties, the magnet is up, the clips leap, the chain points, the enemy flies, it hits,
/// the fighter is dragged, it hits, the magnet lets go.
pub const BOX: f64 = 1.0;
pub const UP: f64 = 2.0;
pub const LEAP: f64 = 2.5;
pub const POINT: f64 = 3.0;
pub const FLY: f64 = 4.0;
pub const CLANG: f64 = 4.75;
pub const DRAG0: f64 = 5.75;
pub const CLONK: f64 = 7.0;
pub const END: f64 = 7.75;
/// Seconds before the box empties that its shadow stops, and how far from its middle it still lands on the enemy.
const LOCK: f64 = 0.3;
const BOX_R: f64 = 1.1;
/// How many clips bite, at most; how many leap.
const BOX_CLIPS: usize = 3;
const LEAPERS: usize = 2;
/// How far from the ropes the enemy's middle hangs on the poles.
pub const HANG: f64 = 0.95;
/// Damage: a clip of the box, the poles, the fighter.
const DMG_BOX: f64 = 1.2;
const DMG_CLANG: f64 = 8.0;
const DMG_CLONK: f64 = 5.0;

/// A PULLED INTO A MEETING under way.
#[derive(Clone, Debug)]
pub struct Meeting {
    t0: f64,
    /// Where on the ropes the magnet stands, and its way into the ring.
    mag: V2,
    into: V2,
    /// How far it has come.
    lock: Option<V2>,
    boxed: bool,
    /// How many clips have leapt at the enemy, once it is time for them to.
    leapt: Option<usize>,
    /// Whether it has the enemy, from where it flies.
    has: Option<bool>,
    from: V2,
    flown: bool,
    clanged: bool,
    /// Where the fighter was when it was dragged, and to where.
    drag: Option<(V2, V2)>,
    clonked: bool,
}

/// Which of the two ropes behind the magnet stands on: the one further from the enemy, so it flies the further.
pub fn place(foe: V2, a: f64) -> (V2, V2) {
    if foe[0] >= foe[1] {
        ([-a, 0.0], [1.0, 0.0])
    } else {
        ([0.0, -a], [0.0, 1.0])
    }
}

/// Whether the magnet moves the chain just now.
pub(super) fn drives_chain(s: &State) -> bool {
    s.meeting.as_ref().is_some_and(|m| m.has == Some(true) && !m.clanged)
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    let (mag, into) = place(f.balls[1 - k].p, f.rules.a);
    f.brain.contralto[k].meeting = Some(Meeting {
        t0: t,
        mag,
        into,
        lock: None,
        boxed: false,
        leapt: None,
        has: None,
        from: [0.0; 2],
        flown: false,
        clanged: false,
        drag: None,
        clonked: false,
    });
    f.ev(
        "cm_start",
        k as i64,
        vec![fv(t), fv(beat), fv(mag[0]), fv(mag[1]), fv(into[0]), fv(into[1])],
    );
}

/// It is over: both are let go. `whole`: it ran through.
fn end(f: &mut Fight, k: usize, m: &Meeting, whole: bool) {
    let o = 1 - k;
    if m.has == Some(true) && f.balls[o].held {
        release(f, o, m.into);
        if whole {
            f.knock(o, m.into, 0.6);
        }
    }
    if m.drag.is_some() {
        let b = &mut f.balls[k];
        b.air = false;
        b.v = geom::scale(m.into, f.rules.v);
        b.boost = b.boost.max(0.5);
    }
    if m.clanged {
        // its clips let go too
        f.brain.contralto[k].chain = super::Chain::default();
        let side = [-m.into[1], m.into[0]];
        let at = geom::add(m.mag, geom::scale(m.into, HANG));
        for i in 0..3 {
            let q = f64::from(i) - 1.0;
            let v = geom::add(geom::scale(m.into, 6.0 + 2.0 * q.abs()), geom::scale(side, 6.0 * q));
            super::drop_clip(f, k, at, v, i == 1);
        }
    }
    f.ev("cm_end", k as i64, vec![bv(whole)]);
}

/// The clips of the floor nearest to the enemy leap at it; says how many.
fn leap(f: &mut Fight, k: usize) -> usize {
    let foe = f.balls[1 - k].p;
    let mut n = 0;
    while n < LEAPERS {
        let far = |l: &super::Loose| geom::norm(geom::sub(l.at, foe));
        let loose = &f.brain.contralto[k].loose;
        let Some(i) = (0..loose.len()).min_by(|&a, &b| far(&loose[a]).total_cmp(&far(&loose[b]))) else {
            break;
        };
        let l = f.brain.contralto[k].loose.remove(i);
        f.ev("ca_pick", k as i64, vec![iv(l.id), iv(4)]);
        n += 1;
    }
    n
}

/// Its step.
#[allow(clippy::too_many_lines)]
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut m) = f.brain.contralto[k].meeting.take() else {
        return;
    };
    let b = |x: f64| m.t0 + x * beat;
    let gone = m.has == Some(true) && driven(f, o);
    if f.winner.is_some() || lost(f, k) || gone {
        end(f, k, &m, false);
        if !m.boxed {
            super::put_off(f, k, super::Special::Meeting);
        }
        return;
    }
    let lim = f.rules.a - radius(f, o);
    // the box
    if m.lock.is_none() && t + 1e-9 >= b(BOX) - LOCK {
        let c = inside(
            geom::add(f.balls[o].p, geom::scale(f.balls[o].v, 0.45 * LOCK)),
            f.rules.a - 0.6,
        );
        m.lock = Some(c);
        tells::publish(f, k, Shape::Circle { c, r: 0.9 }, b(BOX));
        f.ev("cm_lock", k as i64, vec![fv(c[0]), fv(c[1])]);
    }
    if !m.boxed && t + 1e-9 >= b(BOX) {
        m.boxed = true;
        let c = m.lock.unwrap_or(f.balls[o].p);
        let p = f.balls[o].p;
        let near = geom::norm(geom::sub(p, c)) < BOX_R && !driven(f, o);
        let got = if near {
            let way = super::trailing(f, o);
            hang(f, k, BOX_CLIPS, way, false)
        } else {
            0
        };
        f.ev("cm_box", k as i64, vec![fv(c[0]), fv(c[1]), iv(got as i64)]);
        if near {
            f.damage(k, o, DMG_BOX * BOX_CLIPS as f64 * TUNE, "clip", p, 0);
        }
        // the rest lie where the box was
        for i in 0..3 {
            let a = 2.1 * f64::from(i) + 0.4;
            super::drop_clip(f, k, c, geom::scale(super::dirv(a), 6.0 + f64::from(i)), i % 2 == 1);
        }
    }
    let hang_at = geom::add(m.mag, geom::scale(m.into, HANG));
    // an enemy without a chain: the nearest clips of the floor leap at it
    if m.leapt.is_none() && t + 1e-9 >= b(LEAP) {
        m.leapt = Some(0);
        if f.brain.contralto[k].chain.q.is_empty() {
            m.leapt = Some(leap(f, k));
        }
    }
    // the chain lifts and points
    if m.has.is_none() && t + 1e-9 >= b(POINT) {
        if !free(f, o) && t < b(FLY) {
            // something of its own moves it: a moment later
        } else {
            let p = f.balls[o].p;
            if free(f, o) && f.brain.contralto[k].chain.q.is_empty() {
                let way = unit(geom::sub(m.mag, p));
                let at = geom::add(p, geom::scale(way, radius(f, o)));
                super::bite(f, k, at, m.leapt.unwrap_or(0), way, true, true);
            }
            let has = free(f, o) && !f.brain.contralto[k].chain.q.is_empty();
            m.has = Some(has);
            m.from = f.balls[o].p;
            if has {
                let ball = &mut f.balls[o];
                ball.held = true;
                ball.v = geom::scale(m.into, -1e-3);
            }
            f.ev("cm_point", k as i64, vec![bv(has), fv(m.from[0]), fv(m.from[1])]);
            // the loose clips are pulled in
            let ids: Vec<i64> = f.brain.contralto[k].loose.drain(..).map(|l| l.id).collect();
            for id in ids {
                f.ev("ca_pick", k as i64, vec![iv(id), iv(2)]);
            }
        }
    }
    if m.has == Some(true) && !m.clanged {
        let go = b(FLY);
        let u = clamp((t - go) / (b(CLANG) - go), 0.0, 1.0);
        // it is dragged a little first, then flies faster and faster
        let lean = 0.18 * smooth((t - b(POINT)) / (go - b(POINT)).max(1e-6));
        let to = unit(geom::sub(hang_at, m.from));
        let p0 = geom::add(m.from, geom::scale(to, lean));
        let p = inside(lerp(p0, hang_at, u * u), lim.max(f.rules.a - HANG));
        let ball = &mut f.balls[o];
        ball.p = p;
        ball.stun = ball.stun.max(DAZE);
        // the chain: in line to the poles, turning there like a needle
        let r = radius(f, o);
        let gain = 1.0 - bf_core::dmath::exp(-9.0 * dt);
        let pole = geom::add(m.mag, geom::scale(m.into, 0.3));
        let c = &mut f.brain.contralto[k].chain;
        let want = geom::sub(pole, p);
        let want = bf_core::dmath::atan2(want[1], want[0]);
        let has = c.q.first().map_or(want, |q| {
            let h = geom::sub(*q, p);
            bf_core::dmath::atan2(h[1], h[0])
        });
        let a = has + geom::wrap(want - has) * gain;
        let way = super::dirv(a);
        for i in 0..c.q.len() {
            let line = geom::add(p, geom::scale(way, r + LINK * (i + 1) as f64));
            let q = lerp(c.q[i], line, 1.0 - bf_core::dmath::exp(-22.0 * dt));
            c.old[i] = c.q[i];
            c.q[i] = q;
        }
    }
    if m.has == Some(true) && !m.flown && t + 1e-9 >= b(FLY) {
        m.flown = true;
        let p = f.balls[o].p;
        f.ev(
            "cm_fly",
            k as i64,
            vec![fv(p[0]), fv(p[1]), fv(hang_at[0]), fv(hang_at[1])],
        );
    }
    if m.has.is_some() && !m.clanged && t + 1e-9 >= b(CLANG) {
        m.clanged = true;
        let has = m.has == Some(true);
        let n = f.brain.contralto[k].chain.q.len();
        f.brain.contralto[k].chain = super::Chain::default();
        let mut hurt = false;
        if has {
            f.balls[o].p = hang_at;
            hurt = f.damage(k, o, DMG_CLANG * TUNE, "clang", hang_at, 0);
        }
        f.ev(
            "cm_clang",
            k as i64,
            vec![fv(hang_at[0]), fv(hang_at[1]), iv(n as i64), bv(hurt), bv(has)],
        );
    }
    // pinned to the poles
    if m.clanged && m.has == Some(true) {
        let ball = &mut f.balls[o];
        ball.p = hang_at;
        ball.stun = ball.stun.max(DAZE);
    }
    // the fighter's own clip drags it back
    if m.clanged && m.drag.is_none() && t + 1e-9 >= b(DRAG0) {
        let from = f.balls[k].p;
        let off = if m.has == Some(true) { 1.18 } else { 0.0 };
        // it arrives from its own side, in front of the enemy
        let side = [-m.into[1], m.into[0]];
        let lean = clamp(geom::dot(geom::sub(from, hang_at), side), -0.55, 0.55);
        let fwd = (off * off - lean * lean).max(0.0).sqrt();
        let to = geom::add(hang_at, geom::add(geom::scale(m.into, fwd), geom::scale(side, lean)));
        m.drag = Some((from, to));
        f.balls[k].air = true;
        f.ev(
            "cm_drag",
            k as i64,
            vec![fv(from[0]), fv(from[1]), fv(to[0]), fv(to[1])],
        );
    }
    if let Some((from, to)) = m.drag {
        let u = clamp((t - b(DRAG0)) / (b(CLONK) - b(DRAG0)), 0.0, 1.0);
        if !m.clonked {
            // it holds out for a moment, then slides faster and faster
            f.balls[k].p = lerp(from, to, 0.12 * u + 0.88 * u * u * u);
        } else if !stunned(f, k) {
            f.balls[k].p = to;
        }
        if !m.clonked && t + 1e-9 >= b(CLONK) {
            m.clonked = true;
            f.balls[k].p = to;
            let mut hurt = false;
            if m.has == Some(true) {
                hurt = f.damage(k, o, DMG_CLONK * TUNE, "clonk", hang_at, 0);
            }
            f.ev("cm_clonk", k as i64, vec![fv(to[0]), fv(to[1]), bv(hurt)]);
        }
    }
    if t + 1e-9 >= b(END) {
        end(f, k, &m, true);
        return;
    }
    f.brain.contralto[k].meeting = Some(m);
}

/// Its footwork: it keeps out of the way, then tiptoes off from the magnet.
pub(super) fn want(s: &State, v: &View) -> Option<Want> {
    let m = s.meeting.as_ref()?;
    if m.clanged {
        // tiptoe away
        return Some(Want {
            dir: m.into,
            pace: 0.35,
            turn: 720.0,
            accel: 20.0,
            ropes: true,
        });
    }
    if m.has.is_some() {
        // out of the way of the flight: aside of the line from the enemy to the poles
        let to = geom::sub(geom::add(m.mag, geom::scale(m.into, 2.9)), v.me);
        let gap = geom::norm(to);
        return Some(Want {
            dir: if gap > 0.05 { unit(to) } else { v.tg },
            pace: clamp(gap, 0.0, 1.0),
            turn: 720.0,
            accel: 12.0,
            ropes: true,
        });
    }
    Some(blocks::keep(v, 2.6, 1.0))
}

const _: () = assert!(BOX_CLIPS < CAP);
