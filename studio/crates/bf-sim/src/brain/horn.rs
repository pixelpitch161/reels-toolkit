//! FRENCH HORN's second form, its rework of Dec 9, 2026 (design `docs/studio/2026-12-09-horn-rework-design.md`):
//! the flamethrower. A HORN fights this way in a rework fight whose `forms` gives it form 2; form 1 (its starter)
//! and every fight without `rework` keep the `echo` kind and the roster's abilities untouched. A form is frozen once
//! it is merged: a later rework of the Horn is a form 3 beside this file.
//!
//! - **The flamethrower** ([`tick`], [`step`]): the bell breathes fire for three beats and takes one beat of breath.
//!   The jet is a stream of puffs that reaches about three units; whoever stands in it burns on the sixteenth and
//!   keeps burning for a beat after, and the stream leans on them. The bell follows the enemy slowly (120 degrees a
//!   second) while it burns, so getting round the side of the jet is the answer.
//! - **Its footwork** ([`want`]): it stands off at the length of its flame and walks the jet onto the enemy; while
//!   it takes its breath it circles away.
//! - **STOPPED HORN, the backdraft**, **HORN RIP, the rocket rip** and **FLASHOVER** (FINAL FLICK's place, shown
//!   by that name in this form): [`specials`].
//!
//! The echo call is off for this form (the schedule's echo tick asks [`tick`] first); rings already in flight would
//! still fly, but this form never calls one. Events: `flame_on` (seconds, 0), `flame_off` (seconds), `fx_fl` (x, z,
//! the bell's angle, the ball's velocity x, z, 1 while it burns, 1.0, 1.0, 0: the reach, width and look the
//! try-outs could change, kept so the picture reads them as it did). Hits: `flame`, `burn`. The specials' events
//! are listed in [`specials`].

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, lead};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod specials;
#[cfg(test)]
mod tests;

/// The form of the Horn this file is.
pub const FORM: i64 = 2;

/// The name its low-HP move is shown by in this form (the roster's is FINAL FLICK, form 1's).
pub const LOW_NAME: &str = bf_core::roster::FLASHOVER;

/// The re-balance after the build: every damage number of this form (the jet's and the specials') times this, to
/// put it inside the ground rules' band (rule 9, GH5: 35% to 65% of its fights against the other fighters at even
/// handicaps). `ballfight pairs --only HORN --dmg 0.45 --seeds 6` at 0.64: it wins 57% of the fights that end in a
/// K.O. (12 seeds 56%), and 37% of them end without one. Untuned (1.0) it won 94%; 0.7 76%, 0.66 64%, 0.62 44%,
/// 0.6 34%. The try-outs' numbers are the ones before it.
pub(crate) const TUNE: f64 = 0.64;

/// Damage, in points of 100 (a fight of 1000 shows ten times these).
const DMG_FLAME: f64 = 0.85 * TUNE;
const DMG_BURN: f64 = 0.4 * TUNE;

/// The flamethrower: how fast the bell turns while it burns (degrees a second), a puff's speed, life and drag.
pub const FLAME_TURN: f64 = 120.0;
pub const PUFF_SPEED: f64 = 8.6;
pub const PUFF_LIFE: f64 = 0.52;
pub const PUFF_DRAG: f64 = 1.5;
/// How fast the stream pushes what stands in it.
const FLAME_PUSH: f64 = 3.1;
/// How long its jet reaches (for the enemy's brain), and half its width.
const JET_TELL: f64 = 3.0;
const JET_HALF: f64 = 0.55;

#[derive(Clone, Copy, Debug)]
struct Puff {
    p: V2,
    v: V2,
    t0: f64,
}

/// What the jet remembers.
#[derive(Clone, Debug, Default)]
pub struct Jet {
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
    /// Whether the jet is burning now, whatever the bar says (a special can hold it shut).
    lit: bool,
    /// What a special does to the jet for now.
    pub over: Over,
}

/// A special's hold on the flamethrower: [`specials::step`] sets it each step, and it lapses when it stops.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Over {
    /// The jet is shut.
    pub shut: bool,
    /// How fast the bell follows while it burns, degrees a second (0: its usual).
    pub turn: f64,
    /// The bell stays where it points.
    pub hold: bool,
}

impl Jet {
    /// Whether the jet burns now.
    pub fn firing(&self) -> bool {
        !self.over.shut && self.fire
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
}

/// What a HORN in its second form remembers, per fighter.
#[derive(Clone, Debug, Default)]
pub struct State {
    pub jet: Jet,
    pub sp: specials::Sp,
}

/// Whether fighter `k` is a HORN in this form.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].cfg.name == "HORN"
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    on(f, k) && matches!(kind, AbilityKind::Shield | AbilityKind::Haste | AbilityKind::Flick)
}

/// The name fighter `k`'s ability `ab` is shown by in this fight ([`bf_core::roster::shown_move`]): FLASHOVER for
/// this form's low move, else the roster's.
pub fn shown<'a>(f: &Fight, k: usize, ab: &'a AbilityCfg) -> &'a str {
    bf_core::roster::shown_move(&f.balls[k].cfg.name, f.rules.form(k), &ab.name)
}

pub(crate) fn fv(x: f64) -> Value {
    Value::Float(x)
}

pub(crate) fn iv(x: i64) -> Value {
    Value::Int(x)
}

pub(crate) fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

