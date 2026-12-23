//! The specials that sweep over the stage, drawn with [`super::fx`]: what every special gathers before it strikes
//! ([`gather`]), the bursts of the ones that push again and again ([`burst`]), the great ring ([`big_ring`]), the beam
//! ([`line`]), the shock through every enemy ([`every`]) and the great bolt ([`bolt`]).
//! They are the biggest things on the stage, in the fighter's own colour ([`own`]); what goes out round the mover is in
//! its ring's.

use bf_core::dmath;

use super::air::{Band, P3, What};
use super::fx::behind;
use super::fx::{DUST, Fx, MID, Place, Tool, WHITE, along, angle, bump, dist, ei, eo, lerp, polar, seg, up};
use super::geo::Geo;
use super::pen::{INK, Pen, mix};
use super::powers::{Play, Scene, Strike, links};
use super::push::touch;
use super::skin::{Laid, Skin, vivid};
use crate::bold::px::rnd;
use crate::camera::V3;

/// How long before its first strike a special gathers on its mover.
pub(super) const GATHER: f64 = 0.9;

/// The colour of fighter `f`'s special: its own as strong as a light; one with hardly any takes some of its ring's.
pub(super) fn own(scene: &Scene, f: usize) -> V3 {
    strong(scene.color(f), scene.ring(f))
}

/// [`own`] of a fighter in `col` whose ring is `ring`.
pub(super) fn strong(col: V3, ring: V3) -> V3 {
    let (hi, lo) = (col[0].max(col[1]).max(col[2]), col[0].min(col[1]).min(col[2]));
    let pale = 1.0 - ((hi - lo) / hi.max(1.0) / 0.35).min(1.0);
    vivid(mix(col, ring, 0.85 * pale))
}

/// The tones of a solid thing of light in `col`: its deep shade, its shade, itself, its light, its hottest.
pub(super) struct Tones {
    pub deep: V3,
    pub shade: V3,
    pub col: V3,
    pub light: V3,
    pub hot: V3,
}

pub(super) fn tones(col: V3) -> Tones {
    let k = |r: f64, g: f64, b: f64| [col[0] * r, col[1] * g, col[2] * b];
    Tones {
        deep: mix(k(0.40, 0.30, 0.44), INK, 0.12),
        shade: k(0.70, 0.60, 0.74),
        col,
        light: mix(col, WHITE, 0.36),
        hot: mix(col, WHITE, 0.80),
    }
}

/// Files `skin` in stretches of `step` cuts, each at its own place among the balls.
pub(super) fn file(fx: &mut Fx, skin: &Skin, step: usize) {
    let cuts = skin.pts.len() / skin.across;
    for i0 in (0..cuts.saturating_sub(1)).step_by(step) {
        let i1 = (i0 + step).min(cuts - 1);
        let part = &skin.pts[i0 * skin.across..(i1 + 1) * skin.across];
        let n = part.len() as f64;
        let at = part
            .iter()
            .fold((0.0, 0.0, 0.0), |s, p| (s.0 + p.0 / n, s.1 + p.1 / n, s.2 + p.2 / n));
        fx.air(at, What::Skin(skin.clone(), i0, i1));
    }
}

// ---- what every special does first

/// Power gathering on the mover at `me` over the [`GATHER`] seconds before its first strike (`age` below 0): light drawn
/// in over the boards in streaks, rings of it rising round the ball one after the other, a hot rim round its own ring,
/// small stones lifting off the boards.
pub(super) fn gather(fx: &mut Fx, me: (f64, f64), col: V3, age: f64) {
    let u = seg(age, -GATHER, 0.0);
    if u <= 0.0 || age >= 0.0 {
        return;
    }
    let hot = mix(col, WHITE, 0.6);
    fx.pool(me, 150.0 + 50.0 * u, col, 0.35 + 0.9 * u);
    let mut pen = fx.light();
    pen.ring(me, 60.0, 5.0 + 5.0 * u, col, 0.25 + 0.6 * u);
    pen.ring(me, 59.0, 2.5 + 2.0 * u, WHITE, 0.7 * u * u);
    // drawn in, each on a bent way, faster and faster
    let place = (me.0 * 0.07 + me.1) as u64;
    for i in 0..26u64 {
        let (go, long) = (0.72 * rnd(3, i), 0.34);
        let v = (age + GATHER) / GATHER;
        let v = (v - go) / long;
        if !(0.0..1.0).contains(&v) {
            continue;
        }
        let from = i as f64 * 2.4 + 5.0 * rnd(place, i);
        let far = 190.0 + 90.0 * rnd(7, i);
        let at = |v: f64| {
            let v = v.clamp(0.0, 1.0);
            let r = lerp(far, 58.0, v * v);
            up(polar(me, from + 0.9 * v * v, r), 6.0 + 26.0 * v * v)
        };
        let pts: Vec<P3> = (0..6).map(|j| at(v - 0.30 * (1.0 - f64::from(j) / 5.0))).collect();
        fx.trail(
            &pts,
            11.0 + 5.0 * rnd(9, i),
            if i % 3 == 0 { hot } else { col },
            0.95 * bump(0.12 + 0.8 * v),
        );
    }
    // the rings, wider than its own so the ball stands free in them
    for i in 0..4 {
        let v = seg(u, 0.18 * f64::from(i) + 0.06, 0.18 * f64::from(i) + 0.44);
        if v > 0.0 && v < 1.0 {
            fx.ring3(
                up(me, 6.0 + 66.0 * eo(v)),
                98.0 - 8.0 * v,
                11.0 * (1.0 - 0.6 * v),
                col,
                (2.4 * (1.0 - v)).min(1.0),
            );
        }
    }
    // the stones
    for i in 0..9u64 {
        let v = seg(u, 0.1 + 0.4 * rnd(13, i), 1.0);
        if v <= 0.0 {
            continue;
        }
        let at = polar(
            me,
            i as f64 * dmath::TAU / 9.0 + 0.5 * rnd(15, i) + 0.5 * v,
            84.0 + 42.0 * rnd(17, i),
        );
        let (h, r) = (4.0 + (30.0 + 46.0 * rnd(19, i)) * v, 5.0 + 4.0 * rnd(21, i));
        let mut stone = Tool::new(Place::facing(up(at, h), 5.0 * rnd(23, i) + 3.0 * v));
        stone.slab(
            &[
                (-r, -0.5 * r),
                (-0.2 * r, -0.9 * r),
                (0.9 * r, -0.3 * r),
                (0.6 * r, 0.7 * r),
                (-0.5 * r, 0.8 * r),
            ],
            mix([112.0, 96.0, 136.0], col, 0.25),
        );
        fx.tool(stone);
    }
    fx.glow(up(me, MID), 95.0, col, 0.55 * u);
    fx.lit(up(me, 95.0), col, 0.5 + 1.5 * u * u, 120.0);
}

