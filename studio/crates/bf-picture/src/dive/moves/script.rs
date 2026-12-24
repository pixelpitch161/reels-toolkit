//! What the fighters' moves do in a fight, in their own words, ready for their drawings: every move that is played
//! ([`Played`]) and everything that stays on the stage ([`Stay`]), taken from the record once ([`Script`]).

use std::fmt;

use bf_core::dmath;
use bf_dive::kit::Slot;
use bf_dive::record::{CARRIED, Cause, Match, What};
use bf_dive::stage::Sq;

use super::super::air::P3;
use super::super::cue::{Cues, Exit};
use super::super::fighters::Fighters;
use super::super::fx::{DUST, Fx, MID, Struck, angle, dist, polar, seg, up};
use super::super::geo::Geo;
use super::super::numbers::Health;
use super::super::sheet::Sheet;
use super::super::tricks::Pictures;
use super::{Art, Arts, Body, LEAVES, PLAYS, Scene};
use crate::camera::V3;

/// Something the rules tell of: `say("shell").on(foe).at(q).n(1.0)` in a fighter's file of `bf_dive`.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    /// When, in the beats of the move or the thing it belongs to.
    pub b: f64,
    /// What it is called.
    pub name: String,
    /// The squares it is about, in the order the rules name them.
    pub sq: Vec<Sq>,
    /// The fighters it is about.
    pub who: Vec<usize>,
    /// A number that goes with it.
    pub n: f64,
}

/// A hit of the fighter whose turn it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blow {
    /// When, in beats from the big beat.
    pub b: f64,
    /// Whom it hits.
    pub who: usize,
}

/// A move that is played.
#[derive(Clone, Debug, PartialEq)]
pub struct Played {
    /// Whose turn it is.
    pub who: usize,
    /// Which of its moves.
    pub slot: Slot,
    /// The turn's number, a seed for what is left to chance.
    pub sn: u32,
    /// When its big beat is, seconds.
    pub one: f64,
    /// The square it stood on as the turn began, and the one it is on as it strikes.
    pub from: Sq,
    /// The same as it strikes.
    pub at: Sq,
    /// Its steps: from when until when, in beats, and where to.
    pub steps: Vec<((f64, f64), Sq)>,
    /// Everything it tells of, in order; what it leaves on the stage too, as it comes.
    pub told: Vec<Told>,
    /// Whom it hits, in order.
    pub blows: Vec<Blow>,
}

/// Something a move has left on the stage.
#[derive(Clone, Debug, PartialEq)]
pub struct Stay {
    /// Its number, a seed for what is left to chance.
    pub id: u32,
    /// Whose it is.
    pub by: usize,
    /// When it came, seconds.
    pub from: f64,
    /// When it goes, in beats after it came.
    pub goes: f64,
    /// What it said as it came.
    pub came: Told,
    /// Everything it does, in order.
    pub did: Vec<Told>,
}

/// All that is told between `a` and `b`, of one name.
fn named<'t>(all: &'t [Told], name: &'t str) -> impl DoubleEndedIterator<Item = &'t Told> + 't {
    all.iter().filter(move |t| t.name == name)
}

impl Played {
    /// Everything it tells of by this name, in order.
    pub fn all<'t>(&'t self, name: &'t str) -> impl DoubleEndedIterator<Item = &'t Told> + 't {
        named(&self.told, name)
    }

    /// The first it tells of by this name.
    pub fn told(&self, name: &str) -> Option<&Told> {
        self.told.iter().find(|t| t.name == name)
    }

    /// The first one it hits, or the first one it tells of beside itself.
    pub fn foe(&self) -> Option<usize> {
        let told = || self.told.iter().flat_map(|t| &t.who).copied().find(|&w| w != self.who);
        self.blows.iter().map(|h| h.who).next().or_else(told)
    }
}

impl Stay {
    /// Everything it does by this name, in order.
    pub fn all<'t>(&'t self, name: &'t str) -> impl DoubleEndedIterator<Item = &'t Told> + 't {
        named(&self.did, name)
    }

    /// The last thing it did by this name up to beat `b`.
    pub fn last(&self, name: &str, b: f64) -> Option<&Told> {
        self.did.iter().rfind(|t| t.name == name && t.b <= b + 1e-6)
    }

    /// The first thing it does by this name after beat `b`.
    pub fn next(&self, name: &str, b: f64) -> Option<&Told> {
        self.did.iter().find(|t| t.name == name && t.b > b + 1e-6)
    }

    /// How far it has come in, 0 to 1, over its first `beats`.
    pub fn up(&self, b: f64, beats: f64) -> f64 {
        seg(b, 0.0, beats)
    }

    /// How far it has left, 0 to 1, over the `beats` after it goes (at most [`LEAVES`]).
    pub fn out(&self, b: f64, beats: f64) -> f64 {
        seg(b, self.goes, self.goes + beats)
    }
}

