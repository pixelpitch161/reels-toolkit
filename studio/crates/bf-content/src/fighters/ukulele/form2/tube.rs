//! HANG TEN drawn: the water leaves the ring, a ripple comes back; the stands get up and are a wall of water, the arena falls
//! away, the ring is a surfboard on the wave's face, then in its barrel; the tube shuts, and there is the arena again.
//!
//! The whole sea is one picture ([`sea`]): an opening in the water (its middle and its two radii go from beat to beat), the
//! evening sky in it, and all round it the wall, drawn out of the opening in long streaks. While the opening is larger than
//! the picture it is an open wave that comes from the left; when it has closed it is the barrel's far end.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, Tip};

use super::crab::{self, Mood};
use super::ink::{
    CREAM, Fit, INK, KOA, KOA_D, KOA_L, Mask, P2, PINK, Pen, WHITE, lerp, mix, rnd, spring, sprite, ss, star,
};
use super::rider::{self, Deck, Stance};
use super::scene::{Scene, U2, add, from_screen, mul, norm, on_screen, sub};
use super::story::{Tube, does};
use super::water::{self, BODY, DEEP, FOAM, FOAM_D, GLINT, Lump, MID, THIN};

// (the engine's beats, `brain::ukulele::tube`)
const TUNE_AT: f64 = 4.0;
const TOP: f64 = 7.0;
const BOTTOM: f64 = 9.0;
const ROPES: f64 = 10.5;
const BARREL: f64 = 12.0;
const DIP: f64 = 14.0;
const BONKS: [f64; 3] = [15.0, 16.0, 17.0];
const SHUTS: f64 = 18.0;
const LANDS: f64 = 18.5;
const SKY: f64 = 20.0;

/// The ring's corner posts: how far out, how high their tops are.
const POST: f64 = 3.24;
const POST_TOP: f64 = 1.48;

const DARK: V3 = [8.0, 38.0, 78.0];
const BANDS: [V3; 5] = [
    [74.0, 44.0, 112.0],
    [140.0, 64.0, 130.0],
    [216.0, 92.0, 124.0],
    [255.0, 150.0, 116.0],
    [255.0, 206.0, 140.0],
];
const SUN: V3 = [255.0, 244.0, 206.0];
const HALO: V3 = [255.0, 222.0, 150.0];
const SEA: V3 = [38.0, 88.0, 140.0];
/// Where the sun stands over the horizon (pixels).
const SUN_AT: P2 = (186.0, 98.0);

fn now<'a>(s: &Scene<'a>) -> Option<(&'a Tube, f64)> {
    let d = s.st.tube.as_ref()?;
    let b = d.since(s.t);
    let over = d.end.is_some_and(|e| s.t > e);
    (b >= 0.0 && !over).then_some((d, b))
}

/// The numbers of a table at `b`, eased from row to row; the first number of a row is its beat.
fn table<const N: usize>(rows: &[[f64; N]], b: f64) -> [f64; N] {
    let i = rows.partition_point(|r| r[0] <= b).clamp(1, rows.len() - 1);
    let (p, q) = (&rows[i - 1], &rows[i]);
    let u = ss(p[0], q[0], b);
    std::array::from_fn(|c| lerp(p[c], q[c], u))
}

/// How the ring lies on the water: `(beat, roll, pixels up, pixels right, pitch)`.
const RIDE: [[f64; 5]; 15] = [
    [4.0, 0.0, 0.0, 0.0, 0.0],
    [5.2, -2.0, 0.0, -8.0, 0.0],
    [6.2, 9.0, 14.0, 0.0, 1.0],
    [7.2, 11.0, 26.0, 6.0, 2.0],
    [8.2, 4.0, 10.0, 8.0, -5.0],
    [9.0, 0.0, -4.0, 0.0, 0.0],
    [9.4, -3.0, 6.0, -3.0, 0.0],
    [10.4, -9.0, 8.0, -8.0, 0.0],
    [11.2, -8.0, 8.0, -6.0, 0.0],
    [12.0, 2.0, 10.0, 0.0, 0.0],
    [13.0, -2.0, 10.0, 0.0, 0.0],
    [14.0, 1.0, 10.0, 0.0, 0.0],
    [14.6, 0.0, 6.0, 0.0, 7.0],
    [15.4, 0.0, 10.0, 0.0, 2.0],
    [17.4, 0.0, 14.0, 0.0, 0.0],
];

