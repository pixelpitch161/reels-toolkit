//! OLÉ! (`bf_sim::brain::baritone`) in the picture: the cape, the temper, the gallop, the crash, the roses on the floor.

use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::DrawnBall;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Pose, Poses, Scene};
use super::cape::{Cape, Other, Style};
use super::cloth::{Round, glove};
use super::draw::{P2, RIGHT, RING, W2, arc, polar, px, ss};
use super::finale::{self, Lost};
use super::floor::{self, Rose};
use super::temper::{Temper, stroke};
use super::wear::{Costume, Dress, lying_rose, small_rose};

/// `bh_call`: from when, when the feet are to be taken, how many beats, where he means to stand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Call {
    pub(super) t: f64,
    pub(super) lock: f64,
    pub(super) beats: i64,
    pub(super) at: W2,
}

/// `bh_lock`: the whole plan of a pass (see the design).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lock {
    pub(super) t: f64,
    pub(super) kind: i64,
    pub(super) from: W2,
    pub(super) b: W2,
    pub(super) c: W2,
    pub(super) me: W2,
    pub(super) a: W2,
    pub(super) e: W2,
    pub(super) post: bool,
    pub(super) turn: f64,
    pub(super) go: f64,
    pub(super) cloth: f64,
    pub(super) yank: f64,
    pub(super) crash: f64,
    /// 0 it lands, 1 he is out of reach, 2 the enemy is at him.
    pub(super) how: i64,
}

/// One pass, with what became of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pass {
    pub(super) rung: i64,
    pub(super) call: Option<Call>,
    pub(super) lock: Option<Lock>,
    /// When it was dropped or broken off.
    pub(super) off: Option<f64>,
    /// When the ropes were hit.
    pub(super) crash: Option<f64>,
}

impl Pass {
    /// When it begins.
    pub(super) fn from(&self) -> f64 {
        self.call.map_or_else(|| self.lock.map_or(0.0, |l| l.t), |c| c.t)
    }

    /// When the enemy's feet are taken, or were to be.
    pub(super) fn lock_t(&self) -> f64 {
        self.lock.map_or_else(|| self.call.map_or(0.0, |c| c.lock), |l| l.t)
    }

    /// When nothing of it is left.
    pub(super) fn to(&self, beat: f64) -> f64 {
        match (self.off, &self.lock) {
            (Some(t), _) => t + beat,
            (None, Some(l)) => l.crash + 3.0 * beat,
            (None, None) => self.lock_t() + beat,
        }
    }

    /// Whether he does it with one hand, the other on his hip.
    pub(super) fn one_hand(&self) -> bool {
        self.rung == 4
    }

    pub(super) fn style(&self) -> Style {
        match &self.lock {
            Some(l) if l.how == 2 => Style::None,
            _ => Style::of(self.rung),
        }
    }
}

/// What the picture keeps of it.
#[derive(Default)]
pub(super) struct Ole {
    k: usize,
    poses: Poses,
    pub(super) passes: Vec<Pass>,
    others: Vec<Other>,
    pub(super) cape: Cape,
    temper: Temper,
    roses: Vec<Rose>,
    /// When the crowd says it, and on which side of the picture.
    oles: Vec<(f64, f64)>,
    /// He is thrown: from when, from where, to where, till when.
    tosses: Vec<Toss>,
    /// His rose, when he lost.
    lost: Option<Lost>,
    /// When the floor is cleared of its roses (the ring's canvas is pulled off it).
    cleared: Option<f64>,
}

/// `bh_toss`: he flies.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Toss {
    t: f64,
    from: W2,
    to: W2,
    land: f64,
}

/// The layers after the cape's own three.
const PRINTS: u32 = 10;
const ROSES: u32 = 11;
const DUST: u32 = 12;
const FACE: u32 = 13;
const CRASH: u32 = 14;
const LOST: u32 = 15;
const FALLING: u32 = 16;
const HAND: u32 = 17;
const LAST: u32 = 18;

