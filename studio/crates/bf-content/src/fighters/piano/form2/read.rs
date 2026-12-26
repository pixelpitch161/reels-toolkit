//! What the fight says about the second form's PIANO, read once from its events: where everybody is thirty times a second
//! ([`Poses`]), its tunes, its notes, its hammers, what has hit it.

use bf_core::event::Event;
use bf_core::show::HITSTOP;
use bf_picture::ring::PictureCtx;

use super::super::ending::{Ending, Kind};
use super::super::keys;
use super::board::{W2, lerp, ss};
use super::rows::Keys;
use super::{boom, finale, sticks};

/// What the enemy does (`bf_sim::brain::piano::Is`).
pub(super) mod is {
    pub(crate) const FLIES: i64 = 1;
    pub(crate) const PINCHED: i64 = 2;
    pub(crate) const INSIDE: i64 = 3;
    pub(crate) const SEAT: i64 = 4;
    pub(crate) const BLOWN: i64 = 5;
}

/// How long after a K.O. what it was in the middle of is gone (seconds).
const BREAKS: f64 = 0.7;

/// How it does not dare (`bf_sim::brain::piano::tune::HOLES`); 6: it dares; 7: the tune of RIGHT NOTE.
pub(super) const DARES: i64 = 6;
pub(super) const RIGHT: i64 = 7;

/// `pn_pose`: heights in ring units.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Pose {
    pub(super) t: f64,
    pub(super) up: f64,
    pub(super) foe_up: f64,
    pub(super) foe_turn: f64,
    pub(super) foe_is: i64,
    pub(super) big: f64,
    /// 1 it is dazed, 2 somebody has hold of it.
    pub(super) bound: i64,
    /// Which note of its road it is at (-1: there is none).
    pub(super) on: f64,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Poses(Vec<Pose>);

impl Poses {
    /// The times the enemy flies: from when to when.
    fn flights(&self) -> Vec<(f64, f64)> {
        let mut out: Vec<(f64, f64)> = Vec::new();
        let mut on = false;
        for p in &self.0 {
            let flies = matches!(p.foe_is, is::FLIES | is::BLOWN);
            match out.last_mut() {
                Some(f) if on && flies => f.1 = p.t,
                _ if flies => out.push((p.t, p.t)),
                _ => {}
            }
            on = flies;
        }
        out
    }

    /// How much somebody has hold of it (0 to 1): it takes a tenth of a second to come off its feet, and back onto them.
    pub(super) fn held(&self, t: f64) -> f64 {
        let mut u = 0.0;
        for i in 0..5 {
            u += f64::from(u8::from(self.at(t - 0.03 * f64::from(i)).bound == 2));
        }
        u / 5.0
    }

    /// The pose at `t`: the numbers glide from one to the next, what they do is the last one's.
    pub(super) fn at(&self, t: f64) -> Pose {
        let i = self.0.partition_point(|p| p.t <= t + 1e-9);
        let Some(a) = i.checked_sub(1).and_then(|i| self.0.get(i)).copied() else {
            return Pose::default();
        };
        let Some(b) = self.0.get(i).copied().filter(|b| b.t - a.t < 0.08) else {
            return a;
        };
        let u = ((t - a.t) / (b.t - a.t).max(1e-6)).clamp(0.0, 1.0);
        let foe_up = if (a.foe_up - b.foe_up).abs() < 2.0 {
            lerp(a.foe_up, b.foe_up, u)
        } else {
            a.foe_up
        };
        Pose {
            t,
            up: lerp(a.up, b.up, u),
            foe_up,
            foe_turn: lerp(a.foe_turn, b.foe_turn, u),
            big: lerp(a.big, b.big, u),
            on: if a.on >= 0.0 && b.on >= 0.0 {
                lerp(a.on, b.on, u)
            } else {
                a.on
            },
            ..a
        }
    }
}

