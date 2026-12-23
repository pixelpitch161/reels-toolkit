//! The hourglass of THE LAST GRAIN: when everything happens and where it is ([`turned`], [`lifted`], [`Halves`]), its
//! shape, and how it is drawn: the night in it, the sand, the glass itself with the lights on it, the cord round its
//! neck, and the cracks ([`Glass`]).
//!
//! Its own axes: `a` along it from the first upper lid (-) to the first lower one (+), `b` across it. It lies in a
//! plane at the height of the balls' middles, its middle over the ring's; down the screen is down for the sand.
//!
//! **The sand** is no simulation: at every moment the lowest cells of a bulb are full, as many as there is sand
//! ([`Glass::level`]), so there is as much of it at every angle.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::LazyLock;

use bf_core::dmath;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::BAYER;
use bf_picture::img::Img;

use super::cel::{Cel, Plane};
use super::kit::{P2, Sheet, Win, mix, px, ss};
use super::vfx::{noise3, rnd};

// ------------------------------------------------------------------ the engine's times and places (keep in sync with
// `bf-sim/src/brain/boboe/grain.rs`), in quarters of a beat

pub(super) const MEET: f64 = 4.0;
pub(super) const POUR: [f64; 2] = [4.6, 10.0];
pub(super) const TURN: [f64; 2] = [10.5, 16.0];
pub(super) const RAISE: f64 = 16.6;
pub(super) const TINK: f64 = 20.0;
pub(super) const FINGER: f64 = 21.2;
pub(super) const TAP: f64 = 24.0;
pub(super) const FALL: [f64; 2] = [24.3, 28.0];
pub(super) const CRACK: f64 = 28.1;
pub(super) const BURST: f64 = 32.0;
pub(super) const FREE: f64 = 33.2;
pub(super) const END: f64 = 36.0;
const LEAN: f64 = 7.0;

/// How far the glass is turned over at quarter `q`, in degrees.
pub(super) fn turned(q: f64) -> f64 {
    let [t0, t1] = TURN;
    if q < t0 {
        0.0
    } else if q < t0 + 1.0 {
        -LEAN * ss(0.0, 1.0, q - t0)
    } else if q < t1 - 0.6 {
        let x = (q - t0 - 1.0) / (t1 - 1.6 - t0);
        -LEAN + (180.0 + 2.0 * LEAN) * (0.75 * ss(0.0, 1.0, x) + 0.25 * dmath::pow(x, 2.2))
    } else {
        180.0 + LEAN * (1.0 - ss(0.0, 1.0, (q - t1 + 0.6) / 0.6))
    }
}

// ------------------------------------------------------------------ its way through the picture

/// How high the hands lift it to turn it over: over the ropes and our ball.
const LIFTED: f64 = 1.25;

/// How high it is over its place at quarter `q`.
pub(super) fn lifted(q: f64) -> f64 {
    let up = ss(0.0, 1.5, q - TURN[0] + 0.1);
    let down = ((q - TURN[1] + 1.1) / 1.1).clamp(0.0, 1.0);
    LIFTED * up * (1.0 - dmath::pow(down, 2.4))
}

/// How far the two halves are from their place at quarter `q` before they meet, each its own way along the axis, and
/// how high: in over the ropes, a breath's stop, then down and together.
pub(super) fn apart(q: f64) -> (f64, f64) {
    if q >= MEET {
        return (0.0, 0.0);
    }
    let k = (q / 2.7).clamp(0.0, 1.0);
    let far = dmath::pow(1.0 - k, 2.6);
    let shut = 1.0 - dmath::pow(((q - 2.5) / 1.5).clamp(0.0, 1.0), 2.2);
    (11.0 * far + 0.55 * shut, 2.2 * far + 1.15 * shut)
}

