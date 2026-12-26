//! The director: turns a recorded fight ([`Match`]) into the cue sheet the picture plays ([`Cues`]). Each turn becomes
//! one [`Act`]: its steps, its strike, whom that hits and where they slide. Where a move or the crowd sends somebody
//! some other way, that is a [`Jump`] beside it; and who misses a turn, is hurt by something on the stage or is healed
//! gets a [`Moment`].
//!
//! The record plays a turn to its end before the next one starts, but on the screen a turn is one bar: the next fighter sets
//! off on the beat after a big beat, while late hits of the strike before still land. So the director keeps one time line for
//! each fighter ([`Track`]), on which nothing starts before the last thing is over, and finds the few steps and hits that
//! would run into each other another moment close by.
//!
//! Everything here is counted in the video's beats; [`Cues`] has seconds ([`in_seconds`]).

use bf_core::dmath;
use bf_dive::record::{Cause, Event, How, Match, Turn, Way, What};

use super::cue::{Act, Carry, Cues, Exit, Extras, Flare, Hit, Jump, Keys, Moment, Sq, Step};
use super::fighters::{ease, ease_out, hop_s, slide_s};
use super::geo::Geo;
use crate::camera::V3;

/// A place on the stage or beside it: a column and a row.
type Spot = (f64, f64);

/// What the picture plays of the fight `m` on the stage `geo`; `rings`: each fighter's ring colour, its side's.
pub fn direct(m: &Match, geo: &Geo, rings: &[V3]) -> Cues {
    let mut show = Show::new(m, geo, rings);
    for turn in &m.turns {
        show.play(turn);
    }
    show.moments();
    show.hurts();
    show.told();
    in_seconds(show.done(), m.clock.beat())
}

/// How long somebody's way takes at least when the next one cuts it short, in beats.
const SHORT: f64 = 0.12;
/// How far apart the steps of somebody are that has no time for them: a thirty-second note, in beats.
const NOTE: f64 = 0.125;
/// How long somebody takes who makes room for another, in beats, and how high it hops, in squares.
const MAKES_ROOM: (f64, f64) = (0.35, 0.08);
/// Somebody knocked out leaves the stage this long after the hit, or once it has slid where the hit sends it, for which it
/// takes this much of the usual time; and is in the crowd's hands this long after the hit, flying for this long at least.
const LEAVES: f64 = 0.12;
const SLIDES: f64 = 0.7;
const LANDS: f64 = 1.5;
const FLIES: f64 = 1.1;
/// How far under its place on the floor a ball lies on the crowd's hands, in floor units.
const HANDS: f64 = -27.0;
/// How many squares round each winner stay free of those who are out, where there is another place for them.
const ALONE: f64 = 2.4;
/// A fighter's ring starts to fill this long before its first step lands, or this long before its first hit when it stands...
const RING_ON: (f64, f64) = (0.6, 1.5);
/// ...but no sooner than this after the strike of the turn before.
const ONE_AT_A_TIME: f64 = 0.4;

/// The stars over one that misses its turn: how long they are there, how long they take to come up and to go, in beats.
const STARS: (f64, f64, f64) = (1.3, 0.12, 0.25);
/// The colours of the moments: the stars', and that of who is healed.
const GOLD: V3 = [255.0, 214.0, 60.0];
const GREEN: V3 = [96.0, 230.0, 120.0];

/// A way somebody goes: from when until when, and from where to where.
#[derive(Clone, Copy, Debug)]
struct Leg {
    t: (f64, f64),
    from: Spot,
    to: Spot,
    /// It was sent there and slides to a stop; else it walks: it sets off and stops gently.
    sent: bool,
    /// Which of [`Extras::jumps`] shows it, if one does.
    jump: Option<usize>,
}

/// One fighter's time line.
#[derive(Clone, Debug)]
struct Track {
    /// Where it stands at the start.
    start: Spot,
    /// Its ways, one after the other.
    legs: Vec<Leg>,
    /// When the hits land on it.
    hits: Vec<f64>,
}

