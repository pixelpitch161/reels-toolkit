//! Weapon kind `triad`, BARITONE HORN's TRIAD, and its three abilities `inversion` (INVERSION), `suspension`
//! (SUSPENSION) and `not_a_euphonium` (NOT A EUPHONIUM). A Studio kind: the Python kit never had it, so this module
//! is the source of truth (spec `docs/superpowers/specs/2026-12-02-baritone-horn-fighter-design.md`).
//!
//! The baritone's three valve caps are its three notes. A chord takes one cycle of `cycle16` sixteenths (haste
//! divides it). On the cycle's first sixteenth a baritone that is not stunned and not busy with one of its moves
//! locks an aim point: where the enemy will be when the chord rings if nothing but the ropes turns it (`lead` of the
//! way along its path, bounced off the ropes). The triangle's corners sit `size` ball radii from that point, 120
//! degrees apart, the first on the side nearest the baritone. Cap `i` pops off at sixteenth `i * gap16`, flies `fly16` sixteenths and sticks in the floor
//! at corner `i`. At sixteenth `ring16` the chord rings: an enemy whose centre is inside the triangle, or within
//! `pad` ball radii of its edge, takes `dmg` (a hit of kind `chord`) and a knock of `knock` away from the triangle's
//! centre; then the caps fly home. `size` starts at `size0` and grows by `grow` per chord that lands, up to
//! `size_max`. A chord whose first cap has popped completes even if the baritone is stunned meanwhile. Caps are not
//! obstacles and cannot be hit.
//!
//! - INVERSION: any chord that is building is called off. All three caps land at once round where the enemy will be
//!   at the middle crossing, `size` ball radii out, after `land_beats`. Then each fires through the middle to the opposite point, one every
//!   `gap_beats`, taking `cross_beats`; a cap that passes the enemy hits it once for `dmg_cross` (kind `inversion`).
//!   `ring_beats` after the last crossing the flipped triangle rings for `dmg` and `knock` (kind `chord`).
//! - SUSPENSION: any chord that is building is called off. The caps land wide round where the enemy will be (`size`
//!   ball radii) after `land_beats`. An enemy inside the triangle then is pinned: a small hit of `dmg_pin` (kind
//!   `suspend`; 0.5 when left out) and a stun of `hold_beats`. When the hold ends the chord resolves: `dmg` (kind
//!   `suspension`) and a knock of `knock` away from the baritone. An enemy that got out is missed.
//! - NOT A EUPHONIUM: whatever its caps are doing is called off (a SUSPENSION cut short gives no resolve hit). After
//!   `wind_beats` a rope runs from the bell to the enemy wherever it is: one tap of `dmg_tap` (kind `rope`) every
//!   `gap16` sixteenths, as many as the hits the fighter has taken this fight, at least `n_min` and at most `n_max`.
//!   One beat after the last tap a final note: `dmg` (kind `not_euph`) and a knock of `knock` away from the baritone.
//!
//! One cap move at a time: TRIAD pauses while an ability runs, and an INVERSION or a SUSPENSION whose time has come
//! while the other (or the rope) still runs waits for it to end ([`waits`], asked by `Fight::abilities_step`).
//!
//! Events: `triad` (owner; mode 0 TRIAD / 1 INVERSION / 2 SUSPENSION, centre x, y, size in ball radii, when it
//! rings or, for SUSPENSION, when its caps land), `cap_pop` (owner; cap, corner x, y, landing time), `cap_land`
//! (owner; cap, mode), `cap_cross` (owner; cap), `chord` (owner; 0/1 landed, size in ball radii, mode), `suspend`
//! (owner; 0/1 caught, when the hold ends), `resolve` (owner; 0/1 landed), `rope_start` (owner; taps, when the
//! first tap lands, when the last note lands), `rope_end` (owner; 0/1 landed). Recorded as `TRIAD`, rows of 8
//! `(owner, kind, a, x, y, b, c, d)`: a cap off the ball `(owner, 0, cap, x, y, height 0..1 of its arc, state, 0)`
//! with state 0 flying out, 1 planted, 2 flying home, 3 crossing; a triangle `(owner, 1, phase, cx, cy, size, charge
//! 0..1, mode)` with phase 0 building, 1 closed, 2 holding the enemy; a string of a holding SUSPENSION `(owner, 2,
//! cap, cap x, cap y, enemy x, enemy y, tension 0..1)`; the rope `(owner, 3, taps done, bell x, bell y, enemy x,
//! enemy y, stage)` with stage 0 winding up, 1 drilling, 2 the last note.
//!
//! None of this draws from the generator, so a fight without a baritone horn is unchanged.

