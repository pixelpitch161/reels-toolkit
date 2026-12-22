//! The fighters on the stage (design 5.5, 6.2; the kit's `drawBall7`, `fxOf`, `pos7`): each fighter's ball in its
//! colour (its sprite when it has one) inside its side's ring, every move played back from the record: hops on the
//! steps, slides square by square, throws and leaps in an arc, swaps, rolls and spins, a bounce's two moves, and the
//! dive over the edge or into a hole. The mover's ring fills while it winds up and nothing else shows its aim (IA4:
//! no target ring, no ghost, no thinking lines, no name); as it strikes a pale ring runs out from its own. A pushed
//! fighter's rim goes white-hot and it squashes a little, but it stays who it is: its own colour and instrument, its
//! side's ring round it (red when its own side pushed it, CO2).
//!
//! Positions are in squares (fractions between them) and become world points through [`Geo`]. Every time here is
//! the picture's time (the hit stop held).

use bf_core::dmath;
use bf_stagedive::kit::{RowRule, Shape, kit, tuned};
use bf_stagedive::power::What;
use bf_stagedive::record::{Match, Out, TimedEvent, Turn, TurnPlay};
use bf_stagedive::stage::{Dir, Sq};
use bf_stagedive::time::TurnTimes;
use bf_stagedive::world::{MoveEnd, Moved};

use super::camera::{CamKey, catch_spot, out_dir, picture_time, went};
use super::crowd::{HELD, along, length, seat};
use super::geo::Geo;
use super::life::{Life, Living};
use super::pen::mix;
use super::places::Places;
use super::powers::{sets_off, struck_at};
use super::sheet::Sheet;
use crate::boxlook::Ball;
use crate::camera::V3;

/// The red of friendly fire (CO2).
pub const FRIENDLY: V3 = [255.0, 58.0, 48.0];

/// How high a dive hops over the straight way from the boards down to the hands, floor units: and how much higher a
/// long one goes, a floor unit of its way.
const DIVE_ARC: (f64, f64) = (62.0, 0.045);
/// How far outside a side edge a dive off it flies on its way round to the front crowd, floor units: clear of anyone
/// standing in the first column.
const OUTSIDE: f64 = 38.0;
/// How far before the stage's front it flies past the fallen seated at the corner it goes round, floor units.
const BEFORE_SEATS: f64 = 34.0;
/// How long a fighter is in the air on a dive at least, in beats: its moves before play faster to make the room.
const FLIGHT_BEATS: f64 = 0.62;
/// How far a diver's ball moves on the screen of the whole-stage view at most, pixels a second (under 26 a frame at 30 fps): a
/// long dive struck too late for that lands a moment after its time.
const FASTEST: f64 = 25.7 * 30.0;
/// How many steps a dive's way is told in.
const WAY: usize = 48;

/// How long a fall into a hole takes at least, in beats, before it lands.
const FALL_BEATS: f64 = 0.25;

/// How far a fighter stopped on an edge square rocks: degrees of lean, and floor units toward the edge.
const ROCK: (f64, f64) = (10.0, 11.0);

/// One stretch of a fighter's moving, from `t0` to `t1`.
#[derive(Clone, Debug, PartialEq)]
struct Seg {
    t0: f64,
    t1: f64,
    how: How,
}

/// How a fighter moves through a [`Seg`].
#[derive(Clone, Debug, PartialEq)]
enum How {
    /// Standing on a square.
    Stand(Sq),
    /// A hop from one square to the next (a step).
    Hop(Sq, Sq),
    /// A slide along squares; `roll` turns the ball as it goes.
    Slide { path: Vec<Sq>, roll: bool },
    /// Through the air from one square to another, `lift` squares high at the top, turning `turns` times.
    Arc { from: Sq, to: Sq, lift: f64, turns: f64 },
    /// Into a hole from square `from`: along `dir` until `edge`, over the hole next to it, then the fall until `t1`.
    Hole { from: Sq, dir: (f64, f64), edge: f64 },
    /// Off over an edge the way `dir`: through the air by the points `way` of its ball's middle ([`flight`], as long
    /// from one to the next) into the hands that catch it at the last ([`catch_spot`]), once round on the way, to the
    /// right (`turn` 1) or the left (-1).
    Dive {
        dir: (f64, f64),
        way: Vec<(f64, f64, f64)>,
        turn: f64,
    },
}

/// Where a fighter is and how it looks at one time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// The square it is over, in fractions of squares.
    pub c: f64,
    /// The square it is over, in fractions of squares.
    pub r: f64,
    /// Lifted this many floor units off the boards (below 0: sinking into a hole).
    pub lift: f64,
    /// Turned this far (radians, clockwise).
    pub angle: f64,
    /// Its size against a whole ball.
    pub scale: f64,
    /// Its fall into the crowd, if it is falling over an edge.
    pub fall: Option<Fall>,
    /// Whether it stands on the floor (it casts a shadow).
    pub grounded: bool,
}

/// A fall over an edge into the crowd's hands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    /// How far through it is, 0 to 1.
    pub v: f64,
    /// The way it went off, in squares.
    pub dir: (f64, f64),
}

/// A fighter stopped on an edge square, rocking toward the edge (`dir`) and back from `t0` until `t1`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Teeter {
    who: usize,
    t0: f64,
    t1: f64,
    dir: (f64, f64),
}

/// A wind-up: the mover's ring fills from `t0` to the strike at `t1`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Windup {
    who: usize,
    t0: f64,
    t1: f64,
}

/// A push landing on a fighter at `t`; `friendly` when its own side pushed it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hit {
    who: usize,
    t: f64,
    friendly: bool,
}

/// The fighters' moves over the whole match, worked out once.
#[derive(Clone, Debug, PartialEq)]
pub struct Fighters {
    geo: Geo,
    beat: f64,
    segs: Vec<Vec<Seg>>,
    windups: Vec<Windup>,
    hits: Vec<Hit>,
    /// The movers' strikes: who, when.
    strikes: Vec<(usize, f64)>,
    /// Stopped by the LED wall: who, when.
    bonks: Vec<(usize, f64)>,
    /// A spinning mover: who, from, to.
    spins: Vec<(usize, f64, f64)>,
    teeters: Vec<Teeter>,
    /// The hit stops: when each starts in the picture's time, and how long it is (the picture then runs double for as
    /// long, over twice that much of its time).
    stops: Vec<f64>,
    stop: f64,
    /// Every dive over an edge and every fall into a hole: who, when the record has it out, and when it is in the hands
    /// (or under the stage).
    landings: Vec<(usize, f64, f64)>,
    /// When the fighters stand on the stage to be drawn: from landing off the line-up card until they fly back to
    /// it over the last bar (the screen draws them on the card and in flight).
    shown: (f64, f64),
    /// What they do of their own while nothing plays.
    life: Life,
}

/// `u` eased in and out.
fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// `u` eased out.
fn ease_out(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    1.0 - (1.0 - u) * (1.0 - u)
}

/// How far `t` is from `a` to `b`, 0 to 1.
pub(super) fn seg(t: f64, a: f64, b: f64) -> f64 {
    if b <= a {
        return if t >= b { 1.0 } else { 0.0 };
    }
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

/// A flash that starts at `t0` and is gone after `len`: 1 at once, falling to 0.
pub(super) fn flash(t: f64, t0: f64, len: f64) -> f64 {
    if t < t0 || t >= t0 + len {
        0.0
    } else {
        1.0 - (t - t0) / len
    }
}

fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

fn sq_f(s: Sq) -> (f64, f64) {
    (f64::from(s.c), f64::from(s.r))
}

/// The moves a turn makes, in the order they land.
enum Change<'a> {
    Step(usize, Sq),
    Move(&'a TimedEvent, &'a Moved, Kind),
    Swap(usize, usize),
    Out(&'a Out),
    Reset,
}

/// What carried a [`Change::Move`].
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Push,
    Throw,
    Leap,
    Rewind,
}

impl Fighters {
    /// The fighters' moves in the recorded match `m` on the stage `geo`.
    pub fn new(m: &Match, geo: &Geo) -> Fighters {
        let beat = m.clock.beat();
        let starts: Vec<Sq> = m.fighters.iter().map(|f| f.start).collect();
        let mut fs = Fighters {
            geo: *geo,
            beat,
            segs: starts
                .iter()
                .map(|&s| {
                    vec![Seg {
                        t0: f64::NEG_INFINITY,
                        t1: f64::NEG_INFINITY,
                        how: How::Stand(s),
                    }]
                })
                .collect(),
            windups: Vec::new(),
            hits: Vec::new(),
            shown: (f64::NEG_INFINITY, f64::INFINITY),
            strikes: Vec::new(),
            bonks: Vec::new(),
            spins: Vec::new(),
            teeters: Vec::new(),
            stops: stops(m),
            stop: m.clock.bar / 16.0,
            landings: Vec::new(),
            life: Life::default(),
        };
        let mut now: Vec<Option<Sq>> = starts.iter().map(|&s| Some(s)).collect();
        let places = Places::new(m);
        for turn in &m.turns {
            fs.turn(m, &places, turn, &starts, &mut now);
        }
        for list in &mut fs.segs {
            list.sort_by(|a, b| a.t0.total_cmp(&b.t0));
        }
        fs.live(m, &places);
        fs
    }

