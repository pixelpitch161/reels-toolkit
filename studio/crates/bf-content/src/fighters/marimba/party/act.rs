//! What one turn of the party tells the picture: an [`Act`]. The look ([`super::Party`]) hands each its events once, then
//! asks for every frame how the balls lie, who holds the mallet, and what stands in front of what.
//!
//! Where everybody is comes from the fight: `mb_pose`, 30 times a second ([`Poses`]). Whoever draws a new turn implements
//! [`Act`] in a file of its own and adds it to [`super::Party`]'s list; everything has a default that changes nothing.

use bf_core::event::Event;
use bf_core::py::wrap_pi;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::can::{Paper, Seen};
use super::dad::DadPose;
use super::gear::Held;
use super::kit::{P2, W2, deep, lerp, lerp2, ppu, px};

/// What a turn is, in `mb_pose`.
pub(super) const IDLE: i64 = 0;
pub(super) const NO_PEEKING: i64 = 1;
pub(super) const YOUR_TURN: i64 = 2;
pub(super) const GRANDMAS_TURN: i64 = 3;
pub(super) const EVERYBODYS_TURN: i64 = 4;

/// Who has the mallet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Holder {
    #[default]
    Marimba,
    Enemy,
    Grandma,
    /// It is in the air.
    Nobody,
    /// The Marimba, and the head is stuck in the canvas.
    Stuck,
    Post,
}

/// What the Marimba has on its eyes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Eyes {
    #[default]
    Blind,
    /// The bandana is off: away with the enemy.
    Bare,
    /// It is pushed up to a headband.
    Headband,
}

/// What is done to the enemy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Foe {
    #[default]
    Free,
    Flies,
    /// Blindfolded: it is spun round, it staggers about, it winds up or swings the mallet itself.
    Spun,
    Staggers,
    Swings,
    Hangs,
    RoundTheBeam,
    Buried,
    Flat,
    /// Squashed from above.
    Pancake,
    /// It slides on a sweet.
    Slides,
}

impl Foe {
    fn of(i: i64) -> Foe {
        match i {
            1 => Foe::Flies,
            2 => Foe::Spun,
            3 => Foe::Staggers,
            4 => Foe::Swings,
            5 => Foe::Hangs,
            6 => Foe::RoundTheBeam,
            7 => Foe::Buried,
            8 => Foe::Flat,
            9 => Foe::Pancake,
            10 => Foe::Slides,
            _ => Foe::Free,
        }
    }

    /// Whether the enemy has the bandana over its eyes.
    pub(super) fn blind(self) -> bool {
        matches!(self, Foe::Spun | Foe::Staggers | Foe::Swings)
    }
}

/// What the engine says at one moment (`mb_pose`; places and heights in ring units).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Pose {
    pub(super) t: f64,
    /// Whose turn it is: [`IDLE`] and the rest.
    pub(super) mode: i64,
    /// The middle of the mallet's head: where, and how high.
    pub(super) head: W2,
    pub(super) head_z: f64,
    pub(super) holder: Holder,
    /// The head's size, 0 to 2.
    pub(super) size: i64,
    /// Where the Marimba looks (ring frame, radians).
    pub(super) look: f64,
    pub(super) eyes: Eyes,
    pub(super) me_z: f64,
    pub(super) foe_z: f64,
    pub(super) foe: Foe,
    /// How many cones the enemy has.
    pub(super) cones: usize,
    pub(super) dad: DadPose,
}

/// All of them, in order.
#[derive(Clone, Debug, Default)]
pub(super) struct Poses(Vec<Pose>);

