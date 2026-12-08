//! TUBA's rework, the try-outs: every idea of the Tuba's page as it would fight in the app, each behind its pick
//! code in the pair rule `lab` (`lab = ["TA1", "TS1"]`). They are read only by a TUBA in a form past its starter
//! (`forms = [2, 1]`), so no fight made so far changes. This file is a workbench: once the picks are made, the
//! picked ideas are built properly as the Tuba's second form and the rest goes.
//!
//! - **Style** (footwork, [`want`]): `TS1` vacuum cleaner, `TS2` bouncer, `TS3` oom-pah march.
//! - **The swallow** ([`beat`], [`step`]): `TA1` done right, `TA2` suck and blow, `TA3` belly full, `TA4` hoover
//!   dash, `TA5` smoke rings.
//! - **OOMPAH** (in place of the speed-up): `TO1` rampage, `TO2` stomp, `TO3` bass line.
//! - **BRASS WALL** (in place of the plain shield): `TB1` the wall hits back, `TB2` brass pen (its plates on
//!   the tuba's side drop while the tuba breathes in).
//! - **SUBSONIC**: `TU1` subsonic suck, `TU2` three bass waves, `TU3` belly flop.
//!
//! What the picture and the sound need beyond today's events (`oom`, `gulp`, `pah`, `slam`) goes out as `fx_*`
//! events (drawn by the bold look's rework marks) and a few named ones (`stomp`, `bass_note`, `bass_wave`, `gust`,
//! `puff`, `clang`, `flop`) that the Tuba's own sound plays.

use bf_core::dmath;
use bf_core::event::Value;
use bf_core::py;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, lead, unit};
use crate::abilities;
use crate::ball::Slot;
use crate::fight::Fight;
use crate::geom::{self, V2};
use crate::kinds::swallow::{self, Cannon, Oom};
use crate::roster::{AbilityCfg, AbilityKind};

/// A flying thing of the Tuba's: a smoke ring or a bass note.
#[derive(Clone, Debug)]
struct Shot {
    id: i64,
    p: V2,
    v: V2,
    t0: f64,
    life: f64,
    r0: f64,
    r1: f64,
    dmg: f64,
    knock: f64,
    kind: &'static str,
    bounces: u8,
    style: i64,
}

/// A bass wave on its way out.
#[derive(Clone, Debug)]
struct Wave {
    o: V2,
    ang: f64,
    half: f64,
    t0: f64,
    speed: f64,
    range: f64,
    dmg: f64,
    knock: f64,
    hit: bool,
}

/// A hop through the air (a stomp's, or the belly flop).
#[derive(Clone, Debug)]
struct Hop {
    t_up: f64,
    t_land: f64,
    p0: V2,
    p1: V2,
    r: f64,
    dmg: f64,
    knock: f64,
    flop: bool,
    up: bool,
}

/// One OOMPAH in its try-out form.
#[derive(Clone, Debug)]
struct Oompah {
    code: u8,
    t0: f64,
    t_end: f64,
    /// How many charges, hops or notes it has started.
    n: i64,
    /// A rampage's dash: its direction and whether it has hit.
    dir: V2,
    dashing: bool,
    spent: bool,
}

/// The brass pen.
#[derive(Clone, Debug)]
struct Pen {
    c: V2,
    r: f64,
    t0: f64,
    half: f64,
    t_end: f64,
    t_hit: f64,
}

/// What the try-outs remember for one fighter.
#[derive(Clone, Debug, Default)]
pub struct Lab {
    shots: Vec<Shot>,
    waves: Vec<Wave>,
    next_id: i64,
    oompah: Option<Oompah>,
    hop: Option<Hop>,
    /// Until when it is winded (after a belly flop).
    winded: f64,
    /// The wall that hits back: until when, its last hit, and the first event not yet read.
    wall: f64,
    t_wall_hit: f64,
    ev_i: usize,
    pen: Option<Pen>,
    /// A pen that waits for the enemy to come to rest: its deadline and how long it will stand.
    pen_wait: Option<(f64, f64)>,
    /// The subsonic suck: its spot and when it lands.
    pull: Option<(V2, f64)>,
    /// The three waves: how many are left and when the next goes.
    waves_left: i64,
    t_wave: f64,
    /// The hoover dash: until when the inhale drags the tuba along.
    hoover: f64,
    /// The march: the beat it last lurched on.
    march: i64,
    /// The bouncer: until when it walks back to the middle.
    guard: f64,
    /// Belly full: the way it runs.
    run: V2,
    /// The heavyweight: its speed boost after the last step, and when it last shrugged, shoved and stepped.
    heavy_boost: f64,
    t_shrug: f64,
    t_shove: f64,
    foot: i64,
    /// Whether the picture has been told which visual treatments are on.
    look_sent: bool,
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

/// Whether the try-out `code` is switched on in this fight.
pub fn has(f: &Fight, code: &str) -> bool {
    f.rules.lab.iter().any(|c| c == code)
}

/// Whether fighter `k` is a TUBA fighting with its try-outs.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) >= 2 && f.balls[k].cfg.name == "TUBA"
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
fn busy(f: &Fight, k: usize) -> bool {
    let lab = &f.brain.tuba[k];
    lab.oompah.is_some() || lab.hop.is_some() || f.t < lab.winded || lab.waves_left > 0 || lab.pull.is_some()
}

/// A floor ring for the picture: from radius `r0` to `r1` over `secs`, in `style` (0 shock ring, 1 warning
/// circle, 2 suction, 3 dust, 4 clang).
fn fx_ring(f: &mut Fight, k: usize, c: V2, r0: f64, r1: f64, secs: f64, style: i64) {
    let data = vec![fv(c[0]), fv(c[1]), fv(r0), fv(r1), fv(secs), Value::Int(style)];
    f.ev("fx_ring", k as i64, data);
}

/// The `swallow`'s beat for a TUBA with try-outs: the oom, with `TA1`'s longer breath and `TA4`'s dash.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    // stage directions for the page's clips: "@low:12" fires that special on beat 12 ("@1", "@2": the unlocks)
    for code in f.rules.lab.clone() {
        let Some((slot, at)) = code.strip_prefix('@').and_then(|c| c.split_once(':')) else {
            continue;
        };
        let slot = match slot {
            "1" => Slot::Unlock1,
            "2" => Slot::Unlock2,
            _ => Slot::Low,
        };
        if at.parse::<i64>().ok() == Some(kb) {
            abilities::trigger(f, k, slot);
        }
    }
    if busy(f, k) {
        return;
    }
    let w = swallow::weapon(f, k);
    let ta1 = has(f, "TA1");
    let (inhale, pah) = if ta1 { (2.0, 3.0) } else { (w.inhale, w.pah) };
    let n = py::round_half_even(w.every) as i64;
    let free = f.swallow.sw[k].as_ref().is_none_or(|s| s.done);
    if py::imod_py(kb, n.max(1)) != 0 || !free {
        return;
    }
    let t = f.t;
    let beat = f.rules.beat;
    let (t_in, t_pah) = (t + inhale * beat, t + pah * beat);
    f.swallow.sw[k] = Some(Oom {
        t0: t,
        t_in,
        t_pah,
        caught: false,
        done: false,
    });
    let reach = f.balls[k].blade_len;
    f.ev("oom", k as i64, vec![fv(t_in), fv(t_pah), fv(reach)]);
    let (me, th) = (f.balls[k].p, f.balls[k].th);
    if ta1 {
        // the breath is a lane the enemy can read and step out of
        let lane = Shape::Line {
            p0: me,
            u: dir(th),
            len: reach + 2.0 * f.rules.r,
            half: 0.75,
        };
        tells::publish(f, k, lane, t_in);
    }
    let gap = geom::norm(geom::sub(f.balls[1 - k].p, me)) - 2.0 * f.rules.r;
    if has(f, "TA4") && gap > reach * 0.6 {
        let u = unit(geom::sub(f.balls[1 - k].p, me));
        f.brain.tuba[k].hoover = t + 1.0 * beat;
        f.ev("dash", k as i64, vec![fv(u[0]), fv(u[1]), fv(gap)]);
    }
}

