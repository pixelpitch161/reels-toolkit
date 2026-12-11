//! BASS SAX with the bold effects (`picture.effects = "bold"`; built to the 1.9.0 attack look). The hooks of
//! `look.rs` hand over to these when [`PictureCtx::bold`] is set; without it nothing here runs.
//!
//! - **PAD BUMPERS**: a landing mark closes in where a tossed pad will come down while the pad tumbles through the
//!   air; on the floor each pad is a low outlined pop bumper (brass skirt, pale leather cap, brass resonator). A
//!   pop makes the cap jump on its spring and flash, a gold ring bursts from it on the canvas, chips fly, and the
//!   chain's number shows over the pad as gold pips (a star from the third pop on). A sleeping pad is dull.
//! - **FLIPPERS**: two thick brass key levers with pearl tips hinged on the ropes, their reach marked on the
//!   floor; a flip leaves a pale smear behind the lever and a glint on its pearl, and a lever that bats the enemy
//!   stops on it for three frames; a bat is at least a solid hit. While the table drains, faint dashes run over the
//!   floor toward the corner and a gold ring at the corner drains with the time left.
//! - **MULTIBALL**: a glint at the bell before each pearl fires; outlined white pearls with a trail that lengthens
//!   as they speed up; every bounce is a small ring, gold off a pad; a white ring round the bass sax drains with the
//!   time left.
//! - A chain that earns one more pad pops a gold ring and an up arrow on the bass sax.
//! - **TILT**: during the wind-up a mark closes in under the planted bass sax and a red dashed lane runs from the
//!   enemy to the corner it will slide to; then the floor's uphill side darkens, a red lamp blinks over the whole
//!   canvas, three rows of dashes run downhill and speed lines trail the sliding enemy; the slam is a heavy hit, a
//!   quake ring on the floor, and the enemy is marked stunned.

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::bold::floor::{self, Family};
use bf_picture::bold::px;
use bf_picture::bold::{self, HitSize, Status, StatusKind};
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Payload, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, R_BALL as R, to_world};

use super::{BRASS, BassSaxLook, HOT, LEVER_Y, LIT_S, PAD, PEARL, RED, hop, how, state, sub};

/// Seconds a popped cap is up on its spring.
const JUMP_S: f64 = 0.16;
/// Seconds the gold ring of a pop runs on the canvas.
const RING_S: f64 = 0.3;
/// Seconds the chips of a pop fly.
const CHIP_S: f64 = 0.35;
/// Seconds a chain's pips show over the pad that popped.
const PIP_S: f64 = 0.55;
/// Seconds a flip's glint and a bounce's ring show.
const GLINT_S: f64 = 0.14;
/// Seconds the slam's quake ring runs.
const SLAM_S: f64 = 0.5;
/// Seconds before a pearl fires that the bell glints.
const LOAD_S: f64 = 0.15;
/// Seconds the pop of one more pad kept shows on the ball.
const GROW_S: f64 = 0.45;

/// One painter item of the bold look.
enum BItem {
    /// A pad: where, how high, its radius, the seconds since it popped, asleep, how far it has tumbled (radians).
    Pad {
        x: f64,
        z: f64,
        y: f64,
        r: f64,
        lit: f64,
        asleep: bool,
        turn: f64,
    },
    /// A lever: its hinge, its angle, its length and its rest angle.
    Lever {
        hinge: [f64; 2],
        ang: f64,
        len: f64,
        rest: f64,
    },
    /// A pearl: where, its velocity, its radius and its speed over its first speed.
    Pearl {
        p: [f64; 2],
        v: [f64; 2],
        r: f64,
        fast: f64,
    },
}

/// What the bold look works out once from the recording.
#[derive(Clone, Debug, Default)]
pub(super) struct Bold {
    /// When its levers flipped.
    flips: Vec<f64>,
    /// `(t, what, x, z)` of its pearls' bounces.
    bounces: Vec<(f64, i64, f64, f64)>,
    /// The seconds a landed slam stuns.
    stun: f64,
    /// `(start, until, corner)` of its FLIPPERS and `(start, until)` of its MULTIBALLs.
    flippers: Vec<(f64, f64, [f64; 2])>,
    multiballs: Vec<(f64, f64)>,
    /// When its pearls fired, and when a chain earned it one more pad.
    pearls: Vec<f64>,
    grows: Vec<f64>,
}

fn unit(dx: f64, dz: f64) -> (f64, f64) {
    let n = dmath::hypot(dx, dz).max(1e-9);
    (dx / n, dz / n)
}

