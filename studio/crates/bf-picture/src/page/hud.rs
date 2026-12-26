//! What the screen says of the match while it is on, worked out from the record once (the better version's review, r10
//! 3.2, 3.5 and 3.6; r07 3.10).
//!
//! - What the rail shows ([`super::rail`] draws it): the turn now, what every ball has left, each side's total and the
//!   lamps of its specials.
//! - **The numbers** ([`Hud::numbers`]): a blow's number pops out beside its ball, on the side away from the shooter and
//!   turned up, clear of the ball's mat and of the other balls: cream, the hitter's colour its hard drop, as big as the
//!   blow was. A beat later it climbs a little, and it is gone by the next. A newer one on the same ball sends the older
//!   away. They run on the video's time, so the one's number lands while the hit stop holds the picture.
//! - **The chord** ([`Hud::chord`]): the note heads of the shots in a row a side has struck on one ball, stacked beside
//!   it in the side's colour; the third bursts with its hit.
//! - **The K.O.** ([`Hud::ko`]): K.O.! slams in in gold poster letters, and on the next beat under it, as big as the blow
//!   was, its number.

use std::sync::OnceLock;

use bf_barfight::kit::Level;
use bf_barfight::play::CHARGES;
use bf_barfight::time::LOW_UNDER;
use bf_barfight::world::StatusKind;
use bf_barfight::{Match, Play, Side, Turn};
use bf_core::dmath;

use super::BarPicture;
use super::balls::drawn_r;
use super::camera::to_screen;
use super::letters::{KO_GOLD, Poster};
use super::paint::{self, INK, Ink, Letters, MAT, Stand, fat, over};
use super::slip;
use crate::bold::hits::{shown, sized};
use crate::bold::opening;
use crate::config::{SAFE, SAFE_BUTTONS, ease};
use crate::img::Rgb8;
use crate::ui::{DrawLog, Kind};

/// The first row of the screen under the rail: the highest a number or a slip stands.
pub(crate) const UNDER_RAIL: i32 = 176;
/// A frame of the series' 30 fps: the screen's clock (60 fps shows the same).
const F: f64 = 1.0 / 30.0;
/// Beats in a turn, the one's (its first hit's) and the one new lamps light on, counted from 0.
const TURN: f64 = 8.0;
const LIGHTS: f64 = 6.0;

/// How long the piece of a string a blow took stands pale, and by when it has drained.
const LOST: (f64, f64) = (0.12, 0.4);
/// How long a total takes to count to what it is.
const COUNTS: f64 = 0.25;

/// A number's size in font pixels a pixel (21, 28 and 35 pixels high) and the share of a whole ball its blow took from
/// which it is the next one.
const SIZES: ([u32; 3], [f64; 2]) = ([3, 4, 5], [0.15, 0.35]);
/// How much bigger it is on its first frames.
const POPS: [f64; 2] = [1.55, 1.2];
/// How many beats after its hit it starts to climb, how far, and how long that takes; and when it is gone, in beats.
const CLIMBS: (f64, f64, f64) = (1.0, 10.0, 0.5);
const GONE: f64 = 2.0;
/// How long it takes to go.
const GOES: f64 = 3.0 * F;
/// The words over a blow on the hitter's own side, and how high they are with their outline and their room.
const FRIENDLY: (&str, f64) = ("FRIENDLY FIRE", 22.0);
/// How far it is turned up from the way of the shot at the most, in radians; and its room from the mat, in pixels.
const TURNS_UP: f64 = 0.94;
const OFF_MAT: f64 = 7.0;
/// How far the edge of the screen may push it at its own ball, in pixels, until it has gone.
const PUSHED: f64 = 12.0;
/// How many pixels beside a special's slip it is let up past it to the rail.
const BESIDE: f64 = 24.0;
/// The places tried for it round its ball: how far apart, in radians; and what each costs: a pixel on its own ball's mat,
/// on another ball, on another number, and a step away from the first place.
const STEP: f64 = dmath::PI / 8.0;
const COSTS: [f64; 4] = [50.0, 4.0, 10.0, 6.0];

/// A chord's note heads: their half axes, how far apart they are, and how far from the ball's mat.
const NOTE: ((f64, f64), f64, f64) = ((5.2, 3.9), 12.0, 9.0);
/// How long the third one's burst takes.
const BURSTS: f64 = 0.25;

/// K.O.!: its letters and its middle; how many beats after the blow it comes, so that one sees the last ball burst, or the
/// part of the time it has where that is short; from how much bigger it slams in (as wide as the frame, and no flash) and
/// how long that takes; and its punch on every beat after the first.
const KO: Poster = Poster {
    size: 113.0,
    wide: 0.86,
    gap: 5,
    arc: 0.0,
    depth: 8,
    turn: -0.06,
    tones: KO_GOLD,
};
const KO_AT: (f64, f64) = (175.0, 230.0);
const KO_WAITS: (f64, f64) = (0.5, 0.125);
const KO_SLAMS: (f64, f64) = (0.55, 0.10);
const KO_PUNCH: (f64, f64) = (0.05, 0.07);
/// Over how many frames its gold comes up as it slams in: so much of it in one frame would be a flash.
const KO_GLOWS: f64 = 3.0;
/// The blow's number under it: its middle, its letters' size, on which beat after the blow it comes, and from how much
/// bigger.
const KO_NUMBER: ((f64, f64), u32, f64, f64) = ((176.0, 404.0), 6, 1.0, 0.7);
/// How many beats before the winners' headline the two leave, how long that takes, and how far the word flies up and
/// the number down.
const KO_LEAVES: (f64, f64, (f64, f64)) = (0.7, 0.45, (330.0, 260.0));
/// How hard the K.O. shakes the picture, in pixels.
const KO_SHAKE: f64 = 8.0;