/// How the whole picture is tipped.
pub(super) fn tip(d: &Tube, t: f64) -> Option<Tip> {
    let b = d.since(t);
    if !(TUNE_AT..SKY).contains(&b) || d.end.is_some_and(|e| t > e) {
        return None;
    }
    let beat = d.beat;
    let [_, mut roll, mut up, dx, pitch] = table(&RIDE, b);
    // every blow under the deck kicks it
    for n in BONKS {
        let age = (b - n) * beat;
        if (0.0..0.14).contains(&age) {
            up += 7.0 * (1.0 - age / 0.14);
            roll += if n == BONKS[1] { 1.4 } else { -1.4 } * (1.0 - age / 0.14);
        }
    }
    if b > 17.4 {
        // out of the tube, through the air, and back onto its frame: it bounces twice
        let u = ss(17.4, 18.0, b);
        up = lerp(14.0, 40.0, u);
        if b > SHUTS {
            let v = ((b - SHUTS) / (LANDS - SHUTS)).min(1.0);
            up = 40.0 * (1.0 - v * v);
        }
        let hop = |a: f64, z: f64, h: f64| {
            let v = (b - a) / (z - a);
            if (0.0..1.0).contains(&v) {
                4.0 * h * v * (1.0 - v)
            } else {
                0.0
            }
        };
        up += hop(18.5, 18.95, 6.0) + hop(18.95, 19.25, 3.0);
    } else if b > BOTTOM {
        up += 1.5 * dmath::sin(PI * b);
    }
    Some(Tip {
        roll,
        dx,
        dy: -up,
        pitch,
    })
}

/// How far (pixels) whoever stands on the deck floats off it on the way down.
pub(super) fn floats(d: &Tube, t: f64) -> f64 {
    let b = d.since(t);
    if (TOP..BOTTOM).contains(&b) {
        24.0 * dmath::sin(PI * dmath::pow((b - TOP) / (BOTTOM - TOP), 1.4))
    } else {
        0.0
    }
}

/// How far the stands on the left get up, and how much light is on them: they are the crest of the wall.
pub(super) fn crowd(d: &Tube, t: f64, at: P2) -> Option<(f64, f64)> {
    let b = d.since(t);
    if !(2.6..7.2).contains(&b) {
        return None;
    }
    // from the far left on, one after the other
    let late = 1.4 * (at.0 / 360.0).clamp(0.0, 1.0);
    let up = ss(2.6 + late, 4.6 + late, b);
    let side = 1.0 - ss(150.0, 300.0, at.0);
    let wave = 1.0 + 0.12 * dmath::sin(0.05 * at.0 + 5.0 * b);
    Some((92.0 * up * side * wave, 1.1 * up * side))
}

/// When the sea is in the arena's place at `t`: how much of the arena is gone.
pub(super) fn at_sea(d: &Tube, t: f64) -> Option<f64> {
    let b = d.since(t);
    ((TUNE_AT..19.2).contains(&b) && d.end.is_none_or(|e| t <= e)).then(|| ss(4.2, 6.2, b) * (1.0 - ss(18.1, 18.8, b)))
}

/// The opening: `(beat, middle x, y, half its width, half its height)`.
const EYE: [[f64; 5]; 13] = [
    [4.0, 900.0, 330.0, 930.0, 2400.0],
    [4.4, 700.0, 330.0, 690.0, 1000.0],
    [5.0, 470.0, 300.0, 430.0, 470.0],
    [6.0, 372.0, 262.0, 296.0, 330.0],
    [7.0, 330.0, 236.0, 246.0, 262.0],
    [8.0, 300.0, 214.0, 214.0, 222.0],
    [9.0, 276.0, 196.0, 186.0, 190.0],
    [10.5, 236.0, 156.0, 128.0, 128.0],
    [12.0, 188.0, 101.0, 64.0, 44.0],
    [14.0, 186.0, 100.0, 60.0, 41.0],
    [16.0, 186.0, 98.0, 42.0, 28.0],
    [17.3, 186.0, 96.0, 24.0, 15.0],
    [18.0, 186.0, 96.0, 2.0, 1.4],
];

/// The evening in the opening, at a place of the picture: the sun at `sun`, the horizon 14 pixels under its middle; `run` is
/// how many bars of its light have come towards us.
pub(super) fn evening(x: f64, y: f64, sun: P2, run: f64) -> V3 {
    let r = dmath::hypot(x - sun.0, y - sun.1);
    let v = y - sun.1 - 14.0;
    if v < 0.0 {
        if r < 17.0 {
            return SUN;
        }
        if r < 21.0 {
            return HALO;
        }
        // (the bands are as high over the horizon in a large opening as in a small one)
        let u = 1.0 - (-v / 118.0).min(1.0);
        let i = [0.22, 0.42, 0.6, 0.78].iter().filter(|&&a| u > a).count();
        return BANDS[i];
    }
    if v < 1.6 {
        return BANDS[4];
    }
    // its light on the water: bars, longer and wider apart towards us
    let row = dmath::pow(v, 0.72);
    let bar = (row * 0.62 - run).rem_euclid(1.0) < 0.42;
    let half = 13.0 + 0.35 * v + 5.0 * dmath::sin(1.9 * row.floor() + TAU * run);
    if bar && (x - sun.0).abs() < half && v < 90.0 {
        return if v < 40.0 { HALO } else { BANDS[3] };
    }
    if v < 16.0 { mix(SEA, BANDS[2], 0.25) } else { SEA }
}

