//! The drawing layer of the ophicleide's second form: every picture of the snake is made of these few calls and nothing else.
//! Whole pixels, no smoothing. A canvas is a window on the picture (360 x 640); each of its pixels is empty, a solid colour, or a
//! colour with an amount (a shadow, a beam of light). A thing is drawn here first and then laid on the frame in one go.
//!
//! Filling rule of a polygon: even-odd at the pixels' middles, plus the edge pixels, so that thin shapes never vanish.

/// A colour, 0 to 255.
pub(super) type Rgb = [u8; 3];
/// A pixel of the picture.
pub(super) type Pt = (i32, i32);

/// The picture's size.
const SCREEN: (i32, i32) = (360, 640);

/// The outline of everything made of brass.
pub(super) const K: Rgb = [20, 15, 3];
/// The colour ramps: 0 the outline or deepest shadow, 7 the light.
pub(super) const BRASS: [Rgb; 8] = [
    [28, 22, 4],
    [60, 50, 0],
    [92, 78, 2],
    [124, 107, 4],
    [166, 138, 22],
    [214, 176, 58],
    [246, 214, 110],
    [255, 246, 190],
];
pub(super) const BLUE: [Rgb; 8] = [
    [6, 10, 18],
    [20, 34, 58],
    [30, 52, 84],
    [44, 74, 110],
    [66, 104, 142],
    [104, 150, 180],
    [160, 200, 214],
    [230, 246, 250],
];
pub(super) const STONE: [Rgb; 8] = [
    [26, 26, 30],
    [46, 48, 52],
    [66, 68, 72],
    [90, 92, 96],
    [120, 122, 124],
    [152, 154, 152],
    [184, 186, 182],
    [216, 218, 210],
];
pub(super) const BARK: [Rgb; 8] = [
    [24, 14, 10],
    [52, 32, 22],
    [78, 50, 32],
    [104, 70, 42],
    [136, 96, 58],
    [168, 126, 78],
    [196, 156, 100],
    [226, 194, 140],
];
/// The snake's belly.
pub(super) const CREAM: [Rgb; 8] = [
    [74, 58, 30],
    [128, 106, 62],
    [168, 146, 96],
    [200, 180, 130],
    [224, 208, 162],
    [240, 228, 190],
    [250, 242, 214],
    [255, 252, 236],
];
/// The skin it leaves behind.
pub(super) const HUSK: [Rgb; 8] = [
    [74, 58, 36],
    [140, 120, 84],
    [176, 156, 114],
    [206, 188, 144],
    [228, 212, 170],
    [242, 230, 196],
    [252, 244, 220],
    [255, 252, 240],
];
pub(super) const EMERALD: Rgb = [96, 236, 150];
pub(super) const EMERALD_HI: Rgb = [190, 255, 190];
pub(super) const AMBER: Rgb = [255, 206, 40];
pub(super) const AMBER_HI: Rgb = [255, 240, 150];
pub(super) const MOUTH: Rgb = [196, 44, 78];
pub(super) const THROAT: Rgb = [92, 12, 40];
pub(super) const GUM: Rgb = [240, 130, 150];
pub(super) const FANG: Rgb = [255, 253, 240];
pub(super) const TONGUE: Rgb = [255, 50, 70];
pub(super) const PUPIL: Rgb = [10, 16, 10];
pub(super) const WHITE: Rgb = [255, 255, 255];
/// A tear, its edge.
pub(super) const TEAR: Rgb = [120, 200, 255];
pub(super) const TEAR_EDGE: Rgb = [20, 40, 90];

/// A window of pixels; `x0`, `y0` is the picture's pixel of its top left one. The fourth value of a pixel is how much of it there
/// is: 0 nothing, 255 solid.
#[derive(Clone, Debug)]
pub(super) struct Canvas {
    pub x0: i32,
    pub y0: i32,
    pub w: i32,
    pub h: i32,
    px: Vec<[u8; 4]>,
}

impl Canvas {
    /// An empty one from picture pixel (`x0`, `y0`), `w` wide and `h` high.
    pub fn new(x0: i32, y0: i32, w: i32, h: i32) -> Canvas {
        let (w, h) = (w.max(0), h.max(0));
        Canvas {
            x0,
            y0,
            w,
            h,
            px: vec![[0; 4]; (w * h) as usize],
        }
    }

