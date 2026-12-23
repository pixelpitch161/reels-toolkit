//! The crowd's part (design 6.1, 6.2): the hands catching each dive (VD2) and carrying the fallen fighter to its own
//! side's front corner (VC3; in a Free For All the nearer one), where it watches the rest of the match (or, in a one on
//! one, until the round card puts it back on the stage); arms and phones up while a special fires and at the K.O. (XV3, the
//! picture only: there are no crowd sounds); and the requester's sign held up over a front-row head.
//!
//! A dive: before it lands the people under it open a gap and throw their arms up to it; it sinks into their hands,
//! bounces once, and a ring of sparkles and a ripple of hops run outward through the crowd. Then it goes from hand to
//! hand, rolling slowly: whoever is nearest holds it ([`Audience::acts`]), so the hands follow it by themselves.
//!
//! The fallen sit in the front crowd at the sides of the frame (Ruling 42): a column of seats from the top down, a second
//! column inward when it is full, so they never sit over the floor or on each other. Over the last bar they leave,
//! sinking into the crowd, so the world behind the returning line-up card is frame 0's again (Ruling 43).
//!
//! A fighter that fell into a hole comes out under the stage's front, over the fence, and the crowd picks it up the same
//! way. Every time here is the picture's time; only the sway and the hops go by the music's.

use bf_core::dmath;
use bf_stagedive::lineup::Kind;
use bf_stagedive::record::{Match, TurnPlay};

use super::camera::{CATCH_AT, catch_spot};
use super::cards::RequestArt;
use super::festival::{LIGHT, OWN};
use super::fighters::{Fighters, seg};
use super::fx::DUST;
use super::geo::{Geo, on_screen};
use super::pen::mix;
use super::people::{Act, Arm, FIRST_ROW, HEAD, People, Person, from_line};
use super::places::Places;
use super::scene::Now;
use crate::boxlook::{Ball, Frame, Img, Item, View, fx};
use crate::camera::V3;
use crate::config::{H, W};
use crate::ring::bayer;

/// How long the hands hold a fighter where they caught it before they carry it off, in seconds.
pub const CATCH: f64 = 0.55;
/// How fast the crowd carries a fighter, floor units a second.
const CARRY: f64 = 430.0;
/// How long one out of a hole is seen in the hands before the camera may leave it, seconds.
pub(super) const OUT_HELD: f64 = 0.1;
/// How far a carried fighter rolls once round, floor units, about.
const ROLL: f64 = 330.0;
/// How near two fighters in the hands may pass each other, against touching.
const PASS: f64 = 0.95;
/// How far in from the frame's side the first column of seats stands on the screen of the whole-stage view.
const SEAT_PX: f64 = 1.5;
/// How far past the stage's front edge the first seat of a column is, and how far apart the seats are, floor units.
const SEATS_FROM: f64 = 118.0;
const SEAT_STEP: f64 = 84.0;
/// The lowest row a seated fighter reaches in the whole-stage view.
const SEATS_FOOT: f64 = 628.0;
/// How big a seated fallen fighter is against a fighter on the stage.
const SEATED: f64 = 0.88;
/// The most seats in a column before the next column starts, inward.
const COLUMN: usize = 4;
/// How long the fallen take to leave over the last bar, in beats.
const LEAVE_BEATS: f64 = 1.0;
/// How high over the boards the crowd holds a fighter's middle: where the dive lands.
pub(super) const HELD: f64 = Geo::FIELD_H + CATCH_AT.1;
/// The most people whose hands hold one fighter, and from how far they reach for it, floor units.
const HOLDERS: usize = 12;
const REACH: (f64, f64) = (112.0, 168.0);
/// How far the landing flattens a caught fighter.
const FLAT: f64 = 0.20;
/// How long before a dive lands the people under it open up for it, seconds.
const READY: f64 = 0.55;
/// How near a held fighter phones are down, and from where they are up, floor units.
const CLEAR: (f64, f64) = (155.0, 205.0);
/// How far the gap they open reaches, floor units.
const GAP: f64 = 100.0;

/// One fighter caught by the crowd.
#[derive(Clone, Debug, PartialEq)]
pub struct Catch {
    /// The fighter.
    pub who: usize,
    /// When it lands in the crowd ([`Fighters::lands`]).
    pub t: f64,
    /// Where the hands catch it.
    pub spot: (f64, f64),
    /// Where it watches from, at its side of the frame.
    pub seat: (f64, f64),
    /// Whether that is the right-hand side.
    pub right: bool,
    /// When it leaves the crowd (the round card's end that puts it back), or never.
    pub end: f64,
    /// Whether it fell through a hole: it comes out under the stage's front.
    hole: bool,
    /// How long the hands hold it before they carry it off.
    hold: f64,
    /// Its way over the crowd, a point every so often, and how long that is.
    way: Vec<(f64, f64)>,
    long: f64,
}

/// A fighter in the crowd's hands at one time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    /// The fighter.
    pub who: usize,
    /// Its ball's middle.
    pub at: (f64, f64, f64),
    /// Where it was caught.
    spot: (f64, f64),
    /// Its size against a whole ball.
    pub scale: f64,
    /// How long since it landed.
    pub age: f64,
    /// How far it has settled in its seat, 0 to 1: it dims.
    pub sat: f64,
    /// Turned this far, degrees.
    roll: f64,
    /// Whether it is still coming out from under the stage.
    rising: bool,
}

/// The crowd's part over the whole match, worked out once.
#[derive(Clone, Debug, PartialEq)]
pub struct Crowd {
    geo: Geo,
    /// Every catch, in landing order.
    pub catches: Vec<Catch>,
    /// When each special lands its first push (its one).
    specials: Vec<f64>,
    /// When each turn's play strikes on its one.
    strikes: Vec<f64>,
    /// Every dive that lands in the crowd (not a hole).
    dives: Vec<f64>,
    /// The K.O.
    ko: Option<f64>,
    /// When the last bar starts, and a beat.
    last: f64,
    beat: f64,
}

/// `u` eased in and out.
fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// How far `x` is from `a` down to `b` (above it), 1 to 0, eased.
fn fade(a: f64, b: f64, x: f64) -> f64 {
    1.0 - ease((x - a) / (b - a))
}

fn away(a: (f64, f64), b: (f64, f64)) -> f64 {
    dmath::hypot(a.0 - b.0, a.1 - b.1)
}

/// How high the hands hold a caught fighter over [`HELD`], `age` after it landed: they give, throw it up once and settle.
fn bounce(age: f64) -> f64 {
    let hump = |a: f64, b: f64| dmath::sin(((age - a) / (b - a)).clamp(0.0, 1.0) * dmath::PI);
    if age < 0.20 {
        -30.0 * hump(0.0, 0.20)
    } else if age < 0.46 {
        30.0 * hump(0.20, 0.46)
    } else {
        -6.0 * hump(0.46, 0.60)
    }
}

/// The way through `pts` with its corners cut round.
fn rounded(pts: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut way = pts.to_vec();
    way.dedup_by(|a, b| away(*a, *b) < 1.0);
    for _ in 0..3 {
        if way.len() < 3 {
            break;
        }
        let mut cut = vec![way[0]];
        for (k, p) in way.windows(2).enumerate() {
            let at = |u: f64| (p[0].0 + (p[1].0 - p[0].0) * u, p[0].1 + (p[1].1 - p[0].1) * u);
            if k > 0 {
                cut.push(at(0.25));
            }
            if k + 2 < way.len() {
                cut.push(at(0.75));
            }
        }
        cut.push(way[way.len() - 1]);
        way = cut;
    }
    way
}

/// The length of the way through `pts`.
pub(super) fn length(pts: &[(f64, f64)]) -> f64 {
    pts.windows(2).map(|p| away(p[0], p[1])).sum()
}

/// The point `u` (0 to 1) of its length along the way through `pts`.
pub(super) fn along(pts: &[(f64, f64)], u: f64) -> (f64, f64) {
    let mut d = u.clamp(0.0, 1.0) * length(pts);
    for p in pts.windows(2) {
        let l = away(p[0], p[1]);
        if d <= l && l > 0.0 {
            let w = d / l;
            return (p[0].0 + (p[1].0 - p[0].0) * w, p[0].1 + (p[1].1 - p[0].1) * w);
        }
        d -= l;
    }
    pts.last().copied().unwrap_or((0.0, 0.0))
}

