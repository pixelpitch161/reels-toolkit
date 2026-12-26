//! His level 2 special, POINT TAKEN (form 1's INVERSION), seven beats: he calls the enemy at the camera, and what he whisks
//! the cape off is a red plank fence. THUNK: two horn tips on our side of it, which he taps flat with a little hammer. It
//! tugs; one plank comes away on its horns; he flicks the plank, and the enemy goes up under its own propeller. The plank
//! snaps. It hangs there, looks down, and BONK, on the note the bar still owes.
//!
//! Events: `bhp_start`, then on their beats ([`BEATS`]) `bhp_go`, `bhp_whisk`, `bhp_thunk`, `bhp_tap` three times, `bhp_crack`,
//! `bhp_rotor`, `bhp_snap`, `bhp_bonk`, `bhp_half`, `bhp_end`; `bhp_off` when something breaks it off. Hits: `thunk`, `bonk`.

use bf_core::dmath::PI;
use bf_core::event::Value;

use super::{
    after_special, angle, carry_me, clamp, far, fs, gripped, inside, iv, lerp, might, out_by, release, seen_at,
    set_down, smooth, sway, take, torn_off, turned,
};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// What happens when, in beats from the start.
const BEATS: [(f64, &str); 12] = [
    (1.0, "go"),
    (1.75, "whisk"),
    (2.0, "thunk"),
    (3.0, "tap"),
    (3.5, "tap"),
    (3.75, "tap"),
    (4.0, "crack"),
    (4.5, "rotor"),
    (5.5, "snap"),
    (6.0, "bonk"),
    (6.5, "half"),
    (7.0, "end"),
];
/// The share of the last half beat in which it only hangs there.
const HANG: f64 = 0.45;
/// How high the propeller takes it.
const HIGH: f64 = 2.0;
const DMG_THUNK: f64 = 2.5;
const DMG_BONK: f64 = 10.0;

/// A POINT TAKEN under way.
#[derive(Clone, Copy, Debug)]
pub struct Fence {
    t0: f64,
    /// The enemy: from where, scraped back to, stuck at, down at.
    x0: V2,
    xb: V2,
    stuck: V2,
    q: V2,
    /// The fence's middle, and the way across its boards (the enemy's way).
    c: V2,
    u: V2,
    /// He: from where, and his place beside the horn tips.
    from: V2,
    p: V2,
    done: usize,
    /// The rotor's angle, for the way its horns point.
    spin: f64,
}

/// Where the fence stands, and everybody with it: the enemy comes at the camera (within 35 degrees), from as near as
/// possible to where it is.
fn layout(f: &Fight, k: usize) -> Fence {
    let o = 1 - k;
    let (x0, me) = (f.balls[o].p, f.balls[k].p);
    let (lo, lk) = (f.rules.a - radius(f, o), f.rules.a - radius(f, k));
    let gap = radius(f, o) + 0.12;
    let mut best: Option<(f64, Fence)> = None;
    for tilt in [-34.0_f64, -22.0, -10.0, 10.0, 22.0, 34.0] {
        let u = turned(super::D2, tilt * PI / 180.0);
        let across = [-u[1], u[0]];
        for cx in [-0.9, -0.6, -0.3, 0.0, 0.3, 0.6, 0.9] {
            for cy in [0.2, 0.5, 0.8] {
                let c = seen_at(cx, cy);
                for run in [2.3, 2.7, 3.1] {
                    let xb = geom::sub(c, geom::scale(u, run));
                    for side in [1.0, -1.0] {
                        let s = geom::scale(across, side);
                        // beside the tips on our side, and the enemy comes down past the other end of it
                        let p = geom::add(c, geom::add(geom::scale(s, 1.95), geom::scale(u, 0.6)));
                        let q = geom::add(c, geom::add(geom::scale(s, -1.75), geom::scale(u, -0.3)));
                        let cost = far(x0, xb)
                            + 0.45 * far(me, p)
                            + 8.0 * (out_by(xb, lo) + out_by(p, lk) + out_by(q, lo))
                            + 0.4 * cx.abs()
                            + 0.01 * tilt.abs();
                        if best.is_none_or(|(b, _)| cost < b - 1e-12) {
                            best = Some((
                                cost,
                                Fence {
                                    t0: 0.0,
                                    x0,
                                    xb: inside(xb, lo),
                                    stuck: geom::sub(c, geom::scale(u, gap)),
                                    q: inside(q, lo),
                                    c,
                                    u,
                                    from: me,
                                    p: inside(p, lk),
                                    done: 0,
                                    spin: 0.0,
                                },
                            ));
                        }
                    }
                }
            }
        }
    }
    best.map_or(
        Fence {
            t0: 0.0,
            x0,
            xb: x0,
            stuck: x0,
            q: x0,
            c: x0,
            u: super::D2,
            from: me,
            p: me,
            done: 0,
            spin: 0.0,
        },
        |(_, s)| s,
    )
}

