//! What the BASS DRUM of form 2 does, read once off the fight's events (`bf_sim::brain::bdrum` says what each event carries). Times are
//! the effects' clock, places the ring's own (x, z).

use bf_core::event::Event;
use bf_picture::ring::PictureCtx;

use super::ends::Ends;

/// A point or a way on the floor.
pub(super) type W2 = [f64; 2];

/// Out of the ring over far rope 0 (the left one on the screen) and 1 (the right one), and along it.
pub(super) const OUT: [W2; 2] = [[-1.0, 0.0], [0.0, -1.0]];
pub(super) const ALONG: [W2; 2] = [[0.0, -1.0], [1.0, 0.0]];

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// The point `u` across the screen and `d` toward the camera.
pub(super) fn ud(u: f64, d: f64) -> W2 {
    [S2 * (u + d), S2 * (d - u)]
}

/// What it is doing (`bf_sim::brain::bdrum::Do`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Do {
    #[default]
    Free,
    Trap,
    Plant,
    Kick,
    Slide,
    Fly,
    Knees,
    Air,
    Oh,
    Hurt,
    Peek,
    Fine,
    Bicycle,
    Dazed,
    Stroll,
    Tap,
    Header,
    Stare,
    // ------ before the bell and after the K.O. ([`super::ends`])
    /// It falls over by itself.
    Topple,
    /// It tears its skin off and whirls it.
    Shirt,
    /// It has lost: on its back.
    Beaten,
}

const DOES: [Do; 18] = [
    Do::Free,
    Do::Trap,
    Do::Plant,
    Do::Kick,
    Do::Slide,
    Do::Fly,
    Do::Knees,
    Do::Air,
    Do::Oh,
    Do::Hurt,
    Do::Peek,
    Do::Fine,
    Do::Bicycle,
    Do::Dazed,
    Do::Stroll,
    Do::Tap,
    Do::Header,
    Do::Stare,
];

#[derive(Clone, Copy, Debug)]
pub(super) struct Act {
    pub what: Do,
    pub t0: f64,
    pub t1: f64,
    pub way: W2,
}

/// A way somebody is taken, as far as its height goes: from `z0` to `z1` between `t0` and `t1`, with an arc `h` high.
#[derive(Clone, Copy, Debug)]
struct Leg {
    t: f64,
    t0: f64,
    t1: f64,
    z0: f64,
    z1: f64,
    h: f64,
    how: i64,
    /// Not a way at all: here it is let go.
    off: bool,
}

/// The goal on far rope `end`, `half` wide to either side of the rope's middle, asked for at `t` and there from `lands`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Goal {
    pub t: f64,
    pub end: usize,
    pub lands: f64,
    pub half: f64,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Play {
    pub spot: W2,
    pub aim: W2,
    pub t: f64,
    pub plant: f64,
    pub kick: f64,
}

/// A kick: when, where the boot met them, which way they went; over its own head.
#[derive(Clone, Copy, Debug)]
pub(super) struct Kicked {
    pub t: f64,
    pub at: W2,
    pub way: W2,
    pub over: bool,
}

/// Something at a place at a time, with a number that says more.
#[derive(Clone, Copy, Debug)]
pub(super) struct Mark {
    pub t: f64,
    pub at: W2,
    pub n: i64,
}

/// It goes down: when, where, whether anything touched it, when it howls and when it lies still.
#[derive(Clone, Copy, Debug)]
pub(super) struct Dive {
    pub t: f64,
    pub touched: bool,
    pub ow: f64,
    pub lies: f64,
    /// How much louder it is than others.
    pub loud: i32,
    /// It howls once, whatever the beats say.
    pub once: bool,
}

/// A card: when the whistle goes, where the referee and the enemy are, when it is up, when it slaps (and whether it did), whether it is red, and
/// when the referee is gone.
#[derive(Clone, Copy, Debug)]
pub(super) struct Card {
    pub t: f64,
    pub mole: W2,
    pub foe: W2,
    pub up: f64,
    pub slap: f64,
    pub red: bool,
    pub gone: f64,
    pub hit: bool,
    /// It is for the drum itself.
    pub mine: bool,
}

/// The header into the screen.
#[derive(Clone, Copy, Debug)]
pub(super) struct Header {
    pub chip: f64,
    pub from: W2,
    pub under: W2,
    pub boom: f64,
    /// The rest is there once it has come to the BOOM.
    pub hit: Option<Splat>,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Splat {
    pub t: f64,
    pub on: f64,
    pub slides: f64,
    pub drops: f64,
    pub lands: W2,
    pub down: f64,
}

/// The penalty, as far as it came.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Penalty {
    pub t: f64,
    pub whistle: f64,
    pub grass: (f64, f64),
    pub spot: W2,
    pub grow: [f64; 3],
    pub plant: f64,
    pub kick: f64,
    pub gone: f64,
    pub word: f64,
    pub the_o: f64,
    pub fall: f64,
    pub at: W2,
    pub end: f64,
}

