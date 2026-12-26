#![allow(clippy::collapsible_if)]
//! The FRENCH HORN's three specials in its second form, built on the flamethrower (see [`super`]).
//!
//! - **STOPPED HORN, the backdraft** ([`fire`], [`step`]): the hand goes into the bell and the jet is shut. For two
//!   beats the pressure builds while the bell slowly follows the enemy (170 degrees a second); a beat and a half in
//!   it locks. Then it all comes out at once: a cone of fire out to 4.3 units that hits for 150 and throws the
//!   enemy into the ropes (40 more if they hit one).
//! - **HORN RIP, the rocket rip**: three straight dashes from rope to rope at full speed, the bell backward like a
//!   rocket. Each locks its line on the enemy, shows it, waits most of a beat, then goes. A hit rams for 70 and
//!   knocks the enemy aside; each dash leaves a trail of fire on the floor for three beats. It is drawn and heard
//!   through the afterburner's events (`burner`, `burner_go`, `fx_jet`, `fx_bank`, `burner_off`, `patch`).
//! - **FLASHOVER** (the low-HP move, FINAL FLICK's place): the ropes catch, then the floor burns inward. Only a
//!   circle in the middle is safe: it shrinks from 4.4 to 1.45 over four beats and holds for four; anyone outside
//!   it burns for 11 every eighth. The Horn walks to the middle and hoses the enemy out of the circle.
//!
//! Events: `backdraft` (seconds until it goes, until it locks), `bd_lock` (the bell's angle, seconds), `bd_go` (x,
//! z, angle, reach, half angle, 1 when it landed); `burner` (seconds until the first dash, in all), `rip_lock` (the
//! dash 0 to 2, from x, z, to x, z, seconds), `burner_go` (seconds), `fx_jet` (x, z, heading x, z), `fx_bank` (x,
//! z), `burner_off` (x, z), `patch` (x, z, seconds); `flash` (seconds until the floor burns, of the burning in, of
//! the hold, of dying, the safe circle's first and last radius), `flash_end` (seconds). Hits: `backdraft`, `ram`
//! (its dash in the last field), `trail`, `flashover`; the throw's rope counts as the flick's (`flick_rope`).

use bf_core::dmath;

use super::super::blocks::View;
use super::super::tells::{self, Shape};
use super::super::{Want, clamp, perp, unit};
use super::{Over, TUNE, ahead, ang, dirv, fv, iv};
use crate::abilities::flick;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

/// Damage, in points of 100 (a fight of 1000 shows ten times these).
const DMG_BACK: f64 = 15.0 * TUNE;
const DMG_BACK_ROPE: f64 = 4.0 * TUNE;
const DMG_RIP: f64 = 7.0 * TUNE;
const DMG_TRAIL: f64 = 1.5 * TUNE;
const DMG_FLASH: f64 = 1.1 * TUNE;

/// The backdraft: how far the blast goes, and half its angle.
pub const BACK_REACH: f64 = 4.3;
pub const BACK_HALF: f64 = 0.62;
/// The rocket rip: its speed, and a patch of its trail's radius.
const RIP_SPEED: f64 = 10.0;
pub const PATCH_R: f64 = 0.34;
/// Flashover: the middle that is left.
pub const FLASH_R0: f64 = 4.4;
pub const FLASH_R1: f64 = 1.45;

#[derive(Clone, Copy, Debug)]
struct Charge {
    t_lock: f64,
    t_go: f64,
    locked: bool,
}

#[derive(Clone, Copy, Debug)]
struct Patch {
    p: V2,
    t_end: f64,
}

#[derive(Clone, Copy, Debug)]
struct Dash {
    n: i64,
    t_lock: f64,
    t_go: f64,
    t_end: f64,
    from: V2,
    to: V2,
    locked: bool,
    going: bool,
    hit: bool,
    last: V2,
}

#[derive(Clone, Copy, Debug)]
struct Flash {
    t0: f64,
    /// The floor starts to burn, has burnt in, starts to die, is out.
    t_burn: f64,
    t_in: f64,
    t_hold: f64,
    t_end: f64,
}