// ---- the pushes again and again

/// What a special adds to push `i` of its `n`, `age` after it lands: a star of light on the boards and a burst of its
/// colour round each one it hits, growing from push to push, the last the biggest; and a shock out from the mover's foot
/// in its ring's colour.
pub(super) fn burst(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, (i, n): (usize, usize), col: V3, age: f64) {
    if !(0.0..0.7).contains(&age) {
        return;
    }
    let last = i + 1 == n;
    let size = if last {
        1.35
    } else {
        0.95 + 0.2 * i as f64 / n.max(2) as f64
    };
    let me = scene.at(s.from);
    let few = if s.hits.len() > 2 { 0.75 } else { 1.0 };
    for (j, h) in s.hits.iter().enumerate() {
        let age = age - h.after;
        let foot = scene.at(h.at);
        let way = h.dir.map_or_else(|| angle(me, foot), |d| scene.ang(d));
        let seed = (i * 5 + j) as u64 + 3;
        star_of_light(
            fx,
            foot,
            165.0 * size * few,
            seg(age, 0.0, if last { 0.55 } else { 0.4 }),
            col,
            seed,
        );
        rays(
            fx,
            behind(touch(foot, way), 60.0),
            120.0 * size * few,
            seg(age, 0.0, 0.26),
            col,
            seed,
        );
        fx.flash(touch(foot, way), col, 0.8, 105.0 * size, age);
        // (flung past the ball behind it, not over it)
        let past = behind(touch(foot, way), 70.0);
        fx.embers(
            past,
            way,
            age,
            0.7,
            if last { 16 } else { 8 },
            420.0 * size,
            col,
            seed + 40,
        );
        if last {
            fx.shock(foot, 210.0 * few, seg(age, 0.03, 0.5), scene.ring(h.who));
            fx.dust(foot, 120.0 * few, seg(age, 0.0, 0.6), seed);
        }
    }
    fx.shock(me, 105.0 * size, seg(age, 0.0, 0.42), scene.ring(p.who));
}

/// A star of light burnt on the boards round `at`, `r` out to its long points, up at once and cooling as `u` goes to 1.
fn star_of_light(fx: &mut Fx, at: (f64, f64), r: f64, u: f64, col: V3, seed: u64) {
    if u >= 1.0 {
        return;
    }
    let (left, turn) = (1.0 - u, rnd(seed, 1));
    let out = r * (0.88 + 0.12 * eo(3.0 * u));
    let points = |k: f64, thin: f64| -> Vec<(f64, f64)> {
        (0..32u32)
            .map(|i| {
                let long = match i % 4 {
                    0 => [1.0, 0.72][(i / 4 % 2) as usize],
                    2 => 0.5,
                    _ => 0.30 * thin,
                };
                polar(at, turn + f64::from(i) * dmath::TAU / 32.0, out * long * k)
            })
            .collect()
    };
    // (its middle and each point by itself: one great polygon would be tried against every texel it spans)
    let lay = |mut pen: Pen, pts: &[(f64, f64)], col: V3, a: f64| {
        let foot: Vec<(f64, f64)> = pts.iter().copied().skip(1).step_by(2).collect();
        pen.poly(&foot, col, a);
        for (k, &tip) in pts.iter().step_by(2).enumerate() {
            pen.poly(&[foot[(k + foot.len() - 1) % foot.len()], tip, foot[k]], col, a);
        }
    };
    lay(fx.floor(), &points(1.05, 1.1), mix(col, INK, 0.55), 0.55 * left);
    lay(fx.floor(), &points(1.0, 1.0), col, 0.85 * left);
    lay(fx.light(), &points(1.0, 1.0), col, 0.35 * left);
    lay(fx.light(), &points(0.72, 0.8), mix(col, WHITE, 0.6), 0.55 * left * left);
}

/// Spikes of light flung out from `at` over the picture, `r` out at the end.
fn rays(fx: &mut Fx, at: P3, r: f64, u: f64, col: V3, seed: u64) {
    if u >= 1.0 {
        return;
    }
    let page = Place::facing(at, 0.0);
    for i in 0..11u64 {
        let a = (i as f64 + 0.7 * rnd(seed, i)) * dmath::TAU / 11.0;
        let long = r * (0.65 + 0.35 * rnd(seed, 20 + i));
        let (r0, r1) = (long * (0.42 + 0.5 * eo(u)), long * (0.75 + 0.35 * eo(u)));
        let pt = |d: f64| page.point((d * dmath::cos(a), d * dmath::sin(a)));
        fx.band(
            Band {
                pts: [(pt(r0), 0.5), (pt(lerp(r0, r1, 0.7)), 4.5 * (1.0 - u)), (pt(r1), 0.5)].into(),
                col: if i % 2 == 0 { col } else { mix(col, WHITE, 0.5) },
                core: 0.3,
                ink: false,
                a: 1.0,
            },
            2,
        );
    }
}