/// An opening in the water, and how the water runs round it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Eye {
    /// Its middle, half its width and half its height.
    pub(super) c: P2,
    pub(super) r: P2,
    /// How far the water has run past, in dashes; how far the streaks are wound round it.
    pub(super) flow: f64,
    pub(super) wound: f64,
    /// How large it breathes, and the phases of the little waves along its rim: three slow ones, two slow ones, nine quick ones.
    pub(super) breath: f64,
    pub(super) phase: [f64; 3],
}

const LINES: f64 = 34.0;

impl Eye {
    fn mean(&self) -> f64 {
        (self.r.0 * self.r.1).sqrt()
    }

    /// Pixels of water for one step of its colours.
    fn step(&self) -> f64 {
        46.0 + 0.42 * self.mean().min(330.0)
    }

    /// In the opening: how many pixels inside its rim a place is. On the wall: its colour.
    pub(super) fn at(&self, fx: f64, fy: f64) -> Result<f64, V3> {
        let mean = self.mean();
        let (ex, ey) = ((fx - self.c.0) / self.r.0, (fy - self.c.1) / self.r.1);
        let g = dmath::atan2(ey, ex);
        // (a lip that hangs over at the top right, and little waves along the rim)
        let [slow, two, quick] = self.phase;
        let lip = 0.07 * dmath::sin(g + 0.9 + 0.3 * dmath::sin(slow)) + 0.035 * dmath::sin(3.0 * g + two);
        let edge = 1.0 + self.breath + lip + (1.1 / mean) * dmath::sin(9.0 * g - quick);
        let rho = dmath::hypot(ex, ey) / edge;
        if rho < 1.0 {
            return Ok((1.0 - rho) * mean);
        }
        let step = self.step();
        let v = (rho - 1.0) * mean / step;
        // long streaks drawn out of the opening, a little round it
        let turn = g / TAU * LINES + 2.6 * dmath::ln(1.0 + v) + self.wound;
        let line = turn.floor();
        let u = turn - line;
        let seed = line.rem_euclid(LINES) as u64;
        let w = v * (1.0 + 0.34 * (rnd(seed, 1) - 0.5));
        let part = [0.3, 0.8, 1.6, 3.4].iter().filter(|&&a| w > a).count();
        const WALL: [V3; 5] = [THIN, MID, BODY, DEEP, DARK];
        // (some of the streaks are a tone lighter all the way)
        let part = if part > 1 && rnd(seed, 5) < 0.3 { part - 1 } else { part };
        let mut col = WALL[part];
        // a line that thins to nothing far out, broken where the water runs
        let wide = (2.4 / ((mean + v * step) * TAU / LINES)).min(0.45);
        let dash = (1.1 * dmath::ln(1.0 + v) - self.flow + 1.7 * rnd(seed, 2)).rem_euclid(1.0);
        if u < wide && dash < 0.74 {
            col = [GLINT, THIN, MID, BODY, DEEP][part];
        }
        let rim = (rho - 1.0) * mean;
        Err(if rim < 1.3 {
            INK
        } else if rim < 5.0 && u > 0.5 {
            GLINT
        } else {
            col
        })
    }
}

/// What the rim of the opening does to what is seen in it, `rim` pixels inside: its white lip, and the shade under that.
pub(super) fn lip(rim: f64, col: V3) -> V3 {
    if rim < 3.2 {
        FOAM
    } else if rim < 6.0 {
        mix(col, DARK, 0.35)
    } else {
        col
    }
}

/// How fast the water runs past, in streak lengths a beat: a table's worth of table.
fn run(b: f64) -> f64 {
    // (the sum of the speeds up to `b`)
    const V: [[f64; 2]; 9] = [
        [4.0, 0.0],
        [6.0, 0.4],
        [7.0, 1.0],
        [8.0, 1.6],
        [9.0, 4.0],
        [11.0, 7.4],
        [13.0, 11.2],
        [15.0, 14.2],
        [19.0, 23.0],
    ];
    table(&V, b)[1]
}

