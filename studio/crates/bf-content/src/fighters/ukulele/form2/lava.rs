//! FLOOR IS LAVA drawn: cracks, the volcano behind the top post, the floor that sinks, four rocks, the slow fat red wave, the
//! board that burns away, the enemy as a surfboard, and the blue wave that puts it all out.

use bf_core::dmath::{self, PI, TAU};
use bf_core::surfing::{Kind, Wave};
use bf_picture::camera::V3;
use bf_picture::img::Img;

use super::ink::{Fit, INK, Mask, P2, Pen, W2, lerp, mix, puff, px, rnd, sprite, ss};
use super::rider::Stance;
use super::scene::{Scene, add, from_screen, mul};
use super::story::Lava;
use super::water::{Dot, Sheet, near};

pub(super) const HOT: V3 = [255.0, 196.0, 60.0];
pub(super) const RED: V3 = [244.0, 104.0, 20.0];
const FLOW: V3 = [232.0, 88.0, 24.0];
const LOW: V3 = [184.0, 44.0, 20.0];
const CRUST: V3 = [58.0, 40.0, 48.0];
const CRUST_L: V3 = [112.0, 68.0, 64.0];
const EDGE: V3 = [40.0, 8.0, 14.0];
const COAL: V3 = [46.0, 42.0, 54.0];
const COAL_L: V3 = [84.0, 76.0, 92.0];
/// The canvas as far as it is lava, and where the rocks are (ring units).
const FLOOR: f64 = 2.97;
const SPOT: f64 = 1.45;

// (the engine's beats, `brain::ukulele::lava`)
const ERUPT: f64 = 2.0;
const STUMP: f64 = 5.0;
const LOOK: f64 = 6.0;
const RIDE: f64 = 7.0;
const HISS: f64 = 10.0;

/// The lava that is in the picture; `true` while it is hot.
fn now<'a>(s: &Scene<'a>) -> Option<(&'a Lava, f64)> {
    let d = s.st.lava(s.t)?;
    let b = d.since(s.t);
    (b < 24.0).then_some((d, b))
}

fn rock_at(i: usize) -> W2 {
    [[-SPOT, -SPOT], [SPOT, -SPOT], [SPOT, SPOT], [-SPOT, SPOT]][i % 4]
}

/// When the lava went out: at the hiss, or when something ended it.
fn out(d: &Lava) -> f64 {
    d.hiss.map_or(d.end, |h| h.0)
}

/// The blue wave that ends it, or washes the black rock away.
pub(super) fn blue(s: &Scene<'_>, d: &Lava) -> Option<Wave> {
    let (_, _, from, to) = d.ride?;
    let ta = d.at(HISS) + 0.12 * d.beat;
    let side = i64::from(to[0] - from[0] < to[1] - from[1]);
    // (it comes against them, from the lower side: so the picture mirrors a wave from above)
    let _ = side;
    let up = add(to, mul(from_screen(0.0, 1.0), 0.2));
    Some(Wave {
        kind: Kind::Axe,
        side: i64::from(s.foe[0] < s.foe[1]),
        ta,
        beat: d.beat,
        aim: up,
        ram: false,
        fell: Some(ta),
        calm: None,
    })
}

/// How far down the ring the next wave has washed the black rock away: its crest, as a wave.
fn washed<'a>(s: &Scene<'a>, d: &Lava) -> Option<&'a super::story::Surf> {
    s.st.surfs.iter().find(|w| w.w.ta > d.end)
}

fn ring_poly(s: &Scene<'_>, a: f64) -> Mask {
    Mask::poly(&[[-a, -a], [a, -a], [a, a], [-a, a]].map(|q| s.px(q, 0.0)))
}

