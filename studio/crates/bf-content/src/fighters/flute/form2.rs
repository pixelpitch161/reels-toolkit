//! FLUTE's second form in the bold picture (its rework, `docs/studio/2026-12-09-flute-rework-design.md`): the
//! engine's `bf_sim::brain::flute` sends the events, and this draws them. Everything here is behind
//! [`FluteLook::form2`], so a fight of the starter Flute, and every fight without the ground rules, is drawn as
//! it always was.
//!
//! This file holds what the looks share and what lies under the marks: which fight is a form 2 fight, the snakes
//! as [`super::snake`] poses them (the charmed cobra everywhere, the king as the emperor), and the floor's own
//! light (the head's shadow, the shadow that goes first, the thrown basket's shadow, the king's broken floor).
//! `form2_ink.rs` holds the crisp marks on the finished picture.

use bf_core::dmath::{self, PI};
use bf_core::event::{Event, Value};
use bf_picture::bold;
use bf_picture::bold::floor;
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::snake::{self, In, Kind, Snake};
use super::{BASKET_H, BASKET_R, Cobra, FluteLook, WICKER, WICKER_DK, WICKER_HI};

pub(super) type P2 = (f64, f64);
pub(super) type W2 = [f64; 2];

/// How far back this form's events are looked for, in seconds.
pub(super) const BACK: f64 = 9.0;
pub(super) const RED: V3 = [255.0, 78.0, 60.0];
pub(super) const CHARM: V3 = [120.0, 250.0, 214.0];
pub(super) const GOLD: V3 = [255.0, 204.0, 72.0];
/// The strike's shadow, and the cracks round the king.
pub(super) const SHADOW: V3 = [26.0, 14.0, 40.0];
pub(super) const CRACK: V3 = [30.0, 20.0, 46.0];
const MOUTH: V3 = [226.0, 52.0, 84.0];

/// How much bigger than the starter's the reworked baskets and snakes are.
pub(super) const BIG: f64 = 1.4;
/// From this many times a cobra's size a snake is the king.
const KING_FROM: f64 = 2.2;

/// The fighter's events of the last `back` seconds.
pub(super) fn recent(p: &PictureCtx, k: usize, t: f64, back: f64) -> impl Iterator<Item = &Event> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
    p.rec.events[i0..i1].iter().filter(move |e| e.who() == Some(k))
}

pub(super) fn on_ball(drawn: &[DrawnBall], q: P2) -> bool {
    drawn
        .iter()
        .any(|d| dmath::hypot(q.0 - d.s.0, q.1 - d.s.1) < d.rp * 0.96)
}

/// A line that lies on the floor: it is not drawn across the balls standing on it.
pub(super) fn floor_line(img: &mut Pic, drawn: &[DrawnBall], pts: &[P2], w: f64, col: V3, a: f64, ink: bool) {
    let mut run: Vec<P2> = Vec::new();
    let mut put = |run: &mut Vec<P2>| {
        if run.len() > 1 {
            if ink {
                px::ink_polyline(img, run, w, col, a);
            } else {
                px::polyline(img, run, w, col, a);
            }
        }
        run.clear();
    };
    for pair in pts.windows(2) {
        for i in 0..4 {
            let w0 = f64::from(i) / 4.0;
            let q = (
                pair[0].0 + (pair[1].0 - pair[0].0) * w0,
                pair[0].1 + (pair[1].1 - pair[0].1) * w0,
            );
            if on_ball(drawn, q) {
                put(&mut run);
            } else {
                run.push(q);
            }
        }
    }
    if let Some(&last) = pts.last()
        && !on_ball(drawn, last)
    {
        run.push(last);
    }
    put(&mut run);
}

pub(super) fn fl(cam: &Cam, p: W2) -> P2 {
    bold::at(cam, p[0], p[1], 0.02)
}

pub(super) fn lerp(a: W2, b: W2, s: f64) -> W2 {
    [a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s]
}

/// A flat ring of radius `r` round `c` on the floor, on the screen, from angle `a0` round to `a1`.
pub(super) fn world_arc(cam: &Cam, c: W2, r: f64, a0: f64, a1: f64, n: usize) -> Vec<P2> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            fl(cam, [c[0] + r * dmath::cos(a), c[1] + r * dmath::sin(a)])
        })
        .collect()
}