/// The `swallow`'s step for a TUBA with try-outs, and everything else the try-outs do in a step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    if !f.brain.tuba[k].look_sent {
        // the picture's and the sound's switches: the visual treatments picked for this fight ("VA2", "VG1", ...)
        f.brain.tuba[k].look_sent = true;
        let codes: Vec<String> = f.rules.lab.iter().filter(|c| c.starts_with('V')).cloned().collect();
        if !codes.is_empty() {
            f.ev("fx_look", k as i64, vec![Value::Str(codes.join(","))]);
        }
    }
    if has(f, "TX2") {
        heavy(f, k);
    }
    tick(f, k, dt);
    let w = swallow::weapon(f, k);
    let r = f.rules.r;
    let beat = f.rules.beat;
    let ta1 = has(f, "TA1");
    let (bp, op) = (f.balls[k].p, f.balls[1 - k].p);
    let rel = geom::sub(op, bp);
    let sw = f.swallow.sw[k].clone().filter(|s| !s.done);
    let inhaling = sw.as_ref().is_some_and(|s| !s.caught && f.t < s.t_in);
    let holding = sw.as_ref().is_some_and(|s| s.caught);
    // the bell: it commits while it breathes in (TA1), and swings to where it will spit while its belly is full
    let (aim, rate) = if holding {
        (ang(spit_dir(f, k, false)), 5.0)
    } else if ta1 && inhaling {
        (dmath::atan2(rel[1], rel[0]), 1.1)
    } else {
        (dmath::atan2(rel[1], rel[0]), w.aim_rate)
    };
    let th = f.balls[k].th;
    let lim = rate * dt;
    let dth = geom::wrap(aim - th);
    f.balls[k].th = py::fmod_py(th + py::py_max(-lim, py::py_min(lim, dth)), 2.0 * dmath::PI);
    let th = f.balls[k].th;
    if let Some(cannon) = f.swallow.cannon[k].clone() {
        let rope = f.events[cannon.ev_i..]
            .iter()
            .find(|e| e.kind == "rope" && e.fields[0] == Value::Int(1 - k as i64))
            .map(|e| [float(&e.fields[3]), float(&e.fields[4])]);
        if let Some(at) = rope {
            f.damage(k, 1 - k, w.dmg_rope, "cannon", at, 0);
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
        if has(f, "TA3") {
            // belly full: every rope the tuba runs into rattles the enemy inside it
            let i0 = f.brain.tuba[k].ev_i.min(f.events.len());
            let hit = f.events[i0..]
                .iter()
                .find(|e| e.kind == "rope" && e.fields[0] == Value::Int(k as i64))
                .map(|e| [float(&e.fields[3]), float(&e.fields[4])]);
            f.brain.tuba[k].ev_i = f.events.len();
            if let Some(at) = hit
                && f.t - f.brain.tuba[k].t_wall_hit > 0.2
            {
                f.brain.tuba[k].t_wall_hit = f.t;
                // off this rope and across to the far one
                f.brain.tuba[k].run = unit([-at[0], -at[1] * 0.6]);
                f.damage(k, 1 - k, 2.0, "rattle", at, 0);
                fx_ring(f, k, at, 0.2, 1.1, 0.3, 4);
                f.ev("clang", k as i64, vec![fv(at[0]), fv(at[1])]);
            }
        }
    } else if f.t < s.t_in {
        let dist = geom::hypot(rel);
        let reach = f.balls[k].blade_len;
        let u = geom::div(rel, py::py_max(dist, 1e-6));
        let in_cone = !ta1 || geom::dot(u, dir(th)) >= CONE;
        let rolling = f.balls[1 - k].rolling && !f.rules.swallow_rollers.unwrap_or(false);
        if dist - 2.0 * r < reach && dist > 1e-6 && in_cone {
            let ov = f.balls[1 - k].v;
            let sp = geom::norm(ov);
            let v = geom::sub(ov, geom::scale(u, w.suck * dt));
            f.balls[1 - k].v = geom::scale(geom::div(v, geom::norm(v) + 1e-12), sp);
            if ta1 && !rolling {
                // the breath drags: harder the nearer the bell, and a still target comes too
                let near = 1.0 - clamp((dist - 2.0 * r) / reach, 0.0, 1.0);
                let drag = (DRAG.0 + DRAG.1 * near) * dt;
                let to = geom::sub(f.balls[1 - k].p, geom::scale(u, drag.min(dist)));
                f.balls[1 - k].p = to;
            }
        }
        // "TAX" is a test switch for the page's dummy clips: no catch in the first 16 beats, so every pah blows
        let no_catch = has(f, "TAX") && f.t - f.rules.t_fight < 16.0 * beat;
        if dist < 2.0 * r + w.catch && !rolling && !no_catch {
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
            } else if f.damage(k, 1 - k, w.dmg, "gulp", h, 0) {
                s.caught = true;
                let o = &mut f.balls[1 - k];
                o.held = true;
                o.p = bp;
                let b = &mut f.balls[k];
                b.blade_len = py::py_min(w.max_reach, b.blade_len + w.grow);
                let reach = b.blade_len;
                f.ev("gulp", k as i64, vec![fv(h[0]), fv(h[1]), fv(reach)]);
                if has(f, "TA3") {
                    // held for four more beats, and the pah waits for the beat
                    let beats = ((f.t - s.t0) / beat).ceil() + 4.0;
                    s.t_pah = s.t0 + beats * beat;
                    f.brain.tuba[k].ev_i = f.events.len();
                    f.brain.tuba[k].t_wall_hit = f64::NEG_INFINITY;
                    f.brain.tuba[k].run = if bp[0].abs() > bp[1].abs() {
                        [if bp[0] >= 0.0 { 1.0 } else { -1.0 }, 0.0]
                    } else {
                        [0.0, if bp[1] >= 0.0 { 1.0 } else { -1.0 }]
                    };
                }
            }
        }
    } else if ta1 && !s.caught && has(f, "TA2") && f.t - dt < s.t_in {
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
    f.swallow.sw[k] = Some(s.clone());
    if !s.caught {
        f.ev("pah", k as i64, vec![Value::Int(0), fv(th)]);
        if has(f, "TA5") {
            smoke_ring(f, k);
        } else if has(f, "TA2") {
            gust(f, k);
        }
        return;
    }
    let d = spit_dir(f, k, true);
    let a = ang(d);
    let lim = f.rules.a - r - 1e-3;
    let out = geom::add(bp, geom::scale(d, 2.0 * r + 0.02));
    let v_shared = f.rules.v;
    let o = &mut f.balls[1 - k];
    o.p = [geom::np_clip(out[0], -lim, lim), geom::np_clip(out[1], -lim, lim)];
    o.v = geom::scale(d, v_shared);
    o.boost = py::py_max(o.boost, if ta1 { 3.0 } else { w.spit_boost });
    o.held = false;
    let at = o.p;
    f.ev("pah", k as i64, vec![Value::Int(1), fv(a)]);
    f.damage(k, 1 - k, w.dmg_spit, "spit", at, 0);
    f.swallow.cannon[k] = Some(Cannon {
        t_end: f.t + if ta1 { 1.3 } else { w.spit_t },
        ev_i: f.events.len(),
    });
    if ta1 {
        // the recoil: the tuba is kicked back the other way
        f.balls[k].v = geom::scale(d, -v_shared);
    }
    f.brain.tuba[k].guard = f.t + 2.0 * beat;
}

