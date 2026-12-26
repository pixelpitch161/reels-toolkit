//! Light, and what is in the air: the lamp over the ring, the house lights over the crowd, cameras that go off, sparks from
//! the four posts, dust, snow or fireflies, and what comes down for the winner.

use bf_core::dmath;

use super::super::entrance::px::{
    Area, HI, Px, Smoke, WI, bayer, change, clamp01, f3, mixc, mul, put, rnd, star, steps,
};
use super::crowd::Crowd;
use super::hall::{Kit, Plane, hyp};
use super::letters::vivid;
use super::mood::{Air as Dust, Fall, Show};
use super::{INK, Now};
use crate::config::{H, W};
use crate::img::{Img, Rgb8};
use crate::scene::{CORNERS, POST_H, to_world};

/// A camera that goes off in the crowd: when, where, how big.
struct Flash {
    t: f64,
    at: (f64, f64),
    r: f64,
    near: bool,
}

/// How long a camera's flash is there.
const FLASH: f64 = 0.17;

/// Sparks that shoot up from the posts: since when, how long, whose colour the far and the near post have.
struct Burst {
    t: f64,
    long: f64,
    k: usize,
}

pub(super) struct Air {
    /// The light in the haze over the ring: the lamp's own, and the two weak ones from the sides.
    lamp: Vec<f32>,
    sides: Vec<[f32; 2]>,
    flashes: Vec<Flash>,
    bursts: Vec<Burst>,
    /// The tops of the four posts, in the order of [`CORNERS`].
    caps: [(f64, f64); 4],
    smoke: Smoke,
    /// How far from the ring's middle a pixel of the rows of seats is, for the light that walks up the rows.
    out: Vec<f32>,
}

/// A beam of light from `a` to `b`, `wide` at its two ends: how bright it is at a pixel. It falls over the canvas and the
/// fighters and is weaker than one step of a dither would be, so it is smooth: in steps it was a screen of dots over them.
fn beam((x, y): (i32, i32), (a, b): ((f64, f64), (f64, f64)), wide: (f64, f64), k: f64, fade: f64) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (px, py) = (f64::from(x) - a.0, f64::from(y) - a.1);
    let long = dx * dx + dy * dy;
    let u = (px * dx + py * dy) / long;
    if !(0.0..=1.0).contains(&u) {
        return 0.0;
    }
    let s = (px * dy - py * dx).abs() / long.sqrt();
    let s = s / (wide.0 + (wide.1 - wide.0) * u).max(0.1);
    (1.0 - s * s).max(0.0) * (1.0 - fade * u) * k
}

