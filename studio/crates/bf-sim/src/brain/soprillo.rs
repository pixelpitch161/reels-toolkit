//! SOPRILLO SAX, the smallest saxophone there is: the whole fighter's engine. It was designed as a rework fighter
//! from the start (brainstorm and picks of Dec 9, 2026; the design is
//! `docs/studio/2026-12-09-soprillo-sax-design.md`), so everything it does, and every number of it, is here; its
//! roster entry only names its weapon (kind `rings`) and its three specials (kinds `shrink`, `world`, `tiny`).
//!
//! - **Flyweight** (its footwork, in a rework fight): out of reach on one and two, in on three and four.
//! - **The blink** (once in every four beats, from a little way off): it is gone from where it stood and stands on
//!   the far side of the enemy, which is cut on the way through. It only goes when the way there passes through
//!   the enemy and there is room to land.
//! - **RUN RINGS** (its main attack on every fourth beat): it runs a ring round where the enemy stands; the line it
//!   has drawn is a fence the enemy cannot cross, and the closed ring snaps shut in one hit.
//! - **Comes right back**: knocked hard into a rope, the rope throws it straight back at the enemy.
//! - **YOUR OWN SIZE** (first special): after a beat's wind-up an enemy in reach is shrunk for eight beats, and
//!   hits like its size.
//! - **SMALL WORLD** (second special): the ropes close to a small ring for eight beats and bite. While they are
//!   closed it runs a lap of the small ring every beat, held on its circle so that nothing stops it, and clips
//!   the enemy on the way past.
//! - **33 CENTIMETRES** (at low health): for eight beats it is a speck that flies off the ropes through the enemy
//!   dozens of times; every pass is a mark, and all the marks go off in one hit at the end.
//!
//! Events (all its own; the picture and the sound read them): `fx_blink` (from x, y, to x, y, the enemy's x, y, 1
//! when it cut), `fx_lap` (hand, radius, seconds, centre x, y), `fx_lap_pt` (x, y), `ring_snap` (x, y, radius, 1
//! when it hit), `ring_break`, `spring` (x, y, dx, dy, power), `spring_end` (x, y), `fx_shrink` (seconds, reach),
//! `shrink` (1 when it hit, seconds, scale), `shrink_end`, `world` (seconds closing, held, opening, small
//! half-size, full half-size, which way round), `world_squeeze` (x, y), `world_zap` (x, y), `fx_orbit` (x, y, dx,
//! dy), `world_end`, `tiny` (seconds, scale, x, y, 5), `fx_zip` (x, y, dx, dy), `mark` (how many), `tiny_end` (x,
//! y), `marks_pop` (x, y, how many). Hits: `jab` (the blink's cut), `ring`, `spring`, `shrink`, `squeeze`, `wire`
//! (a live rope), `orbit`, `zip`, `tally`.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{STAGGER, Want, clamp, lead, perp, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

/// The fighter.
pub const NAME: &str = "SOPRILLO SAX";

/// The balance of Dec 9, 2026, against the other 47 (`ballfight pairs --only "SOPRILLO SAX" --dmg 0.45`): almost
/// nobody can hit it, so scaling its own hits alone only makes fights that never end (hits x0.6: 63 % wins, but 47 %
/// of the fights without a K.O.). So its hits keep nine tenths of the try-out's numbers ([`BALANCE`], on every hit
/// in [`hurt`]) and it is frail: every hit on it counts double ([`FRAIL`]). Together: 60 % wins, 4 % without a
/// K.O. (untuned: 92 %).
const BALANCE: f64 = 0.9;
const FRAIL: f64 = 2.0;

