#![allow(clippy::collapsible_if)]
//! FRENCH HORN's rework, round 3: its three specials, built on the flamethrower Aedan picked (`RA1`). A HORN in a
//! form past its merged one, in a fight whose `lab` rule names `RA1` and one of these codes, fires that idea in
//! place of the special it has today. Nothing here is the HORN's form 2 yet: the picks are built from this.
//!
//! STOPPED HORN (the hand goes in the bell):
//! - `RS1` backdraft: the hand shuts the flame in for two beats, then lets it all go at once in a wide blast.
//! - `RS2` the blue flame: the stopped bell pinches the jet to a thin blue lance that reaches the far rope.
//! - `RS3` the wall of fire: a wall stands up across the ring behind the enemy and pens it in front of the jet.
//! - `RS4` fireballs: three stopped notes, three balls of fire that bank off the ropes and leave burning pools.
//!
//! HORN RIP (a run up the harmonics):
//! - `RR1` the ring of fire: it plants and spins the jet through two whole turns.
//! - `RR2` the rocket rip: the bell turns backward and it rides its own flame, rope to rope, three times.
//! - `RR3` fire rain: it fires six shots up into the dark, and they come down where the enemy is going.
//!
//! FINAL FLICK:
//! - `RF1` flashover: the ropes catch, and the floor burns inward until only the middle is left.
//! - `RF2` valve oil: it flicks oil over the enemy; an oiled enemy burns far worse, and goes up when lit.
//! - `RF3` the fire whip: the jet becomes a whip that cracks three times and flings what its tip finds.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::horn2::{self, Over};
use super::lab::has;
use super::tells::{self, Shape};
use super::{Want, clamp, lead, perp, unit};
use crate::abilities::flick;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

/// Damage, in points of 100 (a fight of 1000 shows ten times these).
const DMG_BACK: f64 = 15.0;
const DMG_BACK_ROPE: f64 = 4.0;
const DMG_WALL: f64 = 2.0;
const DMG_BALL: f64 = 6.0;
const DMG_POOL: f64 = 1.4;
const DMG_RIP: f64 = 7.0;
const DMG_TRAIL: f64 = 1.5;
const DMG_RAIN: f64 = 6.5;
const DMG_FLASH: f64 = 1.1;
const DMG_IGNITE: f64 = 8.0;
const DMG_WHIP: f64 = 8.5;
const DMG_WHIP_ROPE: f64 = 3.5;

/// The backdraft: how far the blast goes, and half its angle.
pub const BACK_REACH: f64 = 4.3;
pub const BACK_HALF: f64 = 0.62;
/// The blue flame.
const BLUE_REACH: f64 = 2.0;
const BLUE_WIDE: f64 = 0.45;
const BLUE_DMG: f64 = 2.2;
/// A fireball.
const BALL_SPEED: f64 = 7.5;
pub const BALL_R: f64 = 0.32;
/// The ring of fire.
const SPIN_REACH: f64 = 1.25;
const SPIN_DMG: f64 = 3.0;
/// The rocket rip.
const RIP_SPEED: f64 = 10.0;
/// Fire rain.
pub const RAIN_R: f64 = 0.8;
/// How far from the middle of the cage the ring of five lands.
pub const RAIN_RING: f64 = 1.3;
/// Flashover: the middle that is left.
pub const FLASH_R0: f64 = 4.4;
pub const FLASH_R1: f64 = 1.45;
/// Valve oil.
pub const OIL_REACH: f64 = 3.9;
pub const OIL_HALF: f64 = 0.5;
const OIL_MORE: f64 = 2.5;
/// The whip: its tip works from here to here, over this half angle.
pub const WHIP_R0: f64 = 1.8;
pub const WHIP_R1: f64 = 4.9;
pub const WHIP_HALF: f64 = 0.95;

#[derive(Clone, Copy, Debug)]
struct Charge {
    t_lock: f64,
    t_go: f64,
    locked: bool,
}

