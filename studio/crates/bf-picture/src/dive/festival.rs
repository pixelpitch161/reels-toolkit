//! The festival round the stage at dusk ([`Festival`]), drawn through the look kit: the sky with the sun going down
//! behind the LED wall, the far trees, tents and pennants, the trampled field with its lit stalls, festoons and
//! strollers, the stage's body with its light strips and footlights, the truss with its lamps and beams, the speakers,
//! and the haze and motes in the air. The crowd before the stage is the [`Crowd`](super::crowd::Crowd)'s, the stage's top
//! the [`Sheet`]'s, the LED wall's face the [`Led`]'s, the light the [`ShowNow`]'s.

use bf_core::dmath;
use bf_dive::clock::VIDEO;

use super::banner::TOP_BAR;
use super::geo::{Edge, Geo, Side};
use super::led::Led;
use super::pen::{INK, hex, mix};
use super::pits::Pits;
use super::sheet::{EDGE, RIM, Sheet};
use super::show::{LENS, ShowNow};
use crate::bold::px::rnd;
use crate::boxlook::fx::Frame;
use crate::boxlook::{Img, Item, Person, Solid, Surface, SurfaceOut, SurfacePx, View, fill_poly};
use crate::camera::V3;
use crate::config::{H, W};
use crate::look::Pic;
use crate::post;
use crate::ring::bayer;

/// The rim's cyan.
pub const LINE: V3 = hex(0x3ae8d8);
/// The festival's second light, orange.
pub const LINE2: V3 = hex(0xff9a5a);
/// The warm light of the footlights and the phones.
pub const LIGHT: V3 = hex(0xffe8c0);

/// The stage's top, among [`Festival::surfaces`].
pub const STAGE: u32 = 0;
/// The field.
pub const FIELD: u32 = 1;
/// The fog in the pits.
pub const FOG: u32 = 2;

/// The motes in the light.
const MOTES: u64 = 90;

/// The things the festival draws among the balls, by depth ([`Festival::items`]).
const TREES: u64 = 1;
const WALL: u64 = 2;
const TRUSS: u64 = 3;
/// (the stage's fronts, one key each)
const LIPS: u64 = 100;
const ARRAYS: u64 = 5;
const SUBS: u64 = 6;
const STALLS: u64 = 7;
const FESTOONS: u64 = 8;
/// (the pits' lamps, one key each)
const LAMPS: u64 = 500;
/// Keys from here on are the picture's own.
pub const OWN: u64 = 1000;

/// The place: what never changes in it, worked out once.
#[derive(Clone, Debug, PartialEq)]
pub struct Festival {
    geo: Geo,
    /// The place's scale: 1 on a stage of 7 squares.
    u: f64,
    /// The sky's plane.
    sky_y: f64,
    /// The sky's horizon and scale as the whole-stage view shows it.
    far: Far,
    /// The field, worked out once.
    ground: Ground,
    /// The stage's open edges, its inner corners and its fronts ([`Geo::edges`], [`Geo::nooks`], [`Geo::lips`]).
    edges: Vec<Edge>,
    nooks: Vec<((f64, f64), (f64, f64))>,
    lips: Vec<(f64, f64, f64)>,
    pits: Pits,
    solids: Vec<Solid>,
    people: Vec<Person>,
}

/// The far scenery's measure: the sky's plane in the pixels of the whole-stage view, where only the strip above the LED
/// wall's top edge shows. A point there is `(px, up)`: the screen's column and how many rows over the wall's top.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Far {
    mid: f64,
    /// The height of the wall's top edge on the plane.
    base: f64,
    /// Floor units a pixel across and a row up.
    across: f64,
    row: f64,
}

impl Far {
    fn new(geo: &Geo, sky_y: f64) -> Far {
        let whole = geo.whole();
        let view = geo.view((whole.0, whole.1, 1.0), (0.0, 0.0));
        let mid = geo.side() / 2.0;
        // the height on the plane that shows on screen row `v`
        let height = |v: f64| {
            let (mut lo, mut hi) = (-4.0 * geo.side(), 4.0 * geo.side());
            for _ in 0..50 {
                let h = 0.5 * (lo + hi);
                if view.to_screen(mid, sky_y, h).1 > v {
                    lo = h;
                } else {
                    hi = h;
                }
            }
            0.5 * (lo + hi)
        };
        let wall = geo.wall();
        let edge = view.to_screen(mid, wall.y, wall.h1 + 9.0 * geo.side() / 700.0).1;
        let base = height(edge);
        Far {
            mid,
            base,
            across: 1.0 / view.px_per_unit(mid, sky_y, base),
            row: (height(edge - 40.0) - base) / 40.0,
        }
    }

    /// The point `(px, up)` of the plane, as `x` and height.
    fn at(&self, px: f64, up: f64) -> (f64, f64) {
        (self.mid + (px - 180.0) * self.across, self.base + up * self.row)
    }
}

/// The field's colour and its own light (the footlights and the stalls on it), a texel every [`Ground::CELL`] floor
/// units: its pattern never changes, so no frame works it out again.
#[derive(Clone, Debug, PartialEq)]
struct Ground {
    x0: f64,
    y0: f64,
    w: usize,
    h: usize,
    /// Colour and light.
    texels: Vec<[f32; 6]>,
}

impl Ground {
    const CELL: f64 = 6.0;

    /// The texels from `(x0, y0)` to `(x1, y1)`, each `at` its middle.
    fn new((x0, y0): (f64, f64), (x1, y1): (f64, f64), at: impl Fn(f64, f64) -> (V3, V3)) -> Ground {
        let cells = |a: f64, b: f64| ((b - a) / Ground::CELL).ceil() as usize + 1;
        let (w, h) = (cells(x0, x1), cells(y0, y1));
        let mut texels = Vec::with_capacity(w * h);
        for j in 0..h {
            for i in 0..w {
                let (a, e) = at(x0 + i as f64 * Ground::CELL, y0 + j as f64 * Ground::CELL);
                texels.push([a[0], a[1], a[2], e[0], e[1], e[2]].map(|v| v as f32));
            }
        }
        Ground { x0, y0, w, h, texels }
    }

    /// The colour and light at floor point `(x, y)`, between its four texels; past the edge, the edge's.
    fn at(&self, x: f64, y: f64) -> (V3, V3) {
        let split = |v: f64, n: usize| {
            let v = v.clamp(0.0, (n - 1) as f64 - 1e-6);
            (v as usize, (v - v.floor()) as f32)
        };
        let (i, u) = split((x - self.x0) / Ground::CELL, self.w);
        let (j, v) = split((y - self.y0) / Ground::CELL, self.h);
        let k = j * self.w + i;
        let t = &self.texels;
        let (a, b, c, d) = (&t[k], &t[k + 1], &t[k + self.w], &t[k + self.w + 1]);
        let m: [f64; 6] = std::array::from_fn(|n| {
            let (p, q) = (a[n] + (b[n] - a[n]) * u, c[n] + (d[n] - c[n]) * u);
            f64::from(p + (q - p) * v)
        });
        ([m[0], m[1], m[2]], [m[3], m[4], m[5]])
    }
}

/// The far tents: the screen column of each one's peak, its half width, how far its eave and its peak stand over the
/// wall's top edge (whole-stage view pixels, [`Far`]).
const TENTS: [(f64, f64, f64, f64); 5] = [
    (76.0, 18.0, 7.0, 23.0),
    (48.0, 12.0, 5.5, 16.0),
    (264.0, 20.0, 7.5, 25.0),
    (299.0, 13.0, 5.5, 17.0),
    (229.0, 10.0, 4.5, 13.0),
];
/// One far tree: its middle, width and top in the whole-stage view's pixels ([`Far`]), and whether it is a fir.
struct Tree {
    mid: f64,
    wide: f64,
    top: f64,
    fir: bool,
}

/// The treeline's back (0) or front (1) row: round crowns and firs, low where the sun stands.
fn trees(row: u32) -> Vec<Tree> {
    let tall = [1.25, 0.85][row as usize];
    let mut all = Vec::new();
    let mut px = -220.0;
    while px < 580.0 {
        let r = |n: u64| rnd(61 + n + 10 * u64::from(row), all.len() as u64);
        let wide = 7.0 + 7.0 * r(0);
        let mid = px + wide / 2.0;
        let clear = smooth(20.0, 52.0, (mid - SUN.0).abs());
        let fir = r(2) < 0.35;
        let top = (3.0 + 8.5 * r(1)) * tall * clear + 1.5 + if fir { 2.5 * clear } else { 0.0 };
        px += wide * 0.8;
        all.push(Tree { mid, wide, top, fir });
    }
    all
}

/// The sun's middle and radius, in the same measure: between two lamps, half behind the wall's edge.
const SUN: (f64, f64, f64) = (134.0, 3.0, 22.0);

