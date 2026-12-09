//! SUB-CONTRABASS SAX's three specials in the picture (the looks Aedan picked on Dec 9, 2026): 13 METRES turns the
//! floor into a SUBWOOFER, WORLD RECORD is measured with a TAPE MEASURE, and 164 YEARS counts up on blueprint paper
//! while the horn arrives in lengths that drop into its lane (SOME ASSEMBLY REQUIRED), then is built.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::floor::{self, Family};
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, R_BALL as R};

use super::attacks::{FIRE, arc_pts, inside, runs};
use super::look::{KEYS, LACQUER, SubContrabassSaxLook};
use super::shared::{BACK, BLUE, CHALK, DARKEN, PAPER, RED, WARM, digits, dir, plate_c, recent, tower, world_ring};

/// Light that undoes `DARKEN`.
const UNDARK: V3 = [0.55, 0.55, 0.45];
/// A ribbon's red.
const RIBBON: V3 = [214.0, 44.0, 52.0];
/// A tape measure's yellow.
const TAPE: V3 = [250.0, 214.0, 62.0];

/// How far the lane from `from` along `d` runs before it meets the ropes.
fn lane_reach(from: [f64; 2], d: [f64; 2]) -> f64 {
    let mut far = 9.0_f64;
    for ax in 0..2 {
        if d[ax].abs() > 1e-6 {
            far = far.min(((A * d[ax].signum() - from[ax]) / d[ax]).max(0.0));
        }
    }
    far
}

impl SubContrabassSaxLook {
    // ---- 13 METRES, the subwoofer

    /// The lights go down and the whole floor is a speaker, pumping on every eighth; round the sax it is calm.
    pub(super) fn far_canvas(&self, ic: &mut [V3], c: &CanvasCtx<'_>, e: &Event, age: f64, me: [f64; 2], beat: f64) {
        let (secs, r0) = (e.f(3), e.f(4));
        if age >= secs {
            return;
        }
        let k_in = (age / 0.3).min(1.0) * ((secs - age) / 0.3).min(1.0);
        let ph = (age / (0.5 * beat)).fract();
        let pulse = (1.0 - ph / 0.5).max(0.0);
        floor::disc(ic, c, 0.0, 0.0, 9.0, DARKEN, 1.45 * k_in);
        floor::disc(ic, c, me[0], me[1], r0, UNDARK, 1.45 * k_in);
        floor::disc(
            ic,
            c,
            me[0],
            me[1],
            r0,
            [0.5, 0.4, 0.12],
            0.7 * k_in * (0.55 + 0.45 * pulse),
        );
        for i in 1..=5 {
            let r = r0 + f64::from(i) * 0.72 + 0.16 * pulse;
            floor::ring(ic, c, me[0], me[1], r, 0.07, WARM, 1.5 * k_in * (0.45 + 0.55 * pulse));
        }
    }

