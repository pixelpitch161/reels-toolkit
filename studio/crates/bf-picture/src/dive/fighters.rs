//! The fighters on the stage (design 5.5, 6.2; the kit's `drawBall7`, `fxOf`, `pos7`): each fighter's ball in its
//! colour (its sprite when it has one) inside its side's ring, every move played back from the record: hops on the
//! steps, slides square by square, throws and leaps in an arc, swaps, rolls and spins, a bounce's two moves, and the
//! dive over the edge or into a hole. The mover's ring fills while it winds up and nothing else shows its aim (IA4:
//! no target ring, no ghost, no thinking lines, no name). A pushed fighter flashes white and squashes; a teammate
//! pushed by its own side flashes its ring red (CO2).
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

use super::camera::{catch_spot, out_dir, went};
use super::pen::Pen;
use super::places::Places;
use super::sprites::BallSprites;
use super::stage::{Geo, INK, mix};
use crate::camera::V3;
use crate::config::W;

/// The red of friendly fire (CO2).
pub const FRIENDLY: V3 = [255.0, 58.0, 48.0];
const WHITE: V3 = [255.0, 255.0, 255.0];

/// How far a dive off a side swings out past the edge as it falls into the crowd, in the kit's pixels.
const SWING: f64 = 10.0;

/// How long a fall into the crowd or a hole takes at least, in beats, before it lands.
const FALL_BEATS: f64 = 0.25;

/// How far a dive goes out over the edge before it falls, in squares (Ruling 46: one off a side goes less far when
/// the frame's side is near, [`Fighters::reach`]).
const REACH: f64 = 0.9;

/// How far a dive off a side goes out over the edge at least, in squares: its middle well past the edge.
const REACH_LEAST: f64 = 0.6;

/// The room a diving ball's ring keeps from the frame's sides at the whole stage, in world pixels (Ruling 46).
const SIDE_ROOM: f64 = 2.0;

/// How far through its fall a dive still counts as diving ([`Fighters::diving`]): the swing out is over by then.
const DIVING_FALL: f64 = 0.4;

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
    /// Off the stage from square `from`: out along `dir` until `edge` ([`Fighters::reach`] over the edge, or into
    /// the hole next to it), then the fall until `t1`, when it lands: over an edge, in the hands at `to` (the world
    /// point [`catch_spot`] gives the crowd).
    Off {
        from: Sq,
        dir: (f64, f64),
        hole: bool,
        edge: f64,
        to: (f64, f64),
    },
}

