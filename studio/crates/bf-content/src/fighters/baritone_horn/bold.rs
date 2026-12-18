//! BARITONE HORN with the bold effects (`picture.effects = "bold"`), built to the 1.9.0 standard: the shared
//! effects (S1 to S12, the side banners) come from the ring; these are its own moves. The hooks of `look.rs` hand
//! over to these when [`PictureCtx::bold`] is set; without it nothing here runs.
//!
//! - **TRIAD**: the whole triangle is marked on the floor from the first sixteenth, a dashed line running round
//!   it (S3). Each silver cap flies out in an arc with a trail, a pearl button on top, and lands on its corner;
//!   gold bars join the caps that are down. Once all three are down the floor inside glows and pulses brighter
//!   until the chord rings: a white flash of the whole triangle and a brass ring from its middle. A chord that
//!   caught the enemy shows the next, wider triangle as a dotted outline for a beat; a chord that missed fizzles
//!   grey.
//! - **INVERSION**: the caps land at once, then each streaks through the middle to the far side on a white lane,
//!   with speed lines; the flipped triangle rings.
//! - **SUSPENSION**: the caps land wide; three wavy strings run from them to the caught enemy and tighten,
//!   whitening, until they are straight; the enemy is marked pinned with its time draining; the resolve is a
//!   heavy hit, the triangle flashing as the strings let go.
//! - **NOT A EUPHONIUM**: its own side banner reads EUPHONIUM, shakes, and NOT A is stamped across it in red; the
//!   horn flushes red and steams; three ribbons fan out from the bell and twist into one rope to the enemy; every
//!   tap pops a note off the enemy's end; the last note snaps the rope straight and white and is a heavy hit.

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::bold::floor::{self, Family};
use bf_picture::bold::px;
use bf_picture::bold::{self, BannerPlay, HitSize, Status, StatusKind};
use bf_picture::camera::V3;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Payload, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, to_world};

use super::{ARC_Y, BaritoneHornLook, CAP_Y, FLUSH, Figure, GOLD, HOT, PEARL, SILVER, how};

/// Seconds a chord's flash shows.
const FLASH_S: f64 = 0.45;
/// Seconds the rope stays, straight and white, after its last note.
const SNAP_S: f64 = 0.3;
/// A cap's radius as it is drawn, in ring units (bigger than life, so it reads).
const CAP_R: f64 = 0.16;
/// The pale blue-white of SUSPENSION's strings and floor.
const HUSH: V3 = [206.0, 226.0, 255.0];

/// One painter item of the bold look.
enum BItem {
    /// A cap: where, how high in its arc.
    Cap(f64, f64, f64),
    /// A gold bar between two caps on the floor, and how bright (0 to 1).
    Bar([f64; 2], [f64; 2], f64),
}

/// The roster numbers the bold moves read, taken in `setup_as` from its `cfg`.
#[derive(Clone, Debug, Default)]
pub(super) struct Nums {
    /// How much a triangle grows after a chord that lands, and its largest size, in ball radii.
    grow: f64,
    size_max: f64,
    /// The beats NOT A EUPHONIUM winds up for.
    wind: f64,
}

impl Nums {
    /// The numbers of the roster entry `cfg`.
    pub(super) fn of(cfg: &FighterCfg) -> Nums {
        let raw = &cfg.raw;
        Nums {
            grow: raw["weapon"]["grow"].as_f64().unwrap_or(0.15),
            size_max: raw["weapon"]["size_max"].as_f64().unwrap_or(3.2),
            wind: raw["abilities"]["low"]["wind_beats"].as_f64().unwrap_or(2.0),
        }
    }
}

/// A number from 0 to 1 that is always the same for the same `(a, b)`.
fn hash(a: i64, b: i64) -> f64 {
    let v = dmath::sin(a as f64 * 12.9898 + b as f64 * 78.233) * 43_758.545_3;
    v - v.floor()
}