/// The floor: its cracks, the lava, the black rock it leaves.
pub(super) fn floor(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some((d, b)) = now(s) else { return };
    let mid = s.px([0.0, 0.0], 0.0);
    if b < ERUPT + 0.3 {
        cracks(s, pen, ss(0.0, ERUPT, b), b);
    }
    if b < ERUPT {
        return;
    }
    let all = ring_poly(s, FLOOR);
    let cold = (s.t - out(d)) / d.beat;
    if cold < 0.0 {
        // the floor goes, from the middle out
        let u = ss(ERUPT, ERUPT + 0.55, b);
        let hole = if u < 1.0 {
            let (rx, ry) = (230.0 * u, 200.0 * u);
            all.only(|x, y| {
                let (dx, dy) = ((x as f64 - mid.0) / rx.max(1.0), (y as f64 - mid.1) / ry.max(1.0));
                let g = dmath::atan2(dy, dx);
                dx * dx + dy * dy < 1.0 + 0.16 * dmath::sin(7.0 * g) + 0.1 * dmath::sin(13.0 * g)
            })
        } else {
            all.clone()
        };
        pen.put(&hole, FLOW);
        pen.put(&hole.rim(0, 9), LOW);
        // slow streaks, dark and bright
        for i in 0..26u64 {
            let at = [
                FLOOR * (2.0 * rnd(i, 1) - 1.0) * 0.95,
                FLOOR * (2.0 * rnd(i, 2) - 1.0) * 0.95,
            ];
            let slide = 0.5 * dmath::sin(0.9 * s.t + i as f64);
            let c = s.px([at[0] + slide * 0.7, at[1] - slide * 0.7], 0.0);
            let l = 6.0 + 13.0 * rnd(i, 3);
            let m = Mask::line(&[(c.0 - l, c.1), (c.0 + l, c.1)], if i % 3 == 0 { 2.2 } else { 1.4 });
            pen.put(&m.and(&hole), if i % 3 == 0 { HOT } else { LOW });
        }
        for i in 0..5u64 {
            // a bubble, and it bursts
            let g = (s.t * 0.9 + 0.37 * i as f64).rem_euclid(1.0);
            let n = (s.t * 0.9 + 0.37 * i as f64).floor() as u64;
            let at = [2.6 * (2.0 * rnd(i, 7 + n) - 1.0), 2.6 * (2.0 * rnd(i, 11 + n) - 1.0)];
            let c = s.px(at, 0.0);
            if g < 0.8 {
                pen.obj(
                    &Mask::ell(c, 7.0 * g, 5.5 * g, 0.0).and(&hole),
                    RED,
                    Some(HOT),
                    (1, 2),
                    0,
                );
            } else {
                pen.put(
                    &Mask::ell(c, 8.0, 4.0, 0.0)
                        .minus(&Mask::ell(c, 6.0, 2.6, 0.0))
                        .and(&hole),
                    HOT,
                );
            }
        }
        for i in 0..4 {
            rock(s, pen, d, i, b);
        }
        return;
    }
    // black rock, from where the two waves met; then the next wave takes it
    let wave = washed(s, d);
    if wave.is_some_and(|w| s.t > w.w.ta + 1.6 * d.beat) || cold > 9.0 {
        return;
    }
    let left = match wave {
        Some(w) if s.t > w.w.from() => {
            let c = w.w.crest(s.t);
            let edge = FLOOR;
            if c >= edge {
                return;
            }
            let c = c.max(-edge);
            all.and(&Mask::poly(
                &[(c, -edge), (edge, -edge), (edge, edge), (c, edge)].map(|(a, v)| s.px(w.w.at(a, v), 0.0)),
            ))
        }
        _ => all,
    };
    pen.put(&left, COAL);
    let heat = 1.0 - ss(0.2, 2.4, cold);
    let col = mix([28.0, 24.0, 34.0], HOT, heat);
    crust(s, &left, pen, col);
    if cold > 0.9 {
        let at = d.hiss.map_or([0.0, 0.0], |h| h.1);
        let c = s.px(at, 0.0);
        let grown = super::ink::pop(((cold - 0.9) / 0.35).clamp(0.0, 1.0));
        let mut there = Vec::new();
        Pen::noting(&mut there).put(&left.and(&Mask::ell(c, 2.0, 2.0, 0.0)), INK);
        if !there.is_empty() {
            sprite("seedling").draw(pen, &Fit::at((c.0, c.1 - 6.0 * grown)).scaled(grown.max(0.05)));
        }
    }
}

