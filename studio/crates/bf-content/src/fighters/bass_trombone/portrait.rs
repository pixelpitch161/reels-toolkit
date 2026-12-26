//! The enemy's own instrument, as it is carved on a gravestone: the bold outline of its model, in relief.

use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;
use bf_picture::sprite::render_sprite;

/// The model's radius in the carving's pixels.
const R: u32 = 44;
/// How much fatter the outline is cut than the model is, in pixels.
const FAT: i64 = 1;
/// How wide the groove round it is, in pixels, and the brightness that says so.
const GROOVE: i64 = 2;
pub const DEEP: f64 = -9.0;
/// The turns it is looked at from, to find the one that shows the most of it.
const VIEWS: usize = 12;
/// The most it is blown up to fill the stone.
const MOST: f64 = 2.2;

/// A carved picture: how deep each of its points is cut.
#[derive(Clone, Debug)]
pub struct Portrait {
    n: usize,
    /// The middle of its outline, and half its longer side, in its own pixels.
    mid: [f64; 2],
    half: f64,
    /// The brightness each point adds to the stone's; `None` outside the outline.
    cut: Vec<Option<f32>>,
}

impl Portrait {
    /// Fighter `k`'s, turned to the side that shows the most of it.
    pub fn of(p: &PictureCtx, k: usize) -> Portrait {
        let (yaw, _, roll) = p.view[k];
        let look = |yaw: f64| {
            p.looks
                .get(k)
                .and_then(|l| l.sprite(R, yaw, roll))
                .unwrap_or_else(|| render_sprite(&p.meshes[k], R, yaw, roll))
        };
        let mut best = look(yaw);
        // its own view wins a near tie: it is how the fight shows it
        let mut most = seen(&best) * 1.4;
        for i in 1..VIEWS {
            let img = look(yaw + std::f64::consts::PI * i as f64 / VIEWS as f64);
            let n = seen(&img);
            if n > most {
                (best, most) = (img, n);
            }
        }
        Portrait::from(&best)
    }

    fn from(img: &Img<u8>) -> Portrait {
        let n = img.w.min(img.h);
        let solid = |x: i64, y: i64| {
            x >= 0 && y >= 0 && (x as usize) < n && (y as usize) < n && img.px(x as usize, y as usize)[3] > 0
        };
        // fattened, so a thin flute still reads
        let fat = |x: i64, y: i64| {
            (-FAT..=FAT).any(|dy| (-FAT..=FAT).any(|dx| dx * dx + dy * dy <= FAT * FAT + 1 && solid(x + dx, y + dy)))
        };
        let mask: Vec<bool> = (0..n * n).map(|i| fat((i % n) as i64, (i / n) as i64)).collect();
        let on = |x: i64, y: i64| {
            x >= 0 && y >= 0 && (x as usize) < n && (y as usize) < n && mask[y as usize * n + x as usize]
        };
        // its own light and dark, spread over all there is: from the darkest tenth of it to the lightest
        let light = |x: usize, y: usize| {
            let px = img.px(x, y);
            (f32::from(px[0]) * 0.3 + f32::from(px[1]) * 0.59 + f32::from(px[2]) * 0.11) / 255.0
        };
        let own = (0..n * n).map(|i| (i % n, i / n)).filter(|&(x, y)| img.px(x, y)[3] > 0);
        let mut all: Vec<f32> = own.map(|(x, y)| light(x, y)).collect();
        all.sort_by(f32::total_cmp);
        let at = |u: usize| all.get(all.len() * u / 10).copied().unwrap_or(0.5);
        let (lo, hi) = (at(1), at(9).max(at(1) + 0.12));
        let near = |x: i64, y: i64| (-GROOVE..=GROOVE).any(|dy| (-GROOVE..=GROOVE).any(|dx| on(x + dx, y + dy)));
        let cut = (0..n * n)
            .map(|i| {
                let (x, y) = ((i % n) as i64, (i / n) as i64);
                if !mask[i] {
                    return near(x, y).then_some(DEEP as f32);
                }
                let own = if solid(x, y) {
                    ((light(x as usize, y as usize) - lo) / (hi - lo)).clamp(0.0, 1.0)
                } else {
                    0.3
                };
                // cut in: the near wall in shadow, the far wall lit
                let mut v = 0.75 * own - 0.45;
                if !on(x - 1, y - 2) {
                    v -= 0.3;
                } else if !on(x + 1, y + 2) {
                    v += 0.2;
                }
                Some(v)
            })
            .collect();
        let mut b = [n, n, 0, 0];
        for (i, _) in mask.iter().enumerate().filter(|m| *m.1) {
            let (x, y) = (i % n, i / n);
            b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
        }
        let [x0, y0, x1, y1] = b.map(|v| v as f64);
        let half = (0.5 * (x1 - x0).max(y1 - y0) + GROOVE as f64).max(f64::from(R) / MOST);
        Portrait {
            n,
            mid: [0.5 * (x0 + x1), 0.5 * (y0 + y1)],
            half,
            cut,
        }
    }

    /// How deep it is cut at `at`, x to the right and y down, 1 half its longer side; `None` outside its outline.
    pub fn at(&self, at: [f64; 2]) -> Option<f64> {
        let [x, y] = [0, 1].map(|c| (self.mid[c] + at[c] * self.half).floor());
        if x < 0.0 || y < 0.0 || x >= self.n as f64 || y >= self.n as f64 {
            return None;
        }
        self.cut[y as usize * self.n + x as usize].map(f64::from)
    }
}

/// How much of the picture the instrument covers.
fn seen(img: &Img<u8>) -> f64 {
    (0..img.w * img.h)
        .filter(|i| img.px(i % img.w, i / img.w)[3] > 0)
        .count() as f64
}
