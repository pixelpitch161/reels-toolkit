//! The fighters on the stage (design 5.5, 6.2; the kit's `drawBall7`, `fxOf`, `pos7`): each fighter's ball in its
//! colour (its sprite when it has one) inside its side's ring, every move played back from the cue sheet: hops on the
//! steps, slides square by square, throws and swaps in an arc, a spinner's turn, and its own ways through the air
//! ([`super::cue::Jump`]), the last of them into the crowd, which has it from then on ([`super::crowd`]). The mover's ring
//! fills while it winds up and nothing else shows its aim (IA4: no target ring, no ghost, no thinking lines, no name);
//! as it strikes a pale ring runs out from its own. A struck fighter's rim goes white-hot and it squashes a little, but it
//! stays who it is: its own colour and instrument, its side's ring round it.
//!
//! Positions are in squares (fractions between them) and become world points through [`Geo`]. Every time here is
//! the picture's time (the hit stop held).

use std::sync::Arc;

use bf_core::dmath;

use super::arts::{Shape, art};
use super::camera::CamKey;
use super::cue::{Cues, Deed, Did, Keys, Plays, Sq};
use super::geo::Geo;
use super::life::{Life, Living};
use super::moves::{Body, Script};
use super::pen::mix;
use super::places::Places;
use super::powers::slide_s;
use super::sheet::Sheet;
use crate::boxlook::Ball;
use crate::camera::V3;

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
    /// A slide along squares.
    Slide(Vec<Sq>),
    /// Through the air from one square to another, `lift` squares high at the top, turning `turns` times.
    Arc { from: Sq, to: Sq, lift: f64, turns: f64 },
    /// A way of its own from place to place ([`super::cue::Jump`]).
    Free {
        from: (f64, f64),
        to: (f64, f64),
        lift: f64,
        turns: f64,
        h: (f64, f64),
    },
}

/// Where a fighter is and how it looks at one time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// The square it is over, in fractions of squares.
    pub c: f64,
    /// The square it is over, in fractions of squares.
    pub r: f64,
    /// Lifted this many floor units off the boards (below 0: under them, on the crowd's hands).
    pub lift: f64,
    /// Turned this far (radians, clockwise).
    pub angle: f64,
    /// Its size against a whole ball.
    pub scale: f64,
    /// Whether it stands on the floor (it casts a shadow).
    pub grounded: bool,
}

/// A wind-up: the mover's ring fills from `t0` to the strike at `t1`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Windup {
    who: usize,
    t0: f64,
    t1: f64,
}

/// The fighters' moves over the whole match, worked out once.
#[derive(Clone, Debug, PartialEq)]
pub struct Fighters {
    geo: Geo,
    beat: f64,
    segs: Vec<Vec<Seg>>,
    windups: Vec<Windup>,
    /// The blows that land: on whom, when.
    hits: Vec<(usize, f64)>,
    /// The movers' strikes: who, when.
    strikes: Vec<(usize, f64)>,
    /// Stopped by the LED wall: who, when.
    bonks: Vec<(usize, f64)>,
    /// A spinning mover: who, from, to.
    spins: Vec<(usize, f64, f64)>,
    /// Whose ball shrinks or grows, and its size.
    sizes: Vec<(usize, Keys)>,
    /// From when the crowd has each fighter that is knocked out.
    gone: Vec<f64>,
    /// When the fighters stand on the stage to be drawn: from landing off the line-up card until they fly back to
    /// it over the last bar (the screen draws them on the card and in flight).
    shown: (f64, f64),
    /// What they do of their own while nothing plays.
    life: Life,
    /// Their own moves: what those do to anybody's ball.
    script: Arc<Script>,
}

