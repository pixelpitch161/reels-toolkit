//! Weapon kind `bumpers`, BASS SAX's PAD BUMPERS, and its three abilities `flippers` (FLIPPERS), `multiball`
//! (MULTIBALL) and `tilt` (TILT). A Studio kind: the Python kit never had it, so this module is the source of truth
//! (spec `docs/superpowers/specs/2026-12-02-bass-sax-fighter-design.md`).
//!
//! - PAD BUMPERS: on its grid (`every` beats; haste divides it) a bass sax that is not stunned tosses one key pad. It
//!   lands `air16` sixteenths later, `ahead` ball radii in front of the enemy along its heading, inside the ropes and
//!   `gap` ball radii from every other pad. A landed pad is a round bumper only the enemy touches. A touch pops the
//!   enemy: a hit of kind `bumper` (its sub-number the chain number) and a knock of `kick` away from the pad, bent up
//!   to `aim` degrees toward the nearest other pad that is awake. The pad sleeps `cool` seconds and pops again only
//!   once the enemy has left it. A pop within `chain_t` seconds of the last continues the chain; pop n of a chain
//!   does `dmg` x (1 + `chain_k` x (n - 1)), n counted up to `chain_max`. The bass sax keeps `n0` pads; the pop that
//!   makes a chain `chain_min` long adds one, up to `n_max`. Landing one more than kept closes the oldest.
//! - FLIPPERS: two levers hinged on the ropes that meet at the corner nearest the enemy. While they are up the
//!   enemy's heading is bent toward that corner (`drain` radians a second); on every beat both flip, and an enemy
//!   inside a sweep takes a hit of kind `flipper` and is knocked toward the owner's nearest pad that is awake, or the
//!   ring's centre.
//! - MULTIBALL: three pearls fired `gap16` sixteenths apart. A pearl bounces off the ropes, off the owner's pads
//!   (faster each time) and off the enemy, which it stings (a hit of kind `pearl`) at most once every `cool` seconds.
//! - TILT: the ball plants itself (`walking` and `walker`: nothing moves or knocks it). Halfway through the wind-up
//!   every pad hops into a lane from the enemy to the corner farthest from it, with new pads up to `pads`. Then the
//!   enemy's heading is bent toward that corner (`slide` radians a second) and every pad pops it once, down the
//!   slope. At the downhill ropes, or when the beats run out, it is slammed (a hit of kind `tilt`) and stunned.
//!
//! The moves keep their own numbers, so they run for whichever ball fires them (a copied one too, with no pads).
//! A ball another step drives (held, airborne, anchored, walking, grabbed, pinned, smashed, rewinding) is never
//! popped, batted or steered.
//!
//! Events: `bumper_toss` (owner; id, from x, y, to x, y, landing time), `bumper` (owner; id, x, y, radius),
//! `bumper_off` (owner; id), `bumper_pop` (owner; id, chain number, x, y), `bumper_grow` (owner; pads kept),
//! `flippers` (owner; corner x, y, until), `flip` (owner; number), `flippers_off` (owner), `multiball` (owner;
//! until), `pearl` (owner; index), `pearl_bounce` (owner; index, 0 a rope / 1 a pad / 2 the enemy, x, y),
//! `pearl_off` (owner; index, x, y), `tilt_start` (owner; when it tips, until), `tilt_set` (owner; downhill x, y,
//! corner x, y), `tilt_tip` (owner), `tilt_slam` (owner; x, y, 1 when it landed). Recorded as `BUMPERS`, rows
//! `(owner, type, a, b, x0, z0, x1, z1)`: a pad on the floor (type 0; its radius, seconds since it last lit up to
//! 9, its place, its id and 1 when it sleeps), a pad in the air (type 1; share of its flight, its radius, where it
//! is, where it lands), a lever (type 2; its angle now, its length, its hinge, its rest angle and the share of the
//! move left), a pearl (type 3; its radius, its speed over its first speed, its place, its velocity) and a tilt (type
//! 4; 0 winding up / 1 tipping, the share of that phase done, the downhill direction, the owner's place).
//!
//! None of this draws from the generator, so a fight without a bass sax is unchanged.

use bf_core::dmath;
use bf_core::event::Value;
use bf_core::py;

use crate::abilities::{ab_dur, param};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::record::Frames;
use crate::roster::{AbilityCfg, AbilityKind, BumpersCfg, WeaponCfg};

/// "Never": a time before any fight.
const NEVER: f64 = -1e9;
/// A lever at rest droops this far toward its corner, radians.
const REST: f64 = 0.44;
/// A lever's half thickness.
const LEVER_R: f64 = 0.06;
/// The speed boost a sliding enemy keeps at least.
const SLIDE_BOOST: f64 = 0.5;
/// The knock of TILT's slam, back toward the centre.
const SLAM_KNOCK: f64 = 1.2;

/// How a pad pops.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pop {
    pub dmg: f64,
    pub kick: f64,
    /// Radians a pop may bend toward the next pad.
    pub aim: f64,
    pub cool: f64,
    pub chain_t: f64,
    pub chain_k: f64,
    pub chain_max: f64,
}

impl Pop {
    /// The weapon's pop.
    pub fn of(w: &BumpersCfg) -> Pop {
        Pop {
            dmg: w.dmg,
            kick: w.kick,
            aim: w.aim.to_radians(),
            cool: w.cool,
            chain_t: w.chain_t,
            chain_k: w.chain_k,
            chain_max: w.chain_max,
        }
    }
}

/// A pad on the floor.
#[derive(Clone, Debug, PartialEq)]
pub struct Pad {
    pub id: i64,
    pub p: V2,
    pub r: f64,
    pub pop: Pop,
    /// It sleeps until then.
    pub sleep_until: f64,
    /// The enemy has not left it since its last pop.
    pub touching: bool,
    /// When it last lit (a pop, or a pearl's strike).
    pub lit: f64,
    /// A TILT pad: it pops once.
    pub once: bool,
    pub spent: bool,
}

/// A pad in the air.
#[derive(Clone, Debug, PartialEq)]
pub struct Toss {
    pub id: i64,
    pub p0: V2,
    pub p1: V2,
    pub t0: f64,
    pub t1: f64,
    pub r: f64,
    pub pop: Pop,
    pub once: bool,
}

/// The two levers of FLIPPERS.
#[derive(Clone, Debug, PartialEq)]
pub struct Flippers {
    pub hinge: [V2; 2],
    /// Each lever's angle at rest and the signed angle it flips through.
    pub rest: [f64; 2],
    pub turn: [f64; 2],
    pub len: f64,
    /// Where the enemy drains to (a ball's centre in the corner).
    pub drain_to: V2,
    pub t0: f64,
    pub until: f64,
    pub beat: f64,
    /// When they flip next, when they last did and how often they have.
    pub next: f64,
    pub last: f64,
    pub n: i64,
    pub dmg: f64,
    pub knock: f64,
    pub drain: f64,
}

/// A pearl in flight.
#[derive(Clone, Debug, PartialEq)]
pub struct Pearl {
    pub i: i64,
    pub p: V2,
    pub v: V2,
    pub r: f64,
    /// Its first speed and the fastest it gets.
    pub s0: f64,
    pub s_max: f64,
    pub boost: f64,
    pub until: f64,
    /// It does not sting before then.
    pub quiet_until: f64,
    pub dmg: f64,
    pub knock: f64,
    pub cool: f64,
}

/// A pearl waiting at the bell.
#[derive(Clone, Debug, PartialEq)]
pub struct Loaded {
    pub at: f64,
    /// Its angle off the line to the enemy, radians.
    pub off: f64,
    pub pearl: Pearl,
}

/// A TILT.
#[derive(Clone, Debug, PartialEq)]
pub struct Tilt {
    pub t0: f64,
    /// When the pads hop, when the table tips, when it ends.
    pub t_set: f64,
    pub t_tip: f64,
    pub until: f64,
    pub set: bool,
    pub tipping: bool,
    /// Downhill, and the corner the enemy slides to (a ball's centre there).
    pub down: V2,
    pub corner: V2,
    pub slide: f64,
    pub pads: usize,
    pub pad_r: f64,
    pub pop: Pop,
    pub lane0: f64,
    pub lane_end: f64,
    pub zig: f64,
    pub slam_dmg: f64,
    pub stun: f64,
    /// The ball's `walking` and `walker` before it planted itself, put back when the TILT ends.
    pub was: (bool, bool),
}

