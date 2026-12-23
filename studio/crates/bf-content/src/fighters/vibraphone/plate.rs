//! VIBE CHECK, drawn. The ring's floor becomes one sheet of aluminium with sand on it (`plate/metal.rs`, `plate/sand.rs`); the
//! Vibraphone sits on its post and draws a bow along the edge (`plate/bow.rs`); the sand runs into the plate's figures
//! (`plate/figure.rs`: the engine's own, so it lies exactly where the engine says that nothing moves), and everything between
//! the lines is thrown, first of all the crash-test sheep (`plate/dummy.rs`). What happens when is put together once, in
//! `plate/run.rs`.

mod bow;
mod dummy;
mod figure;
mod metal;
mod run;
mod sand;

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, to_world};

use super::act::{Act, Ball, Pose, Poses, Scene};
use super::draw::{CREAM, INK, deep, dust_ring, lerp_p, line, px, ss};
use super::hands::{Hands, Mallet, slipper};
use run::Run;

/// VIBE CHECK: every one of the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Plate {
    runs: Vec<Run>,
    poses: Poses,
    /// The Vibraphone's side.
    k: usize,
}

/// How much higher than it is a thrown ball is drawn: the camera looks down on the ring, where a height shows by half.
const LIFTED: f64 = 1.55;

// The layers.
const BELOW: u32 = 0;
const SHEEP: u32 = 1;
const BOW: u32 = 2;
const SPRAY: u32 = 3;
const FEET: u32 = 4;
const THROWN: u32 = 5;

impl Plate {
    /// The one that is on at `t`.
    fn now(&self, t: f64) -> Option<&Run> {
        self.runs.iter().rev().find(|r| r.on(t))
    }

    /// Whether the Vibraphone sits on its post.
    fn sits(r: &Run, pose: &Pose, t: f64) -> bool {
        t >= r.b(1.4) && t < r.b(11.0).min(r.out) && pose.me_z > 0.9
    }
}

impl Act for Plate {
    fn read(&mut self, e: &Event) {
        self.poses.read(e);
        if e.kind == "vp_start" {
            self.runs.push(Run::start(e));
        } else if let Some(r) = self.runs.last_mut() {
            r.read(e);
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        self.k = k;
        for r in &mut self.runs {
            r.finish(p, k);
        }
    }

    /// Both step up as the plate slides in under them, and down as it goes. Thrown up, the enemy is stretched on its way and
    /// flat where it lands; on bare metal it shivers with the plate. The Vibraphone hops on its post at every heave, and
    /// bows on, unmoved.
    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let r = self.now(t)?;
        if own {
            if pose.me_z > 0.02 {
                let hop = match r.heaved(t) {
                    Some((_, age, true)) if age < 0.26 => 0.34 * dmath::sin(PI * age / 0.26),
                    _ => 0.0,
                };
                let mut b = Ball::up(pose.me_z + hop);
                if let Some((_, u)) = r.bowing(t) {
                    b.turn = 0.1 * dmath::sin(PI * u);
                }
                return Some(b);
            }
        } else if let Some(h) = r.heaves.iter().rev().find(|h| h.t <= t && h.how == 0) {
            let fall = 0.5 * r.beat;
            let u = (t - h.t) / fall;
            if u < 1.0 && pose.foe_z > 0.0 {
                let g = 0.26 * (1.0 - 3.0 * u).max(0.0);
                let mut b = Ball::up(LIFTED * pose.foe_z).squash(1.0 - 0.6 * g, 1.0 + g);
                b.turn = 0.7 * dmath::sin(PI * u) * if h.at[0] > h.at[1] { 1.0 } else { -1.0 };
                return Some(b);
            }
            let age = t - h.t - fall;
            if (0.0..0.4).contains(&age) {
                let g = 0.3 * dmath::exp(-9.0 * age) * dmath::cos(TAU * 3.6 * age);
                return Some(Ball::up(0.0).squash(1.0 + 0.7 * g, 1.0 - g));
            }
        }
        // the sheet's edge runs under it
        let q = p.run.p(p.sim_i(t), if own { self.k } else { 1 - self.k });
        let edge = r.edge(t)?;
        let d = (edge - q[1]) / 0.55;
        let step = 0.36 * dmath::exp(-d * d);
        (step > 0.02).then(|| Ball::up(step))
    }

    fn hands(&self, s: &Scene<'_>) -> Option<Hands> {
        let r = self.now(s.t)?;
        let base = Hands::stroll(s);
        let c = s.me_px();
        // its club is put away behind its ball while it has the bow
        let back = r.b(9.4).min(r.out);
        let gone = ss(r.b(0.45), r.b(0.85), s.t) * (1.0 - ss(back, back + 0.4 * r.beat, s.t));
        let club = base.club.filter(|_| gone < 0.98).map(|m| Mallet {
            grip: lerp_p(m.grip, c, gone),
            head: lerp_p(m.head, c, gone),
            ..m
        });
        Some(Hands {
            club,
            slippers: !Self::sits(r, &s.pose, s.t),
            ..base
        })
    }