/// The cracks in cold crust: a net of lines on the floor.
fn crust(s: &Scene<'_>, on: &Mask, pen: &mut Pen<'_>, col: V3) {
    let n = 6i64;
    let node = |i: i64, j: i64| -> P2 {
        let seed = (i * 17 + j * 5 + 400) as u64;
        let step = 2.0 * FLOOR / n as f64;
        let q = [
            -FLOOR + step * (i as f64 + 0.7 * (rnd(seed, 1) - 0.5)),
            -FLOOR + step * (j as f64 + 0.7 * (rnd(seed, 2) - 0.5)),
        ];
        s.px(q, 0.0)
    };
    for i in 0..=n {
        for j in 0..=n {
            let seed = (i * 31 + j * 7) as u64;
            for (di, dj) in [(1, 0), (0, 1)] {
                if i + di <= n && j + dj <= n && rnd(seed, 3 + di as u64) < 0.72 {
                    pen.put(&Mask::line(&[node(i, j), node(i + di, j + dj)], 1.8).and(on), col);
                }
            }
        }
    }
}

/// The canvas cracks open: `u` from 0 to 1.
fn cracks(s: &Scene<'_>, pen: &mut Pen<'_>, u: f64, b: f64) {
    let glow = 0.6 + 0.4 * dmath::sin(9.0 * b);
    for i in 0..7u64 {
        let g0 = TAU * (i as f64 + 0.6 * rnd(i, 1)) / 7.0;
        let mut q = [0.0, 0.0];
        let mut pts = vec![s.px(q, 0.0)];
        let steps = 7;
        for j in 1..=steps {
            let far = 0.55 * f64::from(j).min(u * 7.6);
            let g = g0 + 0.55 * (rnd(i, 10 + j as u64) - 0.5) * 2.0;
            let v = (0.55f64).min((u * 7.6 - f64::from(j - 1)).clamp(0.0, 1.0) * 0.55);
            let _ = far;
            q = [q[0] + v * dmath::cos(g), q[1] + v * dmath::sin(g)];
            if q[0].abs() > FLOOR || q[1].abs() > FLOOR {
                break;
            }
            pts.push(s.px(q, 0.0));
        }
        pen.put(&Mask::line(&pts, 2.0 + 5.0 * u), EDGE);
        pen.put(&Mask::line(&pts, 1.0 + 2.6 * u), mix(RED, HOT, glow));
    }
}

/// Rock `i`: a flat black island; it glows before it sinks.
fn rock(s: &Scene<'_>, pen: &mut Pen<'_>, d: &Lava, i: usize, b: f64) {
    let up = super::ink::pop(((b - ERUPT - 0.05 * i as f64) / 0.4).clamp(0.0, 1.0));
    let sunk = d.sinks.iter().find(|x| x.1 == i).map(|x| x.0);
    // (it is the enemy's now, and it is the next one to go)
    let which = d.rocks.iter().position(|&r| r == i).filter(|&n| n < 2);
    let due = which.map(|n| d.at(3.0 + n as f64));
    let down = sunk.map_or(0.0, |t| ss(t, t + 0.45, s.t));
    if up <= 0.0 || down >= 1.0 {
        return;
    }
    let c = s.px(rock_at(i), 0.0);
    let warn = due.map_or(0.0, |t| ss(t - 0.9 * d.beat, t, s.t));
    let shiver = 1.4 * warn * dmath::sin(70.0 * s.t);
    let c = (c.0 + shiver, c.1 + 16.0 * down + 14.0 * (1.0 - up));
    let k = 1.0 - 0.25 * down;
    let plan = |rx: f64, ry: f64, y: f64| -> Vec<P2> {
        const AT: [f64; 8] = [0.3, 0.95, 1.7, 2.45, 3.35, 4.1, 4.75, 5.6];
        AT.iter()
            .enumerate()
            .map(|(j, g)| {
                let r = 0.93 + 0.12 * rnd((i * 9 + j) as u64, 4);
                (c.0 + rx * r * k * dmath::cos(*g), c.1 + y + ry * r * k * dmath::sin(*g))
            })
            .collect()
    };
    let foot = c.1 + 12.0;
    // the glow round its foot
    pen.put(
        &Mask::ell((c.0, foot - 3.0), 49.0 * k, 22.0 * k, 0.0),
        if warn > 0.0 {
            mix(LOW, HOT, 0.5 + 0.5 * dmath::sin(26.0 * s.t))
        } else {
            LOW
        },
    );
    let side = Mask::poly(&plan(43.0, 18.0, 10.0)).or(&Mask::poly(&plan(43.0, 18.0, 4.0)));
    let clip = |m: Mask| m.only(|_, y| (y as f64) < foot + 9.0 - 26.0 * down);
    pen.obj(&clip(side), [30.0, 26.0, 36.0], None, (0, 0), 1);
    pen.put(&clip(Mask::poly(&plan(43.0, 18.0, 0.0))), COAL);
    pen.put(&clip(Mask::poly(&plan(31.0, 11.0, -2.0))), COAL_L);
}