/// The tipped floor: the uphill side darkens by up to a third, a red lamp blinks over everything, and three rows
/// of dashes run downhill. `k` (0 to 1) fades it all in.
fn tilt_floor(ic: &mut [V3], c: &CanvasCtx<'_>, down: [f64; 2], k: f64, t: f64) {
    if k <= 0.0 {
        return;
    }
    let lamp = if (t * 3.0).fract() < 0.5 { 0.12 * k } else { 0.0 };
    for (j, light) in ic.iter_mut().enumerate() {
        // -1.4 at the uphill corner, 1.4 at the downhill one
        let s = (c.sxp[j] * down[0] + c.szp[j] * down[1]) / A;
        let m = 1.0 - 0.34 * k * (0.5 - 0.5 * s).clamp(0.0, 1.0);
        for ch in light.iter_mut() {
            *ch *= m;
        }
        light[0] += lamp;
    }
    let side = [-down[1], down[0]];
    for off in [-1.2, 0.0, 1.2] {
        let end = |s: f64| [down[0] * s + side[0] * off, down[1] * s + side[1] * off];
        floor::dashes(
            ic,
            c,
            end(-2.3),
            end(2.3),
            0.11,
            0.55,
            t * 4.0,
            bold::light(PAD),
            0.55 * k,
        );
    }
}

impl BassSaxLook {
    /// The flips, the bounces and the numbers of side `k`, from its events and its roster entry.
    pub(super) fn bold_setup(p: &PictureCtx, k: usize, cfg: &FighterCfg) -> Bold {
        let ev = &p.rec.events;
        Bold {
            flips: state::times(ev, k, "flip"),
            bounces: state::bounces(ev, k),
            stun: cfg.raw["abilities"]["low"]["stun_beats"].as_f64().unwrap_or(1.0) * p.show.grid.beat,
            flippers: state::flippers(ev, k),
            multiballs: state::multiballs(ev, k),
            pearls: state::times(ev, k, "pearl"),
            grows: state::times(ev, k, "bumper_grow"),
        }
    }

    /// A landed slam stuns the enemy.
    pub(super) fn bold_statuses(&self, t: f64) -> Vec<Status> {
        let dur = self.bold.stun.max(1e-6);
        self.tilts
            .iter()
            .rev()
            .find(|w| w.landed && w.t_end <= t && t < w.t_end + dur)
            .map(|w| Status {
                who: 1 - self.k,
                kind: StatusKind::Stun,
                left: Some(1.0 - (t - w.t_end) / dur),
            })
            .into_iter()
            .collect()
    }

    /// The slam is a heavy hit, a lever's bat and the third pop of a chain at least solid ones, and the fourth pop
    /// on a heavy one.
    pub(super) fn bold_hit(&self, e: &Event, by_damage: HitSize) -> Option<HitSize> {
        let at_least = |floor: HitSize| match (by_damage, floor) {
            (HitSize::Heavy, _) | (_, HitSize::Heavy) => HitSize::Heavy,
            (HitSize::Solid, _) | (_, HitSize::Solid) => HitSize::Solid,
            _ => HitSize::Tap,
        };
        Some(match (how(e), sub(e)) {
            ("tilt", _) => HitSize::Heavy,
            ("flipper", _) => at_least(HitSize::Solid),
            ("bumper", n) if n >= 4 => HitSize::Heavy,
            ("bumper", n) if n >= 3 => at_least(HitSize::Solid),
            _ => by_damage,
        })
    }

