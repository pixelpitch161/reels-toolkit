//! The crowd's part (design 6.1, 6.2): the hands catching each fighter that is knocked out and holding it up for the rest
//! of the fight; arms and phones up while a special fires and at the K.O. (XV3, the picture only: there are no crowd
//! sounds); and the requester's sign held up over a front-row head.
//!
//! A knock-out: before it lands the people under it open a gap and throw their arms up to it; it sinks into their hands,
//! and a ring of sparkles and a ripple of hops run outward through the crowd. Then it lies on their hands and goes where
//! the cue sheet says ([`super::cue::Carry`]): whoever is nearest holds it ([`Audience::acts`]), so the hands follow it by
//! themselves. Some of them stand in the gaps of the stage and between its arms.
//!
//! Over the last bar they leave, sinking into the crowd, so the world behind the returning line-up card is frame 0's
//! again (Ruling 43). Every time here is the picture's time; only the sway and the hops go by the music's.

use bf_core::dmath;
use bf_dive::kit::Slot;

use super::camera::{CamKey, cam_at};
use super::cards::RequestArt;
use super::cue::Cues;
use super::festival::{LIGHT, OWN};
use super::fighters::{Fighters, seg};
use super::fx::DUST;
use super::geo::{Geo, on_screen};
use super::pen::mix;
use super::people::{Act, Arm, FIRST_ROW, HEAD, People, Person, from_line};
use super::scene::Now;
use crate::boxlook::{Ball, Frame, Img, Item, View, fx};
use crate::camera::V3;
use crate::config::{H, W};
use crate::ring::bayer;

/// How long those who are out take to leave over the last bar, in beats.
const LEAVE_BEATS: f64 = 1.0;
/// How high over the boards the crowd holds a fighter's middle.
pub(super) const HELD: f64 = 15.0;
/// How far a ball rolls on the hands as they carry it one floor unit to the side, degrees.
const ROLL: f64 = 0.6;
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

/// How long after the last one has landed the crowd starts to carry off who lies in the winners' picture, and how long it
/// takes for that: at least, more for each square, and at most. In beats.
const WAITS: f64 = 0.5;
const CARRIES: (f64, f64, f64) = (1.0, 1.0, 5.0);
/// How many squares it carries somebody at most.
const FARTHEST: f64 = 9.0;

/// As the camera `cam` closes in on who wins, the crowd carries off everyone who would lie in that picture of the stage
/// `geo`, the shortest way that is open: the end shows the winners alone.
pub fn carry_off(cues: &mut Cues, geo: &Geo, cam: &[CamKey]) {
    let (beat, clock) = (cues.beat(), cues.clock);
    let last = (f64::from(clock.bars) - 1.0) * clock.bar;
    let Some(from) = cues.ko().map(|o| o.lands + WAITS * beat).filter(|&t| t < last) else {
        return;
    };
    // (it drifts back until then: nothing before that shows more)
    let view = geo.view(cam_at(cam, last), (0.0, 0.0));
    let seen = |c: f64, r: f64| {
        let (x, y) = geo.tc(c, r);
        let ((x, y), r) = on_screen(&view, (x, y, HELD), 1.12 * Geo::BALL_R);
        x + r > 0.0 && x - r < W as f64 && y + r > 0.0 && y - r < H as f64
    };
    let far = i32::from(geo.cols.max(geo.rows)) + 1;
    for c in &mut cues.extras.carries {
        let [(lands, x, y), (rests, x1, y1), (end, ..)] = c.way[..] else {
            continue;
        };
        let u = ease(seg(from, lands, rests));
        let (x, y) = (x + (x1 - x) * u, y + (y1 - y) * u);
        let ways = [(-1, 0), (1, 0), (0, 1)].into_iter().filter(|&(dx, dy)| {
            let (c, r) = (x.round() as i32, y.round() as i32);
            (1..=far).all(|n| !geo.on(c + n * dx, r + n * dy))
        });
        let ends = ways.filter_map(|(dx, dy)| {
            let at = |k: i32| (x + 0.1 * f64::from(k * dx), y + 0.1 * f64::from(k * dy));
            let k = (0..(10.0 * FARTHEST) as i32).find(|&k| !seen(at(k).0, at(k).1))?;
            Some((0.1 * f64::from(k), at(k)))
        });
        if let Some((d, to)) = ends.min_by(|a, b| a.0.total_cmp(&b.0)).filter(|e| e.0 > 0.0) {
            let long = (CARRIES.0 + CARRIES.1 * d).min(CARRIES.2) * beat;
            let there = (from + long).min(last);
            c.way = vec![c.way[0], (from, x, y), (there, to.0, to.1), (end, to.0, to.1)];
        }
    }
}