/// The profile of the lava wave: ahead of its crest (its own widths), height; which part: 0 crust, 1 its roll, 2 under it, 3
/// its hot face, 4 its toe.
const WAVE: [(f64, f64, u8); 13] = [
    (-0.9, 0.0, 0),
    (-0.75, 0.35, 0),
    (-0.45, 0.8, 0),
    (0.0, 1.0, 1),
    (0.35, 0.98, 1),
    (0.62, 0.84, 1),
    (0.74, 0.62, 1),
    (0.7, 0.46, 2),
    (0.5, 0.42, 3),
    (0.36, 0.3, 3),
    (0.42, 0.14, 3),
    (0.62, 0.04, 4),
    (0.86, 0.0, 4),
];
/// Its height (pixels), its width and half its length (ring units).
const HIGH: f64 = 40.0;
const WIDE: f64 = 1.25;
const HALF: f64 = 1.95;

/// The plates of its crust: how near the place `(u, v)` is to a crack (0 on it).
fn plates(u: f64, v: f64) -> f64 {
    let (i, j) = (u.floor() as i64, v.floor() as i64);
    let (mut a, mut b) = (9.0f64, 9.0f64);
    for x in i - 1..=i + 1 {
        for y in j - 1..=j + 1 {
            let seed = ((x + 60) * 131 + (y + 60)) as u64;
            let (cx, cy) = (
                x as f64 + 0.15 + 0.7 * rnd(seed, 1),
                y as f64 + 0.15 + 0.7 * rnd(seed, 2),
            );
            let d = dmath::hypot(u - cx, v - cy);
            if d < a {
                b = a;
                a = d;
            } else if d < b {
                b = d;
            }
        }
    }
    b - a
}

/// Where the red wave is, and how high (0..1): under the Ukulele, then under the enemy it surfs.
fn swell(d: &Lava, b: f64) -> f64 {
    ss(ERUPT + 0.1, ERUPT + 0.9, b) * (1.0 - ss(HISS, HISS + 0.35, b)) * f64::from(d.hiss.is_some() || b < HISS + 0.4)
}

