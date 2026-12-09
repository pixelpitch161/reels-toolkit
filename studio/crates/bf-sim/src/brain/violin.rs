//! VIOLIN's rework try-outs, round 1: six new standard attacks, each with its own way of moving. A VIOLIN in a form
//! past its merged one, in a fight whose `lab` rule names one of these codes, fights with that idea in place of its
//! spinning bow, and its specials are off. Nothing here is the VIOLIN's form 2 yet.
//!
//! - `BA1` the ring is the violin: it bows a rope like a string, and the note peels off it as a wave across the ring.
//! - `BA2` marionette: it ties a string to the enemy, saws on it, swings them round and slings them at a rope.
//! - `BA3` shatter the glass: a held note that the enemy rings with, until it shatters.
//! - `BA4` the longbow: the bow drawn like an archer's, an arrow that carries the enemy into the ropes.
//! - `BA5` the skipping bow: the bow thrown spinning, skipping over the floor four times, and back.
//! - `BA6` the fencer: en garde, advance and retreat on the beat, lunge, parry and riposte.
//!
//! Every move the picture and the sound need is an event; `vl_pose` (30 a second) says where the bow is.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, lead, perp, unit};
use crate::abilities::flick;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Damage, in points of 100 (a fight of 1000 shows ten times these).
const DMG_STRING: f64 = 1.4;
const DMG_WAVE: f64 = 7.0;
const DMG_WAVE_ROPE: f64 = 3.0;
const DMG_SAW: f64 = 0.55;
const DMG_YANK: f64 = 5.0;
const DMG_YANK_ROPE: f64 = 4.0;
const DMG_TONE: f64 = 0.3;
const DMG_SHATTER: f64 = 9.0;
const DMG_ARROW: f64 = 6.0;
const DMG_ARROW_ROPE: f64 = 3.5;
const DMG_SKIP: f64 = 3.2;
const DMG_RETURN: f64 = 3.0;
const DMG_LUNGE: f64 = 5.6;
/// The crushing wave (`BS3`): every sixteenth while it carries the enemy, and the slam at the far rope.
const DMG_CARRY: f64 = 0.7;
const DMG_SLAM: f64 = 8.0;

/// BA1: how fast the wave crosses, how long a stroke is (units), how far off the rope the string bites.
pub const WAVE_SPEED: f64 = 5.0;
pub const STROKE_LEN: f64 = 3.0;
const STRING_BITE: f64 = 0.3;
/// BA2: the string's speed and reach, and how long it holds.
const STRING_SPEED: f64 = 11.0;
const STRING_REACH: f64 = 4.6;
/// BA3: how fast the note turns, how far it carries, and how much ringing shatters.
const BEAM_TURN: f64 = 80.0;
pub const BEAM_LEN: f64 = 4.8;
pub const SHATTER_AT: f64 = 14.0;
/// BA4: the arrow's speed.
const ARROW_SPEED: f64 = 15.0;
/// BA5: how far the bow goes, and how wide a skip strikes.
const SKIP_REACH: f64 = 4.3;
pub const SKIP_R: f64 = 0.55;
/// BA6: the lunge's reach (from the Violin's centre) and half-width.
pub const LUNGE_REACH: f64 = 2.9;
pub const LUNGE_HALF: f64 = 0.36;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Stroke {
    ax: usize,
    side: f64,
    s0: f64,
    s1: f64,
    t0: f64,
    t1: f64,
    going: bool,
}

/// A wave crossing the ring from rope `ax`/`side`. `style`: 0 the bowed note, 1 a tremolo ripple, 2 one of the four
/// that close on the middle, 3 the crushing wave that carries the enemy to the far rope.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wave {
    ax: usize,
    side: f64,
    lo: f64,
    hi: f64,
    t0: f64,
    hit: bool,
    speed: f64,
    dmg: f64,
    style: i64,
    carry: bool,
}

#[derive(Clone, Copy, Debug)]
struct Shot {
    p: V2,
    th: f64,
    gone: f64,
}

#[derive(Clone, Copy, Debug)]
struct Arrow {
    id: i64,
    p: V2,
    th: f64,
}

#[derive(Clone, Copy, Debug)]
struct Throw {
    from: V2,
    to: V2,
    t0: f64,
    out: f64,
    back: f64,
    hits: u8,
    back_hit: bool,
    side: f64,
}

