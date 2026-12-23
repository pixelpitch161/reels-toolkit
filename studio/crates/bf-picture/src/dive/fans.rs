//! The big fans, each the thing its name says, several of it at once: NOT A TUBA's bells and the shells they rain, PIZZICATO's
//! plucked strings, SEVEN LEVERS swinging down like oars, PLUCK's golden harp and the arrows off the strings that stand on the
//! stage, HORN FLASH's sousaphone bells, WATER KEY's jets, GLASS SHATTER's spears, FEATHER SHOWER's feathers, SAWTOOTH's
//! toothed beams, GLISSANDO's keyboards, FIVE OCTAVES' bars under flying mallets, FINGERPICK's plectrums, HEADSTOCK SWING's
//! neck, PRESS BOX's cameras and the 88 KEYS the whole stage turns into. Which way each thing goes is told by whom the special reaches ([`Spread`]); the one that
//! goes at somebody it strikes ends at that ball and follows it as it goes. Written with [`super::fx`]; what the hits show
//! themselves is in [`super::push`].

use bf_core::dmath;

use super::air::{Band, Finish, Form, P3, Panes, Part, What};
use super::feats::feather;
use super::fx::{Fx, MID, Place, Tool, WHITE, along, angle, bump, dist, ei, eo, lerp, polar, seg, up};
use super::geo::Geo;
use super::lines::room;
use super::pen::{INK, mix};
use super::powers::{Play, Scene, Strike, fan_main, off, way_to};
use super::rounds::shell_down;
use super::skin::{Laid, Skin, vivid};
use super::sweeps::own;
use crate::bold::px::rnd;
use crate::camera::V3;

const QUARTER: f64 = std::f64::consts::FRAC_PI_2;
/// Brass, silver, and the dark inside a bell.
const BRASS: V3 = [246.0, 184.0, 48.0];
const SILVER: V3 = [204.0, 214.0, 232.0];
/// Water, and its light.
const WATER: V3 = [54.0, 150.0, 246.0];
const FOAM: V3 = [206.0, 240.0, 255.0];

/// Which ways the things of a big fan go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spread {
    /// All round the mover, eight of them.
    Round,
    /// Five in a half circle about whom it strikes; all round when they stand on every side of it.
    Toward,
    /// Five in the half circle it swings through.
    Half,
    /// Five of them shared out among whom it strikes and whom it helps.
    Shared,
    /// One at each strike, at whom it strikes.
    One,
    /// Three side by side the way it faces.
    Rows,
}

/// How the big fan `name` spreads, and how early its drawing may start, seconds.
fn how(name: &str) -> (Spread, f64) {
    match name {
        "HORN FLASH" | "WATER KEY" | "GLASS SHATTER" | "FEATHER SHOWER" | "SAWTOOTH" | "PRESS BOX" => {
            (Spread::Round, 0.4)
        }
        "HEADSTOCK SWING" => (Spread::Half, 0.4),
        "FINGERPICK" => (Spread::Shared, 0.4),
        "PIZZICATO" | "SEVEN LEVERS" => (Spread::One, 0.4),
        "GLISSANDO" => (Spread::Rows, 0.4),
        "FIVE OCTAVES" | "PLUCK" => (Spread::Toward, 0.4),
        _ => (Spread::Toward, 0.85),
    }
}

/// One of the ways of a big fan.
#[derive(Clone, Copy, Debug)]
struct Ray {
    /// Its number.
    i: usize,
    /// Its angle over the floor (counted on from the fan's middle, never wrapped round), and the floor point it goes out from.
    ang: f64,
    foot: (f64, f64),
    /// How far from there the one it strikes has its near side now, and had it as it was struck.
    ball: Option<f64>,
    struck: f64,
}

impl Ray {
    /// How far a thing `full` long reaches: to the ball it strikes, however far that stood, at least a ball's rim past the
    /// mover's own.
    fn reach(&self, full: f64) -> f64 {
        self.ball
            .map_or(full, |b| b.clamp(62.0, full.max(self.struck).max(62.0)))
    }
}

/// A big fan's strike: who strikes, from where, down which ways, in what colour.
struct Fan {
    me: (f64, f64),
    rays: Vec<Ray>,
    /// The angle of its middle.
    main: f64,
    /// Whether it is the play's first strike.
    first: bool,
    /// The special's colour, the mover's own.
    col: V3,
    /// The mover's ring colour.
    ring: V3,
}

/// Somebody that a play strikes: who, where it stood, and where it stands now.
type Struck = (usize, (f64, f64), (f64, f64));

/// The angle `a` turned by whole circles to within half a one of `b`.
fn near(a: f64, b: f64) -> f64 {
    b + (a - b + dmath::PI).rem_euclid(dmath::TAU) - dmath::PI
}

impl Fan {
    /// The strike `s`, the play's `n`-th, as it is at `t`.
    fn new(scene: &Scene, p: &Play, (n, s): (usize, &Strike), spread: Spread, t: f64) -> Fan {
        let me = scene.at(s.from);
        // everyone it strikes: where each stood, and stands now (off the stage it is out of the way)
        let its: &[Strike] = if spread == Spread::One {
            std::slice::from_ref(s)
        } else {
            &p.strikes
        };
        let mut whom: Vec<Struck> = Vec::new();
        for (s, h) in its.iter().flat_map(|s| s.hits.iter().map(move |h| (s, h))) {
            if whom.iter().all(|w| w.0 != h.who) {
                let at = scene.at(h.at);
                let now = if t > s.t + h.after {
                    scene.ball(h.who, t, (1e4, at.1))
                } else {
                    at
                };
                whom.push((h.who, at, now));
            }
        }
        let strikes = whom.len();
        // (and whom it helps, for one that has something for those too)
        if spread == Spread::Shared {
            for &f in s.guarded.iter().filter(|f| **f != p.who) {
                let at = scene.ball(f, s.t, me);
                whom.push((f, at, at));
            }
        }
        let ray = |i: usize, ang: f64| Ray {
            i,
            ang,
            foot: me,
            ball: None,
            struck: 0.0,
        };
        let at = |mut r: Ray, (_, at, now): (usize, (f64, f64), (f64, f64))| {
            (r.ball, r.struck) = (Some(dist(r.foot, now) - 46.0), dist(r.foot, at) - 46.0);
            r
        };
        let half = fan_main(p, s, 2);
        let on_every_side = s.hits.iter().any(|h| way_to(s, h).is_some_and(|w| w.apart(half) > 2));
        let main = scene.ang(match spread {
            Spread::Toward | Spread::Half => half,
            _ => p.facing,
        });
        const EIGHTH: f64 = QUARTER / 2.0;
        let mut rays: Vec<Ray> = match spread {
            Spread::Toward if on_every_side => (0..8).map(|i| ray(i, main + EIGHTH * (i as f64 - 4.0))).collect(),
            Spread::Round => (0..8).map(|i| ray(i, main + EIGHTH * (i as f64 - 4.0))).collect(),
            Spread::Toward | Spread::Half => (0..5).map(|i| ray(i, main + EIGHTH * (i as f64 - 2.0))).collect(),
            Spread::Shared if !whom.is_empty() => {
                let five = (0..5).map(|i| {
                    // (side by side when several go at the same one)
                    let (to, k, all) = (i % whom.len(), i / whom.len(), (4 - i % whom.len()) / whom.len() + 1);
                    let aside = 0.17 * (k as f64 - (all as f64 - 1.0) / 2.0);
                    at(ray(i, angle(me, whom[to].1) + aside), whom[to])
                });
                five.collect()
            }
            Spread::Shared => (0..5).map(|i| ray(i, main + 0.3 * (i as f64 - 2.0))).collect(),
            Spread::One => {
                let to = whom.first().copied();
                let ang = to.map_or(main, |w| angle(me, w.1)) + [0.0, 0.15, -0.15, 0.27, -0.27, 0.08, -0.08][n % 7];
                let r = ray(n, ang);
                vec![to.map_or(r, |w| at(r, w))]
            }
            Spread::Rows => {
                let apart = if p.facing.slant() {
                    Geo::SQ / std::f64::consts::SQRT_2
                } else {
                    Geo::SQ
                };
                let row = |i: usize| Ray {
                    foot: polar(me, main + QUARTER, apart * (i as f64 - 1.0)),
                    ..ray(i, main)
                };
                (0..3).map(row).collect()
            }
        };
        if matches!(spread, Spread::Round | Spread::Toward | Spread::Half) {
            // each one it strikes gets the way that goes nearest by it, bent onto it
            for w in whom.iter().take(strikes) {
                let to = angle(me, w.1);
                let free = rays.iter_mut().filter(|r| r.ball.is_none());
                let nearest = free.min_by(|a, b| {
                    (near(to, a.ang) - a.ang)
                        .abs()
                        .total_cmp(&(near(to, b.ang) - b.ang).abs())
                });
                if let Some(r) = nearest.filter(|r| (near(to, r.ang) - r.ang).abs() < 0.42) {
                    r.ang = near(to, r.ang);
                    *r = at(*r, *w);
                }
            }
        }
        Fan {
            me,
            rays,
            main,
            first: n == 0,
            col: own(scene, p.who),
            ring: scene.ring(p.who),
        }
    }

    /// The point `d` out along `ray` at height `h`.
    fn on(&self, ray: &Ray, d: f64, h: f64) -> P3 {
        up(polar(ray.foot, ray.ang, d), h)
    }

    /// The light down its ways on the boards, `far` out, and the shock and flash of the strike.
    fn light(&self, fx: &mut Fx, far: f64, wide: f64, col: V3, age: f64) {
        let left = 1.0 - ei(seg(age, 0.1, 0.55));
        let grow = eo(seg(age, -0.12, 0.08));
        for r in &self.rays {
            fx.lane(
                polar(r.foot, r.ang, 40.0),
                polar(r.foot, r.ang, 50.0 + (r.reach(far) - 50.0) * grow),
                wide,
                col,
                0.8 * left * grow,
            );
        }
        if self.first {
            fx.shock(self.me, 120.0, seg(age, 0.0, 0.4), self.ring);
            fx.flash(up(self.me, 90.0), col, 1.1, 170.0, age);
        }
    }
}