// ---- the great ring

/// How far out the great ring of the special `name` lies as it slams down: over the last squares it strikes.
pub(super) fn ring_r(name: &str) -> f64 {
    match name {
        // (everyone within three squares, the corners too)
        "SAD TROMBONE" | "WAR CRY" => 330.0,
        _ => 205.0,
    }
}

/// Big ring: a great ring of light rises from round the mover, wider and wider, and slams down round it over the last
/// squares it strikes.
pub(super) fn big_ring(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, name: &str, col: V3, age: f64) {
    if !(-0.7..1.0).contains(&age) {
        return;
    }
    let me = scene.at(s.from);
    let far = ring_r(name);
    if age < 0.0 {
        // up round it, out, and down hard
        let u = seg(age, -0.7, 0.0);
        let over = seg(u, 0.35, 1.0);
        let high = |over: f64| 110.0 * (1.0 - ei(over)) + 16.0;
        let h = if u < 0.35 {
            10.0 + 100.0 * eo(u / 0.35)
        } else {
            high(over)
        };
        for j in 1..4 {
            // its light behind it
            let v = (over - 0.07 * f64::from(j)).max(0.0);
            if over > 0.0 {
                fx.ring3(
                    up(me, high(v)),
                    lerp(92.0, far, eo(v)),
                    9.0,
                    col,
                    0.4 - 0.1 * f64::from(j),
                );
            }
        }
        // (it wobbles a little as it spreads)
        let lean = 0.06 * bump(over);
        let turn = 9.0 * age;
        let lean = (lean * dmath::cos(turn), lean * dmath::sin(turn));
        hoop(
            fx,
            up(me, h),
            lerp(92.0, far, eo(over)),
            15.0 * eo(u / 0.25),
            lean,
            col,
            1.0,
        );
        fx.lit(up(me, h + 40.0), col, 1.6, 170.0);
        return;
    }
    // it is down: pressed flat, it bursts into a wave of light
    let down = seg(age, 0.0, 0.45);
    if down < 1.0 {
        let r = far + 26.0 * eo(seg(age, 0.0, 0.12));
        hoop(
            fx,
            up(me, 15.0 - 9.0 * down),
            r,
            17.0 * (1.0 - 0.75 * down),
            (0.0, 0.0),
            col,
            1.4 - 1.4 * down,
        );
        fx.floor().disc(me, r, col, 0.30 * (1.0 - down));
        fx.light().disc(me, r, col, 0.05 * (1.0 - down));
    }
    fx.shock(me, 120.0, seg(age, 0.0, 0.4), scene.ring(p.who));
    fx.shock(me, far + 57.0, seg(age, 0.0, 0.55), col);
    fx.shock(me, 0.73 * far, seg(age, 0.05, 0.5), col);
    fx.scorch(me, 90.0, 0.5 * (1.0 - seg(age, 0.4, 1.0)), 5);
    let cracks = 1.0 - seg(age, 0.15, 0.8);
    fx.light().ring(me, far, 9.0, mix(col, WHITE, 0.4), 0.8 * cracks);
    for i in 0..14u64 {
        let an = i as f64 * dmath::TAU / 14.0 + 0.2;
        let foot = polar(me, an, far + 12.0 + 60.0 * eo(seg(age, 0.0, 0.6)));
        fx.puff(
            up(foot, 10.0 + 20.0 * seg(age, 0.0, 0.6)),
            34.0,
            DUST,
            seg(age, 0.0, 0.45 + 0.2 * rnd(4, i)),
            70 + i,
        );
        if i % 2 == 0 {
            fx.embers(up(polar(me, an, far), 12.0), an, age, 0.6, 4, 330.0, col, 90 + i);
        }
        if i % 5 == 0 {
            fx.flash(up(polar(me, an, far), 40.0), col, 1.3, 120.0, age);
            fx.chips(
                up(polar(me, an, far), 10.0),
                Some(an),
                age,
                0.7,
                4,
                260.0,
                [150.0, 128.0, 168.0],
                30 + i,
            );
        }
    }
}

/// A great ring with a body `thick` in radius, its middle at `at`, leaning by `lean` (height a unit over the floor).
fn hoop(fx: &mut Fx, at: P3, r: f64, thick: f64, lean: (f64, f64), col: V3, a: f64) {
    const N: usize = 40;
    const M: usize = 8;
    if a <= 0.0 || thick <= 0.5 {
        return;
    }
    let t = tones(col);
    let mut pts = Vec::with_capacity((N + 1) * (M + 1));
    for i in 0..=N {
        let an = (i % N) as f64 * dmath::TAU / N as f64;
        for j in 0..=M {
            let b = (j % M) as f64 * dmath::TAU / M as f64;
            let out = r + thick * dmath::cos(b);
            let q = (out * dmath::cos(an), out * dmath::sin(an));
            let h = at.2 + thick * dmath::sin(b) + q.0 * lean.0 + q.1 * lean.1;
            pts.push((at.0 + q.0, at.1 + q.1, h.max(1.0)));
        }
    }
    // by how far a pane looks up and toward the camera: its hot upper side, its shaded foot
    let cols: Vec<V3> = (0..N)
        .flat_map(|i| {
            let an = (i as f64 + 0.5) * dmath::TAU / N as f64;
            (0..M).map(move |j| (an, (j as f64 + 0.5) * dmath::TAU / M as f64))
        })
        .map(|(an, b)| {
            let (o, h) = (dmath::cos(b), dmath::sin(b));
            let seen = 0.72 * h + 0.69 * o * dmath::sin(an);
            if h > 0.9 || seen > 0.97 {
                t.hot
            } else if h > 0.3 && seen > 0.3 {
                t.light
            } else if h > -0.35 {
                t.col
            } else {
                t.shade
            }
        })
        .collect();
    let skin = Skin {
        pts: pts.into(),
        across: M + 1,
        cols: cols.into(),
        a: a.min(1.0),
        fade: 1.0,
        laid: Laid::default(),
    };
    file(fx, &skin, 2);
    for i in 0..12 {
        let an = f64::from(i) * dmath::TAU / 12.0;
        fx.glow(
            up(polar((at.0, at.1), an, r), at.2),
            3.2 * thick,
            col,
            0.28 * a.min(1.0),
        );
    }
}