impl Track {
    /// Where it is once all of its ways so far are done.
    fn here(&self) -> Spot {
        self.legs.last().map_or(self.start, |l| l.to)
    }

    /// The same as a square.
    fn square(&self) -> Sq {
        near(self.here())
    }

    /// When they are done.
    fn free(&self) -> f64 {
        self.legs.last().map_or(f64::NEG_INFINITY, |l| l.t.1)
    }

    /// When the last hit up to beat `t` lands on it.
    fn hit(&self, t: f64) -> f64 {
        let its = self.hits.iter().copied().filter(|&h| h <= t);
        its.fold(f64::NEG_INFINITY, f64::max)
    }

    /// Where it is at beat `t`.
    fn at(&self, t: f64) -> Spot {
        let i = self.legs.partition_point(|l| l.t.0 <= t);
        let Some(l) = i.checked_sub(1).map(|i| self.legs[i]) else {
            return self.start;
        };
        let u = (t - l.t.0) / (l.t.1 - l.t.0).max(1e-9);
        let u = if l.sent { ease_out(u) } else { ease(u) };
        (l.from.0 + (l.to.0 - l.from.0) * u, l.from.1 + (l.to.1 - l.from.1) * u)
    }

    /// Goes to `to` over the beats `t`, and says when it really does. What it is still doing by then is cut short, but
    /// not under [`SHORT`]: then the new way starts later. A step (else it is `sent`) waits for the last way where
    /// there is time for it, as it is there on the beat it ends on.
    fn go(&mut self, t: (f64, f64), to: Spot, sent: bool) -> (f64, f64) {
        let (mut from, mut until) = t;
        if let Some(last) = self.legs.last_mut()
            && from < last.t.1
        {
            if !sent && last.t.1 <= until - SHORT {
                from = last.t.1;
            } else {
                from = from.max(last.t.0 + SHORT.min(last.t.1 - last.t.0));
                until = until.max(from + SHORT);
                last.t.1 = last.t.1.min(from);
            }
        }
        let here = self.here();
        self.legs.push(Leg {
            t: (from, until),
            from: here,
            to,
            sent,
            jump: None,
        });
        (from, until)
    }
}

/// The square nearest to a place.
fn near((c, r): Spot) -> Sq {
    Sq::new(c.round() as i8, r.round() as i8)
}

fn spot(s: Sq) -> Spot {
    (f64::from(s.c), f64::from(s.r))
}

/// Where those who are never knocked out stand at the end.
fn winners(m: &Match) -> Vec<Spot> {
    let mut at: Vec<Sq> = m.fighters.iter().map(|f| f.start).collect();
    for e in &m.log {
        if let What::Move { who, to, .. } = e.what {
            at[who] = to;
        }
    }
    let stands = |f: &usize| m.outs.iter().all(|o| o.who != *f);
    (0..at.len()).filter(stands).map(|f| spot(at[f])).collect()
}

/// How many squares apart two places are, a slant counting as one.
fn apart(a: Spot, b: Spot) -> f64 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

/// The squares after `a` on the straight way to `b`.
fn line(a: Sq, b: Sq) -> impl Iterator<Item = Sq> {
    let n = apart(spot(a), spot(b));
    let on = move |from: i8, to: i8, i: f64| (f64::from(from) + f64::from(to - from) * i / n).round() as i8;
    (1..=n as i8).map(move |i| Sq::new(on(a.c, b.c, f64::from(i)), on(a.r, b.r, f64::from(i))))
}

/// A hit of the fighter whose turn it is on somebody else.
#[derive(Clone, Debug)]
struct Blow {
    who: usize,
    beat: f64,
    /// The squares that one goes over, from the one it stands on, when it has to make room at the same moment.
    path: Vec<Sq>,
}