/// The kind's per-fight state (`Fight::bumpers`), indexed by owner.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// Pads kept (its floor is what stays down).
    pub kept: [f64; 2],
    /// Pads on the floor, oldest first, and in the air.
    pub pads: [Vec<Pad>; 2],
    pub air: [Vec<Toss>; 2],
    /// The running chain: its length and its last pop's time.
    pub chain: [(i64, f64); 2],
    /// The next pad's id.
    pub next_id: i64,
    pub flip: [Option<Flippers>; 2],
    pub pearls: [Vec<Pearl>; 2],
    pub loaded: [Vec<Loaded>; 2],
    pub tilt: [Option<Tilt>; 2],
}

/// Fighter `k`'s weapon is this kind.
pub fn is(f: &Fight, k: usize) -> bool {
    matches!(f.balls[k].cfg.weapon, WeaponCfg::Bumpers(_))
}

/// Pads, levers or pearls can be in the ring: a fighter is a bass sax or has one of its abilities.
pub fn live(f: &Fight) -> bool {
    (0..2).any(|k| {
        is(f, k)
            || crate::abilities::has(f, k, &AbilityKind::Flippers)
            || crate::abilities::has(f, k, &AbilityKind::Multiball)
            || crate::abilities::has(f, k, &AbilityKind::Tilt)
    })
}

fn weapon<'a>(f: &Fight<'a>, k: usize) -> &'a BumpersCfg {
    match &f.balls[k].cfg.weapon {
        WeaponCfg::Bumpers(w) => w,
        other => panic!("fighter {k}'s weapon is {}, not bumpers", other.kind()),
    }
}

/// Setup: the bass sax keeps `n0` pads.
pub fn setup(f: &mut Fight, k: usize) {
    f.bumpers.kept[k] = weapon(f, k).n0;
}

// ---------------------------------------------------------------------------------------------- the plain maths

fn rot(d: V2, a: f64) -> V2 {
    let (c, s) = (dmath::cos(a), dmath::sin(a));
    [d[0] * c - d[1] * s, d[0] * s + d[1] * c]
}

/// `d` at length one; `[1, 0]` for a direction with no length or one that is not a number.
pub fn unit(d: V2) -> V2 {
    let n = geom::norm(d);
    if n.is_finite() && n > 1e-9 {
        geom::div(d, n)
    } else {
        [1.0, 0.0]
    }
}

/// `v` turned toward the direction `want` by at most `max` radians, its length kept. A `v` or a `want` with no
/// length is left alone.
pub fn turn_toward(v: V2, want: V2, max: f64) -> V2 {
    let (nv, nw) = (geom::norm(v), geom::norm(want));
    if !(nv.is_finite() && nw.is_finite()) || nv < 1e-9 || nw < 1e-9 {
        return v;
    }
    let cross = v[0] * want[1] - v[1] * want[0];
    let a = dmath::atan2(cross, geom::dot(v, want));
    rot(v, a.clamp(-max.abs(), max.abs()))
}

/// Pop number `n` of a chain: `dmg` x (1 + `chain_k` x (n - 1)), with n counted up to `chain_max`.
pub fn chain_dmg(pop: &Pop, n: i64) -> f64 {
    let n = (n.max(1) as f64).min(pop.chain_max.max(1.0));
    pop.dmg * (1.0 + pop.chain_k * (n - 1.0))
}

fn clamp_in(p: V2, lim: f64) -> V2 {
    [geom::np_clip(p[0], -lim, lim), geom::np_clip(p[1], -lim, lim)]
}

/// A free spot for a pad: `want` moved inside `lim`, or the first of twelve points round it (six at `step`, six at
/// twice that) that keeps its distance from every `(place, distance)` of `taken`. `None` when none does.
pub fn spot(want: V2, taken: &[(V2, f64)], lim: f64, step: f64) -> Option<V2> {
    let ok =
        |p: V2| p[0].is_finite() && p[1].is_finite() && taken.iter().all(|(q, d)| geom::hypot(geom::sub(p, *q)) >= *d);
    if !(want[0].is_finite() && want[1].is_finite()) {
        return None;
    }
    let first = clamp_in(want, lim);
    if ok(first) {
        return Some(first);
    }
    for i in 0..12 {
        let ring = if i < 6 { step } else { 2.0 * step };
        let a = i as f64 * dmath::PI / 3.0 + if i < 6 { 0.0 } else { dmath::PI / 6.0 };
        let p = clamp_in(geom::add(want, rot([ring, 0.0], a)), lim);
        if ok(p) {
            return Some(p);
        }
    }
    None
}

/// The corner (of a square of half-side `c`) farthest from `p`.
pub fn far_corner(p: V2, c: f64) -> V2 {
    [if p[0] > 0.0 { -c } else { c }, if p[1] > 0.0 { -c } else { c }]
}

/// TILT's lane: `n` places from `lane0` beyond `from` to `lane_end` short of `corner`, stepped `zig` to alternate
/// sides, kept inside `lim`. A run too short for both ends spreads them evenly over the whole of it.
pub fn lane(from: V2, corner: V2, n: usize, lane0: f64, lane_end: f64, zig: f64, lim: f64) -> Vec<V2> {
    let run = geom::hypot(geom::sub(corner, from));
    let down = unit(geom::sub(corner, from));
    let side = [-down[1], down[0]];
    let (a, b) = if run > lane0 + lane_end + 0.2 {
        (lane0, run - lane_end)
    } else {
        (0.25 * run, run)
    };
    (0..n)
        .map(|i| {
            let s = if n > 1 {
                a + (b - a) * i as f64 / (n - 1) as f64
            } else {
                0.5 * (a + b)
            };
            let z = if i % 2 == 0 { zig } else { -zig };
            clamp_in(
                geom::add(geom::add(from, geom::scale(down, s)), geom::scale(side, z)),
                lim,
            )
        })
        .collect()
}

/// One step of a pearl: where it is and how it flies after `dt`, and whether it bounced off a rope.
pub fn pearl_move(p: V2, v: V2, dt: f64, lim: f64) -> (V2, V2, bool) {
    let (mut p, mut v, mut hit) = ([p[0] + v[0] * dt, p[1] + v[1] * dt], v, false);
    for ax in 0..2 {
        if p[ax].abs() > lim {
            p[ax] = (lim.copysign(p[ax]) * 2.0 - p[ax]).clamp(-lim, lim);
            v[ax] = -v[ax];
            hit = true;
        }
    }
    (p, v, hit)
}

/// A lever's angle `since` seconds after a flip that lasts `dur`: up through `turn` over the first third, back over
/// the rest.
pub fn lever_angle(rest: f64, turn: f64, since: f64, dur: f64) -> f64 {
    if since < 0.0 || since >= dur || dur <= 0.0 {
        return rest;
    }
    let s = since / dur;
    let up = if s < 1.0 / 3.0 {
        s * 3.0
    } else {
        1.0 - (s - 1.0 / 3.0) * 1.5
    };
    rest + turn * up
}

/// Whether a lever of length `len` hinged at `hinge`, flipping from `rest` through `turn`, passes within `reach` of
/// `p`.
pub fn sweep_hits(hinge: V2, rest: f64, turn: f64, len: f64, p: V2, reach: f64) -> bool {
    (0..=8).any(|i| {
        let a = rest + turn * f64::from(i) / 8.0;
        let tip = geom::add(hinge, [len * dmath::cos(a), len * dmath::sin(a)]);
        geom::hypot(geom::sub(p, geom::seg_pt(p, hinge, tip))) < reach
    })
}

/// Ball `j` can be popped, batted and steered now: no other step drives it.
fn free(f: &Fight, j: usize) -> bool {
    let b = &f.balls[j];
    !(b.walking
        || b.swan.is_some()
        || b.strut.is_some()
        || b.dive.is_some()
        || b.air
        || b.held
        || b.grabbed
        || b.pinned
        || b.smashed > 0.0
        || b.anc.is_some()
        || rewinding(f, j))
}

// ---------------------------------------------------------------------------------------------- PAD BUMPERS

