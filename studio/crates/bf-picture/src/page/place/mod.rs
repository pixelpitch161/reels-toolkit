//! The place round the page (r01 3.3 to 3.6): the counter of a soda bar at closing time, seen from straight above. The
//! page of music lies on its varnished boards; behind it stand the bottles, before it glasses, coins, caps, a die and
//! the regulars' hands, along its front edge a brass lip and a tube of neon, half in each side's colour, and below that
//! the floor in the dark with the stools.
//!
//! - [`Stands`] draws what stands and lies on the counter, before anything else of the frame, front to back, each pixel
//!   once; and the shadows it throws. The lit page pass ([`World::backdrop`]) takes those pixels as they are and lights
//!   the others: the page itself, and off it the [`Ground`]: the wall, the boards, the sheets under the page, the
//!   counter's edge and the floor.
//! - What stands is no picture laid on: a bottle or a glass is a solid ([`turned`]), a hand a height field ([`hands`]),
//!   leaning away from the frame's middle as the near camera sees it, lit from the lamp in a few tones ([`tone`]), with a
//!   dark outline.
//! - Nothing stands dead: the hands drum and the drinks ring on the beat, and a blow has the small things hop ([`life`]).
//!   At the K.O. a glass goes over and its fizz runs out over the page ([`spill`]), and the regulars slam theirs down
//!   round the winner ([`cheers`]).
//!
//! Lengths here are the look critic's own: half a page unit each ([`SMALL`]), a height up from the counter. He painted
//! them for a camera half as near, so everything has the size on the screen that he gave it.

use super::lit::{World, knee};
use crate::config::{BAYER, H, W};

mod bottles;
mod cheers;
mod front;
mod glasses;
mod ground;
mod hands;
mod life;
mod motes;
mod small;
mod spill;
#[cfg(test)]
mod tests;
mod turned;
mod wood;

pub(super) use self::ground::Ground;
pub(super) use self::motes::motes;

/// Whether the counter is a bar's: with its bottles, glasses, small things, hands, stools and the tube along its edge.
/// Without them it is a bare counter, and everything else about the light and the page stays as it is.
pub(crate) const BAR: bool = true;

/// How many of the place's lengths a page unit is.
pub(super) const SMALL: f64 = 2.0;
/// The page's size, in the place's lengths.
const PAGE: (f64, f64) = (bf_barfight::page::PAGE_W * SMALL, bf_barfight::page::PAGE_H * SMALL);
/// The counter's back edge and its front edge.
const BACK: f64 = -84.0;
const FRONT: f64 = 886.0;
/// The camera's height over the counter at zoom 1, in the place's lengths: a near one, so what stands leans.
const EYE: f64 = 1944.0;

/// A colour, 0 to 255 a channel.
type Rgb = [f64; 3];

/// The colour written as `0xRRGGBB`.
const fn hx(c: u32) -> Rgb {
    [((c >> 16) & 255) as f64, ((c >> 8) & 255) as f64, (c & 255) as f64]
}

/// The outline of everything that stands in the place.
const INK: Rgb = hx(0x15_0F_22);

/// The tone `v` (0 the darkest to 1 the lightest) of the `ramp`, mixed between two tones by the dither's `bayer`.
fn tone(ramp: &[Rgb], v: f64, bayer: f64) -> Rgb {
    let q = v.clamp(0.0, 1.0) * (ramp.len() - 1) as f64;
    ramp[((q + bayer * 0.9 + 0.05) as usize).min(ramp.len() - 1)]
}

/// `c` times `k`.
fn times(c: Rgb, k: f64) -> Rgb {
    c.map(|v| v * k)
}

/// `a` times `b`, a channel at a time.
fn by(a: Rgb, b: Rgb) -> Rgb {
    std::array::from_fn(|i| a[i] * b[i])
}

/// `k` of the way from `a` to `b`.
fn mix(a: Rgb, b: Rgb, k: f64) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}

/// The frame's camera over the counter, in the place's lengths.
#[derive(Clone, Copy)]
struct Cam {
    x: f64,
    y: f64,
    /// Pixels a length.
    z: f64,
    /// Its height.
    h: f64,
}

impl Cam {
    fn of(view: (f64, f64, f64)) -> Cam {
        Cam {
            x: view.0 * SMALL,
            y: view.1 * SMALL,
            z: view.2 / SMALL,
            h: EYE / view.2,
        }
    }

    /// Where the point (`x`, `y`) at the height `h` is seen on the counter's plane, and how much bigger.
    fn lean(&self, x: f64, y: f64, h: f64) -> (f64, f64, f64) {
        let k = 1.0 + h / (self.h - h).max(1.0);
        (self.x + (x - self.x) * k, self.y + (y - self.y) * k, k)
    }