    /// An empty one as big as the picture.
    pub fn screen() -> Canvas {
        Canvas::new(0, 0, SCREEN.0, SCREEN.1)
    }

    /// An empty one round the box from `a` to `b` (both included), grown by `m`.
    pub fn round(a: Pt, b: Pt, m: i32) -> Canvas {
        Canvas::new(a.0 - m, a.1 - m, b.0 - a.0 + 2 * m + 1, b.1 - a.1 + 2 * m + 1)
    }

    #[inline]
    fn at(&self, x: i32, y: i32) -> Option<usize> {
        let (i, j) = (x - self.x0, y - self.y0);
        (i >= 0 && j >= 0 && i < self.w && j < self.h).then(|| (j * self.w + i) as usize)
    }

    /// Whether the pixel lies in the window.
    pub fn holds(&self, x: i32, y: i32) -> bool {
        self.at(x, y).is_some()
    }

    /// A pixel's colour, if something is on it.
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        self.at(x, y)
            .map(|i| self.px[i])
            .filter(|p| p[3] > 0)
            .map(|p| [p[0], p[1], p[2]])
    }

    /// How much is on a pixel: 0 nothing, 255 solid.
    pub fn amount(&self, x: i32, y: i32) -> u8 {
        self.at(x, y).map_or(0, |i| self.px[i][3])
    }

    /// Sets a pixel, solid.
    #[inline]
    pub fn px(&mut self, x: i32, y: i32, c: Rgb) {
        if let Some(i) = self.at(x, y) {
            self.px[i] = [c[0], c[1], c[2], 255];
        }
    }

    /// Lays `amount` (0 to 255) of a colour over a pixel.
    pub fn glaze(&mut self, x: i32, y: i32, c: Rgb, amount: u8) {
        if let Some(i) = self.at(x, y) {
            self.px[i] = over(self.px[i], c, amount);
        }
    }

    /// Empties a pixel.
    pub fn clear(&mut self, x: i32, y: i32) {
        if let Some(i) = self.at(x, y) {
            self.px[i] = [0; 4];
        }
    }

    /// Darkens a pixel: its colour times `num` / `den`. An empty one becomes see-through black.
    pub fn dim(&mut self, x: i32, y: i32, num: u32, den: u32) {
        if let Some(i) = self.at(x, y) {
            let p = &mut self.px[i];
            if p[3] == 255 {
                for v in &mut p[..3] {
                    *v = (u32::from(*v) * num / den) as u8;
                }
            } else {
                *p = over(*p, [0; 3], (255 - 255 * num / den) as u8);
            }
        }
    }

    /// Lays `num` / `den` of a colour over a pixel.
    pub fn mix(&mut self, x: i32, y: i32, c: Rgb, num: u32, den: u32) {
        if let Some(i) = self.at(x, y) {
            let p = &mut self.px[i];
            if p[3] == 255 {
                for (v, s) in p.iter_mut().zip(c) {
                    *v = ((u32::from(*v) * (den - num) + u32::from(s) * num) / den) as u8;
                }
            } else {
                *p = over(*p, c, (255 * num / den) as u8);
            }
        }
    }

    /// A box, both corners included.
    pub fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Rgb) {
        for y in y0.max(self.y0)..=y1.min(self.y0 + self.h - 1) {
            self.span(y, x0, x1, c);
        }
    }

    /// The pixels `xa` to `xb` of row `y`.
    fn span(&mut self, y: i32, xa: i32, xb: i32, c: Rgb) {
        let (xa, xb) = (xa.max(self.x0), xb.min(self.x0 + self.w - 1));
        if y >= self.y0 && y < self.y0 + self.h && xa <= xb {
            let row = (y - self.y0) * self.w - self.x0;
            self.px[(row + xa) as usize..=(row + xb) as usize].fill([c[0], c[1], c[2], 255]);
        }
    }

    /// A straight line `w` pixels thick (a stamp of `w` x `w`, its middle on the line).
    pub fn line(&mut self, a: Pt, b: Pt, c: Rgb, w: i32) {
        let o = w / 2;
        walk(a, b, |x, y| {
            if w == 1 {
                self.px(x, y, c);
            } else {
                self.rect(x - o, y - o, x - o + w - 1, y - o + w - 1, c);
            }
        });
    }

    /// Lines from point to point.
    pub fn path(&mut self, p: &[Pt], c: Rgb, w: i32) {
        for s in p.windows(2) {
            self.line(s[0], s[1], c, w);
        }
    }

    /// A filled polygon.
    pub fn poly(&mut self, p: &[Pt], c: Rgb) {
        self.poly_at(p, 0, 0, c);
    }

    fn poly_at(&mut self, p: &[Pt], dx: i32, dy: i32, c: Rgb) {
        spans(p, |y, xa, xb| self.span(y + dy, xa + dx, xb + dx, c));
        edges(p, |x, y| self.px(x + dx, y + dy, c));
    }

    /// A filled polygon with an outline of one pixel all round.
    pub fn mass(&mut self, p: &[Pt], c: Rgb, outline: Rgb) {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            self.poly_at(p, dx, dy, outline);
        }
        self.poly_at(p, 0, 0, c);
    }

    /// A disc of radius `r`.
    pub fn disc(&mut self, x: i32, y: i32, r: i32, c: Rgb) {
        self.oval(x, y, r, 100, c);
    }

    /// A disc whose height is `flat` percent of its width.
    pub fn oval(&mut self, x: i32, y: i32, r: i32, flat: i32, c: Rgb) {
        let most = f64::from(r * r) + 0.4;
        for j in -r - 1..=r + 1 {
            let v = f64::from(j * 100) / f64::from(flat);
            self.bow(x, y + j, r + 1, |i| f64::from(i * i) + v * v <= most, c);
        }
    }

    /// A fuller disc for leaves and clouds: no single pixel sticks out on its four sides.
    pub fn puff(&mut self, x: i32, y: i32, r: i32, c: Rgb) {
        for j in -r..=r {
            self.bow(x, y + j, r, |i| i * i + j * j <= r * r + r, c);
        }
    }

    /// The widest run of row `y` round `x`, at most `r` to either side, that `inside` allows.
    fn bow(&mut self, x: i32, y: i32, r: i32, inside: impl Fn(i32) -> bool, c: Rgb) {
        if let Some(i) = (0..=r).rev().find(|&i| inside(i)) {
            self.span(y, x - i, x + i, c);
        }
    }

    /// Lays another canvas over this one.
    pub fn stamp(&mut self, o: &Canvas) {
        self.stamp_at(o, 0, 0);
    }

    /// Lays another canvas over this one, moved by (`dx`, `dy`).
    pub fn stamp_at(&mut self, o: &Canvas, dx: i32, dy: i32) {
        o.each(|x, y, c, amount| self.glaze(x + dx, y + dy, c, amount));
    }

    /// Every drawn pixel's colour, changed by `f` (its place and its colour).
    pub fn recolour(&mut self, f: impl Fn(i32, i32, Rgb) -> Rgb) {
        let (x0, y0, w) = (self.x0, self.y0, self.w);
        for (i, p) in self.px.iter_mut().enumerate().filter(|(_, p)| p[3] > 0) {
            let c = f(x0 + i as i32 % w, y0 + i as i32 / w, [p[0], p[1], p[2]]);
            p[..3].copy_from_slice(&c);
        }
    }

    /// Many puffs (place and radius) that run together into one cloud, the later ones in front; three colours: the rim, the smoke,
    /// where the light falls on it.
    pub fn billow(&mut self, puffs: &[(i32, i32, i32)], hues: [Rgb; 3]) {
        for &(x, y, r) in puffs.iter().filter(|p| p.2 > 0) {
            self.puff(x, y, r, hues[0]);
        }
        for &(x, y, r) in puffs.iter().filter(|p| p.2 > 2) {
            self.puff(x, y, r - 1, hues[0]);
            self.puff(x - 1, y - 1, r - 2, hues[1]);
            if r > 6 {
                self.puff(x - r / 4 - 1, y - r / 4 - 1, r / 2, hues[2]);
            }
        }
    }

    /// Makes everything drawn see-through: `f` says how much there is of each colour (0 to 255).
    pub fn thin(&mut self, f: impl Fn(Rgb) -> u8) {
        for p in self.px.iter_mut().filter(|p| p[3] > 0) {
            p[3] = f([p[0], p[1], p[2]]);
        }
    }

    /// Leaves `num` / `den` of everything drawn.
    pub fn fade(&mut self, num: u32, den: u32) {
        for p in &mut self.px {
            p[3] = (u32::from(p[3]) * num / den) as u8;
        }
    }

    /// Puts an outline of one pixel round everything drawn so far.
    pub fn outline(&mut self, c: Rgb) {
        let was = self.clone();
        for y in self.y0..self.y0 + self.h {
            for x in self.x0..self.x0 + self.w {
                let beside = || {
                    [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .any(|(i, j)| was.amount(x + i, y + j) > 0)
                };
                if was.amount(x, y) == 0 && beside() {
                    self.px(x, y, c);
                }
            }
        }
    }

    /// Empties every drawn pixel for which `f` (its place and its colour) says so.
    pub fn clear_where(&mut self, f: impl Fn(i32, i32, Rgb) -> bool) {
        let (x0, y0, w) = (self.x0, self.y0, self.w);
        for (i, p) in self.px.iter_mut().enumerate().filter(|(_, p)| p[3] > 0) {
            if f(x0 + i as i32 % w, y0 + i as i32 / w, [p[0], p[1], p[2]]) {
                *p = [0; 4];
            }
        }
    }

    /// Each drawn pixel: its place, its colour, how much of it there is.
    pub fn each(&self, mut f: impl FnMut(i32, i32, Rgb, u8)) {
        for (j, row) in self.px.chunks_exact(self.w.max(1) as usize).enumerate() {
            for (i, p) in row.iter().enumerate().filter(|(_, p)| p[3] > 0) {
                f(self.x0 + i as i32, self.y0 + j as i32, [p[0], p[1], p[2]], p[3]);
            }
        }
    }

    /// The smallest box round everything drawn: left, top, right, bottom, all included.
    pub fn bounds(&self) -> Option<(i32, i32, i32, i32)> {
        let mut b: Option<(i32, i32, i32, i32)> = None;
        self.each(|x, y, _, _| {
            b = Some(b.map_or((x, y, x, y), |b| (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y))));
        });
        b
    }

    /// Lays it on a picture `w` wide of three bytes a pixel, row by row from the top left.
    pub fn lay(&self, data: &mut [u8], w: usize) {
        self.each(|x, y, c, amount| {
            if x >= 0 && y >= 0 && (x as usize) < w {
                let i = (y as usize * w + x as usize) * 3;
                let a = u32::from(amount);
                for (v, s) in data.iter_mut().skip(i).take(3).zip(c) {
                    *v = ((u32::from(*v) * (255 - a) + u32::from(s) * a + 127) / 255) as u8;
                }
            }
        });
    }

    /// Lays it, `a` of it (0 to 1), on a picture `w` wide of three samples a pixel (0 to 255), row by row from the top left.
    pub fn lay_on(&self, data: &mut [f32], w: usize, a: f64) {
        self.each(|x, y, c, amount| {
            if x >= 0 && y >= 0 && (x as usize) < w {
                let i = (y as usize * w + x as usize) * 3;
                let a = a * f64::from(amount) / 255.0;
                for (v, s) in data.iter_mut().skip(i).take(3).zip(c) {
                    *v = (f64::from(*v) * (1.0 - a) + f64::from(s) * a) as f32;
                }
            }
        });
    }
}

