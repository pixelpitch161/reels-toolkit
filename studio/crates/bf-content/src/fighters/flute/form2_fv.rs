//! TRY-OUTS (never merged as they are): six pixel-art / low-poly looks for the Flute's standard attack (the
//! charmed cobras in their baskets), picked with the environment switch `BF_FLUTE_LK=FV1` .. `FV6` when a fight
//! is drawn. Unset, the Flute looks as merged. Looks only: the fight, its events and its sound do not change.
//!
//! Shared by all six: a new low-poly basket (flat-shaded weave, a dark mouth, a bright rim), the thrown basket
//! drawn as a basket tumbling in steps (no ghost copies), hard-edged shadows on the floor, no soft lane light,
//! square dust, and two fang marks left on the enemy.
//!
//! - FV1 Comic-book cobra: three flat tones and a thick outline, bold chevron bands, the spectacle mark on its
//!   hood, 12 drawings a second; a red dashed arrow on the floor, speed lines and a comic burst on the bite.
//! - FV2 Low-poly cobra: a body of flat-shaded facets with hard corners, a hood fanned out of triangles, a
//!   diamond head; chevrons on the floor; the lunge sheds triangle shards.
//! - FV3 8-bit cobra: drawn in big square pixels from four colours, 8 drawings a second, after-images on the
//!   lunge; blinking tiles on the floor.
//! - FV4 Block cobra: built of little cubes on the ring's grid; floor tiles light up one by one; cube debris.
//! - FV5 Paper cobra: folded like an accordion, blue on one side and white on the other, a pleated hood; a
//!   dotted fold line on the floor; paper confetti.
//! - FV6 Shadow cobra: a dark silhouette with a cold rim light and glowing eyes; its shadow slides out along
//!   the floor first; a white slash on the bite.

#![allow(clippy::too_many_arguments, clippy::needless_range_loop, clippy::type_complexity)]