/// Half the length of the glass, and of all of it to the middle of its lids.
pub(super) const LONG: f64 = 2.90;
pub(super) const TO_LID: f64 = 3.03;
/// Half the width in the neck and in the bulbs, and where the bulbs are widest.
const NECK: f64 = 0.45;
const BULB: f64 = 1.45;
const WIDEST: f64 = 1.65;
/// The bulge round the enemy in the neck: how far along the glass it goes.
const BULGE: f64 = 0.36;
/// The plane it lies in.
pub(super) const HIGH: f64 = 0.6;
/// The wall, its dark line inside, and the ink outside, in units.
const WALL: f64 = 0.075;
const LINE: f64 = 0.105;
const EDGE: f64 = 0.042;

/// Half its inner width at `a`, without a bulge.
fn wide(a: f64) -> f64 {
    let s = a.abs();
    if s < WIDEST {
        NECK + (BULB - NECK) * ss(0.06, WIDEST, s)
    } else {
        let w = ((s - WIDEST) / (LONG - WIDEST)).min(1.0);
        BULB * (1.0 - dmath::pow(0.80 * w, 2.4)).max(0.0).sqrt()
    }
}

/// [`wide`] and how fast it changes, looked up.
static SHAPE: LazyLock<Vec<[f64; 2]>> = LazyLock::new(|| {
    (0..=CELLS)
        .map(|i| {
            let a = i as f64 * CELL;
            [wide(a), (wide(a + 0.02) - wide((a - 0.02).max(0.0))) / 0.04]
        })
        .collect()
});
const CELL: f64 = 1.0 / 256.0;
const CELLS: usize = 800;

/// Half its inner width at `a` with a neck that bulges `bulge`, and how fast that changes with `a`.
pub(super) fn walls(a: f64, bulge: f64) -> [f64; 2] {
    let q = SHAPE[((a.abs() / CELL) as usize).min(CELLS)];
    let slope = q[1] * a.signum();
    if bulge <= 0.0 || a.abs() > 1.0 {
        return [q[0], slope];
    }
    let e = bulge * dmath::exp(-(a / BULGE) * (a / BULGE));
    [q[0] + e, slope - 2.0 * a / (BULGE * BULGE) * e]
}

/// `q` (`[x, z]` on the screen's floor), kept inside the whole glass over the ring's middle, `turn` its sine and cosine.
pub(super) fn inside(turn: [f64; 2], q: [f64; 2]) -> [f64; 2] {
    let glass = Half {
        at: [0.0; 2],
        lift: 0.0,
        turn,
    };
    let [a, b] = glass.cell(q);
    let a = a.clamp(0.1 - LONG, LONG - 0.1);
    let r = walls(a, 0.0)[0] - 0.10;
    glass.point(a, b.clamp(-r, r))
}

/// One half of it: its place, height and turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Half {
    /// Where the middle of the whole glass would be for it, `[x, z]` on the screen's floor.
    pub at: [f64; 2],
    pub lift: f64,
    /// The turn's sine and cosine.
    pub turn: [f64; 2],
}

impl Half {
    /// The point of it at `a`, `b`.
    pub fn point(&self, a: f64, b: f64) -> [f64; 2] {
        let [s, c] = self.turn;
        [self.at[0] + b * c - a * s, self.at[1] + b * s + a * c]
    }

    /// Where a point is on it.
    fn cell(&self, q: [f64; 2]) -> [f64; 2] {
        let [s, c] = self.turn;
        let (dx, dz) = (q[0] - self.at[0], q[1] - self.at[1]);
        [dz * c - dx * s, dx * c + dz * s]
    }
}

// ------------------------------------------------------------------ how it is drawn

