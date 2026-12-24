//! What the fight tells of it (`op_*`, `opa_*`, `opb_*`, `opc_*`; the table is in
//! `docs/studio/2026-12-23-ophicleide-rework-design.md`), sorted into bars, trees, boards and heads of hair: what it is about at any
//! moment, and since when.

use bf_core::event::Event;
use bf_picture::ring::PictureCtx;

use super::board::Sq;

/// A place on the floor (ring units).
pub(super) type W2 = [f64; 2];

/// What the fight says at one moment (`op_pose`).
#[derive(Clone, Copy, Debug)]
pub(super) struct Told {
    pub t: f64,
    pub mode: i64,
    pub keys: i64,
    /// What it does with the enemy (0 nothing, 1 in the jaws, 2 thrown, 3 a spinning top, 4 at the apple, 5 locked under the
    /// cloud, 6 in the last square, 7 half stone, 8 stone), and how high that is.
    pub foe: i64,
    pub foe_z: f64,
}

/// A crack: when, where, which way, when the ropes stop the enemy (0: they do not), how, and the keys after it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Crack {
    pub t: f64,
    pub way: W2,
    pub how: i64,
}

/// A bar of WHIPLASH.
#[derive(Clone, Debug)]
pub(super) struct Bar {
    pub t0: f64,
    /// Beats into the bar that it set out.
    pub x0: f64,
    pub to: W2,
    pub from: W2,
    /// What is special about it (1 yawn, 2 without looking, 3 lick, 4 sulk, 5 bow, 6 the rattle stops).
    pub quirk: i64,
    /// The rope it means to hit.
    pub rope: W2,
    /// The aim, and how it will end (0 far, 1 close, 2 too far).
    pub lock: Option<(W2, i64)>,
    /// Whether the bite landed, and the keys that run up its body after it.
    pub bite: Option<(bool, i64)>,
    pub cracks: Vec<Crack>,
    /// Where the head ends up, whether that is in the ropes, when it comes back.
    pub miss: Option<(W2, bool, f64)>,
    /// Where it bites on its way back, and whether that lands.
    pub back: Option<(f64, W2, bool)>,
}

/// Its empty skin.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shed {
    pub t: f64,
}

/// FORBIDDEN FRUIT.
#[derive(Clone, Copy, Debug)]
pub(super) struct Apple {
    pub t0: f64,
    pub first: bool,
    pub foot: W2,
    pub hangs: W2,
    pub side: f64,
    /// Who did it (0 not yet, 1 the enemy bit, 2 the snake, 3 it is thrown at the enemy), when.
    pub crime: (i64, f64),
    /// When it points, the cloud has the enemy, the bolt falls; from when that is told.
    pub point: Option<[f64; 3]>,
    /// When, where, whether it hit.
    pub bolt: Option<(f64, W2, bool)>,
    pub end: f64,
}

/// SNAKE.
#[derive(Clone, Debug)]
pub(super) struct Game {
    pub t0: f64,
    pub corner: W2,
    pub route: Vec<Sq>,
    /// When each square after the first is filled.
    pub steps: Vec<f64>,
    pub shoves: Vec<(f64, W2)>,
    /// THE LOOK: when, whether the enemy is in the last square.
    pub look: Option<(f64, bool)>,
    /// When, whether it is the enemy it bites, where.
    pub bite: Option<(f64, bool, W2)>,
    pub pop: Option<(f64, W2)>,
    pub end: f64,
}

/// BAD HAIR DAY.
#[derive(Clone, Debug)]
pub(super) struct Hair {
    pub t0: f64,
    pub ball: W2,
    /// Where the beams end, 30 times a second.
    pub beams: Vec<(f64, W2, W2)>,
    pub half: Option<f64>,
    pub stone: Option<f64>,
    /// The bites of her hair: when, where.
    pub bites: Vec<(f64, W2)>,
    pub ours: Option<(f64, W2, bool)>,
    pub glance: Option<(f64, W2)>,
    /// Where its ball lands, and when.
    pub hop: Option<(W2, f64)>,
    pub end: f64,
}

/// What it is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum What {
    Rests,
    Whips(usize),
    PlaysDead(usize),
    Fruit(usize),
    Game(usize),
    Hair(usize),
    /// Its ball is in somebody else's hands.
    Held,
}