use std::sync::OnceLock;

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{DrawnBall, FrameCtx, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{to_ring, to_world};

use super::form2::{P2, W2, fl, lerp, on_ball, recent};
use super::snake::{Kind, Snake};
use super::{BASKET_H, BASKET_R, FluteLook, WICKER, WICKER_DK, WICKER_HI};

/// Which look: 0 the merged one, 1 to 6 the try-outs.
pub(super) fn style() -> u8 {
    static S: OnceLock<u8> = OnceLock::new();
    *S.get_or_init(|| {
        std::env::var("BF_FLUTE_LK")
            .ok()
            .and_then(|v| v.trim().trim_start_matches("FV").parse::<u8>().ok())
            .filter(|n| (1..=6).contains(n))
            .unwrap_or(0)
    })
}

pub(super) fn on() -> bool {
    style() > 0
}

/// The snakes' own clock: some looks change in steps, like hand-drawn frames.
pub(super) fn step_t(t: f64) -> f64 {
    let fps = match style() {
        3 => 8.0,
        1 | 4 | 5 => 12.0,
        _ => return t,
    };
    (t * fps).floor() / fps
}

// ---- colours
const INK: V3 = [16.0, 10.0, 28.0];
const MOUTH: V3 = [230.0, 48.0, 78.0];
const FANG: V3 = [255.0, 252.0, 240.0];
const WHITE: V3 = [255.0, 252.0, 244.0];
const RED: V3 = [240.0, 56.0, 60.0];
const RED_DK: V3 = [130.0, 20.0, 40.0];
const BELLY: V3 = [240.0, 232.0, 210.0];
const SHADE: V3 = [24.0, 14.0, 40.0];
const MOUTH_DK: V3 = [24.0, 16.0, 30.0];
const PAPER: V3 = [246.0, 243.0, 232.0];
const PAPER_DK: V3 = [206.0, 200.0, 192.0];
const NIGHT: V3 = [22.0, 16.0, 42.0];
const RIM: V3 = [150.0, 200.0, 255.0];
const YELLOW: V3 = [255.0, 230.0, 90.0];

fn mix(a: V3, b: V3, k: f64) -> V3 {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

fn mul(a: V3, k: f64) -> V3 {
    a.map(|v| (v * k).min(255.0))
}

/// A snake's few flat tones, from its kind (the cobras' steel blue, the king's steel and gold).
#[derive(Clone, Copy)]
struct Pal {
    hi: V3,
    mid: V3,
    dk: V3,
    band: V3,
    band_dk: V3,
    eye: V3,
}

fn pal(k: &Kind, glow: f64) -> Pal {
    let lit = |c: V3| c.map(|v| (v * (1.0 + 0.25 * glow) + 24.0 * glow).min(255.0));
    let king = k.rim.is_some();
    let mid = if king { k.dorsal } else { [150.0, 170.0, 226.0] };
    Pal {
        hi: lit(mix(mid, [255.0, 255.0, 255.0], 0.6)),
        mid: lit(mid),
        dk: lit(mix(mid, [40.0, 40.0, 100.0], 0.55)),
        band: lit(if king { k.band } else { [52.0, 56.0, 112.0] }),
        band_dk: lit(if king { mul(k.band, 0.7) } else { [34.0, 34.0, 78.0] }),
        eye: if glow > 0.3 { [255.0, 70.0, 80.0] } else { k.eye },
    }
}

// ---- screen geometry of a posed snake

fn quad(a: P2, c: P2, wa: f64, wc: f64) -> [P2; 4] {
    let (dx, dy) = (c.0 - a.0, c.1 - a.1);
    let l = dmath::hypot(dx, dy).max(1e-6);
    let (nx, ny) = (-dy / l, dx / l);
    [
        (a.0 + nx * wa, a.1 + ny * wa),
        (c.0 + nx * wc, c.1 + ny * wc),
        (c.0 - nx * wc, c.1 - ny * wc),
        (a.0 - nx * wa, a.1 - ny * wa),
    ]
}

fn stroke(fr: &mut Frame, a: P2, c: P2, w: f64, col: V3, z: f64) {
    fr.screen_poly(&quad(a, c, w, w), col, Some(z));
}

fn add(a: P2, b: P2, k: f64) -> P2 {
    (a.0 + b.0 * k, a.1 + b.1 * k)
}

fn unit(a: P2, b: P2) -> P2 {
    let l = dmath::hypot(b.0 - a.0, b.1 - a.1).max(1e-6);
    ((b.0 - a.0) / l, (b.1 - a.1) / l)
}

/// How lit a screen direction is: the light comes from the top left. 1 lit, -1 in shadow.
fn lit_k(n: P2) -> f64 {
    let l = dmath::hypot(n.0, n.1).max(1e-6);
    (n.0 * -0.45 + n.1 * -0.89) / l
}

fn grown(pts: &[P2], by: f64) -> Vec<P2> {
    let m = pts.len() as f64;
    let c = pts.iter().fold((0.0, 0.0), |s, q| (s.0 + q.0 / m, s.1 + q.1 / m));
    pts.iter()
        .map(|q| {
            let d = dmath::hypot(q.0 - c.0, q.1 - c.1).max(1e-6);
            (q.0 + (q.0 - c.0) / d * by, q.1 + (q.1 - c.1) / d * by)
        })
        .collect()
}

fn in_poly(pts: &[P2], q: P2) -> bool {
    let mut inside = false;
    let n = pts.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (pts[i], pts[j]);
        if (a.1 > q.1) != (b.1 > q.1) && q.0 < (b.0 - a.0) * (q.1 - a.1) / (b.1 - a.1 + 1e-12) + a.0 {
            inside = !inside;
        }
        j = i;
    }
    inside
}

struct Geo {
    sp: Vec<P2>,
    hw: Vec<f64>,
    dz: Vec<f64>,
    ppu: Vec<f64>,
    /// Body length from the tail, in ring units, at each point.
    run: Vec<f64>,
    total: f64,
    n: usize,
    neck: usize,
    /// Whether the hood's pale front faces the camera, and whether the hood is open wide enough to draw.
    front: bool,
    wide: bool,
    hood: f64,
    // the head
    hs: P2,
    hx: f64,
    hy: f64,
    cx: f64,
    cy: f64,
    l: f64,
    w: f64,
    open: f64,
    lift: f64,
    jaw: f64,
    tongue: bool,
    size: f64,
}

impl Geo {
    fn zseg(&self, j: usize) -> f64 {
        (self.dz[j.min(self.n - 1)] + self.dz[(j + 1).min(self.n - 1)]) / 2.0
    }

    fn zhead(&self) -> f64 {
        self.zseg(self.n - 2) - 0.01
    }

    /// The vertex normal at `j` on the screen.
    fn nrm(&self, j: usize) -> P2 {
        let (a, c) = (self.sp[j.saturating_sub(1)], self.sp[(j + 1).min(self.n - 1)]);
        let l = dmath::hypot(c.0 - a.0, c.1 - a.1).max(1e-6);
        (-(c.1 - a.1) / l, (c.0 - a.0) / l)
    }

    /// The hood's extra half-width at `j`, in pixels.
    fn hood_px(&self, j: usize) -> f64 {
        if j < self.neck {
            return 0.0;
        }
        let span = (self.n - 1 - self.neck) as f64;
        let vn = (j - self.neck) as f64 / span.max(1.0);
        self.hood * self.ppu[j] * dmath::pow(dmath::sin(PI * dmath::pow(vn, 1.5)).max(0.0), 0.6)
    }

    fn hood_poly(&self, extra: f64, inset: f64) -> Vec<P2> {
        let mut left = Vec::new();
        let mut right = Vec::new();
        for j in self.neck..self.n {
            let nn = self.nrm(j);
            let w = ((self.hw[j] + self.hood_px(j)) * inset + extra).max(0.5);
            left.push(add(self.sp[j], nn, w));
            right.push(add(self.sp[j], nn, -w));
        }
        right.reverse();
        left.extend(right);
        left
    }

    /// A point `a` head-lengths along and `c` half-widths across the head, turned about the hinge.
    fn place(&self, a: f64, c: f64, turn: f64) -> P2 {
        let (ca, sa) = (dmath::cos(turn), dmath::sin(turn));
        let (x, y) = (a * self.l, c * self.w);
        let (xr, yr) = (x * ca - y * sa, x * sa + y * ca);
        (
            self.hs.0 + self.hx * xr + self.cx * yr,
            self.hs.1 + self.hy * xr + self.cy * yr,
        )
    }

    fn skull(&self) -> Vec<P2> {
        [
            (-0.2, 0.7),
            (0.2, 1.05),
            (0.62, 0.8),
            (1.0, 0.28),
            (1.0, -0.28),
            (0.62, -0.8),
            (0.2, -1.05),
            (-0.2, -0.7),
        ]
        .iter()
        .map(|q| self.place(q.0, q.1, self.lift))
        .collect()
    }

    fn lower(&self) -> Vec<P2> {
        [(-0.1, 0.1), (0.3, 0.75), (0.92, 0.3), (0.92, -0.1), (0.2, -0.3)]
            .iter()
            .map(|q| self.place(q.0, q.1, self.open))
            .collect()
    }

    /// Point, unit normal and half-width at body length `r` from the tail.
    fn at_run(&self, r: f64) -> (P2, P2, f64, usize) {
        let mut j = 0;
        while j + 2 < self.n && self.run[j + 1] < r {
            j += 1;
        }
        let seg = (self.run[j + 1] - self.run[j]).max(1e-9);
        let u = ((r - self.run[j]) / seg).clamp(0.0, 1.0);
        let (a, c) = (self.sp[j], self.sp[j + 1]);
        let p = (a.0 + (c.0 - a.0) * u, a.1 + (c.1 - a.1) * u);
        let l = dmath::hypot(c.0 - a.0, c.1 - a.1).max(1e-6);
        let nn = (-(c.1 - a.1) / l, (c.0 - a.0) / l);
        (p, nn, self.hw[j] + (self.hw[j + 1] - self.hw[j]) * u, j)
    }

    fn eyes(&self) -> [P2; 2] {
        [self.place(0.42, 0.62, self.lift), self.place(0.42, -0.62, self.lift)]
    }
}

fn geo(cam: &Cam, s: &Snake) -> Option<Geo> {
    let n = s.pts.len();
    if n < 4 || s.size < 0.12 {
        return None;
    }
    let sp = cam.wp(&s.pts);
    let dz = cam.depth(&s.pts);
    if dz.iter().any(|z| *z < cam.near) {
        return None;
    }
    let ppu: Vec<f64> = dz.iter().map(|z| cam.f / z.max(1e-3)).collect();
    let hw: Vec<f64> = (0..n).map(|j| (s.hw[j] * ppu[j]).max(1.1)).collect();
    let mut run = vec![0.0; n];
    for j in 1..n {
        let (a, c) = (s.pts[j - 1], s.pts[j]);
        let d = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        run[j] = run[j - 1] + (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    }
    let total = run[n - 1].max(1e-6);
    let to_eye = [cam.pos[0] - s.head[0], cam.pos[1] - s.head[1], cam.pos[2] - s.head[2]];
    let fw = {
        let a = to_world(s.face[0], s.face[1], 0.0);
        let o = to_world(0.0, 0.0, 0.0);
        [a[0] - o[0], a[1] - o[1], a[2] - o[2]]
    };
    let front = fw[0] * to_eye[0] + fw[1] * to_eye[1] + fw[2] * to_eye[2] > 0.0;
    let hs = sp[n - 1];
    let tip = cam.wp(&[s.tip])[0];
    let (mut hx, mut hy) = (tip.0 - hs.0, tip.1 - hs.1);
    let hl = dmath::hypot(hx, hy);
    if hl < 1.0 {
        (hx, hy) = (0.0, 1.0);
    } else {
        (hx, hy) = (hx / hl, hy / hl);
    }
    let p1 = ppu[n - 1];
    let (mut cx, mut cy) = (-hy, hx);
    if cy < 0.0 {
        (cx, cy) = (-cx, -cy);
    }
    let open = s.jaw * 0.62;
    Some(Geo {
        neck: s.neck.clamp(2, n - 2),
        wide: s.hood * ppu[n - 1] > 1.6,
        hood: s.hood,
        sp,
        hw,
        dz,
        ppu,
        run,
        total,
        n,
        front,
        hs,
        hx,
        hy,
        cx,
        cy,
        l: (0.27 * s.size * p1).max(5.0),
        w: (0.125 * s.size * p1).max(2.6),
        open,
        lift: -open * 0.35,
        jaw: s.jaw,
        tongue: s.tongue,
        size: s.size,
    })
}

/// The smear behind a lunging head, on the screen (oldest first), when there is one.
fn smear(cam: &Cam, s: &Snake, g: &Geo) -> Option<Vec<P2>> {
    if s.smear.is_empty() {
        return None;
    }
    let pts = cam.wp(&s.smear);
    let far = pts[0];
    (dmath::hypot(g.hs.0 - far.0, g.hs.1 - far.1) > 3.0).then_some(pts)
}

/// Paints a posed snake in the try-out look. A snake in its basket shows only what rises out of the basket's
/// mouth: the loops lying round the mouth made a tangle at this size.
pub(super) fn snake(fr: &mut Frame, cam: &Cam, k: &Kind, s: &Snake, glow: f64, in_basket: bool) {
    let low = (13.0 * k.coils) as usize;
    let trimmed;
    let s = if in_basket && s.pts.len() > low + 4 && s.neck > low + 2 {
        let from = low - 1;
        let mut t = s.clone();
        t.pts = s.pts[from..].to_vec();
        t.hw = s.hw[from..].to_vec();
        t.neck = s.neck - from;
        trimmed = t;
        &trimmed
    } else {
        s
    };
    let Some(g) = geo(cam, s) else { return };
    let pl = pal(k, glow);
    match style() {
        1 => comic(fr, cam, s, &g, &pl),
        2 => facets(fr, cam, s, &g, &pl),
        3 => eight_bit(fr, cam, s, &g, &pl),
        4 => blocks(fr, cam, s, &g, &pl),
        5 => paper(fr, cam, s, &g, &pl),
        _ => shadow(fr, cam, s, &g, &pl),
    }
}

// ================= FV1 comic-book

fn ink_body(fr: &mut Frame, g: &Geo, j0: usize, j1: usize, by: f64) {
    for j in j0..j1.min(g.n - 1) {
        fr.screen_poly(
            &quad(g.sp[j], g.sp[j + 1], g.hw[j] + by, g.hw[j + 1] + by),
            INK,
            Some(g.zseg(j)),
        );
        fr.disc(g.sp[j + 1], g.hw[j + 1] + by, INK, 8, 0.4, Some(g.zseg(j)));
    }
}

/// The body from `j0` to `j1` in three flat tones: a lit stripe, the body, a dark underside. The light comes from
/// the top left, so each point's lit side is the side of it that faces there.
fn cel_body(fr: &mut Frame, g: &Geo, j0: usize, j1: usize, pl: &Pal, part: f64) {
    let lit_n = |j: usize| -> P2 {
        let nn = g.nrm(j);
        if lit_k(nn) >= 0.0 { nn } else { (-nn.0, -nn.1) }
    };
    for j in j0..j1.min(g.n - 1) {
        let z = Some(g.zseg(j));
        let (a, c) = (g.sp[j], g.sp[j + 1]);
        let (wa, wc) = (g.hw[j] * part, g.hw[j + 1] * part);
        fr.screen_poly(&quad(a, c, wa, wc), pl.mid, z);
        fr.disc(c, wc, pl.mid, 8, 0.4, z);
        let (la, lc) = (lit_n(j), lit_n(j + 1));
        if la.0 * lc.0 + la.1 * lc.1 < 0.2 {
            continue;
        }
        // the dark underside
        fr.screen_poly(
            &[
                add(a, la, -wa * 0.35),
                add(c, lc, -wc * 0.35),
                add(c, lc, -wc),
                add(a, la, -wa),
            ],
            pl.dk,
            z,
        );
        // the lit stripe
        if wa > 2.0 {
            fr.screen_poly(
                &[
                    add(a, la, wa * 0.2),
                    add(c, lc, wc * 0.2),
                    add(c, lc, wc * 0.68),
                    add(a, la, wa * 0.68),
                ],
                pl.hi,
                z,
            );
        }
    }
}

/// Clean dark bands straight across the body, every so much of it, from body length `lo` to `hi`.
fn bands(fr: &mut Frame, g: &Geo, pl: &Pal, lo: f64, hi: f64, every: f64, part: f64) {
    let th = every * 0.34;
    let mut r = g.total - every * 0.75;
    while r - th > lo {
        if r < hi {
            let (p0, n0, w0, j) = g.at_run(r - th);
            let (p1, n1, w1, _) = g.at_run(r);
            let (w0, w1) = (w0 * part, w1 * part);
            fr.screen_poly(
                &[add(p0, n0, w0), add(p1, n1, w1), add(p1, n1, -w1), add(p0, n0, -w0)],
                pl.band,
                Some(g.zseg(j)),
            );
        }
        r -= every;
    }
}

fn comic(fr: &mut Frame, cam: &Cam, s: &Snake, g: &Geo, pl: &Pal) {
    let every = 0.2 * g.size.max(0.3);
    // speed lines behind a lunging head
    if let Some(sm) = smear(cam, s, g) {
        let far = sm[0];
        let u = unit(far, g.hs);
        let nn = (-u.1, u.0);
        for (k, off) in [-1.0, 0.0, 1.0].into_iter().enumerate() {
            let back = if k == 1 { 1.0 } else { 0.75 };
            let a = add(add(far, nn, off * g.w * 1.3), u, (1.0 - back) * 20.0);
            let c = add(add(g.hs, nn, off * g.w * 1.3), u, -g.l * 0.6);
            stroke(fr, a, c, 1.4, INK, g.zhead());
            stroke(fr, a, c, 0.6, WHITE, g.zhead());
        }
    }
    let neck = g.neck;
    fr.disc(g.sp[0], g.hw[0] + 2.0, INK, 8, 0.4, Some(g.zseg(0)));
    ink_body(fr, g, 0, neck + 1, 2.0);
    cel_body(fr, g, 0, neck + 1, pl, 1.0);
    bands(fr, g, pl, g.run[1], g.run[neck + 1], every, 1.0);
    if g.wide {
        let zh = Some(g.zseg(neck.min(g.n - 2)));
        fr.screen_poly(&g.hood_poly(2.0, 1.0), INK, zh);
        fr.screen_poly(&g.hood_poly(0.0, 1.0), pl.dk, zh);
        fr.screen_poly(&g.hood_poly(-1.6, 1.0), pl.mid, zh);
        if g.front {
            // its pale throat runs up the middle, with two dark bars across
            for j in neck..g.n - 1 {
                let z = Some(g.zseg(j));
                fr.screen_poly(
                    &quad(g.sp[j], g.sp[j + 1], g.hw[j] * 0.95, g.hw[j + 1] * 0.95),
                    BELLY,
                    z,
                );
            }
            for f in [0.35, 0.6] {
                let r = g.run[neck] + (g.total - g.run[neck]) * f;
                let (p, nn, w, j) = g.at_run(r);
                let tng = (nn.1, -nn.0);
                fr.screen_poly(
                    &quad(add(p, tng, -1.0), add(p, tng, 1.0), w * 1.1, w * 1.1),
                    pl.band,
                    Some(g.zseg(j)),
                );
            }
        } else {
            // its back: a darker rim, the neck running up the middle
            cel_body(fr, g, neck, g.n - 1, pl, 0.6);
            bands(fr, g, pl, g.run[neck], g.total, every, 0.6);
        }
    } else {
        ink_body(fr, g, neck, g.n - 1, 2.0);
        cel_body(fr, g, neck, g.n - 1, pl, 1.0);
        bands(fr, g, pl, g.run[neck], g.total, every, 1.0);
    }
    comic_head(fr, g, pl);
}

fn comic_head(fr: &mut Frame, g: &Geo, pl: &Pal) {
    let z = g.zhead();
    if g.jaw > 0.08 {
        let lower = g.lower();
        fr.screen_poly(&grown(&lower, 1.8), INK, Some(z));
        fr.screen_poly(
            &[
                g.place(0.0, 0.0, 0.0),
                g.place(0.95, 0.0, -0.1),
                g.place(0.9, 0.1, g.open),
            ],
            MOUTH,
            Some(z),
        );
        fr.screen_poly(&lower, BELLY, Some(z));
        fr.screen_poly(
            &[
                g.place(0.05, 0.0, 0.0),
                g.place(0.9, -0.15, -0.05),
                g.place(0.85, 0.0, g.open * 0.9),
            ],
            MOUTH,
            Some(z),
        );
    }
    let skull = g.skull();
    fr.screen_poly(&grown(&skull, 1.9), INK, Some(z));
    fr.screen_poly(&skull, pl.mid, Some(z));
    // the lit top of the head, and a dark brow
    let cap: Vec<P2> = [(-0.15, 0.5), (0.2, 0.75), (0.6, 0.55), (0.85, 0.2), (0.2, 0.1)]
        .iter()
        .map(|q| g.place(q.0, -q.1, g.lift))
        .collect();
    let lit_side = lit_k((-g.cx, -g.cy)) > 0.0;
    let cap: Vec<P2> = if lit_side {
        cap
    } else {
        [(-0.15, 0.5), (0.2, 0.75), (0.6, 0.55), (0.85, 0.2), (0.2, 0.1)]
            .iter()
            .map(|q| g.place(q.0, q.1, g.lift))
            .collect()
    };
    fr.screen_poly(&cap, pl.hi, Some(z));
    if g.jaw > 0.3 {
        for c in [0.55, -0.05] {
            let a = g.place(0.86, c, g.lift);
            stroke(
                fr,
                a,
                (a.0 + g.cx * g.l * 0.35 * g.jaw, a.1 + g.cy * g.l * 0.35 * g.jaw),
                0.8,
                FANG,
                z,
            );
        }
    }
    for q in g.eyes() {
        fr.disc(q, 2.0, INK, 6, 0.0, Some(z));
        fr.disc(q, 1.3, pl.eye, 6, 0.0, Some(z));
        fr.screen_poly(
            &[(q.0 - 1.0, q.1 - 1.0), (q.0, q.1 - 1.0), (q.0, q.1), (q.0 - 1.0, q.1)],
            WHITE,
            Some(z),
        );
    }
    tongue(fr, g, z);
}

fn tongue(fr: &mut Frame, g: &Geo, z: f64) {
    if !g.tongue {
        return;
    }
    let a = g.place(1.0, 0.0, 0.0);
    let m = (a.0 + g.hx * g.l * 0.45, a.1 + g.hy * g.l * 0.45);
    stroke(fr, a, m, 0.6, MOUTH, z);
    for sg in [-1.0, 1.0] {
        stroke(
            fr,
            m,
            (
                m.0 + g.hx * g.l * 0.25 + g.cx * g.w * 0.6 * sg,
                m.1 + g.hy * g.l * 0.25 + g.cy * g.w * 0.6 * sg,
            ),
            0.6,
            MOUTH,
            z,
        );
    }
}

// ================= FV2 low-poly facets

fn facets(fr: &mut Frame, _cam: &Cam, _s: &Snake, g: &Geo, pl: &Pal) {
    // a few hard corners: every few points of the body
    let stride = (g.n / 9).max(1);
    let mut idx: Vec<usize> = (0..g.n).step_by(stride).collect();
    if *idx.last().unwrap_or(&0) != g.n - 1 {
        idx.push(g.n - 1);
    }
    let m = idx.len();
    let sp: Vec<P2> = idx.iter().map(|&j| g.sp[j]).collect();
    let hw: Vec<f64> = idx.iter().map(|&j| g.hw[j]).collect();
    let nrm = |i: usize| -> P2 {
        let (a, c) = (sp[i.saturating_sub(1)], sp[(i + 1).min(m - 1)]);
        let u = unit(a, c);
        (-u.1, u.0)
    };
    let z = |i: usize| g.zseg(idx[i.min(m - 1)]);
    let neck_i = idx.iter().position(|&j| j >= g.neck).unwrap_or(m - 1);
    // the outline
    let mut left: Vec<P2> = Vec::new();
    let mut right: Vec<P2> = Vec::new();
    for i in 0..m {
        let nn = nrm(i);
        left.push(add(sp[i], nn, hw[i]));
        right.push(add(sp[i], nn, -hw[i]));
    }
    for i in 0..m - 1 {
        fr.screen_poly(
            &grown(&[left[i], left[i + 1], right[i + 1], right[i]], 1.6),
            INK,
            Some(z(i)),
        );
    }
    let paint_seg = |fr: &mut Frame, i: usize| {
        let band = (m - 1 - i) % 3 == 1;
        let (lt, sh) = if band { (pl.band, pl.band_dk) } else { (pl.hi, pl.dk) };
        let mid = if band { pl.band } else { pl.mid };
        let seg = unit(sp[i], sp[i + 1]);
        let sn = (-seg.1, seg.0);
        let (top, bot) = if lit_k(sn) > 0.0 { (lt, sh) } else { (sh, lt) };
        // a ridge down the back: two facets, the lit one paler
        fr.screen_poly(&[left[i], left[i + 1], sp[i + 1], sp[i]], top, Some(z(i)));
        fr.screen_poly(&[sp[i], sp[i + 1], right[i + 1], right[i]], bot, Some(z(i)));
        // a third facet across the joint, to show the corner
        let c = (sp[i + 1].0, sp[i + 1].1);
        fr.screen_poly(
            &[mix2(left[i + 1], c, 0.4), c, mix2(right[i + 1], c, 0.4)],
            mid,
            Some(z(i)),
        );
    };
    for i in 0..neck_i.min(m - 1) {
        paint_seg(fr, i);
    }
    if g.wide {
        // the hood: a fan of triangles, alternately lit and dark
        let zh = Some(g.zseg(g.neck.min(g.n - 2)));
        let hood: Vec<usize> = (g.neck..g.n).step_by(2.max(stride / 2)).chain([g.n - 1]).collect();
        let hl: Vec<P2> = hood
            .iter()
            .map(|&j| add(g.sp[j], g.nrm(j), g.hw[j] + g.hood_px(j)))
            .collect();
        let hr: Vec<P2> = hood
            .iter()
            .map(|&j| add(g.sp[j], g.nrm(j), -(g.hw[j] + g.hood_px(j))))
            .collect();
        let mut out = hl.clone();
        out.extend(hr.iter().rev());
        fr.screen_poly(&grown(&out, 1.8), INK, zh);
        let ctr = g.sp[(g.neck + (g.n - 1 - g.neck) * 2 / 3).min(g.n - 1)];
        let (face_lt, face_dk) = if g.front {
            (BELLY, mix(BELLY, pl.mid, 0.55))
        } else {
            (pl.hi, pl.dk)
        };
        for (side, pts) in [(0, &hl), (1, &hr)] {
            for i in 0..pts.len() - 1 {
                let lt = (i + side) % 2 == 0;
                fr.screen_poly(&[ctr, pts[i], pts[i + 1]], if lt { face_lt } else { face_dk }, zh);
            }
            fr.screen_poly(&[ctr, pts[0], g.sp[g.neck]], if g.front { face_dk } else { pl.mid }, zh);
        }
        if !g.front {
            // two dark facets for the hood's eye mark
            let j = (g.neck + (g.n - 1 - g.neck) / 2).min(g.n - 1);
            let off = g.hood_px(j) * 0.55;
            for sg in [-1.0, 1.0] {
                let q = add(g.sp[j], g.nrm(j), off * sg);
                let r = (g.hood_px(j) * 0.28).max(1.4);
                fr.screen_poly(
                    &[(q.0, q.1 - r), (q.0 + r, q.1), (q.0, q.1 + r), (q.0 - r, q.1)],
                    pl.band_dk,
                    zh,
                );
            }
        }
    }
    for i in neck_i.min(m - 1)..m - 1 {
        paint_seg(fr, i);
    }
    // the head: a diamond of four facets
    let zz = g.zhead();
    let (b, t, lft, rgt, c) = (
        g.place(-0.3, 0.0, g.lift),
        g.place(1.1, 0.0, g.lift),
        g.place(0.4, 1.15, g.lift),
        g.place(0.4, -1.15, g.lift),
        g.place(0.45, 0.0, g.lift),
    );
    if g.jaw > 0.08 {
        let jt = g.place(0.95, 0.2, g.open);
        fr.screen_poly(&grown(&[b, jt, rgt], 1.6), INK, Some(zz));
        fr.screen_poly(&[c, jt, t], MOUTH, Some(zz));
        fr.screen_poly(&[b, jt, g.place(0.4, 0.9, g.open)], BELLY, Some(zz));
    }
    fr.screen_poly(&grown(&[b, lft, t, rgt], 1.8), INK, Some(zz));
    for (a, q) in [(b, lft), (lft, t), (t, rgt), (rgt, b)] {
        let mid = ((a.0 + q.0) / 2.0 - c.0, (a.1 + q.1) / 2.0 - c.1);
        let k = lit_k(mid);
        let col = if k > 0.35 {
            pl.hi
        } else if k > -0.35 {
            pl.mid
        } else {
            pl.dk
        };
        fr.screen_poly(&[a, q, c], col, Some(zz));
    }
    if g.jaw > 0.3 {
        let a = g.place(0.9, 0.3, g.lift);
        stroke(fr, a, (a.0 + g.cx * g.l * 0.35, a.1 + g.cy * g.l * 0.35), 0.8, FANG, zz);
    }
    for q in g.eyes() {
        let q = (q.0.floor(), q.1.floor());
        fr.screen_poly(
            &[
                (q.0 - 1.5, q.1 - 1.5),
                (q.0 + 1.5, q.1 - 1.5),
                (q.0 + 1.5, q.1 + 1.5),
                (q.0 - 1.5, q.1 + 1.5),
            ],
            INK,
            Some(zz),
        );
        fr.screen_poly(
            &[
                (q.0 - 0.5, q.1 - 0.5),
                (q.0 + 1.0, q.1 - 0.5),
                (q.0 + 1.0, q.1 + 1.0),
                (q.0 - 0.5, q.1 + 1.0),
            ],
            pl.eye,
            Some(zz),
        );
    }
    tongue(fr, g, zz);
}

fn mix2(a: P2, b: P2, k: f64) -> P2 {
    (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)
}

// ================= FV3 8-bit sprite

/// One "art pixel" is this many picture pixels (the video is three times that).
const CELL: f64 = 2.0;

fn eight_bit(fr: &mut Frame, cam: &Cam, s: &Snake, g: &Geo, pl: &Pal) {
    // the shapes
    let hood = if g.wide { g.hood_poly(0.0, 1.0) } else { Vec::new() };
    let skull = grown(&g.skull(), 0.6);
    let lower = if g.jaw > 0.08 {
        grown(&g.lower(), 0.6)
    } else {
        Vec::new()
    };
    let mut x0 = f64::MAX;
    let mut y0 = f64::MAX;
    let mut x1 = f64::MIN;
    let mut y1 = f64::MIN;
    let mut grow_box = |q: P2, r: f64| {
        x0 = x0.min(q.0 - r);
        y0 = y0.min(q.1 - r);
        x1 = x1.max(q.0 + r);
        y1 = y1.max(q.1 + r);
    };
    for j in 0..g.n {
        grow_box(g.sp[j], g.hw[j] + g.hood_px(j) + 3.0);
    }
    for q in skull.iter().chain(lower.iter()) {
        grow_box(*q, 3.0);
    }
    let gx0 = (x0 / CELL).floor() as i64;
    let gy0 = (y0 / CELL).floor() as i64;
    let gw = ((x1 / CELL).ceil() as i64 - gx0 + 1).clamp(1, 200) as usize;
    let gh = ((y1 / CELL).ceil() as i64 - gy0 + 1).clamp(1, 200) as usize;
    // what each cell is: 0 nothing, then a colour and its depth
    let mut cells: Vec<Option<(V3, f64)>> = vec![None; gw * gh];
    let eyes = g.eyes();
    let zh = g.zhead();
    let span_lo = g.run[g.neck];
    for cy in 0..gh {
        for cx in 0..gw {
            let q = (
                ((gx0 + cx as i64) as f64 + 0.5) * CELL,
                ((gy0 + cy as i64) as f64 + 0.5) * CELL,
            );
            // the head first
            if !lower.is_empty() && in_poly(&lower, q) {
                let inner = in_poly(&g.lower(), q)
                    && dmath::hypot(
                        q.0 - g.place(0.6, 0.0, g.open * 0.5).0,
                        q.1 - g.place(0.6, 0.0, g.open * 0.5).1,
                    ) < g.w * 0.8;
                cells[cy * gw + cx] = Some((if inner { MOUTH } else { pl.mid }, zh));
                continue;
            }
            if in_poly(&skull, q) {
                let col = if eyes.iter().any(|e| dmath::hypot(q.0 - e.0, q.1 - e.1) < 1.6) {
                    pl.eye
                } else {
                    let (a, c) = (g.place(0.0, 0.0, g.lift), q);
                    let side = (c.0 - a.0) * g.cx + (c.1 - a.1) * g.cy;
                    let lit_side = lit_k((-g.cx, -g.cy)) > 0.0;
                    if (side < -g.w * 0.25) == lit_side {
                        pl.hi
                    } else {
                        pl.mid
                    }
                };
                cells[cy * gw + cx] = Some((col, zh));
                continue;
            }
            // the body: the nearest segment
            let mut best = (f64::MAX, 0.0, 0usize, 0.0, 0.0);
            for j in 0..g.n - 1 {
                let (a, c) = (g.sp[j], g.sp[j + 1]);
                let (dx, dy) = (c.0 - a.0, c.1 - a.1);
                let l2 = (dx * dx + dy * dy).max(1e-9);
                let u = (((q.0 - a.0) * dx + (q.1 - a.1) * dy) / l2).clamp(0.0, 1.0);
                let p = (a.0 + dx * u, a.1 + dy * u);
                let d = dmath::hypot(q.0 - p.0, q.1 - p.1);
                let w = g.hw[j] + (g.hw[j + 1] - g.hw[j]) * u;
                if d - w < best.0 - best.1 {
                    let side = ((q.0 - p.0) * -dy + (q.1 - p.1) * dx).signum();
                    best = (d, w, j, side, g.run[j] + (g.run[j + 1] - g.run[j]) * u);
                }
            }
            let (d, w, j, side, along) = best;
            if d <= w {
                let seg = unit(g.sp[j], g.sp[j + 1]);
                let sn = (-seg.1 * side, seg.0 * side);
                let band = ((g.total - along) / (0.21 * g.size.max(0.3))).rem_euclid(1.0) < 0.36;
                let edge = d / w.max(1e-6);
                let front_throat = g.wide && g.front && j >= g.neck;
                let col = if front_throat {
                    let f = (along - span_lo) / (g.total - span_lo).max(1e-6);
                    if (f - 0.4).abs() < 0.07 || (f - 0.65).abs() < 0.07 {
                        pl.band
                    } else {
                        BELLY
                    }
                } else if band {
                    if lit_k(sn) > 0.3 && edge > 0.35 {
                        pl.mid
                    } else {
                        pl.band
                    }
                } else if lit_k(sn) > 0.3 && edge > 0.3 {
                    pl.hi
                } else if lit_k(sn) < -0.3 && edge > 0.45 {
                    pl.dk
                } else {
                    pl.mid
                };
                cells[cy * gw + cx] = Some((col, g.zseg(j)));
                continue;
            }
            if !hood.is_empty() && in_poly(&hood, q) {
                let col = if g.front {
                    // the pale front, dithered into the hood's edge
                    let inner = in_poly(&g.hood_poly(-2.5, 0.7), q);
                    let edge = !in_poly(&g.hood_poly(-2.0, 1.0), q);
                    if edge {
                        pl.dk
                    } else if inner || (cx + cy) % 2 == 0 {
                        BELLY
                    } else {
                        pl.mid
                    }
                } else {
                    let jm = (g.neck + (g.n - 1 - g.neck) * 11 / 20).min(g.n - 1);
                    let off = g.hood_px(jm) * 0.5 + 0.5;
                    let marks = [add(g.sp[jm], g.nrm(jm), off), add(g.sp[jm], g.nrm(jm), -off)];
                    let r = (g.hood_px(jm) * 0.32).max(1.6);
                    if marks.iter().any(|m| dmath::hypot(q.0 - m.0, q.1 - m.1) < r * 0.5) {
                        INK
                    } else if marks.iter().any(|m| dmath::hypot(q.0 - m.0, q.1 - m.1) < r * 1.2) {
                        WHITE
                    } else if in_poly(&g.hood_poly(-2.5, 0.85), q) {
                        pl.mid
                    } else {
                        pl.dk
                    }
                };
                cells[cy * gw + cx] = Some((col, g.zseg(g.neck.min(g.n - 2))));
            }
        }
    }
    let rect = |x: i64, y: i64| -> [P2; 4] {
        let (x, y) = (x as f64 * CELL, y as f64 * CELL);
        [(x, y), (x + CELL, y), (x + CELL, y + CELL), (x, y + CELL)]
    };
    // after-images of a lunging head: checkered, paler and paler
    if let Some(sm) = smear(cam, s, g) {
        for (i, q) in sm.iter().enumerate() {
            let r = g.w * 1.1;
            let gxq = (q.0 / CELL).floor() as i64;
            let gyq = (q.1 / CELL).floor() as i64;
            let rc = (r / CELL).ceil() as i64;
            for dy in -rc..=rc {
                for dx in -rc..=rc {
                    let (x, y) = (gxq + dx, gyq + dy);
                    if (x + y).rem_euclid(2) != (i as i64) % 2 {
                        continue;
                    }
                    if ((dx * dx + dy * dy) as f64).sqrt() * CELL > r {
                        continue;
                    }
                    fr.screen_poly(&rect(x, y), if i % 2 == 0 { pl.hi } else { pl.mid }, Some(zh + 0.02));
                }
            }
        }
    }
    // the outline: every empty cell next to a full one
    for cy in 0..gh {
        for cx in 0..gw {
            if cells[cy * gw + cx].is_some() {
                continue;
            }
            let mut near: Option<f64> = None;
            for (dx, dy) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
                let (x, y) = (cx as i64 + dx, cy as i64 + dy);
                if x < 0 || y < 0 || x >= gw as i64 || y >= gh as i64 {
                    continue;
                }
                if let Some((_, z)) = cells[y as usize * gw + x as usize] {
                    near = Some(near.map_or(z, |n: f64| n.min(z)));
                }
            }
            if let Some(z) = near {
                fr.screen_poly(&rect(gx0 + cx as i64, gy0 + cy as i64), INK, Some(z));
            }
        }
    }
    for cy in 0..gh {
        for cx in 0..gw {
            if let Some((col, z)) = cells[cy * gw + cx] {
                fr.screen_poly(&rect(gx0 + cx as i64, gy0 + cy as i64), col, Some(z));
            }
        }
    }
    if g.jaw > 0.3 {
        let a = g.place(0.9, 0.3, g.lift);
        let q = ((a.0 / CELL).floor(), (a.1 / CELL).floor());
        fr.screen_poly(&rect(q.0 as i64, q.1 as i64), FANG, Some(zh));
    }
}

// ================= FV4 blocks

fn blocks(fr: &mut Frame, cam: &Cam, s: &Snake, g: &Geo, pl: &Pal) {
    let e = (0.125 * s.size).max(0.05);
    // the body's points on the ring's grid, tail to head, one cube each
    let mut cubes: Vec<([f64; 3], f64, bool)> = Vec::new();
    let snap = |v: f64| (v / e).round() * e;
    let mut k = 0usize;
    for j in 0..s.pts.len() - 1 {
        let (a, c) = (s.pts[j], s.pts[j + 1]);
        let steps = ((g.run[j + 1] - g.run[j]) / (e * 0.5)).ceil().max(1.0) as usize;
        for st in 0..steps {
            let u = st as f64 / steps as f64;
            let w = [
                a[0] + (c[0] - a[0]) * u,
                a[1] + (c[1] - a[1]) * u,
                a[2] + (c[2] - a[2]) * u,
            ];
            let (rx, rz) = to_ring(w[0], w[2]);
            let cell = [snap(rx), snap(w[1]).max(e * 0.5), snap(rz)];
            if cubes.last().is_none_or(|l| l.0 != cell) {
                let along = g.run[j] + (g.run[j + 1] - g.run[j]) * u;
                let band = ((g.total - along) / (0.2 * g.size.max(0.3))).rem_euclid(1.0) < 0.36;
                cubes.push((cell, e, band));
                k += 1;
            }
        }
    }
    let _ = k;
    // the head: a bigger block at the head, the hood two flat slabs beside the neck
    let (hx, hz) = to_ring(s.head[0], s.head[2]);
    let head = [snap(hx), snap(s.head[1]).max(e), snap(hz)];
    let face = s.face;
    let along_x = face[0].abs() >= face[1].abs();
    let mut items: Vec<([f64; 3], [f64; 3], [V3; 3])> = Vec::new();
    for (c, e, band) in &cubes {
        let cols = if *band {
            [mix(pl.band, WHITE, 0.15), pl.band, pl.band_dk]
        } else {
            [pl.hi, pl.mid, pl.dk]
        };
        items.push((*c, [*e, *e, *e], cols));
    }
    if g.wide {
        let hw = s.hood * 0.9;
        let h = e * 2.0;
        let c0 = [
            head[0] - face[0] * e * 0.6,
            head[1] - e * 1.2,
            head[2] - face[1] * e * 0.6,
        ];
        let (sx, sz) = if along_x {
            (e * 0.6, hw * 2.0)
        } else {
            (hw * 2.0, e * 0.6)
        };
        let front_cols = if g.front {
            [BELLY, mix(BELLY, pl.mid, 0.4), pl.mid]
        } else {
            [pl.hi, pl.mid, pl.dk]
        };
        items.push((c0, [sx, h, sz], front_cols));
    }
    items.push((head, [e * 1.5, e * 1.2, e * 1.5], [pl.hi, pl.mid, pl.dk]));
    // far ones first
    let depth = |c: &[f64; 3]| cam.depth(&[to_world(c[0], c[2], c[1])])[0];
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|a, b| depth(&items[*b].0).total_cmp(&depth(&items[*a].0)));
    for i in order {
        let (c, sz, cols) = items[i];
        cube(fr, cam, c, sz, cols);
    }
    // its eyes and mouth on the front of the head
    let fx = [
        head[0] + face[0] * e * 0.78,
        head[1] + e * 0.25,
        head[2] + face[1] * e * 0.78,
    ];
    let side = [-face[1], face[0]];
    let zz = depth(&head) - 0.05;
    for sg in [-1.0, 1.0] {
        let q = bold::at(
            cam,
            fx[0] + side[0] * e * 0.4 * sg,
            fx[2] + side[1] * e * 0.4 * sg,
            fx[1],
        );
        let q = (q.0.floor(), q.1.floor());
        fr.screen_poly(
            &[
                (q.0 - 1.0, q.1 - 1.0),
                (q.0 + 1.0, q.1 - 1.0),
                (q.0 + 1.0, q.1 + 1.0),
                (q.0 - 1.0, q.1 + 1.0),
            ],
            pl.eye,
            Some(zz),
        );
    }
    if g.jaw > 0.3 {
        let m = [
            head[0] + face[0] * e * 1.2,
            head[1] - e * 0.3,
            head[2] + face[1] * e * 1.2,
        ];
        cube(
            fr,
            cam,
            m,
            [e * 0.6, e * 0.4, e * 0.6],
            [MOUTH, mul(MOUTH, 0.8), mul(MOUTH, 0.6)],
        );
    }
}

