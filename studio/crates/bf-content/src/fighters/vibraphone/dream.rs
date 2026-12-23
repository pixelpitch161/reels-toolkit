//! SWEET DREAMS, drawn. The cap lands and the ring shimmers; the floor's boards fold down into a night full of stars, and up
//! out of it swing five huge bars on their cords (`dream/sky.rs`, `dream/keys.rs`). The yarn head drops off the
//! Vibraphone's mallet and the bare stick goes pop onto the enemy (`dream/stick.rs`): it is the mallet now. Sheep in
//! nightcaps look on (`dream/crowd.rs`). SHAVE AND A HAIRCUT; everything stops; the two bars nobody has touched yet light up
//! by themselves, one, then the other; TWO! BITS! And in the morning the ring is as it was, but the yarn head still lies
//! there.
//!
//! When what happens is worked out once, from the events, in `dream/run.rs`; here is who is in front of whom, how the balls
//! are drawn meanwhile, and the words.

mod crowd;
mod keys;
mod run;
mod sky;
mod stick;

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::config::W;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, to_world};

use super::act::{Act, Ball, Pose, Poses, Scene};
use super::draw::{BLUSH, CREAM, P2, RING, pop, px, spring, ss, text_w, word};
use super::hands::Hands;
use run::{Run, WORDS};
use sky::Sky;
pub(super) use sky::ripple;

/// Where the tune's words are written: high up in the dark.
const LINE_Y: f64 = 70.0;
/// A word that has shrunk this small is no word any more.
const SPECK: f64 = 0.3;
/// Seconds after the K.O.'s freeze it needs to put everything back.
const LASTS: f64 = 2.2;

/// SWEET DREAMS: every one of the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Dream {
    runs: Vec<Run>,
    poses: Poses,
    sky: Sky,
}

// The layers.
const NIGHT: u32 = 0;
const STICK: u32 = 1;
const MOON: u32 = 2;
const FEET: u32 = 3;
const HEAD: u32 = 4;
const SLEEP: u32 = 5;

impl Dream {
    /// The one that is on at `t`: the last that has started, until its yarn head is back on its stick.
    fn now(&self, t: f64) -> Option<&Run> {
        self.runs.iter().rev().find(|r| t >= r.t0).filter(|r| t < r.next)
    }

    /// The same, while there is a dream in the picture.
    fn dreams(&self, t: f64) -> Option<&Run> {
        self.now(t).filter(|r| r.dreams(t))
    }

    /// How deep ball `kk` is painted.
    fn depth(s: &Scene<'_>, kk: usize) -> f64 {
        let st = &s.f.fs[kk];
        s.cam()
            .depth(&[to_world(st.p[0], st.p[1], st.paint_h.unwrap_or(R + st.lift))])[0]
            - st.air_bias
    }

    /// The tune's words, one with every blow: the first five side by side up in the dark, the last two where they fall.
    fn draw_words(r: &Run, s: &Scene<'_>, arr: &mut Img<f32>) {
        const SAID: &str = "SHAVE AND A HAIRCUT";
        let t = s.t;
        let gone = ss(0.05, 0.4, r.dawn(t));
        // which letters each word is
        let from = [0, 6, 10, 12, 16];
        let left = (W as f64 - text_w(SAID, 2) as f64) / 2.0;
        let full = r.blows.iter().any(|b| b.note == 4 && t > b.t + 0.2);
        for b in r.blows.iter().filter(|b| b.t <= t && b.note < 5) {
            let mut text = WORDS[b.note];
            if full && b.note == 3 {
                text = "HAIRCUT";
            } else if full && b.note == 4 {
                continue;
            }
            let age = t - b.t;
            let x = left + 12.0 * f64::from(from[b.note]) + text_w(text, 2) as f64 / 2.0;
            let k = 1.0 + 0.3 * (1.0 - pop((age + 0.04) / 0.16));
            let y = LINE_Y - 3.0 * dmath::sin(PI * (age / 0.16).clamp(0.0, 1.0)) - 26.0 * gone * gone;
            let k = k * (1.0 - gone);
            if k < SPECK {
                continue;
            }
            word(arr, text, (x, y), 2, k, [CREAM, BLUSH], 1.0);
        }
        for b in r.blows.iter().filter(|b| b.t <= s.f.t && b.note >= 5) {
            let last = b.note == 6;
            // (a K.O. freezes the picture, not what is shouted)
            let age = s.f.t - b.t;
            // one under the other at the near end of the keyboard, so that they are read in this order too: there nobody
            // flies, and the hits' numbers go the other way
            let p = px(s.cam(), [run::BARS[3], run::LINE], 0.0);
            let p = if last {
                (p.0 + 60.0, p.1 + 32.0)
            } else {
                (p.0 + 92.0, p.1 - 6.0)
            };
            let big = if last { 4 } else { 3 };
            let k = pop((age + 0.02) / 0.15) * (1.0 - gone) * (1.0 + 0.1 * spring(age - 0.15, 5.0, 9.0));
            if k < SPECK {
                continue;
            }
            word(
                arr,
                WORDS[b.note],
                (p.0, p.1 - 30.0 * gone * gone),
                big,
                k,
                [CREAM, if last { [255.0, 170.0, 150.0] } else { BLUSH }],
                1.0,
            );
        }
    }

