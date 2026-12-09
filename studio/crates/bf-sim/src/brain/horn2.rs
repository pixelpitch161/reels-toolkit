//! FRENCH HORN's rework, round 2: six standard attacks, each with its own footwork built in. A HORN in a form past
//! its merged one, in a fight whose `lab` rule names one of the codes, fights with that attack (the echo call is
//! off while one is on). Nothing here is the HORN's form 2 yet: the pick is built from this and the rest goes.
//!
//! - `RA1` the flamethrower: a jet of fire from the bell, three beats on and one beat of breath. The bell turns
//!   slowly, so the jet trails behind a fast enemy; it walks its enemy down while it burns.
//! - `RA2` the afterburner: the bell points backward, so the fire comes out behind and the Horn is what flies. It
//!   makes fast curving passes, rams what it meets and leaves a line of fire on the floor.
//! - `RA3` the buzz saw: its coil of tubing spins as a saw. It stalks, revs for a beat and lunges; what it catches
//!   it carries along and grinds, to the rope if the rope is there.
//! - `RA4` the lightning coil: the coil charges, a leader finds the enemy, locks, and the bolt strikes down the
//!   line; the rope it earths in stays live.
//! - `RA5` the twister: it spins up whirlwinds that go after the enemy, pull it in, spin it and throw it at a
//!   rope, and it stands on the far side of the enemy from them.
//! - `RA6` the valve rockets: its three valves are launch tubes, a rocket a beat for three beats and one beat to
//!   reload; it keeps the whole ring between itself and the enemy.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, lead, perp, unit};
use crate::abilities::flick;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Damage, in points of 100 (a fight of 1000 shows ten times these).
const DMG_FLAME: f64 = 0.85;
const DMG_BURN: f64 = 0.4;
const DMG_RAM: f64 = 9.5;
const DMG_JET: f64 = 1.8;
const DMG_TRAIL: f64 = 1.5;
const DMG_GRIND: f64 = 1.1;
const DMG_SAW_SLAM: f64 = 3.2;
const DMG_NICK: f64 = 1.6;
const DMG_BOLT: f64 = 4.7;
const DMG_LIVE: f64 = 3.0;
const DMG_SPIN: f64 = 1.75;
const DMG_TW_ROPE: f64 = 3.5;
const DMG_ROCKET: f64 = 5.3;
const DMG_BLAST: f64 = 3.0;

/// The flamethrower: how fast the bell turns while it burns (degrees a second), a puff's speed, life and drag.
pub const FLAME_TURN: f64 = 120.0;
pub const PUFF_SPEED: f64 = 8.6;
pub const PUFF_LIFE: f64 = 0.52;
pub const PUFF_DRAG: f64 = 1.5;
/// How fast the stream pushes what stands in it.
const FLAME_PUSH: f64 = 3.1;
/// The afterburner: its speed, how sharply it can lean toward the enemy, the jet's length, a patch's radius.
const BURN_SPEED: f64 = 6.6;
const BURN_TURN: f64 = 70.0;
pub const JET_LEN: f64 = 1.7;
pub const PATCH_R: f64 = 0.34;
/// The saw: how far past the ball's edge its teeth reach, the lunge's speed and length.
pub const SAW_OUT: f64 = 0.68;
const SAW_SPEED: f64 = 12.0;
const SAW_LEN: f64 = 3.8;
/// The bolt: half its width.
const BOLT_HALF: f64 = 0.3;
/// The twister: its pace, how far it pulls from, how close it catches.
const TW_PACE: f64 = 0.86;
pub const TW_PULL: f64 = 1.8;
const TW_CATCH: f64 = 0.62;
/// The rockets: how sharply one turns, its blast's radius.
const RK_TURN: f64 = 165.0;
pub const BLAST_R: f64 = 0.8;

#[derive(Clone, Copy, Debug)]
struct Puff {
    p: V2,
    v: V2,
    t0: f64,
    wide: f64,
}

#[derive(Clone, Copy, Debug)]
struct Burner {
    t_go: f64,
    t_end: f64,
    hit: bool,
    last: V2,
    lit: bool,
    /// Where it is and where it is heading while it flies.
    at: V2,
    th: f64,
}

#[derive(Clone, Copy, Debug)]
struct Patch {
    p: V2,
    t_end: f64,
}

#[derive(Clone, Copy, Debug)]
struct Saw {
    t_lock: f64,
    t_go: f64,
    t_end: f64,
    from: V2,
    to: V2,
    locked: bool,
    /// The lunge ends at a rope.
    wall: bool,
    caught: bool,
    n: i64,
    t_hit: f64,
}

#[derive(Clone, Copy, Debug)]
struct Leader {
    t_lock: f64,
    t_go: f64,
    locked: bool,
}