/// The big fan `name` of the play `p`.
pub(super) fn big_fan(fx: &mut Fx, scene: &Scene, p: &Play, name: &str, t: f64) {
    if name == "88 KEYS" {
        return keyboard(fx, scene, p, t);
    }
    let (spread, lead) = how(name);
    let ready = p.strikes.first().map_or(0.0, |s| s.ready);
    // (all at once, or one after the other: those wind up together)
    let n = if spread == Spread::One { p.strikes.len() } else { 1 };
    for (i, s) in p.strikes.iter().enumerate().take(n) {
        let age = s.age_from(t, lead, ready);
        if !(-lead..1.0).contains(&age) {
            continue;
        }
        let f = Fan::new(scene, p, (i, s), spread, t);
        match name {
            "PIZZICATO" => pizzicato(fx, &f, age),
            "SEVEN LEVERS" => levers(fx, &f, age),
            "PLUCK" => pluck(fx, scene, p, &f, age),
            "HORN FLASH" => horn_flash(fx, &f, age),
            "WATER KEY" => water_key(fx, &f, age),
            "GLASS SHATTER" => glass(fx, &f, age),
            "FEATHER SHOWER" => feather_shower(fx, &f, age),
            "SAWTOOTH" => sawtooth(fx, &f, age),
            "GLISSANDO" => glissando(fx, &f, age),
            "FIVE OCTAVES" => octaves(fx, &f, age),
            "FINGERPICK" => fingerpick(fx, &f, age),
            "HEADSTOCK SWING" => headstock(fx, &f, age),
            "PRESS BOX" => press_box(fx, &f, age),
            _ => bells(fx, scene, p, &f, age),
        }
    }
}

// ---- brass

/// A thing turned on a lathe: `outline` (how far along `dir` from `at`, how far off its axis) all round its axis, lit
/// from above as polished metal; its colour by the stretch of the outline.
fn turned(fx: &mut Fx, at: P3, dir: P3, outline: &[(f64, f64)], col: impl Fn(usize) -> V3) {
    const M: usize = 16;
    let l = (dir.0 * dir.0 + dir.1 * dir.1 + dir.2 * dir.2).sqrt().max(1e-9);
    let d = [dir.0 / l, dir.1 / l, dir.2 / l];
    // two ways across it: level, and the one up from that
    let flat = dmath::hypot(d[0], d[1]).max(1e-9);
    let u = [-d[1] / flat, d[0] / flat, 0.0];
    let v = [
        -(u[1] * d[2] - u[2] * d[1]),
        -(u[2] * d[0] - u[0] * d[2]),
        -(u[0] * d[1] - u[1] * d[0]),
    ];
    let v = if v[2] < 0.0 { v.map(|c| -c) } else { v };
    let round = |b: f64| -> [f64; 3] { std::array::from_fn(|c| u[c] * dmath::cos(b) + v[c] * dmath::sin(b)) };
    let mut pts = Vec::with_capacity(outline.len() * (M + 1));
    for &(a, r) in outline {
        for j in 0..=M {
            let n = round((j % M) as f64 * dmath::TAU / M as f64);
            let q: [f64; 3] = std::array::from_fn(|c| d[c] * a + n[c] * r);
            pts.push((at.0 + q[0], at.1 + q[1], (at.2 + q[2]).max(1.0)));
        }
    }
    let mut cols = Vec::with_capacity((outline.len() - 1) * M);
    for (i, w) in outline.windows(2).enumerate() {
        let (da, dr) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
        let long = dmath::hypot(da, dr).max(1e-9);
        for j in 0..M {
            let n = round((j as f64 + 0.5) * dmath::TAU / M as f64);
            let n: [f64; 3] = std::array::from_fn(|c| (n[c] * da - d[c] * dr) / long);
            // (the camera looks down at 45 degrees: what faces away is not seen)
            if n[1] + n[2] <= 0.0 {
                cols.push([f64::NAN; 3]);
                continue;
            }
            let lit = -0.30 * n[0] + 0.35 * n[1] + 0.89 * n[2];
            let c = col(i);
            cols.push(if lit > 0.95 {
                mix(c, WHITE, 0.82)
            } else if lit > 0.72 {
                mix(c, WHITE, 0.34)
            } else if lit > 0.25 {
                c
            } else {
                [c[0] * 0.66, c[1] * 0.56, c[2] * 0.62]
            });
        }
    }
    let mid = (outline[0].0 + outline[outline.len() - 1].0) / 2.0;
    fx.air(
        (at.0 + d[0] * mid, at.1 + d[1] * mid, at.2 + d[2] * mid),
        What::Skin(
            Skin {
                pts: pts.into(),
                across: M + 1,
                cols: cols.into(),
                a: 1.0,
                fade: 1.0,
                laid: Laid::default(),
            },
            0,
            outline.len() - 1,
        ),
    );
}

/// A bell with its mouth, `r` in radius, at `mouth`, opening toward `dir`, its tube running `tail` back from there.
fn bell(fx: &mut Fx, mouth: P3, dir: P3, r: f64, tail: f64, brass: V3, inside: V3) {
    let back = tail.max(1.5 * r);
    let line = [
        (-back, 0.17 * r),
        (-1.45 * r, 0.21 * r),
        (-0.95 * r, 0.30 * r),
        (-0.55 * r, 0.44 * r),
        (-0.25 * r, 0.66 * r),
        (-0.07 * r, 0.90 * r),
        (0.02 * r, 1.04 * r),
        (0.06 * r, 0.94 * r),
        (-0.06 * r, 0.76 * r),
        (-0.30 * r, 0.50 * r),
        (-0.70 * r, 0.30 * r),
    ];
    let dark = mix(inside, INK, 0.72);
    turned(fx, mouth, dir, &line, |i| match i {
        0..=5 => brass,
        6 => mix(brass, WHITE, 0.45),
        7 => inside,
        8 => mix(inside, INK, 0.38),
        _ => dark,
    });
}

/// NOT A TUBA: five of the euphonium's own bells burst out, their mouths up, and cough fourteen shells high over the stage:
/// they rain down on the other side, more of them on whoever stands farther off.
fn bells(fx: &mut Fx, scene: &Scene, p: &Play, f: &Fan, age: f64) {
    const SHELLS: usize = 14;
    let s = &p.strikes[0];
    // where they come down: on whom it strikes, the rest round about
    let mut lands: Vec<((f64, f64), bool)> = Vec::new();
    let round = |foot: (f64, f64), i: usize, r: f64| polar(foot, 2.4 * i as f64 + 0.4, r);
    for i in 0..6 {
        for h in s.hits.iter().filter(|h| i < off(s, h).clamp(1, 6)) {
            let foot = scene.at(h.at);
            lands.push((
                if i == 0 {
                    foot
                } else {
                    round(foot, i as usize, 24.0 + 6.0 * f64::from(i))
                },
                true,
            ));
        }
    }
    lands.truncate(SHELLS);
    for i in 0..40 {
        let q = match s.hits.get(i % s.hits.len().max(1)) {
            Some(h) => round(scene.at(h.at), i, 110.0 + 9.0 * i as f64),
            None => polar(f.me, f.main + 0.5 * dmath::sin(1.9 * i as f64), 190.0 + 14.0 * i as f64),
        };
        if lands.len() < SHELLS && fx.over_boards(q) && dist(q, f.me) > 90.0 {
            lands.push((q, false));
        }
    }
    // the bells: out, up, and one cough for each shell
    let (out, back) = (eo(seg(age, -0.85, -0.62)), ei(seg(age, 0.05, 0.35)));
    if age < 0.35 {
        f.light(fx, 230.0, 120.0, BRASS, age.min(0.0));
    }
    for r in &f.rays {
        let coughs = (0..SHELLS)
            .filter(|i| i % f.rays.len() == r.i)
            .map(|i| age - fall(i) + FLIES);
        let kick = coughs.map(|a| bump(seg(a, 0.0, 0.16))).fold(0.0, f64::max);
        let far = lerp(36.0, 108.0, out * (1.0 - back)) - 14.0 * kick;
        let size = 38.0 * (0.35 + 0.65 * out) * (1.0 - 0.75 * back) * (1.0 + 0.16 * kick);
        if out > 0.02 && back < 0.98 {
            let c = polar((0.0, 0.0), r.ang, 1.0);
            let mouth = f.on(r, far, MID + 34.0);
            bell(fx, mouth, (c.0, c.1, 1.1), size, 60.0, BRASS, [255.0, 214.0, 96.0]);
            fx.glow(mouth, 60.0, BRASS, 0.7 * kick);
        }
    }
    for (i, &(land, struck)) in lands.iter().enumerate() {
        let r = &f.rays[i % f.rays.len()];
        let from = f.on(r, 112.0, MID + 60.0);
        let size = if struck { 0.72 } else { 0.55 };
        shell_down(
            fx,
            from,
            (land, struck),
            BRASS,
            size,
            FLIES,
            age - fall(i),
            11 * i as u64,
        );
    }
}

/// How long one of the euphonium's shells flies, seconds.
const FLIES: f64 = 0.46;

/// How long after the strike the `i`-th of them lands: the first ones on whom it strikes with it, the rest about it.
fn fall(i: usize) -> f64 {
    if i == 0 {
        0.0
    } else {
        -0.18 + 0.36 * (i as f64 * 0.618).fract()
    }
}

/// HORN FLASH: silver sousaphone bells swing out all round the mover like a hand of cards and blare gold light.
fn horn_flash(fx: &mut Fx, f: &Fan, age: f64) {
    if age > 0.85 {
        return;
    }
    let (open, shut) = (eo(seg(age, -0.34, 0.0)), ei(seg(age, 0.5, 0.8)));
    let gold = [255.0, 206.0, 70.0];
    f.light(fx, 300.0, 190.0, gold, age);
    for r in &f.rays {
        let from = f.main - dmath::PI - 0.7;
        let ang = from + (r.ang - from) * open + 0.10 * bump(seg(age, 0.0, 0.2));
        let blare = bump(seg(age, -0.03, 0.22));
        let far = r.reach(150.0) * (0.55 + 0.45 * open) * (1.0 - 0.6 * shut);
        let size = if r.reach(150.0) < 90.0 { 36.0 } else { 47.0 }
            * (0.4 + 0.6 * open)
            * (1.0 - 0.9 * shut)
            * (1.0 + 0.14 * blare);
        let c = polar((0.0, 0.0), ang, 1.0);
        let at = up(polar(f.me, ang, far), MID + 10.0);
        if open > 0.02 && shut < 0.97 {
            bell(fx, at, (c.0, c.1, 0.30), size, far - 34.0, SILVER, gold);
        }
        let q = seg(age, -0.02, 0.4);
        if q > 0.0 && q < 1.0 {
            for k in 0..2 {
                let d = far + 20.0 + (150.0 - 60.0 * f64::from(k)) * eo(q);
                if r.ball.is_none_or(|b| b > 230.0 || d < b + 10.0) {
                    fx.arc3(
                        up(f.me, MID),
                        d,
                        ang - 0.33,
                        ang + 0.33,
                        15.0 * (1.0 - 0.6 * q),
                        if k == 0 { gold } else { WHITE },
                        ((1.0 - q) * 2.2).min(1.0),
                    );
                }
            }
        }
        fx.glow((at.0 + c.0 * 14.0, at.1 + c.1 * 14.0, at.2), 70.0, gold, 0.75 * blare);
    }
}