// ---- the beam

/// One beam: the floor point beside the mover that it runs through, those it runs between, how wide it is to a beam's full
/// width, whether it goes on behind the mover, and whether it is in the mover's own row.
struct Ray {
    foot: (f64, f64),
    a: (f64, f64),
    b: (f64, f64),
    wide: f64,
    back: bool,
    own: bool,
}

/// How far it is from floor point `q` the way `ang` until `over` past the stage's sides or a third of that past its front;
/// or to the foot of the LED wall.
fn leaves(g: &Geo, q: (f64, f64), ang: f64, over: f64) -> f64 {
    const FOOT: f64 = 6.0;
    let until = |to: f64, from: f64, way: f64| {
        if way.abs() < 1e-6 {
            f64::INFINITY
        } else {
            (to - from) / way
        }
    };
    let (c, s) = (dmath::cos(ang), dmath::sin(ang));
    let aside = until(if c > 0.0 { g.x1() + over } else { g.x0 - over }, q.0, c);
    let deep = until(if s > 0.0 { g.front() + over / 3.0 } else { g.y0 + FOOT }, q.1, s);
    aside.min(deep).max(0.0)
}

/// The beams of the strike `s`: one down each row it runs along, there and behind the mover when its squares go on there;
/// without a row one beam as far as whoever it runs into.
fn beams(scene: &Scene, p: &Play, s: &Strike) -> Vec<Ray> {
    // how far past the stage's sides they are seen
    const OVER: f64 = 250.0;
    let (me, d) = (scene.at(s.from), p.facing);
    let ang = scene.ang(d);
    if p.row.is_empty() {
        let far = s.hits.first().map_or(200.0, |h| dist(me, scene.at(h.at)) - 30.0);
        return vec![Ray {
            foot: me,
            a: polar(me, ang, 30.0),
            b: polar(me, ang, far.max(60.0)),
            wide: 1.0,
            back: false,
            own: true,
        }];
    }
    // each square: how far along the way, and which row beside the mover's it is in
    let (dc, dr) = (i32::from(d.dc()), i32::from(d.dr()));
    let on: Vec<(i32, i32)> = (p.row.iter())
        .map(|q| (i32::from(q.c - s.from.c), i32::from(q.r - s.from.r)))
        .map(|(x, y)| (x * dc + y * dr, x * dr - y * dc))
        .collect();
    let rows: Vec<i32> = [0, -1, 1]
        .into_iter()
        .filter(|r| on.iter().any(|q| q.1 == *r))
        .collect();
    let (apart, wide) = match (rows.len(), d.slant()) {
        (0 | 1, _) => (0.0, 1.0),
        (_, false) => (Geo::SQ, 0.8),
        (_, true) => (Geo::SQ / std::f64::consts::SQRT_2, 0.6),
    };
    let beam = |&row: &i32| {
        // (1 is the row to the left of the way it goes)
        let foot = polar(me, ang - dmath::PI / 2.0, apart * f64::from(row));
        let back = on.iter().any(|q| q.1 == row && q.0 < 0);
        let start = if back {
            -leaves(scene.geo, foot, ang + dmath::PI, OVER)
        } else if row == 0 {
            30.0
        } else {
            10.0
        };
        Ray {
            foot,
            a: polar(foot, ang, start),
            b: polar(foot, ang, leaves(scene.geo, foot, ang, OVER)),
            wide,
            back,
            own: row == 0,
        }
    };
    rows.iter().map(beam).collect()
}

/// Line: a beam down the mover's row, or three of them side by side, through walls and off the stage ([`beams`]); the track
/// it burns in the boards glows and cools.
pub(super) fn line(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, col: V3, age: f64, t: f64) {
    if !(0.0..1.6).contains(&age) {
        return;
    }
    let me = scene.at(s.from);
    let tone = tones(col);
    let left = 1.0 - ei(seg(age, 0.10, 0.52));
    for (i, ray) in beams(scene, p, s).iter().enumerate() {
        track(fx, ray, &tone, age);
        if left > 0.02 && age < 0.52 {
            beam(fx, ray, &tone, left, (t * 30.0) as u64 + 50 * i as u64);
        }
        // where it leaves the stage it throws sparks
        let way = angle(ray.a, ray.b);
        for (end, way, seed) in [(ray.a, way + dmath::PI, 3), (ray.b, way, 4)] {
            if seed == 3 && !ray.back {
                continue;
            }
            let edge = leaves(scene.geo, ray.foot, way, 0.0).min(dist(ray.foot, end));
            let end = polar(ray.foot, way, edge);
            // (they come back off the LED wall's foot)
            let way = if end.1 < scene.geo.y0 + 20.0 { -way } else { way };
            for k in 0..3 {
                fx.embers(
                    up(end, 34.0),
                    way,
                    age - 0.09 * f64::from(k),
                    0.6,
                    if ray.own { 12 } else { 6 },
                    420.0,
                    mix(col, [255.0, 220.0, 150.0], 0.4),
                    seed + 10 * k as u64 + 40 * i as u64,
                );
            }
        }
    }
    if left > 0.02 && age < 0.52 {
        // rings of it blown off along the way, and the mover's own flare
        fx.ring3(up(me, 12.0), 96.0 + 60.0 * eo(age / 0.4), 14.0 * left, col, left);
    }
    fx.shock(me, 150.0, seg(age, 0.0, 0.4), scene.ring(p.who));
}