    /// The calm circle's edge, the speaker's rings, and the enemy shaking while it is out on the floor.
    pub(super) fn far_ink(&self, img: &mut Pic, f: &FrameCtx<'_>, e: &Event, age: f64, beat: f64, drawn: &[DrawnBall]) {
        let (secs, r0) = (e.f(3), e.f(4));
        if age >= secs {
            return;
        }
        let (cam, k) = (f.cam, self.k);
        let pos = f.fs[k].p;
        let k_in = (age / 0.3).min(1.0) * ((secs - age) / 0.3).min(1.0);
        let ph = (age / (0.5 * beat)).fract();
        let pulse = (1.0 - ph / 0.5).max(0.0);
        // the calm circle's edge
        for run in runs(cam, &arc_pts(pos[0], pos[1], r0, 0.0, TAU, 56), 0.03, drawn) {
            px::ink_polyline(img, &run, 2.5 + 2.5 * pulse, bold::GOLD, k_in);
        }
        for i in 1..=5 {
            let r = r0 + f64::from(i) * 0.72 + 0.16 * pulse;
            for run in runs(cam, &arc_pts(pos[0], pos[1], r, 0.0, TAU, 72), 0.03, drawn) {
                px::polyline(img, &run, 1.5 + 2.0 * pulse, bold::GOLD, k_in * (0.55 + 0.45 * pulse));
            }
        }
        if let Some(d) = drawn.iter().find(|d| d.k == k) {
            px::ink_ring(
                img,
                d.s,
                d.rp * (1.12 + 0.1 * pulse),
                2.0 + 3.0 * pulse,
                bold::GOLD,
                k_in,
            );
        }
        // the enemy shakes while it is out on the floor
        if let Some(o) = drawn.iter().find(|d| d.k == 1 - k) {
            let q = f.fs[1 - k].p;
            if dmath::hypot(q[0] - pos[0], q[1] - pos[1]) > r0 {
                for i in 0..3 {
                    let y = o.s.1 + o.rp * (0.9 + 0.3 * f64::from(i));
                    let wob = 3.0 * dmath::sin(f.t * 40.0 + f64::from(i));
                    let zig: Vec<(f64, f64)> = (0..=6)
                        .map(|j| {
                            let x = o.s.0 - o.rp + o.rp * 2.0 * f64::from(j) / 6.0 + wob;
                            (x, y + if j % 2 == 0 { -3.0 } else { 3.0 })
                        })
                        .collect();
                    px::ink_polyline(img, &zig, 2.0, bold::GOLD, 0.9 * k_in);
                }
            }
        }
    }

    // ---- WORLD RECORD, the tape measure

    /// A footfall of the record breaker on the floor.
    pub(super) fn stomp_canvas(&self, ic: &mut [V3], c: &CanvasCtx<'_>, e: &Event, age: f64) {
        let (x, z, reach) = (e.f(3), e.f(4), e.f(6));
        if age < 0.4 {
            let u = age / 0.4;
            let rr = reach * (0.35 + 0.65 * bold::ease_out(u));
            floor::band(ic, c, Family::Quake, x, z, rr, 1.0 - u, c.t, DARKEN, 1.3);
        }
        if age < 2.0 {
            floor::shade(ic, c, x, z, 0.62, 0.65 * (1.0 - age / 2.0));
        }
    }

    /// A footfall of the record breaker: a ring the yellow of the tape.
    pub(super) fn stomp_ink(&self, img: &mut Pic, cam: &Cam, e: &Event, age: f64, drawn: &[DrawnBall]) {
        let (x, z, reach) = (e.f(3), e.f(4), e.f(6));
        let seed = (e.t * 1000.0) as u64;
        let at = bold::at(cam, x, z, 0.05);
        if age < 0.35 {
            let w = age / 0.35;
            for run in runs(
                cam,
                &arc_pts(x, z, reach * bold::ease_out(w), 0.0, TAU, 48),
                0.03,
                drawn,
            ) {
                px::ink_polyline(img, &run, 4.0 * (1.0 - w) + 0.6, TAPE, 1.0 - w);
            }
            px::chips(img, at, age, 0.35, 10, 60.0, seed, LACQUER);
        }
    }

