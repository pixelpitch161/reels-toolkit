//! SUB-CONTRABASS SAX's humming ropes in the picture (they glow RED HOT after its notes), and the floor tools its
//! standard attack shares with `lacquer.rs` (26 HERTZ, TIMBER and the footfalls in liquid lacquer). All of it is
//! drawn from the events of `bf_sim::brain::subsax`; `specials.rs` has the three specials.

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::floor;
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, ROPE_Y};

use super::look::SubContrabassSaxLook;
use super::shared::recent;

/// Fire, the yellow of its heart, dust, and a wire glowing red.
pub(super) const FIRE: V3 = [255.0, 112.0, 36.0];
const EMBER: V3 = [255.0, 214.0, 84.0];
const DUST: V3 = [228.0, 210.0, 186.0];
const HOT: V3 = [255.0, 66.0, 40.0];
/// Light the colour of fire.
const BLAZE: V3 = [1.4, 0.45, 0.08];

/// Whether the ring-frame point is on the floor.
pub(super) fn inside(x: f64, z: f64) -> bool {
    x.abs() <= A && z.abs() <= A
}

/// Whether the screen point `q` is on a drawn ball (`pad` times its radius).
pub(super) fn on_ball(drawn: &[DrawnBall], q: (f64, f64), pad: f64) -> bool {
    drawn
        .iter()
        .any(|d| dmath::hypot(q.0 - d.s.0, q.1 - d.s.1) < d.rp * pad)
}

/// The points of an arc of radius `r` round `(x, z)` in the ring frame.
pub(super) fn arc_pts(x: f64, z: f64, r: f64, a0: f64, a1: f64, n: usize) -> Vec<[f64; 2]> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            [x + r * dmath::cos(a), z + r * dmath::sin(a)]
        })
        .collect()
}

/// A line on the floor at height `y` as stretches on the screen: only what is inside the ropes and not on a ball
/// of `drawn`.
pub(super) fn runs(cam: &Cam, pts: &[[f64; 2]], y: f64, drawn: &[DrawnBall]) -> Vec<Vec<(f64, f64)>> {
    let (mut out, mut cur) = (Vec::new(), Vec::new());
    for q in pts {
        let s = bold::at(cam, q[0], q[1], y);
        if inside(q[0], q[1]) && !on_ball(drawn, s, 1.0) {
            cur.push(s);
        } else if cur.len() > 1 {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.clear();
        }
    }
    if cur.len() > 1 {
        out.push(cur);
    }
    out
}

/// A puff of dust.
pub(super) fn puff(img: &mut Pic, c: (f64, f64), r: f64, a: f64) {
    if r < 1.0 || a <= 0.0 {
        return;
    }
    px::disc(img, c, r + 2.0, [70.0, 58.0, 66.0], a * 0.8);
    px::disc(img, c, r, DUST, a);
    px::disc(img, (c.0 - r * 0.25, c.1 - r * 0.25), r * 0.55, bold::WHITE, a * 0.7);
}

/// A point of a rope: side `sg` of axis `ax`, `s` along it, at height `y`.
fn rope_pt(cam: &Cam, ax: usize, sg: f64, s: f64, y: f64) -> (f64, f64) {
    let mut q = [0.0, 0.0];
    q[ax] = sg * A;
    q[1 - ax] = s;
    bold::at(cam, q[0], q[1], y)
}

const SIDES: [(usize, f64); 4] = [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)];

impl SubContrabassSaxLook {
    /// Until when the ropes hum at `t`, and for how long a hum lasts.
    fn hum_at(&self, p: &PictureCtx, t: f64) -> Option<(f64, f64)> {
        let mut out: Option<(f64, f64)> = None;
        for e in recent(p, self.k, t, 3.0) {
            if e.kind == "fx_hum" {
                out = Some((e.t + e.f(3), e.f(3)));
            }
        }
        out.filter(|o| t < o.0)
    }