/// What happens to somebody at one time, in the order it is staged.
enum Item {
    /// A step of the one whose turn it is.
    Step(Sq),
    /// One of its blows.
    Blow(Blow),
    /// Somebody gets somewhere the way a move says.
    Sent(usize, Sq, Way),
    /// Somebody makes room for another on its square.
    MakesRoom(usize, Sq),
    /// Somebody is knocked out.
    Out(usize, usize),
}

/// The show as it is worked out, in beats.
struct Show<'m> {
    m: &'m Match,
    geo: &'m Geo,
    rings: &'m [V3],
    /// A beat in seconds.
    beat: f64,
    /// Where those who win stand at the end.
    winners: Vec<Spot>,
    tracks: Vec<Track>,
    acts: Vec<Act>,
    extras: Extras,
    outs: Vec<Exit>,
}

impl<'m> Show<'m> {
    fn new(m: &'m Match, geo: &'m Geo, rings: &'m [V3]) -> Show<'m> {
        Show {
            m,
            geo,
            rings,
            beat: m.clock.beat(),
            winners: winners(m),
            tracks: (m.fighters.iter())
                .map(|f| Track {
                    start: spot(f.start),
                    legs: Vec::new(),
                    hits: Vec::new(),
                })
                .collect(),
            acts: Vec::new(),
            extras: Extras::default(),
            outs: Vec::new(),
        }
    }

    /// The squares a move tells of as it is played.
    fn told(&mut self) {
        for e in &self.m.log {
            let (What::Comes { sq, .. } | What::Does { id: None, sq, .. }) = &e.what else {
                continue;
            };
            self.extras.told.extend(sq.iter().map(|&q| (q, e.beat)));
        }
    }

    /// The hits that no act shows: by what stands on the stage, whether by itself or in a turn it plays for a fighter, and
    /// what a move does to the very one that plays it.
    fn hurts(&mut self) {
        let shown = |sn: u32, by: usize, who: usize| who != by && self.acts.iter().any(|a| a.sn == sn && a.who == by);
        let its = |e: &Event| match e.what {
            What::Hurt { who, by, from, .. } if from == Cause::Own || !shown(e.sn, by, who) => Some((who, e.beat)),
            _ => None,
        };
        let mut hurts: Vec<(usize, f64)> = self.m.log.iter().filter_map(its).collect();
        hurts.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        hurts.dedup_by(|a, b| a.0 == b.0 && (a.1 - b.1).abs() < 1e-6);
        self.extras.hurts = hurts;
    }

    /// The colour of fighter `f`'s side.
    fn colour(&self, f: usize) -> V3 {
        self.rings.get(f).copied().unwrap_or([200.0; 3])
    }

    /// The small moments on the balls: stars over who misses its turn, a bang on whom something on the stage hurts, in
    /// the colour of whose it is, and a light round who is healed.
    fn moments(&mut self) {
        for e in &self.m.log {
            match e.what {
                What::Skip { who } => {
                    let (long, up, down) = STARS;
                    let k = Keys::span((e.beat, e.beat + long), 1.0, up, down);
                    self.extras.moments.push(Moment {
                        what: Flare::Stars,
                        who,
                        col: GOLD,
                        k,
                        size: 1.0,
                        seed: 0,
                    });
                }
                What::Hurt {
                    who,
                    by,
                    from: Cause::Own,
                    ..
                } => {
                    let col = self.colour(by);
                    self.moment(Flare::Burst, who, e.beat, col, (0.8, 0.6));
                }
                What::Heal { who, .. } => {
                    self.moment(Flare::Glow, who, e.beat, GREEN, (1.3, 1.0));
                    self.moment(Flare::Ring, who, e.beat, GREEN, (0.9, 0.6));
                }
                _ => {}
            }
        }
        let from = |m: &Moment| m.k.0.first().map_or(0.0, |p| p.0);
        self.extras.moments.sort_by(|a, b| from(a).total_cmp(&from(b)));
    }

    /// Something on fighter `who` that flares up at beat `t` and is gone `long` beats later.
    fn moment(&mut self, what: Flare, who: usize, t: f64, col: V3, (long, size): (f64, f64)) {
        self.extras.moments.push(Moment {
            what,
            who,
            col,
            k: Keys(vec![(t - 0.001, 0.0), (t, 1.0), (t + long, 0.0)]),
            size,
            seed: (7.0 * t) as u64,
        });
    }

    /// Stages one turn: everybody's ways in it, and what the fighter whose turn it is does.
    fn play(&mut self, turn: &Turn) {
        let me = turn.who;
        let log: Vec<&Event> = self.m.log.iter().filter(|e| e.sn == turn.sn).collect();
        let strike = log.iter().find_map(|e| match e.what {
            What::Strike { slot, .. } => Some((e.beat, slot)),
            _ => None,
        });
        let one = strike.map_or(turn.hit(), |s| s.0);
        let steps = log.iter().filter_map(|e| match e.what {
            What::Move { to, how: How::Step, .. } => Some((e.beat, to)),
            _ => None,
        });
        let steps = self.in_time(me, one, steps.collect());
        let (blows, ways) = self.blows(me, &log, steps);

        // everything in the order it is seen
        let mut items: Vec<(f64, Item)> = blows.into_iter().map(|b| (b.beat, Item::Blow(b))).collect();
        items.extend(ways);
        items.extend(log.iter().filter_map(|e| match e.what {
            What::Out { who, by } => Some((e.beat, Item::Out(who, by))),
            _ => None,
        }));
        items.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut walked, mut does): (Vec<Step>, Vec<Hit>) = (Vec::new(), Vec::new());
        for (t, item) in items {
            match item {
                Item::Step(to) => {
                    let hop = hop_s(self.beat) / self.beat;
                    let before = walked.last().map_or(f64::NEG_INFINITY, |s: &Step| s.t.1);
                    // (nor before the last hit on it has landed, where there is time for that)
                    let from = (t - hop).max(before).max(self.tracks[me].hit(t - SHORT));
                    let t = self.tracks[me].go((from, t), spot(to), false);
                    walked.push(Step { t, to });
                }
                Item::Blow(b) => does.push(self.hit(b)),
                Item::Sent(who, to, way) => self.sent(who, to, way, t),
                Item::MakesRoom(who, to) => self.makes_room(who, to, t),
                Item::Out(who, by) => self.out(who, by, t),
            }
        }

        if strike.is_none() && walked.is_empty() {
            return;
        }
        let start = walked.first().map_or(one - RING_ON.1, |s| s.t.1.min(one) - RING_ON.0);
        let before = self.acts.last().map_or(f64::NEG_INFINITY, |a| a.t_one + ONE_AT_A_TIME);
        self.acts.push(Act {
            sn: turn.sn,
            who: me,
            t_start: start.max(before).min(one - SHORT),
            t_one: one,
            plays: strike.map(|s| s.1),
            steps: walked,
            does,
        });
    }