/// What the specials remember.
#[derive(Clone, Debug, Default)]
pub struct Sp {
    t_fx: f64,
    charge: Option<Charge>,
    patches: Vec<Patch>,
    dash: Option<Dash>,
    flash: Option<Flash>,
}

impl Sp {
    /// A special has the bell: another cannot start until it is done.
    pub(crate) fn busy(&self) -> bool {
        self.charge.is_some() || self.dash.is_some()
    }
}

/// The angle from `a` to `b`, between minus pi and pi.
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

/// How far it is from `p` along the unit vector `u` to the square `lim`.
fn to_wall(p: V2, u: V2, lim: f64) -> f64 {
    let mut best = f64::MAX;
    for ax in 0..2 {
        if u[ax].abs() > 1e-6 {
            let d = (u[ax].signum() * lim - p[ax]) / u[ax];
            if d < best {
                best = d;
            }
        }
    }
    best
}

/// The enemy is thrown along `away`, and the rope it meets counts.
fn throw(f: &mut Fight, k: usize, away: V2, boost: f64, dmg: f64) {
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

/// A patch of the rocket rip's trail burns at `p` for `keep` seconds.
fn patch(f: &mut Fight, k: usize, sp: &mut Sp, p: V2, keep: f64) {
    sp.patches.push(Patch { p, t_end: f.t + keep });
    if sp.patches.len() > 60 {
        sp.patches.remove(0);
    }
    f.ev("patch", k as i64, vec![fv(p[0]), fv(p[1]), fv(keep)]);
}

/// A special fires. `true`: it was taken. (One that comes while another has the bell does nothing. Under the first
/// edition of the ground rules that happened, after it was announced; now it waits, [`super::taken`].)
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    let t = f.t;
    let beat = f.rules.beat;
    let me = f.balls[k].p;
    let mut sp = std::mem::take(&mut f.brain.horn[k].sp);
    if sp.busy() {
        f.brain.horn[k].sp = sp;
        return true;
    }
    match ab.kind {
        AbilityKind::Shield => {
            sp.charge = Some(Charge {
                t_lock: t + 1.5 * beat,
                t_go: t + 2.0 * beat,
                locked: false,
            });
            f.ev("backdraft", k as i64, vec![fv(2.0 * beat), fv(1.5 * beat)]);
        }
        AbilityKind::Haste => {
            sp.dash = Some(Dash {
                n: 0,
                t_lock: t + 0.4 * beat,
                t_go: t + beat,
                t_end: 0.0,
                from: me,
                to: me,
                locked: false,
                going: false,
                hit: false,
                last: me,
            });
            f.ev("burner", k as i64, vec![fv(beat), fv(3.0 * beat)]);
        }
        AbilityKind::Flick => {
            sp.flash = Some(Flash {
                t0: t,
                t_burn: t + beat,
                t_in: t + 5.0 * beat,
                t_hold: t + 9.0 * beat,
                t_end: t + 10.0 * beat,
            });
            f.ev(
                "flash",
                k as i64,
                vec![
                    fv(beat),
                    fv(4.0 * beat),
                    fv(4.0 * beat),
                    fv(beat),
                    fv(FLASH_R0),
                    fv(FLASH_R1),
                ],
            );
        }
        _ => {}
    }
    f.brain.horn[k].sp = sp;
    true
}