/// A box on the ring's grid at `c` (ring x, height, ring z) of size `sz`, its top, and its two seen sides in
/// three tones, with an outline.
fn cube(fr: &mut Frame, cam: &Cam, c: [f64; 3], sz: [f64; 3], cols: [V3; 3]) {
    let (hx, hy, hz) = (sz[0] / 2.0, sz[1] / 2.0, sz[2] / 2.0);
    let p = |dx: f64, dy: f64, dz: f64| to_world(c[0] + dx * hx, c[2] + dz * hz, c[1] + dy * hy);
    let faces: [([V3; 4], [f64; 3], usize); 5] = [
        (
            [p(-1., 1., -1.), p(1., 1., -1.), p(1., 1., 1.), p(-1., 1., 1.)],
            [0.0, 1.0, 0.0],
            0,
        ),
        (
            [p(1., -1., -1.), p(1., 1., -1.), p(1., 1., 1.), p(1., -1., 1.)],
            [1.0, 0.0, 0.0],
            1,
        ),
        (
            [p(-1., -1., -1.), p(-1., 1., -1.), p(-1., 1., 1.), p(-1., -1., 1.)],
            [-1.0, 0.0, 0.0],
            1,
        ),
        (
            [p(-1., -1., 1.), p(1., -1., 1.), p(1., 1., 1.), p(-1., 1., 1.)],
            [0.0, 0.0, 1.0],
            2,
        ),
        (
            [p(-1., -1., -1.), p(1., -1., -1.), p(1., 1., -1.), p(-1., 1., -1.)],
            [0.0, 0.0, -1.0],
            2,
        ),
    ];
    let ctr = p(0.0, 0.0, 0.0);
    // the outline: the whole box a little bigger, in ink
    let seen: Vec<&([V3; 4], [f64; 3], usize)> = faces
        .iter()
        .filter(|f| {
            let nw = to_world(f.1[0], f.1[2], f.1[1]);
            let o = to_world(0.0, 0.0, 0.0);
            let nn = [nw[0] - o[0], nw[1] - o[1], nw[2] - o[2]];
            let fc = f.0.iter().fold([0.0; 3], |s, q| {
                [s[0] + q[0] / 4.0, s[1] + q[1] / 4.0, s[2] + q[2] / 4.0]
            });
            nn[0] * (cam.pos[0] - fc[0]) + nn[1] * (cam.pos[1] - fc[1]) + nn[2] * (cam.pos[2] - fc[2]) > 0.0
        })
        .collect();
    let _ = ctr;
    for f in &seen {
        let sp = cam.wp(&f.0);
        fr.screen_poly(&grown(&sp, 1.0), INK, None);
    }
    for f in &seen {
        // which side is lit: the side facing left on the screen gets the middle tone, the other the dark one
        let tone = if f.2 == 0 {
            0
        } else {
            let sp = cam.wp(&f.0);
            let fcx = sp.iter().map(|q| q.0).sum::<f64>() / 4.0;
            let cc = bold::at(cam, c[0], c[2], c[1]);
            if fcx < cc.0 { 1 } else { 2 }
        };
        fr.poly(cam, &f.0, cols[tone], true);
    }
}

