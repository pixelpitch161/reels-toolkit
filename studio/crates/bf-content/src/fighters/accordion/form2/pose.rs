//! What the engine says 30 times a second (`acc_pose`, `acc_foe`: see `bf_sim::brain::accordion`), and one frame as the second form
//! draws it ([`Scene`]).

use bf_core::event::Event;
use bf_core::py::wrap_pi;
use bf_picture::camera::Cam;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::kit::{P2, W2, lerp, lerp2, ppu, px};

/// A place with a height (ring units).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct At {
    pub(super) p: W2,
    pub(super) z: f64,
}

impl At {
    pub(super) fn px(&self, cam: &Cam) -> P2 {
        px(cam, self.p, self.z)
    }

    fn to(self, b: At, u: f64) -> At {
        At {
            p: lerp2(self.p, b.p, u),
            z: lerp(self.z, b.z, u),
        }
    }
}

/// One of its hands: where, and the way across it as an angle on the picture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Hand {
    pub(super) at: At,
    pub(super) a: f64,
}

/// What it is doing (`acc_pose`'s first number).
pub(super) mod doing {
    pub const OPENS: i64 = 1;
    pub const RUNS: i64 = 2;
    pub const HAS: i64 = 3;
    pub const PLAYS: i64 = 4;
    pub const AFTER: i64 = 5;
    pub const SULKS: i64 = 6;
    pub const DOLLS: i64 = 7;
    pub const STAIRS: i64 = 8;
    pub const BIG: i64 = 9;
}

/// How its enemy looks (`acc_foe`'s first number).
pub(super) mod is {
    pub const ROUND: i64 = 0;
    pub const WALKS: i64 = 1;
    pub const WOBBLES: i64 = 2;
    pub const LINE: i64 = 3;
    pub const ARCH: i64 = 4;
    pub const WHEEL: i64 = 5;
    pub const SHUT: i64 = 6;
    pub const DOLL: i64 = 7;
}

/// Itself at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Me {
    pub(super) t: f64,
    pub(super) doing: i64,
    /// Its keys, its buttons.
    pub(super) hands: [Hand; 2],
    pub(super) z: f64,
    /// How much air is out of it.
    pub(super) sag: f64,
    /// The way it faces, on the picture.
    pub(super) faces: f64,
}

/// Its enemy at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Foe {
    pub(super) t: f64,
    pub(super) is: i64,
    pub(super) pleats: usize,
    pub(super) ends: [At; 2],
    pub(super) arch: f64,
    pub(super) turned: f64,
    pub(super) z: f64,
}

/// All of them, in order.
#[derive(Clone, Debug, Default)]
pub(super) struct Poses {
    me: Vec<Me>,
    foe: Vec<Foe>,
}

fn at(e: &Event, i: usize) -> At {
    At {
        p: [e.f(i), e.f(i + 1)],
        z: e.f(i + 2),
    }
}

/// The last of `all` at `t`, the one after it if it follows at once, and how far `t` is on the way.
fn between<T: Copy + Default>(all: &[T], t: f64, when: impl Fn(&T) -> f64) -> (T, Option<(T, f64)>) {
    let i = all.partition_point(|p| when(p) <= t + 1e-9);
    let Some(a) = i.checked_sub(1).map(|i| all[i]) else {
        return (all.first().copied().unwrap_or_default(), None);
    };
    let b = all.get(i).filter(|b| when(b) - when(&a) < 0.08);
    (
        a,
        b.map(|b| (*b, ((t - when(&a)) / (when(b) - when(&a)).max(1e-6)).clamp(0.0, 1.0))),
    )
}