/// `amount` of the colour `c` over the pixel `p`.
#[inline]
fn over(p: [u8; 4], c: Rgb, amount: u8) -> [u8; 4] {
    if amount == 255 || p[3] == 0 {
        return [c[0], c[1], c[2], amount];
    }
    if amount == 0 {
        return p;
    }
    // what is left of the pixel, and the whole, in 255ths of 255
    let new = u32::from(amount) * 255;
    let old = u32::from(p[3]) * (255 - u32::from(amount));
    let all = new + old;
    let one = |i: usize| ((u32::from(c[i]) * new + u32::from(p[i]) * old + all / 2) / all) as u8;
    [one(0), one(1), one(2), ((all + 127) / 255) as u8]
}

/// Bresenham's line from `a` to `b`.
fn walk(a: Pt, b: Pt, mut f: impl FnMut(i32, i32)) {
    let ((mut x, mut y), (dx, dy)) = (a, ((b.0 - a.0).abs(), -(b.1 - a.1).abs()));
    let (sx, sy) = (if a.0 < b.0 { 1 } else { -1 }, if a.1 < b.1 { 1 } else { -1 });
    let mut e = dx + dy;
    loop {
        f(x, y);
        if (x, y) == b {
            return;
        }
        let e2 = 2 * e;
        if e2 >= dy {
            e += dy;
            x += sx;
        }
        if e2 <= dx {
            e += dx;
            y += sy;
        }
    }
}