    pub(super) fn bold_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if !c.in_fight {
            return;
        }
        let (k, t) = (self.k, c.t);
        // TILT first, so the pads' marks lie over its shading
        if let Some(w) = state::tilt_at(&self.tilts, t) {
            let set = w.down != [0.0, 0.0];
            if t < w.t_tip {
                // the wind-up: the bass sax plants itself, and the lane the enemy will slide down is marked
                let u = ((t - w.t0) / (w.t_tip - w.t0).max(1e-6)).clamp(0.0, 1.0);
                let me = c.fs[k].p;
                floor::target(ic, c, me[0], me[1], R * 1.15, u, bold::light(BRASS));
                if set {
                    let foe = c.fs[1 - k].p;
                    floor::dashes(
                        ic,
                        c,
                        foe,
                        w.corner,
                        0.3,
                        0.5,
                        t * 3.0,
                        bold::light(RED),
                        0.35 + 0.5 * u,
                    );
                }
            } else if set {
                tilt_floor(ic, c, w.down, bold::ease_out((t - w.t_tip) / 0.2), t);
            }
        }
        // FLIPPERS: the table drains toward the levers' corner
        for &(t0, until, corner) in &self.bold.flippers {
            if state::left(t0, until, t).is_none() {
                continue;
            }
            let (dx, dz) = unit(corner[0], corner[1]);
            let k_in = bold::ease_out((t - t0) / 0.2);
            for off in [-0.9, 0.0, 0.9] {
                let end = |s: f64| [dx * s - dz * off, dz * s + dx * off];
                floor::dashes(
                    ic,
                    c,
                    end(-0.8),
                    end(2.4),
                    0.08,
                    0.5,
                    t * 3.0,
                    bold::light(BRASS),
                    0.3 * k_in,
                );
            }
        }
        for r in self.live(p, t) {
            match r.kind {
                // a pop: a gold ring bursts from the pad
                0 if r.b < RING_S => {
                    let u = r.b / RING_S;
                    floor::band(
                        ic,
                        c,
                        Family::Brass,
                        r.x0,
                        r.z0,
                        r.a + 1.3 * bold::ease_out(u),
                        1.0 - u,
                        t,
                        bold::light(HOT),
                        1.3,
                    );
                }
                // a tossed pad: the landing mark closes in where it will come down
                // and its shadow runs under it
                1 => {
                    floor::target(ic, c, r.x1, r.z1, r.b, r.a, bold::light(PAD));
                    floor::shade(ic, c, r.x0, r.z0, r.b * 1.1, 0.3);
                }
                // a lever: its reach, brighter while it flips
                2 => {
                    let moving = if (r.a - r.x1).abs() > 0.02 { 1.0 } else { 0.0 };
                    floor::ring(ic, c, r.x0, r.z0, r.b, 0.035, bold::light(BRASS), 0.3 + 0.5 * moving);
                }
                _ => {}
            }
        }
        // the slam: a quake ring from where the enemy met the ropes
        for w in self
            .tilts
            .iter()
            .filter(|w| w.landed && w.t_end <= t && t < w.t_end + SLAM_S)
        {
            let u = (t - w.t_end) / SLAM_S;
            floor::band(
                ic,
                c,
                Family::Quake,
                w.at[0],
                w.at[1],
                0.4 + 4.5 * bold::ease_out(u),
                1.0 - u,
                t,
                bold::light(HOT),
                1.8,
            );
        }
    }

    pub(super) fn bold_items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        if !f.in_fight {
            return Vec::new();
        }
        let depth_at = |x: f64, z: f64, y: f64| f.cam.depth(&[to_world(x, z, y)])[0];
        let mut out: Vec<(f64, Payload)> = Vec::new();
        // S1: a lever that has just batted the enemy stops on it for three frames
        let held = bold::hold_time(p, self.k, &["flipper"], f.t);
        let mut rows = self.live(p, f.t);
        if held < f.t {
            rows.retain(|r| r.kind != 2);
            rows.extend(self.live(p, held).into_iter().filter(|r| r.kind == 2));
        }
        for r in rows {
            match r.kind {
                // a pad on the floor lies under whatever stands on it
                0 => out.push((
                    depth_at(r.x0, r.z0, 0.0) + 1.0,
                    Box::new(BItem::Pad {
                        x: r.x0,
                        z: r.z0,
                        y: 0.0,
                        r: r.a,
                        lit: r.b,
                        asleep: r.z1 > 0.5,
                        turn: 0.0,
                    }),
                )),
                // a pad in the air turns over once and lands flat
                1 => {
                    let y = hop(r.a);
                    out.push((
                        depth_at(r.x0, r.z0, y) - 0.05,
                        Box::new(BItem::Pad {
                            x: r.x0,
                            z: r.z0,
                            y,
                            r: r.b,
                            lit: 9.0,
                            asleep: false,
                            turn: dmath::TAU * r.a,
                        }),
                    ));
                }
                2 => {
                    let tip = r.tip();
                    out.push((
                        depth_at((r.x0 + tip.0) / 2.0, (r.z0 + tip.1) / 2.0, LEVER_Y) - 0.05,
                        Box::new(BItem::Lever {
                            hinge: [r.x0, r.z0],
                            ang: r.a,
                            len: r.b,
                            rest: r.x1,
                        }),
                    ));
                }
                3 => out.push((
                    depth_at(r.x0, r.z0, LEVER_Y) - 0.05,
                    Box::new(BItem::Pearl {
                        p: [r.x0, r.z0],
                        v: [r.x1, r.z1],
                        r: r.a,
                        fast: r.b,
                    }),
                )),
                _ => {}
            }
        }
        out
    }

    pub(super) fn bold_draw_item(&self, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        match payload.downcast_ref::<BItem>() {
            Some(&BItem::Pad {
                x,
                z,
                y,
                r,
                lit,
                asleep,
                turn,
            }) => bold_pad(fr, f.cam, [x, z], y, r, lit, asleep, turn),
            Some(&BItem::Lever { hinge, ang, len, rest }) => {
                let at = |a: f64| to_world(hinge[0] + len * dmath::cos(a), hinge[1] + len * dmath::sin(a), LEVER_Y);
                let hw = to_world(hinge[0], hinge[1], LEVER_Y);
                // off its rest: a pale smear where it has just been
                if (ang - rest).abs() > 0.05 {
                    for share in [0.35, 0.7] {
                        bold::thin_line(fr, f.cam, &[hw, at(rest + (ang - rest) * share)], bold::pale(BRASS));
                    }
                }
                bold::thick_line(fr, f.cam, &[hw, at(ang)], BRASS, 7);
                bold::blob(fr, f.cam, hw, 0.1, bold::deep(BRASS));
                bold::blob(fr, f.cam, at(ang), 0.14, PEARL);
            }
            Some(&BItem::Pearl { p, v, r, fast }) => {
                let (ux, uz) = unit(v[0], v[1]);
                let rr = r.max(0.13);
                let gap = 0.17 * (0.5 + 0.5 * fast.clamp(0.5, 2.5));
                for j in (1..=3).rev() {
                    let back = gap * f64::from(j);
                    bold::matte_blob(
                        fr,
                        f.cam,
                        to_world(p[0] - ux * back, p[1] - uz * back, LEVER_Y),
                        rr * (1.0 - 0.22 * f64::from(j)),
                        bold::pale(BRASS),
                    );
                }
                bold::blob(fr, f.cam, to_world(p[0], p[1], LEVER_Y), rr, PEARL);
            }
            None => {}
        }
    }

    pub(super) fn bold_after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if !f.in_fight {
            return;
        }
        let (k, t) = (self.k, f.t);
        // a pop: chips off the pad, and the chain's number over it as gold pips
        for &(tp, n, x, z) in self.pops.iter().filter(|q| q.0 <= t && t < q.0 + PIP_S) {
            let age = t - tp;
            let seed = (tp * 1000.0) as u64;
            px::chips(
                img,
                bold::at(f.cam, x, z, 0.1),
                age,
                CHIP_S,
                4 + n.clamp(1, 6) as u64,
                18.0,
                seed,
                PAD,
            );
            let rise = 0.25 * bold::ease_out(age / 0.15);
            let c = bold::at(f.cam, x, z, R * 1.3 + rise);
            let a = (1.0 - (age - (PIP_S - 0.15)) / 0.15).clamp(0.0, 1.0);
            let n = n.clamp(1, 6);
            if n >= 3 {
                px::ink_star(img, (c.0, c.1 - 9.0), 6.0, 2.6, 5, t * 4.0, bold::GOLD, a);
            }
            for j in 0..n {
                let dx = (j as f64 - (n - 1) as f64 / 2.0) * 7.0;
                px::ink_disc(img, (c.0 + dx, c.1), 2.4, bold::GOLD, a);
            }
        }
        // FLIPPERS: a ring at the levers' corner drains with the time left
        for &(t0, until, corner) in &self.bold.flippers {
            if let Some(left) = state::left(t0, until, t) {
                let at = bold::at(f.cam, corner[0], corner[1], LEVER_Y);
                px::ink_arc(
                    img,
                    at,
                    13.0,
                    3.0,
                    -dmath::PI / 2.0,
                    -dmath::PI / 2.0 + dmath::TAU * left,
                    bold::GOLD,
                    0.9,
                );
            }
        }
        if let Some(d) = drawn.iter().find(|d| d.k == k) {
            // MULTIBALL: a ring round the bass sax drains with the time left
            for &(t0, until) in &self.bold.multiballs {
                if let Some(left) = state::left(t0, until, t) {
                    px::ink_arc(
                        img,
                        d.s,
                        d.rp + 4.0,
                        2.0,
                        -dmath::PI / 2.0,
                        -dmath::PI / 2.0 + dmath::TAU * left,
                        PEARL,
                        0.85,
                    );
                }
            }
            // a pearl about to fire: a glint at the bell, on the side the enemy is
            if let Some(&tp) = self.bold.pearls.iter().find(|&&tp| t < tp && tp <= t + LOAD_S) {
                let (me, foe) = (f.fs[k].p, f.fs[1 - k].p);
                let (ux, uz) = unit(foe[0] - me[0], foe[1] - me[1]);
                let u = 1.0 - (tp - t) / LOAD_S;
                let at = bold::at(f.cam, me[0] + ux * R, me[1] + uz * R, R);
                px::glint(img, at, 5.0 + 8.0 * u, bold::WHITE, 0.5 + 0.5 * u);
            }
            // one more pad kept: a gold ring and an up arrow on the ball
            for &tg in self.bold.grows.iter().filter(|&&tg| tg <= t && t < tg + GROW_S) {
                let u = (t - tg) / GROW_S;
                let fade = 1.0 - bold::ease_out((u - 0.6) / 0.4);
                px::ink_ring(
                    img,
                    d.s,
                    d.rp + 2.0 + 10.0 * bold::ease_out(u / 0.5),
                    1.5,
                    bold::GOLD,
                    fade,
                );
                let top = (d.s.0, d.s.1 - d.rp - 6.0 - 8.0 * bold::ease_out(u / 0.4));
                px::ink_arrow(img, (top.0, top.1 + 9.0), top, 3.0, 6.0, bold::GOLD, fade);
            }
        }
        // a flip: a glint on each pearl tip
        if self.bold.flips.iter().any(|&tf| tf <= t && t < tf + GLINT_S) {
            for r in self.live(p, t).iter().filter(|r| r.kind == 2) {
                let tip = r.tip();
                px::glint(img, bold::at(f.cam, tip.0, tip.1, LEVER_Y), 9.0, bold::WHITE, 0.9);
            }
        }
        // a pearl's bounce: a small ring, gold off a pad
        for &(tb, what, x, z) in self.bold.bounces.iter().filter(|q| q.0 <= t && t < q.0 + GLINT_S) {
            let u = (t - tb) / GLINT_S;
            let col = if what == 1 { bold::GOLD } else { bold::WHITE };
            px::ink_ring(img, bold::at(f.cam, x, z, LEVER_Y), 3.0 + 9.0 * u, 1.5, col, 1.0 - u);
        }
        // TILT: speed lines trail the enemy as it slides downhill
        if let Some(w) = state::tilt_at(&self.tilts, t).filter(|w| t >= w.t_tip && w.down != [0.0, 0.0])
            && let Some(d) = drawn.iter().find(|d| d.k == 1 - k)
        {
            let foe = f.fs[1 - k].p;
            let (a, b) = (
                bold::at(f.cam, foe[0], foe[1], R),
                bold::at(f.cam, foe[0] + w.down[0], foe[1] + w.down[1], R),
            );
            px::speed_lines(img, d.s, d.rp, (b.0 - a.0, b.1 - a.1), 26.0, 6, bold::WHITE, 0.8);
        }
    }
}

