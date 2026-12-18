//! OPHICLEIDE with the bold effects (`picture.effects = "bold"`), built to the 1.9.0 attack standard. The hooks of
//! `look.rs` hand over to these when [`PictureCtx::bold`] is set; without it nothing here runs. Everything is drawn
//! from the recorded rows and events, so it draws the same for whichever side fired the move.
//!
//! - **KEYED SERPENT**: the body is a chain of outlined brass segments tapering to a tail tip, joined to the ball by
//!   its crook. Every third segment carries a key cup: a pale padded lid on a post that stands open, lifts a little
//!   higher just before the beat and snaps flat on the clap, with a strip of light flashing along the canvas under
//!   the whole body to show where it bites. A bite is the nearest cup snapping out on its long lever and shutting
//!   on the enemy, held there for a moment.
//! - **SHED SKIN**: the husk is the same chain in pale, hollow rings with a faint glow under it; its lids flash on
//!   each of its own claps and it flickers out as its time ends.
//! - **CONSTRICT**: a landing mark closes on the enemy while the body winds round it (the body grows as long as the
//!   loop); the loop then pulls in tight against the enemy with every lid shut, the enemy is marked stunned, and
//!   each squeeze squashes it, throws a brass ring across the canvas and closes a white ring on it.
//! - **THE SERPENT**: a dashed lane across the ring and two glinting eyes outside the ropes warn of it; then a long
//!   black wooden snake with brass bands, yellow eyes and a flicking brass crook for a tongue winds through over
//!   its own shadow. Its ram is always a heavy hit.

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::bold::floor::{self, Family};
use bf_picture::bold::px;
use bf_picture::bold::{self, HitSize, Status, StatusKind};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::BAYER;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Payload, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, R_BALL as R, to_world};

use super::{BRASS, BodyLine, EYE, HOLLOW, HUSK, OphicleideLook, PAD, SQUASH_S, WOOD, how, resample, state};

/// Seconds the keys stay flat after a clap, and the seconds they take to stand open again.
const SHUT_S: f64 = 0.1;
const OPEN_S: f64 = 0.18;
/// Seconds before a clap the lids lift for it.
const LIFT_S: f64 = 0.14;
/// Seconds the canvas flashes under the body after a clap.
const FLASH_S: f64 = 0.2;
/// Seconds a squeeze's ring runs across the canvas.
const RING_S: f64 = 0.3;

/// One painter item of the bold look.
enum BItem {
    /// A segment of the body: where, its radius, and the key cup on it (how far open, whether it flashes).
    Bead {
        x: f64,
        z: f64,
        r: f64,
        cup: Option<(f64, bool)>,
    },
    /// A segment of a husk: where, its radius, the lid on it (whether it flashes), and whether it is nearly gone.
    Husk {
        x: f64,
        z: f64,
        r: f64,
        lid: Option<bool>,
        faint: bool,
    },
    /// The crook from the ball to the body's first segment.
    Neck { a: [f64; 2], b: [f64; 2], r: f64 },
    /// A key that has snapped out on its lever: from the body, to the enemy's edge, whether it still flashes.
    Snap { from: [f64; 2], to: [f64; 2], flash: bool },
    /// A segment of the great serpent: where, its radius, and whether it is one of its brass bands.
    Great { x: f64, z: f64, r: f64, band: bool },
    /// The great serpent's head: where, its radius, its heading and the clock its tongue flicks by.
    Head { x: f64, z: f64, r: f64, th: f64, t: f64 },
}

