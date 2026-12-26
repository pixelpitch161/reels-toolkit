//! THE WORKS' machine, drawn: the hole in the canvas with its two leaves, and in it, layer under layer, two big brass
//! gears in mesh, the steel bridge, two slower wheels, planks and an oily floor with an amber light on it. Every pixel
//! looks down through the layers along its own ray, so they move past each other as they should.
//!
//! The machine lies along the screen: its `u` is across the screen from the nip (the point where the gears meet), away
//! from the fighter, so that everything here is the same on both sides of the ring; `z` is down the screen, `y` up. The
//! light is not mirrored: it comes from the upper left on both sides.

use std::sync::LazyLock;

use bf_core::dmath::{self, PI};
use bf_picture::camera::{Cam, V3};
use bf_picture::raster::Frame;

use super::cel::{Cel, set, under};
use super::kit::{P2, Sheet, mix, px, ramp, ss};
use super::vfx::rnd;

// ------------------------------------------------------------------ the engine's numbers (keep in step with
// `bf_sim::brain::boboe::works`)

/// The nip across the screen from the ring's middle; the wheels' pitch radii; how much of a parting each gives way by.
pub(super) const NIP: f64 = 0.75;
const PITCH: [f64; 2] = [1.300, 0.975];
const GIVES: [f64; 2] = [0.40, 0.60];

// ------------------------------------------------------------------ the picture's

/// The wheels' teeth, their spokes, where their rims end inside, and their hubs.
const TEETH: [i32; 2] = [16, 12];
const SPOKES: [i32; 2] = [5, 4];
const RIM: [f64; 2] = [0.90, 0.60];
const HUB: [f64; 2] = [0.30, 0.25];
/// A tooth over and under the pitch circle, and half its width there, at its root and at its tip, as a share of the way
/// from one to the next.
const OVER: f64 = 0.135;
const UNDER: f64 = 0.165;
const WIDE: [f64; 3] = [0.31, 0.235, 0.13];
/// How high the wheels' faces are once they have risen, how deep they lie before; how thick they are, how much lower
/// the spokes, how much higher the caps of the hubs, and how much of the hub that is.
pub(super) const TOP: f64 = 0.30;
const SUNK: f64 = -0.80;
const THICK: f64 = 0.24;
const LOWER: f64 = 0.05;
const CAP: f64 = 0.12;
const CAPS: f64 = 0.64;
/// The hole: two circles round the shafts, a little apart, run together by this much.
const HOLE: [f64; 2] = [1.60, 1.26];
const SPREAD: [f64; 2] = [0.08, 0.13];
const WAIST: f64 = 0.62;
/// How deep the floor is.
const FLOOR: f64 = -1.50;

/// Brass, steel, the planks, dark to bright; ink, grease, the amber light and its heart.
const BRASS: [V3; 7] = [
    [30.0, 18.0, 20.0],
    [74.0, 45.0, 28.0],
    [124.0, 80.0, 36.0],
    [172.0, 120.0, 48.0],
    [214.0, 166.0, 72.0],
    [242.0, 208.0, 120.0],
    [255.0, 244.0, 200.0],
];
const STEEL: [V3; 6] = [
    [14.0, 16.0, 28.0],
    [32.0, 38.0, 58.0],
    [58.0, 70.0, 98.0],
    [96.0, 112.0, 146.0],
    [150.0, 168.0, 200.0],
    [214.0, 226.0, 244.0],
];
const PLANK: [V3; 5] = [
    [22.0, 12.0, 16.0],
    [48.0, 27.0, 22.0],
    [86.0, 50.0, 28.0],
    [140.0, 84.0, 40.0],
    [206.0, 134.0, 62.0],
];
const RUBY: [V3; 3] = [[84.0, 10.0, 34.0], [206.0, 34.0, 62.0], [255.0, 170.0, 176.0]];
pub(super) const INK: V3 = [24.0, 14.0, 20.0];
pub(super) const GREASE: V3 = [40.0, 28.0, 38.0];
pub(super) const AMBER: V3 = [255.0, 186.0, 96.0];
const HEART: V3 = [255.0, 236.0, 176.0];
/// Brass rubbed red hot.
const GLOW: V3 = [255.0, 112.0, 40.0];

/// The way to the light, on the wheels: up and to the left of the screen.
const LIGHT: [f64; 2] = [-0.588, -0.809];

/// How the machine stands at a moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Machine {
    /// 1 as it is described, -1 mirrored.
    pub side: f64,
    /// How far the leaves are open and the wheels have risen, 0 to 1.
    pub open: f64,
    pub rise: f64,
    /// How far the big wheel has turned, in teeth.
    pub turned: f64,
    /// How far the shafts are forced apart.
    pub part: f64,
    /// How much brighter the light below is than at rest (0 none).
    pub flare: f64,
    /// How hot the jammed teeth are, 0 to 1.
    pub heat: f64,
}

/// Something round that shades the wheels from above: its middle (`u`, `z`), its two radii, how much.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shade {
    pub at: [f64; 2],
    pub r: [f64; 2],
    pub k: f64,
}

