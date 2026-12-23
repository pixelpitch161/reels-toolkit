//! Its first special, LOOSE THREAD, eight beats: a red Christmas jumper comes down over the enemy and is on it at [`ON`].
//! The moth sees a loose thread; it has its end at [`GRAB`] and flies round with it; from [`PULLS`] on the jumper unravels, a row
//! a sixteenth, the enemy spins on the spot, and an empty sleeve slaps it on every half beat ([`SLEEVES`]). The last stitch
//! holds ([`LAST`]). Then it does not ([`PING`]): the enemy is a spinning top, from rope to rope to rope. The moth keeps the
//! wool, a longer scarf each time.
//!
//! If the enemy cannot be taken hold of when the jumper lands, a corner post wears it.
//!
//! Events: `fha_start` (when, the beat, which one), `fha_on` (x, y), `fha_thread` (when it has the end, the side), `fha_row` (which),
//! `fha_sleeve` (x, y, which), `fha_last` (when it gives), `fha_ping` (x, y, which way), `fha_post` (x, y), `fha_end` (which one).
//! Hits: `sleeve`, `ping`, `rope_slam`.

use bf_core::dmath::{self, PI};

use super::{
    U2, V2, angle, carry_me, clamp, curve, dirv, fly, free, fv, inside, iv, lerp, mix, on_beat, roll, set_down, settle,
    smooth, soft_blow, take, to_rope, unhand, unit,
};
use crate::fight::{Fight, radius};
use crate::geom;

/// Beats from the start.
pub const ON: f64 = 1.0;
pub const GRAB: f64 = 2.0;
pub const PULLS: f64 = 2.5;
pub const LAST: f64 = 5.5;
pub const PING: f64 = 6.0;
const END: f64 = 8.0;
/// The rows of the jumper, one a sixteenth.
pub const ROWS: usize = 12;
/// When an empty sleeve comes round.
pub const SLEEVES: [f64; 5] = [3.0, 3.5, 4.0, 4.5, 5.0];
/// What is left of the enemy's speed with its feet in the hem.
const WADDLE: f64 = 0.4;
/// How far out the thread runs.
const LONG: f64 = 2.75;

const DMG_SLEEVE: f64 = 0.55;
const DMG_PING: f64 = 3.4;
const DMG_LEG: f64 = 1.0;

/// A LOOSE THREAD under way.
#[derive(Clone, Copy, Debug)]
pub struct Thread {
    t0: f64,
    n: i64,
    side: f64,
    force: f64,
    /// It is on; it fell on a post instead; the moth has the end; the last stitch; it gave.
    on: bool,
    post: bool,
    grabbed: bool,
    last: bool,
    pinged: bool,
    rows: usize,
    sleeves: usize,
    /// Where the moth was when it began, where the enemy spins, from where, and the moth's angle round it then.
    was: V2,
    from: V2,
    spot: V2,
    a0: f64,
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let (t, beat) = (on_beat(f, k), f.rules.beat);
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let side = if geom::dot(geom::sub(me, foe), U2) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let force = roll(f, k);
    let s = &mut f.brain.flugel[k];
    s.threads += 1;
    let n = s.threads;
    s.thread = Some(Thread {
        t0: t,
        n,
        side,
        force,
        on: false,
        post: false,
        grabbed: false,
        last: false,
        pinged: false,
        rows: 0,
        sleeves: 0,
        was: me,
        from: foe,
        spot: foe,
        a0: 0.0,
    });
    f.ev("fha_start", k as i64, vec![fv(t), fv(beat), iv(n)]);
}