/// The red wave, a slow fat roll of black plates.
pub(super) fn wave(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some((d, b)) = now(s) else { return };
    let k = swell(d, b);
    if k < 0.05 || s.t >= d.end {
        return;
    }
    let mid = if b < RIDE - 0.2 { s.me } else { s.foe };
    let side = i64::from(d.rocks[2] == 1);
    let at = |w: f64, v: f64| if side == 0 { [w, v] } else { [v, w] };
    let (w0, v0) = if side == 0 { (mid[0], mid[1]) } else { (mid[1], mid[0]) };
    let edge = FLOOR - 0.02;
    let n = 44;
    let roll = 1.1 * s.t;
    let columns: Vec<Vec<Dot>> = (0..=n)
        .map(|i| {
            let x = -1.0 + 2.0 * f64::from(i) / f64::from(n);
            let v = v0 + HALF * x;
            let h = k * (1.0 - x * x * x * x).max(0.0).sqrt() * (0.92 + 0.08 * dmath::sin(5.0 * v + 2.0 * s.t));
            WAVE.iter()
                .enumerate()
                .map(|(j, &(f, up, _))| {
                    // (its lip drips)
                    let drip = if j == 7 || j == 6 {
                        0.16 * rnd(((v * 7.0).floor() + 90.0) as u64, 4)
                    } else {
                        0.0
                    };
                    let q = at(
                        (w0 - 0.25 + WIDE * f * (0.55 + 0.45 * h)).clamp(-edge, edge),
                        v.clamp(-edge, edge),
                    );
                    let z = (up - drip).max(0.0) * h * HIGH / super::scene::UP;
                    Dot {
                        s: px(s.cam(), q, z),
                        near: near(s.cam(), q, z),
                        u: j as f64,
                        v,
                    }
                })
                .collect()
        })
        .collect();
    let all: Vec<P2> = columns.iter().flatten().map(|d| d.s).collect();
    let ext = |f: fn(&P2) -> f64, g: fn(f64, f64) -> f64, a: f64| all.iter().map(f).fold(a, g);
    let mut sheet = Sheet::new(
        ext(|p| p.0, f64::min, f64::MAX),
        ext(|p| p.1, f64::min, f64::MAX),
        ext(|p| p.0, f64::max, f64::MIN),
        ext(|p| p.1, f64::max, f64::MIN),
    );
    let ink = |u: f64, v: f64, _: i64, _: i64| {
        let part = WAVE[(u.floor() as usize).min(12)].2;
        Some(match part {
            0 | 1 => {
                let p = plates(1.75 * v, 0.62 * u - roll);
                if p < 0.09 {
                    HOT
                } else if p < 0.19 {
                    RED
                } else if u < 1.3 {
                    [40.0, 28.0, 36.0]
                } else if u > 5.4 {
                    CRUST_L
                } else {
                    CRUST
                }
            }
            2 => [110.0, 14.0, 20.0],
            3 => {
                if dmath::sin(26.0 * v + 3.0 * s.t) > 1.7 * (u - 8.0) / 3.0 - 0.7 {
                    [196.0, 40.0, 20.0]
                } else {
                    RED
                }
            }
            _ => HOT,
        })
    };
    for ab in columns.windows(2) {
        for j in 0..WAVE.len() - 1 {
            let q = [ab[0][j], ab[1][j], ab[1][j + 1], ab[0][j + 1]];
            sheet.facet([q[0], q[1], q[2]], &ink);
            sheet.facet([q[0], q[2], q[3]], &ink);
        }
    }
    sheet.outline(EDGE, 1, 0.5);
    sheet.draw(pen, 1.0);
    if b > HISS - 1.4
        && let Some(w) = blue(s, d)
    {
        super::water::wave(pen, s.cam(), &w, s.t, (s.t * 30.0) as i64);
    }
}

/// How high (pixels) the red wave has whoever rides it.
pub(super) fn high(d: &Lava, b: f64) -> f64 {
    0.62 * HIGH * swell(d, b)
}