/// The sea in the arena's place.
pub(super) fn sea(s: &Scene<'_>, arr: &mut Img<f32>) {
    let Some((d, b)) = now(s).filter(|x| at_sea(x.0, s.t).is_some()) else {
        return;
    };
    let t = s.t;
    // the arena goes down past us while the ring is lifted off it
    let down = 720.0 * dmath::pow(((b - 6.1) / 1.5).clamp(0.0, 1.0), 2.0);
    let shift = down.round() as usize;
    let was = if b < SHUTS && shift < H {
        Some(arr.clone())
    } else {
        None
    };
    let [_, cx, cy, rx, ry] = table(&EYE, b.min(SHUTS));
    let eye = Eye {
        c: (cx, cy),
        r: (rx, ry),
        flow: 0.5 * run(b),
        wound: 0.18 * b,
        breath: 0.02 * dmath::sin(2.0 * PI * b / 4.0),
        phase: [0.5 * t, 1.7 * t, 7.0 * t],
    };
    // the shut tube is all foam, and the foam runs off the picture: the arena is there again
    let curtain = if b > SHUTS {
        700.0 * dmath::pow(((b - SHUTS - 0.12) / 0.8).clamp(0.0, 1.0), 1.6) - 24.0
    } else {
        -99.0
    };
    let white = ss(17.35, 17.95, b);
    for y in 0..H {
        for x in 0..W {
            let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
            let i = 3 * (y * W + x);
            let mut col: V3;
            if b > SHUTS {
                let lumps = 9.0 * dmath::sin(fx / 13.0).abs() + 6.0 * dmath::sin(fx / 29.0 + 1.0).abs();
                let edge = curtain - lumps;
                if fy < edge {
                    continue;
                }
                col = if fy < edge + 2.0 {
                    INK
                } else if fy < edge + 13.0 {
                    FOAM
                } else {
                    // it runs down in streaks
                    let line = (fx / 9.0).floor();
                    let v = rnd(line as u64, 7);
                    let dash = (fy / 80.0 + v - 3.0 * (b - SHUTS)).rem_euclid(1.0);
                    if dash < 0.3 { FOAM_D } else { FOAM }
                };
            } else {
                col = match eye.at(fx, fy) {
                    Err(wall) => wall,
                    Ok(rim) => {
                        let mut seen = evening(fx, fy, SUN_AT, 0.6 * t);
                        if let Some(was) = was.as_ref().filter(|_| y >= shift) {
                            let foam = 5.0 * dmath::sin(fx / 9.0 + 9.0 * t).abs();
                            let under = fy - down;
                            if shift == 0 || under > 7.0 + foam {
                                if rim >= 6.0 {
                                    let j = 3 * ((y - shift) * W + x);
                                    arr.data[i..i + 3].copy_from_slice(&was.data[j..j + 3]);
                                    continue;
                                }
                                let j = 3 * ((y - shift) * W + x);
                                seen = std::array::from_fn(|c| f64::from(was.data[j + c]));
                            } else {
                                seen = if under > 2.0 + 0.4 * foam { FOAM } else { FOAM_D };
                            }
                        }
                        lip(rim, seen)
                    }
                };
                if white > 0.0 {
                    // foam closes in from all sides
                    let (px, py) = ((fx - cx) / 210.0, (fy - 300.0) / 330.0);
                    let g = dmath::atan2(py, px);
                    let r = dmath::hypot(px, py)
                        + 0.06 * dmath::sin(9.0 * g + 3.0 * t).abs()
                        + 0.04 * dmath::sin(23.0 * g).abs();
                    let open = 1.75 * (1.0 - white);
                    if r > open {
                        let deep = (r - open) * 210.0;
                        let line = (g * 14.0 + 60.0) as u64;
                        col = if deep < 1.8 {
                            INK
                        } else if deep < 12.0 || (deep / 70.0 + rnd(line, 4)).fract() > 0.3 {
                            FOAM
                        } else {
                            FOAM_D
                        };
                    }
                }
            }
            for (o, c) in arr.data[i..i + 3].iter_mut().zip(col) {
                *o = c as f32;
            }
        }
    }
    let mut pen = Pen::on(arr);
    crossing(s, &mut pen, b);
    lost_board(s, &mut pen, b);
    hull(s, &mut pen, b);
    let _ = d;
}

/// The crab, on its stump, along the wall of the tube.
fn crossing(s: &Scene<'_>, pen: &mut Pen<'_>, b: f64) {
    let u = (b - 12.1) / 2.3;
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let at = |u: f64| -> P2 {
        let g = lerp(168.0, 292.0, u).to_radians();
        let r = lerp(1.0, 0.62, u);
        (186.0 + 156.0 * r * dmath::cos(g), 112.0 + 118.0 * r * dmath::sin(g))
    };
    let c = at(u);
    let track: Vec<P2> = (0..14).map(|i| at((u - 0.028 * f64::from(i)).max(0.0))).collect();
    crab::track(pen, &track, 7.0);
    let q = at(u + 0.02);
    // (its feet are on the wall, so over the opening it hangs on its head)
    let th = dmath::atan2(q.1 - c.1, q.0 - c.0) + PI;
    crab::surfs(
        pen,
        c,
        Mood::Looks,
        true,
        1.25 - 0.55 * u,
        th + 0.12 * dmath::sin(9.0 * s.t),
        s.t,
    );
}