// what a spot of a wheel is
const IS_RIM: u8 = 1;
const IS_SPOKE: u8 = 2;
const IS_HUB: u8 = 4;
const IS_LINE: u8 = 8;
const IS_DOT: u8 = 16;
const IS_GREASY: u8 = 32;
const WORK: u8 = 64;
const PLATE: u8 = IS_RIM | IS_HUB;

/// A wheel seen flat from above at angle 0, as a table of what is where.
struct Wheel {
    n: i64,
    cells: Vec<u8>,
}

/// Units from one spot of a wheel's table to the next.
const FINE: f64 = 0.0125;

impl Wheel {
    fn new(reach: f64, spot: impl Fn(f64, f64) -> u8) -> Wheel {
        let n = (reach / FINE).ceil() as i64;
        let mut cells = Vec::with_capacity(((2 * n + 1) * (2 * n + 1)) as usize);
        for v in -n..=n {
            for u in -n..=n {
                cells.push(spot(u as f64 * FINE, v as f64 * FINE));
            }
        }
        Wheel { n, cells }
    }

    /// What is at `p` from its shaft with the wheel turned by the angle whose cosine and sine are `cs`.
    fn at(&self, p: [f64; 2], cs: [f64; 2]) -> u8 {
        let mid = self.n as f64 + 0.5;
        let u = (p[0] * cs[0] + p[1] * cs[1]) / FINE + mid;
        let v = (p[1] * cs[0] - p[0] * cs[1]) / FINE + mid;
        let w = 2 * self.n + 1;
        if u < 0.0 || v < 0.0 || u >= w as f64 || v >= w as f64 {
            return 0;
        }
        self.cells[(v as i64 * w + u as i64) as usize]
    }
}

/// What wheel `i` is at `u`, `v` from its shaft.
fn spot(i: usize, u: f64, v: f64) -> u8 {
    let r = dmath::hypot(u, v);
    let a = dmath::atan2(v, u);
    let round = |n: i32| {
        let s = a / (2.0 * PI / f64::from(n)) + 0.5;
        (s - s.floor() - 0.5, s.floor() as i32)
    };
    let (f, which) = round(TEETH[i]);
    let k = r - PITCH[i];
    let half = if k < 0.0 {
        WIDE[1] + (-k / UNDER).min(1.0) * (WIDE[0] - WIDE[1])
    } else {
        WIDE[1] - k / OVER * (WIDE[1] - WIDE[2])
    };
    let mut is = 0;
    if r <= HUB[i] {
        is |= IS_HUB;
    } else if r > RIM[i] {
        if r < PITCH[i] - UNDER || (r < PITCH[i] + OVER && f.abs() < half) {
            is |= IS_RIM;
        }
        if r > PITCH[i] - 0.9 * UNDER {
            is |= WORK;
            if (f.abs() - 0.19).abs() < 0.05 && which.rem_euclid(3) != 1 {
                is |= IS_GREASY;
            }
        }
        // what shows that it turns: a line engraved in the rim, a drilled dot at every second tooth
        if (r - RIM[i] - 0.085).abs() < 0.016 {
            is |= IS_LINE;
        }
        let (g, _) = round(TEETH[i] / 2);
        let off = g * 4.0 * PI / f64::from(TEETH[i]) * r;
        if dmath::hypot(off, r - (PITCH[i] - UNDER - 0.10)) < 0.045 {
            is |= IS_DOT;
        }
    } else {
        let (g, _) = round(SPOKES[i]);
        let off = (g * 2.0 * PI / f64::from(SPOKES[i])).abs();
        let across = dmath::sin(off.min(PI / 2.0)) * r;
        // slender in the middle, with a fillet at the rim
        let u = r / RIM[i] - 0.5;
        let wide = 0.066 + 0.20 * u * u + 0.9 * (r - RIM[i] + 0.10).max(0.0);
        if off < PI / 2.0 && across < wide {
            is |= IS_SPOKE;
        }
    }
    is
}

static WHEELS: LazyLock<[Wheel; 2]> =
    LazyLock::new(|| [0, 1].map(|i| Wheel::new(PITCH[i] + OVER + 0.05, |u, v| spot(i, u, v))));
static SLOWS: LazyLock<[Wheel; 2]> =
    LazyLock::new(|| [0, 1].map(|i| Wheel::new(SLOW[i].r + 0.05, |u, v| slow_spot(&SLOW[i], u, v))));

/// The two slower wheels in the deep: their teeth, radius, middle, how high their face is, how much they turn with the
/// big one, how bright they are.
struct Slow {
    n: f64,
    r: f64,
    at: [f64; 2],
    y: f64,
    turns: f64,
    lit: f64,
}
const SLOW: [Slow; 2] = [
    Slow {
        n: 36.0,
        r: 1.30,
        at: [-1.75, 0.55],
        y: -0.78,
        turns: -0.44,
        lit: 0.80,
    },
    Slow {
        n: 30.0,
        r: 1.25,
        at: [0.62, 0.30],
        y: -1.08,
        turns: 0.53,
        lit: 0.66,
    },
];