// ---- strings

/// The points of a string from `p` to `q` pulled `off` aside in its middle: `kink` 1 as a finger holds it, 0 as it swings.
fn string(p: P3, q: P3, off: P3, kink: f64) -> Vec<P3> {
    const N: usize = 12;
    (0..=N)
        .map(|i| {
            let u = i as f64 / N as f64;
            let held = 1.0 - (2.0 * u - 1.0).abs();
            let k = lerp(bump(u), held, kink);
            (
                lerp(p.0, q.0, u) + off.0 * k,
                lerp(p.1, q.1, u) + off.1 * k,
                (lerp(p.2, q.2, u) + off.2 * k).max(3.0),
            )
        })
        .collect()
}

/// A string as thick as `r`, and where it swings to and fro as light.
fn twang(fx: &mut Fx, (p, q): (P3, P3), aside: P3, (pull, age): (f64, f64), r: f64, col: V3) {
    let wild = if age < 0.0 { 0.0 } else { dmath::exp(-5.0 * age) };
    let now = if age < 0.0 { pull } else { wild * dmath::cos(age * 62.0) };
    let at = |k: f64| (aside.0 * k, aside.1 * k, aside.2 * k);
    if wild > 0.08 {
        for k in [-0.8, 0.8] {
            let pts: Vec<(P3, f64)> = string(p, q, at(k * wild), 0.0).into_iter().map(|p| (p, r)).collect();
            fx.band(
                Band {
                    pts: pts.into(),
                    col,
                    core: 0.3,
                    ink: false,
                    a: 0.65 * wild,
                },
                4,
            );
        }
    }
    let kink = if age < 0.0 { 1.0 } else { 0.0 };
    let pts: Vec<(P3, f64)> = string(p, q, at(now), kink).into_iter().map(|p| (p, r)).collect();
    fx.pipe(&pts, col, 0.45);
}

/// PIZZICATO: a string pulled taut from the mover to whom it plucks, drawn aside, let go, a note snapping off its end; five of
/// them, one after the other.
fn pizzicato(fx: &mut Fx, f: &Fan, age: f64) {
    if age > 0.85 {
        return;
    }
    let out = eo(seg(age, -0.4, -0.2));
    let gone = ei(seg(age, 0.5, 0.8));
    let pull = eo(seg(age, -0.22, -0.02));
    let bright = mix(f.col, WHITE, 0.45);
    let wood = [58.0, 40.0, 52.0];
    f.light(fx, 250.0, 70.0, f.col, age);
    for r in &f.rays {
        let far = r.reach(228.0) * out;
        if far < 50.0 || gone >= 1.0 {
            continue;
        }
        let tip = f.on(r, far, MID + 4.0);
        let start = f.on(r, lerp(36.0, far - 6.0, gone), MID + 4.0);
        let side = if r.i % 2 == 0 { 1.0 } else { -1.0 };
        let a = polar((0.0, 0.0), r.ang + QUARTER * side, 32.0);
        let k = (far / 228.0).max(0.35);
        twang(fx, (start, tip), (a.0 * k, a.1 * k, 20.0 * k), (pull, age), 4.2, bright);
        if r.ball.is_none_or(|b| b > 200.0) {
            // its peg, standing in the boards
            let mut peg = Tool::new(Place::facing(f.on(r, far + 4.0, 26.0), 0.0));
            peg.taper(&[(0.0, -24.0), (0.0, 26.0)], 5.0, 9.0, wood)
                .rod((-17.0, 32.0), (17.0, 32.0), 8.0, mix(wood, f.col, 0.35))
                .dot((0.0, 32.0), 5.0, [250.0, 240.0, 220.0]);
            fx.tool(peg);
        }
        // the note it plays: off the end, up and out
        if age >= 0.0 {
            let u = seg(age, 0.0, 0.7);
            let at = f.on(
                r,
                far + 6.0 + 95.0 * eo(u),
                MID + 50.0 + 62.0 * bump(0.7 * u) + 20.0 * u,
            );
            let size = 52.0 * eo(seg(age, -0.05, 0.05)) * (1.0 - ei(seg(age, 0.42, 0.7)));
            if size > 6.0 {
                fx.note(
                    at,
                    size,
                    mix(vivid(f.col), WHITE, 0.3),
                    0.22 * side * dmath::cos(9.0 * age),
                );
                fx.glow(at, 40.0, f.col, 0.35 * (1.0 - u));
            }
        }
    }
}

/// PLUCK: a golden harp stands up behind the mover, its five longest strings run out to the boards before it, and all are
/// plucked at once: light runs down each, and every string that stands on the stage shoots an arrow at whoever is nearest to
/// it.
fn pluck(fx: &mut Fx, scene: &Scene, p: &Play, f: &Fan, age: f64) {
    if age > 0.95 {
        return;
    }
    let whom: Vec<(f64, f64)> = p.strikes[0].hits.iter().map(|h| scene.at(h.at)).collect();
    for (i, &q) in p.row.iter().enumerate() {
        let from = scene.at(q);
        let to = whom.iter().min_by(|a, b| dist(from, **a).total_cmp(&dist(from, **b)));
        let to = to.copied().unwrap_or_else(|| polar(from, f.main, 300.0));
        light_arrow(fx, from, to, age, i as u64);
    }
    let up_ = eo(seg(age, -0.4, -0.2)) * (1.0 - ei(seg(age, 0.66, 0.92)));
    let pull = eo(seg(age, -0.2, -0.02));
    let gold = [250.0, 190.0, 62.0];
    f.light(fx, 250.0, 80.0, gold, age);
    if up_ < 0.05 {
        return;
    }
    let k = 1.25 * up_;
    let place = Place::facing((f.me.0, f.me.1 - 66.0, 74.0 * up_), 0.0);
    let q = |x: f64, y: f64| (x * k, y * k);
    let neck = [
        (-46.0, 66.0),
        (-30.0, 56.0),
        (-12.0, 54.0),
        (8.0, 62.0),
        (28.0, 58.0),
        (44.0, 36.0),
    ];
    let mut harp = Tool::new(place);
    for i in 0..6 {
        // the short strings within the frame
        let x = -34.0 + 13.0 * f64::from(i);
        harp.rod(q(x, 56.0), q(x, -52.0 + 1.05 * (x + 34.0)), 1.2, [255.0, 244.0, 206.0]);
    }
    harp.taper(
        &[q(44.0, 36.0), q(6.0, -22.0), q(-34.0, -62.0)],
        9.0 * k,
        13.0 * k,
        [214.0, 132.0, 44.0],
    )
    .rod(q(-46.0, -60.0), q(-46.0, 64.0), 7.0 * k, gold)
    .metal()
    .taper(&neck.map(|p| q(p.0, p.1)), 8.0 * k, 9.0 * k, gold)
    .metal()
    .rod(q(-56.0, -64.0), q(-20.0, -64.0), 7.0 * k, gold)
    .metal()
    .dot(q(-46.0, 72.0), 12.0 * k, gold)
    .metal();
    fx.tool(harp);
    fx.glow(
        place.point(q(0.0, 60.0)),
        80.0,
        gold,
        0.4 * pull * (1.0 - seg(age, 0.0, 0.4)),
    );
    let bright = [255.0, 222.0, 120.0];
    // (from the left of the neck to the left of the stage, so none crosses another)
    let mut order: Vec<&Ray> = f.rays.iter().collect();
    order.sort_by(|a, b| dmath::cos(a.ang).total_cmp(&dmath::cos(b.ang)));
    for (n, r) in order.into_iter().take(neck.len()).enumerate() {
        let from = place.point(q(neck[n].0, neck[n].1 - 2.0));
        // (over a ball it strikes, on to the boards behind it)
        let far = r.reach(236.0).clamp(150.0, 236.0);
        let foot = match r.ball {
            Some(b) if b < 170.0 => f.on(r, b - 2.0, MID + 34.0),
            _ => f.on(r, far, 6.0),
        };
        let side = if dmath::cos(r.ang) < 0.0 { -1.0 } else { 1.0 };
        twang(fx, (from, foot), (22.0 * side, -10.0, 26.0), (pull, age), 4.0, bright);
        if r.ball.is_none() {
            let mut stud = Tool::new(Place::facing((foot.0, foot.1, 9.0), 0.0));
            stud.oval((0.0, -4.0), 15.0, 8.0, gold)
                .metal()
                .dot((0.0, 3.0), 8.0, gold)
                .metal();
            fx.tool(stud);
        }
        // the light down it
        let v = seg(age, -0.05, 0.05);
        if v > 0.0 && age < 0.3 {
            let left = 1.0 - seg(age, 0.05, 0.3);
            let at = (
                lerp(from.0, foot.0, v),
                lerp(from.1, foot.1, v),
                lerp(from.2, foot.2, v) + 4.0,
            );
            let mut bead = Tool::new(Place::facing(at, 0.0));
            bead.dot((0.0, 0.0), 13.0 * left, bright).hot();
            fx.tool(bead);
            fx.glow(at, 60.0, gold, 0.6 * left);
        }
        if r.ball.is_none() {
            fx.shock((foot.0, foot.1), 58.0, seg(age, 0.0, 0.4), gold);
            fx.embers(foot, r.ang, age, 0.6, 5, 300.0, gold, 50 + r.i as u64);
        }
        let u = seg(age, 0.02, 0.75);
        let size = 40.0 * eo(seg(age, 0.02, 0.1)) * (1.0 - ei(seg(age, 0.5, 0.75)));
        if size > 5.0 && r.i % 2 == 0 {
            let at = f.on(r, 150.0 + 80.0 * eo(u), 74.0 + 60.0 * u);
            fx.note(at, size, bright, 0.2 * dmath::cos(8.0 * age));
        }
    }
}

