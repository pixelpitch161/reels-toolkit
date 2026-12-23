//! COUNTING SHEEP, drawn. The yarn balls at the ropes grow legs and queue on the rope (`sheep/flock.rs`); one a beat they
//! jump, bounce off the enemy's head and out over the other side, a number and a z each. The last in the line hangs in the
//! air a beat too long, over a shadow that is no sheep's: `sheep/wolf.rs`. What happens when is put together once, in
//! `sheep/run.rs`; here is what the Vibraphone does meanwhile (it counts, and is not surprised), how the enemy's ball
//! gives, and who is in front of whom.

mod flock;
mod run;
mod wolf;

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, to_world};

use super::act::{Act, Ball, Pose, Poses, Scene};
use super::draw::{P2, RING, W2, arc, cap, deep, lerp, lerp_p, mallet, px, spring, ss};
use super::hands::{HEAD, Hands, Hat, Mallet, STICK, THICK, foot_at, hung};
use run::{Fate, Run};

/// Where its yarn balls lie (`bf-sim`: `brain/vibraphone.rs`, `YARN`).
const YARN: [W2; 4] = [[-1.35, -2.74], [-2.74, -0.6], [0.75, -2.74], [-2.74, 1.3]];

/// COUNTING SHEEP: every one of the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Sheep {
    runs: Vec<Run>,
    poses: Poses,
    /// The yarn balls that lie at the ropes by now (setup).
    yarn: Vec<W2>,
}

// The layers of one run, each its hundred.
const BELOW: u32 = 0;
const QUEUE: u32 = 1;
const COAT: u32 = 2;
const ON_FOE: u32 = 3;
const WOLF: u32 = 4;
const FEET: u32 = 5;
const SHORN: u32 = 20;

impl Sheep {
    /// The run that is on at `t`: the last one that has started.
    fn now(&self, t: f64) -> Option<(usize, &Run)> {
        self.runs.iter().enumerate().rev().find(|(_, r)| r.on(t))
    }

    /// How deep the enemy's ball is painted.
    fn foe_depth(s: &Scene<'_>) -> f64 {
        let st = &s.f.fs[1 - s.k];
        s.cam()
            .depth(&[to_world(st.p[0], st.p[1], st.paint_h.unwrap_or(R + st.lift))])[0]
            - st.air_bias
    }

    fn me_depth(s: &Scene<'_>) -> f64 {
        let st = &s.f.fs[s.k];
        s.cam()
            .depth(&[to_world(st.p[0], st.p[1], st.paint_h.unwrap_or(R + st.lift))])[0]
            - st.air_bias
    }

    /// Where the club's head is, and whether it is over the wolf (then it is drawn over everything).
    fn club(s: &Scene<'_>, r: &Run) -> Option<(P2, bool)> {
        let (t, b) = (s.t, r.beat);
        let c = s.me_px();
        let base = Hands::stroll(s).club?.head;
        let up = |p: P2| dmath::atan2(p.0 - c.0, c.1 - p.1);
        let at = |a: f64| (c.0 + STICK * dmath::sin(a), c.1 - STICK * dmath::cos(a));
        // it counts: down on every beat, at the enemy's side; while the wolf hangs it stays up, like everybody's breath
        let side = ((s.foe_px().0 - c.0) / 16.0).clamp(-1.0, 1.0);
        let still = r.hang.map_or(f64::MAX, |h| h.still + 0.1 * b);
        let stop = r.broken();
        let beats = (t.min(still) - r.t0) / b;
        let lift = dmath::sin(PI * beats.rem_euclid(1.0)).max(0.0).sqrt();
        let held = ss(still - 0.3 * b, still, t);
        let a = side * lerp(lerp(1.42, 0.62, lift), 0.42, held);
        let on = ss(r.t0, r.t0 + 0.3 * b, t) * (1.0 - ss(stop + 0.35 * b, stop + 0.8 * b, t));
        let rest = up(base);
        let mut head = at(lerp(rest, a, on));
        // the pat: over, down, up, down, and back
        let (Some((tp, _)), Some((top, _))) = (r.pat, r.head_px(s)) else {
            return Some((head, false));
        };
        let touch = (top.0, top.1 - 8.0);
        let over = (touch.0, touch.1 - 15.0);
        let (go, two) = (tp - 0.5 * b, tp + 0.3 * b);
        if t <= go || t >= two + 0.6 * b {
            return Some((head, false));
        }
        let hand = if t < tp - 0.1 * b {
            arc(head, over, 14.0, ss(go, tp - 0.1 * b, t))
        } else if t < two {
            let u = ((t - tp) / (two - tp)).clamp(-1.0, 1.0);
            let y = if t < tp {
                1.0 - ss(tp - 0.1 * b, tp, t)
            } else {
                dmath::sin(PI * u).max(0.0)
            };
            // (its head gives a little under the mallet)
            lerp_p((touch.0, touch.1 + 3.0), over, y)
        } else {
            arc(touch, head, 12.0, ss(two + 0.06 * b, two + 0.6 * b, t))
        };
        head = hand;
        Some((head, true))
    }