/// Where a fighter is and how it looks at one time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// The square it is over, in fractions of squares.
    pub c: f64,
    /// The square it is over, in fractions of squares.
    pub r: f64,
    /// Lifted this many world pixels.
    pub lift: f64,
    /// Turned this far (radians, clockwise).
    pub angle: f64,
    /// Its cover (fading into a hole).
    pub alpha: f64,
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
    /// The world point where the hands catch it ([`catch_spot`]).
    pub to: (f64, f64),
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
    /// When the fighters stand on the stage to be drawn: from landing off the line-up card until they fly back to
    /// it over the last bar (the screen draws them on the card and in flight).
    shown: (f64, f64),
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
        };
        let mut now: Vec<Option<Sq>> = starts.iter().map(|&s| Some(s)).collect();
        let places = Places::new(m);
        for turn in &m.turns {
            fs.turn(m, &places, turn, &starts, &mut now);
        }
        for list in &mut fs.segs {
            list.sort_by(|a, b| a.t0.total_cmp(&b.t0));
        }
        fs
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
                What::Swapped { a, b } => list.push((e.t, Change::Swap(*a, *b))),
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
                    let t0 = e.t_strike.max(self.last_end(f).min(e.t));
                    if let MoveEnd::Out { over, hole } = mv.end {
                        let Some(o) = turn.outs.iter().find(|o| o.who == f) else {
                            continue;
                        };
                        let lead = (o.t - t0).max(0.0);
                        let travel = (lead * 0.5).max(0.0);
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
                        self.off(m, places, turn, o, from, o.hole, t0, o.t);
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
    }

    /// The wind-up, the strikes, the hits and a spinner's turn of `turn`.
    fn looks(&mut self, m: &Match, turn: &Turn, shape: Option<Shape>) {
        let Some(mover) = turn.mover else { return };
        if !matches!(turn.play, TurnPlay::Move | TurnPlay::Special { .. } | TurnPlay::Nobody) {
            return;
        }
        let strike = turn.events.iter().map(|e| e.t_strike).fold(turn.t_one, f64::min);
        self.windups.push(Windup {
            who: mover,
            t0: turn.t_start,
            t1: strike,
        });
        let mut strikes: Vec<f64> = turn.events.iter().map(|e| e.t_strike).collect();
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
                    t: e.t_strike,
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
        let t0 = self.room_to_dive(o.who, t0, land);
        let fall = (FALL_BEATS * self.beat).min((land - t0) / 2.0);
        let edge = land - fall;
        let dir = if hole {
            hole_step(turn, from, went(m, places, turn, o))
        } else {
            let d = out_dir(m, &self.geo, places, turn, o);
            (f64::from(d.dc), f64::from(d.dr))
        };
        let to = catch_spot(m, &self.geo, places, turn, o);
        self.push(
            o.who,
            t0,
            land,
            How::Off {
                from,
                dir,
                hole,
                edge,
                to,
            },
        );
    }

    /// When fighter `f`'s dive landing at `land` sets off, at `t0` or earlier: a dive takes [`FALL_BEATS`] at least,
    /// so one pushed to the edge just as it lands still goes over the edge and falls into the hands rather than
    /// jumping there. Its moves before play faster to make the room, each in half its time at the least.
    fn room_to_dive(&mut self, f: usize, t0: f64, land: f64) -> f64 {
        let want = FALL_BEATS * self.beat;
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
            alpha: 1.0,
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
            How::Off {
                from,
                dir,
                hole,
                edge,
                to,
            } => {
                if t >= s.t1 {
                    return None;
                }
                let a = sq_f(*from);
                let reach = if *hole { 1.0 } else { self.reach(a, *dir) };
                if t < *edge {
                    let off = reach * ease_out(seg(t, s.t0, *edge));
                    stand((a.0 + dir.0 * off, a.1 + dir.1 * off))
                } else {
                    let v = seg(t, *edge, s.t1);
                    let at = (a.0 + dir.0 * reach, a.1 + dir.1 * reach);
                    if *hole {
                        Pose {
                            lift: -16.0 * self.geo.k() * v,
                            alpha: 1.0 - 0.85 * v,
                            scale: 1.0 - 0.7 * v,
                            grounded: false,
                            ..stand(at)
                        }
                    } else {
                        Pose {
                            fall: Some(Fall { v, dir: *dir, to: *to }),
                            grounded: false,
                            ..stand(at)
                        }
                    }
                }
            }
        };
        for &(who, a, b) in &self.spins {
            if who == f && t >= a && t < b {
                pose.angle += dmath::TAU * ease(seg(t, a, b));
            }
        }
        Some(pose)
    }

    /// How far (in squares) a dive from the square at `a` along `dir` goes out over the edge before it falls: 0.9,
    /// or for a dive off a side as far as keeps its ring [`SIDE_ROOM`] inside the frame's side at the whole stage
    /// with room for a little of its swing (Ruling 46), but never under 0.6, its middle well past the edge.
    fn reach(&self, a: (f64, f64), dir: (f64, f64)) -> f64 {
        if dir.0 == 0.0 {
            return REACH;
        }
        let x = self.geo.ball_at(a.0, a.1).0;
        let room = self.side_room(x, dir.0) - SWING * self.geo.k() / 2.0;
        (room / (dir.0.abs() * self.geo.cw)).clamp(REACH_LEAST, REACH)
    }

    /// How far a ball at world `x` can go the way `dx` before its ring comes within [`SIDE_ROOM`] of the frame's side
    /// at the whole stage.
    fn side_room(&self, x: f64, dx: f64) -> f64 {
        let out = ring_radius(self.geo.ball_r(), self.geo.k()) + ring_width(self.geo.k()) / 2.0 + SIDE_ROOM;
        let room = if dx < 0.0 { x - out } else { W as f64 - out - x };
        room.max(0.0)
    }

    /// Whether fighter `f` is diving over an edge at `t`: from setting off for the edge until early in its fall, its
    /// swing out done (Ruling 46: the camera keeps it whole on the screen until then).
    pub(super) fn diving(&self, f: usize, t: f64) -> bool {
        let Some(list) = self.segs.get(f) else {
            return false;
        };
        let i = list.partition_point(|s| s.t0 <= t).max(1) - 1;
        match &list[i].how {
            How::Off { hole: false, edge, .. } => {
                let s = &list[i];
                t >= s.t0 && t < s.t1 && seg(t, *edge, s.t1) < DIVING_FALL
            }
            _ => false,
        }
    }

    /// Draws the fighters on the stage only from `from` until `until`: the line-up card holds them before, and
    /// takes them back after.
    pub fn show_between(&mut self, from: f64, until: f64) {
        self.shown = (from, until);
    }

    /// The world point of a pose's ball middle. A fall arcs from over the edge into the hands that catch it: it
    /// drops as a thrown ball does, swinging out the way it went before it comes in to the hands.
    pub fn at(&self, p: &Pose) -> (f64, f64) {
        let (x, mut y) = self.geo.ball_at(p.c, p.r);
        y -= p.lift;
        match p.fall {
            Some(Fall { v, dir, to }) => {
                // the swing out never takes its ring nearer the frame's side than SIDE_ROOM at the whole stage
                let swing = (SWING * self.geo.k()).min(self.side_room(x, dir.0));
                (
                    x + (to.0 - x) * v * v + dir.0 * swing * dmath::sin(v * dmath::PI),
                    y + (to.1 - y) * v * v,
                )
            }
            None => (x, y),
        }
    }

    /// Fighter `f`'s ball at `t`: its world middle and radius, if it is on (or over) the stage.
    pub fn ball(&self, f: usize, t: f64) -> Option<((f64, f64), f64)> {
        let p = self.pose(f, t)?;
        Some((self.at(&p), self.geo.ball_r() * p.scale))
    }

    /// How a fighter's ball is pressed at `t`: white flash, squash (below 1 flat, above 1 tall), red ring
    /// (friendly fire), wobble on the edge.
    fn fx(&self, f: usize, t: f64) -> (f64, f64, f64) {
        let (mut white, mut sq, mut red) = (0.0f64, 1.0, 0.0f64);
        for h in self.hits.iter().filter(|h| h.who == f) {
            white = white.max(flash(t, h.t, 0.24));
            sq *= 1.0 - 0.16 * flash(t, h.t, 0.3);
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
            sq *= 1.0 + 0.12 * flash(t, s, 0.3);
        }
        for &(_, b) in self.bonks.iter().filter(|b| b.0 == f) {
            sq *= 1.0 - 0.2 * flash(t, b, 0.3);
        }
        (white, sq, red)
    }

    /// Draws every fighter on the stage at `t` in its `colors` colour (or `sprites`) inside its `rings` colour
    /// (both by fighter), and the things standing on the floor at the world heights `extra` (walls, drawn by
    /// `draw_extra` with their index), the back first.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        pen: &mut Pen,
        t: f64,
        colors: &[V3],
        rings: &[V3],
        sprites: &[BallSprites],
        extra: &[f64],
        draw_extra: &dyn Fn(&mut Pen, usize),
    ) {
        let geo = &self.geo;
        let (r0, k) = (geo.ball_r(), geo.k());
        let mut list: Vec<(f64, Option<usize>, usize)> = Vec::new();
        let shown = t >= self.shown.0 && t < self.shown.1;
        for f in (0..self.segs.len()).filter(|_| shown) {
            if let Some(p) = self.pose(f, t) {
                let (_, y) = self.at(&p);
                let y = if p.fall.is_some() { geo.front() + 1.0 } else { y };
                list.push((y, Some(f), 0));
            }
        }
        for (i, &y) in extra.iter().enumerate() {
            list.push((y, None, i));
        }
        list.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for (_, f, i) in list {
            let Some(f) = f else {
                draw_extra(pen, i);
                continue;
            };
            let Some(p) = self.pose(f, t) else { continue };
            let (x, y) = self.at(&p);
            let r = r0 * p.scale;
            if p.grounded {
                let (sx, sy) = geo.tc(p.c, p.r);
                let up = 1.0 + p.lift.max(0.0) / 60.0;
                pen.ellipse((sx, sy + 4.0 * k), r * 0.95 / up, r * 0.36 / up, [0.0; 3], 0.3);
            }
            let (white, sq, red) = self.fx(f, t);
            // a dive tips the way it goes
            let lean = p.fall.map_or(0.0, |f| f.dir.0 * 0.4 * f.v);
            let col = colors.get(f).copied().unwrap_or([200.0; 3]);
            let ring = mix(rings.get(f).copied().unwrap_or([200.0; 3]), FRIENDLY, red);
            let look = BallLook {
                col,
                ring,
                angle: p.angle + lean,
                squash: sq,
                alpha: p.alpha,
                white,
            };
            ball(pen, sprites.get(f), (x, y), r, k, &look);
            if let Some(w) = self.windups.iter().find(|w| w.who == f && t >= w.t0 && t < w.t1 + 0.25) {
                windup(pen, (x, y), r, k, rings.get(f).copied().unwrap_or([200.0; 3]), t, w);
            }
        }
    }
}