    /// A tape climbs beside it as it grows and stops at 2.74 metres; then the seal of the record.
    pub(super) fn record_ink(&self, p: &PictureCtx, img: &mut Pic, e: &Event, t: f64, d: &DrawnBall) {
        let (age, secs, top) = (t - e.t, e.f(3), e.f(4));
        if age >= secs {
            return;
        }
        let pop = bold::ease_out((age / 0.25).min(1.0)) * ((secs - age) / 0.2).min(1.0);
        let grown = ((self.scale_at(p, t) - 1.0) / (top - 1.0).max(1e-6)).clamp(0.0, 1.0);
        let x = d.s.0 + d.rp * 1.16 + 10.0;
        let (bot, topy) = (d.s.1 + d.rp, d.s.1 - d.rp - 4.0);
        let tape = [(x - 8.0, bot), (x + 8.0, bot), (x + 8.0, topy), (x - 8.0, topy)];
        px::ink_poly(img, &tape, TAPE, pop);
        let mut y = bot - 6.0;
        let mut i = 0;
        while y > topy + 2.0 {
            let len = if i % 5 == 0 { 11.0 } else { 6.0 };
            px::line(img, (x - 8.0, y), (x - 8.0 + len, y), 1.6, LACQUER, pop);
            y -= 7.0;
            i += 1;
        }
        px::ink_line(img, (x - 22.0, topy), (x + 12.0, topy), 3.0, RED, pop);
        let c = (x + 4.0, topy - 24.0);
        let plate = [
            (c.0 - 52.0, c.1 - 17.0),
            (c.0 + 52.0, c.1 - 17.0),
            (c.0 + 52.0, c.1 + 17.0),
            (c.0 - 52.0, c.1 + 17.0),
        ];
        px::ink_poly(img, &plate, bold::WHITE, pop);
        if pop > 0.8 {
            let col = if grown >= 1.0 { RED } else { LACQUER };
            digits(
                img,
                (c.0 - 9.0, c.1),
                &format!("{:.2}", 1.0 + 1.74 * grown),
                22.0,
                3.0,
                col,
                1.0,
            );
            let m = [
                (c.0 + 30.0, c.1 + 11.0),
                (c.0 + 30.0, c.1),
                (c.0 + 36.0, c.1 + 6.0),
                (c.0 + 42.0, c.1),
                (c.0 + 42.0, c.1 + 11.0),
            ];
            px::polyline(img, &m, 2.5, col, 1.0);
        }
        if age > 0.5 {
            let pop2 = bold::ease_out(((age - 0.5) / 0.2).min(1.0)) * ((secs - age) / 0.2).min(1.0);
            let c = (d.s.0 - d.rp * 1.05 - 16.0, d.s.1 - d.rp * 0.8);
            for sx in [-1.0, 1.0] {
                let rib = [
                    (c.0 + sx * 2.0, c.1 + 6.0),
                    (c.0 + sx * 16.0, c.1 + 38.0 * pop2),
                    (c.0 + sx * 7.0, c.1 + 32.0 * pop2),
                    (c.0 + sx * 3.0, c.1 + 40.0 * pop2),
                ];
                px::ink_poly(img, &rib, RIBBON, pop2);
            }
            px::ink_star(img, c, 24.0 * pop2, 19.0 * pop2, 16, t * 0.6, bold::GOLD, pop2);
            px::disc(img, c, 14.0 * pop2, RIBBON, pop2);
            if pop2 > 0.8 {
                digits(img, (c.0 + 1.0, c.1), "1", 15.0, 3.0, bold::WHITE, 1.0);
            }
        }
    }

    // ---- 164 YEARS: some assembly required, on blueprint paper

