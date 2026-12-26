//! What happened in the fight, as the second ELECTRIC's picture and sound need it: its brain's events (`el_*`, see
//! `bf_sim::brain::electric`), read once and put together by bolt and by special.

use bf_core::event::Event;
use bf_core::recording::Recording;
use bf_core::thunder::cube::Plan;
use bf_core::thunder::{cube, dud, legs, smash};

/// A place on the ring's floor.
pub(crate) type W2 = [f64; 2];

/// What the Electric is doing.
pub(crate) mod doing {
    pub(crate) const HOLDS: i64 = 1;
    pub(crate) const DUD: i64 = 3;
    pub(crate) const CUBE: i64 = 4;
    pub(crate) const LEGS: i64 = 5;
    pub(crate) const SMASH: i64 = 6;
}

/// What the enemy is doing.
pub(crate) mod does {
    pub(crate) const BOX: i64 = 3;
    pub(crate) const CUBE: i64 = 4;
    pub(crate) const BETWEEN: i64 = 5;
    pub(crate) const SAT_ON: i64 = 6;
    pub(crate) const OVER: i64 = 7;
    pub(crate) const IN_IT: i64 = 8;
}

/// How both stand, 30 times a second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Pose {
    pub(crate) t: f64,
    pub(crate) doing: i64,
    /// Which way it looks (radians on the floor).
    pub(crate) look: f64,
    /// How far through its step, and which side that is on.
    pub(crate) step: f64,
    pub(crate) side: f64,
    pub(crate) me_z: f64,
    pub(crate) does: i64,
    pub(crate) foe_z: f64,
}

/// Where a bolt came down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Plant {
    pub(crate) t: f64,
    /// 0 the floor, 1 the enemy, 2 it jumped into whoever hit it, 3 the floor at its own feet.
    pub(crate) how: i64,
    pub(crate) at: W2,
    pub(crate) reach: f64,
}

impl Plant {
    pub(crate) fn on_foe(&self) -> bool {
        self.how == 1 || self.how == 2
    }
}

/// A thunder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Boom {
    pub(crate) t: f64,
    pub(crate) at: W2,
    pub(crate) wait: i64,
    pub(crate) long: bool,
    pub(crate) reach: f64,
    pub(crate) on_foe: bool,
    pub(crate) on_me: bool,
    /// The dud's.
    pub(crate) late: bool,
    pub(crate) post: bool,
    pub(crate) seam: bool,
    pub(crate) way: W2,
}

/// One bolt, from the sky to the thunder.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Bolt {
    pub(crate) n: i64,
    pub(crate) t: f64,
    pub(crate) wait: i64,
    pub(crate) long: bool,
    pub(crate) lands: f64,
    /// When the thunder is due (moved on when it hangs, not by a dud).
    pub(crate) due: f64,
    /// When it chose, whether it is tossed, and where to.
    pub(crate) aim: Option<(f64, bool, W2)>,
    pub(crate) plant: Option<Plant>,
    /// When its thunder did not come, and where the enemy was.
    pub(crate) dud: Option<(f64, W2)>,
    pub(crate) boom: Option<Boom>,
    /// It is gone by then, thunder or not.
    pub(crate) end: f64,
}

/// DISTORTION.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Square {
    pub(crate) t0: f64,
    /// Its shadow, as it follows the enemy, and where it comes down.
    pub(crate) c: W2,
    pub(crate) locked: f64,
    pub(crate) clank: Option<(f64, bool)>,
    pub(crate) plan: Option<Plan>,
    pub(crate) edges: Vec<(f64, W2, W2)>,
    pub(crate) pop: Option<(f64, W2, W2)>,
    /// Nobody was in it: it looks underneath, and then it is in it.
    pub(crate) under: Option<f64>,
    pub(crate) itself: Option<f64>,
    pub(crate) whumps: Vec<(f64, W2)>,
    pub(crate) round: Option<(f64, W2)>,
    pub(crate) end: f64,
}

/// One foot of TAPPING on its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Swing {
    pub(crate) foot: usize,
    pub(crate) from: W2,
    pub(crate) to: W2,
    pub(crate) t0: f64,
    pub(crate) t1: f64,
    pub(crate) n: i64,
    pub(crate) hit: bool,
}