impl Air {
    /// `moves`: when a special comes, and whose.
    pub(super) fn new(kit: &Kit, crowd: &Crowd, moves: &[(f64, usize)], t_ko: f64, dur: f64) -> Air {
        let (mut lamp, mut sides) = (Vec::with_capacity(W * H), Vec::with_capacity(W * H));
        let top = |x: f64, y: f64| (x, y);
        for y in 0..HI {
            for x in 0..WI {
                let at = (x, y);
                let soft = |r: f64, y0: f64, k: f64, sy: f64| {
                    let d = hyp((f64::from(x) - 180.0) / r, (f64::from(y) - y0) / (r * sy));
                    let g = clamp01(1.0 - d);
                    g * g * k
                };
                let l = beam(at, (top(180.0, -46.0), top(180.0, 330.0)), (20.0, 150.0), 0.085, 0.75)
                    + beam(at, (top(180.0, -46.0), top(180.0, 300.0)), (8.0, 74.0), 0.07, 0.8)
                    + soft(86.0, -4.0, 0.30, 0.5)
                    + soft(30.0, 0.0, 0.55, 0.55);
                lamp.push(l as f32);
                sides.push(
                    [-30.0, 390.0]
                        .map(|x0| beam(at, (top(x0, 40.0), top(180.0, 330.0)), (8.0, 60.0), 0.05, 0.9) as f32),
                );
            }
        }
        // now and then a camera goes off; many do at the specials and at the K.O.
        let late = |i: i64, q: i64, mean: f64| -mean * dmath::ln(1.0 - 0.999 * rnd([i, q, 71]));
        let mut times: Vec<f64> = (0..26).map(|i| 3.0 + (dur - 3.0) * rnd([i, 0, 70])).collect();
        for (n, m) in moves.iter().enumerate() {
            times.extend((0..12).map(|i| m.0 + late(i, n as i64, 0.38)));
        }
        times.extend((0..70).map(|i| t_ko + late(i, 900, 0.9)));
        times.extend((0..10).map(|i| 1.7 + 1.6 * rnd([i, 1, 70])));
        let mut flashes: Vec<Flash> = times
            .into_iter()
            .enumerate()
            .map(|(i, t)| {
                let r = |q: i64| rnd([i as i64, q, 72]);
                let ((x, y), near) = crowd.someone(r(0));
                Flash {
                    t,
                    at: (x + r(1) * 8.0 - 4.0, y + 1.0 + r(2) * 6.0),
                    r: (3.0 + r(3) * 4.0).floor(),
                    near,
                }
            })
            .collect();
        flashes.sort_by(|a, b| a.t.total_cmp(&b.t));
        let mut bursts: Vec<Burst> = (moves.iter())
            .filter(|m| m.0 < t_ko)
            .map(|&(t, k)| Burst { t, long: 0.95, k })
            .collect();
        bursts.push(Burst {
            t: t_ko,
            long: 2.4,
            k: kit.win,
        });
        let caps = CORNERS.map(|[sx, sz]| {
            let p = kit.cam.wp(&[to_world(sx, sz, POST_H)])[0];
            (p.0, p.1 - 8.0)
        });
        let out = if kit.look.light == Show::Wave {
            // (the rows rise like a stair: a plane through their middles is near enough)
            let g = Plane::new(&kit.cam, 0.4);
            g.x.iter().zip(&g.z).map(|(x, z)| hyp(*x, *z) as f32).collect()
        } else {
            Vec::new()
        };
        Air {
            lamp,
            sides,
            flashes,
            bursts,
            caps,
            smoke: Smoke::new(8, [(30, 9, 1.0), (11, 4, 0.5), (5, 2, 0.2)]),
            out,
        }
    }

    /// The house lights on the crowd behind the ring, or on the crowd before it.
    pub(super) fn house(&self, img: &mut Rgb8, kit: &Kit, now: &Now, near: bool) {
        let look = kit.look;
        let t = now.t;
        let special = now.flare[0].max(now.flare[1]);
        let own = |k: usize| kit.light[if now.ko >= 0.0 { kit.win } else { k }];
        let mut bright = 1.0 + 0.35 * special;
        let pulse = dmath::exp(-t.rem_euclid(now.beat) / 0.14);
        match look.light {
            // a mirror ball: many small lights that crawl over everybody
            Show::Mirror => {
                for i in 0..26 {
                    let an = f64::from(i) * 2.399 + t * 0.35;
                    let r = 60.0 + f64::from((i * 47) % 260);
                    let y0 = if near { 566.0 } else { 92.0 };
                    let x = 180.0 + r * dmath::cos(an) * 0.95;
                    let y = y0 + (r - 150.0) * dmath::sin(an) * 0.55;
                    if (y >= 200.0) == near {
                        pool(
                            img,
                            (x, y),
                            (11.0, 6.5),
                            [255, 226, 160],
                            (0.95 + 0.35 * special) * 1.4,
                            3.0,
                        );
                    }
                }
                return;
            }
            // one curved band of light that walks from row to row
            Show::Wave => {
                let v = (t * 0.22).rem_euclid(1.0);
                let r = 6.4 + 5.6 * v;
                let k = (1.0 - v).sqrt() * (v * 8.0).min(1.0) * (0.95 + 0.5 * special);
                let rows = if near { (490, HI) } else { (0, 330) };
                change(img, Area::new(0, rows.0, WI, rows.1), |x, y, c| {
                    let d = (f64::from(self.out[y as usize * W + x as usize]) - r).abs();
                    let g = clamp01(1.0 - d / 0.55) * k;
                    let g = if g > 0.0 { steps(g, 5.0, x, y) } else { 0.0 };
                    light(c, look.lamp, g * 1.1, 0.10)
                });
                return;
            }
            Show::Pulse => bright *= 0.75 + 0.55 * pulse,
            Show::Cone => bright *= 0.55,
            Show::Pools | Show::Beams => {}
        }
        let u = t * 0.55;
        let s = |a: f64, b: f64| dmath::sin(u * a + b);
        let at = if near {
            [
                (92.0 + 70.0 * s(0.8, 4.0), 572.0 + 30.0 * s(1.3, 0.0)),
                (272.0 + 66.0 * s(0.95, 1.1), 576.0 + 32.0 * s(1.6, 2.0)),
            ]
        } else {
            [
                (96.0 + 66.0 * s(1.0, 0.0), 58.0 + 34.0 * s(1.7, 1.0)),
                (268.0 + 64.0 * s(0.9, 2.0), 62.0 + 36.0 * s(1.4, 0.0)),
            ]
        };
        for (k, at) in at.into_iter().enumerate() {
            pool(img, at, (59.0, 33.0), own(k), bright, 5.0);
        }
    }