/// One VIOLIN's try-out state.
#[derive(Clone, Debug, Default)]
pub struct Lab {
    k16: i64,
    t_fx: f64,
    pub(super) next: f64,
    /// Where the bow points.
    pub(super) th: f64,
    next_id: i64,
    // BA1
    pub(super) stroke: Option<Stroke>,
    pub(super) goal: Option<(usize, f64, f64)>,
    t_goal: f64,
    waves: Vec<Wave>,
    // BA2
    aim: Option<f64>,
    aimed: bool,
    shot: Option<Shot>,
    tie: Option<f64>,
    tie_len: f64,
    // BA3
    res: f64,
    rest_until: f64,
    beam_in: bool,
    // BA4
    draw: Option<(f64, f64, bool)>,
    arrow: Option<Arrow>,
    // BA5
    throw: Option<Throw>,
    // BA6
    prep: Option<(f64, bool)>,
    lunge: Option<(f64, V2, f64, bool)>,
    riposte: bool,
}

impl Lab {
    fn id(&mut self) -> i64 {
        self.next_id += 1;
        self.next_id
    }
}

pub(super) fn fv(x: f64) -> Value {
    Value::Float(x)
}

pub(super) fn iv(x: i64) -> Value {
    Value::Int(x)
}

fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn ang(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

fn dang(a: f64, b: f64) -> f64 {
    let mut d = dmath::fmod(b - a, dmath::TAU);
    if d > dmath::PI {
        d -= dmath::TAU;
    }
    if d < -dmath::PI {
        d += dmath::TAU;
    }
    d
}

fn turn_to(a: f64, to: f64, step: f64) -> f64 {
    a + clamp(dang(a, to), -step, step)
}

/// Which idea this fight's VIOLIN try-outs use, 1 to 6 (0: none).
pub fn which(f: &Fight) -> i64 {
    (1..=6)
        .find(|i| f.rules.lab.iter().any(|c| *c == format!("BA{i}")))
        .unwrap_or(0)
}

/// Whether fighter `k` is a VIOLIN with a try-out on.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) >= 2 && f.balls[k].name == "VIOLIN" && which(f) > 0
}

