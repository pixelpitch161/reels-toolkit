//! Weapon kind `serpent`, OPHICLEIDE's KEYED SERPENT, and its three abilities `shed_skin` (SHED SKIN), `constrict`
//! (CONSTRICT) and `great_serpent` (THE SERPENT). A Studio kind: the Python kit never had it, so this module is the
//! source of truth (spec `docs/superpowers/specs/2026-12-02-ophicleide-fighter-design.md`).
//!
//! - KEYED SERPENT: the ball is the head of a snake. The engine keeps the path the ball took (its trail); the body
//!   is the stretch of it from `neck` ball radii behind the ball's edge, `len` ball radii long (`len0` at the start).
//!   On its grid (`every16` sixteenths; haste divides it) a serpent that is not stunned and not coiling claps its
//!   keys: for `bite16` sixteenths an enemy near the body is hit once (`dmg`, a hit of kind `clap` at the body's
//!   nearest point, a knock of `knock` away from the body). Near is within reach of a key: the body is `body_r` ball
//!   radii either side of its line and a key snaps out on its lever up to `reach` ball radii further. A landed bite
//!   adds `grow` to `len`, up to `len_max`. The head slithers: each step its heading turns so that it swings
//!   `slither` degrees either side over `slither_beats` beats. It hunts, too: it turns by up to `hunt` degrees a
//!   second toward where the enemy will be in `lead` beats, so its body is laid across the enemy's path.
//! - SHED SKIN: the body is left where it lies as a husk for `beats` beats and the trail starts again, so a new body
//!   grows out behind the head. The husk claps once as it is shed and then every beat, each clap a quarter beat
//!   long; an enemy touching it then takes `dmg` (kind `husk`) and a knock of `knock`. A ball without the weapon
//!   sheds a body `len` ball radii long (4 when left out).
//! - CONSTRICT: the head strikes (`dmg_catch`, kind `coil`). A shielded or untouchable enemy is not caught and
//!   nothing more happens. A caught enemy is stunned for the whole move and, unless another kind is moving it, drawn
//!   to a spot the loop fits round inside the ropes. Over `coil_beats` beats the head closes to just outside the
//!   enemy and runs a turn and a quarter round it. Then the loop pulls tight: `dmg` (kind `constrict`), `dmg_beat`
//!   (kind `squeeze`) on each of the next `hold_beats` beats, and on the last one the enemy is let go with a knock of
//!   `knock`. The ball is `walking` meanwhile: this module moves it, nothing knocks it and it claps no keys.
//! - THE SERPENT: a giant serpent's head waits outside the ropes behind the ball for `tele` beats, then travels at
//!   `speed` times the shared speed, winding `wiggle` degrees either side and turning toward the enemy at up to
//!   `turn` degrees a second. When its head (`head_r` ball radii) touches the enemy it butts it: `dmg` (kind `butt`)
//!   and a knock of `knock` along its heading, up to `hits_max` times, at least `rehit_beats` beats apart (it runs
//!   straight on in between). It is gone once it is well outside the ropes again, or after `life_beats` beats.
//!
//! The abilities keep their own numbers, so they run for whichever ball fires them (a copied one too).
//!
//! Events: `clap` (owner; its number), `shed` (owner; until), `husk_clap` (owner), `coil` (owner; 1 caught / 0 not,
//! when the loop pulls tight, the centre's x and y), `squeeze` (owner; its number from 0, 1 landed / 0 not), `uncoil`
//! (owner; 1 let go with a knock / 0 broken off), `serpent_rise` (owner; when it goes, x, y, heading),
//! `serpent_go` (owner), `serpent_gone` (owner; butts landed).
//!
//! Recorded as `SERPENT`, one row per thing, each starting `(owner, type, ...)`:
//! - type 0, a serpent's body: `(clap 0/1, len, d0, avail, half width)`, all lengths in ring units: the body runs
//!   along the ball's path from `d0` behind its centre, `min(len, avail - d0)` long (`avail` is how much path there
//!   is since the trail last started again);
//! - type 1, a husk: `(left 0..1, clap 0/1, half width, x0, y0, x1, y1, ...)`, its line's points;
//! - type 2, a coil: `(phase 0 closing / 1 circling / 2 held, how far through the phase 0..1, the enemy's x and y,
//!   the loop's radius, the head's angle round the enemy)`;
//! - type 3, the great serpent: `(phase 0 waiting / 1 going, seconds in the phase, head x, head y, heading, head
//!   radius)`.
//!
//! None of this draws from the generator, so a fight without a serpent is unchanged.

use std::collections::VecDeque;

use bf_core::dmath;
use bf_core::event::Value;
use bf_core::py;