impl Act for Ole {
    fn read(&mut self, e: &Event) {
        self.poses.read(e);
        self.temper.read(e);
        let two = |i: usize| -> W2 { [e.f(i), e.f(i + 1)] };
        match e.kind.as_str() {
            "bh_call" => self.passes.push(Pass {
                rung: e.i(5),
                call: Some(Call {
                    t: e.t,
                    lock: e.f(3),
                    beats: e.i(4),
                    at: two(6),
                }),
                lock: None,
                off: None,
                crash: None,
            }),
            "bh_lock" => {
                let lock = Lock {
                    t: e.t,
                    kind: e.i(4),
                    from: two(5),
                    b: two(7),
                    c: two(9),
                    me: two(11),
                    a: two(13),
                    e: two(15),
                    post: e.i(17) == 1,
                    turn: e.f(18),
                    go: e.f(19),
                    cloth: e.f(20),
                    yank: e.f(21),
                    crash: e.f(22),
                    how: e.i(23),
                };
                match self.passes.last_mut() {
                    Some(q) if q.lock.is_none() && q.off.is_none() && e.t < q.lock_t() + 0.3 => {
                        q.lock = Some(lock);
                        q.rung = e.i(3);
                    }
                    _ => self.passes.push(Pass {
                        rung: e.i(3),
                        call: None,
                        lock: Some(lock),
                        off: None,
                        crash: None,
                    }),
                }
            }
            "bh_drop" | "bh_off" => {
                if let Some(q) = self.passes.last_mut().filter(|q| q.off.is_none() && q.crash.is_none()) {
                    q.off = Some(e.t);
                }
            }
            "bh_crash" => {
                if let Some(q) = self.passes.last_mut() {
                    q.crash = Some(e.t);
                }
            }
            "bh_ole" => {
                let side = self
                    .passes
                    .iter()
                    .rev()
                    .find_map(|q| q.crash.and(q.lock))
                    .map_or(1.0, |l| {
                        if l.e[0] * RIGHT[0] + l.e[1] * RIGHT[1] >= 0.0 {
                            1.0
                        } else {
                            -1.0
                        }
                    });
                self.oles.push((e.t, side));
            }
            "bh_rose" => self.roses.push(Rose {
                t: e.t,
                n: e.i(3),
                at: two(4),
            }),
            "bh_whirl" => self.others.push(Other::Whirl(e.t)),
            "bh_toss" => {
                self.others.push(Other::Lost(e.t, e.f(7) + 0.25));
                self.tosses.push(Toss {
                    t: e.t,
                    from: two(3),
                    to: two(5),
                    land: e.f(7),
                });
            }
            "bhp_start" => {
                // (hung over the fence until he whisks it off: `bhp_whisk` says when)
                self.others
                    .push(Other::Fence(e.t, f64::MAX, two(8), [-e.f(11), e.f(10)]));
            }
            "bhp_whisk" | "bhp_off" | "bhp_end" => {
                if let Some(Other::Fence(_, to, ..)) =
                    self.others.iter_mut().rev().find(|o| matches!(o, Other::Fence(..)))
                {
                    *to = to.min(e.t);
                }
            }
            "bhr_rag" => self.others.push(Other::Rag(e.t, f64::MAX)),
            "bhr_yank" => self.cleared = Some(e.t),
            // (the canvas comes down over it)
            "bhr_down" => self.cape.under.push((e.t, f64::MAX)),
            "bhr_end" | "bhr_off" => {
                if let Some((_, to)) = self.cape.under.last_mut() {
                    *to = to.min(e.t);
                }
                if let Some(Other::Rag(_, to)) = self.others.iter_mut().rev().find(|o| matches!(o, Other::Rag(..))) {
                    *to = to.min(e.t);
                }
            }
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        self.k = k;
        self.temper.finish(p, k, &self.poses, &self.passes);
        self.cape.finish(p, k, &self.poses, &self.passes, &self.others);
        self.roses.extend(finale::roses(p, k));
        self.lost = Lost::of(p, k);
    }

    fn lasts(&self) -> f64 {
        1e4
    }

    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        if pose.mode > 5 {
            return None;
        }
        let beat = p.show.grid.beat;
        if !own {
            return Some(self.temper.ball(t, beat, pose, self.pass(t, beat)));
        }
        let mut b = Ball::up(pose.me_z);
        if let Some(f) = self.tosses.iter().rev().find(|f| t >= f.t) {
            let u = (t - f.t) / (f.land - f.t).max(1e-6);
            if u < 1.0 {
                let right = (f.to[0] - f.from[0]) * RIGHT[0] + (f.to[1] - f.from[1]) * RIGHT[1];
                b.turn = if right >= 0.0 { 1.0 } else { -1.0 } * bf_core::dmath::TAU * 2.0 * u;
            } else {
                let k = 0.20 * super::draw::spring(t - f.land, 4.0, 9.0);
                b = b.squash(1.0 + k, 1.0 - k);
            }
        }
        if let Some(l) = self.pass(t, beat).and_then(|q| q.lock).filter(|l| l.how == 0) {
            // he pulls himself up for it, and settles
            let k = 0.07 * super::draw::spring(t - l.yank, 2.4, 6.0);
            b = b.squash(1.0 - k, 1.0 + k);
        }
        Some(b)
    }