/// The way to the light on the screen: up on the left.
const LIGHT: P2 = (-0.502, -0.623);
const INK: V3 = [12.0, 11.0, 30.0];
/// The night in the glass, and its glow along the walls.
const NIGHT: V3 = [14.0, 18.0, 62.0];
const DEEP: V3 = [44.0, 64.0, 150.0];
/// The glass's wall by how much light it catches; the lights on it.
const GLASS: [V3; 4] = [
    [62.0, 82.0, 168.0],
    [104.0, 134.0, 218.0],
    [176.0, 202.0, 250.0],
    [250.0, 253.0, 255.0],
];
const SHINE: [V3; 3] = [[240.0, 247.0, 255.0], [214.0, 228.0, 255.0], [120.0, 150.0, 232.0]];
/// The sand, dark to bright.
pub(super) const SAND: [V3; 6] = [
    [92.0, 52.0, 34.0],
    [146.0, 90.0, 42.0],
    [200.0, 142.0, 58.0],
    [238.0, 190.0, 88.0],
    [255.0, 232.0, 160.0],
    [255.0, 250.0, 222.0],
];
/// The cord round the neck.
const CORD: [V3; 2] = [[120.0, 74.0, 34.0], [255.0, 222.0, 140.0]];
/// The light in the cracks.
const BLUE: V3 = [64.0, 96.0, 206.0];
/// How much of its light a shadow on the canvas keeps.
const SHADE: f32 = 0.60;

/// A pixel of the glass: where it is on it, how far inside the wall, which half; where that is in the ring.
#[derive(Clone, Copy)]
struct Dot {
    a: f64,
    b: f64,
    /// Units inside the wall (less than 0 outside).
    e: f64,
    slope: f64,
    at: [f64; 2],
    half: usize,
}

/// How a bulb's sand lies.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lies {
    /// How much of the bulb it fills.
    pub full: f64,
    /// The slope of the heap's sides (less than 0: a funnel, `dip` deep).
    pub slope: f64,
    pub dip: f64,
    /// How far its surface leans, radians.
    pub tilt: f64,
    /// How much of its surface runs, 0 to 1.
    pub runs: f64,
    /// The top of a ball that shows through its foot: the ball's middle on the screen, and half its width and height.
    pub crown: Option<(P2, [f64; 2])>,
}

/// The glass as it was drawn last: by which camera, its halves, its bulge, its pixels.
type Last = (Cam, [Half; 2], f64, Rc<Vec<(usize, Dot)>>);

thread_local! {
    static LAST: RefCell<Option<Last>> = const { RefCell::new(None) };
}

/// The glass in one frame.
pub(super) struct Glass<'a> {
    cam: &'a Cam,
    pub halves: [Half; 2],
    bulge: f64,
    /// How bright the room is.
    dim: f64,
    /// Its window on the frame, and where in it it is.
    win: Win,
    dots: Rc<Vec<(usize, Dot)>>,
    /// How deep under the sand's surface each pixel is, once the sand is drawn.
    under: Vec<f32>,
}

