//! The big fans, each the thing its name says: NOT A TUBA's five euphonium bells, PIZZICATO's five plucked strings, SEVEN
//! LEVERS swinging down like oars, PLUCK's strings from a golden harp, HORN FLASH's sousaphone bells, WATER KEY's jets,
//! GLASS SHATTER's spears, FEATHER SHOWER's feathers, SAWTOOTH's toothed beams, GLISSANDO's keyboards, FIVE OCTAVES' bars
//! under flying mallets, FINGERPICK's plectrums, HEADSTOCK SWING's neck and PRESS BOX's cameras. A big fan pushes the
//! first one it meets in five ways, a half circle, at once ([`Fan`]); on a way that strikes someone the thing ends at
//! that ball and follows it as it goes. Written with [`super::fx`]; what the pushes show themselves is in
//! [`super::push`].

use std::sync::Arc;

use bf_core::dmath;

use super::air::{Band, Finish, Form, P3, Panes, Part, What};
use super::cue::{Sq, Ways as _};
use super::feats::feather;
use super::fx::{Fx, MID, Place, Tool, WHITE, along, bump, dist, ei, eo, lerp, polar, seg, up};
use super::pen::{INK, mix};
use super::powers::{Play, Scene, Strike, fan_main};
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

/// One of the five ways of a big fan.
#[derive(Clone, Copy, Debug)]
struct Ray {
    /// Its number, 0 to 4 round the half circle.
    i: usize,
    /// Its angle over the floor.
    ang: f64,
    /// How far from the mover the one it strikes has its near side now, if one stands there.
    ball: Option<f64>,
}

impl Ray {
    /// How far a thing `full` long reaches: to the ball it strikes, at least a ball's rim past the mover's own.
    fn reach(&self, full: f64) -> f64 {
        self.ball.map_or(full, |b| b.clamp(62.0, full))
    }
}

/// A big fan's strike: who strikes, from where, down which five ways, in what colour.
struct Fan {
    me: (f64, f64),
    rays: [Ray; 5],
    /// The special's colour, the mover's own.
    col: V3,
    /// The mover's ring colour.
    ring: V3,
}

impl Fan {
    fn new(scene: &Scene, p: &Play, s: &Strike, t: f64) -> Fan {
        let me = scene.at(s.from);
        let main = fan_main(p, s);
        let ways = [main.ccw().ccw(), main.ccw(), main, main.cw(), main.cw().cw()];
        let rays = std::array::from_fn(|i| {
            let d = ways[i];
            // the first one standing that way as it strikes, whether it can be moved or not
            let first = (1..=3i8).find_map(|n| {
                let q = Sq::new(s.from.c + n * d.dc(), s.from.r + n * d.dr());
                scene.on(q, s.t - 1e-3).filter(|&g| g != p.who).map(|g| (g, q))
            });
            let ball = first.map(|(who, q)| {
                let there = dist(me, scene.at(q));
                // (gone off the stage, it is out of the way)
                let now = if t > s.t {
                    scene.fighters.ball(who, t).map_or(1e3, |b| dist(me, b.0))
                } else {
                    there
                };
                now.max(there) - 46.0
            });
            Ray {
                i,
                ang: scene.ang(d),
                ball,
            }
        });
        Fan {
            me,
            rays,
            col: own(scene, p.who),
            ring: scene.ring(p.who),
        }
    }

    /// The point `d` out along `ray` at height `h`.
    fn on(&self, ray: &Ray, d: f64, h: f64) -> P3 {
        up(polar(self.me, ray.ang, d), h)
    }

    /// The light down the five ways on the boards, `far` out, and the shock and flash of the strike.
    fn light(&self, fx: &mut Fx, far: f64, wide: f64, col: V3, age: f64) {
        let left = 1.0 - ei(seg(age, 0.1, 0.55));
        let grow = eo(seg(age, -0.12, 0.08));
        for r in &self.rays {
            fx.lane(
                polar(self.me, r.ang, 40.0),
                polar(self.me, r.ang, 50.0 + (far - 50.0) * grow),
                wide,
                col,
                0.8 * left * grow,
            );
        }
        fx.shock(self.me, 120.0, seg(age, 0.0, 0.4), self.ring);
        fx.flash(up(self.me, 90.0), col, 1.1, 170.0, age);
    }
}

/// How early a big fan's drawing may start, seconds.
const LEAD: f64 = 0.4;