// ================= FV5 folded paper

fn paper(fr: &mut Frame, _cam: &Cam, _s: &Snake, g: &Geo, pl: &Pal) {
    let fold = 0.1 * g.size.max(0.3);
    let blue = |k: i64| if k.rem_euclid(2) == 0 { pl.mid } else { PAPER };
    let blue_dk = |k: i64| if k.rem_euclid(2) == 0 { pl.dk } else { PAPER_DK };
    // the outline first
    fr.disc(g.sp[0], g.hw[0] + 1.5, INK, 8, 0.4, Some(g.zseg(0)));
    let body_end = if g.wide { g.neck + 1 } else { g.n - 1 };
    ink_body(fr, g, 0, g.n - 1, 1.6);
    // a crease line where one fold meets the next, skewed one way then the other
    let crease = |r: f64, k: i64| -> (P2, P2, f64, usize) {
        let (p, nn, w, j) = g.at_run(r);
        let tng = (nn.1, -nn.0);
        let sk = if k.rem_euclid(2) == 0 { 0.22 } else { -0.22 } * w;
        (add(add(p, nn, w), tng, sk), add(add(p, nn, -w), tng, -sk), w, j)
    };
    let paint_folds = |fr: &mut Frame, r0: f64, r1: f64, part_front: bool| {
        let mut k = ((g.total - r1) / fold).floor() as i64;
        let mut hi = r1;
        while hi > r0 {
            let lo = (g.total - (k as f64 + 1.0) * fold).max(r0);
            let (a0, a1, _, j) = crease(hi, k);
            let (b0, b1, _, _) = crease(lo, k + 1);
            let col = if part_front {
                if k.rem_euclid(2) == 0 { BELLY } else { PAPER_DK }
            } else {
                blue(k)
            };
            fr.screen_poly(&[a0, a1, b1, b0], col, Some(g.zseg(j)));
            // a shadow under each fold on the lower side
            let lower = if a0.1 > a1.1 { (a0, b0) } else { (a1, b1) };
            stroke(
                fr,
                lower.0,
                lower.1,
                0.5,
                if part_front { PAPER_DK } else { blue_dk(k) },
                g.zseg(j),
            );
            stroke(fr, a0, a1, 0.45, INK, g.zseg(j));
            hi = lo;
            k += 1;
        }
    };
    paint_folds(fr, 0.0, g.run[body_end.min(g.n - 1)], false);
    if g.wide {
        // the hood: pleats fanned out from the neck, blue and white
        let zh = Some(g.zseg(g.neck.min(g.n - 2)));
        let hood: Vec<usize> = (g.neck..g.n).step_by(2).chain([g.n - 1]).collect();
        let hl: Vec<P2> = hood
            .iter()
            .map(|&j| add(g.sp[j], g.nrm(j), g.hw[j] + g.hood_px(j)))
            .collect();
        let hr: Vec<P2> = hood
            .iter()
            .map(|&j| add(g.sp[j], g.nrm(j), -(g.hw[j] + g.hood_px(j))))
            .collect();
        let mut out = hl.clone();
        out.extend(hr.iter().rev());
        fr.screen_poly(&grown(&out, 1.6), INK, zh);
        let ctr = g.sp[g.neck];
        for pts in [&hl, &hr] {
            for i in 0..pts.len() - 1 {
                let col = if g.front {
                    if i % 2 == 0 { PAPER } else { PAPER_DK }
                } else if i % 2 == 0 {
                    pl.mid
                } else {
                    PAPER
                };
                fr.screen_poly(&[ctr, pts[i], pts[i + 1]], col, zh);
                stroke(fr, ctr, pts[i], 0.35, INK, g.zseg(g.neck));
            }
        }
        paint_folds(fr, g.run[g.neck], g.total, g.front);
    }
    // the head: a folded triangle, blue on top, white below, a crease down the middle
    let z = g.zhead();
    let (b, t, lft, rgt) = (
        g.place(-0.25, 0.0, g.lift),
        g.place(1.05, 0.0, g.lift),
        g.place(0.3, 1.05, g.lift),
        g.place(0.3, -1.05, g.lift),
    );
    if g.jaw > 0.08 {
        let jt = g.place(0.95, 0.15, g.open);
        fr.screen_poly(&grown(&[b, jt, rgt], 1.4), INK, Some(z));
        fr.screen_poly(&[b, jt, g.place(0.5, 0.2, 0.0)], MOUTH, Some(z));
        fr.screen_poly(
            &[g.place(0.1, 0.0, g.open), jt, g.place(0.3, 0.8, g.open)],
            PAPER,
            Some(z),
        );
    }
    fr.screen_poly(&grown(&[b, lft, t, rgt], 1.6), INK, Some(z));
    let lit_left = lit_k((-g.cx, -g.cy)) > 0.0;
    fr.screen_poly(&[b, lft, t], if lit_left { pl.hi } else { pl.mid }, Some(z));
    fr.screen_poly(&[b, t, rgt], if lit_left { pl.mid } else { pl.hi }, Some(z));
    stroke(fr, b, t, 0.4, INK, z);
    for q in g.eyes() {
        fr.disc(q, 1.6, INK, 6, 0.0, Some(z));
        fr.disc(q, 0.8, pl.eye, 4, 0.0, Some(z));
    }
    tongue(fr, g, z);
}