    /// The hits of `me` on others in this turn, and everybody's ways in the order they happen, its own `steps` among
    /// them: one that makes room as it is hit does so with the hit.
    fn blows(&self, me: usize, log: &[&Event], steps: Vec<(f64, Sq)>) -> (Vec<Blow>, Vec<(f64, Item)>) {
        let mut blows: Vec<Blow> = Vec::new();
        for e in log {
            let What::Hurt {
                who,
                by,
                from: Cause::Hit,
                ..
            } = e.what
            else {
                continue;
            };
            // (two at once on the same one are seen as one)
            let there = |b: &Blow| b.who == who && (b.beat - e.beat).abs() < 1e-6;
            if by == me && who != me && !blows.iter().any(there) {
                let (beat, path) = (e.beat, Vec::new());
                blows.push(Blow { who, beat, path });
            }
        }
        let (mut ways, mut steps) = (Vec::new(), steps.into_iter());
        let mut here: Vec<Sq> = self.tracks.iter().map(Track::square).collect();
        for e in log {
            let What::Move { who, to, how, way } = e.what else {
                continue;
            };
            if how == How::Step {
                ways.extend(steps.next().map(|(t, to)| (t, Item::Step(to))));
            } else if let Some(way) = way {
                ways.push((e.beat, Item::Sent(who, to, way)));
            } else {
                // a hit on it that has sent it nowhere yet, or just now
                let its = |b: &&mut Blow| {
                    let near = b.who == who && (b.beat - e.beat).abs() < 0.13;
                    near && (b.path.is_empty() || (b.beat - e.beat).abs() < 1e-6)
                };
                match blows.iter_mut().find(its) {
                    Some(b) => {
                        if b.path.is_empty() {
                            b.path.push(here[who]);
                        }
                        b.path.extend(line(here[who], to));
                    }
                    None => ways.push((e.beat, Item::MakesRoom(who, to))),
                }
            }
            here[who] = to;
        }
        for b in blows.iter_mut().filter(|b| b.path.len() < 2) {
            b.path.clear();
        }
        (blows, ways)
    }