/// A change of a ball's HP: when, which ball, by how much (a hit's damage less, a heal's more), and whether the hit
/// popped it (to 0 exactly, whatever the sum comes to).
struct Change {
    t: f64,
    ball: usize,
    by: f64,
    pops: bool,
}

/// What a number tells of its ball.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tells {
    /// What a blow took.
    Blow,
    /// What a blow of its own side took.
    Friendly,
    /// What a special gave back, also to a ball it brought back into the match.
    Heal,
}

/// A number: a blow that took HP from a ball, or a special that gave it some back.
struct Num {
    t: f64,
    /// When it is gone.
    until: f64,
    ball: usize,
    by: usize,
    value: i64,
    hitter: Side,
    tells: Tells,
    /// Its size before the slider.
    size: u32,
}

/// The K.O. blow: when it lands, what it was worth and who struck it.
struct Ko {
    t: f64,
    value: i64,
    hitter: Side,
}

/// A turn as the screen reads it.
pub(super) struct TurnOn {
    pub(super) side: Side,
    pub(super) t_aim: f64,
    pub(super) t_one: f64,
    pub(super) t_end: f64,
    /// Its shooter; and the ball aimed at with the least and the most HP the shot can take from it.
    pub(super) ball: Option<usize>,
    aim: Option<(usize, [f64; 2])>,
    /// How loud the match is (0, 1, 2), and whether this turn made it so.
    pub(super) loud: u8,
    pub(super) louder: bool,
}

/// What a ball has left at a moment.
pub(super) struct Left {
    /// Its HP, and what the last blows took and still drains, as shares of its whole HP.
    pub(super) hp: f64,
    pub(super) lost: f64,
    /// How long ago it was struck last.
    pub(super) struck: Option<f64>,
}

/// How a lamp of a side's special stands ([`Hud::lamp`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lamp {
    /// Not lit yet: a dark socket.
    Off,
    /// Its special can be fired.
    Ready,
    /// Fired a moment ago, or for the last time.
    Used,
    /// Its special is fired in this turn.
    Fires,
}

/// What the screen says of one match.
pub(crate) struct Hud {
    /// Each side's balls, in their order.
    pub(super) team: [Vec<usize>; 2],
    /// Every change of a ball's HP, in time order.
    changes: Vec<Change>,
    /// What each lamp of each side does (LV2, LV3, LOW), in time order: from when, how it stands, and how often its
    /// special can still be fired.
    lamps: [[Vec<(f64, Lamp, usize)>; 3]; 2],
    /// Each time a side took the lead from the other: when its total says so.
    leads: Vec<(f64, Side)>,
    nums: Vec<Num>,
    /// Where each number stands from its ball on the screen ([`Hud::places`]).
    places: OnceLock<Vec<(f64, f64)>>,
    ko: Option<Ko>,
    /// The turns, in order.
    turns: Vec<TurnOn>,
}

/// What the blow `h` was worth, in HP: the number a pop shows is never what little the ball had left.
fn worth(h: &bf_barfight::Hit) -> f64 {
    if h.full > 0.0 { h.full } else { h.damage }
}