#[derive(Clone, Copy, Debug)]
struct Twister {
    id: i64,
    p: V2,
    t_live: f64,
    t_die: f64,
    /// When it caught the enemy, and how many times it has hit it since.
    catch: Option<(f64, i64)>,
}

#[derive(Clone, Copy, Debug)]
struct Rocket {
    id: i64,
    p: V2,
    th: f64,
    speed: f64,
    t_home: f64,
    t_die: f64,
    t_tell: f64,
}

/// What the round-2 attacks remember.
#[derive(Clone, Debug, Default)]
pub struct Lab {
    ev_i: usize,
    next_id: i64,
    kb: i64,
    t_kb: f64,
    /// Where the bell points.
    th: f64,
    th_set: bool,
    t_fx: f64,
    fire: bool,
    puffs: Vec<Puff>,
    t_puff: f64,
    in_flame: bool,
    burn_until: f64,
    /// Whether the jet is burning now, whatever the bar says (a special can hold it shut or open).
    lit: bool,
    /// What a special of round 3 does to the jet for now.
    pub over: Over,
    burner: Option<Burner>,
    patches: Vec<Patch>,
    saw: Option<Saw>,
    nick_ready: f64,
    stuck_until: f64,
    leader: Option<Leader>,
    /// The live rope: its axis, its side, until when.
    live: Option<(usize, f64, f64)>,
    zap_ready: f64,
    twisters: Vec<Twister>,
    rockets: Vec<Rocket>,
}

/// A special's hold on the flamethrower: [`super::horn3`] sets it each step, and it lapses when it stops.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Over {
    /// 0: the jet keeps its own three beats on and one off. 1: shut. 2: open.
    pub mode: i64,
    /// How far the jet reaches, as a multiple of its usual reach.
    pub reach: f64,
    /// How wide it is, as a multiple.
    pub wide: f64,
    /// How fast the bell follows while it burns, degrees a second (0: its usual).
    pub turn: f64,
    /// The bell turns at this many radians a second whatever the enemy does (0: it follows).
    pub spin: f64,
    /// Its damage, as a multiple.
    pub dmg: f64,
    /// 0 fire, 1 the blue flame.
    pub look: i64,
    /// The bell stays where it points.
    pub hold: bool,
}

impl Default for Over {
    fn default() -> Self {
        Over {
            mode: 0,
            reach: 1.0,
            wide: 1.0,
            turn: 0.0,
            spin: 0.0,
            dmg: 1.0,
            look: 0,
            hold: false,
        }
    }
}

impl Lab {
    /// Whether the jet burns now.
    pub fn firing(&self) -> bool {
        match self.over.mode {
            1 => false,
            2 => true,
            _ => self.fire,
        }
    }

    /// Where the bell points.
    pub fn bell(&self) -> f64 {
        self.th
    }

    /// Point the bell (a special that aims it).
    pub fn aim(&mut self, th: f64) {
        self.th = th;
        self.th_set = true;
    }