/// The grid tick: on its grid a bass sax that is not stunned and not tilting tosses a pad.
pub fn tick(f: &mut Fight, k: usize, k16: i64) {
    if stunned(f, k) || f.bumpers.tilt[k].is_some() || f.winner.is_some() {
        return;
    }
    let w = weapon(f, k).clone();
    let main16 = py::round_half_even(4.0 * w.every) as i64;
    let ev16 = (py::round_half_even(main16 as f64 / f.ab_mult(k)) as i64).max(1);
    if py::imod_py(k16, ev16) != 0 {
        return;
    }
    let (o, big) = (1 - k, f.rules.r);
    let (me, them) = (f.balls[k].p, f.balls[o].p);
    let ev = f.balls[o].v;
    let heading = if geom::norm(ev) > 1e-9 {
        unit(ev)
    } else {
        unit(geom::sub(them, me))
    };
    let r = w.r * big;
    let mut taken: Vec<(V2, f64)> = f.bumpers.pads[k].iter().map(|p| (p.p, w.gap * big)).collect();
    taken.extend(f.bumpers.air[k].iter().map(|t| (t.p1, w.gap * big)));
    taken.push((them, radius(f, o) + r + 0.05));
    taken.push((me, radius(f, k) + r + 0.05));
    let want = geom::add(them, geom::scale(heading, w.ahead * big));
    let Some(p1) = spot(want, &taken, f.rules.a - r - 0.02, w.gap * big) else {
        return;
    };
    let sixteenth = f.rules.beat / 4.0 / f.ab_mult(k);
    let id = f.bumpers.next_id;
    f.bumpers.next_id += 1;
    let t1 = f.t + w.air16 * sixteenth;
    f.bumpers.air[k].push(Toss {
        id,
        p0: me,
        p1,
        t0: f.t,
        t1,
        r,
        pop: Pop::of(&w),
        once: false,
    });
    toss_event(f, k, id, me, p1, t1);
}

fn toss_event(f: &mut Fight, k: usize, id: i64, p0: V2, p1: V2, t1: f64) {
    f.ev(
        "bumper_toss",
        k as i64,
        vec![
            Value::Int(id),
            Value::Float(p0[0]),
            Value::Float(p0[1]),
            Value::Float(p1[0]),
            Value::Float(p1[1]),
            Value::Float(t1),
        ],
    );
}

/// How many pads owner `k` may have on the floor now.
fn cap(f: &Fight, k: usize) -> usize {
    if f.bumpers.tilt[k].is_some() {
        usize::MAX
    } else if is(f, k) {
        (f.bumpers.kept[k].floor() as usize).max(1)
    } else {
        0
    }
}

/// Closes owner `k`'s oldest pads until no more than its cap are down.
fn trim(f: &mut Fight, k: usize) {
    let cap = cap(f, k);
    while f.bumpers.pads[k].len() > cap {
        let id = f.bumpers.pads[k].remove(0).id;
        f.ev("bumper_off", k as i64, vec![Value::Int(id)]);
    }
}

/// Tossed pads whose time has come land.
fn land(f: &mut Fight, k: usize) {
    let mut i = 0;
    let mut landed = false;
    while i < f.bumpers.air[k].len() {
        if f.t + 1e-9 < f.bumpers.air[k][i].t1 {
            i += 1;
            continue;
        }
        let t = f.bumpers.air[k].remove(i);
        f.bumpers.pads[k].push(Pad {
            id: t.id,
            p: t.p1,
            r: t.r,
            pop: t.pop,
            sleep_until: NEVER,
            touching: false,
            lit: NEVER,
            once: t.once,
            spent: false,
        });
        f.ev(
            "bumper",
            k as i64,
            vec![
                Value::Int(t.id),
                Value::Float(t.p1[0]),
                Value::Float(t.p1[1]),
                Value::Float(t.r),
            ],
        );
        landed = true;
    }
    if landed {
        trim(f, k);
    }
}

/// Owner `k`'s pad nearest `p` that can pop now, but not pad `skip`.
fn next_pad(f: &Fight, k: usize, p: V2, skip: Option<usize>) -> Option<V2> {
    f.bumpers.pads[k]
        .iter()
        .enumerate()
        .filter(|(j, q)| Some(*j) != skip && f.t >= q.sleep_until && !(q.once && q.spent))
        .map(|(_, q)| (geom::hypot(geom::sub(q.p, p)), q.p))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, q)| q)
}

/// The pads pop an enemy that touches them.
fn pads_step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    for i in 0..f.bumpers.pads[k].len() {
        let pad = &f.bumpers.pads[k][i];
        let touch = geom::hypot(geom::sub(f.balls[o].p, pad.p)) < radius(f, o) + pad.r;
        if !touch {
            f.bumpers.pads[k][i].touching = false;
            continue;
        }
        if pad.touching || f.t < pad.sleep_until || (pad.once && pad.spent) || f.winner.is_some() || !free(f, o) {
            continue;
        }
        pop(f, k, o, i);
    }
}

fn pop(f: &mut Fight, k: usize, o: usize, i: usize) {
    let pad = f.bumpers.pads[k][i].clone();
    let (n0, last) = f.bumpers.chain[k];
    let n = if n0 > 0 && f.t - last <= pad.pop.chain_t {
        n0 + 1
    } else {
        1
    };
    let ep = f.balls[o].p;
    let away = unit(geom::sub(ep, pad.p));
    let at = geom::add(pad.p, geom::scale(away, pad.r));
    {
        let p = &mut f.bumpers.pads[k][i];
        p.touching = true;
        p.sleep_until = f.t + pad.pop.cool;
        p.spent = true;
    }
    if !f.damage(k, o, chain_dmg(&pad.pop, n), "bumper", at, n) {
        return;
    }
    f.bumpers.chain[k] = (n, f.t);
    f.bumpers.pads[k][i].lit = f.t;
    let tipping = f.bumpers.tilt[k].as_ref().filter(|t| t.tipping).map(|t| t.down);
    let dir = match tipping {
        // down the slope, a little off the pad
        Some(down) => unit(geom::add(geom::scale(down, 0.7), geom::scale(away, 0.3))),
        None => match next_pad(f, k, ep, Some(i)) {
            // toward the next pad, unless it lies behind
            Some(q) if geom::dot(away, unit(geom::sub(q, ep))) > -0.5 => {
                turn_toward(away, geom::sub(q, ep), pad.pop.aim)
            }
            _ => away,
        },
    };
    f.knock(o, dir, pad.pop.kick);
    f.ev(
        "bumper_pop",
        k as i64,
        vec![
            Value::Int(pad.id),
            Value::Int(n),
            Value::Float(at[0]),
            Value::Float(at[1]),
        ],
    );
    if is(f, k) && f.bumpers.tilt[k].is_none() {
        let w = weapon(f, k);
        if n == py::round_half_even(w.chain_min) as i64 && f.bumpers.kept[k] < w.n_max {
            f.bumpers.kept[k] = py::py_min(w.n_max, f.bumpers.kept[k] + 1.0);
            let kept = f.bumpers.kept[k].floor() as i64;
            f.ev("bumper_grow", k as i64, vec![Value::Int(kept)]);
        }
    }
}

// ---------------------------------------------------------------------------------------------- FLIPPERS

/// `flippers`: two levers on the ropes at the corner nearest the enemy.
pub fn start_flippers(f: &mut Fight, k: usize, ab: &AbilityCfg) {
    let (a, big) = (f.rules.a, f.rules.r);
    let ep = f.balls[1 - k].p;
    let (sx, sz) = (
        if ep[0] >= 0.0 { 1.0 } else { -1.0 },
        if ep[1] >= 0.0 { 1.0 } else { -1.0 },
    );
    let inset = (param(ab, "inset") * 2.0 * a).clamp(0.2, 2.0 * a);
    let (h1, h2) = ([sx * (a - inset), sz * a], [sx * a, sz * (a - inset)]);
    let corner = [sx * a, sz * a];
    let u = unit(geom::sub(h2, h1));
    let to_corner = geom::sub(corner, h1);
    // +1 when the corner lies anticlockwise of lever 1
    let side = if u[0] * to_corner[1] - u[1] * to_corner[0] >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let sweep = param(ab, "sweep").to_radians();
    let beat = f.rules.beat;
    let until = f.t + ab_dur(f, ab);
    f.bumpers.flip[k] = Some(Flippers {
        hinge: [h1, h2],
        rest: [
            dmath::atan2(u[1], u[0]) + side * REST,
            dmath::atan2(-u[1], -u[0]) - side * REST,
        ],
        turn: [-side * sweep, side * sweep],
        len: param(ab, "len") * big,
        drain_to: [sx * (a - big), sz * (a - big)],
        t0: f.t,
        until,
        beat,
        next: f.t + beat,
        last: NEVER,
        n: 0,
        dmg: param(ab, "dmg"),
        knock: param(ab, "knock"),
        drain: param(ab, "drain"),
    });
    f.ev(
        "flippers",
        k as i64,
        vec![Value::Float(corner[0]), Value::Float(corner[1]), Value::Float(until)],
    );
}