fn in_ring(f: &Fight, p: V2, pad: f64) -> V2 {
    let lim = f.rules.a - pad;
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// A wave leaves rope `ax`/`side` over `lo..hi` (event `vl_wave`: ax, side, lo, hi, speed, style).
#[allow(clippy::too_many_arguments)]
pub(super) fn launch(
    f: &mut Fight,
    k: usize,
    lab: &mut Lab,
    ax: usize,
    side: f64,
    lo: f64,
    hi: f64,
    speed: f64,
    dmg: f64,
    style: i64,
) {
    lab.waves.push(Wave {
        ax,
        side,
        lo,
        hi,
        t0: f.t,
        hit: false,
        speed,
        dmg,
        style,
        carry: false,
    });
    f.ev(
        "vl_wave",
        k as i64,
        vec![iv(ax as i64), fv(side), fv(lo), fv(hi), fv(speed), iv(style)],
    );
}

/// The enemy is thrown along `away`, and the rope it meets counts.
pub(super) fn throw_to_rope(f: &mut Fight, k: usize, away: V2, boost: f64, dmg: f64) {
    let o = 1 - k;
    let v_shared = f.rules.v;
    let ball = &mut f.balls[o];
    if ball.held {
        return;
    }
    ball.v = geom::scale(unit(away), v_shared);
    ball.boost = boost;
    f.flick.rope[k] = Some(flick::Rope {
        t_end: f.t + 1.2,
        ev_i: f.events.len(),
        dmg,
    });
}

/// The step. `true`: the spinning bow is off this step (a try-out is on).
#[allow(clippy::too_many_lines)]
pub fn step(f: &mut Fight, k: usize, dt: f64) -> bool {
    if !on(f, k) {
        return false;
    }
    let w = which(f);
    let o = 1 - k;
    let (t, beat, r, a) = (f.t, f.rules.beat, f.rules.r, f.rules.a);
    let lim = a - r;
    let mut lab = std::mem::take(&mut f.brain.violin[k]);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let ro = radius(f, o);
    let held = f.balls[o].held;
    let stunned = f.balls[k].stun > 0.0;
    let to = geom::sub(foe, me);
    let dist = geom::norm(to);
    let k16 = (t / (beat / 4.0)).floor() as i64;
    let tick = k16 != lab.k16;
    lab.k16 = k16;
    let fx = t >= lab.t_fx;
    if fx {
        lab.t_fx = t + 1.0 / 30.0 - 1e-9;
    }
    // 0 at its side, 1 on a rope, 2 on the string, 3 drawn, 4 thrown, 5 en garde, 6 the note
    let mut pose = (0_i64, 0.0_f64);
    match w {
        // ---- BA1 the ring is the violin
        1 => {
            let special = super::violin2::step(f, k, dt, &mut lab);
            if let Some(sp) = special {
                pose = sp;
            } else if let Some(mut s) = lab.stroke {
                if !s.going {
                    s.going = true;
                }
                let q = clamp((t - s.t0) / (s.t1 - s.t0), 0.0, 1.0);
                let along = s.s0 + (s.s1 - s.s0) * q;
                let mut p = [0.0; 2];
                p[s.ax] = s.side * lim;
                p[1 - s.ax] = along;
                let b = &mut f.balls[k];
                let mut v = [0.0; 2];
                v[1 - s.ax] = (s.s1 - s.s0).signum() * f.rules.v;
                b.p = p;
                b.v = v;
                b.boost = 0.0;
                lab.th = if s.s1 > s.s0 { 0.0 } else { dmath::PI } + if s.ax == 0 { dmath::PI / 2.0 } else { 0.0 };
                pose = (1, q);
                // the string bites whoever leans on it where it is bowed
                if tick && k16 % 2 == 0 && !held {
                    let (lo, hi) = (s.s0.min(along), s.s0.max(along));
                    let off = (foe[s.ax] - s.side * a).abs();
                    let sd = foe[1 - s.ax];
                    if off < ro + STRING_BITE && sd > lo - ro && sd < hi + ro {
                        f.damage(k, o, DMG_STRING, "string", foe, 0);
                    }
                }
                if t >= s.t1 {
                    let (lo, hi) = (s.s0.min(s.s1), s.s0.max(s.s1));
                    launch(f, k, &mut lab, s.ax, s.side, lo, hi, WAVE_SPEED, DMG_WAVE, 0);
                    lab.stroke = None;
                    lab.next = t + 0.75 * beat;
                } else {
                    lab.stroke = Some(s);
                }
            } else if t >= lab.next && !stunned {
                // which rope: the one behind it on the axis it is nearest, so the note crosses toward the enemy
                if lab.goal.is_none() {
                    let mut best = (f64::MAX, 0, 1.0);
                    for ax in 0..2 {
                        let side = if foe[ax] >= me[ax] { -1.0 } else { 1.0 };
                        let travel = (side * lim - me[ax]).abs();
                        let gap = (foe[ax] - side * lim).abs();
                        if gap < 2.2 {
                            continue;
                        }
                        if travel < best.0 {
                            best = (travel, ax, side);
                        }
                    }
                    if best.0 == f64::MAX {
                        let ax = if foe[0].abs() < foe[1].abs() { 0 } else { 1 };
                        best = (
                            0.0,
                            ax,
                            -foe[ax].signum().max(-1.0) - if foe[ax] == 0.0 { 1.0 } else { 0.0 },
                        );
                        if best.2 == 0.0 {
                            best.2 = 1.0;
                        }
                    }
                    let (_, ax, side) = best;
                    let dir = if foe[1 - ax] >= me[1 - ax] { 1.0 } else { -1.0 };
                    let s0 = clamp(foe[1 - ax] - dir * STROKE_LEN * 0.5, -lim, lim);
                    lab.goal = Some((ax, side, s0));
                    lab.t_goal = t;
                    f.ev("vl_seek", k as i64, vec![iv(ax as i64), fv(side), fv(s0)]);
                }
                let (ax, side, s0) = lab.goal.unwrap_or((0, 1.0, 0.0));
                let mut g = [0.0; 2];
                g[ax] = side * lim;
                g[1 - ax] = s0;
                let there = geom::norm(geom::sub(g, me)) < 0.3;
                if there || t - lab.t_goal > 2.0 * beat {
                    // the bow goes on the string where it is, and draws a full stroke toward the enemy's side
                    let start = clamp(me[1 - ax], -lim, lim);
                    let dir = if foe[1 - ax] >= start { 1.0 } else { -1.0 };
                    let mut s1 = start + dir * STROKE_LEN;
                    if s1.abs() > lim {
                        s1 = dir * lim;
                    }
                    if (s1 - start).abs() < 1.2 {
                        s1 = start - dir * STROKE_LEN.min(start.abs() + lim);
                    }
                    let dur = 1.25 * beat;
                    lab.stroke = Some(Stroke {
                        ax,
                        side,
                        s0: start,
                        s1,
                        t0: t,
                        t1: t + dur,
                        going: false,
                    });
                    lab.goal = None;
                    f.ev(
                        "vl_stroke",
                        k as i64,
                        vec![iv(ax as i64), fv(side), fv(start), fv(s1), fv(dur)],
                    );
                    let mut p0 = [0.0; 2];
                    p0[ax] = side * a;
                    p0[1 - ax] = 0.5 * (start + s1);
                    let mut u = [0.0; 2];
                    u[ax] = -side;
                    tells::publish(
                        f,
                        k,
                        Shape::Line {
                            p0,
                            u,
                            len: 2.0 * a,
                            half: 0.5 * (s1 - start).abs() + 0.3,
                        },
                        t + dur + 0.4,
                    );
                }
            }
            // the waves cross the ring
            let mut keep = Vec::new();
            for mut wv in std::mem::take(&mut lab.waves) {
                let d = (t - wv.t0) * wv.speed;
                // the four that close on the middle meet there and are spent
                let end = if wv.style == 2 { a + 0.05 } else { 2.0 * a + 0.3 };
                if d > end {
                    continue;
                }
                let front = wv.side * a - wv.side * d;
                if wv.carry {
                    // the crushing wave carries the enemy before it to the far rope, and slams it there
                    if f.balls[o].held {
                        wv.carry = false;
                    } else {
                        let far = a - ro;
                        let at = clamp(front - wv.side * (ro + 0.02), -far, far);
                        let b = &mut f.balls[o];
                        b.p[wv.ax] = at;
                        b.v[wv.ax] = 0.0;
                        let fp = b.p;
                        if (at + wv.side * far).abs() < 1e-6 {
                            wv.carry = false;
                            f.damage(k, o, DMG_SLAM, "wave", fp, 0);
                            f.balls[o].stun = f.balls[o].stun.max(0.6);
                            f.ev(
                                "vl_slam",
                                k as i64,
                                vec![fv(fp[0]), fv(fp[1]), iv(wv.ax as i64), fv(-wv.side)],
                            );
                            // the far rope gives under it (the picture bows it)
                            f.ev(
                                "rope",
                                o as i64,
                                vec![iv(wv.ax as i64), iv(-wv.side as i64), fv(fp[0]), fv(fp[1]), fv(6.0)],
                            );
                        } else if tick {
                            f.damage(k, o, DMG_CARRY, "wave", fp, 0);
                        }
                    }
                } else if !wv.hit && !held {
                    let sd = foe[1 - wv.ax];
                    if (foe[wv.ax] - front).abs() < ro && sd > wv.lo - ro && sd < wv.hi + ro {
                        wv.hit = true;
                        let mut away = [0.0; 2];
                        away[wv.ax] = -wv.side;
                        if f.damage(k, o, wv.dmg, "wave", foe, 0) {
                            match wv.style {
                                0 => throw_to_rope(f, k, away, 2.8, DMG_WAVE_ROPE),
                                1 => f.knock(o, away, 0.9),
                                2 => f.knock(o, away, 2.2),
                                _ => wv.carry = true,
                            }
                        }
                        f.ev("vl_wave_hit", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(wv.style)]);
                    }
                }
                keep.push(wv);
            }
            lab.waves = keep;
        }
        // ---- BA2 marionette
        2 => {
            if let Some(tied_until) = lab.tie {
                // the string holds: it cannot get further than the string is long
                let d = geom::sub(f.balls[o].p, me);
                let n = geom::norm(d);
                // a tether: taut both ways, so it swings the enemy round at the string's length
                if (n - lab.tie_len).abs() > 1e-6 && n > 1e-6 && !held {
                    let u = geom::scale(d, 1.0 / n);
                    let np = in_ring(f, geom::add(me, geom::scale(u, lab.tie_len)), radius(f, o));
                    f.balls[o].p = np;
                    let out = geom::dot(f.balls[o].v, u);
                    let b = &mut f.balls[o];
                    b.v = geom::sub(b.v, geom::scale(u, out));
                }
                lab.th = ang(to);
                pose = (2, (t - (tied_until - 3.0 * beat)) / (3.0 * beat));
                if tick && !held {
                    f.damage(k, o, DMG_SAW, "saw", foe, 0);
                }
                if t >= tied_until {
                    lab.tie = None;
                    // the sling: out along the swing, at a rope
                    let tg = perp(unit(to));
                    let swing = if geom::dot(f.balls[o].v, tg) >= 0.0 { 1.0 } else { -1.0 };
                    let away = geom::add(unit(to), geom::scale(tg, 0.8 * swing));
                    if !held && f.damage(k, o, DMG_YANK, "yank", foe, 0) {
                        throw_to_rope(f, k, away, 3.4, DMG_YANK_ROPE);
                    }
                    f.ev("vl_yank", k as i64, vec![fv(foe[0]), fv(foe[1]), fv(ang(away))]);
                    lab.next = t + beat;
                }
            } else if let Some(mut s) = lab.shot {
                s.p = geom::add(s.p, geom::scale(dirv(s.th), STRING_SPEED * dt));
                s.gone += STRING_SPEED * dt;
                lab.th = s.th;
                pose = (2, 0.0);
                if fx {
                    f.ev("vl_fx_head", k as i64, vec![fv(s.p[0]), fv(s.p[1])]);
                }
                let caught = !held && geom::norm(geom::sub(s.p, foe)) < ro + 0.18;
                let wall = s.p[0].abs() > a || s.p[1].abs() > a;
                if caught {
                    lab.tie_len = clamp(dist, 2.0, 2.8);
                    lab.tie = Some(t + 3.0 * beat);
                    f.ev("vl_tie", k as i64, vec![fv(lab.tie_len), fv(3.0 * beat)]);
                    lab.shot = None;
                } else if wall || s.gone > STRING_REACH {
                    f.ev("vl_cut", k as i64, vec![fv(s.p[0]), fv(s.p[1])]);
                    lab.shot = None;
                    lab.next = t + 0.75 * beat;
                } else {
                    lab.shot = Some(s);
                }
            } else if let Some(aim_until) = lab.aim {
                let aim = ang(geom::add(to, lead(f, me, o, dist / STRING_SPEED)));
                if !lab.aimed {
                    lab.th = turn_to(lab.th, aim, 4.0 * dt);
                }
                if !lab.aimed && aim_until - t < 0.2 * beat {
                    lab.aimed = true;
                    tells::publish(
                        f,
                        k,
                        Shape::Line {
                            p0: me,
                            u: dirv(lab.th),
                            len: STRING_REACH,
                            half: 0.3,
                        },
                        aim_until + 0.15,
                    );
                }
                pose = (2, 0.0);
                if t >= aim_until {
                    lab.aim = None;
                    lab.shot = Some(Shot {
                        p: geom::add(me, geom::scale(dirv(lab.th), r)),
                        th: lab.th,
                        gone: 0.0,
                    });
                    f.ev("vl_shot", k as i64, vec![fv(me[0]), fv(me[1]), fv(lab.th)]);
                }
            } else if t >= lab.next && !stunned && dist < STRING_REACH + 0.5 {
                lab.aim = Some(t + 0.75 * beat);
                lab.aimed = false;
                lab.th = ang(to);
                f.ev("vl_aim", k as i64, vec![fv(0.75 * beat)]);
            } else {
                lab.th = ang(to);
            }
        }
        // ---- BA3 shatter the glass
        3 => {
            if t < lab.rest_until || stunned {
                lab.th = turn_to(lab.th, ang(to), BEAM_TURN.to_radians() * dt);
                if lab.beam_in {
                    lab.beam_in = false;
                }
            } else {
                lab.th = turn_to(lab.th, ang(to), BEAM_TURN.to_radians() * dt);
                pose = (6, lab.res / SHATTER_AT);
                let off = dang(lab.th, ang(to)).abs();
                let inside = !held && dist < BEAM_LEN + ro && off < dmath::asin((ro / dist.max(ro)).min(1.0)) + 0.06;
                if inside != lab.beam_in {
                    lab.beam_in = inside;
                }
                if tick {
                    if inside {
                        lab.res += 1.0;
                        f.damage(k, o, DMG_TONE, "tone", foe, 0);
                    } else {
                        lab.res = (lab.res - 0.75).max(0.0);
                    }
                    f.ev("vl_res", k as i64, vec![fv(lab.res), iv(i64::from(inside))]);
                    if lab.res >= SHATTER_AT {
                        lab.res = 0.0;
                        if f.damage(k, o, DMG_SHATTER, "shatter", foe, 0) {
                            f.balls[o].stun = f.balls[o].stun.max(0.5 * beat);
                            f.knock(o, unit(to), 3.0);
                        }
                        f.ev("vl_shatter", k as i64, vec![fv(foe[0]), fv(foe[1]), fv(1.5 * beat)]);
                        lab.rest_until = t + 1.5 * beat;
                    }
                }
            }
            if fx {
                f.ev(
                    "vl_fx_beam",
                    k as i64,
                    vec![
                        fv(me[0]),
                        fv(me[1]),
                        fv(lab.th),
                        fv(if t < lab.rest_until { 0.0 } else { BEAM_LEN }),
                        fv(lab.res / SHATTER_AT),
                        iv(i64::from(lab.beam_in)),
                    ],
                );
            }
        }
        // ---- BA4 the longbow
        4 => {
            if let Some(mut ar) = lab.arrow {
                ar.p = geom::add(ar.p, geom::scale(dirv(ar.th), ARROW_SPEED * dt));
                if fx {
                    f.ev(
                        "vl_fx_arrow",
                        k as i64,
                        vec![iv(ar.id), fv(ar.p[0]), fv(ar.p[1]), fv(ar.th)],
                    );
                }
                if !held && geom::norm(geom::sub(ar.p, f.balls[o].p)) < ro + 0.1 {
                    let landed = f.damage(k, o, DMG_ARROW, "arrow", foe, 0);
                    if landed {
                        throw_to_rope(f, k, dirv(ar.th), 3.2, DMG_ARROW_ROPE);
                    }
                    f.ev(
                        "vl_arrow_hit",
                        k as i64,
                        vec![iv(ar.id), fv(foe[0]), fv(foe[1]), fv(ar.th)],
                    );
                    lab.arrow = None;
                } else if ar.p[0].abs() > a || ar.p[1].abs() > a {
                    let q = [clamp(ar.p[0], -a, a), clamp(ar.p[1], -a, a)];
                    f.ev(
                        "vl_arrow_stuck",
                        k as i64,
                        vec![iv(ar.id), fv(q[0]), fv(q[1]), fv(ar.th)],
                    );
                    lab.arrow = None;
                } else {
                    lab.arrow = Some(ar);
                }
            }
            if let Some((t0, t_go, locked)) = lab.draw {
                let q = clamp((t - t0) / (t_go - t0), 0.0, 1.0);
                pose = (3, q);
                if !locked {
                    let aim = ang(geom::add(to, lead(f, me, o, dist / ARROW_SPEED + (t_go - t))));
                    lab.th = turn_to(lab.th, aim, 200_f64.to_radians() * dt);
                    if t_go - t < 0.25 * beat {
                        lab.draw = Some((t0, t_go, true));
                        f.ev("vl_lock", k as i64, vec![fv(lab.th), fv(t_go - t)]);
                        tells::publish(
                            f,
                            k,
                            Shape::Line {
                                p0: me,
                                u: dirv(lab.th),
                                len: 6.0,
                                half: 0.25,
                            },
                            t_go,
                        );
                    }
                }
                if t >= t_go {
                    let id = lab.id();
                    lab.arrow = Some(Arrow {
                        id,
                        p: geom::add(me, geom::scale(dirv(lab.th), r + 0.2)),
                        th: lab.th,
                    });
                    f.ev("vl_loose", k as i64, vec![iv(id), fv(me[0]), fv(me[1]), fv(lab.th)]);
                    lab.draw = None;
                    lab.next = t + 0.75 * beat;
                }
            } else if t >= lab.next && !stunned && lab.arrow.is_none() {
                lab.draw = Some((t, t + 1.25 * beat, false));
                lab.th = ang(to);
                f.ev("vl_draw", k as i64, vec![fv(1.25 * beat)]);
            } else if lab.arrow.is_none() {
                lab.th = turn_to(lab.th, ang(to), 6.0 * dt);
            }
        }
        // ---- BA5 the skipping bow
        5 => {
            if let Some(mut th) = lab.throw {
                let age = t - th.t0;
                pose = (4, 0.0);
                let qn = (age / th.out).min(1.0);
                while th.hits < 4 && f64::from(th.hits + 1) <= qn * 4.0 + 1e-9 {
                    {
                        let i = th.hits + 1;
                        let at = geom::add(th.from, geom::scale(geom::sub(th.to, th.from), f64::from(i) / 4.0));
                        let near = !held && geom::norm(geom::sub(f.balls[o].p, at)) < SKIP_R + ro;
                        let landed = near && f.damage(k, o, DMG_SKIP, "skip", at, i64::from(i));
                        if landed {
                            f.knock(o, unit(geom::sub(f.balls[o].p, at)), 1.6);
                        }
                        f.ev(
                            "vl_bounce",
                            k as i64,
                            vec![iv(i64::from(i)), fv(at[0]), fv(at[1]), iv(i64::from(landed))],
                        );
                        th.hits = i;
                    }
                }
                if age < th.out {
                    let q = age / th.out;
                    let p = geom::add(th.from, geom::scale(geom::sub(th.to, th.from), q));
                    if fx {
                        f.ev("vl_fx_bow", k as i64, vec![fv(p[0]), fv(p[1]), fv(q * 4.0)]);
                    }
                } else if age < th.out + th.back {
                    let q = (age - th.out) / th.back;
                    // home along a curve to where the Violin is now
                    let end = me;
                    let mid = geom::add(
                        geom::scale(geom::add(th.to, end), 0.5),
                        geom::scale(perp(unit(geom::sub(end, th.to))), 1.3 * th.side),
                    );
                    let p = geom::add(
                        geom::add(
                            geom::scale(th.to, (1.0 - q) * (1.0 - q)),
                            geom::scale(mid, 2.0 * q * (1.0 - q)),
                        ),
                        geom::scale(end, q * q),
                    );
                    if !th.back_hit && !held && geom::norm(geom::sub(p, f.balls[o].p)) < ro + 0.3 && q < 0.85 {
                        th.back_hit = true;
                        let landed = f.damage(k, o, DMG_RETURN, "return", p, 0);
                        if landed {
                            f.knock(o, unit(geom::sub(f.balls[o].p, p)), 2.0);
                        }
                        f.ev("vl_back_hit", k as i64, vec![fv(p[0]), fv(p[1])]);
                    }
                    if fx {
                        f.ev("vl_fx_bow", k as i64, vec![fv(p[0]), fv(p[1]), fv(-q)]);
                    }
                } else {
                    f.ev("vl_catch", k as i64, vec![fv(me[0]), fv(me[1])]);
                    lab.throw = None;
                    lab.next = t + 0.5 * beat;
                }
                if lab.throw.is_some() {
                    lab.throw = Some(th);
                }
            } else if t >= lab.next && !stunned && dist < SKIP_REACH + 1.2 {
                let aim = geom::add(foe, lead(f, me, o, 0.45));
                let u = unit(geom::sub(aim, me));
                let reach = clamp(geom::norm(geom::sub(aim, me)) + 0.9, 2.4, SKIP_REACH);
                let to_p = in_ring(f, geom::add(me, geom::scale(u, reach)), 0.25);
                let from = geom::add(me, geom::scale(u, r * 0.9));
                let side = if (k16 / 8) % 2 == 0 { 1.0 } else { -1.0 };
                lab.throw = Some(Throw {
                    from,
                    to: to_p,
                    t0: t,
                    out: beat,
                    back: 0.75 * beat,
                    hits: 0,
                    back_hit: false,
                    side,
                });
                lab.th = ang(u);
                f.ev(
                    "vl_throw",
                    k as i64,
                    vec![
                        fv(from[0]),
                        fv(from[1]),
                        fv(to_p[0]),
                        fv(to_p[1]),
                        fv(beat),
                        fv(0.75 * beat),
                    ],
                );
                for i in 1..=4 {
                    let at = geom::add(from, geom::scale(geom::sub(to_p, from), f64::from(i) / 4.0));
                    tells::publish(f, k, Shape::Circle { c: at, r: SKIP_R }, t + beat * f64::from(i) / 4.0);
                }
            } else {
                lab.th = turn_to(lab.th, ang(to), 6.0 * dt);
            }
        }
        // ---- BA6 the fencer
        6 => {
            // parry: what the enemy fires dies on the bow, and earns a riposte
            if !f.keys.is_empty() {
                let mask: Vec<bool> = f
                    .keys
                    .iter()
                    .map(|key| key.own != k && geom::norm(geom::sub(key.p, me)) < r + 1.0)
                    .collect();
                if mask.contains(&true) {
                    let at = f.keys[mask.iter().position(|m| *m).unwrap_or(0)].p;
                    f.kill_keys(&mask, "parry", k as i64);
                    f.ev("vl_parry", k as i64, vec![fv(at[0]), fv(at[1])]);
                    if lab.prep.is_none() && lab.lunge.is_none() {
                        lab.riposte = true;
                        lab.next = t;
                    }
                }
            }
            if let Some((t0, p0, th0, landed)) = lab.lunge {
                let q = (t - t0) / 0.14;
                pose = (5, clamp(q, 0.0, 1.0));
                lab.th = th0;
                if q < 1.0 {
                    let b = &mut f.balls[k];
                    let u = dirv(th0);
                    b.p = in_ring_raw(geom::add(p0, geom::scale(u, 1.0 * q)), lim);
                    b.v = geom::scale(u, f.rules.v);
                    b.boost = 0.0;
                }
                if t - t0 > 0.5 * beat {
                    lab.lunge = None;
                } else {
                    lab.lunge = Some((t0, p0, th0, landed));
                }
            } else if let Some((t_go, ripo)) = lab.prep {
                pose = (5, -clamp((t_go - t) / (0.5 * beat), 0.0, 1.0));
                if t >= t_go {
                    let u = dirv(lab.th);
                    let rel = geom::sub(f.balls[o].p, me);
                    let along = geom::dot(rel, u);
                    let side = geom::dot(rel, perp(u)).abs();
                    let hit = !held && along > 0.0 && along < LUNGE_REACH + 1.0 + ro && side < LUNGE_HALF + ro;
                    let dmg = DMG_LUNGE * if ripo { 1.5 } else { 1.0 };
                    let landed = hit && f.damage(k, o, dmg, if ripo { "riposte" } else { "lunge" }, foe, 0);
                    if landed {
                        f.knock(o, u, 2.6);
                    }
                    f.ev(
                        "vl_lunge",
                        k as i64,
                        vec![
                            fv(me[0]),
                            fv(me[1]),
                            fv(lab.th),
                            iv(i64::from(landed)),
                            iv(i64::from(ripo)),
                        ],
                    );
                    lab.lunge = Some((t, me, lab.th, landed));
                    lab.prep = None;
                    lab.next = t + 1.5 * beat;
                }
            } else {
                lab.th = turn_to(lab.th, ang(to), 8.0 * dt);
                pose = (5, 0.0);
                if t >= lab.next && !stunned && dist < LUNGE_REACH + 1.4 {
                    let ripo = lab.riposte;
                    lab.riposte = false;
                    let wait = if ripo { 0.25 } else { 0.5 } * beat;
                    lab.th = ang(geom::add(to, lead(f, me, o, wait + 0.07)));
                    lab.prep = Some((t + wait, ripo));
                    f.ev("vl_prep", k as i64, vec![fv(lab.th), fv(wait), iv(i64::from(ripo))]);
                    tells::publish(
                        f,
                        k,
                        Shape::Line {
                            p0: me,
                            u: dirv(lab.th),
                            len: LUNGE_REACH + 1.0,
                            half: LUNGE_HALF,
                        },
                        t + wait,
                    );
                }
            }
        }
        _ => {}
    }
    if fx {
        f.ev("vl_pose", k as i64, vec![fv(lab.th), iv(pose.0), fv(pose.1)]);
    }
    f.brain.violin[k] = lab;
    true
}