    /// The cameras that go off just now.
    pub(super) fn cameras(&self, img: &mut Rgb8, t: f64, near: bool) {
        let from = self.flashes.partition_point(|f| f.t <= t - FLASH);
        for f in self.flashes[from..].iter().take_while(|f| f.t <= t) {
            if f.near == near {
                let u = (t - f.t) / FLASH;
                let r = (f.r * if u < 0.45 { 1.0 } else { 0.6 }).max(2.0) as i32;
                star(img, f.at.0, f.at.1, r, [255, 250, 240], 1.0 - 0.6 * u);
            }
        }
    }

    /// All light in the air, added to the picture before it blooms. `by`: how far the camera has shaken.
    pub(super) fn draw(&self, img: &mut Img<f64>, kit: &Kit, now: &Now, by: (i32, i32)) {
        let look = kit.look;
        let t = now.t;
        let since = t.rem_euclid(now.beat);
        // the lamp breathes with the hall, and near the end of a fight it beats like a heart
        let mut k = 1.0;
        if look.light == Show::Pulse {
            k *= 0.82 + 0.35 * dmath::exp(-since / 0.16);
        }
        k *= 1.0 + now.low * (0.35 + 0.55 * dmath::exp(-since / 0.15));
        let own = |k: usize| kit.light[if now.ko >= 0.0 { kit.win } else { k }];
        let lamp = look.beam.map(|v| v * 255.0 * k);
        let sides = [0, 1].map(|s| f3(own(s)).map(|v| v * k));
        // cold narrow beams that cross high over the ring
        let cold: Vec<_> = [(28.0, 0), (120.0, 0), (240.0, 1), (332.0, 1)]
            .into_iter()
            .enumerate()
            .filter(|_| look.light == Show::Beams)
            .map(|(i, (x, s))| {
                let end = x + 120.0 * dmath::sin(t * 0.5 + i as f64 * 1.7);
                (((x, -20.0), (end, 210.0)), f3(own(s)))
            })
            .collect();
        let drift = (t * 9.0) as i32;
        for y in 0..HI {
            for x in 0..WI {
                let (sx, sy) = ((x - by.0).clamp(0, WI - 1), (y - by.1).clamp(0, HI - 1));
                let i = sy as usize * W + sx as usize;
                let (l, s) = (f64::from(self.lamp[i]), self.sides[i].map(f64::from));
                let mut add: [f64; 3] = std::array::from_fn(|c| l * lamp[c] + s[0] * sides[0][c] + s[1] * sides[1][c]);
                if y < 214 {
                    for (way, c) in &cold {
                        let g = beam((sx, sy), *way, (3.0, 26.0), 0.20, 0.9);
                        if g > 0.0 {
                            add = std::array::from_fn(|i| add[i] + g * c[i]);
                        }
                    }
                }
                if add.iter().all(|v| *v <= 0.0) {
                    continue;
                }
                if look.air == Dust::Smoke {
                    // old smoke in the lamp's light
                    let q = self.smoke.at(sx + drift, sy) * 1.6;
                    add = add.map(|v| v * (0.75 + 0.9 * q));
                }
                let p = img.px_mut(x as usize, y as usize);
                for c in 0..3 {
                    p[c] += add[c];
                }
            }
        }
        self.sparks(img, kit, t, by);
        dust(img, look.air, look.nose, t);
    }