/// All of it.
#[derive(Clone, Debug)]
pub(super) struct Show {
    pub beat: f64,
    pub told: Vec<Told>,
    pub bars: Vec<Bar>,
    /// It flops, the eye opens, it rolls over.
    pub deads: Vec<[f64; 3]>,
    pub skins: Vec<Shed>,
    pub apples: Vec<Apple>,
    pub games: Vec<Game>,
    pub hairs: Vec<Hair>,
    what: Vec<(f64, What)>,
    /// Every hit it takes, and how hard (shown hit points).
    pub hurts: Vec<(f64, f64)>,
    /// The ropes a spinning enemy has met.
    pub spins: Vec<(f64, W2)>,
    /// When the ropes stop the enemy.
    pub slams: Vec<f64>,
}

impl Show {
    /// What the snake of side `k` did in this fight.
    pub fn read(p: &PictureCtx, k: usize) -> Show {
        let mut s = Show {
            beat: p.show.grid.beat,
            told: Vec::new(),
            bars: Vec::new(),
            deads: Vec::new(),
            skins: Vec::new(),
            apples: Vec::new(),
            games: Vec::new(),
            hairs: Vec::new(),
            what: Vec::new(),
            hurts: Vec::new(),
            spins: Vec::new(),
            slams: Vec::new(),
        };
        let end = p.t_ko;
        for e in &p.rec.events {
            if e.kind == "hit" && e.i(3) == k as i64 {
                s.hurts.push((e.t, e.f(4) * p.hp_x));
            }
            if e.kind == "rope_slam" && e.who() == Some(1 - k) {
                s.slams.push(e.t);
            }
            if e.who() == Some(k) {
                s.hears(e, end);
            }
        }
        // (what bursts the statue is the K.O.: all the rest of it goes on)
        for q in s.hairs.iter_mut().filter(|q| q.end >= end && q.ours.is_some()) {
            q.end = q.t0 + super::gorgon::ENDS * s.beat;
        }
        s
    }

    fn at(e: &Event, i: usize) -> W2 {
        [e.f(i), e.f(i + 1)]
    }

    fn now(&mut self, t: f64, what: What) {
        if self.what.last().is_none_or(|w| w.1 != what) {
            self.what.push((t, what));
        }
    }