/// TAPPING.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Stilts {
    pub(crate) t0: f64,
    pub(crate) feet: [W2; 2],
    pub(crate) swings: Vec<Swing>,
    /// When the fence shut, on what, and whether its legs are crossed.
    pub(crate) fence: Option<(f64, W2, bool, bool)>,
    /// When it sat down, where, and whether on the enemy.
    pub(crate) sit: Option<(f64, W2, bool)>,
    pub(crate) end: f64,
}

impl Stilts {
    /// Where its feet are at `t`, and how high (0 to 1 of a step).
    pub(crate) fn feet_at(&self, t: f64) -> [(W2, f64); 2] {
        [0, 1].map(|i| {
            let mut at = (self.feet[i], 0.0);
            for w in self.swings.iter().filter(|w| w.foot == i && t >= w.t0) {
                let u = ((t - w.t0) / (w.t1 - w.t0).max(1e-6)).clamp(0.0, 1.0);
                let e = u * u * (3.0 - 2.0 * u);
                at = (
                    [
                        w.from[0] + (w.to[0] - w.from[0]) * e,
                        w.from[1] + (w.to[1] - w.from[1]) * e,
                    ],
                    4.0 * u * (1.0 - u),
                );
            }
            at
        })
    }
}

/// GUITAR SMASH.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Smash {
    pub(crate) t0: f64,
    /// When the ring broke, and over which place of the gap the enemy hangs.
    pub(crate) smash: Option<(f64, W2, W2)>,
    pub(crate) strings: Vec<f64>,
    pub(crate) clap: Option<(f64, W2)>,
    pub(crate) out: Option<(f64, W2, W2, f64)>,
    pub(crate) end: f64,
}

/// The whole fight.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Story {
    pub(crate) beat: f64,
    /// When FIGHT! lands.
    pub(crate) t_fight: f64,
    pub(crate) poses: Vec<Pose>,
    pub(crate) bolts: Vec<Bolt>,
    pub(crate) slams: Vec<(f64, W2)>,
    pub(crate) squares: Vec<Square>,
    pub(crate) stilts: Vec<Stilts>,
    pub(crate) smash: Option<Smash>,
    /// The K.O.: no move goes on after it.
    pub(crate) over: f64,
}

fn w2(e: &Event, i: usize) -> W2 {
    [e.f(i), e.f(i + 1)]
}

impl Story {
    /// Reads fighter `k`'s events (an event's own numbers start at index 3).
    #[allow(clippy::too_many_lines)]
    pub(crate) fn of(rec: &Recording, k: usize, t_fight: f64, beat: f64) -> Story {
        let mut s = Story {
            beat,
            t_fight,
            over: f64::INFINITY,
            ..Story::default()
        };
        // (a move begins on a beat, its event up to an engine step beside it)
        let on = |t: f64| t_fight + ((t - t_fight) / beat).round() * beat;
        for e in rec.events.iter().filter(|e| e.who() == Some(k)) {
            let (t, kind) = (e.t, e.kind.as_str());
            if !kind.starts_with("el") {
                continue;
            }
            match kind {
                "el_pose" => s.poses.push(Pose {
                    t,
                    doing: e.i(3),
                    look: e.f(4),
                    step: e.f(5),
                    side: e.f(6),
                    me_z: e.f(7),
                    does: e.i(8),
                    foe_z: e.f(9),
                }),
                "el_catch" => {
                    if let Some(b) = s.bolts.last_mut() {
                        b.end = b.end.min(t);
                    }
                    s.bolts.push(Bolt {
                        n: e.i(3),
                        t: on(t),
                        wait: e.i(4),
                        long: e.i(5) == 1,
                        lands: e.f(6),
                        due: e.f(7),
                        aim: None,
                        plant: None,
                        dud: None,
                        boom: None,
                        end: f64::INFINITY,
                    });
                }
                "el_slam" => s.slams.push((t, w2(e, 3))),
                "ela_mark" => s.squares.push(Square {
                    t0: on(t),
                    c: w2(e, 3),
                    locked: e.f(5),
                    clank: None,
                    plan: None,
                    edges: Vec::new(),
                    pop: None,
                    under: None,
                    itself: None,
                    whumps: Vec::new(),
                    round: None,
                    end: f64::INFINITY,
                }),
                "elb_rise" => s.stilts.push(Stilts {
                    t0: on(t),
                    feet: [w2(e, 3), w2(e, 5)],
                    swings: Vec::new(),
                    fence: None,
                    sit: None,
                    end: f64::INFINITY,
                }),
                "elc_dark" => {
                    s.smash = Some(Smash {
                        t0: on(t),
                        smash: None,
                        strings: Vec::new(),
                        clap: None,
                        out: None,
                        end: f64::INFINITY,
                    });
                }
                _ => {
                    s.of_bolt(e);
                    s.of_square(e);
                    s.of_stilts(e);
                    s.of_smash(e);
                }
            }
        }
        // a bolt that was cut off ends when the Electric turns to something else
        for i in 0..s.bolts.len() {
            let b = &s.bolts[i];
            if b.boom.is_none() {
                let from = b.t + 0.1;
                let off = s
                    .poses
                    .iter()
                    .find(|p| p.t > from && !(doing::HOLDS..=doing::DUD).contains(&p.doing))
                    .map_or(f64::INFINITY, |p| p.t);
                s.bolts[i].end = s.bolts[i].end.min(off);
            }
        }
        s
    }