/// The track a beam burns in the boards, ragged at its edges, `age` after it went off.
fn track(fx: &mut Fx, ray: &Ray, tone: &Tones, age: f64) {
    let (a, b) = (ray.a, ray.b);
    let aside = angle(a, b) + dmath::PI / 2.0;
    let n = (dist(a, b) / 30.0).ceil().clamp(4.0, 40.0) as u32;
    let (cool, gone) = (seg(age, 0.12, 0.9), 1.0 - seg(age, 1.0, 1.6));
    let strip = |pen: &mut Pen, half: f64, c: V3, k: f64, seed: u64| {
        let edge = |i: u32, sign: f64| {
            let q = along(a, b, f64::from(i) / f64::from(n));
            let w = ray.wide * half * (0.82 + 0.36 * rnd(seed + u64::from(sign > 0.0), u64::from(i)));
            polar(q, aside, sign * w)
        };
        let pts: Vec<(f64, f64)> = (0..=n)
            .map(|i| edge(i, 1.0))
            .chain((0..=n).rev().map(|i| edge(i, -1.0)))
            .collect();
        pen.poly(&pts, c, k);
    };
    strip(&mut fx.floor(), 44.0, INK, 0.45 * gone, 3);
    strip(&mut fx.floor(), 30.0, INK, 0.5 * gone, 5);
    strip(
        &mut fx.light(),
        26.0,
        mix(tone.col, tone.deep, cool),
        0.9 * (1.0 - cool) + 0.1 * gone,
        7,
    );
    strip(
        &mut fx.light(),
        12.0,
        mix(WHITE, tone.col, seg(age, 0.0, 0.5)),
        0.9 * (1.0 - seg(age, 0.2, 1.1)),
        9,
    );
}

/// The beam itself: whole at once, then thin, as much of it as is `left`.
fn beam(fx: &mut Fx, ray: &Ray, tone: &Tones, left: f64, flick: u64) {
    let (a, b) = (ray.a, ray.b);
    let n = (dist(a, b) / 24.0).ceil().clamp(4.0, 60.0) as u64;
    // behind the balls it goes through, but under them straight up or down the stage
    let deep = dmath::sin(angle(a, b)).abs() > 0.9;
    let at = |i: u64| {
        let q = along(a, b, i as f64 / n as f64);
        if deep {
            up(q, 9.0)
        } else {
            (q.0, q.1 - 26.0, MID - 14.0)
        }
    };
    let band = |half: f64, col: V3, core: f64, ink: bool, live: f64, seed: u64| Band {
        pts: (0..=n)
            .map(|i| {
                let half = ray.wide * half * left * (1.0 + live * (rnd(flick + seed, i) - 0.5));
                // (blown out of the bell, it is narrow at first)
                (at(i), half * if ray.back { 1.0 } else { seg(i as f64, -0.7, 3.0) })
            })
            .collect::<Vec<_>>()
            .into(),
        col,
        core,
        ink,
        a: 1.0,
    };
    fx.band(band(50.0, tone.shade, 0.0, true, 0.26, 1), 1);
    fx.band(band(41.0, tone.col, 0.0, true, 0.12, 2), 1);
    fx.band(band(22.0, tone.light, 0.0, true, 0.2, 3), 1);
    fx.band(band(11.0, WHITE, 1.0, false, 0.35, 4), 1);
    for i in (0..=n).step_by(3) {
        fx.glow(at(i), 90.0 * ray.wide, tone.col, 0.26 * left);
    }
    // (each light is worked out for the whole picture: the mover's own beam has them)
    if ray.own {
        for i in 0..4 {
            let q = along(a, b, (f64::from(i) + 0.5) / 4.0);
            fx.lit(up(q, 85.0), tone.col, 1.5 * left, 150.0);
        }
    }
}

// ---- a surge of water

/// A cut through the wave at its full height: how far before its crest's foot, how high (of its height).
pub(super) const CUT: [((f64, f64), Shade); 19] = [
    ((-190.0, 0.0), Shade::Deep),
    ((-150.0, 0.10), Shade::Deep),
    ((-120.0, 0.23), Shade::Dark),
    ((-90.0, 0.45), Shade::Dark),
    ((-66.0, 0.64), Shade::Body),
    ((-44.0, 0.81), Shade::Body),
    ((-24.0, 0.93), Shade::Light),
    ((-6.0, 1.0), Shade::Light),
    ((12.0, 0.99), Shade::White),
    ((30.0, 0.92), Shade::White),
    ((46.0, 0.80), Shade::White),
    ((54.0, 0.60), Shade::Deep), // the lip's tip
    ((30.0, 0.76), Shade::Deep),
    ((8.0, 0.73), Shade::Deep), // the hollow under it
    ((-5.0, 0.60), Shade::Dark),
    ((-8.0, 0.46), Shade::Body),
    ((-4.0, 0.26), Shade::Body),
    ((8.0, 0.10), Shade::Dark),
    ((26.0, 0.0), Shade::Dark),
];

/// The tone of the stretch of the wave's cut that starts at a point of [`CUT`].
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Shade {
    Deep,
    Dark,
    Body,
    Light,
    /// Its foam.
    White,
}

/// A point of a wave's front: where, and the way it goes there.
pub(super) type Front = ((f64, f64), (f64, f64));