/// How long it takes until nothing is left of what was done to the ball of somebody knocked out, seconds.
const OVER: f64 = 0.12;

/// The fighters' moves in one fight, and their drawings.
#[derive(Clone, Default)]
pub struct Script {
    /// Each fighter's drawings, if it has some.
    arts: Vec<Option<&'static Art>>,
    colors: Vec<V3>,
    rings: Vec<V3>,
    health: Health,
    beat: f64,
    plays: Vec<Played>,
    stays: Vec<Stay>,
    /// Those that the floor has taken along: which of the stays, from which beat after it came, and as it is from then on.
    rides: Vec<(usize, f64, Stay)>,
    /// Whoever is knocked out: from then on nothing more is done to its ball.
    outs: Vec<Exit>,
    /// Who is sent over the boards.
    skids: Vec<Skid>,
}

/// Somebody is sent over the boards: it scuffs up dust, and is fast.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Skid {
    who: usize,
    /// From when until when, seconds.
    t: (f64, f64),
    /// From where to where, columns and rows.
    from: (f64, f64),
    to: (f64, f64),
}

impl fmt::Debug for Script {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (f.debug_struct("Script"))
            .field("plays", &self.plays)
            .field("stays", &self.stays)
            .finish_non_exhaustive()
    }
}

impl PartialEq for Script {
    fn eq(&self, o: &Script) -> bool {
        (&self.plays, &self.stays, &self.outs) == (&o.plays, &o.stays, &o.outs)
    }
}

impl Script {
    /// The moves of the match `m`, staged as in `cues`, drawn by `arts`.
    pub fn new(m: &Match, cues: &Cues, arts: Arts, colors: &[V3], rings: &[V3]) -> Script {
        let own = |f: usize| (arts.0)(&m.fighters[f].name);
        let mut script = Script {
            arts: (0..m.fighters.len()).map(own).collect(),
            colors: colors.to_vec(),
            rings: rings.to_vec(),
            health: Health::new(m),
            beat: cues.beat(),
            plays: Vec::new(),
            stays: Vec::new(),
            rides: Vec::new(),
            outs: cues.outs.clone(),
            skids: (cues.extras.jumps.iter().filter(|j| j.slides))
                .map(|j| Skid {
                    who: j.who,
                    t: j.t,
                    from: j.from,
                    to: j.to,
                })
                .collect(),
        };
        if script.arts.iter().all(Option::is_none) {
            return script;
        }
        script.plays = script.played(m, cues);
        script.stays = script.staying(m, cues);
        script.rides = rides(&mut script.stays);
        script
    }

    /// Every move that is played by somebody who has drawings.
    fn played(&self, m: &Match, cues: &Cues) -> Vec<Played> {
        let beat = self.beat;
        let mut at: Vec<Sq> = m.fighters.iter().map(|f| f.start).collect();
        let mut plays = Vec::new();
        for turn in &m.turns {
            let (me, from) = (turn.who, at[turn.who]);
            let log = || m.log.iter().filter(|e| e.sn == turn.sn);
            let strike = log().find_map(|e| match e.what {
                What::Strike { who, slot } if who == me => Some((e.beat, slot)),
                _ => None,
            });
            for e in log() {
                if let What::Move { who, to, .. } = e.what {
                    at[who] = to;
                }
            }
            let Some((one, slot)) = strike.filter(|_| self.arts[me].is_some()) else {
                continue;
            };
            let told = log().filter_map(|e| match &e.what {
                What::Does {
                    id: None,
                    by,
                    name,
                    sq,
                    who,
                    n,
                }
                | What::Comes {
                    by, name, sq, who, n, ..
                } if *by == me => Some(Told {
                    b: e.beat - one,
                    name: name.to_string(),
                    sq: sq.clone(),
                    who: who.clone(),
                    n: *n,
                }),
                _ => None,
            });
            let blows = log().filter_map(|e| match e.what {
                What::Hurt {
                    who,
                    by: Some(by),
                    from,
                    ..
                } if by == me && from != Cause::Own => Some(Blow { b: e.beat - one, who }),
                _ => None,
            });
            let act = cues.acts.iter().find(|a| a.sn == turn.sn);
            let steps: Vec<((f64, f64), Sq)> = (act.iter().flat_map(|a| &a.steps))
                .map(|s| ((s.t.0 / beat - one, s.t.1 / beat - one), s.to))
                .collect();
            plays.push(Played {
                who: me,
                slot,
                sn: turn.sn,
                one: one * beat,
                from,
                at: steps.last().map_or(from, |s| s.1),
                steps,
                told: told.collect(),
                blows: blows.collect(),
            });
        }
        plays
    }