    /// Gives the fighters their life between the strikes ([`Life`]): still round every strike and move, a hop for the side
    /// that put someone out, and the winners' dance.
    fn live(&mut self, m: &Match, places: &Places) {
        let shown = (m.clock.bar, (f64::from(m.clock.bars) - 1.0) * m.clock.bar);
        let moving: Vec<Vec<(f64, f64)>> = (self.segs.iter())
            .map(|l| l.iter().filter(|s| s.t1 > s.t0).map(|s| (s.t0, s.t1)).collect())
            .collect();
        // each turn's strikes, and until everyone they moved stands still again
        let still: Vec<(f64, f64)> = (m.turns.iter())
            .filter_map(|turn| {
                let struck =
                    (turn.events.iter()).map(|e| (struck_at(turn, e, self.beat).min(self.sets_off(turn, e)), e.t));
                let popped = turn.pops.iter().map(|e| (e.t_strike, e.t));
                // (a strike at nobody too)
                let one = turn.mover.map(|_| (turn.t_one, turn.t_one));
                let all: Vec<(f64, f64)> = struck.chain(popped).chain(one).collect();
                let a = all.iter().map(|e| e.0).reduce(f64::min)?;
                let b = all.iter().map(|e| e.1).fold(a, f64::max);
                let ends = moving.iter().flatten().filter(|s| s.0 >= a - 1e-6 && s.0 <= b + 1e-6);
                Some((a, ends.map(|s| s.1).fold(b, f64::max)))
            })
            .chain(self.hits.iter().map(|h| (h.t, h.t)))
            .chain(self.strikes.iter().map(|s| (s.1, s.1)))
            .collect();
        let mut busy = moving;
        for w in &self.windups {
            busy[w.who].push((w.t0, w.t1 + 0.1));
        }
        for k in &self.teeters {
            busy[k.who].push((k.t0, k.t1));
        }
        for &(who, a, b) in &self.spins {
            busy[who].push((a, b));
        }
        let over = self.ko_shown(m).filter(|_| m.winner.is_some());
        let winners: Vec<(usize, (f64, f64))> = (m.ko_turn.zip(m.winner))
            .and_then(|(n, side)| {
                let turn = m.turns.iter().find(|t| t.n == n)?;
                let on = places.on_stage(turn.t_end - 1e-6).into_iter();
                Some(on.filter(move |&(f, _)| m.fighters[f].side == side))
            })
            .into_iter()
            .flatten()
            .map(|(f, s)| (f, self.geo.ball_at(f64::from(s.c), f64::from(s.r))))
            .collect();
        // the dance starts once the last dive is in the hands and every winner stands
        let from = over.map(|k| {
            let ends = winners.iter().flat_map(|w| &busy[w.0]);
            let still = ends.filter(|s| s.0 <= k).map(|s| s.1).fold(k, f64::max);
            // (one that teeters stops doing so: it has won)
            let teeters = self
                .teeters
                .iter()
                .any(|t| t.t1 > k && winners.iter().any(|w| w.0 == t.who));
            if teeters {
                k + self.beat
            } else {
                still.min(k + 2.0 * self.beat)
            }
        });
        if let Some(from) = from {
            for t in self.teeters.iter_mut().filter(|t| winners.iter().any(|w| w.0 == t.who)) {
                t.t1 = t.t1.min((from / self.beat - 1e-6).ceil() * self.beat);
            }
            self.teeters.retain(|t| t.t1 > t.t0 + 0.6 * self.beat);
        }
        self.life = Life::new(self.beat, shown, still, busy);
        for o in m.turns.iter().flat_map(|t| &t.outs) {
            let (Some(by), t) = (o.by, self.lands(o.who, o.t)) else {
                continue;
            };
            let side = m.fighters[by].side;
            if m.fighters[o.who].side == side || over.is_some_and(|k| t > k - 2.0 * self.beat) {
                continue;
            }
            for f in (0..m.fighters.len()).filter(|&f| m.fighters[f].side == side) {
                self.life.cheer(f, t);
            }
        }
        if let Some(from) = from {
            self.life.dance(winners, from);
        }
    }

    /// The camera that films them: seen from afar their life at rest is a little bigger ([`Life::filmed`]).
    pub(super) fn filmed(&mut self, keys: &[CamKey]) {
        self.life.filmed(keys);
    }

    /// The fighters' life between the strikes.
    pub(super) fn life(&self) -> &Life {
        &self.life
    }

    /// What fighter `f`'s life adds to its ball at `t`, in pose `p`: nothing in the air or on its way into a hole.
    fn living(&self, f: usize, t: f64, p: &Pose) -> Living {
        if p.fall.is_some() || p.scale < 1.0 || p.lift < 0.0 {
            Living::default()
        } else {
            self.life.at(f, t)
        }
    }

    /// Fighter `f`'s ball at `t` as [`Fighters::ball3`], lifted as it is drawn.
    pub(super) fn drawn3(&self, f: usize, t: f64) -> Option<((f64, f64, f64), f64)> {
        let p = self.pose(f, t)?;
        let ((x, y, h), r) = self.ball3(f, t)?;
        Some(((x, y, h + self.living(f, t, &p).lift), r))
    }

    fn turn(&mut self, m: &Match, places: &Places, turn: &Turn, starts: &[Sq], now: &mut [Option<Sq>]) {
        let beat = self.beat;
        let mut list: Vec<(f64, Change)> = Vec::new();
        let kind = |w: &What| match w {
            What::Moved(_) => Kind::Push,
            What::Thrown(_) => Kind::Throw,
            What::Leapt(_) => Kind::Leap,
            _ => Kind::Rewind,
        };
        for e in turn.pops.iter().chain(&turn.events) {
            match &e.what {
                What::Moved(mv) | What::Thrown(mv) | What::Leapt(mv) => {
                    list.push((e.t, Change::Move(e, mv, kind(&e.what))))
                }
                What::Rewound(back) => list.extend(back.iter().map(|mv| (e.t, Change::Move(e, mv, Kind::Rewind)))),
                What::Swapped { a, b } => list.push((struck_at(turn, e, beat), Change::Swap(*a, *b))),
                _ => {}
            }
        }
        if let Some(mover) = turn.mover {
            list.extend(turn.steps.iter().map(|&(t, s)| (t, Change::Step(mover, s))));
        }
        list.extend(turn.outs.iter().map(|o| (o.t, Change::Out(o))));
        if let TurnPlay::RoundCard { .. } = turn.play {
            list.push((turn.t_end, Change::Reset));
        }
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        // the movers' own looks: how it strikes, whether it rolls or spins
        let power = turn.mover.and_then(|f| kit(&m.fighters[f].name)).map(tuned);
        let shape = power.map(|p| p.shape);
        let rolls = matches!(turn.play, TurnPlay::Move) && power.is_some_and(|p| p.rule == RowRule::RollIn);
        let mut offed: Vec<usize> = Vec::new();
        for (t, change) in list {
            match change {
                Change::Step(f, s) => {
                    let from = now[f].unwrap_or(s);
                    let hop = (0.4 * beat).min(0.3);
                    self.push(f, t - hop, t, How::Hop(from, s));
                    now[f] = Some(s);
                }
                Change::Move(e, mv, k) => {
                    let f = mv.who;
                    let Some(&last) = mv.path.last() else { continue };
                    let from = now[f].or(mv.path.first().copied()).unwrap_or(last);
                    // struck no earlier than the move before it ends (a quick tap's dive is struck a beat early)
                    let t0 = sets_off(turn, e, beat).max(self.last_end(f).min(e.t));
                    if let MoveEnd::Out { over, hole } = mv.end {
                        let Some(o) = turn.outs.iter().find(|o| o.who == f) else {
                            continue;
                        };
                        let lead = (o.t - t0).max(0.0);
                        let travel = if hole {
                            lead * 0.5
                        } else {
                            // most of the time is the dive's: a square takes an eighth of it, less before a long one
                            let squares = mv.path.len().saturating_sub(1) as f64;
                            let share = if k == Kind::Throw {
                                0.42
                            } else {
                                (0.12 * squares).min(0.38)
                            };
                            let least = if k == Kind::Throw {
                                0.20
                            } else {
                                (0.04 * squares).min(0.10)
                            };
                            let needs = self.dive(m, places, turn, o, over).1;
                            // (never less than an eye can follow, though the dive lands a little late for it)
                            let least = (least * lead).max(SLIDE_LEAST * squares).min(0.5 * lead);
                            (lead - needs).clamp(least, (share * lead).max(least))
                        };
                        if k == Kind::Throw {
                            // over the thrower's head to the square it goes off from, then over the edge
                            self.push(
                                f,
                                t0,
                                t0 + travel,
                                How::Arc {
                                    from,
                                    to: over,
                                    lift: 2.2,
                                    turns: 1.0,
                                },
                            );
                        } else {
                            self.push(
                                f,
                                t0,
                                t0 + travel,
                                How::Slide {
                                    path: mv.path.clone(),
                                    roll: false,
                                },
                            );
                        }
                        self.off(m, places, turn, o, over, hole, t0 + travel, o.t);
                        offed.push(f);
                        now[f] = None;
                        continue;
                    }
                    let n = mv.path.len().saturating_sub(1) as f64;
                    let len = (n * beat / 4.0).clamp(beat / 4.0, beat / 2.0);
                    let roll = rolls && Some(f) == turn.mover;
                    let how = match k {
                        Kind::Push => How::Slide {
                            path: mv.path.clone(),
                            roll,
                        },
                        Kind::Throw => How::Arc {
                            from,
                            to: last,
                            lift: 2.2,
                            turns: 1.0,
                        },
                        Kind::Leap => How::Arc {
                            from,
                            to: last,
                            lift: 1.6,
                            turns: 0.0,
                        },
                        Kind::Rewind => How::Arc {
                            from,
                            to: last,
                            lift: 0.0,
                            turns: 0.0,
                        },
                    };
                    let dur = if k == Kind::Push { len } else { beat / 2.0 };
                    // (a leap lands as its strike does: it is in the air before it, once it has come onto its square)
                    let t0 = if k == Kind::Leap {
                        (t0 - dur).max(self.last_end(f)).min(t0)
                    } else {
                        t0
                    };
                    let dur = if k == Kind::Leap {
                        (struck_at(turn, e, beat) - t0).max(0.12)
                    } else {
                        dur
                    };
                    self.push(f, t0, t0 + dur, how);
                    if mv.end == MoveEnd::Wall {
                        self.bonks.push((f, t0 + len));
                    }
                    now[f] = Some(last);
                }
                Change::Swap(a, b) => {
                    let (Some(sa), Some(sb)) = (now[a], now[b]) else {
                        continue;
                    };
                    self.push(
                        a,
                        t,
                        t + beat / 2.0,
                        How::Arc {
                            from: sa,
                            to: sb,
                            lift: 0.8,
                            turns: 0.0,
                        },
                    );
                    self.push(
                        b,
                        t,
                        t + beat / 2.0,
                        How::Arc {
                            from: sb,
                            to: sa,
                            lift: 0.4,
                            turns: 0.0,
                        },
                    );
                    now.swap(a, b);
                }
                Change::Out(o) => {
                    if !offed.contains(&o.who) {
                        let from = now[o.who].unwrap_or(o.over);
                        let t0 = o.t - beat / 2.0;
                        // one a push leaves on a hole falls once it has come to it
                        let late = (self.last_end(o.who) - t0).max(0.0);
                        self.off(m, places, turn, o, from, o.hole, t0 + late, o.t + late);
                    }
                    now[o.who] = None;
                }
                Change::Reset => {
                    for (f, &s) in starts.iter().enumerate() {
                        self.push(f, turn.t_end, turn.t_end, How::Stand(s));
                        now[f] = Some(s);
                    }
                }
            }
        }
        self.looks(m, turn, shape);
        self.teeter(places, turn);
    }