impl<'a> Glass<'a> {
    pub fn new(cam: &'a Cam, halves: [Half; 2], bulge: f64, dim: f64) -> Glass<'a> {
        let corners = [0, 1].into_iter().flat_map(|h| {
            let q = halves[h];
            let end = if h == 0 { -3.0 } else { 3.0 };
            [(0.0, -1.6), (0.0, 1.6), (end, -1.6), (end, 1.6)].map(|(a, b)| {
                let p = q.point(a, b);
                px(cam, p[0], p[1], HIGH + q.lift).0
            })
        });
        let win = Win::round(corners, 3.0);
        let dots = LAST.with_borrow_mut(|last| {
            // its back and its front are drawn one after the other, and it often stands still
            let same = |q: &&Last| q.0 == *cam && q.1 == halves && q.2 == bulge;
            if let Some(q) = last.as_ref().filter(same) {
                return Rc::clone(&q.3);
            }
            let dots = Rc::new(Self::dots(cam, &halves, bulge, win));
            *last = Some((cam.clone(), halves, bulge, Rc::clone(&dots)));
            dots
        });
        let under = vec![-9.0; win.wide() * win.high()];
        Glass {
            cam,
            halves,
            bulge,
            dim,
            win,
            dots,
            under,
        }
    }

    /// The pixels of `win` that are on it, by their number.
    fn dots(cam: &Cam, halves: &[Half; 2], bulge: f64, win: Win) -> Vec<(usize, Dot)> {
        let planes = halves.map(|q| Plane::new(cam, HIGH + q.lift));
        let mut dots = Vec::with_capacity(win.wide() * win.high() / 2);
        for (i, (x, y)) in win.cells().enumerate() {
            let dot = (0..2).find_map(|h| {
                let at = planes[h].hit(x as i64, y as i64);
                let [a, b] = halves[h].cell(at);
                let mine = if h == 0 { a < 0.0 } else { a >= 0.0 };
                if !mine || a.abs() > LONG + 0.02 || b.abs() > BULB + bulge + 0.1 {
                    return None;
                }
                let [r, slope] = walls(a, bulge);
                let side = (r - b.abs()) / (1.0 + slope * slope).sqrt();
                let e = side.min(LONG + 0.02 - a.abs());
                (e > -EDGE).then_some(Dot {
                    a,
                    b,
                    e,
                    slope,
                    at,
                    half: h,
                })
            });
            dots.extend(dot.map(|d| (i, d)));
        }
        dots
    }

    /// Its window on the frame.
    pub fn win(&self) -> Win {
        self.win
    }

    /// Every pixel of it, where it is on the frame.
    fn each(&self) -> impl Iterator<Item = (usize, i64, i64, &Dot)> {
        let (w, x0, y0) = (self.win.wide(), self.win.x[0], self.win.y[0]);
        self.dots
            .iter()
            .map(move |(i, d)| (*i, (x0 + i % w) as i64, (y0 + i / w) as i64, d))
    }

    /// The night in it, over what lies behind it; darker and bluer along the walls, as in thick glass.
    pub fn back(&self, arr: &mut Img<f32>) {
        let night = NIGHT.map(|c| c * (0.55 + 0.45 * self.dim));
        for (_, x, y, d) in self.each().filter(|q| q.3.e > 0.0) {
            let by = BAYER[(y % 4) as usize][(x % 4) as usize] - 0.5;
            // three flat steps of depth toward the wall
            let deep = ((1.0 - d.e / 0.42) * 3.0 + by * 0.7).floor().clamp(0.0, 3.0) / 3.0;
            let c = mix(night, DEEP.map(|c| c * (0.4 + 0.6 * self.dim)), 0.62 * deep);
            let out = arr.px_mut(x as usize, y as usize);
            for (v, c) in out.iter_mut().zip(c) {
                *v = (f64::from(*v) * 0.46 + c * 0.54) as f32;
            }
        }
    }

    /// Draws half `h`'s sand as it lies, over what is in it.
    pub fn sand(&mut self, arr: &mut Img<f32>, h: usize, lies: &Lies, t: f64) {
        if lies.full <= 0.004 {
            return;
        }
        let o = self.halves[h].at;
        let tan = dmath::sin(lies.tilt) / dmath::cos(lies.tilt);
        let mut cells = Vec::new();
        for (n, (_, d)) in self.dots.iter().enumerate() {
            if d.half == h && d.e > 0.055 && d.a.abs() < LONG - 0.03 {
                let (up, side) = (o[1] - d.at[1], d.at[0] - o[0]);
                let mut high = up + tan * side + lies.slope * (side * side + 0.012).sqrt();
                if lies.dip > 0.0 {
                    high += lies.dip * dmath::exp(-(side / 0.42) * (side / 0.42));
                }
                cells.push((high, n));
            }
        }
        let Some(level) = Self::level(&mut cells, lies.full) else {
            return;
        };
        let (w, x0, y0) = (self.win.wide(), self.win.x[0], self.win.y[0]);
        for &(high, n) in &cells {
            let (i, d) = &self.dots[n];
            let (i, under) = (*i, level - high);
            self.under[i] = under as f32;
            if under <= 0.0 {
                continue;
            }
            let (x, y) = ((x0 + i % w) as i64, (y0 + i / w) as i64);
            if let Some((c, r)) = lies.crown {
                let (dx, dy) = (
                    (x as f64 + 0.5 - c.0) / (r[0] + 6.5),
                    (y as f64 + 0.5 - c.1) / (r[1] + 6.5),
                );
                if dx * dx + dy * dy < 1.0 && y as f64 + 0.5 > c.1 - r[1] * 0.62 {
                    self.under[i] = -9.0;
                    continue;
                }
            }
            let c = grains(d, under, lies.runs, (x, y), t);
            arr.px_mut(x as usize, y as usize)
                .copy_from_slice(&c.map(|v| (v * (0.42 + 0.58 * self.dim)) as f32));
        }
    }

    /// The height under which `full` of these cells lie.
    fn level(cells: &mut [(f64, usize)], full: f64) -> Option<f64> {
        let n = cells.len();
        let i = ((full * n as f64) as usize).min(n.checked_sub(1)?);
        Some(cells.select_nth_unstable_by(i, |a, b| a.0.total_cmp(&b.0)).1.0)
    }

    /// The first pixel of sand under the one at column `x`, from `y` down.
    pub fn surface(&self, x: f64, y: f64) -> Option<f64> {
        let x = (x.round().max(0.0) as usize).checked_sub(self.win.x[0])?;
        if x >= self.win.wide() {
            return None;
        }
        ((y.max(0.0) as usize).saturating_sub(self.win.y[0])..self.win.high())
            .find(|q| self.under[q * self.win.wide() + x] > 0.0)
            .map(|q| (q + self.win.y[0]) as f64)
    }

    /// The glass itself, over what is in it: its walls by how they face the light, the lights on its bulbs, its ink.
    /// `ring` is how far from the neck a blow has run along the walls.
    pub fn front(&self, arr: &mut Img<f32>, ring: Option<f64>) {
        let shine = |arr: &mut Img<f32>, x: i64, y: i64, c: V3, k: f64| {
            for (v, c) in arr.px_mut(x as usize, y as usize).iter_mut().zip(c) {
                *v = (f64::from(*v) * (1.0 - k) + c * k) as f32;
            }
        };
        for (_, x, y, d) in self.each() {
            if d.e <= 0.0 {
                shine(arr, x, y, INK, 1.0);
                continue;
            }
            // the way out of the glass here, on the screen
            let k = 1.0 / (1.0 + d.slope * d.slope).sqrt();
            let (na, nb) = (-d.slope * k, d.b.signum() * k);
            let [s, c] = self.halves[d.half].turn;
            let face = (nb * c - na * s) * LIGHT.0 + (nb * s + na * c) * LIGHT.1;
            let far = d.a.abs();
            if d.e < WALL {
                if ring.is_some_and(|r| (far - r).abs() < 0.16) {
                    shine(arr, x, y, [255.0; 3], 1.0);
                    continue;
                }
                let by = BAYER[(y % 4) as usize][(x % 4) as usize] - 0.5;
                let l = 0.55 + face * 0.85 + by * 0.18;
                let q = [0.28, 0.52, 0.80].iter().filter(|&&s| l > s).count();
                shine(arr, x, y, GLASS[q].map(|c| c * (0.60 + 0.40 * self.dim)), 1.0);
            } else if d.e < LINE {
                shine(arr, x, y, INK, 0.45);
            } else if (d.e - 0.235).abs() < 0.052 && face > 0.38 && (0.75..2.35).contains(&far) {
                shine(arr, x, y, SHINE[0], 0.82);
            } else if (d.e - 0.36).abs() < 0.022 && face > 0.48 && (1.1..2.0).contains(&far) {
                shine(arr, x, y, SHINE[1], 0.55);
            } else if (d.e - 0.19).abs() < 0.030 && face < -0.42 && (0.9..2.1).contains(&far) {
                shine(arr, x, y, SHINE[2], 0.55);
            } else if (d.e - 0.30).abs() < 0.016 && face < -0.60 && (1.2..1.9).contains(&far) {
                shine(arr, x, y, SHINE[1], 0.30);
            }
        }
    }

    /// Its shadow on the canvas under it: the higher it is, the further off.
    pub fn shadow(cam: &Cam, halves: &[Half; 2], on: impl Fn([f64; 2]) -> bool, arr: &mut Img<f32>) {
        for (h, q) in halves.iter().enumerate() {
            let fall = Half {
                at: [q.at[0] + 0.10 + 0.30 * q.lift, q.at[1] + 0.16 + 0.42 * q.lift],
                ..*q
            };
            let end = if h == 0 { -3.2 } else { 3.2 };
            let corners = [(0.0, -1.5), (0.0, 1.5), (end, -1.5), (end, 1.5)].map(|(a, b)| {
                let p = fall.point(a, b);
                px(cam, p[0], p[1], 0.0).0
            });
            let win = Cel::round(corners, 1.0);
            if win.w == 0 || win.h == 0 {
                continue;
            }
            let plane = Plane::new(cam, 0.0);
            for (x, y) in win.cells() {
                let p = plane.hit(x, y);
                let [a, b] = fall.cell(p);
                let mine = if h == 0 { a < 0.0 } else { a >= 0.0 };
                let far = a.abs();
                let r = if far > LONG {
                    super::hands::LID[0]
                } else {
                    walls(a, 0.0)[0] + 0.04
                };
                if mine && far < TO_LID + 0.1 && b.abs() < r && on(p) {
                    arr.px_mut(x as usize, y as usize).iter_mut().for_each(|v| *v *= SHADE);
                }
            }
        }
    }

    /// A point of the whole glass on the screen, once its halves are one.
    pub fn at(&self, a: f64, b: f64) -> P2 {
        let q = self.halves[0].point(a, b);
        px(self.cam, q[0], q[1], HIGH + self.halves[0].lift).0
    }

    /// The gold cord round its neck; `tight` 0 to 1 as it is drawn.
    pub fn cord(&self, arr: &mut Img<f32>, tight: f64) {
        let w = walls(0.0, self.bulge)[0] + 0.05 + 0.5 * (1.0 - tight);
        for a in [-0.055, 0.055] {
            let a = a * (1.0 + 2.0 * (1.0 - tight));
            let (p, q) = (self.at(a, -w), self.at(a, w));
            for (off, col, thick) in [(0.0, CORD[0], 1), (-1.0, CORD[1], 0)] {
                line(
                    arr,
                    (p.0, p.1 + off),
                    (q.0, q.1 + off),
                    thick,
                    col.map(|c| c * (0.6 + 0.4 * self.dim)),
                );
            }
        }
    }

    /// The cracks, `run` of their way (0 to 1): white light in them, blue along them, a star where each breaks on, and
    /// frost over the glass they have passed.
    pub fn cracks(&self, arr: &mut Img<f32>, run: f64) {
        for (_, x, y, d) in self.each() {
            if d.e < 0.02 {
                continue;
            }
            let cell = f64::from(FROST.at([d.a, d.b]).unwrap_or_default());
            if d.a.abs() > run * LONG - 0.45 * cell {
                continue;
            }
            let k = 0.08 + 0.20 * cell;
            for (v, c) in arr.px_mut(x as usize, y as usize).iter_mut().zip([190.0, 214.0, 255.0]) {
                *v = (f64::from(*v) * (1.0 - k) + c * k) as f32;
            }
        }
        let mut heads = Vec::new();
        let mut core = Vec::new();
        for (path, main) in CRACKS.iter() {
            let gone = path.iter().take_while(|p| p[2] <= run).count();
            for i in 1..gone {
                let (p, q) = (path[i - 1], path[i]);
                let fresh = run - p[2] < 0.12;
                core.push((self.at(p[0], p[1]), self.at(q[0], q[1]), *main || fresh));
            }
            if *main && gone > 1 && run < 1.0 {
                let p = path[gone - 1];
                heads.push(self.at(p[0], p[1]));
            }
        }
        for &(p, q, _) in &core {
            line(arr, p, q, 1, BLUE);
        }
        for &(p, q, bright) in &core {
            line(arr, p, q, 0, if bright { [255.0; 3] } else { [196.0, 216.0, 255.0] });
            if bright {
                line(arr, (p.0 + 1.0, p.1), (q.0 + 1.0, q.1), 0, [255.0; 3]);
            }
        }
        for p in heads {
            star(arr, p, 8.0, [255.0; 3]);
        }
    }
}

/// The colour of a grain of the sand, `under` its surface.
fn grains(d: &Dot, under: f64, runs: f64, (x, y): (i64, i64), t: f64) -> V3 {
    let n = (y * 1009 + x) as u64;
    if rnd(201, n) > 0.988 {
        return SAND[5];
    }
    if under < 0.05 + 0.16 * runs && runs > 0.0 && noise3(d.a * 9.0, d.b * 9.0 + t * 30.0, t * 9.0) > 0.45 {
        return SAND[4];
    }
    if under < 0.03 {
        return SAND[5];
    }
    if under < 0.075 {
        return SAND[4];
    }
    let by = BAYER[(y % 4) as usize][(x % 4) as usize] - 0.5;
    let g = 0.62 * noise3(d.a * 24.0, d.b * 24.0, 1.0) + 0.38 * rnd(202, n);
    let layer = 0.24 * dmath::sin(under * 21.0 + 2.2 * noise3(d.a * 2.2, d.b * 2.2, 8.0));
    let v = 2.55 + (g - 0.5) * 2.1 + layer - 0.42 * (under - 0.5).clamp(0.0, 2.0) - 7.0 * (0.16 - d.e).clamp(0.0, 0.16)
        + 0.5 * by;
    SAND[v.floor().clamp(0.0, 3.0) as usize]
}

/// Splinters of frost, each its own grey.
static FROST: LazyLock<Sheet<f32>> = LazyLock::new(|| {
    Sheet::new([-3.0, -1.7], [3.0, 1.7], 1.0 / 72.0, |[a, b]| {
        let (u, v) = (a * 3.1, b * 3.1);
        noise3(
            (u + noise3(v, u, 2.0) * 1.6).floor(),
            (v + noise3(u, v, 5.0) * 1.6).floor(),
            9.0,
        ) as f32
    })
});

/// Builds what is looked up, so that no frame has to.
pub(super) fn ready() {
    LazyLock::force(&SHAPE);
    LazyLock::force(&FROST);
    LazyLock::force(&CRACKS);
}

/// The cracks: each a line of `[a, b, when]` (0 to 1), and whether it is one of the four that run along the walls.
static CRACKS: LazyLock<Vec<(Vec<V3>, bool)>> = LazyLock::new(|| {
    let mut out = Vec::new();
    let mut n = 0;
    let mut r = || {
        n += 1;
        rnd(203, n)
    };
    for sb in [-1.0, 1.0] {
        for sa in [-1.0, 1.0] {
            let mut path: Vec<V3> = Vec::new();
            let mut s = 0.0;
            while s < LONG {
                let a = sa * s;
                path.push([a, sb * (wide(a) - 0.045 - 0.075 * r()), s / LONG]);
                s += 0.055 + 0.05 * r();
            }
            let mut forks = Vec::new();
            for f in [0.30, 0.62, 0.98, 1.34, 1.72, 2.08, 2.45] {
                let f = f + 0.2 * r() - 0.1;
                let near = |p: &V3| (p[2] * LONG - f).abs();
                let Some(&from) = path.iter().min_by(|p, q| near(p).total_cmp(&near(q))) else {
                    continue;
                };
                let way = dmath::atan2(-sb, sa * (0.2 + r()));
                let long = (0.55 + 0.70 * r()) * wide(f).min(1.0);
                let steps = (long / 0.09) as usize;
                let one = splinter(from, way, steps, 0.55, &mut r);
                if long > 0.55
                    && let Some(&mid) = one.get(steps / 2)
                {
                    let turn = if r() < 0.5 { -0.9 } else { 0.9 };
                    forks.push(splinter(mid, way + turn, steps / 2, 0.40, &mut r));
                }
                forks.push(one);
            }
            out.push((path, true));
            out.extend(forks.into_iter().map(|f| (f, false)));
        }
    }
    out
});

/// A side crack from `from` along `way`: up to `steps`, each turned a little, never out of the glass.
fn splinter(from: V3, mut way: f64, steps: usize, wild: f64, r: &mut impl FnMut() -> f64) -> Vec<V3> {
    let mut path = vec![from];
    let [mut a, mut b, t] = from;
    for i in 0..steps {
        way += wild * (2.0 * r() - 1.0);
        a += 0.09 * dmath::cos(way);
        b += 0.09 * dmath::sin(way);
        if b.abs() > wide(a) - 0.06 || a.abs() > LONG - 0.05 {
            break;
        }
        path.push([a, b, t + (i + 1) as f64 * 0.028]);
    }
    path
}

/// A line, `thick` pixels to each side of it.
pub(super) fn line(arr: &mut Img<f32>, a: P2, b: P2, thick: i64, col: V3) {
    let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.0);
    for i in 0..=n as i64 {
        let u = i as f64 / n;
        let (x, y) = (
            (a.0 + (b.0 - a.0) * u).floor() as i64,
            (a.1 + (b.1 - a.1) * u).floor() as i64,
        );
        for (dx, dy) in (-thick..=thick).flat_map(|dy| (-thick..=thick).map(move |dx| (dx, dy))) {
            if dx.abs() + dy.abs() <= thick {
                super::cel::paint(arr, x + dx, y + dy, col);
            }
        }
    }
}