use crate::abilities::param;
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::record::Frames;
use crate::roster::{AbilityCfg, AbilityKind, SerpentCfg, WeaponCfg};

/// The trail keeps a point every this far along the ball's path, in ring units.
pub const STEP: f64 = 0.06;
/// A move further than this in one step is a jump (a rewind, a throw), not a slither: the trail starts again.
pub const JUMP: f64 = 0.6;
/// The most path the trail keeps, in ring units.
pub const KEEP: f64 = 18.0;
/// A husk's line is recorded with a point every this far.
pub const HUSK_STEP: f64 = 0.2;
/// The body a ball without the weapon sheds: its length when the ability names none, its neck and its half width,
/// in ball radii.
const COPY_LEN: f64 = 4.0;
const COPY_NECK: f64 = 0.5;
const COPY_BODY_R: f64 = 0.4;
/// The gap between the coiled head and the enemy, in ball radii.
const COIL_GAP: f64 = 0.15;
/// The turns the head runs round the enemy.
const TURNS: f64 = 1.25;
/// The share of the coil spent closing in (the rest is the run round).
const CLOSE: f64 = 0.35;
/// How far outside the ropes the great serpent's head is gone, in ring units.
const GONE: f64 = 3.0;
/// Beats one swing of the great serpent's winding takes.
const WIND_BEATS: f64 = 1.5;
/// A head driven round an enemy that could not be drawn off the ropes stays within this of the middle, per axis.
const COIL_LIM: f64 = 3.6;

/// The path a ball took: points [`STEP`] apart, the newest last.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trail {
    pub pts: VecDeque<V2>,
    /// The length of the line through `pts`.
    pub len: f64,
}

impl Trail {
    fn clear(&mut self) {
        self.pts.clear();
        self.len = 0.0;
    }
}

/// A shed body.
#[derive(Clone, Debug, PartialEq)]
pub struct Husk {
    /// Its line, the head's end first.
    pub pts: Vec<V2>,
    pub t0: f64,
    pub until: f64,
    /// Its next clap, the seconds between two, and until when the present one bites.
    pub next: f64,
    pub beat: f64,
    pub clap_until: f64,
    pub bitten: bool,
    pub dmg: f64,
    pub knock: f64,
    /// Half its width.
    pub r: f64,
}

/// Where a CONSTRICT is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The head closes in (and a caught enemy is drawn off the ropes).
    Close,
    /// The head runs round the enemy.
    Circle,
    /// The loop is tight.
    Hold,
}

/// A CONSTRICT under way.
#[derive(Clone, Debug, PartialEq)]
pub struct Coil {
    pub phase: Phase,
    /// When the head struck, when it starts round the enemy, when the loop pulls tight.
    pub t0: f64,
    pub t_circle: f64,
    pub t_tight: f64,
    /// Where the head and the enemy were when it struck.
    pub p0: V2,
    pub e0: V2,
    /// Where the enemy is drawn to (`e0` when it cannot be moved).
    pub c: V2,
    /// Whether this module moves the enemy.
    pub drag: bool,
    /// The head's angle round the enemy when it struck, and the way it runs (1 or -1).
    pub th0: f64,
    pub spin: f64,
    /// The loop's radius: centre to centre.
    pub orbit: f64,
    pub dmg: f64,
    pub dmg_beat: f64,
    pub knock: f64,
    pub beat: f64,
    /// Squeezes done, squeezes after the first, and when the next comes.
    pub done: i64,
    pub more: i64,
    pub next: f64,
    /// When the enemy's stun from this move runs out.
    pub end: f64,
}

/// THE SERPENT under way.
#[derive(Clone, Debug, PartialEq)]
pub struct Great {
    pub t0: f64,
    pub t_go: f64,
    pub going: bool,
    /// Its head, the heading it steers, and the heading it shows (with the winding).
    pub p: V2,
    pub base: f64,
    pub th: f64,
    pub speed: f64,
    /// Radians a second it can turn, and radians it winds either side over `wind` seconds.
    pub turn: f64,
    pub wiggle: f64,
    pub wind: f64,
    pub head_r: f64,
    pub dmg: f64,
    pub knock: f64,
    pub hits: i64,
    pub hits_max: i64,
    pub landed: i64,
    pub rehit: f64,
    pub next_hit: f64,
    pub until: f64,
}