    /// The nightcap when it is neither on its mallet nor on a sheep: in the air, or on the enemy. Where its brim is, how
    /// big, its tip to the left, its turn; and whether it flies.
    fn cap_at(&self, s: &Scene<'_>, r: &Run) -> Option<(P2, f64, bool, f64, bool)> {
        let c = r.cap?;
        let (t, b) = (s.t, r.beat);
        // (its tip hangs away from the Vibraphone)
        let left = s.foe_px().0 < s.me_px().0;
        let on_mallet = || {
            let p = self.poses.at(if t < c.on { c.thrown } else { t });
            match (p.cap, Hands::stroll(s).rest) {
                (0, Some(m)) => hung(&m, false, 0.0).at,
                // (the K.O. leaves the last word where it was)
                (_, Some(m)) if s.f.t >= s.p.t_hs => hung(&m, false, 0.0).at,
                _ => px(s.cam(), p.cap_at, p.cap_h),
            }
        };
        if t < c.thrown {
            return None;
        }
        if t < c.thrown + 0.55 * b {
            // thrown to the last sheep in the line
            let u = (t - c.thrown) / (0.55 * b);
            let rope = flock::on_rope(s.cam(), r.queue(c.by, t).0);
            let to = (rope.0 + 8.0 * Run::way(r.jumps[c.by].c), rope.1 - 16.0);
            return Some((
                arc(on_mallet(), to, 38.0, u),
                lerp(1.0, 0.65, u),
                left,
                TAU * u * if to.0 < s.me_px().0 { -1.0 } else { 1.0 },
                true,
            ));
        }
        if t < c.on {
            return None;
        }
        let e = s.foe_px();
        let st = &s.f.fs[1 - s.k];
        let (sy, big) = (st.sy.unwrap_or(1.0), s.ball_r(s.foe) + RING);
        let top = |e: P2| (e.0, e.1 + big - 2.0 * big * sy + 1.0);
        if t < c.off {
            let age = t - c.on;
            let flop =
                0.3 * spring(age, 3.0, 5.0) + r.shakes.iter().map(|&a| 0.35 * spring(t - a, 3.5, 6.0)).sum::<f64>();
            let side = if left { -1.0 } else { 1.0 };
            let hop = r.bite.map_or(0.0, |v| 7.0 * spring(t - v.0, 3.0, 7.0).max(0.0));
            let p = top(e);
            return Some((
                (p.0 + 2.0 * side, p.1 - hop),
                lerp(0.85, 1.0, ss(0.0, 0.1, age)),
                left,
                side * 0.1 + flop,
                false,
            ));
        }
        // back to its mallet
        let u = (t - c.off) / (0.6 * b);
        (u < 1.0).then(|| {
            let p = top(px(s.cam(), s.was(1 - s.k, c.off), R));
            // (nobody there to come back to: it is gone by then)
            let k = if s.f.fs[s.k].vis { 1.0 } else { 1.0 - u * u };
            (arc(p, on_mallet(), 34.0, u), k, left, -TAU * u, true)
        })
    }

    /// Whether the cap is off its mallet at `t`.
    fn cap_out(r: &Run, t: f64) -> bool {
        r.cap.is_some_and(|c| t >= c.thrown && t < c.off + 0.6 * r.beat)
    }

    /// Whether the Vibraphone stands still, its slippers together.
    fn stands(s: &Scene<'_>) -> bool {
        let (a, b) = (s.was(s.k, s.t - 0.06), s.was(s.k, s.t + 0.06));
        dmath::hypot(b[0] - a[0], b[1] - a[1]) / 0.12 < 0.7
    }
}