// ================= FV6 shadow

fn shadow(fr: &mut Frame, cam: &Cam, s: &Snake, g: &Geo, pl: &Pal) {
    let king = pl.band[0] > 200.0;
    let rim = if king { bold::GOLD } else { RIM };
    let body = if king { [44.0, 34.0, 30.0] } else { NIGHT };
    let _ = (cam, s);
    let fill = |fr: &mut Frame, j0: usize, j1: usize, part: f64| {
        for j in j0..j1.min(g.n - 1) {
            let z = Some(g.zseg(j));
            let (a, c) = (g.sp[j], g.sp[j + 1]);
            fr.screen_poly(&quad(a, c, g.hw[j] * part + 0.6, g.hw[j + 1] * part + 0.6), body, z);
            fr.disc(c, g.hw[j + 1] * part + 0.6, body, 8, 0.4, z);
        }
    };
    let rim_line = |fr: &mut Frame, j0: usize, j1: usize, part: f64| {
        for j in j0..j1.min(g.n - 1) {
            let (a, c) = (g.sp[j], g.sp[j + 1]);
            let lit_n = |j: usize| -> P2 {
                let nn = g.nrm(j);
                if lit_k(nn) >= 0.0 { nn } else { (-nn.0, -nn.1) }
            };
            let (na, nc) = (lit_n(j), lit_n(j + 1));
            if na.0 * nc.0 + na.1 * nc.1 < 0.2 {
                continue;
            }
            let (wa, wc) = (g.hw[j] * part + 0.6, g.hw[j + 1] * part + 0.6);
            fr.screen_poly(
                &[
                    add(a, na, wa),
                    add(c, nc, wc),
                    add(c, nc, wc - 1.4),
                    add(a, na, wa - 1.4),
                ],
                rim,
                Some(g.zseg(j)),
            );
        }
    };
    fill(fr, 0, g.neck + 1, 1.0);
    rim_line(fr, 0, g.neck + 1, 1.0);
    if g.wide {
        let zh = Some(g.zseg(g.neck.min(g.n - 2)));
        fr.screen_poly(&g.hood_poly(0.8, 1.0), rim, zh);
        fr.screen_poly(&g.hood_poly(-0.6, 1.0), body, zh);
        fill(fr, g.neck, g.n - 1, 0.7);
    } else {
        fill(fr, g.neck, g.n - 1, 1.0);
        rim_line(fr, g.neck, g.n - 1, 1.0);
    }
    let z = g.zhead();
    if g.jaw > 0.08 {
        let lower = g.lower();
        fr.screen_poly(&grown(&lower, 0.8), body, Some(z));
        fr.screen_poly(
            &[
                g.place(0.05, 0.0, 0.0),
                g.place(0.9, -0.15, -0.05),
                g.place(0.85, 0.0, g.open * 0.9),
            ],
            MOUTH,
            Some(z),
        );
    }
    let skull = g.skull();
    fr.screen_poly(&grown(&skull, 1.4), rim, Some(z));
    fr.screen_poly(&grown(&skull, 0.2), body, Some(z));
    if g.jaw > 0.3 {
        for c in [0.55, -0.05] {
            let a = g.place(0.86, c, g.lift);
            stroke(
                fr,
                a,
                (a.0 + g.cx * g.l * 0.35 * g.jaw, a.1 + g.cy * g.l * 0.35 * g.jaw),
                0.8,
                FANG,
                z,
            );
        }
    }
    for q in g.eyes() {
        let q = (q.0.floor() + 0.5, q.1.floor() + 0.5);
        fr.disc(q, 1.8, pl.eye, 6, 0.0, Some(z));
        fr.screen_poly(
            &[
                (q.0 - 0.5, q.1 - 0.5),
                (q.0 + 0.5, q.1 - 0.5),
                (q.0 + 0.5, q.1 + 0.5),
                (q.0 - 0.5, q.1 + 0.5),
            ],
            WHITE,
            Some(z),
        );
        fr.glow(q.0, q.1, 4.0, pl.eye, 0.35);
    }
    tongue(fr, g, z);
}

// ================= the basket (all six)