/// The road of one tune: the row its keys come from, when it starts on it, when it is rolled up, its points (a key each), and
/// which side the black ones are on.
#[derive(Clone, Debug, Default)]
pub(super) struct Road {
    pub(super) row: usize,
    pub(super) t0: f64,
    pub(super) end: f64,
    pub(super) pts: Vec<W2>,
    /// Keys to a note.
    pub(super) per: usize,
    pub(super) side: f64,
}

/// Its leap through the ring to the enemy.
#[derive(Clone, Copy, Debug)]
pub(super) struct Leap {
    pub(super) t0: f64,
    pub(super) t1: f64,
}

/// One tune, its hole and its stamp.
#[derive(Clone, Copy, Debug)]
pub(super) struct Round {
    pub(super) t0: f64,
    pub(super) stage: i64,
    pub(super) row: usize,
    /// When the tune is over, when it stamps.
    pub(super) end: f64,
    pub(super) stamp: f64,
    /// When the round is over, or something stopped it.
    pub(super) over: f64,
    pub(super) how: i64,
    pub(super) hole: Option<f64>,
    pub(super) leap: Option<Leap>,
    /// The key it stamped; where, and which way that one's hammer goes.
    pub(super) stamped: Option<i64>,
    pub(super) aim: Option<(W2, W2)>,
    /// When it leaves for its next row.
    pub(super) goes: Option<f64>,
}

/// A note: whose key, on which row, of which round (none: a special's); which one of its road's (none: that row plays it by
/// itself); and if that was on the enemy's head, where that was.
#[derive(Clone, Copy, Debug)]
pub(super) struct Note {
    pub(super) t: f64,
    pub(super) key: i64,
    pub(super) row: usize,
    pub(super) round: Option<usize>,
    pub(super) midi: i64,
    pub(super) step: Option<usize>,
    pub(super) head: Option<W2>,
}

/// A hammer in the air: 0 a note's, 1 the wrong note's, 2 the C of RIGHT NOTE, 3 the A it dares to play.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ham {
    pub(super) id: i64,
    /// Its row; none: it comes from the road.
    pub(super) row: Option<usize>,
    pub(super) key: i64,
    pub(super) kind: i64,
    pub(super) a: W2,
    pub(super) b: W2,
    pub(super) t0: f64,
    pub(super) t1: f64,
    /// 0 it ran out over the ropes, 1 it hit, 2 it only caught them with the handle, 3 it broke on a shield.
    pub(super) how: i64,
    pub(super) low: bool,
}

/// The keylid that shuts on whoever stands on the keys.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lid {
    pub(super) row: usize,
    pub(super) s: f64,
    pub(super) t0: f64,
    pub(super) snap: f64,
}

/// CHOPSTICKS: where the tips are thirty times a second (when, their middle, how far apart, how high), its taps, and what
/// comes of them.
#[derive(Clone, Debug, Default)]
pub(super) struct Sticks {
    pub(super) t0: f64,
    pub(super) beat: f64,
    /// The row the two keys come from.
    pub(super) row: usize,
    pub(super) at: Vec<(f64, W2, f64, f64)>,
    pub(super) taps: Vec<f64>,
    pub(super) grip: Option<f64>,
    pub(super) dunks: Vec<(f64, W2)>,
    pub(super) slip: Option<f64>,
    /// When they clap together, whether somebody is between them; when they flick them away, which way.
    pub(super) clap: Option<(f64, bool)>,
    pub(super) flick: Option<(f64, W2)>,
    /// When it hops off them.
    pub(super) off: f64,
    pub(super) end: f64,
}

impl Sticks {
    /// The K.O. at `ko` comes in the middle of it: it lets go of them.
    fn breaks_off(&mut self, ko: f64) {
        self.end = ko + BREAKS;
        self.off = self.off.min(ko);
        self.at.retain(|a| a.0 <= ko);
        self.taps.retain(|a| *a <= ko);
    }
}