    fn paint(&self, p: &PictureCtx, k: usize, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        if let Some(r) = self.now(c.t) {
            metal::paint(r, p, k, col, ic, c);
        }
    }

    fn hides_floor(&self, t: f64) -> bool {
        self.now(t).is_some_and(|r| (r.here..r.out).contains(&t))
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let mut out = Vec::new();
        let Some(r) = self.now(s.t) else { return out };
        out.push((f64::MAX, BELOW));
        if let Some(q) = r.sheep(s, s.t) {
            let d = if q.flies() { f64::MIN } else { deep(s.cam(), q.p, 0.3) };
            out.push((d, SHEEP));
        }
        let me = &s.f.fs[s.k];
        if me.vis {
            let depth = |kk: usize| {
                let b = &s.f.fs[kk];
                s.cam()
                    .depth(&[to_world(b.p[0], b.p[1], b.paint_h.unwrap_or(R + b.lift))])[0]
                    - b.air_bias
            };
            let d = depth(s.k);
            // (behind both: an enemy that comes to stop it stays to be read)
            out.push((d.max(depth(1 - s.k)) + 0.03, BOW));
            if Self::sits(r, &s.pose, s.t) {
                out.push((d - 0.015, FEET));
            }
        }
        out.push((f64::MIN, SPRAY));
        out.push((f64::MAX, THROWN));
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        let Some(r) = self.now(s.t) else { return };
        match layer {
            BELOW => {
                if let Some(q) = r.sheep(s, s.t) {
                    q.draw_below(s, arr, s.t);
                }
                r.draw_knock(s, arr, s.t);
                r.draw_rosin(s, arr, s.t);
            }
            SHEEP => {
                if let Some(q) = r.sheep(s, s.t) {
                    q.draw(s, arr, s.t);
                }
            }
            BOW => {
                if let Some(b) = r.bow(s, s.t) {
                    b.draw(arr);
                }
            }
            SPRAY => r.draw_throw(s, arr, s.t),
            FEET => {
                let c = s.me_px();
                let y = c.1 + s.ball_r(s.me) + 8.0;
                for x in [-9.0, 9.0] {
                    slipper(arr, (c.0 + x + 2.0, y), 1.0);
                }
            }
            _ => {
                // what is thrown takes the sand under it along, and splashes it where it falls
                let eye = metal::Eye::new(s.cam());
                for (i, h) in r.heaves.iter().enumerate().filter(|h| h.1.how != 3) {
                    let age = s.t - h.t;
                    // (it lies about until the next stroke stirs it all up)
                    let end = r.bows.get(i + 1).map_or(r.b(7.75), |b| b.t).min(r.out);
                    if s.t >= end {
                        continue;
                    }
                    if let Some(b) = r.bows.get(i) {
                        metal::spray(&eye, arr, b.sheep, age, 50, 2.9, 5300 + i as u64);
                    }
                    if h.how != 0 {
                        continue;
                    }
                    let fall = 0.5 * r.beat;
                    metal::spray(&eye, arr, h.at, age, 60, 3.0, 5100 + i as u64);
                    metal::spray(&eye, arr, h.to, age - fall, 80, 3.3, 5200 + i as u64);
                    if (0.0..fall).contains(&age) {
                        let (b, low) = (s.foe_px(), px(s.cam(), s.foe, 0.0));
                        for (i, x) in [-15.0, 0.0, 15.0].into_iter().enumerate() {
                            let y = b.1 + s.ball_r(s.foe) + 11.0 + 3.0 * ((i + 1) % 2) as f64;
                            let l = (low.1 - y).clamp(0.0, 15.0);
                            if l > 3.0 {
                                line(arr, (b.0 + x, y), (b.0 + x, y + l), 3.6, INK, 0.55);
                                line(arr, (b.0 + x, y), (b.0 + x, y + l), 1.8, CREAM, 1.0);
                            }
                        }
                    }
                    dust_ring(arr, s.cam(), h.to, age - fall, 0.45, 12, 1.05, 6400);
                }
            }
        }
    }

    fn lingers(&self, t: f64) -> bool {
        self.now(t).is_some()
    }

    /// A K.O. on its post: it stays up there while the picture stands still, then it jumps down.
    fn settles(&self, p: &PictureCtx, t: f64) -> Option<f64> {
        let z = self.now(t).map(|_| self.poses.at(p.t_ko).me_z)?;
        let u = ((t - p.t_hs) / 0.4).clamp(0.0, 1.0);
        let hop = 1.4 * u * (1.0 - u);
        (z > 0.02 && u < 1.0).then_some(z * (1.0 - u * u) + hop)
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "vp_heave" => Some(match e.i(4) {
                0 => 0.75,
                3 => 0.12,
                _ => 0.5,
            }),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "vp_heave" if e.i(4) != 3 => Some(0.55),
            "vp_start" => Some(0.2),
            _ => None,
        }
    }
}