/// `TX2`, the heavyweight: a knock that is not a heavy one does not move it (it shrugs it off, and keeps its
/// feet), a heavy one moves it half as far; it shoulders an enemy it walks into toward the ropes; and its steps
/// land on the half beat.
fn heavy(f: &mut Fight, k: usize) {
    let (t, r, beat) = (f.t, f.rules.r, f.rules.beat);
    let o = 1 - k;
    let me = f.balls[k].p;
    let mut lab = f.brain.tuba[k].clone();
    let boost = f.balls[k].boost;
    if boost > lab.heavy_boost + 1e-9 {
        // a new knock
        if boost < 1.5 {
            f.balls[k].boost = 0.0;
            if boost >= 0.7 && t > lab.t_shrug + beat {
                lab.t_shrug = t;
                f.ev("shrug", k as i64, vec![fv(me[0]), fv(me[1])]);
            }
        } else {
            f.balls[k].boost = boost * 0.5;
        }
    }
    lab.heavy_boost = f.balls[k].boost;
    let free = lab.oompah.is_none() && lab.hop.is_none() && t >= lab.winded;
    let sw = f.swallow.sw[k].as_ref().filter(|s| !s.done);
    let breathing = sw.is_some_and(|s| s.caught || t < s.t_in);
    let rel = geom::sub(f.balls[o].p, me);
    let d = geom::norm(rel);
    let walking = geom::norm(f.balls[k].v) * f.brain.minds[k].pace > 0.6;
    if free && !breathing && walking && d < 2.0 * r + 0.1 && !f.balls[o].held && t > lab.t_shove + beat {
        // the shoulder: whatever it walks into goes toward the ropes
        lab.t_shove = t;
        let mid = geom::add(me, geom::scale(rel, 0.5));
        if f.balls[o].shield <= 0.0 && f.damage(k, o, 1.0, "shove", mid, 0) {
            f.knock(o, rel, 1.5);
            f.ev("barge", k as i64, vec![fv(mid[0]), fv(mid[1])]);
        }
    }
    let half = (t / (0.5 * beat)).floor() as i64;
    if half != lab.foot {
        lab.foot = half;
        if free && walking {
            f.ev("fx_step", k as i64, vec![fv(me[0]), fv(me[1]), Value::Int(half & 1)]);
        }
    }
    f.brain.tuba[k] = lab;
}