    fn dress(&self, s: &Scene<'_>) -> Option<Dress> {
        if s.pose.mode > 5 {
            return None;
        }
        let v = s.was(s.k, s.t + 0.04);
        let w = s.was(s.k, s.t - 0.04);
        let go = (v[0] - w[0]) * RIGHT[0] + (v[1] - w[1]) * RIGHT[1];
        Some(Dress {
            rose: !self.roseless(s.t) && self.lost.as_ref().is_none_or(|l| !l.gone(s.t)),
            sway: (-go * 14.0).clamp(-4.0, 4.0),
            ..Dress::default()
        })
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let mut out = vec![(f64::MAX, PRINTS), (f64::MAX, ROSES)];
        let rounds = self.rounds(s);
        if let Some(now) = self.cape.at(s.t).filter(|n| !n.outside) {
            let shape = now.shape(s.cam(), 0);
            for slot in 0..=rounds.len() {
                if shape.has(slot, &rounds) {
                    // behind the ball in front of it, before the one behind it; with nobody there, where the cloth itself is
                    let z = match (
                        slot.checked_sub(1).map(|i| rounds[i].painted),
                        rounds.get(slot).map(|b| b.painted),
                    ) {
                        (Some(far), Some(near)) if far - near < 0.08 => (far + near) / 2.0,
                        (Some(far), _) => far - 0.03,
                        (None, Some(near)) => near + 0.03,
                        (None, None) => s.cam().depth(&[[0.0, 0.5, 0.0]])[0],
                    };
                    out.push((z, slot as u32));
                }
            }
        }
        if s.t < s.p.t_ko && self.pass(s.t, s.beat).is_some() {
            let foe = super::Form2::depth(s.cam(), &s.f.fs[1 - s.k]);
            out.push((foe + 0.05, DUST));
            out.push((foe - 0.05, FACE));
            out.push((foe - 0.06, CRASH));
            out.push((super::Form2::depth(s.cam(), &s.f.fs[s.k]) - 0.022, HAND));
        }
        if let Some(l) = self.lost.as_ref().filter(|l| l.gone(s.t)) {
            // (over the cape that lies there: just behind the ball it is behind, or just in front of it)
            let z = rounds.iter().rev().fold(l.depth(s), |z, b| {
                if l.depth(s) > b.z {
                    b.painted + 0.02
                } else {
                    z.min(b.painted - 0.04)
                }
            });
            out.push((z, LAST));
        }
        out.push((f64::MIN, LOST));
        out.push((f64::MIN, FALLING));
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        let q = self.pass(s.t, s.beat);
        // (since when the canvas has been there: what lay on the one that was pulled away is gone with it)
        let since = self.cleared.filter(|t| s.t >= *t).unwrap_or(0.0);
        match layer {
            PRINTS => {
                let i = self.passes.partition_point(|q| q.from() < since);
                self.temper.prints(s, &self.passes[i..], arr);
            }
            ROSES => {
                let i = self.roses.partition_point(|r| r.t < since);
                floor::lying(s, &self.roses[i..], arr);
                for f in self.tosses.iter().filter(|f| f.t >= since) {
                    // his own, from the moment it is down until he has a new one
                    if s.t >= f.t + LOST_FALL && self.roseless(s.t) {
                        let c = px(s.cam(), Self::lost_to(f), 0.0);
                        lying_rose(arr, (c.0, c.1 - 3.0), 1.0, 1.0);
                    }
                }
            }
            DUST => {
                if let Some(q) = q {
                    self.temper.dust(s, q, arr);
                }
            }
            FACE => {
                if let Some(q) = q {
                    self.temper.raspberry(s, q, arr);
                }
            }
            CRASH => {
                if let Some(q) = q {
                    floor::crash(s, q, s.pose.bell, arr);
                }
            }
            LAST => {
                if let Some(l) = &self.lost {
                    l.draw(s, arr);
                }
            }
            LOST => {
                for f in &self.tosses {
                    let u = (s.t - f.t) / LOST_FALL;
                    if (0.0..1.0).contains(&u) {
                        let (a, b) = (px(s.cam(), f.from, 1.4), px(s.cam(), Self::lost_to(f), 0.0));
                        small_rose(arr, arc(a, b, 46.0, u), 1.0, (u * 10.0) as i64 % 2 == 0);
                    }
                }
            }
            HAND => {
                if let Some(q) = q {
                    self.hands(s, q, arr);
                }
            }
            FALLING => floor::falling(s, &self.roses, arr),
            0..=2 => {
                let rounds = self.rounds(s);
                if let Some(now) = self.cape.at(s.t) {
                    now.shape(s.cam(), self.worn(s))
                        .draw(arr, layer as usize, &rounds, s.p.dark_floor());
                    let one = q.is_some_and(|q| q.one_hand() && q.lock.is_none_or(|l| s.t < l.cloth));
                    now.gloves(arr, s.cam(), layer as usize, &rounds, one);
                }
            }
            _ => {}
        }
    }

