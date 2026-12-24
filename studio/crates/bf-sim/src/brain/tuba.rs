//! TUBA's second form, its rework of Dec 8, 2026 (design `docs/studio/2026-12-08-tuba-rework-design.md`): the
//! bouncer and heavyweight. A TUBA fights this way in a rework fight whose `forms` gives it form 2; form 1 (its
//! starter) and every fight without `rework` keep the `swallow` kind and the roster's abilities untouched. A form
//! is frozen once it is merged: a later rework of the Tuba is a form 3 beside this file.
//!
//! - **Style** ([`want`], [`heavy`]): it stands between the enemy and the middle and walks it to the ropes, and
//!   carries what it has swallowed to the nearest rope. A knock that is not a heavy one does not move it (a clank
//!   on its rim, at most once a beat), a heavy one moves it half as far; it shoulders an enemy it walks into; and
//!   its footfalls land on the half beat.
//! - **The swallow** ([`beat`], [`step`]): a two-beat breath that drags the enemy in from across the ring, inside a
//!   cone 40 degrees to either side of the bell, then a hard straight spit into the nearest rope. The big impact
//!   (`hit` of kind `cannon`) lands on the rope it is thrown at: at once when there is no room between the Tuba and
//!   that rope.
//! - **The gust**: a breath that caught nobody still fires. The pah blows the enemy back, and a rope it meets
//!   while it flies is a cannonball too.
//! - **OOMPAH, the rampage** (in place of the speed-up): eight beats, a wind-up and a charge every two beats.
//! - **BRASS WALL, the brass pen** (in place of the shield): a ring of brass round the enemy for the ability's
//!   length. The plates on the Tuba's side drop only while it breathes in.
//! - **SUBSONIC, the belly flop** (in place of the floor slam): it leaps, its shadow chases the enemy and locks
//!   half a beat before it lands, and it is winded for two beats after. A rampage still running leaves out the charges
//!   that fall then (from the second edition of the ground rules on).
//!
//! Events beyond the swallow's own (`oom`, `gulp`, `pah`) and the brain's (`tell`, `dash`, `barge`): `gust` (the
//! bell's aim), `fx_arc` (the gust on the floor: x, y, aim, half-angle, from, to, seconds, 0), `fx_pen` (x, y,
//! radius, 0, the door's half-angle, seconds) and `fx_pen_end`, `clang` (x, y), `fx_hop` (seconds in the air,
//! height, 1, x, y, radius) and `flop` (x, y, radius, 1 when the enemy was under it), `shrug` (x, y), `fx_step`
//! (x, y, which foot). Hits: `gulp`, `spit`, `cannon`, `gust`, `shove`, `ram`, `pen`, `flop`.

use bf_core::dmath;
use bf_core::event::Value;
use bf_core::py;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, lead, pacing, unit};
use crate::abilities;
use crate::fight::Fight;
use crate::geom::{self, V2};
use crate::kinds::swallow::{self, Cannon, Oom};
use crate::roster::{AbilityCfg, AbilityKind};

#[cfg(test)]
mod tests;

/// The form of the Tuba this file is.
pub const FORM: i64 = 2;

/// What its hits take, in the engine's HP before the fight's damage scale and handicap. They are this form's own
/// (the roster's `dmg` numbers are form 1's): the try-outs' numbers (3, 5, 5, 2, 1, 3, 1, 11) times 0.85, where
/// the re-balance after the build put it inside the ground rules' band (rule 9, GH5: 35% to 65% of its fights
/// against the other 45 at even handicaps; `ballfight pairs --only TUBA --dmg 0.45`).
const DMG_GULP: f64 = 2.55;
const DMG_SPIT: f64 = 4.25;
const DMG_CANNON: f64 = 4.25;
const DMG_GUST: f64 = 1.7;
const DMG_SHOVE: f64 = 0.85;
const DMG_RAM: f64 = 2.55;
const DMG_PEN: f64 = 0.85;
const DMG_FLOP: f64 = 9.35;