/// The floor inside the triangle `tri` lit by `k * tint`, a little less along its edges.
fn tri_fill(ic: &mut [V3], c: &CanvasCtx<'_>, tri: &[[f64; 2]; 3], tint: V3, k: f64) {
    if k <= 0.0 {
        return;
    }
    let (cx, cz) = (
        (tri[0][0] + tri[1][0] + tri[2][0]) / 3.0,
        (tri[0][1] + tri[1][1] + tri[2][1]) / 3.0,
    );
    let far = tri
        .iter()
        .map(|q| dmath::hypot(q[0] - cx, q[1] - cz))
        .fold(0.0, f64::max);
    let turn = (tri[1][0] - tri[0][0]) * (tri[2][1] - tri[0][1]) - (tri[1][1] - tri[0][1]) * (tri[2][0] - tri[0][0]);
    if turn.abs() < 1e-9 || !far.is_finite() {
        return;
    }
    let sign = turn.signum();
    // each edge as (a point on it, its unit normal pointing inside)
    let mut edges = [([0.0; 2], [0.0; 2]); 3];
    for (e, edge) in edges.iter_mut().enumerate() {
        let (a, b) = (tri[e], tri[(e + 1) % 3]);
        let len = dmath::hypot(b[0] - a[0], b[1] - a[1]).max(1e-9);
        *edge = (a, [-(b[1] - a[1]) / len * sign, (b[0] - a[0]) / len * sign]);
    }
    for (j, light) in ic.iter_mut().enumerate() {
        let (x, z) = (c.sxp[j], c.szp[j]);
        if (x - cx).abs() > far || (z - cz).abs() > far {
            continue;
        }
        let inside = edges
            .iter()
            .map(|(a, n)| (x - a[0]) * n[0] + (z - a[1]) * n[1])
            .fold(f64::INFINITY, f64::min);
        if inside > 0.0 {
            let v = if inside > 0.14 { 1.0 } else { 0.55 };
            for ch in 0..3 {
                light[ch] += k * v * tint[ch];
            }
        }
    }
}

/// The triangle `tri` scaled by `s` about `c`.
fn scaled(tri: &[[f64; 2]; 3], c: [f64; 2], s: f64) -> [[f64; 2]; 3] {
    tri.map(|q| [c[0] + (q[0] - c[0]) * s, c[1] + (q[1] - c[1]) * s])
}

/// Whether the screen point is on one of the drawn balls.
fn on_ball(drawn: &[DrawnBall], s: (f64, f64)) -> bool {
    drawn.iter().any(|d| dmath::hypot(s.0 - d.s.0, s.1 - d.s.1) < d.rp)
}

/// The screen points of a strand from `a` to `b` (screen points): `waves` waves of `amp` pixels across it.
fn strand(a: (f64, f64), b: (f64, f64), amp: f64, waves: f64, phase: f64) -> Vec<(f64, f64)> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let n = dmath::hypot(dx, dy).max(1e-9);
    (0..=28)
        .map(|j| {
            let u = f64::from(j) / 28.0;
            let off = amp * dmath::sin(dmath::PI * u) * dmath::sin(dmath::TAU * waves * u + phase);
            (a.0 + dx * u - dy / n * off, a.1 + dy * u + dx / n * off)
        })
        .collect()
}

/// The point `d` pixels from `a` toward `b`.
fn toward(a: (f64, f64), b: (f64, f64), d: f64) -> (f64, f64) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let n = dmath::hypot(dx, dy).max(1e-9);
    (a.0 + dx / n * d, a.1 + dy / n * d)
}

impl BaritoneHornLook {
    /// The colour of a figure's light on the floor, by its mode.
    fn tint(g: &Figure) -> V3 {
        match g.mode {
            2 => HUSH,
            1 => HOT,
            _ => GOLD,
        }
    }

    /// SUSPENSION pins the enemy: the pin ring drains with the hold.
    pub(super) fn bold_statuses(&self, t: f64) -> Vec<Status> {
        self.holds
            .iter()
            .find(|h| h.t0 <= t && t < h.t1)
            .map(|h| Status {
                who: 1 - self.k,
                kind: StatusKind::Pin,
                left: Some(1.0 - (t - h.t0) / (h.t1 - h.t0).max(1e-6)),
            })
            .into_iter()
            .collect()
    }

    /// The rope's taps and the pin are taps; the resolve and the last note are heavy whatever their damage.
    pub(super) fn bold_hit(&self, e: &Event, by_damage: HitSize) -> Option<HitSize> {
        Some(match how(e) {
            "rope" | "suspend" => HitSize::Tap,
            "suspension" | "not_euph" => HitSize::Heavy,
            _ => by_damage,
        })
    }