impl Crowd {
    /// The crowd's part in the recorded match `m` on the stage `geo`, catching the `fighters` as they land.
    pub fn new(m: &Match, geo: &Geo, fighters: &Fighters) -> Crowd {
        let mut catches: Vec<Catch> = Vec::new();
        let mut dives = Vec::new();
        let places = Places::new(m);
        for (i, turn) in m.turns.iter().enumerate() {
            for o in &turn.outs {
                let t = fighters.lands(o.who, o.t);
                let spot = if o.hole {
                    // under the stage and out at the front, below the hole's column (clear of the seats)
                    let x = geo.tc(f64::from(o.over.c), 0.0).0;
                    let inner = catch_inner(geo).min(geo.side() / 2.0);
                    (x.clamp(inner, geo.side() - inner), geo.front() + CATCH_AT.0)
                } else {
                    dives.push(t);
                    catch_spot(m, geo, &places, turn, o)
                };
                let end = m.turns[i + 1..]
                    .iter()
                    .find(|x| matches!(x.play, TurnPlay::RoundCard { .. }))
                    .map_or(f64::INFINITY, |x| x.t_end);
                let side = m.fighters.get(o.who).map_or(0, |f| f.side);
                let right = if m.kind == Kind::FreeForAll {
                    spot.0 > geo.side() / 2.0
                } else {
                    side == 1
                };
                catches.push(Catch {
                    who: o.who,
                    t,
                    spot,
                    seat: (0.0, 0.0),
                    right,
                    end,
                    hole: o.hole,
                    hold: CATCH,
                    way: Vec::new(),
                    long: 0.0,
                });
            }
        }
        // of two landing at once, the one nearer its corner goes first
        let far = |c: &Catch| (c.spot.0 - if c.right { geo.side() } else { 0.0 }).abs();
        catches.sort_by(|a, b| {
            a.t.total_cmp(&b.t)
                .then(far(a).total_cmp(&far(b)))
                .then(a.who.cmp(&b.who))
        });
        // each side seats its fallen in the order they landed, afresh each round
        for i in 0..catches.len() {
            let c = &catches[i];
            let mates = || catches[..i].iter().filter(|o| o.right == c.right && o.end > c.t);
            let k = mates().count();
            let seat = seat(geo, k, c.right);
            // to its seat: down (or up) the crowd clear of the seats' column, then out along its seat's row; never over the
            // floor (the hands catch below its front edge)
            let inner = catch_inner(geo).min(geo.side() / 2.0);
            let s = c.spot;
            let lane = if c.right {
                s.0.min(geo.side() - inner)
            } else {
                s.0.max(inner)
            };
            let way = rounded(&[s, (lane, s.1), (lane, seat.1), seat]);
            let c = &mut catches[i];
            (c.seat, c.long) = (seat, length(&way));
            c.way = way;
        }
        let specials = m
            .turns
            .iter()
            .filter(|t| matches!(t.play, TurnPlay::Special { .. }))
            .map(|t| t.t_one)
            .collect();
        let mut crowd = Crowd {
            geo: *geo,
            catches,
            specials,
            strikes: (m.turns.iter())
                .filter(|t| t.mover.is_some() && !t.events.is_empty())
                .map(|t| t.t_one)
                .collect(),
            dives,
            ko: fighters.ko_shown(m),
            last: (f64::from(m.clock.bars) - 1.0) * m.clock.bar,
            beat: m.clock.bar / 4.0,
        };
        crowd.take_turns();
        crowd
    }

    /// [`Crowd::new`] with fighters of its own.
    #[cfg(test)]
    pub(super) fn of(m: &Match, geo: &Geo) -> Crowd {
        Crowd::new(m, geo, &Fighters::new(m, geo))
    }

