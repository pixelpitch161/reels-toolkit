//! Weapon kind `tuonela`, ENGLISH HORN's THE SWAN, and its three abilities `river` (RIVER OF TUONELA), `still_water`
//! (STILL WATER) and `neither` (NEITHER ENGLISH NOR A HORN). A Studio kind: the Python kit never had it, so this module
//! is the source of truth (spec `docs/superpowers/specs/2026-12-03-english-horn-fighter-design.md`).
//!
//! The English horn's solo in Sibelius's The Swan of Tuonela is the voice of a swan on the black river round the land
//! of the dead. A white swan swims beside the fighter. A glide takes one cycle of `cycle16` sixteenths (haste divides
//! it). On the cycle's first sixteenth a fighter that is not stunned and not busy with NEITHER ENGLISH NOR A HORN starts
//! one: black water runs out along a gentle curve from the fighter toward an aim point (where the enemy will be when the
//! swan strikes, `lead` of its path, bounced off the ropes; where it stands when it is stunned), no further than
//! `reach` ball radii, over `run16` sixteenths. The swan glides down the water and strikes at sixteenth `strike16`: an
//! enemy whose centre is within `neck` ball radii of the swan's head takes `dmg` (a hit of kind `swan`) and a knock of
//! `knock` along the swan's heading; then the swan glides home and the water fades as the cycle ends. While the
//! enemy's centre is within `wide` ball radii of the water it moves at `slow` of its speed. `reach` starts at `reach0`
//! and grows by `grow` per strike that lands, up to `reach_max`. A glide that has started completes even if the fighter
//! is stunned. The swan is not an obstacle and cannot be hit.
//!
//! - RIVER OF TUONELA: a river `width` ball radii wide runs across the whole ring along the line from the fighter
//!   through the enemy, opening over `open_beats` and flowing for `flow_beats`. An enemy whose centre is in it is
//!   carried downstream at `current` ring units a second (its own way of moving is slowed as in any water, so it cannot
//!   swim against the current), and each beat of the flow it is in the water it takes a cold hit of `dmg_tick` (kind
//!   `cold`).
//! - STILL WATER: a pool of radius `pool` ball radii spreads under the enemy where it stands; inside it the enemy moves
//!   at `slow` of its speed. After `still_beats` the reflection bursts up: an enemy whose centre is in the pool takes
//!   `dmg` (kind `reflection`) and a knock of `knock` away from the pool's centre.
//! - NEITHER ENGLISH NOR A HORN: any glide is called off and the swan swims home. After `wind_beats` a stamp hits the
//!   enemy wherever it is for `dmg_stamp` (kind `stamp`, sub 0: NOT ENGLISH), and `gap_beats` later another (sub 1: NOT
//!   A HORN). Then a mark follows the enemy for `aim_beats`, holds still for `drop_beats`, and a giant pear bell drops
//!   on it: an enemy within `drop_r` ball radii of the mark takes `dmg` (kind `alto_oboe`) and a knock of `knock` away
//!   from the mark. THE SWAN pauses until it is over.
//!
//! Water slows through the ball's own `slow` and `slow_mult`, set again on every step the ball stays in; the
//! strongest slow wins. The river's current moves the ball's position after the move step, kept inside the ropes (so
//! a ball pressed against the far rope stays there without bouncing off it each step).
//!
//! Events: `glide` (owner; aim x, y, when the swan strikes), `swan_strike` (owner; 0/1 landed, x, y), `river` (owner;
//! x, y, dx, dy, when it ends), `river_tick` (owner; 0/1 landed), `river_end` (owner), `still` (owner; x, y, radius in
//! ball radii, when it bursts), `still_burst` (owner; 0/1 landed), `neither` (owner; when the first stamp lands, when
//! the bell drops), `stamp` (owner; which, 0/1 landed, x, y), `alto_oboe` (owner; 0/1 landed, x, y). Recorded as
//! `TUONELA`, rows of 10 `(owner, kind, a, b, c, d, e, f, g, h)`: the swan off its fighter `(owner, 0, state, x, y,
//! heading, strike 0..1, 0, 0, 0)` with state 0 gliding out, 1 striking, 2 gliding home; its water `(owner, 1, run
//! 0..1, x0, y0, cx, cy, x1, y1, fade 0..1)`, a quadratic curve from `x0, y0` through the control point `cx, cy` to
//! `x1, y1`; the river `(owner, 2, 0, x, y, dx, dy, half width, open 0..1, fade 0..1)`, a line through `x, y` along
//! `dx, dy`; the still pool `(owner, 3, 0, x, y, radius, charge 0..1, 0, 0, 0)`; the joke `(owner, 4, stage, mark x,
//! mark y, enemy x, enemy y, stamps done, charge 0..1, 0)` with stage 0 winding up, 1 stamping, 2 the mark following,
//! 3 the mark held.
//!
//! None of this draws from the generator, so a fight without an English horn is unchanged.