/// The surge of a wave: a rolling wall along `path`, each of its points with the way the wall goes there, `high` at its
/// crest and `deep` times as thick as [`CUT`], its lip reaching out `over` times as far. `run` moves the light in it.
#[allow(clippy::too_many_arguments)]
pub(super) fn surge(path: &[Front], high: f64, deep: f64, over: f64, t: &Tones, run: f64, a: f64) -> Skin {
    let looped = path.len() > 2 && path[0].0 == path[path.len() - 1].0;
    let n = path.len() - 1;
    let mut pts = Vec::with_capacity(path.len() * CUT.len());
    for (i, &(q, w)) in path.iter().enumerate() {
        let i = if looped { i % n } else { i } as u64;
        // no two stretches alike: its crest higher and lower, its lip farther and nearer
        let swell = |seed: u64, pace: f64| {
            let v = i as f64 / 9.0 + run * pace;
            let u = v.fract();
            lerp(rnd(seed, v as u64), rnd(seed, v as u64 + 1), u * u * (3.0 - 2.0 * u))
        };
        // (one that goes all round has to meet itself)
        let (tall, lip) = if looped {
            (0.86 + 0.24 * rnd(31, i / 2), 0.75 + 0.5 * rnd(37, i / 2))
        } else {
            {
                // (seen from before or behind, its crest is its outline: peaks and hollows)
                let (least, more) = if over < 0.5 { (0.52, 0.72) } else { (0.74, 0.40) };
                (least + more * swell(31, 1.3), 0.70 + 0.65 * swell(37, 1.9))
            }
        };
        for (j, &((f, h), _)) in CUT.iter().enumerate() {
            let tip = if (9..=13).contains(&j) {
                lip * over * if j == 11 { 0.8 + 0.5 * rnd(47, i / 2) } else { 1.0 }
            } else {
                1.0
            };
            // (its foam hangs down in fingers)
            let h = if j == 11 {
                h * (1.2 - 0.2 * lip - 0.42 * rnd(43, i / 2))
            } else {
                h * tall
            };
            let f = f * deep * tip;
            pts.push((q.0 + w.0 * f, q.1 + w.1 * f, (h * high).max(0.5)));
        }
    }
    let wide = CUT.len() - 1;
    let cols = (0..n)
        .flat_map(|i| (0..wide).map(move |j| (i as u64, j)))
        .map(|(i, j)| {
            // strands of light run up it, longer and shorter
            let r = rnd(41 + (run * 10.0) as u64 % 7, i * 3 + j as u64 / 9);
            let streak = r > 0.82;
            // (one that shows its face has its foam on the lip alone)
            let tone = match CUT[j].1 {
                Shade::White if over < 0.5 && j == 8 => Shade::Light,
                Shade::White if over < 0.5 && j == 9 => Shade::Body,
                tone => tone,
            };
            match tone {
                Shade::Deep => t.deep,
                Shade::Dark if streak => t.col,
                Shade::Dark => t.shade,
                Shade::Body if streak => t.light,
                Shade::Body if r < 0.14 => t.shade,
                Shade::Body => t.col,
                Shade::Light if streak => t.hot,
                Shade::Light => t.light,
                Shade::White if r < 0.12 => t.light,
                Shade::White => t.hot,
            }
        })
        .collect::<Vec<_>>();
    Skin {
        pts: pts.into(),
        across: CUT.len(),
        cols: cols.into(),
        a,
        fade: 1.0,
        laid: Laid::default(),
    }
}

// ---- the shock through every enemy

/// Every enemy: one great shock out of the mover over the whole stage, and a column of light up under each one it sends.
/// What a later strike of it (not its `first`) sends has been passed by the shock already: only the columns go up.
#[allow(clippy::too_many_arguments)]
pub(super) fn every(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, first: bool, col: V3, age: f64, t: f64) {
    if !(-0.35..1.0).contains(&age) {
        return;
    }
    for (i, h) in s.hits.iter().enumerate() {
        column(
            fx,
            (scene.at(h.at), scene.ring(h.who)),
            175.0,
            46.0,
            col,
            age - h.after,
            i as u64,
        );
    }
    let me = scene.at(s.from);
    if !first {
        fx.shock(me, 200.0, seg(age, 0.0, 0.45), scene.ring(p.who));
        return;
    }
    let ring = scene.ring(p.who);
    let side = scene.geo.side().max(scene.geo.depth());
    // out over the whole stage: it is among them as it strikes
    let mean = s.hits.iter().map(|h| dist(me, scene.at(h.at))).sum::<f64>() / s.hits.len().max(1) as f64;
    let mean = (mean - 70.0).clamp(130.0, 420.0);
    let r = if age < 0.0 {
        lerp(70.0, mean, seg(age, -0.35, 0.0))
    } else {
        lerp(mean, 0.95 * side, seg(age, 0.0, 0.42))
    };
    let left = 1.0 - seg(age, 0.14, 0.34);
    if left > 0.0 {
        const N: usize = 56;
        let path: Vec<_> = (0..=N)
            .map(|i| {
                let an = (i % N) as f64 * dmath::TAU / N as f64;
                (polar(me, an, r), (dmath::cos(an), dmath::sin(an)))
            })
            .collect();
        let grown = 0.55 + 0.45 * seg(age, -0.35, -0.1);
        // (it sinks away as it runs over the edges)
        let stands = |i: usize| {
            let q = path[i].0;
            let inside = q.0.min(side - q.0).min(q.1 - 6.0).min(side - q.1);
            ((inside + 14.0) / 44.0).clamp(0.0, 1.0)
        };
        let mut skin = surge(
            &path,
            62.0 * grown * (0.35 + 0.65 * left),
            0.42 * grown,
            0.6,
            &tones(col),
            t,
            (1.6 * left).min(1.0),
        );
        skin.pts = (skin.pts.iter().enumerate())
            .map(|(k, p)| {
                let (i, on) = (k / CUT.len(), stands(k / CUT.len()));
                let q = path[i].0;
                let wide = 0.25 + 0.75 * on;
                (lerp(q.0, p.0, wide), lerp(q.1, p.1, wide), p.2 * on)
            })
            .collect();
        for (i, &(q, _)) in path.iter().enumerate().take(N) {
            if stands(i) + stands(i + 1) > 0.0 {
                fx.air(up(q, 20.0), What::Skin(skin.clone(), i, i + 1));
                if i % 3 == 0 {
                    fx.glow(up(q, 40.0), 70.0, col, 0.28 * left);
                    fx.puff(
                        up(polar(q, i as f64 * dmath::TAU / N as f64, 24.0), 8.0),
                        22.0,
                        DUST,
                        0.3 + 0.4 * (1.0 - left),
                        600 + i as u64,
                    );
                }
            }
        }
        // the boards it has passed glow after it
        for (k, w) in [(0.93, 0.20), (0.80, 0.14), (0.64, 0.08)] {
            fx.light().ring(me, r * k, 0.14 * r, col, w * left);
        }
    }
    fx.shock(me, 0.8 * side, seg(age, -0.30, 0.45), ring);
    fx.shock(me, 0.5 * side, seg(age, -0.05, 0.55), ring);
    fx.flash(up(me, 90.0), col, 2.0, 170.0, age);
}