    /// The ropes glow red while they hum: their heat on the floor's edge.
    pub(super) fn hum_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        if let Some((until, _)) = self.hum_at(p, t) {
            let a = ((until - t) / 0.25).min(1.0);
            for (ax, sg) in SIDES {
                let (mut q0, mut q1) = ([0.0, 0.0], [0.0, 0.0]);
                q0[ax] = sg * (A - 0.08);
                q1[ax] = sg * (A - 0.08);
                q0[1 - ax] = -A;
                q1[1 - ax] = A;
                floor::lane(ic, c, q0, q1, 0.42, BLAZE, 0.75 * a);
            }
        }
    }

    /// The ropes while they hum.
    pub(super) fn hum_now(&self, p: &PictureCtx, img: &mut Pic, cam: &Cam, t: f64) {
        if let Some((until, _)) = self.hum_at(p, t) {
            hum_ink(img, cam, t, ((until - t) / 0.25).min(1.0));
        }
    }
}

// ---- 26 HERTZ, the black tide

// ---- TIMBER, a demolition

// ---- the footfalls: shock rings

// ---- the ropes hum: red hot

/// The ropes glow like a heater's wire, and the air over them shimmers.
fn hum_ink(img: &mut Pic, cam: &Cam, t: f64, a: f64) {
    for (idx, (ax, sg)) in SIDES.into_iter().enumerate() {
        for y in ROPE_Y {
            let pts = [rope_pt(cam, ax, sg, -A, y), rope_pt(cam, ax, sg, A, y)];
            px::polyline(img, &pts, 5.5, HOT, 0.9 * a);
            px::polyline(img, &pts, 2.8, EMBER, a);
            px::polyline(
                img,
                &pts,
                1.0,
                bold::WHITE,
                a * (0.5 + 0.5 * dmath::sin(t * 30.0).abs()),
            );
        }
        for j in 0..5u64 {
            let s = A * (2.0 * px::rnd(idx as u64 * 13 + j, 1) - 1.0) * 0.92;
            let rise = (t * 0.9 + px::rnd(idx as u64 * 13 + j, 2)).fract();
            let line: Vec<(f64, f64)> = (0..=4)
                .map(|i| {
                    let y = ROPE_Y[2] + 0.1 + 0.5 * rise + 0.07 * f64::from(i);
                    let q = rope_pt(cam, ax, sg, s, y);
                    (q.0 + 2.5 * dmath::sin(t * 14.0 + f64::from(i) * 1.7 + j as f64), q.1)
                })
                .collect();
            px::polyline(img, &line, 1.5, bold::WHITE, 0.6 * (1.0 - rise) * a);
        }
    }
}

/// A rope bites the enemy: it sizzles.
pub(super) fn hum_hit_ink(img: &mut Pic, cam: &Cam, e: &Event, age: f64, foe: Option<&DrawnBall>, t: f64) {
    let (x, z) = (e.f(3), e.f(4));
    let (ax, sg, s) = if x.abs() > z.abs() {
        (0, x.signum(), z)
    } else {
        (1, z.signum(), x)
    };
    let w = age / 0.35;
    let seed = (e.t * 1000.0) as u64;
    let at_rope = rope_pt(cam, ax, sg, s, ROPE_Y[1]);
    let body = foe.map_or(at_rope, |o| o.s);
    px::ink_star(img, at_rope, 13.0 + 44.0 * age, 5.0, 8, e.t * 3.0, FIRE, 1.0 - w);
    for j in 0..5 {
        let c = (
            body.0 + 11.0 * (f64::from(j) - 2.0) + 4.0 * dmath::sin(t * 12.0 + f64::from(j)),
            body.1 - 14.0 - 60.0 * w - 5.0 * f64::from(j),
        );
        puff(img, c, 5.0 + 7.0 * w, 1.0 - w);
    }
    px::chips(img, at_rope, age, 0.35, 9, 40.0, seed, EMBER);
}