/// The new basket: flat-shaded wicker in a brick weave, a bright rim and a dark mouth.
pub(super) fn basket(fr: &mut Frame, cam: &Cam, cx: f64, cz: f64, k: f64) {
    if k <= 0.02 {
        return;
    }
    let (r, h) = (BASKET_R * k, BASKET_H * k);
    let n = 10;
    let rows = 3;
    let ang = |i: usize| TAU * i as f64 / n as f64 + 0.15;
    let cc = bold::at(cam, cx, cz, h * 0.5);
    for j in 0..rows {
        let (jf, rf) = (j as f64, rows as f64);
        let (y0, y1) = (h * jf / rf, h * (jf + 1.0) / rf);
        let (r0, r1) = (r * (0.8 + 0.2 * jf / rf), r * (0.8 + 0.2 * (jf + 1.0) / rf));
        for i in 0..n {
            let (a0, a1) = (ang(i), ang(i + 1));
            let mid = (a0 + a1) / 2.0;
            let q = [
                to_world(cx + r0 * dmath::cos(a0), cz + r0 * dmath::sin(a0), y0),
                to_world(cx + r0 * dmath::cos(a1), cz + r0 * dmath::sin(a1), y0),
                to_world(cx + r1 * dmath::cos(a1), cz + r1 * dmath::sin(a1), y1),
                to_world(cx + r1 * dmath::cos(a0), cz + r1 * dmath::sin(a0), y1),
            ];
            let nw = to_world(dmath::cos(mid), dmath::sin(mid), 0.0);
            let o = to_world(0.0, 0.0, 0.0);
            let nn = [nw[0] - o[0], nw[1] - o[1], nw[2] - o[2]];
            let ctr = [
                (q[0][0] + q[2][0]) / 2.0,
                (q[0][1] + q[2][1]) / 2.0,
                (q[0][2] + q[2][2]) / 2.0,
            ];
            if nn[0] * (cam.pos[0] - ctr[0]) + nn[1] * (cam.pos[1] - ctr[1]) + nn[2] * (cam.pos[2] - ctr[2]) <= 0.0 {
                continue;
            }
            // light from the top left of the screen, in three hard steps
            let sc = cam.wp(&[ctr])[0];
            let lk = lit_k((sc.0 - cc.0, sc.1 - cc.1));
            let step = if lk > 0.3 {
                1.08
            } else if lk > -0.4 {
                0.88
            } else {
                0.66
            };
            let base = if (i + j) % 2 == 0 {
                WICKER
            } else {
                mix(WICKER_DK, WICKER, 0.25)
            };
            fr.poly(cam, &q, mul(base, step), true);
            // the weave: a dark stitch down the middle of each lighter square
            if (i + j) % 2 == 0 {
                let a = [
                    (q[0][0] + q[1][0]) / 2.0,
                    (q[0][1] + q[1][1]) / 2.0,
                    (q[0][2] + q[1][2]) / 2.0,
                ];
                let b = [
                    (q[3][0] + q[2][0]) / 2.0,
                    (q[3][1] + q[2][1]) / 2.0,
                    (q[3][2] + q[2][2]) / 2.0,
                ];
                fr.line(cam, &[a, b], mul(WICKER_DK, step), 1);
            }
        }
    }
    let ring = |rad: f64, y: f64| -> Vec<V3> {
        (0..14)
            .map(|i| {
                let u = TAU * i as f64 / 14.0;
                to_world(cx + rad * dmath::cos(u), cz + rad * dmath::sin(u), y)
            })
            .collect()
    };
    bold::outlined_poly(fr, cam, &ring(r * 1.06, h), WICKER_HI);
    fr.poly(cam, &ring(r * 0.86, h + 0.002), mix(WICKER_HI, WICKER_DK, 0.5), true);
    fr.poly(cam, &ring(r * 0.76, h + 0.004), MOUTH_DK, true);
    // a loop of the snake lies in the dark, round the neck that rises
    fr.poly(cam, &ring(r * 0.58, h + 0.006), [70.0, 78.0, 130.0], true);
    fr.poly(cam, &ring(r * 0.5, h + 0.008), [126.0, 144.0, 200.0], true);
    fr.poly(cam, &ring(r * 0.3, h + 0.01), MOUTH_DK, true);
}

/// A thrown basket in the air, flat on the finished picture: `rp` pixels across, tumbling by `spin`.
fn flying_basket(img: &mut Pic, c: P2, rp: f64, spin: f64) {
    let (cr, sr) = (dmath::cos(spin), dmath::sin(spin));
    let at = |x: f64, y: f64| (c.0 + (x * cr - y * sr) * rp, c.1 + (x * sr + y * cr) * rp);
    let mouth_k = dmath::cos(spin * 1.7);
    let body = [at(-1.0, -0.55), at(1.0, -0.55), at(0.72, 0.85), at(-0.72, 0.85)];
    px::poly(img, &grown(&body, 1.4), INK, 1.0);
    px::poly(img, &body, WICKER, 1.0);
    // stripes of weave
    for (y0, y1, col) in [(-0.15, 0.15, WICKER_DK), (0.45, 0.68, WICKER_DK)] {
        let w0 = 1.0 - 0.28 * (y0 + 0.55) / 1.4;
        let w1 = 1.0 - 0.28 * (y1 + 0.55) / 1.4;
        px::poly(img, &[at(-w0, y0), at(w0, y0), at(w1, y1), at(-w1, y1)], col, 1.0);
    }
    // the mouth or the base, as it turns
    let ry = 0.34 * mouth_k.abs().max(0.12);
    let ell = |cy: f64, rx: f64, ry: f64| -> Vec<P2> {
        (0..12)
            .map(|i| {
                let a = TAU * i as f64 / 12.0;
                at(rx * dmath::cos(a), cy + ry * dmath::sin(a))
            })
            .collect()
    };
    if mouth_k > 0.0 {
        px::poly(img, &grown(&ell(-0.55, 1.05, ry), 1.2), INK, 1.0);
        px::poly(img, &ell(-0.55, 1.05, ry), WICKER_HI, 1.0);
        px::poly(img, &ell(-0.55, 0.78, ry * 0.7), MOUTH_DK, 1.0);
    } else {
        px::poly(img, &grown(&ell(0.85, 0.74, ry * 0.8), 1.2), INK, 1.0);
        px::poly(img, &ell(0.85, 0.74, ry * 0.8), WICKER_DK, 1.0);
    }
}

/// A hard-edged shadow on the floor, round `c` (ring), radius `r` (ring units), squashed by `flat`.
fn floor_shadow(arr: &mut Img<f32>, cam: &Cam, c: W2, r: f64, a: f64) {
    let pts: Vec<P2> = (0..14)
        .map(|i| {
            let u = TAU * i as f64 / 14.0;
            bold::at(cam, c[0] + r * dmath::cos(u), c[1] + r * dmath::sin(u), 0.01)
        })
        .collect();
    px::poly(arr, &pts, SHADE, a);
}

/// Little square bits that fly out from `c` and fall.
fn squares<S: px::Surface + ?Sized>(
    img: &mut S,
    c: P2,
    age: f64,
    life: f64,
    n: u64,
    reach: f64,
    seed: u64,
    cols: &[V3],
    size: f64,
) {
    if !(0.0..life).contains(&age) {
        return;
    }
    let u = age / life;
    for i in 0..n {
        let a = TAU * px::rnd(seed + i, 61);
        let sp = reach * (0.5 + 0.5 * px::rnd(seed + i, 62));
        let q = (
            c.0 + dmath::cos(a) * sp * bold::ease_out(u),
            c.1 + dmath::sin(a) * sp * bold::ease_out(u) * 0.8 + 14.0 * u * u,
        );
        let s = (size * (1.0 - 0.6 * u)).max(1.0);
        let q = (q.0.floor(), q.1.floor());
        let col = cols[(i as usize) % cols.len()];
        px::poly(
            img,
            &[(q.0, q.1), (q.0 + s, q.1), (q.0 + s, q.1 + s), (q.0, q.1 + s)],
            col,
            1.0 - u * u,
        );
    }
}