use bf_core::dmath;
use bf_core::event::Value;
use bf_core::py;

use crate::abilities::param;
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::record::Frames;
use crate::roster::{AbilityCfg, AbilityKind, TuonelaCfg, WeaponCfg};

/// How far the water's curve bends out to one side, as a share of its length.
const BEND: f64 = 0.22;

/// How many straight pieces the water's curve is measured by.
const PIECES: usize = 16;

/// How long the water takes to fade at the end of its cycle, as a share of the cycle.
const FADE: f64 = 0.25;

/// The slow in a river when the fighter has no swan of its own to say how strong its water is.
const RIVER_SLOW: f64 = 0.55;

/// One glide: the water and the swan on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Glide {
    pub t0: f64,
    /// When the water has run out, when the swan strikes, when the cycle ends (the swan is home and the water gone).
    pub run_at: f64,
    pub strike_at: f64,
    pub end_at: f64,
    /// The curve: from `a` through the control point `c` to `b`.
    pub a: V2,
    pub c: V2,
    pub b: V2,
    /// Whether the swan has struck, and whether it landed.
    pub struck: bool,
    pub landed: bool,
    pub dmg: f64,
    pub knock: f64,
}

/// Where the swan is when it is not on its glide's way out: gliding home from `from`, from `t0` to `t1`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Swan {
    /// Beside its fighter.
    #[default]
    Home,
    /// On the water (its glide says where).
    Out,
    /// Gliding home from `from`.
    Back { from: V2, t0: f64, t1: f64 },
}

/// RIVER OF TUONELA.
#[derive(Clone, Debug, PartialEq)]
pub struct River {
    pub t0: f64,
    /// When it is fully open, and when it stops flowing.
    pub open_at: f64,
    pub end_at: f64,
    /// A point on it and its direction (downstream, away from the fighter).
    pub p: V2,
    pub d: V2,
    /// Its half width, ring units.
    pub half: f64,
    pub current: f64,
    pub dmg_tick: f64,
    /// How many beats of the flow have passed.
    pub ticks: usize,
}

/// STILL WATER.
#[derive(Clone, Debug, PartialEq)]
pub struct Still {
    pub t0: f64,
    pub burst_at: f64,
    pub c: V2,
    /// Its radius, ring units.
    pub r: f64,
    pub slow: f64,
    pub dmg: f64,
    pub knock: f64,
}

/// NEITHER ENGLISH NOR A HORN.
#[derive(Clone, Debug, PartialEq)]
pub struct Joke {
    pub t0: f64,
    /// When the two stamps land, when the mark stops following, when the bell drops.
    pub stamp_at: [f64; 2],
    pub hold_at: f64,
    pub drop_at: f64,
    pub stamps: usize,
    /// Where the mark is.
    pub mark: V2,
    pub dmg_stamp: f64,
    pub drop_r: f64,
    pub dmg: f64,
    pub knock: f64,
}

/// The kind's per-fight state (`Fight::tuonela`), indexed by fighter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// THE SWAN's reach now, in ball radii.
    pub reach: [f64; 2],
    /// How many glides each has started (the water bends to alternate sides).
    pub glides: [usize; 2],
    pub glide: [Option<Glide>; 2],
    pub swan: [Swan; 2],
    pub river: [Option<River>; 2],
    pub still: [Option<Still>; 2],
    pub joke: [Option<Joke>; 2],
}