/// The breath: how many beats it draws in, and when the pah comes after the oom.
const INHALE_BEATS: f64 = 2.0;
const PAH_BEATS: f64 = 3.0;
/// The cosine of the breath's half-angle (40 degrees to either side of the bell).
const CONE: f64 = 0.766;
/// How fast the breath drags, at its far end and what the bell's mouth adds.
const DRAG: (f64, f64) = (0.7, 1.5);
/// How fast the bell turns while it breathes in (it has committed), and while its belly is full.
const AIM_BREATH: f64 = 1.1;
const AIM_FULL: f64 = 5.0;
/// The spit: the cannonball's boost, and how long a rope it meets is the big impact.
const SPIT_BOOST: f64 = 3.0;
const SPIT_SECS: f64 = 1.3;
/// The gust: how far it reaches past the bell, its half-angle in degrees, its knock, and how long a rope the
/// blown enemy meets is a cannonball.
const GUST_REACH: f64 = 2.6;
const GUST_HALF: f64 = 42.0;
const GUST_KNOCK: f64 = 2.0;
const GUST_SECS: f64 = 1.0;
/// The rampage: how many beats it lasts, and a charge's wind-up, its end and its pace.
const RAMPAGE_BEATS: f64 = 8.0;
const WIND_UP: f64 = 0.75;
const DASH_END: f64 = 1.8;
const DASH_PACE: f64 = 3.6;
const RAM_KNOCK: f64 = 1.9;
/// The pen: its radius for the enemy's centre, the half-angle of its door, and how long it waits for a flying or
/// swallowed enemy to come to rest.
const PEN_R: f64 = 0.75;
const PEN_DOOR: f64 = 38.0;
const PEN_WAIT_BEATS: f64 = 4.0;
/// The belly flop: its crouch and its landing in beats after it fires, how high it goes (for the picture), the
/// radius it lands on, how fast its shadow chases, its knock, and how long it is winded.
const FLOP_UP: f64 = 0.5;
const FLOP_LAND: f64 = 3.0;
const FLOP_HEIGHT: f64 = 2.3;
const FLOP_R: f64 = 1.5;
const FLOP_CHASE: f64 = 2.1;
const FLOP_KNOCK: f64 = 1.8;
const WINDED_BEATS: f64 = 2.0;
/// The heavyweight: a knock under this does not move it, and one under [`SHRUG_SHOWN`] is not worth a clank.
const HEAVY_KNOCK: f64 = 1.5;
const SHRUG_SHOWN: f64 = 0.7;
/// The bouncer's pace when it herds, and when it carries its catch to the rope.
const HERD_PACE: f64 = 1.3;
const CARRY_PACE: f64 = 1.7;

/// One rampage.
#[derive(Clone, Debug)]
struct Rampage {
    t0: f64,
    t_end: f64,
    /// How many charges it has started.
    n: i64,
    /// The charge's direction, whether it is under way, and whether it is over.
    dir: V2,
    dashing: bool,
    spent: bool,
}

/// One belly flop.
#[derive(Clone, Debug)]
struct Flop {
    t_up: f64,
    t_land: f64,
    /// Its shadow: where it will come down.
    at: V2,
    up: bool,
}

/// The brass pen.
#[derive(Clone, Debug)]
struct Pen {
    c: V2,
    t0: f64,
    t_end: f64,
    t_hit: f64,
}

/// What a TUBA in its second form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    rampage: Option<Rampage>,
    flop: Option<Flop>,
    /// Until when it is winded (after a belly flop).
    winded: f64,
    pen: Option<Pen>,
    /// A pen that waits for the enemy to come to rest: its deadline and how long it will stand.
    pen_wait: Option<(f64, f64)>,
    /// Until when it walks back to the middle (after a spit).
    guard: f64,
    /// The heavyweight: its knockback boost after the last step, and when it last shrugged, shoved and stepped.
    heavy_boost: f64,
    t_shrug: f64,
    t_shove: f64,
    foot: i64,
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

/// Whether fighter `k` is a TUBA in its second form.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].cfg.name == "TUBA"
}