/// It is over.
fn end(f: &mut Fight, k: usize, c: &Thread) {
    set_down(f, k);
    let s = &mut f.brain.flugel[k];
    s.thread = None;
    s.t_free = f.t;
    f.ev("fha_end", k as i64, vec![iv(c.n), iv(i64::from(!c.post))]);
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(mut c) = f.brain.flugel[k].thread else {
        return;
    };
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let b = (t - c.t0) / beat + 1e-6;
    let foe = f.balls[o].p;
    let lim = a - radius(f, k);

    // the moth
    if b < ON {
        // it looks up at what comes down, and makes room
        let away = geom::scale(U2, c.side);
        let gap = geom::norm(geom::sub(c.was, foe));
        let to = if gap < 1.9 {
            inside(geom::add(foe, geom::scale(away, 2.1)), lim)
        } else {
            c.was
        };
        carry_me(f, k, lerp(c.was, to, smooth(b)));
        f.brain.flugel[k].wings = 0.0;
    } else if c.post {
        if b > ON + 1.0 {
            end(f, k, &c);
            return;
        }
        let me = f.balls[k].p;
        carry_me(f, k, me);
    } else if b < GRAB {
        // there is a thread
        let to = inside(geom::add(foe, geom::scale(U2, 1.3 * c.side)), lim);
        let me = f.balls[k].p;
        let u = smooth((b - ON) / (GRAB - ON));
        carry_me(f, k, lerp(me, to, 0.03 + 0.2 * u));
        f.brain.flugel[k].me_z = 0.25 * u;
    } else if b < PING {
        if !c.grabbed {
            c.grabbed = true;
            c.a0 = angle(geom::sub(f.balls[k].p, foe));
            f.ev("fha_thread", k as i64, vec![fv(t), fv(c.side)]);
        }
        // round and out, and at the end only out
        let u = clamp((b - GRAB) / (LAST - GRAB), 0.0, 1.0);
        let ang = c.a0 + c.side * 1.6 * PI * smooth(u);
        let far = mix(1.3, LONG, settle(u))
            + if b > LAST {
                0.35 * (b - LAST) / (PING - LAST)
            } else {
                0.0
            };
        let p = inside(geom::add(foe, geom::scale(dirv(ang), far)), lim);
        carry_me(f, k, p);
        let s = &mut f.brain.flugel[k];
        s.me_z = 0.45;
        s.wings = 0.1;
    } else {
        // on its behind, with an armful of wool
        let v = settle((b - PING) / 0.8);
        let me = f.balls[k].p;
        let out = geom::add(me, geom::scale(unit(geom::sub(me, c.spot)), 0.02 * (1.0 - v)));
        carry_me(f, k, out);
        f.brain.flugel[k].me_z = 0.45 * (1.0 - clamp((b - PING) / 0.35, 0.0, 1.0));
    }

    // the enemy
    if (0.3..PULLS).contains(&b) && !c.post {
        // it has seen it, or its feet are in the hem
        let e = &mut f.balls[o];
        if e.slow <= 0.1 {
            e.slow = 0.12;
            e.slow_mult = WADDLE;
        }
    }
    if b >= ON && !c.on && !c.post {
        if free(f, k) {
            c.on = true;
            f.ev("fha_on", k as i64, vec![fv(foe[0]), fv(foe[1])]);
        } else {
            c.post = true;
            let p = [a.copysign(foe[0]), a.copysign(foe[1])];
            f.ev("fha_post", k as i64, vec![fv(p[0]), fv(p[1])]);
        }
    }
    if c.on && b >= PULLS && !c.pinged {
        if f.brain.flugel[k].foe.is_none() {
            if !free(f, k) {
                // something has got hold of it after all
                c.post = true;
                f.brain.flugel[k].thread = Some(c);
                f.ev(
                    "fha_post",
                    k as i64,
                    vec![fv(a.copysign(foe[0])), fv(a.copysign(foe[1]))],
                );
                return;
            }
            unhand(f, k);
            c.from = foe;
            c.spot = inside(foe, 1.35);
        }
        let u = smooth((b - PULLS) / 1.2);
        // it wobbles about its spot, faster and faster
        let v = (b - PULLS) / (LAST - PULLS);
        let w = 0.1 * v.min(1.0);
        let wob = dirv(b * 2.0 * PI);
        let p = geom::add(lerp(c.from, c.spot, u), geom::scale(wob, w));
        take(f, k, p);
        let s = &mut f.brain.flugel[k];
        s.does = 4;
        if b < LAST {
            s.spin += c.side * (0.8 + 2.2 * v) * f.rules.dt / beat;
        }
        while c.rows < ROWS && b >= PULLS + 0.25 * c.rows as f64 {
            c.rows += 1;
            f.ev("fha_row", k as i64, vec![iv(c.rows as i64)]);
        }
        while c.sleeves < SLEEVES.len() && b >= SLEEVES[c.sleeves] {
            c.sleeves += 1;
            soft_blow(f, k, p, DMG_SLEEVE * c.force, "sleeve");
            f.ev("fha_sleeve", k as i64, vec![fv(p[0]), fv(p[1]), iv(c.sleeves as i64)]);
        }
        if b >= LAST && !c.last {
            c.last = true;
            f.ev("fha_last", k as i64, vec![fv(c.t0 + PING * beat)]);
        }
        if b >= PING {
            c.pinged = true;
            let u = unit(geom::sub(p, f.balls[k].p));
            soft_blow(f, k, p, DMG_PING * c.force, "ping");
            f.ev("fha_ping", k as i64, vec![fv(p[0]), fv(p[1]), fv(u[0]), fv(u[1])]);
            // a spinning top: three ropes, and a little more
            let lim = a - radius(f, o);
            let first = to_rope(p, u, lim);
            let len = (first + 7.5).min(11.0);
            let (way, ropes) = curve(p, angle(u) + f.rng.uniform(-0.25, 0.25), len, 0.9, lim);
            f.brain.flugel[k].does = 5;
            fly(
                f,
                k,
                way,
                ropes,
                END - PING - 0.05,
                DMG_LEG * c.force,
                0.0,
                false,
                false,
            );
        }
    }
    if c.pinged {
        f.brain.flugel[k].spin += c.side * 3.0 * dmath::exp(-(b - PING)) * f.rules.dt / beat;
    }
    if b >= END {
        end(f, k, &c);
        return;
    }
    f.brain.flugel[k].thread = Some(c);
}