/// The kind's per-fight state (`Fight::serpent`), indexed by fighter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// The body's length now, in ball radii (a serpent's).
    pub len: [f64; 2],
    pub trail: [Trail; 2],
    /// The present clap: when it started and until when it bites, and whether it has bitten.
    pub clap_t0: [f64; 2],
    pub clap_until: [f64; 2],
    pub bitten: [bool; 2],
    pub claps: [i64; 2],
    pub husk: [Option<Husk>; 2],
    pub coil: [Option<Coil>; 2],
    pub great: [Option<Great>; 2],
}

/// Fighter `k`'s weapon is this kind. (The second form's OPHICLEIDE is another snake: `brain::ophi`.)
pub fn is(f: &Fight, k: usize) -> bool {
    matches!(f.balls[k].cfg.weapon, WeaponCfg::Serpent(_)) && !crate::brain::ophi::on(f, k)
}

/// A body, a husk, a coil or the great serpent can be in the ring: a fighter is a serpent or has one of its
/// abilities.
pub fn live(f: &Fight) -> bool {
    // (the second form's OPHICLEIDE never fires them itself; an enemy that copies does)
    let fires = |k| !crate::brain::ophi::on(f, k) || crate::abilities::has(f, 1 - k, &AbilityKind::Copy);
    (0..2).any(|k| {
        is(f, k)
            || fires(k)
                && (crate::abilities::has(f, k, &AbilityKind::ShedSkin)
                    || crate::abilities::has(f, k, &AbilityKind::Constrict)
                    || crate::abilities::has(f, k, &AbilityKind::GreatSerpent))
    })
}

fn weapon<'a>(f: &Fight<'a>, k: usize) -> &'a SerpentCfg {
    match &f.balls[k].cfg.weapon {
        WeaponCfg::Serpent(w) => w,
        other => panic!("fighter {k}'s weapon is {}, not serpent", other.kind()),
    }
}