    /// The fountains of sparks on the four posts: at a special, and long ones for the winner.
    fn sparks(&self, img: &mut Img<f64>, kit: &Kit, t: f64, by: (i32, i32)) {
        const N: i64 = 330;
        for b in self.bursts.iter().filter(|b| (0.0..b.long + 1.0).contains(&(t - b.t))) {
            for (i, cap) in self.caps.iter().enumerate() {
                let c = kit.light[match i {
                    crate::scene::RED => 0,
                    crate::scene::BLUE => 1,
                    _ => b.k,
                }];
                let (cx, cy) = (cap.0 + f64::from(by.0), cap.1 + f64::from(by.1));
                for n in 0..N {
                    let r = |q: i64| rnd([n, q, 73]);
                    let from = (n as f64 / N as f64 + i as f64 * 0.13).rem_euclid(1.0) * b.long;
                    let (a, long) = (t - b.t - from, 0.5 + 0.6 * r(2));
                    if a <= 0.0 || a >= long {
                        continue;
                    }
                    let vx = (r(0) + r(3) + r(4) - 1.5) * 30.0;
                    let x = (cx + vx * a * (1.0 + 0.3 * a)) as i32;
                    let y = (cy - (80.0 + 92.0 * r(1)) * a + 105.0 * a * a) as i32;
                    let u = a / long;
                    let col = if u < 0.35 {
                        [255, 252, 236]
                    } else if u < 0.7 {
                        c
                    } else {
                        mul(c, 0.5)
                    };
                    add(img, (x, y), col, 1.0);
                    if r(5) > 0.55 && u < 0.6 {
                        add(img, (x + 1, y), col, 1.0);
                        add(img, (x, y - 1), col, 1.0);
                        add(img, (x + 1, y - 1), col, 0.5);
                    }
                }
                let age = t - b.t;
                let k = (age / 0.06).min(1.0) * (1.0 - (age - b.long + 0.15).max(0.0) / 0.3).max(0.0);
                shine(img, (cx, cy + 2.0), 19.0, mul(c, 0.9), 0.75 * k, 6.0);
                shine(img, (cx, cy + 1.0), 7.0, [255, 250, 236], 0.9 * k, 4.0);
            }
        }
    }