    fn id(&mut self) -> i64 {
        self.next_id += 1;
        self.next_id
    }
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn ang(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

/// `a` turned toward `to` by at most `step` radians.
fn turn_to(a: f64, to: f64, step: f64) -> f64 {
    let mut d = dmath::fmod(to - a, dmath::TAU);
    if d > dmath::PI {
        d -= dmath::TAU;
    }
    if d < -dmath::PI {
        d += dmath::TAU;
    }
    a + clamp(d, -step, step)
}

/// Which round-2 attack this fight's HORN try-outs use, 1 to 6 (0: none).
pub fn which(f: &Fight) -> i64 {
    (1..=6)
        .find(|i| f.rules.lab.iter().any(|c| *c == format!("RA{i}")))
        .unwrap_or(0)
}

fn in_ring(f: &Fight, p: V2, pad: f64) -> V2 {
    let lim = f.rules.a - pad;
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

fn ahead(f: &Fight, k: usize, from: V2, secs: f64) -> V2 {
    let o = 1 - k;
    in_ring(f, geom::add(f.balls[o].p, lead(f, from, o, secs)), f.rules.r)
}

/// How far it is from `p` along the unit vector `u` to the square `lim`, and the wall it meets (axis, side).
fn to_wall(p: V2, u: V2, lim: f64) -> (f64, usize, f64) {
    let mut best = (f64::MAX, 0, 1.0);
    for ax in 0..2 {
        if u[ax].abs() > 1e-6 {
            let side = u[ax].signum();
            let d = (side * lim - p[ax]) / u[ax];
            if d < best.0 {
                best = (d, ax, side);
            }
        }
    }
    best
}

/// The sixteenth: what each attack does on the grid. `true`: the echo call is off.
pub fn tick(f: &mut Fight, k: usize, k16: i64) -> bool {
    let w = which(f);
    if w == 0 {
        return false;
    }
    let (t, beat, r) = (f.t, f.rules.beat, f.rules.r);
    let o = 1 - k;
    let mut lab = std::mem::take(&mut f.brain.horn2[k]);
    let on_beat = k16 % 4 == 0;
    if on_beat {
        lab.kb = k16.div_euclid(4);
        lab.t_kb = t;
    }
    let ph = lab.kb.rem_euclid(4);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let ro = radius(f, o);
    let held = f.balls[o].held;
    let dist = geom::norm(geom::sub(foe, me));
    match w {
        // ---- the flamethrower: three beats of fire, one of breath
        1 => {
            if on_beat && ph == 0 {
                lab.fire = true;
            }
            if on_beat && ph == 3 {
                lab.fire = false;
            }
            if lab.firing() != lab.lit {
                lab.lit = lab.firing();
                if lab.lit {
                    f.ev("flame_on", k as i64, vec![fv(3.0 * beat), iv(lab.over.look)]);
                } else {
                    f.ev("flame_off", k as i64, vec![fv(beat)]);
                }
            }
            if lab.lit {
                tells::publish(
                    f,
                    k,
                    Shape::Line {
                        p0: me,
                        u: dirv(lab.th),
                        len: 3.0 * lab.over.reach,
                        half: 0.55 * lab.over.wide,
                    },
                    t + 0.3 * beat,
                );
            }
            if lab.in_flame && !held {
                lab.in_flame = false;
                let more = lab.over.dmg * super::horn3::soaked(f, k);
                if f.damage(k, o, DMG_FLAME * more, "flame", foe, 0) {
                    lab.burn_until = t + 1.25 * beat;
                    super::horn3::caught_fire(f, k);
                }
            } else if t < lab.burn_until && k16 % 2 == 0 && !held {
                let more = super::horn3::soaked(f, k);
                f.damage(k, o, DMG_BURN * more, "burn", foe, 0);
            }
            lab.in_flame = false;
        }
        // ---- the afterburner: a pass every bar, and the fire it leaves
        2 => {
            if on_beat && ph == 0 && lab.burner.is_none() {
                lab.burner = Some(Burner {
                    t_go: t + 0.5 * beat,
                    t_end: t + 2.5 * beat,
                    hit: false,
                    last: me,
                    lit: false,
                    at: me,
                    th: 0.0,
                });
                f.ev("burner", k as i64, vec![fv(0.5 * beat), fv(2.0 * beat)]);
                let u = unit(geom::sub(foe, me));
                tells::publish(
                    f,
                    k,
                    Shape::Line {
                        p0: me,
                        u,
                        len: 4.5,
                        half: 0.65,
                    },
                    t + beat,
                );
            }
            let mut burnt = false;
            if let Some(b) = lab.burner
                && t >= b.t_go
                && !held
            {
                // the jet behind it
                let h = unit(f.balls[k].v);
                let d = geom::sub(foe, me);
                let along = -geom::dot(d, h);
                let side = geom::dot(d, perp(h)).abs();
                if along > 0.2 && along < JET_LEN + ro * 0.5 && side < 0.2 + along * 0.3 + ro * 0.4 {
                    burnt = f.damage(k, o, DMG_JET, "jet", foe, 0);
                }
            }
            if !burnt
                && !held
                && k16 % 2 == 0
                && lab
                    .patches
                    .iter()
                    .any(|p| geom::norm(geom::sub(foe, p.p)) < PATCH_R + ro * 0.55)
            {
                f.damage(k, o, DMG_TRAIL, "trail", foe, 0);
            }
        }
        // ---- the buzz saw: rev on the second beat of the bar, lunge on the third
        3 => {
            if on_beat && ph == 1 && lab.saw.is_none() && t >= lab.stuck_until {
                lab.saw = Some(Saw {
                    t_lock: t + 0.62 * beat,
                    t_go: t + beat,
                    t_end: 0.0,
                    from: me,
                    to: me,
                    locked: false,
                    wall: false,
                    caught: false,
                    n: 0,
                    t_hit: 0.0,
                });
                f.ev("saw_rev", k as i64, vec![fv(beat)]);
            }
            if lab.saw.is_none() && !held && t >= lab.nick_ready && dist < r + SAW_OUT + ro {
                // the teeth are always turning
                lab.nick_ready = t + beat;
                if f.damage(k, o, DMG_NICK, "saw_nick", foe, 0) {
                    f.knock(o, geom::sub(foe, me), 1.5);
                }
                f.ev("fx_grind", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(0)]);
            }
        }
        // ---- the lightning coil: a bolt every two beats
        4 => {
            if on_beat && lab.kb.rem_euclid(2) == 0 && lab.leader.is_none() {
                lab.leader = Some(Leader {
                    t_lock: t + 0.68 * beat,
                    t_go: t + beat,
                    locked: false,
                });
                lab.th = ang(geom::sub(foe, me));
                f.ev("bolt_lead", k as i64, vec![fv(beat), fv(0.68 * beat)]);
            }
        }
        // ---- the twister: one every bar, two at most
        5 => {
            if on_beat && ph == 0 && lab.twisters.len() < 2 {
                let u = unit(geom::sub(foe, me));
                let p = in_ring(f, geom::add(me, geom::scale(u, 1.0)), 0.6);
                let id = lab.id();
                lab.twisters.push(Twister {
                    id,
                    p,
                    t_live: t + beat,
                    t_die: t + 9.0 * beat,
                    catch: None,
                });
                f.ev(
                    "twister",
                    k as i64,
                    vec![iv(id), fv(p[0]), fv(p[1]), fv(beat), fv(9.0 * beat)],
                );
            }
            if on_beat {
                for tw in lab.twisters.clone() {
                    if tw.catch.is_none() {
                        tells::publish(f, k, Shape::Circle { c: tw.p, r: 1.0 }, t + beat);
                    }
                }
            }
        }
        // ---- the valve rockets: one a beat for three beats, then a beat to reload
        _ => {
            if on_beat && ph < 3 {
                let u = unit(geom::sub(foe, me));
                let th = ang(u) + [0.95, -0.95, 0.0][ph as usize];
                let id = lab.id();
                let p = geom::add(me, geom::scale(dirv(th), r + 0.1));
                lab.rockets.push(Rocket {
                    id,
                    p,
                    th,
                    speed: 3.4,
                    t_home: t + 1.8 * beat,
                    t_die: t + 3.0 * beat,
                    t_tell: 0.0,
                });
                f.ev("rocket", k as i64, vec![iv(id), fv(p[0]), fv(p[1]), fv(th), iv(ph)]);
            }
            if on_beat && ph == 3 {
                f.ev("fx_reload", k as i64, vec![fv(beat)]);
            }
        }
    }
    f.brain.horn2[k] = lab;
    true
}

/// Every step: what flies, burns, spins and strikes between the sixteenths.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    let w = which(f);
    if w == 0 {
        return;
    }
    let o = 1 - k;
    let (t, r, beat, a) = (f.t, f.rules.r, f.rules.beat, f.rules.a);
    let v_shared = f.rules.v;
    let mut lab = std::mem::take(&mut f.brain.horn2[k]);
    lab.ev_i = f.events.len();
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let ro = radius(f, o);
    let held = f.balls[o].held;
    let stunned = f.balls[k].stun > 0.0;
    if !lab.th_set {
        lab.th_set = true;
        lab.th = ang(geom::sub(foe, me));
    }
    let fx = t >= lab.t_fx;
    if fx {
        lab.t_fx = t + 1.0 / 30.0 - 1e-9;
    }
    match w {
        1 => {
            // the bell follows the enemy, slowly while it burns
            let to = ahead(f, k, me, 0.1);
            let ov = lab.over;
            let lit = lab.firing();
            if ov.spin != 0.0 {
                lab.th += ov.spin * dt;
            } else if !ov.hold {
                let rate = if ov.turn > 0.0 {
                    ov.turn
                } else if lit {
                    FLAME_TURN
                } else {
                    420.0
                };
                lab.th = turn_to(lab.th, ang(geom::sub(to, me)), rate * dmath::PI / 180.0 * dt);
            }
            let u = dirv(lab.th);
            if lit && !stunned && t >= lab.t_puff {
                lab.t_puff = t + 1.0 / 60.0 - 1e-9;
                lab.puffs.push(Puff {
                    p: geom::add(me, geom::scale(u, r + 0.05)),
                    v: geom::add(geom::scale(u, PUFF_SPEED * ov.reach), geom::scale(f.balls[k].v, 0.35)),
                    t0: t,
                    wide: ov.wide,
                });
            }
            let lim = a - 0.05;
            let mut push: f64 = 0.0;
            for p in &mut lab.puffs {
                p.p = geom::add(p.p, geom::scale(p.v, dt));
                p.v = geom::scale(p.v, 1.0 - PUFF_DRAG * dt);
                for ax in 0..2 {
                    if p.p[ax].abs() > lim {
                        // fire splashes along a rope
                        p.p[ax] = lim * p.p[ax].signum();
                        p.v[ax] = 0.0;
                    }
                }
                let age = t - p.t0;
                let rad = (0.16 + 0.85 * age) * p.wide;
                if !held && geom::norm(geom::sub(foe, p.p)) < rad + ro * 0.7 {
                    lab.in_flame = true;
                    push = push.max(1.0 - 0.65 * age / PUFF_LIFE);
                }
            }
            lab.puffs.retain(|p| t - p.t0 < PUFF_LIFE);
            if push > 0.0 && !held && f.balls[o].stun <= 0.0 {
                // the stream leans on what stands in it: nobody walks up the fire
                let q = geom::add(foe, geom::scale(u, FLAME_PUSH * push * dt));
                f.balls[o].p = in_ring(f, q, ro);
            }
            if fx && (lit || !lab.puffs.is_empty()) {
                let bv = f.balls[k].v;
                f.ev(
                    "fx_fl",
                    k as i64,
                    vec![
                        fv(me[0]),
                        fv(me[1]),
                        fv(lab.th),
                        fv(bv[0]),
                        fv(bv[1]),
                        iv(i64::from(lit && !stunned)),
                        fv(ov.reach),
                        fv(ov.wide),
                        iv(ov.look),
                    ],
                );
            }
        }
        2 => {
            if let Some(mut b) = lab.burner {
                if t >= b.t_go {
                    if !b.lit {
                        b.lit = true;
                        b.last = me;
                        b.at = me;
                        b.th = ang(geom::sub(ahead(f, k, me, 0.25), me));
                        f.ev("burner_go", k as i64, vec![fv(b.t_end - t)]);
                    }
                    // it flies in straight lines: it leans toward an enemy still ahead, and comes off a rope like
                    // a ball off a cushion
                    let to = geom::sub(foe, b.at);
                    if geom::dot(to, dirv(b.th)) > 0.6 {
                        b.th = turn_to(b.th, ang(to), BURN_TURN.to_radians() * dt);
                    }
                    let mut h = dirv(b.th);
                    b.at = geom::add(b.at, geom::scale(h, BURN_SPEED * dt));
                    let lim = a - r - 0.02;
                    for ax in 0..2 {
                        if b.at[ax].abs() > lim {
                            b.at[ax] = lim * b.at[ax].signum();
                            h[ax] = -h[ax];
                            b.th = ang(h);
                            f.ev("fx_bank", k as i64, vec![fv(b.at[0]), fv(b.at[1])]);
                        }
                    }
                    let me = b.at;
                    f.balls[k].p = me;
                    f.balls[k].v = geom::scale(h, v_shared);
                    f.balls[k].boost = 0.0;
                    if geom::norm(geom::sub(me, b.last)) > 0.3 {
                        b.last = me;
                        lab.patches.push(Patch {
                            p: me,
                            t_end: t + 4.0 * beat,
                        });
                        f.ev("patch", k as i64, vec![fv(me[0]), fv(me[1]), fv(4.0 * beat)]);
                        if lab.patches.len() > 48 {
                            lab.patches.remove(0);
                        }
                    }
                    if !b.hit && !held && geom::norm(geom::sub(foe, me)) < r + ro + 0.08 {
                        b.hit = true;
                        let h = unit(f.balls[k].v);
                        if f.damage(k, o, DMG_RAM, "ram", foe, 0) {
                            let side = geom::dot(geom::sub(foe, me), perp(h));
                            let away = geom::add(geom::scale(perp(h), if side < 0.0 { -1.0 } else { 1.0 }), h);
                            f.knock(o, away, 2.3);
                        }
                    }
                    if fx {
                        let h = unit(f.balls[k].v);
                        f.ev("fx_jet", k as i64, vec![fv(me[0]), fv(me[1]), fv(h[0]), fv(h[1])]);
                    }
                }
                lab.burner = Some(b);
                if t >= b.t_end {
                    lab.burner = None;
                    f.ev("burner_off", k as i64, vec![fv(me[0]), fv(me[1])]);
                }
            }
            lab.patches.retain(|p| t < p.t_end);
        }
        3 => {
            if let Some(mut s) = lab.saw {
                if !s.locked {
                    let to = ahead(f, k, me, (s.t_go - t).max(0.0) + 0.08);
                    let u = unit(geom::sub(to, me));
                    let (far, _, _) = to_wall(me, u, a - r - 0.02);
                    s.from = me;
                    s.wall = far <= SAW_LEN;
                    s.to = geom::add(me, geom::scale(u, far.clamp(0.4, SAW_LEN)));
                    lab.th = ang(u);
                    if t >= s.t_lock {
                        s.locked = true;
                        let way = geom::sub(s.to, s.from);
                        tells::publish(
                            f,
                            k,
                            Shape::Line {
                                p0: s.from,
                                u: unit(way),
                                len: geom::norm(way) + 0.6,
                                half: 0.7,
                            },
                            s.t_go + 0.3,
                        );
                        f.ev(
                            "fx_saw_lock",
                            k as i64,
                            vec![fv(s.from[0]), fv(s.from[1]), fv(s.to[0]), fv(s.to[1])],
                        );
                    }
                }
                if t >= s.t_go {
                    let way = geom::sub(s.to, s.from);
                    let len = geom::norm(way).max(1e-6);
                    let u = unit(way);
                    if s.t_end == 0.0 {
                        s.t_end = s.t_go + len / SAW_SPEED;
                        f.ev(
                            "saw_go",
                            k as i64,
                            vec![
                                fv(s.from[0]),
                                fv(s.from[1]),
                                fv(s.to[0]),
                                fv(s.to[1]),
                                fv(len / SAW_SPEED),
                            ],
                        );
                    }
                    let q = clamp((t - s.t_go) / (s.t_end - s.t_go).max(1e-6), 0.0, 1.0);
                    let p = geom::add(s.from, geom::scale(way, q));
                    f.balls[k].p = p;
                    f.balls[k].v = geom::scale(u, v_shared);
                    f.balls[k].boost = 0.0;
                    if !s.caught && !held && geom::norm(geom::sub(foe, p)) < r + ro + 0.22 {
                        s.caught = true;
                        s.t_hit = t;
                        f.balls[o].held = true;
                    }
                    if s.caught {
                        // carried on the teeth
                        let at = in_ring(f, geom::add(p, geom::scale(u, r + ro + 0.04)), ro);
                        f.balls[o].p = at;
                        f.balls[o].v = geom::scale(u, v_shared);
                        if t >= s.t_hit && s.n < 6 {
                            s.t_hit = t + 0.045;
                            s.n += 1;
                            f.damage(k, o, DMG_GRIND, "saw", at, s.n);
                            f.ev("fx_grind", k as i64, vec![fv(at[0]), fv(at[1]), iv(s.n)]);
                        }
                    }
                }
                lab.saw = Some(s);
                if s.t_end > 0.0 && t >= s.t_end {
                    lab.saw = None;
                    let u = unit(geom::sub(s.to, s.from));
                    let mut slam = 0;
                    if s.caught {
                        let ball = &mut f.balls[o];
                        ball.held = false;
                        ball.stun = 0.0;
                        let at = ball.p;
                        if s.wall {
                            slam = 1;
                            f.damage(k, o, DMG_SAW_SLAM, "saw_slam", at, 0);
                            f.knock(o, geom::add(geom::scale(u, -1.0), geom::scale(perp(u), 0.6)), 2.4);
                        } else {
                            f.knock(o, u, 2.8);
                            f.flick.rope[k] = Some(flick::Rope {
                                t_end: t + 0.9,
                                ev_i: f.events.len(),
                                dmg: DMG_SAW_SLAM,
                            });
                        }
                    } else if s.wall {
                        // the saw bites the rope and has to be pulled out
                        lab.stuck_until = t + 0.8 * beat;
                    }
                    f.ev(
                        "saw_end",
                        k as i64,
                        vec![
                            iv(i64::from(s.caught)),
                            fv(s.to[0]),
                            fv(s.to[1]),
                            iv(slam),
                            iv(i64::from(s.wall)),
                        ],
                    );
                }
            }
        }
        4 => {
            if let Some(mut l) = lab.leader {
                if !l.locked {
                    let to = ahead(f, k, me, 0.12);
                    lab.th = turn_to(lab.th, ang(geom::sub(to, me)), 300.0_f64.to_radians() * dt);
                    if fx {
                        f.ev("fx_lead", k as i64, vec![fv(lab.th)]);
                    }
                    if t >= l.t_lock {
                        l.locked = true;
                        let u = dirv(lab.th);
                        let (far, _, _) = to_wall(me, u, a);
                        tells::publish(
                            f,
                            k,
                            Shape::Line {
                                p0: me,
                                u,
                                len: far,
                                half: BOLT_HALF + 0.2,
                            },
                            l.t_go,
                        );
                        f.ev("fx_bolt_lock", k as i64, vec![fv(lab.th), fv(l.t_go - t)]);
                    }
                }
                lab.leader = Some(l);
                if t >= l.t_go {
                    lab.leader = None;
                    let u = dirv(lab.th);
                    let (far, ax, side) = to_wall(me, u, a);
                    let end = geom::add(me, geom::scale(u, far));
                    let d = geom::sub(foe, me);
                    let along = geom::dot(d, u);
                    let off = geom::dot(d, perp(u)).abs();
                    let mut landed = false;
                    if !held && along > 0.0 && along < far + ro && off < BOLT_HALF + ro * 0.55 {
                        landed = f.damage(k, o, DMG_BOLT, "bolt", foe, 0);
                        if landed {
                            f.balls[o].stun = f.balls[o].stun.max(0.3 * beat);
                        }
                    }
                    lab.live = Some((ax, side, t + 1.5 * beat));
                    f.ev(
                        "bolt",
                        k as i64,
                        vec![
                            fv(me[0]),
                            fv(me[1]),
                            fv(end[0]),
                            fv(end[1]),
                            iv(i64::from(landed)),
                            iv(ax as i64),
                            fv(side),
                            fv(1.5 * beat),
                        ],
                    );
                }
            }
            if let Some((ax, side, until)) = lab.live {
                if t >= until {
                    lab.live = None;
                } else if !held && t >= lab.zap_ready && side * foe[ax] > a - ro - 0.1 {
                    lab.zap_ready = t + 0.5 * beat;
                    if f.damage(k, o, DMG_LIVE, "live_rope", foe, 0) {
                        let mut inward = [0.0, 0.0];
                        inward[ax] = -side;
                        f.knock(o, inward, 2.0);
                    }
                    f.ev(
                        "fx_rope_zap",
                        k as i64,
                        vec![fv(foe[0]), fv(foe[1]), iv(ax as i64), fv(side)],
                    );
                }
            }
        }
        5 => {
            let mut tws = std::mem::take(&mut lab.twisters);
            for tw in &mut tws {
                let foe = f.balls[o].p;
                if let Some((t0, n)) = tw.catch {
                    // it has the enemy: round and round, then out
                    let q = (t - t0) / beat;
                    let th = 15.0 * (t - t0);
                    let at = in_ring(f, geom::add(tw.p, geom::scale(dirv(th), 0.24)), ro);
                    f.balls[o].p = at;
                    f.balls[o].v = geom::scale(perp(dirv(th)), v_shared);
                    if n < 4 && q >= 0.2 * (n + 1) as f64 {
                        tw.catch = Some((t0, n + 1));
                        f.damage(k, o, DMG_SPIN, "twister", at, n + 1);
                        f.ev("fx_tw_hit", k as i64, vec![iv(tw.id), iv(n + 1), fv(at[0]), fv(at[1])]);
                    }
                    if q >= 1.0 {
                        let mut out = [0.0, 0.0];
                        let ax = usize::from(tw.p[0].abs() < tw.p[1].abs());
                        out[ax] = if tw.p[ax] < 0.0 { -1.0 } else { 1.0 };
                        let ball = &mut f.balls[o];
                        ball.held = false;
                        ball.stun = 0.0;
                        ball.p = in_ring_raw(tw.p, out, a - ro - 0.02);
                        ball.v = geom::scale(out, v_shared);
                        ball.boost = 3.0;
                        f.flick.rope[k] = Some(flick::Rope {
                            t_end: t + 1.2,
                            ev_i: f.events.len(),
                            dmg: DMG_TW_ROPE,
                        });
                        f.ev(
                            "tw_fling",
                            k as i64,
                            vec![iv(tw.id), fv(tw.p[0]), fv(tw.p[1]), fv(out[0]), fv(out[1])],
                        );
                        tw.t_die = t;
                    }
                } else if t >= tw.t_live {
                    let to = geom::sub(foe, tw.p);
                    let d = geom::norm(to);
                    let sway = 0.55 * dmath::sin(2.3 * t + tw.id as f64 * 1.7);
                    let u = unit(to);
                    let dir = unit(geom::add(u, geom::scale(perp(u), sway)));
                    tw.p = in_ring(f, geom::add(tw.p, geom::scale(dir, TW_PACE * v_shared * dt)), 0.45);
                    if !held && !f.balls[o].held && d < TW_PULL {
                        let pull = 0.5 + 1.7 * (1.0 - d / TW_PULL);
                        let p = geom::sub(foe, geom::scale(u, pull * dt));
                        f.balls[o].p = in_ring(f, p, ro);
                        if d < TW_CATCH {
                            tw.catch = Some((t, 0));
                            f.balls[o].held = true;
                            f.ev(
                                "tw_catch",
                                k as i64,
                                vec![iv(tw.id), fv(tw.p[0]), fv(tw.p[1]), fv(beat)],
                            );
                        }
                    }
                }
                if fx {
                    let state = if tw.catch.is_some() {
                        2
                    } else {
                        i64::from(t >= tw.t_live)
                    };
                    f.ev("fx_tw", k as i64, vec![iv(tw.id), fv(tw.p[0]), fv(tw.p[1]), iv(state)]);
                }
            }
            for tw in &tws {
                if t >= tw.t_die {
                    f.ev("fx_tw_gone", k as i64, vec![iv(tw.id), fv(tw.p[0]), fv(tw.p[1])]);
                }
            }
            tws.retain(|tw| t < tw.t_die);
            lab.twisters = tws;
        }
        _ => {
            let mut rks = std::mem::take(&mut lab.rockets);
            let mut gone: Vec<i64> = Vec::new();
            for rk in &mut rks {
                let foe = f.balls[o].p;
                rk.speed = (rk.speed + 7.5 * dt).min(7.6);
                if t < rk.t_home {
                    let aim = geom::add(foe, lead(f, rk.p, o, 0.15));
                    rk.th = turn_to(rk.th, ang(geom::sub(aim, rk.p)), RK_TURN.to_radians() * dt);
                }
                let u = dirv(rk.th);
                rk.p = geom::add(rk.p, geom::scale(u, rk.speed * dt));
                if t >= rk.t_tell {
                    rk.t_tell = t + 0.25 * beat;
                    tells::publish(
                        f,
                        k,
                        Shape::Line {
                            p0: rk.p,
                            u,
                            len: 1.8,
                            half: 0.45,
                        },
                        t + 0.3 * beat,
                    );
                }
                let d = geom::norm(geom::sub(foe, rk.p));
                let direct = !held && d < 0.16 + ro * 0.9;
                let out = rk.p[0].abs() > a - 0.08 || rk.p[1].abs() > a - 0.08;
                if direct || out || t >= rk.t_die {
                    let at = in_ring(f, rk.p, 0.08);
                    let mut landed = 0;
                    if !held && (direct || d < BLAST_R + ro * 0.35) {
                        let dmg = if direct { DMG_ROCKET } else { DMG_BLAST };
                        if f.damage(k, o, dmg, "rocket", foe, i64::from(direct)) {
                            landed = if direct { 2 } else { 1 };
                            let away = if d > 0.05 { geom::sub(foe, at) } else { u };
                            f.knock(o, away, if direct { 2.0 } else { 1.5 });
                        }
                    }
                    f.ev(
                        "boom",
                        k as i64,
                        vec![iv(rk.id), fv(at[0]), fv(at[1]), iv(landed), fv(BLAST_R), fv(rk.th)],
                    );
                    gone.push(rk.id);
                } else if fx {
                    f.ev("fx_rk", k as i64, vec![iv(rk.id), fv(rk.p[0]), fv(rk.p[1]), fv(rk.th)]);
                }
            }
            rks.retain(|rk| !gone.contains(&rk.id));
            lab.rockets = rks;
        }
    }
    f.brain.horn2[k] = lab;
}

/// `p` pushed a little along `out`, inside the square `lim`.
fn in_ring_raw(p: V2, out: V2, lim: f64) -> V2 {
    let q = geom::add(p, geom::scale(out, 0.3));
    [clamp(q[0], -lim, lim), clamp(q[1], -lim, lim)]
}

/// The footwork that belongs to each attack.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    let w = which(f);
    if w == 0 {
        return None;
    }
    let t = f.t;
    let lab = &f.brain.horn2[k];
    let stand = Want {
        dir: v.u,
        pace: 0.0,
        turn: 720.0,
        accel: 30.0,
        ropes: true,
    };
    Some(match w {
        // it walks its enemy down behind the fire, and backs round it while it breathes
        1 => {
            if lab.firing() {
                Want {
                    accel: 6.0,
                    ..blocks::keep(v, 2.2, 0.7)
                }
            } else {
                blocks::circle(v, 2.7, 0.95)
            }
        }
        // it flies: straight at where the enemy will be, past it, and round again
        2 => match lab.burner {
            Some(b) if t < b.t_go => Want { pace: 0.15, ..stand },
            Some(_) => Want {
                dir: unit(f.balls[k].v),
                pace: 1.0,
                turn: 720.0,
                accel: 30.0,
                ropes: false,
            },
            None => blocks::circle(v, 2.5, 0.9),
        },
        // it stalks, plants for the rev, and the lunge moves it
        3 => {
            if t < lab.stuck_until {
                stand
            } else if lab.saw.is_some() {
                Want { pace: 0.08, ..stand }
            } else {
                blocks::approach(v, 2.0, 1.15)
            }
        }
        // it circles fast and plants for the strike
        4 => match lab.leader {
            Some(l) if l.locked => Want { pace: 0.1, ..stand },
            _ => blocks::circle(v, 2.7, 1.15),
        },
        // it stands across the enemy from its nearest twister, so running from one is running at the other
        5 => {
            let near = lab
                .twisters
                .iter()
                .filter(|tw| tw.catch.is_none())
                .min_by(|x, y| geom::norm(geom::sub(x.p, v.foe)).total_cmp(&geom::norm(geom::sub(y.p, v.foe))))
                .copied();
            match near {
                Some(tw) => {
                    let lim = v.lim - 0.2;
                    let away = unit(geom::sub(v.foe, tw.p));
                    let spot = geom::add(v.foe, geom::scale(away, 2.3));
                    let spot = [clamp(spot[0], -lim, lim), clamp(spot[1], -lim, lim)];
                    let to = geom::sub(spot, v.me);
                    let far = geom::norm(to);
                    if far < 0.25 || v.dist < 1.5 {
                        blocks::keep(v, 2.3, 0.8)
                    } else {
                        Want {
                            dir: unit(to),
                            pace: clamp(far / 0.5, 0.3, 1.1),
                            turn: 480.0,
                            accel: 10.0,
                            ropes: true,
                        }
                    }
                }
                None => blocks::keep(v, 2.8, 0.9),
            }
        }
        // artillery: as far away as the ring allows
        _ => blocks::keep(v, 3.3, 1.0),
    })
}
