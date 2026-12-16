//! The fight rework's marks (`docs/studio/2026-12-08-fight-rework-ground-rules-design.md`, sections 6 and 7):
//! what a fight fought under them (`rework` in its pair rules) shows on top of the bold effects.
//!
//! - **Tells (GL3).** While a fighter winds up (the engine's `tell` event: a charge; `setup`: a special move
//!   getting into place) rings close in on it and a gold ring fills round it; a dotted line runs to its target and
//!   brackets close on the target as the moment comes. The launch (`dash`) gets a burst and its lane a streak.
//! - **Dodges (GM8)**: a ring and a few chips where the fighter stepped out.
//! - **Barges and rope slams (GM5, GP3)**: a burst where the two met; a gold star on the rope.
//! - **1000 HP (GL1)**: every HP and damage number on the screen times [`HP_X`] ([`PictureCtx::hp_x`]).
//!
//! All of it reads the recording's events, so a fight without them (every fight made before the rework) draws
//! nothing here.

use bf_core::dmath;
use bf_core::event::Event;

use super::px;
use super::{GOLD, WHITE, ease_out, pale};
use crate::camera::Cam;
use crate::look::{DrawnBall, Pic};
use crate::ring::{PictureCtx, owner};
use crate::scene::{self, R_BALL as R};

/// What the numbers of a rework fight are multiplied by on the screen: 100 HP in the engine is 1000 on the bar.
pub const HP_X: f64 = 10.0;

/// The longest a mark looks back for its event, in seconds (a set-up at the slowest tempo).
const BACK: f64 = 7.0;
/// How long the launch burst lasts, in seconds.
const DASH_S: f64 = 0.32;
/// How long a dodge's mark lasts.
const DODGE_S: f64 = 0.3;
/// How long a slam's star lasts.
const SLAM_S: f64 = 0.45;
/// How long a barge's burst lasts.
const BARGE_S: f64 = 0.28;

impl PictureCtx {
    /// A fighter's place on the screen at an earlier time `tt` of the fight.
    fn rework_at(&self, cam: &Cam, k: usize, tt: f64) -> (f64, f64) {
        let past = self.fighter(k, tt.max(self.show.grid.t_fight));
        cam.wp(&[scene::to_world(past.p[0], past.p[1], R + past.lift)])[0]
    }

    /// When the wind-up that `e` (a `setup`) announces ends: its special move's `ability` event, or its deadline.
    fn setup_end(&self, e: &Event, i: usize) -> f64 {
        let deadline = e.t + e.f(4).max(0.05);
        self.rec.events[i + 1..]
            .iter()
            .take_while(|a| a.t <= deadline + 0.05)
            .find(|a| a.kind == "ability" && a.who() == e.who() && a.s(3) == e.s(3))
            .map_or(deadline, |a| a.t)
    }

    /// The wind-up of fighter `d` over `u` (0 to 1): rings closing in, the gold ring filling, the dotted line to
    /// its target `o` and the brackets closing on it.
    fn rework_windup(&self, img: &mut Pic, d: &DrawnBall, o: Option<&DrawnBall>, u: f64) {
        let col = pale(self.col[d.k]);
        for j in 0..3 {
            let v = (u * 2.2 + f64::from(j) / 3.0).fract();
            px::ring(
                img,
                d.s,
                d.rp * (2.3 - 1.25 * v),
                1.0 + 1.5 * v,
                col,
                (0.15 + 0.6 * u) * v,
            );
        }
        let top = -dmath::PI / 2.0;
        px::ink_arc(
            img,
            d.s,
            d.rp + 5.0,
            2.5,
            top,
            top + dmath::TAU * u.max(0.02),
            GOLD,
            0.95,
        );
        let Some(o) = o else { return };
        let (dx, dy) = (o.s.0 - d.s.0, o.s.1 - d.s.1);
        let n = 14;
        for i in (2..n).step_by(2) {
            let (f0, f1) = (f64::from(i) / f64::from(n), (f64::from(i) + 0.6) / f64::from(n));
            let (a, b) = ((d.s.0 + dx * f0, d.s.1 + dy * f0), (d.s.0 + dx * f1, d.s.1 + dy * f1));
            px::line(img, a, b, 2.0, col, 0.25 + 0.55 * u);
        }
        if u > 0.6 {
            px::brackets(img, o.s, o.rp + 8.0 - 4.0 * u, 2.0, GOLD, (u - 0.6) / 0.4);
        }
    }

