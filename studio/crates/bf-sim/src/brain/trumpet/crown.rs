//! Its low special, IF THE CROWN FITS, once a fight. A carpet as wide as the ring comes over the ropes ([`OVER`]) with the herald running
//! on top of it, and the enemy goes in front of it until there is no more ring ([`CRUSH`]); it is flung back to the middle. From here
//! on the whole floor is red. A shadow with points looks for it, and stops ([`LOCK`]). CLANG ([`CLANG`]): a crown four times too big. Its
//! great moment: it can do what it likes in there, for two beats. It does not fit. Giant gloves come from above and hammer it smaller:
//! mi, re, a rest, DO ([`KNOCKS`]). It fits, and the enemy wears it to the end.
//!
//! An enemy that has got away from under the crown is followed by it: it rolls after it on its edge like a cogwheel, and falls over it.
//!
//! Events: `tpc_start` (when, over which rope: the axis, 0 or 1; from where the herald comes x, y); `tpc_roll` (where its middle is
//! along that axis; 60 a second); `tpc_crush` (x, y); `tpc_flung` (from x, y, to x, y, when, until when); `tpc_shadow` (x, y, 1 once
//! it is locked; 60 a second); `tpc_clang` (x, y, 1 if the enemy is under it); `tpc_wheel` (x, y; 60 a second: the crown rolls on its
//! edge); `tpc_in` (x, y: the wheel has fallen over it); `tpc_knock` (which, x, y, how wide the crown is now, when the next one);
//! `tpc_fits` (x, y); `tpc_end`. Hits: `greatroll`, `crush`, `crown`.

use super::{
    Honour, Mode, V2, Want, bv, carry_me, clamp, far, free, fv, gripped, honour, inside, iv, lerp, on_beat, release,
    set_down, slow, smooth, soft_blow, sway, take, whereabouts,
};
use crate::brain::blocks::{self, View};
use crate::brain::unit;
use crate::fight::{Fight, radius};
use crate::geom;

/// Beats: the roll comes over the ropes, the enemy meets the far ones, it lands in the middle, the shadow stops, the crown
/// lands, the three knocks, the end.
pub const OVER: f64 = 1.0;
pub const CRUSH: f64 = 4.0;
pub const FLUNG: f64 = 5.0;
pub const LOCK: f64 = 7.0;
pub const CLANG: f64 = 8.0;
pub const KNOCKS: [f64; 3] = [10.0, 11.0, 13.0];
const END: f64 = 14.0;
/// How thick the great roll is, from its middle.
pub const THICK: f64 = 0.7;
/// How wide the crown is inside, from its middle: as it lands, and after each knock.
pub const WIDE: [f64; 4] = [1.85, 1.35, 1.0, 0.72];
/// How fast its shadow follows the enemy, and the crown on its edge (ring units a second).
const FOLLOWS: f64 = 3.4;
const WHEEL: f64 = 5.2;
/// How far inside the ropes it lands.
const INSIDE: f64 = 1.45;
/// What it takes of a hit on it meanwhile.
const GUARD: f64 = 0.4;

const DMG_ROLL: f64 = 1.5;
const DMG_CRUSH: f64 = 3.5;
const DMG_KNOCK: [f64; 3] = [2.6, 2.6, 11.0];

/// An IF THE CROWN FITS under way.
#[derive(Clone, Copy, Debug)]
pub struct Crown {
    pub(super) t0: f64,
    /// The axis the roll goes along, from its low side to its high side; where the herald came from.
    ax: usize,
    from: V2,
    /// Where the roll's middle is.
    at: f64,
    pushed: bool,
    crushed: Option<V2>,
    /// Where the herald jumps off, and where it lands.
    off: Option<(V2, V2)>,
    /// Where the shadow is, and the crown; whether it has landed, and the enemy is in it.
    pub(super) c: V2,
    landed: bool,
    pub(super) caged: bool,
    pub(super) knocks: usize,
    /// It fits.
    pub(super) fits: bool,
    /// How many beats the knocks are late.
    late: f64,
    force: f64,
    t_at: f64,
}