/// INSIDE JOB: its claps (when, whether that one got them), the keys that go down by themselves, the bump nobody has played.
#[derive(Clone, Debug, Default)]
pub(super) struct Job {
    pub(super) t0: f64,
    pub(super) claps: Vec<(f64, bool)>,
    pub(super) keys: Vec<(f64, i64)>,
    pub(super) knock: Option<f64>,
    pub(super) look: Option<f64>,
    pub(super) push: Option<f64>,
    pub(super) shivers: Vec<(f64, i64)>,
    pub(super) pop: Option<(f64, W2)>,
    pub(super) end: f64,
}

/// A key of its row on its way down again: when it is seen, where and when it lands, whether it is meant for somebody.
#[derive(Clone, Copy, Debug)]
pub(super) struct Plank {
    pub(super) t0: f64,
    pub(super) at: W2,
    pub(super) t1: f64,
    pub(super) meant: bool,
}

/// RIGHT NOTE: its tune is the round `round`; the enemy on the red key, and what happens to that.
#[derive(Clone, Debug, Default)]
pub(super) struct Right {
    pub(super) t0: f64,
    pub(super) round: usize,
    pub(super) row: usize,
    pub(super) thrown: Option<f64>,
    pub(super) sit: Option<f64>,
    pub(super) sinks: [Option<f64>; 2],
    pub(super) shut: Option<f64>,
    /// It goes itself: from when to when.
    pub(super) jump: Option<(f64, f64)>,
    /// The A; whether somebody sat on it.
    pub(super) boom: Option<(f64, bool)>,
    pub(super) land: Option<(f64, W2)>,
    pub(super) planks: Vec<Plank>,
    pub(super) end: f64,
}

/// A blow it has taken.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hit {
    pub(super) t: f64,
    pub(super) at: W2,
    pub(super) big: bool,
}

/// All of it.
#[derive(Clone, Debug, Default)]
pub(super) struct Data {
    pub(super) beat: f64,
    pub(super) bell: f64,
    pub(super) ko: f64,
    pub(super) poses: Poses,
    pub(super) open: [Option<f64>; 2],
    pub(super) rounds: Vec<Round>,
    pub(super) roads: Vec<Road>,
    pub(super) notes: Vec<Note>,
    pub(super) hammers: Vec<Ham>,
    pub(super) lids: Vec<Lid>,
    pub(super) hits: Vec<Hit>,
    /// The A was played: the bundle went off.
    pub(super) boom: Option<f64>,
    /// When it played the A again, now that it dares to.
    pub(super) dares: Vec<f64>,
    pub(super) sticks: Vec<Sticks>,
    pub(super) jobs: Vec<Job>,
    pub(super) right: Option<Right>,
    /// The row it plays first.
    pub(super) first: usize,
    /// The A of the ending, when it goes off then (by the clock of the effects, which stands still at the K.O.).
    pub(super) last: Option<f64>,
    /// The enemy's flights.
    pub(super) flights: Vec<(f64, f64)>,
    pub(super) ending: Ending,
}

/// The wrong note: the key, and the one half a step away.
pub(super) fn sour(key: i64) -> [i64; 2] {
    match key {
        keys::B => [keys::B, keys::C],
        keys::C => [keys::C, keys::CS],
        keys::D => [keys::D, keys::DS],
        keys::E => [keys::E, keys::DS],
        keys::F => [keys::F, keys::FS],
        _ => [keys::G, keys::FS],
    }
}