use bf_core::dmath;
use bf_core::event::Value;
use bf_core::py;

use crate::abilities::param;
use crate::fight::{Fight, radius, stunned};
use crate::geom::{self, V2};
use crate::record::Frames;
use crate::roster::{AbilityCfg, AbilityKind, TriadCfg, WeaponCfg};

/// A cap's radius (a crossing cap touches within this plus the enemy's radius).
pub const CAP_R: f64 = 0.09;

/// How far inside the ropes a cap may land.
const EDGE: f64 = 0.12;

/// Where one valve cap is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Cap {
    /// On the horn.
    #[default]
    Home,
    /// Flying from `from` to its corner `to`, from `t0` to `t1`.
    Out { from: V2, to: V2, t0: f64, t1: f64 },
    /// Stuck in the floor.
    Planted { at: V2 },
    /// Firing through the middle (INVERSION) from `from` to `to`, from `t0` to `t1`.
    Cross { from: V2, to: V2, t0: f64, t1: f64 },
    /// Flying home from `from`, from `t0` to `t1`.
    Back { from: V2, t0: f64, t1: f64 },
}

/// A triangle of caps being played.
#[derive(Clone, Debug, PartialEq)]
pub struct Fig {
    /// 0 TRIAD, 1 INVERSION, 2 SUSPENSION.
    pub mode: usize,
    pub t0: f64,
    /// Its centre and corners (INVERSION's corners flip as its caps cross).
    pub c: V2,
    pub corners: [V2; 3],
    /// Its corners' distance from the centre and its catch margin, ring units.
    pub size: f64,
    pub pad: f64,
    /// When each cap pops off and lands.
    pub pop: [f64; 3],
    pub land: [f64; 3],
    pub popped: [bool; 3],
    pub landed: [bool; 3],
    /// INVERSION: when each cap starts to cross, how long a crossing takes, how far each is (0 waiting, 1 crossing,
    /// 2 across), whether it has hit, and a crossing hit's damage.
    pub cross: [f64; 3],
    pub cross_len: f64,
    pub crossed: [u8; 3],
    pub cross_hit: [bool; 3],
    pub dmg_cross: f64,
    /// When the chord rings (SUSPENSION: when its hold ends, known once the enemy is pinned).
    pub ring_at: f64,
    /// SUSPENSION: its pin's damage, its hold in seconds, and whether it holds the enemy.
    pub dmg_pin: f64,
    pub hold: f64,
    pub held: bool,
    pub dmg: f64,
    pub knock: f64,
    /// Seconds a cap takes to fly home.
    pub fly: f64,
}

/// NOT A EUPHONIUM's rope.
#[derive(Clone, Debug, PartialEq)]
pub struct Rope {
    pub t0: f64,
    /// When the first tap lands, the seconds between two taps, how many taps, how many have landed.
    pub drill_at: f64,
    pub gap: f64,
    pub n: usize,
    pub done: usize,
    /// When the last note lands.
    pub last_at: f64,
    pub dmg_tap: f64,
    pub dmg: f64,
    pub knock: f64,
}

/// The kind's per-fight state (`Fight::triad`), indexed by fighter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// TRIAD's size now, in ball radii.
    pub size: [f64; 2],
    pub caps: [[Cap; 3]; 2],
    pub fig: [Option<Fig>; 2],
    pub rope: [Option<Rope>; 2],
}

/// Fighter `k`'s weapon is this kind.
pub fn is(f: &Fight, k: usize) -> bool {
    matches!(f.balls[k].cfg.weapon, WeaponCfg::Triad(_))
}