/// Setup: the body starts `len0` long.
pub fn setup(f: &mut Fight, k: usize) {
    f.serpent.len[k] = weapon(f, k).len0;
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

fn at_angle(c: V2, r: f64, th: f64) -> V2 {
    [c[0] + r * dmath::cos(th), c[1] + r * dmath::sin(th)]
}

/// Slow, fast, slow from 0 to 1.
fn ease(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Whether ball `k` moves as a ball does: not stunned, held, grabbed, pinned, anchored, airborne or smashed.
fn free(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    !(stunned(f, k) || b.held || b.grabbed || b.pinned || b.air || b.smashed > 0.0 || b.anc.is_some())
        && b.swan.is_none()
        && b.dive.is_none()
        && b.strut.is_none()
}

/// The body of ball `k`: how far behind its centre it starts, how long it is and half its width, in ring units. A
/// ball without the weapon has the body it would shed, `len` ball radii long.
fn body(f: &Fight, k: usize, len: Option<f64>) -> (f64, f64, f64) {
    let r = f.rules.r;
    if is(f, k) {
        let w = weapon(f, k);
        (radius(f, k) + w.neck * r, f.serpent.len[k] * r, w.body_r * r)
    } else {
        (
            radius(f, k) + COPY_NECK * r,
            len.unwrap_or(COPY_LEN) * r,
            COPY_BODY_R * r,
        )
    }
}

/// How much path there is behind ball `k`, from its centre.
pub fn avail(f: &Fight, k: usize) -> f64 {
    let tr = &f.serpent.trail[k];
    match tr.pts.back() {
        Some(&q) => tr.len + geom::hypot(geom::sub(f.balls[k].p, q)),
        None => 0.0,
    }
}

/// The path behind ball `k` between `from` and `to` ring units from its centre, the head's end first (empty when
/// the path is shorter than `from`).
pub fn path(f: &Fight, k: usize, from: f64, to: f64) -> Vec<V2> {
    let mut out = Vec::new();
    let mut prev = f.balls[k].p;
    let mut s = 0.0;
    for &q in f.serpent.trail[k].pts.iter().rev() {
        let d = geom::hypot(geom::sub(q, prev));
        if d < 1e-9 {
            continue;
        }
        let s1 = s + d;
        if s1 >= from && s <= to {
            if out.is_empty() {
                out.push(lerp(prev, q, ((from - s) / d).clamp(0.0, 1.0)));
            }
            out.push(lerp(prev, q, ((to - s) / d).clamp(0.0, 1.0)));
        }
        if s1 >= to {
            break;
        }
        prev = q;
        s = s1;
    }
    out
}

/// The point of the line through `pts` nearest to `p`, and how far it is.
pub fn nearest(pts: &[V2], p: V2) -> Option<(V2, f64)> {
    let mut best: Option<(V2, f64)> = None;
    let mut take = |q: V2| {
        let d = geom::hypot(geom::sub(p, q));
        if best.is_none_or(|(_, b)| d < b) {
            best = Some((q, d));
        }
    };
    if let [only] = pts {
        take(*only);
    }
    for w in pts.windows(2) {
        take(geom::seg_pt(p, w[0], w[1]));
    }
    best
}

/// The line through `pts` again with a point every `step`.
fn resample(pts: &[V2], step: f64) -> Vec<V2> {
    let Some(&first) = pts.first() else {
        return Vec::new();
    };
    let mut out = vec![first];
    let mut left = step;
    for w in pts.windows(2) {
        let d = geom::hypot(geom::sub(w[1], w[0]));
        let mut s = 0.0;
        while d - s >= left {
            s += left;
            out.push(lerp(w[0], w[1], s / d));
            left = step;
        }
        left -= d - s;
    }
    if let Some(&last) = pts.last()
        && out.last().is_some_and(|&q| geom::hypot(geom::sub(last, q)) > 1e-6)
    {
        out.push(last);
    }
    out
}

/// Ball `k`'s trail takes its new place: a point every [`STEP`], started again after a jump.
fn follow(f: &mut Fight, k: usize) {
    let p = f.balls[k].p;
    let tr = &mut f.serpent.trail[k];
    let Some(&last) = tr.pts.back() else {
        tr.pts.push_back(p);
        return;
    };
    let d = geom::hypot(geom::sub(p, last));
    if !d.is_finite() || d > JUMP {
        tr.clear();
        tr.pts.push_back(p);
        return;
    }
    if d < STEP {
        return;
    }
    tr.pts.push_back(p);
    tr.len += d;
    while tr.len > KEEP && tr.pts.len() > 2 {
        let a = tr.pts.pop_front().expect("a point");
        let b = tr.pts[0];
        tr.len -= geom::hypot(geom::sub(b, a));
    }
}

/// The grid tick: on its grid a serpent that is not stunned and not coiling claps its keys.
pub fn tick(f: &mut Fight, k: usize, k16: i64) {
    if stunned(f, k) || f.serpent.coil[k].is_some() {
        return;
    }
    let w = weapon(f, k);
    let main16 = py::round_half_even(w.every16) as i64;
    let ev16 = (py::round_half_even(main16 as f64 / f.ab_mult(k)) as i64).max(1);
    if py::imod_py(k16, ev16) != 0 {
        return;
    }
    let sixteenth = f.rules.beat / 4.0 / f.ab_mult(k);
    f.serpent.clap_t0[k] = f.t;
    f.serpent.clap_until[k] = f.t + w.bite16 * sixteenth;
    f.serpent.bitten[k] = false;
    f.serpent.claps[k] += 1;
    let n = f.serpent.claps[k];
    f.ev("clap", k as i64, vec![Value::Int(n)]);
}

/// `shed_skin`: the body stays where it lies as a husk, and the trail starts again.
pub fn start_shed_skin(f: &mut Fight, k: usize, ab: &AbilityCfg) {
    let (d0, len, hw) = body(f, k, ab.get("len"));
    let pts = resample(&path(f, k, d0, d0 + len), HUSK_STEP);
    let beat = f.rules.beat;
    let until = f.t + param(ab, "beats") * beat;
    f.serpent.husk[k] = Some(Husk {
        pts,
        t0: f.t,
        until,
        next: f.t,
        beat,
        clap_until: 0.0,
        bitten: false,
        dmg: param(ab, "dmg"),
        knock: param(ab, "knock"),
        r: hw,
    });
    let p = f.balls[k].p;
    let tr = &mut f.serpent.trail[k];
    tr.clear();
    tr.pts.push_back(p);
    f.ev("shed", k as i64, vec![Value::Float(until)]);
}

/// Whether the head of ball `k` can strike for a `constrict` now: the ball is free, and no coil is on.
pub fn can_constrict(f: &Fight, k: usize) -> bool {
    free(f, k) && !f.balls[k].walking && f.serpent.coil[k].is_none() && f.winner.is_none()
}

/// `constrict`: the head strikes; a caught enemy is held while the head runs round it.
pub fn start_constrict(f: &mut Fight, k: usize, ab: &AbilityCfg) {
    if !can_constrict(f, k) {
        return;
    }
    let o = 1 - k;
    let (me, them) = (f.balls[k].p, f.balls[o].p);
    let d = geom::sub(me, them);
    let u = unit(d);
    let (rk, ro) = (radius(f, k), radius(f, o));
    let at = geom::add(them, geom::scale(u, ro));
    let beat = f.rules.beat;
    let total = param(ab, "coil_beats") * beat;
    let t_tight = f.t + total;
    if !f.damage(k, o, param(ab, "dmg_catch"), "coil", at, 0) {
        let data = vec![
            Value::Int(0),
            Value::Float(t_tight),
            Value::Float(them[0]),
            Value::Float(them[1]),
        ];
        f.ev("coil", k as i64, data);
        return;
    }
    let orbit = rk + ro + COIL_GAP * f.rules.r;
    // an enemy another kind is moving stays where that kind has it; any other is drawn to where the loop fits
    let eb = &f.balls[o];
    let drag = !(eb.walking
        || eb.walker
        || eb.hopper
        || eb.held
        || eb.grabbed
        || eb.pinned
        || eb.air
        || eb.anc.is_some()
        || eb.swan.is_some()
        || eb.dive.is_some()
        || eb.strut.is_some()
        || rewinding(f, o));
    let lim = (f.rules.a - orbit - rk).max(0.0);
    let c = if drag {
        [geom::np_clip(them[0], -lim, lim), geom::np_clip(them[1], -lim, lim)]
    } else {
        them
    };
    let more = (py::round_half_even(param(ab, "hold_beats")) as i64).max(0);
    let end = t_tight + more as f64 * beat;
    let v = f.balls[k].v;
    let spin = if d[0] * v[1] - d[1] * v[0] >= 0.0 { 1.0 } else { -1.0 };
    f.serpent.coil[k] = Some(Coil {
        phase: Phase::Close,
        t0: f.t,
        t_circle: f.t + CLOSE * total,
        t_tight,
        p0: me,
        e0: them,
        c,
        drag,
        th0: dmath::atan2(u[1], u[0]),
        spin,
        orbit,
        dmg: param(ab, "dmg"),
        dmg_beat: param(ab, "dmg_beat"),
        knock: param(ab, "knock"),
        beat,
        done: 0,
        more,
        next: t_tight,
        end,
    });
    let hold = end - f.t;
    let eb = &mut f.balls[o];
    eb.stun = geom::py_max(eb.stun, hold);
    f.balls[k].walking = true;
    let data = vec![
        Value::Int(1),
        Value::Float(t_tight),
        Value::Float(c[0]),
        Value::Float(c[1]),
    ];
    f.ev("coil", k as i64, data);
}

/// `great_serpent`: the giant serpent's head waits outside the ropes behind the ball.
pub fn start_great_serpent(f: &mut Fight, k: usize, ab: &AbilityCfg) {
    let (me, them) = (f.balls[k].p, f.balls[1 - k].p);
    let u = unit(geom::sub(them, me));
    let head_r = param(ab, "head_r") * f.rules.r;
    // back along the line from the enemy through the ball until the head is clear of the ropes
    let lim = f.rules.a + head_r + 0.3;
    let mut p = me;
    for _ in 0..200 {
        if p[0].abs() > lim || p[1].abs() > lim {
            break;
        }
        p = geom::sub(p, geom::scale(u, 0.1));
    }
    let beat = f.rules.beat;
    let th = dmath::atan2(u[1], u[0]);
    let t_go = f.t + param(ab, "tele") * beat;
    f.serpent.great[k] = Some(Great {
        t0: f.t,
        t_go,
        going: false,
        p,
        base: th,
        th,
        speed: param(ab, "speed") * f.rules.v,
        turn: param(ab, "turn").to_radians(),
        wiggle: param(ab, "wiggle").to_radians(),
        wind: WIND_BEATS * beat,
        head_r,
        dmg: param(ab, "dmg"),
        knock: param(ab, "knock"),
        hits: 0,
        hits_max: (py::round_half_even(param(ab, "hits_max")) as i64).max(1),
        landed: 0,
        rehit: param(ab, "rehit_beats") * beat,
        next_hit: 0.0,
        until: t_go + param(ab, "life_beats") * beat,
    });
    let data = vec![
        Value::Float(t_go),
        Value::Float(p[0]),
        Value::Float(p[1]),
        Value::Float(th),
    ];
    f.ev("serpent_rise", k as i64, data);
}

/// The later step: a coiling head is moved, the trails follow, the heads slither, the claps bite, the husks clap
/// and the great serpents travel.
pub fn step(f: &mut Fight) {
    let dt = f.rules.dt;
    for k in 0..2 {
        coil_step(f, k);
        follow(f, k);
        if is(f, k) {
            slither(f, k, dt);
            bite(f, k);
        }
        husk_step(f, k);
        great_step(f, k, dt);
    }
}

/// The head's heading swings left and right, and turns toward the point it hunts.
fn slither(f: &mut Fight, k: usize, dt: f64) {
    if !free(f, k) || f.balls[k].walking || f.serpent.coil[k].is_some() {
        return;
    }
    let w = weapon(f, k);
    let amp = w.slither.to_radians();
    let om = dmath::TAU / (w.slither_beats * f.rules.beat);
    let mut a = amp * om * dmath::cos(om * f.t) * dt;
    // it hunts: a turn toward where the enemy will be, so the body is laid across the enemy's path
    let hunt = w.hunt.to_radians() * dt;
    if hunt > 0.0 {
        let (me, v) = (f.balls[k].p, f.balls[k].v);
        let foe = &f.balls[1 - k];
        let ahead = geom::scale(unit(foe.v), f.rules.v * w.lead * f.rules.beat);
        let lim = f.rules.a - f.rules.r;
        let aim = [
            geom::np_clip(foe.p[0] + ahead[0], -lim, lim),
            geom::np_clip(foe.p[1] + ahead[1], -lim, lim),
        ];
        let d = geom::sub(aim, me);
        if geom::norm(d) > 0.5 && geom::norm(v) > 1e-9 {
            let turn = dmath::atan2(v[0] * d[1] - v[1] * d[0], v[0] * d[0] + v[1] * d[1]);
            a += turn.clamp(-hunt, hunt);
        }
    }
    let (c, s) = (dmath::cos(a), dmath::sin(a));
    let v = f.balls[k].v;
    f.balls[k].v = [v[0] * c - v[1] * s, v[0] * s + v[1] * c];
}

/// A landed bite of serpent `k` lengthens its body.
fn grow(f: &mut Fight, k: usize) {
    if is(f, k) {
        let w = weapon(f, k);
        f.serpent.len[k] = py::py_min(w.len_max, f.serpent.len[k] + w.grow);
    }
}

/// While the keys are shut, an enemy touching the body is bitten once.
fn bite(f: &mut Fight, k: usize) {
    if f.t >= f.serpent.clap_until[k] || f.serpent.bitten[k] || f.winner.is_some() {
        return;
    }
    let o = 1 - k;
    let (d0, len, hw) = body(f, k, None);
    let pts = path(f, k, d0, d0 + len);
    let them = f.balls[o].p;
    let Some((q, d)) = nearest(&pts, them) else {
        return;
    };
    let w = weapon(f, k);
    if d >= hw + w.reach * f.rules.r + radius(f, o) {
        return;
    }
    f.serpent.bitten[k] = true;
    if f.damage(k, o, w.dmg, "clap", q, 0) {
        let away = if d > 1e-6 {
            geom::sub(them, q)
        } else {
            geom::sub(them, f.balls[k].p)
        };
        f.knock(o, away, w.knock);
        grow(f, k);
    }
}

fn husk_step(f: &mut Fight, k: usize) {
    let Some(mut h) = f.serpent.husk[k].take() else {
        return;
    };
    if f.t >= h.until {
        return;
    }
    if f.t + 1e-9 >= h.next {
        h.next += h.beat;
        h.clap_until = f.t + h.beat / 4.0;
        h.bitten = false;
        f.ev("husk_clap", k as i64, vec![]);
    }
    let o = 1 - k;
    if f.t < h.clap_until
        && !h.bitten
        && f.winner.is_none()
        && let Some((q, d)) = nearest(&h.pts, f.balls[o].p)
        && d < h.r + radius(f, o)
    {
        h.bitten = true;
        if f.damage(k, o, h.dmg, "husk", q, 0) {
            let them = f.balls[o].p;
            let away = if d > 1e-6 {
                geom::sub(them, q)
            } else {
                geom::sub(them, f.balls[k].p)
            };
            f.knock(o, away, h.knock);
            grow(f, k);
        }
    }
    f.serpent.husk[k] = Some(h);
}

/// The coil of ball `k` ends: the ball moves by itself again, away from the enemy, and the enemy's stun from this
/// move ends with it. With `knock` the enemy is thrown off.
fn uncoil(f: &mut Fight, k: usize, c: &Coil, knock: bool) {
    let o = 1 - k;
    f.serpent.coil[k] = None;
    let away = unit(geom::sub(f.balls[k].p, f.balls[o].p));
    let v = f.rules.v;
    let b = &mut f.balls[k];
    b.walking = false;
    b.v = geom::scale(away, v);
    b.boost = 0.0;
    let left = (c.end - f.t).max(0.0);
    let eb = &mut f.balls[o];
    eb.stun = (eb.stun - left).max(0.0);
    if knock {
        f.knock(o, geom::scale(away, -1.0), c.knock);
    }
    f.ev("uncoil", k as i64, vec![Value::Int(i64::from(knock))]);
}

fn coil_step(f: &mut Fight, k: usize) {
    let Some(mut c) = f.serpent.coil[k].clone() else {
        return;
    };
    let o = 1 - k;
    // broken off: the fight is over, the head is stunned or taken, or the enemy is taken away
    let eb = &f.balls[o];
    if f.winner.is_some() || !free(f, k) || eb.held || eb.grabbed || rewinding(f, o) {
        uncoil(f, k, &c, false);
        return;
    }
    if c.phase != Phase::Hold {
        let u = ((f.t - c.t0) / (c.t_tight - c.t0).max(1e-9)).clamp(0.0, 1.0);
        let s = ease(u / CLOSE);
        let e = if c.drag {
            let e = lerp(c.e0, c.c, s);
            f.balls[o].p = e;
            e
        } else {
            f.balls[o].p
        };
        let head = if u < CLOSE {
            lerp(c.p0, at_angle(e, c.orbit, c.th0), s)
        } else {
            c.phase = Phase::Circle;
            let th = c.th0 + c.spin * dmath::TAU * TURNS * ease((u - CLOSE) / (1.0 - CLOSE));
            at_angle(e, c.orbit, th)
        };
        let head = if c.drag {
            head
        } else {
            [
                geom::np_clip(head[0], -COIL_LIM, COIL_LIM),
                geom::np_clip(head[1], -COIL_LIM, COIL_LIM),
            ]
        };
        let was = f.balls[k].p;
        let moved = geom::sub(head, was);
        let v = f.rules.v;
        let b = &mut f.balls[k];
        b.p = head;
        if geom::hypot(moved) > 1e-9 {
            b.v = geom::scale(unit(moved), v);
        }
    }
    if f.t + 1e-9 >= c.next {
        let first = c.done == 0;
        c.phase = Phase::Hold;
        let (me, them) = (f.balls[k].p, f.balls[o].p);
        let at = geom::add(them, geom::scale(unit(geom::sub(me, them)), radius(f, o)));
        let (dmg, how) = if first {
            (c.dmg, "constrict")
        } else {
            (c.dmg_beat, "squeeze")
        };
        let landed = f.damage(k, o, dmg, how, at, c.done);
        f.ev(
            "squeeze",
            k as i64,
            vec![Value::Int(c.done), Value::Int(i64::from(landed))],
        );
        c.done += 1;
        c.next += c.beat;
        if !landed {
            uncoil(f, k, &c, false);
            return;
        }
        if c.done > c.more {
            uncoil(f, k, &c, true);
            return;
        }
    }
    f.serpent.coil[k] = Some(c);
}

/// After a clash that found fighter `k` at `was`: one that a CONSTRICT binds and does not move itself (it was caught
/// mid-hop, at anchor, as a walker) is not pressed out through the ropes. The head runs round it wherever it is, so each
/// step would follow it out and press again, until both were outside the ring. (From the second edition of the fight
/// rework's ground rules on; a fight made before it goes as it went.)
pub fn clash_bound(f: &mut Fight, k: usize, was: V2) {
    if f.serpent.coil[1 - k].as_ref().is_none_or(|c| c.drag) {
        return;
    }
    let lim = f.rules.a - radius(f, k);
    for (p, was) in f.balls[k].p.iter_mut().zip(was) {
        let lim = geom::py_max(lim, was.abs());
        *p = geom::np_clip(*p, -lim, lim);
    }
}

fn great_step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut g) = f.serpent.great[k].take() else {
        return;
    };
    let o = 1 - k;
    let them = f.balls[o].p;
    let to = geom::sub(them, g.p);
    if f.t + 1e-9 < g.t_go {
        // waiting: it keeps facing the enemy
        g.base = dmath::atan2(to[1], to[0]);
        g.th = g.base;
        f.serpent.great[k] = Some(g);
        return;
    }
    if !g.going {
        g.going = true;
        f.ev("serpent_go", k as i64, vec![]);
    }
    let hunting = g.hits < g.hits_max && f.t >= g.next_hit && f.winner.is_none();
    if hunting {
        let want = geom::wrap(dmath::atan2(to[1], to[0]) - g.base);
        g.base += want.clamp(-g.turn * dt, g.turn * dt);
    }
    g.th = g.base + g.wiggle * dmath::sin(dmath::TAU * (f.t - g.t_go) / g.wind.max(1e-9));
    g.p = [
        g.p[0] + g.speed * dt * dmath::cos(g.th),
        g.p[1] + g.speed * dt * dmath::sin(g.th),
    ];
    if hunting && geom::hypot(geom::sub(them, g.p)) < g.head_r + radius(f, o) {
        g.hits += 1;
        g.next_hit = f.t + g.rehit;
        let along = [dmath::cos(g.base), dmath::sin(g.base)];
        let at = geom::sub(them, geom::scale(unit(geom::sub(them, g.p)), radius(f, o)));
        if f.damage(k, o, g.dmg, "butt", at, g.hits) {
            g.landed += 1;
            f.knock(o, along, g.knock);
        }
    }
    let out = f.rules.a + GONE;
    if f.t >= g.until || g.p[0].abs() > out || g.p[1].abs() > out {
        f.ev("serpent_gone", k as i64, vec![Value::Int(g.landed)]);
        return;
    }
    f.serpent.great[k] = Some(g);
}