/// Whether a slow wheel is anything at `u`, `v` from its middle: its rim with its teeth, five spokes, its hub.
fn slow_spot(w: &Slow, u: f64, v: f64) -> u8 {
    let (r, a) = (dmath::hypot(u, v), dmath::atan2(v, u));
    let near = |n: f64| {
        let s = a * n / (2.0 * PI) + 0.5;
        (s - s.floor() - 0.5).abs() / n * 2.0 * PI
    };
    let rim = r > 0.80 * w.r && r < w.r + 0.05 && (r < w.r - 0.07 || near(w.n) * w.n < 0.25 * 2.0 * PI);
    let spoke = r <= 0.82 * w.r && (dmath::sin(near(5.0)) * r < 0.06 || r < 0.20);
    u8::from(rim || spoke)
}

/// The length of a way (this runs for every pixel).
fn len(a: f64, b: f64) -> f64 {
    (a * a + b * b).sqrt()
}

/// The amber light of the deep at a place.
fn lamp(p: [f64; 2]) -> f64 {
    let (a, b) = (p[0] + 0.1, p[1] - 0.1);
    1.15 * dmath::exp(-(a * a / 3.6 + b * b / 1.7))
}

/// Whether a place is so near the hole that it matters where in it or round it it is.
pub(super) fn near(p: [f64; 2]) -> bool {
    p[1].abs() < HOLE[0] + 0.85 && p[0] > -PITCH[0] - HOLE[0] - 0.95 && p[0] < PITCH[1] + HOLE[1] + 1.0
}

/// How far outside the hole a place is (inside: less than 0).
pub(super) fn outside(p: [f64; 2]) -> f64 {
    let d = [
        len(p[0] + PITCH[0] + SPREAD[0], p[1]) - HOLE[0],
        len(p[0] - PITCH[1] - SPREAD[1], p[1]) - HOLE[1],
    ];
    let h = (1.0 - (d[0] - d[1]).abs() / WAIST).max(0.0);
    d[0].min(d[1]) - h * h * WAIST * 0.25
}

/// How far outside the pitch circle of wheel `i`, whose shaft is at `c`, the place `p` is.
fn outside_pitch(c: [f64; 2], p: [f64; 2], i: usize) -> f64 {
    len(p[0] - c[0], p[1] - c[1]) - PITCH[i]
}

/// What a pixel shows, for the line drawn round things: which of them, and how high it is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Seen {
    c: V3,
    what: u8,
    y: f64,
}

/// The things a pixel may show.
const CANVAS: u8 = 0;
const DEEP: u8 = 1;
const PLATES: [u8; 2] = [2, 3];
const HUBS: [u8; 2] = [4, 5];
const BRIDGE: u8 = 6;
const ROD: u8 = 7;

/// A frame's machine, ready to be asked for its pixels.
struct View<'a> {
    m: &'a Machine,
    shades: &'a [Shade],
    /// The light of the hall on the wheels.
    hall: V3,
    /// The shafts, the cosine and sine of the wheels' angles, the height of their faces, the way to the light.
    shaft: [[f64; 2]; 2],
    turn: [[f64; 2]; 2],
    slow_turn: [[f64; 2]; 2],
    top: f64,
    light: [f64; 2],
    /// Where the leaves' edges are.
    leaves: [f64; 2],
}

impl Machine {
    /// The shafts, as `[u, z]` from the nip.
    fn shafts(&self) -> [[f64; 2]; 2] {
        [
            [-PITCH[0] - GIVES[0] * self.part, 0.0],
            [PITCH[1] + GIVES[1] * self.part, 0.0],
        ]
    }

    /// The point `u`, `z` of the machine on the screen's floor.
    pub fn on_floor(&self, p: [f64; 2]) -> [f64; 2] {
        [self.side * (NIP + p[0]), p[1]]
    }

    /// The point of the screen's floor `p` in the machine.
    pub fn off_floor(&self, p: [f64; 2]) -> [f64; 2] {
        [self.side * p[0] - NIP, p[1]]
    }

    /// The big wheel's shaft on the screen's floor.
    pub fn shaft(&self) -> [f64; 2] {
        self.on_floor(self.shafts()[0])
    }

    /// How high the wheels' faces are.
    pub fn top(&self) -> f64 {
        SUNK + (TOP - SUNK) * self.rise
    }

    /// The angle of each wheel.
    fn angles(&self) -> [f64; 2] {
        let a = self.turned * 2.0 * PI / f64::from(TEETH[0]);
        [
            a,
            PI + PI / f64::from(TEETH[1]) - a * f64::from(TEETH[0]) / f64::from(TEETH[1]),
        ]
    }

    /// A point on the big wheel's pitch circle, `back` teeth behind the nip.
    pub fn on_rim(&self, back: f64) -> [f64; 2] {
        let a = back * 2.0 * PI / f64::from(TEETH[0]);
        let c = self.shafts()[0];
        self.on_floor([c[0] + PITCH[0] * dmath::cos(a), c[1] + PITCH[0] * dmath::sin(a)])
    }