impl Act for Sheep {
    fn read(&mut self, e: &Event) {
        self.poses.read(e);
        match e.kind.as_str() {
            "vb_yarn" => {
                // (they go round the four places, over the whole fight)
                let at = YARN[(e.i(3) - 1).rem_euclid(4) as usize];
                self.yarn.retain(|q| *q != at);
                self.yarn.push(at);
            }
            "vs_start" => {
                let yarn = std::mem::take(&mut self.yarn);
                self.runs.push(Run::start(e, yarn));
            }
            _ => {
                if let Some(r) = self.runs.last_mut() {
                    r.read(e);
                }
            }
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        for r in &mut self.runs {
            r.finish(p, k, &self.poses);
        }
    }

    /// The enemy's ball gives under every sheep, a little more each time, and stays a little lower; in the wolf's jaws it is
    /// swung.
    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let (_, r) = self.now(t)?;
        if own {
            return None;
        }
        let mut up = Ball::up(pose.foe_z);
        let mut give = 0.0;
        let broken = r.broken();
        for j in &r.jumps {
            if let Fate::Boing(n) = j.fate
                && t >= j.t
            {
                let n = n.min(4) as f64;
                give += (0.17 + 0.06 * n) * spring(t - j.t, 3.6, 7.5);
                give += 0.035 * ss(0.0, 0.2, t - j.t) * (1.0 - ss(broken, broken + 0.2, t));
            }
        }
        if let Some((tb, _, true)) = r.bite.filter(|v| t >= v.0) {
            let since = (t - tb) / r.beat;
            // the teeth press it the other way
            give -= 0.2 * spring(t - tb, 5.0, 10.0);
            let held = r.drop.map(|d| d.0).or(r.end).unwrap_or(f64::MAX);
            if t < held {
                let shaken = ss(0.0, 0.3, since) * ss(1.5, 1.25, since);
                up.turn = 0.75 * dmath::sin(TAU * since) * shaken;
                up.lift += 0.24 * dmath::sin(TAU * since).abs() * shaken;
                if r.fetch.is_some_and(|f| t >= f.2) {
                    up.lift += 0.09 * dmath::sin(PI * t / 0.09).abs();
                }
            }
            if let Some((td, _)) = r.drop {
                give += 0.26 * spring(t - td, 3.8, 7.0);
            }
        }
        if up.lift < 0.02 && give.abs() < 0.004 {
            return None;
        }
        let give = give.clamp(-0.3, 0.45);
        Some(up.squash(1.0 + 0.7 * give, 1.0 - give))
    }

    fn hands(&self, s: &Scene<'_>) -> Option<Hands> {
        let (_, r) = self.now(s.t)?;
        let base = Hands::stroll(s);
        let c = s.me_px();
        let club = Self::club(s, r).filter(|c| !c.1).map(|(head, _)| Mallet {
            grip: lerp_p(c, head, 14.0 / STICK),
            head,
            ..base.club.unwrap_or(Mallet {
                grip: c,
                head,
                w: THICK,
                r: HEAD,
                roll: 0.4,
                front: false,
            })
        });
        let hat: Option<Hat> = if Self::cap_out(r, s.t) { None } else { base.hat };
        Some(Hands {
            club,
            hat,
            slippers: !Self::stands(s),
            ..base
        })
    }