    /// The fighters that came to an edge square in `turn` and stay on it: each rocks from when it stops until its
    /// close-up is over, at the turn's end.
    fn teeter(&mut self, places: &Places, turn: &Turn) {
        let last = self.geo.n as i8 - 1;
        for &who in &turn.teetering {
            let end = places.at(who, turn.t_end - 1e-6);
            let Some(s) = end.filter(|_| end != places.at(who, turn.t_start - 1e-6)) else {
                continue;
            };
            let dc = f64::from(i8::from(s.c == last) - i8::from(s.c == 0));
            let dir = (dc, f64::from(u8::from(s.r == last)));
            let t0 = self.last_end(who).max(turn.t_one);
            if dir != (0.0, 0.0) && t0 < turn.t_end - self.beat / 2.0 {
                self.teeters.push(Teeter {
                    who,
                    t0,
                    t1: turn.t_end,
                    dir,
                });
            }
        }
    }

    /// The wind-up, the strikes, the hits and a spinner's turn of `turn`.
    fn looks(&mut self, m: &Match, turn: &Turn, shape: Option<Shape>) {
        let Some(mover) = turn.mover else { return };
        if !matches!(turn.play, TurnPlay::Move | TurnPlay::Special { .. } | TurnPlay::Nobody) {
            return;
        }
        let mut strikes: Vec<f64> = (turn.events.iter())
            .map(|e| struck_at(turn, e, self.beat).min(self.sets_off(turn, e)))
            .collect();
        let strike = strikes.iter().copied().fold(turn.t_one, f64::min);
        self.windups.push(Windup {
            who: mover,
            t0: turn.t_start,
            t1: strike,
        });
        strikes.push(strike);
        strikes.sort_by(f64::total_cmp);
        strikes.dedup();
        self.strikes.extend(strikes.into_iter().map(|t| (mover, t)));
        let side = m.fighters[mover].side;
        for e in &turn.events {
            let pushed = match &e.what {
                What::Moved(mv) | What::Thrown(mv) => vec![mv.who],
                What::Swapped { b, .. } => vec![*b],
                What::Rewound(back) => back.iter().map(|mv| mv.who).collect(),
                _ => Vec::new(),
            };
            for who in pushed.into_iter().filter(|&w| w != mover) {
                let friendly = m.fighters.get(who).is_some_and(|f| f.side == side);
                self.hits.push(Hit {
                    who,
                    t: self.sets_off(turn, e),
                    friendly,
                });
            }
        }
        for e in &turn.pops {
            if let What::Moved(mv) = &e.what {
                self.hits.push(Hit {
                    who: mv.who,
                    t: e.t_strike,
                    friendly: false,
                });
            }
        }
        if shape == Some(Shape::Spin) && matches!(turn.play, TurnPlay::Move) {
            self.spins
                .push((mover, turn.t_one - self.beat / 2.0, turn.t_one + self.beat / 2.0));
        }
    }

    /// When whoever event `e` of `turn` moves sets off as it is played: a dive that needs the room plays the moves
    /// before it faster.
    pub(super) fn sets_off(&self, turn: &Turn, e: &TimedEvent) -> f64 {
        let t = sets_off(turn, e, self.beat);
        let What::Moved(mv) = &e.what else { return t };
        (self.segs.get(mv.who).into_iter().flatten())
            .filter(|s| matches!(&s.how, How::Slide { path, .. } if *path == mv.path))
            .map(|s| s.t0)
            .filter(|at| (at - t).abs() < self.beat)
            .min_by(|a, b| (a - t).abs().total_cmp(&(b - t).abs()))
            .unwrap_or(t)
    }

    /// When fighter `f`'s last move so far ends.
    fn last_end(&self, f: usize) -> f64 {
        self.segs
            .get(f)
            .and_then(|l| l.last())
            .map_or(f64::NEG_INFINITY, |s| s.t1)
    }

    fn push(&mut self, f: usize, t0: f64, t1: f64, how: How) {
        if let Some(list) = self.segs.get_mut(f) {
            list.push(Seg { t0, t1, how });
        }
    }

    /// The dive of the out `o` from square `from`, setting off at `t0` and landing at `land`.
    #[allow(clippy::too_many_arguments)]
    fn off(&mut self, m: &Match, places: &Places, turn: &Turn, o: &Out, from: Sq, hole: bool, t0: f64, land: f64) {
        if hole {
            let t0 = self.room_to_dive(o.who, t0, land, FALL_BEATS * self.beat);
            let fall = (FALL_BEATS * self.beat).min((land - t0) / 2.0);
            let how = How::Hole {
                from,
                dir: hole_step(turn, from, went(m, places, turn, o)),
                edge: land - fall,
            };
            self.landings.push((o.who, o.t, land));
            self.push(o.who, t0, land, how);
            return;
        }
        let (how, needs) = self.dive(m, places, turn, o, from);
        let t0 = self.room_to_dive(o.who, t0, land, needs.max(FLIGHT_BEATS * self.beat));
        // in the hands on time, or as soon after as it can fly there
        let mut lands = land;
        while self.airtime(t0, lands) < needs - 1e-9 {
            lands += (needs - self.airtime(t0, lands)).max(1e-4);
        }
        self.landings.push((o.who, o.t, lands));
        self.push(o.who, t0, lands, how);
    }

    /// The dive of the out `o` over the edge of square `from`, and how long it takes at least.
    fn dive(&self, m: &Match, places: &Places, turn: &Turn, o: &Out, from: Sq) -> (How, f64) {
        let d = out_dir(m, &self.geo, places, turn, o);
        let dir = (f64::from(d.dc), f64::from(d.dr));
        let to = catch_spot(m, &self.geo, places, turn, o);
        let at = self.geo.ball_at(f64::from(from.c), f64::from(from.r));
        let (way, needs) = paced(&self.geo, &flight(&self.geo, at, dir, to), self.beat);
        let turn = if to.0 - at.0 + 60.0 * dir.0 < 0.0 { -1.0 } else { 1.0 };
        (How::Dive { dir, way, turn }, needs)
    }

    /// How long the music has from `a` until `b`, both the picture's times past any hit stop: the picture runs double
    /// just after one, so that stretch counts half.
    fn airtime(&self, a: f64, b: f64) -> f64 {
        let half = |h: f64| (b.min(h + 2.0 * self.stop) - a.max(h)).max(0.0) / 2.0;
        b - a - self.stops.iter().map(|&h| half(h)).sum::<f64>()
    }