    fn hears(&mut self, e: &Event, t_ko: f64) {
        let t = e.t;
        match e.kind.as_str() {
            "op_pose" => {
                let q = Told {
                    t,
                    mode: e.i(3),
                    keys: e.i(4),
                    foe: e.i(5),
                    foe_z: e.f(6),
                };
                if q.mode == 5 {
                    self.now(t, What::Held);
                } else if q.mode == 0 || self.what.last().is_some_and(|w| w.1 == What::Held) {
                    self.now(t, What::Rests);
                }
                self.told.push(q);
            }
            "op_bar" => {
                self.now(t, What::Whips(self.bars.len()));
                self.bars.push(Bar {
                    t0: e.f(3),
                    x0: e.f(4),
                    from: Show::at(e, 5),
                    to: Show::at(e, 7),
                    quirk: e.i(10),
                    rope: Show::at(e, 11),
                    lock: None,
                    bite: None,
                    cracks: Vec::new(),
                    miss: None,
                    back: None,
                });
            }
            "op_lock" | "op_bite" | "op_crack" | "op_miss" | "op_back" => {
                if let Some(b) = self.bars.last_mut() {
                    b.hears(e);
                }
            }
            "op_spin" => self.spins.push((t, Show::at(e, 4))),
            "op_dead" => {
                self.now(t, What::PlaysDead(self.deads.len()));
                self.deads.push([e.f(3), e.f(4), e.f(5)]);
            }
            "op_skin" => self.skins.push(Shed { t }),
            "op_stop" | "opa_end" | "opb_end" | "opc_end" => {
                self.ends(t);
                self.now(t, What::Rests);
            }
            "opa_start" => {
                self.now(t, What::Fruit(self.apples.len()));
                self.apples.push(Apple {
                    t0: e.f(3),
                    first: e.i(4) == 1,
                    foot: Show::at(e, 5),
                    hangs: Show::at(e, 7),
                    side: e.i(11) as f64,
                    crime: (0, 0.0),
                    point: None,
                    bolt: None,
                    end: t_ko,
                });
            }
            "opa_crime" | "opa_point" | "opa_bolt" => {
                if let Some(a) = self.apples.last_mut() {
                    match e.kind.as_str() {
                        "opa_crime" => a.crime = (e.i(3), e.f(6)),
                        "opa_point" => a.point = Some([e.f(3), e.f(4), e.f(5)]),
                        _ => a.bolt = Some((t, Show::at(e, 3), e.i(7) != 0)),
                    }
                }
            }
            "opb_start" => {
                self.now(t, What::Game(self.games.len()));
                self.games.push(Game {
                    t0: e.f(3),
                    corner: Show::at(e, 4),
                    route: e
                        .s(6)
                        .as_bytes()
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|c| (i32::from(c[0] - b'0'), i32::from(c[1] - b'0')))
                        .collect(),
                    steps: Vec::new(),
                    shoves: Vec::new(),
                    look: None,
                    bite: None,
                    pop: None,
                    end: t_ko,
                });
            }
            kind if kind.starts_with("opb_") => {
                if let Some(g) = self.games.last_mut() {
                    match kind {
                        "opb_step" => g.steps.push(t),
                        "opb_shove" => g.shoves.push((t, Show::at(e, 3))),
                        "opb_look" => g.look = Some((e.f(3), e.i(6) != 0)),
                        "opb_bite" => g.bite = Some((t, e.i(3) != 0, Show::at(e, 4))),
                        "opb_pop" => g.pop = Some((t, Show::at(e, 3))),
                        _ => {}
                    }
                }
            }
            "opc_start" => {
                self.now(t, What::Hair(self.hairs.len()));
                self.hairs.push(Hair {
                    t0: e.f(3),
                    ball: Show::at(e, 4),
                    beams: Vec::new(),
                    half: None,
                    stone: None,
                    bites: Vec::new(),
                    ours: None,
                    glance: None,
                    hop: None,
                    end: t_ko,
                });
            }
            kind if kind.starts_with("opc_") => {
                if let Some(h) = self.hairs.last_mut() {
                    match kind {
                        "opc_beams" => h.beams.push((t, Show::at(e, 3), Show::at(e, 5))),
                        "opc_stone" if e.i(3) == 1 => h.half = Some(t),
                        "opc_stone" => h.stone = Some(t),
                        "opc_hair" => h.bites.push((t, Show::at(e, 4))),
                        "opc_ours" => h.ours = Some((t, Show::at(e, 3), e.i(5) != 0)),
                        "opc_glance" => h.glance = Some((t, Show::at(e, 3))),
                        "opc_hop" => h.hop = Some((Show::at(e, 3), e.f(5))),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    /// Whatever special is under way is over.
    fn ends(&mut self, t: f64) {
        match self.what.last().map(|w| w.1) {
            Some(What::Fruit(i)) => self.apples[i].end = t,
            Some(What::Game(i)) => self.games[i].end = t,
            Some(What::Hair(i)) => self.hairs[i].end = t,
            _ => {}
        }
    }

    /// What it is about at `t`, and since when.
    pub fn what(&self, t: f64) -> (What, f64) {
        let i = self.what.partition_point(|w| w.0 <= t);
        i.checked_sub(1).map_or((What::Rests, 0.0), |i| {
            let (t0, what) = self.what[i];
            (what, t0)
        })
    }

    pub fn told(&self, t: f64) -> Told {
        let i = self.told.partition_point(|q| q.t <= t);
        i.checked_sub(1).map_or(
            Told {
                t: 0.0,
                mode: 0,
                keys: 4,
                foe: 0,
                foe_z: 0.0,
            },
            |i| self.told[i],
        )
    }

    /// The last hit it took before `t`: seconds since then, and how hard.
    pub fn hurt(&self, t: f64) -> (f64, f64) {
        let i = self.hurts.partition_point(|q| q.0 <= t);
        i.checked_sub(1)
            .map_or((99.0, 0.0), |i| (t - self.hurts[i].0, self.hurts[i].1))
    }
}

impl Bar {
    fn hears(&mut self, e: &Event) {
        let at = Show::at(e, 3);
        match e.kind.as_str() {
            "op_lock" => self.lock = Some((Show::at(e, 4), e.i(6))),
            "op_bite" => self.bite = Some((e.i(5) != 0, e.i(7))),
            "op_crack" => self.cracks.push(Crack {
                t: e.t,
                way: Show::at(e, 5),
                how: e.i(8),
            }),
            "op_miss" => self.miss = Some((at, e.i(5) != 0, e.f(6))),
            "op_back" => self.back = Some((e.t, at, e.i(5) != 0)),
            _ => {}
        }
    }
}