/// `u` eased in and out.
pub(super) fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// `u` eased out.
pub(super) fn ease_out(u: f64) -> f64 {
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

/// How long before a step's beat its hop leaves the square before it, seconds, at a `beat`.
pub(super) fn hop_s(beat: f64) -> f64 {
    (0.4 * beat).min(0.3)
}

/// How long what a strike does to whom it moves takes, seconds, at a `beat` (0 when it moves nobody).
pub(super) fn takes(what: &Did, beat: f64) -> f64 {
    match what {
        Did::Hit { path, .. } if path.len() > 1 => slide_s(path.len(), beat),
        Did::Threw { .. } | Did::Swapped(_) | Did::Rewound(_) => beat / 2.0,
        _ => 0.0,
    }
}

/// How high each of the two goes who trade places, squares: the one that does it, and the other.
const SWAP: (f64, f64) = (0.8, 0.4);

impl Fighters {
    /// The fighters' moves in `cues` on the stage `geo`, standing where `places` has them between.
    pub fn new(cues: &Cues, geo: &Geo, places: &Places) -> Fighters {
        let (beat, never) = (cues.beat(), f64::NEG_INFINITY);
        let mut segs: Vec<Vec<Seg>> = (cues.fighters.iter())
            .map(|f| {
                vec![Seg {
                    t0: never,
                    t1: never,
                    how: How::Stand(f.start),
                }]
            })
            .collect();
        let mut push = |f: usize, t0: f64, t1: f64, how: How| segs[f].push(Seg { t0, t1, how });
        // where a fighter stands as something that happens at `t` begins
        let from = |f: usize, t: f64| places.at(f, t - 1e-6).unwrap_or(cues.fighters[f].start);
        for act in &cues.acts {
            for s in &act.steps {
                push(act.who, s.t.0, s.t.1, How::Hop(from(act.who, s.t.1), s.to));
            }
            for d in &act.does {
                let t1 = d.t + takes(&d.what, beat);
                let arc = |from: Sq, to: Sq, lift: f64, turns: f64| How::Arc { from, to, lift, turns };
                match &d.what {
                    Did::Hit { who, path, .. } if path.len() > 1 => push(*who, d.t, t1, How::Slide(path.clone())),
                    Did::Threw { who, path } => {
                        let to = path.last().copied().unwrap_or_else(|| from(*who, d.t));
                        push(*who, d.t, t1, arc(from(*who, d.t), to, 2.2, 1.0));
                    }
                    Did::Swapped(b) => {
                        let (mine, its) = (from(act.who, d.t), from(*b, d.t));
                        push(act.who, d.t, t1, arc(mine, its, SWAP.0, 0.0));
                        push(*b, d.t, t1, arc(its, mine, SWAP.1, 0.0));
                    }
                    Did::Rewound(back) => {
                        for &(f, was, to) in back {
                            push(f, d.t, t1, arc(was, to, 0.0, 0.0));
                        }
                    }
                    _ => {}
                }
            }
        }
        for j in &cues.extras.jumps {
            let how = How::Free {
                from: j.from,
                to: j.to,
                lift: j.lift,
                turns: j.turns,
                h: j.h,
            };
            push(j.who, j.t.0, j.t.1, how);
        }
        for list in &mut segs {
            list.sort_by(|a, b| a.t0.total_cmp(&b.t0));
            // (whatever comes next finds it there)
            for i in 1..list.len() {
                list[i - 1].t1 = list[i - 1].t1.min(list[i].t0);
            }
        }
        let gone = |f: usize| {
            cues.extras
                .carries
                .iter()
                .find(|c| c.who == f)
                .and_then(|c| c.way.first())
        };
        let mut fs = Fighters {
            geo: *geo,
            beat,
            segs,
            windups: Vec::new(),
            hits: Vec::new(),
            strikes: Vec::new(),
            bonks: Vec::new(),
            spins: Vec::new(),
            sizes: cues.extras.sizes.clone(),
            gone: (0..cues.fighters.len())
                .map(|f| gone(f).map_or(f64::INFINITY, |w| w.0))
                .collect(),
            shown: (f64::NEG_INFINITY, f64::INFINITY),
            life: Life::default(),
            script: Arc::default(),
        };
        fs.looks(cues);
        fs.live(cues, places);
        fs
    }

    /// The wind-ups, the strikes, the hits and a spinner's turn.
    fn looks(&mut self, cues: &Cues) {
        for act in cues.acts.iter().filter(|a| a.plays != Plays::Nothing) {
            let mover = act.who;
            // (a move with drawings of its own strikes on the big beat, whatever it does before)
            let strikes = act.does.iter().map(|d| d.struck).filter(|_| !act.own);
            let mut strikes: Vec<f64> = strikes.collect();
            let first = strikes.iter().copied().fold(act.t_one, f64::min);
            self.windups.push(Windup {
                who: mover,
                t0: act.t_start,
                t1: first,
            });
            strikes.push(first);
            strikes.sort_by(f64::total_cmp);
            strikes.dedup();
            self.strikes.extend(strikes.into_iter().map(|t| (mover, t)));
            for d in &act.does {
                match &d.what {
                    Did::Hit { who, wall, .. } => {
                        self.hits.push((*who, d.t));
                        if *wall {
                            self.bonks.push((*who, d.t + takes(&d.what, self.beat)));
                        }
                    }
                    Did::Threw { who, .. } | Did::Swapped(who) => self.hits.push((*who, d.t)),
                    Did::Rewound(back) => self.hits.extend(back.iter().map(|b| (b.0, d.t))),
                    _ => {}
                }
            }
            let shape = art(&cues.fighters[mover].name).map(|a| a.shape);
            if shape == Some(Shape::Spin) && act.plays == Plays::Ability && !act.own {
                let half = self.beat / 2.0;
                self.spins.push((mover, act.t_one - half, act.t_one + half));
            }
        }
        self.hits.extend(&cues.extras.hurts);
    }

    /// Their own moves `script` in this fight.
    pub fn moved_by(&mut self, script: Arc<Script>) {
        self.script = script;
    }

    /// From when the crowd has fighter `f`, if it is ever knocked out.
    pub(super) fn gone(&self, f: usize) -> f64 {
        self.gone.get(f).copied().unwrap_or(f64::NEG_INFINITY)
    }

    /// What the moves do to fighter `f`'s ball at `t`.
    pub(super) fn body(&self, f: usize, t: f64) -> Body {
        self.script.body(&self.geo, self, f, t)
    }

    /// The middle of fighter `f`'s ball at `t` and its radius, until the crowd has it: as it is drawn, or `bare`, where the
    /// rules have it.
    pub(super) fn ball_now(&self, f: usize, t: f64, bare: bool) -> Option<((f64, f64, f64), f64)> {
        let p = if bare { self.bare(f, t) } else { self.pose(f, t) }?;
        let (x, y) = self.at(&p);
        Some(((x, y, Fighters::height(&p)), Geo::BALL_R * p.scale))
    }

    /// Gives the fighters their life between the strikes ([`Life`]): still round every strike and move, a hop for the side
    /// that put someone out, and the winners' dance.
    fn live(&mut self, cues: &Cues, places: &Places) {
        let shown = (cues.clock.bar, (f64::from(cues.clock.bars) - 1.0) * cues.clock.bar);
        let mut busy: Vec<Vec<(f64, f64)>> = (self.segs.iter())
            .map(|l| l.iter().filter(|s| s.t1 > s.t0).map(|s| (s.t0, s.t1)).collect())
            .collect();
        // each turn's strikes, until everything they do is done
        let done = |d: &Deed| d.t + takes(&d.what, self.beat);
        let still: Vec<(f64, f64)> = (cues.acts.iter())
            .filter(|a| a.plays != Plays::Nothing)
            .map(|a| {
                let from = a.does.iter().map(|d| d.struck).fold(a.t_one, f64::min);
                (from, a.does.iter().map(done).fold(a.t_one, f64::max))
            })
            .collect();
        for w in &self.windups {
            busy[w.who].push((w.t0, w.t1 + 0.1));
        }
        for &(who, a, b) in &self.spins {
            busy[who].push((a, b));
        }
        // the dance starts once the last one out is in the crowd's hands and every winner stands
        let over = cues.ko().map(|o| o.lands);
        let winners: Vec<(usize, (f64, f64))> = (cues.winner.into_iter())
            .flat_map(|side| places.on_stage(f64::INFINITY).into_iter().map(move |on| (side, on)))
            .filter(|&(side, (f, _))| cues.fighters[f].side == side)
            .map(|(_, (f, s))| (f, self.geo.ball_at(f64::from(s.c), f64::from(s.r))))
            .collect();
        let from = over.map(|k| {
            let ends = winners.iter().flat_map(|w| &busy[w.0]);
            let still = ends.filter(|s| s.0 <= k).map(|s| s.1).fold(k, f64::max);
            still.min(k + 2.0 * self.beat)
        });
        self.life = Life::new(self.beat, shown, still, busy);
        for o in &cues.outs {
            let Some(side) = o.by.map(|by| cues.fighters[by].side) else {
                continue;
            };
            if cues.fighters[o.who].side == side || over.is_some_and(|k| o.lands > k - 2.0 * self.beat) {
                continue;
            }
            for f in (0..cues.fighters.len()).filter(|&f| cues.fighters[f].side == side) {
                self.life.cheer(f, o.lands);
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

    /// What fighter `f`'s life adds to its ball at `t`, in pose `p`: nothing on its way into the crowd.
    fn living(&self, f: usize, t: f64, p: &Pose) -> Living {
        if p.lift < 0.0 {
            Living::default()
        } else {
            self.life.at(f, t)
        }
    }

    /// Fighter `f`'s ball at `t` as [`Fighters::ball3`], lifted as it is drawn.
    pub(super) fn drawn3(&self, f: usize, t: f64) -> Option<((f64, f64, f64), f64)> {
        let p = self.pose(f, t).filter(|_| !self.body(f, t).hidden)?;
        let ((x, y, h), r) = self.ball3(f, t)?;
        Some(((x, y, h + self.living(f, t, &p).lift), r))
    }

    /// Fighter `f`'s pose at `t`, or `None` when the crowd has it (or there is no such fighter).
    pub fn pose(&self, f: usize, t: f64) -> Option<Pose> {
        let (p, b) = (self.bare(f, t)?, self.body(f, t));
        Some(if b == Body::SAME { p } else { self.worn(p, &b) })
    }

    /// Pose `p` with `b` done to it.
    fn worn(&self, p: Pose, b: &Body) -> Pose {
        Pose {
            c: p.c + b.by.0 / self.geo.cw,
            r: p.r + b.by.1 / self.geo.ch,
            lift: p.lift + b.by.2,
            angle: p.angle + b.roll * dmath::PI / 180.0,
            scale: p.scale * b.scale,
            grounded: p.grounded && b.by.2 == 0.0,
        }
    }

    /// Fighter `f`'s pose at `t` as the rules have it, whatever its or somebody's move does to its ball.
    fn bare(&self, f: usize, t: f64) -> Option<Pose> {
        let list = self.segs.get(f).filter(|_| t < self.gone[f])?;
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
            grounded: true,
        };
        let mut pose = match &s.how {
            How::Stand(q) => stand(sq_f(*q)),
            How::Hop(a, b) => {
                let (a, b, e) = (sq_f(*a), sq_f(*b), ease(u));
                Pose {
                    // (it stands on the boards again once it is there)
                    lift: if u < 1.0 {
                        9.0 * self.geo.k() * dmath::sin(u * dmath::PI)
                    } else {
                        0.0
                    },
                    ..stand((lerp(a.0, b.0, e), lerp(a.1, b.1, e)))
                }
            }
            How::Slide(path) => {
                let n = path.len() - 1;
                let f = ease_out(u) * n as f64;
                let j = (f.floor() as usize).min(n - 1);
                let (a, b, w) = (sq_f(path[j]), sq_f(path[j + 1]), f - j as f64);
                stand((lerp(a.0, b.0, w), lerp(a.1, b.1, w)))
            }
            How::Arc { from, to, lift, turns } => {
                let (a, b, e) = (sq_f(*from), sq_f(*to), ease(u));
                Pose {
                    lift: if u < 1.0 {
                        lift * ch * dmath::sin(u * dmath::PI)
                    } else {
                        0.0
                    },
                    angle: turns * dmath::TAU * u,
                    grounded: *lift == 0.0,
                    ..stand((lerp(a.0, b.0, e), lerp(a.1, b.1, e)))
                }
            }
            How::Free {
                from,
                to,
                lift,
                turns,
                h,
            } => {
                let e = lerp(u, ease(u), 0.3);
                Pose {
                    lift: lift * ch * 4.0 * u * (1.0 - u) + lerp(h.0, h.1, u),
                    angle: turns * dmath::TAU * u,
                    grounded: u >= 1.0,
                    ..stand((lerp(from.0, to.0, e), lerp(from.1, to.1, e)))
                }
            }
        };
        for &(who, a, b) in &self.spins {
            if who == f && t >= a && t < b {
                pose.angle += dmath::TAU * ease(seg(t, a, b));
            }
        }
        for (_, k) in self.sizes.iter().filter(|z| z.0 == f) {
            pose.scale *= k.at(t);
        }
        Some(pose)
    }

    /// Where fighter `f`'s ball's middle is at `t` if it is in the air on its way into the crowd.
    pub(super) fn flying(&self, f: usize, t: f64) -> Option<(f64, f64, f64)> {
        let last = self.segs.get(f)?.last().filter(|s| t >= s.t0 && s.t1 >= self.gone[f])?;
        debug_assert!(matches!(last.how, How::Free { .. }));
        Some(self.ball3(f, t)?.0)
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

    /// The floor point fighter `f`'s ball is over at `t` and its radius, until the crowd has it.
    pub fn ball(&self, f: usize, t: f64) -> Option<((f64, f64), f64)> {
        let p = self.pose(f, t)?;
        Some((self.at(&p), Geo::BALL_R * p.scale))
    }

    /// Fighter `f`'s ball at `t`: its middle (floor point and height) and its radius, until the crowd has it.
    pub fn ball3(&self, f: usize, t: f64) -> Option<((f64, f64, f64), f64)> {
        let p = self.pose(f, t)?;
        let (x, y) = self.at(&p);
        Some(((x, y, Fighters::height(&p)), Geo::BALL_R * p.scale))
    }

    /// How a fighter's ball is pressed at `t`: white flash, and squash (below 1 flat, above 1 tall).
    fn fx(&self, f: usize, t: f64) -> (f64, f64) {
        let (mut white, mut sq) = (0.0f64, 1.0);
        for &(_, h) in self.hits.iter().filter(|h| h.0 == f) {
            white = white.max(flash(t, h, 0.24));
            sq *= 1.0 - SQUASH * flash(t, h, 0.3);
        }
        for &(_, s) in self.strikes.iter().filter(|s| s.0 == f) {
            sq *= 1.0 + 0.08 * flash(t, s, 0.3);
        }
        for &(_, b) in self.bonks.iter().filter(|b| b.0 == f) {
            sq *= 1.0 - SQUASH * flash(t, b, 0.3);
        }
        (white, sq.clamp(1.0 - SQUASH, 1.0 + SQUASH))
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
            .any(|h| h.0 == f && t >= h.1 && now >= h.1 && now < h.1 + CORE)
    }

    /// Every blow that lands on a fighter: who, and when.
    #[cfg(test)]
    pub(super) fn hit_times(&self) -> &[(usize, f64)] {
        &self.hits
    }

    /// Every mover's strike: who, when.
    #[cfg(test)]
    pub(super) fn strike_times(&self) -> Vec<(usize, f64)> {
        self.windups.iter().map(|w| (w.who, w.t1)).collect()
    }

    /// How hot fighter `f`'s rim burns at `t`, 0 to 1: white as it is struck and as it strikes, warming through its
    /// wind-up. Only the rim: the ball in it keeps its colour and its instrument.
    pub(super) fn heat(&self, f: usize, t: f64) -> f64 {
        let wound = self.windup(f, t).map_or(0.0, |(u, flash)| (0.5 * u * u).max(flash));
        self.fx(f, t).0.max(wound)
    }

    /// How much of its colour fighter `f`'s glass holds against the white of the blow it takes at `t`, 0 to 1: all of it
    /// as it is struck or slides into the wall, none again half a second later.
    pub(super) fn hold(&self, f: usize, t: f64) -> f64 {
        (self.hits.iter().chain(&self.bonks))
            .filter(|h| h.0 == f && t >= h.1)
            .map(|h| 1.0 - seg(t, h.1 + 0.25, h.1 + 0.5))
            .fold(0.0, f64::max)
    }

    /// Every fighter on the stage at `t` as the look kit draws it: who, and its ball. The mover glows a little as it
    /// winds up; a fighter just struck squashes, and flashes for [`CORE`] seconds of the video's own time `now`. The
    /// white of both is round the ball ([`Fighters::heat`]).
    pub fn balls(&self, t: f64, now: f64) -> Vec<(usize, Ball)> {
        let mut out = Vec::new();
        for f in (0..self.segs.len()).filter(|_| self.on_stage(t)) {
            let Some(p) = self.bare(f, t) else { continue };
            let body = self.body(f, t);
            let p = self.worn(p, &body);
            let (x, y) = self.at(&p);
            let life = self.living(f, t, &p);
            let mut ball = Ball::new(f, (x, y, Fighters::height(&p) + life.lift));
            let (white, squash) = self.fx(f, t);
            let squash = squash * (1.0 - life.press);
            ball.scale = p.scale;
            ball.roll = (p.angle.rem_euclid(dmath::TAU) * 180.0 / dmath::PI / ROLL_STEP).round() * ROLL_STEP;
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
            ball.contact = p.lift >= 0.0;
            if body != Body::SAME {
                ball.yaw_by = (body.turn / ROLL_STEP).round() * ROLL_STEP;
                let (sx, sy) = ball.squash.unwrap_or((1.0, 1.0));
                ball.squash = Some((sx * body.squash.0, sy * body.squash.1));
                let tint = ball.tint.unwrap_or([1.0; 3]);
                ball.tint = Some(std::array::from_fn(|c| tint[c] * body.tint[c]));
                ball.glow = ball.glow.max(body.glow);
                ball.visible = !body.hidden;
                ball.empty = body.empty;
            }
            out.push((f, ball));
        }
        out
    }

    /// The rings under the fighters on the stage's `sheet` at `t`, each glowing in its side's colour (`rings`, by
    /// fighter) over a dark mark; the mover's fills up round to full brightness as it winds up, inside a thin white edge.
    pub fn draw_rings(&self, sheet: &mut Sheet, t: f64, rings: &[V3]) {
        let all: Vec<_> = (0..self.segs.len())
            .filter(|_| self.on_stage(t))
            .filter_map(|f| {
                let p = self.pose(f, t).filter(|p| p.lift >= 0.0)?;
                let col = rings.get(f).copied().unwrap_or([200.0; 3]);
                // a fighter in the air leaves its ring on the floor, fainter
                let on = 1.0 - 0.5 * seg(p.lift + self.living(f, t, &p).lift, 0.0, Geo::SQ);
                let on = on * self.body(f, t).ring;
                (on > 0.0).then(|| (self.at(&p), col, on, self.windup(f, t)))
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
        // (as one strikes the next one sets off: whoever winds up has the spot)
        let mut on = self.windups.iter().rev().filter(|w| t >= w.t0 && t < w.t1 + 0.25);
        let f = on.next()?.who;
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

#[cfg(test)]
mod tests {
    use bf_dive::stage::StageMap;

    use super::super::fixtures::few;
    use super::super::picture_time;
    use super::*;

    /// Two fighters on squares side by side, the mover's ring with its white edge among them: on the stage's sheet the
    /// line between the squares takes no more of their light than the faint glow they throw.
    #[test]
    fn neighbours_rings_never_touch() {
        assert!(RING.1.max(EDGE.1) * Geo::BALL_R <= Geo::SQ / 2.0);
        let geo = Geo::of(&StageMap::square(5));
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

    /// A hit ball's flash: at most two frames to the core, then its tint and squash stay small.
    #[test]
    fn a_hits_flash_is_short_and_its_squash_small() {
        let mut seen = 0;
        for s in few() {
            let fs = &s.fighters;
            for &(who, hit) in &fs.hits {
                // (a hit shortly after another has its own core)
                let alone = fs.hits.iter().filter(|o| o.0 == who && (o.1 - hit).abs() < 0.5).count() == 1;
                let mut core = 0;
                for f in 0..12 {
                    let now = ((hit * 30.0).ceil() + f64::from(f)) / 30.0;
                    let t = picture_time(&s.cues, now);
                    let Some((_, ball)) = fs.balls(t, now).into_iter().find(|b| b.0 == who) else {
                        continue;
                    };
                    core += u32::from(ball.tint.is_some_and(|t| t[0] > TINT) && alone);
                    let (sx, sy) = ball.squash.unwrap_or((1.0, 1.0));
                    let small = 0.88 - 1e-9..=1.12 + 1e-9;
                    assert!(
                        small.contains(&sx) && small.contains(&sy),
                        "{who} at {now:.2}: {sx:.2}, {sy:.2}"
                    );
                    seen += 1;
                }
                assert!(core <= 2, "{core} frames of core flash");
            }
        }
        assert!(seen > 1000, "{seen} balls looked at");
    }
}