impl Data {
    pub(super) fn of(p: &PictureCtx, k: usize) -> Data {
        let g = &p.show.grid;
        let mut d = Data {
            beat: g.beat,
            bell: g.t_fight,
            ko: p.t_ko,
            ending: Ending::of(&p.show, &p.rec.events, k),
            ..Data::default()
        };
        for e in &p.rec.events {
            if e.who() == Some(k) {
                d.own(e);
            } else if e.who() == Some(1 - k) && e.kind == "hit" && e.i(3) == k as i64 {
                d.hits.push(Hit {
                    t: e.t,
                    at: [e.f(5), e.f(6)],
                    big: e.f(4) >= 4.0,
                });
            }
        }
        // the first row lies there before the bell: it plays the count-in on it
        let first = usize::from(d.open[1].is_some_and(|t| d.open[0].is_none_or(|u| t < u)));
        d.first = first;
        if let Some(t) = &mut d.open[first]
            && *t < d.bell + 0.5 * d.beat
        {
            *t = d.bell - 3.15 * d.beat;
        }
        // and in the end somebody goes down that one
        let end = &mut d.open[finale::ROW];
        *end = Some(end.unwrap_or(f64::MAX).min(d.ko + 0.5));
        // what the K.O. comes in the middle of does not go on: the road is rolled up, the sticks fall, the lid flies open
        for r in &mut d.roads {
            r.end = r.end.min(d.ko);
        }
        for c in d.sticks.iter_mut().filter(|c| c.end > d.ko) {
            c.breaks_off(d.ko);
        }
        for j in d.jobs.iter_mut().filter(|j| j.end > d.ko) {
            j.end = d.ko + BREAKS;
            if j.claps.iter().any(|c| c.1) && j.pop.is_none() {
                j.pop = Some((d.ko, [0.0; 2]));
            }
        }
        d.last = matches!(d.ending.kind, Kind::Cat | Kind::Dares).then_some(d.ending.a - HITSTOP);
        d.flights = d.poses.flights();
        if let Some((a, b)) = d.right.as_ref().and_then(|r| r.thrown.zip(r.sit)) {
            d.flights.push((a, b));
        }
        d
    }

    /// How far the enemy has turned over in its flight at `t` (radians): whole turns, so it comes down as it was.
    pub(super) fn tumbles(&self, t: f64) -> f64 {
        let Some(&(a, b)) = self.flights.iter().find(|f| t > f.0 && t < f.1) else {
            return 0.0;
        };
        let n = ((b - a) / 0.42).round().max(1.0);
        bf_core::dmath::TAU * n * (t - a) / (b - a)
    }

    /// The INSIDE JOB under way at `t`.
    pub(super) fn grand(&self, t: f64) -> Option<&Job> {
        let j = self.jobs.iter().rfind(|j| t >= j.t0)?;
        (t < j.end + 0.4 && self.big(t) > 0.03).then_some(j)
    }

    /// How far it has swollen up to a grand piano at `t`; after a K.O. it goes down again.
    pub(super) fn big(&self, t: f64) -> f64 {
        self.poses.at(t).big * (1.0 - ss(self.ko + 0.25, self.ko + BREAKS, t))
    }

    /// The CHOPSTICKS under way at `t`.
    pub(super) fn waltz(&self, t: f64) -> Option<&Sticks> {
        self.sticks.iter().find(|s| sticks::seen(s, t))
    }

    /// Whether the enemy is shut in at `t`.
    pub(super) fn inside(&self, t: f64) -> bool {
        self.poses.at(t).foe_is == is::INSIDE
            && self
                .jobs
                .iter()
                .any(|j| j.claps.iter().any(|c| c.1 && t >= c.0 + 0.02) && j.pop.is_none_or(|p| t < p.0) && t < j.end)
    }

