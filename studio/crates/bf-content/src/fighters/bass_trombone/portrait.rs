//! The enemy's own instrument, as it is carved on a gravestone: the bold outline of its model, in relief.

use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;
use bf_picture::sprite::render_sprite;

/// The model's radius in the carving's pixels.
const R: u32 = 44;
/// How much fatter the outline is cut than the model is, in pixels.
const FAT: i64 = 2;

/// A carved picture: how deep each of its points is cut.
#[derive(Clone, Debug)]
pub struct Portrait {
    n: usize,
    /// The brightness each point adds to the stone's; `None` outside the outline.
    cut: Vec<Option<f32>>,
}

impl Portrait {
    /// Fighter `k`'s, as the VS card shows it.
    pub fn of(p: &PictureCtx, k: usize) -> Portrait {
        let (yaw, _, roll) = p.view[k];
        let img = p
            .looks
            .get(k)
            .and_then(|l| l.sprite(R, yaw, roll))
            .unwrap_or_else(|| render_sprite(&p.meshes[k], R, yaw, roll));
        Portrait::from(&img)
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
        let cut = (0..n * n)
            .map(|i| {
                let (x, y) = ((i % n) as i64, (i / n) as i64);
                if !mask[i] {
                    return None;
                }
                let px = img.px(x as usize, y as usize);
                let own = if px[3] > 0 {
                    (f32::from(px[0]) * 0.3 + f32::from(px[1]) * 0.59 + f32::from(px[2]) * 0.11) / 255.0
                } else {
                    0.35
                };
                // cut in: the near wall in shadow, the far wall lit
                let mut v = 0.16 * (own - 0.5);
                if !on(x - 2, y - 3) {
                    v -= 0.34;
                } else if !on(x + 2, y + 3) {
                    v += 0.2;
                }
                Some(v)
            })
            .collect();
        Portrait { n, cut }
    }

    /// How deep it is cut at `at`, x to the right and y down, 1 the model's radius; `None` outside its outline.
    pub fn at(&self, at: [f64; 2]) -> Option<f64> {
        let r = f64::from(R);
        let c = self.n as f64 / 2.0;
        let (x, y) = ((c + at[0] * r).floor(), (c + at[1] * r).floor());
        if x < 0.0 || y < 0.0 || x >= self.n as f64 || y >= self.n as f64 {
            return None;
        }
        self.cut[y as usize * self.n + x as usize].map(f64::from)
    }
}