/// The sixteenth: fire on the floor burns on the grid.
pub fn tick(f: &mut Fight, k: usize, k16: i64) {
    let o = 1 - k;
    let t = f.t;
    let foe = f.balls[o].p;
    let ro = radius(f, o);
    if f.balls[o].held {
        return;
    }
    let sp = &f.brain.horn[k].sp;
    // the rocket rip's trail: one burn an eighth
    let trail = k16 % 2 == 0
        && sp
            .patches
            .iter()
            .any(|p| geom::norm(geom::sub(foe, p.p)) < PATCH_R + ro * 0.5);
    let mut flash = false;
    if let Some(fl) = sp.flash {
        if t >= fl.t_burn && t < fl.t_hold {
            let q = clamp((t - fl.t_burn) / (fl.t_in - fl.t_burn), 0.0, 1.0);
            let safe = FLASH_R0 + (FLASH_R1 - FLASH_R0) * q;
            flash = geom::norm(foe) > safe + 0.1;
        }
    }
    if trail {
        f.damage(k, o, DMG_TRAIL, "trail", foe, 0);
    }
    if flash {
        f.damage(k, o, DMG_FLASH, "flashover", foe, 0);
    }
}

/// Every step, before the flamethrower's own: the specials move, and say what the jet does meanwhile.
#[allow(clippy::too_many_lines)]
pub fn step(f: &mut Fight, k: usize, _dt: f64) {
    let o = 1 - k;
    let (t, r, beat, a) = (f.t, f.rules.r, f.rules.beat, f.rules.a);
    let v_shared = f.rules.v;
    let mut sp = std::mem::take(&mut f.brain.horn[k].sp);
    let mut ov = Over::default();
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let ro = radius(f, o);
    let held = f.balls[o].held;
    let fx = t >= sp.t_fx;
    if fx {
        sp.t_fx = t + 1.0 / 30.0 - 1e-9;
    }
    let bell = f.brain.horn[k].jet.bell();

    // ---- STOPPED HORN: the backdraft
    if let Some(mut c) = sp.charge {
        ov.shut = true;
        if c.locked {
            ov.hold = true;
        } else {
            ov.turn = 170.0;
            if t >= c.t_lock {
                c.locked = true;
                ov.hold = true;
                tells::publish(
                    f,
                    k,
                    Shape::Line {
                        p0: me,
                        u: dirv(bell),
                        len: BACK_REACH,
                        half: 1.5,
                    },
                    c.t_go,
                );
                f.ev("bd_lock", k as i64, vec![fv(bell), fv(c.t_go - t)]);
            }
        }
        if t >= c.t_go {
            let to = geom::sub(foe, me);
            let d = geom::norm(to);
            let off = dang(bell, ang(to)).abs();
            let hit = !held && d < BACK_REACH + ro * 0.5 && (off < BACK_HALF + ro / d.max(0.6) * 0.5);
            let landed = hit && f.damage(k, o, DMG_BACK, "backdraft", foe, 0);
            if landed {
                f.balls[o].stun = f.balls[o].stun.max(0.3 * beat);
                throw(
                    f,
                    k,
                    geom::add(unit(to), geom::scale(dirv(bell), 0.6)),
                    3.4,
                    DMG_BACK_ROPE,
                );
            }
            f.ev(
                "bd_go",
                k as i64,
                vec![
                    fv(me[0]),
                    fv(me[1]),
                    fv(bell),
                    fv(BACK_REACH),
                    fv(BACK_HALF),
                    iv(i64::from(landed)),
                ],
            );
            sp.charge = None;
        } else {
            sp.charge = Some(c);
        }
    }

    // ---- HORN RIP: the rocket rip
    if let Some(mut d) = sp.dash {
        ov.shut = true;
        let mut done = false;
        if !d.locked {
            let u = unit(geom::sub(ahead(f, k, me, (d.t_go - t).max(0.0) + 0.1), me));
            let far = to_wall(me, u, a - r - 0.02).clamp(0.5, 7.0);
            d.from = me;
            d.to = geom::add(me, geom::scale(u, far));
            // the bell points the other way: the fire is what pushes
            f.brain.horn[k].jet.aim(ang(u) + dmath::PI);
            ov.hold = true;
            if t >= d.t_lock {
                d.locked = true;
                tells::publish(
                    f,
                    k,
                    Shape::Line {
                        p0: d.from,
                        u,
                        len: far + 0.5,
                        half: 0.7,
                    },
                    d.t_go + 0.3,
                );
                f.ev(
                    "rip_lock",
                    k as i64,
                    vec![
                        iv(d.n),
                        fv(d.from[0]),
                        fv(d.from[1]),
                        fv(d.to[0]),
                        fv(d.to[1]),
                        fv(d.t_go - t),
                    ],
                );
            }
        } else {
            ov.hold = true;
        }
        if t >= d.t_go {
            let way = geom::sub(d.to, d.from);
            let len = geom::norm(way).max(1e-6);
            let u = unit(way);
            if !d.going {
                d.going = true;
                d.t_end = t + len / RIP_SPEED;
                d.last = me;
                f.ev("burner_go", k as i64, vec![fv(d.t_end - t)]);
            }
            let q = clamp((t - d.t_go) / (d.t_end - d.t_go).max(1e-6), 0.0, 1.0);
            let p = geom::add(d.from, geom::scale(way, q));
            f.balls[k].p = p;
            f.balls[k].v = geom::scale(u, v_shared);
            f.balls[k].boost = 0.0;
            if geom::norm(geom::sub(p, d.last)) > 0.3 {
                d.last = p;
                patch(f, k, &mut sp, p, 3.0 * beat);
            }
            if !d.hit && !held && geom::norm(geom::sub(foe, p)) < r + ro + 0.1 {
                d.hit = true;
                if f.damage(k, o, DMG_RIP, "ram", foe, d.n) {
                    let side = geom::dot(geom::sub(foe, p), perp(u));
                    let away = geom::add(
                        geom::scale(perp(u), if side < 0.0 { -1.0 } else { 1.0 }),
                        geom::scale(u, 0.25),
                    );
                    f.knock(o, away, 3.0);
                }
            }
            if fx {
                f.ev("fx_jet", k as i64, vec![fv(p[0]), fv(p[1]), fv(u[0]), fv(u[1])]);
            }
            if t >= d.t_end {
                f.ev("fx_bank", k as i64, vec![fv(p[0]), fv(p[1])]);
                f.ev("burner_off", k as i64, vec![fv(p[0]), fv(p[1])]);
                if d.n < 2 {
                    d = Dash {
                        n: d.n + 1,
                        t_lock: t + 0.25 * beat,
                        t_go: t + 0.85 * beat,
                        t_end: 0.0,
                        from: p,
                        to: p,
                        locked: false,
                        going: false,
                        hit: false,
                        last: p,
                    };
                } else {
                    done = true;
                }
            }
        }
        sp.dash = if done { None } else { Some(d) };
    }

    // ---- FLASHOVER
    if let Some(fl) = sp.flash {
        if t >= fl.t_end {
            sp.flash = None;
            f.ev("flash_end", k as i64, vec![fv(t - fl.t0)]);
        }
    }

    sp.patches.retain(|p| t < p.t_end);
    f.brain.horn[k].jet.over = ov;
    f.brain.horn[k].sp = sp;
}

/// The footwork a special asks for, if one does.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    let t = f.t;
    let sp = &f.brain.horn[k].sp;
    let stand = Want {
        dir: v.u,
        pace: 0.0,
        turn: 720.0,
        accel: 30.0,
        ropes: true,
    };
    if sp.charge.is_some() {
        return Some(Want { pace: 0.12, ..stand });
    }
    if let Some(d) = sp.dash {
        return Some(if d.going {
            Want {
                dir: unit(f.balls[k].v),
                pace: 1.0,
                turn: 720.0,
                accel: 30.0,
                ropes: false,
            }
        } else {
            Want { pace: 0.1, ..stand }
        });
    }
    if let Some(fl) = sp.flash {
        if t < fl.t_hold {
            // it takes the middle and hoses the enemy out of it
            let to = geom::scale(v.me, -1.0);
            let far = geom::norm(to);
            return Some(Want {
                dir: if far > 1e-6 { unit(to) } else { v.u },
                pace: clamp((far - 0.35) / 0.6, 0.0, 1.0),
                turn: 540.0,
                accel: 12.0,
                ropes: true,
            });
        }
    }
    None
}
