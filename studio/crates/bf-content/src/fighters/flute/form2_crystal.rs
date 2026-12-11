//! FLUTE's second form, the crystal look (Aedan's pick FV2, 2026-12-10): the charmed cobras drawn as flat-shaded
//! facets with hard corners, a hood fanned out of triangles and a diamond head; a low-poly wicker basket with the
//! coils tucked inside; a row of red chevrons on the floor while a cobra rears, marching once its lane locks;
//! shards shed along the lunge and burst from the bite, drawn over the hit's own flash; the thrown basket
//! tumbling in steps with brackets where it lands; hard-edged shadows. The same facets draw the turban
//! bodyguard, the blowpipe's darts, the dance's ribbons and the king (`crystal_*` below).

#![allow(clippy::too_many_arguments, clippy::needless_range_loop, clippy::type_complexity)]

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

// ---- colours
const INK: V3 = [16.0, 10.0, 28.0];
const MOUTH: V3 = [230.0, 48.0, 78.0];
const FANG: V3 = [255.0, 252.0, 240.0];
const WHITE: V3 = [255.0, 252.0, 244.0];
const RED: V3 = [240.0, 56.0, 60.0];
const BELLY: V3 = [240.0, 232.0, 210.0];
const SHADE: V3 = [24.0, 14.0, 40.0];
const MOUTH_DK: V3 = [24.0, 16.0, 30.0];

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

fn stroke<D: Paint>(fr: &mut D, a: P2, c: P2, w: f64, col: V3, z: f64) {
    fr.fill(&quad(a, c, w, w), col, z);
}

/// Where facets go: the 3D frame (sorted far to near by depth) or, through [`Flat`], the finished picture.
trait Paint {
    fn fill(&mut self, pts: &[P2], col: V3, z: f64);
}

impl Paint for Frame {
    fn fill(&mut self, pts: &[P2], col: V3, z: f64) {
        self.screen_poly(pts, col, Some(z));
    }
}

/// Facets for the finished picture: gathered, then painted far to near (larger `z` first, ties in order).
#[derive(Default)]
struct Flat {
    items: Vec<(f64, Vec<P2>, V3)>,
}

impl Paint for Flat {
    fn fill(&mut self, pts: &[P2], col: V3, z: f64) {
        self.items.push((z, pts.to_vec(), col));
    }
}

impl Flat {
    fn paint(mut self, img: &mut Pic, a: f64) {
        self.items.sort_by(|x, y| y.0.total_cmp(&x.0));
        for (_, pts, col) in &self.items {
            px::poly(img, pts, *col, a);
        }
    }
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

struct Geo {
    /// About how many facets the body is cut into.
    cut: usize,
    sp: Vec<P2>,
    hw: Vec<f64>,
    dz: Vec<f64>,
    ppu: Vec<f64>,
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
        cut: 9,
        neck: s.neck.clamp(2, n - 2),
        wide: s.hood * ppu[n - 1] > 1.6,
        hood: s.hood,
        sp,
        hw,
        dz,
        ppu,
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
    })
}

/// A snake laid out on the picture itself (the turban, a dart): `pts` tail to head in pixels, `hw` half-widths,
/// `near` how near each point is (higher is nearer, painted later), the hood's widest extra half-width in pixels
/// (0: none), the head's length in pixels, which way it points on the screen, how open its mouth is, and whether
/// the hood's pale front faces us.
#[allow(clippy::too_many_arguments)]
fn flat_geo(
    pts: Vec<P2>,
    hw: Vec<f64>,
    near: &[f64],
    cut: usize,
    neck: usize,
    hood: f64,
    head: f64,
    dir: P2,
    jaw: f64,
    front: bool,
) -> Option<Geo> {
    let n = pts.len();
    if n < 4 || hw.len() != n || near.len() != n {
        return None;
    }
    let dl = dmath::hypot(dir.0, dir.1).max(1e-6);
    let (hx, hy) = (dir.0 / dl, dir.1 / dl);
    let (mut cx, mut cy) = (-hy, hx);
    if cy < 0.0 {
        (cx, cy) = (-cx, -cy);
    }
    let open = jaw * 0.62;
    Some(Geo {
        cut,
        neck: neck.clamp(2, n - 1),
        wide: hood > 1.6,
        hood,
        hs: pts[n - 1],
        sp: pts,
        hw,
        dz: near.iter().map(|q| -q).collect(),
        ppu: vec![1.0; n],
        n,
        front,
        hx,
        hy,
        cx,
        cy,
        l: head,
        w: head * 0.46,
        open,
        lift: -open * 0.35,
        jaw,
        tongue: false,
    })
}