impl Hud {
    /// The screen's reading of the match `m`.
    pub(crate) fn new(m: &Match) -> Hud {
        let team = [Side::A, Side::B].map(|side| {
            let mut balls: Vec<usize> = (0..m.balls.len()).filter(|&i| m.balls[i].side == side).collect();
            balls.sort_by_key(|&i| m.balls[i].idx);
            balls
        });
        let beat = m.clock.bar / 4.0;
        // the finishing blow: the last hit that popped a ball as the match ended
        let ko_blow = m.t_ko.zip(m.ko_turn).and_then(|(t_ko, n)| {
            let turn = m.turns.iter().find(|turn| turn.n == n)?;
            Some((turn, turn.hits.iter().rfind(|h| h.popped && h.t == t_ko)?))
        });
        let ko = ko_blow.map(|(turn, h)| {
            // all the turn's blows on that ball together: the K.O. is as big as what brought it
            let blows = turn.hits.iter().filter(|o| o.ball == h.ball && o.by == h.by);
            Ko {
                t: h.t,
                value: shown(blows.map(worth).sum(), 1.0),
                hitter: m.balls[h.by].side,
            }
        });
        // to its turn's end, but a late one a beat at the least; and none stands beside K.O.!
        let until = |turn: &Turn, t: f64| {
            let until = (t + GONE * beat).min(turn.t_end).max(t + beat);
            ko.as_ref().map_or(until, |ko| until.min(ko.t.max(t) + GOES))
        };
        let size = |hp: f64, ball: usize| {
            let share = hp / m.balls[ball].hp0.max(1e-9);
            SIZES.0[SIZES.1.iter().filter(|&&from| share >= from).count()]
        };
        let blows = (m.turns.iter())
            .flat_map(|turn| turn.hits.iter().map(move |h| (turn, h)))
            .filter(|(_, h)| h.damage > 0.0 && !ko_blow.is_some_and(|(_, k)| std::ptr::eq(k, *h)))
            .map(|(turn, h)| Num {
                t: h.t,
                until: until(turn, h.t),
                ball: h.ball,
                by: h.by,
                value: shown(worth(h), 1.0),
                hitter: m.balls[h.by].side,
                tells: if h.friendly { Tells::Friendly } else { Tells::Blow },
                size: size(worth(h), h.ball),
            });
        let heals = (m.turns.iter())
            .flat_map(|turn| turn.status.iter().map(move |st| (turn, st)))
            .filter_map(|(turn, st)| match st.what {
                StatusKind::Healed(given) | StatusKind::Returned(given) if given > 0.0 => Some(Num {
                    t: st.t,
                    until: until(turn, st.t),
                    ball: st.ball,
                    by: st.ball,
                    value: shown(given, 1.0),
                    hitter: m.balls[st.ball].side,
                    tells: Tells::Heal,
                    size: size(given, st.ball),
                }),
                _ => None,
            });
        let mut nums: Vec<Num> = blows.chain(heals).collect();
        nums.sort_by(|a, b| a.t.total_cmp(&b.t));
        Hud {
            changes: changes(m),
            lamps: [Side::A, Side::B]
                .map(|side| [Level::Lv2, Level::Lv3, Level::Low].map(|level| lamp_of(m, side, level))),
            leads: leads(m),
            turns: (m.turns.iter().enumerate())
                .map(|(k, turn)| TurnOn {
                    side: turn.side,
                    t_aim: turn.t_aim,
                    t_one: turn.t_one,
                    t_end: turn.t_end,
                    ball: turn.ball,
                    aim: turn.aim.as_ref().map(|aim| aim.ball).zip(turn.forecast),
                    loud: turn.loud,
                    louder: k > 0 && m.turns[k - 1].loud < turn.loud,
                })
                .collect(),
            team,
            nums,
            places: OnceLock::new(),
            ko,
        }
    }

    /// The ball's HP at `t`: its changes taken in turn, as the match took them, and 0 once it has popped.
    pub(super) fn hp(&self, m: &Match, ball: usize, t: f64) -> f64 {
        let hp0 = m.balls[ball].hp0;
        let k = self.changes.partition_point(|c| c.t <= t);
        (self.changes[..k].iter())
            .filter(|c| c.ball == ball)
            .fold(hp0, |hp, c| if c.pops { 0.0 } else { (hp + c.by).clamp(0.0, hp0) })
    }

    /// The changes of the last `within` seconds before `t`, the newest first, each with how long ago it was.
    fn lately(&self, t: f64, within: f64) -> impl Iterator<Item = (f64, &Change)> {
        let k = self.changes.partition_point(|c| c.t <= t);
        (self.changes[..k].iter().rev())
            .map(move |c| (t - c.t, c))
            .take_while(move |&(u, _)| u < within)
    }

    /// What the ball has left at `t`, as its string shows it.
    pub(super) fn left(&self, m: &Match, ball: usize, t: f64) -> Left {
        let whole = m.balls[ball].hp0.max(1e-9);
        let blows = || self.lately(t, LOST.1).filter(|(_, c)| c.ball == ball && c.by < 0.0);
        let lost: f64 = blows()
            .map(|(u, c)| -c.by * (1.0 - ease((u - LOST.0) / (LOST.1 - LOST.0))))
            .sum();
        Left {
            hp: self.hp(m, ball, t) / whole,
            lost: lost / whole,
            struck: blows().next().map(|(u, _)| u),
        }
    }

    /// The side's HP at `t` as its total shows it, counting to it from what it was before the last blows.
    pub(super) fn total(&self, m: &Match, side: Side, t: f64) -> f64 {
        let team = &self.team[side.index()];
        let now: f64 = team.iter().map(|&i| self.hp(m, i, t)).sum();
        let counts: f64 = (self.lately(t, COUNTS).filter(|(_, c)| team.contains(&c.ball)))
            .map(|(u, c)| -c.by * (1.0 - u / COUNTS))
            .sum();
        now + counts
    }

    /// How long ago the ball popped, if it is out of the match at `t` (a rewind can bring it back).
    pub(super) fn popped(&self, ball: usize, t: f64) -> Option<f64> {
        let k = self.changes.partition_point(|c| c.t <= t);
        let last = self.changes[..k].iter().rfind(|c| c.ball == ball)?;
        last.pops.then_some(t - last.t)
    }

    /// How long ago the side's total said last that it has taken the lead.
    pub(super) fn led(&self, side: Side, t: f64) -> Option<f64> {
        let last = self.leads.iter().rfind(|&&(at, _)| at <= t)?;
        (last.1 == side).then_some(t - last.0)
    }

