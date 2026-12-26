//! The pits: gaps the stage, its bridges and the LED wall shut in all round ([`Geo::enclosed`]), where no crowd can get
//! to. Each is a well of light: a bed of fog that drifts and curls under the boards, and on every square a floor lamp in
//! the light of its half of the stage, shining up through the fog on the beat.

use bf_core::dmath;
use bf_dive::clock::VIDEO;

use super::festival::{lit, uneven};
use super::fighters::seg;
use super::geo::Geo;
use super::pen::mix;
use crate::boxlook::fx::Frame;
use crate::boxlook::{Img, Item, Surface, SurfaceOut, SurfacePx, View, fill_poly};
use crate::camera::V3;

/// How high the fog lies, and the lamps' lenses over it: the field is at [`Geo::FIELD_H`], the boards at 0.
const FOG: f64 = -52.0;
const LENS: f64 = -40.0;
/// A lamp's radius.
const R: f64 = 15.0;
/// How far a lamp lights the fog round it.
const SPREAD: f64 = 34.0;
/// How far from the walls the fog is as bright as in the middle.
const OPEN: f64 = 42.0;
/// How high a lamp's light goes up through the air, and how wide it is there.
const SHAFT: (f64, f64) = (84.0, 34.0);
/// The fog's own colour, where it is thin and where it is thick.
const THIN: V3 = [20.0, 14.0, 42.0];
const THICK: V3 = [62.0, 46.0, 106.0];

/// One floor lamp: the floor point under it, and its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Lamp {
    at: (f64, f64),
    col: V3,
}

/// The stage's pits, worked out once.
#[derive(Clone, Debug, PartialEq)]
pub struct Pits {
    geo: Geo,
    lamps: Vec<Lamp>,
}

impl Pits {
    /// The pits of the stage `geo`, lit on the left in the first of `sides` and on the right in the second.
    pub fn new(geo: &Geo, sides: [[u8; 3]; 2]) -> Pits {
        let mid = geo.side() / 2.0;
        let lamp = |(c, r): (i32, i32)| {
            let at = geo.tc(f64::from(c), f64::from(r));
            Lamp {
                at,
                col: sides[usize::from(at.0 > mid)].map(f64::from),
            }
        };
        Pits {
            geo: *geo,
            lamps: geo.pits().into_iter().map(lamp).collect(),
        }
    }

    /// The fog's surfaces, each with `key`.
    pub fn surfaces(&self, key: u32) -> impl Iterator<Item = Surface> {
        let bed = move |rect| Surface {
            key,
            h: FOG,
            rect: Some(rect),
            step: 5.0,
        };
        self.geo.pit_slabs().into_iter().map(bed)
    }

    /// The fog's colour and light at the surface's pixels at `t`, `pulse` the beat's: it drifts round its places a whole
    /// number of times in the video, one layer bending the other.
    pub fn fog(&self, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>, t: f64, pulse: f64) {
        let round = |turns: f64, r: f64, from: f64| {
            let a = dmath::TAU * (turns * t / VIDEO + from);
            (r * dmath::cos(a), r * dmath::sin(a))
        };
        let (a, b) = (round(4.0, 120.0, 0.0), round(-5.0, 80.0, 0.3));
        for j in 0..px.x.len() {
            let (x, y) = (px.x[j], px.y[j]);
            let bend = 60.0 * (uneven(84, x + a.0, 1.3 * y + a.1, 70.0) - 0.5);
            let low = uneven(85, x + b.0 + bend, 1.5 * y + b.1 - bend, 42.0);
            let fine = uneven(86, x - 0.6 * a.0 - bend, 1.5 * y - 0.6 * a.1 + bend, 19.0);
            let thick = seg(0.62 * low + 0.38 * fine, 0.30, 0.72);
            let thick = thick * thick * (3.0 - 2.0 * thick);
            // dark along the walls: it is deep there
            let open = 0.25 + 0.75 * seg(self.geo.off((x, y)), 0.0, OPEN);
            let mut e = mix(THIN, THICK, thick).map(|v| v * open);
            for l in &self.lamps {
                let (dx, dy) = (x - l.at.0, y - l.at.1);
                let d2 = (dx * dx + dy * dy) / (SPREAD * SPREAD);
                if d2 < 6.0 {
                    let k = dmath::exp(-d2) * (0.40 + 0.60 * thick) * (0.42 + 0.34 * pulse) * open;
                    for (v, c) in e.iter_mut().zip(l.col) {
                        *v = lit(*v, c, k);
                    }
                }
            }
            out.alb[j] = [54.0, 46.0, 78.0].map(|v| v * thick * open);
            out.emit[j] = e;
        }
    }