/// The volcano: behind the ring, over the arena.
pub(super) fn volcano(s: &Scene<'_>, arr: &mut Img<f32>) {
    let Some((d, b)) = now(s) else { return };
    let cold = (s.t - out(d)) / d.beat;
    // up in four jolts, half a beat each; down again when it is out
    let mut up = 0.0;
    for i in 0..4 {
        up += 0.25 * super::ink::pop(((b - 0.5 * f64::from(i)) / 0.16).clamp(0.0, 1.0));
    }
    let up = up - ss(0.7, 2.0, cold);
    if up <= 0.01 {
        return;
    }
    let mut pen = Pen::on(arr);
    let (ox, oy) = (s.cam().cx - 180.0, s.cam().cy - 288.0);
    let base = 146.0;
    let y = |v: f64| v + 78.0 * (1.0 - up) + oy;
    let shiver = if b < ERUPT { 1.2 * dmath::sin(80.0 * s.t) } else { 0.0 };
    let at = |p: P2| (p.0 + ox + shiver, y(p.1));
    let clip = |m: Mask| m.only(|_, v| (v as f64) < base + oy);
    const L: [P2; 7] = [
        (112.0, 146.0),
        (124.0, 132.0),
        (133.0, 121.0),
        (141.0, 108.0),
        (148.0, 95.0),
        (155.0, 82.0),
        (160.0, 76.0),
    ];
    const C: [P2; 4] = [(166.0, 80.0), (175.0, 82.0), (184.0, 79.0), (190.0, 73.0)];
    const R: [P2; 6] = [
        (196.0, 84.0),
        (204.0, 98.0),
        (214.0, 112.0),
        (224.0, 125.0),
        (238.0, 137.0),
        (246.0, 146.0),
    ];
    let foot = 146.0 + 80.0;
    let mut all: Vec<P2> = vec![(112.0, foot)];
    all.extend(L);
    all.extend(C);
    all.extend(R);
    all.push((246.0, foot));
    let whole = clip(Mask::poly(&all.iter().map(|&p| at(p)).collect::<Vec<_>>()));
    // the light behind it
    let live = if cold < 0.0 {
        ss(ERUPT - 0.1, ERUPT + 0.1, b)
    } else {
        1.0 - ss(0.0, 0.5, cold)
    };
    if live > 0.0 {
        let c = at((176.0, 60.0));
        for (r, a) in [(84.0, 0.16), (56.0, 0.2), (34.0, 0.26)] {
            pen.glaze(&Mask::ell(c, r, 0.8 * r, 0.0), RED, a * live);
        }
    }
    pen.obj(&whole, [58.0, 44.0, 64.0], None, (0, 0), 1);
    let lit = Mask::poly(
        &[
            (112.0, foot),
            (112.0, 146.0),
            (124.0, 132.0),
            (133.0, 121.0),
            (141.0, 108.0),
            (148.0, 95.0),
            (155.0, 82.0),
            (160.0, 76.0),
            (150.0, 112.0),
            (138.0, 146.0),
            (132.0, foot),
        ]
        .map(at),
    );
    pen.put(&lit.and(&whole), [92.0, 70.0, 92.0]);
    let dark = Mask::poly(
        &[
            (190.0, 73.0),
            (196.0, 84.0),
            (204.0, 98.0),
            (214.0, 112.0),
            (224.0, 125.0),
            (238.0, 137.0),
            (246.0, 146.0),
            (246.0, foot),
            (222.0, foot),
            (208.0, 120.0),
        ]
        .map(at),
    );
    pen.put(&dark.and(&whole), [34.0, 24.0, 44.0]);
    if live > 0.0 {
        let flows: [&[P2]; 3] = [
            &[
                (168.0, 81.0),
                (163.0, 96.0),
                (166.0, 108.0),
                (156.0, 124.0),
                (158.0, 146.0),
            ],
            &[
                (176.0, 82.0),
                (180.0, 98.0),
                (174.0, 112.0),
                (182.0, 128.0),
                (180.0, 146.0),
            ],
            &[
                (185.0, 80.0),
                (192.0, 96.0),
                (198.0, 112.0),
                (206.0, 128.0),
                (212.0, 146.0),
            ],
        ];
        let run = ss(ERUPT, ERUPT + 1.2, b);
        for f in flows {
            let pts: Vec<P2> = f.iter().map(|&p| at((p.0, lerp(80.0, p.1, run)))).collect();
            pen.put(&Mask::line(&pts, 6.0).and(&whole), [196.0, 40.0, 20.0]);
            pen.put(&Mask::line(&pts, 3.6).and(&whole), RED);
            pen.put(&Mask::line(&pts, 1.2).and(&whole), HOT);
        }
        // the fountain: a great one, then it only simmers
        let force = 1.0 - 0.62 * ss(ERUPT + 0.9, ERUPT + 1.8, b);
        let c = at((176.0, 82.0));
        let flick = 5.0 * dmath::sin(37.0 * s.t);
        let h = (62.0 * force + flick) * live;
        pen.put(
            &Mask::poly(&[
                (c.0 - 11.0, c.1),
                (c.0 - 5.0, c.1 - 0.6 * h),
                (c.0, c.1 - h),
                (c.0 + 5.0, c.1 - 0.6 * h),
                (c.0 + 11.0, c.1),
            ]),
            RED,
        );
        pen.put(
            &Mask::poly(&[(c.0 - 6.0, c.1), (c.0, c.1 - 0.8 * h), (c.0 + 6.0, c.1)]),
            HOT,
        );
        for i in 0..14u64 {
            let g = (1.15 * s.t + rnd(i, 1)).rem_euclid(1.0);
            let vx = 70.0 * (2.0 * rnd(i, 2) - 1.0) * force;
            let q = (c.0 + vx * g, c.1 - h * 0.8 - force * (96.0 * g - 150.0 * g * g));
            let r = (2.0 + 3.6 * rnd(i, 3)) * live;
            pen.obj(
                &Mask::ell(q, r, r, 0.0),
                if i % 2 == 0 { RED } else { HOT },
                None,
                (0, 0),
                1,
            );
        }
        for i in 0..6u64 {
            let g = (0.4 * s.t + rnd(i, 6)).rem_euclid(1.0);
            let q = (c.0 + 26.0 * (2.0 * rnd(i, 7) - 1.0) * (0.4 + g), c.1 - 40.0 - 74.0 * g);
            puff(
                &mut pen,
                q,
                (8.0 + 12.0 * g) * live,
                [96.0, 82.0, 108.0],
                0.85 * (1.0 - g),
            );
        }
    }
}