/// A column of light bursting up out of the boards at `at`, whose ring colour is `side`: it stands behind who it lifts, who stays in full view.
fn column(fx: &mut Fx, (at, side): ((f64, f64), V3), high: f64, r: f64, col: V3, age: f64, seed: u64) {
    if !(0.0..0.5).contains(&age) {
        return;
    }
    let (u, left) = (eo(age / 0.12), 1.0 - seg(age, 0.12, 0.5));
    let w = r * (0.5 + 0.5 * left);
    // behind the ball: a shaft of it, hottest in its middle, its top torn into tongues that run out into the air
    let foot = (at.0, at.1 - 44.0);
    let high = high * (0.70 + 0.30 * u) * (0.55 + 0.45 * left);
    let tone = tones(col);
    const CUTS: usize = 7;
    // across it: how far out, its tone up to there
    let strips = [-1.0, -0.72, -0.42, -0.16, 0.16, 0.42, 0.72, 1.0];
    let face = [tone.shade, col, tone.light, tone.hot, tone.light, col, tone.shade];
    let flick = (age * 24.0) as u64;
    let pts: Vec<P3> = (0..=CUTS)
        .flat_map(|i| (0..strips.len()).map(move |j| (i as f64 / CUTS as f64, j)))
        .map(|(v, j)| {
            let tall = high * (0.62 + 0.38 * rnd(seed + 71, j as u64 + flick) + if j % 2 == 0 { 0.0 } else { 0.18 });
            // flung wide at its foot
            let half = 1.25 * w * (0.86 + 0.5 * (1.0 - v) * (1.0 - v) * (1.0 - v));
            (foot.0 + half * strips[j], foot.1, 2.0 + tall * v)
        })
        .collect();
    let shaft = Skin {
        pts: pts.into(),
        across: strips.len(),
        cols: (0..CUTS).flat_map(|_| face).collect(),
        a: (2.0 * left).min(1.0),
        fade: 0.35,
        laid: Laid::default(),
    };
    fx.air(up(foot, 0.0), What::Skin(shaft, 0, CUTS));
    let ring = 1.0 - left;
    fx.ring3(
        up(at, 4.0 + 60.0 * u * ring),
        94.0 + 26.0 * ring,
        9.0 * left,
        side,
        left,
    );
    star_of_light(fx, at, 150.0, seg(age, 0.0, 0.5), col, seed + 5);
    fx.glow(up(foot, 0.6 * high), 100.0, col, 0.5 * left);
    fx.flash(up(at, 70.0), col, 1.5, 110.0, age);
    for i in 0..7u64 {
        // splinters carried up with it
        let an = i as f64 * dmath::TAU / 7.0 + rnd(seed, i);
        let h = (60.0 + 330.0 * rnd(seed, 10 + i)) * eo(age / 0.5) * 0.6;
        let q = polar(at, an, 58.0 + 20.0 * rnd(seed, 20 + i));
        let k = 4.5 * left + 1.0;
        let mut bit = Tool::new(Place::facing(up(q, h), an + 9.0 * age));
        bit.slab(
            &[
                (-1.6 * k, -0.5 * k),
                (1.2 * k, -0.8 * k),
                (1.5 * k, 0.5 * k),
                (-0.6 * k, 0.9 * k),
            ],
            tone.light,
        );
        fx.tool(bit);
    }
}

// ---- the great bolt

/// One layer of a great bolt along `pts`, `w` wide, jagged: the same `flick` is the same way, so its layers lie in one
/// another.
fn strand(fx: &mut Fx, pts: &[P3], w: f64, col: V3, core: f64, flick: u64) {
    let mut line: Vec<(P3, f64)> = Vec::new();
    for (i, q) in pts.windows(2).enumerate() {
        const N: u64 = 4;
        for j in 0..N {
            let u = j as f64 / N as f64;
            let off = |k: u64| {
                if j == 0 {
                    0.0
                } else {
                    34.0 * (rnd(flick * 131 + i as u64 * 17 + k, j) - 0.5)
                }
            };
            let at = (
                lerp(q[0].0, q[1].0, u) + off(1),
                lerp(q[0].1, q[1].1, u) + off(2),
                lerp(q[0].2, q[1].2, u) + 1.2 * off(3),
            );
            line.push((at, w / 2.0 * (0.75 + 0.5 * rnd(flick + 5, i as u64 * 7 + j))));
        }
    }
    if let Some(&last) = pts.last() {
        line.push((last, 0.3 * w));
    }
    fx.band(
        Band {
            pts: line.into(),
            col,
            core,
            ink: core == 0.0,
            a: 1.0,
        },
        2,
    );
}