impl Poses {
    pub(super) fn read(&mut self, e: &Event) {
        if e.kind != "mb_pose" {
            return;
        }
        self.0.push(Pose {
            t: e.t,
            mode: e.i(3),
            head: [e.f(4), e.f(5)],
            head_z: e.f(6),
            holder: match e.i(7) {
                1 => Holder::Enemy,
                2 => Holder::Grandma,
                3 => Holder::Nobody,
                4 => Holder::Stuck,
                5 => Holder::Post,
                _ => Holder::Marimba,
            },
            size: e.i(8),
            look: e.f(9),
            eyes: match e.i(10) {
                1 => Eyes::Bare,
                2 => Eyes::Headband,
                _ => Eyes::Blind,
            },
            me_z: e.f(11),
            foe_z: e.f(12),
            foe: Foe::of(e.i(13)),
            cones: e.i(14).clamp(0, 5) as usize,
            dad: DadPose {
                at: [e.f(15), e.f(16)],
                state: e.i(17),
                gone: e.i(18) == 1,
            },
        });
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn all(&self) -> &[Pose] {
        &self.0
    }

    /// The pose at `t`: the numbers glide from one to the next, who does what is the last one's.
    pub(super) fn at(&self, t: f64) -> Pose {
        let i = self.0.partition_point(|p| p.t <= t + 1e-9);
        let Some(a) = i.checked_sub(1).and_then(|i| self.0.get(i)).copied() else {
            return self.0.first().copied().unwrap_or_default();
        };
        let Some(b) = self.0.get(i).copied().filter(|b| b.t - a.t < 0.08) else {
            return a;
        };
        let u = ((t - a.t) / (b.t - a.t).max(1e-6)).clamp(0.0, 1.0);
        Pose {
            t,
            head: lerp2(a.head, b.head, u),
            head_z: lerp(a.head_z, b.head_z, u),
            look: a.look + wrap_pi(b.look - a.look) * u,
            me_z: lerp(a.me_z, b.me_z, u),
            foe_z: lerp(a.foe_z, b.foe_z, u),
            dad: DadPose {
                at: lerp2(a.dad.at, b.dad.at, u),
                ..a.dad
            },
            ..a
        }
    }

    /// The stretches of time in which the enemy is in one of the states `which`: from, to.
    pub(super) fn spells(&self, which: impl Fn(Foe) -> bool) -> Vec<(f64, f64)> {
        let mut out: Vec<(f64, f64)> = Vec::new();
        let mut was = false;
        for p in &self.0 {
            let on = which(p.foe);
            match (was, on) {
                (false, true) => out.push((p.t, p.t)),
                (true, _) => {
                    if let Some(l) = out.last_mut() {
                        l.1 = p.t;
                    }
                }
                _ => {}
            }
            was = on;
        }
        out
    }
}

/// How a turn draws a ball: beyond where the fight has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ball {
    /// Where it is instead (ring frame), if not where the fight has it.
    pub(super) at: Option<W2>,
    /// How high (ring units); how wide and how tall it is squashed; how far it has turned over (radians).
    pub(super) lift: f64,
    pub(super) sx: f64,
    pub(super) sy: f64,
    pub(super) turn: f64,
    /// How much nearer than it is it is painted (over what it flies past).
    pub(super) near: f64,
    /// Its size (under 0.95 its health ring is not drawn).
    pub(super) scale: f64,
    pub(super) hidden: bool,
}

impl Ball {
    /// A round ball, `lift` high.
    pub(super) fn up(lift: f64) -> Ball {
        Ball {
            at: None,
            lift,
            sx: 1.0,
            sy: 1.0,
            turn: 0.0,
            near: if lift > 0.02 { 0.6 } else { 0.0 },
            scale: 1.0,
            hidden: false,
        }
    }

    /// Pressed by `k`: 0.3 is a third wider and a quarter lower, -0.3 the other way.
    pub(super) fn press(self, k: f64) -> Ball {
        let k = k.clamp(-0.45, 1.0);
        Ball {
            sx: self.sx * (1.0 + k),
            sy: self.sy / (1.0 + k),
            ..self
        }
    }
}

/// One frame, as a turn sees it.
pub(super) struct Scene<'a> {
    pub(super) p: &'a PictureCtx,
    pub(super) f: &'a FrameCtx<'a>,
    /// The Marimba's side; the enemy's is `1 - k`.
    pub(super) k: usize,
    /// The clock of the effects: it stands still while the picture is frozen on the K.O.
    pub(super) t: f64,
    pub(super) beat: f64,
    /// Both on the floor (ring frame), and how high they are drawn.
    pub(super) me: W2,
    pub(super) foe: W2,
    #[allow(dead_code)] // for the turns to come
    pub(super) me_z: f64,
    #[allow(dead_code)]
    pub(super) foe_z: f64,
    pub(super) pose: Pose,
    pub(super) poses: &'a Poses,
}