/// Its own small board is taken by the wall as it rises.
fn lost_board(s: &Scene<'_>, pen: &mut Pen<'_>, b: f64) {
    let u = (b - 5.4) / 1.3;
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let from = s.me_px();
    let c = (
        lerp(from.0, 24.0, u),
        lerp(from.1 + 30.0, 150.0, u) - 60.0 * 4.0 * u * (1.0 - u),
    );
    let st = Stance {
        nose: 20.0 + 700.0 * u,
        roll: 30.0,
        ..Stance::STAND
    };
    let k = 1.0 - 0.5 * u;
    rider::board(pen, &Deck::at(c, &st, k), &st, k);
}

/// Water along the foot of the ring: it lies in it.
fn hull(s: &Scene<'_>, pen: &mut Pen<'_>, b: f64) {
    let k = ss(6.6, 7.6, b) * (1.0 - ss(17.7, 18.0, b));
    if k <= 0.0 {
        return;
    }
    const EDGE: f64 = 3.62;
    let speed = 6.0 + 5.0 * ss(8.0, 9.0, b);
    let hard = 1.0 + 1.1 * dmath::exp(-(b - BOTTOM).max(0.0) / 0.6) * f64::from(b >= BOTTOM);
    // the foot of the ring as a long dark shape in the water
    let foot: Vec<P2> = [[-EDGE, EDGE], [EDGE, EDGE], [EDGE, -EDGE]]
        .map(|q| s.px(q, -1.15))
        .to_vec();
    for (n, ab) in foot.windows(2).enumerate() {
        let mut lumps = Vec::new();
        for i in 0..22u64 {
            let v = (i as f64 + 0.2 + 0.6 * rnd(i, 21 + n as u64)) / 22.0;
            let jump = (speed * s.t + 5.0 * rnd(i, 3 + n as u64)).rem_euclid(1.0);
            let q = (lerp(ab[0].0, ab[1].0, v), lerp(ab[0].1, ab[1].1, v));
            // (highest at the two side posts, where it cuts the water)
            let side = if n == 0 { 1.0 - v } else { v };
            let r = k * hard * (5.0 + 7.0 * side + 8.0 * rnd(i, 8) * rnd(i, 9)) * (0.75 + 0.45 * dmath::sin(PI * jump));
            lumps.push(Lump {
                c: (q.0, q.1 + 5.0 + 9.0 * rnd(i, 12) - 9.0 * side * dmath::sin(PI * jump)),
                r,
            });
        }
        lumps.sort_by(|a, b| a.c.1.total_cmp(&b.c.1));
        water::pile(pen, &lumps);
    }
}

// ------------------------------------------------------------------ the deck

/// How much of the canvas is planks at `along` (down the picture, ring units).
fn planks(b: f64, along: f64) -> bool {
    // rolled out from the nose; washed off from the nose
    let on = lerp(-4.6, 4.6, ss(6.0, 7.2, b));
    let off = lerp(-4.6, 4.6, ss(18.2, 19.0, b));
    along < on && along >= off
}

/// The canvas as a surfboard's deck: koa planks, a pale stringer, a pink nose and a pink band at the tail.
pub(super) fn deck(s_t: f64, d: &Tube, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
    let b = d.since(s_t);
    if !(6.0..19.0).contains(&b) || d.end.is_some_and(|e| s_t > e) {
        return;
    }
    for (i, out) in col.iter_mut().enumerate() {
        let (x, z) = (c.sxp[i], c.szp[i]);
        if x.abs() > 3.0 || z.abs() > 3.0 {
            continue;
        }
        let (across, along) = on_screen([x, z]);
        if !planks(b, along) {
            continue;
        }
        let n = (across / 0.44 + 0.5).floor();
        let u = across / 0.44 + 0.5 - n;
        let tone = 0.93 + 0.12 * rnd((n + 40.0) as u64, 3);
        let mut k = if u < 0.07 {
            KOA_D
        } else {
            mix(KOA, KOA_L, 0.35 * rnd((n + 40.0) as u64, 9))
        };
        // the grain
        let grain = dmath::sin(9.0 * across + 0.9 * dmath::sin(1.3 * along + n)) * dmath::sin(2.1 * along + 5.0 * n);
        if grain > 0.82 {
            k = mix(k, KOA_D, 0.4);
        }
        if across.abs() < 0.085 {
            k = CREAM;
        }
        let nose = along + 1.9;
        if nose < 0.0 || (2.3..2.75).contains(&along) {
            k = if across.abs() < 0.085 { CREAM } else { PINK };
        } else if nose < 0.16 {
            k = WHITE;
        }
        // (the ring's own light, but never dark)
        let lit = (ic[i][0] + ic[i][1] + ic[i][2]) / 3.0;
        let lit = tone * (0.72 + 0.34 * lit.min(1.1));
        *out = k.map(|v| (v * lit).min(255.0));
    }
}