/// Paints a posed snake in crystal. A snake in its basket shows only what rises out of the basket's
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
    facets(fr, &g, &pl);
}

fn tongue<D: Paint>(fr: &mut D, g: &Geo, z: f64) {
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

// ================= the crystal snake

fn facets<D: Paint>(fr: &mut D, g: &Geo, pl: &Pal) {
    // a few hard corners: every few points of the body
    let stride = (g.n / g.cut.max(1)).max(1);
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
        fr.fill(&grown(&[left[i], left[i + 1], right[i + 1], right[i]], 1.6), INK, z(i));
    }
    let paint_seg = |fr: &mut D, i: usize| {
        let band = (m - 1 - i) % 3 == 1;
        let (lt, sh) = if band { (pl.band, pl.band_dk) } else { (pl.hi, pl.dk) };
        let mid = if band { pl.band } else { pl.mid };
        let seg = unit(sp[i], sp[i + 1]);
        let sn = (-seg.1, seg.0);
        let (top, bot) = if lit_k(sn) > 0.0 { (lt, sh) } else { (sh, lt) };
        // a ridge down the back: two facets, the lit one paler
        fr.fill(&[left[i], left[i + 1], sp[i + 1], sp[i]], top, z(i));
        fr.fill(&[sp[i], sp[i + 1], right[i + 1], right[i]], bot, z(i));
        // a third facet across the joint, to show the corner
        let c = (sp[i + 1].0, sp[i + 1].1);
        fr.fill(&[mix2(left[i + 1], c, 0.4), c, mix2(right[i + 1], c, 0.4)], mid, z(i));
    };
    for i in 0..neck_i.min(m - 1) {
        paint_seg(fr, i);
    }
    if g.wide {
        // the hood: a fan of triangles, alternately lit and dark
        let zh = g.zseg(g.neck.min(g.n - 2));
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
        fr.fill(&grown(&out, 1.8), INK, zh);
        let ctr = g.sp[(g.neck + (g.n - 1 - g.neck) * 2 / 3).min(g.n - 1)];
        let (face_lt, face_dk) = if g.front {
            (BELLY, mix(BELLY, pl.mid, 0.55))
        } else {
            (pl.hi, pl.dk)
        };
        for (side, pts) in [(0, &hl), (1, &hr)] {
            for i in 0..pts.len() - 1 {
                let lt = (i + side) % 2 == 0;
                fr.fill(&[ctr, pts[i], pts[i + 1]], if lt { face_lt } else { face_dk }, zh);
            }
            fr.fill(&[ctr, pts[0], g.sp[g.neck]], if g.front { face_dk } else { pl.mid }, zh);
        }
        if !g.front {
            // two dark facets for the hood's eye mark
            let j = (g.neck + (g.n - 1 - g.neck) / 2).min(g.n - 1);
            let off = g.hood_px(j) * 0.55;
            for sg in [-1.0, 1.0] {
                let q = add(g.sp[j], g.nrm(j), off * sg);
                let r = (g.hood_px(j) * 0.28).max(1.4);
                fr.fill(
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
        fr.fill(&grown(&[b, jt, rgt], 1.6), INK, zz);
        fr.fill(&[c, jt, t], MOUTH, zz);
        fr.fill(&[b, jt, g.place(0.4, 0.9, g.open)], BELLY, zz);
    }
    fr.fill(&grown(&[b, lft, t, rgt], 1.8), INK, zz);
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
        fr.fill(&[a, q, c], col, zz);
    }
    if g.jaw > 0.3 {
        let a = g.place(0.9, 0.3, g.lift);
        stroke(fr, a, (a.0 + g.cx * g.l * 0.35, a.1 + g.cy * g.l * 0.35), 0.8, FANG, zz);
    }
    for q in g.eyes() {
        let q = (q.0.floor(), q.1.floor());
        fr.fill(
            &[
                (q.0 - 1.5, q.1 - 1.5),
                (q.0 + 1.5, q.1 - 1.5),
                (q.0 + 1.5, q.1 + 1.5),
                (q.0 - 1.5, q.1 + 1.5),
            ],
            INK,
            zz,
        );
        fr.fill(
            &[
                (q.0 - 0.5, q.1 - 0.5),
                (q.0 + 1.0, q.1 - 0.5),
                (q.0 + 1.0, q.1 + 1.0),
                (q.0 - 0.5, q.1 + 1.0),
            ],
            pl.eye,
            zz,
        );
    }
    tongue(fr, g, zz);
}

fn mix2(a: P2, b: P2, k: f64) -> P2 {
    (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)
}

// ================= the basket

/// The new basket: flat-shaded wicker in a brick weave, a bright rim and a dark mouth.
pub(super) fn basket(fr: &mut Frame, cam: &Cam, cx: f64, cz: f64, k: f64, inside: Option<bool>) {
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
    // a loop of the snake lies in the dark, round the neck that rises (the king's banded in gold); an empty
    // basket is dark
    let loops: &[(f64, V3)] = match inside {
        None => &[],
        Some(false) => &[(0.58, [70.0, 78.0, 130.0]), (0.5, [126.0, 144.0, 200.0])],
        Some(true) => &[
            (0.66, GOLD_DK),
            (0.6, [96.0, 104.0, 150.0]),
            (0.5, GOLD),
            (0.42, [132.0, 142.0, 184.0]),
        ],
    };
    for (j, &(rad, col)) in loops.iter().enumerate() {
        fr.poly(cam, &ring(r * rad, h + 0.006 + 0.001 * j as f64), col, true);
    }
    if inside.is_some() {
        fr.poly(cam, &ring(r * 0.3, h + 0.012), MOUTH_DK, true);
    }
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
    pub(super) fn crystal_floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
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
                        warn(arr, cam, from, dir, (d - 0.3).max(0.4), u, None);
                    }
                }
                "fx_aim" if age < e.f(8) + 0.12 => {
                    let secs = e.f(8);
                    let (a, aim, len) = ([e.f(4), e.f(5)], e.f(6), e.f(7));
                    let lock = age / secs.max(1e-6);
                    warn(arr, cam, a, [dmath::cos(aim), dmath::sin(aim)], len, 1.0, Some(lock));
                }
                _ => {}
            }
        }
    }

    /// Over the hit's own flash and the HP ring, which would cover them: each look's bite and the fang marks.
    pub(super) fn crystal_post(&self, p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let foe = drawn.iter().find(|d| d.k != k).copied();
        let seed = |e: &Event| (e.t * 1000.0) as u64;
        for e in recent(p, k, t, 0.5) {
            // the king's bite: a burst of gold crystal off the enemy
            let age = t - e.t;
            if e.kind == "hit"
                && bold::how(e) == "king"
                && let Some(d) = foe
            {
                if age < 0.1 {
                    flash(img, d.s, d.rp * 0.9, 1.0);
                }
                shards(
                    img,
                    d.s,
                    age,
                    0.45,
                    12,
                    d.rp * 3.2,
                    seed(e),
                    &[GOLD, WHITE, GOLD_DK],
                    5.0,
                );
            }
        }
        for e in recent(p, k, t, 1.0) {
            let age = t - e.t;
            if e.kind != "fx_bite" || age >= 0.7 || e.i(4) != 1 {
                continue;
            }
            let c = bold::at(cam, e.f(5), e.f(6), 0.5);
            bite_fx(img, c, age, seed(e));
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

    /// FC8, after the K.O. when the Flute has won: the turban cobra rears up and every cobra hisses at us.
    pub(super) fn crystal_finish(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if p.win != self.k || !p.t_ko.is_finite() || f.t < p.t_hs {
            return;
        }
        let fin = self.finish_k(p, f.t);
        let me = drawn.iter().find(|d| d.k == self.k);
        if let Some(d) = me {
            let tb = Turban {
                win: fin,
                ..Turban::default()
            };
            turban(img, d, f.t, self.beat, &super::snake::cobra(), &tb);
        }
        if fin > 0.6 {
            for c in self.cobs(p, f) {
                let (_, sn, _) = self.snake_at(p, f, c);
                let q = f.cam.wp(&[sn.tip])[0];
                // as big as the turban's
                let reach = me.map_or(24.0, |d| d.rp * 1.3);
                hiss(img, q, f.t + c.bid as f64 * 0.07, self.beat, reach);
            }
        }
    }

    /// The marks on the finished picture: a missed bite, a thrown basket.
    pub(super) fn crystal_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let seed = |e: &Event| (e.t * 1000.0) as u64;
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
                    lunge_fx(img, cam, self, p, e, age);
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
fn warn(arr: &mut Img<f32>, cam: &Cam, from: W2, dir: W2, len: f64, u: f64, lock: Option<f64>) {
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
    let start = 0.32;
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

/// Each look's bite, where the head ends.
fn bite_fx<S: px::Surface + ?Sized>(img: &mut S, c: P2, age: f64, seed: u64) {
    let steel = [150.0, 170.0, 226.0];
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

/// What a look adds along the lane while a cobra lunges.
fn lunge_fx(img: &mut Pic, cam: &Cam, look: &FluteLook, p: &PictureCtx, e: &Event, age: f64) {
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

// ================= the rest of the Flute in crystal: the turban, the darts, the dance's ribbons, shards, the hiss

const GOLD: V3 = [255.0, 204.0, 72.0];
const GOLD_DK: V3 = [196.0, 120.0, 30.0];

/// What the turban cobra is doing.
#[derive(Clone, Copy, Default)]
pub(super) struct Turban {
    /// Its tell: 0 calm, 1 it has seen something (the hood flares, the eyes go red).
    pub up: f64,
    /// A strike: where its head goes on the screen, and how far out it is (0 to 1).
    pub strike: Option<(P2, f64)>,
    /// How far it has ducked from a hit (0 to 1).
    pub duck: f64,
    /// How far it has risen for the win (0 to 1).
    pub win: f64,
}

/// FC1, the bodyguard: a crystal cobra coiled round the top of the ball like a turban, one and three quarter
/// turns rising to the back, its neck up out of the coil and its hood spread over the ball, facing us. It sways
/// in time (a sway each beat, FC5), ducks when the Flute is hit (FC6), lunges out to guard, and rears up and
/// hisses when the Flute wins (FC8).
pub(super) fn turban(img: &mut Pic, d: &DrawnBall, t: f64, beat: f64, k: &Kind, tb: &Turban) {
    let (cx, cy, rp) = (d.s.0, d.s.1, d.rp);
    let w = (rp * 0.2).max(3.0);
    let (mut pts, mut hw, mut near) = (Vec::new(), Vec::new(), Vec::new());
    let turns = 1.3;
    let nc = 20;
    for j in 0..nc {
        let v = j as f64 / (nc - 1) as f64;
        // from the tail at the front, once round and up, to the back (up on the screen), where the neck leaves
        let a = 1.5 * PI - (1.0 - v) * turns * TAU;
        let r = rp * (0.8 - 0.36 * v);
        let y = cy - rp * (0.5 + 0.5 * v);
        pts.push((cx + r * dmath::cos(a), y + r * 0.44 * dmath::sin(a)));
        hw.push(w * (0.3 + 0.7 * (v * 3.0).min(1.0)));
        near.push(v + 0.4 * dmath::sin(a));
    }
    // the neck: up from the coil to the head, which sways a beat each way at rest
    let out = tb.strike.map_or(0.0, |q| q.1);
    let sway = dmath::sin(PI * t / beat.max(1e-6) + 0.5 * PI) * rp * 0.2 * (1.0 - tb.up) * (1.0 - tb.win * 0.6);
    let rest = (
        cx + sway,
        cy - rp * (2.35 + 0.3 * tb.up + 0.25 * tb.win - 0.9 * tb.duck),
    );
    let head = tb.strike.map_or(rest, |(q, o)| {
        (rest.0 + (q.0 - rest.0) * o, rest.1 + (q.1 - rest.1) * o)
    });
    let root = pts[nc - 1];
    let nn = 12;
    for j in 1..=nn {
        let s = j as f64 / nn as f64;
        // a gentle S: up from the root and out to one side, then back over to the head
        let ctrl = (root.0 - rp * 0.4, root.1 + (head.1 - root.1) * 0.55);
        let q0 = (root.0 + (ctrl.0 - root.0) * s, root.1 + (ctrl.1 - root.1) * s);
        let q1 = (ctrl.0 + (head.0 - ctrl.0) * s, ctrl.1 + (head.1 - ctrl.1) * s);
        pts.push((q0.0 + (q1.0 - q0.0) * s, q0.1 + (q1.1 - q0.1) * s));
        hw.push(w * (0.95 - 0.2 * s));
        near.push(2.0 + s);
    }
    let n = pts.len();
    let dir = if out > 0.0 {
        let a = unit(pts[n - 3], pts[n - 1]);
        (a.0 * out, 1.0 - out + a.1 * out)
    } else {
        (0.0, 1.0)
    };
    let hood = rp * (0.6 + 0.2 * tb.up + 0.2 * tb.win) * (1.0 - 0.7 * out) * (1.0 - 0.55 * tb.duck);
    let jaw = out.max(tb.win).max(if tb.up > 0.6 { 0.5 } else { 0.0 });
    // when the Flute wins it turns its pale hood front to us, like the cobras, and its eyes go red
    let front = tb.win > 0.5;
    let Some(g) = flat_geo(pts, hw, &near, 22, nc + 4, hood, rp * 0.5, dir, jaw, front) else {
        return;
    };
    let glow = if out > 0.0 {
        0.45
    } else {
        (0.4 * tb.up).max(0.4 * tb.win)
    };
    let mut fl = Flat::default();
    facets(&mut fl, &g, &pal(k, glow));
    fl.paint(img, 1.0);
    if tb.win > 0.5 {
        hiss(img, g.place(0.9, 0.0, g.lift), t, beat, rp * 1.3);
    }
}

/// FC7, a blowpipe dart: a little pale crystal snake, mouth open. `pts` head first, `w` pixels thick.
pub(super) fn dart(img: &mut Pic, pts: &[P2], w: f64) {
    let n = pts.len();
    if n < 4 {
        return;
    }
    let body: Vec<P2> = pts.iter().rev().copied().collect();
    let hw: Vec<f64> = (0..n)
        .map(|j| w * 0.5 * (0.35 + 0.65 * j as f64 / (n - 1) as f64))
        .collect();
    let near: Vec<f64> = (0..n).map(|j| j as f64).collect();
    let dir = unit(body[n - 2], body[n - 1]);
    let Some(g) = flat_geo(body, hw, &near, 6, n - 1, 0.0, w * 1.5, dir, 0.7, false) else {
        return;
    };
    let pl = Pal {
        hi: WHITE,
        mid: [214.0, 224.0, 248.0],
        dk: [140.0, 150.0, 204.0],
        band: [70.0, 76.0, 126.0],
        band_dk: [44.0, 48.0, 96.0],
        eye: RED,
    };
    let mut fl = Flat::default();
    facets(&mut fl, &g, &pl);
    fl.paint(img, 1.0);
}

/// FC7, the dance: a crystal ribbon along `pts`, a flat band that twists (its light and dark faces in turn) with
/// an ink edge. `shut`: it has been pulled tight for the strike, and goes red.
pub(super) fn ribbon(img: &mut Pic, pts: &[P2], hw: f64, ph: f64, shut: bool, a: f64) {
    let n = pts.len();
    if n < 2 || a <= 0.0 {
        return;
    }
    let (lt, dk) = if shut {
        (RED, [150.0, 24.0, 40.0])
    } else {
        (GOLD, GOLD_DK)
    };
    let wid = |i: usize| hw * (0.3 + 0.7 * dmath::cos(i as f64 * 0.9 + ph).abs());
    let face = |i: usize| dmath::cos(i as f64 * 0.9 + ph + 0.45) >= 0.0;
    for i in 0..n - 1 {
        px::poly(img, &grown(&quad(pts[i], pts[i + 1], wid(i), wid(i + 1)), 1.3), INK, a);
    }
    for i in 0..n - 1 {
        let q = quad(pts[i], pts[i + 1], wid(i), wid(i + 1));
        px::poly(img, &q, if face(i) { lt } else { dk }, a);
        if face(i) {
            // a glint down the light face
            px::line(img, mix2(q[0], q[3], 0.3), mix2(q[1], q[2], 0.3), 1.0, WHITE, 0.7 * a);
        }
    }
}

/// Crystal shards bursting out of `c` and falling: `n` of them, `reach` pixels, spinning, in `cols` in turn.
#[allow(clippy::too_many_arguments)]
pub(super) fn shards<S: px::Surface + ?Sized>(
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
    if !(0.0..life).contains(&age) || cols.is_empty() {
        return;
    }
    let u = age / life;
    for i in 0..n {
        let a = TAU * (i as f64 / n as f64 + 0.12 * px::rnd(seed + i, 71));
        let r = reach * (0.25 + 0.75 * bold::ease_out(u)) * (0.7 + 0.3 * px::rnd(seed + i, 72));
        let q = (
            c.0 + dmath::cos(a) * r,
            c.1 + dmath::sin(a) * r * 0.85 + 0.45 * reach * u * u,
        );
        let s = size * (1.0 - 0.7 * u) + 1.0;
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
        px::poly(img, &tri, cols[(i as usize) % cols.len()], 1.0 - u);
    }
}

/// A white crystal diamond that flashes at `c`, `r` pixels tall.
pub(super) fn flash<S: px::Surface + ?Sized>(img: &mut S, c: P2, r: f64, a: f64) {
    let d = [
        (c.0, c.1 - r),
        (c.0 + r * 0.75, c.1),
        (c.0, c.1 + r),
        (c.0 - r * 0.75, c.1),
    ];
    px::poly(img, &grown(&d, 1.2), INK, a);
    px::poly(img, &d, WHITE, a);
}

/// FC8, the hiss: white sound arcs, `(( ))`, that spread out to both sides of the mouth at `c` (the heads face
/// us), a puff each half beat, `reach` pixels out.
pub(super) fn hiss(img: &mut Pic, c: P2, t: f64, beat: f64, reach: f64) {
    for lag in [0.0, 0.5] {
        let ph = (t / (0.5 * beat).max(1e-6) + lag).fract();
        let a = 1.0 - ph * ph * ph;
        let r = reach * (0.6 + 0.6 * ph);
        let th = (reach * 0.09).max(1.6);
        for side in [0.0, PI] {
            let arc = |rad: f64| -> Vec<P2> {
                (0..=6)
                    .map(|j| {
                        let u = side + 0.18 + 0.75 * (j as f64 / 6.0 - 0.5);
                        (c.0 + rad * dmath::cos(u), c.1 + rad * 0.8 * dmath::sin(u))
                    })
                    .collect()
            };
            let mut band = arc(r + th);
            band.extend(arc(r).into_iter().rev());
            px::poly(img, &grown(&band, 1.3), INK, a);
            px::poly(img, &band, WHITE, a);
        }
    }
}