    /// The count under way at `t` (when it began, how long it is, whether it has locked), and the last time it
    /// was built.
    fn years_at<'a>(&self, p: &'a PictureCtx, t: f64) -> (Option<(f64, f64, bool)>, Option<&'a Event>) {
        let (mut on, mut built) = (None, None);
        for e in recent(p, self.k, t, BACK) {
            match e.kind.as_str() {
                "years" => on = Some((e.t, e.f(3), false)),
                "years_lock" => {
                    if let Some(y) = &mut on {
                        y.2 = true;
                    }
                }
                "built" => {
                    on = None;
                    built = Some(e);
                }
                _ => {}
            }
        }
        (on.filter(|y| t - y.0 < y.1 + 0.05), built)
    }

    /// The floor of the count: the ring turns to blueprint paper with its grid, and a work light lies down the
    /// lane, red once it is locked.
    pub(super) fn years_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        let (Some((t0, _, locked)), _) = self.years_at(p, t) else {
            return;
        };
        let (me, th) = (c.fs[self.k].p, c.fs[self.k].th);
        let k_in = ((t - t0) / (1.2 * p.show.grid.beat)).min(1.0);
        floor::disc(ic, c, 0.0, 0.0, 9.0, PAPER, 0.9 * k_in);
        for i in -3..=3 {
            let s = f64::from(i) * 0.86;
            floor::lane(ic, c, [s, -A], [s, A], 0.035, [0.5, 0.6, 0.75], 0.9 * k_in);
            floor::lane(ic, c, [-A, s], [A, s], 0.035, [0.5, 0.6, 0.75], 0.9 * k_in);
        }
        let u = dir(th);
        let b = [me[0] + u[0] * 9.0, me[1] + u[1] * 9.0];
        let tint = if locked { [1.1, 0.5, 0.3] } else { [0.45, 0.55, 0.7] };
        floor::lane(ic, c, me, b, 1.0, tint, 0.55 * k_in);
    }

    /// The lane's work light (after the other floor marks).
    pub(super) fn years_light(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        let (Some((t0, _, locked)), _) = self.years_at(p, t) else {
            return;
        };
        let (me, th) = (c.fs[self.k].p, c.fs[self.k].th);
        let k_in = ((t - t0) / (1.2 * p.show.grid.beat)).min(1.0);
        let u = dir(th);
        let b = [me[0] + u[0] * 9.0, me[1] + u[1] * 9.0];
        floor::lane(ic, c, me, b, 1.0, DARKEN, 0.8 * k_in);
        let tint = if locked { [1.0, 0.25, 0.1] } else { [0.6, 0.5, 0.2] };
        floor::lane(ic, c, me, b, 0.8, tint, 0.55 * k_in);
    }

    /// Where 164 YEARS was built: the lane flashes and stays scorched for a moment.
    pub(super) fn built_canvas(ic: &mut [V3], c: &CanvasCtx<'_>, e: &Event, age: f64) {
        let (x, z, ang, half) = (e.f(3), e.f(4), e.f(5), e.f(7));
        if age < 1.4 {
            let u = dir(ang);
            let b = [x + u[0] * 9.0, z + u[1] * 9.0];
            if age < 0.18 {
                floor::lane(ic, c, [x, z], b, half, WARM, 1.6);
            } else {
                floor::lane(ic, c, [x, z], b, half, DARKEN, 0.9 * (1.0 - age / 1.4));
            }
        }
    }

    /// The draughtsman's lane while the years count: its edges, a dimension tick every unit, and the year on its
    /// plate beside the ball.
    pub(super) fn years_plan(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, me: Option<&DrawnBall>) {
        let cam = f.cam;
        let t = f.t.min(p.t_ko);
        let (pos, th) = (f.fs[self.k].p, f.fs[self.k].th);
        let (Some((t0, secs, locked)), _) = self.years_at(p, t) else {
            return;
        };
        let age = t - t0;
        let col = if locked { RED } else { CHALK };
        let d = dir(th);
        let n = [-d[1], d[0]];
        let at = |s: f64, w: f64| bold::at(cam, pos[0] + d[0] * s + n[0] * w, pos[1] + d[1] * s + n[1] * w, 0.04);
        for w in [-1.0, 1.0] {
            let reach = lane_reach([pos[0] + n[0] * w, pos[1] + n[1] * w], d);
            px::ink_line(img, at(0.0, w), at(reach, w), 3.0, col, 1.0);
            let reach = lane_reach([pos[0] + n[0] * w * 0.45, pos[1] + n[1] * w * 0.45], d);
            px::line(img, at(0.3, w * 0.45), at(reach, w * 0.45), 1.5, col, 0.7);
        }
        for i in 1..9 {
            let s = f64::from(i);
            let q = [pos[0] + d[0] * s, pos[1] + d[1] * s];
            if q[0].abs() < A && q[1].abs() < A {
                px::line(img, at(s, -1.0), at(s, -0.75), 2.0, col, 1.0);
                px::line(img, at(s, 1.0), at(s, 0.75), 2.0, col, 1.0);
            }
        }
        if let Some(dm) = me {
            let year = 1846.0 + 164.0 * (age / secs).clamp(0.0, 1.0);
            let c = plate_c(img, cam, pos, d, dm);
            let plate = [
                (c.0 - 74.0, c.1 - 30.0),
                (c.0 + 74.0, c.1 - 30.0),
                (c.0 + 74.0, c.1 + 30.0),
                (c.0 - 74.0, c.1 + 30.0),
            ];
            px::ink_poly(img, &plate, BLUE, 0.95);
            digits(
                img,
                c,
                &format!("{}", year.floor() as i64),
                36.0,
                4.5,
                if locked { bold::GOLD } else { CHALK },
                1.0,
            );
        }
    }

    /// 164 YEARS over the picture: the horn arrives in lengths that drop into the lane one by one, and the moment
    /// it is built.
    pub(super) fn years_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let (k, cam) = (self.k, f.cam);
        let t = f.t.min(p.t_ko);
        let (pos, th) = (f.fs[k].p, f.fs[k].th);
        let me = drawn.iter().find(|d| d.k == k);
        let foe = drawn.iter().find(|d| d.k == 1 - k);
        let (on, built) = self.years_at(p, t);
        if let Some((t0, secs, locked)) = on {
            let age = t - t0;
            let d = dir(th);
            let n = [-d[1], d[0]];
            let far = (lane_reach(pos, d) - 0.2).clamp(2.4, 8.0);
            let lp = |q: [f64; 2]| [pos[0] + d[0] * q[0] + n[0] * q[1], pos[1] + d[1] * q[0] + n[1] * q[1]];
            let np = 7;
            let seg = (far - 0.6) / f64::from(np);
            let ppu = bold::px_per_unit(cam, pos[0], pos[1], 0.2);
            for i in 0..np {
                let arrive = secs * 0.8 * f64::from(i + 1) / f64::from(np);
                let w = (age - (arrive - 0.34)) / 0.34;
                if w <= 0.0 {
                    continue;
                }
                let w = w.min(1.0);
                let fly = (1.0 - w) * (1.0 - w);
                let off = if i % 2 == 0 { 2.6 } else { -2.6 } * fly;
                let up = 0.2 + 2.8 * fly;
                let (s0, s1) = (0.6 + seg * f64::from(i) + 0.04, 0.6 + seg * f64::from(i + 1) - 0.04);
                let at = |s: f64, side: f64| {
                    let q = lp([s, side + off]);
                    bold::at(cam, q[0], q[1], up)
                };
                let quad = [at(s0, -0.6), at(s1, -0.6), at(s1, 0.6), at(s0, 0.6)];
                px::ink_poly(img, &quad, LACQUER, 0.55 + 0.45 * w);
                px::line(
                    img,
                    at(s0 + 0.08, -0.3),
                    at(s1 - 0.08, -0.3),
                    1.5,
                    [86.0, 80.0, 104.0],
                    0.9,
                );
                px::line(
                    img,
                    at(s0 + 0.08, 0.02),
                    at(s1 - 0.08, 0.02),
                    1.5,
                    [12.0, 10.0, 16.0],
                    1.0,
                );
                for s in [s0 + 0.05, s1 - 0.05] {
                    px::ink_line(img, at(s, -0.6), at(s, 0.6), 3.0, KEYS, 1.0);
                }
                px::ink_disc(img, at((s0 + s1) / 2.0, 0.32), (0.13 * ppu).max(3.0), KEYS, 1.0);
                if i == 0 {
                    let bell = at((s0 + s1) / 2.0 + 0.1, -0.05);
                    px::ink_disc(img, (bell.0, bell.1 - 0.3 * ppu), 0.42 * ppu, LACQUER, 1.0);
                    px::ring(img, (bell.0, bell.1 - 0.3 * ppu), 0.38 * ppu, 0.07 * ppu, KEYS, 1.0);
                }
                let since = age - arrive;
                if (0.0..0.2).contains(&since) {
                    let joint = at(s0, 0.0);
                    px::ink_star(
                        img,
                        joint,
                        10.0 + 60.0 * since,
                        4.0,
                        8,
                        arrive * 9.0,
                        bold::WHITE,
                        1.0 - since / 0.2,
                    );
                    px::chips(img, joint, since, 0.2, 8, 40.0, (arrive * 1000.0) as u64, KEYS);
                }
            }
            if age > secs * 0.8 {
                let col = if locked { RED } else { bold::GOLD };
                let pulse = 0.6 + 0.4 * dmath::sin(t * 30.0).abs();
                let frame: Vec<(f64, f64)> = [[0.6, -0.72], [far, -0.72], [far, 0.72], [0.6, 0.72], [0.6, -0.72]]
                    .iter()
                    .map(|q| {
                        let w = lp(*q);
                        bold::at(cam, w[0], w[1], 0.2)
                    })
                    .collect();
                px::ink_polyline(img, &frame, 3.5, col, pulse);
            }
        }
        // it is built
        if let Some(b) = built {
            let age = t - b.t;
            if age < 0.7 {
                let (x, z, ang, hit) = (b.f(3), b.f(4), b.f(5), b.i(6) == 1);
                let w = age / 0.7;
                let d = dir(ang);
                let far = (lane_reach([x, z], d) - 0.2).clamp(2.4, 8.0);
                let al = 1.0 - w * w;
                tower(
                    img,
                    cam,
                    [x + d[0] * 0.55, z + d[1] * 0.55],
                    d,
                    PI / 2.0,
                    far - 0.55,
                    R * 0.9,
                    0.72,
                    al,
                );
                // a blast runs down it
                for i in 0..4 {
                    let s = age * 16.0 - f64::from(i) * 0.7;
                    if s > 0.3 && s < far {
                        let n = [-d[1], d[0]];
                        let (a, b2) = (
                            [x + d[0] * s - n[0], z + d[1] * s - n[1]],
                            [x + d[0] * s + n[0], z + d[1] * s + n[1]],
                        );
                        px::ink_line(
                            img,
                            bold::at(cam, a[0], a[1], 0.3),
                            bold::at(cam, b2[0], b2[1], 0.3),
                            7.0 * (1.0 - s / far) + 1.5,
                            bold::GOLD,
                            1.0,
                        );
                    }
                }
                for i in 0..6 {
                    let s = 0.8 + 0.9 * f64::from(i);
                    let q = [x + d[0] * s, z + d[1] * s];
                    if inside(q[0], q[1]) {
                        let at = bold::at(cam, q[0], q[1], 0.2);
                        px::chips(img, at, age, 0.7, 7, 64.0, (b.t * 1000.0) as u64 + i as u64, KEYS);
                    }
                }
                if let (true, Some(o)) = (hit, foe) {
                    px::ink_star(
                        img,
                        o.s,
                        30.0 + 90.0 * w,
                        14.0,
                        12,
                        b.t * 7.0,
                        bold::WHITE,
                        (1.0 - w * 2.0).max(0.0),
                    );
                }
                // every joint spits sparks as the note goes through it
                for i in 0..7 {
                    let s = 0.6 + (far - 0.6) * f64::from(i) / 7.0;
                    let since = age - s / 16.0;
                    if (0.0..0.22).contains(&since) {
                        let at = bold::at(cam, x + d[0] * s, z + d[1] * s, 0.3);
                        px::ink_star(
                            img,
                            at,
                            9.0 + 70.0 * since,
                            4.0,
                            8,
                            s * 3.0,
                            bold::WHITE,
                            1.0 - since / 0.22,
                        );
                        px::chips(
                            img,
                            at,
                            since,
                            0.22,
                            8,
                            60.0,
                            (b.t * 1000.0) as u64 + 40 + i as u64,
                            FIRE,
                        );
                    }
                }
                if let Some(dm) = me {
                    let c = plate_c(img, cam, [x, z], d, dm);
                    digits(
                        img,
                        c,
                        "2010",
                        40.0,
                        5.0,
                        bold::GOLD,
                        (1.0 - (w - 0.6).max(0.0) * 2.5).max(0.0),
                    );
                    let ring = world_ring(cam, x, z, 0.05, 0.6 + 2.5 * bold::ease_out(w));
                    px::ink_polyline(img, &ring, 4.0 * (1.0 - w) + 0.5, bold::GOLD, 1.0 - w);
                }
            }
        }
    }
}