/// A small outlined star burst at `c`.
pub(super) fn spark(img: &mut Pic, c: P2, r: f64, age: f64, life: f64, col: V3) {
    let u = age / life;
    if (0.0..1.0).contains(&u) {
        px::ink_star(
            img,
            c,
            r * (0.5 + 0.9 * bold::ease_out(u)),
            r * 0.35,
            6,
            age * 9.0,
            col,
            1.0 - u * u,
        );
    }
}

/// A small snake drawn flat on the finished picture along `pts`, head first, `w` pixels thick: a dart, the
/// bodyguard.
pub(super) fn worm(img: &mut Pic, pts: &[P2], w: f64, k: &Kind, head: bool, open: bool) {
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

pub(super) fn unit2(a: P2, b: P2) -> P2 {
    let l = dmath::hypot(b.0 - a.0, b.1 - a.1).max(1e-6);
    ((b.0 - a.0) / l, (b.1 - a.1) / l)
}

/// A wicker basket drawn flat on the finished picture, `rp` pixels across its mouth, turned by `rot`.
pub(super) fn basket_px(img: &mut Pic, c: P2, rp: f64, rot: f64, a: f64) {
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

/// A ribbon in the air from `a` to `b` on the screen: it sags by `sag` pixels and a wave of `amp` runs down it.
pub(super) fn ribbon(a: P2, b: P2, sag: f64, amp: f64, ph: f64) -> Vec<P2> {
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

/// A crown on a head at `h`, for a snake of size `s`.
fn crown(fr: &mut Frame, cam: &Cam, h: V3, s: f64) {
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

/// The king cobra: the charmed cobra made big, in the emperor's steel and gold.
fn king_kind() -> Kind {
    let mut k = snake::cobra();
    k.thick = k.thick.max(0.095);
    k.hood = k.hood.max(0.32);
    k.coils = 2.0;
    k.dorsal = [132.0, 142.0, 184.0];
    k.band = GOLD;
    k.band_frac = 0.3;
    k.rim = Some(GOLD);
    k.eye = GOLD;
    k
}

impl FluteLook {
    /// Whether this fight's FLUTE is the reworked one: a rework fight that gives it form 2 (the engine's
    /// `brain::flute::FORM`). Then also what the engine sent that changes how the baskets and cobras themselves
    /// are drawn.
    pub(super) fn form2_setup(&mut self, p: &PictureCtx, k: usize) {
        let rules = &p.rec.rules;
        let form = match rules.get("forms") {
            Some(Value::List(forms)) => forms.get(k).cloned(),
            _ => None,
        };
        self.form2 = rules.get("rework") == Some(&Value::Int(1)) && form == Some(Value::Int(2));
        self.sizes.clear();
        self.rears.clear();
        if !self.form2 {
            return;
        }
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            match e.kind.as_str() {
                "fx_size" => {
                    self.sizes.insert(e.i(3), e.f(4));
                }
                "fx_rear" => self.rears.entry(e.i(3)).or_default().push((e.t, e.f(4))),
                "fx_basket_gone" => {
                    if let Some(slot) = self.baskets.iter_mut().find(|(id, _)| *id == e.i(3)) {
                        slot.1.t_gone = e.t;
                    }
                }
                _ => {}
            }
        }
    }

    /// How far a cobra's rear is, 0 to 1.
    fn rear_k(&self, bid: i64, t: f64) -> f64 {
        self.rears
            .get(&bid)
            .and_then(|v| v.iter().rev().find(|q| q.0 <= t && t < q.0 + q.1))
            .map_or(0.0, |q| ((t - q.0) / q.1.max(1e-6)).clamp(0.0, 1.0))
    }

    /// How much bigger than a cobra this one is drawn (the king's is bigger; 1 in every fight but a form 2's).
    pub(super) fn size_of(&self, bid: i64) -> f64 {
        self.sizes.get(&bid).copied().unwrap_or(1.0)
    }

    /// Cobra `c` as the new snakes pose it: its kind, its body, and how lit up it is.
    pub(super) fn snake_at(&self, p: &PictureCtx, f: &FrameCtx<'_>, c: &Cobra) -> (Kind, Snake, f64) {
        let t = if super::fv::on() { super::fv::step_t(f.t) } else { f.t };
        let tk = t.min(p.t_ko);
        let sz = self.size_of(c.bid);
        let kind = if sz >= KING_FROM { king_kind() } else { snake::cobra() };
        let size = BIG * sz.min(1.9);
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
            bold::hold_time(p, self.k, &["fang", "dance_fang", "king"], t)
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
                seed: c.bid as f64,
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

    /// Draws cobra `c` the new way; the king wears its crown.
    pub(super) fn form2_cobra(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, c: &Cobra) {
        let (kind, sn, glow) = self.snake_at(p, f, c);
        if super::fv::on() {
            let in_basket = dmath::hypot(c.cp[0] - c.home[0], c.cp[1] - c.home[1]) <= 0.05;
            super::fv::snake(fr, f.cam, &kind, &sn, glow, in_basket);
        } else {
            snake::draw(fr, f.cam, &kind, &sn, glow);
        }
        if self.size_of(c.bid) >= KING_FROM && sn.size > 1.2 {
            crown(fr, f.cam, sn.head, sn.size);
        }
    }

    /// This form's marks in the floor's own light.
    pub(super) fn form2_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if !self.form2 {
            return;
        }
        let (k, t) = (self.k, c.t.min(p.t_ko));
        let fv = super::fv::on();
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_toss" if fv => {}
                "fx_toss" => {
                    // the thrown basket's shadow, and the spot it will land on
                    let s = age / e.f(7).max(1e-6);
                    if (0.0..1.0).contains(&s) {
                        let at = lerp([e.f(3), e.f(4)], [e.f(5), e.f(6)], s);
                        floor::shade(ic, c, at[0], at[1], 0.3, 0.3 + 0.25 * (2.0 * s - 1.0).abs());
                        floor::shade(ic, c, e.f(5), e.f(6), 0.42, 0.22 * s);
                    }
                }
                "king" => {
                    // the floor is broken where the king came up
                    let left = e.f(4) - age;
                    if left > 0.0 {
                        let k_in = (age / 0.2).min(1.0) * (left * 3.0).min(1.0);
                        floor::shade(ic, c, e.f(5), e.f(6), 0.95, 0.5 * k_in);
                        floor::shade(ic, c, e.f(5), e.f(6), 0.6, 0.35 * k_in);
                    }
                }
                _ => {}
            }
        }
        // the snakes' shadows: under the raised head, so its height can be read
        let i = p.sim_i(t);
        let foe = p.run.p(i, 1 - k);
        for (bid, b) in &self.baskets {
            let k_in = Self::basket_k(b, t);
            if fv || k_in < 0.5 || t < b.t_drop + self.beat * self.rise * 0.6 {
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
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_rear" | "fx_aim" if fv => {}
                // the strike's shadow goes first: it creeps from the basket to the enemy, then lies down the lane
                "fx_rear" if age < e.f(4) => {
                    if let Some(from) = self.cobra_spot(p, i, e.i(3)) {
                        let u = age / e.f(4).max(1e-6);
                        for j in 1..=18 {
                            let q = lerp(from, foe, 0.95 * u * f64::from(j) / 18.0);
                            floor::shade(ic, c, q[0], q[1], 0.17, 0.2);
                        }
                    }
                }
                "fx_aim" if age < e.f(8) + 0.1 => {
                    let (ca, sa) = (dmath::cos(e.f(6)), dmath::sin(e.f(6)));
                    for j in 1..=20 {
                        let s = e.f(7) * f64::from(j) / 20.0;
                        floor::shade(ic, c, e.f(4) + ca * s, e.f(5) + sa * s, 0.2, 0.3);
                    }
                }
                "king" if age < e.f(4) => {
                    let k_in = (age / 0.3).min(1.0) * ((e.f(4) - age) * 3.0).min(1.0);
                    floor::shade(ic, c, e.f(5), e.f(6), 1.1, 0.42 * k_in);
                }
                _ => {}
            }
        }
    }

    /// SNAKE DANCE, if it is on at `t`: when it began and how long it lasts.
    pub(super) fn dance_on(&self, p: &PictureCtx, t: f64) -> Option<(f64, f64)> {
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