/// An arrow of golden light off the string that stands at `from`: drawn back as the harp is plucked, it hits the one at `to` as
/// the special strikes.
fn light_arrow(fx: &mut Fx, from: (f64, f64), to: (f64, f64), age: f64, i: u64) {
    const LONG: f64 = 74.0;
    const LEFT: f64 = -0.17;
    let (gold, hot) = ([250.0, 190.0, 62.0], [255.0, 240.0, 190.0]);
    let (way, far) = (angle(from, to), dist(from, to));
    let grown = eo(seg(age, -0.4, -0.24));
    if grown <= 0.0 {
        return;
    }
    let fly = seg(age, LEFT, 0.0);
    // (its head: held before the string, then off)
    let drawn = lerp(26.0, 4.0, eo(seg(age, -0.3, LEFT)));
    let head = |fly: f64| {
        let d = lerp(drawn, (far - 34.0).max(40.0), fly);
        up(polar(from, way, d), MID + 6.0 + 0.10 * far * bump(fly))
    };
    let left = 1.0 - seg(age, 0.16, 0.42);
    if left > 0.0 {
        let c = polar((0.0, 0.0), way, 1.0);
        let place = Place::axis(head(fly), (c.0, c.1, 0.0));
        let k = grown * (0.4 + 0.6 * left);
        let q = |x: f64, y: f64| (x * k, y * k);
        let mut a = Tool::new(place);
        a.rod(q(-LONG, 0.0), q(-8.0, 0.0), 4.4 * k, gold)
            .hot()
            .slab(&[q(8.0, 0.0), q(-20.0, 13.0), q(-13.0, 0.0), q(-20.0, -13.0)], hot)
            .hot();
        for x in [-LONG, -LONG + 11.0] {
            a.slab(
                &[q(x, 0.0), q(x - 12.0, 11.0), q(x + 2.0, 0.0), q(x - 12.0, -11.0)],
                hot,
            )
            .hot();
        }
        fx.tool(a);
        fx.glow(head(fly), 44.0, gold, 0.6 * left * grown);
    }
    if fly > 0.0 && age < 0.2 {
        let trail: Vec<P3> = (0..8).map(|j| head(fly * f64::from(j) / 7.0)).collect();
        fx.trail(&trail, 20.0 * (1.0 - seg(age, 0.0, 0.2)), gold, 0.7);
    }
    // the string it leaves shivers
    fx.shock(from, 62.0, seg(age, LEFT, LEFT + 0.35), gold);
    fx.star(up(to, MID + 20.0), 40.0, gold, age, 90 + i);
}

// ---- wood and iron

/// SEVEN LEVERS: the octobass's long levers stand up round the mover and swing down like oars, one after the other, each on
/// the head of whom it strikes.
fn levers(fx: &mut Fx, f: &Fan, age: f64) {
    if age > 0.9 {
        return;
    }
    const LONG: f64 = 196.0;
    let rise = eo(seg(age, -0.4, -0.2));
    let fall = ei(seg(age, -0.16, 0.0));
    let back = ei(seg(age, 0.5, 0.85));
    let (wood, pale) = ([176.0, 92.0, 44.0], [238.0, 190.0, 128.0]);
    let brass = [236.0, 180.0, 70.0];
    f.light(fx, 260.0, 90.0, [255.0, 170.0, 90.0], age);
    for r in &f.rays {
        let tip = polar(f.me, r.ang, LONG);
        // it comes down on the boards, or on the head of the one it strikes, and after that one's gone on down
        let rest = match r.ball {
            Some(b) if b + 46.0 < LONG + 40.0 => dmath::atan2(60.0, b + 46.0 - 40.0).min(0.62),
            _ => -dmath::atan2(MID - 18.0, LONG - 40.0),
        };
        let jump = 0.12 * bump(seg(age, 0.0, 0.16));
        let lift = lerp(lerp(0.5, 1.35, rise), rest, fall) + jump + 1.2 * back;
        let k = rise.max(0.2) * (1.0 - back);
        if k < 0.1 {
            continue;
        }
        let (c, h) = (dmath::cos(lift), dmath::sin(lift));
        let g = polar((0.0, 0.0), r.ang, c);
        let root = f.on(r, 40.0, MID);
        let place = Place::axis(root, (g.0, g.1, h));
        let long = (LONG - 40.0) * k;
        // (sorted at its middle)
        let mid = place.point((long / 2.0, 0.0));
        let place = Place { at: mid, ..place };
        let x = |x: f64| x * long - long / 2.0;
        let mut lever = Tool::new(place);
        lever
            .taper(&[(x(0.0), 0.0), (x(0.74), 0.0)], 6.0, 8.0, wood)
            .rod((x(0.12), -9.0), (x(0.12), 9.0), 5.0, brass)
            .metal()
            .rod((x(0.70), -11.0), (x(0.70), 11.0), 5.0, brass)
            .metal()
            .slab(
                &[
                    (x(0.72), -8.0),
                    (x(0.80), -19.0),
                    (x(0.95), -21.0),
                    (x(1.0), -12.0),
                    (x(1.0), 12.0),
                    (x(0.95), 21.0),
                    (x(0.80), 19.0),
                    (x(0.72), 8.0),
                ],
                pale,
            )
            .slab(
                &[(x(0.82), -9.0), (x(0.94), -10.0), (x(0.94), 10.0), (x(0.82), 9.0)],
                [206.0, 66.0, 48.0],
            );
        fx.tool(lever);
        if fall > 0.05 && age < 0.07 {
            // the air it cuts
            let path: Vec<P3> = (0..7)
                .map(|i| {
                    let l = lift + (1.0 - f64::from(i) / 6.0) * 0.8 * fall;
                    f.on(r, 40.0 + 0.92 * long * dmath::cos(l), MID + 0.92 * long * dmath::sin(l))
                })
                .collect();
            fx.trail(&path, 34.0, [255.0, 214.0, 160.0], 0.5);
        }
        if age >= 0.0 && r.ball.is_none() {
            fx.dust(tip, 46.0, seg(age, 0.0, 0.5), 20 + r.i as u64);
            fx.shock(tip, 70.0, seg(age, 0.0, 0.35), [255.0, 190.0, 120.0]);
            fx.scorch(tip, 40.0, 0.5 * (1.0 - seg(age, 0.4, 0.9)), 3 + r.i as u64);
            fx.chips(up(tip, 8.0), Some(r.ang), age, 0.6, 3, 240.0, wood, 70 + r.i as u64);
        }
    }
}

/// HEADSTOCK SWING: the bass guitar's long neck swings round the whole half circle, its headstock first.
fn headstock(fx: &mut Fx, f: &Fan, age: f64) {
    if age > 0.75 {
        return;
    }
    let (first, last) = (f.main - QUARTER - 0.55, f.main + QUARTER + 0.45);
    let turn = |r: &Ray| r.ang;
    // as the strike lands it is at the side of the last one it strikes
    let hit = f
        .rays
        .iter()
        .rev()
        .find(|r| r.ball.is_some())
        .map(|r| (turn(r), r.ball.unwrap_or(100.0)));
    let (at, near) = hit.unwrap_or((turn(&f.rays[3]), 200.0));
    let at = at - dmath::atan2(54.0, near + 46.0);
    let ang = if age < 0.0 {
        lerp(first, at, ei(seg(age, -0.3, 0.0)))
    } else {
        lerp(at, last, eo(seg(age, 0.0, 0.26)))
    };
    let grown = eo(seg(age, -0.38, -0.24));
    let k = grown * (1.0 - ei(seg(age, 0.45, 0.7)));
    if k < 0.05 {
        return;
    }
    let (rose, board, maple) = (vivid(f.col), [66.0, 38.0, 44.0], [240.0, 196.0, 130.0]);
    f.light(fx, 250.0, 60.0, rose, age);
    // the swing itself: two crescents behind it
    let from = first.max(ang - 1.9);
    let left = 1.0 - ei(seg(age, 0.12, 0.45));
    if ang - from > 0.1 && left > 0.0 {
        fx.blade(up(f.me, MID + 18.0), 206.0, from, ang - 0.08, 40.0 * left, rose, left);
        fx.blade(
            up(f.me, MID + 18.0),
            150.0,
            from + 0.2,
            ang - 0.10,
            17.0 * left,
            WHITE,
            0.8 * left,
        );
    }
    // (sorted at its head, which passes before a ball nearer the camera than the mover)
    let place = Place::along(up(polar(f.me, ang, 212.0 * k), MID + 22.0), ang);
    let q = |x: f64, y: f64| ((x - 78.0) * k, y * k);
    let mut neck = Tool::new(place);
    neck.slab(&[q(-96.0, -13.0), q(36.0, -10.0), q(36.0, 10.0), q(-96.0, 13.0)], maple)
        .slab(&[q(-96.0, -9.0), q(36.0, -7.0), q(36.0, 7.0), q(-96.0, 9.0)], board);
    for i in 0..7 {
        let x = -88.0 + 18.5 * f64::from(i);
        neck.rod(q(x, -8.0), q(x, 8.0), 1.2, SILVER);
        if i % 2 == 1 {
            neck.dot(q(x + 9.0, 0.0), 2.8, [255.0, 250.0, 236.0]);
        }
    }
    // the headstock: four pegs in a line on its upper side
    neck.slab(
        &[
            q(34.0, -10.0),
            q(50.0, -20.0),
            q(94.0, -24.0),
            q(112.0, -10.0),
            q(100.0, 4.0),
            q(108.0, 18.0),
            q(92.0, 27.0),
            q(44.0, 18.0),
            q(34.0, 10.0),
        ],
        rose,
    )
    .slab(
        &[q(33.0, -11.0), q(40.0, -11.0), q(40.0, 11.0), q(33.0, 11.0)],
        [250.0, 246.0, 236.0],
    );
    for i in 0..4 {
        let x = 52.0 + 13.0 * f64::from(i);
        neck.rod(q(x, 20.0), q(x + 2.0, 36.0), 2.4 * k, SILVER)
            .metal()
            .oval(q(x + 2.0, 38.0), 6.0 * k, 5.0 * k, SILVER)
            .metal()
            .dot(q(x, 8.0 - 5.0 * f64::from(i % 2)), 4.0 * k, SILVER);
    }
    fx.tool(neck);
    // each way it passes goes off
    for r in &f.rays {
        let passed = if turn(r) <= at + 0.6 { -0.02 } else { 0.10 };
        let q = seg(age, passed, passed + 0.36);
        if r.ball.is_none() && q > 0.0 {
            fx.blast(up(f.me, 30.0), r.ang, 280.0, 0.24, rose, 0.35 + 0.65 * q, 1);
            fx.embers(
                f.on(r, 210.0, 40.0),
                r.ang + 0.6,
                age - passed,
                0.5,
                5,
                380.0,
                rose,
                60 + r.i as u64,
            );
        }
    }
}

// ---- what is thrown

