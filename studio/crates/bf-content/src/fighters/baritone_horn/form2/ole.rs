//! OLÉ! (`bf_sim::brain::baritone`) in the picture: the cape, the temper, the gallop, the crash, the roses on the floor.

use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Poses, Scene};
use super::cape::{Cape, Other, Style};
use super::cloth::Round;
use super::draw::{RING, W2, px};
use super::wear::Costume;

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
}

impl Act for Ole {
    fn read(&mut self, e: &Event) {
        self.poses.read(e);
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
            "bh_whirl" => self.others.push(Other::Whirl(e.t)),
            "bh_toss" => self.others.push(Other::Lost(e.t, e.f(7))),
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
            "bhr_end" | "bhr_off" => {
                if let Some(Other::Rag(_, to)) = self.others.iter_mut().rev().find(|o| matches!(o, Other::Rag(..))) {
                    *to = to.min(e.t);
                }
            }
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        self.k = k;
        self.cape.finish(p, k, &self.poses, &self.passes, &self.others);
    }

    fn lasts(&self) -> f64 {
        1e4
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let mut out = Vec::new();
        let rounds = self.rounds(s);
        if let Some(now) = self.cape.at(s.t) {
            let shape = now.shape(s.cam(), 0);
            for slot in 0..=rounds.len() {
                if shape.has(slot, &rounds) {
                    // behind the ball in front of it, before the one behind it; with nobody there, where the cloth itself is
                    let z = match (slot.checked_sub(1).map(|i| rounds[i].z), rounds.get(slot).map(|b| b.z)) {
                        (Some(far), Some(near)) if far - near < 0.08 => (far + near) / 2.0,
                        (Some(far), _) => far - 0.03,
                        (None, Some(near)) => near + 0.03,
                        (None, None) => s.cam().depth(&[[0.0, 0.5, 0.0]])[0],
                    };
                    out.push((z, slot as u32));
                }
            }
        }
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        let rounds = self.rounds(s);
        if let Some(now) = self.cape.at(s.t) {
            let hp = s.p.hp_at(self.k, s.t);
            let worn = if hp < 35.0 { 2 } else { u32::from(hp < 60.0) };
            now.shape(s.cam(), worn)
                .draw(arr, layer as usize, &rounds, s.p.dark_floor());
            now.gloves(arr, s.cam(), layer as usize, &rounds);
        }
    }

    fn shadows(&self, s: &Scene<'_>) -> Vec<[V3; 4]> {
        self.cape.at(s.t).map_or_else(Vec::new, |n| n.casts())
    }
}

impl Ole {
    /// What the enemy wears between the moves and during a pass.
    pub(super) fn wears(&self, s: &Scene<'_>) -> Costume {
        Costume {
            bell: s.pose.bell,
            ..Costume::default()
        }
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
                    z: super::Form2::depth(s.cam(), st),
                }
            })
            .collect();
        out.sort_by(|a, b| b.z.total_cmp(&a.z));
        out
    }
}