// ---- the main attacks
/// RUN RINGS: the ring's radius past the two bodies, its pace, how long it may take (beats), the share of a lap that
/// closes the ring, the knock that breaks it, its damage and the beats the enemy is held.
const LAP_GAP: f64 = 0.3;
const LAP_BREAK: f64 = 0.8;
const LAP_PACE: f64 = 2.5;
const LAP_BEATS: f64 = 5.0;
const LAP_CLOSE: f64 = 0.94;
const DMG_RING: f64 = 20.0;
const RING_HOLD: f64 = 0.5;
// ---- the styles and add-ons
/// Flyweight: its far and near distance, its pace, and its small hit's damage.
const FLY_FAR: f64 = 2.3;
const FLY_NEAR: f64 = 1.45;
const FLY_PACE: f64 = 1.35;
const DMG_JAB: f64 = 3.0;
/// The blink that took the jab's place: beats between two, how near the enemy must be, how far past it it lands.
const BLINK_BEATS: f64 = 4.0;
const BLINK_RANGE: f64 = 2.6;
const BLINK_PAST: f64 = 0.8;
/// It only goes from a little way off, so the way it went can be seen.
const BLINK_ROOM: f64 = 0.5;
/// Comes right back: the knock that arms it, for how long, its speed, and its damage (and what the knock adds).
const SPRING_KNOCK: f64 = 1.0;
const SPRING_SECS: f64 = 1.2;
const SPRING_SPEED: f64 = 9.5;
/// How long the rope stretches before it throws it (seconds).
const SPRING_STRETCH: f64 = 0.16;
const DMG_SPRING: f64 = 4.0;
const DMG_SPRING_MORE: f64 = 2.0;
// ---- the specials
/// YOUR OWN SIZE: its wind-up (beats), reach, length (beats), the enemy's size, how much of the enemy's damage is
/// lands, and its own hit.
const SHRINK_WIND: f64 = 1.0;
const SHRINK_REACH: f64 = 3.3;
const SHRINK_BEATS: f64 = 8.0;
const SHRINK_X: f64 = 0.6;
const SHRINK_WEAK: f64 = 0.6;
const DMG_SHRINK: f64 = 4.5;
/// 33 CENTIMETRES: its length (beats) and its size.
const TINY_BEATS: f64 = 8.0;
const TINY_X: f64 = 0.38;
/// SMALL WORLD: the ring's half-size while it lasts, the beats the ropes take to close, stay and open, what the
/// closing ropes do to an enemy they push, what a touch of them costs it after and the beats between two touches.
const WORLD_A: f64 = 1.85;
const WORLD_CLOSE: f64 = 1.0;
const WORLD_BEATS: f64 = 8.0;
const WORLD_OPEN: f64 = 0.3;
/// While the ring is small the Soprillo runs rings round it: a lap's length (beats), how far inside the ropes its
/// circle lies, how fast it is drawn onto the circle, the beats between two clips of the enemy on the way past,
/// their damage and their knock.
const ORBIT_BEATS: f64 = 1.0;
const ORBIT_IN: f64 = 0.1;
const ORBIT_PULL: f64 = 5.0;
const ORBIT_GAP: f64 = 0.5;
const DMG_ORBIT: f64 = 1.2;
const ORBIT_KNOCK: f64 = 0.7;
const DMG_SQUEEZE: f64 = 6.0;
const DMG_WIRE: f64 = 2.5;
const WORLD_GAP: f64 = 0.75;
/// The speck: its speed, turn (radians a second), the bend of a bounce toward the enemy (degrees) and the seconds
/// between two passes that count; a pass's own damage; and a tally mark's hit at the end.
const FAST_SPEED: f64 = 52.0;
const FAST_HOME: f64 = 2.4;
const FAST_BEND: f64 = 65.0;
const FAST_GAP: f64 = 0.06;
const DMG_MARK: f64 = 1.45;
const DMG_TALLY_PASS: f64 = 0.4;

/// SMALL WORLD under way.
#[derive(Clone, Debug)]
struct World {
    t0: f64,
    t_end: f64,
    a0: f64,
    t_zap: f64,
    squeezed: bool,
    /// Its laps of the small ring: which way round, whether it is on them, and its last clip of the enemy.
    spin: f64,
    on: bool,
    t_pass: f64,
}

/// A lap round the enemy: a ring drawn round where it stood.
#[derive(Clone, Debug)]
struct Lap {
    c: V2,
    r: f64,
    /// The angle the line starts at.
    a0: f64,
    hand: f64,
    last: f64,
    swept: f64,
    t_end: f64,
    t_pt: f64,
    pts: Vec<V2>,
    told: bool,
}

/// The speck.
#[derive(Clone, Debug)]
struct Tiny {
    t_end: f64,
    dir: V2,
    t_hit: f64,
    /// Its tally of passes through the enemy.
    marks: i64,
}