pub(crate) fn ang(v: V2) -> f64 {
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

fn in_ring(f: &Fight, p: V2, pad: f64) -> V2 {
    let lim = f.rules.a - pad;
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

pub(crate) fn ahead(f: &Fight, k: usize, from: V2, secs: f64) -> V2 {
    let o = 1 - k;
    in_ring(f, geom::add(f.balls[o].p, lead(f, from, o, secs)), f.rules.r)
}

/// The sixteenth (from the schedule's echo tick): the jet's bar and its burns, and the specials' fire on the floor.
/// `true` for a HORN in this form: the echo call is off.
pub fn tick(f: &mut Fight, k: usize, k16: i64) -> bool {
    if !on(f, k) {
        return false;
    }
    specials::tick(f, k, k16);
    let (t, beat) = (f.t, f.rules.beat);
    let o = 1 - k;
    let mut jet = std::mem::take(&mut f.brain.horn[k].jet);
    let on_beat = k16 % 4 == 0;
    if on_beat {
        jet.kb = k16.div_euclid(4);
        jet.t_kb = t;
    }
    let ph = jet.kb.rem_euclid(4);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let held = f.balls[o].held;
    // three beats of fire, one of breath
    if on_beat && ph == 0 {
        jet.fire = true;
    }
    if on_beat && ph == 3 {
        jet.fire = false;
    }
    if jet.firing() != jet.lit {
        jet.lit = jet.firing();
        if jet.lit {
            f.ev("flame_on", k as i64, vec![fv(3.0 * beat), iv(0)]);
        } else {
            f.ev("flame_off", k as i64, vec![fv(beat)]);
        }
    }
    if jet.lit {
        tells::publish(
            f,
            k,
            Shape::Line {
                p0: me,
                u: dirv(jet.th),
                len: JET_TELL,
                half: JET_HALF,
            },
            t + 0.3 * beat,
        );
    }
    if jet.in_flame && !held {
        jet.in_flame = false;
        if f.damage(k, o, DMG_FLAME, "flame", foe, 0) {
            jet.burn_until = t + 1.25 * beat;
        }
    } else if t < jet.burn_until && k16 % 2 == 0 && !held {
        f.damage(k, o, DMG_BURN, "burn", foe, 0);
    }
    jet.in_flame = false;
    f.brain.horn[k].jet = jet;
    true
}

/// Every step (after the echo kind's): the specials move and say what the jet does, then the jet burns.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    if !on(f, k) {
        return;
    }
    specials::step(f, k, dt);
    let o = 1 - k;
    let (t, r, a) = (f.t, f.rules.r, f.rules.a);
    let mut jet = std::mem::take(&mut f.brain.horn[k].jet);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let ro = radius(f, o);
    let held = f.balls[o].held;
    let stunned = f.balls[k].stun > 0.0;
    if !jet.th_set {
        jet.th_set = true;
        jet.th = ang(geom::sub(foe, me));
    }
    let fx = t >= jet.t_fx;
    if fx {
        jet.t_fx = t + 1.0 / 30.0 - 1e-9;
    }
    // the bell follows the enemy, slowly while it burns
    let to = ahead(f, k, me, 0.1);
    let ov = jet.over;
    let lit = jet.firing();
    if !ov.hold {
        let rate = if ov.turn > 0.0 {
            ov.turn
        } else if lit {
            FLAME_TURN
        } else {
            420.0
        };
        jet.th = turn_to(jet.th, ang(geom::sub(to, me)), rate * dmath::PI / 180.0 * dt);
    }
    let u = dirv(jet.th);
    if lit && !stunned && t >= jet.t_puff {
        jet.t_puff = t + 1.0 / 60.0 - 1e-9;
        jet.puffs.push(Puff {
            p: geom::add(me, geom::scale(u, r + 0.05)),
            v: geom::add(geom::scale(u, PUFF_SPEED), geom::scale(f.balls[k].v, 0.35)),
            t0: t,
        });
    }
    let lim = a - 0.05;
    let mut push: f64 = 0.0;
    for p in &mut jet.puffs {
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
        let rad = 0.16 + 0.85 * age;
        if !held && geom::norm(geom::sub(foe, p.p)) < rad + ro * 0.7 {
            jet.in_flame = true;
            push = push.max(1.0 - 0.65 * age / PUFF_LIFE);
        }
    }
    jet.puffs.retain(|p| t - p.t0 < PUFF_LIFE);
    if push > 0.0 && !held && f.balls[o].stun <= 0.0 {
        // the stream leans on what stands in it: nobody walks up the fire
        let q = geom::add(foe, geom::scale(u, FLAME_PUSH * push * dt));
        f.balls[o].p = in_ring(f, q, ro);
    }
    if fx && (lit || !jet.puffs.is_empty()) {
        let bv = f.balls[k].v;
        f.ev(
            "fx_fl",
            k as i64,
            vec![
                fv(me[0]),
                fv(me[1]),
                fv(jet.th),
                fv(bv[0]),
                fv(bv[1]),
                iv(i64::from(lit && !stunned)),
                fv(1.0),
                fv(1.0),
                iv(0),
            ],
        );
    }
    f.brain.horn[k].jet = jet;
}

/// A special fires. `true`: this form took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    takes(f, k, &ab.kind) && specials::fire(f, k, ab)
}

/// Whether the form's own special `ab` cannot start now: another has the bell.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    takes(f, k, &ab.kind) && f.brain.horn[k].sp.busy()
}

/// Its footwork: a special's when one asks, else the flamethrower's. It walks its enemy down behind the fire, and
/// backs round it while it breathes.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    if let Some(w) = specials::want(f, k, v) {
        return Some(w);
    }
    Some(if f.brain.horn[k].jet.firing() {
        Want {
            accel: 6.0,
            ..blocks::keep(v, 2.2, 0.7)
        }
    } else {
        blocks::circle(v, 2.7, 0.95)
    })
}