impl FluteLook {
    /// The floor under the balls: hard shadows and each look's warning of a strike.
    pub(super) fn fv_floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let i = p.sim_i(t);
        let foe = p.run.p(i, 1 - k);
        // the snakes' shadows, under their raised heads
        for c in self.cobs(p, f) {
            let (_, sn, _) = self.snake_at(p, f, c);
            if sn.size < 0.3 {
                continue;
            }
            let (hx, hz) = to_ring(sn.head[0], sn.head[2]);
            floor_shadow(arr, cam, [hx, hz], 0.13 * sn.size, 0.32);
        }
        for e in recent(p, k, t, 3.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_toss" => {
                    let s = age / e.f(7).max(1e-6);
                    if (0.0..1.0).contains(&s) {
                        let at = lerp([e.f(3), e.f(4)], [e.f(5), e.f(6)], s);
                        let hgt = 4.0 * s * (1.0 - s);
                        floor_shadow(arr, cam, at, 0.32 * (1.0 - 0.35 * hgt), 0.22 + 0.18 * (1.0 - hgt));
                    }
                }
                "fx_rear" if age < e.f(4) => {
                    let bid = e.i(3);
                    // the lock takes over once it comes
                    let locked =
                        recent(p, k, t, e.f(4) + 0.01).any(|q| q.kind == "fx_aim" && q.i(3) == bid && q.t >= e.t);
                    if locked {
                        continue;
                    }
                    if let Some(from) = self.cobra_spot(p, i, bid) {
                        let u = age / e.f(4).max(1e-6);
                        let d = dmath::hypot(foe[0] - from[0], foe[1] - from[1]).max(1e-6);
                        let dir = [(foe[0] - from[0]) / d, (foe[1] - from[1]) / d];
                        warn(
                            arr,
                            cam,
                            f.in_fight,
                            &[],
                            from,
                            dir,
                            (d - 0.3).max(0.4),
                            u,
                            None,
                            t,
                            bid,
                        );
                    }
                }
                "fx_aim" if age < e.f(8) + 0.12 => {
                    let secs = e.f(8);
                    let (a, aim, len) = ([e.f(4), e.f(5)], e.f(6), e.f(7));
                    let lock = age / secs.max(1e-6);
                    warn(
                        arr,
                        cam,
                        f.in_fight,
                        &[],
                        a,
                        [dmath::cos(aim), dmath::sin(aim)],
                        len,
                        1.0,
                        Some(lock),
                        t,
                        e.i(3),
                    );
                }
                _ => {}
            }
        }
    }

    /// Over the hit's own flash and the HP ring, which would cover them: each look's bite and the fang marks.
    pub(super) fn fv_post(&self, p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let foe = drawn.iter().find(|d| d.k != k).copied();
        let seed = |e: &Event| (e.t * 1000.0) as u64;
        let sty = style();
        for e in recent(p, k, t, 1.0) {
            let age = t - e.t;
            if e.kind != "fx_bite" || age >= 0.7 || e.i(4) != 1 {
                continue;
            }
            let c = bold::at(cam, e.f(5), e.f(6), 0.5);
            bite_fx(img, c, age, seed(e), sty);
            if let Some(d) = foe {
                // two fang marks stay on it, and run
                let al = (1.0 - age / 0.7).min(1.0);
                for sd in [-1.0, 1.0] {
                    let m = ((d.s.0 + sd * 4.0).floor(), (d.s.1 - d.rp * 0.25).floor());
                    let run = (6.0 * (age / 0.7)).floor();
                    px::poly(
                        img,
                        &[
                            (m.0 - 2.0, m.1 - 2.0),
                            (m.0 + 2.0, m.1 - 2.0),
                            (m.0 + 2.0, m.1 + 2.0),
                            (m.0 - 2.0, m.1 + 2.0),
                        ],
                        INK,
                        al,
                    );
                    px::poly(
                        img,
                        &[
                            (m.0 - 1.0, m.1),
                            (m.0 + 1.0, m.1),
                            (m.0 + 1.0, m.1 + 2.0 + run),
                            (m.0 - 1.0, m.1 + 2.0 + run),
                        ],
                        RED,
                        al,
                    );
                    px::poly(
                        img,
                        &[
                            (m.0 - 1.0, m.1 - 1.0),
                            (m.0 + 1.0, m.1 - 1.0),
                            (m.0 + 1.0, m.1 + 1.0),
                            (m.0 - 1.0, m.1 + 1.0),
                        ],
                        RED,
                        al,
                    );
                }
            }
        }
    }

    /// The marks on the finished picture: a missed bite, a thrown basket.
    pub(super) fn fv_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let seed = |e: &Event| (e.t * 1000.0) as u64;
        let sty = style();
        let steel = [150.0, 170.0, 226.0];
        for e in recent(p, k, t, 3.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_bite" if age < 0.35 && e.i(4) != 1 => {
                    squares(
                        img,
                        fl(cam, [e.f(5), e.f(6)]),
                        age,
                        0.32,
                        6,
                        12.0,
                        seed(e),
                        &[steel, WICKER_HI],
                        2.0,
                    );
                }
                "strike" if age < 0.4 => {
                    lunge_fx(img, cam, self, p, f, e, age, sty);
                }
                "fx_toss" => {
                    let secs = e.f(7).max(1e-6);
                    let s = age / secs;
                    let (from, to) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                    let after = age - secs;
                    if (0.0..1.0).contains(&s) {
                        // it tumbles in steps, 12 drawings a second
                        let sq = ((age * 12.0).floor() / 12.0 / secs).min(0.999);
                        let q = lerp(from, to, sq);
                        let y = 0.3 + 3.1 * 4.0 * sq * (1.0 - sq);
                        let c = bold::at(cam, q[0], q[1], y);
                        let rp = 0.42 * bold::px_per_unit(cam, q[0], q[1], y);
                        flying_basket(img, (c.0.floor(), c.1.floor()), rp, (age * 12.0).floor() * 0.9);
                        // the corners close in on where it lands
                        let lc = fl(cam, to);
                        let rr = 0.42 * bold::px_per_unit(cam, to[0], to[1], 0.0) * (1.9 - 0.9 * s);
                        if !on_ball(drawn, lc) {
                            px::brackets(
                                img,
                                (lc.0.floor(), lc.1.floor()),
                                rr.floor(),
                                1.6,
                                WICKER_HI,
                                0.5 + 0.5 * s,
                            );
                        }
                    } else if after < 0.34 {
                        let uu = after / 0.34;
                        let lc = fl(cam, to);
                        squares(
                            img,
                            lc,
                            after,
                            0.34,
                            10,
                            22.0,
                            seed(e),
                            &[WICKER_HI, WICKER, WICKER_DK],
                            2.5,
                        );
                        // four impact ticks
                        let rr = 0.42 * bold::px_per_unit(cam, to[0], to[1], 0.0);
                        for j in 0..4 {
                            let a = TAU * j as f64 / 4.0 + PI / 4.0;
                            let (r0, r1) = (rr * (1.1 + 0.6 * uu), rr * (1.5 + 0.9 * uu));
                            px::ink_line(
                                img,
                                (lc.0 + dmath::cos(a) * r0, lc.1 + dmath::sin(a) * r0 * 0.7),
                                (lc.0 + dmath::cos(a) * r1, lc.1 + dmath::sin(a) * r1 * 0.7),
                                1.6,
                                WHITE,
                                1.0 - uu,
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

/// Each look's warning on the floor: from `from` along `dir` for `len` (ring units). `u` is how far the rear has
/// gone (0 to 1); `lock`, once the lane is locked, how far the lock has gone (past 1: it struck).
fn warn(
    arr: &mut Img<f32>,
    cam: &Cam,
    _in_fight: bool,
    _drawn: &[DrawnBall],
    from: W2,
    dir: W2,
    len: f64,
    u: f64,
    lock: Option<f64>,
    t: f64,
    bid: i64,
) {
    let side = [-dir[1], dir[0]];
    let w = |along: f64, across: f64| {
        bold::at(
            cam,
            from[0] + dir[0] * along + side[0] * across,
            from[1] + dir[1] * along + side[1] * across,
            0.012,
        )
    };
    let fade = lock.map_or(1.0, |l| {
        if l >= 1.0 {
            (1.0 - (l - 1.0) * 4.0).clamp(0.0, 1.0)
        } else {
            1.0
        }
    });
    let blink = lock.is_some_and(|l| (l * 6.0).floor() as i64 % 2 == 1);
    let hot = if blink { WHITE } else { RED };
    let start = 0.32;
    match style() {
        1 => {
            // a red dashed arrow that grows out over the rear, solid once it locks
            let reach = start + (len - start) * if lock.is_some() { 1.0 } else { bold::ease_out(u) };
            if lock.is_some() {
                let half = 0.09;
                let body = [
                    w(start, half),
                    w(reach - 0.22, half),
                    w(reach - 0.22, -half),
                    w(start, -half),
                ];
                px::poly(arr, &grown(&body, 1.2), INK, 0.9 * fade);
                px::poly(arr, &body, hot, fade);
            } else {
                let dash = 0.2;
                let mut a = start;
                while a + dash * 0.6 < reach - 0.2 {
                    let b = (a + dash * 0.6).min(reach - 0.2);
                    let seg = [w(a, 0.07), w(b, 0.07), w(b, -0.07), w(a, -0.07)];
                    px::poly(arr, &grown(&seg, 1.0), INK, 0.8);
                    px::poly(arr, &seg, RED, 0.9);
                    a += dash;
                }
            }
            let head = [w(reach, 0.0), w(reach - 0.26, 0.2), w(reach - 0.26, -0.2)];
            px::poly(arr, &grown(&head, 1.2), INK, 0.9 * fade);
            px::poly(arr, &head, if lock.is_some() { hot } else { RED }, fade);
        }
        2 => {
            // chevrons that appear one by one and march once it locks
            let n = ((len - start) / 0.3).floor().max(1.0) as usize;
            let shown = if lock.is_some() {
                n
            } else {
                (u * n as f64).ceil() as usize
            };
            let march = lock.map_or(0.0, |l| (l * 3.0).fract());
            for j in 0..shown.min(n) {
                let a = start + 0.3 * (j as f64 + march * 0.5);
                if a > len {
                    continue;
                }
                let pts = [w(a, 0.22), w(a + 0.2, 0.0), w(a, -0.22), w(a + 0.1, 0.0)];
                px::poly(arr, &grown(&pts, 1.0), INK, 0.85 * fade);
                let lit = lock.is_some() && blink;
                px::poly(arr, &pts, if lit { WHITE } else { RED }, fade);
            }
        }
        3 => {
            // pixel tiles that light in turn, all lit and blinking once it locks
            let step = 0.17;
            let n = ((len - start) / step).floor().max(1.0) as usize;
            let run = (t * 14.0).floor() as usize;
            for j in 0..n {
                let a = start + step * j as f64 + step * 0.5;
                let c = w(a, 0.0);
                let c = ((c.0 / 4.0).floor() * 4.0, (c.1 / 4.0).floor() * 4.0);
                // lit up to how far the rear has gone, the newest one blinking
                let on = match lock {
                    Some(_) => !blink,
                    None => (j as f64) < u * n as f64 && !(j + 1 >= (u * n as f64).ceil() as usize && run % 2 == 1),
                };
                let col = if on { RED } else { RED_DK };
                let sq = [(c.0, c.1), (c.0 + 4.0, c.1), (c.0 + 4.0, c.1 + 4.0), (c.0, c.1 + 4.0)];
                px::poly(arr, &grown(&sq, 1.0), INK, 0.7 * fade);
                px::poly(arr, &sq, col, fade);
            }
        }
        4 => {
            // the ring's floor tiles along the lane light up one by one
            let e = 0.3;
            let n = ((len) / e).ceil().max(1.0) as i64;
            let lit = if lock.is_some() {
                n
            } else {
                (u * n as f64).ceil() as i64
            };
            let mut seen: Vec<(i64, i64)> = Vec::new();
            for j in 0..n {
                let a = start + e * (j as f64 + 0.5);
                if a > len + 0.1 {
                    break;
                }
                let q = [from[0] + dir[0] * a, from[1] + dir[1] * a];
                let cell = ((q[0] / e).floor() as i64, (q[1] / e).floor() as i64);
                if seen.contains(&cell) {
                    continue;
                }
                seen.push(cell);
                let (x0, z0) = (cell.0 as f64 * e, cell.1 as f64 * e);
                let sq = [
                    bold::at(cam, x0 + 0.02, z0 + 0.02, 0.012),
                    bold::at(cam, x0 + e - 0.02, z0 + 0.02, 0.012),
                    bold::at(cam, x0 + e - 0.02, z0 + e - 0.02, 0.012),
                    bold::at(cam, x0 + 0.02, z0 + e - 0.02, 0.012),
                ];
                let on = j < lit;
                px::poly(
                    arr,
                    &sq,
                    if on { if blink { WHITE } else { RED } } else { RED_DK },
                    if on { 0.85 * fade } else { 0.35 },
                );
                px::polyline(arr, &[sq[0], sq[1], sq[2], sq[3], sq[0]], 1.0, INK, 0.6 * fade);
            }
        }
        5 => {
            // a dotted fold line, then a crease (a zig-zag) once it locks
            let reach = start + (len - start) * if lock.is_some() { 1.0 } else { bold::ease_out(u) };
            if lock.is_some() {
                let n = ((reach - start) / 0.12).ceil().max(2.0) as usize;
                let pts: Vec<P2> = (0..=n)
                    .map(|j| {
                        let a = start + (reach - 0.2 - start) * j as f64 / n as f64;
                        w(a, if j % 2 == 0 { 0.06 } else { -0.06 })
                    })
                    .collect();
                px::polyline(arr, &pts, 3.2, INK, 0.9 * fade);
                px::polyline(arr, &pts, 1.6, if blink { WHITE } else { RED }, fade);
            } else {
                let mut a = start;
                while a < reach - 0.2 {
                    let c = w(a, 0.0);
                    let c = (c.0.floor(), c.1.floor());
                    px::poly(
                        arr,
                        &[
                            (c.0 - 1.5, c.1 - 1.5),
                            (c.0 + 1.5, c.1 - 1.5),
                            (c.0 + 1.5, c.1 + 1.5),
                            (c.0 - 1.5, c.1 + 1.5),
                        ],
                        INK,
                        0.8,
                    );
                    px::poly(
                        arr,
                        &[
                            (c.0 - 0.5, c.1 - 0.5),
                            (c.0 + 0.5, c.1 - 0.5),
                            (c.0 + 0.5, c.1 + 0.5),
                            (c.0 - 0.5, c.1 + 0.5),
                        ],
                        PAPER,
                        1.0,
                    );
                    a += 0.11;
                }
            }
            let head = [
                w(reach, 0.0),
                w(reach - 0.22, 0.15),
                w(reach - 0.16, 0.0),
                w(reach - 0.22, -0.15),
            ];
            px::poly(arr, &grown(&head, 1.0), INK, 0.9 * fade);
            px::poly(arr, &head, if lock.is_some() { hot } else { PAPER }, fade);
        }
        _ => {
            // its shadow slides out along the floor first, a snake-shaped dark shape; its eyes light at the end
            let reach = if lock.is_some() {
                len
            } else {
                0.3 + (len - 0.3) * bold::ease_out(u)
            };
            let n = 16;
            let wig = |s: f64| 0.09 * dmath::sin(s * 9.0 - t * 14.0 + bid as f64) * (s / reach.max(1e-6)).min(1.0);
            let mut left = Vec::new();
            let mut right = Vec::new();
            for j in 0..=n {
                let s = start + (reach - start) * j as f64 / n as f64;
                let wd = 0.06 + 0.06 * (j as f64 / n as f64);
                left.push(w(s, wig(s) + wd));
                right.push(w(s, wig(s) - wd));
            }
            // the head: a wedge with a hood
            let hs = reach;
            left.push(w(hs - 0.1, wig(hs) + 0.24));
            left.push(w(hs + 0.08, wig(hs) + 0.2));
            left.push(w(hs + 0.3, wig(hs)));
            right.push(w(hs - 0.1, wig(hs) - 0.24));
            right.push(w(hs + 0.08, wig(hs) - 0.2));
            right.reverse();
            left.extend(right);
            px::poly(arr, &left, SHADE, 0.72 * fade);
            if lock.is_some() {
                for sd in [-0.06, 0.06] {
                    let c = w(hs + 0.14, wig(hs) + sd * 1.3);
                    let c = (c.0.floor(), c.1.floor());
                    px::poly(
                        arr,
                        &[
                            (c.0 - 1.0, c.1 - 1.0),
                            (c.0 + 1.0, c.1 - 1.0),
                            (c.0 + 1.0, c.1 + 1.0),
                            (c.0 - 1.0, c.1 + 1.0),
                        ],
                        if blink { WHITE } else { RED },
                        fade,
                    );
                }
            }
        }
    }
}

/// Each look's bite, where the head ends.
fn bite_fx<S: px::Surface + ?Sized>(img: &mut S, c: P2, age: f64, seed: u64, sty: u8) {
    let steel = [150.0, 170.0, 226.0];
    match sty {
        1 => {
            // a comic burst: it pops, holds two drawings, then shrinks
            let st = (age * 12.0).floor() / 12.0;
            if st < 0.25 {
                let r = if st < 0.09 { 13.0 } else { 11.0 - 30.0 * (st - 0.09) };
                let rot = if (st * 12.0) as i64 % 2 == 0 { 0.0 } else { 0.3 };
                let outer = px::star_points(c, r.max(3.0), r.max(3.0) * 0.55, 9, rot);
                px::poly(img, &grown(&outer, 1.6), INK, 1.0);
                px::poly(img, &outer, YELLOW, 1.0);
                let inner = px::star_points(c, r.max(3.0) * 0.6, r.max(3.0) * 0.33, 9, rot);
                px::poly(img, &inner, WHITE, 1.0);
            }
            squares(img, c, age, 0.35, 6, 20.0, seed, &[RED, WHITE], 2.0);
        }
        2 => {
            // triangles burst out and spin
            if age < 0.32 {
                let u = age / 0.32;
                for i in 0..7u64 {
                    let a = TAU * (i as f64 / 7.0 + 0.1 * px::rnd(seed + i, 71));
                    let r = 6.0 + 18.0 * bold::ease_out(u);
                    let q = (c.0 + dmath::cos(a) * r, c.1 + dmath::sin(a) * r * 0.85 + 10.0 * u * u);
                    let s = 4.0 * (1.0 - u) + 1.0;
                    let sp = a + age * 14.0;
                    let tri = [
                        (q.0 + dmath::cos(sp) * s, q.1 + dmath::sin(sp) * s),
                        (q.0 + dmath::cos(sp + 2.3) * s, q.1 + dmath::sin(sp + 2.3) * s),
                        (
                            q.0 + dmath::cos(sp + 4.0) * s * 0.6,
                            q.1 + dmath::sin(sp + 4.0) * s * 0.6,
                        ),
                    ];
                    px::poly(img, &grown(&tri, 0.8), INK, 1.0 - u);
                    px::poly(img, &tri, if i % 2 == 0 { WHITE } else { steel }, 1.0 - u);
                }
                if age < 0.1 {
                    let d = [(c.0, c.1 - 9.0), (c.0 + 7.0, c.1), (c.0, c.1 + 9.0), (c.0 - 7.0, c.1)];
                    px::poly(img, &grown(&d, 1.2), INK, 1.0);
                    px::poly(img, &d, WHITE, 1.0);
                }
            }
        }
        3 => {
            // an 8-bit pop: a blocky diamond that opens out, and pixel plus signs
            let st = (age * 8.0).floor();
            if st < 3.0 {
                let r = 4.0 + 5.0 * st;
                let cc = ((c.0 / 2.0).floor() * 2.0, (c.1 / 2.0).floor() * 2.0);
                for j in 0..(r as i64 / 2) {
                    for sgx in [-1.0, 1.0] {
                        for sgy in [-1.0, 1.0] {
                            let x = cc.0 + sgx * (j as f64 * 2.0);
                            let y = cc.1 + sgy * (r - j as f64 * 2.0);
                            let col = if st as i64 % 2 == 0 { WHITE } else { YELLOW };
                            px::poly(img, &[(x, y), (x + 2.0, y), (x + 2.0, y + 2.0), (x, y + 2.0)], col, 1.0);
                        }
                    }
                }
            }
            if age < 0.4 {
                for i in 0..5u64 {
                    let a = TAU * (i as f64 / 5.0 + px::rnd(seed + i, 81) * 0.1);
                    let r = 6.0 + (age * 8.0).floor() * 5.0;
                    let q = (
                        ((c.0 + dmath::cos(a) * r) / 2.0).floor() * 2.0,
                        ((c.1 + dmath::sin(a) * r) / 2.0).floor() * 2.0,
                    );
                    for (dx, dy) in [(0.0, 0.0), (2.0, 0.0), (-2.0, 0.0), (0.0, 2.0), (0.0, -2.0)] {
                        px::poly(
                            img,
                            &[
                                (q.0 + dx, q.1 + dy),
                                (q.0 + dx + 2.0, q.1 + dy),
                                (q.0 + dx + 2.0, q.1 + dy + 2.0),
                                (q.0 + dx, q.1 + dy + 2.0),
                            ],
                            RED,
                            1.0,
                        );
                    }
                }
            }
        }
        4 => {
            // cube debris: little shaded squares that tumble down
            if age < 0.45 {
                let u = age / 0.45;
                for i in 0..8u64 {
                    let a = TAU * (i as f64 / 8.0 + 0.12 * px::rnd(seed + i, 91));
                    let r = 4.0 + 20.0 * bold::ease_out(u);
                    let q = (
                        (c.0 + dmath::cos(a) * r).floor(),
                        (c.1 + dmath::sin(a) * r * 0.8 - 10.0 * u + 30.0 * u * u).floor(),
                    );
                    let s = (4.0 * (1.0 - 0.5 * u)).floor().max(2.0);
                    px::poly(
                        img,
                        &[
                            (q.0 - 1.0, q.1 - 1.0),
                            (q.0 + s + 1.0, q.1 - 1.0),
                            (q.0 + s + 1.0, q.1 + s + 1.0),
                            (q.0 - 1.0, q.1 + s + 1.0),
                        ],
                        INK,
                        1.0 - u * u,
                    );
                    px::poly(
                        img,
                        &[(q.0, q.1), (q.0 + s, q.1), (q.0 + s, q.1 + s), (q.0, q.1 + s)],
                        if i % 3 == 0 { RED } else { steel },
                        1.0 - u * u,
                    );
                    px::poly(
                        img,
                        &[(q.0, q.1), (q.0 + s, q.1), (q.0 + s, q.1 + 1.0), (q.0, q.1 + 1.0)],
                        WHITE,
                        1.0 - u * u,
                    );
                }
            }
            if age < 0.08 {
                let sq = [
                    (c.0 - 8.0, c.1 - 8.0),
                    (c.0 + 8.0, c.1 - 8.0),
                    (c.0 + 8.0, c.1 + 8.0),
                    (c.0 - 8.0, c.1 + 8.0),
                ];
                px::polyline(img, &[sq[0], sq[1], sq[2], sq[3], sq[0]], 2.0, WHITE, 1.0);
            }
        }
        5 => {
            // paper confetti: little triangles flutter down
            if age < 0.7 {
                let u = age / 0.7;
                for i in 0..10u64 {
                    let a = TAU * (i as f64 / 10.0 + 0.1 * px::rnd(seed + i, 101));
                    let r = 6.0 + 22.0 * bold::ease_out((u * 2.0).min(1.0));
                    let sway = 4.0 * dmath::sin(age * 18.0 + i as f64);
                    let q = (
                        c.0 + dmath::cos(a) * r + sway,
                        c.1 + dmath::sin(a) * r * 0.7 + 26.0 * u * u,
                    );
                    let sp = age * (8.0 + 4.0 * px::rnd(seed + i, 102)) + i as f64;
                    let s = 3.0;
                    let flip = dmath::cos(sp).abs().max(0.25);
                    let tri = [
                        (q.0 - s, q.1 - s * flip),
                        (q.0 + s, q.1 - s * flip * 0.4),
                        (q.0, q.1 + s * flip),
                    ];
                    px::poly(img, &grown(&tri, 0.8), INK, 1.0 - u);
                    px::poly(img, &tri, if i % 2 == 0 { PAPER } else { steel }, 1.0 - u);
                }
            }
            if age < 0.1 {
                let d = [(c.0, c.1 - 10.0), (c.0 + 4.0, c.1), (c.0, c.1 + 10.0), (c.0 - 4.0, c.1)];
                px::poly(img, &grown(&d, 1.0), INK, 1.0);
                px::poly(img, &d, PAPER, 1.0);
            }
        }
        _ => {
            // a white slash across the bite
            if age < 0.24 {
                let u = age / 0.24;
                let r = 16.0;
                let a0 = -2.5 + 0.4 * px::rnd(seed, 111);
                let sweep = 2.0 * bold::ease_out((u * 2.5).min(1.0));
                let pts: Vec<P2> = (0..=12)
                    .map(|j| {
                        let a = a0 + sweep * j as f64 / 12.0;
                        (c.0 + dmath::cos(a) * r, c.1 + dmath::sin(a) * r * 0.6)
                    })
                    .collect();
                let mut inner: Vec<P2> = (0..=12)
                    .map(|j| {
                        let a = a0 + sweep * j as f64 / 12.0;
                        let th = 4.0 * dmath::sin(PI * j as f64 / 12.0) * (1.0 - u);
                        (c.0 + dmath::cos(a) * (r - th), c.1 + dmath::sin(a) * (r - th) * 0.6)
                    })
                    .collect();
                inner.reverse();
                let mut shape = pts.clone();
                shape.extend(inner);
                px::poly(img, &grown(&shape, 1.0), NIGHT, 1.0 - u);
                px::poly(img, &shape, WHITE, 1.0 - u);
            }
            squares(img, c, age, 0.3, 5, 14.0, seed, &[RED, RIM], 2.0);
        }
    }
}

/// What a look adds along the lane while a cobra lunges.
fn lunge_fx(
    img: &mut Pic,
    cam: &Cam,
    look: &FluteLook,
    p: &PictureCtx,
    f: &FrameCtx<'_>,
    e: &Event,
    age: f64,
    sty: u8,
) {
    let bid = e.i(3);
    let (aim, len) = (e.f(4), e.f(5));
    let i = p.sim_i(e.t);
    let Some(from) = look.cobra_spot(p, i, bid) else { return };
    let pt = |s: f64, y: f64| {
        bold::at(
            cam,
            from[0] + dmath::cos(aim) * len * s,
            from[1] + dmath::sin(aim) * len * s,
            y,
        )
    };
    let steel = [150.0, 170.0, 226.0];
    let _ = f;
    match sty {
        2 => {
            // shards shed along the lunge, falling and spinning
            if age < 0.4 {
                let u = age / 0.4;
                for j in 0..7u64 {
                    let s = 0.2 + 0.7 * j as f64 / 6.0;
                    let born = 0.11 * s;
                    if age < born {
                        continue;
                    }
                    let a = age - born;
                    let side = if j % 2 == 0 { 1.0 } else { -1.0 };
                    let q0 = pt(s, 0.55);
                    let q = (
                        q0.0 + side * 10.0 * bold::ease_out(a / 0.3) * dmath::sin(aim + 1.2),
                        q0.1 + 22.0 * a * a / 0.09 * 0.3 + 4.0 * a,
                    );
                    let sz = 3.5 * (1.0 - u) + 1.0;
                    let sp = a * 16.0 + j as f64;
                    let tri = [
                        (q.0 + dmath::cos(sp) * sz, q.1 + dmath::sin(sp) * sz),
                        (q.0 + dmath::cos(sp + 2.2) * sz, q.1 + dmath::sin(sp + 2.2) * sz),
                        (
                            q.0 + dmath::cos(sp + 4.1) * sz * 0.7,
                            q.1 + dmath::sin(sp + 4.1) * sz * 0.7,
                        ),
                    ];
                    px::poly(img, &grown(&tri, 0.8), INK, 1.0 - u);
                    px::poly(img, &tri, if j % 3 == 0 { WHITE } else { steel }, 1.0 - u);
                }
            }
        }
        // a trail of empty cube outlines where it passed
        4 if age < 0.3 => {
            let u = age / 0.3;
            for j in 0..5 {
                let s = 0.15 + 0.17 * j as f64;
                let q = pt(s, 0.5);
                let q = (q.0.floor(), q.1.floor());
                let r = 3.0 + 2.0 * (1.0 - u);
                let sq = [
                    (q.0 - r, q.1 - r),
                    (q.0 + r, q.1 - r),
                    (q.0 + r, q.1 + r),
                    (q.0 - r, q.1 + r),
                ];
                px::polyline(
                    img,
                    &[sq[0], sq[1], sq[2], sq[3], sq[0]],
                    1.0,
                    WHITE,
                    (1.0 - u) * (0.4 + 0.12 * j as f64),
                );
            }
        }
        _ => {}
    }
}