    fn of_bolt(&mut self, e: &Event) {
        let n = if e.kind.starts_with("el_") && e.kind != "el_slam" {
            e.i(3)
        } else {
            -1
        };
        let Some(b) = self.bolts.last_mut() else { return };
        match e.kind.as_str() {
            "el_aim" => b.aim = Some((e.t, e.i(4) == 1, w2(e, 5))),
            "el_plant" => {
                b.plant = Some(Plant {
                    t: e.t,
                    how: e.i(4),
                    at: w2(e, 5),
                    reach: e.f(8),
                });
            }
            "el_dud" if b.n == n => b.dud = Some((b.due, w2(e, 4))),
            "el_hang" if b.n == n => b.due = e.f(4),
            "el_thunder" => {
                b.end = e.t;
                b.boom = Some(Boom {
                    t: e.t,
                    at: w2(e, 4),
                    wait: e.i(6),
                    long: e.i(7) == 1,
                    reach: e.f(8),
                    on_foe: e.i(9) == 1,
                    on_me: e.i(10) == 1,
                    late: e.i(11) == 1,
                    post: e.i(12) == 1,
                    seam: e.i(13) == 1,
                    way: w2(e, 14),
                });
            }
            _ => {}
        }
    }

    fn of_square(&mut self, e: &Event) {
        let Some(q) = self.squares.last_mut() else { return };
        match e.kind.as_str() {
            "ela_lock" => q.c = w2(e, 3),
            "ela_clank" => {
                q.c = w2(e, 3);
                q.clank = Some((e.t, e.i(5) == 1));
            }
            "ela_cube" => {
                q.plan = Some(Plan {
                    c: w2(e, 3),
                    edge: e.f(5),
                    first: w2(e, 6),
                    shove: w2(e, 8),
                    n: e.i(10),
                    room: e.f(11),
                });
            }
            "ela_edge" => q.edges.push((e.t, w2(e, 4), w2(e, 6))),
            "ela_pop" => {
                q.pop = Some((e.t, w2(e, 3), w2(e, 5)));
                q.end = e.t;
            }
            "ela_under" => q.under = Some(e.t),
            "ela_self" => q.itself = Some(e.t),
            "ela_whump" => q.whumps.push((e.t, w2(e, 3))),
            "ela_round" => {
                q.round = Some((e.t, w2(e, 3)));
                q.end = e.t;
            }
            "ela_off" => q.end = e.t,
            _ => {}
        }
    }

    fn of_stilts(&mut self, e: &Event) {
        let Some(q) = self.stilts.last_mut() else { return };
        match e.kind.as_str() {
            "elb_foot" => q.swings.push(Swing {
                foot: e.i(3).clamp(0, 1) as usize,
                from: w2(e, 4),
                to: w2(e, 6),
                t0: e.f(8),
                t1: e.f(9),
                n: e.i(10),
                hit: false,
            }),
            "elb_tap" => {
                let n = e.i(6);
                if let Some(w) = q.swings.iter_mut().find(|w| w.n == n) {
                    w.hit = e.i(7) == 1;
                }
            }
            "elb_fence" => q.fence = Some((e.t, w2(e, 3), e.i(5) == 1, e.i(6) == 1)),
            "elb_sit" => q.sit = Some((e.t, w2(e, 3), e.i(5) == 1)),
            "elb_off" => q.end = e.t,
            _ => {}
        }
    }