/// What a SOPRILLO SAX remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// Its own radius.
    rad: f64,
    /// Its knockback boost after the last step, and where the fight's events ended then.
    boost: f64,
    ev_i: usize,
    lap: Option<Lap>,
    /// Comes right back: armed until, by how hard a knock; and the spring under way (direction, until, hit).
    armed: (f64, f64),
    spring: Option<(V2, f64, f64, bool)>,
    /// When the rope lets it go.
    spring_go: f64,
    /// The four-beat count it last blinked in.
    blink: i64,
    /// YOUR OWN SIZE: when it lands; and while the enemy is shrunk: until, and the enemy's own radius.
    shrink_at: Option<f64>,
    shrunk: Option<(f64, Option<f64>)>,
    tiny: Option<Tiny>,
    world: Option<World>,
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

fn dir(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn ang(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

/// `th` turned toward `to` by at most `max`.
fn turn(th: f64, to: f64, max: f64) -> f64 {
    th + clamp(geom::wrap(to - th), -max, max)
}

/// Whether fighter `k` is a SOPRILLO SAX. (In a fight without brains it attacks the same; only its footwork needs
/// the rework.)
pub fn on(f: &Fight, k: usize) -> bool {
    f.balls[k].cfg.name == NAME
}

/// A hit of the soprillo on its enemy.
fn hurt(f: &mut Fight, k: usize, dmg: f64, kind: &str, at: V2, sub: i64) -> bool {
    f.damage(k, 1 - k, dmg * BALANCE, kind, at, sub)
}

/// A point held inside the ropes, `pad` from them.
fn inside(f: &Fight, p: V2, pad: f64) -> V2 {
    let lim = (f.rules.a - pad).max(0.0);
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.soprillo[k].ready {
        return;
    }
    let rad = f.rules.r;
    let s = &mut f.brain.soprillo[k];
    s.ready = true;
    s.rad = rad;
    s.blink = i64::MIN;
    s.armed = (f64::NEG_INFINITY, 0.0);
}

/// Whether its body is taken by something that leaves no room for a main attack.
pub(super) fn busy(s: &State) -> bool {
    s.lap.is_some()
        || s.spring.is_some()
        || s.shrink_at.is_some()
        || s.tiny.is_some()
        || s.world.as_ref().is_some_and(|w| w.on)
}

/// Whether it flies by itself (the engine's own movement leaves it alone).
fn carried(s: &State) -> bool {
    s.spring.is_some() || s.tiny.is_some() || s.world.as_ref().is_some_and(|w| w.on)
}

/// The fighter's beat: its main attack starts.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    if busy(&f.brain.soprillo[k]) || kb.rem_euclid(4) != 0 {
        return;
    }
    if f.balls[k].boost > STAGGER {
        return;
    }
    let o = 1 - k;
    let me = f.balls[k].p;
    // the ring: round where the enemy stands now, kept inside the ropes
    let rad = f.brain.soprillo[k].rad;
    let r = radius(f, o) + rad + LAP_GAP;
    let c = inside(f, f.balls[o].p, r + rad + 0.02);
    let rel = geom::sub(me, c);
    let hand = f.brain.minds[k].side;
    f.brain.soprillo[k].lap = Some(Lap {
        c,
        r,
        a0: ang(rel),
        hand,
        last: ang(rel),
        swept: 0.0,
        t_end: t + LAP_BEATS * beat,
        t_pt: f64::NEG_INFINITY,
        pts: Vec::new(),
        told: false,
    });
    f.ev(
        "fx_lap",
        k as i64,
        vec![fv(hand), fv(r), fv(LAP_BEATS * beat), fv(c[0]), fv(c[1])],
    );
}

/// Flies ball `k` by itself for one step: straight along `d` at `speed`, off the ropes like a ray. Returns its new
/// direction and the rope it met (axis, side), with the `rope` event written.
fn fly(f: &mut Fight, k: usize, d: V2, speed: f64, dt: f64) -> (V2, Option<(usize, f64)>) {
    let lim = f.rules.a - radius(f, k);
    let mut d = unit(d);
    let mut p = geom::add(f.balls[k].p, geom::scale(d, speed * dt));
    let mut met = None;
    for ax in 0..2 {
        if p[ax].abs() > lim {
            p[ax] = lim.copysign(p[ax]) * 2.0 - p[ax];
            d[ax] = -d[ax];
            met = Some((ax, 1.0f64.copysign(p[ax])));
        }
    }
    p = inside(f, p, radius(f, k));
    f.balls[k].p = p;
    f.balls[k].v = geom::scale(d, f.rules.v);
    if let Some((ax, side)) = met {
        let data = vec![iv(ax as i64), iv(side as i64), fv(p[0]), fv(p[1]), fv(speed)];
        f.ev("rope", k as i64, data);
    }
    (d, met)
}