fn dir(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn ang(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

/// The bell's mouth: a ball's radius out along its aim.
fn mouth(f: &Fight, k: usize) -> V2 {
    geom::add(f.balls[k].p, geom::scale(dir(f.balls[k].th), f.rules.r))
}

/// Whether the tuba's body is busy with a special move (it does not go "oom" then).
pub(super) fn busy(f: &Fight, k: usize) -> bool {
    let s = &f.brain.tuba[k];
    s.rampage.is_some() || s.flop.is_some() || f.t < s.winded
}

/// Where it spits what it holds: into the nearest rope.
fn spit_dir(f: &Fight, k: usize) -> V2 {
    let bp = f.balls[k].p;
    let ax = usize::from(bp[0].abs() <= bp[1].abs());
    let mut d = [0.0, 0.0];
    d[ax] = if bp[ax] >= 0.0 { 1.0 } else { -1.0 };
    d
}

/// The swallow's beat (in place of [`swallow::beat`]): the oom, with its two-beat breath announced as a lane the
/// enemy can read and step out of.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    if busy(f, k) {
        return;
    }
    let w = swallow::weapon(f, k);
    let n = py::round_half_even(w.every) as i64;
    let free = f.swallow.sw[k].as_ref().is_none_or(|s| s.done);
    if py::imod_py(kb, n.max(1)) != 0 || !free {
        return;
    }
    let t = f.t;
    let beat = f.rules.beat;
    let (t_in, t_pah) = (t + INHALE_BEATS * beat, t + PAH_BEATS * beat);
    f.swallow.sw[k] = Some(Oom {
        t0: t,
        t_in,
        t_pah,
        caught: false,
        done: false,
    });
    let reach = f.balls[k].blade_len;
    f.ev("oom", k as i64, vec![fv(t_in), fv(t_pah), fv(reach)]);
    let lane = Shape::Line {
        p0: f.balls[k].p,
        u: dir(f.balls[k].th),
        len: reach + 2.0 * f.rules.r,
        half: 0.75,
    };
    tells::publish(f, k, lane, t_in);
}