/// On the deck: the water that leaves, the ripple, the lump that runs back under the planks, what drips.
pub(super) fn floor(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some((d, b)) = now(s) else { return };
    const A: f64 = 2.96;
    if b < 1.7 {
        // everything runs out to the left, where the wall will stand
        let u = ss(0.0, 1.6, b);
        let edge = lerp(4.4, -4.4, u);
        film(s, pen, edge, A, 1.0 - 0.3 * u);
    }
    if b > 18.4 && b < 22.0 {
        // and it is wet again
        let edge = lerp(4.6, -4.4, ss(19.0, 21.6, b));
        film(s, pen, edge, A, 1.0);
    }
    for (from, to) in [(6.0, 7.2), (18.2, 19.0)] {
        if (from..to).contains(&b) {
            let y = lerp(-4.6, 4.6, ss(from, to, b));
            let ring = Mask::poly(&[[-A, -A], [A, -A], [A, A], [-A, A]].map(|q| s.px(q, 0.0)));
            let line: Vec<P2> = (0..=50)
                .map(|i| {
                    let x = 0.18 * f64::from(i) - 4.5;
                    s.px(from_screen(x, y + 0.07 * dmath::sin(6.0 * x + 9.0 * s.t)), 0.0)
                })
                .collect();
            pen.put(&Mask::line(&line, 10.0).and(&ring), INK);
            pen.put(&Mask::line(&line, 7.0).and(&ring), FOAM);
        }
    }
    for &(from, to, at) in &d.ripples {
        ripple(s, pen, (s.t - from) / (to - from), at);
    }
    if (DIP + 0.75..BONKS[2] + 0.5).contains(&b) {
        // somebody is down there
        let v = ((b - DIP - 0.75) / (BONKS[2] + 0.4 - DIP - 0.75)).clamp(0.0, 1.0);
        let q = from_screen(0.0, -2.25 + 4.7 * v);
        let c = s.px(q, 0.0);
        let hit = BONKS
            .iter()
            .map(|n| (b - n) * d.beat)
            .filter(|a| *a >= 0.0)
            .fold(9.0, f64::min);
        let up = 13.0 + 11.0 * dmath::exp(-hit / 0.08);
        bulge(pen, c, 31.0, up);
    }
}

/// The deck's planks bent up over something, `r` pixels wide and `up` high.
fn bulge(pen: &mut Pen<'_>, c: P2, r: f64, up: f64) {
    pen.glaze(&Mask::ell((c.0 + 6.0, c.1 + 7.0), 1.05 * r, 0.5 * r, 0.0), INK, 0.35);
    // its outline: flat in front, a hill behind
    let hill = |x: f64| -> f64 {
        let v = 1.0 - (x / r) * (x / r);
        v.max(0.0)
    };
    let edge = |k: f64, h: f64| -> Vec<P2> {
        (0..=20)
            .map(|i| {
                let x = r * (f64::from(i) / 10.0 - 1.0);
                (c.0 + x, c.1 + k * hill(x).sqrt() - h * hill(x))
            })
            .collect()
    };
    let mut line = edge(-0.42 * r, up);
    line.extend(edge(0.42 * r, 0.0).into_iter().rev());
    let m = Mask::poly(&line);
    pen.obj(&m, KOA_L, Some(KOA), (-4, -6), 1);
    // the planks run over it
    for i in -2..=2 {
        let x = f64::from(i) * 0.36 * r + 0.18 * r;
        let v = hill(x);
        let pts: Vec<P2> = (0..=8)
            .map(|j| {
                let w = f64::from(j) / 8.0;
                let y = lerp(0.42 * r, -0.42 * r, w) * v.sqrt();
                (
                    c.0 + x * (1.0 + 0.12 * dmath::sin(PI * w)),
                    c.1 + y - up * v * dmath::sin(0.5 * PI * w),
                )
            })
            .collect();
        pen.put(&Mask::line(&pts, 1.2).and(&m), KOA_D);
    }
    let over: Vec<P2> = (0..=8)
        .map(|j| {
            let w = f64::from(j) / 8.0;
            (c.0, c.1 + lerp(0.42 * r, -0.42 * r, w) - up * dmath::sin(0.5 * PI * w))
        })
        .collect();
    pen.put(&Mask::line(&over, 4.0).and(&m), CREAM);
    pen.put(
        &Mask::ell((c.0 - 0.36 * r, c.1 - 0.62 * up - 5.0), 6.0, 2.4, -0.3).and(&m),
        CREAM,
    );
}

