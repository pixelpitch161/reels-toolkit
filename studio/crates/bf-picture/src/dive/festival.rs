//! The festival round the stage at dusk ([`Festival`]), drawn through the look kit: the sky with the sun going down
//! behind the LED wall, the far trees, tents and flags, the trampled field, the stage's body with its light strip and
//! footlights, the truss with its lamps and beams, the speakers, the crowd, and the haze and motes in the air. The
//! stage's top is the [`Sheet`]'s, the LED wall's face the [`Led`]'s, the light the [`ShowNow`]'s.

use bf_core::dmath;
use bf_stagedive::time::VIDEO;

use super::geo::Geo;
use super::led::Led;
use super::pen::{INK, hex, mix};
use super::show::ShowNow;
use crate::bold::px::rnd;
use crate::boxlook::fx::{self, Frame};
use crate::boxlook::{
    Floor, Img, Item, Person, Solid, Surface, SurfaceOut, SurfacePx, View, crowd_rows, fill_poly, side_tone,
};
use crate::camera::V3;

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

/// How far past the stage's front edge the crowd's first row stands.
pub const FIRST_ROW: f64 = 62.0;
/// How deep the crowd's rows are.
pub const ROW: f64 = 40.0;
/// The crowd's rows.
const ROWS: usize = 17;
/// The motes in the light.
const MOTES: u64 = 90;

/// The things the festival draws among the balls, by depth ([`Festival::items`]).
const TREES: u64 = 1;
const WALL: u64 = 2;
const TRUSS: u64 = 3;
const LIP: u64 = 4;
const ARRAYS: u64 = 5;
const SUBS: u64 = 6;
/// Keys from here on are the picture's own.
pub const OWN: u64 = 100;

/// The place: what never changes in it, worked out once.
#[derive(Clone, Debug, PartialEq)]
pub struct Festival {
    geo: Geo,
    /// The place's scale: 1 on a stage of 7 squares.
    u: f64,
    /// The sky's plane.
    sky_y: f64,
    solids: Vec<Solid>,
    people: Vec<Person>,
}