/// Where the tuba spits what it holds: into the nearest rope (the bouncer), straight across the ring (TA1), or
/// today's way (toward the middle, with its random scatter when `draw` is set).
fn spit_dir(f: &mut Fight, k: usize, draw: bool) -> V2 {
    let bp = f.balls[k].p;
    let th = f.balls[k].th;
    if has(f, "TS2") {
        // the nearest rope
        let (ax, _) = if bp[0].abs() > bp[1].abs() { (0, 1) } else { (1, 0) };
        let mut d = [0.0, 0.0];
        d[ax] = if bp[ax] >= 0.0 { 1.0 } else { -1.0 };
        return d;
    }
    let to_open = if geom::hypot(bp) > 0.3 {
        [-bp[0], -bp[1]]
    } else {
        dir(th)
    };
    if has(f, "TA1") {
        return unit(to_open);
    }
    let w = swallow::weapon(f, k);
    let jit = if draw { f.rng.uniform(-1.0, 1.0) * w.jitter } else { 0.0 };
    dir(ang(to_open) + geom::radians(jit))
}

/// TA1: the cosine of the breath's half-angle (40 degrees to either side of the bell).
const CONE: f64 = 0.766;
/// TA1: how fast the breath drags, at its far end and what the bell's mouth adds.
const DRAG: (f64, f64) = (0.7, 1.5);
/// How far a gust reaches past the bell.
const GUST_REACH: f64 = 2.6;

/// `TA2`: the pah that caught nothing blows. An enemy in front of the bell is thrown back, and a rope it hits
/// while it flies is a cannonball.
fn gust(f: &mut Fight, k: usize) {
    let r = f.rules.r;
    let (bp, th) = (f.balls[k].p, f.balls[k].th);
    let m = mouth(f, k);
    let half = geom::radians(42.0);
    f.ev(
        "fx_arc",
        k as i64,
        vec![
            fv(m[0]),
            fv(m[1]),
            fv(th),
            fv(half),
            fv(0.2),
            fv(GUST_REACH + r),
            fv(0.32),
            Value::Int(0),
        ],
    );
    f.ev("gust", k as i64, vec![fv(th)]);
    let rel = geom::sub(f.balls[1 - k].p, bp);
    let dist = geom::norm(rel);
    let u = unit(rel);
    if dist - 2.0 * r < GUST_REACH && geom::dot(u, dir(th)) >= dmath::cos(half) && !f.balls[1 - k].held {
        let at = f.balls[1 - k].p;
        if f.damage(k, 1 - k, 2.0, "gust", at, 0) {
            f.knock(1 - k, u, 2.0);
            f.swallow.cannon[k] = Some(Cannon {
                t_end: f.t + 1.0,
                ev_i: f.events.len(),
            });
        }
    }
}

/// `TA5`: the pah that caught nothing blows a smoke ring: slow, growing, and it knocks back what it reaches.
fn smoke_ring(f: &mut Fight, k: usize) {
    let m = mouth(f, k);
    let o = 1 - k;
    let speed = 2.3;
    let far = geom::norm(geom::sub(f.balls[o].p, m));
    let to = geom::add(f.balls[o].p, lead(f, m, o, (far / speed).min(1.0)));
    let d = unit(geom::sub(to, m));
    let secs = 2.6;
    shoot(f, k, m, geom::scale(d, speed), secs, 0.3, 1.0, 3.0, 1.6, "ring", 0, 0);
    f.ev("puff", k as i64, vec![fv(ang(d))]);
    let lane = Shape::Line {
        p0: m,
        u: d,
        len: speed * secs,
        half: 0.8,
    };
    tells::publish(f, k, lane, f.t + far / speed);
}

#[allow(clippy::too_many_arguments)]
fn shoot(
    f: &mut Fight,
    k: usize,
    p: V2,
    v: V2,
    life: f64,
    r0: f64,
    r1: f64,
    dmg: f64,
    knock: f64,
    kind: &'static str,
    bounces: u8,
    style: i64,
) {
    let id = f.brain.tuba[k].next_id;
    f.brain.tuba[k].next_id += 1;
    let t0 = f.t;
    f.brain.tuba[k].shots.push(Shot {
        id,
        p,
        v,
        t0,
        life,
        r0,
        r1,
        dmg,
        knock,
        kind,
        bounces,
        style,
    });
    shot_event(f, k, id, p, v, r0, r1, life, style);
}

#[allow(clippy::too_many_arguments)]
fn shot_event(f: &mut Fight, k: usize, id: i64, p: V2, v: V2, r0: f64, r1: f64, secs: f64, style: i64) {
    let data = vec![
        Value::Int(id),
        fv(p[0]),
        fv(p[1]),
        fv(v[0]),
        fv(v[1]),
        fv(r0),
        fv(r1),
        fv(secs),
        Value::Int(style),
    ];
    f.ev("fx_shot", k as i64, data);
}