    fn over(&self, s: &Scene<'_>) -> Option<f64> {
        let near = self.rounds(s).iter().map(|b| b.painted).fold(f64::MAX, f64::min);
        (near < 1e6 && self.cape.at(s.t)?.outside).then_some(near - 0.08)
    }

    fn draw_over(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        if let Some(now) = self.cape.at(s.t) {
            now.shape(s.cam(), self.worn(s)).draw(arr, 0, &[], s.p.dark_floor());
            now.gloves(arr, s.cam(), 0, &[], false);
        }
    }

    fn flush(&self, p: &PictureCtx, t: f64) -> f64 {
        let beat = p.show.grid.beat;
        self.pass(t, beat).map_or(0.0, |q| super::temper::rage(q, t, beat))
    }

    fn away(&self, p: &PictureCtx, t: f64) -> f64 {
        let beat = p.show.grid.beat;
        let i = self.passes.partition_point(|q| q.from() <= t);
        let Some(q) = i.checked_sub(1).and_then(|i| self.passes.get(i)) else {
            return 0.0;
        };
        if q.off.is_some_and(|o| t >= o) {
            return 0.0;
        }
        let end = q.lock.map_or(f64::MAX, |l| l.crash + beat);
        let turned = |from: f64, to: f64| ss(from, from + 0.4 * beat, t) * (1.0 - ss(to, to + 0.4 * beat, t));
        match q.rung {
            // round with the fan
            3 => 360.0 * ss(q.from(), q.lock_t(), t),
            // looks at the crowd while it goes wrong behind him
            5 => q.lock.map_or(0.0, |l| 78.0 * turned(l.yank, end)),
            // does not look at all
            6 => 78.0 * turned(q.from(), end),
            // his back turned, over two passes
            7 => 180.0 * ss(q.from(), q.from() + 0.4 * beat, t),
            8 => 180.0 * (1.0 - ss(end, end + 0.4 * beat, t)),
            _ => 0.0,
        }
    }

    fn shadows(&self, s: &Scene<'_>) -> Vec<[V3; 4]> {
        self.cape.at(s.t).map_or_else(Vec::new, |n| n.casts())
    }

    fn after(&self, s: &Scene<'_>, arr: &mut Img<f32>, _drawn: &[DrawnBall]) {
        if s.t >= s.p.t_ko {
            return;
        }
        if let Some(&(t, side)) = self.oles.iter().rev().find(|o| s.t >= o.0) {
            floor::word(s, t, side, arr);
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bh_crash" => Some(if e.i(7) == 1 { 1.5 } else { 1.0 }),
            "bh_yank" => Some(0.3),
            "bh_land" => Some(0.7),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        (e.kind == "bh_crash").then_some(0.8)
    }

    fn rope_give(&self, p: &PictureCtx, s: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
        if let Some(q) = self.pass(t, p.show.grid.beat) {
            floor::rope_give(q, s, y, t, u, disp);
        }
    }
}

/// How long his rose flies when he is thrown.
const LOST_FALL: f64 = 0.6;

impl Ole {
    /// The pass that is on at `t`: the last one that has begun, until its end.
    fn pass(&self, t: f64, beat: f64) -> Option<&Pass> {
        let i = self.passes.partition_point(|q| q.from() <= t).checked_sub(1)?;
        self.passes.get(i).filter(|q| t < q.to(beat))
    }

