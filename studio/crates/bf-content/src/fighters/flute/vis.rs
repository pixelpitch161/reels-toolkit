//! FLUTE's rework, the looks: a few treatments of each picked attack, and of the snakes themselves, switched by
//! the lab codes that begin with `W` (the engine's workbench passes them on in its `fx_look` event). None of them
//! changes a fight: the same events, the same damage, the same K.O.
//!
//! - `WS` the snake itself: 1 the charmed cobra, 2 the heavyweight, 3 quicksilver ([`super::snake`]).

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Value;
use bf_picture::bold;
use bf_picture::bold::floor;
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::lab::{CHARM, P2, RED, W2, fl, floor_line, lerp, on_ball, recent, spark, world_arc};
use super::snake::{self, In, Kind, Snake};
use super::{BASKET_H, BASKET_R, Cobra, FluteLook, SILVER, WICKER, WICKER_DK, WICKER_HI};

const MOUTH: V3 = [226.0, 52.0, 84.0];
const GOLD: V3 = [255.0, 204.0, 72.0];

/// A small snake drawn flat on the finished picture along `pts`, head first, `w` pixels thick.
fn worm(img: &mut Pic, pts: &[P2], w: f64, k: &Kind, head: bool, open: bool) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    px::polyline(img, pts, w + 2.4, k.ink, 1.0);
    for j in 0..n - 1 {
        let col = if (j / 2) % 2 == 0 { k.dorsal } else { k.band };
        let wj = if head {
            (w * (1.0 - 0.55 * j as f64 / n as f64)).max(1.2)
        } else {
            w
        };
        px::line(img, pts[j], pts[j + 1], wj, col, 1.0);
    }
    if !head {
        return;
    }
    let (a, b) = (pts[0], pts[1]);
    let l = dmath::hypot(a.0 - b.0, a.1 - b.1).max(1e-6);
    let (ux, uy) = ((a.0 - b.0) / l, (a.1 - b.1) / l);
    let at = |f: f64, s: f64| (a.0 + (ux * f - uy * s) * w, a.1 + (uy * f + ux * s) * w);
    if open {
        px::ink_poly(
            img,
            &[at(-0.5, 0.3), at(0.5, 1.2), at(1.9, 1.25), at(0.5, 0.25)],
            k.dorsal,
            1.0,
        );
        px::ink_poly(
            img,
            &[at(-0.5, -0.3), at(0.5, -1.2), at(1.9, -1.25), at(0.5, -0.25)],
            k.belly,
            1.0,
        );
        px::poly(img, &[at(0.3, 0.0), at(1.7, 0.85), at(1.7, -0.85)], MOUTH, 1.0);
    } else {
        px::ink_poly(
            img,
            &[
                at(-0.5, 0.85),
                at(0.8, 1.05),
                at(1.9, 0.3),
                at(1.9, -0.3),
                at(0.8, -1.05),
                at(-0.5, -0.85),
            ],
            k.dorsal,
            1.0,
        );
    }
    for sd in [0.5, -0.5] {
        px::disc(img, at(0.55, sd * if open { 1.5 } else { 1.0 }), 0.9, k.eye, 1.0);
    }
}

fn unit2(a: P2, b: P2) -> P2 {
    let l = dmath::hypot(b.0 - a.0, b.1 - a.1).max(1e-6);
    ((b.0 - a.0) / l, (b.1 - a.1) / l)
}

/// A wicker basket drawn flat on the finished picture, `rp` pixels across its mouth, turned by `rot`.
fn basket_px(img: &mut Pic, c: P2, rp: f64, rot: f64, a: f64) {
    let (cr, sr) = (dmath::cos(rot), dmath::sin(rot));
    let at = |x: f64, y: f64| (c.0 + (x * cr - y * sr) * rp, c.1 + (x * sr + y * cr) * rp);
    px::ink_poly(
        img,
        &[at(-1.0, -0.62), at(1.0, -0.62), at(0.7, 0.85), at(-0.7, 0.85)],
        WICKER,
        a,
    );
    for (y, w) in [(-0.2, 0.9), (0.25, 0.8)] {
        px::line(img, at(-w, y), at(w, y), 1.4, WICKER_DK, a);
    }
    for x in [-0.45, 0.0, 0.45] {
        px::line(img, at(x * 1.2, -0.55), at(x * 0.9, 0.8), 1.0, WICKER_DK, 0.7 * a);
    }
    px::ink_line(img, at(-1.08, -0.7), at(1.08, -0.7), (rp * 0.3).max(2.0), WICKER_HI, a);
}

/// Dashes along the screen line from `a` to `b`: `on` pixels drawn, `off` skipped, sliding by `slide`.
#[allow(clippy::too_many_arguments)]
fn dashes(img: &mut Pic, a: P2, b: P2, on: f64, off: f64, slide: f64, w: f64, col: V3, al: f64, ink: bool) {
    let l = dmath::hypot(b.0 - a.0, b.1 - a.1);
    if l < 1.0 {
        return;
    }
    let (ux, uy) = ((b.0 - a.0) / l, (b.1 - a.1) / l);
    let mut s = (slide % (on + off)) - (on + off);
    while s < l {
        let (s0, s1) = (s.max(0.0), (s + on).min(l));
        if s1 > s0 + 0.5 {
            let (p0, p1) = ((a.0 + ux * s0, a.1 + uy * s0), (a.0 + ux * s1, a.1 + uy * s1));
            if ink {
                px::ink_line(img, p0, p1, w, col, al);
            } else {
                px::line(img, p0, p1, w, col, al);
            }
        }
        s += on + off;
    }
}

/// A ribbon in the air from `a` to `b` on the screen: it sags by `sag` pixels and a wave of `amp` runs down it.
fn ribbon(a: P2, b: P2, sag: f64, amp: f64, ph: f64) -> Vec<P2> {
    let (ux, uy) = unit2(a, b);
    (0..=18)
        .map(|j| {
            let s = f64::from(j) / 18.0;
            let env = 4.0 * s * (1.0 - s);
            let wv = amp * env * dmath::sin(s * PI * 3.0 - ph);
            (
                a.0 + (b.0 - a.0) * s - uy * wv,
                a.1 + (b.1 - a.1) * s + ux * wv + sag * env,
            )
        })
        .collect()
}

/// How much bigger than the starter's the reworked baskets and snakes are.
pub(super) const BIG: f64 = 1.4;

/// Which treatment of each thing this fight shows (0: the plain first picture).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Vis {
    pub snake: i64,
    pub strike: i64,
    pub toss: i64,
    pub guard: i64,
    pub pipe: i64,
    pub dance: i64,
    pub king: i64,
}

impl Vis {
    /// Reads the codes out of the workbench's `fx_look` event.
    pub(super) fn read(p: &PictureCtx, k: usize) -> Vis {
        let mut v = Vis::default();
        let Some(e) = p.rec.events.iter().find(|e| e.kind == "fx_look" && e.who() == Some(k)) else {
            return v;
        };
        let Some(Value::Str(codes)) = e.fields.get(1) else {
            return v;
        };
        for c in codes.split(',') {
            let n = c.get(2..).and_then(|d| d.parse::<i64>().ok()).unwrap_or(0);
            match c.get(..2) {
                Some("WS") => v.snake = n,
                Some("WA") => v.strike = n,
                Some("WB") => v.toss = n,
                Some("WG") => v.guard = n,
                Some("WT") => v.pipe = n,
                Some("WD") => v.dance = n,
                Some("WK") => v.king = n,
                _ => {}
            }
        }
        // every attack's treatment is drawn on the new snakes
        if v.snake == 0 && v != Vis::default() {
            v.snake = 1;
        }
        v
    }
}