    /// Everything somebody who has drawings leaves on the stage. What is still there at the end goes just after the last
    /// knock-out, or as the line-up comes back.
    fn staying(&self, m: &Match, cues: &Cues) -> Vec<Stay> {
        let end = 4.0 * (f64::from(m.clock.bars) - 1.0);
        let over = cues.ko().map_or(end, |o| (o.lands / self.beat + 0.5).min(end));
        let mut stays: Vec<Stay> = Vec::new();
        let mut gone: Vec<bool> = Vec::new();
        for e in &m.log {
            let told = |from: f64, name: &str, sq: &[Sq], who: &[usize], n: f64| Told {
                b: e.beat - from,
                name: name.to_string(),
                sq: sq.to_vec(),
                who: who.to_vec(),
                n,
            };
            match &e.what {
                What::Comes {
                    id,
                    by,
                    name,
                    sq,
                    who,
                    n,
                } if self.arts[*by].is_some() => {
                    stays.push(Stay {
                        id: *id,
                        by: *by,
                        from: e.beat * self.beat,
                        goes: (over - e.beat).max(0.0),
                        came: told(e.beat, name, sq, who, *n),
                        did: Vec::new(),
                    });
                    gone.push(false);
                }
                What::Does {
                    id: Some(id),
                    name,
                    sq,
                    who,
                    n,
                    ..
                } => {
                    if let Some(it) = stays.iter_mut().find(|s| s.id == *id) {
                        it.did.push(told(it.from / self.beat, name, sq, who, *n));
                    }
                }
                What::Goes { id, .. } => {
                    if let Some(i) = stays.iter().position(|s| s.id == *id).filter(|&i| !gone[i]) {
                        let it = &mut stays[i];
                        it.goes = it.goes.min((e.beat - it.from / self.beat).max(0.0));
                        gone[i] = true;
                    }
                }
                _ => {}
            }
        }
        for it in &mut stays {
            it.did.sort_by(|a, b| a.b.total_cmp(&b.b));
        }
        stays
    }

    /// The stage at `t`, seconds.
    fn scene<'a>(&'a self, geo: &'a Geo, fighters: &'a Fighters, t: f64, bare: bool) -> Scene<'a> {
        Scene {
            t,
            beat: self.beat,
            geo,
            colors: &self.colors,
            rings: &self.rings,
            fighters,
            health: &self.health,
            bare,
        }
    }

    /// The moves that are drawn at `t`, how many beats after their big beat, and their drawings.
    fn playing(&self, t: f64) -> impl Iterator<Item = (&Played, f64, &'static Art)> {
        let now = self.plays.iter().map(move |p| (p, (t - p.one) / self.beat));
        now.filter(|&(_, b)| b >= -PLAYS.0 && b < PLAYS.1)
            .filter_map(|(p, b)| Some((p, b, self.arts[p.who]?)))
    }

    /// The same for what stays on the stage.
    fn standing(&self, t: f64) -> impl Iterator<Item = (&Stay, f64, &'static Art)> {
        let now = self.stays.iter().enumerate();
        let now = now.map(move |(i, s)| (i, s, (t - s.from) / self.beat));
        now.filter(|&(_, s, b)| b >= 0.0 && b < s.goes + LEAVES)
            .filter_map(move |(i, s, b)| {
                let rode = self.rides.iter().rfind(|r| r.0 == i && r.1 <= b);
                Some((rode.map_or(s, |r| &r.2), b, self.arts[s.by]?))
            })
    }

    /// What is done to the ball of fighter `who` at `t`. Whoever is knocked out flies off from where its ball is seen
    /// at that moment ([`Script::held`]); whatever else was done to it is over soon after.
    pub(in super::super) fn body(&self, geo: &Geo, fighters: &Fighters, who: usize, t: f64) -> Body {
        let now = self.together(geo, fighters, who, t);
        let Some(out) = self.outs.iter().find(|o| o.who == who && t >= o.t) else {
            return now;
        };
        let (by, left) = (self.held(geo, fighters, out), 1.0 - seg(t, out.leaves, out.lands));
        Body {
            by: (by.0 * left, by.1 * left, by.2 * left),
            ..now.part(1.0 - seg(t, out.t, out.t + OVER))
        }
    }

    /// How far from its square the ball of `out` is seen as the hit lands that knocks it out. A drawing may let go of
    /// it just then, as the rules have brought whoever stays on the stage to that place by now. They bring nobody who
    /// is out: its ball is still where it was until the hit, if it was to be seen there.
    fn held(&self, geo: &Geo, fighters: &Fighters, out: &Exit) -> P3 {
        let at = |t: f64| {
            let stands = fighters.ball_now(out.who, t, true).map_or(Body::SAME.by, |b| b.0);
            (self.together(geo, fighters, out.who, t), stands)
        };
        // (just before the hit and just after it: rounding may put the hit itself on either side)
        let ((was, stood), (now, stands)) = (at(out.t - 1e-9), at(out.t + 1e-9));
        let far = |a: P3, b: P3| dmath::hypot(dist((a.0, a.1), (b.0, b.1)), a.2 - b.2);
        let lets_go = far(was.by, Body::SAME.by) > far(now.by, Body::SAME.by) + 1.0;
        // (not one down a hole or rubbed out: that comes up on its square)
        let seen = !was.hidden && was.scale > 0.5 && was.by.2 >= 0.0;
        if lets_go && seen && far(stood, stands) < 1.0 {
            was.by
        } else {
            now.by
        }
    }

    /// What all the moves together do to the ball of fighter `who` at `t`.
    fn together(&self, geo: &Geo, fighters: &Fighters, who: usize, t: f64) -> Body {
        let mut body = Body::SAME;
        if self.plays.is_empty() && self.stays.is_empty() {
            return body;
        }
        let s = self.scene(geo, fighters, t, true);
        for (it, b, art) in self.standing(t) {
            body = body.and((art.held)(&s, it, b, who));
        }
        for (p, b, art) in self.playing(t) {
            body = body.and((art.body)(&s, p, b, who));
        }
        body
    }

    /// Draws all of them at `t` on the stage's `sheet` and off it; `pics` shows the fighters' pictures.
    pub(in super::super) fn draw(
        &self,
        sheet: &mut Sheet,
        geo: &Geo,
        fighters: &Fighters,
        t: f64,
        pics: Pictures,
    ) -> Struck {
        let clear = (0..self.arts.len()).filter_map(|f| fighters.ball(f, t)).collect();
        let mut fx = Fx::new(sheet, geo, clear);
        fx.pics = Some(pics);
        let s = self.scene(geo, fighters, t, false);
        for (it, b, art) in self.standing(t) {
            (art.stay)(&mut fx, &s, it, b);
        }
        for (p, b, art) in self.playing(t) {
            (art.play)(&mut fx, &s, p, b);
        }
        for skid in &self.skids {
            skid.draw(&mut fx, &s);
        }
        fx.done()
    }
}