fn in_ring_raw(p: V2, lim: f64) -> V2 {
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// How it moves.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    if which(f) == 1
        && let Some(w) = super::violin2::want(f, k, v)
    {
        return Some(w);
    }
    let t = f.t;
    let lab = &f.brain.violin[k];
    let stand = Want {
        dir: v.u,
        pace: 0.0,
        turn: 720.0,
        accel: 30.0,
        ropes: true,
    };
    Some(match which(f) {
        1 => {
            if lab.stroke.is_some() {
                stand
            } else if let Some((ax, side, s0)) = lab.goal {
                let lim = f.rules.a - f.rules.r;
                let mut g = [0.0; 2];
                g[ax] = side * lim;
                g[1 - ax] = s0;
                let d = geom::sub(g, v.me);
                Want {
                    dir: unit(d),
                    pace: clamp(geom::norm(d) / 0.5, 0.3, 1.25),
                    turn: 540.0,
                    accel: 14.0,
                    ropes: false,
                }
            } else {
                blocks::keep(v, 2.6, 0.7)
            }
        }
        2 => {
            if lab.tie.is_some() {
                // round the enemy, dragging them on the string
                Want {
                    accel: 12.0,
                    ..blocks::circle(v, lab.tie_len, 1.3)
                }
            } else if lab.aim.is_some() || lab.shot.is_some() {
                Want { pace: 0.15, ..stand }
            } else {
                blocks::circle(v, 3.2, 0.8)
            }
        }
        3 => {
            if t < lab.rest_until {
                blocks::circle(v, 3.4, 0.9)
            } else {
                Want {
                    accel: 6.0,
                    ..blocks::keep(v, 3.0, 0.55)
                }
            }
        }
        4 => {
            if lab.draw.is_some() {
                Want { pace: 0.0, ..stand }
            } else {
                blocks::circle(v, 3.7, 0.95)
            }
        }
        5 => {
            if lab.throw.is_some() {
                blocks::circle(v, 3.0, 0.85)
            } else {
                blocks::keep(v, 2.9, 0.8)
            }
        }
        6 => {
            if lab.lunge.is_some() {
                // recover: back out of reach
                Want {
                    dir: geom::scale(v.u, -1.0),
                    pace: 0.8,
                    turn: 720.0,
                    accel: 20.0,
                    ropes: true,
                }
            } else if lab.prep.is_some() {
                Want { pace: 0.0, ..stand }
            } else {
                // advance and retreat on the beat, at the edge of its reach
                let ph = dmath::fmod(v.cyc, 1.0);
                let surge = if ph < 0.5 { 1.0 } else { 0.35 };
                Want {
                    accel: 18.0,
                    ..blocks::keep(v, 3.1, 0.9 * surge)
                }
            }
        }
        _ => return None,
    })
}