/// A new leg's direction off a rope: the bounce `d`, bent toward the enemy by at most `bend` degrees.
fn bent(f: &Fight, k: usize, d: V2, bend: f64, speed: f64) -> V2 {
    let o = 1 - k;
    let me = f.balls[k].p;
    let far = geom::norm(geom::sub(f.balls[o].p, me));
    let to = geom::add(f.balls[o].p, lead(f, me, o, far / speed));
    let want = ang(geom::sub(to, me));
    dir(turn(ang(d), want, geom::radians(bend)))
}

/// Whether the step from `p0` to the ball's place now passed through the enemy.
fn through(f: &Fight, k: usize, p0: V2, pad: f64) -> bool {
    let o = 1 - k;
    let q = geom::seg_pt(f.balls[o].p, p0, f.balls[k].p);
    geom::norm(geom::sub(f.balls[o].p, q)) < radius(f, o) + pad && !f.balls[o].held
}

/// The rope fighter `who` met since the events at `from`, if any: where.
fn roped(f: &Fight, from: usize, who: usize) -> Option<V2> {
    f.events[from.min(f.events.len())..]
        .iter()
        .find(|e| e.kind == "rope" && e.fields[0] == Value::Int(who as i64))
        .map(|e| match (&e.fields[3], &e.fields[4]) {
            (Value::Float(x), Value::Float(y)) => [*x, *y],
            _ => [0.0, 0.0],
        })
}