    /// The lamps among the things drawn by depth, each with a key from `key` on.
    pub fn items(&self, key: u64) -> impl Iterator<Item = Item> + '_ {
        (key..).zip(&self.lamps).map(|(key, l)| Item {
            at: (l.at.0, l.at.1 + R, FOG),
            key,
        })
    }

    /// Lamp `i`: a dark can that stands out of the fog, its lens up.
    pub fn draw_lamp(&self, i: usize, fr: &mut Frame, view: &View, pulse: f64) {
        let Some(l) = self.lamps.get(i) else { return };
        let ((x, y), metal) = (l.at, [44.0, 40.0, 60.0]);
        let flat = |r: f64, h: f64| -> Vec<(f64, f64, f64)> {
            (0..14)
                .map(|k| {
                    let a = dmath::TAU * f64::from(k) / 14.0;
                    (x + r * dmath::cos(a), y + r * dmath::sin(a), h)
                })
                .collect()
        };
        let front = [
            (x - R, y, FOG - 6.0),
            (x + R, y, FOG - 6.0),
            (x + R, y, LENS),
            (x - R, y, LENS),
        ];
        fill_poly(fr, view, &front, metal.map(|v| v * 0.5));
        let low = flat(R, FOG + 1.0);
        fill_poly(fr, view, &low, metal.map(|v| v * 0.5));
        fill_poly(fr, view, &flat(R, LENS), metal);
        let glass = mix(l.col.map(|c| c * 0.8), mix(l.col, [255.0; 3], 0.35), pulse);
        fill_poly(fr, view, &flat(0.78 * R, LENS + 0.6), glass);
        fill_poly(
            fr,
            view,
            &flat(0.42 * R, LENS + 1.2),
            mix(l.col, [255.0; 3], 0.6 + 0.3 * pulse),
        );
    }

    /// The lamps' glows for the bloom.
    pub fn glows(&self, fr: &mut Frame, view: &View, pulse: f64) {
        for l in &self.lamps {
            let s = view.to_screen(l.at.0, l.at.1, LENS);
            let r = 46.0 * view.px_per_unit(l.at.0, l.at.1, LENS);
            fr.glow(s.0, s.1, r, l.col, 0.24 + 0.2 * pulse);
        }
    }

    /// The lamps' light in the air over them, thinning out as it comes up between the boards.
    pub fn air(&self, img: &mut Img<f64>, view: &View, pulse: f64) {
        for l in &self.lamps {
            let (x, y) = l.at;
            let (foot, top) = (view.to_screen(x, y, LENS), view.to_screen(x, y, LENS + SHAFT.0));
            let px = view.px_per_unit(x, y, LENS);
            let to = |v: f64, n: usize| v.clamp(0.0, n as f64) as usize;
            for row in to(top.1, img.h)..to(foot.1, img.h) {
                let up = seg(row as f64 + 0.5, foot.1, top.1);
                let half = px * (0.7 * R + (SHAFT.1 - 0.7 * R) * up);
                let k = 0.62 * (0.6 + 0.4 * pulse) * (1.0 - up) * (1.0 - up).sqrt();
                for col in to(foot.0 - half, img.w)..to(foot.0 + half + 1.0, img.w) {
                    let off = (col as f64 + 0.5 - foot.0) / half;
                    let k = k * (1.0 - off * off).max(0.0);
                    for (v, c) in img.px_mut(col, row).iter_mut().zip(l.col) {
                        *v = lit(*v, c, k);
                    }
                }
            }
        }
    }
}