    fn view<'a>(&'a self, shades: &'a [Shade], hall: V3) -> View<'a> {
        let turn = self.angles().map(|a| [dmath::cos(a), dmath::sin(a)]);
        let slow_turn = SLOW.each_ref().map(|w| {
            let a = self.turned * 2.0 * PI / f64::from(TEETH[0]) * w.turns;
            [dmath::cos(a), dmath::sin(a)]
        });
        let reach = [
            2.0 * (PITCH[0] + SPREAD[0] + 0.30) + 0.05,
            2.0 * (PITCH[1] + SPREAD[1] + 0.20) + 0.05,
        ];
        View {
            m: self,
            shades,
            hall,
            shaft: self.shafts(),
            turn,
            slow_turn,
            top: self.top(),
            light: [self.side * LIGHT[0], LIGHT[1]],
            leaves: reach.map(|r| r * self.open),
        }
    }

    /// The part of the picture it is in, `pad` pixels more on every side.
    fn window(&self, cam: &Cam, pad: f64) -> Cel {
        let at = |u: f64, z: f64, y: f64| {
            let p = self.on_floor([u, z]);
            px(cam, p[0], p[1], y).0
        };
        let far = [PITCH[0] + SPREAD[0] + HOLE[0], PITCH[1] + SPREAD[1] + HOLE[1]];
        Cel::round(
            [
                at(-far[0], 0.0, 0.0),
                at(far[1], 0.0, 0.0),
                at(-PITCH[0], -HOLE[0], TOP),
                at(-PITCH[0], HOLE[0], 0.0),
            ],
            pad,
        )
    }

    /// Where the window's pixels look, in the machine: the point of the canvas under each, and how far that moves for
    /// each unit up. (All rays meet in the camera, so one plane gives the others.)
    fn rays(&self, cam: &Cam, win: &Cel) -> Vec<([f64; 2], [f64; 2])> {
        let xs: Vec<f64> = (0..win.w).map(|x| (win.x0 + x) as f64).collect();
        let eye = self.off_floor([cam.pos[0], cam.pos[2]]);
        let mut out = Vec::with_capacity((win.w * win.h) as usize);
        for y in 0..win.h {
            let (gx, gz, _) = cam.ground_hit(&xs, &vec![(win.y0 + y) as f64; xs.len()], 0.0);
            out.extend(gx.into_iter().zip(gz).map(|(x, z)| {
                let a = self.off_floor([x, z]);
                (a, [(eye[0] - a[0]) / cam.pos[1], (eye[1] - a[1]) / cam.pos[1]])
            }));
        }
        out
    }

    /// Draws it into the canvas. `hall` is the light of the hall on it, `shades` what shades it.
    pub fn draw(&self, cam: &Cam, fr: &mut Frame, hall: V3, shades: &[Shade]) {
        if self.open <= 0.0 {
            return;
        }
        let win = self.window(cam, 6.0);
        let view = self.view(shades, hall);
        let seen: Vec<Option<Seen>> = self
            .rays(cam, &win)
            .into_iter()
            .zip(win.cells())
            .map(|((a, up), (x, y))| view.see(a, up, (x, y), under(fr, x, y)))
            .collect();
        let get = |x: i64, y: i64| {
            let (a, b) = (x - win.x0, y - win.y0);
            (a >= 0 && b >= 0 && a < win.w && b < win.h)
                .then(|| seen[(b * win.w + a) as usize])
                .flatten()
        };
        let z = px(cam, 0.0, 0.0, 0.0).1;
        for (x, y) in win.cells() {
            let here = get(x, y);
            let (what, high) = here.map_or((CANVAS, 0.0), |s| (s.what, s.y));
            // a line of ink round whatever stands over what is here
            let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| {
                get(x + d.0, y + d.1).is_some_and(|s| s.what >= PLATES[0] && s.what != what && s.y > high + 0.02)
            });
            if edge {
                set(fr, x, y, INK, z);
            } else if let Some(s) = here {
                set(fr, x, y, s.c, z);
            }
        }
    }

    /// The teeth that bite, drawn again over the enemy: those that reach over its glass, a ball at `c` on the screen,
    /// `r` pixels wide and high to each side, `z` deep.
    pub fn bite(&self, cam: &Cam, fr: &mut Frame, hall: V3, (c, r): (P2, P2), z: f64) {
        let win = Cel::round([(c.0 - r.0, c.1 - r.1), (c.0 + r.0, c.1 + r.1)], 9.0);
        let view = self.view(&[], hall);
        let teeth: Vec<Option<V3>> = self
            .rays(cam, &win)
            .into_iter()
            .zip(win.cells())
            .map(|((a, up), at)| view.tooth(a, up, at))
            .collect();
        let get = |x: i64, y: i64| {
            let (a, b) = (x - win.x0, y - win.y0);
            (a >= 0 && b >= 0 && a < win.w && b < win.h)
                .then(|| teeth[(b * win.w + a) as usize])
                .flatten()
        };
        for (x, y) in win.cells() {
            let d = (
                (x as f64 + 0.5 - c.0) / (r.0 + 2.0),
                (y as f64 + 0.5 - c.1) / (r.1 + 2.0),
            );
            if d.0 * d.0 + d.1 * d.1 > 1.0 {
                continue;
            }
            if let Some(col) = get(x, y) {
                set(fr, x, y, col, z);
            } else if [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|d| get(x + d.0, y + d.1).is_some())
            {
                set(fr, x, y, INK, z);
            }
        }
    }
}