    fn own(&mut self, e: &Event) {
        let row = |i: usize| e.i(i).clamp(0, 1) as usize;
        match e.kind.as_str() {
            "pn_pose" => self.poses.0.push(Pose {
                t: e.t,
                up: e.f(4),
                foe_up: e.f(5),
                foe_turn: e.f(6),
                foe_is: e.i(7),
                big: e.f(8),
                bound: e.i(9),
                on: e.f(10),
            }),
            "pn_road" => {
                let n = (e.fields.len() - 3) / 2;
                self.roads.push(
                    Road {
                        row: row(3),
                        t0: e.t,
                        end: f64::INFINITY,
                        pts: (0..n).map(|i| [e.f(5 + 2 * i), e.f(6 + 2 * i)]).collect(),
                        per: e.i(4).max(1) as usize,
                        side: 1.0,
                    }
                    .sided(),
                );
            }
            "pn_rolled" => {
                if let Some(r) = self.roads.last_mut() {
                    r.end = r.end.min(e.t);
                }
            }
            "pn_head" => {
                if let Some(n) = self.notes.last_mut() {
                    n.head = Some([e.f(3), e.f(4)]);
                }
            }
            "pn_open" => self.open[row(3)] = Some(e.t),
            "pn_round" => self.rounds.push(Round {
                t0: e.t,
                stage: e.i(4),
                row: row(5),
                end: e.f(6),
                stamp: e.f(7),
                over: e.f(8),
                how: e.i(9),
                hole: None,
                leap: None,
                stamped: None,
                aim: None,
                goes: None,
            }),
            "pn_note" => {
                let round = self.rounds.len().checked_sub(1);
                self.notes.push(Note {
                    t: e.t,
                    key: e.i(4),
                    row: row(5),
                    round,
                    midi: e.i(6),
                    step: usize::try_from(e.i(9)).ok(),
                    head: None,
                });
            }
            "pn_ham" => {
                let low = self
                    .notes
                    .last()
                    .is_some_and(|n| (n.t - e.t).abs() < 1e-6 && n.midi < 66);
                self.hammers.push(Ham {
                    id: e.i(3),
                    row: (e.i(4) < 2).then(|| row(4)),
                    key: e.i(5),
                    kind: e.i(6),
                    a: [e.f(7), e.f(8)],
                    b: [e.f(7), e.f(8)],
                    t0: e.t,
                    t1: e.t,
                    how: 0,
                    low,
                });
            }
            "pn_end" => {
                let id = e.i(3);
                if let Some(h) = self.hammers.iter_mut().rev().find(|h| h.id == id) {
                    h.b = [e.f(4), e.f(5)];
                    h.t1 = e.t;
                    h.how = e.i(6);
                }
            }
            "pn_lid" => self.lids.push(Lid {
                row: row(3),
                s: e.f(4),
                t0: e.t,
                snap: e.f(5),
            }),
            "pn_a" => {
                self.boom = Some(e.t);
                if let Some(r) = &mut self.right {
                    r.boom = Some((e.t, e.i(5) == 1));
                }
            }
            "pn_dare" => self.dares.push(e.t),
            kind if kind.starts_with("pnc_") => self.stick(e),
            kind if kind.starts_with("pnj_") => self.job(e),
            kind if kind.starts_with("pnr_") => self.righted(e),
            kind => {
                let Some(r) = self.rounds.last_mut() else { return };
                match kind {
                    "pn_hole" => r.hole = Some(e.t),
                    "pn_leap" => {
                        r.leap = Some(Leap { t0: e.f(5), t1: e.f(6) });
                    }
                    "pn_stamp" => {
                        r.stamped = Some(e.i(4));
                        r.aim = Some(([e.f(5), e.f(6)], [e.f(7), e.f(8)]));
                        r.stamp = e.t;
                    }
                    "pn_row" => r.goes = Some(e.t),
                    "pn_drop" => r.over = r.over.min(e.t),
                    _ => {}
                }
            }
        }
    }