/// A film of water over the floor as far as `edge` (to the right of the picture's middle, ring units).
fn film(s: &Scene<'_>, pen: &mut Pen<'_>, edge: f64, a: f64, k: f64) {
    let n = 60;
    let line: Vec<P2> = (0..=n)
        .map(|i| {
            let y = -4.3 + 8.6 * f64::from(i) / f64::from(n);
            let x = edge + 0.16 * dmath::sin(2.9 * y + 6.0 * s.t) + 0.05 * dmath::sin(6.1 * y - 4.0 * s.t);
            (x, y)
        })
        .collect();
    let ring = Mask::poly(&[[-a, -a], [a, -a], [a, a], [-a, a]].map(|q| s.px(q, 0.0)));
    let mut all: Vec<P2> = line.iter().map(|&(x, y)| s.px(from_screen(x, y), 0.0)).collect();
    let front = Mask::line(&all, 2.4).and(&ring);
    all.push(s.px(from_screen(-6.0, 4.3), 0.0));
    all.push(s.px(from_screen(-6.0, -4.3), 0.0));
    let m = Mask::poly(&all).and(&ring);
    pen.glaze(&m, BODY, 0.45 * k);
    for i in 0..9u64 {
        let y = 5.0 * (rnd(i, 3) - 0.5);
        let x = edge - 0.4 - 4.5 * (rnd(i, 5) + 0.4 * s.t).rem_euclid(1.0);
        let c = s.px(from_screen(x, y), 0.0);
        pen.glaze(&Mask::ell(c, 11.0, 1.5, 0.0).and(&m), GLINT, 0.6 * k);
    }
    pen.put(&front, FOAM);
}

/// The little ripple: four pixels of water that come over the dry floor and touch it.
fn ripple(s: &Scene<'_>, pen: &mut Pen<'_>, u: f64, at: super::ink::W2) {
    if !(0.0..1.35).contains(&u) {
        return;
    }
    let to = add(at, mul(U2, -0.62));
    let (x, y) = on_screen(to);
    // from the rope on the left, straight at it
    let from = from_screen((-4.0 + y.abs()).min(x - 1.2), y);
    let v = u.min(1.0);
    let q = add(from, mul(sub(to, from), v));
    let fade = 1.0 - ss(1.05, 1.35, u);
    let long = 0.55;
    let pts: Vec<P2> = (0..=10)
        .map(|i| {
            let w = f64::from(i) / 5.0 - 1.0;
            s.px(add(q, from_screen(-0.22 * w * w, long * w)), 0.0)
        })
        .collect();
    let high = 4.0 * fade;
    // its track: a line of wet
    let start = s.px(from, 0.0);
    let here = s.px(q, 0.0);
    pen.glaze(&Mask::line(&[start, here], 9.0), BODY, 0.28 * fade);
    let mut body = pts.clone();
    body.extend(pts.iter().rev().map(|p| (p.0 - 7.0, p.1 - 0.5)));
    let top: Vec<P2> = pts.iter().map(|p| (p.0, p.1 - high)).collect();
    pen.obj(
        &Mask::poly(&body).or(&Mask::line(&top, 3.0 * fade + 0.6)),
        MID,
        Some(BODY),
        (0, -2),
        1,
    );
    pen.put(&Mask::line(&top, 1.6), FOAM);
    if (1.0..1.2).contains(&u) {
        pen.obj(
            &Mask::ell((here.0 + 5.0, here.1 - 6.0), 2.0, 2.0, 0.0),
            FOAM,
            None,
            (0, 0),
            1,
        );
    }
}

/// Over everything in the ring: splashes, stars, drips.
pub(super) fn over(s: &Scene<'_>, pen: &mut Pen<'_>, front: bool) {
    let Some((d, b)) = now(s) else { return };
    for &(t, which, at) in &d.hits {
        let age = s.t - t;
        if !(0.0..1.0).contains(&age) {
            continue;
        }
        let c = s.px(at, 0.1);
        match which {
            0 => {
                // the bottom of the drop: water over both sides of it
                for (n, q) in [[-3.3, 3.3], [3.3, -3.3]].into_iter().enumerate() {
                    water::crown(pen, s.px(q, -0.6), age, 2.0, 60 + n as u64, front);
                }
                if front && age < 0.12 {
                    star(pen, c, 14.0, 34.0 + 90.0 * age, 9, 0.1, HALO, 0.6);
                }
            }
            1 => {
                water::crown(pen, s.px([-3.2, 3.2], -0.4), age, 1.7, 70, front);
                if front && age < 0.12 {
                    star(pen, c, 14.0, 34.0 + 90.0 * age, 9, 0.4, HALO, 0.6);
                }
            }
            2..=4 => {
                if front && age < 0.13 {
                    star(
                        pen,
                        (c.0, c.1 - 10.0),
                        13.0,
                        32.0 + 110.0 * age,
                        8,
                        0.4 * which as f64,
                        HALO,
                        0.6,
                    );
                }
            }
            6 => {
                water::crown(pen, c, age, 2.0, 91, front);
                if front && age < 0.12 {
                    star(pen, c, 18.0, 46.0 + 120.0 * age, 11, 0.2, HALO, 0.6);
                }
            }
            _ => {}
        }
    }
    if front && b > SKY + 0.4 {
        // the enemy drips
        let c = s.foe_px();
        drips(pen, (c.0, c.1 + 14.0), 15.0, s.t, 1.0 - ss(21.0, 25.0, b));
    }
}