/// Everything the try-outs do in a step besides the swallow.
fn tick(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let r = f.rules.r;
    let beat = f.rules.beat;
    let t = f.t;
    let mut lab = std::mem::take(&mut f.brain.tuba[k]);
    // ---- flying things
    let lim = f.rules.a - 0.15;
    let mut shots = std::mem::take(&mut lab.shots);
    shots.retain_mut(|s| {
        s.p = geom::add(s.p, geom::scale(s.v, dt));
        let u = clamp((t - s.t0) / s.life, 0.0, 1.0);
        let rad = s.r0 + (s.r1 - s.r0) * u;
        let mut gone = u >= 1.0;
        for ax in 0..2 {
            if s.p[ax].abs() > lim {
                if s.bounces > 0 {
                    s.bounces -= 1;
                    s.p[ax] = lim.copysign(s.p[ax]);
                    s.v[ax] = -s.v[ax];
                    let left = (s.t0 + s.life - t).max(0.05);
                    f.ev(
                        "fx_stop",
                        k as i64,
                        vec![Value::Int(s.id), fv(s.p[0]), fv(s.p[1]), Value::Int(0)],
                    );
                    shot_event(f, k, s.id, s.p, s.v, rad, s.r1, left, s.style);
                    s.r0 = rad;
                    s.t0 = t;
                    s.life = left;
                } else {
                    gone = true;
                }
            }
        }
        let rel = geom::sub(f.balls[o].p, s.p);
        if !gone && geom::norm(rel) < rad + r && !f.balls[o].held {
            let at = f.balls[o].p;
            if f.balls[o].shield > 0.0 {
                let data = vec![
                    Value::Int(k as i64),
                    fv(at[0]),
                    fv(at[1]),
                    Value::Str(s.kind.to_string()),
                ];
                f.ev("block", o as i64, data);
            } else if f.damage(k, o, s.dmg, s.kind, at, 0) {
                f.knock(o, unit(s.v), s.knock);
                if s.kind == "ring" {
                    f.swallow.cannon[k] = Some(Cannon {
                        t_end: t + 1.0,
                        ev_i: f.events.len(),
                    });
                }
            }
            f.ev(
                "fx_stop",
                k as i64,
                vec![Value::Int(s.id), fv(s.p[0]), fv(s.p[1]), Value::Int(1)],
            );
            return false;
        }
        if gone {
            f.ev(
                "fx_stop",
                k as i64,
                vec![Value::Int(s.id), fv(s.p[0]), fv(s.p[1]), Value::Int(0)],
            );
        }
        !gone
    });
    lab.shots = shots;
    // ---- bass waves on their way out
    for w in &mut lab.waves {
        let front = (t - w.t0) * w.speed;
        if w.hit || front > w.range {
            continue;
        }
        let rel = geom::sub(f.balls[o].p, w.o);
        let dist = geom::norm(rel);
        if dist - r <= front && dist + r >= front - w.speed * dt * 2.0 - 0.3 {
            let off = geom::wrap(ang(rel) - w.ang).abs();
            if off <= w.half + 0.12 && !f.balls[o].held {
                w.hit = true;
                let at = f.balls[o].p;
                if f.balls[o].shield > 0.0 {
                    let data = vec![
                        Value::Int(k as i64),
                        fv(at[0]),
                        fv(at[1]),
                        Value::Str("bass".to_string()),
                    ];
                    f.ev("block", o as i64, data);
                } else if f.damage(k, o, w.dmg, "bass", at, 0) {
                    f.knock(o, unit(rel), w.knock);
                }
            }
        }
    }
    lab.waves.retain(|w| (t - w.t0) * w.speed <= w.range + 1.0);
    // ---- TU2: the three waves, one a beat, each along the bell's aim
    if lab.waves_left > 0 && t + 1e-9 >= lab.t_wave {
        let th = f.balls[k].th;
        let m = mouth(f, k);
        let half = geom::radians(34.0);
        let (speed, range) = (7.5, 5.2);
        lab.waves.push(Wave {
            o: m,
            ang: th,
            half,
            t0: t,
            speed,
            range,
            dmg: 4.0,
            knock: 1.5,
            hit: false,
        });
        let data = vec![
            fv(m[0]),
            fv(m[1]),
            fv(th),
            fv(half),
            fv(0.25),
            fv(range),
            fv(range / speed),
            Value::Int(1),
        ];
        f.ev("fx_arc", k as i64, data);
        f.ev("bass_wave", k as i64, vec![Value::Int(3 - lab.waves_left), fv(th)]);
        lab.waves_left -= 1;
        lab.t_wave += beat;
        if lab.waves_left > 0 {
            let lane = Shape::Line {
                p0: m,
                u: dir(th),
                len: range,
                half: 1.0,
            };
            f.brain.tells.push(tells::Tell {
                who: k,
                shape: lane,
                t0: t,
                t_hit: lab.t_wave + 0.3,
            });
        }
    }
    // ---- TU1: the spot pulls until it lands
    if let Some((c, t_land)) = lab.pull {
        if t >= t_land {
            lab.pull = None;
        } else {
            let rel = geom::sub(f.balls[o].p, c);
            let d = geom::norm(rel);
            if d < 2.1 && d > 0.05 && !f.balls[o].held {
                let pull = (2.9 * dt).min(d);
                f.balls[o].p = geom::sub(f.balls[o].p, geom::scale(unit(rel), pull));
            }
        }
    }
    // ---- hops (TO2's stomps and TU3's belly flop)
    if let Some(mut h) = lab.hop.take() {
        let mut keep = true;
        if t >= h.t_up {
            if !h.up {
                h.up = true;
                f.balls[k].held = true;
                if !h.flop {
                    // a stomp: onto where the enemy will be when it comes down
                    let me = f.balls[k].p;
                    let to = geom::add(f.balls[o].p, lead(f, me, o, h.t_land - t));
                    let mut d = geom::sub(to, me);
                    let far = geom::norm(d);
                    if far > 2.8 {
                        d = geom::scale(d, 2.8 / far);
                    }
                    let lim = f.rules.a - r - 1e-3;
                    let p1 = geom::add(me, d);
                    h.p0 = me;
                    h.p1 = [clamp(p1[0], -lim, lim), clamp(p1[1], -lim, lim)];
                    tells::publish(f, k, Shape::Circle { c: h.p1, r: h.r }, h.t_land);
                    fx_ring(f, k, h.p1, h.r, h.r, h.t_land - t, 1);
                }
                let data = vec![
                    fv(h.t_land - h.t_up),
                    fv(if h.flop { 2.3 } else { 1.2 }),
                    Value::Int(i64::from(h.flop)),
                    fv(h.p1[0]),
                    fv(h.p1[1]),
                    fv(h.r),
                ];
                f.ev("fx_hop", k as i64, data);
            }
            let u = clamp((t - h.t_up) / (h.t_land - h.t_up), 0.0, 1.0);
            if h.flop {
                // the shadow chases the enemy (slower than a run) and stops for the last half beat
                if t < h.t_land - 0.5 * beat {
                    let to = geom::sub(f.balls[o].p, h.p1);
                    let d = geom::norm(to);
                    let go = (2.1 * dt).min(d);
                    h.p1 = geom::add(h.p1, geom::scale(unit(to), go));
                    let lim = f.rules.a - r - 1e-3;
                    h.p1 = [clamp(h.p1[0], -lim, lim), clamp(h.p1[1], -lim, lim)];
                } else if t - dt < h.t_land - 0.5 * beat {
                    tells::publish(f, k, Shape::Circle { c: h.p1, r: h.r }, h.t_land);
                    fx_ring(f, k, h.p1, h.r, h.r, h.t_land - t, 1);
                }
                f.balls[k].p = h.p1;
            } else {
                let e = u * u * (3.0 - 2.0 * u);
                f.balls[k].p = geom::add(h.p0, geom::scale(geom::sub(h.p1, h.p0), e));
            }
            if t + 1e-9 >= h.t_land {
                f.balls[k].p = h.p1;
                f.balls[k].held = false;
                let rel = geom::sub(f.balls[o].p, h.p1);
                let d = geom::norm(rel);
                let inside = d < h.r + r * 0.6 && !f.balls[o].held;
                let data = vec![fv(h.p1[0]), fv(h.p1[1]), fv(h.r), Value::Int(i64::from(inside))];
                f.ev(if h.flop { "flop" } else { "stomp" }, k as i64, data);
                fx_ring(f, k, h.p1, 0.5, h.r + r * 0.6, 0.38, 0);
                if inside {
                    let at = f.balls[o].p;
                    let how = if h.flop { "flop" } else { "stomp" };
                    if f.damage(k, o, h.dmg, how, at, 0) {
                        let away = if d > 1e-3 { rel } else { f.balls[o].v };
                        f.knock(o, away, h.knock);
                    }
                }
                if h.flop {
                    lab.winded = t + 2.0 * beat;
                }
                keep = false;
            }
        }
        if keep {
            lab.hop = Some(h);
        }
    }
    // ---- OOMPAH
    if let Some(mut q) = lab.oompah.take() {
        let cyc = (t - q.t0) / beat;
        let mut keep = t < q.t_end || lab.hop.is_some();
        match q.code {
            // TO1 rampage: a charge every two beats (wind up 0.75, dash up to 1)
            1 => {
                let n = (cyc / 2.0).floor() as i64;
                let ph = cyc - 2.0 * n as f64;
                if n >= q.n && t < q.t_end - 0.9 * beat {
                    q.n = n + 1;
                    q.dashing = false;
                    q.spent = false;
                    f.ev("tell", k as i64, vec![fv(0.75 * beat)]);
                }
                if !q.dashing && !q.spent && ph >= 0.75 && q.n > 0 {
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
                        } else if f.damage(k, o, 3.0, "ram", mid, 0) {
                            f.knock(o, geom::add(q.dir, unit(rel)), 1.9);
                            f.ev("barge", k as i64, vec![fv(mid[0]), fv(mid[1])]);
                        }
                        q.dashing = false;
                        q.spent = true;
                    } else if ph >= 1.8 || ph < 0.75 {
                        q.dashing = false;
                        q.spent = true;
                    }
                }
            }
            // TO2 stomp: four hops, one every two beats, each onto where the enemy will be
            2 => {
                let n = (cyc / 2.0).floor() as i64;
                if n >= q.n && q.n < 4 && lab.hop.is_none() {
                    q.n = n + 1;
                    let me = f.balls[k].p;
                    let t_up = t + 0.5 * beat;
                    let t_land = t + 1.25 * beat;
                    lab.hop = Some(Hop {
                        t_up,
                        t_land,
                        p0: me,
                        p1: me,
                        r: 1.3,
                        dmg: 3.5,
                        knock: 1.5,
                        flop: false,
                        up: false,
                    });
                }
                if q.n >= 4 && lab.hop.is_none() {
                    keep = false;
                }
            }
            // TO3 bass line: a fat note a beat, each bounces off one rope
            _ => {
                let n = cyc.floor() as i64;
                if n >= q.n && q.n < 8 {
                    q.n = n + 1;
                    let m = mouth(f, k);
                    let speed = 4.4;
                    let far = geom::norm(geom::sub(f.balls[o].p, m));
                    let to = geom::add(f.balls[o].p, lead(f, m, o, (far / speed).min(0.8)));
                    let d = unit(geom::sub(to, m));
                    lab.shots = std::mem::take(&mut lab.shots);
                    f.brain.tuba[k].next_id = lab.next_id;
                    f.brain.tuba[k].shots.clear();
                    shoot(f, k, m, geom::scale(d, speed), 2.2, 0.3, 0.3, 1.6, 0.7, "note", 1, 1);
                    lab.next_id = f.brain.tuba[k].next_id;
                    lab.shots.append(&mut f.brain.tuba[k].shots);
                    f.ev("bass_note", k as i64, vec![Value::Int(q.n - 1), fv(ang(d))]);
                }
            }
        }
        if keep {
            lab.oompah = Some(q);
        }
    }
    // ---- TB1: the wall hits back
    if t < lab.wall {
        let rel = geom::sub(f.balls[o].p, f.balls[k].p);
        let d = geom::norm(rel);
        if d < 2.0 * r + 0.14 && t - lab.t_wall_hit > 0.8 && !f.balls[o].held {
            lab.t_wall_hit = t;
            let mid = geom::add(f.balls[k].p, geom::scale(rel, 0.5));
            if f.damage(k, o, 3.0, "wall", mid, 0) {
                f.knock(o, rel, 1.9);
                f.ev("barge", k as i64, vec![fv(mid[0]), fv(mid[1])]);
                f.ev("clang", k as i64, vec![fv(mid[0]), fv(mid[1])]);
            }
        }
        // what it blocks, it answers
        let i0 = lab.ev_i.min(f.events.len());
        let blocked = f.events[i0..]
            .iter()
            .any(|e| e.kind == "block" && e.fields[0] == Value::Int(k as i64));
        lab.ev_i = f.events.len();
        if blocked && t - lab.t_wall_hit > 0.35 {
            lab.t_wall_hit = t;
            let c = f.balls[k].p;
            fx_ring(f, k, c, r, 2.3, 0.3, 4);
            f.ev("clang", k as i64, vec![fv(c[0]), fv(c[1])]);
            if d < 2.0 * r + 1.5 && !f.balls[o].held {
                let at = f.balls[o].p;
                if f.damage(k, o, 2.0, "clang", at, 0) {
                    f.knock(o, rel, 1.5);
                }
            }
        }
    }
    if let Some((deadline, secs)) = lab.pen_wait
        && (t >= deadline || (!f.balls[o].held && f.balls[o].boost < 0.4))
    {
        lab.pen_wait = None;
        let lim = f.rules.a - r - PEN_R;
        let c = f.balls[o].p;
        let c = [clamp(c[0], -lim, lim), clamp(c[1], -lim, lim)];
        let half = geom::radians(38.0);
        lab.pen = Some(Pen {
            c,
            r: PEN_R,
            t0: t,
            half,
            t_end: t + secs,
            t_hit: f64::NEG_INFINITY,
        });
        let data = vec![fv(c[0]), fv(c[1]), fv(PEN_R + r), fv(0.0), fv(half), fv(secs)];
        f.ev("fx_pen", k as i64, data);
        f.ev("clang", k as i64, vec![fv(c[0]), fv(c[1])]);
    }
    // ---- TB2: the brass pen holds the enemy in, but for the gap on the tuba's side
    if let Some(mut pen) = lab.pen.take() {
        let rel = geom::sub(f.balls[o].p, pen.c);
        let d = geom::norm(rel);
        // the plates on the tuba's side drop while it breathes in: the breath is the only way out
        let door = ang(geom::sub(f.balls[k].p, pen.c));
        let breath = f.swallow.sw[k]
            .as_ref()
            .is_some_and(|s| !s.done && !s.caught && t < s.t_in && s.t0 >= pen.t0);
        let in_gap = breath && geom::wrap(ang(rel) - door).abs() < pen.half;
        let mut keep = t < pen.t_end;
        if d > pen.r + 0.45 {
            // it is out (through the gap, or thrown): the pen falls
            keep = false;
        } else if d > pen.r && !in_gap && !f.balls[o].held {
            let n = unit(rel);
            f.balls[o].p = geom::add(pen.c, geom::scale(n, pen.r));
            let v = f.balls[o].v;
            let out = geom::dot(v, n);
            if out > 0.0 {
                f.balls[o].v = geom::sub(v, geom::scale(n, 2.0 * out));
            }
            if t - pen.t_hit > 0.45 {
                pen.t_hit = t;
                let at = geom::add(pen.c, geom::scale(n, pen.r + r));
                f.damage(k, o, 1.0, "pen", at, 0);
                f.ev("clang", k as i64, vec![fv(at[0]), fv(at[1])]);
            }
        }
        if keep {
            lab.pen = Some(pen);
        } else {
            f.ev("fx_pen_end", k as i64, vec![]);
        }
    }
    f.brain.tuba[k] = lab;
}