    /// What comes down for the winner, over the picture: `u` seconds after the K.O.; `there`, from 1 to 0, how much of it is
    /// still in the air. `paper`: the winner's own look has nothing of its own that falls.
    pub(super) fn fall(&self, img: &mut Rgb8, kit: &Kit, u: f64, there: f64, paper: bool) {
        let look = kit.look;
        let own = kit.light[kit.win];
        let col = kit.col[kit.win];
        if paper {
            for i in 0..230 {
                let r = |q: i64| rnd([i, q, 74]);
                let a = u - 0.15 - dmath::pow(r(1) * 4.6, 1.15);
                if a <= 0.0 || a >= 7.5 || r(9) > there {
                    continue;
                }
                let piece = Piece {
                    x: r(0) * 380.0 - 10.0,
                    v: 62.0 + 56.0 * r(2),
                    wag: 1.2 + 2.0 * r(3),
                    phase: 2.0 * dmath::PI * r(4),
                    wide: 4.0 + 9.0 * r(5),
                    c: (r(6) * 5.0) as usize,
                    shape: (r(7) * 3.0) as usize,
                };
                piece.draw(img, look.fall, a, (own, col, look.trim[2]));
            }
        }
        let Some(house) = look.streamers else {
            return;
        };
        let v = vivid(col, 255.0);
        let two = [
            (mixc(v, [255, 252, 240], 0.12), mul(v, 0.66)),
            (mixc(v, [255, 252, 240], 0.66), mixc(mul(v, 0.8), [255, 252, 240], 0.1)),
            (house, mul(house, 0.66)),
        ];
        for i in 0..26_i64 {
            let r = |q: i64| rnd([i, q, 75]);
            let b = u - 0.1 - 3.4 * r(1);
            if b < 0.0 || r(9) > there {
                continue;
            }
            let (x0, speed, long) = (6.0 + 348.0 * r(0), 105.0 + 55.0 * r(2), 44.0 + 52.0 * r(3));
            let (wide, often, phase) = (5.0 + 6.0 * r(4), 0.075 + 0.055 * r(5), 2.0 * dmath::PI * r(6));
            let w = 2 + i32::from(i % 4 == 0);
            let foot = speed * b;
            for y in ((foot - long) as i32).max(0)..(foot as i32).min(HI - 1) {
                let v = f64::from(y) - foot;
                let th = v * often + phase + b * 2.4;
                let x = (x0 + wide * dmath::sin(th) * (-v / 18.0).clamp(0.3, 1.0)) as i32;
                let front = dmath::cos(th) > -0.15;
                let (light, dark) = two[(i % 3) as usize];
                for j in -1..=w {
                    if j < 0 || j == w {
                        change(img, Area::new(x + j, y, x + j + 1, y + 1), |_, _, c| mul(c, 0.45));
                    } else if !front {
                        put(img, x + j, y, dark);
                    } else {
                        put(
                            img,
                            x + j,
                            y,
                            if j == 0 {
                                mixc(light, [255, 255, 250], 0.4)
                            } else {
                                light
                            },
                        );
                    }
                }
            }
        }
    }
}

/// One of the many small things that come down.
struct Piece {
    x: f64,
    v: f64,
    wag: f64,
    phase: f64,
    wide: f64,
    c: usize,
    shape: usize,
}

const FLAKES: [&[&str]; 3] = [
    &["..#..", "#.#.#", ".###.", "#.#.#", "..#.."],
    &["#.#", ".#.", "#.#"],
    &[
        "#..#..#", ".#.#.#.", "..###..", "#######", "..###..", ".#.#.#.", "#..#..#",
    ],
];