impl View<'_> {
    /// Whether the leaves are open over `p`.
    fn opened(&self, p: [f64; 2]) -> bool {
        p[0] > -self.leaves[0] && p[0] < self.leaves[1]
    }

    /// What wheel `i` is at `p`.
    fn wheel(&self, i: usize, p: [f64; 2]) -> u8 {
        let c = self.shaft[i];
        WHEELS[i].at([p[0] - c[0], p[1] - c[1]], self.turn[i])
    }

    /// How much the shades leave of the light at `p`; dithered at their edges.
    fn shaded(&self, p: [f64; 2], at: (i64, i64)) -> f64 {
        let soft = bf_picture::config::BAYER[at.1.rem_euclid(4) as usize][at.0.rem_euclid(4) as usize];
        self.shades.iter().fold(1.0, |k, s| {
            let d = [(p[0] - s.at[0]) / s.r[0], (p[1] - s.at[1]) / s.r[1]];
            let far = (d[0] * d[0] + d[1] * d[1]).sqrt();
            if far < 0.80 + 0.35 * soft { k * (1.0 - s.k) } else { k }
        })
    }

    /// The face of wheel `i` at `p`, which is `is` there.
    fn face(&self, i: usize, p: [f64; 2], is: u8, at: (i64, i64)) -> V3 {
        let c = self.shaft[i];
        let d = [p[0] - c[0], p[1] - c[1]];
        let r = len(d[0], d[1]).max(1e-6);
        let l = self.light;
        // brushed round the shaft: two fans of light that stand still while the wheel turns under them
        let along = ((d[0] * l[0] + d[1] * l[1]) / r).abs();
        let past = ((d[0] * (0.27 * l[0] - 0.96 * l[1]) + d[1] * (0.27 * l[1] + 0.96 * l[0])) / r).abs();
        let p2 = |v: f64| v * v;
        let p8 = |v: f64| p2(p2(p2(v)));
        let mut b = 0.47 + 0.36 * p8(along) + 0.13 * p8(p8(past));
        // its edges: bright where they face the light, dark where they turn away
        let e = 0.034;
        let solid = |q: [f64; 2]| {
            let own = self.wheel(i, q) & (PLATE | IS_SPOKE);
            if is & IS_SPOKE == 0 { own & PLATE != 0 } else { own != 0 }
        };
        if !solid([p[0] + e * l[0], p[1] + e * l[1]]) {
            b += 0.36;
        } else if !solid([p[0] - e * l[0], p[1] - e * l[1]]) {
            b -= 0.24;
        }
        if is & IS_SPOKE != 0 {
            b -= 0.08;
        }
        if is & IS_LINE != 0 {
            b -= 0.20;
        }
        if is & IS_DOT != 0 {
            b -= 0.42;
        }
        let mut col = ramp(&BRASS, b.clamp(0.0, 0.999), at.0 as usize, at.1 as usize, 0.42);
        if is & IS_GREASY != 0 {
            col = GREASE;
        }
        let k = self.shaded(p, at) * (0.42 + 0.58 * self.m.rise);
        std::array::from_fn(|j| col[j] * k * self.hall[j])
    }

    /// The side of a wheel at `p`, `up` of the way from its foot to its face: lit from below.
    fn side(&self, p: [f64; 2], up: f64, at: (i64, i64)) -> V3 {
        let b = 0.10 + 0.42 * lamp(p) * (1.0 + 0.6 * self.m.flare) + 0.12 * up;
        let c = ramp(&BRASS, b.min(0.999), at.0 as usize, at.1 as usize, 0.5);
        let k = 0.5 + 0.5 * self.m.rise;
        [c[0] * 1.08 * k, c[1] * 0.92 * k, c[2] * 0.80 * k]
    }

    /// The cap of hub `i` at `p`, `r` of the way out: a polished dome with the square arbor in it.
    fn cap(&self, i: usize, p: [f64; 2], at: (i64, i64)) -> V3 {
        let c = self.shaft[i];
        let d = [p[0] - c[0], p[1] - c[1]];
        let big = CAPS * HUB[i];
        let [co, si] = self.turn[i];
        let sq = [(d[0] * co + d[1] * si).abs(), (d[1] * co - d[0] * si).abs()];
        let arbor = 0.36 * big;
        if sq[0].max(sq[1]) < arbor {
            let lit = 0.55 - 0.3 * (d[0] * self.light[0] + d[1] * self.light[1]) / arbor;
            return ramp(&STEEL, lit.clamp(0.0, 0.99), at.0 as usize, at.1 as usize, 0.3);
        }
        let lit = 0.62 + 0.42 * (d[0] * self.light[0] + d[1] * self.light[1]) / big;
        let c = ramp(&BRASS, lit.clamp(0.0, 0.999), at.0 as usize, at.1 as usize, 0.42);
        let k = self.shaded(p, at) * (0.42 + 0.58 * self.m.rise);
        std::array::from_fn(|j| c[j] * k * self.hall[j])
    }

    /// A tooth over the glass: the working part of a wheel's face, where the ray from `a` (at the canvas; `up` more a
    /// unit higher) meets it.
    fn tooth(&self, a: [f64; 2], up: [f64; 2], at: (i64, i64)) -> Option<V3> {
        let p = [a[0] + up[0] * self.top, a[1] + up[1] * self.top];
        (0..2).find_map(|i| {
            let is = self.wheel(i, p);
            (is & IS_RIM != 0 && is & WORK != 0).then(|| {
                // rubbed hot, from their tips on
                let tip = 1.0 - (outside_pitch(self.shaft[i], p, i).abs() / 0.30).min(1.0);
                let soft = bf_picture::config::BAYER[at.1.rem_euclid(4) as usize][at.0.rem_euclid(4) as usize];
                let hot = ((self.m.heat * (0.35 + 0.65 * tip) * 3.0 + soft - 0.5).round() / 3.0).clamp(0.0, 1.0);
                mix(self.face(i, p, is, at), GLOW, 0.85 * hot)
            })
        })
    }

    /// What the pixel `at` shows, whose ray meets the canvas at `a` and moves by `up` a unit higher; `here` is the
    /// canvas there. Nothing where the canvas stays as it is.
    fn see(&self, a: [f64; 2], up: [f64; 2], at: (i64, i64), here: V3) -> Option<Seen> {
        let on = |y: f64| [a[0] + up[0] * y, a[1] + up[1] * y];
        let far = outside(a);
        let open = self.opened(a);
        // the wheels stand over the canvas, or lie under it and are seen through the hole
        if open && (self.top > 0.0 || far < 0.0) {
            let through = |y: f64| y > 0.0 || far < 0.0;
            for i in 0..2 {
                let y = self.top + CAP;
                for step in 0..=4 {
                    let y = y - CAP * f64::from(step) / 4.0;
                    let p = on(y);
                    let d = [p[0] - self.shaft[i][0], p[1] - self.shaft[i][1]];
                    let r = CAPS * HUB[i];
                    if d[0] * d[0] + d[1] * d[1] < r * r && through(y) {
                        let c = if step == 0 {
                            self.cap(i, p, at)
                        } else {
                            BRASS[1].map(|c| c * (0.5 + 0.5 * self.m.rise))
                        };
                        return Some(Seen { c, what: HUBS[i], y });
                    }
                }
            }
            for step in 0..=8 {
                let y = self.top - THICK * f64::from(step) / 8.0;
                if !through(y) {
                    break;
                }
                let p = on(y);
                let low = self.top - y >= LOWER;
                for (i, &plate) in PLATES.iter().enumerate() {
                    let is = self.wheel(i, p);
                    let there = is & (if low { PLATE | IS_SPOKE } else { PLATE }) != 0;
                    if !there {
                        continue;
                    }
                    let flat = step == 0 || (is & IS_SPOKE != 0 && step == 2);
                    let c = if flat {
                        self.face(i, p, is, at)
                    } else {
                        self.side(p, 1.0 - f64::from(step) / 8.0, at)
                    };
                    return Some(Seen { c, what: plate, y });
                }
            }
        }
        if far >= 0.0 {
            return self.lip(a, far, at, here);
        }
        if !open {
            return self.leaf(a, at, here);
        }
        Some(self.deep(on, at))
    }

    /// The canvas round the hole: its brass hem and the shadow it throws, once the leaves have reached it.
    fn lip(&self, a: [f64; 2], far: f64, _at: (i64, i64), here: V3) -> Option<Seen> {
        if far > 0.11 || !self.opened(a) {
            return None;
        }
        let c = if far < 0.05 {
            // lit where it faces the light
            let d = [outside([a[0] + 0.02, a[1]]) - far, outside([a[0], a[1] + 0.02]) - far];
            let lit = (d[0] * self.light[0] + d[1] * self.light[1]) / 0.02;
            if lit < -0.1 {
                BRASS[5]
            } else if lit < 0.6 {
                BRASS[4]
            } else {
                BRASS[3]
            }
        } else {
            here.map(|c| c * 0.62)
        };
        Some(Seen {
            c,
            what: CANVAS,
            y: 0.0,
        })
    }

    /// A leaf of the canvas over the hole: pushed together in folds, its edge rolled up.
    fn leaf(&self, a: [f64; 2], at: (i64, i64), here: V3) -> Option<Seen> {
        let side = if a[0] < 0.0 {
            -self.leaves[0] - a[0]
        } else {
            a[0] - self.leaves[1]
        };
        let edge = [
            ([0.0, 0.026], 0.0),
            ([0.026, 0.055], 1.45),
            ([0.055, 0.09], 1.12),
            ([0.09, 0.125], 0.62),
        ];
        for (s, k) in edge {
            if (s[0]..s[1]).contains(&side) {
                let c = if k == 0.0 {
                    INK
                } else {
                    // (its crest catches the light from below: on a black floor that is all there is of it)
                    let crest = if k > 1.4 { 0.42 } else { 0.0 };
                    std::array::from_fn(|j| (here[j] * k + 16.0 * (k - 0.6)).clamp(AMBER[j] * crest, 255.0))
                };
                return Some(Seen {
                    c,
                    what: CANVAS,
                    y: 0.0,
                });
            }
        }
        let soft = 1.0 - ss(0.35, 1.15, side);
        if soft <= 0.0 {
            return None;
        }
        let wave = 0.5 + 0.5 * dmath::cos(side * 19.0 + 0.7 * dmath::sin(a[1] * 2.3));
        let v = (wave * 3.0 + bf_picture::config::BAYER[at.1.rem_euclid(4) as usize][at.0.rem_euclid(4) as usize])
            .floor()
            / 3.0;
        let k = 1.0 + soft * (0.62 * v - 0.42);
        Some(Seen {
            c: here.map(|c| (c * k + 9.0 * soft * v).min(255.0)),
            what: CANVAS,
            y: 0.0,
        })
    }

    /// Down in the hole, along the ray `on`.
    fn deep(&self, on: impl Fn(f64) -> [f64; 2], at: (i64, i64)) -> Seen {
        let hot = 1.0 + 0.9 * self.m.flare + 1.6 * (1.0 - ss(0.05, 0.45, self.m.open));
        let (x, y) = (at.0 as usize, at.1 as usize);
        let show = |c: V3, what: u8, y: f64| Seen { c, what, y };
        const STEPS: i32 = 30;
        let mut last = 0.0;
        // how far a step goes across the floor; so many steps from here on it cannot meet the wall
        let step = {
            let (a, b) = (on(0.0), on(FLOOR / f64::from(STEPS)));
            len(b[0] - a[0], b[1] - a[1]).max(1e-6)
        };
        let mut clear = 0;
        for i in 0..=STEPS {
            let h = FLOOR * f64::from(i) / f64::from(STEPS);
            let p = on(h);
            let fog = (1.12 + 0.62 * h).clamp(0.25, 1.0);
            let light = || lamp(p) * hot;
            let wall = i >= clear && {
                let far = outside(p);
                clear = i + ((-far / step) as i32).max(1);
                far >= 0.0
            };
            if wall {
                // the wall: the canvas's own thickness, then planks
                let c = if h > -0.10 {
                    [146.0, 136.0, 118.0]
                } else if h > -0.15 {
                    PLANK[0]
                } else {
                    let s = p[0] * 3.2 + 100.0;
                    let gap = s - s.floor() < 0.10;
                    let grain = 0.05 * rnd(41, s.floor() as u64);
                    let b = (0.10 + grain + 0.62 * light() * (1.15 + 0.75 * h).clamp(0.2, 1.0)).min(0.99);
                    ramp(&PLANK, if gap { 0.4 * b } else { b }, x, y, 0.5)
                };
                return show(c, DEEP, h);
            }
            // the shafts go down to the floor
            for i in 0..2 {
                let d = [p[0] - self.shaft[i][0], p[1] - self.shaft[i][1]];
                if d[0] * d[0] + d[1] * d[1] < 0.0081 && h < self.top - THICK {
                    let b = 0.40 - 3.2 * d[0] * self.m.side + 0.25 * light();
                    let c = ramp(&STEEL, (b * fog).clamp(0.0, 0.99), x, y, 0.3);
                    return show(c, ROD, h);
                }
            }
            let crosses = |y: f64| h <= y && last > y;
            if crosses(-0.42)
                && let Some(c) = self.bridge(on(-0.42), light(), at)
            {
                return show(c, BRIDGE, -0.42);
            }
            for (i, w) in SLOW.iter().enumerate() {
                for (y0, face) in [(w.y, true), (w.y - 0.05, false), (w.y - 0.10, false)] {
                    if crosses(y0)
                        && let Some(c) = self.slow(i, on(y0), face, fog * hot, at)
                    {
                        return show(c, DEEP, y0);
                    }
                }
            }
            last = h;
        }
        let p = on(FLOOR);
        let light = lamp(p) * hot;
        let turn = self.m.turned * 0.35;
        let oil = [(0.62, 5.0, 0.0), (-0.15, 4.0, 1.0)]
            .iter()
            .any(|&(z, k, s)| (p[1] - z - 0.07 * dmath::sin(p[0] * k + s + turn)).abs() < 0.045);
        let mut c = std::array::from_fn(|j| [16.0, 8.0, 14.0][j] + light * [92.0, 44.0, 14.0][j]);
        if oil {
            c = mix(c, HEART, (0.12 + 0.55 * light).min(0.9));
        }
        show(c, DEEP, FLOOR)
    }

    /// The steel bridge under the wheels, with its screws and a ruby.
    fn bridge(&self, p: [f64; 2], light: f64, at: (i64, i64)) -> Option<V3> {
        let (u, v) = (0.80 * p[0] + 0.60 * p[1], 0.80 * p[1] - 0.60 * p[0]);
        let end = |c: f64, r: f64| len(u - c, v) < r;
        if !((v.abs() < 0.13 && u.abs() < 1.6) || end(-1.2, 0.27) || end(1.15, 0.24)) {
            return None;
        }
        let (x, y) = (at.0 as usize, at.1 as usize);
        for c in [-1.2, 1.15] {
            if end(c, 0.055) {
                return Some(RUBY[2]);
            }
            if end(c, 0.13) {
                return Some(RUBY[if v < 0.0 { 1 } else { 0 }]);
            }
            if end(c, 0.17) {
                return Some(BRASS[4]);
            }
        }
        // ground in little rounds, as clockmakers do
        let pearl = [p[0] * 6.0, p[1] * 6.0].map(|v| v - v.floor() - 0.5);
        let round = pearl[0] * pearl[0] + pearl[1] * pearl[1] < 0.16;
        let edge = v.abs() > 0.095 && !end(-1.2, 0.27) && !end(1.15, 0.24);
        let b = 0.24 + if round { 0.10 } else { 0.0 } + 0.22 * light + if edge && v < 0.0 { 0.22 } else { 0.0 };
        Some(ramp(&STEEL, b.min(0.99), x, y, 0.3))
    }

    /// One of the slow wheels of the deep at `p`: its face or its side.
    fn slow(&self, i: usize, p: [f64; 2], face: bool, bright: f64, at: (i64, i64)) -> Option<V3> {
        let w = &SLOW[i];
        let d = [p[0] - w.at[0], p[1] - w.at[1]];
        if SLOWS[i].at(d, self.slow_turn[i]) == 0 {
            return None;
        }
        let r = len(d[0], d[1]);
        let along = ((d[0] * self.light[0] + d[1] * self.light[1]) / r.max(1e-6)).abs();
        let fan = 0.30 * along * along * along * along * along * along;
        let b = w.lit * (0.42 + fan + 0.60 * lamp(p)) * bright * if face { 0.66 } else { 0.24 };
        let c = ramp(&BRASS, b.clamp(0.0, 0.99), at.0 as usize, at.1 as usize, 0.42);
        Some([c[0] * 0.86, c[1] * 0.70, c[2] * 0.68])
    }
}