/// The edge pixels of the polygon `p`.
fn edges(p: &[Pt], mut f: impl FnMut(i32, i32)) {
    for (i, a) in p.iter().enumerate() {
        walk(*a, p[(i + 1) % p.len()], &mut f);
    }
}

/// The rows of the polygon `p` (even-odd): y, first and last x.
fn spans(p: &[Pt], mut f: impl FnMut(i32, i32, i32)) {
    let (Some(ya), Some(yb)) = (p.iter().map(|q| q.1).min(), p.iter().map(|q| q.1).max()) else {
        return;
    };
    let mut cuts: Vec<f64> = Vec::with_capacity(p.len());
    for y in ya..=yb {
        cuts.clear();
        for (i, a) in p.iter().enumerate() {
            let b = p[(i + 1) % p.len()];
            if (a.1 <= y) != (b.1 <= y) {
                cuts.push(f64::from(a.0) + f64::from((y - a.1) * (b.0 - a.0)) / f64::from(b.1 - a.1));
            }
        }
        cuts.sort_by(f64::total_cmp);
        for c in cuts.as_chunks::<2>().0.iter() {
            f(y, c[0].ceil() as i32, c[1].floor() as i32);
        }
    }
}

/// Every pixel of the polygon `p`; the edge ones come twice.
pub(super) fn poly_cells(p: &[Pt], mut f: impl FnMut(i32, i32)) {
    spans(p, |y, xa, xb| (xa..=xb).for_each(|x| f(x, y)));
    edges(p, f);
}