    fn of_smash(&mut self, e: &Event) {
        let Some(q) = self.smash.as_mut() else { return };
        match e.kind.as_str() {
            "elc_smash" => q.smash = Some((e.t, w2(e, 3), w2(e, 5))),
            "elc_string" => q.strings.push(e.t),
            "elc_clap" => {
                let at = w2(e, 3);
                q.clap = Some((e.t, at));
                // (the halves clap like a thunder: the biggest there is)
                self.bolts.push(Bolt {
                    n: -2,
                    t: e.t,
                    wait: 0,
                    long: true,
                    lands: e.t,
                    due: e.t,
                    aim: None,
                    plant: None,
                    dud: None,
                    boom: Some(Boom {
                        t: e.t,
                        at,
                        wait: 0,
                        long: true,
                        reach: 0.0,
                        on_foe: true,
                        on_me: false,
                        late: false,
                        post: false,
                        seam: true,
                        way: [0.0, 1.0],
                    }),
                    end: e.t,
                });
            }
            "elc_out" => q.out = Some((e.t, w2(e, 3), w2(e, 5), e.f(7))),
            "elc_end" => q.end = e.t,
            _ => {}
        }
    }

    /// How both stand at `t`.
    pub(crate) fn pose(&self, t: f64) -> Pose {
        let i = self.poses.partition_point(|p| p.t <= t);
        let Some(a) = self.poses.get(i.saturating_sub(1)) else {
            return Pose::default();
        };
        let Some(b) = self.poses.get(i).filter(|b| i > 0 && b.t - a.t < 0.2) else {
            return *a;
        };
        let u = ((t - a.t) / (b.t - a.t).max(1e-9)).clamp(0.0, 1.0);
        let turn = (b.look - a.look + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
        let mix = |a: f64, b: f64| a + (b - a) * u;
        Pose {
            t,
            look: a.look + turn * u,
            step: if b.side == a.side { mix(a.step, b.step) } else { a.step },
            me_z: if b.doing == a.doing {
                mix(a.me_z, b.me_z)
            } else {
                a.me_z
            },
            foe_z: if b.does == a.does {
                mix(a.foe_z, b.foe_z)
            } else {
                a.foe_z
            },
            ..*a
        }
    }

    /// Beats since `t0`.
    pub(crate) fn b(&self, t: f64, t0: f64) -> f64 {
        (t - t0) / self.beat
    }

    /// The bolt there is at `t`: caught, and its thunder not over.
    pub(crate) fn bolt(&self, t: f64) -> Option<&Bolt> {
        self.bolts.iter().rev().find(|b| b.t <= t).filter(|b| t < b.end)
    }

    /// The last thunder by `t`.
    pub(crate) fn boom(&self, t: f64) -> Option<&Boom> {
        self.bolts
            .iter()
            .rev()
            .filter_map(|b| b.boom.as_ref())
            .find(|b| b.t <= t)
    }

    /// The box and the cube under way at `t`, and how many beats.
    pub(crate) fn square(&self, t: f64) -> Option<(&Square, f64)> {
        self.squares
            .iter()
            .rev()
            .find(|q| q.t0 <= t)
            .map(|q| (q, self.b(t, q.t0)))
            .filter(|(q, b)| t < q.end && t <= self.over && *b < cube::END + 0.5)
    }

    pub(crate) fn legs(&self, t: f64) -> Option<(&Stilts, f64)> {
        self.stilts
            .iter()
            .rev()
            .find(|q| q.t0 <= t)
            .map(|q| (q, self.b(t, q.t0)))
            .filter(|(q, b)| t < q.end && t <= self.over && *b < legs::END)
    }

    pub(crate) fn split(&self, t: f64) -> Option<(&Smash, f64)> {
        self.smash
            .as_ref()
            .map(|q| (q, self.b(t, q.t0)))
            .filter(|(q, b)| *b >= 0.0 && t < q.end && t <= self.over && *b < smash::END + 0.5)
    }

    /// The dud it is looking at, or still wears the soot of: beats since its thunder did not come.
    pub(crate) fn dud(&self, t: f64) -> Option<(&Bolt, f64)> {
        self.bolts
            .iter()
            .rev()
            .find_map(|q| q.dud.filter(|d| d.0 <= t).map(|d| (q, self.b(t, d.0))))
            .filter(|(q, b)| *b < dud::CLEAN && (*b < dud::LATE + 0.05 || q.boom.is_some_and(|b| b.on_me)))
    }
}