fn flippers_step(f: &mut Fight, k: usize, dt: f64) {
    let Some(fl) = f.bumpers.flip[k].clone() else {
        return;
    };
    if f.t >= fl.until || f.winner.is_some() {
        f.bumpers.flip[k] = None;
        f.ev("flippers_off", k as i64, vec![]);
        return;
    }
    let o = 1 - k;
    if free(f, o) && !stunned(f, o) {
        let b = &mut f.balls[o];
        b.v = turn_toward(b.v, geom::sub(fl.drain_to, b.p), fl.drain * dt);
    }
    if f.t + 1e-9 < fl.next {
        return;
    }
    let n = fl.n + 1;
    if let Some(s) = f.bumpers.flip[k].as_mut() {
        s.n = n;
        s.last = f.t;
        s.next += s.beat;
    }
    f.ev("flip", k as i64, vec![Value::Int(n)]);
    if !free(f, o) {
        return;
    }
    let ep = f.balls[o].p;
    let reach = radius(f, o) + LEVER_R;
    for j in 0..2 {
        if !sweep_hits(fl.hinge[j], fl.rest[j], fl.turn[j], fl.len, ep, reach) {
            continue;
        }
        if f.damage(k, o, fl.dmg, "flipper", ep, j as i64) {
            let to = next_pad(f, k, ep, None).unwrap_or([0.0, 0.0]);
            let mut dir = geom::sub(to, ep);
            if geom::hypot(dir) < 1e-6 {
                dir = geom::sub([0.0, 0.0], fl.drain_to);
            }
            f.knock(o, unit(dir), fl.knock);
        }
        break;
    }
}

// ---------------------------------------------------------------------------------------------- MULTIBALL

/// `multiball`: three pearls load at the bell.
pub fn start_multiball(f: &mut Fight, k: usize, ab: &AbilityCfg) {
    let sixteenth = f.rules.beat / 4.0;
    let until = f.t + ab_dur(f, ab);
    let s0 = param(ab, "speed") * f.rules.v;
    let fan = param(ab, "fan").to_radians();
    f.bumpers.loaded[k].clear();
    for i in 0..3 {
        f.bumpers.loaded[k].push(Loaded {
            at: f.t + f64::from(i) * param(ab, "gap16") * sixteenth,
            off: f64::from(i - 1) * fan,
            pearl: Pearl {
                i: i64::from(i),
                p: [0.0, 0.0],
                v: [0.0, 0.0],
                r: param(ab, "r") * f.rules.r,
                s0,
                s_max: (param(ab, "speed_max") * f.rules.v).max(s0),
                boost: param(ab, "boost").max(1.0),
                until,
                quiet_until: NEVER,
                dmg: param(ab, "dmg"),
                knock: param(ab, "knock"),
                cool: param(ab, "cool"),
            },
        });
    }
    f.ev("multiball", k as i64, vec![Value::Float(until)]);
}

fn bounce_event(f: &mut Fight, k: usize, i: i64, what: i64, p: V2) {
    f.ev(
        "pearl_bounce",
        k as i64,
        vec![Value::Int(i), Value::Int(what), Value::Float(p[0]), Value::Float(p[1])],
    );
}

fn pearls_step(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    // the loaded pearls whose time has come fire
    let mut i = 0;
    while i < f.bumpers.loaded[k].len() {
        if f.t + 1e-9 < f.bumpers.loaded[k][i].at {
            i += 1;
            continue;
        }
        let l = f.bumpers.loaded[k].remove(i);
        if f.winner.is_some() {
            continue;
        }
        let (me, them) = (f.balls[k].p, f.balls[o].p);
        let dir = rot(unit(geom::sub(them, me)), l.off);
        let mut pearl = l.pearl;
        let lim = f.rules.a - pearl.r;
        pearl.p = clamp_in(geom::add(me, geom::scale(dir, radius(f, k) + pearl.r)), lim);
        pearl.v = geom::scale(dir, pearl.s0);
        f.ev("pearl", k as i64, vec![Value::Int(pearl.i)]);
        f.bumpers.pearls[k].push(pearl);
    }
    let mut j = 0;
    while j < f.bumpers.pearls[k].len() {
        let mut q = f.bumpers.pearls[k][j].clone();
        if f.t >= q.until {
            f.bumpers.pearls[k].remove(j);
            f.ev(
                "pearl_off",
                k as i64,
                vec![Value::Int(q.i), Value::Float(q.p[0]), Value::Float(q.p[1])],
            );
            continue;
        }
        let (p, v, roped) = pearl_move(q.p, q.v, dt, f.rules.a - q.r);
        q.p = p;
        q.v = v;
        if roped {
            bounce_event(f, k, q.i, 0, q.p);
        }
        // its owner's pads: a bounce, faster each time
        for pi in 0..f.bumpers.pads[k].len() {
            let pad = &f.bumpers.pads[k][pi];
            let d = geom::sub(q.p, pad.p);
            if geom::hypot(d) < pad.r + q.r && geom::dot(q.v, d) < 0.0 {
                let n = unit(d);
                let vn = geom::dot(q.v, n);
                let out = [q.v[0] - 2.0 * vn * n[0], q.v[1] - 2.0 * vn * n[1]];
                let s = py::py_min(geom::norm(out) * q.boost, q.s_max);
                q.v = geom::scale(unit(out), s);
                f.bumpers.pads[k][pi].lit = f.t;
                bounce_event(f, k, q.i, 1, q.p);
                break;
            }
        }
        // the enemy: a sting and a bounce
        let d = geom::sub(q.p, f.balls[o].p);
        if geom::hypot(d) < radius(f, o) + q.r && f.t >= q.quiet_until && f.winner.is_none() && free(f, o) {
            q.quiet_until = f.t + q.cool;
            let along = unit(q.v);
            if geom::dot(q.v, d) < 0.0 {
                let n = unit(d);
                let vn = geom::dot(q.v, n);
                q.v = [q.v[0] - 2.0 * vn * n[0], q.v[1] - 2.0 * vn * n[1]];
            }
            if f.damage(k, o, q.dmg, "pearl", q.p, q.i) {
                f.knock(o, along, q.knock);
            }
            bounce_event(f, k, q.i, 2, q.p);
        }
        f.bumpers.pearls[k][j] = q;
        j += 1;
    }
}

// ---------------------------------------------------------------------------------------------- TILT

/// `tilt`: the ball plants itself; the pads hop into the lane halfway through the wind-up.
pub fn start_tilt(f: &mut Fight, k: usize, ab: &AbilityCfg) {
    if f.bumpers.tilt[k].is_some() {
        return;
    }
    let (beat, big) = (f.rules.beat, f.rules.r);
    let tele = param(ab, "tele_beats") * beat;
    let (t_tip, until) = (f.t + tele, f.t + tele + param(ab, "dur_beats") * beat);
    let was = (f.balls[k].walking, f.balls[k].walker);
    f.bumpers.tilt[k] = Some(Tilt {
        t0: f.t,
        t_set: f.t + 0.5 * tele,
        t_tip,
        until,
        set: false,
        tipping: false,
        down: [0.0, 0.0],
        corner: [0.0, 0.0],
        slide: param(ab, "slide"),
        pads: (py::round_half_even(param(ab, "pads")) as usize).clamp(1, 8),
        pad_r: param(ab, "pad_r") * big,
        pop: Pop {
            dmg: param(ab, "dmg"),
            kick: param(ab, "kick"),
            aim: 0.0,
            cool: 0.0,
            chain_t: param(ab, "chain_t"),
            chain_k: param(ab, "chain_k"),
            chain_max: param(ab, "tilt_chain_max"),
        },
        lane0: param(ab, "lane0") * big,
        lane_end: param(ab, "lane_end") * big,
        zig: param(ab, "zig") * big,
        slam_dmg: param(ab, "slam_dmg"),
        stun: param(ab, "stun_beats") * beat,
        was,
    });
    // pads still in the air never land: the lane is laid afresh
    f.bumpers.air[k].clear();
    let b = &mut f.balls[k];
    b.walking = true;
    b.walker = true;
    f.ev("tilt_start", k as i64, vec![Value::Float(t_tip), Value::Float(until)]);
}