    /// Fighters caught close together go one after the other: each is held where it was caught for as long as it takes
    /// for no two to meet on their ways.
    fn take_turns(&mut self) {
        const STEP: f64 = 0.15;
        for j in 1..self.catches.len() {
            if self.catches[j].t - self.catches[j - 1].t > 3.0 || self.meets(j) >= PASS {
                continue;
            }
            // the shortest waits, of this one and of the one before it, that let them by
            let was = (self.catches[j - 1].hold, self.catches[j].hold);
            let mut best = (self.meets(j), was);
            'waits: for sum in 1..=16 {
                for mine in 0..=sum {
                    let holds = (was.0 + STEP * f64::from(sum - mine), was.1 + STEP * f64::from(mine));
                    (self.catches[j - 1].hold, self.catches[j].hold) = holds;
                    let near = self.meets(j);
                    if near > best.0 + 1e-9 {
                        best = (near, holds);
                    }
                    if near >= PASS {
                        break 'waits;
                    }
                }
            }
            (self.catches[j - 1].hold, self.catches[j].hold) = best.1;
        }
    }

    /// How near catch `j` and the one before it come to any fighter caught before them on their ways, against touching
    /// (1 or more: they never do).
    fn meets(&self, j: usize) -> f64 {
        let mut near = f64::INFINITY;
        for t in (0..90).map(|k| self.catches[j].t + 0.05 * f64::from(k)) {
            let at = |c: &Catch| self.place(c, t).map(|p| p.0);
            for b in j - 1..=j {
                let Some(p) = at(&self.catches[b]) else { continue };
                for a in &self.catches[..b] {
                    if let Some(q) = at(a) {
                        near = near.min(away(p, q) / (2.0 * Geo::BALL_R));
                    }
                }
            }
        }
        near
    }

    /// How wild the crowd is at `t`, 0 to 1: while a special fires, and from the K.O. on.
    fn wild(&self, t: f64) -> f64 {
        let special = self
            .specials
            .iter()
            .filter(|&&e| t >= e - 0.45 && t < e + 2.4)
            .map(|&e| seg(t, e - 0.45, e - 0.05) * (1.0 - seg(t, e + 1.6, e + 2.4)))
            .fold(0.0f64, f64::max);
        let ko = self
            .ko
            .map_or(0.0, |k| seg(t, k, k + 0.4) * (1.0 - seg(t, self.last - 1.0, self.last)));
        special.max(ko)
    }

    /// How much the crowd cheers a dive at `t`, 0 to 1.
    fn cheer(&self, t: f64) -> f64 {
        self.dives
            .iter()
            .map(|&d| seg(t, d - 0.2, d + 0.2) * (1.0 - seg(t, d + 0.9, d + 1.7)))
            .fold(0.0f64, f64::max)
    }

    /// How much a strike stirs the crowd at `t`, 0 to 1.
    fn struck(&self, t: f64) -> f64 {
        self.strikes
            .iter()
            .map(|&s| seg(t, s - 0.1, s + 0.12) * (1.0 - seg(t, s + 0.6, s + 1.5)))
            .fold(0.0f64, f64::max)
    }

    /// How far the fallen have left at `t`, 0 to 1: they go over the last bar's first beat.
    fn leaving(&self, t: f64) -> f64 {
        seg(t, self.last, self.last + LEAVE_BEATS * self.beat)
    }

    /// Where catch `c`'s fighter is at `t` and whether the crowd is still carrying it, or `None` before it lands
    /// and after it leaves (the round card that puts it back, or the last bar).
    pub fn place(&self, c: &Catch, t: f64) -> Option<((f64, f64), bool)> {
        let age = t - c.t;
        if age < 0.0 || t >= c.end || self.leaving(t) >= 1.0 {
            return None;
        }
        // held up where the fall lands in the hands (out of a hole: brought there over the fence)
        if age < c.hold {
            let out = if c.hole { 1.0 - ease(age / CATCH) } else { 0.0 };
            let from = self.geo.front() + 8.0;
            return Some(((c.spot.0, c.spot.1 + (from - c.spot.1) * out), true));
        }
        let u = c.carried(age);
        if u >= 1.0 {
            return Some((c.seat, false));
        }
        Some((along(&c.way, u), true))
    }

    /// Catch `c`'s fighter in the hands at `t`, if it is there.
    fn held(&self, c: &Catch, t: f64) -> Option<Held> {
        let ((x, y), moving) = self.place(c, t)?;
        let age = t - c.t;
        // over the last bar they sink into the crowd
        let gone = self.leaving(t);
        let sat = ease((age - c.hold - 0.6 * c.long / CARRY) / 0.8);
        let rising = c.hole && age < CATCH;
        let lift = if rising {
            // off the ground under the stage's lip, up over the fence
            let u = age / CATCH;
            (Geo::FIELD_H + 0.5 * Geo::BALL_R - HELD) * (1.0 - ease(u)) + 52.0 * dmath::sin(u * dmath::PI)
        } else if c.hole {
            0.0
        } else {
            bounce(age)
        };
        // passed along on the hands, then bobbing on them, on the beat
        let on = ease((age - c.hold) / 0.4);
        let bob = 4.0 * on * dmath::sin(dmath::TAU * age / (2.0 * self.beat));
        let turns = (c.long / ROLL).round();
        let way = if c.seat.0 < c.spot.0 { -1.0 } else { 1.0 };
        let rock = if moving {
            0.0
        } else {
            7.0 * dmath::sin(dmath::PI * age / self.beat)
        };
        let size = 1.0 - (1.0 - SEATED) * sat;
        Some(Held {
            who: c.who,
            spot: c.spot,
            at: (x, y, HELD + lift + bob - 90.0 * gone * gone),
            scale: (if rising {
                0.32 + 0.68 * ease(age / (0.8 * CATCH))
            } else {
                size
            }) * (1.0 - 0.7 * gone),
            age,
            sat,
            roll: way * 360.0 * turns * c.carried(age) + rock,
            rising,
        })
    }

    /// Whoever comes out from under the stage at `t`, until the hands have it: its ball's middle and size. (A little longer:
    /// it is seen held.)
    pub(super) fn coming_out(&self, t: f64) -> impl Iterator<Item = ((f64, f64, f64), f64)> + '_ {
        let up = move |c: &&Catch| c.hole && (0.0..CATCH + OUT_HELD).contains(&(t - c.t));
        (self.catches.iter().filter(up))
            .filter_map(move |c| self.held(c, t))
            .map(|h| (h.at, Geo::BALL_R * h.scale))
    }

    /// Everyone in the crowd's hands at `t`, in landing order.
    pub fn all_held(&self, t: f64) -> Vec<Held> {
        self.catches.iter().filter_map(|c| self.held(c, t)).collect()
    }

    /// The caught, the carried and the watching fallen at `t` as the look kit draws them: who, and its ball, held up over
    /// the crowd by its hands.
    pub fn balls(&self, t: f64) -> Vec<(usize, Ball)> {
        self.all_held(t)
            .into_iter()
            .map(|h| {
                let mut ball = Ball::new(h.who, h.at);
                ball.scale = h.scale;
                ball.roll = (h.roll / 6.0).round() * 6.0;
                if h.rising {
                    // out of the dark under the stage
                    ball.tint = Some([0.25 + 0.75 * ease(h.age / (0.55 * CATCH)); 3]);
                } else {
                    // (more would bleach it: it stays who it is, and the light is under it and round it)
                    ball.glow = 0.12 * (1.0 - h.age / 0.3).max(0.0);
                    // it flattens as the hands give
                    let flat = FLAT * (1.0 - h.age / 0.22).max(0.0);
                    if flat > 0.0 {
                        ball.squash = Some((1.0 + 0.6 * flat, 1.0 - flat));
                    }
                }
                ball.contact = false;
                (h.who, ball)
            })
            .collect()
    }

    /// The floor point where the sign's holder stands: in the front row, left of the middle for the left side, right of
    /// it for the right, clear of the fallen's seats at both sides.
    pub fn sign_spot(&self, right: bool) -> (f64, f64) {
        let w = self.geo.side();
        let x = 0.40 * w;
        (if right { w - x } else { x }, self.geo.front() + FIRST_ROW)
    }

    /// What everyone does this moment: `people` the crowd, `fighters` the ones still on or over the stage, `colors` and
    /// `rings` each fighter's colour and its side's, `sign` the request whose sign is held up and whether on the right.
    pub fn audience<'a>(
        &self,
        now: &Now,
        people: &'a People,
        fighters: &Fighters,
        colors: &[V3],
        rings: &[V3],
        sign: Option<(&'a RequestArt, bool)>,
    ) -> Audience<'a> {
        let ring_of = |f: usize| rings.get(f).copied().unwrap_or([200.0; 3]);
        let tp = now.tp;
        let held: Vec<(Held, V3)> = self.all_held(tp).into_iter().map(|h| (h, ring_of(h.who))).collect();
        let diving: Vec<Diving> = self
            .catches
            .iter()
            .filter(|c| !c.hole && tp >= c.t - READY && tp < c.t + 0.5)
            .map(|c| Diving {
                spot: c.spot,
                ball: fighters.ball3(c.who, tp).map(|b| b.0).filter(|_| tp < c.t),
                ready: ease((tp - c.t + READY) / 0.35) * (1.0 - seg(tp, c.t + 0.05, c.t + 0.5)),
            })
            .collect();
        let sign = sign.filter(|(r, _)| r.handles.first().is_some_and(|h| !h.is_empty()));
        let holder = sign.and_then(|(_, right)| {
            let spot = self.sign_spot(right);
            (0..people.all.len()).min_by(|&a, &b| away(people.all[a].at, spot).total_cmp(&away(people.all[b].at, spot)))
        });
        let mut streaks = Vec::new();
        for c in self
            .catches
            .iter()
            .filter(|c| !c.hole && tp > c.t - 1.5 && tp < c.t + 0.22)
        {
            // where it flew over the last third of a second, up to its rim (the ball is glass: a light behind it bleaches
            // it)
            let at = |k: u32| fighters.flying(c.who, tp.min(c.t - 1e-6) - 0.02 * f64::from(k));
            let Some(ball) = at(0) else { continue };
            let pts: Vec<(f64, f64, f64)> = (0..18)
                .rev()
                .filter_map(at)
                .filter(|p| dmath::hypot(away((p.0, p.1), (ball.0, ball.1)), p.2 - ball.2) > 0.85 * Geo::BALL_R)
                .collect();
            if pts.len() > 2 {
                let own = colors.get(c.who).copied().unwrap_or([200.0; 3]);
                streaks.push(Streak {
                    pts,
                    col: mix(own, ring_of(c.who), 0.5),
                    k: 1.0 - seg(tp, c.t, c.t + 0.2),
                });
            }
        }
        let mut show = Audience {
            people,
            acts: Vec::new(),
            held,
            streaks,
            sign: sign.zip(holder).map(|((r, _), i)| (i, r)),
            pulse: now.pulse(),
        };
        let brink = fighters.on_the_brink(tp);
        show.acts = self.acts(now, people, &show.held, &diving, &brink, holder, &ring_of);
        show
    }

    /// Everyone's act at this moment.
    #[allow(clippy::too_many_arguments)]
    fn acts(
        &self,
        now: &Now,
        people: &People,
        held: &[(Held, V3)],
        diving: &[Diving],
        brink: &[((f64, f64, f64), f64)],
        holder: Option<usize>,
        ring_of: &dyn Fn(usize) -> V3,
    ) -> Vec<Act> {
        let (t, tp) = (now.t, now.tp);
        let (wild, cheer, struck) = (self.wild(tp), self.cheer(tp), self.struck(tp));
        let beats = t / self.beat;
        let mut acts: Vec<Act> = people
            .all
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let mut act = Act {
                    shade: 1.0,
                    ..Act::default()
                };
                // a sway over two beats, some against the others; every other one hops on the beat, more when it is wild
                let lag = 0.9 * p.ph2;
                let way = if p.ph < 0.35 { -1.0 } else { 1.0 };
                act.sway = way * (0.20 + 0.18 * p.ph2) * dmath::sin(dmath::PI * beats + lag);
                let up = dmath::sin(dmath::PI * (beats - 0.10 * p.ph)).abs();
                let lively = wild.max(0.7 * cheer).max(0.45 * struck);
                act.hop = up
                    * if (i + p.row) % 2 == 0 {
                        3.6 + 6.0 * lively
                    } else {
                        1.4 + 3.4 * lively
                    };
                // small waves of nodding heads run through the rows, along and back
                let far = p.at.0 / self.geo.side() + 0.16 * p.row as f64;
                let swell = 0.5 + 0.5 * dmath::sin(dmath::TAU * (1.3 * far - beats / 8.0));
                act.hop += 7.0 * swell * swell * up * (1.0 - 0.6 * lively);
                for c in self.catches.iter().filter(|c| !c.hole && tp >= c.t && tp < c.t + 1.7) {
                    // the ripple a landing sends outward
                    let d = away(p.at, c.spot);
                    let front = 40.0 + 560.0 * (tp - c.t);
                    let wave = (1.0 - (d - front).abs() / 95.0).max(0.0) * (1.0 - d / 850.0).max(0.0);
                    act.hop += 19.0 * wave;
                    // and the light that runs out with it
                    let ring = ring_of(c.who);
                    for (o, v) in act.lit.iter_mut().zip(ring) {
                        *o += v * 0.75 * wave * wave;
                    }
                }
                for d in diving {
                    // the gap where it will land: they step back from it, those before the fence to the side
                    let (dx, dy) = (p.at.0 - d.spot.0, p.at.1 - d.spot.1);
                    let far = dmath::hypot(dx, dy).max(1.0);
                    if far < GAP {
                        let to = far + (60.0 + far / GAP * (GAP - 60.0) - far) * d.ready;
                        let y = (dy * to / far).max(dy - 6.0);
                        let x = (to * to - y * y).max(0.0).sqrt();
                        act.step.0 += if dx < 0.0 { -x } else { x } - dx;
                        act.step.1 += y - dy;
                    }
                    if let Some(b) = d.ball {
                        // the diver's shadow comes down on them
                        act.shade *= 1.0 - 0.55 * fade(24.0, 88.0, away(p.at, (b.0, b.1)));
                    }
                }
                for (h, ring) in held {
                    let d = away(p.at, (h.at.0, h.at.1)) / 74.0;
                    let k = (0.38 + 0.8 * (1.0 - h.age / 0.5).max(0.0)) * h.scale / (1.0 + d * d * d * d);
                    for (o, c) in act.lit.iter_mut().zip(ring) {
                        *o += c * k;
                    }
                }
                // no phone by a held fighter: it goes down as one comes near
                let near = held.iter().map(|(h, _)| away(p.at, (h.at.0, h.at.1)));
                let near = near.chain(diving.iter().map(|d| away(p.at, d.spot) / d.ready.max(0.01)));
                let clear = 1.0 - fade(CLEAR.0, CLEAR.1, near.fold(f64::INFINITY, f64::min));
                if Some(i) == holder {
                    // both hands on the sign's board: they are drawn with it
                    return act;
                }
                let lift = |from: f64, by: f64| ease((by - from) / 0.25);
                // (each phone up at its own moment as it gets wild, up slowly)
                let films = if p.ph > 0.95 {
                    1.0
                } else {
                    ((p.ph - 0.95 + 0.30 * wild) / 0.06).clamp(0.0, 1.0)
                };
                let k = clear * ease(films);
                if k > 0.02 {
                    act.arms[usize::from(p.ph2 > 0.4)] = Arm::Phone(k);
                    return act;
                }
                // arms up: a few always, most as it gets wild, each at its own moment, pumping on the beat
                let always = p.ph2 > 0.91 && p.row > 0;
                // (and a few more now and then, for a bar or two each)
                let turn = dmath::sin(dmath::PI * beats / 8.0 + 40.0 * p.ph);
                let some = if p.row > 0 {
                    0.8 * ease((turn - 0.90) / 0.05)
                } else {
                    0.0
                };
                let k = lift(0.95 * p.ph, 1.25 * wild.max(0.62 * cheer).max(0.42 * struck)).max(if always {
                    0.9
                } else {
                    some
                });
                if k > 0.0 {
                    let out = 0.35 * dmath::sin(dmath::PI * beats + 3.0 * p.ph2);
                    let pump = k * (0.86 + 0.14 * up);
                    let both = p.ph2 < 0.55 || p.ph2 > 0.96;
                    if both || p.ph2 < 0.78 {
                        act.arms[0] = Arm::Up(pump, -out);
                    }
                    if both || p.ph2 >= 0.78 {
                        act.arms[1] = Arm::Up(pump, out);
                    }
                } else if p.row == 0 && p.ph2 < 0.7 {
                    act.arms = [Arm::Rail; 2];
                }
                act
            })
            .collect();
        // the hands: whoever is nearest reaches for the ball
        let view = &now.view;
        let mut reach = |at: (f64, f64, f64), by: (f64, f64), k: f64, scale: f64, wide: f64| {
            let (b, r) = on_screen(view, at, Geo::BALL_R * scale);
            let mut near: Vec<(f64, usize)> = people
                .all
                .iter()
                .enumerate()
                .filter(|&(i, p)| Some(i) != holder && p.up < 20.0)
                .map(|(i, p)| (away(p.at, by), i))
                .filter(|n| n.0 < REACH.1 * wide)
                .collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            for &(d, i) in near.iter().take(HOLDERS) {
                let k = k * fade(REACH.0 * wide, REACH.1 * wide, d);
                let p = &people.all[i];
                let act = &mut acts[i];
                let (x, y, h) = p.head(act);
                let s = view.to_screen(x, y, h);
                let head = HEAD * p.size * view.px_per_unit(x, y, h);
                // those before the ball hold it from under, over its rim; those behind show their fingers round it
                let front = view.depth(x, y, h) < view.depth(at.0, at.1, at.2);
                let grip = if front { 0.82 } else { 1.10 };
                for (arm, lr) in act.arms.iter_mut().zip([-1.0, 1.0]) {
                    let from = (s.0 + 1.62 * lr * head, s.1 + 1.45 * head);
                    let (dx, dy) = (from.0 + 0.5 * lr * head - b.0, from.1 - b.1);
                    let far = dmath::hypot(dx, dy).max(1e-6);
                    let to = (b.0 + dx / far * r * grip, b.1 + dy / far * r * grip);
                    if k > 0.05 && !matches!(*arm, Arm::Reach(was, _) if was > k) {
                        *arm = Arm::Reach(k, to);
                    }
                }
            }
        };
        for &(b, k) in brink {
            // the front row stretches up to a fighter that may come over the edge any moment
            reach(b, (b.0, self.geo.front() + FIRST_ROW), 0.9 * k, 1.0, 1.0);
        }
        for d in diving {
            if let Some(b) = d.ball {
                reach(b, d.spot, d.ready, 1.0, 1.25);
            }
        }
        for (h, _) in held.iter().filter(|(h, _)| !h.rising || h.age > 0.2) {
            reach(h.at, (h.at.0, h.at.1), h.scale.min(1.0), h.scale, 1.0);
        }
        acts
    }
}