    /// How the lamp of the side's special of `level` stands at `t`, and how often that can still be fired. The low one is
    /// off while the side is not low, and none is lit once the match is over.
    pub(super) fn lamp(&self, m: &Match, side: Side, level: Level, t: f64) -> (Lamp, usize) {
        let k = match level {
            Level::Lv2 => 0,
            Level::Lv3 => 1,
            Level::Low => 2,
        };
        let steps = &self.lamps[side.index()][k];
        let (lamp, left) = steps.iter().rfind(|s| s.0 <= t).map_or((Lamp::Off, 0), |s| (s.1, s.2));
        if lamp == Lamp::Ready && self.ko.as_ref().is_some_and(|ko| t >= ko.t) {
            return (Lamp::Used, left);
        }
        if lamp == Lamp::Ready && level == Level::Low {
            let total: f64 = self.team[side.index()].iter().map(|&i| self.hp(m, i, t)).sum();
            if total >= LOW_UNDER {
                return (Lamp::Off, left);
            }
        }
        (lamp, left)
    }

    /// The turn on at `t`.
    pub(super) fn turn_at(&self, t: f64) -> Option<&TurnOn> {
        self.turns.iter().find(|turn| turn.t_aim <= t && t < turn.t_end)
    }

    /// Whether the shot of the turn on at `t` pops the ball it is aimed at: true for certain, false if it may, and `None`
    /// where it cannot, or once it has landed.
    pub(super) fn pops(&self, m: &Match, t: f64) -> Option<bool> {
        let turn = self.turn_at(t).filter(|turn| t < turn.t_one)?;
        let (ball, [least, most]) = turn.aim?;
        let hp = self.hp(m, ball, t);
        (hp > 0.0 && most >= hp).then_some(least >= hp)
    }

    /// Where each number's middle stands from its ball's on the screen, seen as the camera sees it when it lands.
    fn places(&self, pic: &BarPicture) -> &[(f64, f64)] {
        self.places.get_or_init(|| {
            let mut out: Vec<(f64, f64)> = Vec::new();
            let mut boxes: Vec<[f64; 4]> = Vec::new();
            for (k, n) in self.nums.iter().enumerate() {
                // the other numbers there when it comes, but not one that goes for it, a special's slip, and NEXT
                let there: Vec<[f64; 4]> = (self.nums[..k].iter().zip(&boxes))
                    .filter(|(o, _)| o.until > n.t && (o.ball != n.ball || o.t == n.t))
                    .map(|(_, &b)| b)
                    .chain(slip::hangs(pic, n.t))
                    .chain(slip::next_hangs(pic, n.t, n.until))
                    .collect();
                let (by, on) = self.beside(pic, n, &there);
                out.push(by);
                boxes.push(on);
            }
            out
        })
    }

    /// Where the number `n` stands: from its ball's middle on the screen, and the box it takes there; `there` are the
    /// boxes of the words it must not cover.
    fn beside(&self, pic: &BarPicture, n: &Num, there: &[[f64; 4]]) -> ((f64, f64), [f64; 4]) {
        let m = &pic.m;
        let view = pic.camera(n.t);
        let r = drawn_r(view.2);
        let on_screen = |i: usize| {
            let (x, y) = pic.scene.lives.place(i, n.t);
            to_screen(view, x, y)
        };
        let (c, from) = (on_screen(n.ball), on_screen(n.by));
        let half = half_box(n, pic.art.number_size);
        // the way the blow went, turned up out of what spills along it
        let way = dmath::atan2(c.1 - from.1, c.0 - from.0);
        let up = (-dmath::PI / 2.0 - way + dmath::PI).rem_euclid(2.0 * dmath::PI) - dmath::PI;
        let first = way + up.clamp(-TURNS_UP, TURNS_UP);
        let square = |c: (f64, f64), h: f64| [c.0 - h, c.1 - h, c.0 + h, c.1 + h];
        let others: Vec<[f64; 4]> = (0..m.balls.len())
            .filter(|&i| i != n.ball && self.popped(i, n.t).is_none())
            .map(|i| square(on_screen(i), r))
            .collect();
        let tries = (0..8).flat_map(|k| {
            if k == 0 {
                vec![0.0]
            } else {
                vec![f64::from(k), -f64::from(k)]
            }
        });
        let best = tries.map(|k| {
            let (cos, sin) = (dmath::cos(first + k * STEP), dmath::sin(first + k * STEP));
            let edge = (MAT * r / cos.abs().max(1e-6)).min(MAT * r / sin.abs().max(1e-6));
            let far = edge + half.0 * cos.abs() + half.1 * sin.abs() + OFF_MAT;
            let at = in_zone((c.0 + far * cos, c.1 + far * sin), half);
            let on = [at.0 - half.0, at.1 - half.1, at.0 + half.0, at.1 + half.1];
            let cost = COSTS[0] * shared(on, square(c, MAT * r))
                + COSTS[1] * others.iter().map(|&b| shared(on, b)).sum::<f64>()
                + COSTS[2] * there.iter().map(|&b| shared(on, b)).sum::<f64>()
                + COSTS[3] * k.abs();
            (cost, ((at.0 - c.0, at.1 - c.1), on))
        });
        let best = best.min_by(|a, b| a.0.total_cmp(&b.0));
        best.map_or(((0.0, 0.0), square(c, 0.0)), |(_, place)| place)
    }

