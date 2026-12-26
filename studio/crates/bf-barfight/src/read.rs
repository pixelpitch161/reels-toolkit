//! What a match's record means, read once for everybody: which special a turn really fired ([`Match::fired`]), whether it
//! fired the fighter's normal attack ([`Match::fires_attack`]), which of its endings an attack has ([`Match::nth`]), and
//! every blow with the way it came from ([`Match::blows`]). The picture, the shows, the band and the camera ask here instead of each working it out again.
//!
//! A turn is asked for by its place in [`Match::turns`] ([`Turn::index`]).

use crate::Side;
use crate::geom::{dist, sub, unit};
use crate::kit::{Form, Special, Trick, kit};
use crate::record::{HitKind, Match, Play, Turn};

/// A special as a turn fired it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fired {
    /// The side whose fighter has it: the turn's own, or for a copy the other.
    pub of: Side,
    /// The special, as that fighter's kit has it.
    pub special: &'static Special,
    /// Whether the turn's side copied it.
    pub copied: bool,
}

/// A blow: something a shot did at one place at one time, to a ball or to the cover.
#[derive(Clone, Debug, PartialEq)]
pub struct Blow {
    /// When it lands.
    pub t: f64,
    /// Where, on the page.
    pub at: [f64; 2],
    /// The way it goes there, a unit long; [0, 0] for a blow that comes from no side: damage left on the ball earlier, a
    /// rewind's.
    pub way: [f64; 2],
    /// The hit it is (its place in [`Turn::hits`]); `None` for a blow on cover.
    pub hit: Option<usize>,
    /// How it got there.
    pub how: How,
}

/// How a blow got where it landed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum How {
    /// A shot flew to it: this one of [`Turn::traces`].
    Direct {
        /// Its place among them.
        trace: usize,
    },
    /// It came through the air from here: a blast's ring or a splash from its middle, what was left of a blow from the ball
    /// it popped, a blow thrown back from the ball under the dome.
    Splash {
        /// Where from.
        from: [f64; 2],
    },
    /// A wave rolled to it, along [`Blow::way`].
    Rolled,
    /// It fell from above.
    FromAbove,
    /// A shot flew into cover there, and on: this one of [`Turn::traces`].
    Cover {
        /// Its place among them.
        trace: usize,
    },
    /// Damage left on the ball in an earlier turn went off.
    LeftBefore,
}

/// A place where a way of a turn touched something.
struct Touched {
    trace: usize,
    t: f64,
    at: [f64; 2],
    way: [f64; 2],
}

/// How near a hit lies to the touch that made it, in page units: rounding, squared.
const SAME: f64 = 1e-6;

/// Which ending an attack has that `side` has fired `before` times in the match of `seed`: 0 the first time; then, in
/// every second match the other way round, 1 and 2; then 3 ... Hardly any match has a third time: so each of three
/// endings is seen in some matches.
pub(crate) fn ending(before: usize, seed: u64, side: Side) -> usize {
    let round = before - before % 3;
    if before > round && (seed ^ (side.index() as u64)) & 1 == 1 {
        round + 3 - before % 3
    } else {
        before
    }
}

impl Turn {
    /// Its place in [`Match::turns`].
    pub fn index(&self) -> usize {
        self.n as usize - 1
    }
}

impl Match {
    /// The special the turn `k` fired, and whose it is: the side's own by its level; for a special that fires the
    /// enemy's last one back, that one (the other side's last special before the turn: a copy of a copy never fires).
    /// `None` for any other play, and for a fighter without a kit.
    pub fn fired(&self, k: usize) -> Option<Fired> {
        let turn = &self.turns[k];
        let special = self.own_special(turn)?;
        if special.trick != Some(Trick::Copy) {
            return Some(Fired {
                of: turn.side,
                special,
                copied: false,
            });
        }
        (self.turns[..k].iter().rev())
            .filter(|t| t.side != turn.side)
            .find_map(|t| self.own_special(t))
            .map(|special| Fired {
                of: turn.side.other(),
                special,
                copied: true,
            })
    }

    /// Which time it is that the side that shoots in the turn `k` fires this attack (the ordinary one, or its special of
    /// the same level), for an attack that is another one every time: see [`ending`].
    pub fn nth(&self, k: usize) -> usize {
        let what = |j: usize| self.fired(j).map(|f| f.special.level);
        let shot = |turn: &Turn| turn.ball.is_some() && !matches!(turn.play, Play::Lost | Play::Over);
        let side = self.turns[k].side;
        let before = (self.turns[..k].iter().enumerate())
            .filter(|(j, turn)| turn.side == side && shot(turn) && what(*j) == what(k))
            .count();
        ending(before, self.seed, side)
    }