    fn stick(&mut self, e: &Event) {
        if e.kind == "pnc_start" {
            self.sticks.push(Sticks {
                t0: e.t,
                beat: self.beat,
                row: e.i(3).clamp(0, 1) as usize,
                off: f64::INFINITY,
                end: f64::INFINITY,
                ..Sticks::default()
            });
        }
        let Some(s) = self.sticks.last_mut() else { return };
        match e.kind.as_str() {
            "pnc_at" => s.at.push((e.t, [e.f(3), e.f(4)], e.f(5), e.f(6))),
            "pnc_tap" => s.taps.push(e.t),
            "pnc_grip" => s.grip = Some(e.t),
            "pnc_dunk" => s.dunks.push((e.t, [e.f(3), e.f(4)])),
            "pnc_slip" => s.slip = Some(e.t),
            "pnc_clap" => s.clap = Some((e.t, e.i(5) == 1)),
            "pnc_flick" => s.flick = Some((e.t, [e.f(5), e.f(6)])),
            "pnc_off" => s.off = e.t,
            "pnc_end" => s.end = e.t,
            _ => {}
        }
    }

    fn job(&mut self, e: &Event) {
        if e.kind == "pnj_start" {
            self.jobs.push(Job {
                t0: e.t,
                end: f64::INFINITY,
                ..Job::default()
            });
        }
        let Some(j) = self.jobs.last_mut() else { return };
        match e.kind.as_str() {
            "pnj_open" => j.claps.push((e.f(3), false)),
            "pnj_clap" => {
                if let Some(c) = j.claps.last_mut() {
                    *c = (e.t, e.i(5) == 1);
                }
            }
            "pnj_key" => j.keys.push((e.t, e.i(4))),
            "pnj_knock" => j.knock = Some(e.t),
            "pnj_look" => j.look = Some(e.t),
            "pnj_push" => j.push = Some(e.t),
            "pnj_shiver" => j.shivers.push((e.t, e.i(4))),
            "pnj_pop" => j.pop = Some((e.t, [e.f(5), e.f(6)])),
            "pnj_end" => j.end = e.t,
            _ => {}
        }
    }

    fn righted(&mut self, e: &Event) {
        if e.kind == "pnr_start" {
            let row = e.i(3).clamp(0, 1) as usize;
            self.right = Some(Right {
                t0: e.t,
                round: self.rounds.len(),
                row,
                end: f64::INFINITY,
                ..Right::default()
            });
            self.rounds.push(Round {
                t0: e.t,
                stage: 1,
                row,
                end: e.t + 4.0 * self.beat,
                stamp: f64::INFINITY,
                over: f64::INFINITY,
                how: RIGHT,
                hole: None,
                leap: None,
                stamped: None,
                aim: None,
                goes: None,
            });
        }
        let Some(r) = &mut self.right else { return };
        match e.kind.as_str() {
            "pnr_thrown" => r.thrown = Some(e.t),
            "pnr_sit" => r.sit = Some(e.t),
            "pnr_sink" => r.sinks[usize::from(e.i(3) > 1)] = Some(e.t),
            "pnr_shut" => r.shut = Some(e.t),
            "pnr_jump" => r.jump = Some((e.f(3), e.f(4))),
            "pnr_land" => r.land = Some((e.t, [e.f(3), e.f(4)])),
            "pnr_plank" => r.planks.push(Plank {
                t0: e.t,
                at: [e.f(4), e.f(5)],
                t1: e.f(6),
                meant: e.i(8) == 1,
            }),
            "pnr_end" => {
                r.end = e.t;
                if let Some(q) = self.rounds.get_mut(r.round) {
                    q.over = e.t;
                }
            }
            _ => {}
        }
    }

    /// Whether it is black with soot at `t`.
    pub(super) fn sooty(&self, t: f64) -> bool {
        self.bang(t).is_some_and(|b| t >= b + 0.1)
    }

    /// How dark and quiet it is while it does not dare (0 to 1): from when its foot hangs over the red key until it leaps away.
    pub(super) fn hush(&self, t: f64) -> f64 {
        let over = |r: &Round| Some((r.hole?, r.leap.map_or(r.stamp, |l| l.t0).min(r.over).min(self.ko)));
        let low = self
            .right
            .as_ref()
            .and_then(|r| Some((r.sit?, r.boom.map_or(r.end, |b| b.0).min(self.ko))));
        self.rounds
            .iter()
            .filter(|r| r.how != DARES)
            .filter_map(over)
            .chain(low)
            .map(|(a, z)| ss(a, a + 0.12, t) * (1.0 - ss(z - 0.04, z + 0.06, t)))
            .fold(0.0, f64::max)
    }