/// What it takes of a hit on it: it is in the middle of a ceremony.
pub(super) fn guard(f: &Fight, k: usize) -> f64 {
    if f.brain.trumpet[k].crown.is_some() { GUARD } else { 1.0 }
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t = on_beat(f, k);
    let force = sway(f, k);
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    // over the rope the enemy is further away from
    let ax = usize::from(foe[1] > foe[0]);
    let ids: Vec<i64> = f.brain.trumpet[k].lanes.iter().map(|l| l.id).collect();
    for id in ids {
        super::clear(f, k, id, 0);
    }
    f.brain.trumpet[k].crown = Some(Crown {
        t0: t,
        ax,
        from: me,
        at: -f.rules.a - THICK,
        pushed: false,
        crushed: None,
        off: None,
        c: [0.0; 2],
        landed: false,
        caged: false,
        knocks: 0,
        fits: false,
        late: 0.0,
        force,
        t_at: 0.0,
    });
    f.ev("tpc_start", k as i64, vec![fv(t), iv(ax as i64), fv(me[0]), fv(me[1])]);
}

/// It is over.
fn end(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    let p = f.balls[1 - k].p;
    release(f, k, geom::scale(p, -1.0), 0.0);
    set_down(f, k);
    let s = &mut f.brain.trumpet[k];
    s.crown = None;
    s.does = 0;
    s.mode = Mode::Bow { t1: t + beat };
    s.t_free = t + 1.0 * beat;
    f.ev("tpc_end", k as i64, vec![]);
}

/// Whoever is under the crown stays under it, whatever moves its feet.
pub(super) fn fence(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(h) = f.brain.trumpet[k].crown else { return };
    if !h.caged || gripped(f, o) {
        return;
    }
    let most = (WIDE[h.knocks.min(3)] - radius(f, o)).max(0.0);
    let rel = geom::sub(f.balls[o].p, h.c);
    let d = geom::norm(rel);
    if d > most {
        let b = &mut f.balls[o];
        b.p = geom::add(h.c, geom::scale(rel, most / d));
        if geom::dot(b.v, rel) > 0.0 {
            b.v = geom::scale(b.v, -1.0);
        }
        b.boost = 0.0;
    }
}