/// The greasy print both wheels leave on the canvas round the nip: how dark, 0 to 1.
static PRINT: LazyLock<Sheet<f32>> = LazyLock::new(|| {
    let turn = [[1.0, 0.0], [-0.966, -0.259]];
    Sheet::new([-2.8, -1.5], [2.2, 1.5], FINE, |p| {
        let mut k = 0.0_f32;
        for (i, turn) in turn.into_iter().enumerate() {
            let c = [[-PITCH[0], 0.0], [PITCH[1], 0.0]][i];
            let is = WHEELS[i].at([p[0] - c[0], p[1] - c[1]], turn);
            if is & (IS_RIM | WORK) == IS_RIM | WORK {
                k = k.max(1.0);
            } else if is & IS_LINE != 0 {
                k = k.max(0.7);
            } else if is & (IS_SPOKE | IS_RIM) != 0 {
                k = k.max(0.34);
            }
        }
        // smeared: some of it did not take
        let cell = ((p[0] * 14.0 + 400.0) as u64) * 977 + (p[1] * 14.0 + 400.0) as u64;
        k * if rnd(42, cell) < 0.16 { 0.35 } else { 1.0 }
    })
});

/// How dark the print is at `p` from the nip.
pub(super) fn print(p: [f64; 2]) -> f64 {
    PRINT.at(p).map_or(0.0, f64::from)
}