/// The radius of the ring round a ball of radius `r`, `k` the stage's size against the kit's: close round the ball,
/// so two fighters on neighbouring squares (one behind the other too) keep their rings apart.
pub(super) const fn ring_radius(r: f64, k: f64) -> f64 {
    r + 1.7 * k
}

/// How wide a fighter's ring is.
pub(super) const fn ring_width(k: f64) -> f64 {
    2.0 * k
}

/// How a ball is drawn.
pub(super) struct BallLook {
    /// Its colour, when it has no sprite.
    pub col: V3,
    /// Its ring's colour.
    pub ring: V3,
    /// How far it is turned (radians, clockwise).
    pub angle: f64,
    /// Squashed flat below 1, stretched tall above.
    pub squash: f64,
    /// Its cover.
    pub alpha: f64,
    /// How white it flashes, 0 to 1.
    pub white: f64,
}

/// A fighter's ball of radius `r` round `c` (its sprite, or a plain ball in its colour), its bottom kept where it
/// stands as it squashes, inside its ring; `k` the stage's size against the kit's.
pub(super) fn ball(pen: &mut Pen, sprites: Option<&BallSprites>, c: (f64, f64), r: f64, k: f64, look: &BallLook) {
    let (sy, sx) = (look.squash, 1.0 + (1.0 - look.squash) * 0.6);
    let c = (c.0, c.1 + r * (1.0 - sy));
    let a = look.alpha;
    let z = pen.view().z;
    match sprites.and_then(|s| s.nearest(r * z)) {
        Some(img) => pen.sprite(c, r, img, look.angle, sx, sy, a),
        None => {
            pen.ellipse(c, (r + 1.5 * k) * sx, (r + 1.5 * k) * sy, INK, a);
            pen.ellipse(c, r * sx, r * sy, look.col, a);
            let (sa, ca) = (dmath::sin(look.angle), dmath::cos(look.angle));
            let (dx, dy) = (-0.38 * r, -0.42 * r);
            pen.disc(
                (c.0 + dx * ca - dy * sa, c.1 + dx * sa + dy * ca),
                r * 0.2,
                WHITE,
                0.6 * a,
            );
        }
    }
    // the hit flash (stills #12): a light wash and a white halo outside the ring, so the instrument and the ring's
    // colour stay readable
    if look.white > 0.0 {
        pen.ellipse(c, r * sx, r * sy, WHITE, 0.3 * look.white * a);
        let halo = ring_radius(r, k) + ring_width(k) / 2.0 + 1.5 * k;
        pen.ring(
            c,
            halo + 3.0 * k * (1.0 - look.white),
            2.0 * k,
            WHITE,
            0.9 * look.white * a,
        );
    }
    pen.ring(c, ring_radius(r, k), ring_width(k), look.ring, a);
}