/// The swallow's step (in place of [`swallow::step`]), and everything else the second form does in a step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    heavy(f, k);
    tick(f, k, dt);
    let w = swallow::weapon(f, k);
    let r = f.rules.r;
    let (bp, op) = (f.balls[k].p, f.balls[1 - k].p);
    let rel = geom::sub(op, bp);
    let sw = f.swallow.sw[k].clone().filter(|s| !s.done);
    let inhaling = sw.as_ref().is_some_and(|s| !s.caught && f.t < s.t_in);
    let holding = sw.as_ref().is_some_and(|s| s.caught);
    // the bell: it commits while it breathes in, and swings to where it will spit while its belly is full
    let (aim, rate) = if holding {
        (ang(spit_dir(f, k)), AIM_FULL)
    } else if inhaling {
        (dmath::atan2(rel[1], rel[0]), AIM_BREATH)
    } else {
        (dmath::atan2(rel[1], rel[0]), w.aim_rate)
    };
    let th = f.balls[k].th;
    let lim = rate * dt;
    let dth = geom::wrap(aim - th);
    f.balls[k].th = py::fmod_py(th + py::py_max(-lim, py::py_min(lim, dth)), 2.0 * dmath::PI);
    let th = f.balls[k].th;
    if let Some(cannon) = f.swallow.cannon[k].clone() {
        // the spat or blown enemy: the first rope it meets while it flies is the big impact
        let rope = f.events[cannon.ev_i..]
            .iter()
            .find(|e| e.kind == "rope" && e.fields[0] == Value::Int(1 - k as i64))
            .map(|e| [float(&e.fields[3]), float(&e.fields[4])]);
        if let Some(at) = rope {
            f.damage(k, 1 - k, DMG_CANNON, "cannon", at, 0);
            f.swallow.cannon[k] = None;
        } else if f.t > cannon.t_end {
            f.swallow.cannon[k] = None;
        } else {
            f.swallow.cannon[k] = Some(Cannon {
                t_end: cannon.t_end,
                ev_i: f.events.len(),
            });
        }
    }
    let Some(mut s) = sw else { return };
    if s.caught {
        f.balls[1 - k].p = bp;
    } else if f.t < s.t_in {
        let dist = geom::hypot(rel);
        let reach = f.balls[k].blade_len;
        let u = geom::div(rel, py::py_max(dist, 1e-6));
        let in_cone = geom::dot(u, dir(th)) >= CONE;
        let rolling = f.balls[1 - k].rolling && !f.rules.swallow_rollers.unwrap_or(false);
        if dist - 2.0 * r < reach && dist > 1e-6 && in_cone {
            let ov = f.balls[1 - k].v;
            let sp = geom::norm(ov);
            let v = geom::sub(ov, geom::scale(u, w.suck * dt));
            f.balls[1 - k].v = geom::scale(geom::div(v, geom::norm(v) + 1e-12), sp);
            if !rolling {
                // the breath drags: harder the nearer the bell, and a still target comes too
                let near = 1.0 - clamp((dist - 2.0 * r) / reach, 0.0, 1.0);
                let drag = (DRAG.0 + DRAG.1 * near) * dt;
                let to = geom::sub(f.balls[1 - k].p, geom::scale(u, drag.min(dist)));
                f.balls[1 - k].p = to;
            }
        }
        if dist < 2.0 * r + w.catch
            && !rolling
            && !super::accordion::busy(f, 1 - k)
            && !super::piano::special(f, 1 - k)
        {
            let h = geom::add(bp, geom::scale(u, r));
            if f.balls[1 - k].shield > 0.0 {
                let data = vec![
                    Value::Int(k as i64),
                    fv(h[0]),
                    fv(h[1]),
                    Value::Str("swallow".to_string()),
                ];
                f.ev("block", 1 - k as i64, data);
                s.t_in = f.t;
            } else if f.damage(k, 1 - k, DMG_GULP, "gulp", h, 0) {
                s.caught = true;
                let o = &mut f.balls[1 - k];
                o.held = true;
                o.p = bp;
                let b = &mut f.balls[k];
                b.blade_len = py::py_min(w.max_reach, b.blade_len + w.grow);
                let reach = b.blade_len;
                f.ev("gulp", k as i64, vec![fv(h[0]), fv(h[1]), fv(reach)]);
            }
        }
    } else if f.t - dt < s.t_in {
        // the breath caught nothing: the gust that follows is a lane too
        let lane = Shape::Line {
            p0: bp,
            u: dir(th),
            len: GUST_REACH + 2.0 * r,
            half: 0.9,
        };
        tells::publish(f, k, lane, s.t_pah);
    }
    if f.t + 1e-9 < s.t_pah {
        f.swallow.sw[k] = Some(s);
        return;
    }
    s.done = true;
    let caught = s.caught;
    f.swallow.sw[k] = Some(s);
    if caught {
        spit(f, k);
    } else {
        f.ev("pah", k as i64, vec![Value::Int(0), fv(th)]);
        gust(f, k);
    }
}