    /// When the bundle went off, if it has by `t`: in the fight, or in the end.
    pub(super) fn bang(&self, t: f64) -> Option<f64> {
        [self.last, self.boom].into_iter().flatten().find(|b| t >= *b)
    }

    /// The keys of row `row` at `t`, as its tunes have them.
    pub(super) fn keys(&self, row: usize, t: f64) -> Keys {
        let mut k = Keys::default();
        let Some(t0) = self.open[row].filter(|&t0| t >= t0 - UNFOLD) else {
            return k;
        };
        // (its teeth come down one after the other, a little before they are needed)
        k.open = 6.0 * ((t - t0 + UNFOLD) / (0.8 * UNFOLD)).min(1.0);
        // (and they are not there while they are the road)
        for r in self.roads.iter().filter(|r| r.row == row) {
            k.open *= 1.0 - r.lent(t);
        }
        k.soot = self.sooty(t);
        let mut press = |key: i64, t0: f64, hold: f64| {
            let d = ss(t0 - 0.05, t0, t) * (1.0 - ss(t0 + hold, t0 + hold + 0.08, t));
            let at = &mut k.down[key as usize];
            *at = at.max(d);
        };
        let from = self.notes.partition_point(|n| n.t < t - 1.0);
        for n in self.notes[from..].iter().take_while(|n| n.t < t + 0.1) {
            if n.row == row && n.step.is_none() {
                press(n.key, n.t, 0.16);
            }
        }
        if row == self.first {
            // the count-in: D# E D#
            for (x, key) in [(-3.0, keys::DS), (-2.0, keys::E), (-1.0, keys::DS)] {
                press(key, self.bell + x * self.beat, 0.2);
            }
        }
        if row == finale::ROW && t > self.ko {
            for (b, key) in self.ending.way() {
                press(key, self.ending.at(b) - HITSTOP, 0.32);
            }
        }
        for s in &self.sticks {
            if s.row != row {
                continue;
            }
            for (i, key) in sticks::TAKEN.into_iter().enumerate() {
                let (t0, t1) = (s.t0 + 0.05 * i as f64, s.off + 0.32 + 0.05 * i as f64);
                if t >= t0 && t < t1 {
                    k.gone[key as usize] = true;
                } else if t >= t1 && t < t1 + 0.3 {
                    // they fall back into their places
                    let u = ((t - t1 - 0.12) / 0.18).max(0.0);
                    k.lift[key as usize] = 5.0 * (1.0 - u * u);
                }
            }
        }
        if boom::blown_row(self) == Some(row) {
            for key in keys::B..=keys::FS {
                let (gone, lift) = boom::blown(self, key, t);
                k.gone[key as usize] |= gone;
                k.lift[key as usize] += lift;
            }
        }
        for r in &self.rounds {
            if r.row != row {
                continue;
            }
            let holds = r.hole.filter(|_| r.how != DARES);
            if holds.is_some_and(|h| t > h + 0.1 && t < r.leap.map_or(r.stamp, |l| l.t0)) && t < r.over {
                // it is afraid, and so are its teeth
                k.chatter = Some((t * 4.0 / self.beat).floor() as i64 % 2);
            }
        }
        if let Some(r) = self.right.as_ref().filter(|r| r.row == row)
            && r.sit.is_some_and(|s| t > s)
            && r.boom.is_none_or(|b| t < b.0)
        {
            k.chatter = Some((t * 4.0 / self.beat).floor() as i64 % 2);
        }
        k
    }
}

/// Seconds its teeth take to lie down on a rope.
pub(super) const UNFOLD: f64 = 0.34;