/// A special move of a TUBA with try-outs. `true`: a try-out took it; `false`: it goes as it always has.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let beat = f.rules.beat;
    let t = f.t;
    let r = f.rules.r;
    let o = 1 - k;
    match ab.kind {
        AbilityKind::Haste => {
            let code = if has(f, "TO1") {
                1
            } else if has(f, "TO2") {
                2
            } else if has(f, "TO3") {
                3
            } else {
                return false;
            };
            if f.brain.tuba[k].oompah.is_some() {
                // one at a time
                return true;
            }
            // its own oom-pah is cut short: the body has other things to do
            if f.swallow.sw[k].as_ref().is_some_and(|s| !s.done && !s.caught) {
                f.swallow.sw[k] = None;
            }
            f.brain.tuba[k].oompah = Some(Oompah {
                code,
                t0: t,
                t_end: t + 8.0 * beat,
                n: 0,
                dir: [1.0, 0.0],
                dashing: false,
                spent: false,
            });
            true
        }
        AbilityKind::Shield => {
            if has(f, "TB1") {
                abilities::shield::start(f, k, ab);
                let n = f.events.len();
                let dur = abilities::ab_dur(f, ab);
                let lab = &mut f.brain.tuba[k];
                lab.wall = t + dur;
                lab.ev_i = n;
                true
            } else if has(f, "TB2") {
                let secs = abilities::ab_dur(f, ab);
                // a flying or swallowed enemy is penned where it comes to rest
                f.brain.tuba[k].pen_wait = Some((t + 4.0 * beat, secs));
                true
            } else {
                false
            }
        }
        AbilityKind::Slam => {
            if has(f, "TU1") {
                // the note needs all its breath: no oom-pah while it builds
                if f.swallow.sw[k].as_ref().is_some_and(|s| !s.done && !s.caught) {
                    f.swallow.sw[k] = None;
                }
                abilities::slam::fire(f, k, ab);
                // on the enemy itself (the pull holds it there), or in front of the bell while it is inside
                let at = if f.balls[o].held {
                    geom::add(f.balls[k].p, geom::scale(spit_dir(f, k, false), 2.0))
                } else {
                    f.balls[o].p
                };
                let lim = f.rules.a - r;
                if let Some(s) = f.slams.last_mut() {
                    s.c = [clamp(at[0], -lim, lim), clamp(at[1], -lim, lim)];
                    let (c, t_slam) = (s.c, s.t_slam);
                    f.brain.tuba[k].pull = Some((c, t_slam));
                    fx_ring(f, k, c, 2.3, 0.3, t_slam - t, 2);
                    tells::publish(f, k, Shape::Circle { c, r: 1.5 }, t_slam);
                }
                true
            } else if has(f, "TU2") {
                if f.swallow.sw[k].as_ref().is_some_and(|s| !s.done && !s.caught) {
                    f.swallow.sw[k] = None;
                }
                let lab = &mut f.brain.tuba[k];
                lab.waves_left = 3;
                lab.t_wave = t + beat;
                f.ev("tell", k as i64, vec![fv(beat)]);
                let lane = Shape::Line {
                    p0: f.balls[k].p,
                    u: dir(f.balls[k].th),
                    len: 5.2,
                    half: 1.0,
                };
                tells::publish(f, k, lane, t + beat + 0.3);
                true
            } else if has(f, "TU3") {
                if f.swallow.sw[k].as_ref().is_some_and(|s| !s.done && !s.caught) {
                    f.swallow.sw[k] = None;
                }
                let me = f.balls[k].p;
                f.brain.tuba[k].hop = Some(Hop {
                    t_up: t + 0.5 * beat,
                    t_land: t + 3.0 * beat,
                    p0: me,
                    p1: me,
                    r: 1.5,
                    dmg: 11.0,
                    knock: 1.8,
                    flop: true,
                    up: false,
                });
                f.ev("tell", k as i64, vec![fv(0.5 * beat)]);
                true
            } else {
                false
            }
        }
        _ => false,
    }
}

