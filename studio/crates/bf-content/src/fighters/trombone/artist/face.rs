//! SAD TROMBONE: the enemy sticks to the bristles and draws, WAH, an eye, WAH, an eye, WAH, a tear, WAAAAH, the mouth of
//! one sad face right across the ring. (The face itself is on the floor: `masterpiece.rs`.)

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::DrawnBall;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Pose, Scene};
use super::gear::Brush;
use super::kit::{W2, dist, dust_ring, lerp, pop, px, ss, star, word};
use super::masterpiece::mouth;
use super::paint::Palette;
use super::standard::{coat, splash, write_back};

/// The words: pale above, blue below.
const WAH: [V3; 2] = [[236.0, 250.0, 255.0], [120.0, 214.0, 255.0]];
const WHITE: V3 = [255.0; 3];
/// The long one, letter by letter.
const LONG: &str = "WAAAAH";

/// One of them.
#[derive(Clone, Debug, Default)]
struct One {
    t0: f64,
    /// The slide shoots out: when, where, whether the enemy sticks.
    splat: Option<(f64, W2, bool)>,
    /// The eyes and the tear: when and where.
    marks: Vec<(f64, W2)>,
    /// The mouth, from when to when.
    mouth: Option<(f64, f64)>,
    /// It is flicked off: when, where, which way, whether there was anybody.
    off: Option<(f64, W2, W2, bool)>,
}

/// SAD TROMBONE.
#[derive(Clone, Debug, Default)]
pub(super) struct Face {
    all: Vec<One>,
    blue: V3,
    beat: f64,
}

impl Face {
    /// The one under way at `t`, or just over.
    fn now(&self, t: f64) -> Option<&One> {
        let i = self.all.partition_point(|o| o.t0 <= t + 1e-9);
        i.checked_sub(1)
            .map(|i| &self.all[i])
            .filter(|o| t < o.off.map_or(o.t0 + 11.0 * self.beat, |f| f.0 + 1.2))
    }
}

const FLASH: u32 = 0;
const COAT: u32 = 1;
const DROPS: u32 = 2;
const DUST: u32 = 3;

