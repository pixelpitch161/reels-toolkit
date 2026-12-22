//! A bent sheet of stuff in the air ([`Skin`]): the wall of sound of a wave, the shock that goes out over the whole
//! stage, a great ring's body. It is a mesh of world points, a cut across it repeated along a line, each of its panes one
//! flat colour; it is drawn like every shape of [`super::air`]: hard pixels, one dark outline round all of it and a
//! dark crease where one part of it stands before another.

use std::sync::Arc;

use bf_core::dmath;

use super::air::P3;
use super::pen::INK;
use super::runs;
use crate::bold::px::Surface;
use crate::boxlook::View;
use crate::camera::V3;
use crate::ring::bayer;

/// A mesh: `across` points to a cut, cut after cut.
#[derive(Clone, Debug, PartialEq)]
pub struct Skin {
    /// The points, floor units.
    pub pts: Arc<[P3]>,
    /// How many points a cut has.
    pub across: usize,
    /// Each pane's colour: `across - 1` to a stretch between two cuts. A pane whose colour is not finite is left open.
    pub cols: Arc<[V3]>,
    /// How strong it is, 0 to 1: it goes through the ordered dither, in steps.
    pub a: f64,
    /// How much of that is left at its last cut (1: all of it).
    pub fade: f64,
}

/// Which pane is seen at each pixel of a corner of the picture (0: none).
struct Panes {
    w: usize,
    h: usize,
    id: Vec<u16>,
    now: u16,
}

impl Panes {
    fn at(&self, x: i32, y: i32) -> u16 {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return 0;
        }
        self.id[y as usize * self.w + x as usize]
    }
}

impl Surface for Panes {
    fn size(&self) -> (usize, usize) {
        (self.w, self.h)
    }
    fn mix(&mut self, x: i32, y: i32, _: V3, _: f64) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.id[y as usize * self.w + x as usize] = self.now;
        }
    }
    fn add(&mut self, _: i32, _: i32, _: V3, _: f64) {}
    fn dim(&mut self, _: i32, _: i32, _: f64) {}
    fn grey(&mut self, _: i32, _: i32, _: f64) {}
}

/// The stretch of `skin` from its cut `i0` to its cut `i1`. The stretches of one skin meet without a seam.
pub(super) fn draw(img: &mut impl Surface, view: &View, skin: &Skin, i0: usize, i1: usize) {
    let (n, wide) = (skin.across, skin.across.saturating_sub(1));
    if wide == 0 || skin.a <= 0.0 || skin.pts.len() < 2 * n {
        return;
    }
    let s: Vec<(f64, f64)> = skin.pts.iter().map(|p| view.to_screen(p.0, p.1, p.2)).collect();
    if s.iter().any(|p| !p.0.is_finite() || !p.1.is_finite()) {
        return;
    }
    // (only where this stretch is)
    let i1 = i1.min(s.len() / n - 1);
    if i0 >= i1 {
        return;
    }
    let here = &s[i0 * n..(i1 + 1) * n];
    let of = |v: fn(&(f64, f64)) -> f64| {
        here.iter()
            .map(v)
            .fold((f64::MAX, f64::MIN), |b, v| (b.0.min(v), b.1.max(v)))
    };
    let ((xa, xb), (ya, yb)) = (of(|p| p.0), of(|p| p.1));
    let size = img.size();
    let (x0, y0) = ((xa - 2.0).floor().max(-3.0), (ya - 2.0).floor().max(-3.0));
    let (x1, y1) = (
        (xb + 3.0).ceil().min(size.0 as f64 + 3.0),
        (yb + 3.0).ceil().min(size.1 as f64 + 3.0),
    );
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    // the panes from the farthest to the nearest (the camera looks down at 45 degrees)
    let mut order: Vec<(f64, usize)> = (0..skin.cols.len())
        .filter(|&q| skin.cols[q][0].is_finite())
        .map(|q| {
            let (i, j) = (q / wide, q % wide);
            let near = [i * n + j, i * n + j + 1, (i + 1) * n + j, (i + 1) * n + j + 1]
                .iter()
                .map(|&k| skin.pts[k].1 + skin.pts[k].2)
                .sum::<f64>();
            (near, q)
        })
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut panes = Panes {
        w: (x1 - x0) as usize,
        h: (y1 - y0) as usize,
        id: vec![0; (x1 - x0) as usize * (y1 - y0) as usize],
        now: 0,
    };
    for &(_, q) in &order {
        let (i, j) = (q / wide, q % wide);
        let at = |k: usize| (s[k].0 - x0, s[k].1 - y0);
        let c = [
            at(i * n + j),
            at(i * n + j + 1),
            at((i + 1) * n + j + 1),
            at((i + 1) * n + j),
        ];
        panes.now = q as u16 + 1;
        runs::poly(&mut panes, &[c[0], c[1], c[2]], [0.0; 3], 1.0);
        runs::poly(&mut panes, &[c[0], c[2], c[3]], [0.0; 3], 1.0);
    }
    let mut rank = vec![0usize; skin.cols.len()];
    for (k, &(_, q)) in order.iter().enumerate() {
        rank[q] = k;
    }
    let mine = |id: u16| id != 0 && (i0..i1).contains(&((id as usize - 1) / wide));
    for y in 0..panes.h as i32 {
        for x in 0..panes.w as i32 {
            let id = panes.at(x, y);
            let (ix, iy) = (x0 as i32 + x, y0 as i32 + y);
            if ix < 0 || iy < 0 {
                continue;
            }
            let round = [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|d| panes.at(x + d.0, y + d.1));
            // (thinning, it goes away in steps)
            let strong = |id: u16| {
                let i = (id as usize - 1) / wide;
                skin.a * (1.0 + (skin.fade - 1.0) * (i as f64 + 0.5) / (skin.cols.len() / wide) as f64)
            };
            let steps = |k: f64| {
                (k * 4.0 + bayer(ix as usize, iy as usize) * 0.8)
                    .floor()
                    .clamp(0.0, 4.0)
                    / 4.0
            };
            if id == 0 {
                if let Some(&o) = round.iter().find(|&&o| mine(o)) {
                    img.mix(ix, iy, INK, steps(strong(o)));
                }
                continue;
            }
            if !mine(id) {
                continue;
            }
            let q = id as usize - 1;
            // something of its own stands before it there
            let creased = round.iter().any(|&o| {
                o != 0 && {
                    let o = o as usize - 1;
                    let far = (o % wide).abs_diff(q % wide) > 2 || {
                        let d = (o / wide).abs_diff(q / wide);
                        d > 2 && d + 3 < skin.cols.len() / wide
                    };
                    far && rank[o] > rank[q]
                }
            });
            img.mix(ix, iy, if creased { INK } else { skin.cols[q] }, steps(strong(id)));
        }
    }
}