/// The wind-up (IA4): the mover's ring fills round from the top, then flashes as it strikes.
fn windup(pen: &mut Pen, c: (f64, f64), r: f64, k: f64, ring: V3, t: f64, w: &Windup) {
    let top = -dmath::PI / 2.0;
    if t < w.t1 {
        let u = seg(t, w.t0, w.t1);
        pen.arc(
            c,
            ring_radius(r, k),
            3.6 * k,
            top,
            top + dmath::TAU * u,
            mix(ring, WHITE, 0.35),
            0.95,
        );
    } else {
        let f = flash(t, w.t1, 0.25);
        pen.ring(
            c,
            ring_radius(r, k) + 6.0 * k * (1.0 - f),
            3.0 * k,
            mix(ring, WHITE, 0.6),
            f,
        );
    }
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
    use super::super::places::Places;
    use super::super::tests::{cracking, hand_made, hand_turn, matches};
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
            let crowd = super::super::crowd::Crowd::new(m, &geo);
            for turn in &m.turns {
                for o in turn.outs.iter().filter(|o| !o.hole) {
                    // the moment before it lands (a fall can be short when the push comes late)
                    let Some(p) = fs.pose(o.who, o.t - 1e-9) else {
                        continue;
                    };
                    let fell = fs.at(&p);
                    let c = crowd
                        .catches
                        .iter()
                        .find(|c| c.who == o.who && c.t == o.t)
                        .expect("caught");
                    let ((x, y), _) = crowd.place(c, o.t).expect("held up as it lands");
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

    /// Stills #11: a fighter is the kit's size against its square (the ball about 0.73 of a square), and the rings
    /// of two fighters on neighbouring squares (side by side, or one behind the other) never touch.
    #[test]
    fn neighbours_rings_never_touch() {
        for n in 3..=8u8 {
            let geo = Geo::new(n);
            let r = geo.ball_r();
            assert!(
                (2.0 * r / geo.cw - 16.0 / 22.0).abs() < 0.01,
                "{n}: ball {r} for a square {}",
                geo.cw
            );
            let outer = ring_radius(r, geo.k()) + ring_width(geo.k()) / 2.0;
            assert!(
                2.0 * outer < geo.ch - 0.5,
                "{n}: rings {outer} for a square {} deep",
                geo.ch
            );
            assert!(
                2.0 * outer < geo.cw - 0.5,
                "{n}: rings {outer} for a square {} wide",
                geo.cw
            );
        }
    }

    /// Stills #12: on every hit's landing (and the 0.15 s after it), the frame still shows who was hit: its ring's
    /// colour all round it and its own colour in its middle, never a blank white disc, whatever the power draws.
    #[test]
    fn a_hit_fighter_stays_who_it_is() {
        use super::super::pen::View;
        use super::super::{DiveArt, DivePicture, cam_at, picture_time};
        use crate::camera::V3;
        use std::sync::Arc;
        // the squared distance between a pixel and a colour
        let dist2 = |a: &[u8], b: V3| {
            (0..3)
                .map(|k| {
                    let d = f64::from(a[k]) - b[k];
                    d * d
                })
                .sum::<f64>()
        };
        let near = |a: &[u8], b: V3, d: f64| dist2(a, b) < d * d;
        let mut seen = 0;
        for (i, m) in matches().iter().enumerate() {
            let n = m.fighters.len();
            let own = [
                [200, 40, 40],
                [40, 150, 60],
                [40, 80, 200],
                [210, 110, 20],
                [120, 40, 190],
                [20, 140, 140],
            ];
            let colors: Vec<[u8; 3]> = (0..n).map(|f| own[f % own.len()]).collect();
            let rings = vec![
                [250, 60, 170],
                [60, 230, 90],
                [240, 160, 40],
                [150, 90, 250],
                [40, 210, 240],
                [230, 230, 60],
            ];
            let art = DiveArt {
                names: m.fighters.iter().map(|f| f.name.clone()).collect(),
                colors: colors.clone(),
                rings: rings.clone(),
                fps: 30,
                ..DiveArt::default()
            };
            let pic = DivePicture::new(Arc::new(m.clone()), art);
            let fs = &pic.fighters;
            for h in &fs.hits {
                // the frames whose picture time falls on the hit's landing
                let f0 = (h.t * 30.0).floor() as usize;
                for f in f0..f0 + 6 {
                    let t = f as f64 / 30.0;
                    let tp = picture_time(m, t);
                    if tp < h.t || tp >= h.t + 0.15 || t >= fs.shown.1 {
                        continue;
                    }
                    let Some(p) = fs.pose(h.who, tp).filter(|p| p.fall.is_none() && p.alpha > 0.99) else {
                        continue;
                    };
                    let (cx, cy, z) = cam_at(&pic.cam, t);
                    let v = View::frame(cx, cy, z);
                    let img = pic.frame(f);
                    let r = pic.geo.ball_r() * z;
                    // squashed, the ball keeps its bottom where it stands
                    let (x, y) = v.at(fs.at(&p));
                    let y = y + r * (1.0 - fs.fx(h.who, tp).1);
                    // on the screen, and not under the top bar (the camera's framing, stills #6)
                    if x < r + 4.0 || x > 356.0 - r || y < r + 160.0 || y > 636.0 - r {
                        continue;
                    }
                    let ring = rings[m.fighters[h.who].side as usize].map(f64::from);
                    let ok = |dx: f64, dy: f64, want: V3, d: f64| {
                        let (px, py) = ((x + dx).round(), (y + dy).round());
                        (0.0..360.0).contains(&px)
                            && (0.0..640.0).contains(&py)
                            && near(img.px(px as usize, py as usize), want, d)
                    };
                    let rr = ring_radius(r / z, pic.geo.k()) * z;
                    let around = (0..24)
                        .filter(|&j| {
                            let an = f64::from(j) * dmath::TAU / 24.0;
                            [-1.0, 0.0, 1.0].iter().any(|&d| {
                                let (dx, dy) = (dmath::cos(an) * (rr + d), dmath::sin(an) * (rr + d));
                                // a teammate's ring blinks red (CO2)
                                ok(dx, dy, ring, 110.0) || (h.friendly && ok(dx, dy, FRIENDLY, 110.0))
                            })
                        })
                        .count();
                    // the middle: its own colour (lit by the spot, washed a little by the flash), not a white disc
                    let pts: Vec<(f64, f64)> = (-4..=4)
                        .flat_map(|a| (-4..=4).map(move |b| (f64::from(a) / 6.0, f64::from(b) / 6.0)))
                        .filter(|(a, b)| a * a + b * b <= 0.5)
                        .collect();
                    let white = [255.0; 3];
                    let mid = |a: f64, b: f64| {
                        let (px, py) = ((x + a * r).round(), (y + b * r).round());
                        if !(0.0..360.0).contains(&px) || !(0.0..640.0).contains(&py) {
                            return false;
                        }
                        let p = img.px(px as usize, py as usize);
                        // never washed (nearly) white
                        dist2(p, white) > 70.0 * 70.0
                    };
                    let middle = pts.iter().filter(|&&(a, b)| mid(a, b)).count() * 5 / pts.len();
                    assert!(
                        around >= 4 && middle >= 1,
                        "match {i} frame {f}: fighter {} hit at {:.3}: ring shows at {around} of 24, the middle not \
                         white in {middle} fifths",
                        h.who,
                        h.t
                    );
                    seen += 1;
                }
            }
        }
        assert!(seen > 100, "{seen} hit frames looked at");
    }
}