/// A four-pointed star, its arms `r` pixels long.
pub(super) fn star(arr: &mut Img<f32>, c: P2, r: f64, col: V3) {
    let (x, y, n) = (c.0.floor() as i64, c.1.floor() as i64, r.round() as i64);
    for i in -n..=n {
        let fat = i64::from((i.abs() as f64) < 0.35 * r);
        for j in -fat..=fat {
            super::cel::paint(arr, x + i, y + j, col);
            super::cel::paint(arr, x + j, y + i, col);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_thin_in_the_neck_round_in_the_bulbs_and_the_same_both_ways() {
        assert!((wide(0.0) - NECK).abs() < 1e-9);
        assert!((wide(WIDEST) - BULB).abs() < 1e-9);
        for i in 0..=290 {
            let a = f64::from(i) * 0.01;
            let [r, slope] = walls(a, 0.0);
            assert!((NECK - 1e-9..=BULB + 1e-9).contains(&r), "{r} at {a}");
            assert_eq!(walls(-a, 0.0), [r, -slope]);
            assert!((r - wide(a)).abs() < 0.02);
        }
        assert!(walls(0.0, 0.1)[0] > NECK + 0.09);
    }

    /// The halves meet on the beat and it is lifted only for the turn; the turn is the engine's.
    #[test]
    fn its_way_is_whole() {
        assert_eq!(apart(MEET), (0.0, 0.0));
        assert!(apart(MEET - 0.01).0 < 0.03);
        assert!(apart(0.0).0 > 10.0);
        assert_eq!(lifted(MEET), 0.0);
        assert!(lifted(13.0) > 1.2);
        assert!(lifted(TURN[1]).abs() < 1e-9);
        assert!((turned(TURN[1]) - 180.0).abs() < 1e-9);
    }

    /// As many cells are full as there is sand, whatever the bulb's turn.
    #[test]
    fn there_is_as_much_sand_at_every_angle() {
        let mut cells: Vec<(f64, usize)> = (0..1000).map(|i| (rnd(9, i as u64), i)).collect();
        for full in [0.1, 0.56, 0.9] {
            let level = Glass::level(&mut cells, full).unwrap();
            let under = cells.iter().filter(|c| c.0 < level).count();
            assert_eq!(under, (full * 1000.0) as usize);
        }
        assert!(Glass::level(&mut [], 0.5).is_none());
    }

    /// Every crack stays in the glass and comes on in time.
    #[test]
    fn the_cracks_stay_in_the_glass() {
        assert!(CRACKS.len() > 25);
        assert_eq!(CRACKS.iter().filter(|c| c.1).count(), 4);
        for (path, _) in CRACKS.iter() {
            assert!(path.windows(2).all(|p| p[0][2] <= p[1][2]));
            assert!(path.iter().all(|p| p[1].abs() < wide(p[0]) && p[2] < 1.2), "{path:?}");
        }
    }
}