/// WATER KEY: jets of water arch out of the horn all round and burst on the boards.
fn water_key(fx: &mut Fx, f: &Fan, age: f64) {
    if age > 0.98 {
        return;
    }
    let deep = mix(WATER, INK, 0.25);
    f.light(fx, 200.0, 60.0, WATER, age);
    for r in &f.rays {
        let struck = r.ball.is_some_and(|b| b < 190.0);
        let far = r.reach(236.0).max(74.0);
        let low = if struck { MID + 22.0 } else { 4.0 };
        let top = 40.0 + 0.42 * far;
        let on = |u: f64| {
            f.on(
                r,
                lerp(40.0, far, u),
                lerp(MID + 16.0, low, u) + top * bump(u) * (1.0 - 0.25 * u),
            )
        };
        // its head runs out, and once the key shuts its tail runs after
        let (head, tail) = (seg(age, -0.26, 0.0), seg(age, 0.24, 0.5));
        if head > 0.05 && tail < 0.98 {
            const N: usize = 14;
            let pts: Vec<(P3, f64)> = (0..=N)
                .map(|i| {
                    let u = i as f64 / N as f64;
                    let wob = 1.0 + 0.22 * dmath::sin(u * 16.0 - age * 46.0 + r.i as f64);
                    let ends = (6.0 * u + 0.35).min(1.0);
                    (on(lerp(tail, head, u)), (8.0 + 14.0 * u * u) * wob * ends)
                })
                .collect();
            fx.pipe(&pts, WATER, 0.34);
            // drops beside it
            for i in 0..4u64 {
                let u = lerp(tail, head, (i as f64 + 0.5) / 4.0);
                let p = on(u);
                let off = |k: u64| 34.0 * (rnd(r.i as u64 * 9 + k, i) - 0.5);
                let mut drop = Tool::new(Place::facing(
                    (p.0 + off(1), p.1 + off(2), (p.2 + 16.0 + off(3)).max(6.0)),
                    0.0,
                ));
                drop.dot((0.0, 0.0), 5.0, mix(WATER, FOAM, 0.4)).metal();
                fx.tool(drop);
            }
        }
        // the splash: a crown of drops, foam, a puddle
        let end = polar(f.me, r.ang, far);
        if age >= 0.0 {
            let u = seg(age, 0.0, 0.5);
            if !struck {
                let left = 1.0 - ei(seg(age, 0.55, 0.95));
                let wide = 26.0 + 34.0 * eo(u);
                fx.floor().disc(end, wide, deep, 0.55 * left);
                fx.floor().disc(end, 0.8 * wide, WATER, 0.6 * left);
                fx.floor().ring(end, wide * (0.4 + 0.5 * u), 3.0, FOAM, 0.8 * left);
            }
            let drops = if struck { 5 } else { 9 };
            for i in 0..drops {
                let a = f64::from(i) * dmath::TAU / f64::from(drops) + 0.3;
                let fast = 0.75 + 0.5 * rnd(r.i as u64, i as u64);
                let h = low + 330.0 * fast * age - 900.0 * age * age;
                if h < 2.0 || age > 0.5 {
                    continue;
                }
                let foot = polar(end, a, 12.0 + 150.0 * fast * age);
                let foot0 = polar(end, a, 8.0 + 110.0 * fast * age);
                let mut d = Tool::new(Place::facing(up(foot, h), 0.0));
                d.dot((0.0, 0.0), 7.5 * (1.0 - 0.6 * u), mix(WATER, FOAM, 0.3)).metal();
                fx.tool(d);
                if age < 0.2 {
                    fx.trail(&[up(foot0, low.max(4.0)), up(foot, h)], 9.0, WATER, 0.6);
                }
            }
            if !struck {
                for (k, side) in [-26.0, 0.0, 26.0].into_iter().enumerate() {
                    let at = polar(end, r.ang + QUARTER, side * (1.0 + u));
                    fx.puff(
                        up(at, 14.0 + 26.0 * u),
                        30.0,
                        FOAM,
                        seg(age, -0.04, 0.4),
                        5 + 3 * r.i as u64 + k as u64,
                    );
                }
            }
            fx.glow(up(end, 26.0), 50.0, WATER, 0.35 * (1.0 - u));
        }
    }
}

/// A spear of glass from `x0` to `x1` along `place`, `w` wide: two facets and a lit edge.
fn spear(place: Place, x0: f64, x1: f64, w: f64) -> Tool {
    let at = |u: f64| lerp(x0, x1, u);
    let mut s = Tool::new(place);
    s.slab(
        &[
            (at(0.0), 0.0),
            (at(0.22), 0.55 * w),
            (at(0.6), 0.36 * w),
            (at(1.0), 0.0),
        ],
        [226.0, 250.0, 255.0],
    )
    .slab(
        &[
            (at(0.0), 0.0),
            (at(0.16), -0.42 * w),
            (at(0.7), -0.26 * w),
            (at(1.0), 0.0),
        ],
        [84.0, 184.0, 232.0],
    )
    .slab(
        &[
            (at(0.10), 0.03 * w),
            (at(0.24), 0.30 * w),
            (at(0.42), 0.25 * w),
            (at(0.30), 0.03 * w),
        ],
        WHITE,
    )
    .flat();
    s
}

/// GLASS SHATTER: spears of glass, a shorter one either side of each, burst out all round and fly to splinters.
fn glass(fx: &mut Fx, f: &Fan, age: f64) {
    if age > 0.9 {
        return;
    }
    let ice = [120.0, 214.0, 255.0];
    let out = ei(seg(age, -0.18, 0.0) * 1.0).max(0.12 * eo(seg(age, -0.36, -0.2)));
    f.light(fx, 310.0, 90.0, ice, age);
    for r in &f.rays {
        for (j, (turn, full, w)) in [(-0.27, 128.0, 22.0), (0.27, 128.0, 22.0), (0.0, 300.0, 40.0)]
            .into_iter()
            .enumerate()
        {
            let mid = j == 2;
            if !mid && age < -0.12 {
                continue;
            }
            let ang = r.ang + turn;
            let far = if mid {
                r.reach(full)
            } else {
                r.ball.map_or(full, |b| (b + 14.0).min(full))
            };
            let far = lerp(50.0, far, out);
            let seed = (r.i * 3 + j) as u64;
            let crack = seg(age, 0.10, 0.5);
            if crack <= 0.0 {
                let long = (far - 40.0).max(26.0);
                let place = Place::along(up(polar(f.me, ang, 40.0 + long / 2.0), MID), ang);
                fx.tool(spear(place, -long / 2.0, long / 2.0, w * (0.5 + 0.5 * out)));
            } else if crack < 1.0 {
                // in pieces, each on its own way
                let n = if mid { 5 } else { 2 };
                for i in 0..n {
                    let u = (f64::from(i) + 0.5) / f64::from(n);
                    let away = 90.0 * eo(crack);
                    let aside = 70.0 * (rnd(seed, i as u64) - 0.5) * eo(crack);
                    let at = polar(polar(f.me, ang, lerp(48.0, far, u) + away * u), ang + QUARTER, aside);
                    let h = MID + 90.0 * crack * (0.4 + rnd(seed, 9 + i as u64)) - 170.0 * crack * crack;
                    let size = (1.0 - ei(crack)) * w;
                    if h > 2.0 && size > 3.0 {
                        let place = Place::along(up(at, h), ang + 5.0 * crack * (rnd(seed, 20 + i as u64) - 0.5));
                        fx.tool(spear(place, -0.8 * size, 0.9 * size, size));
                    }
                }
            }
            if mid {
                let at = f.on(r, far, MID);
                fx.chips(
                    at,
                    Some(ang),
                    age - 0.08,
                    0.8,
                    6,
                    330.0,
                    [170.0, 232.0, 255.0],
                    80 + seed,
                );
                fx.glow(at, 46.0, ice, 0.5 * (1.0 - seg(age, 0.0, 0.3)) * out);
                if r.ball.is_none() && (0.0..0.3).contains(&age) {
                    sparkle(fx, at, 34.0 * bump(0.35 + 0.65 * seg(age, 0.0, 0.3)), 0.3, ice);
                }
            }
        }
    }
}

/// A four-pointed star of light at `at`, `r` out, turned by `roll`.
fn sparkle(fx: &mut Fx, at: P3, r: f64, roll: f64, col: V3) {
    if r < 3.0 {
        return;
    }
    let star = |k: f64| -> Vec<(f64, f64)> {
        (0..8)
            .map(|i| {
                polar(
                    (0.0, 0.0),
                    f64::from(i) * dmath::TAU / 8.0,
                    if i % 2 == 0 { r * k } else { 0.2 * r * k },
                )
            })
            .collect()
    };
    let mut s = Tool::new(Place::facing(at, roll));
    s.slab(&star(1.0), mix(col, WHITE, 0.45))
        .flat()
        .slab(&star(0.66), WHITE)
        .flat();
    fx.tool(s);
    fx.glow(at, 1.6 * r, col, 0.5);
}

/// FEATHER SHOWER: long feathers whip open all round it like a peacock's fan, and down drifts after them.
fn feather_shower(fx: &mut Fx, f: &Fan, age: f64) {
    let open = eo(seg(age, -0.3, 0.0));
    let shut = ei(seg(age, 0.42, 0.75));
    let light = [252.0, 252.0, 255.0];
    f.light(fx, 250.0, 90.0, f.col, age);
    for r in &f.rays {
        // from folded together behind it to its own way, and a little past
        let ang = f.main + (r.ang - f.main) * (open + 0.05 * bump(seg(age, 0.0, 0.28)));
        let long = (r.reach(236.0) - 34.0) * (0.35 + 0.65 * open) * (1.0 - shut);
        if age > -0.3 && long > 14.0 {
            let c = polar((0.0, 0.0), ang, 1.0);
            let rise = 0.10 + 0.6 * (1.0 - open);
            let place = Place::axis(up(polar(f.me, ang, 34.0), MID + 6.0), (c.0, c.1, rise));
            let place = Place {
                at: place.point((long / 2.0, 0.0)),
                ..place
            };
            fx.tool(plume(place, long, light, mix([176.0, 196.0, 240.0], f.col, 0.2)));
        }
        if age >= 0.0 {
            // the wind of it
            if r.ball.is_none() {
                fx.streaks(
                    f.on(r, 250.0 + 120.0 * eo(seg(age, 0.0, 0.3)), 50.0),
                    r.ang,
                    90.0,
                    26.0,
                    light,
                    1.0 - seg(age, 0.0, 0.3),
                );
            }
            for k in 0..2u64 {
                let seed = r.i as u64 * 2 + k;
                let u = seg(age, 0.02 * k as f64, 0.98);
                let far = 110.0 + 90.0 * k as f64 + 70.0 * eo(2.0 * u);
                let sway = 22.0 * dmath::sin(6.0 * age + seed as f64);
                let at = polar(polar(f.me, r.ang + 0.36 * (k as f64 - 0.5), far), r.ang + QUARTER, sway);
                let h = 50.0 + 100.0 * eo(2.5 * u) - 120.0 * u;
                feather(
                    fx,
                    up(at, h.max(5.0)),
                    0.5 * dmath::sin(5.0 * age + seed as f64),
                    0.8 * eo(8.0 * u) * (1.0 - ei(u)),
                    light,
                );
            }
        }
    }
}