/// Starts it, on an even beat.
pub(super) fn start(f: &mut Fight, k: usize, t0: f64) {
    let s = Fence { t0, ..layout(f, k) };
    f.brain.baritone[k].bell = true;
    f.brain.baritone[k].fence = Some(s);
    take(f, k, s.x0, true);
    let mut data = fs(&[t0]);
    for p in [s.x0, s.xb, s.c, s.u, s.p, s.q] {
        data.extend(fs(&p));
    }
    f.ev("bhp_start", k as i64, data);
}

/// It is over, or broken off.
fn end(f: &mut Fight, k: usize, s: &Fence, off: bool) {
    if f.brain.baritone[k].foe.is_some() {
        let way = geom::sub(f.balls[1 - k].p, s.c);
        release(f, k, way, 0.2);
    }
    set_down(f, k);
    f.brain.baritone[k].fence = None;
    let kb = super::beat_now(f, k);
    // (after the bull's visit the ladder's last rung is near: the tables turn before the fight is over)
    let at_least = if f.brain.baritone[k].rung > 8 { super::RUNGS } else { 5 };
    after_special(f, k, if off { kb + 1 } else { kb }, at_least);
    f.ev(if off { "bhp_off" } else { "bhp_end" }, k as i64, Vec::<Value>::new());
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(mut s) = f.brain.baritone[k].fence else {
        return;
    };
    if torn_off(f, k) || gripped(f, o) {
        end(f, k, &s, true);
        return;
    }
    let w = (f.t - s.t0) / f.rules.beat;
    // where they are
    let (at, does, z) = if w < 1.0 {
        // scraped back, in two pulls
        let u = w / 0.92;
        let u = if u < 0.5 {
            0.5 * smooth(2.0 * u)
        } else {
            0.5 + 0.5 * smooth(2.0 * u - 1.0)
        };
        (lerp(s.x0, s.xb, u), 1, 0.0)
    } else if w < 2.0 {
        let u = w - 1.0;
        (lerp(s.xb, s.stuck, 0.3 * u + 0.7 * u * u), 2, 0.0)
    } else if w < 4.0 {
        (s.stuck, 5, 0.0)
    } else if w < 4.5 {
        (s.stuck, 6, 0.0)
    } else if w < 5.5 {
        let u = smooth(w - 4.5);
        (lerp(s.stuck, s.q, u), 6, HIGH * u)
    } else {
        let u = clamp01((w - 5.5) / 0.5);
        let down = clamp01((u - HANG) / (1.0 - HANG));
        (s.q, if w < 6.0 { 6 } else { 0 }, HIGH * (1.0 - down * down))
    };
    let dt = f.rules.dt;
    let way = angle(s.u);
    if (4.5..5.5).contains(&w) {
        s.spin += 18.0 * dt;
    }
    let st = &mut f.brain.baritone[k];
    st.foe_does = does;
    st.foe_z = z;
    st.foe_th = way + s.spin;
    take(f, k, at, true);
    carry_me(f, k, lerp(s.from, s.p, smooth(w / 0.85)));
    while s.done < BEATS.len() && w + 1e-9 >= BEATS[s.done].0 {
        let (_, what) = BEATS[s.done];
        let i = s.done;
        s.done += 1;
        f.brain.baritone[k].fence = Some(s);
        let kind = format!("bhp_{what}");
        match what {
            "end" => {
                end(f, k, &s, false);
                return;
            }
            "tap" => f.ev(&kind, k as i64, vec![iv(i as i64 - 3)]),
            "thunk" => {
                f.ev(&kind, k as i64, fs(&s.c));
                let dmg = DMG_THUNK * sway(f);
                f.damage(k, o, dmg * might(f, k), "thunk", s.c, 0);
            }
            "crack" | "rotor" => f.ev(&kind, k as i64, fs(&s.stuck)),
            "snap" => f.ev(&kind, k as i64, fs(&[s.q[0], s.q[1], HIGH])),
            "bonk" => {
                f.brain.baritone[k].foe_z = 0.0;
                f.ev(&kind, k as i64, fs(&s.q));
                let dmg = DMG_BONK * sway(f);
                f.damage(k, o, dmg * might(f, k), "bonk", s.q, 0);
            }
            _ => f.ev(&kind, k as i64, Vec::<Value>::new()),
        }
        if f.balls[o].hp <= 0.0 {
            return;
        }
    }
    f.brain.baritone[k].fence = Some(s);
}

fn clamp01(x: f64) -> f64 {
    clamp(x, 0.0, 1.0)
}