/// The distance from `(x, z)` to the segment `a`..`b`.
fn seg_dist(x: f64, z: f64, a: [f64; 2], b: [f64; 2]) -> f64 {
    let (vx, vz) = (b[0] - a[0], b[1] - a[1]);
    let l2 = vx * vx + vz * vz;
    let u = if l2 > 1e-12 {
        (((x - a[0]) * vx + (z - a[1]) * vz) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    dmath::hypot(x - a[0] - u * vx, z - a[1] - u * vz)
}

/// Light on the canvas along the line through `pts`, `half_w` wide on either side, in `tint` at strength `k`, cut
/// into three dithered steps as all light on the canvas is.
fn path_light(ic: &mut [V3], c: &CanvasCtx<'_>, pts: &[[f64; 2]], half_w: f64, tint: V3, k: f64) {
    if pts.len() < 2 || k <= 0.0 || half_w <= 0.0 || half_w.is_nan() {
        return;
    }
    let pts = resample(pts, 0.25);
    let (mut x0, mut x1, mut z0, mut z1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for q in &pts {
        x0 = x0.min(q[0] - half_w);
        x1 = x1.max(q[0] + half_w);
        z0 = z0.min(q[1] - half_w);
        z1 = z1.max(q[1] + half_w);
    }
    for (j, light) in ic.iter_mut().enumerate() {
        let (x, z) = (c.sxp[j], c.szp[j]);
        if x < x0 || x > x1 || z < z0 || z > z1 {
            continue;
        }
        let d = pts
            .windows(2)
            .map(|w| seg_dist(x, z, w[0], w[1]))
            .fold(f64::MAX, f64::min);
        let v = 1.0 - d / half_w;
        if v > 0.0 {
            let stepped = (v.min(1.0) * 3.0 + BAYER[c.ys[j] % 4][c.xs[j] % 4] * 0.9).floor() / 3.0;
            for ch in 0..3 {
                light[ch] += stepped * k * tint[ch];
            }
        }
    }
}

/// A flat lid of radius `rc` lying level at height `y` over `(x, z)`.
fn lid(fr: &mut Frame, cam: &Cam, x: f64, z: f64, y: f64, rc: f64, col: V3) {
    let ring: Vec<V3> = (0..10)
        .map(|n| {
            let a = f64::from(n) * dmath::TAU / 10.0;
            to_world(x + rc * dmath::cos(a), z + rc * dmath::sin(a), y)
        })
        .collect();
    bold::outlined_poly(fr, cam, &ring, col);
}

impl OphicleideLook {
    /// How far the body's key cups stand open at `t`: 0 flat on the clap, 1 open, up to 1.6 as they lift for the
    /// next clap. A coiling body keeps them open and a tight loop shuts them all.
    fn bold_cups(&self, p: &PictureCtx, t: f64, b: &BodyLine) -> (f64, bool) {
        if b.coiled {
            let tight = state::coil_at(&self.coils, t).is_some_and(|c| t >= c.t_tight);
            return (if tight { 0.0 } else { 1.0 }, false);
        }
        match bold::since(p, self.k, &["clap"], t, SHUT_S + OPEN_S) {
            Some((age, _)) if age < SHUT_S => (0.0, age < 0.07),
            Some((age, _)) => (bold::ease_out((age - SHUT_S) / OPEN_S), false),
            None => {
                let lift = bold::until(p, self.k, &["clap"], t, LIFT_S).map_or(0.0, |(u, _)| u);
                (1.0 + 0.6 * lift, false)
            }
        }
    }

    /// A caught enemy is marked stunned for as long as the coil has it.
    pub(super) fn bold_statuses(&self, t: f64) -> Vec<Status> {
        state::coil_at(&self.coils, t)
            .map(|c| Status {
                who: 1 - self.k,
                kind: StatusKind::Stun,
                left: Some(1.0 - (t - c.t0) / (c.t_end - c.t0).max(1e-6)),
            })
            .into_iter()
            .collect()
    }

    /// The great serpent's ram and the loop pulling tight are heavy hits whatever their damage.
    pub(super) fn bold_hit(&self, e: &Event, by_damage: HitSize) -> Option<HitSize> {
        match how(e) {
            "butt" | "constrict" => Some(HitSize::Heavy),
            _ => Some(by_damage),
        }
    }

    pub(super) fn bold_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if !c.in_fight || c.fs[self.k].shattered {
            return;
        }
        let (k, t) = (self.k, c.t);
        let o = 1 - k;
        let brass = bold::light(BRASS);
        // a husk glows faintly where it lies and flashes on each of its claps
        for (pts, hw, left, _) in self.husks(p, t) {
            let flash = bold::since(p, k, &["husk_clap"], t, FLASH_S).map_or(0.0, |(age, _)| 1.0 - age / FLASH_S);
            path_light(
                ic,
                c,
                &pts,
                hw * 2.0,
                bold::light(HUSK),
                0.18 * left.min(0.5) * 2.0 + 0.9 * flash,
            );
        }
        // the body: a strip of light under it on every clap, and a shimmer as the lids lift for the next
        if let Some(b) = self.body_line(p, t).filter(|b| !b.coiled) {
            let flash = bold::since(p, k, &["clap"], t, FLASH_S).map_or(0.0, |(age, _)| 1.0 - age / FLASH_S);
            let lift = bold::until(p, k, &["clap"], t, LIFT_S).map_or(0.0, |(u, _)| u);
            path_light(ic, c, &b.pts, b.hw * 2.3, brass, 1.1 * flash + 0.2 * lift);
        }
        // CONSTRICT: the landing mark closes on the enemy as the loop winds; each squeeze throws a brass ring
        if let (Some(coil), Some((phase, enemy, _))) = (state::coil_at(&self.coils, t), self.coil_row(p, t))
            && phase < 2
        {
            let u = ((t - coil.t0) / (coil.t_tight - coil.t0).max(1e-6)).clamp(0.0, 1.0);
            floor::target(ic, c, enemy[0], enemy[1], R * 1.5, u, brass);
        }
        for &ts in self.squeezes.iter().filter(|&&ts| ts <= t && t < ts + RING_S) {
            let u = (t - ts) / RING_S;
            let e = p.run.p(p.sim_i(ts), o);
            floor::band(
                ic,
                c,
                Family::Brass,
                e[0],
                e[1],
                R * (1.3 + 2.0 * bold::ease_out(u)),
                1.0 - u,
                t,
                brass,
                1.4,
            );
        }
        // THE SERPENT: a dashed lane across the ring while it waits; its head darkens the canvas as it goes
        if let Some(g) = self.great_at(p, t) {
            let head = g.pts[0];
            let (dx, dz) = (dmath::cos(g.th), dmath::sin(g.th));
            if g.going {
                floor::shade(ic, c, head[0], head[1], g.r * 1.4, 0.45);
            } else {
                let go = self
                    .track
                    .iter()
                    .find(|h| h.going && h.i > c.i)
                    .map_or(1.0, |h| (h.i - c.i) as f64 / p.rec_fps());
                let u = (g.age / (g.age + go).max(1e-6)).clamp(0.0, 1.0);
                let far = [head[0] + dx * (2.0 * A + 3.0), head[1] + dz * (2.0 * A + 3.0)];
                floor::dashes(
                    ic,
                    c,
                    head,
                    far,
                    g.r * 0.9,
                    0.7,
                    t * 4.0,
                    bold::light(EYE),
                    0.3 + 0.6 * u,
                );
            }
        }
    }

    pub(super) fn bold_items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        if !f.in_fight || f.fs[self.k].shattered {
            return Vec::new();
        }
        let t = f.t;
        let mut out: Vec<(f64, Payload)> = Vec::new();
        let depth_at = |x: f64, z: f64, y: f64| f.cam.depth(&[to_world(x, z, y)])[0];
        // the husks: flickering out over the last of their time
        for (pts, hw, left, clap) in self.husks(p, t) {
            if left < 0.12 && f.f.is_multiple_of(2) {
                continue;
            }
            let flash = clap && bold::since(p, self.k, &["husk_clap"], t, 0.07).is_some();
            for (n, (x, z, r)) in Self::beads(&pts, hw).into_iter().enumerate() {
                let lid = (n % 3 == 1 && r > hw * 0.6).then_some(flash);
                out.push((
                    depth_at(x, z, r),
                    Box::new(BItem::Husk {
                        x,
                        z,
                        r,
                        lid,
                        faint: left < 0.35,
                    }),
                ));
            }
        }
        // the body, its crook and its key cups
        if let Some(b) = self.body_line(p, t) {
            let (open, flash) = self.bold_cups(p, t, &b);
            let beads = Self::beads(&b.pts, b.hw);
            if let Some(&(x, z, _)) = beads.first() {
                let me = f.fs[self.k].p;
                let mid = [(me[0] + x) / 2.0, (me[1] + z) / 2.0];
                out.push((
                    depth_at(mid[0], mid[1], R * 0.5) + 0.02,
                    Box::new(BItem::Neck {
                        a: me,
                        b: [x, z],
                        r: b.hw,
                    }),
                ));
            }
            for (n, (x, z, r)) in beads.into_iter().enumerate() {
                let cup = (n % 3 == 1 && r > b.hw * 0.6).then_some((open, flash));
                out.push((depth_at(x, z, r), Box::new(BItem::Bead { x, z, r, cup })));
            }
        }
        // a bite: the key that snapped out, held on the enemy for a moment
        for (from, to, age) in self.snaps(p, t) {
            let mid = [(from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0];
            out.push((
                depth_at(mid[0], mid[1], R) - 0.05,
                Box::new(BItem::Snap {
                    from,
                    to,
                    flash: age < 0.05,
                }),
            ));
        }
        // the great serpent: rising behind the ropes, then winding through
        if let Some(g) = self.great_at(p, t) {
            let rise = if g.going {
                1.0
            } else {
                0.35 + 0.65 * bold::ease_out(g.age / 0.5)
            };
            for (n, (x, z, r)) in Self::great_beads(&g).into_iter().enumerate() {
                let r = r * rise;
                let item = if n == 0 {
                    BItem::Head { x, z, r, th: g.th, t }
                } else {
                    BItem::Great {
                        x,
                        z,
                        r,
                        band: n % 6 == 3,
                    }
                };
                out.push((depth_at(x, z, r), Box::new(item)));
            }
        }
        out
    }

    pub(super) fn bold_draw_item(&self, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let cam = f.cam;
        match payload.downcast_ref::<BItem>() {
            Some(&BItem::Bead { x, z, r, cup }) => {
                bold::blob(fr, cam, to_world(x, z, r), r, BRASS);
                if let Some((open, flash)) = cup {
                    // the key cup: a padded lid on a post, level over the segment; shut, it lies flat on it
                    let top = 2.0 * r;
                    let up = 0.015 + 0.2 * open;
                    if open > 0.05 {
                        fr.line(
                            cam,
                            &[to_world(x, z, top - 0.03), to_world(x, z, top + up)],
                            bold::INK,
                            2,
                        );
                    }
                    let col = if flash {
                        bold::WHITE
                    } else if open > 0.05 {
                        PAD
                    } else {
                        bold::pale(BRASS)
                    };
                    lid(fr, cam, x, z, top + up, r * 0.95, col);
                }
            }
            Some(&BItem::Husk { x, z, r, lid: l, faint }) => {
                // a hollow ring of old skin
                let pc = cam.to_cam(&[to_world(x, z, r)])[0];
                if pc[2] <= cam.near {
                    return;
                }
                let s = cam.proj(&[pc])[0];
                let rp = (r * cam.f / pc[2]).max(2.5);
                if !faint {
                    fr.disc(s, rp + 1.2, bold::INK, 14, 0.0, Some(pc[2]));
                }
                fr.disc(s, rp, HUSK, 14, 0.0, Some(pc[2] - 0.01));
                fr.disc(s, rp * 0.55, HOLLOW, 10, 0.0, Some(pc[2] - 0.02));
                if let Some(flash) = l {
                    lid(
                        fr,
                        cam,
                        x,
                        z,
                        2.0 * r + 0.015,
                        r * 0.9,
                        if flash { bold::WHITE } else { HUSK },
                    );
                }
            }
            Some(&BItem::Neck { a, b, r }) => {
                // the crook: a thin brass tube from the ball's edge down to the first segment
                let d = dmath::hypot(b[0] - a[0], b[1] - a[1]).max(1e-9);
                let (ux, uz) = ((b[0] - a[0]) / d, (b[1] - a[1]) / d);
                let from = to_world(a[0] + ux * R * 0.8, a[1] + uz * R * 0.8, R * 0.55);
                let over = to_world(
                    (a[0] + b[0]) / 2.0 + ux * R * 0.3,
                    (a[1] + b[1]) / 2.0 + uz * R * 0.3,
                    R * 0.7,
                );
                bold::thick_line(fr, cam, &[from, over, to_world(b[0], b[1], r)], BRASS, 4);
            }
            Some(&BItem::Snap { from, to, flash }) => {
                // the lever: up from the body, over an elbow, down onto the enemy, with the cup shut on it
                let d = dmath::hypot(to[0] - from[0], to[1] - from[1]).max(1e-9);
                let (ux, uz) = ((to[0] - from[0]) / d, (to[1] - from[1]) / d);
                let root = to_world(from[0], from[1], R * 0.45);
                let elbow = to_world(from[0] + ux * d * 0.45, from[1] + uz * d * 0.45, R * 1.25);
                let tip = to_world(to[0], to[1], R * 0.9);
                bold::thick_line(fr, cam, &[root, elbow, tip], BRASS, 4);
                bold::blob(fr, cam, root, 0.07, BRASS);
                bold::blob(fr, cam, elbow, 0.07, BRASS);
                bold::blob(fr, cam, tip, 0.2, if flash { bold::WHITE } else { PAD });
            }
            Some(&BItem::Great { x, z, r, band }) => {
                bold::blob(fr, cam, to_world(x, z, r * 0.9), r, if band { BRASS } else { WOOD });
            }
            Some(&BItem::Head { x, z, r, th, t }) => {
                let y = r * 0.9;
                let centre = to_world(x, z, y);
                bold::blob(fr, cam, centre, r, WOOD);
                let (fx, fz) = (dmath::cos(th), dmath::sin(th));
                let depth = cam.depth(&[centre])[0];
                // its tongue: the serpent's brass crook, flicking, with the ivory mouthpiece on its tip
                let flick = 0.5 * dmath::sin(t * 19.0);
                let (tx, tz) = (dmath::cos(th + flick), dmath::sin(th + flick));
                let root = [x + fx * r * 0.9, z + fz * r * 0.9];
                let bend = [root[0] + fx * r * 0.45, root[1] + fz * r * 0.45];
                let tip = [bend[0] + tx * r * 0.4, bend[1] + tz * r * 0.4];
                let tongue = [
                    to_world(root[0], root[1], y * 0.8),
                    to_world(bend[0], bend[1], y * 0.75),
                    to_world(tip[0], tip[1], y * 0.9),
                ];
                if cam.depth(&[tongue[0]])[0] < depth + r * 0.5 {
                    bold::thick_line(fr, cam, &tongue, BRASS, 3);
                    bold::matte_blob(fr, cam, tongue[2], r * 0.1, PAD);
                }
                // two yellow eyes, each hidden when the head is turned away from it
                for side in [-1.0, 1.0] {
                    let ex = x + fx * r * 0.5 - fz * r * 0.5 * side;
                    let ez = z + fz * r * 0.5 + fx * r * 0.5 * side;
                    let eye = to_world(ex, ez, y + r * 0.5);
                    if cam.depth(&[eye])[0] > depth + r * 0.35 {
                        continue;
                    }
                    bold::blob(fr, cam, eye, r * 0.2, EYE);
                    let pupil = to_world(ex + fx * r * 0.14, ez + fz * r * 0.14, y + r * 0.5);
                    bold::matte_blob(fr, cam, pupil, r * 0.08, bold::INK);
                }
            }
            None => {}
        }
    }

    pub(super) fn bold_after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, _drawn: &[DrawnBall]) {
        if !f.in_fight || f.fs[self.k].shattered {
            return;
        }
        let (k, t) = (self.k, f.t);
        // each squeeze: a white ring closes on the enemy
        for &ts in self.squeezes.iter().filter(|&&ts| ts <= t && t < ts + SQUASH_S) {
            let u = (t - ts) / SQUASH_S;
            let e = f.fs[1 - k].p;
            let at = bold::at(f.cam, e[0], e[1], R);
            let rp = bold::px_per_unit(f.cam, e[0], e[1], R) * R;
            px::ink_ring(img, at, rp * (2.1 - 0.9 * u), 2.0, bold::WHITE, 1.0 - u * u);
        }
        // THE SERPENT waiting: its eyes glint from outside the ropes
        if let Some(g) = self.great_at(p, t).filter(|g| !g.going) {
            let head = g.pts[0];
            let (fx, fz) = (dmath::cos(g.th), dmath::sin(g.th));
            let pulse = 0.6 + 0.4 * dmath::sin(t * 13.0);
            for side in [-1.0, 1.0] {
                let ex = head[0] + fx * g.r * 0.5 - fz * g.r * 0.5 * side;
                let ez = head[1] + fz * g.r * 0.5 + fx * g.r * 0.5 * side;
                let at = bold::at(f.cam, ex, ez, g.r * 1.2);
                px::glint(img, at, 5.0 + 3.0 * pulse, EYE, pulse);
            }
        }
    }
}