/// The pads hop into the lane: the ones on the floor from where they lie, new ones from the ball.
fn tilt_set(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(mut t) = f.bumpers.tilt[k].clone() else {
        return;
    };
    let ep = f.balls[o].p;
    t.corner = far_corner(ep, f.rules.a - radius(f, o));
    t.down = unit(geom::sub(t.corner, ep));
    t.set = true;
    let lim = f.rules.a - t.pad_r - 0.02;
    let me = f.balls[k].p;
    let keep_off = radius(f, k) + t.pad_r + 0.05;
    let places: Vec<V2> = lane(ep, t.corner, t.pads, t.lane0, t.lane_end, t.zig, lim)
        .into_iter()
        .map(|p| {
            // off the planted ball, along the lane
            if geom::hypot(geom::sub(p, me)) < keep_off {
                clamp_in(geom::add(me, geom::scale(t.down, keep_off)), lim)
            } else {
                p
            }
        })
        .collect();
    let old: Vec<Pad> = std::mem::take(&mut f.bumpers.pads[k]);
    for (i, p1) in places.iter().enumerate() {
        let (id, p0) = match old.get(i) {
            Some(pad) => (pad.id, pad.p),
            None => {
                let id = f.bumpers.next_id;
                f.bumpers.next_id += 1;
                (id, me)
            }
        };
        f.bumpers.air[k].push(Toss {
            id,
            p0,
            p1: *p1,
            t0: f.t,
            t1: t.t_tip,
            r: t.pad_r,
            pop: t.pop,
            once: true,
        });
        toss_event(f, k, id, p0, *p1, t.t_tip);
    }
    for pad in old.iter().skip(places.len()) {
        f.ev("bumper_off", k as i64, vec![Value::Int(pad.id)]);
    }
    f.ev(
        "tilt_set",
        k as i64,
        vec![
            Value::Float(t.down[0]),
            Value::Float(t.down[1]),
            Value::Float(t.corner[0]),
            Value::Float(t.corner[1]),
        ],
    );
    f.bumpers.tilt[k] = Some(t);
}

/// TILT ends: the ball is free again, the pads go back to what the owner keeps, and (when `slam`) the enemy is
/// slammed.
fn tilt_end(f: &mut Fight, k: usize, slam: bool) {
    let Some(t) = f.bumpers.tilt[k].take() else {
        return;
    };
    let o = 1 - k;
    {
        let b = &mut f.balls[k];
        (b.walking, b.walker) = t.was;
    }
    f.bumpers.air[k].clear();
    let own = is(f, k).then(|| Pop::of(weapon(f, k)));
    for pad in &mut f.bumpers.pads[k] {
        pad.once = false;
        pad.spent = false;
        if let Some(pop) = own {
            pad.pop = pop;
        }
    }
    trim(f, k);
    f.bumpers.chain[k] = (0, 0.0);
    let ep = f.balls[o].p;
    let mut landed = false;
    if slam && f.winner.is_none() {
        landed = f.damage(k, o, t.slam_dmg, "tilt", ep, 0);
        // an enemy another step drives takes the hit where it is: nothing moves or stuns it
        if landed && free(f, o) {
            let back = if geom::hypot(ep) > 1e-6 {
                geom::scale(ep, -1.0)
            } else {
                geom::scale(t.down, -1.0)
            };
            f.knock(o, unit(back), SLAM_KNOCK);
            let b = &mut f.balls[o];
            b.stun = geom::py_max(b.stun, t.stun);
        }
    }
    f.ev(
        "tilt_slam",
        k as i64,
        vec![Value::Float(ep[0]), Value::Float(ep[1]), Value::Int(i64::from(landed))],
    );
}

/// After a clash that found fighter `k` at `was`: a ball its TILT planted is not pressed out through the ropes by
/// another that gives no way either (a walking bass, a marching sousaphone, a rolling drum, a strutting tenor). The
/// other stops short instead, as a walker does against a ball pinned to the ropes. (From the second edition of the fight
/// rework's ground rules on; a fight made before it goes as it went.)
pub fn clash_planted(f: &mut Fight, k: usize, was: V2) {
    if f.bumpers.tilt[k].is_none() {
        return;
    }
    let lim = f.rules.a - radius(f, k);
    let mut back = [0.0, 0.0];
    for ax in 0..2 {
        let lim = geom::py_max(lim, was[ax].abs());
        let p = &mut f.balls[k].p[ax];
        let held = geom::np_clip(*p, -lim, lim);
        back[ax] = *p - held;
        *p = held;
    }
    if back != [0.0, 0.0] {
        let o = 1 - k;
        f.balls[o].p = geom::sub(f.balls[o].p, back);
        if crate::kinds::walk::is(f, o) {
            crate::kinds::walk::clash_pinned(f, o);
        }
    }
}

fn tilt_step(f: &mut Fight, k: usize, dt: f64) {
    let Some(t) = f.bumpers.tilt[k].clone() else {
        return;
    };
    if f.winner.is_some() {
        tilt_end(f, k, false);
        return;
    }
    if !t.set {
        if f.t + 1e-9 >= t.t_set {
            tilt_set(f, k);
        }
        return;
    }
    if !t.tipping {
        if f.t + 1e-9 >= t.t_tip {
            if let Some(s) = f.bumpers.tilt[k].as_mut() {
                s.tipping = true;
            }
            f.bumpers.chain[k] = (0, 0.0);
            f.ev("tilt_tip", k as i64, vec![]);
        }
        return;
    }
    let o = 1 - k;
    if free(f, o) {
        let b = &mut f.balls[o];
        b.v = turn_toward(b.v, geom::sub(t.corner, b.p), t.slide * dt);
        b.boost = geom::py_max(b.boost, SLIDE_BOOST);
    }
    let edge = f.rules.a - radius(f, o) - 0.08;
    let ep = f.balls[o].p;
    let at_ropes = (0..2).any(|ax| t.down[ax].abs() > 0.3 && ep[ax] * t.down[ax].signum() > edge);
    if at_ropes || f.t >= t.until {
        tilt_end(f, k, true);
    }
}

// ---------------------------------------------------------------------------------------------- the step, the record

/// The later step: tilts move on, tossed pads land, pads pop, levers flip, pearls fly.
pub fn step(f: &mut Fight, dt: f64) {
    for k in 0..2 {
        tilt_step(f, k, dt);
        land(f, k);
        pads_step(f, k);
        flippers_step(f, k, dt);
        pearls_step(f, k, dt);
    }
}

/// The record keys this kind adds: `BUMPERS` when pads, levers or pearls can be in the ring.
pub fn record_keys(f: &Fight) -> &'static [&'static str] {
    if live(f) { &["BUMPERS"] } else { &[] }
}

fn row(v: [f64; 8]) -> Value {
    Value::List(
        v.iter()
            .enumerate()
            .map(|(i, x)| if i < 2 { Value::Int(*x as i64) } else { Value::Float(*x) })
            .collect(),
    )
}