impl Act for Face {
    fn read(&mut self, e: &Event) {
        if e.kind == "tba_start" {
            self.all.push(One {
                t0: e.f(3),
                ..One::default()
            });
            return;
        }
        let Some(o) = self.all.last_mut() else { return };
        match e.kind.as_str() {
            "tba_splat" => o.splat = Some((e.t, [e.f(3), e.f(4)], e.i(5) == 1)),
            "tba_mark" => o.marks.push((e.t, [e.f(4), e.f(5)])),
            "tba_mouth" => o.mouth = Some((e.f(3), e.f(4))),
            "tba_off" => o.off = Some((e.t, [e.f(3), e.f(4)], [e.f(5), e.f(6)], e.i(7) == 1)),
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        self.beat = p.show.grid.beat;
        self.blue = Palette::new(p, k).at(3).wet;
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, q: &Pose) -> Option<Ball> {
        if own {
            if q.mode != 4 {
                return None;
            }
            // it leaps to the middle, and stretches as it goes up
            let k = (q.me_z / 0.9).clamp(0.0, 1.0);
            return Some(Ball::up(q.me_z).squash(1.0 - 0.06 * k, 1.0 + 0.08 * k));
        }
        let o = self.now(t)?;
        if q.does == 3 {
            let mut b = Ball::up(q.foe_z);
            // pressed flat wherever it is slammed down
            let hit = o
                .marks
                .iter()
                .map(|m| m.0)
                .chain(o.splat.map(|s| s.0))
                .filter(|m| *m <= t + 1e-9)
                .fold(f64::MIN, f64::max);
            let age = t - hit;
            if age < 0.6 {
                let w = dmath::exp(-7.0 * age) * dmath::cos(TAU * 4.0 * age);
                b = b.squash(1.0 + 0.3 * w, 1.0 - 0.34 * w);
            }
            if let Some((a, z)) = o.mouth.filter(|(a, z)| t >= *a && t < *z) {
                // rubbed along: flat, and it shudders
                let w = 0.05 * dmath::sin(TAU * 9.0 * (t - a));
                b = b.squash(1.12 + w, 0.84 - w);
                b.turn = 7.0 * PI * (t - a) / (z - a);
            } else if q.foe_z > 0.02 {
                b.turn = 0.9 * dmath::sin(PI * (q.foe_z / 1.5).min(1.0)) + 5.0 * age.min(0.5);
            }
            return Some(b);
        }
        // thrown off
        let (t1, ..) = o.off.filter(|f| f.3 && t >= f.0 && t < f.0 + 0.6)?;
        let age = t - t1;
        let k = 1.0 - ss(0.0, 0.5, age);
        let mut b = Ball::up(q.foe_z.max(0.4 * dmath::sin(PI * (age / 0.5).min(1.0))));
        b = b.squash(1.0 + 0.2 * k, 1.0 - 0.14 * k);
        b.turn = 11.0 * age;
        Some(b)
    }

    fn brush(&self, s: &Scene<'_>, q: Brush) -> Option<Option<Brush>> {
        if s.pose.mode != 4 {
            return None;
        }
        let o = self.now(s.t)?;
        let h = 1.15 + s.me_z;
        let shot = o.splat.map_or(0.0, |(t, ..)| ss(t - 0.12, t, s.t));
        // on the enemy, its bristles half round it; else on the floor
        let (tip, low) = if s.pose.does == 3 {
            let far = dist((s.me[0], s.me[1]), (s.foe[0], s.foe[1]));
            (far - 0.3, 0.55 + s.foe_z)
        } else {
            (s.pose.len + 0.25, lerp(0.5, 0.14, shot))
        };
        let tip = lerp(q.tip, tip.max(1.1), shot.max(if s.pose.does == 3 { 1.0 } else { 0.0 }));
        Some(Some(Brush {
            h,
            tip,
            dip: lerp(q.dip, (h - low) / tip.max(0.8), shot),
            head: 1.22,
            ..q
        }))
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        if self.now(s.t).is_none() {
            return Vec::new();
        }
        let d = |q: W2, h: f64| super::kit::deep(s.cam(), q, h);
        let foe = d(s.foe, R + s.foe_z);
        let me = d(s.me, R + s.me_z);
        let mut out = vec![(f64::MAX, DUST), (me.min(foe) - 0.7, DROPS), (me.min(foe) - 0.8, FLASH)];
        if s.pose.does == 3 {
            out.push((foe - 0.65, COAT));
        }
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, fr: &mut Frame) {
        let t = s.t;
        let Some(o) = self.now(t) else { return };
        let mut arr = fr.array();
        match layer {
            DUST => {
                // it lands in the middle
                let land = o.t0 + 0.85 * self.beat;
                dust_ring(&mut arr, s.cam(), [0.0; 2], t - land, 0.45, 9, 0.9, 41);
            }
            COAT => {
                let (c, r) = (s.foe_px(), s.ball_r(s.foe));
                let from = [s.me[0] - s.foe[0], s.me[1] - s.foe[1]];
                let from = (from[0] - from[1], 0.6 * (from[0] + from[1]) + 0.5);
                let k = o.splat.map_or(0.0, |(t0, ..)| ss(t0, t0 + 0.06, t));
                coat(&mut arr, c, r, from, 0.7 * k, self.blue, t, 91);
            }
            DROPS => {
                for (i, &(t1, at)) in o.marks.iter().enumerate() {
                    let out = [at[0], at[1]];
                    let n = if i == 2 { 8 } else { 15 };
                    let col = if i == 2 { [214.0, 246.0, 255.0] } else { self.blue };
                    splash(&mut arr, s, at, 0.2, out, t - t1, col, n, 300 + 40 * i as u64);
                }
                if let Some((t1, at, _)) = o.splat {
                    let way = [at[0] - s.me[0], at[1] - s.me[1]];
                    splash(&mut arr, s, at, 0.7, way, t - t1, self.blue, 14, 611);
                }
                if let Some((t1, at, way, _)) = o.off {
                    splash(&mut arr, s, at, 0.4, way, t - t1, self.blue, 12, 717);
                }
            }
            _ => {
                let hits = o.marks.iter().take(2).copied().chain(o.splat.map(|q| (q.0, q.1)));
                for (t1, at) in hits.chain(o.off.map(|q| (q.0, q.1))) {
                    let u = (t - t1) / 0.18;
                    if (0.0..1.0).contains(&u) {
                        star(
                            &mut arr,
                            px(s.cam(), at, 0.5),
                            14.0,
                            40.0,
                            9,
                            u,
                            (t1 * 40.0) as u64,
                            WHITE,
                        );
                    }
                }
            }
        }
        write_back(&arr, fr);
    }

    /// What the trombone says, under each stroke: WAH, WAH, WAH, WAAAAH.
    fn after(&self, s: &Scene<'_>, arr: &mut Img<f32>, _drawn: &[DrawnBall]) {
        let Some(o) = self.now(s.t) else { return };
        let t = s.t;
        for (i, &(t1, at)) in o.marks.iter().enumerate() {
            let age = t - t1;
            let life = 0.9 * self.beat;
            if !(0.0..life).contains(&age) {
                continue;
            }
            let k = pop(age / 0.12) * (1.0 - ss(life - 0.08, life, age));
            let c = px(s.cam(), at, 0.0);
            // (it droops)
            let y = c.1 + if i == 2 { 40.0 } else { 44.0 } + 9.0 * ss(0.1, life, age);
            word(arr, "WAH", (c.0, y), 2, k, WAH, 1.0);
        }
        let Some((a, z)) = o.mouth.filter(|(a, z)| t >= *a && t < *z + 0.9 * self.beat) else {
            return;
        };
        // letter by letter along under the mouth, each a little lower
        let n = LONG.chars().count();
        let u = ((t - a) / (z - a)).min(1.0);
        let out = 1.0 - ss(z + 0.7 * self.beat, z + 0.9 * self.beat, t);
        for (i, ch) in LONG.chars().enumerate() {
            // (it is read from the left, whichever way the mouth is drawn)
            let when = i as f64 / n as f64;
            if u < when {
                continue;
            }
            let v = (i as f64 + 0.5) / n as f64;
            let q = mouth(-1.0, v);
            let c = px(s.cam(), q, 0.0);
            let age = (u - when) * (z - a);
            let y = c.1 + 34.0 + 2.5 * dmath::sin(TAU * 5.5 * t + 0.9 * i as f64) * (1.0 - ss(z, z + 0.1, t));
            word(arr, &ch.to_string(), (c.0, y), 3, pop(age / 0.1) * out, WAH, 1.0);
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "tba_splat" => Some(1.6),
            "tba_mark" => Some(if e.i(3) < 2 { 2.4 } else { 1.2 }),
            "tba_off" => Some(2.6),
            _ => None,
        }
    }
}