/// The pah with its belly full: the enemy is spat into the nearest rope, and the first rope it meets is the big
/// impact. With room for a ball between the tuba and that rope it flies there. Without (the tuba has carried it
/// right up to the rope) it is slammed into that rope at once and comes off it past the tuba, across the ring: the
/// far rope is then an ordinary bounce.
fn spit(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let r = f.rules.r;
    let bp = f.balls[k].p;
    let d = spit_dir(f, k);
    let lim = f.rules.a - r - 1e-3;
    let clip = |p: V2| [geom::np_clip(p[0], -lim, lim), geom::np_clip(p[1], -lim, lim)];
    let out = geom::add(bp, geom::scale(d, 2.0 * r + 0.02));
    let room = geom::dot(out, d) <= lim;
    let v_shared = f.rules.v;
    let ball = &mut f.balls[o];
    ball.p = clip(out);
    ball.v = geom::scale(d, v_shared);
    ball.boost = py::py_max(ball.boost, SPIT_BOOST);
    ball.held = false;
    let at = ball.p;
    f.ev("pah", k as i64, vec![Value::Int(1), fv(ang(d))]);
    f.damage(k, o, DMG_SPIT, "spit", at, 0);
    if room {
        // a spit this hard sends it flying (the pacing rules), and away from the tuba is toward the rope
        f.balls[o].v = geom::scale(d, v_shared);
        f.swallow.cannon[k] = Some(Cannon {
            t_end: f.t + SPIT_SECS,
            ev_i: f.events.len(),
        });
    } else {
        // against the rope already: the bounce, the rope slam it may be due, and the big impact, all here and now
        let ax = usize::from(d[0] == 0.0);
        let speed = v_shared * (1.0 + f.balls[o].boost);
        let data = vec![
            Value::Int(ax as i64),
            Value::Int(if d[ax] < 0.0 { -1 } else { 1 }),
            fv(at[0]),
            fv(at[1]),
            fv(speed),
        ];
        f.ev("rope", o as i64, data);
        let boost = f.balls[o].boost;
        pacing::on_rope(f, o, boost);
        f.damage(k, o, DMG_CANNON, "cannon", at, 0);
        f.swallow.cannon[k] = None;
        let ball = &mut f.balls[o];
        ball.p = clip(geom::sub(bp, geom::scale(d, 2.0 * r + 0.02)));
        ball.v = geom::scale(d, -v_shared);
        ball.boost = py::py_max(ball.boost, SPIT_BOOST);
    }
    // the recoil: the tuba is kicked back the other way, and walks back to the middle
    f.balls[k].v = geom::scale(d, -v_shared);
    f.brain.tuba[k].guard = f.t + 2.0 * f.rules.beat;
}

/// The pah that caught nothing blows. An enemy in front of the bell is thrown back, and a rope it hits while it
/// flies is a cannonball.
fn gust(f: &mut Fight, k: usize) {
    let r = f.rules.r;
    let (bp, th) = (f.balls[k].p, f.balls[k].th);
    let m = mouth(f, k);
    let half = geom::radians(GUST_HALF);
    let data = vec![
        fv(m[0]),
        fv(m[1]),
        fv(th),
        fv(half),
        fv(0.2),
        fv(GUST_REACH + r),
        fv(0.32),
        Value::Int(0),
    ];
    f.ev("fx_arc", k as i64, data);
    f.ev("gust", k as i64, vec![fv(th)]);
    let rel = geom::sub(f.balls[1 - k].p, bp);
    let dist = geom::norm(rel);
    let u = unit(rel);
    if dist - 2.0 * r < GUST_REACH && geom::dot(u, dir(th)) >= dmath::cos(half) && !f.balls[1 - k].held {
        let at = f.balls[1 - k].p;
        if f.damage(k, 1 - k, DMG_GUST, "gust", at, 0) {
            f.knock(1 - k, u, GUST_KNOCK);
            f.swallow.cannon[k] = Some(Cannon {
                t_end: f.t + GUST_SECS,
                ev_i: f.events.len(),
            });
        }
    }
}

/// The heavyweight: a knock that is not a heavy one does not move it (it shrugs it off, and keeps its feet), a
/// heavy one moves it half as far; it shoulders an enemy it walks into toward the ropes; and its steps land on the
/// half beat.
fn heavy(f: &mut Fight, k: usize) {
    let (t, r, beat) = (f.t, f.rules.r, f.rules.beat);
    let o = 1 - k;
    let me = f.balls[k].p;
    let mut s = f.brain.tuba[k].clone();
    let boost = f.balls[k].boost;
    if boost > s.heavy_boost + 1e-9 {
        // a new knock
        if boost < HEAVY_KNOCK {
            f.balls[k].boost = 0.0;
            if boost >= SHRUG_SHOWN && t > s.t_shrug + beat {
                s.t_shrug = t;
                f.ev("shrug", k as i64, vec![fv(me[0]), fv(me[1])]);
            }
        } else {
            f.balls[k].boost = boost * 0.5;
        }
    }
    s.heavy_boost = f.balls[k].boost;
    let free = s.rampage.is_none() && s.flop.is_none() && t >= s.winded;
    let sw = f.swallow.sw[k].as_ref().filter(|s| !s.done);
    let breathing = sw.is_some_and(|s| s.caught || t < s.t_in);
    let rel = geom::sub(f.balls[o].p, me);
    let d = geom::norm(rel);
    let walking = geom::norm(f.balls[k].v) * f.brain.minds[k].pace > 0.6;
    if free && !breathing && walking && d < 2.0 * r + 0.1 && !f.balls[o].held && t > s.t_shove + beat {
        // the shoulder: whatever it walks into goes toward the ropes
        s.t_shove = t;
        let mid = geom::add(me, geom::scale(rel, 0.5));
        if f.balls[o].shield <= 0.0 && f.damage(k, o, DMG_SHOVE, "shove", mid, 0) {
            f.knock(o, rel, 1.5);
            f.ev("barge", k as i64, vec![fv(mid[0]), fv(mid[1])]);
        }
    }
    let half = (t / (0.5 * beat)).floor() as i64;
    if half != s.foot {
        s.foot = half;
        if free && walking {
            f.ev("fx_step", k as i64, vec![fv(me[0]), fv(me[1]), Value::Int(half & 1)]);
        }
    }
    f.brain.tuba[k] = s;
}