fn smooth(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A slow, smooth unevenness of the field, about 0 to 1.
fn uneven(x: f64, y: f64) -> f64 {
    0.5 + 0.25 * dmath::sin(x * 0.013 + 1.7 * dmath::sin(y * 0.009))
        + 0.15 * dmath::sin(y * 0.031 + x * 0.007 + 2.0)
        + 0.1 * dmath::sin(x * 0.071 - y * 0.053)
}

/// The metal of the truss and the speakers' boxes.
const METAL: V3 = [58.0, 54.0, 72.0];
const BOX: V3 = [34.0, 31.0, 44.0];

impl Festival {
    /// The festival round the stage `geo`, the crowd's halves in the colours of the `sides` they stand on.
    pub fn new(geo: &Geo, floor: &Floor, sides: [[u8; 3]; 2]) -> Festival {
        let u = geo.side() / 700.0;
        let front = geo.front() + FIRST_ROW;
        let reach = 420.0 * u;
        let mut people = crowd_rows(
            39,
            -reach,
            geo.side() + reach,
            front,
            ROW,
            Geo::FIELD_H,
            0.0,
            ROWS,
            floor,
            &|x| side_tone(sides, floor, x),
        );
        // the crowd's back rows drown in the dusk, and each half stands in its side's light
        for p in &mut people {
            let x = p.at.0 / geo.side();
            let (side, k) = if x < 0.5 {
                (sides[0], 0.5 - x)
            } else {
                (sides[1], x - 0.5)
            };
            let light = side.map(|c| 0.55 + 0.85 * f64::from(c) / f64::from(side[0].max(side[1]).max(side[2]).max(1)));
            p.tone = std::array::from_fn(|c| p.tone[c] * (1.0 + (light[c] - 1.0) * smooth(0.0, 0.2, k)));
            let k = 1.1 - 0.5 * smooth(front, front + ROW * ROWS as f64, p.at.1);
            p.tone = p.tone.map(|c| c * k);
        }
        let mut place = Festival {
            geo: *geo,
            u,
            sky_y: -600.0 * u,
            solids: Vec::new(),
            people,
        };
        place.solids = place.build();
        place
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

    /// The hanging speakers of one side (`-1` left, `1` right), top to bottom: each box's left and right edge, its
    /// front's `y` at its top and bottom, its lower and upper height.
    fn array(&self, lr: f64) -> Vec<[f64; 6]> {
        let (w, u) = (self.geo.side(), self.u);
        let mid = if lr < 0.0 { -82.0 * u } else { w + 82.0 * u };
        let mut top = 0.66 * w;
        let mut y = -14.0 * u;
        (0..9)
            .map(|k| {
                // the column curves: the lower boxes lean toward the crowd in front
                let lean = 0.6 * f64::from(k * k) * u;
                let h1 = top;
                let h0 = h1 - 34.0 * u;
                let (y1, y0) = (y, y - lean * 0.55);
                top = h0 - 3.0 * u;
                y = y0;
                [mid - 30.0 * u, mid + 30.0 * u, y1, y0, h0, h1]
            })
            .collect()
    }

    /// The low speakers on the field at the stage's front corners: left and right edge, back and front, height.
    fn subs(&self) -> Vec<[f64; 5]> {
        let (w, u) = (self.geo.side(), self.u);
        let (y0, y1) = (w + 7.0, w + 44.0);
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
        let w = g.side();
        let wall = g.wall();
        let field = Geo::FIELD_H;
        let mut all = Vec::new();
        // the stage's body, under its top
        let quiet = |s: Solid| Solid { shadow: false, ..s };
        all.push(quiet(Solid::block(0.0, 0.0, w, w, field, 0.0, [30.0, 25.0, 40.0])));
        // the LED wall's frame and back
        let (a, b, y) = (wall.x0, wall.x1, wall.y);
        let rim = 9.0 * u;
        all.push(quiet(Solid::block(
            a - rim,
            y - 14.0,
            b + rim,
            y - 0.5,
            0.0,
            wall.h1 + rim,
            BOX,
        )));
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

    /// The surfaces: the stage's top and the field.
    pub fn surfaces(&self) -> [Surface; 2] {
        let w = self.geo.side();
        let far = 2600.0 * self.u;
        [
            Surface {
                key: STAGE,
                h: 0.0,
                rect: Some((0.0, 0.0, w, w)),
                step: 5.0,
            },
            Surface {
                key: FIELD,
                h: Geo::FIELD_H,
                rect: Some((-far, self.sky_y, w + far, w + far)),
                step: 6.0,
            },
        ]
    }

    /// The solids that never move.
    pub fn solids(&self) -> &[Solid] {
        &self.solids
    }

    /// The crowd.
    pub fn people(&self) -> &[Person] {
        &self.people
    }

    /// Where the sun stands: a point of the sky's plane behind the wall's left shoulder, and its radius.
    fn sun(&self) -> ((f64, f64, f64), f64) {
        ((-0.10 * self.geo.side(), self.sky_y, 62.0 * self.u), 74.0 * self.u)
    }

    /// The dusk sky and the low sun.
    pub fn backdrop(&self, arr: &mut Img<f32>, depth: &mut Img<f32>, view: &View) {
        let u = self.u;
        let stops: Vec<(f64, V3)> = [
            (-80.0, hex(0xffa050)),
            (-10.0, hex(0xff8450)),
            (60.0, hex(0xe85a68)),
            (140.0, hex(0xa83c84)),
            (240.0, hex(0x5a2c80)),
            (420.0, hex(0x281c58)),
        ]
        .iter()
        .map(|&(h, c)| (h * u, c))
        .collect();
        fx::sky_wall(arr, depth, view, self.sky_y, &stops);
        let (at, r) = self.sun();
        let c = view.to_screen(at.0, at.1, at.2);
        let rp = r * view.px_per_unit(at.0, at.1, at.2);
        let (w, h) = (arr.w as f64, arr.h as f64);
        let row = |v: f64| v.clamp(0.0, h) as usize;
        let col = |v: f64| v.clamp(0.0, w) as usize;
        for y in row(c.1 - rp)..row(c.1 + rp + 1.0) {
            for x in col(c.0 - rp)..col(c.0 + rp + 1.0) {
                let (dx, dy) = (x as f64 - c.0, y as f64 - c.1);
                if dx * dx + dy * dy > rp * rp {
                    continue;
                }
                // paler above, redder toward the ground, in bands
                let k = (((dy / rp + 1.0) / 2.0 * 6.0).floor() / 6.0).clamp(0.0, 1.0);
                let sun = mix(hex(0xff8a34), hex(0xff3c34), k);
                for (o, v) in arr.px_mut(x, y).iter_mut().zip(sun) {
                    *o = v as f32;
                }
            }
        }
    }

    /// The field: trampled grass and mud, worn to mud in front of the stage.
    pub fn field(&self, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        let front = self.geo.front();
        for j in 0..px.x.len() {
            let (x, y) = (px.x[j], px.y[j]);
            let mud = smooth(0.35, 0.8, uneven(x, y) + 0.3 * smooth(front + 500.0, front, y));
            let blades = 0.9 + 0.1 * dmath::sin(x * 0.083 + 2.0 * dmath::sin(y * 0.061));
            out.alb[j] = mix([40.0, 50.0, 40.0], [52.0, 40.0, 44.0], mud).map(|c| c * blades);
        }
    }

    /// The things drawn among the balls and people.
    pub fn items(&self) -> Vec<Item> {
        let w = self.geo.side();
        let wall = self.geo.wall();
        let mid = w / 2.0;
        [
            (TREES, (mid, self.sky_y + 20.0, 0.0)),
            (WALL, (mid, wall.y + 1.0, 0.0)),
            (TRUSS, (mid, -16.0 * self.u + 2.0, 0.0)),
            (ARRAYS, (mid, 6.0, 0.0)),
            (LIP, (mid, w + 1.0, -40.0)),
            (SUBS, (mid, w + 46.0, -40.0)),
        ]
        .iter()
        .map(|&(key, at)| Item { at, key })
        .collect()
    }

    /// Draws one of [`Festival::items`]; `pulse` is the beat's, 1 on it.
    pub fn draw_item(&self, key: u64, fr: &mut Frame, view: &View, now: &ShowNow, led: &Led, pulse: f64) {
        match key {
            TREES => self.draw_trees(fr, view),
            WALL => led.draw(fr, view),
            TRUSS => self.draw_truss(fr, view, now),
            ARRAYS => self.draw_arrays(fr, view),
            LIP => self.draw_lip(fr, view, pulse),
            SUBS => self.draw_subs(fr, view),
            _ => {}
        }
    }

    /// The far treeline, a few tents before it and flags over it, all dark against the sky.
    fn draw_trees(&self, fr: &mut Frame, view: &View) {
        let u = self.u;
        let y = self.sky_y + 6.0;
        let base = Geo::FIELD_H - 10.0;
        let dark = [30.0, 17.0, 44.0];
        let (from, to) = (-1100.0 * u, self.geo.side() + 1100.0 * u);
        let mut x = from;
        let mut k = 0;
        while x < to {
            let r = |n: u64| rnd(61 + n, k);
            let w = (34.0 + 44.0 * r(0)) * u;
            let top = (-30.0 + 66.0 * r(1)) * u;
            // a round crown in seven points
            let pts: Vec<(f64, f64, f64)> = [
                (0.0, 0.0),
                (0.04, 0.62),
                (0.2, 0.9),
                (0.45, 1.0),
                (0.72, 0.92),
                (0.94, 0.6),
                (1.0, 0.0),
            ]
            .iter()
            .map(|&(a, b)| (x + a * w * 1.5, y, base + b * (top - base)))
            .collect();
            fill_poly(fr, view, &pts, mix(dark, [70.0, 30.0, 66.0], 0.5 * r(2)));
            x += w;
            k += 1;
        }
        // the tents and flags on the field before them
        for (i, at) in [-0.46, -0.27, 1.22, 1.42].into_iter().enumerate() {
            let (x, y) = (at * self.geo.side(), self.sky_y + 40.0);
            let (hw, top) = (54.0 * u, Geo::FIELD_H + 78.0 * u);
            let eave = Geo::FIELD_H + 34.0 * u;
            let warm = [[132.0, 58.0, 74.0], [92.0, 66.0, 116.0]][i % 2];
            fill_poly(fr, view, &[(x - hw, y, eave), (x + hw, y, eave), (x, y, top)], warm);
            let under = [
                (x - hw, y, base),
                (x + hw, y, base),
                (x + hw, y, eave),
                (x - hw, y, eave),
            ];
            fill_poly(fr, view, &under, mix(warm, LIGHT, 0.35));
            let pole = [
                (x, y, top),
                (x + 3.0 * u, y, top),
                (x + 3.0 * u, y, top + 58.0 * u),
                (x, y, top + 58.0 * u),
            ];
            fill_poly(fr, view, &pole, dark);
            let flag = [
                (x + 3.0 * u, y, top + 58.0 * u),
                (x + 34.0 * u, y, top + 48.0 * u),
                (x + 3.0 * u, y, top + 38.0 * u),
            ];
            fill_poly(fr, view, &flag, [LINE, LINE2][i % 2].map(|c| c * 0.75));
        }
    }

    /// The bracing between the truss's posts, and the lamps under its beam.
    fn draw_truss(&self, fr: &mut Frame, view: &View, now: &ShowNow) {
        let u = self.u;
        let y = -16.0 * u + 0.6;
        let brace = [86.0, 80.0, 106.0];
        let bar = |fr: &mut Frame, a: (f64, f64), b: (f64, f64), wide: f64, col: V3| {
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
                bar(fr, (a, h), (b, (h + step).min(h1)), 4.0 * u, brace);
                h += step;
                lean = !lean;
            }
        }
        let (x0, x1) = (self.towers()[0].1, self.towers()[1].0);
        let cells = (((x1 - x0) / (h1 - h0)).round() as u32).max(1);
        for k in 0..cells {
            let at = |i: u32| x0 + (x1 - x0) * f64::from(i) / f64::from(cells);
            let (lo, hi) = if k % 2 == 0 { (h0, h1) } else { (h1, h0) };
            bar(fr, (at(k), lo), (at(k + 1), hi), 4.0 * u, brace);
        }
        // each lamp: its yoke, its body turned toward its aim, its lens
        for l in &now.lamps {
            let (x, _, h) = l.at;
            let r = 13.0 * u;
            let toward = ((l.aim.0 - x) / self.geo.side()).clamp(-0.6, 0.6);
            bar(fr, (x, h0), (x, h), 5.0 * u, METAL.map(|c| c * 0.7));
            bar(
                fr,
                (x - toward * r * 1.4, h + r * 1.5),
                (x, h),
                2.0 * r,
                INK.map(|c| c + 14.0),
            );
            let disc: Vec<(f64, f64, f64)> = (0..12)
                .map(|k| {
                    let a = dmath::TAU * f64::from(k) / 12.0;
                    (x + r * 0.95 * dmath::cos(a), y + 1.0, h + r * 0.95 * dmath::sin(a))
                })
                .collect();
            fill_poly(fr, view, &disc, mix(l.rgb, [255.0; 3], 0.12 * l.k));
        }
    }

    /// The hanging speakers' fronts: a horn between two dark cones on every box.
    fn draw_arrays(&self, fr: &mut Frame, view: &View) {
        for lr in [-1.0, 1.0] {
            for [xa, xb, y1, y0, lo, hi] in self.array(lr) {
                let at = |a: f64, b: f64| {
                    let y = y0 + (y1 - y0) * b + 0.8;
                    (xa + (xb - xa) * a, y, lo + (hi - lo) * b)
                };
                let quad = |a0, a1, b0, b1| [at(a0, b0), at(a1, b0), at(a1, b1), at(a0, b1)];
                fill_poly(fr, view, &quad(0.05, 0.95, 0.12, 0.9), [36.0, 31.0, 50.0]);
                fill_poly(fr, view, &quad(0.36, 0.64, 0.24, 0.78), [92.0, 82.0, 112.0]);
                fill_poly(fr, view, &quad(0.05, 0.95, 0.88, 1.0), [120.0, 108.0, 140.0]);
            }
        }
    }

    /// The stage's front: panels with their joints, the light strip along its lip and the row of footlights.
    fn draw_lip(&self, fr: &mut Frame, view: &View, pulse: f64) {
        let w = self.geo.side();
        let y = w + 0.6;
        let face = |x0: f64, x1: f64, h0: f64, h1: f64| [(x0, y, h0), (x1, y, h0), (x1, y, h1), (x0, y, h1)];
        fill_poly(fr, view, &face(0.0, w, Geo::FIELD_H, -13.0), [33.0, 27.0, 45.0]);
        let panels = 2 * u32::from(self.geo.n);
        for k in 0..=panels {
            let x = w * f64::from(k) / f64::from(panels);
            let x = x.clamp(1.5, w - 1.5);
            fill_poly(
                fr,
                view,
                &face(x - 1.5, x + 1.5, Geo::FIELD_H, -13.0),
                [15.0, 12.0, 22.0],
            );
        }
        fill_poly(fr, view, &face(0.0, w, -50.0, -47.0), [48.0, 40.0, 64.0]);
        // the strip: white-hot in the middle of its cyan
        let glow = mix(LINE.map(|c| c * 0.82), mix(LINE, [255.0; 3], 0.25), pulse);
        fill_poly(fr, view, &face(0.0, w, -13.0, -0.4), glow);
        for x in self.footlights() {
            let c = 7.0;
            fill_poly(fr, view, &face(x - c, x + c, -36.0 - c, -36.0 + c), hex(0xffd9a0));
        }
    }

    /// The footlights' places along the front.
    fn footlights(&self) -> impl Iterator<Item = f64> + '_ {
        (0..2 * u32::from(self.geo.n)).map(|k| 50.0 * (f64::from(k) + 0.5))
    }

    /// The low speakers' cones.
    fn draw_subs(&self, fr: &mut Frame, view: &View) {
        for [xa, xb, _, y1, top] in self.subs() {
            let (cx, ch) = ((xa + xb) / 2.0, (Geo::FIELD_H + top) / 2.0);
            let y = y1 + 0.8;
            let edge = [(xa, y, top - 3.0), (xb, y, top - 3.0), (xb, y, top), (xa, y, top)];
            fill_poly(fr, view, &edge, [92.0, 84.0, 112.0]);
            for (r, col) in [
                (20.0, [15.0, 13.0, 22.0]),
                (13.0, [44.0, 39.0, 56.0]),
                (5.0, [18.0, 16.0, 26.0]),
            ] {
                let disc: Vec<(f64, f64, f64)> = (0..14)
                    .map(|k| {
                        let a = dmath::TAU * f64::from(k) / 14.0;
                        (cx + r * dmath::cos(a), y + 0.4, ch + r * dmath::sin(a))
                    })
                    .collect();
                fill_poly(fr, view, &disc, col);
            }
        }
    }

    /// The glows the bloom catches: the sun, the lamps' lenses, the light strip and the footlights.
    pub fn glows(&self, fr: &mut Frame, view: &View, now: &ShowNow, pulse: f64) {
        let w = self.geo.side();
        let (sun, r) = self.sun();
        let s = view.to_screen(sun.0, sun.1, sun.2);
        let rp = r * view.px_per_unit(sun.0, sun.1, sun.2);
        fr.glow(s.0, s.1, rp * 2.4, [255.0, 104.0, 40.0], 0.6);
        for l in &now.lamps {
            let (x, y, h) = l.at;
            let (s, k) = (view.to_screen(x, y, h), view.px_per_unit(x, y, h));
            fr.glow(s.0, s.1, 56.0 * self.u * k, l.rgb, 0.7 * l.k);
            fr.glow(s.0, s.1, 11.0 * self.u * k, [255.0, 250.0, 240.0], 0.6 * l.k);
        }
        // the strip's light, a row of small glows along the lip and down both sides
        let step = 25.0;
        let mut at = step / 2.0;
        while at < w {
            for (x, y, h, k) in [(at, w, -7.0, 0.26), (0.0, at, 0.0, 0.13), (w, at, 0.0, 0.13)] {
                let s = view.to_screen(x, y, h);
                let r = 26.0 * view.px_per_unit(x, y, h);
                fr.glow(s.0, s.1, r, LINE, k * (0.8 + 0.45 * pulse));
            }
            at += step;
        }
        for x in self.footlights() {
            let s = view.to_screen(x, w + 2.0, -36.0);
            fr.glow(
                s.0,
                s.1,
                26.0 * view.px_per_unit(x, w, -36.0),
                [255.0, 176.0, 96.0],
                0.3,
            );
        }
    }

    /// The air: a thin haze, thicker toward the wall, the lamps' beams through it, and motes in the light.
    pub fn air(&self, img: &mut Img<f64>, view: &View, now: &ShowNow, t: f64) {
        let w = self.geo.side();
        let back = view.to_screen(w / 2.0, 0.0, 0.0).1;
        let front = view.to_screen(w / 2.0, w, 0.0).1;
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
        for l in &now.lamps {
            self.beam_of(img, view, l);
        }
        for m in 0..MOTES {
            let r = |n: u64| rnd(500 + n, m);
            // each mote drifts round its place a whole number of times in the video
            let turns = 2.0 + (5.0 * r(4)).floor();
            let a = dmath::TAU * (turns * t / VIDEO + r(5));
            let x = w * (-0.05 + 1.1 * r(0)) + 26.0 * dmath::cos(a);
            let y = w * r(1) + 18.0 * dmath::sin(a);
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

    /// One lamp's beam: a soft cone from its lens to the pool it throws, fading as it falls.
    fn beam_of(&self, img: &mut Img<f64>, view: &View, l: &super::show::Lamp) {
        let a = view.to_screen(l.at.0, l.at.1, l.at.2);
        let b = view.to_screen(l.aim.0, l.aim.1, 0.0);
        let (ra, rb) = (
            9.0 * self.u * view.px_per_unit(l.at.0, l.at.1, l.at.2),
            62.0 * self.u * view.px_per_unit(l.aim.0, l.aim.1, 0.0),
        );
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = dx * dx + dy * dy;
        if len2 < 1.0 {
            return;
        }
        let len = len2.sqrt();
        let rows = |v: f64| v.clamp(0.0, img.h as f64) as usize;
        for y in rows(a.1.min(b.1) - rb)..rows(a.1.max(b.1) + rb) {
            for x in 0..img.w {
                let (px, py) = (x as f64 + 0.5 - a.0, y as f64 + 0.5 - a.1);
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
                    * (0.05 + 0.34 * (1.0 - along) * (1.0 - along) * (1.0 - along))
                    * (1.0 - along).min(0.25)
                    * 4.0;
                for (o, c) in img.px_mut(x, y).iter_mut().zip(l.rgb) {
                    *o += c * k;
                }
            }
        }
    }
}