impl Piece {
    /// `a`: seconds since it began to fall. The colours: the winner's light, their own, the house's.
    fn draw(&self, img: &mut Rgb8, fall: Fall, a: f64, (own, col, house): (Px, Px, Px)) {
        let wave = |k: f64| dmath::sin(a * self.wag * k + self.phase);
        let slow = match fall {
            Fall::Gold | Fall::Flakes => 0.62,
            Fall::Silver => 0.9,
            Fall::Embers | Fall::Hats => 0.8,
            Fall::Paper => 1.0,
        };
        let far = if fall == Fall::Flakes {
            1.6 * wave(0.6)
        } else {
            wave(1.0)
        };
        let (x, y) = ((self.x + self.wide * far) as i32, (-8.0 + self.v * slow * a) as i32);
        if y > HI {
            return;
        }
        let block = |img: &mut Rgb8, w: i32, h: i32, c: Px| {
            for j in 0..h {
                for i in 0..w {
                    put(img, x + i, y + j, c);
                }
            }
        };
        match fall {
            Fall::Paper | Fall::Gold | Fall::Silver => {
                let c = match fall {
                    Fall::Paper => [
                        mixc(own, [255, 252, 240], 0.55),
                        own,
                        mul(col, 0.86),
                        mul(col, 0.62),
                        house,
                    ],
                    Fall::Gold => [[255, 226, 140], [240, 178, 62], [170, 112, 34], [255, 248, 214], own],
                    _ => [[236, 246, 244], [178, 200, 200], [112, 140, 140], [255; 3], own],
                }[self.c];
                let turn = dmath::sin(a * 3.5 * self.wag + self.phase);
                let (w, h) = [(3, 2), (2, 3), (4, 2)][self.shape];
                let w = ((f64::from(w) * turn.abs() + 0.4).round() as i32).max(1);
                let c = mul(c, if turn > 0.0 { 1.0 } else { 0.6 });
                block(img, w, h, c);
                for i in 0..w {
                    put(img, x + i, y + h, mul(c, 0.45));
                }
                if fall == Fall::Gold && turn > 0.93 {
                    for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                        put(img, x + dx, y + dy, [255, 252, 230]);
                    }
                }
            }
            Fall::Embers => {
                let b = 0.5 + 0.5 * dmath::sin(a * 14.0 + self.phase);
                let c = [[255, 236, 170], [255, 170, 60], [240, 92, 36], [150, 40, 26], own][self.c];
                block(img, 2, 2, mul(c, 0.6 + 0.4 * b));
                for j in 1..4 {
                    put(img, x, y - j, mul(c, 0.4));
                }
            }
            Fall::Flakes => {
                let c = [
                    [250, 253, 255],
                    [206, 230, 250],
                    [158, 196, 236],
                    [236, 248, 255],
                    mixc(own, [255, 252, 240], 0.55),
                ][self.c];
                for (j, row) in FLAKES[self.shape].iter().enumerate() {
                    for (i, _) in row.bytes().enumerate().filter(|(_, b)| *b == b'#') {
                        put(img, x + i as i32, y + j as i32, c);
                    }
                }
            }
            Fall::Hats => {
                let c = [[250, 244, 226], [226, 214, 186], own, mul(col, 0.86), [190, 176, 150]][self.c];
                let turn = dmath::sin(a * 5.0 + self.phase);
                let (w, h) = if turn > 0.3 {
                    (5, 3)
                } else if turn > -0.4 {
                    (4, 4)
                } else {
                    (6, 2)
                };
                block(img, w, h, mul(c, if turn > 0.0 { 1.0 } else { 0.72 }));
                for i in 0..w {
                    put(img, x + i, y + h, INK);
                }
                for i in 1..w - 1 {
                    put(img, x + i, y + h / 2, mul(c, 0.7));
                }
            }
        }
    }
}

/// What light does to a pixel: brighter, and a little of the light's own colour.
fn light(c: Px, col: Px, g: f64, tint: f64) -> Px {
    if g <= 0.0 {
        return c;
    }
    std::array::from_fn(|i| (f64::from(c[i]) * (1.0 + 0.85 * g) + g * f64::from(col[i]) * tint).min(255.0) as u8)
}

/// A soft round of light on the people.
fn pool(img: &mut Rgb8, (x, y): (f64, f64), (rx, ry): (f64, f64), col: Px, k: f64, n: f64) {
    change(img, Area::round(x, y, rx, ry), |i, j, c| {
        let d = hyp((f64::from(i) + 0.5 - x) / rx, (f64::from(j) + 0.5 - y) / ry);
        if d >= 1.0 {
            return c;
        }
        light(c, col, steps(clamp01((1.0 - d) * 3.2), n, i, j) * k, 0.11)
    });
}

/// Adds a colour to one pixel of the picture before it blooms.
fn add(img: &mut Img<f64>, (x, y): (i32, i32), c: Px, k: f64) {
    if (0..img.w as i32).contains(&x) && (0..img.h as i32).contains(&y) {
        for (p, v) in img.px_mut(x as usize, y as usize).iter_mut().zip(c) {
            *p += f64::from(v) * k;
        }
    }
}