/// The special moves under way: the belly flop, the rampage and the pen.
fn tick(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let r = f.rules.r;
    let beat = f.rules.beat;
    let t = f.t;
    let mut s = std::mem::take(&mut f.brain.tuba[k]);
    // ---- the belly flop
    if let Some(mut h) = s.flop.take() {
        let mut keep = true;
        if t >= h.t_up {
            if !h.up {
                h.up = true;
                f.balls[k].held = true;
                let data = vec![
                    fv(h.t_land - h.t_up),
                    fv(FLOP_HEIGHT),
                    Value::Int(1),
                    fv(h.at[0]),
                    fv(h.at[1]),
                    fv(FLOP_R),
                ];
                f.ev("fx_hop", k as i64, data);
            }
            // the shadow chases the enemy (slower than a run) and stops for the last half beat
            if t < h.t_land - 0.5 * beat {
                let to = geom::sub(f.balls[o].p, h.at);
                let go = (FLOP_CHASE * dt).min(geom::norm(to));
                h.at = geom::add(h.at, geom::scale(unit(to), go));
                let lim = f.rules.a - r - 1e-3;
                h.at = [clamp(h.at[0], -lim, lim), clamp(h.at[1], -lim, lim)];
            } else if t - dt < h.t_land - 0.5 * beat {
                tells::publish(f, k, Shape::Circle { c: h.at, r: FLOP_R }, h.t_land);
            }
            f.balls[k].p = h.at;
            if t + 1e-9 >= h.t_land {
                f.balls[k].held = false;
                let rel = geom::sub(f.balls[o].p, h.at);
                let d = geom::norm(rel);
                let inside = d < FLOP_R + r * 0.6 && !f.balls[o].held;
                let data = vec![fv(h.at[0]), fv(h.at[1]), fv(FLOP_R), Value::Int(i64::from(inside))];
                f.ev("flop", k as i64, data);
                if inside {
                    let at = f.balls[o].p;
                    if f.damage(k, o, DMG_FLOP, "flop", at, 0) {
                        let away = if d > 1e-3 { rel } else { f.balls[o].v };
                        f.knock(o, away, FLOP_KNOCK);
                    }
                }
                s.winded = t + WINDED_BEATS * beat;
                keep = false;
            }
        }
        if keep {
            s.flop = Some(h);
        }
    }
    // ---- the rampage: a charge every two beats (the wind-up, then the dash)
    if let Some(mut q) = s.rampage.take() {
        let cyc = (t - q.t0) / beat;
        let n = (cyc / 2.0).floor() as i64;
        let ph = cyc - 2.0 * n as f64;
        // crouched for the flop, in the air over its enemy or winded after it, it does not charge as well: the charges
        // that fall then are left out. (Under the first edition it went on charging from the air.)
        if f.rules.edition() >= 2 && (s.flop.is_some() || t < s.winded) {
            q.n = n + 1;
            q.dashing = false;
            q.spent = true;
        }
        if n >= q.n && t < q.t_end - 0.9 * beat {
            q.n = n + 1;
            q.dashing = false;
            q.spent = false;
            f.ev("tell", k as i64, vec![fv(WIND_UP * beat)]);
        }
        if !q.dashing && !q.spent && ph >= WIND_UP && q.n > 0 {
            let me = f.balls[k].p;
            let to = geom::add(f.balls[o].p, lead(f, me, o, 0.18));
            q.dir = unit(geom::sub(to, me));
            q.dashing = true;
            let len = geom::norm(geom::sub(to, me));
            f.ev("dash", k as i64, vec![fv(q.dir[0]), fv(q.dir[1]), fv(len)]);
        }
        if q.dashing {
            let rel = geom::sub(f.balls[o].p, f.balls[k].p);
            let d = geom::norm(rel);
            if d < 2.0 * r + 0.14 && !f.balls[o].held {
                let mid = geom::add(f.balls[k].p, geom::scale(rel, 0.5));
                if f.balls[o].shield > 0.0 {
                    let data = vec![
                        Value::Int(k as i64),
                        fv(mid[0]),
                        fv(mid[1]),
                        Value::Str("ram".to_string()),
                    ];
                    f.ev("block", o as i64, data);
                } else if f.damage(k, o, DMG_RAM, "ram", mid, 0) {
                    f.knock(o, geom::add(q.dir, unit(rel)), RAM_KNOCK);
                    f.ev("barge", k as i64, vec![fv(mid[0]), fv(mid[1])]);
                }
                q.dashing = false;
                q.spent = true;
            } else if !(WIND_UP..DASH_END).contains(&ph) {
                q.dashing = false;
                q.spent = true;
            }
        }
        if t < q.t_end || s.flop.is_some() {
            s.rampage = Some(q);
        }
    }
    // ---- the pen goes up where the enemy comes to rest
    if let Some((deadline, secs)) = s.pen_wait
        && (t >= deadline || (!f.balls[o].held && f.balls[o].boost < 0.4))
    {
        s.pen_wait = None;
        let lim = f.rules.a - r - PEN_R;
        let c = f.balls[o].p;
        let c = [clamp(c[0], -lim, lim), clamp(c[1], -lim, lim)];
        s.pen = Some(Pen {
            c,
            t0: t,
            t_end: t + secs,
            t_hit: f64::NEG_INFINITY,
        });
        let half = geom::radians(PEN_DOOR);
        let data = vec![fv(c[0]), fv(c[1]), fv(PEN_R + r), fv(0.0), fv(half), fv(secs)];
        f.ev("fx_pen", k as i64, data);
        f.ev("clang", k as i64, vec![fv(c[0]), fv(c[1])]);
    }
    // ---- the pen holds the enemy in, but for the door on the tuba's side
    if let Some(mut pen) = s.pen.take() {
        let rel = geom::sub(f.balls[o].p, pen.c);
        let d = geom::norm(rel);
        // the plates on the tuba's side drop while it breathes in: the breath is the only way out
        let door = ang(geom::sub(f.balls[k].p, pen.c));
        let breath = f.swallow.sw[k]
            .as_ref()
            .is_some_and(|w| !w.done && !w.caught && t < w.t_in && w.t0 >= pen.t0);
        let in_door = breath && geom::wrap(ang(rel) - door).abs() < geom::radians(PEN_DOOR);
        let mut keep = t < pen.t_end;
        if d > PEN_R + 0.45 {
            // it is out (through the door, or thrown): the pen falls
            keep = false;
        } else if d > PEN_R && !in_door && !f.balls[o].held {
            let n = unit(rel);
            f.balls[o].p = geom::add(pen.c, geom::scale(n, PEN_R));
            let v = f.balls[o].v;
            let out = geom::dot(v, n);
            if out > 0.0 {
                f.balls[o].v = geom::sub(v, geom::scale(n, 2.0 * out));
            }
            if t - pen.t_hit > 0.45 {
                pen.t_hit = t;
                let at = geom::add(pen.c, geom::scale(n, PEN_R + r));
                f.damage(k, o, DMG_PEN, "pen", at, 0);
                f.ev("clang", k as i64, vec![fv(at[0]), fv(at[1])]);
            }
        }
        if keep {
            s.pen = Some(pen);
        } else {
            f.ev("fx_pen_end", k as i64, vec![]);
        }
    }
    f.brain.tuba[k] = s;
}