/// Its step.
#[allow(clippy::too_many_lines)]
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat, dt) = (f.t, f.rules.beat, f.rules.dt);
    // (whatever it has done with its feet since)
    fence(f, k);
    let Some(mut h) = f.brain.trumpet[k].crown else {
        return;
    };
    let b = (t - h.t0) / beat;
    let a = f.rules.a;
    let (ro, rk) = (radius(f, o), radius(f, k));
    let held = f.brain.trumpet[k].foe.is_some();
    if b < CRUSH && super::lost(f, k) && !super::hugged(f, k) {
        end(f, k);
        return;
    }
    if held && gripped(f, o) {
        let p = f.balls[o].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
    }
    let foe = whereabouts(f, k);
    let ticks = t >= h.t_at;
    if ticks {
        h.t_at = t + 1.0 / 60.0 - 1e-9;
    }
    let other = 1 - h.ax;
    if b < CRUSH {
        // the roll, and the herald on it
        let u = clamp((b - OVER) / (CRUSH - OVER), 0.0, 1.0);
        let last = a - ro * 2.0 - THICK;
        h.at = if b < OVER {
            -a - THICK
        } else {
            -a - 0.2 + (last + a + 0.2) * u
        };
        let mut top = [0.0; 2];
        top[h.ax] = h.at;
        // (not above the enemy)
        let y = foe[other];
        let side = if h.from[other] >= y { 1.0 } else { -1.0 };
        top[other] = clamp(
            if (h.from[other] - y).abs() > 1.4 {
                h.from[other]
            } else {
                y + 1.4 * side
            },
            -a + 0.8,
            a - 0.8,
        );
        let s = &mut f.brain.trumpet[k];
        if b < OVER {
            let v = smooth(b / OVER);
            s.me_z = 1.5 * 4.0 * v * (1.0 - v) + 2.0 * THICK * v;
            let mut out = top;
            out[h.ax] = -a - THICK;
            carry_me(f, k, lerp(h.from, out, v));
        } else {
            s.me_z = 2.0 * THICK;
            let was = f.balls[k].p;
            let go = 3.0 * dt;
            top[other] = was[other] + clamp(top[other] - was[other], -go, go);
            carry_me(f, k, top);
        }
        if b >= OVER {
            if ticks {
                f.ev("tpc_roll", k as i64, vec![fv(h.at)]);
            }
            let front = h.at + THICK + ro;
            if foe[h.ax] < front && (held || free(f, o)) {
                if !h.pushed {
                    h.pushed = true;
                    let dmg = DMG_ROLL * h.force;
                    soft_blow(f, k, foe, dmg, "greatroll");
                }
                let mut q = foe;
                q[h.ax] = front.min(a - ro);
                take(f, k, q);
                f.brain.trumpet[k].does = 8;
            }
        }
        f.brain.trumpet[k].crown = Some(h);
        return;
    }
    if h.off.is_none() {
        // no more ring: the enemy is crushed, and flung back; the herald jumps off; and everything is red
        let from = f.balls[k].p;
        let mut to = from;
        to[h.ax] = a - rk - 0.1;
        h.off = Some((from, inside(to, a - rk)));
        f.brain.trumpet[k].red = true;
        if held || free(f, o) {
            let mut q = foe;
            q[h.ax] = a - ro;
            let dmg = DMG_CRUSH * h.force;
            soft_blow(f, k, q, dmg, "crush");
            take(f, k, q);
            h.crushed = Some(q);
            f.ev("tpc_crush", k as i64, vec![fv(q[0]), fv(q[1])]);
            let mid = geom::scale(q, 0.12);
            let t1 = h.t0 + FLUNG * beat;
            f.ev(
                "tpc_flung",
                k as i64,
                vec![fv(q[0]), fv(q[1]), fv(mid[0]), fv(mid[1]), fv(t), fv(t1)],
            );
        }
        h.c = geom::scale(foe, 0.12);
    }
    if let Some((from, to)) = h.off
        && f.brain.trumpet[k].me.is_some()
    {
        let u = clamp((b - CRUSH) / 0.8, 0.0, 1.0);
        f.brain.trumpet[k].me_z = 2.0 * THICK * (1.0 - u * u) + 0.5 * 4.0 * u * (1.0 - u);
        carry_me(f, k, lerp(from, to, u));
        if u >= 1.0 {
            set_down(f, k);
        }
    }
    if let Some(q) = h.crushed
        && b < FLUNG + 0.5
        && f.brain.trumpet[k].foe.is_some()
    {
        let u = clamp((b - CRUSH) / (FLUNG - CRUSH), 0.0, 1.0);
        let s = &mut f.brain.trumpet[k];
        s.does = 2;
        s.foe_z = 1.1 * 4.0 * u * (1.0 - u);
        take(f, k, lerp(q, geom::scale(q, 0.12), smooth(u)));
        if u >= 1.0 {
            release(f, k, geom::scale(q, -1.0), 0.0);
            slow(f, k, 1.5 * beat, 0.5);
        }
    }
    let lim = a - INSIDE;
    let foe = f.balls[o].p;
    if !h.landed {
        // the shadow looks for it
        if b < LOCK {
            let to = inside(foe, lim);
            let gap = geom::sub(to, h.c);
            let (d, go) = (geom::norm(gap), FOLLOWS * dt);
            h.c = if d <= go {
                to
            } else {
                geom::add(h.c, geom::scale(gap, go / d))
            };
        }
        if ticks && b >= CRUSH + 0.5 {
            f.ev("tpc_shadow", k as i64, vec![fv(h.c[0]), fv(h.c[1]), bv(b >= LOCK)]);
        }
        if b + 1e-9 >= CLANG {
            h.landed = true;
            h.caged = far(foe, h.c) < WIDE[0] - 0.4 * ro && !gripped(f, o);
            f.ev("tpc_clang", k as i64, vec![fv(h.c[0]), fv(h.c[1]), bv(h.caged)]);
            if h.caged {
                f.brain.trumpet[k].does = 9;
            }
        }
        f.brain.trumpet[k].crown = Some(h);
        return;
    }
    if !h.caged && !h.fits {
        // on its edge, after it
        let gap = geom::sub(foe, h.c);
        let (d, go) = (geom::norm(gap), WHEEL * dt * clamp((b - CLANG) / 0.6, 0.0, 1.0));
        h.c = if d <= go {
            foe
        } else {
            geom::add(h.c, geom::scale(gap, go / d))
        };
        if ticks {
            f.ev("tpc_wheel", k as i64, vec![fv(h.c[0]), fv(h.c[1])]);
        }
        // it falls over it on a beat
        let on = (b - b.round()).abs() * beat < 0.6 * dt;
        if d < 0.5 && on && b > CLANG + 0.5 && !gripped(f, o) {
            h.caged = true;
            h.c = inside(h.c, lim);
            h.late = (b.round() + 1.0 - KNOCKS[0]).max(0.0);
            f.brain.trumpet[k].does = 9;
            f.ev("tpc_in", k as i64, vec![fv(h.c[0]), fv(h.c[1])]);
        } else if b > CLANG + 9.0 {
            end(f, k);
            return;
        }
        f.brain.trumpet[k].crown = Some(h);
        return;
    }
    if gripped(f, o) && h.knocks < 3 {
        // something else has it: the knocks wait
        if b + 0.01 >= KNOCKS[h.knocks] + h.late {
            h.late += 1.0;
        }
        if h.late > 8.0 {
            end(f, k);
            return;
        }
    } else if h.knocks < 3 && b + 1e-9 >= KNOCKS[h.knocks] + h.late {
        let i = h.knocks;
        h.knocks += 1;
        super::unhug(f, k);
        let q = whereabouts(f, k);
        let dmg = DMG_KNOCK[i] * h.force;
        if i < 2 {
            soft_blow(f, k, q, dmg, "crown");
        } else {
            f.damage(k, o, dmg * super::TUNE, "crown", q, 0);
        }
        let next = KNOCKS.get(i + 1).map_or(END, |x| *x) + h.late;
        f.ev(
            "tpc_knock",
            k as i64,
            vec![
                iv(i as i64),
                fv(h.c[0]),
                fv(h.c[1]),
                fv(WIDE[i + 1]),
                fv(h.t0 + next * beat),
            ],
        );
        if i == 2 {
            honour(f, k, Honour::Crown);
            f.brain.trumpet[k].taaas += 1;
            f.ev("tpc_fits", k as i64, vec![fv(h.c[0]), fv(h.c[1])]);
        }
    }
    if h.knocks >= 1 && h.knocks < 3 && !gripped(f, o) {
        // there is no more room to move in
        let c = h.c;
        let q = lerp(whereabouts(f, k), c, clamp(9.0 * dt, 0.0, 1.0));
        take(f, k, q);
        f.brain.trumpet[k].does = 9;
    }
    if h.knocks == 3 {
        if !h.fits {
            h.fits = true;
            h.caged = false;
            let p = whereabouts(f, k);
            release(f, k, geom::sub(p, f.balls[k].p), 0.0);
            slow(f, k, 1.2 * beat, 0.3);
        }
        if b >= END + h.late {
            end(f, k);
            return;
        }
    }
    f.brain.trumpet[k].crown = Some(h);
}

/// How it walks meanwhile: it parades round the enemy, and bows to it when it has got its crown.
pub(super) fn want(f: &Fight, k: usize, v: &View) -> Option<Want> {
    let h = f.brain.trumpet[k].crown?;
    let b = (f.t - h.t0) / v.beat;
    let still = Want {
        dir: v.u,
        pace: 0.0,
        turn: 720.0,
        accel: 40.0,
        ropes: true,
    };
    if b < CRUSH || (h.landed && h.caged && b < CLANG + 1.0) || h.knocks >= 3 {
        return Some(still);
    }
    let to = if h.landed { h.c } else { v.foe };
    let gap = geom::sub(to, v.me);
    if h.landed && geom::norm(gap) < 2.6 {
        return Some(Want {
            dir: unit(geom::scale(gap, -1.0)),
            pace: 0.8,
            ..still
        });
    }
    let w = blocks::keep(v, 2.9, 0.4);
    Some(Want {
        pace: w.pace.min(0.8),
        ..w
    })
}
