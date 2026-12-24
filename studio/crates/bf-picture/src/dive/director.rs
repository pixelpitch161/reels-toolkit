//! The director: turns a recorded fight ([`Match`]) into the cue sheet the picture plays ([`Cues`]). It is the page
//! films' script in Rust: each turn becomes one [`Act`] (its steps, its strikes and what they do to whom), and everything
//! else that happens becomes a sign, a thing, a lit square or a way through the air ([`things`]).
//!
//! The record plays a turn to its end before the next one starts, but on the screen a turn is one bar: the next fighter sets
//! off on the beat after a big beat, while late hits of the strike before still land. So the director keeps one time line for
//! each fighter ([`Track`]), on which nothing starts before the last thing is over, and finds the few steps and hits that
//! would run into each other another moment close by.
//!
//! Everything here is counted in the video's beats; [`Cues`] has seconds ([`in_seconds`]).

mod things;

use bf_core::dmath;
use bf_dive::kit::{Slot, has_new_moves};
use bf_dive::record::{Cause, Event, How, Lay, Match, Plant, Sign, Turn, Way, What};

use super::arts::{Art, Form, On, Shape, art};
use super::cue::{Act, Carry, Cues, Deed, Did, Dir, Exit, Extras, Jump, Keys, Late, Place, Plays, Sq, Step, Ways as _};
use super::fighters::{ease, ease_out, hop_s, takes};
use super::geo::Geo;
use super::waves::rolls;
use crate::camera::V3;

/// A place on the stage or beside it: a column and a row.
type Spot = (f64, f64);

/// What the picture plays of the fight `m` on the stage `geo`; `rings`: each fighter's ring colour, its side's.
pub fn direct(m: &Match, geo: &Geo, rings: &[V3]) -> Cues {
    let mut show = Show::new(m, geo, rings);
    for turn in &m.turns {
        show.play(turn);
    }
    show.set_up();
    show.hurts();
    show.told();
    in_seconds(show.done(), m.clock.beat())
}

/// How long somebody's way takes at least when the next one cuts it short, in beats.
const SHORT: f64 = 0.12;
/// How long somebody's own leap, dash or slide takes at least when it has to wait for its last step, in beats.
const NO_LESS: f64 = 0.3;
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
/// How long a ball that bounces on takes from one to the next, in beats.
const BOUNCE: f64 = 0.5;
/// A fighter's ring starts to fill this long before its first step lands, or this long before its first hit when it stands...
const RING_ON: (f64, f64) = (0.6, 1.5);
/// ...but no sooner than this after the strike of the turn before.
const ONE_AT_A_TIME: f64 = 0.4;

/// A way somebody goes: from when until when, and from where to where.
#[derive(Clone, Copy, Debug)]
struct Leg {
    t: (f64, f64),
    from: Spot,
    to: Spot,
    /// It was sent there and slides to a stop; else it sets off and stops gently.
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