impl Catch {
    /// How far along its way over the crowd it is `age` after it landed, 0 to 1.
    fn carried(&self, age: f64) -> f64 {
        ease((age - self.hold) / (1.25 * self.long / CARRY).max(0.5))
    }
}

/// A dive about to land in the crowd, or just landed.
struct Diving {
    /// Where the hands will catch it.
    spot: (f64, f64),
    /// Its ball's middle, until it lands.
    ball: Option<(f64, f64, f64)>,
    /// How far the people under it have opened up, 0 to 1.
    ready: f64,
}

/// The streak behind a diver.
struct Streak {
    /// Where it flew, oldest first, up to the ball's rim.
    pts: Vec<(f64, f64, f64)>,
    col: V3,
    /// How strong, 0 to 1.
    k: f64,
}

/// The thin lines off a diver's sides: how far across the way it flies (ball radii), how much of its streak each leaves
/// out at the tail, how wide it glows (ball radii) and how strong.
const LINES: [(f64, f64, f64, f64); 5] = [
    (-0.84, 0.50, 0.10, 0.42),
    (-0.44, 0.15, 0.13, 0.55),
    (0.08, 0.00, 0.15, 0.60),
    (0.50, 0.30, 0.12, 0.50),
    (0.86, 0.10, 0.10, 0.40),
];