    /// The numbers of the blows showing at `t` over the finished frame, the camera looking through `view`.
    pub(crate) fn numbers(&self, img: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, t: f64, view: (f64, f64, f64)) {
        let beat = pic.m.clock.bar / 4.0;
        let inks = Ink::of(pic.art.colors);
        let keeps = slip::keeps(pic, t);
        for (k, n) in self.nums.iter().enumerate().filter(|(_, n)| n.t <= t && t < n.until) {
            let u = t - n.t;
            let mut a = ((n.until - t) / GOES).min(1.0);
            // a newer number on the same ball sends this one away
            if let Some(o) = (self.nums[k + 1..].iter()).find(|o| o.ball == n.ball && o.t > n.t && o.t <= t) {
                a = a.min(1.0 - (t - o.t) / GOES);
            }
            if a <= 0.0 {
                continue;
            }
            // (it goes along with a ball that is knocked away)
            let (x, y) = pic.scene.lives.place(n.ball, t);
            let c = to_screen(view, x, y);
            let by = self.places(pic)[k];
            let half = half_box(n, pic.art.number_size);
            let (from, far, takes) = CLIMBS;
            let climbed = far * ease((u / beat - from) / takes);
            let at = under_slip(in_zone((c.0 + by.0, c.1 + by.1 - climbed), half), half, keeps);
            // (one that the edge of the screen pushes over its own ball, as the camera leaves that, goes)
            let clear = |(x, y): (f64, f64)| (x.abs() - half.0).max(y.abs() - half.1);
            let meant = clear(by).min(clear((by.0, by.1 - climbed)));
            a *= 1.0 - ((meant - clear((at.0 - c.0, at.1 - c.1))) / PUSHED).clamp(0.0, 1.0);
            if a <= 0.0 {
                continue;
            }
            let top = at.1 - half.1;
            // (one with words over it stands in its box's foot)
            let friendly = n.tells == Tells::Friendly;
            let at = (at.0, if friendly { at.1 + FRIENDLY.1 / 2.0 } else { at.1 });
            let frame = (u / F + 1e-6) as usize;
            let letters = Letters {
                tall: false,
                size: sized(n.size, pic.art.number_size),
                face: match n.tells {
                    Tells::Blow => ([255.0, 252.0, 240.0], [255.0, 224.0, 160.0]),
                    Tells::Friendly => ([255.0, 176.0, 150.0], [255.0, 84.0, 62.0]),
                    Tells::Heal => ([226.0, 255.0, 196.0], [112.0, 214.0, 92.0]),
                },
                ink: 3,
                drop: Some(((2, 5), inks[n.hitter.index()].col)),
                turn: 3.0,
                grow: POPS.get(frame).copied().unwrap_or(1.0),
            };
            let text = n.text();
            let on = letters.write(img, &text, at, Stand::Middle, a);
            // (one that is still landing or already going is not there to be read)
            let reads = frame >= POPS.len() && a >= 1.0;
            if reads {
                note(log, on, &text);
            }
            if friendly {
                let small = Letters::inked(2, ([255.0, 176.0, 150.0], [255.0, 120.0, 96.0]));
                let on = small.write(img, FRIENDLY.0, (at.0, top + 9.0), Stand::Middle, a);
                if reads {
                    note(log, on, FRIENDLY.0);
                }
            }
        }
    }

    /// The heads of the chords the sides hunt at `t`, over the finished frame, the camera looking through `view`: each
    /// stack beside its ball from the hit that struck its last note until the side's next hit; the third note's burst.
    pub(crate) fn chord(&self, img: &mut Rgb8, pic: &BarPicture, t: f64, view: (f64, f64, f64)) {
        let m = &pic.m;
        let r = drawn_r(view.2);
        for side in [Side::A, Side::B] {
            let mut own = m.turns.iter().filter(|turn| turn.side == side && turn.t_one <= t);
            let Some(turn) = own.next_back() else {
                continue;
            };
            let before = own.next_back().and_then(|turn| turn.chord);
            let u = t - turn.t_one;
            // the chord it stands at; or for a moment the whole one its hit has just closed
            let closed = (before.filter(|c| c.notes == 2 && u < BURSTS))
                .filter(|c| turn.hits.iter().any(|h| h.ball == c.ball && h.from_turn == turn.n));
            let (ball, notes, burst) = match (turn.chord, closed) {
                (_, Some(c)) if turn.chord.is_none_or(|now| now.notes < 2 || now.ball != c.ball) => {
                    (c.ball, 3, u / BURSTS)
                }
                (Some(c), _) => (c.ball, i32::from(c.notes), 0.0),
                _ => continue,
            };
            if burst == 0.0 && self.popped(ball, t).is_some() {
                continue;
            }
            let info = &m.balls[ball];
            let (x, y) = pic.scene.lives.place(ball, t);
            let (x, y) = to_screen(view, x, y);
            // on the side the shots come from: its number stands on the other
            let out = if info.side == Side::A { 1.0 } else { -1.0 };
            let ((rx, ry), apart, off) = NOTE;
            let x = x + out * (MAT * r + off) + out * 14.0 * burst;
            let ink = Ink::of(pic.art.colors)[side.index()];
            for k in 0..notes {
                // a new note pops in
                let pops = if k + 1 == notes && u < 0.12 {
                    1.7 - 0.7 * u / 0.12
                } else {
                    1.0
                };
                let k_size = pops * (1.0 + 0.8 * burst);
                let (head, n) = paint::head(rx * k_size, ry * k_size, -20.0);
                let y = y + (f64::from(notes - 1) / 2.0 - f64::from(k)) * apart * (1.0 + burst);
                let at = (x.round() as i32 - n, y.round() as i32 - n);
                let a = 1.0 - burst * burst;
                over(img, &fat(&head, 2), (at.0 - 2, at.1 - 2), INK, a);
                over(
                    img,
                    &head,
                    at,
                    if burst > 0.0 { [255.0, 250.0, 236.0] } else { ink.light },
                    a,
                );
            }
        }
    }