impl<'a> Scene<'a> {
    pub(super) fn cam(&self) -> &'a Cam {
        self.f.cam
    }

    /// A place in the ring on the picture.
    pub(super) fn px(&self, q: W2, h: f64) -> P2 {
        px(self.cam(), q, h)
    }

    /// The middle of ball `kk` on the picture as it is drawn, squashed or not, and its radius.
    pub(super) fn ball(&self, kk: usize) -> (P2, f64) {
        let st = &self.f.fs[kk];
        let scale = if kk == self.k && self.folded() { 0.7 } else { st.scale };
        let r = R * ppu(self.cam(), st.p, R + st.lift) * scale;
        let c = px(self.cam(), st.p, R + st.lift);
        ((c.0, c.1 + r * (1.0 - st.sy.unwrap_or(1.0))), r)
    }

    /// How ball `kk` is squashed.
    pub(super) fn press(&self, kk: usize) -> P2 {
        let st = &self.f.fs[kk];
        (st.sx.unwrap_or(1.0), st.sy.unwrap_or(1.0))
    }

    /// How deep ball `kk` lies, as the painter sorts.
    pub(super) fn depth(&self, kk: usize) -> f64 {
        let st = &self.f.fs[kk];
        deep(self.cam(), st.p, R + st.lift) - st.air_bias
    }

    /// Whether ball `kk` is to be seen.
    pub(super) fn seen(&self, kk: usize) -> bool {
        self.f.fs[kk].vis && self.f.fs[kk].scale > 0.06
    }

    /// Whether the Marimba's own ball is folded up by the second form's ACCORDION, which draws all of it itself then: there is
    /// no bandana to be seen, but the mallet still sticks out of the folds.
    pub(super) fn folded(&self) -> bool {
        self.f.in_fight && self.f.fs[self.k].vis && self.f.fs[self.k].scale < 0.05
    }

    /// Where the recording has fighter `kk` at another time.
    pub(super) fn was(&self, kk: usize, t: f64) -> W2 {
        was(self.p, kk, t)
    }

    /// How fast ball `kk` goes across the picture (pixels a second), over the last tenth of a second.
    pub(super) fn speed(&self, kk: usize) -> P2 {
        if self.f.t < self.p.show.grid.t_fight || self.f.t >= self.p.t_hs {
            return (0.0, 0.0);
        }
        let (a, b) = (self.was(kk, self.t - 0.1), self.was(kk, self.t));
        let (a, b) = (px(self.cam(), a, R), px(self.cam(), b, R));
        ((b.0 - a.0) * 10.0, (b.1 - a.1) * 10.0)
    }

    /// The way `th` in the ring as an angle on the picture seen straight from above: what a head that looks there shows us.
    pub(super) fn facing(&self, th: f64) -> f64 {
        facing(th)
    }
}

/// [`Scene::facing`]: 0 to the right, 90 degrees at us.
pub(super) fn facing(th: f64) -> f64 {
    // (the ring stands on its corner: the way (1, 1) is the near one)
    wrap_pi(th + std::f64::consts::FRAC_PI_4)
}

/// Where the recording has fighter `kk` at `t`.
pub(super) fn was(p: &PictureCtx, kk: usize, t: f64) -> W2 {
    p.run.p(p.sim_i(t.clamp(p.show.grid.t_fight, p.t_ko)), kk)
}

/// What is always there, and what a turn may want to draw itself for a while.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Thing {
    Mallet,
    Bandana,
    Eyes,
    Cones,
    Sweets,
    Dad,
    LittleStar,
}

/// One of its turns.
#[allow(unused_variables)] // most turns need a few of these
pub(super) trait Act: Send + Sync {
    /// One of the Marimba's own events, in order (setup).
    fn read(&mut self, e: &Event);

    /// After the last one.
    fn finish(&mut self, p: &PictureCtx, k: usize, poses: &Poses) {}