    /// The pixel point of the counter's point (`x`, `y`).
    fn at(&self, x: f64, y: f64) -> (f64, f64) {
        (
            (x - self.x) * self.z + W as f64 / 2.0,
            (y - self.y) * self.z + H as f64 / 2.0,
        )
    }

    /// The counter's point under the pixel point (`sx`, `sy`).
    fn on(&self, sx: f64, sy: f64) -> (f64, f64) {
        (
            (sx - W as f64 / 2.0) / self.z + self.x,
            (sy - H as f64 / 2.0) / self.z + self.y,
        )
    }
}

/// The pixels no thing covers, and a thing's dark outline.
const FREE: u16 = 0;
const LINE: u16 = 1;

/// A picture of things standing in front of one another, drawn front to back: each pixel belongs to the first that
/// takes it.
struct Layer {
    /// Which thing each pixel belongs to: [`FREE`], [`LINE`], or its number.
    of: Vec<u16>,
    rgb: Vec<[f32; 3]>,
    /// How much of what lies under each pixel shows through the thing there, 0 to 1: some through clear glass.
    through: Vec<f32>,
    /// The number of the thing being drawn, and the pixels it may have taken: its box.
    now: u16,
    bounds: [usize; 4],
    /// The things that throw a shadow.
    casts: Vec<Cast>,
}

/// A thing that throws a shadow: its number, the box of its pixels, where it stands and how high.
struct Cast {
    of: u16,
    bounds: [usize; 4],
    at: (f64, f64),
    tall: f64,
}

impl Layer {
    fn new() -> Layer {
        Layer {
            of: vec![FREE; W * H],
            rgb: vec![[0.0; 3]; W * H],
            through: vec![0.0; W * H],
            now: LINE,
            bounds: [W, H, 0, 0],
            casts: Vec::new(),
        }
    }

    /// Starts the next thing.
    fn thing(&mut self) {
        self.now += 1;
        self.bounds = [W, H, 0, 0];
    }

    /// Whether the pixel is still free.
    fn free(&self, x: usize, y: usize) -> bool {
        self.of[y * W + x] == FREE
    }

    /// Gives the free pixel to the thing being drawn, its brightest pressed together as the paper's is ([`knee`]).
    fn put(&mut self, x: usize, y: usize, c: Rgb) {
        let i = y * W + x;
        self.of[i] = self.now;
        self.rgb[i] = knee(c).map(|v| v.clamp(0.0, 255.0) as f32);
        let b = &mut self.bounds;
        *b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
    }

    /// Gives the free pixel to the thing being drawn as clear glass: `through` (0 to 1) of what lies under it shows, and
    /// `c` over that.
    fn clear(&mut self, x: usize, y: usize, through: f64, c: Rgb) {
        self.put(x, y, c);
        self.through[y * W + x] = through as f32;
    }

    /// Has the thing drawn last throw a shadow: it stands at `at`, `tall` high.
    fn casts(&mut self, at: (f64, f64), tall: f64) {
        if self.bounds[0] < self.bounds[2] {
            self.casts.push(Cast {
                of: self.now,
                bounds: self.bounds,
                at,
                tall,
            });
        }
    }

    /// Draws the dark line round the thing being drawn: every free pixel beside it.
    fn outline(&mut self) {
        let [x0, y0, x1, y1] = self.bounds;
        if x0 >= x1 {
            return;
        }
        let now = self.now;
        for y in y0.saturating_sub(1)..(y1 + 1).min(H) {
            for x in x0.saturating_sub(1)..(x1 + 1).min(W) {
                let i = y * W + x;
                if self.of[i] != FREE {
                    continue;
                }
                let beside = (x > 0 && self.of[i - 1] == now)
                    || (x + 1 < W && self.of[i + 1] == now)
                    || (y > 0 && self.of[i - W] == now)
                    || (y + 1 < H && self.of[i + W] == now);
                if beside {
                    self.of[i] = LINE;
                    self.rgb[i] = INK.map(|v| v as f32);
                }
            }
        }
    }
}

/// The most a shadow of what stands on the counter takes.
const SHADOW: f64 = 0.92;
/// How far from its thing a shadow falls at the most: so far, and this share of the thing's height more.
const FALLS: (f64, f64) = (24.0, 0.16);
/// The shares of that way at which the thing's shape is laid down to make its shadow.
const STEPS: [f64; 5] = [0.35, 0.5125, 0.675, 0.8375, 1.0];

/// What stands and lies on the counter in one frame: its pixels, and how dark the shadow it throws is on what lies under
/// each pixel.
pub(super) struct Stands {
    layer: Layer,
    dark: Vec<f32>,
    spill: Option<spill::Spill>,
}