/// Flames on the ends of its board, smoke from the enemy's bottom, the spray of a lava turn, steam.
pub(super) fn over(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some((d, b)) = now(s) else { return };
    let frame = (s.t * 15.0).floor() as u64;
    if (ERUPT + 0.4..RIDE - 0.4).contains(&b) && s.t < d.end {
        let st = stance(s, s.t).unwrap_or(Stance::STAND);
        let deck = super::rider::deck_under(s.me_px(), &st, s.size(s.me));
        for (u, n) in [(1.0, 0u64), (-1.0, 9)] {
            flame(pen, deck.p(u, 0.0), 1.0, frame + n);
        }
    }
    for p in d.pops.iter().skip(1) {
        // it jumps higher than it wanted to
        let age = s.t - p.t;
        if !(0.0..1.3).contains(&age) {
            continue;
        }
        let c = s.foe_px();
        if age < 0.35 {
            flame(pen, (c.0, c.1 + 23.0), 1.25, frame);
        }
        for i in 0..6u64 {
            let g = (age * 1.6 + i as f64 / 6.0).rem_euclid(1.0);
            let q = (c.0 + 7.0 * dmath::sin(5.0 * g + i as f64), c.1 + 22.0 - 30.0 * g);
            puff(
                pen,
                q,
                3.0 + 5.0 * g,
                [120.0, 110.0, 126.0],
                (1.0 - g) * (1.0 - ss(0.9, 1.3, age)),
            );
        }
        if age < 0.4 {
            splat(pen, s.px(p.from, 0.0), age / 0.4, 1.0, frame);
        }
    }
    for (t, at) in &d.carves {
        let age = s.t - t;
        if (0.0..0.42).contains(&age) {
            splat(pen, s.px(*at, 0.1), age / 0.42, 1.25, frame);
        }
    }
    if let Some((t, at, _)) = d.hiss {
        steam(s, pen, at, (s.t - t) / d.beat);
    }
}

fn flame(pen: &mut Pen<'_>, c: P2, k: f64, frame: u64) {
    let h = k * (13.0 + 7.0 * rnd(frame, 1));
    let x = k * 3.0 * (2.0 * rnd(frame, 2) - 1.0);
    let tongue = |w: f64, h: f64| {
        Mask::poly(&[
            (c.0 - w, c.1 + 1.0),
            (c.0 - 0.8 * w, c.1 - 0.4 * h),
            (c.0 - 0.3 * w, c.1 - 0.35 * h),
            (c.0 + x, c.1 - h),
            (c.0 + 0.5 * w, c.1 - 0.4 * h),
            (c.0 + 0.9 * w, c.1 - 0.55 * h),
            (c.0 + w, c.1 + 1.0),
        ])
    };
    pen.obj(&tongue(6.5 * k, h), RED, None, (0, 0), 1);
    pen.put(&tongue(3.6 * k, 0.62 * h), HOT);
}

/// Lava thrown up.
fn splat(pen: &mut Pen<'_>, c: P2, u: f64, k: f64, seed: u64) {
    let _ = seed;
    for i in 0..12u64 {
        let g = PI + PI * (i as f64 + rnd(i, 4)) / 12.0;
        let v = k * (30.0 + 26.0 * rnd(i, 5));
        let q = (
            c.0 + v * dmath::cos(g) * u * 1.2,
            c.1 + 1.5 * v * dmath::sin(g) * u + k * 66.0 * u * u,
        );
        let r = k * (4.4 - 3.2 * u) * (0.6 + 0.6 * rnd(i, 6));
        pen.obj(
            &Mask::ell(q, r, r, 0.0),
            if i % 3 == 0 { HOT } else { RED },
            None,
            (0, 0),
            1,
        );
    }
}