    /// Goes to `to` over the beats `t`, and says when it really does. What it is still doing by then is cut short, but not
    /// under [`SHORT`]: then the new way starts later. A way of its `own` waits for the last one where there is time for it, as
    /// it is there on the beat it ends on.
    fn go(&mut self, t: (f64, f64), to: Spot, own: bool) -> (f64, f64) {
        let (mut from, mut until) = t;
        if let Some(last) = self.legs.last_mut()
            && from < last.t.1
        {
            if own && last.t.1 <= until - SHORT {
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
            sent: !own,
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
        match e.what {
            What::Move { who, to, .. } => at[who] = to,
            What::Swap { who, with } => at.swap(who, with),
            _ => {}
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

/// The squares round `q`, with it, up to `r` away.
fn round(q: Sq, r: i8) -> impl Iterator<Item = Sq> {
    (-r..=r).flat_map(move |b| (-r..=r).map(move |a| Sq::new(q.c + a, q.r + b)))
}

/// The nearest of the eight ways to `w`; to the right when that is nowhere.
fn way(w: Spot) -> Dir {
    Dir::near(w.0, w.1).unwrap_or(Dir::E)
}

/// A hit of the fighter whose turn it is on somebody else, and where that one goes.
#[derive(Clone, Debug)]
struct Blow {
    who: usize,
    /// When, in the record.
    beat: f64,
    dmg: u16,
    /// The squares it is sent over, from the one it stands on.
    path: Vec<Sq>,
    thrown: bool,
    /// The strike carries it along the way it goes itself: a river, a marching band.
    carried: bool,
    /// The LED wall stops it.
    wall: bool,
}

/// What happens to somebody at one time, in the order it is staged.
enum Item {
    /// A step of the one whose turn it is.
    Step(Sq),
    /// One of its blows.
    Blow(usize),
    /// Somebody goes somewhere else, in some way of a move's own.
    Goes(usize, Sq, How, Option<Way>),
    /// The one whose turn it is and somebody else trade places.
    Swap(usize),
    /// Somebody is knocked out.
    Out(usize, Option<usize>),
}

/// The show as it is worked out, in beats.
struct Show<'m> {
    m: &'m Match,
    geo: &'m Geo,
    rings: &'m [V3],
    /// A beat in seconds.
    beat: f64,
    /// When everything is over: as the line-up comes back.
    end: f64,
    /// Where those who win stand at the end.
    winners: Vec<Spot>,
    tracks: Vec<Track>,
    acts: Vec<Act>,
    extras: Extras,
    outs: Vec<Exit>,
    late: Vec<Late>,
}

impl<'m> Show<'m> {
    fn new(m: &'m Match, geo: &'m Geo, rings: &'m [V3]) -> Show<'m> {
        Show {
            m,
            geo,
            rings,
            beat: m.clock.beat(),
            end: 4.0 * (f64::from(m.clock.bars) - 1.0),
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
            late: Vec::new(),
        }
    }

    /// The squares a move tells of as it is played.
    fn told(&mut self) {
        for e in &self.m.log {
            let (What::Comes { by, sq, .. } | What::Does { id: None, by, sq, .. }) = &e.what else {
                continue;
            };
            if has_new_moves(&self.m.fighters[*by].name) {
                self.extras.told.extend(sq.iter().map(|&q| (q, e.beat)));
            }
        }
    }

    /// The hits by what stands on the stage.
    fn hurts(&mut self) {
        let its = |e: &Event| match e.what {
            What::Hurt {
                who, from: Cause::Own, ..
            } => Some((who, e.beat)),
            _ => None,
        };
        self.extras.hurts = self.m.log.iter().filter_map(its).collect();
        self.extras.hurts.sort_by(|a, b| a.1.total_cmp(&b.1));
    }

    /// The colour of fighter `f`'s side.
    fn colour(&self, f: usize) -> V3 {
        self.rings.get(f).copied().unwrap_or([200.0; 3])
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
        let copied = log.iter().find_map(|e| match e.what {
            What::Copy { of, slot, .. } => Some((of, slot)),
            _ => None,
        });
        let own = has_new_moves(&self.m.fighters[me].name);
        let move_art = strike
            .filter(|_| !own)
            .and_then(|(_, slot)| self.art_of(me, slot, copied));
        let form = move_art.as_ref().and_then(|a| a.1);
        let on_foot = |e: &Event| matches!(e.what, What::Move { who, how: How::Step, .. } if who == me && e.beat < one);
        let steps: Vec<(f64, Sq)> = (log.iter().filter(|e| on_foot(e)))
            .filter_map(|e| match e.what {
                What::Move { to, .. } => Some((e.beat, to)),
                _ => None,
            })
            .collect();

        let stood: Vec<Sq> = self.tracks.iter().map(Track::square).collect();
        let (mut blows, others) = self.blows(me, one, &log, on_foot, &stood);
        let me_at = steps.last().map_or(stood[me], |s| s.1);
        let row = self.row(me, turn.sn, one, form, &log);
        let (face, delays) = match own {
            true => (None, Vec::new()),
            false => self.facing(me, one, me_at, move_art, &log, &blows, &stood),
        };
        let delay = |who: usize, beat: f64| {
            let its = delays.iter().find(|d| d.0 == who && beat >= one - 1e-6);
            its.map_or(0.0, |d| d.1)
        };

        // everything in the order it is seen
        let steps = self.in_time(me, one, steps);
        let mut items: Vec<(f64, Item)> = steps.iter().map(|&(t, q)| (t, Item::Step(q))).collect();
        items.extend((blows.iter().enumerate()).map(|(i, b)| (b.beat + delay(b.who, b.beat), Item::Blow(i))));
        items.extend(others);
        for e in &log {
            if let What::Out { who, by } = e.what {
                items.push((e.beat + delay(who, e.beat), Item::Out(who, by)));
            }
        }
        items.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut walked, mut does): (Vec<Step>, Vec<Deed>) = (Vec::new(), Vec::new());
        for (t, item) in items {
            match item {
                Item::Step(to) => {
                    let hop = hop_s(self.beat) / self.beat;
                    let before = walked.last().map_or(f64::NEG_INFINITY, |s: &Step| s.t.1);
                    // (nor before the last hit on it has landed, where there is time for that)
                    let from = (t - hop).max(before).max(self.tracks[me].hit(t - SHORT));
                    let t = self.tracks[me].go((from, t), spot(to), true);
                    walked.push(Step { t, to });
                }
                Item::Blow(i) => does.extend(self.hit(&mut blows[i], t, one)),
                Item::Goes(who, to, _, Some(way)) => self.sent(who, to, way, t),
                Item::Goes(who, to, how, None) => self.goes(who, to, how, t, who == me),
                Item::Swap(with) => {
                    let (mine, its) = (self.tracks[me].here(), self.tracks[with].here());
                    let what = Did::Swapped(with);
                    let ends = |t: f64| (t, t + takes(&what, 1.0));
                    let t = self.tracks[me].go(ends(t), its, false).0;
                    self.tracks[with].go(ends(t), mine, false);
                    self.tracks[with].hits.push(t);
                    does.push(Deed { t, struck: t, what });
                }
                Item::Out(who, by) => self.out(who, by, t),
            }
        }

        let plays = match strike {
            None => Plays::Nothing,
            Some((_, Slot::Ability)) => Plays::Ability,
            Some((_, slot)) => Plays::Special { slot, of: copied },
        };
        if plays == Plays::Nothing && walked.is_empty() {
            return;
        }
        if strike.is_some() && !own {
            self.brings(me, one, move_art, &log, &blows, &stood, &mut does);
        }
        // (one with drawings of its own winds up until the big beat, whatever it does before)
        let first = does
            .iter()
            .map(|d| d.struck.min(d.t))
            .filter(|_| !own)
            .fold(one, f64::min);
        let start = walked
            .first()
            .map_or(first - RING_ON.1, |s| s.t.1.min(first) - RING_ON.0);
        let before = self.acts.last().map_or(f64::NEG_INFINITY, |a| a.t_one + ONE_AT_A_TIME);
        self.acts.push(Act {
            sn: turn.sn,
            who: me,
            t_start: start.max(before).min(first - SHORT),
            t_one: one,
            plays,
            steps: walked,
            does,
            face,
            row,
            own,
        });
    }

    /// The squares the strike of `me` in turn `sn` runs along; for the harp that plucks every string on the stage, those its
    /// strings stand on.
    fn row(&self, me: usize, sn: u32, one: f64, form: Option<Form>, log: &[&Event]) -> Vec<Sq> {
        let row = log.iter().find_map(|e| match &e.what {
            What::Row { who, sq, .. } if *who == me => Some(sq.clone()),
            _ => None,
        });
        if row.is_some() || form != Some(Form::BigFan) {
            return row.unwrap_or_default();
        }
        let mut strings: Vec<Sq> = Vec::new();
        for e in self.m.log.iter().take_while(|e| e.beat < one + 1e-6) {
            match &e.what {
                What::Lay { by, what, sq, until } => {
                    strings.retain(|q| !sq.contains(q));
                    if *by == me && *what == Lay::String && *until > sn {
                        strings.extend(sq);
                    }
                }
                What::Clear { sq } => strings.retain(|q| !sq.contains(q)),
                What::Hole { sq, .. } => strings.retain(|q| q != sq),
                _ => {}
            }
        }
        strings
    }

    /// The art of what `me` plays in `slot`, or of the special it plays back, and its form.
    fn art_of(&self, me: usize, slot: Slot, copied: Option<(usize, Slot)>) -> Option<(&'static Art, Option<Form>)> {
        let (who, slot) = copied.unwrap_or((me, slot));
        let art = art(&self.m.fighters[who].name)?;
        Some((art, art.form(slot)))
    }

    /// The hits of `me` on others in this turn, with the ways they send them, and everybody's other ways but its steps.
    fn blows(
        &self,
        me: usize,
        one: f64,
        log: &[&Event],
        on_foot: impl Fn(&Event) -> bool,
        stood: &[Sq],
    ) -> (Vec<Blow>, Vec<(f64, Item)>) {
        let mut blows: Vec<Blow> = Vec::new();
        for e in log {
            let (who, dmg) = match e.what {
                What::Hurt {
                    who,
                    by: Some(by),
                    dmg,
                    from: Cause::Hit | Cause::Flam | Cause::Bar,
                    ..
                } if by == me && who != me && e.beat >= one - 3.1 => (who, dmg),
                What::Block { who, by, .. } if by == me && who != me => (who, 0),
                _ => continue,
            };
            match blows
                .iter_mut()
                .find(|b| b.who == who && (b.beat - e.beat).abs() < 1e-6)
            {
                Some(b) => b.dmg += dmg,
                None => blows.push(Blow {
                    who,
                    beat: e.beat,
                    dmg,
                    path: Vec::new(),
                    thrown: false,
                    carried: false,
                    wall: false,
                }),
            }
        }
        let mut others = Vec::new();
        let mut here = stood.to_vec();
        for e in log.iter().filter(|e| !on_foot(e)) {
            match e.what {
                What::Move {
                    who,
                    to,
                    how,
                    way: way @ Some(_),
                } => {
                    others.push((e.beat, Item::Goes(who, to, how, way)));
                    here[who] = to;
                }
                What::Move { who, to, how, .. } => {
                    // the blow it comes from: one that has sent it nowhere yet, or on the same way as this one
                    let its = |b: &&mut Blow| {
                        let near = b.who == who && (b.beat - e.beat).abs() < 0.13;
                        near && (b.path.is_empty() || !b.thrown && (b.beat - e.beat).abs() < 1e-6)
                    };
                    match blows.iter_mut().find(its) {
                        Some(b) => {
                            b.thrown = how == How::Throw;
                            b.carried |= matches!(how, How::River | How::March);
                            if b.path.is_empty() {
                                b.path.push(here[who]);
                            }
                            match b.thrown {
                                true => b.path.push(to),
                                false => b.path.extend(line(here[who], to)),
                            }
                        }
                        None => others.push((e.beat, Item::Goes(who, to, how, None))),
                    }
                    here[who] = to;
                }
                What::Swap { who, with } => {
                    others.push((e.beat, Item::Swap(with)));
                    here.swap(who, with);
                    // (the cut on the way is the swap)
                    blows.retain(|b| b.who != with || (b.beat - e.beat).abs() > 1e-6);
                }
                What::Crash { who } => {
                    let into_the_wall = |b: &&mut Blow| {
                        let up = b.path.windows(2).last().is_some_and(|w| w[1].r < w[0].r);
                        b.who == who && up && !self.geo.on(i32::from(here[who].c), i32::from(here[who].r) - 1)
                    };
                    if let Some(b) = blows.iter_mut().rfind(into_the_wall) {
                        b.wall = here[who].r == 0;
                    }
                }
                _ => {}
            }
        }
        for b in blows.iter_mut().filter(|b| b.path.len() < 2) {
            b.path.clear();
        }
        (blows, others)
    }

    /// Which way the strike goes: along its row, else where it sends them, else to where they stand. A wave gets to one
    /// after the other, and so does a ball that bounces on: how much later than its beat each one's hit is seen.
    #[allow(clippy::too_many_arguments)]
    fn facing(
        &self,
        me: usize,
        one: f64,
        at: Sq,
        art: Option<(&'static Art, Option<Form>)>,
        log: &[&Event],
        blows: &[Blow],
        stood: &[Sq],
    ) -> (Option<Dir>, Vec<(usize, f64)>) {
        let row = log.iter().find_map(|e| match &e.what {
            What::Row { who, dir, sq, .. } if *who == me => Some((*dir, sq)),
            _ => None,
        });
        let mut whom: Vec<usize> = Vec::new();
        for b in blows {
            if !whom.contains(&b.who) {
                whom.push(b.who);
            }
        }
        if whom.is_empty() {
            whom.extend(log.iter().find_map(|e| match e.what {
                What::Swap { with, .. } => Some(with),
                _ => None,
            }));
        }
        let wave = art.is_some_and(|a| a.1 == Some(Form::Wave));
        if whom.is_empty() || row.is_some() && !wave {
            return (row.map(|r| r.0), Vec::new());
        }
        let off = |q: Sq, from: Sq| (f64::from(q.c - from.c), f64::from(q.r - from.r));
        let sum = |all: &[Spot]| all.iter().fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
        let sent: Vec<Spot> = (blows.iter().filter(|b| b.path.len() > 1 && b.carried))
            .map(|b| off(b.path[b.path.len() - 1], stood[b.who]))
            .collect();
        let stands: Vec<Spot> = whom.iter().map(|&v| off(stood[v], at)).collect();
        let beam = log.iter().find_map(|e| match &e.what {
            What::Plant {
                what: Plant::Beam { sq },
                ..
            } => sq.first().map(|&q| off(q, at)),
            _ => None,
        });
        let w = match beam {
            Some(w) => w,
            None if wave && !sent.is_empty() => sum(&sent),
            None if wave => sum(&stands),
            None => (stands.iter().copied())
                .min_by(|a, b| (a.0 * a.0 + a.1 * a.1).total_cmp(&(b.0 * b.0 + b.1 * b.1)))
                .unwrap_or((1.0, 0.0)),
        };
        if !wave {
            // (the beach ball bounces on to the next one half a beat later)
            let bounces = art.is_some_and(|(a, form)| a.key == "TENOR SAX" && form.is_none());
            let late = |(i, &v): (usize, &usize)| (v, BOUNCE * i as f64);
            let delays = if bounces {
                whom.iter().enumerate().map(late).collect()
            } else {
                Vec::new()
            };
            return (Some(way(w)), delays);
        }
        let straight = match (w.0.abs() >= w.1.abs(), w.0 >= 0.0, w.1 >= 0.0) {
            (true, true, _) => Dir::E,
            (true, false, _) => Dir::W,
            (false, _, true) => Dir::S,
            (false, _, false) => Dir::N,
        };
        let face = row.map_or(straight, |r| r.0);
        // (one that goes aslant is as far as it is across the stage)
        let run = |s: Spot| {
            if face.dc() == 0 {
                s.1 * f64::from(face.dr())
            } else {
                s.0 * f64::from(face.dc())
            }
        };
        let (c, r) = spot(at);
        let end = match (row, face) {
            (Some((_, sq)), _) => sq.iter().map(|&q| run(off(q, at))).fold(0.0, f64::max),
            (_, Dir::E) => f64::from(self.geo.cols) - 1.0 - c,
            (_, Dir::W) => c,
            (_, Dir::S) => f64::from(self.geo.rows) - 1.0 - r,
            _ => r,
        };
        let along: Vec<f64> = stands.iter().map(|&s| run(s)).collect();
        let first = along.iter().copied().fold(f64::INFINITY, f64::min);
        let delay = |a: f64| rolls(end, first) * (a - first);
        // (one who is hit later anyway is hit when the record says)
        let on_the_beat = |v: usize| blows.iter().any(|b| b.who == v && (b.beat - one).abs() < 1e-6);
        let one_after_the_other = whom.iter().zip(&along).filter(|w| on_the_beat(*w.0));
        (Some(face), one_after_the_other.map(|(&v, &a)| (v, delay(a))).collect())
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
        let closer = [0.5, 0.25, 0.125].into_iter().filter(|&g| g < gap);
        let every = half.or_else(|| closer.into_iter().find(|&g| off(g) >= free - 1e-6));
        let count = steps.len() as f64;
        let time = |i: usize| match every {
            Some(g) => last - (more - i as f64) * g,
            // (no time at all: from when it is free until just before its strike)
            None => {
                let until = last.max(free + SHORT * count).min(one - SHORT).max(free + 0.01);
                free + (until - free) * (i as f64 + 1.0) / count
            }
        };
        (steps.iter().enumerate()).map(|(i, s)| (time(i), s.1)).collect()
    }

    /// A blow lands at `t`, the big beat being at `one`.
    fn hit(&mut self, b: &mut Blow, t: f64, one: f64) -> Option<Deed> {
        let track = &mut self.tracks[b.who];
        let here = track.square();
        let what = |path: Vec<Sq>| match b.thrown {
            true => Did::Threw { who: b.who, path },
            false => Did::Hit {
                who: b.who,
                path,
                wall: b.wall,
            },
        };
        let mut shows = t;
        let did = match b.path.last().copied().filter(|&to| to != here) {
            Some(to) => {
                b.path[0] = here;
                let did = what(b.path.clone());
                shows = track.go((t, t + takes(&did, 1.0)), spot(to), false).0;
                did
            }
            None => what(vec![here]),
        };
        track.hits.push(shows);
        if (shows - b.beat).abs() > 1e-6 {
            self.late.push(Late {
                who: b.who,
                t: b.beat,
                by: shows - b.beat,
            });
        }
        // (a wave is struck on its beat, whenever it gets to somebody)
        let struck = if t > b.beat + 1e-6 && b.beat >= one - 1e-6 {
            b.beat
        } else {
            shows
        };
        Some(Deed {
            t: shows,
            struck,
            what: did,
        })
    }

    /// Fighter `who` gets to `to` by a move with drawings of its own, on the way the move says: it is there at `t`, or it sets
    /// off then.
    fn sent(&mut self, who: usize, to: Sq, way: Way, t: f64) {
        let time = if way.lands {
            (t - way.beats, t)
        } else {
            (t, t + way.beats)
        };
        let to = spot(to);
        self.jump(who, time, to, false, |from| Jump {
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

    /// Fighter `who` gets to `to` at `t` some other way: one of its `own`, or sent by somebody.
    fn goes(&mut self, who: usize, to: Sq, how: How, t: f64, own: bool) {
        let here = self.tracks[who].here();
        let to = spot(to);
        if here == to {
            return;
        }
        let n = apart(here, to);
        let sent = matches!(
            how,
            How::Push | How::Pull | How::Throw | How::Pipe | How::Spin | How::March | How::River | How::Slide
        ) || matches!(how, How::Bounce | How::Squeeze | How::Glitch | How::Rewind);
        let (time, lift) = match how {
            _ if !own || sent => {
                let lift = match how {
                    How::Throw => 1.2,
                    How::Pipe => 0.4,
                    How::Spin => 0.15,
                    How::Pull | How::Squeeze => 0.1,
                    _ => 0.08,
                };
                ((t, t + if how == How::Glitch { 0.05 } else { 0.35 }), lift)
            }
            How::Strut => ((t - 0.3, t), 0.12),
            How::Jump => ((t - 0.45, t), 0.5),
            How::Dive | How::Fly => ((t - 0.9, t), 1.1),
            How::Dark => ((t - 0.06, t), 0.0),
            How::Ram | How::Step => ((t - 0.1, t + 0.12 * n), 0.05),
            _ => ((t - 0.25, t + 0.12 * n), 0.05),
        };
        // (one that has to wait for the step before it, or for a hit on it to land, takes its time all the same)
        let track = &self.tracks[who];
        let from = track.free().max(track.hit(time.1 - 1e-6));
        let time = match own && !sent && from > time.0 {
            true => (from, time.1.max(from + (time.1 - time.0).min(NO_LESS))),
            false => time,
        };
        self.jump(who, time, to, own && !sent, |from| Jump {
            who,
            t: time,
            from,
            to,
            lift,
            turns: 0.0,
            h: (0.0, 0.0),
            slides: false,
        });
    }

    /// A way of `who` that is shown by a [`Jump`]: `jump`, once it is clear from where.
    fn jump(&mut self, who: usize, t: (f64, f64), to: Spot, own: bool, jump: impl FnOnce(Spot) -> Jump) -> (f64, f64) {
        let track = &mut self.tracks[who];
        let from = track.here();
        let t = track.go(t, to, own);
        if let Some(leg) = track.legs.last_mut() {
            leg.jump = Some(self.extras.jumps.len());
        }
        self.extras.jumps.push(jump(from));
        t
    }

    /// Fighter `who` is knocked out by a hit at `t`: it flies into the crowd, away from who did it, and stays there.
    fn out(&mut self, who: usize, by: Option<usize>, t: f64) {
        // (all that still hits it comes first)
        let t = t.max(self.tracks[who].hit(f64::INFINITY));
        let from = self.tracks[who].here();
        let hit_from = by.filter(|&b| b != who).map(|b| self.tracks[b].here());
        let gap = self.gap_for(from, hit_from.unwrap_or((from.0 - 0.5, from.1 - 1.0)));
        let right = if gap.0 > from.0 { 1.0 } else { -1.0 };
        // (it slides to the end of its way first, faster than others do)
        let slides = self.tracks[who]
            .legs
            .last()
            .map_or(t, |l| l.t.0 + SLIDES * (l.t.1 - l.t.0));
        let leaves = slides.max(t + LEAVES);
        let way = (leaves, (t + LANDS).max(leaves + FLIES));
        let (_, lands) = self.jump(who, way, gap, false, |from| Jump {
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
        self.outs.push(Exit { who, by, t, lands });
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

    /// Adds to the hits what else the strike of `me` at `one` brings: what stands and lies on the floor, what sticks to
    /// somebody, who is guarded or frozen, and where something is going to fall from the sky.
    #[allow(clippy::too_many_arguments)]
    fn brings(
        &mut self,
        me: usize,
        one: f64,
        art: Option<(&'static Art, Option<Form>)>,
        log: &[&Event],
        blows: &[Blow],
        stood: &[Sq],
        does: &mut Vec<Deed>,
    ) {
        let on_beat = |what: Did| Deed {
            t: one,
            struck: one,
            what,
        };
        let mut whom: Vec<usize> = Vec::new();
        for b in blows.iter().filter(|b| b.dmg > 0) {
            if !whom.contains(&b.who) {
                whom.push(b.who);
            }
        }
        let form = art.and_then(|a| a.1);
        if form == Some(Form::Guard) {
            let mut guarded = signed(log, |s| matches!(s, Sign::Shield(_) | Sign::Arch | Sign::Shut));
            if guarded.is_empty() {
                guarded = (log.iter())
                    .filter_map(|e| match e.what {
                        What::Heal { who, .. } => Some(who),
                        _ => None,
                    })
                    .collect();
            }
            if guarded.is_empty() {
                guarded.push(me);
            }
            does.insert(0, on_beat(Did::Guarded(guarded)));
        }
        // (whom a finger of the guitar helps, not hits)
        let helps = |a: (&'static Art, Option<Form>)| a.0.key == "ACOUSTIC" && a.1 == Some(Form::BigFan);
        if art.is_some_and(helps) {
            let helped = log.iter().filter_map(|e| match e.what {
                What::Heal { who, .. } if who != me => Some(who),
                _ => None,
            });
            does.push(on_beat(Did::Guarded(helped.collect())));
        }
        if matches!(form, Some(Form::Drop | Form::Drops | Form::Leap)) {
            let hardest = (blows.iter()).fold(None, |a: Option<&Blow>, b| match a {
                Some(a) if a.dmg >= b.dmg => Some(a),
                _ => Some(b),
            });
            let marked = match form {
                Some(Form::Drops) if !whom.is_empty() => whom.iter().map(|&v| stood[v]).collect(),
                _ => vec![hardest.map_or(self.tracks[me].square(), |b| stood[b.who])],
            };
            does.insert(0, on_beat(Did::Marked(marked)));
        }
        let frozen = signed(log, |s| s == Sign::Freeze);
        if !frozen.is_empty() {
            does.push(on_beat(Did::Froze(frozen)));
        }
        let sticks = match form {
            Some(Form::Sticky(on)) => Some(on),
            None => art.filter(|a| a.0.shape == Shape::Sticky).map(|_| On::Foe),
            _ => None,
        };
        let stuck = match sticks {
            Some(On::Foe) => whom.first().copied(),
            Some(On::Itself) => Some(me),
            Some(On::Either) => Some(whom.first().copied().unwrap_or(me)),
            None => None,
        };
        does.extend(stuck.map(|on| on_beat(Did::Stuck(on))));
        for e in log {
            let what = match &e.what {
                What::Land { who, sq, .. } if *who == me => Did::Landed(*sq),
                What::Wall { sq, .. } => Did::Raised(sq.clone()),
                What::Hole { sq, .. } => Did::Broke(vec![*sq]),
                What::Lay { what, sq, .. } if *what == bf_dive::record::Lay::Bumper => Did::Raised(sq.clone()),
                What::Lay { what, sq, .. } if *what == bf_dive::record::Lay::Wet => Did::Wet(sq.clone()),
                _ => continue,
            };
            let (t, struck) = (e.beat, e.beat);
            does.push(Deed { t, struck, what });
        }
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
        for d in self.acts.iter_mut().flat_map(|a| &mut a.does) {
            if let Did::Hit { who, path, .. } = &mut d.what
                && path.len() == 1
            {
                path[0] = near(self.tracks[*who].at(d.t));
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
            late: self.late,
        }
    }
}

/// On whom a sign that `is` one of these comes up, each once.
fn signed(log: &[&Event], is: impl Fn(Sign) -> bool) -> Vec<usize> {
    let mut whom = Vec::new();
    for e in log {
        if let What::On { who, sign, .. } = e.what
            && is(sign)
            && !whom.contains(&who)
        {
            whom.push(who);
        }
    }
    whom
}

/// `cues` with seconds instead of beats, a `beat` each.
fn in_seconds(mut cues: Cues, beat: f64) -> Cues {
    let s = |t: &mut f64| *t *= beat;
    let both = |t: &mut (f64, f64)| (t.0, t.1) = (t.0 * beat, t.1 * beat);
    let keys = |k: &mut Keys| k.0.iter_mut().for_each(|p| p.0 *= beat);
    for a in &mut cues.acts {
        s(&mut a.t_start);
        s(&mut a.t_one);
        a.steps.iter_mut().for_each(|p| both(&mut p.t));
        for d in &mut a.does {
            s(&mut d.t);
            s(&mut d.struck);
        }
    }
    for o in &mut cues.outs {
        s(&mut o.t);
        s(&mut o.lands);
    }
    cues.victory.iter_mut().for_each(s);
    for l in &mut cues.late {
        s(&mut l.t);
        s(&mut l.by);
    }
    let e = &mut cues.extras;
    for t in &mut e.things {
        keys(&mut t.k);
        keys(&mut t.size);
        if let Place::At(c, r) = &mut t.at {
            keys(c);
            keys(r);
        }
        match &mut t.what {
            super::cue::Kind::Bumper { hit } => keys(hit),
            super::cue::Kind::Kettle { boom: Some(b) } => s(b),
            _ => {}
        }
    }
    e.cells.iter_mut().for_each(|c| keys(&mut c.k));
    for p in &mut e.spots {
        keys(&mut p.x);
        keys(&mut p.y);
        keys(&mut p.k);
    }
    e.walls.iter_mut().for_each(|w| both(&mut w.t));
    for w in e.wet.iter_mut().chain(&mut e.holes) {
        s(&mut w.0);
        s(&mut w.1);
    }
    e.jumps.iter_mut().for_each(|j| both(&mut j.t));
    for c in &mut e.carries {
        c.way.iter_mut().for_each(|w| s(&mut w.0));
    }
    e.sizes.iter_mut().for_each(|z| keys(&mut z.1));
    e.hurts.iter_mut().for_each(|h| s(&mut h.1));
    e.told.iter_mut().for_each(|q| s(&mut q.1));
    cues
}

#[cfg(test)]
mod tests;