/// What the floor has taken along ([`CARRIED`]), with its squares as they are from then on, in the order it happened.
fn rides(stays: &mut [Stay]) -> Vec<(usize, f64, Stay)> {
    let mut rides = Vec::new();
    for (i, it) in stays.iter_mut().enumerate() {
        let went: Vec<Told> = it.all(CARRIED).cloned().collect();
        it.did.retain(|t| t.name != CARRIED);
        let mut now = it.clone();
        for w in went {
            let to = |q: Sq| w.sq.as_chunks::<2>().0.iter().find(|p| p[0] == q).map_or(q, |p| p[1]);
            // (what is said once the ride has begun knows of it)
            let before = now.did.iter_mut().filter(|t| t.b < w.b - w.n - 1e-6);
            for q in before.chain([&mut now.came]).flat_map(|t| &mut t.sq) {
                *q = to(*q);
            }
            rides.push((i, w.b, now.clone()));
        }
    }
    rides
}

impl Skid {
    /// Dust along its way, and speed lines behind it while it is fast.
    fn draw(&self, fx: &mut Fx, s: &Scene) {
        /// How long the dust hangs in the air, seconds.
        const HANGS: f64 = 0.5;
        let (t0, t1) = self.t;
        if s.t < t0 || s.t > t1 + HANGS {
            return;
        }
        let at = |t: f64| s.foot_at(self.who, t.clamp(t0, t1));
        let (now, before) = (at(s.t), at(s.t - 1.0 / 30.0));
        let speed = dist(now, before);
        let fast = (speed / 14.0).min(1.0);
        if fast > 0.15 && s.t < t1 {
            let way = angle(before, now);
            let gone = dist(at(t0), now);
            fx.streaks(
                up(now, MID),
                way,
                (30.0 + 0.5 * gone).min(130.0),
                32.0,
                s.ring(self.who),
                0.8 * fast,
            );
        }
        // a puff every so often, where it was then
        let (every, whole) = (0.055, (t1 - t0).max(1e-6));
        for i in 0..(whole / every).ceil() as u64 {
            let then = t0 + every * i as f64;
            let u = (s.t - then) / HANGS;
            if (0.0..1.0).contains(&u) {
                let side = if i % 2 == 0 { 20.0 } else { -20.0 };
                let (p, q) = (at(then), at(then + 0.03));
                let p = polar(p, angle(p, q) + dmath::PI / 2.0, side);
                fx.puff(up(p, 8.0 + 9.0 * u), 17.0, DUST, u, self.who as u64 * 31 + i);
            }
        }
    }
}