/// The two waves meet: a wall of steam.
fn steam(s: &Scene<'_>, pen: &mut Pen<'_>, at: W2, b: f64) {
    if !(0.0..2.4).contains(&b) {
        return;
    }
    let mut all: Vec<(P2, f64, f64)> = Vec::new();
    for i in 0..30u64 {
        let v = 2.0 * rnd(i, 1) - 1.0;
        let q = add(at, from_screen(3.3 * v, 0.5 * (rnd(i, 2) - 0.5) + 0.35 * (1.0 - v * v)));
        let late = 0.25 * rnd(i, 3);
        let u = ((b - late) / 1.9).clamp(0.0, 1.0);
        if u <= 0.0 || u >= 1.0 {
            continue;
        }
        let c = s.px(q, 0.3 + 5.5 * u * (0.5 + 0.8 * rnd(i, 4)));
        let r = (15.0 + 17.0 * rnd(i, 5)) * ss(0.0, 0.14, u) * (1.0 - 0.45 * u);
        all.push((c, r, 1.0 - ss(0.55, 1.0, u)));
    }
    all.sort_by(|a, b| b.0.1.total_cmp(&a.0.1));
    for &(c, r, a) in &all {
        if a > 0.6 {
            pen.put(&Mask::ell(c, r + 1.0, 0.9 * r + 1.0, 0.0), [120.0, 134.0, 160.0]);
        }
    }
    for &(c, r, a) in &all {
        pen.glaze(&Mask::ell(c, r, 0.9 * r, 0.0), [196.0, 208.0, 226.0], a);
    }
    for &(c, r, a) in &all {
        pen.glaze(
            &Mask::ell((c.0 - 0.18 * r, c.1 - 0.22 * r), 0.74 * r, 0.66 * r, 0.0),
            [250.0, 250.0, 252.0],
            a,
        );
    }
}

/// How the Ukulele stands: on less and less of a board, then on none, then on the enemy.
pub(super) fn stance(s: &Scene<'_>, t: f64) -> Option<Stance> {
    let d = s.st.lava(t).filter(|d| t < d.end)?;
    let b = d.since(t);
    // 84, 60, 36, 12 pixels
    let mut left = 1.0;
    for (i, to) in [0.68, 0.33, 0.02].into_iter().enumerate() {
        let at = 2.6 + 0.9 * i as f64;
        left = lerp(left, to, ss(at, at + 0.5, b));
    }
    if b < RIDE - 0.5 {
        let (p, q) = (s.was(s.k, t - 0.1), s.was(s.k, t + 0.1));
        let (x, y) = super::scene::on_screen(super::scene::sub(q, p));
        let nose = if dmath::hypot(x, y) > 0.02 && b < STUMP - 0.3 {
            dmath::atan2(0.86 * y, x) * 180.0 / PI
        } else {
            18.0
        };
        let sway = 8.0 * dmath::sin(TAU * b / 2.0);
        // it looks at what it stands on; it looks at the enemy
        let look = ss(STUMP, STUMP + 0.2, b);
        let at = ss(LOOK, LOOK + 0.2, b);
        let foe = super::scene::on_screen(super::scene::sub(s.was(1 - s.k, t), s.was(s.k, t)));
        let side = if foe.0 > 0.0 { 1.0 } else { -1.0 };
        return Some(Stance {
            nose,
            roll: sway,
            left,
            legs: 9.0 - 4.0 * look * (1.0 - at),
            lean: 0.32 * look * (1.0 - at) + 0.26 * side * at,
            ..Stance::STAND
        });
    }
    // on the enemy: feet only
    let turn = if b < HISS {
        0.3 * dmath::sin(PI * (b - RIDE))
    } else {
        0.0
    };
    Some(Stance {
        left: if b < HISS {
            -1.0
        } else {
            ss(HISS + 0.9, HISS + 1.2, b) * 2.0 - 1.0
        },
        legs: if b < RIDE { 12.0 } else { 7.0 },
        lean: turn,
        ..Stance::STAND
    })
}

/// How the enemy is squashed while it is a surfboard: wide, tall, how far it leans.
pub(super) fn board(s: &Scene<'_>) -> Option<(f64, f64, f64)> {
    let (d, b) = now(s)?;
    d.ride?;
    if !(RIDE..HISS).contains(&b) {
        return None;
    }
    let k = dmath::exp(-(b - RIDE).rem_euclid(1.0) / 0.2);
    Some((1.1 + 0.12 * k, 0.86 - 0.14 * k, 0.34 * dmath::sin(PI * (b - RIDE))))
}