    /// How it draws a ball at `t` (`own`: the Marimba's; else the enemy's), if it has it; `q` is how it would be drawn.
    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose, q: Ball) -> Option<Ball> {
        None
    }

    /// Who holds the mallet and how, if this turn holds it its own way: `q` is how it would be held; `Some(None)`: nobody
    /// sees one.
    fn mallet(&self, s: &Scene<'_>, q: Held) -> Option<Option<Held>> {
        None
    }

    /// Whether it draws `what` itself now (or wants it away): then the party does not.
    fn takes(&self, s: &Scene<'_>, what: Thing) -> bool {
        false
    }

    /// Which eyes the Marimba makes when the bandana is not over them: the name in `sprites.txt` without `eyes_`.
    fn eyes(&self, s: &Scene<'_>) -> Option<&'static str> {
        None
    }

    /// Which way ball `kk` with the bandana on looks (on the picture), if this turn knows better.
    fn face(&self, s: &Scene<'_>, kk: usize) -> Option<f64> {
        None
    }

    /// Straight on the floor: `col` the lit floor as it is, `ic` the light on it.
    fn paint(&self, p: &PictureCtx, k: usize, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {}

    /// Drawn on the floor, under everything that stands on it and under the upper ropes: rings, shadows, tracks, dust.
    fn floor(&self, s: &Scene<'_>, on: &mut dyn Paper) {}

    /// What it draws in the ring: how deep each lies (`f64::MAX`: behind everything in the ring, but before the upper
    /// ropes; `f64::MIN`: over everything) and its own number for it.
    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        Vec::new()
    }

    /// Draws one of them.
    fn draw(&self, s: &Scene<'_>, layer: u32, fr: &mut Frame) {}

    /// What of it stands in front of the balls' health rings: the same pixels once more, with `on.z` as deep as each lies.
    fn front(&self, s: &Scene<'_>, on: &mut Seen<'_>) {}

    /// Over the finished picture (after the low-health light has dimmed it).
    fn after(&self, s: &Scene<'_>, arr: &mut Img<f32>, drawn: &[DrawnBall]) {}

    /// Whether it draws anything over the balls' health rings at `t` ([`Act::top`]).
    fn tops(&self, t: f64) -> bool {
        false
    }

    /// Over the health rings and the hits' numbers too, only under the number in the ball.
    fn top(&self, s: &Scene<'_>, on: &mut dyn Paper) {}

    /// How many seconds it goes on after the K.O.'s freeze (0: it is gone at once).
    fn lasts(&self) -> f64 {
        0.0
    }

    /// Whether ball `own`'s number is not to be read now.
    fn hides_hp(&self, t: f64, own: bool) -> bool {
        false
    }

    /// The camera's shake and the ropes' for one of its events.
    fn shake(&self, e: &Event) -> Option<f64> {
        None
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        None
    }

    /// More jolts of the camera that one of its events brings, each at its own time: when, and how hard.
    fn shakes(&self, e: &Event) -> Vec<(f64, f64)> {
        Vec::new()
    }

    /// How far side `s`'s rope at the height `y` gives at `t`, outward (ring units), at `u` along it (0 to 1).
    fn give(&self, s: usize, y: f64, t: f64, u: f64) -> f64 {
        0.0
    }
}

#[cfg(test)]
pub(super) mod tests {
    use bf_core::event::Value;

    use super::*;

    /// An event of side 0 with these numbers; what is whole is an integer where the engine writes one.
    pub(in super::super) fn event(t: f64, kind: &str, fields: &[Value]) -> Event {
        let mut all = vec![Value::Int(0)];
        all.extend_from_slice(fields);
        Event {
            t,
            kind: kind.into(),
            fields: all,
        }
    }

    pub(in super::super) fn pose(t: f64, head: [f64; 3], foe: i64, cones: i64) -> Event {
        use Value::{Float as F, Int as I};
        event(
            t,
            "mb_pose",
            &[
                I(1),
                F(head[0]),
                F(head[1]),
                F(head[2]),
                I(0),
                I(0),
                F(3.0),
                I(0),
                F(0.0),
                F(0.5),
                I(foe),
                I(cones),
                F(-3.4),
                F(0.0),
                I(2),
                I(0),
            ],
        )
    }

    #[test]
    fn a_pose_glides_and_a_spell_has_two_ends() {
        let mut p = Poses::default();
        p.read(&pose(1.0, [0.0, 0.0, 1.0], 0, 0));
        p.read(&pose(1.0 + 1.0 / 30.0, [1.0, 2.0, 2.0], 1, 1));
        p.read(&pose(1.0 + 2.0 / 30.0, [1.0, 2.0, 2.0], 1, 1));
        p.read(&pose(1.0 + 3.0 / 30.0, [1.0, 2.0, 2.0], 0, 1));
        let q = p.at(1.0 + 0.5 / 30.0);
        assert!((q.head[1] - 1.0).abs() < 1e-9 && (q.head_z - 1.5).abs() < 1e-9);
        assert_eq!((q.cones, q.foe), (0, Foe::Free));
        assert_eq!(p.at(0.2).cones, 0);
        assert_eq!(p.at(9.0).cones, 1);
        let s = p.spells(|f| f == Foe::Flies);
        assert_eq!(s.len(), 1);
        assert!((s[0].1 - s[0].0 - 2.0 / 30.0).abs() < 1e-9);
        assert_eq!(Poses::default().at(3.0), Pose::default());
    }

    #[test]
    fn a_ball_that_is_pressed_keeps_its_size() {
        let b = Ball::up(0.0).press(0.3).press(-0.1);
        assert!((b.sx * b.sy - 1.0).abs() < 1e-9 && b.sx > 1.0);
    }
}
