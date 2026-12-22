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

use super::camera::{CATCH_AT, catch_spot, out_dir, went};
use super::geo::Geo;
use super::pen::mix;
use super::places::Places;
use super::powers::{sets_off, struck_at};
use super::sheet::Sheet;
use crate::boxlook::Ball;
use crate::camera::V3;

/// The red of friendly fire (CO2).
pub const FRIENDLY: V3 = [255.0, 58.0, 48.0];

/// How far a dive off a side swings out past the edge as it falls into the crowd, floor units.
const SWING: f64 = 23.0;
/// How high a dive arcs over the straight way down, floor units.
const DIVE_ARC: f64 = 46.0;

/// How long a fall into the crowd or a hole takes at least, in beats, before it lands.
const FALL_BEATS: f64 = 0.25;

/// How far a dive goes out over the edge before it falls, in squares.
const REACH: f64 = 0.9;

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
    /// Off the stage from square `from`: out along `dir` until `edge` ([`REACH`] over the edge, or into
    /// the hole next to it), then the fall until `t1`, when it lands: over an edge, in the hands at `to` (the floor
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
    /// The floor point where the hands catch it ([`catch_spot`]).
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
                let reach = if *hole { 1.0 } else { REACH };
                if t < *edge {
                    let off = reach * ease_out(seg(t, s.t0, *edge));
                    stand((a.0 + dir.0 * off, a.1 + dir.1 * off))
                } else {
                    let v = seg(t, *edge, s.t1);
                    let at = (a.0 + dir.0 * reach, a.1 + dir.1 * reach);
                    if *hole {
                        Pose {
                            lift: -110.0 * v * v,
                            scale: 1.0 - 0.45 * v,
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

    /// Fighter `f`'s pose at `t` when it stands on the stage to be drawn, for a walk over all of them: `None` past the
    /// last one.
    pub(super) fn pose_if(&self, f: usize, t: f64) -> Option<Option<Pose>> {
        self.segs.get(f)?;
        Some(self.pose(f, t).filter(|_| self.on_stage(t)))
    }

    /// Whether fighter `f` is diving over an edge at `t`: from setting off for the edge until early in its fall, its
    /// swing out done (the camera keeps it whole on the screen until then).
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

    /// The floor point a pose's ball is over. A fall swings out the way it went before it comes in to the hands.
    pub fn at(&self, p: &Pose) -> (f64, f64) {
        let (x, y) = self.geo.ball_at(p.c, p.r);
        match p.fall {
            Some(Fall { v, dir, to }) => (
                x + (to.0 - x) * v * v + dir.0 * SWING * dmath::sin(v * dmath::PI),
                y + (to.1 - y) * v * v,
            ),
            None => (x, y),
        }
    }

    /// How high a pose's ball's middle is over the boards: standing, its radius; a fall arcs over the edge and down to
    /// the hands that catch it ([`CATCH_AT`]).
    fn height(p: &Pose) -> f64 {
        let up = Geo::BALL_R * p.scale + p.lift;
        match p.fall {
            Some(Fall { v, .. }) => {
                let hands = Geo::FIELD_H + CATCH_AT.1;
                up + (hands - up) * v * v + DIVE_ARC * dmath::sin(v * dmath::PI)
            }
            None => up,
        }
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

    /// Every fighter on the stage at `t` as the look kit draws it: who, and its ball. The mover glows a little as it
    /// winds up; a fighter just pushed squashes, and flashes for [`CORE`] seconds of the video's own time `now`. The
    /// white of both is round the ball ([`Fighters::heat`]).
    pub fn balls(&self, t: f64, now: f64) -> Vec<(usize, Ball)> {
        let mut out = Vec::new();
        for f in (0..self.segs.len()).filter(|_| self.on_stage(t)) {
            let Some(p) = self.pose(f, t) else { continue };
            let (x, y) = self.at(&p);
            let mut ball = Ball::new(f, (x, y, Fighters::height(&p)));
            let (white, squash, _) = self.fx(f, t);
            ball.scale = p.scale;
            // a dive tips the way it goes
            let lean = p.fall.map_or(0.0, |f| f.dir.0 * 0.4 * f.v);
            ball.roll = ((p.angle + lean).rem_euclid(dmath::TAU) * 180.0 / dmath::PI / ROLL_STEP).round() * ROLL_STEP;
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
                let on = 1.0 - 0.5 * seg(p.lift, 0.0, Geo::SQ);
                Some((self.at(&p), col, on, self.windup(f, t)))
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
/// The steps a ball's turn is drawn in, degrees: each is a picture the kit keeps.
const ROLL_STEP: f64 = 6.0;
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