/// `i` / `n` of the way from `a` to `b` (rounded down, as whole numbers are).
pub(super) fn blend(a: Rgb, b: Rgb, i: i32, n: i32) -> Rgb {
    std::array::from_fn(|k| (i32::from(a[k]) + ((i32::from(b[k]) - i32::from(a[k])) * i).div_euclid(n)) as u8)
}

/// To the nearest whole number, a half to the even one.
#[inline]
pub(super) fn whole(v: f64) -> i32 {
    v.round_ties_even() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_polygon_fills_its_middle_and_its_edge() {
        let mut c = Canvas::new(0, 0, 20, 20);
        c.mass(&[(4, 4), (12, 4), (12, 10), (4, 10)], WHITE, K);
        assert_eq!(c.get(8, 7), Some(WHITE));
        assert_eq!(
            (c.get(12, 10), c.get(13, 7), c.get(14, 7)),
            (Some(WHITE), Some(K), None)
        );
        assert_eq!(c.bounds(), Some((3, 3, 13, 11)));
    }

    #[test]
    fn shade_on_nothing_is_see_through_and_grows_darker() {
        let mut c = Canvas::new(0, 0, 4, 4);
        c.dim(1, 1, 58, 100);
        let once = c.amount(1, 1);
        c.dim(1, 1, 58, 100);
        assert!(once > 90 && once < 120 && c.amount(1, 1) > once);
        let mut floor = vec![200.0f32; 4 * 4 * 3];
        c.lay_on(&mut floor, 4, 1.0);
        assert!(floor[15] < 80.0 && floor[0] == 200.0);
    }
}