    fn paint(&self, _p: &PictureCtx, _k: usize, col: &mut [V3], _ic: &[V3], c: &CanvasCtx<'_>) {
        if let Some((_, r)) = self.now(c.t) {
            r.paint_lamp(col, c);
        }
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let mut out = Vec::new();
        let Some((i, r)) = self.now(s.t) else {
            return out;
        };
        let id = |l: u32| 100 * i as u32 + l;
        let foe = s.f.fs[1 - s.k].vis;
        let deep_foe = Self::foe_depth(s);
        out.push((f64::MAX, id(BELOW)));
        out.push((deep(s.cam(), run::rope_at(-0.1), 0.0) + 0.5, id(QUEUE)));
        let flies = r.coat_flies(s.t);
        if flies == Some(false) {
            out.push((deep(s.cam(), run::rope_at(-0.1), 0.0) + 0.4, id(COAT)));
        }
        if foe {
            out.push((deep_foe - 0.03, id(ON_FOE)));
        }
        if s.f.fs[s.k].vis && Self::stands(s) {
            out.push((Self::me_depth(s) - 0.015, id(FEET)));
        }
        for n in 0..r.jumps.len() {
            if let Some(q) = r.flying(s, n).and_then(|y| y.on) {
                out.push((deep(s.cam(), q, 0.3), id(SHORN + n as u32)));
            }
        }
        if let Some(w) = r.beast(s, deep_foe).filter(|w| w.depth > f64::MIN && !w.top) {
            out.push((w.depth, id(WOLF)));
        }
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        let Some(r) = self.runs.get(layer as usize / 100) else {
            return;
        };
        match layer % 100 {
            BELOW => {
                let w = r.beast(s, Self::foe_depth(s));
                r.draw_wolf_below(s, arr, w.as_ref());
                r.draw_wool(s, arr);
                r.draw_below(s, arr);
            }
            QUEUE => r.draw_queue(s, arr),
            COAT => r.draw_coat(s, arr),
            ON_FOE => {
                r.draw_dents(s, arr);
                r.draw_zs(s, arr);
            }
            WOLF => {
                if let Some(w) = r.beast(s, Self::foe_depth(s)) {
                    r.draw_beast(s, arr, &w);
                }
            }
            FEET => {
                let way = if s.foe_px().0 >= s.me_px().0 { 1.0 } else { -1.0 };
                for x in [-12.0, 12.0] {
                    foot_at(s, arr, (x + way, 0.0), way);
                }
            }
            n => r.draw_flying(s, arr, n.saturating_sub(SHORN) as usize),
        }
    }

    /// Whatever is in the air is over everything, in its own colours: the numbers, the ones that jump, the wolf as it hangs
    /// and leaps, its coat, the cap.
    fn after(&self, s: &Scene<'_>, arr: &mut Img<f32>, _drawn: &[DrawnBall]) {
        let Some((_, r)) = self.now(s.t) else {
            return;
        };
        for n in 0..r.jumps.len() {
            if r.flying(s, n).is_some_and(|y| y.on.is_none()) {
                r.draw_flying(s, arr, n);
            }
        }
        r.draw_mishaps(s, arr);
        r.draw_doubt(s, arr);
        if let Some(w) = r.beast(s, Self::foe_depth(s)).filter(|w| w.depth == f64::MIN) {
            r.draw_beast(s, arr, &w);
        }
        // (in front of the wool: a number pops on its hit, and that is where the fat sheep are)
        r.draw_count(s, arr);
        if r.coat_flies(s.t) == Some(true) {
            r.draw_coat(s, arr);
        }
        if let Some((c, k, left, th, true)) = self.cap_at(s, r) {
            cap(arr, c, k, left, th, 1.0);
        }
        r.draw_snap(s, arr);
    }

    fn tops(&self, t: f64) -> bool {
        self.now(t).is_some_and(|(_, r)| {
            let on = |a: f64, b: f64| (a..b).contains(&t);
            r.cap.is_some_and(|c| on(c.on, c.off)) || r.bite.is_some_and(|v| v.2 && on(v.0, r.gone))
        })
    }

    /// The cap on the enemy's head, the wolf with the enemy in its teeth, and the mallet that pats it.
    fn top(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some((_, r)) = self.now(s.t) else {
            return;
        };
        if s.f.fs[1 - s.k].vis
            && let Some((c, k, left, th, false)) = self.cap_at(s, r)
        {
            cap(arr, c, k, left, th, 1.0);
        }
        if let Some(w) = r.beast(s, Self::foe_depth(s)).filter(|w| w.top) {
            r.draw_beast(s, arr, &w);
        }
        if s.f.fs[s.k].vis {
            if let Some((head, true)) = Self::club(s, r) {
                let c = s.me_px();
                let d = dmath::hypot(head.0 - c.0, head.1 - c.1).max(1.0);
                // (from the edge of its ball on: it holds it, it is not stuck to its front)
                let grip = lerp_p(c, head, ((s.ball_r(s.me) + RING) / d).min(0.8));
                mallet(arr, grip, head, THICK, HEAD, 0.4);
            }
            r.draw_heart(s, arr);
        }
    }

    /// The K.O. breaks a run off as anything else does: everybody goes home.
    fn lasts(&self) -> f64 {
        1.6
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "vs_boing" => Some(0.12 + 0.05 * e.i(6).clamp(1, 4) as f64),
            "vs_bite" => Some(if e.i(5) == 1 { 0.9 } else { 0.5 }),
            "vs_shake" => Some(0.45),
            "vs_drop" => Some(0.3),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "vs_jump" => Some(0.22),
            "vs_bite" => Some(0.35),
            _ => None,
        }
    }
}