impl Streak {
    /// The broad light it leaves in its own colour: a soft tail, as wide as the ball where it is, to a point where it
    /// came from.
    fn tail(&self, arr: &mut Img<f32>, view: &View) {
        let sp = view.to_screen_all(&self.pts);
        let n = sp.len() as f64 - 1.0;
        let last = self.pts[self.pts.len() - 1];
        let r = Geo::BALL_R * view.px_per_unit(last.0, last.1, last.2);
        let (mut lo, mut hi) = (sp[0], sp[0]);
        for p in &sp {
            lo = (lo.0.min(p.0), lo.1.min(p.1));
            hi = (hi.0.max(p.0), hi.1.max(p.1));
        }
        let span = |a: f64, b: f64, n: usize| ((a - r).max(0.0) as usize, ((b + r).max(0.0) as usize).min(n));
        let ((xa, xb), (ya, yb)) = (span(lo.0, hi.0, W), span(lo.1, hi.1, H));
        for y in ya..yb {
            for x in xa..xb {
                let mut k = 0.0f64;
                for (j, ab) in sp.windows(2).enumerate() {
                    let (d, w) = from_line((x as f64, y as f64), ab[0], ab[1]);
                    k = k.max((j as f64 + w) / n - d / r);
                }
                let k = ((k * 6.0 + bayer(x, y)).floor() / 6.0) * 0.9 * self.k;
                if k > 0.0 {
                    for (o, c) in arr.px_mut(x, y).iter_mut().zip(self.col) {
                        // (where two cross they make one light, not a white patch)
                        *o = (*o + (c * k) as f32).min(o.max(0.9 * c as f32));
                    }
                }
            }
        }
    }

    /// Draws it: the tail of its colour, and thin hot lines off its sides, as a fast thing leaves.
    fn draw(&self, arr: &mut Img<f32>, view: &View) {
        let r = Geo::BALL_R;
        let (a, b) = (self.pts[0], self.pts[self.pts.len() - 1]);
        let (sa, sb) = (view.to_screen(a.0, a.1, a.2), view.to_screen(b.0, b.1, b.2));
        let (dx, dy) = (sb.0 - sa.0, sb.1 - sa.1);
        let long = dmath::hypot(dx, dy).max(1e-6);
        self.tail(arr, view);
        for (off, skip, wide, k) in LINES {
            // across the way it flies, on the screen's plane: x, and up for what goes down the screen
            let (ox, oh) = (-dy / long * off * r, -dx / long * off * r);
            let from = (skip * (self.pts.len() - 2) as f64) as usize;
            let pts: Vec<(f64, f64, f64)> = self.pts[from..].iter().map(|p| (p.0 + ox, p.1, p.2 + oh)).collect();
            fx::trail(arr, view, &pts, wide * r, self.col, k * self.k);
        }
    }
}

/// The crowd this moment, as the look kit's frame draws it: the fence, the people, the light under each held fighter and
/// the dimming over it, a diver's streak and a landing's sparkles.
pub struct Audience<'a> {
    people: &'a People,
    /// What each person does.
    pub acts: Vec<Act>,
    /// Everyone in the hands, with its side's ring colour.
    pub held: Vec<(Held, V3)>,
    streaks: Vec<Streak>,
    /// The sign's holder and what it says.
    sign: Option<(usize, &'a RequestArt)>,
    pulse: f64,
}

/// The kinds of thing the crowd draws among the balls, by key from [`OWN`]: a person each, then these.
const RAIL: u64 = 100_000;
const UNDER: u64 = 200_000;
const OVER: u64 = 300_000;
const TRAIL: u64 = 400_000;

impl Audience<'_> {
    /// The things drawn among the balls, by depth.
    pub fn items(&self, items: &mut Vec<Item>) {
        let mut add = |at: (f64, f64, f64), key: u64| items.push(Item { at, key: OWN + key });
        for (i, (p, act)) in self.people.all.iter().zip(&self.acts).enumerate() {
            add(p.head(act), i as u64);
        }
        add(self.people.rail_at(), RAIL);
        for (i, (h, _)) in self.held.iter().enumerate() {
            let (x, y, z) = h.at;
            add((x, y - 1.0, z), UNDER + i as u64);
            add((x, y + 1.0, z), OVER + i as u64);
        }
        for (i, streak) in self.streaks.iter().enumerate() {
            // behind its ball
            if let Some(&(x, y, z)) = streak.pts.last() {
                add((x, y - 4.0, z), TRAIL + i as u64);
            }
        }
    }

    /// Draws the thing of `key` (from [`OWN`]).
    pub fn draw_item(&self, key: u64, fr: &mut Frame, view: &View) {
        if key >= TRAIL {
            let mut arr = fr.array();
            self.streaks[(key - TRAIL) as usize].draw(&mut arr, view);
            fr.set_array(&arr, None);
        } else if key >= OVER {
            let (h, _) = &self.held[(key - OVER) as usize];
            dim(fr, view, h);
        } else if key >= UNDER {
            let (h, ring) = &self.held[(key - UNDER) as usize];
            glow_under(fr, view, h, *ring);
        } else if key == RAIL {
            self.people.draw_rail(fr, view, self.pulse);
        } else {
            let i = key as usize;
            let (p, act) = (&self.people.all[i], &self.acts[i]);
            if i >= self.people.amid {
                amid(fr, view, p, act);
                return;
            }
            p.draw(fr, view, act);
            if let Some((_, request)) = self.sign.filter(|s| s.0 == i)
                && let Some(handle) = request.handles.first()
            {
                let (x, y, h) = p.head(act);
                let r = HEAD * p.size * view.px_per_unit(x, y, h);
                let s = view.to_screen(x, y, h);
                fx::held_sign(&mut fr.pil, handle, s, r, p.sleeve(), LIGHT.map(|c| c / 255.0));
            }
        }
    }

    /// Over the world: a landing's burst round the ball, and the ring of sparkles it throws outward, in its side's colour.
    pub fn over_world(&self, arr: &mut Img<f32>, view: &View) {
        for (h, ring) in self.held.iter().filter(|(h, _)| !h.rising && h.age < 0.75) {
            burst(arr, view, h, *ring);
            let spot = h.spot;
            let u = h.age / 0.75;
            let out = Geo::BALL_R * (1.15 + 2.3 * (1.0 - (1.0 - u) * (1.0 - u)));
            for k in 0..18u32 {
                let a = dmath::TAU * (f64::from(k) + 0.4 * f64::from(k % 3)) / 18.0;
                let far = out * (1.0 - 0.13 * f64::from(k % 3));
                let up = 26.0 * dmath::sin(u * dmath::PI) * (1.0 + 0.5 * f64::from(k % 2)) - 24.0 * u * u;
                let at = (spot.0 + far * dmath::cos(a), spot.1 + far * dmath::sin(a), HELD + up);
                let s = view.to_screen(at.0, at.1, at.2);
                // a third of them twinkle out early
                let k0 = (1.0 - u / (0.7 + 0.15 * f64::from(k % 3))).clamp(0.0, 1.0);
                sparkle(arr, s, 1.0 + 3.4 * k0, *ring, k0);
            }
        }
    }
}