/// `col` with its colours stronger and as bright as a light: what a special is made of.
pub(super) fn vivid(col: V3) -> V3 {
    let top = col[0].max(col[1]).max(col[2]).max(1.0);
    let grey = (col[0] + col[1] + col[2]) / 3.0;
    let col = col.map(|c| (grey + (c - grey) * 1.3).max(0.0));
    let now = col[0].max(col[1]).max(col[2]).max(1.0);
    let want = dmath::pow(top / 255.0, 0.35) * 250.0;
    // (never a bare primary: some of every light is in it)
    col.map(|c| (c * want / now).max(0.24 * want))
}

#[cfg(test)]
mod tests {
    use super::super::geo::Geo;
    use super::*;
    use crate::boxlook::Frame;

    fn wall() -> Skin {
        let pts: Vec<P3> = (0..9)
            .flat_map(|i| [0.0, 40.0, 90.0].map(|h| (150.0 + 50.0 * f64::from(i), 350.0, h)))
            .collect();
        Skin {
            pts: pts.into(),
            across: 3,
            cols: vec![[200.0, 60.0, 90.0]; 16].into(),
            a: 1.0,
            fade: 1.0,
        }
    }

    fn drawn(parts: &[(usize, usize)]) -> Vec<u8> {
        let geo = Geo::new(7);
        let view = geo.view((geo.whole().0, geo.whole().1, 1.0), (0.0, 0.0));
        let mut fr = Frame::new([90.0, 80.0, 140.0]);
        for &(a, b) in parts {
            draw(&mut fr.pil, &view, &wall(), a, b);
        }
        fr.pil.data
    }

    /// A skin drawn in stretches is the skin drawn whole, with an outline round it.
    #[test]
    fn a_skin_in_stretches_has_no_seams() {
        let whole = drawn(&[(0, 8)]);
        assert_eq!(whole, drawn(&[(0, 3), (3, 6), (6, 8)]));
        let of = |c: [u8; 3]| whole.chunks(3).filter(|p| *p == c).count();
        assert!(of([200, 60, 90]) > 1000 && of(INK.map(|c| c as u8)) > 100);
    }

    #[test]
    fn a_vivid_colour_is_bright_and_keeps_its_hue() {
        let c = vivid([110.0, 70.0, 150.0]);
        assert!(c[2] > 190.0 && c[2] > c[0] && c[0] > c[1]);
        assert!(vivid([0.0; 3]).iter().all(|v| v.is_finite()));
    }
}