/// Caps or a rope can be in the ring: a fighter is a baritone horn or has one of its abilities.
pub fn live(f: &Fight) -> bool {
    (0..2).any(|k| {
        is(f, k)
            || crate::abilities::has(f, k, &AbilityKind::Inversion)
            || crate::abilities::has(f, k, &AbilityKind::Suspension)
            || crate::abilities::has(f, k, &AbilityKind::NotAEuphonium)
    })
}

fn weapon<'a>(f: &Fight<'a>, k: usize) -> &'a TriadCfg {
    match &f.balls[k].cfg.weapon {
        WeaponCfg::Triad(w) => w,
        other => panic!("fighter {k}'s weapon is {}, not triad", other.kind()),
    }
}

/// Setup: the triangle starts at `size0`.
pub fn setup(f: &mut Fight, k: usize) {
    f.triad.size[k] = weapon(f, k).size0;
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

/// Whether `p` is inside the triangle `tri`, or within `pad` of its edge.
pub fn caught(p: V2, tri: &[V2; 3], pad: f64) -> bool {
    let side = |a: V2, b: V2| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let s = [side(tri[0], tri[1]), side(tri[1], tri[2]), side(tri[2], tri[0])];
    let within = s.iter().all(|&x| x >= 0.0) || s.iter().all(|&x| x <= 0.0);
    within || (0..3).any(|i| seg_dist(p, tri[i], tri[(i + 1) % 3]) <= pad)
}

/// The three corners `size` round `c`, 120 degrees apart, the first on the side nearest `toward`, each kept inside
/// the ropes.
fn corners(f: &Fight, c: V2, toward: V2, size: f64) -> [V2; 3] {
    let d = unit(geom::sub(toward, c));
    let a0 = dmath::atan2(d[1], d[0]);
    let mut out = [[0.0; 2]; 3];
    for (i, q) in out.iter_mut().enumerate() {
        let a = a0 + i as f64 * dmath::TAU / 3.0;
        *q = inside_ring(f, [c[0] + size * dmath::cos(a), c[1] + size * dmath::sin(a)], EDGE);
    }
    out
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

/// Fighter `k`'s caps are in a figure, or its rope is out.
fn busy(f: &Fight, k: usize) -> bool {
    f.triad.fig[k].is_some() || f.triad.rope[k].is_some()
}

/// An INVERSION or a SUSPENSION of fighter `k` whose time has come waits: another of its abilities' figures, or its
/// rope, is still running (a TRIAD chord that is building does not make it wait: it is called off).
pub fn waits(f: &Fight, k: usize) -> bool {
    f.triad.rope[k].is_some() || f.triad.fig[k].as_ref().is_some_and(|g| g.mode != 0)
}

/// Where cap `c` of ball `k` is now, how high in its arc (0 to 1) and its state (0 flying out, 1 planted, 2 flying
/// home, 3 crossing); `None` on the horn.
pub fn place(f: &Fight, k: usize, c: &Cap) -> Option<(V2, f64, i64)> {
    match *c {
        Cap::Home => None,
        Cap::Out { from, to, t0, t1 } => {
            let u = share(f.t, t0, t1);
            Some((lerp(from, to, u), dmath::sin(dmath::PI * u), 0))
        }
        Cap::Planted { at } => Some((at, 0.0, 1)),
        Cap::Cross { from, to, t0, t1 } => Some((lerp(from, to, share(f.t, t0, t1)), 0.0, 3)),
        Cap::Back { from, t0, t1 } => {
            let u = share(f.t, t0, t1);
            Some((lerp(from, f.balls[k].p, u), dmath::sin(dmath::PI * u), 2))
        }
    }
}

/// Every cap of fighter `k` that is off the horn flies home over `fly` seconds.
fn recall(f: &mut Fight, k: usize, fly: f64) {
    let t = f.t;
    for i in 0..3 {
        let cap = f.triad.caps[k][i];
        if let Some((from, _, state)) = place(f, k, &cap)
            && state != 2
        {
            f.triad.caps[k][i] = Cap::Back {
                from,
                t0: t,
                t1: t + fly.max(1e-3),
            };
        }
    }
}

/// A figure of fighter `k` starts: any figure it had is called off, and the figure is announced.
fn begin(f: &mut Fight, k: usize, g: Fig) {
    if f.triad.fig[k].is_some() {
        recall(f, k, g.fly);
    }
    let when = if g.mode == 2 { g.land[2] } else { g.ring_at };
    f.ev(
        "triad",
        k as i64,
        vec![
            Value::Int(g.mode as i64),
            Value::Float(g.c[0]),
            Value::Float(g.c[1]),
            Value::Float(g.size / f.rules.r),
            Value::Float(when),
        ],
    );
    f.triad.fig[k] = Some(g);
}

/// The grid tick: on its cycle's first sixteenth a baritone that is not stunned and not busy starts a chord.
pub fn tick(f: &mut Fight, k: usize, k16: i64) {
    if stunned(f, k) || busy(f, k) || f.winner.is_some() {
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
    let ring_at = f.t + w.ring16 * sixteenth;
    let c = aim(f, o, w.lead, w.ring16 * sixteenth);
    let size = f.triad.size[k] * f.rules.r;
    let pop = [0.0, 1.0, 2.0].map(|i| f.t + i * w.gap16 * sixteenth);
    let g = Fig {
        mode: 0,
        t0: f.t,
        c,
        corners: corners(f, c, f.balls[k].p, size),
        size,
        pad: w.pad * f.rules.r,
        pop,
        land: pop.map(|t| t + w.fly16 * sixteenth),
        popped: [false; 3],
        landed: [false; 3],
        cross: [f64::INFINITY; 3],
        cross_len: 0.0,
        crossed: [0; 3],
        cross_hit: [false; 3],
        dmg_cross: 0.0,
        ring_at,
        dmg_pin: 0.0,
        hold: 0.0,
        held: false,
        dmg: w.dmg,
        knock: w.knock,
        fly: w.fly16 * sixteenth,
    };
    begin(f, k, g);
}

/// `inversion`: the caps land at once round where the enemy will be at the middle crossing, cross one by one, and
/// the flipped triangle rings.
pub fn start_inversion(f: &mut Fight, k: usize, ab: &AbilityCfg) {
    let beat = f.rules.beat;
    let o = 1 - k;
    let land = param(ab, "land_beats") * beat;
    let (gap, cross_len) = (param(ab, "gap_beats") * beat, param(ab, "cross_beats") * beat);
    let size = param(ab, "size") * f.rules.r;
    let c = aim(f, o, 1.0, land + 2.0 * gap + cross_len);
    let t_land = f.t + land;
    let cross = [1.0, 2.0, 3.0].map(|i| t_land + i * gap);
    let g = Fig {
        mode: 1,
        t0: f.t,
        c,
        corners: corners(f, c, f.balls[k].p, size),
        size,
        pad: ab.get("pad").unwrap_or(0.5) * f.rules.r,
        pop: [f.t; 3],
        land: [t_land; 3],
        popped: [false; 3],
        landed: [false; 3],
        cross,
        cross_len,
        crossed: [0; 3],
        cross_hit: [false; 3],
        dmg_cross: param(ab, "dmg_cross"),
        ring_at: cross[2] + cross_len + param(ab, "ring_beats") * beat,
        dmg_pin: 0.0,
        hold: 0.0,
        held: false,
        dmg: param(ab, "dmg"),
        knock: param(ab, "knock"),
        fly: beat / 2.0,
    };
    begin(f, k, g);
}

/// `suspension`: the caps land wide round where the enemy will be; an enemy inside is pinned, then the chord
/// resolves.
pub fn start_suspension(f: &mut Fight, k: usize, ab: &AbilityCfg) {
    let beat = f.rules.beat;
    let o = 1 - k;
    let land = param(ab, "land_beats") * beat;
    let size = param(ab, "size") * f.rules.r;
    let c = aim(f, o, 1.0, land);
    let g = Fig {
        mode: 2,
        t0: f.t,
        c,
        corners: corners(f, c, f.balls[k].p, size),
        size,
        pad: ab.get("pad").unwrap_or(0.5) * f.rules.r,
        pop: [f.t; 3],
        land: [f.t + land; 3],
        popped: [false; 3],
        landed: [false; 3],
        cross: [f64::INFINITY; 3],
        cross_len: 0.0,
        crossed: [0; 3],
        cross_hit: [false; 3],
        dmg_cross: 0.0,
        ring_at: f64::INFINITY,
        dmg_pin: ab.get("dmg_pin").unwrap_or(0.5),
        hold: param(ab, "hold_beats") * beat,
        held: false,
        dmg: param(ab, "dmg"),
        knock: param(ab, "knock"),
        fly: beat / 2.0,
    };
    begin(f, k, g);
}

/// `not_a_euphonium`: whatever the caps are doing is called off; the rope winds up, taps once for every hit the
/// fighter has taken (from `n_min` to `n_max`), then lands its last note.
pub fn start_not_a_euphonium(f: &mut Fight, k: usize, ab: &AbilityCfg) {
    let beat = f.rules.beat;
    if f.triad.fig[k].take().is_some() {
        recall(f, k, beat / 2.0);
    }
    let taken = f
        .events
        .iter()
        .filter(|e| e.kind == "hit" && matches!(e.fields.get(1), Some(Value::Int(v)) if *v == k as i64))
        .count();
    let (n_min, n_max) = (
        param(ab, "n_min").max(0.0) as usize,
        param(ab, "n_max").max(0.0) as usize,
    );
    let n = taken.clamp(n_min.min(n_max), n_max);
    let gap = param(ab, "gap16") * beat / 4.0;
    let drill_at = f.t + param(ab, "wind_beats") * beat;
    let last_at = drill_at + n.saturating_sub(1) as f64 * gap + beat;
    f.triad.rope[k] = Some(Rope {
        t0: f.t,
        drill_at,
        gap,
        n,
        done: 0,
        last_at,
        dmg_tap: param(ab, "dmg_tap"),
        dmg: param(ab, "dmg"),
        knock: param(ab, "knock"),
    });
    f.ev(
        "rope_start",
        k as i64,
        vec![Value::Int(n as i64), Value::Float(drill_at), Value::Float(last_at)],
    );
}

/// The later step: caps pop, fly, land, cross and come home; chords ring; SUSPENSION pins and resolves; the rope
/// taps and lands its last note.
pub fn step(f: &mut Fight) {
    for k in 0..2 {
        fig_step(f, k);
        // a cap that has flown home is on the horn again
        for i in 0..3 {
            if let Cap::Back { t1, .. } = f.triad.caps[k][i]
                && f.t + 1e-9 >= t1
            {
                f.triad.caps[k][i] = Cap::Home;
            }
        }
        rope_step(f, k);
    }
}

/// The figure is over: its caps fly home.
fn end(f: &mut Fight, k: usize, fly: f64) {
    f.triad.fig[k] = None;
    recall(f, k, fly);
}

fn fig_step(f: &mut Fight, k: usize) {
    let Some(mut g) = f.triad.fig[k].clone() else {
        return;
    };
    let o = 1 - k;
    let t = f.t + 1e-9;
    // the caps pop off and land
    for i in 0..3 {
        if !g.popped[i] && t >= g.pop[i] {
            g.popped[i] = true;
            f.triad.caps[k][i] = Cap::Out {
                from: f.balls[k].p,
                to: g.corners[i],
                t0: f.t,
                t1: g.land[i],
            };
            f.ev(
                "cap_pop",
                k as i64,
                vec![
                    Value::Int(i as i64),
                    Value::Float(g.corners[i][0]),
                    Value::Float(g.corners[i][1]),
                    Value::Float(g.land[i]),
                ],
            );
        }
        if g.popped[i] && !g.landed[i] && t >= g.land[i] {
            g.landed[i] = true;
            f.triad.caps[k][i] = Cap::Planted { at: g.corners[i] };
            f.ev(
                "cap_land",
                k as i64,
                vec![Value::Int(i as i64), Value::Int(g.mode as i64)],
            );
        }
    }
    let down = g.landed.iter().all(|&l| l);
    // INVERSION: each cap fires through the middle to the opposite point and hits an enemy it passes
    if g.mode == 1 && down {
        for i in 0..3 {
            if g.crossed[i] == 0 && t >= g.cross[i] {
                g.crossed[i] = 1;
                let from = g.corners[i];
                let to = inside_ring(f, geom::sub(geom::scale(g.c, 2.0), from), EDGE);
                f.triad.caps[k][i] = Cap::Cross {
                    from,
                    to,
                    t0: f.t,
                    t1: f.t + g.cross_len,
                };
                f.ev("cap_cross", k as i64, vec![Value::Int(i as i64)]);
            }
            if g.crossed[i] != 1 {
                continue;
            }
            let Cap::Cross { from, to, t0, t1 } = f.triad.caps[k][i] else {
                continue;
            };
            let now = lerp(from, to, share(f.t, t0, t1));
            let before = lerp(from, to, share(f.t - f.rules.dt, t0, t1));
            if !g.cross_hit[i] && f.winner.is_none() && seg_dist(f.balls[o].p, before, now) < radius(f, o) + CAP_R {
                g.cross_hit[i] = true;
                f.damage(k, o, g.dmg_cross, "inversion", now, i as i64);
            }
            if t >= t1 {
                g.crossed[i] = 2;
                g.corners[i] = to;
                f.triad.caps[k][i] = Cap::Planted { at: to };
            }
        }
    }
    // SUSPENSION: the caps are down: an enemy inside is pinned
    if g.mode == 2 && down && !g.held && g.ring_at.is_infinite() {
        let mut held = false;
        if f.winner.is_none() && caught(f.balls[o].p, &g.corners, g.pad) {
            held = f.damage(k, o, g.dmg_pin, "suspend", f.balls[o].p, 0);
        }
        if held {
            let b = &mut f.balls[o];
            b.stun = geom::py_max(b.stun, g.hold);
            g.held = true;
            g.ring_at = f.t + g.hold;
        }
        f.ev(
            "suspend",
            k as i64,
            vec![Value::Int(i64::from(held)), Value::Float(f.t + g.hold)],
        );
        if !held {
            return end(f, k, g.fly);
        }
    }
    if t < g.ring_at {
        f.triad.fig[k] = Some(g);
        return;
    }
    // the chord rings (SUSPENSION: resolves)
    let op = f.balls[o].p;
    let mut landed = false;
    if f.winner.is_none() {
        if g.mode == 2 {
            landed = f.damage(k, o, g.dmg, "suspension", op, 0);
            if landed {
                f.knock(o, unit(geom::sub(op, f.balls[k].p)), g.knock);
            }
        } else if caught(op, &g.corners, g.pad) {
            landed = f.damage(k, o, g.dmg, "chord", op, g.mode as i64);
            if landed {
                let away = geom::sub(op, g.c);
                let dir = if geom::norm(away) > 1e-6 {
                    unit(away)
                } else {
                    unit(geom::sub(op, f.balls[k].p))
                };
                f.knock(o, dir, g.knock);
                if g.mode == 0 && is(f, k) {
                    let w = weapon(f, k);
                    f.triad.size[k] = py::py_min(w.size_max, f.triad.size[k] + w.grow);
                }
            }
        }
    }
    if g.mode == 2 {
        f.ev("resolve", k as i64, vec![Value::Int(i64::from(landed))]);
    } else {
        f.ev(
            "chord",
            k as i64,
            vec![
                Value::Int(i64::from(landed)),
                Value::Float(g.size / f.rules.r),
                Value::Int(g.mode as i64),
            ],
        );
    }
    end(f, k, g.fly);
}

fn rope_step(f: &mut Fight, k: usize) {
    let Some(mut r) = f.triad.rope[k].clone() else {
        return;
    };
    let o = 1 - k;
    let t = f.t + 1e-9;
    while r.done < r.n && t >= r.drill_at + r.done as f64 * r.gap {
        if f.winner.is_none() {
            let at = f.balls[o].p;
            f.damage(k, o, r.dmg_tap, "rope", at, r.done as i64);
        }
        r.done += 1;
    }
    if t < r.last_at {
        f.triad.rope[k] = Some(r);
        return;
    }
    f.triad.rope[k] = None;
    let mut landed = false;
    if f.winner.is_none() {
        let op = f.balls[o].p;
        landed = f.damage(k, o, r.dmg, "not_euph", op, 0);
        if landed {
            f.knock(o, unit(geom::sub(op, f.balls[k].p)), r.knock);
        }
    }
    f.ev("rope_end", k as i64, vec![Value::Int(i64::from(landed))]);
}

/// The record keys this kind adds: `TRIAD` when caps or a rope can be in the ring.
pub fn record_keys(f: &Fight) -> &'static [&'static str] {
    if live(f) { &["TRIAD"] } else { &[] }
}

fn row(v: [f64; 8]) -> Value {
    Value::List(
        v.iter()
            .enumerate()
            .map(|(i, x)| if i < 2 { Value::Int(*x as i64) } else { Value::Float(*x) })
            .collect(),
    )
}

/// This kind's rows of one frame: every cap off its horn, every triangle, a holding SUSPENSION's strings, every
/// rope.
pub(crate) fn snap(f: &Fight, out: &mut Frames) {
    let mut rows = Vec::new();
    for k in 0..2 {
        let o = 1 - k;
        for (i, c) in f.triad.caps[k].iter().enumerate() {
            if let Some((p, h, state)) = place(f, k, c) {
                rows.push(row([k as f64, 0.0, i as f64, p[0], p[1], h, state as f64, 0.0]));
            }
        }
        if let Some(g) = &f.triad.fig[k] {
            let down = g.landed.iter().all(|&l| l);
            let phase = if g.held {
                2.0
            } else if down {
                1.0
            } else {
                0.0
            };
            let (from, to) = if g.held {
                (g.ring_at - g.hold, g.ring_at)
            } else if g.mode == 2 {
                (g.t0, g.land[2])
            } else {
                (g.t0, g.ring_at)
            };
            rows.push(row([
                k as f64,
                1.0,
                phase,
                g.c[0],
                g.c[1],
                g.size,
                share(f.t, from, to),
                g.mode as f64,
            ]));
            if g.held {
                let e = f.balls[o].p;
                for (i, q) in g.corners.iter().enumerate() {
                    rows.push(row([
                        k as f64,
                        2.0,
                        i as f64,
                        q[0],
                        q[1],
                        e[0],
                        e[1],
                        share(f.t, from, to),
                    ]));
                }
            }
        }
        if let Some(r) = &f.triad.rope[k] {
            let (me, e) = (f.balls[k].p, f.balls[o].p);
            let stage = if f.t + 1e-9 < r.drill_at {
                0.0
            } else if r.done < r.n {
                1.0
            } else {
                2.0
            };
            rows.push(row([k as f64, 3.0, r.done as f64, me[0], me[1], e[0], e[1], stage]));
        }
    }
    out.push_nested("TRIAD", Value::List(rows));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_folds_back_off_the_ropes() {
        assert_eq!(fold(1.0, 2.4), 1.0);
        assert!((fold(3.0, 2.4) - 1.8).abs() < 1e-12);
        assert!((fold(-3.0, 2.4) + 1.8).abs() < 1e-12);
        // off the far rope and back off the near one
        assert!((fold(2.4 + 4.8 + 1.0, 2.4) - (-2.4 + 1.0)).abs() < 1e-12);
        assert_eq!(fold(f64::NAN, 2.4), 0.0);
        assert_eq!(fold(1.0, 0.0), 0.0);
    }

    #[test]
    fn a_point_is_caught_inside_or_near_the_edge() {
        let tri = [[0.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
        assert!(caught([0.0, 0.0], &tri, 0.0));
        assert!(caught([0.0, -0.99], &tri, 0.0));
        assert!(!caught([0.0, -1.2], &tri, 0.1));
        assert!(caught([0.0, -1.2], &tri, 0.25));
        assert!(!caught([3.0, 3.0], &tri, 0.5));
        // the other winding catches the same points
        let rev = [tri[2], tri[1], tri[0]];
        assert!(caught([0.0, 0.0], &rev, 0.0) && !caught([0.0, -1.2], &rev, 0.1));
    }

    #[test]
    fn the_distance_to_a_segment() {
        assert_eq!(seg_dist([0.0, 1.0], [-1.0, 0.0], [1.0, 0.0]), 1.0);
        assert_eq!(seg_dist([3.0, 0.0], [-1.0, 0.0], [1.0, 0.0]), 2.0);
        assert_eq!(seg_dist([1.0, 1.0], [0.0, 0.0], [0.0, 0.0]), geom::hypot([1.0, 1.0]));
    }
}