/// The big fan `name`.
pub(super) fn big_fan(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, name: &str, t: f64) {
    let age = s.age(t, LEAD);
    if !(-LEAD..1.0).contains(&age) {
        return;
    }
    let f = Fan::new(scene, p, s, t);
    match name {
        "PIZZICATO" => pizzicato(fx, &f, age),
        "SEVEN LEVERS" => levers(fx, &f, age),
        "PLUCK" => pluck(fx, &f, age),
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
        _ => bells(fx, &f, age),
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

/// A fat ring of sound standing across the way `ang`, its middle at `at`, `r` in radius and `w` thick.
fn smoke_ring(fx: &mut Fx, at: P3, ang: f64, r: f64, w: f64, col: V3, a: f64) {
    const N: usize = 24;
    if a <= 0.0 || r < 2.0 {
        return;
    }
    let pts: Arc<[(P3, f64)]> = (0..=N)
        .map(|i| {
            let b = (i % N) as f64 * dmath::TAU / N as f64;
            let q = polar((at.0, at.1), ang + QUARTER, r * dmath::cos(b));
            (up(q, (at.2 + r * dmath::sin(b)).max(3.0)), w / 2.0)
        })
        .collect();
    fx.band(
        Band {
            pts,
            col,
            core: 0.36,
            ink: true,
            a,
        },
        3,
    );
}

/// NOT A TUBA: five of the euphonium's own bells burst out, each with fat rings of sound.
fn bells(fx: &mut Fx, f: &Fan, age: f64) {
    if age > 0.8 {
        return;
    }
    let (out, back) = (eo(seg(age, -0.22, 0.0)), ei(seg(age, 0.42, 0.72)));
    f.light(fx, 270.0, 120.0, BRASS, age);
    for r in &f.rays {
        // it kicks back as it blares
        let kick = 16.0 * bump(seg(age, 0.02, 0.26));
        let far = lerp(40.0, r.reach(150.0), out * (1.0 - back)) - kick;
        let size = if r.reach(150.0) < 90.0 { 30.0 } else { 40.0 }
            * (0.35 + 0.65 * out)
            * (1.0 - 0.75 * back)
            * (1.0 + 0.16 * bump(seg(age, -0.06, 0.16)));
        if out > 0.02 && back < 0.98 {
            let c = polar((0.0, 0.0), r.ang, 1.0);
            bell(
                fx,
                f.on(r, far, MID + 10.0),
                (c.0, c.1, 0.16),
                size,
                far - 40.0,
                BRASS,
                [255.0, 214.0, 96.0],
            );
        }
        for k in 0..2 {
            let q = seg(age, 0.09 * f64::from(k) - 0.03, 0.46 + 0.09 * f64::from(k));
            if q > 0.0 && q < 1.0 {
                let d = far + 12.0 + 190.0 * eo(q);
                if r.ball.is_none_or(|b| d < b + 10.0) {
                    let c = if k == 0 { mix(BRASS, WHITE, 0.35) } else { f.col };
                    smoke_ring(
                        fx,
                        f.on(r, d, MID + 12.0),
                        r.ang,
                        22.0 + 34.0 * eo(q),
                        21.0 * (1.0 - 0.6 * q),
                        c,
                        ((1.0 - q) * 2.4).min(1.0),
                    );
                }
            }
        }
        fx.glow(
            f.on(r, far + 20.0, MID),
            60.0,
            BRASS,
            0.45 * (1.0 - seg(age, 0.0, 0.3)) * out,
        );
    }
}

/// HORN FLASH: five silver sousaphone bells swing out round the mover like a hand of cards and blare gold light.
fn horn_flash(fx: &mut Fx, f: &Fan, age: f64) {
    if age > 0.85 {
        return;
    }
    let (open, shut) = (eo(seg(age, -0.34, 0.0)), ei(seg(age, 0.5, 0.8)));
    let gold = [255.0, 206.0, 70.0];
    f.light(fx, 300.0, 190.0, gold, age);
    for r in &f.rays {
        let from = f.rays[0].ang - 0.7;
        let turn = dmath::TAU / 8.0 * r.i as f64 + 0.7;
        let ang = from + turn * open + 0.10 * bump(seg(age, 0.0, 0.2));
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
                if r.ball.is_none_or(|b| d < b + 10.0) {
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

/// PIZZICATO: five strings pulled taut from the mover to their pegs, drawn aside, let go, a note snapping off each end.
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

/// PLUCK: a golden harp stands up behind the mover, its five longest strings run out to the boards all round it, and all
/// are plucked at once: light runs down each.
fn pluck(fx: &mut Fx, f: &Fan, age: f64) {
    if age > 0.95 {
        return;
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
    for (n, r) in order.into_iter().enumerate() {
        let from = place.point(q(neck[n].0, neck[n].1 - 2.0));
        // (over a ball it strikes, on to the boards behind it)
        let far = r.reach(236.0).max(150.0);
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

// ---- wood and iron

/// SEVEN LEVERS: the octobass's long levers stand up round the mover and swing down on the boards like oars.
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
    let two = [-1.0, 1.0].map(|k| Ray {
        i: if k < 0.0 { 5 } else { 6 },
        ang: f.rays[2].ang + k * 3.0 * QUARTER / 2.0,
        ball: None,
    });
    for r in f.rays.iter().chain(&two) {
        // (the two behind strike no one: they do not come down where someone stands)
        let tip = polar(f.me, r.ang, LONG);
        if r.i > 4
            && fx
                .clear
                .iter()
                .any(|b| dist(b.0, polar(f.me, r.ang, 0.7 * LONG)) < 110.0)
        {
            continue;
        }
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
    let (first, last) = (f.rays[0].ang - 0.55, f.rays[0].ang + 2.0 * QUARTER + 0.45);
    let turn = |r: &Ray| f.rays[0].ang + QUARTER / 2.0 * r.i as f64;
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

/// WATER KEY: five jets of water arch out of the horn and burst on the boards.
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

/// GLASS SHATTER: five spears of glass, a shorter one either side of each, burst out and fly to splinters.
fn glass(fx: &mut Fx, f: &Fan, age: f64) {
    if age > 0.9 {
        return;
    }
    let ice = [120.0, 214.0, 255.0];
    let out = ei(seg(age, -0.18, 0.0) * 1.0).max(0.12 * eo(seg(age, -0.36, -0.2)));
    f.light(fx, 250.0, 90.0, ice, age);
    for r in &f.rays {
        for (j, (turn, full, w)) in [(-0.27, 128.0, 22.0), (0.27, 128.0, 22.0), (0.0, 238.0, 40.0)]
            .into_iter()
            .enumerate()
        {
            let mid = j == 2;
            if !mid && (age < -0.12 || r.i == 0 && turn < 0.0 || r.i == 4 && turn > 0.0) {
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

/// FEATHER SHOWER: five long feathers whip open like a fan, and down drifts after them.
fn feather_shower(fx: &mut Fx, f: &Fan, age: f64) {
    let open = eo(seg(age, -0.3, 0.0));
    let shut = ei(seg(age, 0.42, 0.75));
    let light = [252.0, 252.0, 255.0];
    f.light(fx, 250.0, 90.0, f.col, age);
    for r in &f.rays {
        // from folded together behind it to its own way, and a little past
        let part = r.i as f64 - 2.0;
        let ang = f.rays[2].ang + QUARTER / 2.0 * part * (open + 0.10 * bump(seg(age, 0.0, 0.28)));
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

/// SAWTOOTH: five beams of light with a saw's teeth, running outward.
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
        let far = lerp(48.0, r.reach(250.0), out);
        let long = far - 40.0;
        if long < 8.0 {
            continue;
        }
        let col = if r.i % 2 == 0 { pink } else { blue };
        let place = Place::along(f.on(r, 40.0 + long / 2.0, MID), r.ang);
        let x = |d: f64| d - long / 2.0;
        // teeth 36 long: up in a slope, down at once
        const TOOTH: f64 = 36.0;
        let run = (age + 0.4) * 260.0 % TOOTH;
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

/// FINGERPICK: five plectrums, one off each finger, spin out down their strings.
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

/// GLISSANDO: five runs of piano keys roll out over the boards, a ripple running down them.
fn glissando(fx: &mut Fx, f: &Fan, age: f64) {
    const KEY: f64 = 25.0;
    if age > 0.98 {
        return;
    }
    let out = 1.15 * seg(age, -0.3, 0.0);
    let gone = 1.1 * seg(age, 0.6, 0.95);
    let (ivory, front) = ([250.0, 247.0, 240.0], [150.0, 142.0, 170.0]);
    f.light(fx, 290.0, 110.0, f.col, age);
    for r in &f.rays {
        for j in 0..8usize {
            let d = 64.0 + KEY * j as f64;
            let v = j as f64 / 8.0;
            let at = polar(f.me, r.ang, d);
            let come = seg(out - v, 0.0, 0.18);
            if come <= 0.0 || gone > v + 0.1 || taken(fx, f, at, 62.0) {
                continue;
            }
            // it drops into its place, and the ripple lifts it once more after the strike
            let ripple = bump(seg(age - 0.22 * v, 0.02, 0.2));
            let h = 13.0 + 52.0 * (1.0 - come) + 26.0 * ripple;
            // (the keys on the camera's side of a sideways run show their fronts)
            let lit = if ripple > 0.45 { mix(ivory, f.col, 0.5) } else { ivory };
            let mut parts = slab_box(
                piece(f.me, r.ang, d, KEY - 2.0, (-32.0, 32.0)),
                (h - 13.0, h),
                lit,
                front,
            );
            if ![2, 6].contains(&(j % 7)) {
                // the black one between it and the next, at the far side
                let far = if dmath::cos(r.ang) >= -0.1 {
                    (-32.0, 6.0)
                } else {
                    (-6.0, 32.0)
                };
                let next = d + KEY / 2.0;
                if j < 7 {
                    let black = slab_box(
                        piece(f.me, r.ang, next, 13.0, far),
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
            let far = r.reach(232.0);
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
            let end = f.on(r, 64.0 + 200.0 * out.min(1.0), 20.0);
            fx.glow(end, 50.0, f.col, 0.6 * out.min(1.0));
        }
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
            let d = 66.0 + 28.0 * j as f64;
            let at = polar(f.me, r.ang, d);
            let come = seg(out - v, 0.0, 0.3);
            if come <= 0.0 || gone > v + 0.1 || taken(fx, f, at, 64.0) {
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

/// PRESS BOX: five press cameras swing up round the mover, each toward its way, and their bulbs go off together.
fn press_box(fx: &mut Fx, f: &Fan, age: f64) {
    if age > 0.9 {
        return;
    }
    let rise = eo(seg(age, -0.38, -0.12));
    let drop = ei(seg(age, 0.55, 0.85));
    let burst = if age < 0.0 { 0.0 } else { 1.0 - ei(seg(age, 0.06, 0.34)) };
    let warm = [255.0, 236.0, 190.0];
    f.light(fx, 300.0, 210.0 * burst.max(0.2), warm, age);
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
            let far = r.reach(262.0).max(90.0);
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

    /// Every big fan of the fixtures' plays drawn as `name`, `age` after its strike: its play and what it drew.
    fn drawn(name: &str, age: f64) -> Vec<(Play, Vec<super::super::air::Air>)> {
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
                let (s, mut sheet) = (&p.strikes[0], Sheet::black(geo));
                let clear = (0..st.m.fighters.len()).filter_map(|f| fs.ball(f, s.t + age)).collect();
                let mut fx = Fx::new(&mut sheet, geo, clear);
                big_fan(&mut fx, &scene, p, s, name, s.t + age);
                all.push((p.clone(), fx.done().air));
            }
        }
        assert!(!all.is_empty(), "a big fan in the fixtures");
        all
    }

    /// Each of the fourteen has a drawing of its own, solid as it strikes, and gone a second later.
    #[test]
    fn every_big_fan_is_a_thing_of_its_own() {
        let all = ARTS.iter().flat_map(|a| Slot::ALL.map(|slot| (a, slot)));
        let names: Vec<&str> = all
            .filter(|(a, slot)| a.form(*slot) == Some(Special::BigFan))
            .map(|(a, slot)| kit(a.key).expect("its kit").mv(slot).name)
            .collect();
        assert_eq!(names.len(), 14);
        let mut seen: Vec<(&str, Vec<super::super::air::Air>)> = Vec::new();
        for name in names {
            let shapes = drawn(name, 0.0).swap_remove(0).1;
            let solid = |a: &&super::super::air::Air| matches!(a.what, What::Body(_) | What::Pipe(..) | What::Skin(..));
            assert!(
                shapes.iter().any(|a| solid(&a)),
                "{name} has something solid at its strike"
            );
            let same = seen.iter().find(|s| s.1 == shapes).map(|s| s.0);
            assert!(same.is_none(), "{name} is drawn as {same:?}");
            seen.push((name, shapes));
            assert!(drawn(name, 1.1).iter().all(|d| d.1.is_empty()), "{name} is gone");
        }
    }

    /// NOT A TUBA has five bells out as it strikes, each toward its own way.
    #[test]
    fn not_a_tuba_has_five_bells() {
        for (p, shapes) in drawn("NOT A TUBA", 0.0) {
            let bells = shapes.iter().filter(|a| matches!(a.what, What::Skin(..)));
            assert_eq!(bells.count(), 5, "{:?}", p.strikes[0]);
        }
    }
}