/// Draws a person who stands in a gap of the stage or beside it: whatever is nearer to the camera, as the floor before
/// it, hides it.
fn amid(fr: &mut Frame, view: &View, p: &Person, act: &Act) {
    let (x, y, h) = p.head(act);
    let r = HEAD * p.size * view.px_per_unit(x, y, h);
    let s = view.to_screen(x, y, h);
    let span = |a: f64, b: f64, n: usize| (a.max(0.0) as usize, (b.ceil().max(0.0) as usize).min(n));
    let ((xa, xb), (ya, yb)) = (
        span(s.0 - 7.0 * r, s.0 + 7.0 * r, W),
        span(s.1 - 7.0 * r, s.1 + 9.0 * r, H),
    );
    if xa >= xb || ya >= yb {
        return;
    }
    let row = |y: usize| (y * W + xa) * 3..(y * W + xb) * 3;
    let was: Vec<Vec<u8>> = (ya..yb).map(|y| fr.pil.data[row(y)].to_vec()).collect();
    p.draw(fr, view, act);
    let own = view.depth(x, y, h) as f32;
    for (y, was) in (ya..yb).zip(&was) {
        let near = &fr.dep.data[y * W + xa..y * W + xb];
        for ((now, was), _) in (fr.pil.data[row(y)].chunks_exact_mut(3))
            .zip(was.chunks_exact(3))
            .zip(near)
            .filter(|(_, d)| **d < own)
        {
            now.copy_from_slice(was);
        }
    }
}

/// How long a landing's ring of light runs out over the crowd, and how long its dust hangs, seconds.
const WAVE_S: f64 = 0.34;
const DUST_S: f64 = 0.62;

/// The burst of a landing round the held fighter `h`, never over its ball: a thick ring of light in its side's colour
/// running out flat over the heads, hot at first, and puffs of dust rolling out from under it.
fn burst(arr: &mut Img<f32>, view: &View, h: &Held, ring: V3) {
    let ((bx, by), br) = on_screen(view, h.at, Geo::BALL_R * h.scale);
    let ((sx, sy), r) = on_screen(view, (h.spot.0, h.spot.1, HELD - 14.0), Geo::BALL_R);
    let mut lay = |x: usize, y: usize, c: V3, k: f64| {
        let ball = dmath::hypot(x as f64 + 0.5 - bx, y as f64 + 0.5 - by);
        if k > 0.0 && ball > br + 0.5 {
            for (o, v) in arr.px_mut(x, y).iter_mut().zip(c) {
                *o += (v as f32 - *o) * k.min(1.0) as f32;
            }
        }
    };
    let span = |a: f64, b: f64, n: usize| (a.floor().max(0.0) as usize, (b.ceil().max(0.0) as usize).min(n));
    // the dust, dithered to a hard edge: lit from the middle on its top
    let u = h.age / DUST_S;
    if u < 1.0 {
        let gone = 1.0 - (1.0 - u) * (1.0 - u);
        for i in 0..11u32 {
            let k = f64::from(i);
            let a = dmath::TAU * (k + 0.5 * f64::from(i % 2)) / 11.0;
            let far = r * (0.95 + (1.0 + 0.35 * f64::from(i % 3)) * gone);
            let c = (
                sx + far * dmath::cos(a),
                sy + 0.72 * far * dmath::sin(a) - 0.25 * r * gone,
            );
            let pr = r * (0.30 + 0.26 * gone + 0.06 * f64::from(i % 3)) * (1.0 - 0.5 * u * u);
            let ((xa, xb), (ya, yb)) = (span(c.0 - pr, c.0 + pr, W), span(c.1 - pr, c.1 + pr, H));
            for y in ya..yb {
                for x in xa..xb {
                    let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
                    let d = dmath::hypot(dx, dy) / pr;
                    // it thins out in the pixels' pattern
                    if d < 1.0 && bayer(x, y) > 1.6 * u - 0.6 {
                        let top = (0.55 - 0.45 * dy / pr).clamp(0.0, 1.0);
                        let col = mix(mix(ring, DUST, 0.45).map(|v| 0.45 * v), mix(ring, DUST, 0.7), top);
                        lay(x, y, col, 0.80 * (1.0 - 0.5 * u));
                    }
                }
            }
        }
    }
    // the ring of light over the heads
    let u = h.age / WAVE_S;
    if u < 1.0 {
        let ra = r * (1.15 + 2.5 * (1.0 - (1.0 - u) * (1.0 - u)));
        let wide = 1.2 + 0.30 * r * (1.0 - u);
        let ((xa, xb), (ya, yb)) = (span(sx - ra - wide, sx + ra + wide, W), span(sy - ra, sy + ra, H));
        let col = mix(ring, [255.0; 3], 0.75 * (1.0 - u)).map(|v| 1.15 * v);
        for y in ya..yb {
            for x in xa..xb {
                let (dx, dy) = (x as f64 + 0.5 - sx, (y as f64 + 0.5 - sy) / 0.72);
                let d = (dmath::hypot(dx, dy) - ra).abs() / (wide / 2.0);
                let k = (1.35 - d).clamp(0.0, 1.0) * (1.0 - u * u);
                let k = ((k * 5.0 + bayer(x, y)).floor() / 5.0).min(1.0);
                lay(x, y, col, 0.9 * k);
            }
        }
    }
}

/// A four-pointed sparkle at screen point `s`, its points `r` pixels long: a white-hot middle, points in `col` whatever
/// they lie over, `k` bright.
pub(super) fn sparkle(arr: &mut Img<f32>, s: (f64, f64), r: f64, col: V3, k: f64) {
    if k <= 0.0 {
        return;
    }
    let (cx, cy) = (s.0.round() as i64, s.1.round() as i64);
    let n = r.round() as i64;
    let mut lay = |x: i64, y: i64, c: V3, k: f64| {
        if x >= 0 && y >= 0 && x < W as i64 && y < H as i64 {
            for (o, v) in arr.px_mut(x as usize, y as usize).iter_mut().zip(c) {
                *o += (v as f32 - *o) * k.min(1.0) as f32;
            }
        }
    };
    for d in -n..=n {
        let f = 1.0 - d.abs() as f64 / (n as f64 + 1.0);
        let c = if d == 0 {
            [320.0; 3]
        } else {
            mix(col, [255.0; 3], if d.abs() == 1 { 0.55 } else { 0.08 })
        };
        lay(cx + d, cy, c, k * (0.45 + 0.85 * f));
        if d != 0 {
            lay(cx, cy + d, c, k * (0.45 + 0.85 * f));
        }
    }
}

/// The light under a held fighter: a band in its side's colour on the hands that hold it, as its ring lay on the boards,
/// and its glow on the people round it.
fn glow_under(fr: &mut Frame, view: &View, h: &Held, ring: V3) {
    let ((sx, sy), r) = on_screen(view, h.at, Geo::BALL_R * h.scale);
    let k = if h.rising { ease(h.age / CATCH) } else { 1.0 } * (0.75 + 0.5 * (1.0 - h.age / 0.4).max(0.0));
    // the band lies flat a little under the ball's middle
    let (cy, ra, rb) = (sy + 0.42 * r, 1.30 * r, 1.30 * r * 0.72);
    let (wa, wb) = (1.75 * ra, 1.75 * rb);
    let span = |a: f64, b: f64, n: usize| (a.floor().max(0.0) as usize, (b.ceil().max(0.0) as usize).min(n));
    let ((xa, xb), (ya, yb)) = (span(sx - wa, sx + wa, W), span(cy - wb, cy + wb, H));
    for y in ya..yb {
        for x in xa..xb {
            let (u, v) = ((x as f64 - sx) / ra, (y as f64 - cy) / rb);
            let d = (u * u + v * v).sqrt();
            let band = (1.0 - ((d - 1.0) * ra / 1.6).abs()).clamp(0.0, 1.0);
            let soft = (1.0 - d / 1.75).max(0.0);
            // in steps, dithered, like every glow here
            let soft = ((soft * 0.62 * 6.0 + bayer(x, y)).floor() / 6.0).max(0.0);
            let i = (y * W + x) * 3;
            for (o, c) in fr.pil.data[i..i + 3].iter_mut().zip(ring) {
                *o = (f64::from(*o) + c * k * (0.95 * band + soft)).min(255.0) as u8;
            }
        }
    }
}