/// A crown on a head at `h`, for a snake of size `s`.
pub(super) fn crown(fr: &mut Frame, cam: &Cam, h: V3, s: f64) {
    let o = cam.wp(&[h, [h[0] + 1.0, h[1], h[2]], [h[0], h[1], h[2] + 1.0]]);
    let (ax, az) = (o[2].1 - o[0].1, -(o[1].1 - o[0].1));
    let m = dmath::hypot(ax, az).max(1e-6);
    let sgn = if (o[1].0 - o[0].0) * ax + (o[2].0 - o[0].0) * az < 0.0 {
        -1.0
    } else {
        1.0
    };
    let (rx, rz) = (sgn * ax / m, sgn * az / m);
    let (w, y0, hh) = (0.085 * s, h[1] + 0.07 * s, 0.085 * s);
    let at = |u: f64, v: f64| [h[0] + rx * w * u, y0 + hh * v, h[2] + rz * w * u];
    let crown = [
        at(-1.0, 0.0),
        at(-1.15, 1.0),
        at(-0.5, 0.45),
        at(0.0, 1.15),
        at(0.5, 0.45),
        at(1.15, 1.0),
        at(1.0, 0.0),
    ];
    bold::outlined_poly(fr, cam, &crown, bold::GOLD);
    for u in [-1.15, 0.0, 1.15] {
        bold::blob(
            fr,
            cam,
            at(u, if u == 0.0 { 1.2 } else { 1.05 }),
            0.015 * s,
            bold::WHITE,
        );
    }
}

impl FluteLook {
    /// The king cobra's own kind, by its treatment.
    fn king_kind(&self) -> Kind {
        let mut k = snake::kind(self.vis.snake);
        k.thick = k.thick.max(0.095);
        k.hood = k.hood.max(0.32);
        k.coils = 2.0;
        match self.vis.king {
            1 => {
                // the emperor: steel and gold
                k.dorsal = [132.0, 142.0, 184.0];
                k.band = GOLD;
                k.band_frac = 0.3;
                k.rim = Some(GOLD);
                k.eye = GOLD;
            }
            2 => {
                // the golden idol
                k.dorsal = [255.0, 206.0, 84.0];
                k.band = [208.0, 140.0, 36.0];
                k.belly = [255.0, 240.0, 170.0];
                k.mark = [150.0, 90.0, 20.0];
                k.eye = [255.0, 50.0, 80.0];
                k.rim = Some([255.0, 250.0, 220.0]);
                k.hi = [255.0, 255.0, 240.0];
            }
            3 => {
                // the shadow king
                k.dorsal = [36.0, 30.0, 56.0];
                k.band = CHARM;
                k.band_frac = 0.14;
                k.belly = [70.0, 62.0, 104.0];
                k.mark = CHARM;
                k.eye = CHARM;
                k.rim = Some(CHARM);
                k.hi = [110.0, 104.0, 150.0];
                k.ink = [6.0, 4.0, 12.0];
            }
            _ => {}
        }
        k
    }

    /// Cobra `c` as the new snakes pose it: its kind, its body, and how lit up it is.
    pub(super) fn snake_at(&self, p: &PictureCtx, f: &FrameCtx<'_>, c: &Cobra) -> (Kind, Snake, f64) {
        let t = f.t;
        let tk = t.min(p.t_ko);
        let sz = self.size_of(c.bid);
        let king = sz >= 2.2;
        let mut kind = if king {
            self.king_kind()
        } else {
            snake::kind(self.vis.snake)
        };
        let size = BIG * sz.min(1.9);
        // the dance, in step: they all sway together, on the beat
        let in_step = self.vis.dance == 1 && self.dance_on(p, tk).is_some();
        if in_step {
            kind.snap = true;
            kind.sway_beats = 2.0;
            kind.sway *= 1.5;
        }
        let rise_t = self.beat * self.rise;
        let mut t_drop = c.t_drop;
        if c.bk < 0.98 && t > t_drop + rise_t {
            t_drop = t - rise_t * c.bk.max(0.0);
        }
        let lv = if c.bid < 100 { self.swat_level(c.bid, tk) } else { 1.0 };
        if lv < 1.0 && t > t_drop + rise_t {
            t_drop = t - rise_t * lv;
        }
        let u = ((t - t_drop) / rise_t.max(1e-6)).clamp(0.0, 1.0);
        let rise = u * u * (3.0 - 2.0 * u);
        let t_pose = if c.strike.is_some() {
            bold::hold_time(p, self.k, &["fang", "corner_fang", "dance_fang", "king"], t)
        } else {
            t
        };
        let (out, going, tgt) = match c.strike {
            Some((t0, t_hit, t_end, a, len)) => {
                let going = t_pose < t_hit;
                let out = if going {
                    bold::ease_out((t_pose - t0) / (t_hit - t0).max(1e-6))
                } else {
                    (1.0 - (t_pose - t_hit) / (t_end - t_hit).max(1e-6)).max(0.0)
                };
                (
                    out,
                    going,
                    [c.cp[0] + dmath::cos(a) * len, c.cp[1] + dmath::sin(a) * len, R * 0.85],
                )
            }
            None => (0.0, false, [0.0; 3]),
        };
        let since = self
            .strikes
            .get(&c.bid)
            .and_then(|v| v.iter().rev().find(|q| q.2 <= tk))
            .map_or(99.0, |q| tk - q.2);
        let rear = match c.strike {
            Some(_) if going => 1.0,
            Some(_) => 0.0,
            None => {
                let soon = self
                    .strikes
                    .get(&c.bid)
                    .and_then(|v| v.iter().find(|q| q.0 > tk && q.0 <= tk + 0.24))
                    .map_or(0.0, |q| 1.0 - (q.0 - tk) / 0.24);
                self.rear_k(c.bid, tk).max(soon)
            }
        };
        let away = dmath::hypot(c.cp[0] - c.home[0], c.cp[1] - c.home[1]) > 0.05;
        let mut trail: Vec<W2> = Vec::new();
        let mut moving = 0.0;
        if away {
            let (mut last, mut left, mut i) = (c.cp, 1.5 * size, f.i);
            while left > 0.0 && i >= 2 && f.i - i < 500 {
                i -= 2;
                let Some(q) = self.cobra_spot(p, i, c.bid) else { break };
                let d = dmath::hypot(q[0] - last[0], q[1] - last[1]);
                if d > 0.04 {
                    left -= d;
                    trail.push(q);
                    last = q;
                }
            }
            if let Some(q) = self.cobra_spot(p, f.i.saturating_sub(6), c.bid) {
                moving = (dmath::hypot(q[0] - c.cp[0], q[1] - c.cp[1]) / 0.1).clamp(0.0, 1.0);
            }
        }
        let wide = BIG * sz.min(1.7) * c.bk.min(1.0);
        let (y0, rim) = if away {
            (0.035, 0.0)
        } else {
            (BASKET_H * 0.9 * wide, BASKET_R * wide * 0.8)
        };
        let mut glow = match c.strike {
            Some(q) if t < q.1 + 0.12 => 0.45,
            _ => 0.15 * rear,
        };
        if t >= p.t_solo - 0.8 {
            glow = glow.max(0.6 * p.solo_env(t));
        }
        let sn = snake::pose(
            &kind,
            &In {
                at: c.cp,
                y0,
                rim,
                aim: c.aim,
                t: t_pose,
                beat: self.beat,
                seed: if in_step { 0.0 } else { c.bid as f64 },
                rise: rise * c.bk.min(1.0),
                rear,
                out,
                going,
                tgt,
                since,
                size,
                trail: &trail,
                moving,
            },
        );
        (kind, sn, glow)
    }

    /// Draws cobra `c` the new way.
    pub(super) fn vis_cobra(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, c: &Cobra) {
        let (kind, sn, glow) = self.snake_at(p, f, c);
        let hot = self.vis.dance == 2 && self.dance_on(p, f.t.min(p.t_ko)).is_some();
        snake::draw(fr, f.cam, &kind, &sn, glow, hot);
        if self.size_of(c.bid) >= 2.2 && sn.size > 1.2 {
            crown(fr, f.cam, sn.head, sn.size);
        }
    }