    /// The one on the stick knows how the song goes on.
    fn draw_doubt(r: &Run, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some(&(on, _)) = r.lights.get(1) else { return };
        let from = on + 0.42 * r.beat;
        let off = r.at(run::GOES_ON) - 0.12 * r.beat;
        if s.t < from || s.t >= off + 0.1 || s.t >= r.wake {
            return;
        }
        let e = s.foe_px();
        let k = pop((s.t - from) / 0.12) * (1.0 - ss(off, off + 0.1, s.t));
        let side = if e.0 > s.me_px().0 { 1.0 } else { -1.0 };
        let at = (e.0 + side * 34.0, e.1 - s.ball_r(s.foe) - RING - 8.0);
        word(arr, "!", at, 4, k, [CREAM, BLUSH], 1.0);
    }
}

impl Act for Dream {
    fn read(&mut self, e: &Event) {
        self.poses.read(e);
        if let Some(r) = self.runs.last_mut() {
            r.read(e);
        }
        if e.kind == "vb_tune" {
            self.runs.push(Run::start(e));
        }
    }

    fn finish(&mut self, p: &PictureCtx, _k: usize) {
        if !self.runs.is_empty() {
            self.sky = Sky::new();
        }
        for r in &mut self.runs {
            r.finish(p, &self.poses);
        }
    }

    fn lasts(&self) -> f64 {
        if self.runs.is_empty() { 0.0 } else { LASTS }
    }