    /// The middle of the ball `ball` at the time `t`: where the match put it, or where the last blow before then knocked it
    /// ([`crate::record::Knock`]). A blow that knocks it still lands at the old place.
    pub fn place(&self, ball: usize, t: f64) -> [f64; 2] {
        let start = &self.balls[ball];
        (self.turns.iter().flat_map(|turn| &turn.knocks))
            .take_while(|k| k.t < t)
            .filter(|k| k.ball == ball)
            .last()
            .map_or([start.x, start.y], |k| [k.x, k.y])
    }

    /// The special `turn` used up, as its own fighter's kit has it: for a copy, the copying one.
    fn own_special(&self, turn: &Turn) -> Option<&'static Special> {
        let Play::Special { level, .. } = &turn.play else {
            return None;
        };
        let kit = kit(&self.names[turn.side.index()])?;
        kit.specials.iter().find(|s| s.level == *level)
    }

    /// Whether the turn `k` fired its fighter's normal attack: a shot, or the shot a shield or a cover fires.
    pub fn fires_attack(&self, k: usize) -> bool {
        matches!(
            self.turns[k].play,
            Play::Shot
                | Play::Special {
                    form: Form::Shield | Form::Cover,
                    ..
                }
        )
    }

    /// Every blow of the turn `k`, on balls and on cover, in time order: each of its hits once, and each place where a
    /// shot flew into cover and bit it (once for a way that goes on biting, as a dig's and a beam's do). The search's record
    /// keeps no paths, so there no blow is [`How::Direct`] or [`How::Cover`].
    ///
    /// A hit where a way of the turn touched something came along it, and so did the later hits of a shot of several,
    /// which land where its first did. A hit no way leads to came as its special strikes: rolling for a wave, from above for
    /// one that falls. The note that joins a chord comes as the blow before it on its ball did. What is left came through the
    /// air ([`How::Splash`]).
    pub fn blows(&self, k: usize) -> Vec<Blow> {
        let turn = &self.turns[k];
        let touched = self.touched(turn);
        // the touch at this place: the one at this time, or for a later hit of several the one before it there
        let touch = |t: f64, at: [f64; 2]| {
            (touched.iter())
                .filter(|c| dist(c.at, at) < SAME && c.t <= t + SAME)
                .max_by(|a, b| a.t.total_cmp(&b.t))
        };
        let middle = |b: usize, t: f64| self.place(b, t);
        let form = self.fired(k).map(|f| f.special.form);
        let mut blows: Vec<Blow> = Vec::with_capacity(turn.hits.len());
        for (i, h) in turn.hits.iter().enumerate() {
            let at = [h.x, h.y];
            let through_the_air = |from: [f64; 2]| {
                let way = unit(sub(at, from)).unwrap_or([0.0, 0.0]);
                (way, How::Splash { from })
            };
            let own = h.kind == HitKind::Own;
            let (way, how) = if h.from_turn != turn.n || h.kind == HitKind::GoesOff {
                // its ring goes out from the ball it was left on
                let bomb = (turn.hits.iter())
                    .find(|b| h.kind == HitKind::Ring && b.kind == HitKind::GoesOff && b.from_turn == h.from_turn);
                bomb.map_or(([0.0, 0.0], How::LeftBefore), |b| through_the_air(middle(b.ball, h.t)))
            } else if let HitKind::FlyOn(popped) = h.kind {
                through_the_air(middle(popped, h.t))
            } else if h.kind == HitKind::ThrownBack {
                through_the_air(middle(h.by, h.t))
            } else if let (HitKind::Chord(_), Some(b)) = (
                h.kind,
                blows.iter().rfind(|b| {
                    b.hit
                        .is_some_and(|j| turn.hits[j].ball == h.ball && turn.hits[j].from_turn == turn.n)
                }),
            ) {
                (b.way, b.how)
            } else if let Some(c) = touch(h.t, at) {
                (c.way, How::Direct { trace: c.trace })
            } else if let (true, Some(Form::Beam), Some(c)) = (own, form, touched.first()) {
                // it is wider than its line
                (c.way, How::Direct { trace: c.trace })
            } else if own && form == Some(Form::Wave) {
                // (it strikes a ball on the edge it comes from)
                (unit(sub(middle(h.ball, h.t), at)).unwrap_or([0.0, 0.0]), How::Rolled)
            } else if own && matches!(form, Some(Form::EveryBall | Form::Crash)) {
                ([0.0, 1.0], How::FromAbove)
            } else {
                through_the_air(self.blast_of(turn, h.t).unwrap_or(at))
            };
            blows.push(Blow {
                t: h.t,
                at,
                way,
                hit: Some(i),
                how,
            });
        }
        let mut before: Option<[f64; 2]> = None;
        for b in &turn.bites {
            let at = [b.x, b.y];
            let goes_on = before.replace(at).is_some_and(|last| dist(last, at) < 2.0 * b.r);
            let Some((trace, way)) = self.flew(turn, at).filter(|_| !goes_on) else {
                continue;
            };
            blows.push(Blow {
                t: b.t,
                at,
                way,
                hit: None,
                how: How::Cover { trace },
            });
        }
        blows.sort_by(|a, b| a.t.total_cmp(&b.t));
        blows
    }

    /// The middle of the blast that reached balls at `t`: the middle of the ball the shot itself hit last by then, or
    /// where it hit none, its last bite.
    fn blast_of(&self, turn: &Turn, t: f64) -> Option<[f64; 2]> {
        let struck = (turn.hits.iter())
            .rfind(|h| h.from_turn == turn.n && h.kind == HitKind::Own && h.t <= t + SAME)
            .map(|h| [self.balls[h.ball].x, self.balls[h.ball].y]);
        struck.or_else(|| turn.bites.iter().rfind(|b| b.t <= t + SAME).map(|b| [b.x, b.y]))
    }

    /// The way of `turn` that has `at` on it, and which way it flies there.
    fn flew(&self, turn: &Turn, at: [f64; 2]) -> Option<(usize, [f64; 2])> {
        (turn.traces.iter().enumerate()).find_map(|(trace, tr)| {
            let pts = &tr.path.pts;
            let i = pts.iter().position(|&p| dist(p, at) < SAME)?;
            Some((trace, self.way_at(turn, pts, i)))
        })
    }

    /// Which way the row of points `pts` of a way of `turn` goes at its point `i`, a unit long.
    fn way_at(&self, turn: &Turn, pts: &[[f64; 2]], i: usize) -> [f64; 2] {
        let before = if i > 0 { pts[i - 1] } else { self.start_of(turn, pts[0]) };
        unit(sub(pts[i], before)).unwrap_or([1.0, 0.0])
    }

    /// Every place where a way of `turn` touched something, with the way it flew there.
    fn touched(&self, turn: &Turn) -> Vec<Touched> {
        let mut out = Vec::new();
        for (trace, tr) in turn.traces.iter().enumerate() {
            let pts = &tr.path.pts;
            if pts.is_empty() {
                continue;
            }
            let length: f64 = pts.windows(2).fold(0.0, |l, w| l + dist(w[0], w[1]));
            for &(share, slot) in &tr.contacts {
                // the point of the way nearest the contact's place along it: a way is a row of points, and it touches
                // things at points
                let mut along = 0.0;
                let mut best = (0, f64::INFINITY);
                for i in 0..pts.len() {
                    if i > 0 {
                        along += dist(pts[i - 1], pts[i]);
                    }
                    let off = (along - share * length).abs();
                    if off < best.1 {
                        best = (i, off);
                    }
                }
                let i = best.0;
                out.push(Touched {
                    trace,
                    t: turn.t_one + f64::from(slot) * self.clock.bar / 8.0,
                    at: pts[i],
                    way: self.way_at(turn, pts, i),
                });
            }
        }
        out
    }

    /// Where a way of `turn` comes from that touches something at its very first point `at`: its shooter's middle.
    fn start_of(&self, turn: &Turn, at: [f64; 2]) -> [f64; 2] {
        turn.ball.map_or(at, |b| [self.balls[b].x, self.balls[b].y])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::{SPACING, add, scale};
    use crate::kit::KITS;
    use crate::page::BALL_R;
    use crate::setup::Setup;
    use crate::time::clock_at;
    use bf_core::fightfile::BarSettings;

    /// A match of `a` against `b` at 3 a side, with the full record.
    fn play(a: &str, b: &str, seed: u64) -> Match {
        let setup = Setup {
            names: [a.to_string(), b.to_string()],
            kits: [kit(a).expect(a), kit(b).expect(b)],
            bar: BarSettings::DEFAULT,
            clock: clock_at(118.0),
            handicap: [1.0, 1.0],
            dmg_scale: 1.0,
            seed,
        };
        crate::run(&setup, true)
    }

    /// Every hit of a match of each kit is one blow, in time order; a direct one lies on its way, a millionth of a unit
    /// from it (a beam's as near as it is wide), its way's direction a unit long; one that came through the air comes from
    /// its side, a ring's or a splash's from no farther than they reach; and every blow on cover has a bite there.
    #[test]
    fn every_hit_is_one_blow() {
        let mut met = [0; 6];
        for (k, a) in KITS.iter().enumerate() {
            let b = &KITS[(k + 23) % KITS.len()];
            let m = play(a.fighter, b.fighter, 40 + k as u64);
            for (k, turn) in m.turns.iter().enumerate() {
                let blows = m.blows(k);
                assert!(
                    blows.windows(2).all(|w| w[0].t <= w[1].t),
                    "{:?} turn {}",
                    m.names,
                    turn.n
                );
                let mut hits: Vec<usize> = blows.iter().filter_map(|b| b.hit).collect();
                hits.sort_unstable();
                assert!(hits.into_iter().eq(0..turn.hits.len()), "{:?} turn {}", m.names, turn.n);
                for b in &blows {
                    let at = |i: usize| [turn.hits[i].x, turn.hits[i].y];
                    assert!(b.hit.is_none_or(|i| at(i) == b.at && turn.hits[i].t == b.t));
                    let beam = m.fired(k).is_some_and(|f| f.special.form == Form::Beam);
                    let on = |trace: usize| {
                        let pts = &turn.traces[trace].path.pts;
                        let near = if beam { BALL_R + 26.0 } else { SAME };
                        assert!(
                            pts.iter().any(|&p| dist(p, b.at) < near),
                            "{:?} turn {}",
                            m.names,
                            turn.n
                        );
                        assert!((dist([0.0, 0.0], b.way) - 1.0).abs() < 1e-9);
                    };
                    let kind = match b.how {
                        How::Direct { trace } => {
                            on(trace);
                            0
                        }
                        How::Cover { trace } => {
                            on(trace);
                            assert!(turn.bites.iter().any(|q| [q.x, q.y] == b.at && q.t == b.t));
                            1
                        }
                        How::Splash { from } => {
                            let far = add(from, scale(b.way, dist(from, b.at)));
                            assert!(dist(far, b.at) < SAME, "{:?} turn {}", m.names, turn.n);
                            let kind = turn.hits[b.hit.expect("a hit")].kind;
                            let far = matches!(kind, HitKind::Ring | HitKind::Splash);
                            assert!(!far || dist(from, b.at) <= 120.0 + SAME, "{kind:?}");
                            2
                        }
                        How::Rolled => 3,
                        How::FromAbove => 4,
                        How::LeftBefore => 5,
                    };
                    met[kind] += 1;
                }
            }
        }
        assert!(
            met.iter().all(|&n| n > 0),
            "the matches meet every way a blow comes: {met:?}"
        );
    }

    /// A turn that copies fired the enemy's special: EUPHONIUM's IDENTITY CRISIS firing BASS CLARINET's LIGHTS OUT back is
    /// told as LIGHTS OUT, so it is as dark as the real one. A turn that fires its own is told as its own.
    #[test]
    fn a_copy_is_told_as_what_it_copied() {
        let dark = Some(Trick::LightsOut);
        let found = (0..400).find_map(|seed| {
            let m = play("EUPHONIUM", "BASS CLARINET", seed);
            let k = (0..m.turns.len()).find(|&k| m.fired(k).is_some_and(|f| f.copied && f.special.trick == dark))?;
            Some((m, k))
        });
        let (m, k) = found.expect("a copied LIGHTS OUT");
        let copy = m.fired(k).expect("a special");
        assert_eq!((copy.of, m.turns[k].side), (Side::B, Side::A));
        let Play::Special { form, .. } = m.turns[k].play else {
            panic!("a special")
        };
        assert_eq!(copy.special.form, form, "the record says the form it fired");
        let own = (0..k)
            .rev()
            .find(|&j| m.turns[j].side == Side::B && m.fired(j).is_some());
        let own = m.fired(own.expect("the one it copied")).expect("a special");
        assert_eq!((own.of, own.copied, own.special), (Side::B, false, copy.special));
        for (k, turn) in m.turns.iter().enumerate() {
            assert_eq!(
                m.fired(k).is_some(),
                matches!(turn.play, Play::Special { .. }),
                "turn {}",
                turn.n
            );
            assert_eq!(turn.index(), k);
        }
    }

    /// The step of a way is fine enough that a blow's place is one of its points.
    #[test]
    fn a_way_is_a_row_of_points() {
        let m = play("TRUMPET", "TUBA", 3);
        for tr in m.turns.iter().flat_map(|t| &t.traces) {
            assert!(tr.path.pts.windows(2).all(|w| dist(w[0], w[1]) <= SPACING + 1e-9));
        }
    }
}