/// Dims a seated fighter by a third: the match goes on without it.
fn dim(fr: &mut Frame, view: &View, h: &Held) {
    let k = 1.0 - 0.34 * h.sat;
    if k > 0.99 {
        return;
    }
    let ((sx, sy), r) = on_screen(view, h.at, Geo::BALL_R * h.scale);
    let r = r + 0.5;
    let span = |a: f64, b: f64, n: usize| (a.floor().max(0.0) as usize, (b.ceil().max(0.0) as usize).min(n));
    let ((xa, xb), (ya, yb)) = (span(sx - r, sx + r + 1.0, W), span(sy - r, sy + r + 1.0, H));
    for y in ya..yb {
        for x in xa..xb {
            let (u, v) = (x as f64 - sx, y as f64 - sy);
            if u * u + v * v <= r * r {
                let i = (y * W + x) * 3;
                for o in &mut fr.pil.data[i..i + 3] {
                    *o = (f64::from(*o) * k) as u8;
                }
            }
        }
    }
}

/// How big a seated fallen fighter is.
pub(super) fn seat_radius() -> f64 {
    SEATED * Geo::BALL_R
}

/// How many seats a column has on the stage `geo`: as many as sit whole on the screen of the whole-stage view, at most
/// [`COLUMN`].
fn column(geo: &Geo) -> usize {
    let (x0, y0, _) = geo.whole();
    let view = geo.view((x0, y0, 1.0), (0.0, 0.0));
    let fits = |k: usize| {
        let y = geo.front() + SEATS_FROM + k as f64 * SEAT_STEP;
        let ((_, sy), r) = on_screen(&view, (x0, y, HELD), seat_radius());
        sy + r <= SEATS_FOOT
    };
    (1..COLUMN).take_while(|&k| fits(k)).count() + 1
}

/// The `k`th seat (from 0) at the frame's left side (`right`: the right) on the stage `geo`: in the front crowd below the
/// stage's face, down a column of [`column`] seats, each its ball and [`SEAT_PX`] in from the frame's side in the
/// whole-stage view, and then a column further in.
pub(super) fn seat(geo: &Geo, k: usize, right: bool) -> (f64, f64) {
    let (x0, y0, _) = geo.whole();
    let view = geo.view((x0, y0, 1.0), (0.0, 0.0));
    let rows = column(geo);
    let y = geo.front() + SEATS_FROM + (k % rows) as f64 * SEAT_STEP;
    let px = view.px_per_unit(x0, y, HELD);
    let x = x0 - (W as f64 / 2.0 - SEAT_PX) / px + 1.34 * seat_radius() + (k / rows) as f64 * SEAT_STEP;
    (if right { geo.side() - x } else { x }, y)
}

/// How far the seats of the first column (a second one fills only when the match is nearly over) reach in from the
/// stage's side, and a little room.
fn seats_inner(geo: &Geo) -> f64 {
    let far = (0..column(geo)).map(|k| seat(geo, k, false).0).fold(0.0f64, f64::max);
    far + seat_radius() + 6.0
}

/// How far in from the stage's sides the hands catch a dive at least: past the seats' column by a caught ball, so a
/// catch never lands on a seated fallen.
pub(super) fn catch_inner(geo: &Geo) -> f64 {
    seats_inner(geo) + Geo::BALL_R
}

#[cfg(test)]
mod tests {
    use super::super::geo::on_screen;
    use super::super::tests::{art, cracking, every_kit, kept, matches, picture};
    use super::*;
    use bf_stagedive::time::VIDEO;

    /// Ruling 42: up to five fallen at each side (seven on the bigger stages) sit whole on the screen, at its sides in the
    /// front crowd before the stage (never over the floor), apart from each other, and clear of the requester's sign.
    #[test]
    fn seats_sit_on_screen_below_the_floor_apart() {
        for n in 5..=8u8 {
            let geo = Geo::new(n);
            let r = seat_radius();
            // the desk allows any head count on any stage: up to four a side, or five fallen of a Free For All at one
            let (left, right) = if n == 5 { (5, 4) } else { (7, 7) };
            let seats: Vec<(f64, f64)> = (0..left)
                .map(|k| seat(&geo, k, false))
                .chain((0..right).map(|k| seat(&geo, k, true)))
                .collect();
            let (x0, y0, _) = geo.whole();
            let view = geo.view((x0, y0, 1.0), (0.0, 0.0));
            for (i, &(x, y)) in seats.iter().enumerate() {
                let ((sx, sy), rp) = on_screen(&view, (x, y, HELD), r);
                assert!(sx - rp >= 0.0 && sx + rp <= 360.0, "{n}: seat {i} at x {sx:.1}");
                assert!(y - r >= geo.front() && sy + rp <= 640.0, "{n}: seat {i} at row {sy:.1}");
                for (j, &(ox, oy)) in seats.iter().enumerate().skip(i + 1) {
                    let d = dmath::hypot(x - ox, y - oy);
                    assert!(d >= 2.0 * r, "{n}: seats {i} and {j} {d:.1} apart");
                }
            }
            // the first column sits out at the frame's side, the next one further in
            let next = column(&geo);
            assert!(seat(&geo, next, false).0 > seat(&geo, 0, false).0);
            assert_eq!(seat(&geo, 0, true).0, geo.side() - seat(&geo, 0, false).0);
        }
        // the sign, held over the front rows, keeps clear of the seats
        let crowd = Crowd::of(&matches()[1], &Geo::new(matches()[1].stage));
        let r = seat_radius();
        for right in [false, true] {
            // the longest handle's board, on the screen of the whole-stage view
            let (x0, y0, _) = crowd.geo.whole();
            let view = crowd.geo.view((x0, y0, 1.0), (0.0, 0.0));
            let (x, y) = crowd.sign_spot(right);
            let (at, _) = on_screen(&view, (x, y, HELD), r);
            let half = crate::font::text_mask("@longest_handle", 1).w as f64 / 2.0 + 4.0;
            for k in 0..7 {
                let (sx, sy) = seat(&crowd.geo, k, right);
                let (s, rp) = on_screen(&view, (sx, sy, HELD), r);
                assert!(
                    (at.0 - s.0).abs() > rp + half,
                    "the sign at {at:?} over seat {k} at {s:?}"
                );
            }
        }
    }

    /// A catch never lands on a seated fallen (the merge's item 2): while the hands hold a dive up where they caught
    /// it, its ball keeps clear of every fighter already sitting.
    #[test]
    fn a_catch_never_lands_on_a_seated_fallen() {
        let mut seen = 0;
        for (i, m) in matches().iter().chain([cracking()]).enumerate() {
            let geo = Geo::new(m.stage);
            let crowd = Crowd::of(m, &geo);
            let caught = geo.ball_r();
            let r = seat_radius();
            for c in &crowd.catches {
                for t in (0..=10).map(|j| c.t + CATCH * f64::from(j) / 10.0) {
                    let Some(((x, y), true)) = crowd.place(c, t) else {
                        continue;
                    };
                    seen += 1;
                    for o in &crowd.catches {
                        if let Some(((sx, sy), false)) = crowd.place(o, t) {
                            let d = dmath::hypot(x - sx, y - sy);
                            assert!(
                                d >= caught + r,
                                "match {i} at {t:.2}: fighter {} caught {d:.1} from fighter {} seated at {:?}",
                                c.who,
                                o.who,
                                (sx, sy)
                            );
                        }
                    }
                }
            }
        }
        assert!(seen > 100, "{seen} held");
    }

    /// Every fallen fighter is carried to its seat, sits there watching apart from the others, and the crowd lets
    /// it go over the last bar (Ruling 43): from the last bar's second beat on, nobody is in the crowd.
    #[test]
    fn the_fallen_sit_apart_and_leave_over_the_last_bar() {
        let mut seen = 0;
        for (i, m) in matches().iter().chain([cracking()]).enumerate() {
            let geo = Geo::new(m.stage);
            let crowd = Crowd::of(m, &geo);
            let r = seat_radius();
            let gone = crowd.last + LEAVE_BEATS * crowd.beat;
            for t in (0..(VIDEO * 10.0) as usize).map(|f| f as f64 / 10.0) {
                let sat: Vec<(f64, f64)> = crowd
                    .catches
                    .iter()
                    .filter_map(|c| crowd.place(c, t))
                    .filter(|p| !p.1)
                    .map(|p| p.0)
                    .collect();
                for (a, p) in sat.iter().enumerate() {
                    assert!(p.1 - r >= geo.front(), "match {i} at {t}: a fallen over the floor");
                    for q in &sat[a + 1..] {
                        assert!(
                            dmath::hypot(p.0 - q.0, p.1 - q.1) >= 2.0 * r,
                            "match {i} at {t}: {p:?} on {q:?}"
                        );
                    }
                }
                seen += sat.len();
                if t >= gone {
                    assert!(
                        crowd.catches.iter().all(|c| crowd.place(c, t).is_none()),
                        "match {i}: a fallen still in the crowd at {t}"
                    );
                }
            }
        }
        assert!(seen > 1000, "{seen} seated fallen looked at");
    }