/// Chain: a great bolt jumps along the touching row, forking into the boards, with a flash at each it goes through; the
/// last one flies 3.
pub(super) fn bolt(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, col: V3, age: f64, t: f64) {
    if !(-0.08..0.75).contains(&age) {
        return;
    }
    let me = scene.at(s.from);
    let row: Vec<(f64, f64)> = std::iter::once(me)
        .chain(links(s).into_iter().map(|q| scene.at(q)))
        .collect();
    let flick = (t * 22.0) as u64;
    let left = 1.0 - seg(age, 0.22, 0.48);
    let tone = tones(col);
    // over the balls' tops and down onto each; in a row toward the camera, past them from side to side
    let mut pts: Vec<P3> = Vec::new();
    for (i, w) in row.windows(2).enumerate() {
        let by = if dmath::cos(angle(w[0], w[1])).abs() < 0.5 {
            if i % 2 == 0 { 54.0 } else { -54.0 }
        } else {
            0.0
        };
        let on = |q: (f64, f64), x: f64| up((q.0 + x, q.1 - 20.0), if x == 0.0 { 78.0 } else { 58.0 });
        if i == 0 {
            pts.push(on(w[0], -by));
        }
        let mid = along(w[0], w[1], 0.5);
        pts.push(up((mid.0 + 1.3 * by, mid.1 - 6.0), if by == 0.0 { 96.0 } else { 50.0 }));
        pts.push(on(w[1], by));
    }
    let reach = seg(age, -0.08, 0.0);
    if left > 0.0 && pts.len() > 1 {
        let n = ((pts.len() - 1) as f64 * reach).ceil() as usize;
        let pts = &pts[..=n.max(1).min(pts.len() - 1)];
        let live = 0.35 + 0.65 * left;
        strand(fx, pts, 34.0 * live, tone.shade, 0.0, flick);
        strand(fx, pts, 23.0 * live, col, 0.0, flick);
        strand(fx, pts, 9.0 * live, WHITE, 1.0, flick);
        for q in pts {
            fx.glow(*q, 80.0, col, 0.3 * left);
        }
        if age >= 0.0 {
            // the forks strike the boards beside the row
            for (i, w) in row.windows(2).enumerate() {
                let way = angle(w[0], w[1]);
                for (k, turn) in [(0u64, 1.2), (1, -1.1)] {
                    let r = |m: u64| rnd(flick / 2 + i as u64 * 19 + k * 5, m);
                    let from = pts[(2 * i + 1 + (k % 2) as usize).min(pts.len() - 1)];
                    let to = polar((from.0, from.1), way + turn + 0.6 * (r(1) - 0.5), 100.0 + 70.0 * r(2));
                    let knee = along((from.0, from.1), to, 0.55);
                    let fork = [from, up(knee, 66.0), up(to, 3.0)];
                    strand(fx, &fork, 13.0 * left, col, 0.0, flick + 11 + k);
                    strand(fx, &fork, 5.0 * left, WHITE, 1.0, flick + 11 + k);
                    fx.light().disc(to, 15.0, tone.light, 0.5 * left);
                    fx.scorch(to, 22.0, left, 40 + k);
                }
            }
        }
    }
    for (i, &q) in row.iter().enumerate().skip(1) {
        let age = age - 0.03 * (i - 1) as f64;
        star_of_light(fx, q, 150.0, seg(age, 0.0, 0.5), col, 60 + i as u64);
        rays(
            fx,
            behind(touch(q, angle(row[i - 1], q)), 60.0),
            105.0,
            seg(age, 0.0, 0.25),
            col,
            70 + i as u64,
        );
        fx.flash(up(q, 90.0), col, 1.8, 120.0, age);
        if (0.0..0.4).contains(&age) {
            // it crackles round each a moment longer
            let a0 = rnd(flick, i as u64) * dmath::TAU;
            let arc: Vec<P3> = (0..4)
                .map(|j| up(polar(q, a0 + 0.5 * f64::from(j), 72.0), 18.0 + 14.0 * f64::from(j)))
                .collect();
            fx.bolt(&arc, 6.0, tone.light, 1.0, flick + 3 * i as u64);
        }
    }
    fx.shock(me, 130.0, seg(age, 0.0, 0.4), scene.ring(p.who));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A surge that goes all round meets itself, stands on the boards and is no higher than it is told.
    #[test]
    fn a_surge_all_round_meets_itself() {
        let path: Vec<_> = (0..=20)
            .map(|i| {
                let an = f64::from(i % 20) * dmath::TAU / 20.0;
                (polar((350.0, 350.0), an, 200.0), (dmath::cos(an), dmath::sin(an)))
            })
            .collect();
        let skin = surge(&path, 60.0, 0.4, 0.6, &tones([90.0, 120.0, 250.0]), 3.7, 1.0);
        let n = CUT.len();
        assert_eq!(skin.pts.len(), 21 * n);
        assert_eq!(skin.cols.len(), 20 * (n - 1));
        assert_eq!(skin.pts[..n], skin.pts[20 * n..]);
        assert!(skin.pts.iter().all(|p| (0.0..=70.0).contains(&p.2)));
    }

    /// A pale fighter's special takes its side's light; one with a colour keeps its own.
    #[test]
    fn a_special_is_never_grey() {
        let c = strong([205.0, 205.0, 210.0], [255.0, 210.0, 0.0]);
        assert!(c[0] > c[2] + 60.0, "{c:?}");
        let c = strong([200.0, 40.0, 40.0], [0.0, 80.0, 255.0]);
        assert!(c[0] > 200.0 && c[2] < 90.0, "{c:?}");
    }
}