/// Fighter `k`'s weapon is this kind.
pub fn is(f: &Fight, k: usize) -> bool {
    matches!(f.balls[k].cfg.weapon, WeaponCfg::Tuonela(_))
}

/// A swan, water or a stamp can be in the ring: a fighter is an English horn or has one of its abilities.
pub fn live(f: &Fight) -> bool {
    (0..2).any(|k| {
        is(f, k)
            || crate::abilities::has(f, k, &AbilityKind::River)
            || crate::abilities::has(f, k, &AbilityKind::StillWater)
            || crate::abilities::has(f, k, &AbilityKind::Neither)
    })
}

fn weapon<'a>(f: &Fight<'a>, k: usize) -> &'a TuonelaCfg {
    match &f.balls[k].cfg.weapon {
        WeaponCfg::Tuonela(w) => w,
        other => panic!("fighter {k}'s weapon is {}, not tuonela", other.kind()),
    }
}

/// Setup: the reach starts at `reach0`.
pub fn setup(f: &mut Fight, k: usize) {
    f.tuonela.reach[k] = weapon(f, k).reach0;
}

fn unit(d: V2) -> V2 {
    let n = geom::norm(d);
    if n.is_finite() && n > 1e-9 {
        geom::div(d, n)
    } else {
        [1.0, 0.0]
    }
}