    /// Up to three times a second, over a whole match: the picture's moment and the crowd in it.
    fn each_moment(m: &'static Match, mut look: impl FnMut(&super::super::DivePicture, &Now, &Audience<'_>)) {
        let pic = kept(m, false);
        for f in (0..(VIDEO * 30.0) as usize).step_by(10) {
            let now = pic.now(f as f64 / 30.0, [40.0; 3]);
            let show = pic
                .crowd
                .audience(&now, &pic.people, &pic.fighters, &pic.colors, &pic.rings, None);
            look(pic, &now, &show);
        }
    }

    /// VD2: as a dive lands its hands are there: at least eight people reach for it, six of their hands or more on the
    /// ball's rim or over it; and a moment before, the people under it have opened a gap.
    #[test]
    fn the_hands_are_where_a_dive_lands() {
        let mut seen = 0;
        for (i, m) in matches().iter().enumerate() {
            let pic = kept(m, false);
            for c in pic.crowd.catches.iter().filter(|c| !c.hole) {
                let (x, y, _) = pic.geo.whole();
                let mut now = pic.now(c.t, [40.0; 3]);
                now.view = pic.geo.view((x, y, 1.0), (0.0, 0.0));
                let crowd_at = |tp: f64, now: &mut Now| {
                    now.tp = tp;
                    pic.crowd
                        .audience(now, &pic.people, &pic.fighters, &pic.colors, &pic.rings, None)
                        .acts
                };
                let acts = crowd_at(c.t + 0.03, &mut now);
                let (b, r) = on_screen(&now.view, (c.spot.0, c.spot.1, HELD), Geo::BALL_R);
                let (mut reaching, mut on) = (0, 0);
                for (p, act) in pic.people.all.iter().zip(&acts) {
                    if act.arms.iter().any(|a| matches!(a, Arm::Reach(k, _) if *k > 0.3)) {
                        reaching += 1;
                        let hands = p.hands(&now.view, act).0;
                        on += hands.iter().filter(|h| away(**h, b) < 1.35 * r).count();
                    }
                }
                assert!(
                    (8..=HOLDERS * (2 + pic.crowd.all_held(c.t + 0.03).len())).contains(&reaching) && on >= 6,
                    "match {i}: {reaching} reach for fighter {}, {on} hands on it",
                    c.who
                );
                let acts = crowd_at(c.t - 0.12, &mut now);
                let nearest = pic
                    .people
                    .all
                    .iter()
                    .zip(&acts)
                    .map(|(p, a)| away((p.at.0 + a.step.0, p.at.1 + a.step.1), c.spot))
                    .fold(f64::INFINITY, f64::min);
                assert!(nearest > 40.0, "match {i}: someone {nearest:.0} from where it lands");
                seen += 1;
            }
        }
        assert!(seen > 20, "{seen} catches");
    }

    /// The crowd stays off the play: no head and no hand of it is over a fighter standing on the stage, not even when the
    /// front row reaches up to one on the brink. And phones: one in twenty at rest, about a third while a special fires,
    /// none by the fallen.
    #[test]
    fn people_never_cover_a_live_fighter() {
        let (mut seen, mut brinks, mut wild, mut rest) = (0, 0, Vec::new(), Vec::new());
        for (i, m) in matches().iter().take(5).enumerate() {
            each_moment(m, |pic, now, show| {
                let view = &now.view;
                brinks += usize::from(pic.fighters.on_the_brink(now.tp).iter().any(|b| b.1 > 0.5));
                let live: Vec<_> = (0..m.fighters.len())
                    .filter(|&f| pic.fighters.flying(f, now.tp).is_none())
                    .filter_map(|f| pic.fighters.ball3(f, now.tp))
                    .filter(|b| b.0.2 >= Geo::BALL_R - 1.0)
                    .map(|(at, r)| on_screen(view, at, r))
                    .collect();
                let mut phones = 0;
                for (p, act) in pic.people.all.iter().zip(&show.acts) {
                    let (mut pts, r) = p.hands(view, act);
                    let (x, y, h) = p.head(act);
                    pts.push(view.to_screen(x, y, h));
                    for (b, rb) in &live {
                        let near = pts.iter().map(|q| away(*q, *b)).fold(f64::INFINITY, f64::min);
                        assert!(
                            near > rb + 0.8 * r,
                            "match {i} at {:.2}: {:?} over a fighter",
                            now.t,
                            p.at
                        );
                        seen += 1;
                    }
                    if act.arms.iter().any(|a| matches!(a, Arm::Phone(_))) {
                        phones += 1;
                        for (h, _) in &show.held {
                            assert!(away(p.at, (h.at.0, h.at.1)) > 150.0, "match {i}: a phone by a fallen");
                        }
                    }
                }
                let share = f64::from(phones) / pic.people.all.len() as f64;
                let k = pic.crowd.wild(now.tp);
                if show.held.is_empty() {
                    if k == 0.0 {
                        rest.push(share);
                    } else if k == 1.0 {
                        wild.push(share);
                    }
                }
            });
        }
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        assert!(seen > 10_000 && brinks > 5, "{seen} looked at, {brinks} on the brink");
        assert!((0.02..0.09).contains(&mean(&rest)), "{:.3} phones at rest", mean(&rest));
        assert!(
            (0.22..0.45).contains(&mean(&wild)),
            "{:.3} phones in a special",
            mean(&wild)
        );
    }

    /// The crowd is the same crowd every time: made twice and asked twice, everyone stands and does the same.
    #[test]
    fn the_crowd_is_the_same_every_time() {
        let m = &matches()[1];
        let (a, b) = (picture(m, art(m, 30)), picture(m, art(m, 30)));
        assert_eq!(a.people, b.people);
        for f in [40, 400, 900, 1500] {
            let now = a.now(f as f64 / 30.0, [40.0; 3]);
            let acts = |p: &super::super::DivePicture| {
                p.crowd
                    .audience(&now, &p.people, &p.fighters, &p.colors, &p.rings, None)
                    .acts
            };
            assert_eq!(acts(&a), acts(&b));
        }
        // and it is a crowd: nobody shares a place, and every kind of head is in it
        for (i, p) in a.people.all.iter().enumerate() {
            assert!(a.people.all[i + 1..].iter().all(|q| (q.at, q.up) != (p.at, p.up)));
        }
        assert!(a.people.all.len() > 120, "{} people", a.people.all.len());
    }

    /// Two fighters in the hands are never one over the other: neither where they sit nor on the way there.
    #[test]
    fn the_carried_pass_each_other_by() {
        let mut least = f64::INFINITY;
        for (i, m) in matches().iter().chain([cracking()]).chain(every_kit()).enumerate() {
            let crowd = Crowd::of(m, &Geo::new(m.stage));
            for t in (0..(VIDEO * 15.0) as usize)
                .map(|f| f as f64 / 15.0)
                .filter(|&t| t < crowd.last)
            {
                let held = crowd.all_held(t);
                for (k, a) in held.iter().enumerate() {
                    for b in &held[k + 1..] {
                        let d = away((a.at.0, a.at.1), (b.at.0, b.at.1)) / (Geo::BALL_R * (a.scale + b.scale));
                        least = least.min(d);
                        assert!(d > 0.90, "match {i} at {t:.2}: {} and {} {d:.2} apart", a.who, b.who);
                    }
                }
            }
        }
        println!("nearest: {least:.2} of touching");
    }
}