/// The fighter's step: everything it has under way.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let mut s = std::mem::take(&mut f.brain.soprillo[k]);
    let r_o = radius(f, o);
    let was_carried = carried(&s);

    let boost = f.balls[k].boost;
    let knocked = boost > s.boost + 1e-9;
    // ---- comes right back: sent flying, the first rope it meets is its springboard
    if knocked && f.balls[k].boost >= SPRING_KNOCK {
        s.armed = (t + SPRING_SECS, f.balls[k].boost);
    }
    if t < s.armed.0
        && !was_carried
        && let Some(at) = roped(f, s.ev_i, k)
    {
        let me = f.balls[k].p;
        let to = geom::add(f.balls[o].p, lead(f, me, o, 0.25));
        let d = unit(geom::sub(to, me));
        let far = geom::norm(geom::sub(to, me)) + 1.2;
        s.spring_go = t + SPRING_STRETCH;
        s.spring = Some((d, s.spring_go + far / SPRING_SPEED, s.armed.1, false));
        s.armed.0 = f64::NEG_INFINITY;
        s.lap = None;
        f.balls[k].held = true;
        f.balls[k].boost = 0.0;
        f.ev(
            "spring",
            k as i64,
            vec![fv(at[0]), fv(at[1]), fv(d[0]), fv(d[1]), fv(s.armed.1)],
        );
    }
    if t < s.spring_go {
        // the rope stretches under it, and it takes its aim
        if let Some(sp) = &mut s.spring {
            let me = f.balls[k].p;
            let to = geom::add(f.balls[o].p, lead(f, me, o, 0.1));
            if geom::norm(geom::sub(to, me)) > 0.2 {
                sp.0 = unit(geom::sub(to, me));
            }
        }
    } else if let Some((d, t_end, power, mut hit)) = s.spring.take() {
        let p0 = f.balls[k].p;
        let (d, met) = fly(f, k, d, SPRING_SPEED, dt);
        if !hit && through(f, k, p0, s.rad * 0.8) {
            hit = true;
            let at = f.balls[o].p;
            if hurt(f, k, DMG_SPRING + DMG_SPRING_MORE * power.min(2.5), "spring", at, 0) {
                f.knock(o, d, 0.6);
            }
        }
        if t >= t_end || met.is_some() {
            f.balls[k].held = false;
            let at = f.balls[k].p;
            f.ev("spring_end", k as i64, vec![fv(at[0]), fv(at[1])]);
        } else {
            s.spring = Some((d, t_end, power, hit));
        }
    }

    // ---- the styles' own small hits
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let rel = geom::sub(foe, me);
    let gap = geom::norm(rel) - r_o - s.rad;
    let free = !busy(&s) && !f.balls[o].held;
    {
        // the blink: once in every four beats it is gone from where it stood and stands on the far
        // side of the enemy, which is cut on the way through
        let cyc = (t - f.rules.t_fight) / beat;
        let n = (cyc / BLINK_BEATS).floor() as i64;
        let own = !f.balls[k].held && s.tiny.is_none();
        // where it would land: straight through the enemy if there is room behind it, else a little to one
        // side, as long as the way there still goes through the enemy. With no such place it waits.
        let mut land = None;
        if free && own && n != s.blink && cyc - BLINK_BEATS * n as f64 >= 0.5 && gap < BLINK_RANGE && gap > BLINK_ROOM {
            let lim = (f.rules.a - s.rad).max(0.0);
            let a0 = ang(unit(rel));
            'find: for past in [BLINK_PAST, 0.5 * BLINK_PAST] {
                let far = r_o + s.rad + past;
                for turn in [0.0, 0.35, -0.35, 0.7, -0.7] {
                    let q = geom::add(foe, geom::scale(dir(a0 + turn), far));
                    let leg = geom::sub(q, me);
                    let along = clamp(geom::dot(rel, leg) / geom::dot(leg, leg).max(1e-9), 0.0, 1.0);
                    let miss = geom::norm(geom::sub(rel, geom::scale(leg, along)));
                    if q[0].abs() <= lim && q[1].abs() <= lim && miss <= r_o + 0.6 * s.rad {
                        land = Some(q);
                        break 'find;
                    }
                }
            }
        }
        if let Some(to) = land {
            s.blink = n;
            let u = unit(rel);
            let onward = unit(geom::sub(to, me));
            f.balls[k].p = to;
            f.balls[k].v = geom::scale(onward, f.rules.v);
            let at = geom::sub(foe, geom::scale(u, r_o));
            let hit = hurt(f, k, DMG_JAB, "jab", at, 0);
            if hit {
                f.knock(o, onward, 0.25);
            }
            // for the picture: where it left, where it stands now, where the enemy was, whether it cut
            f.ev(
                "fx_blink",
                k as i64,
                vec![
                    fv(me[0]),
                    fv(me[1]),
                    fv(to[0]),
                    fv(to[1]),
                    fv(foe[0]),
                    fv(foe[1]),
                    fv(if hit { 1.0 } else { 0.0 }),
                ],
            );
        }
    }

    // ---- RUN RINGS
    if let Some(mut lp) = s.lap.take() {
        let a = ang(geom::sub(me, lp.c));
        lp.swept += geom::wrap(a - lp.last);
        lp.last = a;
        if t >= lp.t_pt + 0.035 {
            lp.t_pt = t;
            lp.pts.push(me);
            f.ev("fx_lap_pt", k as i64, vec![fv(me[0]), fv(me[1])]);
        }
        // the line it has drawn is a fence: the enemy cannot cross it, only leave by the gap still open
        let rel_o = geom::sub(foe, lp.c);
        let (d_o, a_o) = (geom::norm(rel_o), ang(rel_o));
        let along = geom::wrap(a_o - lp.a0) * lp.swept.signum();
        let along = if along < 0.0 { along + dmath::TAU } else { along };
        let reach_in = lp.r - r_o * 0.55;
        if !f.balls[o].held && along < lp.swept.abs() - 0.12 && d_o > reach_in && d_o < lp.r + r_o * 0.5 {
            let p = geom::add(lp.c, geom::scale(unit(rel_o), reach_in));
            f.balls[o].p = p;
            if !lp.told {
                // and it knows it is being fenced in
                lp.told = true;
                tells::publish(f, k, Shape::Circle { c: lp.c, r: lp.r }, t + 0.7 * beat);
            }
        }
        let full = dmath::TAU * LAP_CLOSE;
        if lp.swept.abs() >= full {
            let foe = f.balls[o].p;
            let hit = geom::norm(geom::sub(foe, lp.c)) < lp.r && !f.balls[o].held;
            f.ev(
                "ring_snap",
                k as i64,
                vec![fv(lp.c[0]), fv(lp.c[1]), fv(lp.r), iv(i64::from(hit))],
            );
            if hit && hurt(f, k, DMG_RING, "ring", foe, 0) {
                let b = &mut f.balls[o];
                b.stun = b.stun.max(RING_HOLD * beat);
            }
        } else if t >= lp.t_end || f.balls[k].boost > LAP_BREAK {
            f.ev("ring_break", k as i64, vec![]);
        } else {
            s.lap = Some(lp);
        }
    }

    // ---- YOUR OWN SIZE
    if let Some(t_hit) = s.shrink_at
        && t + 1e-9 >= t_hit
    {
        s.shrink_at = None;
        let hit = geom::norm(rel) - r_o < SHRINK_REACH && !f.balls[o].held;
        let secs = SHRINK_BEATS * beat;
        f.ev("shrink", k as i64, vec![iv(i64::from(hit)), fv(secs), fv(SHRINK_X)]);
        if hit && hurt(f, k, DMG_SHRINK, "shrink", foe, 0) {
            let own = f.balls[o].rad;
            f.balls[o].rad = Some(r_o * SHRINK_X);
            s.shrunk = Some((t + secs, own));
        }
    }
    if let Some((t_end, own)) = s.shrunk
        && t >= t_end
    {
        f.balls[o].rad = own;
        let p = inside(f, f.balls[o].p, radius(f, o));
        f.balls[o].p = p;
        s.shrunk = None;
        f.ev("shrink_end", k as i64, vec![]);
    }

    // ---- 33 CENTIMETRES
    if let Some(mut ty) = s.tiny.take() {
        let me = f.balls[k].p;
        let to = geom::sub(geom::add(f.balls[o].p, lead(f, me, o, 0.06)), me);
        let d = dir(turn(ang(ty.dir), ang(to), FAST_HOME * dt));
        let (mut d, met) = fly(f, k, d, FAST_SPEED, dt);
        if met.is_some() {
            d = bent(f, k, d, FAST_BEND, FAST_SPEED);
            let at = f.balls[k].p;
            f.ev("fx_zip", k as i64, vec![fv(at[0]), fv(at[1]), fv(d[0]), fv(d[1])]);
        }
        ty.dir = d;
        if t > ty.t_hit + FAST_GAP && through(f, k, me, s.rad * 0.5 + 0.1) {
            ty.t_hit = t;
            let at = f.balls[o].p;
            if hurt(f, k, DMG_TALLY_PASS, "zip", at, 0) {
                ty.marks += 1;
                f.ev("mark", k as i64, vec![iv(ty.marks)]);
            }
        }
        if t >= ty.t_end {
            let rad = s.rad;
            f.balls[k].rad = (rad < f.rules.r).then_some(rad);
            f.balls[k].held = false;
            let at = inside(f, f.balls[k].p, rad);
            f.balls[k].p = at;
            f.ev("tiny_end", k as i64, vec![fv(at[0]), fv(at[1])]);
            if ty.marks > 0 {
                // every mark goes off at once
                let foe = f.balls[o].p;
                f.ev("marks_pop", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(ty.marks)]);
                if hurt(f, k, DMG_MARK * ty.marks as f64, "tally", foe, ty.marks) {
                    f.knock(o, geom::sub(foe, at), 0.9);
                }
            }
        } else {
            s.tiny = Some(ty);
        }
    }

    // ---- SMALL WORLD
    if let Some(mut w) = s.world.take() {
        let close = WORLD_CLOSE * beat;
        let open = WORLD_OPEN * beat;
        let small = WORLD_A.min(w.a0);
        let a_now = if t < w.t0 + close {
            w.a0 + (small - w.a0) * ((t - w.t0) / close)
        } else if t < w.t_end {
            small
        } else {
            small + (w.a0 - small) * ((t - w.t_end) / open).min(1.0)
        };
        f.rules.a = a_now;
        for b in 0..2 {
            let lim = (a_now - radius(f, b)).max(0.0);
            let p = f.balls[b].p;
            let q = [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)];
            let pushed = geom::norm(geom::sub(p, q)) > 1e-6;
            f.balls[b].p = q;
            let moving = t > w.t0 + 0.35 * close && t < w.t0 + close;
            if b == o && pushed && moving && !w.squeezed && !f.balls[o].held {
                // the closing ropes carry it in a way, then catch it
                w.squeezed = true;
                f.ev("world_squeeze", k as i64, vec![fv(q[0]), fv(q[1])]);
                if hurt(f, k, DMG_SQUEEZE, "squeeze", q, 0) {
                    f.knock(o, geom::scale(q, -1.0), 0.9);
                }
            }
        }
        if t >= w.t0 + close && t < w.t_end && t > w.t_zap + WORLD_GAP * beat && !f.balls[o].held {
            // the ropes are live while the ring is small
            let p = f.balls[o].p;
            let lim = a_now - radius(f, o);
            if p[0].abs().max(p[1].abs()) > lim - 0.06 {
                w.t_zap = t;
                f.ev("world_zap", k as i64, vec![fv(p[0]), fv(p[1])]);
                if hurt(f, k, DMG_WIRE, "wire", p, 1) {
                    f.knock(o, geom::scale(p, -1.0), 0.8);
                }
            }
        }
        // it runs rings round the small ring, and nothing in there stops it: not the ropes, not the enemy
        if t < w.t_end && s.tiny.is_none() && s.spring.is_none() {
            let p0 = f.balls[k].p;
            let lim = (a_now - s.rad).max(0.0);
            let want_r = (small - s.rad - ORBIT_IN).max(0.3);
            let r0 = geom::norm(p0);
            let th0 = if r0 > 1e-6 { ang(p0) } else { 0.0 };
            let r = r0 + clamp(want_r - r0, -ORBIT_PULL * dt, ORBIT_PULL * dt);
            // it gathers speed as the ropes come in
            let up = clamp((t - w.t0) / close, 0.25, 1.0);
            let th = th0 + w.spin * dmath::TAU / (ORBIT_BEATS * beat) * up * dt;
            let q = geom::scale(dir(th), r);
            let p = [clamp(q[0], -lim, lim), clamp(q[1], -lim, lim)];
            let along = dir(th + w.spin * dmath::PI / 2.0);
            f.balls[k].p = p;
            f.balls[k].v = geom::scale(along, f.rules.v);
            f.balls[k].held = true;
            f.balls[k].boost = 0.0;
            if t > w.t_pass + ORBIT_GAP * beat && t > w.t0 + 0.5 * close && through(f, k, p0, s.rad * 0.4) {
                w.t_pass = t;
                let at = f.balls[o].p;
                f.ev(
                    "fx_orbit",
                    k as i64,
                    vec![fv(at[0]), fv(at[1]), fv(along[0]), fv(along[1])],
                );
                if hurt(f, k, DMG_ORBIT, "orbit", at, 0) {
                    // on its way past it sends the enemy at the live ropes
                    let out = if geom::norm(at) > 0.05 { unit(at) } else { along };
                    f.knock(o, geom::add(out, geom::scale(along, 0.6)), ORBIT_KNOCK);
                }
            }
        } else if w.on && t >= w.t_end {
            w.on = false;
            if s.tiny.is_none() {
                f.balls[k].held = false;
            }
        }
        if t >= w.t_end + open {
            f.rules.a = w.a0;
            f.ev("world_end", k as i64, vec![]);
        } else {
            s.world = Some(w);
        }
    }

    // how much of a hit lands on it: all of it and as much again (it is frail), and a shrunk enemy hits like its
    // size
    let mut guard = FRAIL;
    if s.shrunk.is_some() {
        guard *= SHRINK_WEAK;
    }
    f.balls[k].resting = true;
    f.balls[k].guard = guard;
    s.boost = f.balls[k].boost;
    s.ev_i = f.events.len();
    f.brain.soprillo[k] = s;
}