    /// The K.O. at `t`: the word slams in right after the blow, which has its first frame to itself; on the next beat the
    /// blow's number under it; and before the winners come the one flies up and the other down. Both punch on every beat.
    pub(crate) fn ko(&self, img: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, t: f64) {
        let Some(ko) = &self.ko else {
            return;
        };
        let u = t - ko.t;
        let beat = pic.m.clock.bar / 4.0;
        let (b, long) = (u / beat, pic.screen.times.ko_lasts() / beat);
        let (before, takes, (up, down)) = KO_LEAVES;
        let gone = ease((b - (long - before)) / takes);
        if u < 0.0 || gone >= 1.0 {
            return;
        }
        let punch = if b >= 1.0 {
            KO_PUNCH.0 * dmath::exp(-b.fract() * beat / KO_PUNCH.1)
        } else {
            0.0
        };
        let waits = KO_WAITS.0.min(KO_WAITS.1 * long) * beat;
        let v = u - waits;
        if v >= 0.0 {
            let slam = if v < KO_SLAMS.1 {
                KO_SLAMS.0 * dmath::pow(1.0 - v / KO_SLAMS.1, 1.4)
            } else {
                0.05 * dmath::exp(-(v - KO_SLAMS.1) / 0.06)
            };
            let word = Poster {
                size: KO.size * (1.0 + slam) * (1.0 + punch),
                ..KO
            };
            let there = ((v / F + 1.0) / KO_GLOWS).min(1.0);
            let on = word.write(img, "K.O.!", (KO_AT.0, KO_AT.1 - up * gone), there);
            // (still landing or on its way out it is not there to be read)
            if v >= KO_SLAMS.1 && gone <= 0.0 {
                note(log, on, "K.O.!");
            }
        }
        // a K.O. later in its bar leaves less time: its number comes sooner
        let ((x, y), size, comes, big) = KO_NUMBER;
        let v = (b - comes.min(long / 4.0)) * beat;
        if v >= 0.0 {
            let letters = Letters {
                tall: false,
                size,
                face: ([255.0, 238.0, 150.0], [255.0, 190.0, 60.0]),
                ink: 3,
                drop: Some(((2, 5), Ink::of(pic.art.colors)[ko.hitter.index()].col)),
                turn: 2.0,
                grow: 1.0 + big * dmath::exp(-v / 0.05) + punch,
            };
            let text = format!("-{}", ko.value);
            let on = letters.write(img, &text, (x, y + down * gone), Stand::Middle, 1.0);
            if gone <= 0.0 {
                note(log, on, &format!("K.O. {text}"));
            }
        }
        // the blow shakes the picture, and the word a little as it lands
        let (blow, word) = (paint::shake(u, KO_SHAKE, 3), paint::shake(u - waits, 0.6 * KO_SHAKE, 4));
        paint::jolt(
            img,
            ((blow.0 + word.0).round() as i32, (blow.1 + word.1).round() as i32),
        );
    }
}

impl Num {
    /// What it says.
    fn text(&self) -> String {
        format!("{}{}", if self.tells == Tells::Heal { '+' } else { '-' }, self.value)
    }
}

impl TurnOn {
    /// The least and the most the shot takes from the ball `ball` of `m`, as shares of its whole HP, as the strings say it at
    /// `t`: from beat 2 until it lands, and only of the ball aimed at.
    pub(super) fn takes(&self, m: &Match, ball: usize, t: f64) -> [f64; 2] {
        let from = self.t_aim + m.clock.bar / 4.0;
        match self.aim {
            Some((aimed, takes)) if aimed == ball && t >= from && t < self.t_one => {
                takes.map(|hp| hp / m.balls[ball].hp0.max(1e-9))
            }
            _ => [0.0; 2],
        }
    }
}