/// One pad, `y` over the floor and tumbled `turn` radians: the brass skirt, the leather cap (up on its spring and
/// bright just after a pop, dull while it sleeps) and the brass resonator in its middle.
#[allow(clippy::too_many_arguments)]
fn bold_pad(fr: &mut Frame, cam: &Cam, at: [f64; 2], y: f64, r: f64, lit: f64, asleep: bool, turn: f64) {
    let jump = if (0.0..JUMP_S).contains(&lit) {
        0.3 * R * dmath::sin(dmath::PI * lit / JUMP_S)
    } else {
        0.0
    };
    let (ct, st) = (dmath::cos(turn), dmath::sin(turn));
    // a circle of radius `rad`, `up` over the pad's own base, tumbled with it
    let circle = |rad: f64, up: f64| -> Vec<V3> {
        (0..14)
            .map(|j| {
                let a = f64::from(j) * dmath::TAU / 14.0;
                let (c, s) = (dmath::cos(a) * rad, dmath::sin(a) * rad);
                to_world(at[0] + c * ct - up * st, at[1] + s, y + 0.02 + c * st + up * ct)
            })
            .collect()
    };
    bold::outlined_poly(fr, cam, &circle(r, 0.0), BRASS);
    if jump > 0.0 {
        // the spring under the cap
        fr.line(
            cam,
            &[
                to_world(at[0], at[1], y + 0.03),
                to_world(at[0], at[1], y + 0.05 + jump),
            ],
            bold::deep(BRASS),
            2,
        );
    }
    let cap = if lit < LIT_S {
        HOT
    } else if asleep {
        bold::deep(PAD)
    } else {
        PAD
    };
    bold::outlined_poly(fr, cam, &circle(r * 0.76, 0.05 + jump), cap);
    bold::outlined_poly(fr, cam, &circle(r * 0.26, 0.06 + jump), BRASS);
}