/// The whole fight's show.
#[derive(Clone, Debug, Default)]
pub(super) struct Show {
    pub k: usize,
    pub beat: f64,
    pub t_fight: f64,
    pub acts: Vec<Act>,
    legs: [Vec<Leg>; 2],
    pub goals: Vec<Goal>,
    pub plays: Vec<Play>,
    pub kicks: Vec<Kicked>,
    pub ins: Vec<Mark>,
    pub outs: Vec<Mark>,
    pub scores: Vec<Mark>,
    pub posts: Vec<Mark>,
    pub wides: Vec<Mark>,
    pub airs: Vec<Mark>,
    pub bonks: Vec<Mark>,
    pub dives: Vec<Dive>,
    pub toks: Vec<Mark>,
    pub cards: Vec<Card>,
    pub heads: Vec<Header>,
    pub pens: Vec<Penalty>,
    pub ends: Ends,
    /// How far each ball has gone by each frame of the recording, and the frames a second.
    miles: [Vec<f64>; 2],
    /// Whether it faces left on the screen, by each frame of the recording: where it last went.
    left: Vec<bool>,
    fps: f64,
}

const LATER: f64 = 1e9;

impl Show {
    /// Reads fighter `k`'s show.
    pub fn read(p: &PictureCtx, k: usize) -> Show {
        let mut s = Show {
            k,
            beat: p.show.grid.beat,
            t_fight: p.show.grid.t_fight,
            fps: p.rec_fps(),
            ..Show::default()
        };
        for b in 0..2 {
            let mut sum = 0.0;
            let mut was = p.run.p(0, b);
            s.miles[b] = (0..p.run.nsim)
                .map(|i| {
                    let q = p.run.p(i, b);
                    let d = bf_core::dmath::hypot(q[0] - was[0], q[1] - was[1]);
                    was = q;
                    // (a jump from here to there is no step)
                    sum += d.min(0.6);
                    sum
                })
                .collect();
        }
        let mut left = k == 1;
        s.left = (0..p.run.nsim)
            .map(|i| {
                let (q, o) = (p.run.p(i, k), p.run.p(i.saturating_sub((0.13 * s.fps) as usize), k));
                let across = S2 * ((q[0] - o[0]) - (q[1] - o[1]));
                if across.abs() > 0.13 {
                    left = across < 0.0;
                }
                left
            })
            .collect();
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            s.event(e);
        }
        super::ends::read(&mut s, p);
        s
    }

    fn event(&mut self, e: &Event) {
        let at = |i: usize| [e.f(i), e.f(i + 1)];
        let mark = |n: i64| Mark { t: e.t, at: at(3), n };
        match e.kind.as_str() {
            "bd_do" => self.acts.push(Act {
                what: DOES.get(e.i(3).max(0) as usize).copied().unwrap_or_default(),
                t0: e.f(4),
                t1: e.f(5),
                way: at(6),
            }),
            "bd_leg" => self.legs[usize::from(e.i(3) != 0)].push(Leg {
                t: e.t,
                t0: e.f(8),
                t1: e.f(9),
                z0: e.f(10),
                z1: e.f(11),
                h: e.f(12),
                how: e.i(13),
                off: false,
            }),
            "bd_off" => self.legs[usize::from(e.i(3) != 0)].push(Leg {
                t: e.t,
                t0: e.t,
                t1: e.t,
                z0: 0.0,
                z1: 0.0,
                h: 0.0,
                how: 0,
                off: true,
            }),
            "bd_goal" => self.goals.push(Goal {
                t: e.t,
                end: usize::from(e.i(3) != 0),
                lands: e.f(4),
                half: e.f(5),
            }),
            "bd_play" => self.plays.push(Play {
                t: e.t,
                spot: at(5),
                aim: at(7),
                plant: e.f(9),
                kick: e.f(10),
            }),
            "bd_kick" => self.kicks.push(Kicked {
                t: e.t,
                at: at(3),
                way: at(5),
                over: e.i(7) != 0,
            }),
            "bd_in" => self.ins.push(mark(e.i(5))),
            "bd_out" => self.outs.push(mark(0)),
            "bd_score" => self.scores.push(Mark {
                t: e.t,
                at: [0.0; 2],
                n: e.i(3),
            }),
            "bd_post" => self.posts.push(mark(e.i(5))),
            "bd_wide" => self.wides.push(mark(0)),
            "bd_air" => self.airs.push(mark(e.i(5))),
            "bd_bonk" => self.bonks.push(mark(0)),
            "bdf_start" => self.dives.push(Dive {
                t: e.t,
                touched: e.i(5) != 0,
                ow: e.f(6),
                lies: e.f(7),
                loud: 0,
                once: false,
            }),
            "bdf_slap" => {
                if let Some(c) = self.cards.last_mut() {
                    (c.slap, c.hit) = (e.t, e.i(6) != 0);
                    c.foe = at(3);
                }
            }
            "bdf_whistle" => self.cards.push(Card {
                hit: true,
                t: e.t,
                mole: at(3),
                foe: at(5),
                up: e.f(7),
                slap: e.f(8),
                red: e.i(9) != 0,
                gone: e.f(8) + 1.4 * self.beat,
                mine: false,
            }),
            "bdh_chip" => self.heads.push(Header {
                chip: e.t,
                from: at(3),
                under: at(5),
                boom: e.f(7),
                hit: None,
            }),
            "bdh_tok" => self.toks.push(Mark {
                t: e.t,
                at: [0.0; 2],
                n: e.i(3),
            }),
            "bdh_boom" => {
                if let Some(h) = self.heads.last_mut() {
                    h.hit = Some(Splat {
                        t: e.t,
                        on: e.f(5),
                        slides: e.f(6),
                        drops: e.f(7),
                        lands: at(8),
                        down: e.f(10),
                    });
                }
            }
            "bds_start" => self.pens.push(Penalty {
                t: e.t,
                whistle: LATER,
                grass: (LATER, LATER),
                grow: [LATER; 3],
                plant: LATER,
                kick: LATER,
                gone: LATER,
                word: LATER,
                the_o: LATER,
                fall: LATER,
                end: LATER,
                ..Penalty::default()
            }),
            "bd_break" => {
                // whatever special was under way ends here
                for q in &mut self.pens {
                    q.end = q.end.min(e.t);
                }
                for c in &mut self.cards {
                    c.gone = c.gone.min(e.t.max(c.t));
                    c.slap = if c.slap > e.t { LATER } else { c.slap };
                }
                if let Some(h) = self.heads.last_mut()
                    && h.boom > e.t
                {
                    h.boom = e.t;
                }
            }
            _ => {
                let Some(q) = self.pens.last_mut() else { return };
                match e.kind.as_str() {
                    "bds_whistle" => q.whistle = e.t,
                    "bds_grass" => {
                        q.grass = (e.f(3), e.f(4));
                        q.spot = at(5);
                    }
                    "bds_grow" => {
                        if let Some(g) = q.grow.get_mut((e.i(3) - 1).max(0) as usize) {
                            *g = e.t;
                        }
                    }
                    "bds_plant" => q.plant = e.t,
                    "bds_kick" => q.kick = e.t,
                    "bds_gone" => q.gone = e.t,
                    "bds_word" => {
                        q.word = e.f(3);
                        q.the_o = e.f(4);
                        q.fall = e.f(5);
                        q.at = at(6);
                    }
                    "bds_end" => q.end = e.t,
                    _ => {}
                }
            }
        }
    }

    /// What it is doing at `t`.
    pub fn act(&self, t: f64) -> Act {
        self.acts
            .iter()
            .rev()
            .find(|a| a.t0 <= t + 1e-6)
            .filter(|a| a.what != Do::Free && t < a.t1)
            .copied()
            .unwrap_or(Act {
                what: Do::Free,
                t0: 0.0,
                t1: 0.0,
                way: [0.0; 2],
            })
    }

    /// How high a ball is that it has hold of: its own (0) or the enemy's (1); `None` when that one is on its own feet.
    pub fn height(&self, whose: usize, t: f64) -> Option<f64> {
        let l = self.legs[whose].iter().rev().find(|l| l.t <= t + 1e-6)?;
        if l.off {
            return None;
        }
        let x = ((t - l.t0) / (l.t1 - l.t0).max(1e-6)).clamp(0.0, 1.0);
        let e = match l.how {
            1 => x * x * (3.0 - 2.0 * x),
            2 => 1.0 - (1.0 - x) * (1.0 - x),
            3 => x * x,
            _ => x,
        };
        Some(l.z0 + (l.z1 - l.z0) * e + l.h * 4.0 * x * (1.0 - x))
    }

    /// How far ball `b` has gone by `t`, in the ring's units.
    pub fn mile(&self, b: usize, t: f64) -> f64 {
        let x = ((t - self.t_fight) * self.fps).max(0.0);
        let m = &self.miles[b];
        let Some(last) = m.len().checked_sub(1) else { return 0.0 };
        let i = (x as usize).min(last);
        let j = (i + 1).min(last);
        let after = if b == 0 { self.ends.mile(t) } else { 0.0 };
        m[i] + (m[j] - m[i]) * (x - i as f64).clamp(0.0, 1.0) + after
    }

    /// Whether it faces left at `t` when it runs about.
    pub fn faces_left(&self, t: f64) -> bool {
        let i = (((t - self.t_fight) * self.fps).round().max(0.0) as usize).min(self.left.len().saturating_sub(1));
        self.left.get(i).copied().unwrap_or(self.k == 1)
    }

    /// The last of `marks` at or before `t`, no more than `back` seconds old, and how old it is.
    pub fn last(marks: &[Mark], t: f64, back: f64) -> Option<(f64, Mark)> {
        let m = marks.iter().rev().find(|m| m.t <= t + 1e-6)?;
        (t - m.t < back).then_some(((t - m.t).max(0.0), *m))
    }

    /// The penalty under way at `t`.
    pub fn penalty(&self, t: f64) -> Option<&Penalty> {
        self.pens.iter().find(|q| t >= q.t && t < q.end)
    }

    /// The header under way at `t`.
    pub fn header(&self, t: f64) -> Option<&Header> {
        self.heads
            .iter()
            .find(|h| t >= h.chip && t < h.hit.map_or(h.boom, |s| s.down))
    }
}