/// The record keys this kind adds: `SERPENT` when a body, a husk, a coil or the great serpent can be in the ring.
pub fn record_keys(f: &Fight) -> &'static [&'static str] {
    if live(f) { &["SERPENT"] } else { &[] }
}

fn row(owner: usize, kind: i64, v: &[f64]) -> Value {
    let mut out = vec![Value::Int(owner as i64), Value::Int(kind)];
    out.extend(v.iter().map(|x| Value::Float(*x)));
    Value::List(out)
}

/// This kind's rows of one frame: each serpent's body, each husk, each coil and each great serpent.
pub(crate) fn snap(f: &Fight, out: &mut Frames) {
    let mut rows = Vec::new();
    let flag = |b: bool| f64::from(u8::from(b));
    for k in 0..2 {
        if is(f, k) {
            let (d0, len, hw) = body(f, k, None);
            let clap = f.t < f.serpent.clap_until[k];
            rows.push(row(k, 0, &[flag(clap), len, d0, avail(f, k), hw]));
        }
        if let Some(h) = &f.serpent.husk[k] {
            let left = ((h.until - f.t) / (h.until - h.t0).max(1e-9)).clamp(0.0, 1.0);
            let mut v = vec![left, flag(f.t < h.clap_until), h.r];
            v.extend(h.pts.iter().flatten());
            rows.push(row(k, 1, &v));
        }
        if let Some(c) = &f.serpent.coil[k] {
            let (phase, u) = match c.phase {
                Phase::Close => (0.0, (f.t - c.t0) / (c.t_circle - c.t0).max(1e-9)),
                Phase::Circle => (1.0, (f.t - c.t_circle) / (c.t_tight - c.t_circle).max(1e-9)),
                Phase::Hold => (2.0, (f.t - c.t_tight) / (c.end - c.t_tight).max(1e-9)),
            };
            let (me, e) = (f.balls[k].p, f.balls[1 - k].p);
            let th = dmath::atan2(me[1] - e[1], me[0] - e[0]);
            rows.push(row(k, 2, &[phase, u.clamp(0.0, 1.0), e[0], e[1], c.orbit, th]));
        }
        if let Some(g) = &f.serpent.great[k] {
            let (phase, age) = if g.going {
                (1.0, f.t - g.t_go)
            } else {
                (0.0, f.t - g.t0)
            };
            rows.push(row(k, 3, &[phase, age, g.p[0], g.p[1], g.th, g.head_r]));
        }
    }
    out.push_nested("SERPENT", Value::List(rows));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_point_of_a_line() {
        let line = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0]];
        let (q, d) = nearest(&line, [1.0, 0.5]).unwrap();
        assert!((q[0] - 1.0).abs() < 1e-12 && q[1].abs() < 1e-12 && (d - 0.5).abs() < 1e-12);
        let (q, d) = nearest(&line, [3.0, 3.0]).unwrap();
        assert_eq!(q, [2.0, 2.0]);
        assert!((d - 2.0_f64.sqrt()).abs() < 1e-12);
        assert!(nearest(&[], [0.0, 0.0]).is_none());
        assert_eq!(nearest(&[[1.0, 1.0]], [1.0, 2.0]), Some(([1.0, 1.0], 1.0)));
    }

    #[test]
    fn a_line_is_sampled_again_evenly() {
        let pts = resample(&[[0.0, 0.0], [1.0, 0.0]], 0.25);
        assert_eq!(pts.len(), 5);
        assert!((pts[2][0] - 0.5).abs() < 1e-12);
        assert_eq!(pts.last(), Some(&[1.0, 0.0]));
        assert!(resample(&[], 0.2).is_empty());
        assert_eq!(resample(&[[3.0, 4.0]], 0.2), vec![[3.0, 4.0]]);
    }

    #[test]
    fn easing_runs_from_nought_to_one() {
        assert_eq!(ease(-1.0), 0.0);
        assert_eq!(ease(0.5), 0.5);
        assert_eq!(ease(2.0), 1.0);
    }
}