fn smooth(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A smooth unevenness, 0 to 1: random heights on a net of `size` floor units, blended.
pub(super) fn uneven(seed: u64, x: f64, y: f64, size: f64) -> f64 {
    let (u, v) = (x / size + 4096.0, y / size + 4096.0);
    let (i, j) = (u.floor(), v.floor());
    let (a, b) = (smooth(0.0, 1.0, u - i), smooth(0.0, 1.0, v - j));
    let at = |i: f64, j: f64| rnd(seed, (i as u64) << 16 | j as u64);
    let row = |j: f64| at(i, j) + (at(i + 1.0, j) - at(i, j)) * a;
    row(j) + (row(j + 1.0) - row(j)) * b
}

/// `under` with light `col` over it, `k` strong: brighter toward `col`, never past white, so a coloured light keeps its
/// colour on a bright picture.
pub(super) fn lit(under: f64, col: f64, k: f64) -> f64 {
    under + col * k * (1.0 - under / 255.0).max(0.0)
}

/// A lamp's colour as its lens, halo and beam show it. The picture's top is dark, and a dark yellow is olive: a gold or
/// orange lamp burns redder than its side's ring, so that it reads as gold or orange there.
fn burning(col: V3) -> V3 {
    let (r, g, b) = (col[0], col[1], col[2]);
    if !(r >= g && g > b) {
        return col;
    }
    let hue = 60.0 * (g - b) / (r - b);
    // a pink or a red stays as it is
    let k = smooth(8.0, 20.0, hue);
    let warm = 33.0 + 0.2 * (hue - 23.0);
    let low = 0.6 * b;
    let gold = [r, low + (r - low) * warm / 60.0, low];
    mix(col, gold, k)
}

/// A floor point: `x`, `y` and the height.
type Point = (f64, f64, f64);

/// The speakers' horns.
const HORN: V3 = [124.0, 112.0, 148.0];

/// How bright the strip over the bar stands against the picture before the kit's darkening.
const LIFT: f64 = 0.94;
/// The rows from the top the bar's dark reaches down.
const OPEN_ROWS: usize = 230;

/// The metal of the truss and the speakers' boxes.
const METAL: V3 = [58.0, 54.0, 72.0];
const BOX: V3 = [34.0, 31.0, 44.0];

impl Festival {
    /// The festival round the stage `geo`, its lights in the `sides`' colours, left and right.
    pub fn new(geo: &Geo, sides: [[u8; 3]; 2]) -> Festival {
        let u = geo.side() / 700.0;
        let sky_y = -600.0 * u;
        let mut place = Festival {
            geo: *geo,
            u,
            sky_y,
            far: Far::new(geo, sky_y),
            ground: Festival::ground(geo),
            edges: geo.edges(),
            nooks: geo.nooks(),
            lips: geo.lips(),
            pits: Pits::new(geo, sides),
            solids: Vec::new(),
            people: Festival::strollers(geo),
        };
        place.solids = place.build();
        place
    }

    /// A few people on the festival ground beside the stage, dark shapes.
    fn strollers(geo: &Geo) -> Vec<Person> {
        let (w, u) = (geo.side(), geo.side() / 700.0);
        (0..14)
            .map(|k| {
                let r = |n: u64| rnd(300 + n, k);
                let out = 30.0 + (14.0 + 62.0 * r(0)) * u;
                Person {
                    at: (
                        if k % 2 == 0 { -out } else { w + out },
                        // most of them past the stalls, so the lit doorways show
                        w * if k % 7 < 2 {
                            0.22 + 0.06 * r(1)
                        } else {
                            0.56 + 0.42 * r(1)
                        },
                        Geo::FIELD_H,
                    ),
                    shirt: (r(2) * 12.0) as usize,
                    tone: [0.86, 0.66, 0.88].map(|c| c * (0.6 + 0.5 * r(3))),
                    ph: r(4),
                    ht: 0.92 + 0.18 * r(5),
                }
            })
            .collect()
    }

    /// The stalls on the festival ground: each one's middle, the line it stands on, and its half width.
    fn stalls(geo: &Geo) -> [(f64, f64, f64); 12] {
        let (w, u) = (geo.side(), geo.side() / 700.0);
        [
            (-64.0 * u, 0.15 * w, 21.0 * u),
            (-50.0 * u, 0.35 * w, 19.0 * u),
            (-112.0 * u, 0.02 * w, 24.0 * u),
            (w + 60.0 * u, 0.11 * w, 20.0 * u),
            (w + 53.0 * u, 0.30 * w, 20.0 * u),
            (w + 44.0 * u, 0.52 * w, 17.0 * u),
            // a second lane further out, for a camera that looks past the stage's side
            (-122.0 * u, 0.24 * w, 20.0 * u),
            (-110.0 * u, 0.46 * w, 19.0 * u),
            (-98.0 * u, 0.70 * w, 18.0 * u),
            (w + 124.0 * u, 0.20 * w, 20.0 * u),
            (w + 112.0 * u, 0.41 * w, 19.0 * u),
            (w + 100.0 * u, 0.66 * w, 18.0 * u),
        ]
    }

    /// The field: trampled grass and mud, dark; the footlights' and the strips' light falls round the stage's foot, and
    /// the stalls' light before their doors.
    fn ground(geo: &Geo) -> Ground {
        let (w, u) = (geo.side(), geo.side() / 700.0);
        let front = geo.front();
        let stalls = Festival::stalls(geo);
        let (lips, edges) = (geo.lips(), geo.edges());
        Ground::new((-500.0 * u, -600.0 * u), (w + 500.0 * u, front + 800.0), |x, y| {
            let rough = 0.6 * uneven(71, x, y, 120.0) + 0.4 * uneven(72, x, y, 38.0);
            let mud = smooth(0.35, 0.7, rough + 0.25 * smooth(front + 500.0, front, y));
            let blades = 0.8 + 0.4 * uneven(73, x, y, 11.0);
            let alb = mix([34.0, 46.0, 40.0], [52.0, 40.0, 46.0], mud).map(|c| c * blades);
            let mut light = [0.0; 3];
            let mut add = |col: V3, k: f64| {
                for (l, c) in light.iter_mut().zip(col) {
                    *l += c * k;
                }
            };
            let mut pit = 0.0f64;
            for &(a, b, line) in &lips {
                let d = y - line;
                let ends = smooth(a - 60.0, a + 30.0, x) * smooth(b + 60.0, b - 30.0, x);
                if d <= -20.0 || d > 400.0 || ends <= 0.0 {
                    continue;
                }
                if d > 0.0 {
                    pit = pit.max(ends * dmath::exp(-d / 60.0));
                }
                // a pool of warm light under each footlight, and between the pools the strip's cyan: on one spot the two
                // would add up to grey
                let off = ((x / 50.0 - (x / 50.0).floor()) - 0.5) * 50.0;
                let pool = dmath::exp(-(off * off) / 170.0);
                let near = d.max(0.0);
                add(
                    [138.0, 66.0, 24.0],
                    ends * (0.14 + 0.86 * pool) * dmath::exp(-near / 40.0) * (0.8 + 0.4 * rough),
                );
                add([0.0, 50.0, 60.0], ends * (1.0 - pool) * dmath::exp(-near / 26.0));
            }
            // the other edges' strips on the ground beside the stage and in its gaps
            for e in edges.iter().filter(|e| e.side != Side::Front) {
                let (along, d) = match e.side {
                    Side::Left => (y, e.line - x),
                    Side::Right => (y, x - e.line),
                    _ => (x, e.line - y),
                };
                if d > 0.0 && d < 200.0 {
                    let ends = smooth(e.span.0 - 40.0, e.span.0, along) * smooth(e.span.1 + 40.0, e.span.1, along);
                    add([4.0, 28.0, 32.0], ends * dmath::exp(-d / 30.0));
                }
            }
            for (sx, sy, half) in stalls {
                let (dx, dy) = ((x - sx) / (1.5 * half), (y - sy - 0.8 * half) / (1.9 * half));
                add([104.0, 48.0, 15.0], 0.7 * dmath::exp(-(dx * dx + dy * dy)));
            }
            // the sides' lamps hang right over the ground beside the stage: darker earth there, so the stage stays the
            // brightest thing
            let aside = smooth(-10.0, 30.0, geo.off((x, y))) * smooth(front + 60.0, front - 60.0, y);
            (alb.map(|c| c * (1.0 - 0.8 * pit) * (1.0 - 0.45 * aside)), light)
        })
    }

    /// The truss's towers: each one's left and right edge.
    fn towers(&self) -> [(f64, f64); 2] {
        let (w, u) = (self.geo.side(), self.u);
        [(-46.0 * u, -14.0 * u), (w + 14.0 * u, w + 46.0 * u)]
    }

    /// The truss beam's lower and upper height.
    fn beam(&self) -> (f64, f64) {
        (0.72 * self.geo.side(), 0.775 * self.geo.side())
    }

    /// The hanging speakers beside one tower (`-1` left, `1` right), top to bottom: each box's left and right edge, its
    /// front's `y` at its top and bottom, its lower and upper height.
    fn array(&self, lr: f64) -> Vec<[f64; 6]> {
        let (w, u) = (self.geo.side(), self.u);
        let mid = if lr < 0.0 { -71.0 * u } else { w + 71.0 * u };
        let mut top = 0.69 * w;
        let mut y = -10.0 * u;
        (0..12)
            .map(|k| {
                // the column curves: the lower boxes lean toward the crowd in front
                let lean = 0.3 * f64::from(k * k) * u;
                let h1 = top;
                let h0 = h1 - 34.0 * u;
                let (y1, y0) = (y, y - lean * 0.55);
                top = h0 - 3.0 * u;
                y = y0;
                [mid - 21.0 * u, mid + 21.0 * u, y1, y0, h0, h1]
            })
            .collect()
    }

    /// The low speakers on the field at the stage's front corners: left and right edge, back and front, height. A stage
    /// whose front is not one straight edge has the crowd there instead.
    pub(super) fn subs(&self) -> Vec<[f64; 5]> {
        if !self.geo.straight_front() {
            return Vec::new();
        }
        let (w, u) = (self.geo.side(), self.u);
        let (y0, y1) = (self.geo.front() + 7.0, self.geo.front() + 44.0);
        let top = -34.0;
        [-1.0, 1.0]
            .iter()
            .flat_map(|&lr| {
                (0..2).map(move |k| {
                    let x = 8.0 * u + 70.0 * u * f64::from(k);
                    let (a, b) = (x, x + 66.0 * u);
                    if lr < 0.0 {
                        [a - 20.0 * u, b - 20.0 * u, y0, y1, top]
                    } else {
                        [w - b + 20.0 * u, w - a + 20.0 * u, y0, y1, top]
                    }
                })
            })
            .collect()
    }

    /// Everything that stands and never moves.
    fn build(&self) -> Vec<Solid> {
        let (g, u) = (&self.geo, self.u);
        let wall = g.wall();
        let field = Geo::FIELD_H;
        let mut all = Vec::new();
        // the stage's body, under its top
        let quiet = |s: Solid| Solid { shadow: false, ..s };
        for (a, b, c, d) in g.slabs() {
            all.push(quiet(Solid::block(a, b, c, d, field, 0.0, [30.0, 25.0, 40.0])));
        }
        // the LED wall's frame and back
        let (a, b, y) = (wall.x0, wall.x1, wall.y);
        let rim = 9.0 * u;
        let block = |h0: f64, h1: f64| Solid::block(a - rim, y - 14.0, b + rim, y - 0.5, h0, h1, BOX);
        all.push(quiet(block(0.0, wall.h1 + rim)));
        if !(0..i32::from(g.n)).all(|c| g.on(c - (g.x0 / Geo::SQ) as i32, 0)) {
            // (seen through the stage's gaps and beside it, it stands on the field)
            all.push(quiet(block(field, 0.0)));
        }
        // the towers and the beam: corner posts, the bracing is drawn as an item
        let (h0, h1) = self.beam();
        let post = 7.0 * u;
        let (ya, yb) = (-46.0 * u, -16.0 * u);
        for (x0, x1) in self.towers() {
            for x in [x0, x1 - post] {
                all.push(quiet(Solid::block(x, yb - post, x + post, yb, field, h1, METAL)));
                all.push(quiet(Solid::block(x, ya, x + post, ya + post, field, h1, METAL)));
            }
        }
        let (x0, x1) = (self.towers()[0].0, self.towers()[1].1);
        for h in [h0, h1 - post] {
            all.push(quiet(Solid::block(x0, yb - post, x1, yb, h, h + post, METAL)));
        }
        // the hanging speakers
        for lr in [-1.0, 1.0] {
            for [xa, xb, y1, y0, lo, hi] in self.array(lr) {
                let back = y0.min(y1) - 40.0 * u;
                let mut s = quiet(Solid::block(xa, back, xb, y1.max(y0), lo, hi, BOX));
                // the front leans: its lower edge sits back
                for (pts, n) in &mut s.faces {
                    for p in pts.iter_mut() {
                        if p.1 > back + 1e-9 {
                            p.1 = if p.2 > (lo + hi) / 2.0 { y1 } else { y0 };
                        }
                    }
                    if n[1] > 0.5 {
                        *n = [0.0, 1.0, (y0 - y1) / (hi - lo)];
                    }
                }
                all.push(s);
            }
        }
        for [xa, xb, y0, y1, top] in self.subs() {
            all.push(quiet(Solid::block(xa, y0, xb, y1, field, top, BOX)));
        }
        all
    }

    /// The surfaces: the stage's top, in as many rectangles as its shape has, the fog in its pits and the field.
    pub fn surfaces(&self) -> Vec<Surface> {
        let (w, d) = (self.geo.side(), self.geo.depth());
        let far = 2600.0 * self.u;
        let top = |rect| Surface {
            key: STAGE,
            h: 0.0,
            rect: Some(rect),
            step: 5.0,
        };
        let mut all: Vec<Surface> = self.geo.slabs().into_iter().map(top).collect();
        all.extend(self.pits.surfaces(FOG));
        all.push(Surface {
            key: FIELD,
            h: Geo::FIELD_H,
            rect: Some((-far, self.sky_y, w + far, w.max(d) + far)),
            step: 6.0,
        });
        all
    }

    /// The solids that never move.
    pub fn solids(&self) -> &[Solid] {
        &self.solids
    }

    /// The people on the ground beside the stage.
    pub fn people(&self) -> &[Person] {
        &self.people
    }

    /// Where the sun stands: a point of the sky's plane at the wall's top edge, left of the middle and between two lamps,
    /// and its radius.
    fn sun(&self) -> ((f64, f64, f64), f64) {
        let (x, h) = self.far.at(SUN.0, SUN.1);
        ((x, self.sky_y, h), SUN.2 * self.far.across)
    }

    /// How many of the frame's rows show the sky, from the top: down to the field's far edge.
    fn sky_rows(&self, view: &View) -> usize {
        let edge = view.to_screen(self.far.mid, self.sky_y, Geo::FIELD_H).1;
        (edge.ceil() + 2.0).clamp(0.0, H as f64) as usize
    }

    /// The dusk sky's colours by height: its whole way from violet to a glowing orange inside the strip over the wall.
    /// Only the horizon glows: the deep violet over it leaves the stage the brightest thing.
    fn dusk(&self) -> Vec<(f64, V3)> {
        [
            (-6.0, 0xffbe5c),
            (5.0, 0xf48c3a),
            (15.0, 0xd44e46),
            (27.0, 0x962a5e),
            (42.0, 0x5a1e66),
            (62.0, 0x30185a),
            (110.0, 0x1a1042),
        ]
        .iter()
        .map(|&(up, c)| (self.far.at(0.0, up).1, hex(c)))
        .collect()
    }

    /// The dusk sky as [`crate::boxlook::fx::sky_wall`] draws it, but by the row: the camera is never turned, so a row of
    /// the sky stands at one height, and from the field's far edge down the field hides it.
    fn sky(&self, arr: &mut Img<f32>, view: &View) {
        let stops = self.dusk();
        let floor = view.floor();
        let line = floor.to_world(0.0, self.sky_y, 0.0)[2];
        for y in 0..self.sky_rows(view) {
            let (from, way) = view.ray(W as f64 / 2.0, y as f64);
            let height = (from[1] + (line - from[2]) / way[2] * way[1]) / floor.scale();
            let next = stops.partition_point(|s| s.0 < height).clamp(1, stops.len() - 1);
            let ((h0, c0), (h1, c1)) = (stops[next - 1], stops[next]);
            let col = mix(c0, c1, ((height - h0) / (h1 - h0)).clamp(0.0, 1.0));
            for (x, px) in arr.row_mut(y).as_chunks_mut::<3>().0.iter_mut().enumerate() {
                let dots = bayer(x, y);
                *px = col.map(|v| ((v / 6.0 + dots).floor() * 6.0) as f32);
            }
        }
    }

    /// The sky, and the sun half set behind the wall's edge. (The frame starts as far away as the sky is, so the depth
    /// needs nothing.)
    pub fn backdrop(&self, arr: &mut Img<f32>, view: &View) {
        self.sky(arr, view);
        let (at, r) = self.sun();
        let c = view.to_screen(at.0, at.1, at.2);
        let rp = r * view.px_per_unit(at.0, at.1, at.2);
        let reach = 3.4 * rp;
        let (w, h) = (arr.w as f64, self.sky_rows(view) as f64);
        let row = |v: f64| v.clamp(0.0, h) as usize;
        let col = |v: f64| v.clamp(0.0, w) as usize;
        for y in row(c.1 - reach)..row(c.1 + reach + 1.0) {
            for x in col(c.0 - reach)..col(c.0 + reach + 1.0) {
                let (dx, dy) = ((x as f64 + 0.5 - c.0) / rp, (y as f64 + 0.5 - c.1) / rp);
                let d = (dx * dx + dy * dy).sqrt();
                let px = arr.px_mut(x, y);
                // a yellow core, orange round it, a pink rim; outside it the halo, in rings
                let band = [
                    (0.60, [255.0, 212.0, 96.0]),
                    (0.79, [255.0, 184.0, 70.0]),
                    (0.92, [255.0, 142.0, 60.0]),
                    (1.0, [255.0, 104.0, 108.0]),
                ]
                .into_iter()
                .find(|b| d <= b.0);
                match band {
                    Some((_, sun)) => px.copy_from_slice(&sun.map(|v: f64| v as f32)),
                    None => {
                        let k = (1.0 - (d - 1.0) / 2.4).max(0.0);
                        let k = (k * k * 8.0 + bayer(x, y)).floor() / 8.0 * 0.62;
                        for (o, v) in px.iter_mut().zip([255.0, 138.0, 58.0]) {
                            *o += (v - *o).max(0.0) * k as f32;
                        }
                    }
                }
            }
        }
    }

    /// The field's colour and light at the surface's pixels.
    pub fn field(&self, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        for j in 0..px.x.len() {
            (out.alb[j], out.emit[j]) = self.ground.at(px.x[j], px.y[j]);
        }
    }

    /// The colour and light of the pits' fog at the surface's pixels at `t`, `pulse` the beat's.
    pub fn fog(&self, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>, t: f64, pulse: f64) {
        self.pits.fog(px, out, t, pulse);
    }

    /// The light strips along the stage's open edges on its top, `pulse` the beat's: painted on this frame's `sheet` as
    /// light.
    pub fn draw_rims(&self, sheet: &mut Sheet, pulse: f64) {
        let mut light = sheet.light();
        let glow = strip(pulse);
        let mut band = |(x, y, w, h): (f64, f64, f64, f64), col: V3, k: f64| light.rect(x, y, w, h, col, k);
        for e in &self.edges {
            band(e.band(0.0, RIM), glow, 0.96);
            // on the boards beside it
            if !e.bridge {
                band(e.band(EDGE, 9.0), LINE, 0.10);
                band(e.band(EDGE, 20.0), LINE, 0.06);
            }
        }
        for &((x, y), (dx, dy)) in &self.nooks {
            band(
                (x + RIM * (dx - 1.0) / 2.0, y + RIM * (dy - 1.0) / 2.0, RIM, RIM),
                glow,
                0.96,
            );
        }
    }

    /// The things drawn among the balls and people.
    pub fn items(&self) -> Vec<Item> {
        let w = self.geo.side();
        let wall = self.geo.wall();
        let mid = w / 2.0;
        let lips = self.lips.iter().enumerate().map(|(i, &(a, b, y))| Item {
            at: ((a + b) / 2.0, y + 1.0, -40.0),
            key: LIPS + i as u64,
        });
        [
            (TREES, (mid, self.sky_y + 20.0, 0.0)),
            (WALL, (mid, wall.y + 1.0, 0.0)),
            (TRUSS, (mid, -16.0 * self.u + 2.0, 0.0)),
            (ARRAYS, (mid, 6.0, 0.0)),
            (STALLS, (mid, 0.0, Geo::FIELD_H)),
            (FESTOONS, (mid, 0.2 * w, 60.0)),
            (SUBS, (mid, self.geo.front() + 46.0, -40.0)),
        ]
        .iter()
        .map(|&(key, at)| Item { at, key })
        .chain(lips)
        .chain(self.pits.items(LAMPS))
        .collect()
    }

    /// The floor point in the stage's middle.
    pub(super) fn middle(&self) -> (f64, f64) {
        (
            self.geo.x0 + 0.5 * self.geo.side(),
            self.geo.y0 + 0.5 * self.geo.depth(),
        )
    }

    /// Whether item `key` is a part of the stage itself: its lips, its pits' lamps.
    pub(super) fn of_stage(key: u64) -> bool {
        (LIPS..OWN).contains(&key)
    }

    /// How many of [`Festival::solids`], from the first one, are the stage's body.
    pub(super) fn body(&self) -> usize {
        self.geo.slabs().len()
    }

    /// Draws one of [`Festival::items`]; `pulse` is the beat's, 1 on it.
    pub fn draw_item(&self, key: u64, fr: &mut Frame, view: &View, now: &ShowNow, led: &Led, pulse: f64) {
        match key {
            TREES => self.draw_trees(fr, view),
            WALL => led.draw(fr, view),
            TRUSS => self.draw_truss(fr, view, now),
            ARRAYS => self.draw_arrays(fr, view, now),
            STALLS => self.draw_stalls(fr, view),
            FESTOONS => self.draw_festoons(fr, view),
            SUBS => self.draw_subs(fr, view),
            LAMPS.. => self.pits.draw_lamp((key - LAMPS) as usize, fr, view, pulse),
            _ => {
                let lip = key.checked_sub(LIPS).and_then(|i| self.lips.get(i as usize));
                if let Some(&lip) = lip {
                    draw_lip(fr, view, pulse, lip);
                }
            }
        }
    }

    /// The far scenery against the sunset, as the strip over the wall shows it: thin clouds lit from below, a dark
    /// treeline, lower where the sun goes down, and pointed tents with their pennants.
    fn draw_trees(&self, fr: &mut Frame, view: &View) {
        let far = self.far;
        let shape = |fr: &mut Frame, near: f64, pts: &[(f64, f64)], col: V3| {
            let pts: Vec<(f64, f64, f64)> = pts
                .iter()
                .map(|&(px, up)| {
                    let (x, h) = far.at(px, up);
                    (x, self.sky_y + near, h)
                })
                .collect();
            fill_poly(fr, view, &pts, col);
        };
        // (middle, height, half length, half thickness)
        for (px, up, long, thick) in [
            (212.0, 24.0, 40.0, 1.6),
            (238.0, 28.5, 26.0, 1.3),
            (72.0, 30.0, 34.0, 1.5),
            (40.0, 25.0, 22.0, 1.2),
            (170.0, 36.0, 30.0, 1.4),
            (318.0, 31.0, 36.0, 1.7),
            (-60.0, 27.0, 40.0, 1.6),
            (430.0, 26.0, 44.0, 1.7),
        ] {
            let lens = |k: f64, down: f64| {
                [
                    (px - long * k, up - down),
                    (px - 0.5 * long * k, up + thick * k - down),
                    (px + 0.3 * long * k, up + thick * k - down),
                    (px + long * k, up - down),
                    (px + 0.4 * long * k, up - thick * k - down),
                    (px - 0.4 * long * k, up - thick * k - down),
                ]
            };
            shape(fr, 2.0, &lens(1.0, 0.0), [122.0, 40.0, 112.0]);
            shape(fr, 3.0, &lens(0.8, 0.9), [255.0, 128.0, 104.0]);
        }
        let foot = -14.0;
        // the land under them, down to where the field begins
        let land = [
            (-420.0, foot + 2.0),
            (780.0, foot + 2.0),
            (780.0, -110.0),
            (-420.0, -110.0),
        ];
        shape(fr, 5.0, &land, [24.0, 13.0, 34.0]);
        for (row, dark) in [(0, [84.0, 28.0, 66.0]), (1, [30.0, 14.0, 42.0])] {
            let near = 6.0 + 6.0 * f64::from(row);
            for t in trees(row) {
                let (half, top) = (t.wide / 2.0, t.top);
                let pts: Vec<(f64, f64)> = if t.fir {
                    [
                        (-0.72, foot),
                        (-0.72, top * 0.30 - 1.0),
                        (-0.32, top * 0.42),
                        (-0.47, top * 0.46),
                        (0.0, top),
                        (0.47, top * 0.46),
                        (0.32, top * 0.42),
                        (0.72, top * 0.30 - 1.0),
                        (0.72, foot),
                    ]
                    .map(|(a, up)| (t.mid + a * half, up))
                    .to_vec()
                } else {
                    [
                        (-1.35, 0.0),
                        (-1.25, 0.55),
                        (-0.8, 0.88),
                        (-0.1, 1.0),
                        (0.6, 0.9),
                        (1.2, 0.55),
                        (1.35, 0.0),
                    ]
                    .map(|(a, up)| (t.mid + a * half, foot + up * (top - foot)))
                    .to_vec()
                };
                shape(fr, near, &pts, dark);
            }
        }
        // the tents, lit warm inside, the side toward the sun edged in its light
        for (i, (px, half, eave, peak)) in TENTS.into_iter().enumerate() {
            let near = 20.0 + 3.0 * i as f64;
            let sunny = if px < SUN.0 { 1.0 } else { -1.0 };
            // the roof hangs in from its peak to its eaves
            let hang = |a: f64| {
                (
                    px + a * half,
                    eave + (peak - eave) * (1.0 - a.abs()) * (1.0 - 0.62 * a.abs()),
                )
            };
            let ribs = [-1.0, -0.6, -0.25, 0.0, 0.25, 0.6, 1.0];
            for (k, ab) in ribs.windows(2).enumerate() {
                let col = [[70.0, 26.0, 70.0], [42.0, 18.0, 56.0]][k % 2];
                let (a, b) = (hang(ab[0]), hang(ab[1]));
                shape(fr, near, &[(a.0, eave - 0.2), a, b, (b.0, eave - 0.2)], col);
            }
            shape(
                fr,
                near,
                &[
                    (px - 0.88 * half, eave),
                    (px + 0.88 * half, eave),
                    (px + 0.88 * half, foot),
                    (px - 0.88 * half, foot),
                ],
                [36.0, 16.0, 48.0],
            );
            for k in 0..3 {
                let x = px + (f64::from(k) - 1.0) * 0.5 * half;
                let w = 0.13 * half;
                shape(
                    fr,
                    near + 1.0,
                    &[
                        (x - w, eave - 0.9),
                        (x + w, eave - 0.9),
                        (x + w, eave - 7.5),
                        (x - w, eave - 7.5),
                    ],
                    [255.0, 176.0, 84.0],
                );
            }
            let (a, b, c) = (hang(sunny), hang(0.5 * sunny), hang(0.0));
            let lip = 0.9;
            shape(
                fr,
                near + 2.0,
                &[a, b, (b.0, b.1 - lip), (a.0, a.1 - lip)],
                [255.0, 132.0, 92.0],
            );
            shape(
                fr,
                near + 2.0,
                &[b, c, (c.0, c.1 - 2.0 * lip), (b.0, b.1 - lip)],
                [255.0, 132.0, 92.0],
            );
            // the pole and its pennant
            let up = peak + 0.36 * half;
            shape(
                fr,
                near,
                &[
                    (px - 0.45, peak - 1.0),
                    (px + 0.45, peak - 1.0),
                    (px + 0.45, up),
                    (px - 0.45, up),
                ],
                INK,
            );
            let flag = [(px + 0.4, up), (px + 0.5 * half, up - 1.6), (px + 0.4, up - 3.4)];
            shape(
                fr,
                near + 1.0,
                &flag,
                [[88.0, 236.0, 224.0], [255.0, 206.0, 96.0]][i % 2],
            );
        }
    }

    /// The stalls on the ground beside the stage: small striped tents with a warm lit doorway.
    fn draw_stalls(&self, fr: &mut Frame, view: &View) {
        let u = self.u;
        for (i, (x, y, half)) in Festival::stalls(&self.geo).into_iter().enumerate() {
            let foot = Geo::FIELD_H;
            let (eave, peak) = (foot + 40.0 * u, foot + 74.0 * u);
            let cloth = [[104.0, 44.0, 66.0], [48.0, 62.0, 96.0], [98.0, 66.0, 44.0]][i % 3];
            let pale = [92.0, 78.0, 92.0];
            let quad = |fr: &mut Frame, near: f64, a: (f64, f64), b: (f64, f64), col: V3| {
                let y = y + near;
                let pts = [
                    (x + a.0, y, a.1),
                    (x + b.0, y, a.1),
                    (x + b.0, y, b.1),
                    (x + a.0, y, b.1),
                ];
                fill_poly(fr, view, &pts, col);
            };
            quad(fr, 0.0, (-half, foot), (half, eave), [38.0, 26.0, 44.0]);
            // the doorway: bright at the counter, deeper over it, someone in it
            let door = 0.66 * half;
            quad(fr, 0.6, (-door, foot), (door, eave - 5.0 * u), [214.0, 112.0, 40.0]);
            quad(
                fr,
                1.2,
                (-door, foot + 11.0 * u),
                (door, foot + 25.0 * u),
                [255.0, 192.0, 104.0],
            );
            quad(
                fr,
                1.8,
                (-0.2 * half, foot),
                (0.22 * half, foot + 27.0 * u),
                [58.0, 26.0, 34.0],
            );
            quad(fr, 2.4, (-door, foot), (door, foot + 10.0 * u), [92.0, 46.0, 36.0]);
            // the roof in stripes, and its valance
            for k in 0..6 {
                let at = |k: i32| -1.0 + f64::from(k) / 3.0;
                let (a, b) = (at(k), at(k + 1));
                let col = if k % 2 == 0 { cloth } else { pale };
                let top = |a: f64| (x + 0.12 * a * half, y - 6.0 * u, peak);
                let low = |a: f64| (x + 1.14 * a * half, y + 7.0 * u, eave);
                fill_poly(fr, view, &[low(a), low(b), top(b), top(a)], col);
                let hem = |a: f64, h: f64| (x + 1.14 * a * half, y + 7.4 * u, h);
                let drop = eave - 5.0 * u;
                fill_poly(
                    fr,
                    view,
                    &[hem(a, eave), hem(b, eave), hem((a + b) / 2.0, drop - 2.0 * u)],
                    col.map(|c| c * 1.25),
                );
            }
        }
    }

    /// The festoons: from each tower a string of bulbs hangs to a pole beside the stage. Each side's bulbs, and the
    /// pole's top.
    fn festoons(&self) -> [(Vec<Point>, Point); 2] {
        let (w, u) = (self.geo.side(), self.u);
        [-1.0, 1.0].map(|lr: f64| {
            let out = |d: f64| if lr < 0.0 { -d * u } else { w + d * u };
            let (from, to) = ((out(42.0), -6.0, 190.0 * u), (out(27.0), 0.62 * w, 46.0 * u));
            let bulbs = (0..=16)
                .map(|k| {
                    let v = f64::from(k) / 16.0;
                    let at = |a: f64, b: f64| a + (b - a) * v;
                    let sag = 62.0 * u * 4.0 * v * (1.0 - v);
                    (at(from.0, to.0), at(from.1, to.1), at(from.2, to.2) - sag)
                })
                .collect();
            (bulbs, to)
        })
    }

    fn draw_festoons(&self, fr: &mut Frame, view: &View) {
        let u = self.u;
        for (bulbs, (x, y, h)) in self.festoons() {
            let pole =
                |a: f64, b: f64, lo: f64, hi: f64| [(x + a, y, lo), (x + b, y, lo), (x + b, y, hi), (x + a, y, hi)];
            fill_poly(
                fr,
                view,
                &pole(-2.2 * u, 2.2 * u, Geo::FIELD_H, h + 5.0 * u),
                [66.0, 50.0, 74.0],
            );
            for ab in bulbs.windows(2) {
                let (a, b) = (ab[0], ab[1]);
                let d = 1.1 * u;
                let wire = [
                    (a.0, a.1, a.2 + d),
                    (b.0, b.1, b.2 + d),
                    (b.0, b.1, b.2 - d),
                    (a.0, a.1, a.2 - d),
                ];
                fill_poly(fr, view, &wire, [70.0, 46.0, 62.0]);
            }
            for (x, y, h) in bulbs {
                let bulb: Vec<(f64, f64, f64)> = [(-1.0, 0.0), (0.0, 1.0), (1.0, 0.0), (0.0, -1.0)]
                    .iter()
                    .map(|&(a, b)| (x + 4.2 * u * a, y + 1.0, h - 4.0 * u + 4.2 * u * b))
                    .collect();
                fill_poly(fr, view, &bulb, [255.0, 206.0, 122.0]);
            }
        }
    }

    /// The bracing between the truss's posts, and the lamps under its beam.
    fn draw_truss(&self, fr: &mut Frame, view: &View, now: &ShowNow) {
        let u = self.u;
        let y = LENS * u + 0.6;
        let brace = [86.0, 80.0, 106.0];
        // each layer a little nearer than the one it lies on: a tie in depth is lost
        let bar = |fr: &mut Frame, near: f64, a: (f64, f64), b: (f64, f64), wide: f64, col: V3| {
            let y = y + near;
            let (dx, dh) = (b.0 - a.0, b.1 - a.1);
            let len = dmath::hypot(dx, dh).max(1e-9);
            let (nx, nh) = (-dh / len * wide / 2.0, dx / len * wide / 2.0);
            let pts = [
                (a.0 + nx, y, a.1 + nh),
                (b.0 + nx, y, b.1 + nh),
                (b.0 - nx, y, b.1 - nh),
                (a.0 - nx, y, a.1 - nh),
            ];
            fill_poly(fr, view, &pts, col);
        };
        let (h0, h1) = self.beam();
        for (x0, x1) in self.towers() {
            let step = 40.0 * u;
            let mut h = Geo::FIELD_H;
            let mut lean = false;
            while h < h1 - 1.0 {
                let (a, b) = if lean { (x1, x0) } else { (x0, x1) };
                bar(fr, 0.0, (a, h), (b, (h + step).min(h1)), 4.0 * u, brace);
                h += step;
                lean = !lean;
            }
        }
        let (x0, x1) = (self.towers()[0].1, self.towers()[1].0);
        let cells = (((x1 - x0) / (h1 - h0)).round() as u32).max(1);
        for k in 0..cells {
            let at = |i: u32| x0 + (x1 - x0) * f64::from(i) / f64::from(cells);
            let (lo, hi) = if k % 2 == 0 { (h0, h1) } else { (h1, h0) };
            bar(fr, 0.4, (at(k), lo), (at(k + 1), hi), 4.0 * u, brace);
        }
        // each lamp: its yoke, its body turned toward its aim, its lens
        for l in &now.lamps {
            let (x, _, h) = l.at;
            let r = 13.0 * u;
            let toward = ((l.aim.0 - x) / self.geo.side()).clamp(-0.6, 0.6);
            bar(fr, 0.8, (x, h0), (x, h), 5.0 * u, METAL.map(|c| c * 0.7));
            bar(
                fr,
                1.2,
                (x - toward * r * 1.4, h + r * 1.5),
                (x, h),
                2.0 * r,
                INK.map(|c| c + 14.0),
            );
            let burn = burning(l.rgb);
            // the lens: a dark housing's edge, its colour, a hot middle
            for (near, k, col) in [
                (1.6, 1.12, INK.map(|c| c + 10.0)),
                (2.0, 0.92, burn),
                (2.4, 0.5, mix(burn, [255.0, 244.0, 214.0], 0.55 + 0.2 * l.k)),
            ] {
                fill_poly(fr, view, &disc((x, y + near, h), r * k, 12), col);
            }
        }
    }

    /// The hanging speakers' fronts: a horn between two dark cones on every box, the edges catching the lamps' colour.
    fn draw_arrays(&self, fr: &mut Frame, view: &View, now: &ShowNow) {
        for (lr, lamp) in [(-1.0, now.lamps.first()), (1.0, now.lamps.last())] {
            let edge = mix([150.0, 138.0, 172.0], lamp.map_or([200.0; 3], |l| burning(l.rgb)), 0.45);
            for [xa, xb, y1, y0, lo, hi] in self.array(lr) {
                let at = |near: f64, a: f64, b: f64| {
                    let y = y0 + (y1 - y0) * b + near;
                    (xa + (xb - xa) * a, y, lo + (hi - lo) * b)
                };
                let quad =
                    |near, a0, a1, b0, b1| [at(near, a0, b0), at(near, a1, b0), at(near, a1, b1), at(near, a0, b1)];
                fill_poly(fr, view, &quad(0.6, 0.04, 0.96, 0.08, 0.92), [40.0, 34.0, 56.0]);
                for a in [0.07, 0.69] {
                    fill_poly(fr, view, &quad(1.0, a, a + 0.24, 0.2, 0.76), [16.0, 13.0, 24.0]);
                }
                fill_poly(fr, view, &quad(1.0, 0.36, 0.64, 0.2, 0.76), HORN);
                fill_poly(fr, view, &quad(1.4, 0.43, 0.57, 0.32, 0.64), [28.0, 23.0, 38.0]);
                fill_poly(fr, view, &quad(1.4, 0.03, 0.97, 0.88, 1.0), edge);
            }
        }
    }

    /// The low speakers' cones.
    fn draw_subs(&self, fr: &mut Frame, view: &View) {
        for [xa, xb, y0, y1, top] in self.subs() {
            let (cx, ch) = ((xa + xb) / 2.0, (Geo::FIELD_H + top) / 2.0);
            let y = y1 + 0.8;
            // the top, lit by the footlights behind it: warm at the stage, fading to its front edge
            for (k, col) in [
                [176.0, 96.0, 52.0],
                [122.0, 70.0, 52.0],
                [82.0, 56.0, 56.0],
                [58.0, 46.0, 60.0],
            ]
            .into_iter()
            .enumerate()
            {
                let at = |k: f64| y0 + (y1 - y0) * k / 4.0;
                let (a, b, h) = (at(k as f64), at(k as f64 + 1.0), top + 0.6);
                fill_poly(
                    fr,
                    view,
                    &[(xa + 1.5, a, h), (xb - 1.5, a, h), (xb - 1.5, b, h), (xa + 1.5, b, h)],
                    col,
                );
            }
            let edge = [
                (xa, y, top - 3.0),
                (xb, y, top - 3.0),
                (xb, y, top + 0.6),
                (xa, y, top + 0.6),
            ];
            fill_poly(fr, view, &edge, [62.0, 140.0, 152.0]);
            for (near, r, col) in [
                (0.4, 20.0, [15.0, 13.0, 22.0]),
                (0.8, 13.0, [58.0, 50.0, 72.0]),
                (1.2, 5.0, [18.0, 16.0, 26.0]),
            ] {
                fill_poly(fr, view, &disc((cx, y + near, ch), r, 14), col);
            }
        }
    }

    /// The glows the bloom catches: the light strips, the footlights, the festoons' bulbs and the stalls' doorways. (The
    /// sun's halo is the sky's own, the lamps' the air's: a glow over a bright disc bleaches it.)
    /// (`stage` is the view the stage itself is seen through.)
    pub fn glows(&self, fr: &mut Frame, view: &View, stage: &View, pulse: f64) {
        self.pits.glows(fr, stage, pulse);
        let warm = [255.0, 150.0, 66.0];
        for (bulbs, _) in self.festoons() {
            for (x, y, h) in bulbs {
                let s = view.to_screen(x, y, h - 4.0 * self.u);
                fr.glow(s.0, s.1, 19.0 * self.u * view.px_per_unit(x, y, h), warm, 0.34);
            }
        }
        for (x, y, half) in Festival::stalls(&self.geo) {
            let h = Geo::FIELD_H + 18.0 * self.u;
            let s = view.to_screen(x, y, h);
            fr.glow(s.0, s.1, 2.2 * half * view.px_per_unit(x, y, h), warm, 0.26);
        }
        // the strip's light, a row of small glows along every open edge
        let (step, view) = (25.0, stage);
        for e in &self.edges {
            let (out, h, k) = match e.side {
                Side::Left | Side::Right => (7.0, 0.0, 0.22),
                Side::Front => (0.0, -7.0, 0.26),
                Side::Back => (4.0, 0.0, 0.16),
            };
            for i in 0..((e.span.1 - e.span.0) / step) as u32 {
                let (x, y) = e.point(e.span.0 + step * (f64::from(i) + 0.5), out);
                let s = view.to_screen(x, y, h);
                let r = 26.0 * view.px_per_unit(x, y, h);
                fr.glow(s.0, s.1, r, LINE, k * (0.8 + 0.45 * pulse));
            }
        }
        for &(a, b, y) in &self.lips {
            for x in footlights((a, b)) {
                let s = view.to_screen(x, y + 2.0, -44.0);
                fr.glow(s.0, s.1, 30.0 * view.px_per_unit(x, y, -44.0), warm, 0.3);
            }
        }
    }

    /// The air: a thin haze, thicker toward the wall, the lamps' beams through it, the light out of the pits (`pulse` the
    /// beat's) and motes in the light.
    pub fn air(&self, img: &mut Img<f64>, view: &View, now: &ShowNow, t: f64, pulse: f64) {
        let w = self.geo.side();
        let back = view.to_screen(w / 2.0, 0.0, 0.0).1;
        let front = view.to_screen(w / 2.0, self.geo.front(), 0.0).1;
        let haze = mix([150.0, 84.0, 150.0], now.wall, 0.35);
        for y in 0..img.h {
            let k = 0.11 * (1.0 - smooth(back - 90.0, back + 0.6 * (front - back), y as f64));
            if k <= 0.0 {
                continue;
            }
            for px in img.row_mut(y).as_chunks_mut::<3>().0 {
                for c in 0..3 {
                    px[c] += (haze[c] - px[c]) * k;
                }
            }
        }
        let beams = self.beams(view, now);
        for (px, b) in img.data.iter_mut().zip(&beams.data) {
            *px = lit(*px, f64::from(*b), 1.0);
        }
        self.halos(img, view, now);
        self.pits.air(img, view, pulse);
        for m in 0..MOTES {
            let r = |n: u64| rnd(500 + n, m);
            // each mote drifts round its place a whole number of times in the video
            let turns = 2.0 + (5.0 * r(4)).floor();
            let a = dmath::TAU * (turns * t / VIDEO + r(5));
            let x = w * (-0.05 + 1.1 * r(0)) + 26.0 * dmath::cos(a);
            let y = self.geo.front() * r(1) + 18.0 * dmath::sin(a);
            let h = w * (0.04 + 0.5 * r(2)) + 22.0 * dmath::sin(2.0 * a);
            let s = view.to_screen(x, y, h);
            if s.0 >= 0.0 && s.1 >= 0.0 && (s.0 as usize) < img.w && (s.1 as usize) < img.h {
                let k = 20.0 + 45.0 * r(3) * (0.6 + 0.4 * dmath::sin(3.0 * a));
                for (o, c) in img.px_mut(s.0 as usize, s.1 as usize).iter_mut().zip([1.0, 0.86, 0.8]) {
                    *o += k * c;
                }
            }
        }
    }

    /// The lamps' halos: light round each lens, not over it.
    fn halos(&self, img: &mut Img<f64>, view: &View, now: &ShowNow) {
        for l in &now.lamps {
            let (x, y, h) = l.at;
            let (s, px) = (view.to_screen(x, y, h), view.px_per_unit(x, y, h));
            let (lens, reach) = (12.0 * self.u * px, 58.0 * self.u * px);
            let col = burning(l.rgb);
            let span = |c: f64, n: usize| {
                let to = |v: f64| v.clamp(0.0, n as f64) as usize;
                to(c - reach)..to(c + reach + 1.0)
            };
            for j in span(s.1, img.h) {
                for i in span(s.0, img.w) {
                    let d = dmath::hypot(i as f64 + 0.5 - s.0, j as f64 + 0.5 - s.1);
                    if d < lens || d >= reach {
                        continue;
                    }
                    let k = 1.0 - (d - lens) / (reach - lens);
                    for (o, c) in img.px_mut(i, j).iter_mut().zip(col) {
                        *o = lit(*o, c, 0.62 * l.k * k * k);
                    }
                }
            }
        }
    }

    /// The lamps' beams through the haze, summed: each a soft cone from its lens to the pool it throws, fading as it falls.
    /// Strong over the bar and against the sky; from the bar down, where the balls stand before the wall and on the
    /// stage, the sum is held to [`ShowNow::beams`].
    fn beams(&self, view: &View, now: &ShowNow) -> Img<f32> {
        let mut sum: Img<f32> = Img::new(W, H, 3);
        for l in &now.lamps {
            self.beam_of(&mut sum, view, l);
        }
        for y in 0..sum.h {
            let most = 110.0 + (now.beams - 110.0) * smooth(TOP_BAR - 50.0, TOP_BAR, y as f64);
            for px in sum.row_mut(y).as_chunks_mut::<3>().0 {
                let top = f64::from(px[0].max(px[1]).max(px[2]));
                if top > most {
                    *px = px.map(|v| (f64::from(v) * most / top) as f32);
                }
            }
        }
        sum
    }

    /// One lamp's beam added to `img`.
    fn beam_of(&self, img: &mut Img<f32>, view: &View, l: &super::show::Lamp) {
        let col = burning(l.rgb);
        let a = view.to_screen(l.at.0, l.at.1, l.at.2);
        let b = view.to_screen(l.aim.0, l.aim.1, 0.0);
        let (ra, rb) = (
            9.0 * self.u * view.px_per_unit(l.at.0, l.at.1, l.at.2),
            62.0 * l.wide * self.u * view.px_per_unit(l.aim.0, l.aim.1, 0.0),
        );
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = dx * dx + dy * dy;
        if len2 < 1.0 {
            return;
        }
        let len = len2.sqrt();
        let to = |v: f64, n: usize| v.clamp(0.0, n as f64) as usize;
        for y in to(a.1.min(b.1) - rb, img.h)..to(a.1.max(b.1) + rb, img.h) {
            let py = y as f64 + 0.5 - a.1;
            // the stretch of the row that is in the cone: each of its four sides cuts it at one place
            let (mut lo, mut hi) = (a.0.min(b.0) - rb, a.0.max(b.0) + rb + 1.0);
            let wider = (rb - ra) * len / len2;
            let sides = [
                (dx, py * dy),
                (-dx, len2 - py * dy),
                (wider * dx - dy, ra * len + (wider * dy + dx) * py),
                (wider * dx + dy, ra * len + (wider * dy - dx) * py),
            ];
            for (slope, at0) in sides {
                // (inside where `slope * px + at0` is over 0; two pixels to spare for the rounding)
                let cut = a.0 - at0 / slope;
                if slope > 1e-6 {
                    lo = lo.max(cut - 2.0);
                } else if slope < -1e-6 {
                    hi = hi.min(cut + 2.0);
                }
            }
            for x in to(lo, img.w)..to(hi, img.w) {
                let px = x as f64 + 0.5 - a.0;
                let along = (px * dx + py * dy) / len2;
                if !(0.0..1.0).contains(&along) {
                    continue;
                }
                let off = (px * dy - py * dx).abs() / len / (ra + (rb - ra) * along);
                if off >= 1.0 {
                    continue;
                }
                let soft = (1.0 - off * off) * (1.0 - off * off);
                // strong by the lens, thin over the stage
                let k = l.k
                    * soft
                    * (0.05 + 0.13 * (1.0 - l.thin) + 0.34 * (1.0 - along) * (1.0 - along) * (1.0 - along))
                    * (1.0 - along).min(0.25)
                    * 4.0;
                for (o, c) in img.px_mut(x, y).iter_mut().zip(col) {
                    *o += (c * k) as f32;
                }
            }
        }
    }

    /// The strip over the bar brought back up on the graded picture: the kit darkens the top of the frame for Boxing's
    /// captions ([`post::top_scrim`], [`post::vignette`]), and here the sunset stands there. Where the top bar has left the
    /// frame (`open` 1), so does the dark under it: the LED wall is as bright there as below.
    pub fn lift(&self, img: &mut Pic, open: f64) {
        let (vignette, scrim) = (
            post::vignette(0.45, 0.55, 0.5, 0.47),
            post::top_scrim(0.45, 100.0, 90.0),
        );
        // how far pixel `i` of row `y` goes back to what it was, and never past white, so no colour turns
        let strip = |y: f64| smooth(100.0, 62.0, y).max(open * smooth(OPEN_ROWS as f64, 170.0, y));
        let rows = if open > 0.0 { OPEN_ROWS } else { 100 };
        let up = |v: [f64; 3], i: usize| {
            let dark = (vignette.data[i] * scrim.data[i]).max(0.05);
            let gain = 1.0 + (LIFT / dark - 1.0).max(0.0) * strip((i / W) as f64);
            let top = v[0].max(v[1]).max(v[2]).max(1.0);
            v.map(|c| c * gain.min(250.0_f64.max(top) / top))
        };
        match img {
            Pic::F32(a) => {
                for (i, px) in a.data[..W * rows * 3].as_chunks_mut::<3>().0.iter_mut().enumerate() {
                    *px = up(px.map(f64::from), i).map(|v| v as f32);
                }
            }
            Pic::F64(a) => {
                for (i, px) in a.data[..W * rows * 3].as_chunks_mut::<3>().0.iter_mut().enumerate() {
                    *px = up(*px, i);
                }
            }
        }
    }
}

/// One of the stage's fronts, from x to x at a y: panels with their joints, the light strip along its lip and the row of
/// footlights, whose warm light washes the panels round them.
fn draw_lip(fr: &mut Frame, view: &View, pulse: f64, (xa, xb, front): (f64, f64, f64)) {
    let face = |near: f64, x0: f64, x1: f64, h0: f64, h1: f64| {
        let y = front + 0.6 + near;
        [(x0, y, h0), (x1, y, h0), (x1, y, h1), (x0, y, h1)]
    };
    let field = Geo::FIELD_H;
    fill_poly(fr, view, &face(0.0, xa, xb, field, -13.0), [40.0, 29.0, 46.0]);
    // the strip's cyan on the panels under it
    fill_poly(fr, view, &face(0.4, xa, xb, -21.0, -13.0), [26.0, 70.0, 80.0]);
    for x in footlights((xa, xb)) {
        let c = 13.0;
        fill_poly(fr, view, &face(0.4, x - c, x + c, field, -30.0), [62.0, 39.0, 44.0]);
        let glow = face(0.6, x - 0.6 * c, x + 0.6 * c, field, -34.0);
        fill_poly(fr, view, &glow, [92.0, 50.0, 40.0]);
    }
    let panels = ((xb - xa) / LIGHTS).round() as u32;
    for k in 0..=panels {
        let x = (xa + LIGHTS * f64::from(k)).clamp(xa + 1.5, xb - 1.5);
        fill_poly(fr, view, &face(0.8, x - 1.5, x + 1.5, field, -13.0), [15.0, 12.0, 22.0]);
    }
    fill_poly(fr, view, &face(0.8, xa, xb, -26.0, -23.0), [74.0, 62.0, 92.0]);
    // the strip: white-hot in the middle of its cyan
    fill_poly(fr, view, &face(1.2, xa, xb, -13.0, -0.4), strip(pulse));
    for x in footlights((xa, xb)) {
        fill_poly(fr, view, &disc((x, front + 1.8, -38.0), 9.5, 10), [22.0, 17.0, 28.0]);
        fill_poly(fr, view, &disc((x, front + 2.2, -38.0), 7.5, 10), hex(0xffc478));
        fill_poly(fr, view, &disc((x, front + 2.6, -38.0), 4.5, 8), hex(0xfff0d0));
    }
}

/// How far apart the footlights stand, a panel each.
const LIGHTS: f64 = 50.0;

/// The footlights' places along a front.
fn footlights((xa, xb): (f64, f64)) -> impl Iterator<Item = f64> {
    (0..((xb - xa) / LIGHTS).round() as u32).map(move |k| xa + LIGHTS * (f64::from(k) + 0.5))
}

/// The strip's light, `pulse` the beat's: cyan, a little whiter on the beat.
fn strip(pulse: f64) -> V3 {
    mix(LINE.map(|c| c * 0.82), mix(LINE, [255.0; 3], 0.25), pulse)
}

/// An upright disc facing the crowd round `(x, y, h)`, in `n` corners.
fn disc((x, y, h): (f64, f64, f64), r: f64, n: u32) -> Vec<(f64, f64, f64)> {
    (0..n)
        .map(|k| {
            let a = dmath::TAU * f64::from(k) / f64::from(n);
            (x + r * dmath::cos(a), y, h + r * dmath::sin(a))
        })
        .collect()
}

#[cfg(test)]
impl Festival {
    /// What the place is made of, as floor points to look for in a frame: a treetop, a tent's peak on the left and on the
    /// right, the middles of the hanging speakers' boxes and of their horns' edges, the festoons' bulbs, the
    /// footlights' lenses.
    pub(super) fn landmarks(&self) -> Vec<(&'static str, (f64, f64, f64))> {
        let far = |px: f64, up: f64, near: f64| {
            let (x, h) = self.far.at(px, up);
            (x, self.sky_y + near, h)
        };
        let mut all = Vec::new();
        for left in [true, false] {
            let side = |px: f64| px > 35.0 && px < 325.0 && (px < SUN.0) == left;
            let clear = |px: f64| TENTS.iter().all(|t| (px - t.0).abs() > t.1 + 4.0);
            let tree = trees(1).into_iter().filter(|t| side(t.mid) && clear(t.mid));
            // (on the left the tents hide the trees that the sun leaves standing)
            let tree = tree.filter(|_| !left).max_by(|a, b| a.top.total_cmp(&b.top));
            all.extend(tree.map(|tree| ("tree", far(tree.mid, tree.top, 12.0))));
            let tent = TENTS.into_iter().filter(|t| side(t.0));
            let tent = tent.max_by(|a, b| a.3.total_cmp(&b.3)).expect("a tent");
            all.push(("tent", far(tent.0, tent.3, 23.0)));
        }
        for lr in [-1.0, 1.0] {
            for [xa, xb, y1, y0, lo, hi] in self.array(lr) {
                let at = |a: f64, b: f64| (xa + (xb - xa) * a, y0 + (y1 - y0) * b + 1.0, lo + (hi - lo) * b);
                all.push(("speaker", at(0.5, 0.5)));
                all.push(("horn", at(0.5, 0.25)));
                all.push(("box", at(0.19, 0.48)));
            }
        }
        for (bulbs, _) in self.festoons() {
            all.extend(bulbs.into_iter().map(|(x, y, h)| ("bulb", (x, y, h - 4.0 * self.u))));
        }
        // (the subs stand before the outer footlights)
        let subs = self.subs();
        let seen = |x: &f64| subs.iter().all(|s| *x < s[0] - 12.0 || *x > s[1] + 12.0);
        for &(a, b, y) in &self.lips {
            let seen = footlights((a, b)).filter(seen);
            all.extend(seen.map(|x| ("footlight", (x, y + 3.0, -38.0))));
        }
        all
    }

    /// The most any pixel of `rows` takes from the lamps' beams together.
    pub(super) fn beams_most(&self, view: &View, now: &ShowNow, rows: std::ops::Range<usize>) -> f32 {
        let sum = self.beams(view, now);
        rows.flat_map(|y| sum.row(y).to_vec()).fold(0.0, f32::max)
    }

    /// The sun's middle, a floor point.
    pub(super) fn sun_at(&self) -> (f64, f64, f64) {
        self.sun().0
    }
}

#[cfg(test)]
mod tests {
    use super::super::geo::tests::all;
    use super::super::tests::plain_ball;
    use super::*;
    use crate::boxlook::fx::sky_wall;
    use crate::boxlook::{Drawn, DrawnBall, Hooks, Kit, PostNow, Rig, Shot};
    use crate::config::SAFE;
    use bf_core::grid::Grid;

    /// The two sides' colours.
    const SIDES: [[u8; 3]; 2] = [[255, 214, 60], [176, 98, 255]];

    /// The sky drawn by the row is the kit's own, pixel for pixel, and the field hides every row it leaves out.
    #[test]
    fn the_skys_rows_are_the_kits() {
        for n in 5..=8 {
            let geo = Geo::new(n);
            let (w, (x, y, _)) = (geo.side(), geo.whole());
            let place = Festival::new(&geo, SIDES);
            for (at, shake) in [
                ((x, y, 1.0), (0.0, 0.0)),
                ((x, y, 1.0), (3.0, -4.0)),
                (geo.kept((0.2 * w, 0.2 * w, 1.4)), (0.0, 0.0)),
                (geo.kept((0.8 * w, 0.6 * w, 1.8)), (-2.0, 2.0)),
            ] {
                let view = geo.view(at, shake);
                let (mut all, mut rows) = (Img::<f32>::new(W, H, 3), Img::<f32>::new(W, H, 3));
                sky_wall(&mut all, &mut Img::new(W, H, 1), &view, place.sky_y, &place.dusk());
                place.sky(&mut rows, &view);
                let end = place.sky_rows(&view);
                assert!((1..H).contains(&end), "{n}: {end} rows of sky");
                assert!(
                    all.data[..end * W * 3] == rows.data[..end * W * 3],
                    "{n}: the sky at {at:?}"
                );
                for sx in [0.0, W as f64 - 1.0] {
                    let field = view.to_plane(sx, end as f64, Geo::FIELD_H).expect("the field");
                    assert!(
                        field.1 >= place.sky_y,
                        "{n}: the field under the sky at {at:?}: {field:?}"
                    );
                }
            }
        }
    }

    /// The stage alone, as the kit draws it: the place, its boards and the LED wall at rest.
    struct Alone<'a> {
        place: &'a Festival,
        sheet: &'a Sheet,
        led: &'a Led,
        show: &'a ShowNow,
    }

    impl Hooks for Alone<'_> {
        fn backdrop(&self, arr: &mut Img<f32>, _: &mut Img<f32>, view: &View) {
            self.place.backdrop(arr, view);
        }

        fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
            match key {
                STAGE => self.sheet.fill(px, out),
                FOG => self.place.fog(px, out, 3.0, 0.5),
                _ => self.place.field(px, out),
            }
        }

        fn items(&self, _: &View) -> Vec<Item> {
            self.place.items()
        }

        fn draw_item(&self, item: &Item, fr: &mut Frame, view: &View, _: &Rig) {
            self.place.draw_item(item.key, fr, view, self.show, self.led, 0.5);
        }

        fn glows(&self, fr: &mut Frame, view: &View, _: &[DrawnBall]) {
            self.place.glows(fr, view, view, 0.5);
        }

        fn air(&self, img: &mut Img<f64>, view: &View) {
            self.place.air(img, view, self.show, 3.0, 0.5);
        }
    }

    /// Every stage there is and one's own at the limits stand in the frame, whole and from near: each square is lit boards,
    /// each gap a dark hole beside them (in a pit the fog lets it be a little lighter), and the stage's edge glows along the
    /// crowd.
    #[test]
    fn every_stage_is_drawn_as_its_map_says() {
        for (name, geo) in all() {
            let (place, mut sheet) = (Festival::new(&geo, SIDES), Sheet::boards(&geo));
            place.draw_rims(&mut sheet, 0.5);
            let kit = Kit::new(
                geo.floor_spec(),
                Grid::new(118.0),
                vec![plain_ball([200; 3])],
                Geo::options(),
            )
            .unwrap();
            let led = Led::rest(&geo, 3.0, 0.5, SIDES.map(|c| c.map(f64::from)));
            let (x, y, _) = geo.whole();
            let show = ShowNow::new(&kit, &geo, SIDES, 3.0, 0.5, led.mean(), (x, 0.5 * geo.depth()));
            let surfaces = place.surfaces();
            let drawn = |at: (f64, f64, f64)| {
                let view = geo.view(at, (0.0, 0.0));
                let shot = Shot {
                    t: 3.0,
                    view: view.clone(),
                    rig: show.rig.clone(),
                    surfaces: &surfaces,
                    solids: place.solids(),
                    people: &[],
                    crowd: Default::default(),
                    balls: &[],
                    shatters: &[],
                    sparks: &[],
                    flares: None,
                    particles: None,
                    bursts: None,
                    fringes: &[],
                    post: PostNow::default(),
                };
                let scene = Alone {
                    place: &place,
                    sheet: &sheet,
                    led: &led,
                    show: &show,
                };
                let Drawn { img, .. } = kit.draw(&shot, &scene);
                (img, view)
            };
            let side = geo.x1() - geo.x0;
            for at in [
                (x, y, 1.0),
                (geo.x0, y, 0.9),
                (geo.x0 + 0.8 * side, 0.7 * geo.depth(), 2.0),
            ] {
                let (img, view) = drawn(at);
                // the mean light of a few pixels round floor point `p`, if the frame shows it
                let light = |p: (f64, f64)| {
                    let (sx, sy) = view.to_screen(p.0, p.1, 0.0);
                    let inside =
                        (4.0..W as f64 - 4.0).contains(&sx) && (TOP_BAR + 4.0..f64::from(SAFE.3)).contains(&sy);
                    inside.then(|| {
                        let px = (0..25).map(|i| img.px(sx as usize + i % 5 - 2, sy as usize + i / 5 - 2));
                        px.flatten().map(|&v| f64::from(v)).sum::<f64>() / 75.0
                    })
                };
                let cells = (0..geo.rows).flat_map(|r| (0..geo.cols).map(move |c| (i32::from(c), i32::from(r))));
                let (on, off): (Vec<_>, Vec<_>) = cells.partition(|&(c, r)| geo.on(c, r));
                let (pits, off): (Vec<_>, Vec<_>) = off.into_iter().partition(|&(c, r)| geo.enclosed(c, r));
                let lights = |q: &[(i32, i32)]| -> Vec<f64> {
                    let mid = q.iter().map(|&(c, r)| geo.tc(f64::from(c), f64::from(r)));
                    mid.filter_map(light).collect()
                };
                let least = lights(&on).into_iter().fold(f64::INFINITY, f64::min);
                let most = lights(&off).into_iter().fold(0.0, f64::max);
                assert!(
                    least > 40.0 && least > most + 5.0,
                    "{name} at {at:.1?}: boards {least:.0}, gaps {most:.0}"
                );
                // (a pit's lamps and the lights in its walls are bright, but between them it is dark: no one takes it for
                // boards)
                let near = |v: i32| f64::from(v) / 6.0;
                let round = |c: i32, r: i32| (0..25).map(move |i| (c, r, near(i % 5 - 2), near(i / 5 - 2)));
                let points = pits.iter().flat_map(|&(c, r)| round(c, r));
                let spot = |(c, r, x, y)| light(geo.tc(f64::from(c) + x, f64::from(r) + y));
                let mut fog: Vec<f64> = points.filter_map(spot).collect();
                fog.sort_by(f64::total_cmp);
                if !pits.is_empty() && 3 * fog.len() >= 25 * pits.len() {
                    let (dark, boards) = (fog[fog.len() / 3], lights(&on));
                    let boards = boards.iter().sum::<f64>() / boards.len() as f64;
                    assert!(
                        dark < 0.75 * boards,
                        "{name} at {at:.1?}: boards {boards:.0}, a third of the pits under {dark:.0}"
                    );
                }
            }
        }
    }
}