    /// The new snakes' shadows on the floor: under the raised head, so its height can be read.
    pub(super) fn vis_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if self.vis.snake == 0 {
            return;
        }
        let t = c.t.min(p.t_ko);
        let i = p.sim_i(t);
        let foe = p.run.p(i, 1 - self.k);
        for (bid, b) in &self.baskets {
            let k_in = Self::basket_k(b, t);
            if k_in < 0.5 || t < b.t_drop + self.beat * self.rise * 0.6 {
                continue;
            }
            let at = self.cobra_spot(p, i, *bid).unwrap_or(b.home);
            let size = BIG * self.size_of(*bid).min(1.9);
            let aim = dmath::atan2(foe[1] - at[1], foe[0] - at[0]);
            let mut q = [
                at[0] + dmath::cos(aim) * 0.2 * size,
                at[1] + dmath::sin(aim) * 0.2 * size,
            ];
            if let Some((t0, t_hit, t_end, a, len)) = self.strike_at(*bid, t) {
                let out = if t < t_hit {
                    (t - t0) / (t_hit - t0).max(1e-6)
                } else {
                    (1.0 - (t - t_hit) / (t_end - t_hit).max(1e-6)).max(0.0)
                };
                q = [at[0] + dmath::cos(a) * len * out, at[1] + dmath::sin(a) * len * out];
            }
            floor::shade(ic, c, q[0], q[1], 0.2 * size, 0.3);
        }
        for e in recent(p, self.k, t, 9.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                // the strike's shadow goes first: it creeps from the basket to the enemy, then lies down the lane
                "fx_rear" if self.vis.strike == 1 && age < e.f(4) => {
                    if let Some(from) = self.cobra_spot(p, i, e.i(3)) {
                        let u = age / e.f(4).max(1e-6);
                        for j in 1..=18 {
                            let q = lerp(from, foe, 0.95 * u * f64::from(j) / 18.0);
                            floor::shade(ic, c, q[0], q[1], 0.17, 0.2);
                        }
                    }
                }
                "fx_aim" if self.vis.strike == 1 && age < e.f(8) + 0.1 => {
                    let (ca, sa) = (dmath::cos(e.f(6)), dmath::sin(e.f(6)));
                    for j in 1..=20 {
                        let s = e.f(7) * f64::from(j) / 20.0;
                        floor::shade(ic, c, e.f(4) + ca * s, e.f(5) + sa * s, 0.2, 0.3);
                    }
                }
                "king" if age < e.f(4) => {
                    let (x, z) = (e.f(5), e.f(6));
                    let k_in = (age / 0.3).min(1.0) * ((e.f(4) - age) * 3.0).min(1.0);
                    match self.vis.king {
                        1 => floor::shade(ic, c, x, z, 1.1, 0.42 * k_in),
                        2 => {
                            floor::shade(ic, c, x, z, 2.2, 0.45 * k_in);
                            floor::shade(ic, c, x, z, 1.3, 0.8 * k_in);
                            floor::disc(ic, c, x, z, 1.2, [255.0, 170.0, 16.0], 0.6 * k_in);
                        }
                        3 => floor::shade(ic, c, x, z, 3.2, 0.62 * k_in),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        // the dance with the lights down: the floor goes dark but for a pool round the enemy
        if self.vis.dance == 2
            && let Some((t0, total)) = self.dance_on(p, t)
        {
            let k_in = ((t - t0) / 0.35).min(1.0) * ((t0 + total - t) / 0.25).clamp(0.0, 1.0);
            floor::shade(ic, c, 0.0, 0.0, 9.0, 0.6 * k_in);
            floor::disc(ic, c, foe[0], foe[1], 1.0, [255.0, 250.0, 235.0], 0.8 * k_in);
        }
    }

    /// The looks' crisp marks, on the finished picture.
    pub(super) fn vis_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let v = self.vis;
        if v == Vis::default() {
            return;
        }
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let beat = self.beat;
        let i = p.sim_i(t);
        let me_w = p.run.p(i, k);
        let foe_w = p.run.p(i, 1 - k);
        let me = drawn.iter().find(|d| d.k == k).copied();
        let foe = drawn.iter().find(|d| d.k != k).copied();
        let col = p.col[k];
        let kind = snake::kind(v.snake);
        // the little ones: the darts are pale so they show in flight, the bodyguard is emerald so it shows on silver
        let dart_kind = Kind {
            dorsal: [236.0, 242.0, 255.0],
            band: [70.0, 76.0, 126.0],
            eye: RED,
            ..kind
        };
        let guard_kind = Kind {
            dorsal: [70.0, 214.0, 128.0],
            band: [18.0, 112.0, 74.0],
            belly: [226.0, 250.0, 170.0],
            eye: GOLD,
            ink: [8.0, 26.0, 22.0],
            ..kind
        };
        let heads: Vec<(i64, P2, f64)> = self
            .cobs(p, f)
            .iter()
            .map(|c| {
                let (_, sn, _) = self.snake_at(p, f, c);
                (c.bid, cam.wp(&[sn.head])[0], sn.size)
            })
            .collect();
        let head_of = |bid: i64| heads.iter().find(|h| h.0 == bid).map(|h| h.1);
        let seed = |e: &bf_core::event::Event| (e.t * 1000.0) as u64;

        // ---- the dance: what is on
        let dance = self.dance_on(p, t);
        let mut gather = beat;
        let mut dance_strike: Option<f64> = None;
        if let Some((t0, _)) = dance {
            for e in recent(p, k, t, 4.0) {
                match e.kind.as_str() {
                    "dance" if (e.t - t0).abs() < 1e-6 => gather = e.f(3),
                    "dance_strike" if e.t >= t0 => dance_strike = Some(e.t),
                    _ => {}
                }
            }
        }
        // the lights go down first, under every mark
        if v.dance == 2
            && let Some((t0, total)) = dance
            && let Some(d) = foe
        {
            let k_in = ((t - t0) / 0.35).min(1.0) * ((t0 + total - t) / 0.2).clamp(0.0, 1.0);
            px::dim_outside(img, d.s, d.rp * 2.6, 26.0, 1.0 - 0.6 * k_in, &|x, y| {
                ((x * 5 + y * 3) % 8) as f64 / 8.0
            });
            let red = dance_strike.is_some();
            for h in &heads {
                // their eyes are all that shows of them
                let pulse = 0.75 + 0.25 * dmath::sin(t * 9.0 + h.0 as f64);
                let c = if red { RED } else { CHARM };
                for sd in [-1.0, 1.0] {
                    let e = (h.1.0 + sd * 2.6 * h.2 / BIG, h.1.1);
                    px::disc(img, e, 3.4, c, 0.3 * k_in * pulse);
                    px::disc(img, e, 1.7, bold::WHITE, k_in);
                }
            }
            let ring = world_arc(cam, foe_w, 1.02, 0.0, TAU, 40);
            floor_line(
                img,
                drawn,
                &ring,
                1.6,
                if red { RED } else { bold::WHITE },
                0.8 * k_in,
                false,
            );
        }

        let ended: Vec<i64> = recent(p, k, t, 3.0)
            .filter(|e| matches!(e.kind.as_str(), "glob_hit" | "glob_out"))
            .map(|e| e.i(3))
            .collect();
        let live = |gid: i64| !ended.contains(&gid);
        let mut locked: Vec<(i64, f64)> = Vec::new();
        let mut hyp: f64 = 0.0;
        let mut pipe: Option<(f64, f64)> = None;
        let mut pipe_dir: Option<W2> = None;
        let mut stuck = 0;

        for e in recent(p, k, t, 9.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                // ================= the strike
                "fx_aim" => {
                    locked.push((e.i(3), e.t));
                    let secs = e.f(8);
                    if v.strike == 0 || age >= secs + 0.16 {
                        continue;
                    }
                    let u = (age / secs.max(1e-6)).min(1.0);
                    let (a, aim, len, half) = ([e.f(4), e.f(5)], e.f(6), e.f(7), e.f(9).max(0.16));
                    let (c, s) = (dmath::cos(aim), dmath::sin(aim));
                    let at =
                        |along: f64, side: f64| fl(cam, [a[0] + c * along - s * side, a[1] + s * along + c * side]);
                    let up = |along: f64, side: f64| {
                        bold::at(cam, a[0] + c * along - s * side, a[1] + s * along + c * side, 0.5)
                    };
                    let hit = age >= secs;
                    let fade = 1.0 - ((age - secs) / 0.16).clamp(0.0, 1.0);
                    match v.strike {
                        1 => {
                            // the shadow lies down the lane (floor); here its red edges and its head
                            let grow = (age / (secs * 0.45).max(1e-6)).min(1.0);
                            for side in [-half, half] {
                                floor_line(
                                    img,
                                    drawn,
                                    &[at(0.3, side), at(0.3 + (len - 0.45) * grow, side)],
                                    1.6,
                                    RED,
                                    (0.45 + 0.55 * u) * fade,
                                    true,
                                );
                            }
                            let tip = [
                                at(len + 0.12, 0.0),
                                at(len - 0.2, half + 0.24),
                                at(len - 0.62, 0.0),
                                at(len - 0.2, -half - 0.24),
                            ];
                            if grow >= 1.0 && !on_ball(drawn, tip[0]) && !on_ball(drawn, tip[2]) {
                                px::poly(img, &tip, [26.0, 14.0, 40.0], 0.8 * fade);
                                for sd in [-0.09, 0.09] {
                                    px::disc(img, at(len - 0.16, sd), 1.5, RED, fade);
                                }
                            }
                            if hit {
                                px::line(img, up(0.2, 0.0), up(len, 0.0), 5.0 * fade, bold::WHITE, 0.9);
                            }
                        }
                        2 => {
                            // mint arrowheads run down the lane, faster as the strike nears
                            hyp = hyp.max(1.0);
                            let n = (len / 0.3) as i64 + 1;
                            let run = (t * (3.0 + 5.0 * u)).fract();
                            for j in 0..n {
                                let s0 = (j as f64 + run) * 0.3;
                                if s0 < 0.35 || s0 > len {
                                    continue;
                                }
                                let near = 1.0 - (s0 / len - u).abs().min(1.0);
                                let cc = if hit || near > 0.85 { bold::WHITE } else { CHARM };
                                floor_line(
                                    img,
                                    drawn,
                                    &[at(s0 - 0.15, half), at(s0, 0.0), at(s0 - 0.15, -half)],
                                    2.2,
                                    cc,
                                    (0.4 + 0.6 * u) * fade,
                                    true,
                                );
                            }
                            if hit {
                                px::line(img, up(0.2, 0.0), up(len, 0.0), 6.0 * fade, CHARM, 0.9);
                                px::line(img, up(0.2, 0.0), up(len, 0.0), 2.5 * fade, bold::WHITE, 1.0);
                            }
                        }
                        _ => {
                            // the ghost of the strike to come: the stretched snake, in outline
                            let on = hit || (age * (5.0 + 12.0 * u)).fract() < 0.72;
                            if on {
                                let al = (0.55 + 0.45 * u) * fade;
                                for side in [-0.085, 0.085] {
                                    dashes(
                                        img,
                                        up(0.3, side),
                                        up(len - 0.3, side),
                                        5.0,
                                        3.5,
                                        t * 40.0,
                                        1.5,
                                        bold::WHITE,
                                        al,
                                        true,
                                    );
                                }
                                let hd = [
                                    up(len - 0.3, 0.085),
                                    up(len - 0.2, 0.19),
                                    up(len + 0.06, 0.07),
                                    up(len + 0.06, -0.07),
                                    up(len - 0.2, -0.19),
                                    up(len - 0.3, -0.085),
                                ];
                                if hit {
                                    px::ink_poly(img, &hd, bold::WHITE, fade);
                                    px::line(img, up(0.3, 0.0), up(len - 0.3, 0.0), 5.5 * fade, bold::WHITE, 0.95);
                                } else {
                                    let mut ring = hd.to_vec();
                                    ring.push(hd[0]);
                                    px::ink_polyline(img, &ring, 1.5, bold::WHITE, al);
                                }
                            }
                        }
                    }
                }
                "fx_bite" if v.strike > 0 && age < 0.6 => {
                    let c = bold::at(cam, e.f(5), e.f(6), 0.5);
                    let landed = e.i(4) == 1;
                    if !landed {
                        px::chips(
                            img,
                            fl(cam, [e.f(5), e.f(6)]),
                            age,
                            0.3,
                            5,
                            12.0,
                            seed(e),
                            bold::pale(col),
                        );
                    }
                    match v.strike {
                        1 if landed => {
                            spark(img, c, 9.0, age, 0.2, bold::WHITE);
                            px::chips(img, c, age, 0.32, 8, 22.0, seed(e), RED);
                            if let Some(d) = foe {
                                // two fang marks stay on it, and run
                                let al = (1.0 - age / 0.6).min(1.0);
                                for sd in [-1.0, 1.0] {
                                    let m = (d.s.0 + sd * 4.0, d.s.1 - d.rp * 0.2);
                                    px::line(img, m, (m.0, m.1 + 9.0 * (age / 0.6)), 1.6, RED, al);
                                    px::ink_disc(img, m, 2.4, RED, al);
                                }
                            }
                        }
                        2 if landed => {
                            for (r0, w) in [(0.0, 3.0), (-9.0, 1.8)] {
                                let r = 7.0 + 110.0 * age + r0;
                                if r > 2.0 && age < 0.34 {
                                    px::ink_ring(img, c, r, w, CHARM, 1.0 - age / 0.34);
                                }
                            }
                            spark(img, c, 10.0, age, 0.22, bold::WHITE);
                            px::chips(img, c, age, 0.34, 9, 24.0, seed(e), CHARM);
                        }
                        3 => {
                            // two white fangs close on the place
                            if age < 0.3 {
                                let shut = (age / 0.05).min(1.0);
                                let al = (1.0 - (age - 0.16) / 0.14).clamp(0.0, 1.0);
                                for sd in [-1.0, 1.0] {
                                    let tip = (c.0 + sd * 3.0, c.1 + sd * 0.0 - 1.0 + (1.0 - shut) * -13.0);
                                    let tip2 = (c.0 + sd * 3.0, c.1 + 1.0 + (1.0 - shut) * 13.0);
                                    px::ink_poly(
                                        img,
                                        &[tip, (tip.0 - 3.0, tip.1 - 13.0), (tip.0 + 3.0, tip.1 - 13.0)],
                                        bold::WHITE,
                                        al,
                                    );
                                    px::ink_poly(
                                        img,
                                        &[tip2, (tip2.0 - 2.4, tip2.1 + 10.0), (tip2.0 + 2.4, tip2.1 + 10.0)],
                                        bold::WHITE,
                                        al,
                                    );
                                }
                            }
                            if landed {
                                px::chips(img, c, age, 0.3, 8, 22.0, seed(e), bold::WHITE);
                                px::chips(img, c, age, 0.3, 4, 16.0, seed(e) + 5, RED);
                            }
                        }
                        _ => {}
                    }
                }
                // ================= thrown baskets
                "fx_toss" if v.toss > 0 => {
                    let secs = e.f(7).max(1e-6);
                    let s = age / secs;
                    let (from, to) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                    let rp_at = |q: W2, y: f64| 0.42 * bold::px_per_unit(cam, q[0], q[1], y);
                    let land = fl(cam, to);
                    let after = age - secs;
                    match v.toss {
                        1 => {
                            // a high tumbling lob, with its after-images
                            let pos = |s: f64| {
                                let q = lerp(from, to, s);
                                (q, 0.3 + 3.1 * 4.0 * s * (1.0 - s))
                            };
                            if (0.0..1.0).contains(&s) {
                                let mut prev: Option<P2> = None;
                                for j in 0..=14 {
                                    let sj = s * f64::from(j) / 14.0;
                                    let (q, y) = pos(sj);
                                    let c = bold::at(cam, q[0], q[1], y);
                                    if let Some(a) = prev
                                        && j % 2 == 0
                                    {
                                        px::line(img, a, c, 1.6, WICKER_DK, 0.55);
                                    }
                                    prev = Some(c);
                                }
                                for j in (0..4).rev() {
                                    let sj = s - 0.045 * f64::from(j);
                                    if sj < 0.0 {
                                        continue;
                                    }
                                    let (q, y) = pos(sj);
                                    let c = bold::at(cam, q[0], q[1], y);
                                    basket_px(
                                        img,
                                        c,
                                        rp_at(q, y),
                                        (age - 0.045 * secs * f64::from(j)) * 12.0,
                                        if j == 0 { 1.0 } else { 0.42 - 0.1 * f64::from(j) },
                                    );
                                }
                                let r = 0.42 * (1.7 - 0.7 * s);
                                let ring = world_arc(cam, to, r, -t * 5.0, -t * 5.0 + TAU * 0.82, 22);
                                floor_line(img, drawn, &ring, 2.0, WICKER_DK, 0.4 + 0.6 * s, true);
                            } else if after < 0.36 {
                                let uu = after / 0.36;
                                let ring = world_arc(cam, to, 0.42 + 1.1 * bold::ease_out(uu), 0.0, TAU, 30);
                                floor_line(img, drawn, &ring, 2.6 * (1.0 - uu) + 0.6, WICKER_HI, 1.0 - uu, true);
                                px::chips(img, land, after, 0.34, 10, 20.0, seed(e), WICKER);
                            }
                        }
                        2 => {
                            // skipped across the floor like a stone: three hops, dust at every touch
                            let hops = [(0.0, 0.42, 1.5), (0.42, 0.74, 0.9), (0.74, 1.0, 0.45)];
                            if (0.0..1.0).contains(&s) {
                                let q = lerp(from, to, s);
                                let (s0, s1, hh) = hops.iter().copied().find(|h| s < h.1).unwrap_or(hops[2]);
                                let vv = (s - s0) / (s1 - s0);
                                let y = 0.3 + hh * 4.0 * vv * (1.0 - vv);
                                let c = bold::at(cam, q[0], q[1], y);
                                floor_line(img, drawn, &[fl(cam, from), fl(cam, q)], 1.5, WICKER_DK, 0.5, false);
                                let rp = rp_at(q, y);
                                px::speed_lines(img, c, rp, unit2(fl(cam, from), land), 14.0, 4, bold::WHITE, 0.7);
                                basket_px(img, c, rp, age * 17.0, 1.0);
                            }
                            for h in &hops[..2] {
                                let a2 = age - h.1 * secs;
                                if (0.0..0.3).contains(&a2) {
                                    let at = lerp(from, to, h.1);
                                    let ring = world_arc(cam, at, 0.2 + 0.5 * a2 / 0.3, 0.0, TAU, 18);
                                    floor_line(img, drawn, &ring, 1.6, bold::pale(WICKER), 1.0 - a2 / 0.3, false);
                                    px::chips(
                                        img,
                                        fl(cam, at),
                                        a2,
                                        0.3,
                                        5,
                                        11.0,
                                        seed(e) + (h.1 * 100.0) as u64,
                                        WICKER_HI,
                                    );
                                }
                            }
                            if (0.0..0.3).contains(&after) {
                                px::chips(img, land, after, 0.3, 9, 17.0, seed(e), WICKER);
                            }
                        }
                        _ => {
                            // thrown straight up, then it drops out of the sky onto a marked spot
                            if (0.0..0.3).contains(&s) {
                                let vv = s / 0.3;
                                let y = 0.6 + 16.0 * vv * vv;
                                let c = bold::at(cam, from[0], from[1], y);
                                px::line(img, c, (c.0, c.1 + 22.0), 3.0, bold::WHITE, 0.7);
                                basket_px(img, c, rp_at(from, y), 0.0, 1.0);
                            }
                            if (0.0..1.0).contains(&s) {
                                let blink = s > 0.6 && (t * 14.0) as i64 % 2 == 0;
                                let cc = if blink { RED } else { WICKER_DK };
                                let r = 0.62 - 0.2 * s;
                                let ring = world_arc(cam, to, r, 0.0, TAU, 26);
                                floor_line(img, drawn, &ring, 2.0, cc, 0.5 + 0.5 * s, true);
                                for j in 0..4 {
                                    let a = t * 2.5 + f64::from(j) * PI / 2.0;
                                    let (ca, sa) = (dmath::cos(a), dmath::sin(a));
                                    let tick = [
                                        fl(cam, [to[0] + ca * r * 0.55, to[1] + sa * r * 0.55]),
                                        fl(cam, [to[0] + ca * r * 1.45, to[1] + sa * r * 1.45]),
                                    ];
                                    floor_line(img, drawn, &tick, 2.0, cc, 0.5 + 0.5 * s, true);
                                }
                            }
                            if (0.72..1.0).contains(&s) {
                                let vv = (s - 0.72) / 0.28;
                                let y = 0.3 + 11.0 * (1.0 - vv * vv);
                                let c = bold::at(cam, to[0], to[1], y);
                                for dx in [-5.0, 0.0, 5.0] {
                                    px::line(
                                        img,
                                        (c.0 + dx, c.1 - 10.0),
                                        (c.0 + dx, c.1 - 34.0),
                                        1.6,
                                        bold::WHITE,
                                        0.75,
                                    );
                                }
                                basket_px(img, c, rp_at(to, y), 0.0, 1.0);
                            }
                            if (0.0..0.7).contains(&after) {
                                // the floor cracks where it came down
                                let al = (1.0 - after / 0.7).min(1.0);
                                let grow = (after / 0.08).min(1.0);
                                for j in 0..7u64 {
                                    let a = j as f64 * TAU / 7.0 + px::rnd(seed(e), j);
                                    let reach = (0.55 + 0.5 * px::rnd(seed(e), j + 9)) * grow;
                                    let a2 = a + 0.35 * (px::rnd(seed(e), j + 20) - 0.5);
                                    let mid =
                                        [to[0] + dmath::cos(a) * reach * 0.5, to[1] + dmath::sin(a) * reach * 0.5];
                                    let end = [to[0] + dmath::cos(a2) * reach, to[1] + dmath::sin(a2) * reach];
                                    floor_line(
                                        img,
                                        drawn,
                                        &[fl(cam, lerp(to, mid, 0.5)), fl(cam, mid), fl(cam, end)],
                                        1.8,
                                        bold::INK,
                                        al,
                                        false,
                                    );
                                }
                                if after < 0.3 {
                                    let ring = world_arc(cam, to, 0.4 + 1.5 * after / 0.3, 0.0, TAU, 30);
                                    floor_line(img, drawn, &ring, 2.4, bold::WHITE, 1.0 - after / 0.3, true);
                                    px::chips(img, land, after, 0.3, 12, 24.0, seed(e), WICKER);
                                }
                            }
                        }
                    }
                }
                // ================= the blowpipe
                "blowpipe" => pipe = Some((e.t, e.t + e.f(3) + e.f(4))),
                "fx_pipe_end" => pipe = None,
                "dart" if v.pipe > 0 => {
                    pipe_dir = Some([e.f(6), e.f(7)]);
                    if !live(e.i(3)) {
                        continue;
                    }
                    let (sp, ux, uz) = (e.f(8), e.f(6), e.f(7));
                    let q = [e.f(4) + ux * sp * age, e.f(5) + uz * sp * age];
                    let far = age * sp;
                    let back = |d: f64| bold::at(cam, q[0] - ux * d, q[1] - uz * d, 0.55);
                    let side = |d: f64, sd: f64| bold::at(cam, q[0] - ux * d - uz * sd, q[1] - uz * d + ux * sd, 0.55);
                    let mouth = bold::at(cam, e.f(4), e.f(5), 0.55);
                    match v.pipe {
                        1 => {
                            // every dart is a little snake, mouth open
                            let len = far.min(0.85);
                            let (a, b) = (back(0.0), back(len));
                            let (nx, ny) = unit2(a, b);
                            let pts: Vec<P2> = (0..9)
                                .map(|j| {
                                    let sj = f64::from(j) / 8.0;
                                    let wv = 3.2 * dmath::sin(f64::from(j) * 1.1 - age * 46.0) * (sj * 3.0).min(1.0);
                                    (a.0 + (b.0 - a.0) * sj - ny * wv, a.1 + (b.1 - a.1) * sj + nx * wv)
                                })
                                .collect();
                            worm(img, &pts, 5.0, &dart_kind, true, true);
                            if age < 0.08 {
                                px::ring(img, mouth, 3.0 + 70.0 * age, 2.0, bold::WHITE, 0.8);
                            }
                        }
                        2 => {
                            // notes on their five lines
                            let len = far.min(1.05);
                            for j in -2..=2 {
                                let sd = f64::from(j) * 0.085;
                                px::line(img, side(len, sd), side(-0.12, sd), 1.2, bold::INK, 0.6);
                            }
                            let line = (e.i(9) * 3 % 5 - 2) as f64 * 0.085;
                            let c = side(0.0, line);
                            let cc = if e.i(9) % 4 == 0 { bold::WHITE } else { GOLD };
                            px::ink_line(img, (c.0 + 3.0, c.1), (c.0 + 3.0, c.1 - 12.0), 1.6, cc, 1.0);
                            px::ink_line(img, (c.0 + 3.0, c.1 - 12.0), (c.0 + 7.5, c.1 - 8.0), 1.6, cc, 1.0);
                            px::ink_disc(img, c, 3.8, cc, 1.0);
                            if age < 0.08 {
                                px::ring(img, mouth, 3.0 + 70.0 * age, 2.0, GOLD, 0.8);
                            }
                        }
                        _ => {
                            // a feathered needle from a long pipe
                            let len = far.min(0.7);
                            let (a, b) = (back(0.0), back(len));
                            px::line(img, b, a, 4.4, bold::INK, 0.95);
                            px::line(img, b, a, 2.0, SILVER, 1.0);
                            for sd in [-0.11, 0.0, 0.11] {
                                px::line(img, back(len * 0.78), side(len + 0.1, sd), 2.0, RED, 1.0);
                            }
                            px::glint(img, a, 4.0, bold::WHITE, 0.9);
                        }
                    }
                }
                "glob_hit" if v.pipe > 0 && age < 0.9 && !self.spit_ids.contains(&e.i(3)) => {
                    let c = bold::at(cam, e.f(4), e.f(5), 0.55);
                    match v.pipe {
                        1 if age < 0.26 => {
                            spark(img, c, 7.0, age, 0.2, CHARM);
                            px::chips(img, c, age, 0.26, 4, 14.0, seed(e) + e.i(3) as u64, kind.dorsal);
                        }
                        2 if age < 0.3 => {
                            spark(img, c, 8.0, age, 0.22, GOLD);
                            let up = 26.0 * bold::ease_out(age / 0.3);
                            px::note(img, (c.0 - 5.0, c.1 - up), GOLD, 1.0 - age / 0.3);
                        }
                        3 => {
                            if age < 0.2 {
                                spark(img, c, 6.0, age, 0.18, bold::WHITE);
                            }
                            // the needle stays stuck in the enemy for a moment
                            if let Some(d) = foe
                                && stuck < 9
                            {
                                stuck += 1;
                                let was = p.run.p(p.sim_i(e.t), 1 - k);
                                let o = unit2(bold::at(cam, was[0], was[1], 0.55), c);
                                let al = (1.0 - (age - 0.55) / 0.35).clamp(0.0, 1.0);
                                let (a, b) = (
                                    (d.s.0 + o.0 * d.rp * 0.8, d.s.1 + o.1 * d.rp * 0.8),
                                    (d.s.0 + o.0 * d.rp * 1.75, d.s.1 + o.1 * d.rp * 1.75),
                                );
                                px::line(img, a, b, 4.0, bold::INK, al);
                                px::line(img, a, b, 1.8, SILVER, al);
                                for sd in [-3.0, 0.0, 3.0] {
                                    px::line(
                                        img,
                                        (b.0 - o.0 * 4.0, b.1 - o.1 * 4.0),
                                        (b.0 + o.0 * 2.0 - o.1 * sd, b.1 + o.1 * 2.0 + o.0 * sd),
                                        1.8,
                                        RED,
                                        al,
                                    );
                                }
                            }
                        }
                        _ => {}
                    }
                }
                "glob_out" if v.pipe > 0 && age < 0.26 && !self.spit_ids.contains(&e.i(3)) => {
                    let c = bold::at(cam, e.f(4), e.f(5), 0.4);
                    let cc = [kind.dorsal, GOLD, SILVER][(v.pipe.clamp(1, 3) - 1) as usize];
                    px::chips(img, c, age, 0.26, 3, 11.0, seed(e) + e.i(3) as u64, cc);
                }
                // ================= the bodyguard's strike lands
                "guard" if v.guard > 0 && age < 0.3 && e.i(4) == 1 => {
                    let far = bold::at(
                        cam,
                        me_w[0] + dmath::cos(e.f(3)) * 1.5,
                        me_w[1] + dmath::sin(e.f(3)) * 1.5,
                        0.6,
                    );
                    spark(img, far, 11.0, age - 0.05, 0.2, bold::WHITE);
                    px::chips(
                        img,
                        far,
                        age - 0.05,
                        0.25,
                        6,
                        16.0,
                        seed(e),
                        [RED, GOLD, CHARM][(v.guard.clamp(1, 3) - 1) as usize],
                    );
                }
                // ================= the king
                "king" if v.king > 0 && age < e.f(4) => {
                    let (x, z) = (e.f(5), e.f(6));
                    let base = bold::at(cam, x, z, 0.5);
                    let head = head_of(e.i(3)).unwrap_or(base);
                    match v.king {
                        1 => {
                            // it comes up in a burst of gold
                            if age < 0.5 {
                                let uu = age / 0.5;
                                for j in 0..12 {
                                    let a = f64::from(j) * TAU / 12.0 + 0.2;
                                    let (r0, r1) = (14.0 + 50.0 * uu, 26.0 + 74.0 * bold::ease_out(uu));
                                    px::ink_line(
                                        img,
                                        (base.0 + dmath::cos(a) * r0, base.1 + dmath::sin(a) * r0 * 0.8),
                                        (base.0 + dmath::cos(a) * r1, base.1 + dmath::sin(a) * r1 * 0.8),
                                        2.4 * (1.0 - uu) + 0.6,
                                        GOLD,
                                        1.0 - uu,
                                    );
                                }
                                px::chips(img, base, age, 0.5, 14, 40.0, seed(e), GOLD);
                            }
                            // the floor is split round it for as long as it stands
                            let (grow, al) = ((age / 0.25).min(1.0), ((e.f(4) - age) * 3.0).min(1.0));
                            for j in 0..8u64 {
                                let a = j as f64 * TAU / 8.0 + 0.3 * px::rnd(j, 51);
                                let reach = (0.8 + 0.7 * px::rnd(j, 52)) * grow;
                                let mut pts = Vec::new();
                                for q in 0..=4u64 {
                                    let sq = 0.38 + (reach - 0.38).max(0.0) * q as f64 / 4.0;
                                    let aa = a + 0.22 * (px::rnd(j * 7 + q, 53) - 0.5);
                                    pts.push(fl(cam, [x + dmath::cos(aa) * sq, z + dmath::sin(aa) * sq]));
                                }
                                floor_line(img, drawn, &pts, 2.2, [30.0, 20.0, 46.0], 0.9 * al, false);
                                floor_line(img, drawn, &pts[..2], 3.4, [30.0, 20.0, 46.0], 0.9 * al, false);
                            }
                            let tw = 0.5 + 0.5 * dmath::sin(t * 5.0);
                            px::glint(img, (head.0, head.1 - 13.0), 2.5 + 2.5 * tw, bold::WHITE, 0.9);
                        }
                        2 => {
                            // it glitters all over
                            if age < 0.45 {
                                px::chips(img, base, age, 0.45, 16, 44.0, seed(e), [255.0, 214.0, 90.0]);
                            }
                            for j in 0..7u64 {
                                let ph = (t * 1.7 + px::rnd(j, 31)).fract();
                                let tw = dmath::sin(ph * PI);
                                let n = (t * 1.7 + px::rnd(j, 31)).floor() as u64;
                                let s = px::rnd(j + 3 * n, 5);
                                let c = (
                                    base.0 + (head.0 - base.0) * s + (px::rnd(j + n, 6) - 0.5) * 22.0,
                                    base.1 + (head.1 - base.1) * s + (px::rnd(j + n, 7) - 0.5) * 14.0,
                                );
                                px::glint(img, c, 1.5 + 4.5 * tw, [255.0, 250.0, 220.0], tw);
                            }
                        }
                        _ => {
                            // a mist rises off the dark floor round it
                            for j in 0..9u64 {
                                let ph = (t * 0.9 + px::rnd(j, 41)).fract();
                                let a = px::rnd(j, 42) * TAU;
                                let r = 0.45 + 0.85 * px::rnd(j, 43);
                                let (wx, wz) = (x + dmath::cos(a) * r, z + dmath::sin(a) * r);
                                let pts: Vec<P2> = (0..4)
                                    .map(|q| {
                                        let y = 0.05 + 1.3 * ph + 0.14 * f64::from(q);
                                        let c = bold::at(cam, wx, wz, y);
                                        (c.0 + 3.0 * dmath::sin(y * 6.0 + j as f64 + t * 3.0), c.1)
                                    })
                                    .collect();
                                px::polyline(img, &pts, 1.8, CHARM, 0.85 * dmath::sin(ph * PI));
                            }
                            if age < 0.4 {
                                px::ink_ring(
                                    img,
                                    base,
                                    8.0 + 120.0 * age,
                                    3.0 * (1.0 - age / 0.4) + 0.5,
                                    [30.0, 22.0, 52.0],
                                    1.0 - age / 0.4,
                                );
                            }
                            for sd in [-1.0, 1.0] {
                                px::disc(img, (head.0 + sd * 3.4, head.1), 3.6, CHARM, 0.28);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        // the king's own bite
        if v.king > 0 {
            for e in recent(p, k, t, 0.45) {
                if e.kind == "hit"
                    && bold::how(e) == "king"
                    && let Some(d) = foe
                {
                    let age = t - e.t;
                    let cc = [GOLD, [255.0, 226.0, 120.0], CHARM][(v.king.clamp(1, 3) - 1) as usize];
                    px::ink_ring(
                        img,
                        d.s,
                        d.rp * (1.0 + 4.0 * bold::ease_out(age / 0.45)),
                        3.5 * (1.0 - age / 0.45) + 0.5,
                        cc,
                        1.0 - age / 0.45,
                    );
                    px::chips(img, d.s, age, 0.45, 14, d.rp * 2.6, seed(e), cc);
                }
            }
        }

        // ---- a cobra that has reared but not locked yet
        if v.strike > 0 {
            for e in recent(p, k, t, 2.0) {
                if e.kind != "fx_rear" || t >= e.t + e.f(4) || locked.iter().any(|l| l.0 == e.i(3) && l.1 >= e.t) {
                    continue;
                }
                let bid = e.i(3);
                let (Some(h), Some(d), Some(from)) = (head_of(bid), foe, self.cobra_spot(p, f.i, bid)) else {
                    continue;
                };
                let u = (t - e.t) / e.f(4).max(1e-6);
                let gap = [foe_w[0] - from[0], foe_w[1] - from[1]];
                let far = dmath::hypot(gap[0], gap[1]).max(1e-6);
                let (c, s) = (gap[0] / far, gap[1] / far);
                match v.strike {
                    1 => {
                        // the head of its shadow creeps ahead of it
                        let len = 0.95 * u * far;
                        let at = |along: f64, side: f64| {
                            fl(cam, [from[0] + c * along - s * side, from[1] + s * along + c * side])
                        };
                        let tip = [at(len + 0.3, 0.0), at(len, 0.4), at(len - 0.4, 0.0), at(len, -0.4)];
                        if !on_ball(drawn, tip[0]) && !on_ball(drawn, tip[2]) {
                            px::poly(img, &tip, [26.0, 14.0, 40.0], 0.78);
                            for sd in [-0.1, 0.1] {
                                px::disc(img, at(len + 0.05, sd), 1.5, RED, 0.5 + 0.5 * u);
                            }
                        }
                    }
                    2 => {
                        // rings leave its eyes for the enemy
                        hyp = hyp.max(u);
                        for j in 0..3 {
                            let ph = (t * 1.8 + f64::from(j) / 3.0).fract();
                            let c = (h.0 + (d.s.0 - h.0) * ph, h.1 + (d.s.1 - h.1) * ph);
                            px::ink_ring(img, c, 2.5 + 7.0 * ph, 1.6, CHARM, (0.35 + 0.65 * u) * (1.0 - ph * ph));
                        }
                    }
                    _ => {
                        // the ghost of the strike to come follows the enemy about
                        let len = (far + 0.45).clamp(0.8, e.f(5).max(0.8));
                        if (t * (5.0 + 6.0 * u)).fract() < 0.75 {
                            let up = |along: f64, side: f64| {
                                bold::at(cam, from[0] + c * along - s * side, from[1] + s * along + c * side, 0.5)
                            };
                            let al = 0.3 + 0.5 * u;
                            for side in [-0.085, 0.085] {
                                dashes(
                                    img,
                                    up(0.3, side),
                                    up(len - 0.3, side),
                                    5.0,
                                    3.5,
                                    t * 40.0,
                                    1.5,
                                    bold::WHITE,
                                    al,
                                    true,
                                );
                            }
                            let hd = [
                                up(len - 0.3, 0.085),
                                up(len - 0.2, 0.19),
                                up(len + 0.06, 0.07),
                                up(len + 0.06, -0.07),
                                up(len - 0.2, -0.19),
                                up(len - 0.3, -0.085),
                                up(len - 0.3, 0.085),
                            ];
                            px::ink_polyline(img, &hd, 1.5, bold::WHITE, al);
                        }
                    }
                }
            }
        }
        // hypnosis: a spiral turns on the enemy while it is being stared at
        if hyp > 0.0
            && let Some(d) = foe
        {
            let pts: Vec<P2> = (0..=30)
                .map(|j| {
                    let s = f64::from(j) / 30.0;
                    let a = s * TAU * 2.2 - t * 7.0;
                    (
                        d.s.0 + dmath::cos(a) * d.rp * 0.85 * s,
                        d.s.1 + dmath::sin(a) * d.rp * 0.85 * s,
                    )
                })
                .collect();
            px::ink_polyline(img, &pts, 2.0, CHARM, 0.35 + 0.6 * hyp);
        }

        // ---- the blowpipe itself (the long pipe)
        if v.pipe == 3
            && let Some((t0, t1)) = pipe
            && t < t1 + 0.1
        {
            let to_foe = {
                let d = [foe_w[0] - me_w[0], foe_w[1] - me_w[1]];
                let m = dmath::hypot(d[0], d[1]).max(1e-6);
                [d[0] / m, d[1] / m]
            };
            let u = pipe_dir.filter(|_| t - t0 > 0.05).unwrap_or(to_foe);
            let grow = ((t - t0) / 0.15).min(1.0);
            let at = |d: f64| bold::at(cam, me_w[0] + u[0] * d, me_w[1] + u[1] * d, 0.55);
            let (a, b) = (at(0.5), at(0.5 + 1.5 * grow));
            px::line(img, a, b, 7.0, bold::INK, 1.0);
            px::line(img, a, b, 4.2, SILVER, 1.0);
            px::line(img, a, b, 1.2, bold::WHITE, 0.9);
            for d in [0.75, 1.25] {
                if grow >= 1.0 {
                    px::disc(img, at(d), 3.4, bold::INK, 1.0);
                    px::disc(img, at(d), 2.3, GOLD, 1.0);
                }
            }
            px::ink_ring(img, b, 3.6, 1.6, GOLD, grow);
        }

        // ---- the dance
        if let Some((t0, total)) = dance
            && v.dance > 0
        {
            let u = ((t - t0) / gather.max(1e-6)).min(1.0);
            let shut = dance_strike.map_or(0.0, |ts| ((t - ts) / (0.5 * beat)).min(1.0));
            let k_in = ((t - t0) / 0.3).min(1.0) * ((t0 + total - t) / 0.2).clamp(0.0, 1.0);
            let r = 1.45 * (1.0 - 0.45 * shut);
            match v.dance {
                1 => {
                    // five lines bent into a ring round the enemy, and notes go round on them in step
                    let step = ((t - t0) / beat * 2.0).fract();
                    for j in 0..8 {
                        let a = (t - t0) * 1.6 + f64::from(j) * TAU / 8.0;
                        let hop = 0.12 + 0.3 * (1.0 - step) * if j % 2 == 0 { 1.0 } else { 0.3 };
                        let c = bold::at(cam, foe_w[0] + dmath::cos(a) * r, foe_w[1] + dmath::sin(a) * r, hop);
                        let cc = if shut > 0.0 { RED } else { CHARM };
                        px::ink_disc(img, c, 3.6, cc, k_in);
                        px::ink_line(img, (c.0 + 3.0, c.1), (c.0 + 3.0, c.1 - 12.0), 1.6, cc, k_in);
                        px::ink_line(img, (c.0 + 3.0, c.1 - 12.0), (c.0 + 7.0, c.1 - 8.5), 1.6, cc, k_in);
                    }
                    for j in -2..=2 {
                        let ring = world_arc(cam, foe_w, r + 0.075 * f64::from(j), 0.0, TAU, 44);
                        floor_line(
                            img,
                            drawn,
                            &ring,
                            1.3,
                            if shut > 0.0 { RED } else { CHARM },
                            (0.3 + 0.5 * u) * k_in,
                            j == 0,
                        );
                    }
                }
                3 => {
                    // every snake holds a ribbon tied round the enemy; they pull them tight to strike
                    if let Some(d) = foe {
                        let cc = if shut > 0.0 { RED } else { GOLD };
                        let tight = 1.0 - shut;
                        for h in &heads {
                            let knot = {
                                let o = unit2(d.s, h.1);
                                (d.s.0 + o.0 * d.rp * 1.15, d.s.1 + o.1 * d.rp * 0.6 + d.rp * 0.1)
                            };
                            let rib = ribbon(h.1, knot, 16.0 * tight * u, 3.5 * tight, t * 6.0 + h.0 as f64);
                            px::polyline(img, &rib, 4.0, bold::INK, 0.85 * k_in);
                            px::polyline(img, &rib, 2.0, cc, k_in);
                        }
                        let sq = 1.3 - 0.25 * shut;
                        let band: Vec<P2> = (0..=16)
                            .map(|j| {
                                let a = PI * f64::from(j) / 16.0;
                                (
                                    d.s.0 - dmath::cos(a) * d.rp * sq,
                                    d.s.1 + d.rp * 0.1 + dmath::sin(a) * d.rp * 0.42,
                                )
                            })
                            .collect();
                        px::polyline(img, &band, 5.0, bold::INK, 0.9 * k_in * u);
                        px::polyline(img, &band, 2.8, cc, k_in * u);
                    }
                }
                _ => {}
            }
        }

        // ---- the bodyguard, on the Flute
        if self.guard
            && v.guard > 0
            && let Some(d) = me
        {
            let strike = recent(p, k, t, 0.24)
                .filter(|e| e.kind == "guard")
                .last()
                .map(|e| (t - e.t, e.f(3)));
            let tell = recent(p, k, t, 0.3)
                .filter(|e| e.kind == "fx_guard_tell")
                .last()
                .map(|e| ((t - e.t) / e.f(3).max(1e-6)).min(1.0))
                .filter(|_| strike.is_none());
            let (cx, cy, rp) = (d.s.0, d.s.1, d.rp);
            let w = (rp * 0.25).max(4.4);
            let gk = &guard_kind;
            let up = tell.unwrap_or(0.0);
            let bob = dmath::sin(t * 3.2) * rp * 0.06;
            let far = strike.map(|(age, aim)| {
                let out = if age < 0.07 {
                    age / 0.07
                } else {
                    (1.0 - (age - 0.07) / 0.17).max(0.0)
                };
                (
                    bold::at(
                        cam,
                        me_w[0] + dmath::cos(aim) * 1.5,
                        me_w[1] + dmath::sin(aim) * 1.5,
                        0.6,
                    ),
                    out,
                )
            });
            // a neck from `root` to the head, which is at `rest` or on its way out to strike
            let reach = |root: P2, rest: P2| -> (Vec<P2>, P2) {
                let head = far.map_or(rest, |(q, out)| {
                    (rest.0 + (q.0 - rest.0) * out, rest.1 + (q.1 - rest.1) * out)
                });
                let (nx, ny) = unit2(head, root);
                let pts = (0..=5)
                    .map(|j| {
                        let s = f64::from(j) / 5.0;
                        let wv = rp * 0.12 * dmath::sin(s * PI * 2.0 + t * 5.0) * 4.0 * s * (1.0 - s);
                        (
                            head.0 + (root.0 - head.0) * s - ny * wv,
                            head.1 + (root.1 - head.1) * s + nx * wv,
                        )
                    })
                    .collect();
                (pts, head)
            };
            let open = far.is_some() || up > 0.3;
            let head = match v.guard {
                1 => {
                    // it circles the Flute on the floor, and goes behind it
                    let c0 = (cx, cy + rp * 0.92);
                    let (rx, ry) = (rp * 1.42, rp * 0.5);
                    let on = |a: f64| (c0.0 + dmath::cos(a) * rx, c0.1 + dmath::sin(a) * ry);
                    let hidden = |q: P2| q.1 < c0.1 && dmath::hypot(q.0 - cx, q.1 - cy) < rp * 1.02;
                    let a_h = match far {
                        Some((q, _)) => dmath::atan2((q.1 - c0.1) / ry, (q.0 - c0.0) / rx),
                        None => t * 2.6,
                    };
                    let mut runs: Vec<Vec<P2>> = vec![Vec::new()];
                    for j in 0..=22 {
                        let q = on(a_h - f64::from(j) * 0.21);
                        if hidden(q) {
                            if runs.last().is_some_and(|r| !r.is_empty()) {
                                runs.push(Vec::new());
                            }
                        } else if let Some(r) = runs.last_mut() {
                            r.push(q);
                        }
                    }
                    let lead = on(a_h);
                    let first_shown = !hidden(lead);
                    for (j, r) in runs.iter().enumerate() {
                        worm(img, r, w, gk, j == 0 && first_shown && far.is_none(), open);
                    }
                    if far.is_some() {
                        let (pts, head) = reach(lead, lead);
                        worm(img, &pts, w, gk, true, true);
                        head
                    } else {
                        lead
                    }
                }
                2 => {
                    // it circles over the Flute like a halo
                    let spin = t * (3.0 + 6.0 * up);
                    let (rx, ry) = (rp * (0.9 - 0.2 * up), rp * 0.28);
                    let c0 = (cx, cy - rp * 1.36);
                    let n = if far.is_some() { 9 } else { 15 };
                    let ring: Vec<P2> = (0..=n)
                        .map(|j| {
                            let a = spin - f64::from(j) * 0.36;
                            (c0.0 + dmath::cos(a) * rx, c0.1 + dmath::sin(a) * ry)
                        })
                        .collect();
                    if far.is_some() {
                        worm(img, &ring, w, gk, false, false);
                        let (pts, head) = reach(c0, c0);
                        worm(img, &pts, w, gk, true, true);
                        head
                    } else {
                        worm(img, &ring, w, gk, true, open);
                        ring[0]
                    }
                }
                _ => {
                    // coiled on top like a turban, its head up out of the middle
                    for j in 0..3 {
                        let off = -rp * (0.56 + 0.27 * f64::from(j));
                        let hw = rp * (0.86 - 0.2 * f64::from(j));
                        let arc: Vec<P2> = (0..=10)
                            .map(|q| {
                                let a = PI * f64::from(q) / 10.0;
                                (cx - hw * dmath::cos(a), cy + off + rp * 0.15 * dmath::sin(a))
                            })
                            .collect();
                        worm(img, &arc, w * 1.1, gk, false, false);
                    }
                    let rest = (
                        cx + dmath::sin(t * 2.1) * rp * 0.24 * (1.0 - up),
                        cy - rp * (1.85 + 0.4 * up) + bob,
                    );
                    let (pts, head) = reach((cx, cy - rp * 1.3), rest);
                    worm(img, &pts, w, gk, true, open);
                    head
                }
            };
            if let Some(uu) = tell {
                // it has seen something: a ring tightens on its head
                px::ink_ring(img, head, 4.0 + 9.0 * (1.0 - uu), 1.6, RED, 0.5 + 0.5 * uu);
            }
        }
    }

    /// The dance done right, if it is on at `t`: when it began and how long it lasts.
    fn dance_on(&self, p: &PictureCtx, t: f64) -> Option<(f64, f64)> {
        let mut on = None;
        for e in recent(p, self.k, t, 4.0) {
            match e.kind.as_str() {
                "dance" => on = Some((e.t, e.f(4))),
                "fx_dance_end" => on = None,
                _ => {}
            }
        }
        on.filter(|(t0, total)| t < t0 + total)
    }
}