/// A special move of the soprillo fires. `false`: fighter `k` is not one, or the ability is not one of its three.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) || !matches!(ab.kind, AbilityKind::Shrink | AbilityKind::World | AbilityKind::Tiny) {
        return false;
    }
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let o = 1 - k;
    let me = f.balls[k].p;
    let to_foe = ang(geom::sub(f.balls[o].p, me));
    // a special that takes its whole body cuts the main attack short
    let cut = |f: &mut Fight| {
        let s = &mut f.brain.soprillo[k];
        let riding = carried(s) && s.tiny.is_none();
        let had_lap = s.lap.take().is_some();
        s.spring = None;
        if riding {
            f.balls[k].held = false;
        }
        if had_lap {
            f.ev("ring_break", k as i64, vec![]);
        }
    };
    match ab.kind {
        AbilityKind::Shrink => {
            let secs = SHRINK_WIND * beat;
            cut(f);
            f.brain.soprillo[k].shrink_at = Some(t + secs);
            f.ev("fx_shrink", k as i64, vec![fv(secs), fv(SHRINK_REACH)]);
            f.ev("tell", k as i64, vec![fv(secs)]);
        }
        AbilityKind::Tiny => {
            cut(f);
            let secs = TINY_BEATS * beat;
            let rad = f.brain.soprillo[k].rad * TINY_X;
            f.balls[k].rad = Some(rad);
            f.balls[k].held = true;
            f.balls[k].boost = 0.0;
            f.brain.soprillo[k].tiny = Some(Tiny {
                t_end: t + secs,
                dir: dir(to_foe),
                t_hit: f64::NEG_INFINITY,
                marks: 0,
            });
            // (the fifth value was the try-out's variant; the picture still reads it)
            let data = vec![fv(secs), fv(TINY_X), fv(me[0]), fv(me[1]), iv(5)];
            f.ev("tiny", k as i64, data);
        }
        _ => {
            if f.brain.soprillo[k].world.is_none() {
                cut(f);
                let a0 = f.rules.a;
                // round the way that meets the enemy sooner
                let foe = f.balls[o].p;
                let spin = if me[0] * foe[1] - me[1] * foe[0] >= 0.0 {
                    1.0
                } else {
                    -1.0
                };
                let (close, hold, open) = (WORLD_CLOSE * beat, WORLD_BEATS * beat, WORLD_OPEN * beat);
                f.brain.soprillo[k].world = Some(World {
                    t0: t,
                    t_end: t + close + hold,
                    a0,
                    t_zap: f64::NEG_INFINITY,
                    squeezed: false,
                    spin,
                    on: true,
                    t_pass: f64::NEG_INFINITY,
                });
                // the enemy knows the strip along every rope is closing
                let half = (a0 - WORLD_A) / 2.0;
                for (ax, side) in [(0usize, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)] {
                    let mut p0 = [0.0, 0.0];
                    let mut u = [0.0, 0.0];
                    p0[ax] = side * (a0 - half);
                    p0[1 - ax] = -a0;
                    u[1 - ax] = 1.0;
                    let strip = Shape::Line {
                        p0,
                        u,
                        len: 2.0 * a0,
                        half,
                    };
                    tells::publish(f, k, strip, t + close);
                }
                f.ev(
                    "world",
                    k as i64,
                    vec![fv(close), fv(hold), fv(open), fv(WORLD_A), fv(a0), fv(spin)],
                );
            }
        }
    }
    true
}