/// A special move of a TUBA in its second form. `true`: this form took it; `false`: it goes as it always has (the
/// fighter is not one, or the ability is not one of the Tuba's three kinds).
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let beat = f.rules.beat;
    let t = f.t;
    // its own oom-pah is cut short when the body has other things to do
    let cut_breath = |f: &mut Fight| {
        if f.swallow.sw[k].as_ref().is_some_and(|s| !s.done && !s.caught) {
            f.swallow.sw[k] = None;
        }
    };
    match ab.kind {
        AbilityKind::Haste => {
            // OOMPAH, the rampage: one at a time
            if f.brain.tuba[k].rampage.is_none() {
                cut_breath(f);
                f.brain.tuba[k].rampage = Some(Rampage {
                    t0: t,
                    t_end: t + RAMPAGE_BEATS * beat,
                    n: 0,
                    dir: [1.0, 0.0],
                    dashing: false,
                    spent: false,
                });
            }
            true
        }
        AbilityKind::Shield => {
            // BRASS WALL, the pen: a flying or swallowed enemy is penned where it comes to rest
            let secs = abilities::ab_dur(f, ab);
            f.brain.tuba[k].pen_wait = Some((t + PEN_WAIT_BEATS * beat, secs));
            true
        }
        AbilityKind::Slam => {
            // SUBSONIC, the belly flop
            cut_breath(f);
            let me = f.balls[k].p;
            f.brain.tuba[k].flop = Some(Flop {
                t_up: t + FLOP_UP * beat,
                t_land: t + FLOP_LAND * beat,
                at: me,
                up: false,
            });
            f.ev("tell", k as i64, vec![fv(FLOP_UP * beat)]);
            true
        }
        _ => false,
    }
}