/// A long feather `long` along `place`, its quill at the left: two vanes, split here and there.
fn plume(place: Place, long: f64, col: V3, deep: V3) -> Tool {
    let w = 0.115 * long + 8.0;
    let x = |u: f64| (u - 0.5) * long;
    // (it bends up toward its tip)
    let bend = |u: f64| 0.17 * long * u * u;
    let wide = |u: f64| w * dmath::pow(bump(0.06 + 0.86 * u), 0.55);
    let vane = |side: f64, k: f64| -> Vec<(f64, f64)> {
        let mut pts = vec![(x(0.16), bend(0.16))];
        for i in 0..=8 {
            let u = 0.2 + 0.1 * f64::from(i);
            pts.push((x(u), bend(u) + side * k * wide(u)));
            if i == 3 || i == 6 {
                // a split
                pts.push((x(u + 0.012), bend(u) + side * 0.45 * k * wide(u)));
                pts.push((x(u + 0.05), bend(u) + side * k * wide(u + 0.05)));
            }
        }
        pts.push((x(1.04), bend(1.0) + side * 0.1 * w));
        pts.push((x(0.98), bend(0.98)));
        pts
    };
    let mut p = Tool::new(place);
    p.slab(&vane(1.0, 1.0), col)
        .slab(&vane(-1.0, 0.86), mix(col, deep, 0.42))
        .slab(&vane(1.0, 0.5), mix(col, WHITE, 0.5))
        .flat();
    for i in 0..7 {
        // its barbs
        let u = 0.28 + 0.09 * f64::from(i);
        for side in [-0.7, 0.8] {
            p.rod(
                (x(u), bend(u)),
                (x(u + 0.09), bend(u + 0.09) + side * wide(u)),
                0.9,
                mix(col, deep, 0.75),
            )
            .flat();
        }
    }
    let quill: Vec<(f64, f64)> = (0..6).map(|i| f64::from(i) / 5.0).map(|u| (x(u), bend(u))).collect();
    p.taper(&quill, 4.2, 1.6, [236.0, 184.0, 92.0]);
    p
}

/// SAWTOOTH: cables of light with a saw's teeth whip out all round, catch hold and snap back with whom they caught.
fn sawtooth(fx: &mut Fx, f: &Fan, age: f64) {
    if age > 0.75 {
        return;
    }
    let (pink, blue) = ([255.0, 58.0, 168.0], [58.0, 208.0, 255.0]);
    let out = ei(seg(age, -0.2, 0.0));
    let thin = 1.0 - ei(seg(age, 0.3, 0.7));
    f.light(fx, 270.0, 110.0, pink, age);
    if out < 0.05 || thin < 0.04 {
        return;
    }
    for r in &f.rays {
        // (the ones that catch nobody snap back by themselves)
        let back = if r.ball.is_some() {
            0.0
        } else {
            0.72 * eo(seg(age, 0.06, 0.36))
        };
        let far = lerp(48.0, r.reach(250.0) * (1.0 - back), out);
        let long = far - 40.0;
        if long < 8.0 {
            continue;
        }
        let col = if r.i % 2 == 0 { pink } else { blue };
        let place = Place::along(f.on(r, 40.0 + long / 2.0, MID), r.ang);
        let x = |d: f64| d - long / 2.0;
        // teeth 36 long: up in a slope, down at once
        const TOOTH: f64 = 36.0;
        let run = ((age + 0.4) * if age < 0.04 { 260.0 } else { -260.0 }).rem_euclid(TOOTH);
        let teeth = |high: f64, foot: f64| -> Vec<(f64, f64)> {
            let mut pts = vec![(x(0.0), foot)];
            let rise = |d: f64| ((d - run) / TOOTH).rem_euclid(1.0);
            pts.push((x(0.0), high * rise(0.0)));
            let mut d = run;
            while d < long {
                if d > 0.0 {
                    pts.push((x(d), high));
                    pts.push((x(d), 0.0));
                }
                d += TOOTH;
            }
            pts.push((x(long), high * rise(long)));
            pts.push((x(long), foot));
            pts
        };
        let mut saw = Tool::new(place);
        saw.slab(&teeth(34.0 * thin, -15.0 * thin), col)
            .flat()
            .slab(&teeth(21.0 * thin, -9.0 * thin), mix(col, WHITE, 0.5))
            .flat()
            .slab(
                &[
                    (x(0.0), -7.0 * thin),
                    (x(long), -7.0 * thin),
                    (x(long), 0.0),
                    (x(0.0), 0.0),
                ],
                WHITE,
            )
            .flat();
        fx.tool(saw);
        for i in 0..4 {
            let d = lerp(60.0, far, f64::from(i) / 3.0);
            fx.glow(f.on(r, d, MID), 44.0, col, 0.42 * thin);
        }
        if r.ball.is_none() {
            fx.embers(f.on(r, far, MID), r.ang, age, 0.5, 7, 420.0, col, 30 + r.i as u64);
            if age < 0.2 {
                sparkle(
                    fx,
                    f.on(r, far, MID + 6.0),
                    34.0 * (1.0 - 3.0 * age.max(0.0)) * out,
                    8.0 * age,
                    col,
                );
            }
        }
    }
}

/// FINGERPICK: five plectrums, one off each finger, spin out down their strings at whoever is nearest, friend or foe.
fn fingerpick(fx: &mut Fx, f: &Fan, age: f64) {
    if age > 0.8 {
        return;
    }
    let shell = [
        [240.0, 96.0, 36.0],
        [250.0, 186.0, 50.0],
        [226.0, 62.0, 74.0],
        [250.0, 186.0, 50.0],
        [240.0, 96.0, 36.0],
    ];
    f.light(fx, 260.0, 80.0, [255.0, 180.0, 90.0], age);
    let left = 1.0 - ei(seg(age, 0.5, 0.78));
    for r in &f.rays {
        // out at the strike, then up off it and over
        let end = r.reach(214.0);
        let far = |a: f64| lerp(46.0, end, eo(seg(a, -0.26, 0.0))) + 90.0 * eo(seg(a, 0.0, 0.7));
        let high = |a: f64| MID + 8.0 + 130.0 * bump(0.62 * seg(a, 0.0, 0.7));
        if age < -0.26 {
            continue;
        }
        // the string it comes off
        let tip = f.on(r, end * eo(seg(age, -0.26, 0.0)), 30.0);
        let a = polar((0.0, 0.0), r.ang + QUARTER, 16.0);
        if left > 0.05 && dist((tip.0, tip.1), f.me) > 52.0 {
            twang(
                fx,
                (f.on(r, 38.0, 34.0), tip),
                (a.0, a.1, 12.0),
                (0.0, age),
                2.4 * left + 0.4,
                [255.0, 232.0, 180.0],
            );
        }
        let path: Vec<P3> = (0..7)
            .rev()
            .map(|i| (age - 0.018 * f64::from(i)).max(-0.26))
            .map(|a| f.on(r, far(a), high(a)))
            .collect();
        fx.trail(&path, 44.0 * left, shell[r.i], 0.6);
        let size = 1.75 * left * eo(seg(age, -0.26, -0.12));
        // (as the strike lands it points the way it goes)
        let points = dmath::atan2(dmath::sin(r.ang) * 0.75, dmath::cos(r.ang)) - QUARTER;
        let spin = if age < 0.0 { 40.0 * age } else { 12.0 * age };
        let mut pick = Tool::new(Place::facing(f.on(r, far(age), high(age)), points + spin));
        let shape = [
            (-19.0, 12.0),
            (-11.0, 19.0),
            (11.0, 19.0),
            (19.0, 12.0),
            (16.0, 1.0),
            (4.0, -21.0),
            (-4.0, -21.0),
            (-16.0, 1.0),
        ];
        let at = |k: f64, up: f64| shape.map(|(x, y)| (x * k * size, (y * k + up) * size));
        pick.slab(&at(1.0, 0.0), shell[r.i])
            .slab(&at(0.66, 1.0), mix(shell[r.i], WHITE, 0.3))
            .slab(
                &[(-9.0, 12.0), (-3.0, 13.0), (-8.0, 2.0), (-12.0, 4.0)].map(|(x, y)| (x * size, y * size)),
                WHITE,
            )
            .flat();
        fx.tool(pick);
        fx.glow(f.on(r, far(age), high(age)), 40.0, shell[r.i], 0.3 * left);
    }
}

// ---- rows of keys and bars

/// A box on the boards: its four corners in turn, from height `h.0` to `h.1`, its top in `col`, its sides in `side`.
fn slab_box(corners: [(f64, f64); 4], h: (f64, f64), col: V3, side: V3) -> Vec<Part> {
    let part = |pts: Vec<P3>, col: V3| Part {
        form: Form::Poly(pts),
        col,
        finish: Finish::Plain,
    };
    let mid = along(corners[0], corners[2], 0.5);
    let mut out = Vec::new();
    for i in 0..4 {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        // (the sides toward the camera)
        if (a.1 + b.1) / 2.0 > mid.1 + 1.0 {
            out.push(part(vec![up(a, h.1), up(b, h.1), up(b, h.0), up(a, h.0)], side));
        }
    }
    out.push(part(corners.map(|p| up(p, h.1)).to_vec(), col));
    out
}

/// The corners of a piece of a row down the way `ang` from `me`: `d` out in its middle, `long` along the way, from `a` to
/// `b` across it.
fn piece(me: (f64, f64), ang: f64, d: f64, long: f64, (a, b): (f64, f64)) -> [(f64, f64); 4] {
    let at = |d: f64, side: f64| polar(polar(me, ang, d), ang + QUARTER, side);
    let h = long / 2.0;
    [at(d - h, a), at(d + h, a), at(d + h, b), at(d - h, b)]
}

/// Whether someone other than the mover stands on the row at `at`.
fn taken(fx: &Fx, f: &Fan, at: (f64, f64), room: f64) -> bool {
    fx.clear.iter().any(|b| dist(b.0, f.me) > 20.0 && dist(b.0, at) < room)
}