    /// The enemy on its stick looks at the bars that light up; the Vibraphone leans into every blow. (Its ball stays round:
    /// it is the bar that gives.)
    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let r = self.dreams(t)?;
        if own {
            if t >= r.awake() || r.beats(t) < run::POP {
                return None;
            }
            // up before the blow, down with it
            let mut turn = 0.0;
            let mut hop = 0.0;
            for b in &r.blows {
                let u = (t - b.t) / r.beat;
                let w = if b.note >= 5 { 1.6 } else { 1.0 };
                turn += 0.16 * w * spring((t - b.t).max(0.0), 2.0, 6.0) * f64::from(u8::from(u >= 0.0));
                if (0.0..0.4).contains(&u) {
                    hop += 0.22 * w * dmath::sin(PI * u / 0.4);
                }
            }
            turn -= 0.2 * r.hush(t);
            return Some(Ball {
                turn,
                near: 0.0,
                ..Ball::up(hop)
            });
        }
        if r.fly.is_none() && (r.wake..r.wake + 0.24).contains(&t) && t <= r.ko {
            // broken off with it up in the air: it comes down
            let u = (t - r.wake) / 0.24;
            let mut b = Ball::up(r.lift(t, self.poses.at(r.wake - 0.04).foe_z) * (1.0 - u * u));
            b.near = 0.6;
            return Some(b);
        }
        if !matches!(pose.does, 2 | 7) || t > r.ko {
            return None;
        }
        let mut b = Ball::up(r.lift(t, pose.foe_z));
        b.near = 0.6;
        if let Some(f) = r.fly.filter(|f| t >= f.2) {
            let u = ((t - f.2) / (f.3 - f.2).max(1e-6)).clamp(0.0, 1.0);
            b.turn = TAU * 1.5 * u * (1.6 - 0.6 * u);
            return Some(b);
        }
        // it hangs on its stick, and swings a little after every blow
        if r.holds(t) {
            for v in r.blows.iter().filter(|v| v.t <= t) {
                b.turn += 0.3 * spring(t - v.t, 2.6, 6.0);
            }
            let look = |i: usize| {
                r.lights
                    .get(i)
                    .map_or(0.0, |l| ss(l.0 + 0.12 * r.beat, l.0 + 0.4 * r.beat, t))
            };
            b.turn += (0.5 * look(0) - 1.05 * look(1)) * r.hush(t);
        }
        Some(b)
    }

    fn hands(&self, s: &Scene<'_>) -> Option<Hands> {
        let r = self.now(s.t).filter(|r| r.has_hands(s.t))?;
        Some(r.hands(s))
    }

    fn paint(&self, _p: &PictureCtx, _k: usize, col: &mut [V3], _ic: &[V3], c: &CanvasCtx<'_>) {
        if let Some(r) = self.dreams(c.t) {
            sky::paint(r, c.t, col, c);
        }
    }

    fn hides_floor(&self, t: f64) -> bool {
        self.dreams(t).is_some_and(|r| sky::open(r, t))
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let mut out = Vec::new();
        let Some(r) = self.now(s.t) else {
            return out;
        };
        let (me, foe) = (&s.f.fs[s.k], &s.f.fs[1 - s.k]);
        if r.dreams(s.t) {
            out.push((f64::MAX, NIGHT));
            if me.vis {
                let d = Self::depth(s, s.k);
                if r.long(s.t) {
                    let far = if foe.vis { Self::depth(s, 1 - s.k) } else { d };
                    out.push((d.max(far) + 0.06, STICK));
                }
                if r.night(s.t) >= 0.5 {
                    out.push((d - 0.03, FEET));
                }
            }
            // (whoever sat in it: the moon sets by itself)
            out.push((Self::depth(s, s.k) + 0.04, MOON));
            if foe.vis && s.t < r.at(run::POP + 1.0) {
                out.push((Self::depth(s, 1 - s.k) - 0.03, SLEEP));
            }
        }
        if let Some(d) = r.head_depth(s) {
            out.push((d, HEAD));
        }
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        let Some(r) = self.now(s.t) else {
            return;
        };
        match layer {
            NIGHT => {
                let cam = s.cam();
                self.sky.hall(r, cam, s.t, arr);
                let was = arr.clone();
                self.sky.stars(r, cam, s.t, arr);
                r.draw_keys(s, arr);
                sky::over_floor(r, cam, s.t, arr, &was, (120, 460));
                r.draw_crowd(s, arr);
            }
            STICK => r.draw_stick(s, arr),
            MOON => r.draw_moon(s, arr),
            FEET => r.draw_feet(s, arr),
            HEAD => r.draw_head(s, arr),
            _ => r.draw_zs(s, arr),
        }
    }

    fn after(&self, s: &Scene<'_>, arr: &mut Img<f32>, drawn: &[DrawnBall]) {
        let Some(r) = self.dreams(s.t) else {
            return;
        };
        let balls: Vec<(P2, f64)> = drawn.iter().map(|d| (d.s, d.rp)).collect();
        sky::wave(r, s.t, arr, &balls);
        self.sky.round(r, s.t, arr);
        r.draw_pop(s, arr);
        Self::draw_words(r, s, arr);
        Self::draw_doubt(r, s, arr);
        r.draw_cap(s, arr, false);
    }

    fn tops(&self, t: f64) -> bool {
        self.dreams(t).is_some_and(|r| r.capped(t))
    }

    fn top(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        if let Some(r) = self.dreams(s.t) {
            r.draw_cap(s, arr, true);
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        (e.kind == "vd_blow").then(|| match e.i(3) {
            6 => 1.5,
            5 => 1.0,
            _ => 0.45,
        })
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        (e.kind == "vd_blow").then(|| if e.i(3) >= 5 { 0.5 } else { 0.2 })
    }
}