impl Poses {
    pub(super) fn read(&mut self, e: &Event) {
        match e.kind.as_str() {
            "acc_pose" => self.me.push(Me {
                t: e.t,
                doing: e.i(3),
                hands: [4, 8].map(|i| Hand {
                    at: at(e, i),
                    a: e.f(i + 3),
                }),
                z: e.f(12),
                sag: e.f(13),
                faces: e.f(14),
            }),
            "acc_foe" => self.foe.push(Foe {
                t: e.t,
                is: e.i(3),
                pleats: e.i(4).max(0) as usize,
                ends: [at(e, 5), at(e, 8)],
                arch: e.f(11),
                turned: e.f(12),
                z: e.f(13),
            }),
            _ => {}
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.me.is_empty()
    }

    /// Itself at `t`: the numbers glide from one to the next, what it does is the last one's.
    pub(super) fn me(&self, t: f64) -> Me {
        let (a, b) = between(&self.me, t, |p| p.t);
        let Some((b, u)) = b else { return a };
        Me {
            hands: std::array::from_fn(|i| Hand {
                at: a.hands[i].at.to(b.hands[i].at, u),
                a: a.hands[i].a + wrap_pi(b.hands[i].a - a.hands[i].a) * u,
            }),
            z: lerp(a.z, b.z, u),
            sag: lerp(a.sag, b.sag, u),
            faces: a.faces + wrap_pi(b.faces - a.faces) * u,
            ..a
        }
    }

    pub(super) fn foe(&self, t: f64) -> Foe {
        let (a, b) = between(&self.foe, t, |p| p.t);
        let Some((b, u)) = b.filter(|b| b.0.is == a.is) else { return a };
        Foe {
            ends: std::array::from_fn(|i| a.ends[i].to(b.ends[i], u)),
            arch: lerp(a.arch, b.arch, u),
            turned: lerp(a.turned, b.turned, u),
            z: lerp(a.z, b.z, u),
            ..a
        }
    }

    /// How he looked last before `t`, and since when.
    pub(super) fn since(&self, t: f64) -> f64 {
        let i = self.foe.partition_point(|p| p.t <= t + 1e-9);
        let Some(is) = i.checked_sub(1).map(|i| self.foe[i].is) else {
            return t;
        };
        self.foe[..i]
            .iter()
            .rev()
            .take_while(|p| p.is == is)
            .last()
            .map_or(t, |p| p.t)
    }
}

/// One frame, as a move sees it.
pub(super) struct Scene<'a> {
    pub(super) p: &'a PictureCtx,
    pub(super) f: &'a FrameCtx<'a>,
    /// The Accordion's side; the enemy's is `1 - k`.
    pub(super) k: usize,
    /// The clock of its moves: it stands still while the picture is frozen on the K.O.
    pub(super) t: f64,
    pub(super) beat: f64,
    /// Both on the floor (ring frame).
    pub(super) me: W2,
    pub(super) foe: W2,
    pub(super) pose: Me,
    pub(super) his: Foe,
}

impl<'a> Scene<'a> {
    pub(super) fn cam(&self) -> &'a Cam {
        self.f.cam
    }

    /// The middle of its ball on the picture.
    pub(super) fn me_px(&self) -> P2 {
        px(self.cam(), self.me, R + self.f.fs[self.k].lift)
    }

    /// A ball's radius on the picture at `q`, over the one everything was designed at (22 pixels).
    pub(super) fn size(&self, q: W2) -> f64 {
        R * ppu(self.cam(), q, R) / 22.0
    }

    /// Where the recording has fighter `kk` at another time.
    pub(super) fn was(&self, kk: usize, t: f64) -> W2 {
        was(self.p, kk, t)
    }

    /// Whether the fight is on (or frozen on its last moment).
    pub(super) fn fighting(&self) -> bool {
        self.f.t >= self.p.show.grid.t_fight && self.f.t < self.p.t_hs
    }
}

/// Where the recording has fighter `kk` at `t`.
pub(super) fn was(p: &PictureCtx, kk: usize, t: f64) -> W2 {
    p.run.p(p.sim_i(t.clamp(p.show.grid.t_fight, p.t_ko)), kk)
}