/// GLISSANDO: three rows of piano keys side by side shoot up out of the boards, 4 squares far, a ripple running down them.
fn glissando(fx: &mut Fx, f: &Fan, age: f64) {
    const KEY: f64 = 34.0;
    const KEYS: usize = 11;
    let wide = 0.36
        * f.rays
            .windows(2)
            .map(|r| dist(r[0].foot, r[1].foot))
            .fold(Geo::SQ, f64::min);
    if age > 0.98 {
        return;
    }
    let out = 1.15 * seg(age, -0.3, 0.0);
    let gone = 1.1 * seg(age, 0.6, 0.95);
    let (ivory, front) = ([250.0, 247.0, 240.0], [150.0, 142.0, 170.0]);
    f.light(fx, 440.0, 110.0, f.col, age);
    for r in &f.rays {
        for j in 0..KEYS {
            let d = 70.0 + KEY * j as f64;
            let v = j as f64 / KEYS as f64;
            let at = polar(r.foot, r.ang, d);
            let come = seg(out - v, 0.0, 0.18);
            if come <= 0.0 || gone > v + 0.1 || taken(fx, f, at, 62.0) || !fx.over_boards(at) {
                continue;
            }
            // it drops into its place, and the ripple lifts it once more after the strike
            let ripple = bump(seg(age - 0.22 * v, 0.02, 0.2));
            let h = 13.0 + 52.0 * (1.0 - come) + 26.0 * ripple;
            // (the keys on the camera's side of a sideways run show their fronts)
            let lit = if ripple > 0.45 { mix(ivory, f.col, 0.5) } else { ivory };
            let mut parts = slab_box(
                piece(r.foot, r.ang, d, KEY - 2.0, (-wide, wide)),
                (h - 13.0, h),
                lit,
                front,
            );
            if ![2, 6].contains(&(j % 7)) {
                // the black one between it and the next, at the far side
                let far = if dmath::cos(r.ang) >= -0.1 {
                    (-wide, 0.2 * wide)
                } else {
                    (-0.2 * wide, wide)
                };
                let next = d + KEY / 2.0;
                if j + 1 < KEYS {
                    let black = slab_box(
                        piece(r.foot, r.ang, next, 17.0, far),
                        (h, h + 10.0),
                        [44.0, 40.0, 58.0],
                        [20.0, 16.0, 28.0],
                    );
                    parts.extend(black);
                }
            }
            // (each before the next one farther from the camera)
            fx.air(up(at, h), What::Body(parts));
        }
        let q = seg(age, 0.0, 0.7);
        if age >= 0.0 && r.i % 2 == 0 {
            let size = 46.0 * eo(seg(age, 0.0, 0.08)) * (1.0 - ei(q));
            let far = 330.0;
            if size > 5.0 {
                fx.note(
                    f.on(r, far + 70.0 * eo(q), 70.0 + 60.0 * q),
                    size,
                    vivid(f.col),
                    0.2 * dmath::cos(9.0 * age),
                );
            }
        }
        if age < 0.1 && r.ball.is_none() {
            let end = f.on(r, 70.0 + 340.0 * out.min(1.0), 20.0);
            fx.glow(end, 50.0, f.col, 0.6 * out.min(1.0));
        }
    }
}

/// 88 KEYS: every square of the stage is a key. The white ones jump up at the big beat and the black ones half a beat later,
/// under whoever stands on them.
fn keyboard(fx: &mut Fx, scene: &Scene, p: &Play, t: f64) {
    /// How thick a key lies on the boards.
    const LIES: f64 = 9.0;
    let (first, last) = (p.t_one, p.t_one + 0.5 * p.beat);
    let Some(s) = p.strikes.first() else { return };
    // (it comes no sooner than the mover is on its square)
    let ready = s.ready.clamp(first - 0.52, first - 0.1);
    let pace = (first - ready) / 0.52;
    if !(ready..last + 0.75).contains(&t) {
        return;
    }
    let me = scene.at(s.from);
    let col = own(scene, p.who);
    let far = scene.geo.side().max(scene.geo.depth());
    let (ivory, front) = ([236.0, 230.0, 216.0], [150.0, 142.0, 170.0]);
    let (ebony, side) = ([44.0, 40.0, 58.0], [20.0, 16.0, 28.0]);
    // everyone's place, and how high over the boards the lowest of the ball is: no key comes up into it
    let under: Vec<((f64, f64), f64)> = (0..scene.colors.len())
        .filter_map(|f| scene.fighters.ball3(f, t))
        .map(|(q, r)| ((q.0, q.1), (q.2 - r - 2.0).max(0.0)))
        .collect();
    for (i, (c, r)) in (0u64..).zip(scene.geo.squares()) {
        let white = (c + r) % 2 == 0;
        let (x, y, w, d) = scene.geo.sq_rect(f64::from(c), f64::from(r), 2.0);
        let at = (x + w / 2.0, y + d / 2.0);
        // the keyboard spreads out from the mover, and sinks back as it came
        let way = 0.2 * (dist(me, at) / far).min(1.0);
        let lies = eo(seg(t, ready + way * pace, ready + (way + 0.22) * pace))
            * (1.0 - ei(seg(t, last + 0.36 + way, last + 0.54 + way)));
        if lies <= 0.02 {
            continue;
        }
        let age = t - if white { first } else { last };
        let leap = dmath::pow(seg(age, -0.11, 0.0), 1.6) * (1.0 - bump(0.5 * seg(age, 0.05, 0.27)));
        let edge = |x: f64, y: f64, w: f64, d: f64| [(x, y), (x + w, y), (x + w, y + d), (x, y + d)];
        fx.floor().poly(
            &edge(x, y, w, d),
            if white { mix(ivory, front, 0.35) } else { side },
            0.8 * lies,
        );
        if age > -0.1 {
            // its light comes out from under it
            fx.light().poly(&edge(x, y, w, d), col, 0.45 * leap);
        }
        let free = (under.iter())
            .filter(|u| (u.0.0 - at.0).abs() < 0.5 * w + 24.0 && (u.0.1 - at.1).abs() < 0.5 * d + 16.0)
            .fold(f64::MAX, |h, u| h.min(u.1));
        // (nor so high before a ball that it hides it)
        let most = room(fx, (at.0, y + 26.0), f64::MAX).min(free);
        if white {
            // two keys side by side, one a hair after the other
            let half = w / 2.0 - 1.0;
            for (k, x) in [x, x + half + 2.0].into_iter().enumerate() {
                let tall = if (i as usize + k).is_multiple_of(2) { 68.0 } else { 58.0 };
                let h = (LIES * lies + tall * leap).min(most);
                if h > 1.0 {
                    fx.air(
                        (x + half / 2.0, at.1, h),
                        What::Body(slab_box(
                            edge(x, y, half, d),
                            (0.0, h),
                            mix(ivory, WHITE, 0.25 * leap),
                            front,
                        )),
                    );
                }
            }
        } else {
            // (narrower than its square, a gleam along its top)
            let h = ((LIES + 5.0) * lies + 84.0 * leap).min(most);
            if h > 1.0 {
                let mut parts = slab_box(edge(x + 13.0, y, w - 26.0, d - 6.0), (0.0, h), ebony, side);
                parts.extend(slab_box(
                    edge(x + 21.0, y + 7.0, 7.0, d - 24.0),
                    (h, h),
                    mix([118.0, 112.0, 150.0], WHITE, 0.5 * leap),
                    side,
                ));
                fx.air((at.0, at.1, h), What::Body(parts));
            }
        }
        // dust from under some of them, and notes off others
        if age >= 0.0 && rnd(91, i) < 0.3 {
            fx.puff(
                up((at.0, y + d), 10.0),
                26.0,
                [214.0, 206.0, 226.0],
                seg(age, 0.0, 0.5),
                700 + i,
            );
        }
        if (0.0..0.62).contains(&age) && rnd(92, i) < 0.26 && free > 1e3 {
            let u = seg(age, 0.0, 0.62);
            fx.note(
                up(at, 84.0 + 110.0 * eo(u)),
                34.0 * eo(seg(age, 0.0, 0.08)) * (1.0 - u * u),
                if white { vivid(col) } else { WHITE },
                0.3 * dmath::sin(9.0 * age + i as f64),
            );
        }
    }
    for at in [first, last] {
        fx.shock(me, 190.0, seg(t, at, at + 0.4), scene.ring(p.who));
        fx.flash(up(me, 90.0), mix(col, WHITE, 0.4), 1.3, 260.0, t - at);
    }
}

/// FIVE OCTAVES: five rows of marimba bars light up outward, one after the other, under mallets that fly down them.
fn octaves(fx: &mut Fx, f: &Fan, age: f64) {
    const N: usize = 7;
    if age > 0.95 {
        return;
    }
    let (rose, dark) = ([190.0, 78.0, 46.0], [98.0, 36.0, 34.0]);
    let glow = [255.0, 200.0, 70.0];
    let out = 1.3 * seg(age, -0.4, -0.16);
    let gone = 1.1 * seg(age, 0.6, 0.92);
    // where along the row the mallets are
    let play = seg(age, -0.26, 0.0);
    f.light(fx, 280.0, 100.0, glow, age);
    for r in &f.rays {
        for j in 0..N {
            let v = j as f64 / N as f64;
            // (closer together or farther apart, so the row ends at whom it strikes)
            let d = 66.0 + ((r.reach(234.0) - 30.0) / (N as f64 - 1.0)).clamp(28.0, 60.0) * j as f64;
            let at = polar(f.me, r.ang, d);
            let come = seg(out - v, 0.0, 0.3);
            if come <= 0.0 || gone > v + 0.1 || taken(fx, f, at, 64.0) || !fx.over_boards(at) {
                continue;
            }
            let wide = lerp(46.0, 24.0, v);
            let since = play - v;
            let lit = if since < 0.0 {
                0.0
            } else {
                1.0 - seg(age - 0.10 * v, 0.06, 0.4)
            };
            let h = 20.0 + 40.0 * (1.0 - come) - 6.0 * bump(3.0 * since.max(0.0));
            let c = mix(rose, glow, 0.9 * lit);
            let mut parts = slab_box(
                piece(f.me, r.ang, d, 21.0, (-wide, wide)),
                (h - 9.0, h),
                c,
                mix(dark, glow, 0.45 * lit),
            );
            for s in [-0.62, 0.62] {
                // the cord's holes
                let p = polar(at, r.ang + QUARTER, s * wide);
                parts.push(Part {
                    form: Form::Dot(up(p, h + 0.5), 2.4),
                    col: [255.0, 240.0, 214.0],
                    finish: Finish::Flat,
                });
            }
            fx.air(up(at, h), What::Body(parts));
            if lit > 0.3 {
                fx.glow(up(at, h + 6.0), 40.0, glow, 0.30 * lit);
            }
        }
        // the mallet: bounces down the row, strikes its end on the one, flies off
        if age < -0.3 {
            continue;
        }
        let end = r.reach(234.0);
        let after = seg(age, 0.0, 0.6);
        let d = lerp(60.0, end, play) + 80.0 * after;
        let hop = if age < 0.0 {
            34.0 * bump((play * 3.0) % 1.0) * (1.0 - 0.4 * play)
        } else {
            110.0 * bump(0.6 * after)
        };
        let head = f.on(
            r,
            d,
            if r.ball.is_some() && age < 0.1 {
                MID + 14.0
            } else {
                38.0
            } + hop,
        );
        let k = 1.0 - ei(seg(age, 0.4, 0.62));
        if k > 0.1 {
            // its stick leans back and up toward the mover, and turns over as it flies off
            let lean = 0.95 + 5.0 * after;
            let c = polar((0.0, 0.0), r.ang, dmath::cos(lean));
            let mut m = Tool::new(Place::axis(head, (-c.0, -c.1, dmath::sin(lean))));
            m.rod((0.0, 0.0), (104.0 * k, 0.0), 3.6, [244.0, 206.0, 140.0])
                .dot((0.0, 0.0), 19.0 * k, [226.0, 52.0, 84.0])
                .rod((-9.0 * k, -9.0 * k), (9.0 * k, 9.0 * k), 1.4, [255.0, 150.0, 160.0]);
            fx.tool(m);
        }
        if age >= 0.0 && r.ball.is_none() {
            let foot = polar(f.me, r.ang, end);
            fx.shock(foot, 60.0, seg(age, 0.0, 0.35), glow);
            fx.star(up(foot, 40.0), 34.0, glow, age, 8 + r.i as u64);
        }
    }
}