/// Every change of a ball's HP in the match `m`, in time order; those at one time in the record's order.
fn changes(m: &Match) -> Vec<Change> {
    let mut out = Vec::new();
    for turn in &m.turns {
        out.extend((turn.hits.iter()).filter(|h| h.damage > 0.0).map(|h| Change {
            t: h.t,
            ball: h.ball,
            by: -h.damage,
            pops: h.popped,
        }));
        out.extend(turn.status.iter().filter_map(|st| match st.what {
            StatusKind::Healed(given) | StatusKind::Returned(given) => Some(Change {
                t: st.t,
                ball: st.ball,
                by: given,
                pops: false,
            }),
            _ => None,
        }));
    }
    out.sort_by(|a, b| a.t.total_cmp(&b.t));
    out
}

/// Each time a side took the lead from the other in `m`: on the last beat of the turn that did it, and which side.
fn leads(m: &Match) -> Vec<(f64, Side)> {
    let mut out = Vec::new();
    let mut leader: Option<Side> = None;
    for turn in &m.turns {
        let [a, b] = [Side::A, Side::B].map(|side| -> f64 {
            (m.balls.iter().zip(&turn.hp))
                .filter(|(ball, _)| ball.side == side)
                .map(|(_, hp)| hp)
                .sum()
        });
        let now = if a > b {
            Some(Side::A)
        } else if b > a {
            Some(Side::B)
        } else {
            leader
        };
        if let Some(side) = now.filter(|_| leader.is_some() && now != leader) {
            out.push((turn.t_end - m.clock.bar / 4.0, side));
        }
        leader = now;
    }
    out
}

/// What the lamp of the side's special of `level` does through the match `m`: from when, how it stands, and how often the
/// special can still be fired. A lamp lights on a turn's seventh beat (as the band sounds it): the first after its
/// special has unlocked, and once it has been fired that of the side's next turn; it is out for good after the last time.
fn lamp_of(m: &Match, side: Side, level: Level) -> Vec<(f64, Lamp, usize)> {
    let Some(unlock) = m.unlocks.iter().find(|u| u.side == side && u.level == level) else {
        return Vec::new();
    };
    let lights = |turn: &bf_barfight::Turn| turn.t_aim + LIGHTS / TURN * (turn.t_end - turn.t_aim);
    // (the low one fires once a match)
    let mut left = if level == Level::Low { 1 } else { usize::from(CHARGES) };
    let mut out = Vec::new();
    if let Some(at) = m.turns.iter().map(lights).find(|&at| at >= unlock.t) {
        out.push((at, Lamp::Ready, left));
    }
    let own: Vec<&bf_barfight::Turn> = m.turns.iter().filter(|turn| turn.side == side).collect();
    for (k, turn) in own.iter().enumerate() {
        if !matches!(turn.play, Play::Special { level: l, .. } if l == level) {
            continue;
        }
        left = left.saturating_sub(1);
        // (fired as it unlocked: it lights with its own shot)
        out.retain(|&(at, ..)| at < turn.t_aim);
        out.push((turn.t_aim, Lamp::Fires, left));
        out.push((turn.t_end, Lamp::Used, left));
        if let Some(next) = own.get(k + 1).filter(|_| left > 0) {
            out.push((lights(next), Lamp::Ready, left));
        }
    }
    out
}

/// Half the box of the number `n` with its ink, across and down, with the numbers `slider` times their size; a friendly
/// one's words stand in its box too.
fn half_box(n: &Num, slider: f64) -> (f64, f64) {
    let size = sized(n.size, slider);
    let w = f64::from(opening::width(&n.text(), size));
    // (turned a little it is a little wider and higher, and its drop stands under it)
    let (w, h) = (w / 2.0 + 6.0, 3.5 * f64::from(size) + 7.0);
    if n.tells == Tells::Friendly {
        let words = f64::from(opening::width(FRIENDLY.0, 2)) / 2.0 + 2.0;
        (w.max(words), h + FRIENDLY.1 / 2.0)
    } else {
        (w, h)
    }
}

/// `at` moved so that a box of the half size `half` round it is in the safe zone, under the rail and clear of the apps'
/// buttons.
fn in_zone(at: (f64, f64), half: (f64, f64)) -> (f64, f64) {
    let y = at.1.clamp(f64::from(UNDER_RAIL) + half.1, f64::from(SAFE.3) - half.1);
    let right = if y + half.1 > f64::from(SAFE_BUTTONS.1) {
        SAFE_BUTTONS.0
    } else {
        SAFE.2
    };
    (at.0.clamp(f64::from(SAFE.0) + half.0, f64::from(right) - half.0), y)
}

/// `at` moved down so that a box of the half size `half` round it hangs under the special's slip that `keeps` the room
/// over it ([`slip::keeps`]): a number whose ball the camera leaves behind up there does not lie over the name. Up to
/// [`BESIDE`] pixels beside the slip it is moved the less of the way the farther it is.
fn under_slip((x, y): (f64, f64), half: (f64, f64), keeps: Option<((f64, f64), f64)>) -> (f64, f64) {
    let Some(((from, to), foot)) = keeps else {
        return (x, y);
    };
    let aside = (x - half.0 - to).max(from - x - half.0).max(0.0);
    (x, y + (1.0 - aside / BESIDE).max(0.0) * (foot + half.1 - y).max(0.0))
}

/// How many pixels the boxes `a` and `b` share.
fn shared(a: [f64; 4], b: [f64; 4]) -> f64 {
    (a[2].min(b[2]) - a[0].max(b[0])).max(0.0) * (a[3].min(b[3]) - a[1].max(b[1])).max(0.0)
}