/// Builds what is looked up, so that no frame has to.
pub(super) fn ready() {
    LazyLock::force(&SLOWS);
    LazyLock::force(&PRINT);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn machine(turned: f64) -> Machine {
        Machine {
            side: 1.0,
            open: 1.0,
            rise: 1.0,
            turned,
            part: 0.0,
            flare: 0.0,
            heat: 0.0,
        }
    }

    /// The two wheels' teeth never lie over each other, however far they have turned.
    #[test]
    fn the_wheels_mesh() {
        for i in 0..20 {
            let m = machine(0.173 * f64::from(i));
            let v = m.view(&[], [1.0; 3]);
            let mut both = 0;
            for a in -40..=40 {
                for b in -60..=60 {
                    let p = [f64::from(a) * 0.01, f64::from(b) * 0.01];
                    both += i32::from(v.wheel(0, p) & v.wheel(1, p) & IS_RIM != 0);
                }
            }
            // a tooth is about 700 of these spots
            assert!(both < 40, "{both} at {}", m.turned);
        }
    }

    /// The whole machine with its hem is inside the ropes.
    #[test]
    fn the_hole_is_in_the_ring() {
        let mut most = 0.0_f64;
        for a in -300..=300 {
            for b in -200..=200 {
                let p = [f64::from(a) * 0.01, f64::from(b) * 0.01];
                if outside(p) < 0.05 {
                    most = most.max((p[0] + NIP).abs() + p[1].abs());
                }
            }
        }
        assert!(most < 3.0 * std::f64::consts::SQRT_2, "{most}");
    }
}