    /// When fighter `f`'s dive that the record lands at `t` is in the crowd's hands (its fall into a hole: under the
    /// stage): then, or a moment later when it was struck too late to get there by then.
    pub(super) fn lands(&self, f: usize, t: f64) -> f64 {
        self.landings.iter().find(|l| l.0 == f && l.1 == t).map_or(t, |l| l.2)
    }

    /// [`Fighters::lands`] in the video's time, which runs on through a hit stop: when a viewer sees it land.
    pub(super) fn lands_shown(&self, f: usize, t: f64) -> f64 {
        let tp = self.lands(f, t);
        let held = |&&h: &&f64| tp > h && tp < h + 2.0 * self.stop;
        self.stops
            .iter()
            .find(held)
            .map_or(tp, |h| h + self.stop + (tp - h) / 2.0)
    }

    /// When fighter `f`, which the record has out at `t` through a hole, comes over that hole.
    pub(super) fn over_hole(&self, f: usize, t: f64) -> Option<f64> {
        let lands = self.lands(f, t);
        self.segs.get(f)?.iter().find_map(|s| match s.how {
            How::Hole { dir, edge, .. } if s.t1 == lands => Some(if dir == (0.0, 0.0) { s.t0 } else { edge }),
            _ => None,
        })
    }

    /// The picture's time at the music's time `t` ([`super::camera::picture_time`], from the match).
    pub(super) fn picture_time(&self, t: f64) -> f64 {
        let s = self.stop;
        t - (self.stops.iter())
            .map(|h| (t - h).min(2.0 * s - (t - h)).clamp(0.0, s))
            .sum::<f64>()
    }

    /// When a viewer sees the K.O. of `m`: as the last dive of its turn lands in the hands, never before the record has it.
    pub(super) fn ko_shown(&self, m: &Match) -> Option<f64> {
        let ko = m.t_ko?;
        let turn = m.turns.iter().rfind(|t| t.outs.iter().any(|o| o.t <= ko + 1e-9));
        let lands = turn.iter().flat_map(|t| &t.outs).map(|o| self.lands_shown(o.who, o.t));
        Some(lands.fold(ko, f64::max))
    }

    /// When fighter `f`'s dive landing at `land` sets off, at `t0` or earlier: it takes `want` seconds at least,
    /// so one pushed to the edge just as it lands still goes over the edge and falls into the hands rather than
    /// jumping there. Its moves before play faster to make the room, each in half its time at the least.
    fn room_to_dive(&mut self, f: usize, t0: f64, land: f64, want: f64) -> f64 {
        let Some(list) = self.segs.get_mut(f).filter(|_| land - t0 < want) else {
            return t0;
        };
        let least = list
            .iter()
            .rev()
            .find(|s| s.t1 > s.t0 && s.t0 < land)
            .map_or(t0, |s| s.t0 + (s.t1.min(land) - s.t0) / 2.0);
        let start = (land - want).max(least).min(t0);
        for s in list.iter_mut().filter(|s| s.t1 > start) {
            if s.t0 >= start {
                s.t0 = start;
            }
            s.t1 = start;
        }
        start
    }