    /// The rework's marks of one frame, drawn with the crisp bold marks.
    pub(crate) fn rework_marks(&self, img: &mut Pic, cam: &Cam, t: f64, drawn: &[DrawnBall]) {
        let ball = |k: usize| drawn.iter().find(|d| d.k == k);
        let i0 = self.ev_t.partition_point(|&te| te < t - BACK);
        let i1 = self.ev_t.partition_point(|&te| te <= t).max(i0);
        for (i, e) in self.rec.events[i0..i1].iter().enumerate() {
            let Some(k) = owner(e) else { continue };
            let age = t - e.t;
            let seed = (e.t * 977.0) as u64 + k as u64;
            match e.kind.as_str() {
                "tell" => {
                    let u = age / e.f(3).max(0.05);
                    if let (true, Some(d)) = ((0.0..1.0).contains(&u), ball(k)) {
                        self.rework_windup(img, d, ball(1 - k), u);
                    }
                }
                "setup" => {
                    let end = self.setup_end(e, i0 + i);
                    let u = age / (end - e.t).max(0.05);
                    if let (true, Some(d)) = ((0.0..1.0).contains(&u), ball(k)) {
                        self.rework_windup(img, d, ball(1 - k), u);
                    }
                }
                "dash" if age < DASH_S => {
                    let Some(d) = ball(k) else { continue };
                    let u = age / DASH_S;
                    let c0 = self.rework_at(cam, k, e.t);
                    let col = pale(self.col[k]);
                    // the lane it took, fading behind it
                    px::line(img, c0, d.s, d.rp * 0.9 * (1.0 - u), col, 0.35 * (1.0 - u));
                    px::ring(
                        img,
                        c0,
                        d.rp * (1.0 + 1.6 * ease_out(u)),
                        3.0 * (1.0 - u) + 0.5,
                        WHITE,
                        1.0 - u,
                    );
                    px::chips(img, c0, age, DASH_S, 9, d.rp * 2.2, seed, col);
                }
                "dodge" if age < DODGE_S => {
                    let Some(d) = ball(k) else { continue };
                    let u = age / DODGE_S;
                    let c0 = self.rework_at(cam, k, e.t);
                    px::ring(img, c0, d.rp, 1.5, pale(self.col[k]), 0.7 * (1.0 - u));
                    px::chips(img, c0, age, DODGE_S, 5, d.rp * 1.4, seed, WHITE);
                }
                "barge" if age < BARGE_S => {
                    let u = age / BARGE_S;
                    let c0 = cam.wp(&[scene::to_world(e.f(3), e.f(4), R)])[0];
                    px::star(
                        img,
                        c0,
                        8.0 + 20.0 * ease_out(u),
                        3.0 + 7.0 * ease_out(u),
                        6,
                        u * 0.5,
                        WHITE,
                        1.0 - u,
                    );
                    px::ring(
                        img,
                        c0,
                        10.0 + 36.0 * ease_out(u),
                        2.5 * (1.0 - u) + 0.5,
                        pale(self.col[k]),
                        1.0 - u,
                    );
                }
                "rope_slam" if age < SLAM_S => {
                    let u = age / SLAM_S;
                    let c0 = cam.wp(&[scene::to_world(e.f(3), e.f(4), R)])[0];
                    let out = ease_out(u);
                    px::star(img, c0, 10.0 + 34.0 * out, 4.0 + 12.0 * out, 8, u * 0.6, GOLD, 1.0 - u);
                    px::ring(img, c0, 14.0 + 60.0 * out, 3.0 * (1.0 - u) + 0.5, WHITE, 1.0 - u);
                    px::chips(img, c0, age, SLAM_S, 12, 70.0, seed, GOLD);
                }
                _ => {}
            }
        }
    }
}