/// Drops off something wet.
pub(super) fn drips(pen: &mut Pen<'_>, c: P2, r: f64, t: f64, k: f64) {
    if k <= 0.0 {
        return;
    }
    for i in 0..5u64 {
        let g = (1.6 * t + 0.21 * i as f64).rem_euclid(1.0);
        let n = (1.6 * t + 0.21 * i as f64).floor() as u64;
        let x = r * (2.0 * rnd(i, n) - 1.0);
        let q = (c.0 + x, c.1 + 20.0 * g * g);
        pen.obj(&Mask::ell(q, 1.5 * k, 2.3 * k, 0.0), THIN, None, (0, 0), 1);
    }
}

/// How the Ukulele stands on it: on its board, on bare feet, ten toes over the nose.
pub(super) fn stance(s: &Scene<'_>, t: f64) -> Option<Stance> {
    let d = s.st.tube.as_ref()?;
    let b = d.since(t);
    if b < 0.0 || d.end.is_some_and(|e| t > e) {
        return None;
    }
    let beat = dmath::sin(PI * b).abs();
    let own = b < 5.4 || b > SKY + 0.7;
    let mut legs = 9.0 + 1.5 * beat;
    // down it goes, and it has knees
    legs += 5.0 * ss(TOP, TOP + 0.8, b) * (1.0 - ss(BOTTOM - 0.1, BOTTOM, b));
    legs -= 7.0 * dmath::exp(-(b - BOTTOM).max(0.0) / 0.5) * f64::from(b >= BOTTOM);
    let bank = ss(BOTTOM, 9.8, b) * (1.0 - ss(ROPES + 0.4, BARREL - 0.2, b));
    Some(Stance {
        nose: if b < TOP { -165.0 } else { -90.0 },
        left: if own { 1.0 } else { -1.0 },
        legs,
        toes: ss(BARREL + 0.6, BARREL + 0.9, b) * (1.0 - ss(17.6, 17.9, b)),
        lean: -0.3 * bank + 0.05 * dmath::sin(PI * b) - 0.25 * ss(TUNE_AT, 4.6, b) * (1.0 - ss(6.0, 6.6, b)),
        ..Stance::STAND
    })
}

/// How far (pixels) it lies back while its feet are on the nose of the ring.
pub(super) fn lies_back(s: &Scene<'_>) -> f64 {
    now(s).map_or(0.0, |_| 15.0 * stance(s, s.t).map_or(0.0, |x| x.toes))
}

/// All ten toes over the top post, the ring's nose; `c` is the ball's middle. Whether they are there.
pub(super) fn toes(s: &Scene<'_>, pen: &mut Pen<'_>, st: &Stance, c: P2) -> bool {
    if now(s).is_none() || st.toes < 0.5 {
        return false;
    }
    let post = s.px([-POST, -POST], POST_TOP);
    let rise = 3.0 * (1.0 - ss(0.5, 1.0, st.toes));
    for x in [-1.0, 1.0] {
        let m = Mask::line(&[(c.0 + 9.0 * x, c.1 - 18.0), (post.0 + 13.0 * x, post.1 + 5.0)], 8.0);
        pen.obj(&m, PINK, None, (0, 0), 1);
    }
    // (they wiggle on the beat)
    let wag = dmath::sin(PI * s.t / s.beat).abs();
    sprite("toes_over_edge").draw(
        pen,
        &Fit {
            ky: 0.94 + 0.12 * wag,
            ..Fit::at((post.0, post.1 - 1.0 + rise))
        },
    );
    true
}

/// How the enemy is turned with the deck, what the slide does to it (radians, wide, tall).
pub(super) fn foe(s: &Scene<'_>, what: i64) -> (f64, f64, f64) {
    let Some((d, b)) = now(s) else {
        return (0.0, 1.0, 1.0);
    };
    if what == does::DROPS {
        return (4.0 * (SKY - b), 0.9, 1.14);
    }
    let roll = tip(d, s.t).map_or(0.0, |x| x.roll.to_radians());
    let mut out = (1.6 * roll, 1.0, 1.0);
    for &(t0, t1, from, to) in &d.slides {
        if (t0..t1 + 0.5).contains(&s.t) {
            let far = norm(sub(to, from));
            let u = ((s.t - t0) / (t1 - t0)).clamp(0.0, 1.0);
            // it rolls as it goes
            out.0 += if to[0] > from[0] { 1.0 } else { -1.0 } * far * u * u / 0.62;
        }
    }
    for h in &d.hits {
        let age = s.t - h.0;
        if (0.0..0.5).contains(&age) && (h.1 < 2 || h.1 == 6) {
            let q = if h.1 == 6 { 0.45 } else { 0.25 } * spring(age, 4.0, 8.0);
            out.1 += q;
            out.2 -= q;
        }
    }
    out
}