    /// Fighter `f`'s pose at `t`, or `None` when it is not on (or over) the stage.
    pub fn pose(&self, f: usize, t: f64) -> Option<Pose> {
        let list = self.segs.get(f)?;
        let i = list.partition_point(|s| s.t0 <= t).max(1) - 1;
        let s = &list[i];
        let u = seg(t, s.t0, s.t1);
        let ch = self.geo.ch;
        let stand = |(c, r): (f64, f64)| Pose {
            c,
            r,
            lift: 0.0,
            angle: 0.0,
            scale: 1.0,
            fall: None,
            grounded: true,
        };
        let mut pose = match &s.how {
            How::Stand(q) => stand(sq_f(*q)),
            How::Hop(a, b) => {
                let (a, b, e) = (sq_f(*a), sq_f(*b), ease(u));
                Pose {
                    lift: 9.0 * self.geo.k() * dmath::sin(u * dmath::PI),
                    ..stand((lerp(a.0, b.0, e), lerp(a.1, b.1, e)))
                }
            }
            How::Slide { path, roll } => {
                let n = path.len().saturating_sub(1);
                if n == 0 {
                    stand(sq_f(path[0]))
                } else {
                    let f = ease_out(u) * n as f64;
                    let j = (f.floor() as usize).min(n - 1);
                    let (a, b, w) = (sq_f(path[j]), sq_f(path[j + 1]), f - j as f64);
                    let mut p = stand((lerp(a.0, b.0, w), lerp(a.1, b.1, w)));
                    if *roll {
                        let (first, last) = (sq_f(path[0]), sq_f(path[n]));
                        let sign = if last.0 < first.0 { -1.0 } else { 1.0 };
                        p.angle = sign * f * self.geo.cw / self.geo.ball_r();
                    }
                    p
                }
            }
            How::Arc { from, to, lift, turns } => {
                let (a, b, e) = (sq_f(*from), sq_f(*to), ease(u));
                Pose {
                    lift: lift * ch * dmath::sin(u * dmath::PI),
                    angle: turns * dmath::TAU * u,
                    grounded: *lift == 0.0,
                    ..stand((lerp(a.0, b.0, e), lerp(a.1, b.1, e)))
                }
            }
            How::Hole { from, dir, edge } => {
                if t >= s.t1 {
                    return None;
                }
                let (a, off) = (sq_f(*from), ease_out(seg(t, s.t0, *edge)));
                let v = seg(t, *edge, s.t1);
                Pose {
                    lift: -110.0 * v * v,
                    scale: 1.0 - 0.45 * v,
                    grounded: v <= 0.0,
                    ..stand((a.0 + dir.0 * off, a.1 + dir.1 * off))
                }
            }
            How::Dive { dir, way, turn } => {
                if t >= s.t1 {
                    return None;
                }
                let u = if s.t1 > s.t0 {
                    (self.airtime(s.t0, t) / self.airtime(s.t0, s.t1)).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                let f = u * (way.len() - 1) as f64;
                let j = (f as usize).min(way.len() - 2);
                let (p, q, w) = (way[j], way[j + 1], f - j as f64);
                let (x, y) = (lerp(p.0, q.0, w), lerp(p.1, q.1, w));
                Pose {
                    lift: lerp(p.2, q.2, w) - Geo::BALL_R,
                    angle: turn * dmath::TAU * u,
                    fall: Some(Fall { v: u, dir: *dir }),
                    grounded: false,
                    ..stand(((x - self.geo.x0) / self.geo.cw - 0.5, (y - self.geo.y0) / ch - 0.5))
                }
            }
        };
        for &(who, a, b) in &self.spins {
            if who == f && t >= a && t < b {
                pose.angle += dmath::TAU * ease(seg(t, a, b));
            }
        }
        if let Some((by, lean)) = self.rock(f, t) {
            (pose.c, pose.r) = (pose.c + by.0, pose.r + by.1);
            pose.angle += lean;
        }
        Some(pose)
    }

    /// How fighter `f` rocks on its edge square at `t`, if it does: how far out of its place it is, in squares, and its
    /// lean. It tips toward the edge on each beat and back between, and stands still again by its turn's end.
    fn rock(&self, f: usize, t: f64) -> Option<((f64, f64), f64)> {
        let k = self.teeters.iter().find(|k| k.who == f && t >= k.t0 && t < k.t1)?;
        let out = 0.5 + 0.5 * dmath::cos(dmath::TAU * t / self.beat);
        let on = seg(t, k.t0, k.t0 + 0.25 * self.beat) * seg(k.t1 - t, 0.03 * self.beat, 0.5 * self.beat);
        let tip = on * (1.35 * out - 0.35);
        let by = tip * ROCK.1 / Geo::SQ;
        let side = if k.dir.0 == 0.0 { 1.0 } else { k.dir.0 };
        Some(((k.dir.0 * by, k.dir.1 * by), side * tip * ROCK.0 * dmath::PI / 180.0))
    }

    /// Fighter `f`'s pose at `t` when it stands on the stage to be drawn, for a walk over all of them: `None` past the
    /// last one.
    pub(super) fn pose_if(&self, f: usize, t: f64) -> Option<Option<Pose>> {
        self.segs.get(f)?;
        Some(self.pose(f, t).filter(|_| self.on_stage(t)))
    }

    /// Whether fighter `f` is diving over an edge at `t`: from setting off for it until it is past it (the camera
    /// keeps it whole on the screen until then).
    pub(super) fn diving(&self, f: usize, t: f64) -> bool {
        self.flying(f, t).is_some_and(|(x, y, _)| {
            let r = 0.5 * Geo::BALL_R;
            x > self.geo.x0 - r && x < self.geo.x1() + r && y < self.geo.front() + r
        })
    }

    /// Where fighter `f`'s ball's middle is at `t` if it is in the air on a dive over an edge.
    pub(super) fn flying(&self, f: usize, t: f64) -> Option<(f64, f64, f64)> {
        let p = self.pose(f, t).filter(|p| p.fall.is_some())?;
        let (x, y) = self.at(&p);
        Some((x, y, Fighters::height(&p)))
    }

    /// Draws the fighters on the stage only from `from` until `until`: the line-up card holds them before, and
    /// takes them back after.
    pub fn show_between(&mut self, from: f64, until: f64) {
        self.shown = (from, until);
    }

    /// The floor point a pose's ball is over.
    pub fn at(&self, p: &Pose) -> (f64, f64) {
        self.geo.ball_at(p.c, p.r)
    }

    /// How high a pose's ball's middle is over the boards: standing, its radius.
    fn height(p: &Pose) -> f64 {
        Geo::BALL_R * p.scale + p.lift
    }

    /// The floor point fighter `f`'s ball is over at `t` and its radius, if it is on (or over) the stage.
    pub fn ball(&self, f: usize, t: f64) -> Option<((f64, f64), f64)> {
        let p = self.pose(f, t)?;
        Some((self.at(&p), Geo::BALL_R * p.scale))
    }

    /// Fighter `f`'s ball at `t`: its middle (floor point and height) and its radius, if it is on (or over) the stage.
    pub fn ball3(&self, f: usize, t: f64) -> Option<((f64, f64, f64), f64)> {
        let p = self.pose(f, t)?;
        let (x, y) = self.at(&p);
        Some(((x, y, Fighters::height(&p)), Geo::BALL_R * p.scale))
    }

    /// How a fighter's ball is pressed at `t`: white flash, squash (below 1 flat, above 1 tall), red ring
    /// (friendly fire), wobble on the edge.
    fn fx(&self, f: usize, t: f64) -> (f64, f64, f64) {
        let (mut white, mut sq, mut red) = (0.0f64, 1.0, 0.0f64);
        for h in self.hits.iter().filter(|h| h.who == f) {
            white = white.max(flash(t, h.t, 0.24));
            sq *= 1.0 - SQUASH * flash(t, h.t, 0.3);
            if h.friendly {
                let k = flash(t, h.t, 0.6);
                // it blinks as it fades
                let on = if ((t - h.t) / 0.1).floor() as i64 % 2 == 0 {
                    1.0
                } else {
                    0.55
                };
                red = red.max(k * on);
            }
        }
        for &(_, s) in self.strikes.iter().filter(|s| s.0 == f) {
            sq *= 1.0 + 0.08 * flash(t, s, 0.3);
        }
        for &(_, b) in self.bonks.iter().filter(|b| b.0 == f) {
            sq *= 1.0 - SQUASH * flash(t, b, 0.3);
        }
        (white, sq.clamp(1.0 - SQUASH, 1.0 + SQUASH), red)
    }

    /// The balls of the fighters rocking on the front edge at `t`, each with how much the crowd before it feels it (0 to
    /// 1).
    pub(super) fn on_the_brink(&self, t: f64) -> Vec<((f64, f64, f64), f64)> {
        self.teeters
            .iter()
            .filter(|k| k.dir.1 > 0.0 && t >= k.t0 && t < k.t1)
            .filter_map(|k| {
                let on = seg(t, k.t0, k.t0 + self.beat) * seg(k.t1 - t, 0.0, self.beat);
                Some((self.ball3(k.who, t)?.0, on))
            })
            .collect()
    }

    /// Whether the fighters stand on the stage at `t` ([`Fighters::show_between`]).
    fn on_stage(&self, t: f64) -> bool {
        t >= self.shown.0 && t < self.shown.1
    }

    /// How far fighter `f` has wound up its strike at `t` (0 to 1), and the flash as it strikes (1 to 0): `None` when it
    /// is not its turn.
    fn windup(&self, f: usize, t: f64) -> Option<(f64, f64)> {
        let w = self
            .windups
            .iter()
            .find(|w| w.who == f && t >= w.t0 && t < w.t1 + 0.25)?;
        Some((seg(t, w.t0, w.t1), flash(t, w.t1, 0.25)))
    }

    /// Whether fighter `f` is in the core flash of a push: the first [`CORE`] seconds of the video's own time `now` after
    /// it (the picture's time `t` stands still in the hit stop).
    fn core_flash(&self, f: usize, t: f64, now: f64) -> bool {
        self.hits
            .iter()
            .any(|h| h.who == f && t >= h.t && now >= h.t && now < h.t + CORE)
    }

    /// Every push that lands on a fighter: who, when, and whether its own side pushed it.
    #[cfg(test)]
    pub(super) fn hit_times(&self) -> Vec<(usize, f64, bool)> {
        self.hits.iter().map(|h| (h.who, h.t, h.friendly)).collect()
    }

    /// Every mover's strike: who, when.
    #[cfg(test)]
    pub(super) fn strike_times(&self) -> Vec<(usize, f64)> {
        self.windups.iter().map(|w| (w.who, w.t1)).collect()
    }

    /// How hot fighter `f`'s rim burns at `t`, 0 to 1: white as it is pushed and as it strikes, warming through its
    /// wind-up. Only the rim: the ball in it keeps its colour and its instrument.
    pub(super) fn heat(&self, f: usize, t: f64) -> f64 {
        let wound = self.windup(f, t).map_or(0.0, |(u, flash)| (0.5 * u * u).max(flash));
        self.fx(f, t).0.max(wound)
    }

    /// How much of its colour fighter `f`'s glass holds against the white of the blow it takes at `t`, 0 to 1: all of it
    /// as it is pushed or slides into the wall, none again half a second later.
    pub(super) fn hold(&self, f: usize, t: f64) -> f64 {
        let pushed = self.hits.iter().filter(|h| h.who == f).map(|h| h.t);
        let bonked = self.bonks.iter().filter(|b| b.0 == f).map(|b| b.1);
        pushed
            .chain(bonked)
            .filter(|&at| t >= at)
            .map(|at| 1.0 - seg(t, at + 0.25, at + 0.5))
            .fold(0.0, f64::max)
    }

    /// Every fighter on the stage at `t` as the look kit draws it: who, and its ball. The mover glows a little as it
    /// winds up; a fighter just pushed squashes, and flashes for [`CORE`] seconds of the video's own time `now`. The
    /// white of both is round the ball ([`Fighters::heat`]).
    pub fn balls(&self, t: f64, now: f64) -> Vec<(usize, Ball)> {
        let mut out = Vec::new();
        for f in (0..self.segs.len()).filter(|_| self.on_stage(t)) {
            let Some(p) = self.pose(f, t) else { continue };
            let (x, y) = self.at(&p);
            let life = self.living(f, t, &p);
            let mut ball = Ball::new(f, (x, y, Fighters::height(&p) + life.lift));
            let (white, squash, _) = self.fx(f, t);
            let squash = squash * (1.0 - life.press);
            ball.scale = p.scale;
            let step = if self.rock(f, t).is_some() { 2.0 } else { ROLL_STEP };
            ball.roll = (p.angle.rem_euclid(dmath::TAU) * 180.0 / dmath::PI / step).round() * step;
            if life.tilt != 0.0 {
                ball.roll += (life.tilt / SWAY_STEP).round() * SWAY_STEP;
            }
            if squash != 1.0 {
                ball.squash = Some((1.0 + (1.0 - squash) * 0.6, squash));
            }
            // the kit's glow lies over the whole ball: past about 0.3 it bleaches it
            let wound = self
                .windup(f, t)
                .map_or(0.0, |(u, flash)| (0.10 + 0.16 * u * u).max(0.26 * flash));
            ball.glow = wound.max(0.2 * white);
            if self.core_flash(f, t, now) {
                (ball.glow, ball.tint) = (0.35, Some([1.28; 3]));
            } else if white > 0.0 {
                ball.tint = Some([1.0 + (TINT - 1.0) * white; 3]);
            }
            ball.contact = p.fall.is_none();
            out.push((f, ball));
        }
        out
    }

    /// The rings under the fighters on the stage's `sheet` at `t`, each glowing in its side's colour (`rings`, by
    /// fighter) over a dark mark; the mover's fills up round to full brightness as it winds up, inside a thin white edge;
    /// a teammate pushed by its own side blinks its ring red (CO2).
    pub fn draw_rings(&self, sheet: &mut Sheet, t: f64, rings: &[V3]) {
        let all: Vec<_> = (0..self.segs.len())
            .filter(|_| self.on_stage(t))
            .filter_map(|f| {
                let p = self.pose(f, t).filter(|p| p.fall.is_none() && p.lift >= 0.0)?;
                let own = rings.get(f).copied().unwrap_or([200.0; 3]);
                let col = mix(own, FRIENDLY, self.fx(f, t).2);
                // a fighter in the air leaves its ring on the floor, fainter
                let on = 1.0 - 0.5 * seg(p.lift + self.living(f, t, &p).lift, 0.0, Geo::SQ);
                // (one rocking on the edge tips out of its ring, which stays on its square)
                let by = self.rock(f, t).map_or((0.0, 0.0), |r| r.0);
                Some((self.geo.ball_at(p.c - by.0, p.r - by.1), col, on, self.windup(f, t)))
            })
            .collect();
        // a strike's flash ring runs out under every fighter's own ring
        for &(at, col, on, windup) in &all {
            if let Some((_, flash)) = windup {
                flash_ring(sheet, at, col, on, flash);
            }
        }
        for (at, col, on, windup) in all {
            ring(sheet, at, col, on, windup);
        }
    }

    /// The mover at `t`, if one is winding up or striking: the floor point it is over, and how bright its follow spot is
    /// (0 to 1).
    pub fn mover(&self, t: f64) -> Option<((f64, f64), f64)> {
        let f = (0..self.segs.len()).find(|&f| self.windup(f, t).is_some())?;
        let (u, flash) = self.windup(f, t)?;
        Some((self.ball(f, t)?.0, (u * (2.0 - u)).max(flash)))
    }
}

/// How far a hit flattens a ball and a strike stretches it, at most: past this a ball is an egg.
const SQUASH: f64 = 0.10;
/// How long a pushed ball flashes to its core, seconds of the video: two frames at 30 a second.
const CORE: f64 = 2.0 / 30.0 - 1e-6;
/// The tint of a pushed ball after its core flash, at its strongest.
const TINT: f64 = 1.15;
/// The least time a fighter pushed to the edge takes over each square before it dives, seconds.
const SLIDE_LEAST: f64 = 0.045;
/// The steps a ball's turn is drawn in, degrees: each is a picture the kit keeps.
const ROLL_STEP: f64 = 6.0;
/// ...and those of its sway at rest, finer.
const SWAY_STEP: f64 = 1.0;
/// A fighter's ring on the floor, in ball radii: from where to where it glows. It ends inside the fighter's own square
/// (half a square is 1.19 radii), so neighbours' rings never touch and none is cut by the stage's edge.
pub(super) const RING: (f64, f64) = (1.00, 1.17);

/// The middle of a ring's glowing band, in ball radii.
#[cfg(test)]
pub(super) fn ring_mid() -> f64 {
    (RING.0 + RING.1) / 2.0
}

/// The mover's thin white edge, in ball radii: round its band, which ends where the edge starts.
const EDGE: (f64, f64) = (1.145, 1.17);

/// One fighter's ring round floor point `at` in colour `col`, `on` strong; `windup` its wind-up.
/// The band is the side's colour all round, always: a wind-up shows as the band's brightness filling round.
fn ring(sheet: &mut Sheet, at: (f64, f64), col: V3, on: f64, windup: Option<(f64, f64)>) {
    let r = Geo::BALL_R;
    // on coloured boards its own colour reads only deeper than it is
    let low = 0.5 * col[0].min(col[1]).min(col[2]);
    let top = col[0].max(col[1]).max(col[2]).max(1.0);
    let col = col.map(|c| (c - low) * top / (top - low));
    let dark = [16.0, 11.0, 24.0];
    let outer = if windup.is_some() { EDGE.0 } else { RING.1 };
    let (mid, wide) = (r * (RING.0 + outer) / 2.0, r * (outer - RING.0));
    let (all_mid, all_wide) = (r * (RING.0 + RING.1) / 2.0, r * (RING.1 - RING.0));
    // the dark mark under the ball and the band's dark outline: the ring reads on any light, also on a strike's
    let mut paint = sheet.paint();
    paint.disc(at, r * 1.02, dark, 0.45 * on);
    paint.ring(at, all_mid, all_wide + 3.0, dark, 0.85 * on);
    paint.ring(at, all_mid, all_wide, col.map(|c| c * 0.06), on);
    sheet.unlit_ring(at, all_mid, all_wide + 1.0, 0.95 * on);
    let k = if windup.is_some() { 0.58 } else { 0.9 };
    let mut light = sheet.light();
    light.ring(at, mid, wide, col, k * on);
    // the light it throws on the boards round it
    light.ring(at, all_mid, all_wide + 22.0, col, 0.07 * on);
    if let Some((u, _)) = windup {
        let white = [255.0; 3];
        light.ring(at, r * (EDGE.0 + EDGE.1) / 2.0, r * (EDGE.1 - EDGE.0), white, 0.85 * on);
        let top = -dmath::PI / 2.0;
        light.arc(at, mid, wide, top, top + dmath::TAU * u, col, 0.4 * on);
    }
}

/// The ring that runs out from a fighter's own as it strikes, `flash` from 1 to 0. It starts clear of the band, also
/// while the picture holds on the hit: white against it would make the band look white.
fn flash_ring(sheet: &mut Sheet, at: (f64, f64), col: V3, on: f64, flash: f64) {
    if flash > 0.0 {
        let out = Geo::BALL_R * RING.1 + 9.0 + 26.0 * (1.0 - flash);
        sheet.light().ring(at, out, 3.5, mix(col, [255.0; 3], 0.6), flash * on);
    }
}

/// When each hit stop of the match starts ([`picture_time`]).
fn stops(m: &Match) -> Vec<f64> {
    let half = m.clock.bar / 32.0;
    m.turns
        .iter()
        .filter_map(|turn| {
            let mut hits = turn.events.iter().map(|e| e.t).filter(|&t| t >= turn.t_one - 1e-9);
            hits.find(|&t| (picture_time(m, t + half) - t).abs() < 1e-9)
        })
        .collect()
}

/// The points a dive's ball goes through over the floor points `way`, from standing on the boards to lying in the hands,
/// with a hop, each as long after the one before; and how long it takes at least, seconds. It flies as thrown, or, when
/// that is too fast for the eye in a good part of a `beat`, as far on the screen in every step.
fn paced(geo: &Geo, way: &[(f64, f64)], beat: f64) -> (Vec<(f64, f64, f64)>, f64) {
    let up = DIVE_ARC.0 + DIVE_ARC.1 * length(way);
    let at = |u: f64| {
        let (x, y) = along(way, u);
        (x, y, Geo::BALL_R + (HELD - Geo::BALL_R) * u + 4.0 * up * u * (1.0 - u))
    };
    let thrown: Vec<(f64, f64, f64)> = (0..=WAY).map(|k| at(k as f64 / WAY as f64)).collect();
    let (x, y, _) = geo.whole();
    let view = geo.view((x, y, 1.0), (0.0, 0.0));
    let px: Vec<f64> = view
        .to_screen_all(&thrown)
        .windows(2)
        .map(|p| dmath::hypot(p[1].0 - p[0].0, p[1].1 - p[0].1))
        .collect();
    let most = px.iter().copied().fold(0.0f64, f64::max) * WAY as f64 / FASTEST;
    if most <= 0.8 * beat {
        return (thrown, most);
    }
    let total: f64 = px.iter().sum();
    let mut even = vec![thrown[0]];
    let (mut j, mut done) = (0, 0.0);
    for k in 1..WAY {
        let want = total * k as f64 / WAY as f64;
        while j + 1 < WAY && done + px[j] < want {
            done += px[j];
            j += 1;
        }
        even.push(at((j as f64 + (want - done) / px[j].max(1e-9)) / WAY as f64));
    }
    even.push(thrown[WAY]);
    (even, total / FASTEST)
}

/// The way over the floor of a dive from floor point `at`, off the stage `geo` the way `dir`, to the hands at `to`: over the
/// front in one curve; over a side, straight out past the edge, along outside it ([`OUTSIDE`]), tight round its corner
/// between the stage's face and the fallen seated there, and out to the hands once it is past them: so it never passes
/// through anyone standing in the first column nor over anyone sitting at that corner.
fn flight(geo: &Geo, at: (f64, f64), dir: (f64, f64), to: (f64, f64)) -> Vec<(f64, f64)> {
    let curve = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| {
        (0..=12).map(move |k| {
            let u = f64::from(k) / 12.0;
            let (p, q, r) = ((1.0 - u) * (1.0 - u), 2.0 * u * (1.0 - u), u * u);
            (p * a.0 + q * b.0 + r * c.0, p * a.1 + q * b.1 + r * c.1)
        })
    };
    let front = geo.front();
    if dir.0 == 0.0 {
        return curve(at, (at.0, front + 20.0), to).collect();
    }
    let x = if dir.0 < 0.0 {
        geo.x0 - OUTSIDE
    } else {
        geo.x1() + OUTSIDE
    };
    let round = (x, front - 30.0);
    let (before, past) = (front + BEFORE_SEATS, seat(geo, 0, dir.0 > 0.0).0);
    let out = (x, (at.1 + 90.0).min(round.1));
    curve(at, (x, at.1 + 20.0 * dir.1), out)
        .chain(curve(round, (x, before), (past, before)))
        .chain(curve((past, before), (to.0, before), to))
        .collect()
}

/// The way into the hole of a hole out from `from`, in squares: onto the next square the way it `went` when the
/// hole is there, else onto a hole next to it, else none (the square gave way under it).
fn hole_step(turn: &Turn, from: Sq, went: Option<Dir>) -> (f64, f64) {
    let holes: Vec<Sq> = turn
        .floor
        .holes
        .iter()
        .copied()
        .chain(turn.falls.iter().map(|&(_, s)| s))
        .collect();
    if holes.contains(&from) {
        return (0.0, 0.0);
    }
    let d = went
        .filter(|&d| holes.contains(&(from + d)))
        .or_else(|| Dir::ALL8.into_iter().find(|&d| holes.contains(&(from + d))));
    d.map_or((0.0, 0.0), |d| (f64::from(d.dc), f64::from(d.dr)))
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::geo::on_screen;
    use super::super::places::Places;
    use super::super::tests::{cracking, every_kit, hand_made, hand_turn, matches};
    use super::*;
    use bf_stagedive::lineup::Kind;

    #[test]
    fn fighters_end_each_turn_on_their_squares() {
        for (i, m) in matches().iter().chain([cracking()]).enumerate() {
            let geo = Geo::new(m.stage);
            let (fs, places) = (Fighters::new(m, &geo), Places::new(m));
            for turn in &m.turns {
                let t = turn.t_end - 1e-6;
                for f in 0..m.fighters.len() {
                    let at = fs.pose(f, t).map(|p| (p.c, p.r));
                    let want = places.at(f, t).map(sq_f);
                    assert_eq!(at, want, "match {i} turn {} fighter {f}", turn.n);
                }
            }
        }
    }

    /// A dive's fall ends where the crowd's hands catch it ([`catch_spot`]): no jump at the landing, off the front or
    /// a side (the merge's item 1).
    #[test]
    fn a_dive_falls_into_the_hands_that_catch_it() {
        let mut seen = 0;
        for (i, m) in matches().iter().chain([cracking()]).enumerate() {
            let geo = Geo::new(m.stage);
            let fs = Fighters::new(m, &geo);
            let crowd = super::super::crowd::Crowd::of(m, &geo);
            for turn in &m.turns {
                for o in turn.outs.iter().filter(|o| !o.hole) {
                    // the moment before it lands (a fall can be short when the push comes late)
                    let Some(p) = fs.pose(o.who, fs.lands(o.who, o.t) - 1e-9) else {
                        continue;
                    };
                    let fell = fs.at(&p);
                    let c = crowd
                        .catches
                        .iter()
                        .find(|c| c.who == o.who && c.t == fs.lands(o.who, o.t))
                        .expect("caught");
                    let ((x, y), _) = crowd.place(c, c.t).expect("held up as it lands");
                    let d = ((fell.0 - x) * (fell.0 - x) + (fell.1 - y) * (fell.1 - y)).sqrt();
                    assert!(
                        d < 1.0,
                        "match {i} turn {}: fighter {} falls to {fell:?}, caught at {:?}",
                        turn.n,
                        o.who,
                        (x, y)
                    );
                    seen += 1;
                }
            }
        }
        assert!(seen > 20, "{seen} dives");
    }

    /// Review R2: a dive off a side goes round the fallen seated at that corner, not over them: on the screen of the whole-stage
    /// view its ball never covers more than a sliver of one held in the hands.
    #[test]
    fn a_side_dive_goes_round_the_seated() {
        let (mut seen, mut least) = (0, f64::INFINITY);
        for (i, m) in matches().iter().chain([cracking()]).chain(every_kit()).enumerate() {
            let geo = Geo::new(m.stage);
            let fs = Fighters::new(m, &geo);
            let crowd = super::super::crowd::Crowd::of(m, &geo);
            let (x, y, _) = geo.whole();
            let view = geo.view((x, y, 1.0), (0.0, 0.0));
            for o in m.turns.iter().flat_map(|t| &t.outs).filter(|o| !o.hole) {
                for k in 0..60 {
                    let t = o.t - 1.0 + 0.03 * f64::from(k);
                    let Some(p) = fs.flying(o.who, t) else { continue };
                    let ((ax, ay), ar) = on_screen(&view, p, Geo::BALL_R);
                    for h in crowd.all_held(t).iter().filter(|h| h.who != o.who) {
                        let ((bx, by), br) = on_screen(&view, h.at, Geo::BALL_R * h.scale);
                        let d = dmath::hypot(ax - bx, ay - by) / (ar + br);
                        least = least.min(d);
                        assert!(
                            d >= 1.0,
                            "match {i} at {t:.2}: {} over {} ({d:.2} of touching)",
                            o.who,
                            h.who
                        );
                        seen += 1;
                    }
                }
            }
        }
        println!("a diver and one held: {least:.2} of touching at the nearest, {seen} looked at");
        assert!(seen > 200);
    }

    /// A dive never jumps: at 30 frames a second, seen from the whole-stage view, no diver's ball moves more than 26
    /// pixels from one frame to the next, from setting off until it is in the hands.
    #[test]
    fn a_dive_never_jumps() {
        let (mut seen, mut on_time, mut most, mut latest) = (0, 0, 0.0f64, 0.0f64);
        for (i, m) in matches().iter().chain([cracking()]).chain(every_kit()).enumerate() {
            let geo = Geo::new(m.stage);
            let fs = Fighters::new(m, &geo);
            let crowd = super::super::crowd::Crowd::of(m, &geo);
            let (x, y, _) = geo.whole();
            let view = geo.view((x, y, 1.0), (0.0, 0.0));
            for (n, o) in m
                .turns
                .iter()
                .flat_map(|t| t.outs.iter().map(move |o| (t, o)))
                .filter(|o| !o.1.hole)
            {
                let at = |t: f64| {
                    let p = fs.flying(o.who, t).or_else(|| {
                        let held = crowd.all_held(t).into_iter().find(|h| h.who == o.who);
                        held.map(|h| h.at)
                    })?;
                    Some(view.to_screen(p.0, p.1, p.2))
                };
                let mut was: Option<(f64, f64)> = None;
                let from = (n.t_start * 30.0) as usize;
                let to = ((o.t + 1.2) * 30.0) as usize;
                let mut far = 0.0f64;
                for f in from..to {
                    let now = at(super::super::picture_time(m, f as f64 / 30.0));
                    if let (Some(a), Some(b)) = (was, now) {
                        far = far.max(dmath::hypot(a.0 - b.0, a.1 - b.1));
                    }
                    was = now;
                }
                let late = fs.lands(o.who, o.t) - o.t;
                assert!(
                    far <= 26.0,
                    "match {i} turn {}: over {:?} {far:.1} px in a frame",
                    n.n,
                    o.over
                );
                (seen, on_time) = (seen + 1, on_time + usize::from(late < 1.0 / 30.0));
                (most, latest) = (most.max(far), latest.max(late));
            }
        }
        println!("{seen} dives, {on_time} on time, the latest {latest:.3} s after; {most:.1} px at most");
        // (a push that comes right after another, off the back rows, has the furthest to fly in the least time)
        assert!(latest < 0.6, "a dive lands {latest:.3} s late");
        // (a side dive goes round the seats at the corner, not over them, which is a longer way)
        assert!(seen > 60 && 3 * on_time > 2 * seen, "{seen} dives, {on_time} on time");
    }

    #[test]
    fn the_mover_shows_only_its_ring_filling() {
        let m = &matches()[1];
        let geo = Geo::new(m.stage);
        let fs = Fighters::new(m, &geo);
        for w in &fs.windups {
            let turn = m
                .turns
                .iter()
                .find(|t| t.mover == Some(w.who) && t.t_start == w.t0)
                .unwrap();
            assert!(
                w.t1 > w.t0 && w.t1 <= turn.t_one,
                "the ring fills from the turn's start to its strike"
            );
        }
        assert!(!fs.windups.is_empty());
    }

    /// A hand-made 5 x 5 match of one turn: fighter 0 (side 0) plays `events` with its own power, sending fighter 1
    /// (side 1) off over `over` on the one.
    fn one_turn(fighters: &[(&str, u8, (i8, i8))], events: Vec<What>, over: Sq) -> Match {
        let turn = hand_turn(1, 0, 0, events, &[(1, 0, (over.c, over.r))]);
        hand_made(Kind::Squads, fighters, vec![turn])
    }

    /// Fighter 1's dive in `m`: the way it falls, and where the camera's hands catch it.
    fn dive_of(m: &Match) -> ((f64, f64), (f64, f64)) {
        let geo = Geo::new(m.stage);
        let fs = Fighters::new(m, &geo);
        let (turn, o) = (&m.turns[0], &m.turns[0].outs[0]);
        let fall = fs
            .pose(1, o.t - 1e-3)
            .and_then(|p| p.fall)
            .expect("falling as it lands");
        (
            fall.dir,
            super::super::camera::catch_spot(m, &geo, &Places::new(m), turn, o),
        )
    }

    #[test]
    fn spun_and_thrown_off_a_corner_dive_the_way_they_were_sent() {
        let geo = Geo::new(5);
        let out = |who: usize, from: (i8, i8)| Moved {
            who,
            path: vec![Sq::new(from.0, from.1)],
            end: MoveEnd::Out {
                over: Sq::new(from.0, from.1),
                hole: false,
            },
        };
        // TURNTABLES on (0, 3) spins clockwise: the fighter on the corner (0, 4) turns a notch west, off the side
        let m = one_turn(
            &[("TURNTABLES", 0, (0, 3)), ("TUBA", 1, (0, 4))],
            vec![What::Moved(out(1, (0, 4)))],
            Sq::new(0, 4),
        );
        let (dir, catch) = dive_of(&m);
        assert_eq!(dir, (-1.0, 0.0), "spun west off the side");
        assert!(catch.0 < geo.tc(2.0, 0.0).0, "caught on the left: {catch:?}");
        // TURNTABLES on (1, 4) spins anticlockwise: the corner's fighter turns a notch south, off the front
        let m = one_turn(
            &[("TURNTABLES", 0, (1, 4)), ("TUBA", 1, (0, 4))],
            vec![What::Moved(out(1, (0, 4)))],
            Sq::new(0, 4),
        );
        let (dir, catch) = dive_of(&m);
        assert_eq!(dir, (0.0, 1.0), "spun south off the front");
        assert!(catch.0 > geo.x0 && catch.1 > geo.front(), "caught in front: {catch:?}");
        // the CELLO on the corner (0, 4) throws its east neighbour west over its head: out over the CELLO's square
        let thrown = Moved {
            who: 1,
            path: vec![Sq::new(1, 4)],
            end: MoveEnd::Out {
                over: Sq::new(0, 4),
                hole: false,
            },
        };
        let m = one_turn(
            &[("CELLO", 0, (0, 4)), ("TUBA", 1, (1, 4))],
            vec![What::Thrown(thrown)],
            Sq::new(0, 4),
        );
        let (dir, catch) = dive_of(&m);
        assert_eq!(dir, (-1.0, 0.0), "thrown west off the side");
        assert!(catch.0 < geo.tc(2.0, 0.0).0, "caught on the left: {catch:?}");
        // and through the air it goes west over the CELLO, never back onto its own square: no hop in place, no jump
        let fs = Fighters::new(&m, &geo);
        let (e, o) = (&m.turns[0].events[0], &m.turns[0].outs[0]);
        let mut was = f64::INFINITY;
        for i in 1..=40 {
            let t = e.t_strike + (o.t - e.t_strike) * f64::from(i) / 41.0;
            let Some(p) = fs.pose(1, t) else { continue };
            // (round the corner, in front of the stage, it comes back in to the hands)
            if geo.tc(p.c, p.r).1 > geo.front() - 40.0 {
                break;
            }
            assert!(p.c <= was + 1e-9, "at {t:.3} it went back east to {:.2}", p.c);
            assert!(
                was == f64::INFINITY || was - p.c < 0.4,
                "at {t:.3} it jumped from {was:.2} to {:.2}",
                p.c
            );
            was = p.c;
        }
        assert!(was < 0.0, "it went over the west edge: {was:.2}");
    }

    /// A push of fighter `who` from `a` to `b`.
    fn push(who: usize, a: (i8, i8), b: (i8, i8)) -> What {
        What::Moved(Moved {
            who,
            path: vec![Sq::new(a.0, a.1), Sq::new(b.0, b.1)],
            end: MoveEnd::Stopped,
        })
    }

    /// Fighter 0 pushes fighter 1 onto a cracked square that gives way on the same one (the engine lets the squares give
    /// way after the push, at the same time).
    fn onto_a_breaking_square() -> Match {
        let mut turn = hand_turn(1, 0, 0, vec![push(1, (3, 2), (2, 2))], &[(1, 0, (2, 2))]);
        (turn.outs[0].hole, turn.outs[0].by) = (true, None);
        turn.falls = vec![(turn.t_one, Sq::new(2, 2))];
        turn.floor.holes = vec![Sq::new(2, 2)];
        let next = hand_turn(2, 0, 0, vec![], &[]);
        let who = [("UKULELE", 0, (4, 2)), ("MARIMBA", 1, (3, 2))];
        hand_made(Kind::Squads, &who, vec![turn, next])
    }

    /// One pushed onto a square just as it gives way is pushed first, from where it stood, and then falls in.
    #[test]
    fn pushed_onto_a_breaking_square_it_falls_after_the_push() {
        let m = onto_a_breaking_square();
        let fs = Fighters::new(&m, &Geo::new(m.stage));
        let one = m.turns[0].t_one;
        let at = |t: f64| fs.pose(1, t).map(|p| (p.c, p.r, p.lift));
        assert_eq!(at(one - 1e-6), Some((3.0, 2.0, 0.0)), "it stands until it is pushed");
        let gone = fs.lands(1, one);
        assert!(gone > one && gone < one + 0.6, "{:.3} s after the push", gone - one);
        let (c, r, lift) = at(gone - 1e-6).expect("falling in");
        assert!(
            (c - 2.0).abs() < 1e-3 && (r - 2.0).abs() < 1e-3,
            "into the hole: ({c:.2}, {r:.2})"
        );
        assert!(lift < -90.0, "down under the boards: {lift:.0}");
        assert_eq!(at(gone), None);
        assert_eq!(at(m.turns[1].t_end), None, "it stays out");
    }

    /// Nobody is on the stage and in the crowd at the same time.
    #[test]
    fn a_fighter_is_in_one_place() {
        let hand = onto_a_breaking_square();
        let all = matches().iter().chain([cracking(), &hand]).chain(every_kit());
        for (i, m) in all.enumerate() {
            let geo = Geo::new(m.stage);
            let fs = Fighters::new(m, &geo);
            let crowd = super::super::crowd::Crowd::of(m, &geo);
            for t in (0..610).map(|k| 0.1 * f64::from(k)) {
                for h in crowd.all_held(t) {
                    assert!(
                        fs.pose(h.who, t).is_none(),
                        "match {i} at {t:.1}: fighter {} is on the stage and in the crowd",
                        h.who
                    );
                }
            }
        }
    }

    /// Fighter 0 pushes its teammate 1 on turn 1 and its enemy 2 on turn 2 (no fixture has friendly fire).
    pub(crate) fn friendly_fire() -> Match {
        hand_made(
            Kind::Squads,
            &[("TRUMPET", 0, (1, 2)), ("TUBA", 0, (2, 2)), ("TUBA", 1, (1, 3))],
            vec![
                hand_turn(1, 0, 0, vec![push(1, (2, 2), (3, 2))], &[]),
                hand_turn(2, 0, 0, vec![push(2, (1, 3), (1, 4))], &[]),
            ],
        )
    }

    /// Two fighters on squares side by side, the mover's ring with its white edge among them: on the stage's sheet the
    /// line between the squares takes no more of their light than the faint glow they throw.
    #[test]
    fn neighbours_rings_never_touch() {
        assert!(RING.1.max(EDGE.1) * Geo::BALL_R <= Geo::SQ / 2.0);
        let geo = Geo::new(5);
        let red = [255.0, 40.0, 40.0];
        for windup in [None, Some((0.9, 0.0))] {
            for (c, r) in [(3.0, 2.0), (2.0, 3.0)] {
                let mut sheet = Sheet::boards(&geo);
                ring(&mut sheet, geo.tc(2.0, 2.0), red, 1.0, windup);
                ring(&mut sheet, geo.tc(c, r), red, 1.0, None);
                for k in 0..100 {
                    let along = 200.0 + f64::from(k) + 0.5;
                    let p = if c > r { (300.0, along) } else { (along, 300.0) };
                    let lit = sheet.light_at(p, 1.0)[0];
                    assert!(lit <= 45.0, "{windup:?}: light {lit} between the squares at {p:?}");
                }
            }
        }
    }

    /// A pushed ball's flash: at most two frames to the core, then its tint and squash stay small.
    #[test]
    fn a_hits_flash_is_short_and_its_squash_small() {
        let mut seen = 0;
        for m in matches() {
            let fs = Fighters::new(m, &Geo::new(m.stage));
            for h in &fs.hits {
                let mut core = 0;
                for f in 0..12 {
                    let now = ((h.t * 30.0).ceil() + f64::from(f)) / 30.0;
                    let t = super::super::picture_time(m, now);
                    let Some((_, ball)) = fs.balls(t, now).into_iter().find(|b| b.0 == h.who) else {
                        continue;
                    };
                    let tint = ball.tint.map_or(1.0, |t| t[0]);
                    // (a push after another in the same turn has its own core)
                    let first = fs
                        .hits
                        .iter()
                        .filter(|o| o.who == h.who && (o.t - h.t).abs() < 0.5)
                        .count()
                        == 1;
                    core += u32::from(tint > TINT && first);
                    let (sx, sy) = ball.squash.unwrap_or((1.0, 1.0));
                    assert!((0.88 - 1e-9..=1.12 + 1e-9).contains(&sx) && (0.88 - 1e-9..=1.12 + 1e-9).contains(&sy));
                    seen += 1;
                }
                assert!(core <= 2, "{core} frames of core flash");
            }
        }
        assert!(seen > 100);
    }

    /// CO2: a teammate pushed by its own side blinks its ring red; an enemy pushed does not.
    #[test]
    fn friendly_fire_blinks_the_teammates_ring_red() {
        let m = friendly_fire();
        let fs = Fighters::new(&m, &Geo::new(m.stage));
        let hits: Vec<(usize, bool)> = fs.hits.iter().map(|h| (h.who, h.friendly)).collect();
        assert_eq!(hits, vec![(1, true), (2, false)]);
        let (t1, t2) = (m.turns[0].t_one, m.turns[1].t_one);
        assert!(fs.fx(1, t1 + 0.05).2 > 0.5, "the teammate's ring is red");
        assert_eq!(fs.fx(1, t1 + 0.7).2, 0.0, "for 0.6 s");
        assert_eq!(fs.fx(2, t2 + 0.05).2, 0.0, "an enemy's is not");
    }
}