/// [`glow`] for the picture before it blooms.
fn shine(img: &mut Img<f64>, (x, y): (f64, f64), r: f64, c: Px, k: f64, n: f64) {
    if k <= 0.0 {
        return;
    }
    for j in (y - r) as i32..=(y + r) as i32 {
        for i in (x - r) as i32..=(x + r) as i32 {
            let g = clamp01(1.0 - hyp(f64::from(i) - x, f64::from(j) - y) / r);
            let g = (g * g * k * n + bayer(i, j) * 0.95).floor() / n;
            if g > 0.0 {
                add(img, (i, j), c, g);
            }
        }
    }
}

/// What is in the air all the time.
fn dust(img: &mut Img<f64>, kind: Dust, nose: Px, t: f64) {
    let (n, col) = match kind {
        Dust::Haze => (46, nose),
        Dust::Embers => (80, [255, 150, 60]),
        Dust::Snow => (90, [214, 236, 255]),
        Dust::Gold => (80, [255, 208, 110]),
        Dust::Fireflies => (60, [170, 255, 176]),
        Dust::Smoke => return,
    };
    let (w, h) = (W as f64, H as f64);
    for i in 0..n {
        let r = |q: i64| rnd([i, q, 76]);
        let (x0, y0, z) = (r(0) * w, r(1) * h, 0.35 + 0.65 * r(2));
        let (phase, speed) = (2.0 * dmath::PI * r(3), 0.5 + 1.1 * r(4));
        let s = |f: f64| dmath::sin(t * f * speed + phase);
        let (x, y, b) = match kind {
            Dust::Haze => (
                x0 + 5.0 * t * z + 6.0 * s(0.7),
                y0 - 7.0 * t * z,
                (0.5 + 0.5 * s(2.2)) * z,
            ),
            Dust::Embers => {
                let y = (y0 - (26.0 + 34.0 * z) * t).rem_euclid(h);
                let b = (0.55 + 0.45 * s(9.0)) * (0.3 + 0.7 * y / h);
                (x0 + 9.0 * s(1.6) + 6.0 * t * z, y, b)
            }
            Dust::Snow => (
                x0 + 11.0 * s(0.8) + 8.0 * t * z,
                y0 + (20.0 + 26.0 * z) * t,
                0.45 + 0.55 * z,
            ),
            Dust::Gold => {
                let b = clamp01(s(4.0));
                (x0 + 8.0 * s(0.9), y0 + (7.0 + 12.0 * z) * t, b * b)
            }
            _ => {
                let up = dmath::cos(t * 0.62 * speed + 2.0 * phase);
                let b = dmath::pow(clamp01(s(1.9)), 1.5);
                (x0 + 16.0 * s(0.5), y0 + 12.0 * up - 4.0 * t * z, b)
            }
        };
        if b <= 0.12 {
            continue;
        }
        let (x, y) = (x.rem_euclid(w) as i32, y.rem_euclid(h) as i32);
        add(img, (x, y), col, b);
        if kind != Dust::Haze && z > 0.62 {
            add(img, (x + 1, y), col, b);
            add(img, (x, y + 1), col, 0.75 * b);
            add(img, (x + 1, y + 1), col, 0.5 * b);
        }
    }
}

/// The dark that falls over the hall near the end of a fight, from row `y0` on.
pub(super) fn dim(img: &mut Rgb8, y0: i32, k: f64) {
    if k > 0.0 {
        change(img, Area::new(0, y0, WI, HI), |_, _, c| mul(c, 1.0 - k));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lamp's light falls over the canvas and the fighters: in the steps of a dither it was a screen of dots there.
    #[test]
    fn a_beam_has_no_dots() {
        let g = |x: i32, y: i32| beam((x, y), ((180.0, -46.0), (180.0, 330.0)), (20.0, 150.0), 0.085, 0.75);
        assert!(g(180, 0) > g(180, 200) && g(180, 200) > 0.0);
        for y in 0..320 {
            for x in 0..WI - 1 {
                assert!((g(x, y) - g(x + 1, y)).abs() < 0.012, "{x} {y}");
            }
        }
    }
}