#[derive(Clone, Copy, Debug)]
struct Wall {
    a: V2,
    b: V2,
    /// The unit normal, and which side of it the enemy is kept on.
    n: V2,
    side: f64,
    t_up: f64,
    t_end: f64,
    up: bool,
    touch: bool,
}

#[derive(Clone, Copy, Debug)]
struct FBall {
    id: i64,
    p: V2,
    v: V2,
    banks: i64,
    t_end: f64,
}

#[derive(Clone, Copy, Debug)]
struct Pool {
    p: V2,
    r: f64,
    t_end: f64,
    trail: bool,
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
struct Drop {
    id: i64,
    at: V2,
    t_land: f64,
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

#[derive(Clone, Copy, Debug)]
struct Spray {
    t_lock: f64,
    t_go: f64,
    locked: bool,
}

#[derive(Clone, Copy, Debug)]
struct Whip {
    n: i64,
    t_tell: f64,
    t_go: f64,
    th: f64,
    told: bool,
}

/// What the round-3 specials remember.
#[derive(Clone, Debug, Default)]
pub struct Sp {
    next_id: i64,
    t_fx: f64,
    charge: Option<Charge>,
    blue_until: f64,
    wall: Option<Wall>,
    shots: i64,
    shot_next: f64,
    balls: Vec<FBall>,
    pools: Vec<Pool>,
    spin_from: f64,
    spin_until: f64,
    spin_dir: f64,
    dash: Option<Dash>,
    rain_left: i64,
    rain_next: f64,
    /// The middle of the cage of fire.
    rain_c: V2,
    drops: Vec<Drop>,
    flash: Option<Flash>,
    spray: Option<Spray>,
    oiled_until: f64,
    oil_fresh: bool,
    /// The jet stays shut this long after the throw, so the oil is seen before it is lit.
    oil_wait: f64,
    /// The oil on the floor: from, along, until.
    slick: Option<(V2, f64, f64)>,
    whip: Option<Whip>,
}

impl Sp {
    /// A special has the bell: another cannot start until it is done.
    fn busy(&self, t: f64) -> bool {
        self.charge.is_some()
            || t < self.blue_until
            || self.shots > 0
            || t < self.spin_until
            || self.dash.is_some()
            || self.rain_left > 0
            || self.spray.is_some()
            || self.whip.is_some()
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

/// Whether fighter `k` is a HORN trying out the flamethrower, so these specials are its own.
pub fn on(f: &Fight, k: usize) -> bool {
    super::horn::on(f, k) && horn2::which(f) == 1
}

/// Whether this fight tries out an idea for the special of this kind.
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    if !on(f, k) {
        return false;
    }
    let codes: &[&str] = match kind {
        AbilityKind::Shield => &["RS1", "RS2", "RS3", "RS4"],
        AbilityKind::Haste => &["RR1", "RR2", "RR3"],
        AbilityKind::Flick => &["RF1", "RF2", "RF3"],
        _ => &[],
    };
    codes.iter().any(|c| has(f, c))
}

fn in_ring(f: &Fight, p: V2, pad: f64) -> V2 {
    let lim = f.rules.a - pad;
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

fn ahead(f: &Fight, k: usize, from: V2, secs: f64) -> V2 {
    let o = 1 - k;
    in_ring(f, geom::add(f.balls[o].p, lead(f, from, o, secs)), f.rules.r)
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

fn pool(f: &mut Fight, k: usize, sp: &mut Sp, p: V2, r: f64, keep: f64, trail: bool) {
    sp.pools.push(Pool {
        p,
        r,
        t_end: f.t + keep,
        trail,
    });
    if sp.pools.len() > 60 {
        sp.pools.remove(0);
    }
    if trail {
        f.ev("patch", k as i64, vec![fv(p[0]), fv(p[1]), fv(keep)]);
    } else {
        f.ev("pool", k as i64, vec![fv(p[0]), fv(p[1]), fv(r), fv(keep)]);
    }
}

/// How much worse fire is for the enemy of `k` now (valve oil).
pub fn soaked(f: &Fight, k: usize) -> f64 {
    if f.t < f.brain.horn3[k].oiled_until {
        OIL_MORE
    } else {
        1.0
    }
}

/// The jet has just burnt the enemy of `k`: oil on it goes up, and so does the oil on the floor.
pub fn caught_fire(f: &mut Fight, k: usize) {
    let t = f.t;
    if !(f.brain.horn3[k].oil_fresh && t < f.brain.horn3[k].oiled_until) {
        return;
    }
    let o = 1 - k;
    let beat = f.rules.beat;
    let foe = f.balls[o].p;
    let mut sp = std::mem::take(&mut f.brain.horn3[k]);
    sp.oil_fresh = false;
    f.ev("ignite", k as i64, vec![fv(foe[0]), fv(foe[1])]);
    f.damage(k, o, DMG_IGNITE, "ignite", foe, 0);
    if let Some((from, th, _)) = sp.slick.take() {
        let u = dirv(th);
        for d in [1.1, 1.9, 2.7, 3.5] {
            let p = in_ring(f, geom::add(from, geom::scale(u, d)), 0.3);
            pool(f, k, &mut sp, p, 0.5, 3.0 * beat, false);
        }
        f.ev("slick_lit", k as i64, vec![]);
    }
    f.brain.horn3[k] = sp;
}

/// A special fires. `true`: one of these ideas took it.
#[allow(clippy::too_many_lines)]
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let o = 1 - k;
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let mut sp = std::mem::take(&mut f.brain.horn3[k]);
    if sp.busy(t) {
        f.brain.horn3[k] = sp;
        return true;
    }
    match ab.kind {
        AbilityKind::Shield => {
            if has(f, "RS1") {
                sp.charge = Some(Charge {
                    t_lock: t + 1.5 * beat,
                    t_go: t + 2.0 * beat,
                    locked: false,
                });
                f.ev("backdraft", k as i64, vec![fv(2.0 * beat), fv(1.5 * beat)]);
            } else if has(f, "RS2") {
                sp.blue_until = t + 4.0 * beat;
                f.ev("blue", k as i64, vec![fv(4.0 * beat)]);
            } else if has(f, "RS3") {
                // across the ring just behind the enemy, from rope to rope
                let u = unit(geom::sub(foe, me));
                let c = in_ring(f, geom::add(foe, geom::scale(u, 1.1)), 0.25);
                let along = perp(u);
                let lim = a - 0.05;
                let pa = geom::add(c, geom::scale(along, to_wall(c, along, lim)));
                let back = geom::scale(along, -1.0);
                let pb = geom::add(c, geom::scale(back, to_wall(c, back, lim)));
                sp.wall = Some(Wall {
                    a: pa,
                    b: pb,
                    n: u,
                    side: -1.0,
                    t_up: t + beat,
                    t_end: t + 7.0 * beat,
                    up: false,
                    touch: false,
                });
                tells::publish(
                    f,
                    k,
                    Shape::Line {
                        p0: pa,
                        u: unit(geom::sub(pb, pa)),
                        len: geom::norm(geom::sub(pb, pa)),
                        half: 0.4,
                    },
                    t + beat,
                );
                f.ev(
                    "fwall",
                    k as i64,
                    vec![fv(pa[0]), fv(pa[1]), fv(pb[0]), fv(pb[1]), fv(beat), fv(6.0 * beat)],
                );
            } else {
                sp.shots = 3;
                sp.shot_next = t;
                f.ev("fireballs", k as i64, vec![fv(3.0 * beat)]);
            }
        }
        AbilityKind::Haste => {
            if has(f, "RR1") {
                sp.spin_from = t + 0.5 * beat;
                sp.spin_until = t + 2.5 * beat;
                // it turns the way that reaches the enemy last, so the enemy sees it coming
                let side = geom::dot(geom::sub(foe, me), perp(dirv(f.brain.horn2[k].bell())));
                sp.spin_dir = if side >= 0.0 { -1.0 } else { 1.0 };
                tells::publish(
                    f,
                    k,
                    Shape::Circle {
                        c: me,
                        r: 3.0 * SPIN_REACH,
                    },
                    t + 0.5 * beat,
                );
                f.ev("spin", k as i64, vec![fv(0.5 * beat), fv(2.0 * beat), fv(sp.spin_dir)]);
            } else if has(f, "RR2") {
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
            } else {
                sp.rain_left = 6;
                sp.rain_next = t;
                f.ev("rain", k as i64, vec![fv(3.0 * beat)]);
            }
        }
        AbilityKind::Flick => {
            if has(f, "RF1") {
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
            } else if has(f, "RF2") {
                sp.spray = Some(Spray {
                    t_lock: t + 0.5 * beat,
                    t_go: t + 0.75 * beat,
                    locked: false,
                });
                f.ev("oil_aim", k as i64, vec![fv(0.75 * beat)]);
            } else {
                sp.whip = Some(Whip {
                    n: 0,
                    t_tell: t,
                    t_go: t + 0.75 * beat,
                    th: 0.0,
                    told: false,
                });
                f.ev("whip", k as i64, vec![fv(3.75 * beat)]);
            }
        }
        _ => {}
    }
    f.brain.horn3[k] = sp;
    true
}

/// The sixteenth: fire that burns on the grid.
pub fn tick(f: &mut Fight, k: usize, k16: i64) {
    if !on(f, k) {
        return;
    }
    let o = 1 - k;
    let t = f.t;
    let foe = f.balls[o].p;
    let ro = radius(f, o);
    if f.balls[o].held {
        return;
    }
    let mut sp = std::mem::take(&mut f.brain.horn3[k]);
    if k16 % 2 == 0 {
        // a pool or a trail: one burn an eighth, whichever it stands in
        let mut kind = None;
        for p in &sp.pools {
            if geom::norm(geom::sub(foe, p.p)) < p.r + ro * 0.5 {
                kind = Some(if p.trail {
                    ("trail", DMG_TRAIL)
                } else {
                    ("pool", DMG_POOL)
                });
            }
        }
        if let Some((name, dmg)) = kind {
            f.damage(k, o, dmg, name, foe, 0);
        }
        if let Some(w) = sp.wall.as_mut() {
            if w.touch {
                w.touch = false;
                f.damage(k, o, DMG_WALL, "firewall", foe, 0);
            }
        }
    }
    if let Some(fl) = sp.flash {
        if t >= fl.t_burn && t < fl.t_hold {
            let q = clamp((t - fl.t_burn) / (fl.t_in - fl.t_burn), 0.0, 1.0);
            let safe = FLASH_R0 + (FLASH_R1 - FLASH_R0) * q;
            if geom::norm(foe) > safe + 0.1 {
                f.damage(k, o, DMG_FLASH, "flashover", foe, 0);
            }
        }
    }
    f.brain.horn3[k] = sp;
}

/// Every step, before the flamethrower's own: the specials move, and say what the jet does meanwhile.
#[allow(clippy::too_many_lines)]
pub fn step(f: &mut Fight, k: usize, _dt: f64) {
    if !on(f, k) {
        return;
    }
    let dt = f.rules.dt;
    let o = 1 - k;
    let (t, r, beat, a) = (f.t, f.rules.r, f.rules.beat, f.rules.a);
    let v_shared = f.rules.v;
    let mut sp = std::mem::take(&mut f.brain.horn3[k]);
    let mut ov = Over::default();
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let ro = radius(f, o);
    let held = f.balls[o].held;
    let fx = t >= sp.t_fx;
    if fx {
        sp.t_fx = t + 1.0 / 30.0 - 1e-9;
    }
    let bell = f.brain.horn2[k].bell();

    // ---- RS1 backdraft
    if let Some(mut c) = sp.charge {
        ov.mode = 1;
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

    // ---- RS2 the blue flame
    if t < sp.blue_until {
        ov.mode = 2;
        ov.reach = BLUE_REACH;
        ov.wide = BLUE_WIDE;
        ov.turn = 190.0;
        ov.dmg = BLUE_DMG;
        ov.look = 1;
    }

    // ---- RS3 the wall of fire
    if let Some(mut w) = sp.wall {
        if t >= w.t_end {
            f.ev("fwall_end", k as i64, vec![]);
            sp.wall = None;
        } else {
            if t >= w.t_up {
                if !w.up {
                    w.up = true;
                    let s = geom::dot(geom::sub(foe, w.a), w.n);
                    w.side = if s >= 0.0 { 1.0 } else { -1.0 };
                    f.ev("fwall_up", k as i64, vec![fv(w.t_end - t)]);
                }
                // nobody walks through it: the enemy stays on its side, and burns where it leans on it
                let way = geom::sub(w.b, w.a);
                let len = geom::norm(way).max(1e-6);
                let al = geom::dot(geom::sub(foe, w.a), geom::scale(way, 1.0 / len));
                let s = geom::dot(geom::sub(foe, w.a), w.n) * w.side;
                let gap = ro + 0.14;
                if !held && al > -0.2 && al < len + 0.2 && s < gap + 0.06 {
                    w.touch = true;
                    if s < gap {
                        let q = geom::add(foe, geom::scale(w.n, w.side * (gap - s)));
                        f.balls[o].p = in_ring(f, q, ro);
                    }
                }
            }
            sp.wall = Some(w);
        }
    }

    // ---- RS4 fireballs
    if sp.shots > 0 {
        ov.mode = 1;
        if t >= sp.shot_next {
            let far = geom::norm(geom::sub(foe, me));
            let u = unit(geom::sub(ahead(f, k, me, far / BALL_SPEED), me));
            let id = sp.id();
            let p = geom::add(me, geom::scale(u, r + 0.3));
            sp.balls.push(FBall {
                id,
                p,
                v: geom::scale(u, BALL_SPEED),
                banks: 0,
                t_end: t + 2.5 * beat,
            });
            f.brain.horn2[k].aim(ang(u));
            f.ev("fireball", k as i64, vec![iv(id), fv(p[0]), fv(p[1]), fv(ang(u))]);
            sp.shots -= 1;
            sp.shot_next = t + beat;
        }
    }
    if !sp.balls.is_empty() {
        let mut balls = std::mem::take(&mut sp.balls);
        let lim = a - 0.25;
        let mut gone = Vec::new();
        for b in &mut balls {
            b.p = geom::add(b.p, geom::scale(b.v, dt));
            let mut burst = t >= b.t_end;
            let mut landed = false;
            for ax in 0..2 {
                if b.p[ax].abs() > lim {
                    b.p[ax] = lim * b.p[ax].signum();
                    b.v[ax] = -b.v[ax];
                    b.banks += 1;
                    if b.banks > 2 {
                        burst = true;
                    } else {
                        f.ev("fb_bank", k as i64, vec![iv(b.id), fv(b.p[0]), fv(b.p[1])]);
                    }
                }
            }
            if !held && geom::norm(geom::sub(foe, b.p)) < BALL_R + ro * 0.85 {
                landed = f.damage(k, o, DMG_BALL, "fireball", foe, 0);
                burst = true;
            }
            if burst {
                f.ev(
                    "fb_burst",
                    k as i64,
                    vec![iv(b.id), fv(b.p[0]), fv(b.p[1]), iv(i64::from(landed))],
                );
                let at = in_ring(f, b.p, 0.3);
                pool(f, k, &mut sp, at, 0.55, 3.0 * beat, false);
                gone.push(b.id);
            } else if fx {
                f.ev(
                    "fx_fb",
                    k as i64,
                    vec![iv(b.id), fv(b.p[0]), fv(b.p[1]), fv(b.v[0]), fv(b.v[1])],
                );
            }
        }
        balls.retain(|b| !gone.contains(&b.id));
        sp.balls = balls;
    }

    // ---- RR1 the ring of fire
    if t < sp.spin_until {
        if t < sp.spin_from {
            ov.mode = 1;
            ov.hold = true;
        } else {
            ov.mode = 2;
            ov.spin = sp.spin_dir * dmath::TAU / beat;
            ov.reach = SPIN_REACH;
            ov.dmg = SPIN_DMG;
        }
    }

    // ---- RR2 the rocket rip
    if let Some(mut d) = sp.dash {
        ov.mode = 1;
        let mut done = false;
        if !d.locked {
            let u = unit(geom::sub(ahead(f, k, me, (d.t_go - t).max(0.0) + 0.1), me));
            let far = to_wall(me, u, a - r - 0.02).clamp(0.5, 7.0);
            d.from = me;
            d.to = geom::add(me, geom::scale(u, far));
            // the bell points the other way: the fire is what pushes
            f.brain.horn2[k].aim(ang(u) + dmath::PI);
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
                pool(f, k, &mut sp, p, horn2::PATCH_R, 3.0 * beat, true);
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

    // ---- RR3 fire rain
    if sp.rain_left > 0 {
        ov.mode = 1;
        ov.hold = true;
        if t >= sp.rain_next {
            let id = sp.id();
            // five come down in a ring round where the enemy is, a cage of fire; the sixth lands in the middle
            let n = 6 - sp.rain_left;
            if n == 0 {
                sp.rain_c = in_ring(f, ahead(f, k, me, 0.5), 1.2);
            }
            let (c, fall) = if n < 5 {
                let an = 0.6 + n as f64 * dmath::TAU * 2.0 / 5.0;
                (geom::add(sp.rain_c, geom::scale(dirv(an), RAIN_RING)), 1.5 * beat)
            } else {
                (ahead(f, k, me, 0.6 * beat), beat)
            };
            let at = in_ring(f, c, 0.4);
            sp.drops.push(Drop {
                id,
                at,
                t_land: t + fall,
            });
            tells::publish(f, k, Shape::Circle { c: at, r: RAIN_R }, t + fall);
            f.ev(
                "rain_up",
                k as i64,
                vec![iv(id), fv(at[0]), fv(at[1]), fv(fall), fv(me[0]), fv(me[1])],
            );
            sp.rain_left -= 1;
            sp.rain_next = t + 0.5 * beat;
        }
    }
    if !sp.drops.is_empty() {
        let drops = std::mem::take(&mut sp.drops);
        for d in &drops {
            if t >= d.t_land {
                let hit = !held && geom::norm(geom::sub(foe, d.at)) < RAIN_R + ro * 0.4;
                let landed = hit && f.damage(k, o, DMG_RAIN, "rain", foe, 0);
                f.ev(
                    "rain_land",
                    k as i64,
                    vec![iv(d.id), fv(d.at[0]), fv(d.at[1]), iv(i64::from(landed))],
                );
                pool(f, k, &mut sp, d.at, 0.6, 3.5 * beat, false);
            }
        }
        sp.drops = drops.into_iter().filter(|d| t < d.t_land).collect();
    }

    // ---- RF1 flashover
    if let Some(fl) = sp.flash {
        if t >= fl.t_end {
            sp.flash = None;
            f.ev("flash_end", k as i64, vec![fv(t - fl.t0)]);
        }
    }

    // ---- RF2 valve oil
    if let Some(mut s) = sp.spray {
        ov.mode = 1;
        if s.locked {
            ov.hold = true;
        } else {
            ov.turn = 200.0;
            if t >= s.t_lock {
                s.locked = true;
                ov.hold = true;
                tells::publish(
                    f,
                    k,
                    Shape::Line {
                        p0: me,
                        u: dirv(bell),
                        len: OIL_REACH,
                        half: 1.0,
                    },
                    s.t_go,
                );
                f.ev("oil_lock", k as i64, vec![fv(bell), fv(s.t_go - t)]);
            }
        }
        if t >= s.t_go {
            let to = geom::sub(foe, me);
            let d = geom::norm(to);
            let hit = !held && d < OIL_REACH + ro * 0.5 && dang(bell, ang(to)).abs() < OIL_HALF + ro / d.max(0.6) * 0.5;
            if hit {
                sp.oiled_until = t + 8.0 * beat;
                sp.oil_fresh = true;
                f.ev("oiled", k as i64, vec![fv(8.0 * beat)]);
            }
            sp.slick = Some((me, bell, t + 8.0 * beat));
            sp.oil_wait = t + 1.25 * beat;
            f.ev(
                "oil",
                k as i64,
                vec![
                    fv(me[0]),
                    fv(me[1]),
                    fv(bell),
                    fv(OIL_REACH),
                    fv(OIL_HALF),
                    iv(i64::from(hit)),
                    fv(8.0 * beat),
                ],
            );
            sp.spray = None;
        } else {
            sp.spray = Some(s);
        }
    }
    if sp.slick.is_some_and(|s| t >= s.2) {
        sp.slick = None;
    }
    if t < sp.oil_wait {
        ov.mode = 1;
    }

    // ---- RF3 the fire whip
    if let Some(mut w) = sp.whip {
        ov.mode = 1;
        ov.hold = true;
        let mut done = false;
        if !w.told && t >= w.t_tell {
            w.told = true;
            w.th = ang(geom::sub(ahead(f, k, me, 0.3), me));
            f.brain.horn2[k].aim(w.th);
            let u = dirv(w.th);
            tells::publish(
                f,
                k,
                Shape::Line {
                    p0: geom::add(me, geom::scale(u, WHIP_R0)),
                    u,
                    len: WHIP_R1 - WHIP_R0,
                    half: 1.7,
                },
                w.t_go,
            );
            let dirn = if w.n % 2 == 0 { 1.0 } else { -1.0 };
            f.ev(
                "whip_tell",
                k as i64,
                vec![
                    iv(w.n),
                    fv(w.th),
                    fv(w.t_go - t),
                    fv(WHIP_R0),
                    fv(WHIP_R1),
                    fv(WHIP_HALF),
                    fv(dirn),
                ],
            );
        }
        if w.told && t >= w.t_go {
            let to = geom::sub(foe, me);
            let d = geom::norm(to);
            let hit = !held
                && d > WHIP_R0 - ro * 0.6
                && d < WHIP_R1 + ro * 0.4
                && dang(w.th, ang(to)).abs() < WHIP_HALF + 0.08;
            let landed = hit && f.damage(k, o, DMG_WHIP, "whip", foe, w.n);
            if landed {
                throw(f, k, to, 3.2, DMG_WHIP_ROPE);
            }
            let dirn = if w.n % 2 == 0 { 1.0 } else { -1.0 };
            f.ev(
                "whip_go",
                k as i64,
                vec![
                    iv(w.n),
                    fv(me[0]),
                    fv(me[1]),
                    fv(w.th),
                    fv(dirn),
                    iv(i64::from(landed)),
                    fv(foe[0]),
                    fv(foe[1]),
                ],
            );
            if w.n < 2 {
                w = Whip {
                    n: w.n + 1,
                    t_tell: t + 0.5 * beat,
                    t_go: t + 1.25 * beat,
                    th: w.th,
                    told: false,
                };
            } else {
                done = true;
            }
        }
        sp.whip = if done { None } else { Some(w) };
    }

    sp.pools.retain(|p| t < p.t_end);
    f.brain.horn2[k].over = ov;
    f.brain.horn3[k] = sp;
}

/// The footwork a special asks for, if one does.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let t = f.t;
    let sp = &f.brain.horn3[k];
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
    if t < sp.spin_until {
        return Some(stand);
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
    if sp.whip.is_some() {
        return Some(blocks::keep(v, 3.3, 0.7));
    }
    if sp.spray.is_some() {
        return Some(blocks::keep(v, 2.4, 1.0));
    }
    if t < sp.blue_until {
        return Some(Want {
            accel: 6.0,
            ..blocks::keep(v, 3.8, 0.6)
        });
    }
    if sp.rain_left > 0 {
        return Some(Want { pace: 0.1, ..stand });
    }
    if sp.shots > 0 {
        return Some(blocks::circle(v, 3.2, 0.9));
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