    /// When `me` takes its `steps`: as the record has them, or closer together where it is still pushed about or hit as the
    /// first one would start. The last one keeps its beat.
    fn in_time(&self, me: usize, one: f64, steps: Vec<(f64, Sq)>) -> Vec<(f64, Sq)> {
        let (Some(&(first, _)), Some(&(last, _))) = (steps.first(), steps.last()) else {
            return steps;
        };
        let track = &self.tracks[me];
        let (free, quiet) = (track.free(), track.free().max(track.hit(f64::INFINITY)));
        let more = steps.len() as f64 - 1.0;
        let hop = hop_s(self.beat) / self.beat;
        let gap = steps.get(1).map_or(1.0, |s| s.0 - first);
        // when it would set off, a step every so often
        let off = |every: f64| last - more * every - hop.min(every);
        let as_it_is = first - hop.min(gap);
        if as_it_is >= quiet - 1e-6 || steps.len() == 1 && as_it_is >= free - 1e-6 {
            return steps;
        }
        let half = Some(0.5).filter(|&g| g < gap && off(g) >= quiet - 1e-6);
        if half.is_none() && as_it_is >= free - 1e-6 {
            return steps;
        }
        // (somebody may make it walk in triplets: it stays on their notes then)
        let eighths = (last - one) / NOTE;
        let straight = (eighths - eighths.round()).abs() < 0.01;
        let (closer, short) = if straight {
            ([0.5, 0.25, NOTE], NOTE)
        } else {
            ([0.5, 1.0 / 3.0, 1.0 / 6.0], 1.0 / 6.0)
        };
        let closer = closer.into_iter().filter(|&g| g < gap - 1e-6);
        let every = half.or_else(|| closer.into_iter().find(|&g| off(g) >= free - 1e-6));
        let count = steps.len() as f64;
        // no time at all: the first one lands on the first note after it is free, and the last one no sooner than on its beat
        let note = one + ((free + SHORT - one) / short).ceil() * short;
        let late = last.max(note + more * short);
        let time = |i: usize| match every {
            Some(g) => last - (more - i as f64) * g,
            None if late <= one - NOTE => late - (more - i as f64) * short,
            // (not even for that: from when it is free until just before its strike)
            None => {
                let until = last.max(free + SHORT * count).min(one - SHORT).max(free + 0.01);
                free + (until - free) * (i as f64 + 1.0) / count
            }
        };
        (steps.iter().enumerate()).map(|(i, s)| (time(i), s.1)).collect()
    }

    /// Blow `b` lands, and whom it hits slides away if it has to make room just then.
    fn hit(&mut self, mut b: Blow) -> Hit {
        let track = &mut self.tracks[b.who];
        let here = track.square();
        let mut t = b.beat;
        match b.path.last() {
            Some(&to) if to != here => {
                b.path[0] = here;
                t = track.go((t, t + slide_s(b.path.len(), 1.0)), spot(to), true).0;
            }
            _ => b.path = vec![here],
        }
        track.hits.push(t);
        Hit {
            t,
            who: b.who,
            path: b.path,
        }
    }