fn stand(v: &View, pace: f64) -> Want {
    Want {
        dir: v.u,
        pace,
        turn: 720.0,
        accel: 30.0,
        ropes: true,
    }
}

fn go(to: V2, pace: f64) -> Want {
    Want {
        dir: unit(to),
        pace,
        turn: 900.0,
        accel: 30.0,
        ropes: true,
    }
}

/// What a TUBA in its second form wants for this step (`None`: the fighter is not one, and its starter's
/// footwork goes).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let t = f.t;
    let r = f.rules.r;
    let s = &f.brain.tuba[k];
    // in the air, crouched for the jump, or winded after it
    if s.flop.is_some() || t < s.winded {
        return Some(stand(v, 0.0));
    }
    if let Some(q) = &s.rampage {
        return Some(if q.dashing {
            Want {
                dir: q.dir,
                pace: DASH_PACE,
                turn: 150.0,
                accel: 60.0,
                ropes: false,
            }
        } else {
            stand(v, 0.2)
        });
    }
    let holding = f.swallow.sw[k].as_ref().is_some_and(|w| !w.done && w.caught);
    if holding {
        // the bouncer carries what it holds to the nearest rope
        return Some(go(spit_dir(f, k), CARRY_PACE));
    }
    if let Some(pen) = &s.pen {
        // stand off the pen, bell to it
        let from = unit(geom::sub(v.me, pen.c));
        let at = geom::add(pen.c, geom::scale(from, PEN_R + 2.0 * r + 0.45));
        let to = geom::sub(at, v.me);
        let d = geom::norm(to);
        return Some(if d > 0.15 {
            go(to, (d * 2.5).min(1.6))
        } else {
            stand(v, 0.0)
        });
    }
    // the bouncer: between the enemy and the middle, walking it to the ropes; after a spit, back to the middle
    // first. The heavyweight does not step aside for anything.
    Some(if t < s.guard {
        let to = geom::scale(v.me, -1.0);
        go(to, if geom::norm(to) > 0.3 { 1.3 } else { 0.0 })
    } else {
        blocks::herd(v, 2.0 * r + 0.15, HERD_PACE)
    })
}

/// A float field of an event.
fn float(v: &Value) -> f64 {
    match v {
        Value::Float(x) => *x,
        other => panic!("a rope event's position is a float, not {other:?}"),
    }
}