    /// NOT A EUPHONIUM's banner: it reads EUPHONIUM, shakes, and NOT A is stamped across it half-way through the
    /// wind-up.
    pub(super) fn bold_banner_play(&self, p: &PictureCtx, name: &str, u: f64) -> Option<BannerPlay> {
        self.banner_at(name, p.show.grid.beat, u)
    }

    /// [`BaritoneHornLook::bold_banner_play`] at `beat` seconds a beat.
    fn banner_at(&self, name: &str, beat: f64, u: f64) -> Option<BannerPlay> {
        let hide = name.find("EUPHONIUM").filter(|&i| i > 0)?;
        let wind = self.nums.wind * beat;
        let stamp_at = (wind * 0.5).max(0.3);
        let shake = if (stamp_at - 0.25..stamp_at).contains(&u) {
            if ((u * 30.0).floor() as i64) % 2 == 0 {
                3.0
            } else {
                -3.0
            }
        } else {
            0.0
        };
        Some(BannerPlay {
            hide: name[..hide].chars().count(),
            shake,
            stamp: (u >= stamp_at).then(|| ((u - stamp_at) / 0.12).clamp(0.0, 1.0)),
            more: None,
        })
    }

    pub(super) fn bold_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if !c.in_fight {
            return;
        }
        let t = c.t;
        let beat = p.show.grid.beat.max(1e-6);
        let rows = self.live(p, t);
        // the triangle that is being played
        if let (Some(tr), Some(g)) = (rows.iter().find(|r| r.kind == 1), self.fig_at(t)) {
            let tint = bold::light(Self::tint(g));
            match self.corners(p, g, t) {
                Some(tri) => {
                    let edges = [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])];
                    if tr.a < 0.5 {
                        // building: the whole triangle is marked from the start, a dashed line running round it
                        tri_fill(ic, c, &tri, tint, 0.08 + 0.18 * tr.c);
                        for (a, b) in edges {
                            floor::dashes(ic, c, a, b, 0.05, 0.22, t * 4.0, tint, 0.55 + 0.35 * tr.c);
                        }
                    } else {
                        // closed (or holding): the floor inside glows, pulsing with the music, brighter to the
                        // chord
                        let pulse = 0.8 + 0.2 * dmath::sin(dmath::TAU * (t - p.show.grid.t_fight) / beat * 2.0);
                        let glow = if tr.a > 1.5 {
                            0.35 + 0.25 * tr.c
                        } else {
                            0.25 + 0.6 * bold::ease_in(tr.c)
                        };
                        tri_fill(ic, c, &tri, tint, glow * pulse);
                        for (a, b) in edges {
                            floor::lane(ic, c, a, b, 0.06, tint, 0.9);
                        }
                    }
                }
                // a figure called off before all its caps were sent: mark where the sent ones land
                None => {
                    for q in g.to.iter().flatten() {
                        floor::target(ic, c, q[0], q[1], 0.16, tr.c.clamp(0.0, 1.0), tint);
                    }
                }
            }
            // a cap that is down glows on its corner; a crossing cap leaves a white lane behind it
            for r in rows.iter().filter(|r| r.down()) {
                floor::disc(ic, c, r.x0, r.z0, 0.2, tint, 0.8);
                if r.c == 3.0
                    && let Some(from) = g.to[(r.a as usize).min(2)]
                {
                    floor::lane(ic, c, from, [r.x0, r.z0], 0.07, bold::light(bold::WHITE), 1.2);
                }
            }
        }
        // a chord that rang: the whole triangle flashes and a brass ring bursts from its middle; a landed TRIAD
        // shows the next, wider triangle dotted for a beat; a miss fizzles
        for g in self.figs.iter().filter(|g| g.end <= t && t < g.end + beat.max(FLASH_S)) {
            let (Some(landed), Some(tri)) = (g.rang, self.corners(p, g, t)) else {
                continue;
            };
            let age = t - g.end;
            let u = age / FLASH_S;
            if landed {
                if u < 1.0 {
                    tri_fill(ic, c, &tri, bold::light(bold::WHITE), 1.6 * (1.0 - u) * (1.0 - u));
                    let big = if g.mode == 2 { 2.6 } else { 1.8 };
                    floor::band(
                        ic,
                        c,
                        Family::Brass,
                        g.c[0],
                        g.c[1],
                        g.size * (0.5 + big * bold::ease_out(u)),
                        1.0 - u,
                        t,
                        bold::light(GOLD),
                        1.5,
                    );
                }
                if g.mode == 0 && age < beat {
                    let old = (g.size / R).max(1e-6);
                    let new = (old + self.nums.grow).min(self.nums.size_max.max(old));
                    let wider = scaled(&tri, g.c, new / old);
                    for e in 0..3 {
                        floor::dashes(
                            ic,
                            c,
                            wider[e],
                            wider[(e + 1) % 3],
                            0.04,
                            0.12,
                            0.0,
                            bold::light(GOLD),
                            0.7 * (1.0 - age / beat),
                        );
                    }
                }
            } else if u < 0.6 {
                tri_fill(ic, c, &tri, [0.5, 0.5, 0.55], 0.3 * (1.0 - u / 0.6));
            }
        }
        // NOT A EUPHONIUM winding up: a red dashed lane runs from the horn at the enemy (S3)
        if let Some(r) = rows.iter().find(|r| r.kind == 3 && r.d == 0.0)
            && let Some(q) = self.rope_at(t)
        {
            let u = ((t - q.t0) / (q.drill - q.t0).max(1e-6)).clamp(0.0, 1.0);
            floor::dashes(
                ic,
                c,
                [r.x0, r.z0],
                [r.b, r.c],
                0.09,
                0.24,
                t * 6.0,
                bold::light(FLUSH),
                0.35 + 0.5 * u,
            );
        }
    }

    pub(super) fn bold_items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        if !f.in_fight || f.fs[self.k].shattered {
            return Vec::new();
        }
        let rows = self.live(p, f.t);
        let depth_at = |x: f64, z: f64, y: f64| f.cam.depth(&[to_world(x, z, y)])[0];
        let mut out: Vec<(f64, Payload)> = Vec::new();
        // the gold bars between the caps that are down (under the balls)
        let charge = rows.iter().find(|r| r.kind == 1).map_or(0.0, |r| r.c);
        let down: Vec<[f64; 2]> = rows.iter().filter(|r| r.down()).map(|r| [r.x0, r.z0]).collect();
        let pairs: &[(usize, usize)] = match down.len() {
            2 => &[(0, 1)],
            3 => &[(0, 1), (1, 2), (2, 0)],
            _ => &[],
        };
        for &(a, b) in pairs {
            let mid = [(down[a][0] + down[b][0]) / 2.0, (down[a][1] + down[b][1]) / 2.0];
            out.push((
                depth_at(mid[0], mid[1], 0.0) + 1.0,
                Box::new(BItem::Bar(down[a], down[b], charge)),
            ));
        }
        // the caps
        for r in rows.iter().filter(|r| r.kind == 0) {
            let y = CAP_Y + ARC_Y * r.b;
            out.push((depth_at(r.x0, r.z0, y) - 0.02, Box::new(BItem::Cap(r.x0, r.z0, y))));
        }
        out
    }

    pub(super) fn bold_draw_item(&self, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        match payload.downcast_ref::<BItem>() {
            Some(&BItem::Cap(x, z, y)) => {
                // a short stem, the silver cap and its pearl button
                bold::thin_line(fr, f.cam, &[to_world(x, z, y - 0.12), to_world(x, z, y)], SILVER);
                bold::blob(fr, f.cam, to_world(x, z, y), CAP_R, SILVER);
                bold::blob(fr, f.cam, to_world(x, z, y + CAP_R * 0.7), CAP_R * 0.55, PEARL);
            }
            Some(&BItem::Bar(a, b, charge)) => {
                let col = [0, 1, 2].map(|ch| GOLD[ch] + (HOT[ch] - GOLD[ch]) * charge.clamp(0.0, 1.0));
                let pts = [to_world(a[0], a[1], CAP_Y * 0.6), to_world(b[0], b[1], CAP_Y * 0.6)];
                bold::thick_line(fr, f.cam, &pts, col, if charge > 0.6 { 4 } else { 3 });
            }
            None => {}
        }
    }

    pub(super) fn bold_after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if !f.in_fight {
            return;
        }
        let (k, t) = (self.k, f.t);
        let rows = self.live(p, t);
        let i = p.sim_i(t.min(p.t_ko));
        let ball = |kk: usize| drawn.iter().find(|d| d.k == kk);
        // a flying cap trails two short streaks (where it was one and two frames ago); a crossing one has speed
        // lines
        for r in rows.iter().filter(|r| r.kind == 0 && r.c != 1.0) {
            let now = bold::at(f.cam, r.x0, r.z0, CAP_Y + ARC_Y * r.b);
            let mut last = now;
            for (j, back) in [1usize, 2].into_iter().enumerate() {
                let Some(q) = self
                    .rows_at(p, i.saturating_sub(p.lf(back)))
                    .into_iter()
                    .find(|q| q.kind == 0 && q.a == r.a && q.c == r.c)
                else {
                    break;
                };
                let was = bold::at(f.cam, q.x0, q.z0, CAP_Y + ARC_Y * q.b);
                px::line(
                    img,
                    last,
                    was,
                    2.0 - j as f64 * 0.8,
                    bold::pale(SILVER),
                    0.7 - 0.3 * j as f64,
                );
                if j == 0 && r.c == 3.0 {
                    px::speed_lines(img, now, 5.0, (now.0 - was.0, now.1 - was.1), 16.0, 4, bold::WHITE, 0.8);
                }
                last = was;
            }
        }
        // SUSPENSION: three wavy strings from the caps to the enemy, tightening and whitening
        if let Some(e) = ball(1 - k) {
            for r in rows.iter().filter(|r| r.kind == 2) {
                let cap = bold::at(f.cam, r.x0, r.z0, CAP_Y + CAP_R);
                let end = toward(e.s, cap, e.rp);
                let slack = 1.0 - r.d.clamp(0.0, 1.0);
                let pts = strand(cap, end, 7.0 * slack, 2.5, t * 18.0 + r.a * 2.0);
                let col = [0, 1, 2].map(|ch| HUSH[ch] + (bold::WHITE[ch] - HUSH[ch]) * (1.0 - slack));
                px::ink_polyline(img, &pts, 1.2 + 0.8 * (1.0 - slack), col, 0.95);
                px::glint(
                    img,
                    end,
                    2.0 + 2.0 * (1.0 - slack),
                    bold::WHITE,
                    0.4 + 0.6 * (1.0 - slack),
                );
            }
        }
        // NOT A EUPHONIUM
        let (Some(me), Some(e)) = (ball(k), ball(1 - k)) else {
            return;
        };
        let wine = bold::pale(p.col[k]);
        if let Some(q) = self.rope_at(t) {
            // the horn steams
            for j in 0..7i64 {
                let ph = t * (1.6 + 0.8 * hash(j, 3)) + hash(j, 9);
                let u = ph - ph.floor();
                let at = (
                    me.s.0 + (hash(j, 5) - 0.5) * me.rp * 1.5 + 2.0 * dmath::sin(t * 9.0 + j as f64),
                    me.s.1 - me.rp * (0.8 + 0.9 * u),
                );
                px::ink_disc(img, at, 2.6 - 1.2 * u, [236.0, 232.0, 240.0], 0.9 * (1.0 - u));
            }
            let (a, b) = (toward(me.s, e.s, me.rp), toward(e.s, me.s, e.rp));
            let wind = ((t - q.t0) / (q.drill - q.t0).max(1e-6)).clamp(0.0, 1.0);
            if wind < 1.0 {
                // three ribbons fan out from the bell and reach for the enemy
                let reach = bold::ease_out(wind);
                let tip = (a.0 + (b.0 - a.0) * reach, a.1 + (b.1 - a.1) * reach);
                for (j, col) in [wine, GOLD, bold::WHITE].into_iter().enumerate() {
                    let fan = (j as f64 - 1.0) * 12.0 * (1.0 - 0.7 * wind);
                    let pts: Vec<(f64, f64)> = strand(a, tip, 5.0, 2.0, t * 14.0 + j as f64 * 2.1)
                        .into_iter()
                        .enumerate()
                        .map(|(n, s)| {
                            let u = n as f64 / 28.0;
                            (s.0, s.1 + fan * dmath::sin(dmath::PI * u))
                        })
                        .collect();
                    px::ink_polyline(img, &pts, 1.6, col, 0.95);
                }
            } else {
                // twisted into one rope: two strands round a gold core
                px::ink_polyline(img, &[a, b], 2.4, GOLD, 1.0);
                for (j, col) in [wine, bold::WHITE].into_iter().enumerate() {
                    let pts = strand(a, b, 3.5, 6.0, t * 22.0 + j as f64 * dmath::PI);
                    px::polyline(img, &pts, 1.4, col, 0.95);
                }
                // every tap pops a note off the enemy's end
                let taps = usize::try_from(q.taps).unwrap_or(0);
                let gap = if taps > 1 {
                    ((q.last - p.show.grid.beat - q.drill) / (taps - 1) as f64).max(0.0)
                } else {
                    0.0
                };
                for j in 0..taps {
                    let age = t - (q.drill + j as f64 * gap);
                    if (0.0..0.3).contains(&age) {
                        let u = age / 0.3;
                        let side = if j % 2 == 0 { 1.0 } else { -1.0 };
                        let at = (
                            e.s.0 + side * (4.0 + 14.0 * u),
                            e.s.1 - e.rp - 4.0 - 16.0 * bold::ease_out(u),
                        );
                        if !on_ball(drawn, at) {
                            px::note(img, at, if j % 2 == 0 { GOLD } else { bold::WHITE }, 1.0 - u * u);
                        }
                    }
                }
            }
        }
        // the last note: the rope snaps straight and white
        if let Some(q) = self.ropes.iter().find(|q| q.last <= t && t < q.last + SNAP_S) {
            let u = (t - q.last) / SNAP_S;
            let (a, b) = (toward(me.s, e.s, me.rp), toward(e.s, me.s, e.rp));
            px::ink_line(img, a, b, 4.0 * (1.0 - u) + 1.0, bold::WHITE, 1.0 - u);
            px::glint(img, b, 9.0 * (1.0 - u) + 2.0, bold::WHITE, 1.0 - u);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_strand_runs_from_end_to_end_and_toward_stops_short() {
        let pts = strand((0.0, 0.0), (28.0, 0.0), 4.0, 2.0, 0.7);
        assert_eq!(pts.len(), 29);
        assert!(pts[0].1.abs() < 1e-9 && (pts[28].0 - 28.0).abs() < 1e-9);
        assert!(pts.iter().any(|q| q.1.abs() > 1.0));
        assert_eq!(toward((0.0, 0.0), (10.0, 0.0), 4.0), (4.0, 0.0));
        let t = scaled(&[[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]], [0.0, 0.0], 2.0);
        assert_eq!(t, [[2.0, 0.0], [0.0, 2.0], [-2.0, 0.0]]);
        let h = hash(3, 4);
        assert!((0.0..1.0).contains(&h) && h == hash(3, 4));
    }

    #[test]
    fn the_banner_reads_euphonium_then_not_a_is_stamped() {
        let look = BaritoneHornLook {
            nums: Nums {
                wind: 2.0,
                ..Nums::default()
            },
            ..BaritoneHornLook::default()
        };
        // 2 beats at 0.5 s a beat: the stamp comes down half-way, at 0.5 s
        let play = |u: f64| look.banner_at("NOT A EUPHONIUM", 0.5, u).expect("its banner");
        assert_eq!((play(0.1).hide, play(0.1).shake, play(0.1).stamp), (6, 0.0, None));
        assert!(play(0.4).shake != 0.0 && play(0.4).stamp.is_none());
        assert_eq!(play(0.5).stamp, Some(0.0));
        assert_eq!(play(0.9).stamp, Some(1.0));
        assert!(look.banner_at("INVERSION", 0.5, 0.2).is_none());
        assert!(look.banner_at("EUPHONIUM", 0.5, 0.2).is_none());
    }

    #[test]
    fn its_hits_pop_in_their_sizes() {
        use bf_core::event::Value;
        let look = BaritoneHornLook::default();
        let hit = |how: &str| Event {
            t: 1.0,
            kind: "hit".to_string(),
            fields: vec![
                Value::Int(0),
                Value::Int(1),
                Value::Float(1.0),
                Value::Float(0.0),
                Value::Float(0.0),
                Value::Str(how.to_string()),
            ],
        };
        assert_eq!(look.bold_hit(&hit("rope"), HitSize::Solid), Some(HitSize::Tap));
        assert_eq!(look.bold_hit(&hit("not_euph"), HitSize::Solid), Some(HitSize::Heavy));
        assert_eq!(look.bold_hit(&hit("suspension"), HitSize::Solid), Some(HitSize::Heavy));
        assert_eq!(look.bold_hit(&hit("chord"), HitSize::Solid), Some(HitSize::Solid));
    }
}