    /// Whether his rose is lying about somewhere at `t`: from the toss until his next clean pass.
    fn roseless(&self, t: f64) -> bool {
        self.tosses.iter().rev().find(|f| t >= f.t).is_some_and(|f| {
            !self
                .passes
                .iter()
                .any(|q| q.crash.is_some_and(|c| c > f.land && c + 0.4 <= t))
        })
    }

    /// Where his rose falls when he is thrown.
    fn lost_to(f: &Toss) -> W2 {
        let d = [f.to[0] - f.from[0], f.to[1] - f.from[1]];
        [
            (f.from[0] - 0.55 * d[1]).clamp(-2.5, 2.5),
            (f.from[1] + 0.55 * d[0]).clamp(-2.5, 2.5),
        ]
    }

    /// How worn the cape is: his own health.
    fn worn(&self, s: &Scene<'_>) -> u32 {
        let hp = s.p.hp_at(self.k, s.t);
        if hp < 35.0 { 2 } else { u32::from(hp < 60.0) }
    }

    /// What he does with a hand that has nothing to do: it is on his hip, or both of them applaud.
    fn hands(&self, s: &Scene<'_>, q: &Pass, arr: &mut Img<f32>) {
        let (c, r) = (s.me_px(), s.ball_r(s.me));
        // (the hip away from the cape)
        let cape = self
            .cape
            .at(s.t)
            .map_or(0.0, |n| n.hands[0][0] - super::cloth::from_ring(s.me).0);
        let side = if cape > 0.0 { -1.0 } else { 1.0 };
        let Some(l) = q.lock else {
            if q.one_hand() {
                Self::hip(arr, c, r, side * ss(q.from(), q.from() + 0.2, s.t));
            }
            return;
        };
        if q.off.is_some_and(|o| s.t >= o) {
            return;
        }
        if q.one_hand() && s.t < l.cloth {
            Self::hip(arr, c, r, side);
        }
        // from the ropes on, four claps to a beat
        let u = (s.t - l.crash) / s.beat;
        if q.rung == 11 && (0.0..1.15).contains(&u) {
            let v = (u * 4.0).fract();
            let gap = 2.5 + 9.0 * bf_core::dmath::sin(bf_core::dmath::PI * v);
            let at = (c.0, c.1 + 0.30 * r - 3.0);
            glove(arr, (at.0 - gap, at.1 + 1.0));
            glove(arr, (at.0 + gap, at.1 - 1.0));
            if v < 0.3 {
                for a in [-2.35, -1.57, -0.79] {
                    stroke(arr, polar(at, a, 9.0 + 12.0 * v), a, 4.0, super::draw::WHITE);
                }
            }
        }
    }

    /// The other hand on his hip.
    fn hip(arr: &mut Img<f32>, c: P2, r: f64, up: f64) {
        if up.abs() > 0.3 {
            glove(arr, (c.0 + (r + 6.0) * up, c.1 + 0.42 * r));
        }
    }

    /// What the enemy wears between the moves and during a pass.
    pub(super) fn wears(&self, s: &Scene<'_>) -> Costume {
        let cape = |t: f64| {
            self.cape.at(t).map(|n| {
                let (a, b) = (n.hands[0], n.hands[1]);
                super::cloth::to_ring(((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0))
            })
        };
        let mut c = self.temper.costume(s, self.pass(s.t, s.beat), cape);
        // (from the bell on)
        c.a = ss(-0.01, 0.0, s.t - s.p.show.grid.t_fight);
        c
    }

    /// The balls the cape hangs round, far to near.
    fn rounds(&self, s: &Scene<'_>) -> Vec<Round> {
        let mut out: Vec<Round> = [(s.k, s.me, s.me_z), (1 - s.k, s.foe, s.foe_z)]
            .into_iter()
            .filter(|b| s.f.fs[b.0].vis)
            .map(|(kk, at, z)| {
                let st = &s.f.fs[kk];
                Round {
                    c: px(s.cam(), at, R + z),
                    r: s.ball_r(at) * st.scale + RING + 1.0,
                    z: super::Form2::depth(s.cam(), st) + st.air_bias,
                    painted: super::Form2::depth(s.cam(), st),
                }
            })
            .collect();
        out.sort_by(|a, b| b.painted.total_cmp(&a.painted));
        out
    }
}