    /// Fighter `who` gets to `to` on the way a move says: it is there at `t`, or it sets off then.
    fn sent(&mut self, who: usize, to: Sq, way: Way, t: f64) {
        let time = if way.lands {
            (t - way.beats, t)
        } else {
            (t, t + way.beats)
        };
        let to = spot(to);
        self.jump(who, time, to, |from| Jump {
            who,
            t: time,
            from,
            to,
            lift: way.lift,
            turns: way.turns,
            h: (0.0, 0.0),
            slides: way.lift <= 0.0 && way.beats > 0.0 && from != to,
        });
    }

    /// Fighter `who` makes room at `t` and goes to `to`, if it isn't there yet.
    fn makes_room(&mut self, who: usize, to: Sq, t: f64) {
        let to = spot(to);
        if self.tracks[who].here() == to {
            return;
        }
        let time = (t, t + MAKES_ROOM.0);
        self.jump(who, time, to, |from| Jump {
            who,
            t: time,
            from,
            to,
            lift: MAKES_ROOM.1,
            turns: 0.0,
            h: (0.0, 0.0),
            slides: false,
        });
    }

    /// A way of `who` that is shown by a [`Jump`]: `jump`, once it is clear from where.
    fn jump(&mut self, who: usize, t: (f64, f64), to: Spot, jump: impl FnOnce(Spot) -> Jump) -> (f64, f64) {
        let track = &mut self.tracks[who];
        let from = track.here();
        let t = track.go(t, to, true);
        if let Some(leg) = track.legs.last_mut() {
            leg.jump = Some(self.extras.jumps.len());
        }
        self.extras.jumps.push(jump(from));
        t
    }

    /// Fighter `who` is knocked out by a hit at `t`: it flies into the crowd, away from who did it, and stays there.
    fn out(&mut self, who: usize, by: usize, t: f64) {
        // (all that still hits it comes first)
        let t = t.max(self.tracks[who].hit(f64::INFINITY));
        let from = self.tracks[who].here();
        let hit_from = (by != who).then(|| self.tracks[by].here());
        let gap = self.gap_for(from, hit_from.unwrap_or((from.0 - 0.5, from.1 - 1.0)));
        let right = if gap.0 > from.0 { 1.0 } else { -1.0 };
        // (it slides to the end of its way first, faster than others do)
        let slides = self.tracks[who]
            .legs
            .last()
            .map_or(t, |l| l.t.0 + SLIDES * (l.t.1 - l.t.0));
        let leaves = slides.max(t + LEAVES);
        let way = (leaves, (t + LANDS).max(leaves + FLIES));
        let (leaves, lands) = self.jump(who, way, gap, |from| Jump {
            who,
            t: way,
            from,
            to: gap,
            lift: 1.2,
            turns: right,
            h: (0.0, HANDS),
            slides: false,
        });
        let stays = (gap.0 + 0.1 * right, gap.1 + 0.3);
        self.extras.carries.push(Carry {
            who,
            way: vec![
                (lands, gap.0, gap.1),
                (lands + 7.0, stays.0, stays.1),
                (4.0 * f64::from(self.m.clock.bars) + 9.0, stays.0, stays.1),
            ],
        });
        self.outs.push(Exit {
            who,
            by,
            t,
            leaves,
            lands,
        });
    }