fn lerp(a: V2, b: V2, u: f64) -> V2 {
    [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
}

/// How far along `t0..t1` time `t` is, 0 to 1.
fn share(t: f64, t0: f64, t1: f64) -> f64 {
    ((t - t0) / (t1 - t0).max(1e-9)).clamp(0.0, 1.0)
}

/// `p` kept `margin` inside the ropes.
fn inside_ring(f: &Fight, p: V2, margin: f64) -> V2 {
    let lim = (f.rules.a - margin).max(0.0);
    [p[0].clamp(-lim, lim), p[1].clamp(-lim, lim)]
}

/// The point `u` (0 to 1) along the quadratic curve from `a` through `c` to `b`.
pub fn curve(a: V2, c: V2, b: V2, u: f64) -> V2 {
    let v = 1.0 - u;
    [
        v * v * a[0] + 2.0 * v * u * c[0] + u * u * b[0],
        v * v * a[1] + 2.0 * v * u * c[1] + u * u * b[1],
    ]
}

/// The distance from `p` to the segment `a`..`b`.
fn seg_dist(p: V2, a: V2, b: V2) -> f64 {
    let v = geom::sub(b, a);
    let l2 = v[0] * v[0] + v[1] * v[1];
    let u = if l2 > 1e-12 {
        (((p[0] - a[0]) * v[0] + (p[1] - a[1]) * v[1]) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    geom::hypot(geom::sub(p, lerp(a, b, u)))
}

/// The distance from `p` to the first `upto` (0 to 1) of the curve from `a` through `c` to `b`.
fn curve_dist(p: V2, a: V2, c: V2, b: V2, upto: f64) -> f64 {
    let mut best = f64::INFINITY;
    let mut prev = a;
    for i in 1..=PIECES {
        let q = curve(a, c, b, upto * i as f64 / PIECES as f64);
        best = best.min(seg_dist(p, prev, q));
        prev = q;
    }
    best
}

/// `x` folded back between `-lim` and `lim` as a ball that bounces off both ropes would be.
fn fold(x: f64, lim: f64) -> f64 {
    if lim <= 0.0 || !x.is_finite() {
        return 0.0;
    }
    let t = (x + lim).rem_euclid(4.0 * lim);
    (if t > 2.0 * lim { 4.0 * lim - t } else { t }) - lim
}

/// Where the enemy `o` will be `secs` from now if nothing but the ropes turns it (`lead` of the way along its path,
/// bounces and all); where it is, when it is stunned.
fn aim(f: &Fight, o: usize, lead: f64, secs: f64) -> V2 {
    let b = &f.balls[o];
    if b.stun > 0.0 {
        return inside_ring(f, b.p, radius(f, o));
    }
    let lim = f.rules.a - radius(f, o);
    let to = if f.brain.on {
        // the rework: an enemy that steers is led along its curve
        geom::add(b.p, crate::brain::lead(f, f.balls[1 - o].p, o, lead * secs))
    } else {
        geom::add(b.p, geom::scale(b.v, lead * secs))
    };
    [fold(to[0], lim), fold(to[1], lim)]
}

/// Ball `o` can be slowed by water or carried by a current: no other move is driving it (the move step's own list,
/// less a stun: a stunned ball is still carried).
fn afloat(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    !(rewinding(f, o)
        || b.held
        || b.anc.is_some()
        || b.air
        || b.smashed > 0.0
        || b.walking
        || b.grabbed
        || b.pinned
        || b.swan.is_some()
        || b.strut.is_some()
        || b.dive.is_some())
}

/// Ball `o` stands in water that slows it to `mult` of its speed: its slow is held on for two more steps, the
/// strongest slow it has winning.
fn wet(f: &mut Fight, o: usize, mult: f64) {
    let dt = f.rules.dt;
    let b = &mut f.balls[o];
    if b.slow > 1e-9 {
        b.slow_mult = geom::py_min(b.slow_mult, mult);
    } else {
        b.slow_mult = mult;
    }
    b.slow = geom::py_max(b.slow, 2.0 * dt);
}

/// The swan is not gliding: it swims home, if it is out.
fn recall(f: &mut Fight, k: usize, secs: f64) {
    let t = f.t;
    let from = match f.tuonela.swan[k] {
        Swan::Home => return,
        Swan::Back { .. } => return,
        Swan::Out => match &f.tuonela.glide[k] {
            Some(g) => swan_at(f, k, g).0,
            None => f.balls[k].p,
        },
    };
    f.tuonela.swan[k] = Swan::Back {
        from,
        t0: t,
        t1: t + secs.max(1e-3),
    };
}

/// Where the swan of glide `g` is, its heading, its state (0 gliding out, 1 striking, 2 gliding home) and how far
/// into the strike it is.
pub fn swan_at(f: &Fight, k: usize, g: &Glide) -> (V2, f64, i64, f64) {
    let t = f.t;
    if t < g.strike_at {
        let u = share(t, g.t0, g.strike_at);
        let u = u * u * (3.0 - 2.0 * u);
        let p = curve(g.a, g.c, g.b, u);
        let q = curve(g.a, g.c, g.b, (u + 0.02).min(1.0));
        let r = curve(g.a, g.c, g.b, (u - 0.02).max(0.0));
        let d = geom::sub(q, r);
        return (p, dmath::atan2(d[1], d[0]), 0, 0.0);
    }
    let d = geom::sub(g.b, g.c);
    let head = dmath::atan2(d[1], d[0]);
    let strike_len = (g.end_at - g.strike_at) * 0.4;
    if t < g.strike_at + strike_len {
        return (g.b, head, 1, share(t, g.strike_at, g.strike_at + strike_len));
    }
    let u = share(t, g.strike_at + strike_len, g.end_at);
    let home = f.balls[k].p;
    let p = lerp(g.b, home, u);
    let d = geom::sub(home, g.b);
    (p, dmath::atan2(d[1], d[0]), 2, 1.0)
}

/// The grid tick: on its cycle's first sixteenth an English horn that is not stunned and not busy with its joke starts
/// a glide.
pub fn tick(f: &mut Fight, k: usize, k16: i64) {
    if stunned(f, k) || f.tuonela.joke[k].is_some() || f.winner.is_some() {
        return;
    }
    let w = weapon(f, k).clone();
    let main16 = py::round_half_even(w.cycle16) as i64;
    let ev16 = (py::round_half_even(main16 as f64 / f.ab_mult(k)) as i64).max(1);
    if py::imod_py(k16, ev16) != 0 {
        return;
    }
    let sixteenth = f.rules.beat / 4.0 / f.ab_mult(k);
    let o = 1 - k;
    let strike_at = f.t + w.strike16 * sixteenth;
    let a = f.balls[k].p;
    let target = aim(f, o, w.lead, w.strike16 * sixteenth);
    // no further than the reach, and inside the ropes
    let reach = f.tuonela.reach[k] * f.rules.r;
    let to = geom::sub(target, a);
    let len = geom::norm(to);
    let b = if len > reach {
        geom::add(a, geom::scale(unit(to), reach))
    } else {
        target
    };
    let b = inside_ring(f, b, 0.1);
    // the water bends out to one side, the other side each glide
    let n = f.tuonela.glides[k];
    f.tuonela.glides[k] = n + 1;
    let side = if n.is_multiple_of(2) { 1.0 } else { -1.0 };
    let span = geom::sub(b, a);
    let perp = [-span[1], span[0]];
    let c = inside_ring(f, geom::add(lerp(a, b, 0.5), geom::scale(perp, BEND * side)), 0.1);
    let g = Glide {
        t0: f.t,
        run_at: f.t + w.run16 * sixteenth,
        strike_at,
        end_at: f.t + main16.max(1) as f64 * sixteenth,
        a,
        c,
        b,
        struck: false,
        landed: false,
        dmg: w.dmg,
        knock: w.knock,
    };
    f.ev(
        "glide",
        k as i64,
        vec![Value::Float(b[0]), Value::Float(b[1]), Value::Float(strike_at)],
    );
    f.tuonela.glide[k] = Some(g);
    f.tuonela.swan[k] = Swan::Out;
}

/// `river`: a river opens across the ring along the line from the fighter through the enemy.
pub fn start_river(f: &mut Fight, k: usize, ab: &AbilityCfg) {
    let beat = f.rules.beat;
    let o = 1 - k;
    let p = f.balls[o].p;
    let d = unit(geom::sub(p, f.balls[k].p));
    let open_at = f.t + param(ab, "open_beats") * beat;
    let end_at = open_at + param(ab, "flow_beats") * beat;
    f.tuonela.river[k] = Some(River {
        t0: f.t,
        open_at,
        end_at,
        p,
        d,
        half: param(ab, "width") * f.rules.r / 2.0,
        current: param(ab, "current"),
        dmg_tick: param(ab, "dmg_tick"),
        ticks: 0,
    });
    f.ev(
        "river",
        k as i64,
        vec![
            Value::Float(p[0]),
            Value::Float(p[1]),
            Value::Float(d[0]),
            Value::Float(d[1]),
            Value::Float(end_at),
        ],
    );
}

/// `still_water`: a pool spreads under the enemy where it stands; its reflection bursts up after `still_beats`.
pub fn start_still_water(f: &mut Fight, k: usize, ab: &AbilityCfg) {
    let beat = f.rules.beat;
    let o = 1 - k;
    let c = inside_ring(f, f.balls[o].p, radius(f, o));
    let burst_at = f.t + param(ab, "still_beats") * beat;
    let r = param(ab, "pool") * f.rules.r;
    f.tuonela.still[k] = Some(Still {
        t0: f.t,
        burst_at,
        c,
        r,
        slow: param(ab, "pool_slow"),
        dmg: param(ab, "dmg"),
        knock: param(ab, "knock"),
    });
    f.ev(
        "still",
        k as i64,
        vec![
            Value::Float(c[0]),
            Value::Float(c[1]),
            Value::Float(r / f.rules.r),
            Value::Float(burst_at),
        ],
    );
}

/// `neither`: any glide is called off; after the wind-up two stamps, then the mark and the bell.
pub fn start_neither(f: &mut Fight, k: usize, ab: &AbilityCfg) {
    let beat = f.rules.beat;
    if f.tuonela.glide[k].is_some() {
        recall(f, k, beat / 2.0);
        f.tuonela.glide[k] = None;
    }
    let s0 = f.t + param(ab, "wind_beats") * beat;
    let s1 = s0 + param(ab, "gap_beats") * beat;
    let hold_at = s1 + param(ab, "aim_beats") * beat;
    let drop_at = hold_at + param(ab, "drop_beats") * beat;
    f.tuonela.joke[k] = Some(Joke {
        t0: f.t,
        stamp_at: [s0, s1],
        hold_at,
        drop_at,
        stamps: 0,
        mark: f.balls[1 - k].p,
        dmg_stamp: param(ab, "dmg_stamp"),
        drop_r: param(ab, "drop_r") * f.rules.r,
        dmg: param(ab, "dmg"),
        knock: param(ab, "knock"),
    });
    f.ev("neither", k as i64, vec![Value::Float(s0), Value::Float(drop_at)]);
}

/// The later step: the swans glide and strike, the water slows, the rivers carry, the pools burst, the stamps land and
/// the bell drops.
pub fn step(f: &mut Fight) {
    for k in 0..2 {
        glide_step(f, k);
        if let Swan::Back { t1, .. } = f.tuonela.swan[k]
            && f.t + 1e-9 >= t1
        {
            f.tuonela.swan[k] = Swan::Home;
        }
        river_step(f, k);
        still_step(f, k);
        joke_step(f, k);
    }
}

fn glide_step(f: &mut Fight, k: usize) {
    let Some(mut g) = f.tuonela.glide[k].clone() else {
        return;
    };
    let o = 1 - k;
    let t = f.t + 1e-9;
    if t >= g.end_at {
        f.tuonela.glide[k] = None;
        f.tuonela.swan[k] = Swan::Home;
        return;
    }
    // the water slows an enemy in it
    if is(f, k) && afloat(f, o) {
        let w = weapon(f, k);
        let (wide, slow) = (w.wide * f.rules.r, w.slow);
        let upto = share(f.t, g.t0, g.run_at);
        if curve_dist(f.balls[o].p, g.a, g.c, g.b, upto) <= wide {
            wet(f, o, slow);
        }
    }
    // the swan strikes
    if !g.struck && t >= g.strike_at {
        g.struck = true;
        let op = f.balls[o].p;
        let neck = if is(f, k) { weapon(f, k).neck } else { 1.4 } * f.rules.r;
        let mut landed = false;
        if f.winner.is_none() && geom::hypot(geom::sub(op, g.b)) <= neck {
            landed = f.damage(k, o, g.dmg, "swan", op, 0);
            if landed {
                f.knock(o, unit(geom::sub(g.b, g.c)), g.knock);
                if is(f, k) {
                    let w = weapon(f, k);
                    f.tuonela.reach[k] = py::py_min(w.reach_max, f.tuonela.reach[k] + w.grow);
                }
            }
        }
        g.landed = landed;
        f.ev(
            "swan_strike",
            k as i64,
            vec![
                Value::Int(i64::from(landed)),
                Value::Float(g.b[0]),
                Value::Float(g.b[1]),
            ],
        );
    }
    f.tuonela.glide[k] = Some(g);
}

/// The distance from `p` to the line through `q` along `d`.
fn line_dist(p: V2, q: V2, d: V2) -> f64 {
    let e = geom::sub(p, q);
    (e[0] * d[1] - e[1] * d[0]).abs()
}

fn river_step(f: &mut Fight, k: usize) {
    let Some(mut r) = f.tuonela.river[k].clone() else {
        return;
    };
    let o = 1 - k;
    let t = f.t + 1e-9;
    let open = share(f.t, r.t0, r.open_at);
    let inside = line_dist(f.balls[o].p, r.p, r.d) <= r.half * open.max(0.05);
    if inside && afloat(f, o) {
        let slow = if is(f, k) { weapon(f, k).slow } else { RIVER_SLOW };
        wet(f, o, slow);
        // the current carries it downstream, never past the ropes
        let lim = f.rules.a - radius(f, o);
        let dt = f.rules.dt;
        let b = &mut f.balls[o];
        let to = geom::add(b.p, geom::scale(r.d, r.current * open * dt));
        b.p = [to[0].clamp(-lim, lim), to[1].clamp(-lim, lim)];
    }
    // a cold hit for every beat of the flow it spends in the water
    let beat = f.rules.beat;
    while t >= r.open_at + (r.ticks + 1) as f64 * beat && r.open_at + (r.ticks + 1) as f64 * beat <= r.end_at + 1e-9 {
        r.ticks += 1;
        let mut landed = false;
        if inside && f.winner.is_none() {
            let at = f.balls[o].p;
            landed = f.damage(k, o, r.dmg_tick, "cold", at, r.ticks as i64);
        }
        f.ev("river_tick", k as i64, vec![Value::Int(i64::from(landed))]);
    }
    if t >= r.end_at {
        f.tuonela.river[k] = None;
        f.ev("river_end", k as i64, vec![]);
        return;
    }
    f.tuonela.river[k] = Some(r);
}

fn still_step(f: &mut Fight, k: usize) {
    let Some(s) = f.tuonela.still[k].clone() else {
        return;
    };
    let o = 1 - k;
    let op = f.balls[o].p;
    let inside = geom::hypot(geom::sub(op, s.c)) <= s.r;
    if f.t + 1e-9 < s.burst_at {
        if inside && afloat(f, o) {
            wet(f, o, s.slow);
        }
        return;
    }
    f.tuonela.still[k] = None;
    let mut landed = false;
    if inside && f.winner.is_none() {
        landed = f.damage(k, o, s.dmg, "reflection", op, 0);
        if landed {
            let away = geom::sub(op, s.c);
            let dir = if geom::norm(away) > 1e-6 {
                unit(away)
            } else {
                unit(geom::sub(op, f.balls[k].p))
            };
            f.knock(o, dir, s.knock);
        }
    }
    f.ev("still_burst", k as i64, vec![Value::Int(i64::from(landed))]);
}

fn joke_step(f: &mut Fight, k: usize) {
    let Some(mut j) = f.tuonela.joke[k].clone() else {
        return;
    };
    let o = 1 - k;
    let t = f.t + 1e-9;
    while j.stamps < 2 && t >= j.stamp_at[j.stamps] {
        let at = f.balls[o].p;
        let mut landed = false;
        if f.winner.is_none() {
            landed = f.damage(k, o, j.dmg_stamp, "stamp", at, j.stamps as i64);
        }
        f.ev(
            "stamp",
            k as i64,
            vec![
                Value::Int(j.stamps as i64),
                Value::Int(i64::from(landed)),
                Value::Float(at[0]),
                Value::Float(at[1]),
            ],
        );
        j.stamps += 1;
    }
    // the mark follows the enemy until it holds
    if j.stamps == 2 && t < j.hold_at {
        j.mark = f.balls[o].p;
    }
    if t < j.drop_at {
        f.tuonela.joke[k] = Some(j);
        return;
    }
    f.tuonela.joke[k] = None;
    let op = f.balls[o].p;
    let mut landed = false;
    if f.winner.is_none() && geom::hypot(geom::sub(op, j.mark)) <= j.drop_r {
        landed = f.damage(k, o, j.dmg, "alto_oboe", op, 0);
        if landed {
            let away = geom::sub(op, j.mark);
            let dir = if geom::norm(away) > 1e-6 {
                unit(away)
            } else {
                unit(geom::sub(op, f.balls[k].p))
            };
            f.knock(o, dir, j.knock);
        }
    }
    f.ev(
        "alto_oboe",
        k as i64,
        vec![
            Value::Int(i64::from(landed)),
            Value::Float(j.mark[0]),
            Value::Float(j.mark[1]),
        ],
    );
}

/// The record keys this kind adds: `TUONELA` when a swan, water or a stamp can be in the ring.
pub fn record_keys(f: &Fight) -> &'static [&'static str] {
    if live(f) { &["TUONELA"] } else { &[] }
}

fn row(v: [f64; 10]) -> Value {
    Value::List(
        v.iter()
            .enumerate()
            .map(|(i, x)| if i < 2 { Value::Int(*x as i64) } else { Value::Float(*x) })
            .collect(),
    )
}

/// This kind's rows of one frame: every swan off its fighter, every water, river and pool, every joke.
pub(crate) fn snap(f: &Fight, out: &mut Frames) {
    let mut rows = Vec::new();
    for k in 0..2 {
        let o = 1 - k;
        let kf = k as f64;
        match (&f.tuonela.glide[k], f.tuonela.swan[k]) {
            (Some(g), Swan::Out) => {
                let (p, head, state, u) = swan_at(f, k, g);
                rows.push(row([kf, 0.0, state as f64, p[0], p[1], head, u, 0.0, 0.0, 0.0]));
            }
            (_, Swan::Back { from, t0, t1 }) => {
                let u = share(f.t, t0, t1);
                let home = f.balls[k].p;
                let p = lerp(from, home, u);
                let d = geom::sub(home, from);
                rows.push(row([
                    kf,
                    0.0,
                    2.0,
                    p[0],
                    p[1],
                    dmath::atan2(d[1], d[0]),
                    1.0,
                    0.0,
                    0.0,
                    0.0,
                ]));
            }
            _ => {}
        }
        if let Some(g) = &f.tuonela.glide[k] {
            let fade = share(f.t, g.end_at - FADE * (g.end_at - g.t0), g.end_at);
            rows.push(row([
                kf,
                1.0,
                share(f.t, g.t0, g.run_at),
                g.a[0],
                g.a[1],
                g.c[0],
                g.c[1],
                g.b[0],
                g.b[1],
                fade,
            ]));
        }
        if let Some(r) = &f.tuonela.river[k] {
            let fade = share(f.t, r.end_at - f.rules.beat, r.end_at);
            rows.push(row([
                kf,
                2.0,
                0.0,
                r.p[0],
                r.p[1],
                r.d[0],
                r.d[1],
                r.half,
                share(f.t, r.t0, r.open_at),
                fade,
            ]));
        }
        if let Some(s) = &f.tuonela.still[k] {
            rows.push(row([
                kf,
                3.0,
                0.0,
                s.c[0],
                s.c[1],
                s.r,
                share(f.t, s.t0, s.burst_at),
                0.0,
                0.0,
                0.0,
            ]));
        }
        if let Some(j) = &f.tuonela.joke[k] {
            let t = f.t + 1e-9;
            let (stage, charge) = if t < j.stamp_at[0] {
                (0.0, share(f.t, j.t0, j.stamp_at[0]))
            } else if j.stamps < 2 {
                (1.0, share(f.t, j.stamp_at[0], j.stamp_at[1]))
            } else if t < j.hold_at {
                (2.0, share(f.t, j.stamp_at[1], j.hold_at))
            } else {
                (3.0, share(f.t, j.hold_at, j.drop_at))
            };
            let e = f.balls[o].p;
            rows.push(row([
                kf,
                4.0,
                stage,
                j.mark[0],
                j.mark[1],
                e[0],
                e[1],
                j.stamps as f64,
                charge,
                0.0,
            ]));
        }
    }
    out.push_nested("TUONELA", Value::List(rows));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curve_runs_from_end_to_end_through_its_bend() {
        let (a, c, b) = ([0.0, 0.0], [1.0, 1.0], [2.0, 0.0]);
        assert_eq!(curve(a, c, b, 0.0), a);
        assert_eq!(curve(a, c, b, 1.0), b);
        assert_eq!(curve(a, c, b, 0.5), [1.0, 0.5]);
        // a point on the curve is on the water; one beside it is as far as it is
        assert!(curve_dist([1.0, 0.5], a, c, b, 1.0) < 1e-9);
        assert!((curve_dist([1.0, 1.0], a, c, b, 1.0) - 0.5).abs() < 0.02);
        // water that has only run half way does not reach the far end
        assert!(curve_dist(b, a, c, b, 0.5) > 0.9);
    }

    #[test]
    fn a_river_measures_across_its_line() {
        assert_eq!(line_dist([0.0, 2.0], [5.0, 0.0], [1.0, 0.0]), 2.0);
        assert_eq!(line_dist([0.0, -2.0], [5.0, 0.0], [-1.0, 0.0]), 2.0);
    }

    #[test]
    fn a_path_folds_back_off_the_ropes() {
        assert_eq!(fold(1.0, 2.4), 1.0);
        assert!((fold(3.0, 2.4) - 1.8).abs() < 1e-12);
        assert_eq!(fold(f64::NAN, 2.4), 0.0);
    }
}