/// One fighter caught by the crowd.
#[derive(Clone, Debug, PartialEq)]
pub struct Catch {
    /// The fighter.
    pub who: usize,
    /// When it lands in the crowd.
    pub t: f64,
    /// Where the hands catch it.
    pub spot: (f64, f64),
    /// Its way over their hands: when it is over which floor point, from the spot on.
    way: Vec<(f64, (f64, f64))>,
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
    /// Turned this far, degrees.
    roll: f64,
}

/// The crowd's part over the whole match, worked out once.
#[derive(Clone, Debug, PartialEq)]
pub struct Crowd {
    geo: Geo,
    /// Every catch, in landing order.
    pub catches: Vec<Catch>,
    /// When each special strikes: its big beat.
    specials: Vec<f64>,
    /// The big beat of each turn that hits somebody.
    strikes: Vec<f64>,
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

impl Crowd {
    /// The crowd's part in the fight `cues` plays on the stage `geo`.
    pub fn new(cues: &Cues, geo: &Geo) -> Crowd {
        let catches = cues.extras.carries.iter().map(|c| {
            let way: Vec<_> = c.way.iter().map(|&(t, c, r)| (t, geo.tc(c, r))).collect();
            Catch {
                who: c.who,
                t: way[0].0,
                spot: way[0].1,
                way,
            }
        });
        let specials = cues.acts.iter().filter(|a| a.plays.is_some_and(Slot::special));
        Crowd {
            geo: *geo,
            catches: catches.collect(),
            specials: specials.map(|a| a.t_one).collect(),
            strikes: cues
                .acts
                .iter()
                .filter(|a| !a.does.is_empty())
                .map(|a| a.t_one)
                .collect(),
            ko: cues.ko().map(|o| o.lands),
            last: (f64::from(cues.clock.bars) - 1.0) * cues.clock.bar,
            beat: cues.beat(),
        }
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

    /// How much the crowd cheers a knock-out at `t`, 0 to 1.
    fn cheer(&self, t: f64) -> f64 {
        self.catches
            .iter()
            .map(|c| seg(t, c.t - 0.2, c.t + 0.2) * (1.0 - seg(t, c.t + 0.9, c.t + 1.7)))
            .fold(0.0f64, f64::max)
    }

    /// How much a strike stirs the crowd at `t`, 0 to 1.
    fn struck(&self, t: f64) -> f64 {
        self.strikes
            .iter()
            .map(|&s| seg(t, s - 0.1, s + 0.12) * (1.0 - seg(t, s + 0.6, s + 1.5)))
            .fold(0.0f64, f64::max)
    }

    /// How far those who are out have left at `t`, 0 to 1: they go over the last bar's first beat.
    fn leaving(&self, t: f64) -> f64 {
        seg(t, self.last, self.last + LEAVE_BEATS * self.beat)
    }

    /// Catch `c`'s fighter in the hands at `t`, if it is there: they give as it lands, bob on the beat, and roll it as they
    /// carry it.
    fn held(&self, c: &Catch, t: f64) -> Option<Held> {
        let (age, gone) = (t - c.t, self.leaving(t));
        if age < 0.0 || gone >= 1.0 {
            return None;
        }
        let i = c.way.partition_point(|p| p.0 <= t).max(1);
        let (a, b) = (c.way[i - 1], c.way.get(i).copied().unwrap_or(c.way[i - 1]));
        let u = ease(seg(t, a.0, b.0));
        let (x, y) = (a.1.0 + (b.1.0 - a.1.0) * u, a.1.1 + (b.1.1 - a.1.1) * u);
        let bob = 5.0 * dmath::sin(dmath::TAU * age / self.beat) * ease(age / 0.3);
        // over the last bar they sink into the crowd
        let up = HELD - 9.0 * dmath::exp(-9.0 * age) + bob - 90.0 * gone * gone;
        Some(Held {
            who: c.who,
            at: (x, y, up),
            spot: c.spot,
            scale: 1.0 - 0.7 * gone,
            age,
            roll: 9.0 * dmath::sin(dmath::PI * age / self.beat) + ROLL * (x - c.spot.0),
        })
    }

    /// Everyone in the crowd's hands at `t`, in landing order.
    pub fn all_held(&self, t: f64) -> Vec<Held> {
        self.catches.iter().filter_map(|c| self.held(c, t)).collect()
    }

    /// Those who are out at `t` as the look kit draws them: who, and its ball, held up over the crowd by its hands.
    pub fn balls(&self, t: f64) -> Vec<(usize, Ball)> {
        self.all_held(t)
            .into_iter()
            .map(|h| {
                let mut ball = Ball::new(h.who, h.at);
                ball.scale = h.scale;
                ball.roll = (h.roll / 6.0).round() * 6.0;
                // (more would bleach it: it stays who it is, and the light is under it and round it)
                ball.glow = 0.12 * (1.0 - h.age / 0.3).max(0.0);
                // it flattens as the hands give
                let flat = FLAT * (1.0 - h.age / 0.22).max(0.0);
                if flat > 0.0 {
                    ball.squash = Some((1.0 + 0.6 * flat, 1.0 - flat));
                }
                ball.contact = false;
                (h.who, ball)
            })
            .collect()
    }

    /// The floor point where the sign's holder stands: in the front row, left of the middle for the left side, right of
    /// it for the right.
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
            .filter(|c| tp >= c.t - READY && tp < c.t + 0.5)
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
        for c in self.catches.iter().filter(|c| tp > c.t - 1.5 && tp < c.t + 0.22) {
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
        show.acts = self.acts(now, people, &show.held, &diving, holder, &ring_of);
        show
    }

    /// Everyone's act at this moment.
    fn acts(
        &self,
        now: &Now,
        people: &People,
        held: &[(Held, V3)],
        diving: &[Diving],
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
                for c in self.catches.iter().filter(|c| tp >= c.t && tp < c.t + 1.7) {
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
        for d in diving {
            if let Some(b) = d.ball {
                reach(b, d.spot, d.ready, 1.0, 1.25);
            }
        }
        for (h, _) in held {
            reach(h.at, (h.at.0, h.at.1), h.scale.min(1.0), h.scale, 1.0);
        }
        acts
    }
}

/// Somebody about to land in the crowd, or just landed.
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

/// The crowd this moment, as the look kit's frame draws it: the fence, the people, the light under each held fighter, a
/// diver's streak and a landing's sparkles.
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
const TRAIL: u64 = 300_000;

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
        for (h, ring) in self.held.iter().filter(|(h, _)| h.age < 0.75) {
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
        let (now, was) = (fr.pil.data[row(y)].as_chunks_mut::<3>().0, was.as_chunks::<3>().0);
        for ((now, was), _) in now.iter_mut().zip(was).zip(near).filter(|(_, d)| **d < own) {
            *now = *was;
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
    let k = 0.75 + 0.5 * (1.0 - h.age / 0.4).max(0.0);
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