// ---- light

/// PRESS BOX: press cameras swing up all round the mover, each toward its way, and their bulbs go off together.
fn press_box(fx: &mut Fx, f: &Fan, age: f64) {
    if age > 0.9 {
        return;
    }
    let rise = eo(seg(age, -0.38, -0.12));
    let drop = ei(seg(age, 0.55, 0.85));
    let burst = if age < 0.0 { 0.0 } else { 1.0 - ei(seg(age, 0.06, 0.34)) };
    let warm = [255.0, 236.0, 190.0];
    f.light(fx, 340.0, 210.0 * burst.max(0.2), warm, age);
    let k = rise * (1.0 - drop);
    if k < 0.06 {
        return;
    }
    for r in &f.rays {
        let near = r.ball.is_some_and(|b| b < 90.0);
        let kick = 12.0 * bump(seg(age, 0.0, 0.2));
        if near {
            // (no room for one before a ball: the light of the others is on it)
            continue;
        }
        let at = f.on(r, 104.0 * rise - kick, MID * rise);
        // the cone of its light: hard at the edge, white in the middle
        if burst > 0.0 {
            let far = r.reach(320.0).max(90.0);
            let bulb = (at.0 + 20.0, at.1 - 22.0, at.2 + 22.0);
            let end = |side: f64, h: f64| up(polar(polar(f.me, r.ang, far), r.ang + QUARTER, side), h);
            let w = 0.27 * far;
            let cone = |k: f64| {
                vec![
                    bulb,
                    end(-w * k, 4.0 + 44.0 * (1.0 - k)),
                    end(0.0, 2.0),
                    end(w * k, 4.0 + 44.0 * (1.0 - k)),
                ]
            };
            fx.panes(
                f.on(r, 0.55 * far, 4.0),
                Panes {
                    edge: if burst > 0.6 { cone(1.0) } else { Vec::new() },
                    panes: vec![(cone(1.0), warm, 0.62 * burst), (cone(0.62), WHITE, 0.75 * burst)],
                    glint: 0.0,
                },
            );
            if r.ball.is_none() {
                sparkle(fx, f.on(r, far, 34.0), 62.0 * burst, 0.2 * r.i as f64, warm);
            }
            sparkle(fx, bulb, 34.0 * burst, 0.4, warm);
        }
        fx.tool(camera(at, r.ang, 0.95 * k, burst, f.col));
    }
}

/// A press camera at `at` pointing at `ang`: a dark box, its bellows and lens on the side it looks to, a dish with a bulb.
fn camera(at: P3, ang: f64, k: f64, burst: f64, col: V3) -> Tool {
    let (dx, dy) = (dmath::cos(ang), -dmath::sin(ang) * 0.75);
    let q = |x: f64, y: f64| (x * k, y * k);
    let (body, trim) = ([66.0, 60.0, 84.0], [214.0, 220.0, 236.0]);
    let mut c = Tool::new(Place::facing(at, 0.0));
    let lens = |c: &mut Tool| {
        for (d, r, tone) in [
            (12.0, 13.0, [40.0, 34.0, 52.0]),
            (20.0, 14.0, trim),
            (24.0, 10.5, [30.0, 26.0, 44.0]),
        ] {
            c.oval(q(dx * d, dy * d - 2.0), r * k, r * k, tone);
        }
        c.oval(q(dx * 25.0, dy * 25.0 - 2.0), 6.5 * k, 6.5 * k, mix(col, WHITE, 0.3))
            .dot(q(dx * 25.0 - 2.5, dy * 25.0 + 1.0), 2.4 * k, WHITE);
    };
    let away = dy > 0.3;
    if away {
        lens(&mut c);
    }
    c.slab(&[q(-25.0, -18.0), q(25.0, -18.0), q(25.0, 15.0), q(-25.0, 15.0)], body)
        .slab(&[q(-25.0, 5.0), q(25.0, 5.0), q(25.0, 10.0), q(-25.0, 10.0)], col)
        .slab(&[q(-12.0, 15.0), q(8.0, 15.0), q(5.0, 23.0), q(-9.0, 23.0)], body);
    if !away {
        lens(&mut c);
    }
    // the dish on its arm
    c.rod(q(21.0, 0.0), q(21.0, 26.0), 3.0 * k, trim)
        .metal()
        .oval(q(21.0, 34.0), 17.0 * k, 17.0 * k, trim)
        .metal()
        .oval(
            q(21.0, 34.0),
            12.0 * k,
            12.0 * k,
            mix([150.0, 156.0, 180.0], WHITE, burst),
        )
        .dot(q(21.0, 34.0), 6.0 * k, mix([255.0, 224.0, 150.0], WHITE, burst))
        .hot();
    c
}

#[cfg(test)]
mod tests {
    use super::super::arts::{ARTS, Form as Special};
    use super::super::fixtures::few;
    use super::super::powers::Powers;
    use super::super::sheet::Sheet;
    use super::*;
    use bf_dive::kit::{Slot, kit};

    /// Every big fan of the fixtures' plays drawn as `name`, `age` after its first strike, or after its last one: its play and
    /// what it drew.
    fn drawn(name: &str, age: f64, last: bool) -> Vec<(Play, Vec<super::super::air::Air>)> {
        let mut all = Vec::new();
        for st in few() {
            let (geo, fs) = (&st.geo, &st.fighters);
            let pw = Powers::new(&st.cues, geo, &st.places);
            let cols = vec![[200.0, 90.0, 40.0]; st.m.fighters.len()];
            let scene = Scene {
                geo,
                fighters: fs,
                colors: &cols,
                rings: &cols,
            };
            for p in pw.plays() {
                if p.special.is_none_or(|sp| sp.form != Special::BigFan) {
                    continue;
                }
                let (s, mut sheet) = (
                    if last { p.strikes.last() } else { p.strikes.first() },
                    Sheet::black(geo),
                );
                let t = s.expect("a strike").t + age;
                let clear = (0..st.m.fighters.len()).filter_map(|f| fs.ball(f, t)).collect();
                let mut fx = Fx::new(&mut sheet, geo, clear);
                big_fan(&mut fx, &scene, p, name, t);
                all.push((p.clone(), fx.done().air));
            }
        }
        assert!(!all.is_empty(), "a big fan in the fixtures");
        all
    }

    /// Each of the fifteen has a drawing of its own, solid as it strikes, and gone a second later.
    #[test]
    fn every_big_fan_is_a_thing_of_its_own() {
        let all = ARTS.iter().flat_map(|a| Slot::ALL.map(|slot| (a, slot)));
        let names: Vec<&str> = all
            .filter(|(a, slot)| a.form(*slot) == Some(Special::BigFan))
            .map(|(a, slot)| kit(a.key).expect("its kit").mv(slot).name)
            .collect();
        assert_eq!(names.len(), 15);
        let mut seen: Vec<(&str, Vec<super::super::air::Air>)> = Vec::new();
        for name in names {
            let shapes = drawn(name, 0.0, false).swap_remove(0).1;
            let solid = |a: &&super::super::air::Air| matches!(a.what, What::Body(_) | What::Pipe(..) | What::Skin(..));
            assert!(
                shapes.iter().any(|a| solid(&a)),
                "{name} has something solid at its strike"
            );
            let same = seen.iter().find(|s| s.1 == shapes).map(|s| s.0);
            assert!(same.is_none(), "{name} is drawn as {same:?}");
            seen.push((name, shapes));
            assert!(drawn(name, 1.1, true).iter().all(|d| d.1.is_empty()), "{name} is gone");
        }
    }

    /// 88 KEYS: the white squares are up at the big beat and the black ones half a beat later, and no key comes up into a
    /// ball.
    #[test]
    fn the_white_keys_jump_first() {
        let mut seen = 0;
        for st in few() {
            let pw = Powers::new(&st.cues, &st.geo, &st.places);
            let cols = vec![[200.0, 90.0, 40.0]; st.m.fighters.len()];
            let scene = Scene {
                geo: &st.geo,
                fighters: &st.fighters,
                colors: &cols,
                rings: &cols,
            };
            for p in (pw.plays().iter()).filter(|p| p.special.is_some_and(|sp| sp.name == "88 KEYS")) {
                for (off, white) in [(0.0, true), (0.5, false)] {
                    let t = p.t_one + off * p.beat;
                    let balls = (0..cols.len())
                        .filter_map(|f| st.fighters.ball3(f, t))
                        .collect::<Vec<_>>();
                    let mut sheet = Sheet::black(&st.geo);
                    let mut fx = Fx::new(
                        &mut sheet,
                        &st.geo,
                        balls.iter().map(|b| ((b.0.0, b.0.1), b.1)).collect(),
                    );
                    big_fan(&mut fx, &scene, p, "88 KEYS", t);
                    let keys = fx.done().air.into_iter().filter(|a| matches!(a.what, What::Body(_)));
                    let mut most = [0.0f64; 2];
                    for a in keys.filter(|a| st.geo.holds((a.at.0, a.at.1)) && a.at.2 < 100.0) {
                        let (c, r) = ((a.at.0 - st.geo.x0) / Geo::SQ, (a.at.1 - st.geo.y0) / Geo::SQ);
                        let i = usize::from((c as i32 + r as i32) % 2 != 0);
                        most[i] = most[i].max(a.at.2);
                        for &((x, y, z), r) in &balls {
                            let on = (x - a.at.0).abs() < 24.0 && (y - a.at.1).abs() < 24.0;
                            assert!(!on || a.at.2 <= z - r, "a key in a ball at {t:.2}");
                        }
                    }
                    let (up, down) = if white { (most[0], most[1]) } else { (most[1], most[0]) };
                    assert!(up > 50.0 && down < 30.0, "white {white}: up {up:.0}, down {down:.0}");
                    seen += 1;
                }
            }
        }
        assert!(seen >= 4, "{seen}");
    }

    /// NOT A TUBA has five bells out as it strikes, each toward its own way.
    #[test]
    fn not_a_tuba_has_five_bells() {
        for (p, shapes) in drawn("NOT A TUBA", 0.0, false) {
            let bells = shapes.iter().filter(|a| matches!(a.what, What::Skin(..)));
            assert_eq!(bells.count(), 5, "{:?}", p.strikes[0]);
        }
    }
}