/// Going toward `to` at `pace`.
fn go(to: V2, pace: f64, turn: f64) -> Want {
    Want {
        dir: unit(to),
        pace,
        turn,
        accel: 40.0,
        ropes: true,
    }
}

/// What a SOPRILLO SAX wants for this step (`None`: the fighter is not one, and its starter's footwork goes).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let s = &f.brain.soprillo[k];
    let rad = if s.rad > 0.0 { s.rad } else { f.rules.r };
    if let Some(lp) = &s.lap {
        // round the ring it is drawing
        let rel = geom::sub(lp.c, v.me);
        let far = geom::norm(rel);
        let radial = clamp((far - lp.r) / 0.3, -1.0, 1.0);
        let tg = geom::scale(perp(unit(rel)), -lp.hand);
        let to = geom::add(geom::scale(unit(rel), radial), tg);
        return Some(go(to, LAP_PACE, 1400.0));
    }
    // the flyweight: out of reach on one and two, in on three and four, never the same hand for long
    let n = v.cyc.floor() as i64;
    if n != f.brain.minds[k].cycle {
        f.brain.minds[k].cycle = n;
        if f.rng.random() < 0.45 {
            f.brain.minds[k].side = -f.brain.minds[k].side;
        }
    }
    let v = View::of(f, k);
    let ph = v.cyc - 2.0 * (v.cyc / 2.0).floor();
    let d = if ph < 1.0 { FLY_FAR } else { FLY_NEAR - 0.6 + rad };
    let mut w = blocks::keep(&v, d, FLY_PACE);
    w.turn = 700.0;
    w.accel = 20.0;
    // it reads the enemy's tells like everyone
    if f.brain.minds[k].dodges {
        let v = View::of(f, k);
        w = blocks::dodge(f, k, &v, w);
    }
    Some(w)
}

#[cfg(test)]
mod tests;