    /// The place in the crowd somebody at `q`, hit from `a`, is thrown to: close by and on the way of the hit, not where
    /// somebody lies already, rather not in front, not in a pit, where nobody would catch it, and out of the way of who
    /// wins: the end shows them alone.
    fn gap_for(&self, q: Spot, a: Spot) -> Spot {
        let (dx, dy) = (q.0 - a.0, q.1 - a.1);
        let far = dmath::hypot(dx, dy);
        let far = if far > 0.0 { far } else { 1.0 };
        let (w, h) = (i32::from(self.geo.cols), i32::from(self.geo.rows));
        let taken: Vec<Spot> = (self.extras.carries.iter())
            .filter_map(|c| c.way.first().map(|w| (w.1, w.2)))
            .collect();
        let pits = self.geo.pits();
        let mut best: Option<(f64, Spot)> = None;
        for r in 0..=h {
            for c in -1..=w {
                let beside = c < 0 || c >= w;
                if self.geo.on(c, r) || r >= h && beside || pits.contains(&(c, r)) {
                    continue;
                }
                let x = f64::from(c)
                    + if c >= w {
                        0.35
                    } else if c < 0 {
                        -0.35
                    } else {
                        0.0
                    };
                let y = f64::from(r) + if r >= h { 0.35 } else { 0.1 };
                let (gx, gy) = (x - q.0, y - q.1);
                let d = dmath::hypot(gx, gy);
                let turned = 1.0 - (gx * dx + gy * dy) / (d * far);
                let full = taken.iter().filter(|t| dmath::hypot(t.0 - x, t.1 - y) < 1.2).count() as f64;
                let front = if r >= h { 1.2 } else { 0.0 };
                let inside = if beside || r >= h { 0.0 } else { 0.8 };
                let crowds = (self.winners.iter())
                    .map(|w| (1.0 - dmath::hypot(w.0 - x, w.1 - y) / ALONE).max(0.0))
                    .fold(0.0, f64::max);
                let v = d + 1.6 * turned + 4.0 * full + front + inside + 8.0 * crowds;
                if best.is_none_or(|b| v < b.0) {
                    best = Some((v, (x, y)));
                }
            }
        }
        best.map_or((q.0, f64::from(h) + 0.35), |b| b.1)
    }

    /// The cue sheet, still in beats.
    fn done(mut self) -> Cues {
        for track in &self.tracks {
            for leg in &track.legs {
                if let Some(j) = leg.jump.and_then(|j| self.extras.jumps.get_mut(j)) {
                    j.t = leg.t;
                }
            }
        }
        // whoever is hit on its way is hit where it is just then
        for h in self.acts.iter_mut().flat_map(|a| &mut a.does) {
            if h.path.len() == 1 {
                h.path[0] = near(self.tracks[h.who].at(h.t));
            }
        }
        self.extras.jumps.sort_by(|a, b| a.t.0.total_cmp(&b.t.0));
        Cues {
            clock: self.m.clock,
            fighters: self.m.fighters.clone(),
            acts: self.acts,
            extras: self.extras,
            outs: self.outs,
            winner: self.m.winner,
            victory: self.m.t_ko().map(|t| 4.0 * f64::from(self.m.clock.victory(t))),
        }
    }
}

/// `cues` with seconds instead of beats, a `beat` each.
fn in_seconds(mut cues: Cues, beat: f64) -> Cues {
    let s = |t: &mut f64| *t *= beat;
    let both = |t: &mut (f64, f64)| (t.0, t.1) = (t.0 * beat, t.1 * beat);
    for a in &mut cues.acts {
        s(&mut a.t_start);
        s(&mut a.t_one);
        a.steps.iter_mut().for_each(|p| both(&mut p.t));
        a.does.iter_mut().for_each(|h| s(&mut h.t));
    }
    for o in &mut cues.outs {
        s(&mut o.t);
        s(&mut o.leaves);
        s(&mut o.lands);
    }
    cues.victory.iter_mut().for_each(s);
    let e = &mut cues.extras;
    for m in &mut e.moments {
        m.k.0.iter_mut().for_each(|p| s(&mut p.0));
    }
    e.jumps.iter_mut().for_each(|j| both(&mut j.t));
    for c in &mut e.carries {
        c.way.iter_mut().for_each(|w| s(&mut w.0));
    }
    e.hurts.iter_mut().for_each(|h| s(&mut h.1));
    e.told.iter_mut().for_each(|q| s(&mut q.1));
    cues
}

#[cfg(test)]
mod tests;