/// The pen's radius for the enemy's centre.
const PEN_R: f64 = 0.75;

fn stand(v: &View, pace: f64) -> Want {
    Want {
        dir: v.u,
        pace,
        turn: 720.0,
        accel: 30.0,
        ropes: true,
    }
}

fn go(to: V2, pace: f64, ropes: bool) -> Want {
    Want {
        dir: unit(to),
        pace,
        turn: 900.0,
        accel: 30.0,
        ropes,
    }
}

/// What a TUBA with try-outs wants for this step, when a try-out has a say (`None`: its starter's footwork).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let t = f.t;
    let r = f.rules.r;
    let lab = f.brain.tuba[k].clone();
    // in the air, crouched for the jump, or winded after it
    if lab.hop.is_some() || t < lab.winded {
        return Some(stand(v, 0.0));
    }
    if let Some(q) = &lab.oompah {
        if q.code == 1 {
            return Some(if q.dashing {
                Want {
                    dir: q.dir,
                    pace: 3.6,
                    turn: 150.0,
                    accel: 60.0,
                    ropes: false,
                }
            } else {
                stand(v, 0.2)
            });
        }
        if q.code == 2 {
            return Some(stand(v, 0.0));
        }
    }
    let sw = f.swallow.sw[k].clone().filter(|s| !s.done);
    let holding = sw.as_ref().is_some_and(|s| s.caught);
    let inhaling = sw.as_ref().is_some_and(|s| !s.caught && t < s.t_in);
    if holding && has(f, "TA3") {
        // belly full: career from rope to rope
        return Some(Want {
            dir: lab.run,
            pace: 2.6,
            turn: 1400.0,
            accel: 40.0,
            ropes: false,
        });
    }
    if holding && has(f, "TS2") {
        // the bouncer carries what it holds to the nearest rope
        let me = v.me;
        let d = if me[0].abs() > me[1].abs() {
            [me[0].signum(), 0.0]
        } else {
            [0.0, me[1].signum()]
        };
        return Some(go(d, 1.7, true));
    }
    if t < lab.wall {
        // the wall walks them down
        return Some(blocks::approach(v, 0.0, 1.7));
    }
    if let Some(pen) = &lab.pen {
        // stand off the pen, bell to it
        let from = unit(geom::sub(v.me, pen.c));
        let at = geom::add(pen.c, geom::scale(from, pen.r + 2.0 * r + 0.45));
        let to = geom::sub(at, v.me);
        let d = geom::norm(to);
        return Some(if d > 0.15 {
            go(to, (d * 2.5).min(1.6), true)
        } else {
            stand(v, 0.0)
        });
    }
    if inhaling && t < lab.hoover && v.dist > 2.0 * r + 0.5 {
        // its own breath drags it across the floor
        return Some(go(v.u, 2.7, true));
    }
    let ta1 = has(f, "TA1");
    let (t_in_beats, every) = (if ta1 { 2.0 } else { 1.0 }, 4.0);
    let ph = {
        let c = v.cyc - every * (v.cyc / every).floor();
        if c < 0.0 { c + every } else { c }
    };
    if has(f, "TS3") {
        // the march: a lurch on two and four, planted on one and three
        let b = ph.floor() as i64;
        let fr = ph - ph.floor();
        if b % 2 == 1 && fr < 0.55 {
            let n = v.cyc.floor() as i64;
            if f.brain.tuba[k].march != n {
                f.brain.tuba[k].march = n;
                let at = v.me;
                fx_ring(f, k, at, 0.3, 0.9, 0.25, 3);
            }
            let tgt = geom::add(v.foe, geom::scale(v.foe_v, 0.2));
            return Some(go(geom::sub(tgt, v.me), 3.0, true));
        }
        return Some(stand(v, 0.0));
    }
    let reach = f.balls[k].blade_len;
    if has(f, "TS1") {
        // the vacuum cleaner breathes with its feet: in before the oom, planted while it sucks, out after the pah
        let w = if holding {
            go(
                geom::scale(v.me, -1.0),
                if geom::norm(v.me) > 0.4 { 0.9 } else { 0.0 },
                true,
            )
        } else if inhaling {
            blocks::approach(v, 2.0 * r + 0.1, 0.45)
        } else if ph >= every - 1.4 || ph < 0.05 {
            blocks::approach(v, 2.0 * r + reach * 0.45, 1.7)
        } else if ph < t_in_beats + 1.0 {
            // the pah is still to come
            stand(v, 0.15)
        } else {
            blocks::back_off(v, 2.0 * r + reach + 0.4)
        };
        return Some(if inhaling || holding {
            w
        } else {
            blocks::dodge(f, k, v, w)
        });
    }
    if has(f, "TS2") {
        // the bouncer: between the enemy and the middle, walking it to the ropes
        let w = if t < lab.guard {
            let to = geom::scale(v.me, -1.0);
            go(to, if geom::norm(to) > 0.3 { 1.3 } else { 0.0 }, true)
        } else {
            blocks::herd(v, 2.0 * r + 0.15, if has(f, "TX2") { 1.3 } else { 1.7 })
        };
        // the heavyweight does not step aside for anything
        return Some(if has(f, "TX2") { w } else { blocks::dodge(f, k, v, w) });
    }
    None
}

/// A float field of an event.
fn float(v: &Value) -> f64 {
    match v {
        Value::Float(x) => *x,
        other => panic!("a rope event's position is a float, not {other:?}"),
    }
}