impl Stands {
    /// What stands in the frame of the world `w`.
    pub(super) fn new(w: &World) -> Stands {
        let mut layer = Layer::new();
        let mut dark = vec![0.0; W * H];
        let spill = spill::Spill::of(w).filter(|_| BAR);
        if BAR {
            let (cam, life) = (Cam::of(w.d.view), life::Life::at(w));
            cheers::draw(&mut layer, &cam, w);
            front::draw(&mut layer, &cam, w, &life, spill.as_ref());
            bottles::draw(&mut layer, &cam, w, &life);
            shadows(&layer, &cam, w.key.map(|v| v * SMALL), &mut dark);
        }
        Stands { layer, dark, spill }
    }

    /// The lit paper `c` at the page point (`x`, `y`) with what has been spilled on it.
    pub(super) fn wet(&self, x: f64, y: f64, c: [f64; 3]) -> [f64; 3] {
        self.spill.as_ref().map_or(c, |s| s.on(x * SMALL, y * SMALL, c))
    }

    /// The colour of what stands at the pixel, and how much of what lies under it shows through that (0 for all but clear
    /// glass); `None` where nothing stands.
    pub(super) fn at(&self, sx: usize, sy: usize) -> Option<([f32; 3], f32)> {
        let i = sy * W + sx;
        (self.layer.of[i] != FREE).then(|| (self.layer.rgb[i], self.layer.through[i]))
    }

    /// Whether what stands at the pixel hides all that lies under it: everything but clear glass does.
    pub(super) fn hides(&self, sx: usize, sy: usize) -> bool {
        self.at(sx, sy).is_some_and(|(_, through)| through <= 0.0)
    }

    /// How dark its shadow is on what lies under the pixel, 0 to 1: hardly at all where that shows through clear glass.
    pub(super) fn shade(&self, sx: usize, sy: usize) -> f64 {
        let i = sy * W + sx;
        SHADOW * f64::from(self.dark[i] * (1.0 - self.layer.through[i]))
    }
}

/// The shadows of the things of `layer` that throw one, into `dark` (0 to 1): each thing's own shape laid down away from
/// the lamp hanging at `key`, the farther the higher the thing is, all of them softened together.
fn shadows(layer: &Layer, cam: &Cam, key: [f64; 3], dark: &mut [f32]) {
    let [mut x0, mut y0, mut x1, mut y1] = [W, H, 0, 0];
    for cast in &layer.casts {
        let (dx, dy) = (cast.at.0 - key[0], cast.at.1 - key[1]);
        let way = (dx * dx + dy * dy).sqrt().max(1e-6);
        let long = (way * cast.tall / (key[2] - cast.tall).max(60.0)).min(FALLS.0 + FALLS.1 * cast.tall) * cam.z;
        let [left, top, right, foot] = cast.bounds;
        for k in STEPS {
            let ox = (dx / way * long * k).round() as isize;
            let oy = (dy / way * long * k).round() as isize;
            for y in top..foot {
                let Some(to) = y.checked_add_signed(oy).filter(|&to| to < H) else {
                    continue;
                };
                for x in left..right {
                    if layer.of[y * W + x] != cast.of {
                        continue;
                    }
                    if let Some(at) = x.checked_add_signed(ox).filter(|&at| at < W) {
                        dark[to * W + at] = 1.0;
                        (x0, x1) = (x0.min(at), x1.max(at + 1));
                        (y0, y1) = (y0.min(to), y1.max(to + 1));
                    }
                }
            }
        }
    }
    if x0 < x1 {
        let (x0, y0) = (x0.saturating_sub(2), y0.saturating_sub(2));
        soften(dark, [x0, y0, (x1 + 2).min(W), (y1 + 2).min(H)]);
    }
}

/// Softens the picture `a` in the box: each pixel the mean of it and its neighbours, across and down, twice.
fn soften(a: &mut [f32], [x0, y0, x1, y1]: [usize; 4]) {
    let mut line = [0.0_f32; if W > H { W } else { H }];
    for _ in 0..2 {
        for (from, to, others, step, stride) in [(x0, x1, y0..y1, 1, W), (y0, y1, x0..x1, W, 1)] {
            for other in others {
                let base = other * stride;
                for (l, k) in line.iter_mut().zip(from..to) {
                    *l = a[base + k * step];
                }
                let n = to - from;
                for i in 0..n {
                    let (left, right) = (line[i.saturating_sub(1)], line[(i + 1).min(n - 1)]);
                    a[base + (from + i) * step] = (left + line[i] + right) / 3.0;
                }
            }
        }
    }
}

/// The dither's threshold at the pixel.
fn bayer(x: usize, y: usize) -> f64 {
    BAYER[y % 4][x % 4]
}