/// This kind's rows of one frame.
pub(crate) fn snap(f: &Fight, out: &mut Frames) {
    let mut rows = Vec::new();
    for k in 0..2 {
        let kf = k as f64;
        for p in &f.bumpers.pads[k] {
            let asleep = f.t < p.sleep_until || (p.once && p.spent);
            rows.push(row([
                kf,
                0.0,
                p.r,
                (f.t - p.lit).clamp(0.0, 9.0),
                p.p[0],
                p.p[1],
                p.id as f64,
                f64::from(u8::from(asleep)),
            ]));
        }
        for t in &f.bumpers.air[k] {
            let s = ((f.t - t.t0) / (t.t1 - t.t0).max(1e-9)).clamp(0.0, 1.0);
            let now = geom::add(t.p0, geom::scale(geom::sub(t.p1, t.p0), s));
            rows.push(row([kf, 1.0, s, t.r, now[0], now[1], t.p1[0], t.p1[1]]));
        }
        if let Some(fl) = &f.bumpers.flip[k] {
            let left = ((fl.until - f.t) / (fl.until - fl.t0).max(1e-9)).clamp(0.0, 1.0);
            for j in 0..2 {
                let a = lever_angle(fl.rest[j], fl.turn[j], f.t - fl.last, fl.beat * 0.5);
                rows.push(row([
                    kf,
                    2.0,
                    a,
                    fl.len,
                    fl.hinge[j][0],
                    fl.hinge[j][1],
                    fl.rest[j],
                    left,
                ]));
            }
        }
        for q in &f.bumpers.pearls[k] {
            let fast = geom::norm(q.v) / q.s0.max(1e-9);
            rows.push(row([kf, 3.0, q.r, fast, q.p[0], q.p[1], q.v[0], q.v[1]]));
        }
        if let Some(t) = &f.bumpers.tilt[k] {
            let (phase, done) = if t.tipping {
                (1.0, (f.t - t.t_tip) / (t.until - t.t_tip).max(1e-9))
            } else {
                (0.0, (f.t - t.t0) / (t.t_tip - t.t0).max(1e-9))
            };
            let me = f.balls[k].p;
            rows.push(row([
                kf,
                4.0,
                phase,
                done.clamp(0.0, 1.0),
                t.down[0],
                t.down[1],
                me[0],
                me[1],
            ]));
        }
    }
    out.push_nested("BUMPERS", Value::List(rows));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fight::Setup;
    use crate::roster::{FighterCfg, parse_roster};
    use crate::rules::Rules;
    use crate::testing::{fight, fighter};

    /// The kit's roster and the Studio's new fighters (BASS SAX is one).
    fn roster() -> Vec<FighterCfg> {
        let mut all = crate::testing::roster();
        all.extend(
            parse_roster(include_str!("../../../bf-content/data/roster_new.json")).expect("the new roster loads"),
        );
        all
    }

    fn pair<'a>(all: &'a [FighterCfg], left: &str, right: &str) -> Setup<'a> {
        Setup {
            fighters: [fighter(all, left), fighter(all, right)],
            rules: Rules::new(120.0, 3.5),
            seed: 1,
        }
    }

    /// The bass sax's ability of a kind.
    fn ability<'a>(all: &'a [FighterCfg], kind: &AbilityKind) -> &'a AbilityCfg {
        let bs = fighter(all, "BASS SAX");
        [&bs.unlock1, &bs.unlock2, &bs.low]
            .into_iter()
            .find(|a| &a.kind == kind)
            .unwrap_or_else(|| panic!("BASS SAX has no {kind:?}"))
    }

    /// A fight under way, both balls parked in the far corners, the victim with HP to spare.
    fn under_way<'a>(setup: &Setup<'a>) -> Fight<'a> {
        let mut f = fight(setup, false);
        for k in 0..2 {
            if is(&f, k) {
                super::setup(&mut f, k);
            }
            f.balls[k].hp = 1e6;
        }
        f.t = f.rules.t_fight + 1.0;
        f.balls[0].p = [-2.2, 2.2];
        f.balls[1].p = [2.2, -2.2];
        f
    }

    /// Puts one of owner `k`'s own pads on the floor and returns its place in the list.
    fn pad_at(f: &mut Fight, k: usize, p: V2) -> usize {
        let w = weapon(f, k);
        let id = f.bumpers.next_id;
        f.bumpers.next_id += 1;
        f.bumpers.pads[k].push(Pad {
            id,
            p,
            r: w.r * f.rules.r,
            pop: Pop::of(w),
            sleep_until: NEVER,
            touching: false,
            lit: NEVER,
            once: false,
            spent: false,
        });
        f.bumpers.pads[k].len() - 1
    }

    /// A step's length in these tests.
    const DT: f64 = 1.0 / 240.0;

    fn count(f: &Fight, kind: &str) -> usize {
        f.events.iter().filter(|e| e.kind == kind).count()
    }

    /// The hits of a kind (a hit's fields: who, victim, damage, x, y, how, sub).
    fn hits(f: &Fight, how: &str) -> usize {
        f.events
            .iter()
            .filter(|e| e.kind == "hit" && e.fields[5] == Value::Str(how.into()))
            .count()
    }

    #[test]
    fn a_touch_pops_once_and_the_pad_sleeps_its_cool() {
        let all = roster();
        let mut f = under_way(&pair(&all, "BASS SAX", "FLUTE"));
        let cool = weapon(&f, 0).cool;
        let i = pad_at(&mut f, 0, [0.5, 0.0]);
        let on = [0.5 + 0.5 * f.rules.r, 0.0];
        f.balls[1].p = on;
        let hp = f.balls[1].hp;
        pads_step(&mut f, 0);
        assert_eq!((count(&f, "bumper_pop"), hits(&f, "bumper")), (1, 1));
        assert!(f.balls[1].hp < hp, "the pop hurts");
        assert!((f.bumpers.pads[0][i].sleep_until - (f.t + cool)).abs() < 1e-12);
        assert_eq!(f.bumpers.pads[0][i].lit, f.t);
        // still on it: no second pop
        let hp = f.balls[1].hp;
        pads_step(&mut f, 0);
        // off and back on before the pad wakes: nothing
        f.balls[1].p = [2.2, -2.2];
        pads_step(&mut f, 0);
        f.balls[1].p = on;
        f.t += 0.5 * cool;
        pads_step(&mut f, 0);
        assert_eq!((count(&f, "bumper_pop"), f.balls[1].hp), (1, hp));
        // awake again, it pops again
        f.t += cool;
        pads_step(&mut f, 0);
        assert_eq!(count(&f, "bumper_pop"), 2);
    }

    /// Review focus 1: a ball another step drives (held, in the air, grabbed, pinned, walking, smashed) touches a
    /// pad, stands in a flip and slides on a tilted table: nothing pops it, bats it or turns it.
    #[test]
    fn a_ball_another_step_drives_is_left_alone() {
        let all = roster();
        type Flag = fn(&mut crate::ball::Ball);
        let flags: [(&str, Flag); 6] = [
            ("held", |b| b.held = true),
            ("air", |b| b.air = true),
            ("grabbed", |b| b.grabbed = true),
            ("pinned", |b| b.pinned = true),
            ("walking", |b| b.walking = true),
            ("smashed", |b| b.smashed = 1.0),
        ];
        for (name, set) in flags {
            // a pad
            let mut f = under_way(&pair(&all, "BASS SAX", "FLUTE"));
            pad_at(&mut f, 0, [0.5, 0.0]);
            f.balls[1].p = [0.7, 0.0];
            set(&mut f.balls[1]);
            let (hp, v) = (f.balls[1].hp, f.balls[1].v);
            pads_step(&mut f, 0);
            assert_eq!(
                (count(&f, "bumper_pop"), f.balls[1].hp, f.balls[1].v),
                (0, hp, v),
                "{name}: a pad"
            );

            // a flip: the levers flip on their beat, and miss it
            let mut f = under_way(&pair(&all, "BASS SAX", "FLUTE"));
            start_flippers(&mut f, 0, ability(&all, &AbilityKind::Flippers));
            let fl = f.bumpers.flip[0].clone().expect("the levers are out");
            let mid = fl.rest[0] + 0.5 * fl.turn[0];
            let spot = geom::add(
                fl.hinge[0],
                geom::scale([dmath::cos(mid), dmath::sin(mid)], 0.6 * fl.len),
            );
            assert!(sweep_hits(fl.hinge[0], fl.rest[0], fl.turn[0], fl.len, spot, f.rules.r));
            f.balls[1].p = spot;
            set(&mut f.balls[1]);
            let (hp, v) = (f.balls[1].hp, f.balls[1].v);
            f.t = fl.next;
            flippers_step(&mut f, 0, DT);
            assert_eq!(count(&f, "flip"), 1, "{name}: the levers still flip");
            assert_eq!(
                (hits(&f, "flipper"), f.balls[1].hp, f.balls[1].v),
                (0, hp, v),
                "{name}: a flip"
            );

            // a tilted table
            let mut f = under_way(&pair(&all, "BASS SAX", "FLUTE"));
            f.balls[1].p = [0.0, 0.0];
            start_tilt(&mut f, 0, ability(&all, &AbilityKind::Tilt));
            let t = f.bumpers.tilt[0].clone().expect("a tilt");
            f.t = t.t_set;
            tilt_step(&mut f, 0, DT);
            f.t = t.t_tip;
            tilt_step(&mut f, 0, DT);
            set(&mut f.balls[1]);
            let v = f.balls[1].v;
            f.t += DT;
            tilt_step(&mut f, 0, DT);
            assert_eq!(f.balls[1].v, v, "{name}: the tilt");
        }
        // the same three on a free ball do land (the cases above test something)
        let mut f = under_way(&pair(&all, "BASS SAX", "FLUTE"));
        start_flippers(&mut f, 0, ability(&all, &AbilityKind::Flippers));
        let fl = f.bumpers.flip[0].clone().expect("the levers are out");
        let mid = fl.rest[0] + 0.5 * fl.turn[0];
        f.balls[1].p = geom::add(
            fl.hinge[0],
            geom::scale([dmath::cos(mid), dmath::sin(mid)], 0.6 * fl.len),
        );
        f.t = fl.next;
        flippers_step(&mut f, 0, DT);
        assert_eq!(hits(&f, "flipper"), 1);
    }

    /// Review focus 2: however a TILT ends (its time is up, the enemy reaches the ropes, the fight is over), the
    /// owner's ball is let go and the pads go back to the number kept.
    #[test]
    fn a_tilt_always_lets_its_ball_go_and_puts_the_pads_back() {
        let all = roster();
        let ab = ability(&all, &AbilityKind::Tilt);
        for end in ["time", "ropes", "over"] {
            let mut f = under_way(&pair(&all, "BASS SAX", "FLUTE"));
            let kept = f.bumpers.kept[0].floor() as usize;
            pad_at(&mut f, 0, [-1.0, -1.0]);
            f.balls[1].p = [0.3, 0.2];
            start_tilt(&mut f, 0, ab);
            // a second TILT inside the first does nothing
            start_tilt(&mut f, 0, ab);
            assert_eq!(count(&f, "tilt_start"), 1);
            assert!(f.balls[0].walking && f.balls[0].walker, "planted");
            let t = f.bumpers.tilt[0].clone().expect("a tilt");
            f.t = t.t_set;
            tilt_step(&mut f, 0, DT);
            assert_eq!(f.bumpers.air[0].len(), t.pads, "the lane's pads are in the air");
            f.t = t.t_tip;
            tilt_step(&mut f, 0, DT);
            land(&mut f, 0);
            assert_eq!((f.bumpers.pads[0].len(), count(&f, "tilt_tip")), (t.pads, 1));
            assert!(f.bumpers.pads[0].iter().all(|p| p.once));
            let hp = f.balls[1].hp;
            match end {
                "time" => f.t = t.until,
                "ropes" => {
                    let s = f.bumpers.tilt[0].clone().expect("still tilting");
                    f.balls[1].p = s.corner;
                    f.t += DT;
                }
                _ => f.winner = Some(1),
            }
            tilt_step(&mut f, 0, DT);
            assert!(f.bumpers.tilt[0].is_none(), "{end}: over");
            assert!(!f.balls[0].walking && !f.balls[0].walker, "{end}: let go");
            assert!(
                f.bumpers.pads[0].len() <= kept.max(1),
                "{end}: {} pads",
                f.bumpers.pads[0].len()
            );
            assert!(
                f.bumpers.pads[0].iter().all(|p| !p.once && !p.spent),
                "{end}: plain pads again"
            );
            assert!(f.bumpers.air[0].is_empty());
            assert_eq!(count(&f, "tilt_slam"), 1, "{end}");
            // the slam lands unless the fight is over
            assert_eq!(
                (hits(&f, "tilt"), f.balls[1].hp < hp),
                if end == "over" { (0, false) } else { (1, true) }
            );
        }
    }

    /// Review focus 3: FLIPPERS, MULTIBALL and TILT fired by a ball that does not own the pads weapon run on their
    /// own numbers, with no weapon to read and no pads kept.
    #[test]
    fn the_three_moves_run_without_the_pads_weapon() {
        let all = roster();
        for kind in [AbilityKind::Flippers, AbilityKind::Multiball, AbilityKind::Tilt] {
            let ab = ability(&all, &kind);
            let mut f = under_way(&pair(&all, "FLUTE", "TROMBONE"));
            assert!(!is(&f, 0));
            f.balls[1].p = [0.4, -0.3];
            crate::abilities::fire(&mut f, 0, ab);
            let dt = f.rules.dt;
            let steps = (20.0 / dt) as usize;
            for _ in 0..steps {
                f.t += dt;
                step(&mut f, dt);
            }
            let text = format!("{:?}", f.events);
            assert!(
                !text.contains("NaN") && !text.contains("inf"),
                "{kind:?}: a number that is not one"
            );
            assert_eq!(
                (f.bumpers.kept[0], count(&f, "bumper_grow")),
                (0.0, 0),
                "{kind:?}: it keeps no pads"
            );
            assert!(
                f.bumpers.pads[0].is_empty() && f.bumpers.air[0].is_empty(),
                "{kind:?}: no pad is left"
            );
            assert!(f.bumpers.flip[0].is_none() && f.bumpers.pearls[0].is_empty() && f.bumpers.tilt[0].is_none());
            assert!(!f.balls[0].walking, "{kind:?}: the ball is free");
            match kind {
                AbilityKind::Flippers => {
                    assert!(
                        count(&f, "flip") >= 2 && count(&f, "flippers_off") == 1,
                        "the levers flip, then go"
                    );
                }
                AbilityKind::Multiball => {
                    assert_eq!((count(&f, "pearl"), count(&f, "pearl_off")), (3, 3));
                }
                _ => {
                    assert_eq!((count(&f, "tilt_start"), count(&f, "tilt_slam")), (1, 1));
                    assert!(count(&f, "bumper") >= 1, "the lane is laid");
                }
            }
        }
    }

    /// Review focus 4: two bass saxes: each keeps its own pads and chain; a ball rolls over its own pads and pops
    /// off the other's.
    #[test]
    fn two_bass_saxes_keep_their_pads_apart() {
        let all = roster();
        let mut f = under_way(&pair(&all, "BASS SAX", "BASS SAX"));
        pad_at(&mut f, 0, [0.5, 0.0]);
        pad_at(&mut f, 1, [-0.5, 0.0]);
        // each on its own pad: nothing
        f.balls[0].p = [0.6, 0.0];
        f.balls[1].p = [-0.6, 0.0];
        step(&mut f, DT);
        assert_eq!(count(&f, "bumper_pop"), 0);
        // the left ball rolls onto the right one's pad
        f.balls[0].p = [-0.6, 0.0];
        f.balls[1].p = [2.2, -2.2];
        let hp = [f.balls[0].hp, f.balls[1].hp];
        step(&mut f, DT);
        let pops: Vec<_> = f.events.iter().filter(|e| e.kind == "bumper_pop").collect();
        assert_eq!((pops.len(), pops[0].who()), (1, Some(1)));
        assert!(f.balls[0].hp < hp[0] && f.balls[1].hp == hp[1]);
        assert_eq!((f.bumpers.chain[0].0, f.bumpers.chain[1].0), (0, 1));
        assert_eq!((f.bumpers.pads[0].len(), f.bumpers.pads[1].len()), (1, 1));
    }

    #[test]
    fn a_chain_grows_the_pads_kept_up_to_the_most_and_the_oldest_pad_closes() {
        let all = roster();
        let mut f = under_way(&pair(&all, "BASS SAX", "FLUTE"));
        let w = weapon(&f, 0).clone();
        let chain = py::round_half_even(w.chain_min) as usize;
        assert_eq!(f.bumpers.kept[0], w.n0);
        f.balls[1].p = [0.0, 0.0];
        for i in 0..chain {
            pad_at(&mut f, 0, [0.9 * (i as f64 - 1.0), 0.8]);
        }
        // one chain of `chain_min` pops: one more pad kept, once
        for i in 0..chain {
            assert_eq!(f.bumpers.kept[0], w.n0, "not before the chain is long enough");
            pop(&mut f, 0, 1, i);
        }
        assert_eq!((f.bumpers.kept[0], count(&f, "bumper_grow")), (w.n0 + 1.0, 1));
        pop(&mut f, 0, 1, 0);
        assert_eq!(f.bumpers.kept[0], w.n0 + 1.0, "a longer chain grows it no more");
        // chain after chain: never past the most
        for _ in 0..(w.n_max as usize + 3) {
            f.bumpers.chain[0] = (0, 0.0);
            for i in 0..chain {
                pop(&mut f, 0, 1, i);
            }
            assert!(f.bumpers.kept[0] <= w.n_max);
        }
        assert_eq!(f.bumpers.kept[0], w.n_max);
        assert_eq!(count(&f, "bumper_grow"), (w.n_max - w.n0) as usize);

        // the oldest pad closes when one more than the pads kept lands
        let mut f = under_way(&pair(&all, "BASS SAX", "FLUTE"));
        let kept = f.bumpers.kept[0].floor() as usize;
        for i in 0..=kept {
            let id = f.bumpers.next_id;
            f.bumpers.next_id += 1;
            f.bumpers.air[0].push(Toss {
                id,
                p0: f.balls[0].p,
                p1: [i as f64 - 1.0, 1.0],
                t0: f.t - 0.2,
                t1: f.t,
                r: w.r * f.rules.r,
                pop: Pop::of(&w),
                once: false,
            });
        }
        let first = f.bumpers.air[0][0].id;
        land(&mut f, 0);
        assert_eq!((f.bumpers.pads[0].len(), count(&f, "bumper")), (kept, kept + 1));
        assert!(f.bumpers.pads[0].iter().all(|p| p.id != first));
        let off: Vec<_> = f.events.iter().filter(|e| e.kind == "bumper_off").collect();
        assert_eq!((off.len(), &off[0].fields[1]), (1, &Value::Int(first)));
    }

    /// Review focus 5 in a fight: with no free spot in the ring the toss is skipped.
    #[test]
    fn a_full_ring_gets_no_toss() {
        let all = roster();
        let mut f = under_way(&pair(&all, "BASS SAX", "FLUTE"));
        let gap = weapon(&f, 0).gap * f.rules.r;
        let a = f.rules.a;
        let n = (2.0 * a / (0.5 * gap)).ceil() as i64;
        for i in 0..=n {
            for j in 0..=n {
                pad_at(&mut f, 0, [-a + 0.5 * gap * i as f64, -a + 0.5 * gap * j as f64]);
            }
        }
        tick(&mut f, 0, 0);
        assert!(f.bumpers.air[0].is_empty() && count(&f, "bumper_toss") == 0);
        // and with room, the first grid tick tosses one inside the ropes
        let mut f = under_way(&pair(&all, "BASS SAX", "FLUTE"));
        tick(&mut f, 0, 0);
        assert_eq!((f.bumpers.air[0].len(), count(&f, "bumper_toss")), (1, 1));
        let p1 = f.bumpers.air[0][0].p1;
        assert!(p1[0].abs() < a && p1[1].abs() < a);
    }

    fn pop_cfg() -> Pop {
        Pop {
            dmg: 1.2,
            kick: 1.6,
            aim: 0.6,
            cool: 0.35,
            chain_t: 1.2,
            chain_k: 0.5,
            chain_max: 4.0,
        }
    }

    #[test]
    fn a_chain_hits_harder_up_to_its_cap() {
        let p = pop_cfg();
        assert!((chain_dmg(&p, 1) - 1.2).abs() < 1e-12);
        assert!((chain_dmg(&p, 3) - 1.2 * 2.0).abs() < 1e-12);
        assert_eq!(chain_dmg(&p, 4), chain_dmg(&p, 9));
        // a chain number below one counts as the first pop
        assert_eq!(chain_dmg(&p, 0), chain_dmg(&p, 1));
    }

    #[test]
    fn a_turn_keeps_the_speed_and_never_passes_its_limit() {
        let v = turn_toward([2.0, 0.0], [0.0, 1.0], 0.3);
        assert!((geom::norm(v) - 2.0).abs() < 1e-9);
        assert!((dmath::atan2(v[1], v[0]) - 0.3).abs() < 1e-9);
        // a turn smaller than the limit lands on the wanted heading
        let w = turn_toward([1.0, 0.0], [1.0, 0.1], 0.5);
        assert!((w[1] / w[0] - 0.1).abs() < 1e-9);
        // nothing to turn, or nowhere to turn to: left alone, never NaN
        assert_eq!(turn_toward([0.0, 0.0], [1.0, 0.0], 1.0), [0.0, 0.0]);
        assert_eq!(turn_toward([1.0, 0.0], [0.0, 0.0], 1.0), [1.0, 0.0]);
        assert_eq!(turn_toward([1.0, 0.0], [f64::NAN, 0.0], 1.0), [1.0, 0.0]);
        assert_eq!(unit([0.0, 0.0]), [1.0, 0.0]);
        assert_eq!(unit([f64::NAN, 1.0]), [1.0, 0.0]);
    }

    #[test]
    fn a_pad_lands_on_a_free_spot_or_is_not_tossed() {
        // the wanted spot is free
        assert_eq!(spot([1.0, 1.0], &[], 2.6, 1.2), Some([1.0, 1.0]));
        // outside the ropes: moved inside
        assert_eq!(spot([9.0, 0.0], &[], 2.6, 1.2), Some([2.6, 0.0]));
        // taken: a spot beside it, clear of what took it
        let taken = [([1.0, 1.0], 1.2)];
        let p = spot([1.0, 1.0], &taken, 2.6, 1.2).expect("room beside it");
        assert!(geom::hypot(geom::sub(p, [1.0, 1.0])) >= 1.2);
        // a ring with no room at all: no toss, and no endless search
        let full = [([0.0, 0.0], 99.0)];
        assert_eq!(spot([1.0, 1.0], &full, 2.6, 1.2), None);
        assert_eq!(spot([f64::NAN, 1.0], &[], 2.6, 1.2), None);
    }

    #[test]
    fn the_lane_runs_from_the_enemy_to_the_far_corner() {
        let from = [1.0, 0.5];
        let corner = far_corner(from, 2.4);
        assert_eq!(corner, [-2.4, -2.4]);
        assert_eq!(far_corner([0.0, 0.0], 2.4), [2.4, 2.4]);
        let l = lane(from, corner, 5, 1.08, 0.72, 0.42, 2.7);
        assert_eq!(l.len(), 5);
        let run = geom::hypot(geom::sub(corner, from));
        let down = unit(geom::sub(corner, from));
        let mut last = 0.0;
        for p in &l {
            // each further down the slope than the one before, none past the corner, all inside the ropes
            let s = geom::dot(geom::sub(*p, from), down);
            assert!(s > last && s <= run + 1e-9, "{s} after {last}");
            last = s;
            assert!(p[0].abs() <= 2.7 && p[1].abs() <= 2.7);
        }
        // an enemy already near the corner: the pads still lie between it and the corner
        let short = lane([-2.0, -2.0], [-2.4, -2.4], 5, 1.08, 0.72, 0.0, 2.7);
        assert!(short.iter().all(|p| p[0] <= -2.0 && p[0] >= -2.4 - 1e-9));
    }

    #[test]
    fn a_pearl_stays_inside_the_ropes() {
        let (mut p, mut v) = ([2.5, -2.5], [7.0, -5.0]);
        let mut bounces = 0;
        for _ in 0..2000 {
            let (np, nv, hit) = pearl_move(p, v, 1.0 / 120.0, 2.88);
            assert!(np[0].abs() <= 2.88 + 1e-9 && np[1].abs() <= 2.88 + 1e-9);
            assert!((geom::norm(nv) - geom::norm(v)).abs() < 1e-9);
            bounces += usize::from(hit);
            p = np;
            v = nv;
        }
        assert!(bounces > 10);
    }

    #[test]
    fn a_lever_flips_up_and_back_and_bats_what_is_in_its_sweep() {
        assert_eq!(lever_angle(0.2, 1.0, -1.0, 0.25), 0.2);
        assert_eq!(lever_angle(0.2, 1.0, 0.3, 0.25), 0.2);
        assert!((lever_angle(0.2, 1.0, 0.25 / 3.0, 0.25) - 1.2).abs() < 1e-9);
        // a lever along +x flipping a quarter turn anticlockwise sweeps the first quadrant
        let h = [0.0, 0.0];
        assert!(sweep_hits(h, 0.0, dmath::PI / 2.0, 1.4, [0.9, 0.9], 0.66));
        assert!(!sweep_hits(h, 0.0, dmath::PI / 2.0, 1.4, [-1.0, -1.0], 0.66));
        assert!(!sweep_hits(h, 0.0, dmath::PI / 2.0, 1.4, [2.2, 2.2], 0.66));
    }
}