/// Files the word `word` on the box `b` in the draw log.
pub(super) fn note(log: &mut DrawLog, [x0, y0, x1, y1]: [i32; 4], word: &str) {
    log.note(x0, y0, x1, y1, Kind::Label, word);
}

#[cfg(test)]
mod tests {
    use super::super::tests::{MATCHES, name};
    use super::*;

    /// The rail says what the record says: after every turn of the sample each side's total is its balls' HP added up, each
    /// ball's string as long as its HP, and the strings that have snapped are those of the balls that are out.
    #[test]
    fn the_rail_counts_as_the_record_does() {
        for m in MATCHES.iter() {
            let hud = Hud::new(m);
            for turn in &m.turns {
                let t = turn.t_end - 1e-6;
                for side in [Side::A, Side::B] {
                    let balls = || (0..m.balls.len()).filter(|&i| m.balls[i].side == side);
                    // (a blow in the turn's last quarter second still counts down)
                    if turn.hits.iter().all(|h| h.t < t - 0.25) {
                        let sum: f64 = balls().map(|i| turn.hp[i]).sum();
                        let total = hud.total(m, side, t);
                        assert!(
                            (total - sum).abs() < 1e-6,
                            "{}, turn {}: {total} for {sum}",
                            name(m),
                            turn.n
                        );
                    }
                    for i in balls() {
                        let share = hud.left(m, i, t).hp;
                        assert!(
                            (share * m.balls[i].hp0 - turn.hp[i]).abs() < 1e-6,
                            "{}, turn {}",
                            name(m),
                            turn.n
                        );
                        assert_eq!(
                            hud.popped(i, t).is_some(),
                            turn.hp[i] <= 0.0,
                            "{}, turn {}",
                            name(m),
                            turn.n
                        );
                    }
                }
            }
        }
    }

    /// A special fires out of its lamp: that burns white through its turn and is out once it is over; no lamp of a level is lit
    /// before the level unlocks, nor any after the K.O.
    #[test]
    fn a_special_fires_out_of_its_lamp() {
        let mut fired = 0;
        for m in MATCHES.iter() {
            let hud = Hud::new(m);
            for (side, level) in [Side::A, Side::B]
                .into_iter()
                .flat_map(|s| [Level::Lv2, Level::Lv3, Level::Low].map(|l| (s, l)))
            {
                let unlock = (m.unlocks.iter().find(|u| u.side == side && u.level == level)).map_or(f64::MAX, |u| u.t);
                for turn in &m.turns {
                    let fires = turn.side == side && matches!(turn.play, Play::Special { level: l, .. } if l == level);
                    let at = |t: f64| hud.lamp(m, side, level, t).0;
                    if fires {
                        fired += 1;
                        assert_eq!(
                            (at(turn.t_aim), at(turn.t_one)),
                            (Lamp::Fires, Lamp::Fires),
                            "{}",
                            name(m)
                        );
                        assert_eq!(at(turn.t_end), Lamp::Used, "{}, turn {}", name(m), turn.n);
                    } else {
                        assert_ne!(at(turn.t_one), Lamp::Fires, "{}, turn {}", name(m), turn.n);
                    }
                    for t in [turn.t_aim, turn.t_one, turn.t_end - 1e-6] {
                        let over = m.t_ko.is_some_and(|ko| t >= ko);
                        assert!(at(t) != Lamp::Ready || (t >= unlock && !over), "{} at {t}", name(m));
                    }
                }
            }
        }
        assert!(fired > 100, "{fired} specials");
    }

    /// No number is smaller than the blow it tells of: every hit that took HP is told once, with what it was worth; the K.O.'s
    /// with all its turn did to that ball, so with no less than its last blow. And all that was given back is told too.
    #[test]
    fn a_number_is_as_big_as_its_blow() {
        for m in MATCHES.iter() {
            let hud = Hud::new(m);
            let hits: Vec<_> = (m.turns.iter().flat_map(|turn| &turn.hits))
                .filter(|h| h.damage > 0.0)
                .collect();
            let (heals, blows): (Vec<&Num>, Vec<&Num>) = hud.nums.iter().partition(|n| n.tells == Tells::Heal);
            assert_eq!(blows.len() + usize::from(hud.ko.is_some()), hits.len(), "{}", name(m));
            let given = (m.turns.iter().flat_map(|turn| &turn.status))
                .filter(|st| matches!(st.what, StatusKind::Healed(hp) | StatusKind::Returned(hp) if hp > 0.0));
            assert!(
                heals.iter().map(|n| (n.t, n.ball)).eq(given.map(|st| (st.t, st.ball))),
                "{}",
                name(m)
            );
            for h in hits {
                let worth = h.full.max(h.damage).round() as i64;
                let number = (blows.iter()).any(|n| (n.t, n.ball, n.value) == (h.t, h.ball, worth.max(1)));
                let ko = hud
                    .ko
                    .as_ref()
                    .is_some_and(|ko| ko.t == h.t && h.popped && ko.value >= worth);
                assert!(number || ko, "{}: {h:?}", name(m));
            }
        }
    }
}
