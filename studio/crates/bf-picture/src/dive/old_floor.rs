//! The floor's marks (design 5.5, 5.8, 6.2; the kit's `floor9`, `wall9`, `marks11`, `skid13`, `wallHit7`): cracks
//! spreading and shaking before they give way, holes, walls (pad bumpers, strings, keys, fog) standing their two
//! turns, wet squares, sticky charges, braces, rooted ice, drop marks, the mark each special leaves until the end of
//! the video (XV2, the picture only), a skid mark on the edge where someone went over (PO2), and the LED wall
//! flashing where someone is pushed into it (JB1).
//!
//! What stands when comes from the record: the floor each turn ends with, and the events that made each mark.
//! Over the last bar every mark fades away (Ruling 43), so the stage behind the returning line-up card is frame 0's
//! clean stage again and the video loops. Every time here is the picture's time.

use std::collections::BTreeMap;

use bf_core::dmath;
use bf_stagedive::lineup::Kind;
use bf_stagedive::power::What;
use bf_stagedive::record::{Floor, Match, Turn, TurnPlay};
use bf_stagedive::stage::{Dir, Sq};
use bf_stagedive::time::TurnTimes;
use bf_stagedive::world::MoveEnd;

use super::camera::out_dir;
use super::fighters::{Fighters, RING, flash, seg};
use super::fx::{DUST, Fx, MID, along, behind, polar, up};
use super::geo::Geo;
use super::pen::{INK, Pen, hex, mix};
use super::places::Places;
use super::powers::slide_s;
use super::sheet::{RIM, Sheet};
use crate::bold::px::rnd;
use crate::boxlook::Solid;
use crate::camera::V3;

const WHITE: V3 = [255.0, 255.0, 255.0];

/// What a wall is made of, by who put it up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WallKind {
    /// The Bass Sax's pad bumpers, and any wall of no other kind.
    Pads,
    /// The Harp's strings.
    Strings,
    /// The Piano's keys.
    Keys,
    /// The Contrabass Clarinet's FOG BANK.
    Fog,
}

/// A mark on square `sq` from `t0` until `t1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    /// The square.
    pub sq: Sq,
    /// When it comes.
    pub t0: f64,
    /// When it goes (infinite: it stays).
    pub t1: f64,
}

/// A sticky charge on a fighter.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sticky {
    on: usize,
    owner: usize,
    dir: Dir,
    t0: f64,
    t1: f64,
}

/// Every mark on the floor over the whole match, worked out once.
#[derive(Clone, Debug, PartialEq)]
pub struct FloorMarks {
    geo: Geo,
    beat: f64,
    /// Fallen-in squares.
    pub holes: Vec<Span>,
    cracks: Vec<Span>,
    wet: Vec<Span>,
    walls: Vec<(Span, WallKind)>,
    stickies: Vec<Sticky>,
    /// Braced fighters: who, from, to.
    braces: Vec<(usize, f64, f64)>,
    /// Blows a guard took: on whom, when, the way over the floor they came from.
    blows: Vec<(usize, f64, f64)>,
    /// Rooted fighters: who, from, to.
    roots: Vec<(usize, f64, f64)>,
    /// Squares marked for a drop, and by whom.
    drops: Vec<(Span, usize)>,
    /// The specials' marks: where, from when, whose.
    marks: Vec<(Sq, f64, usize)>,
    /// The skid marks: the square gone over, the way, from when, whose.
    skids: Vec<(Sq, Dir, f64, usize)>,
    /// Pushed into the LED wall: the column, when.
    bumps: Vec<(f64, f64)>,
    /// The scrapes a push leaves in the boards: the squares slid over, from when, how long the slide took.
    scrapes: Vec<(Vec<Sq>, f64, f64)>,
    /// Slid into a wall: the wall's square, what it is, the way, when.
    knocks: Vec<(Sq, WallKind, Option<Dir>, f64)>,
    /// When the last bar starts: the marks fade from then, and the fighters have left the stage.
    last: f64,
    /// When the marks fade for the winners' close-up, and how long that takes.
    swept: Option<(f64, f64)>,
}

/// How long the shards of a fighter's ice lie about, seconds.
const SHARDS: f64 = 0.75;

/// How long a guard's dome takes to go once the guard is over, seconds.
const DOME_GOES: f64 = 0.45;

/// How long before it lands a square that gives way starts to open, in beats.
const OPEN_BEATS: f64 = 0.5;

/// What a special's mark keeps of its strength as each newer mark lands.
const KEPT: f64 = 0.6;

/// The least a special's mark fades to: it stays until the last bar (XV2).
const FADED: f64 = 0.25;

/// How long the marks take to fade over the last bar, in beats.
const CLEAN_BEATS: f64 = 1.0;

/// How long after the K.O. they start to fade for the winners' close-up, and how long that takes, seconds.
const SWEPT: (f64, f64) = (0.7, 1.8);

impl FloorMarks {
    /// The floor's marks in the recorded match `m` on the stage `geo`.
    pub fn new(m: &Match, geo: &Geo) -> FloorMarks {
        let beat = m.clock.beat();
        let open = OPEN_BEATS * beat;
        let (places, fighters) = (Places::new(m), Fighters::new(m, geo));
        // (under one that is pushed onto it that turn: not before the push has brought it there)
        let fell = |turn: &Turn, s: Sq| {
            let at = turn.falls.iter().find(|f| f.1 == s)?.0;
            let ins = turn.outs.iter().filter(|o| o.hole && o.over == s);
            let comes = ins.filter_map(|o| fighters.over_hole(o.who, o.t));
            Some(comes.fold(at - open, f64::max))
        };
        let made = |turn: &Turn, s: Sq, f: fn(&What) -> Option<&Vec<Sq>>| {
            turn.events
                .iter()
                .find(|e| f(&e.what).is_some_and(|l| l.contains(&s)))
                .map(|e| e.t)
        };
        let holes = spans(m, |f| &f.holes, |t, s| fell(t, s), |_, _| None);
        let cracks = spans(
            m,
            |f| &f.cracks,
            |t, s| {
                made(t, s, |w| match w {
                    What::Cracked(l) => Some(l),
                    _ => None,
                })
            },
            |t, s| fell(t, s),
        );
        let wet = spans(
            m,
            |f| &f.wet,
            |t, s| {
                made(t, s, |w| match w {
                    What::Wet(l) => Some(l),
                    _ => None,
                })
            },
            |_, _| None,
        );
        let walls = spans(
            m,
            |f| &f.walls,
            |t, s| {
                made(t, s, |w| match w {
                    What::WallUp(l) => Some(l),
                    _ => None,
                })
            },
            |_, _| None,
        )
        .into_iter()
        .map(|span| (span, wall_kind(m, span)))
        .collect();
        let mut marks = FloorMarks {
            geo: *geo,
            beat,
            holes,
            cracks,
            wet,
            walls,
            stickies: Vec::new(),
            braces: Vec::new(),
            blows: Vec::new(),
            roots: Vec::new(),
            drops: Vec::new(),
            marks: Vec::new(),
            skids: Vec::new(),
            bumps: Vec::new(),
            scrapes: Vec::new(),
            knocks: Vec::new(),
            last: (f64::from(m.clock.bars) - 1.0) * m.clock.bar,
            swept: None,
        };
        let ko = fighters
            .ko_shown(m)
            .filter(|k| m.winner.is_some() && k + SWEPT.0 + SWEPT.1 < marks.last);
        marks.swept = ko.map(|k| (k + SWEPT.0, SWEPT.1));
        for (i, turn) in m.turns.iter().enumerate() {
            marks.turn(m, (&places, &fighters), i, turn);
        }
        marks
    }

    fn turn(&mut self, m: &Match, (places, fighters): (&Places, &Fighters), i: usize, turn: &Turn) {
        let later = &m.turns[i + 1..];
        let side_of = |f: usize| m.fighters.get(f).map_or(0, |x| x.side);
        // when a fighter leaves the stage after `t`, or the round ends
        let gone = |f: usize, t: f64| {
            later
                .iter()
                .chain(std::iter::once(turn))
                .flat_map(|x| {
                    let reset = matches!(x.play, TurnPlay::RoundCard { .. }).then_some(x.t_end);
                    let outs = x.outs.iter().filter(move |o| o.who == f);
                    outs.map(|o| fighters.lands(o.who, o.t)).chain(reset)
                })
                .filter(|&x| x > t)
                .fold(f64::INFINITY, f64::min)
        };
        for e in &turn.events {
            if let What::Moved(mv) = &e.what
                && matches!(mv.end, MoveEnd::Held | MoveEnd::Decoyed | MoveEnd::Bounced)
                && let Some(from) = turn.mover.and_then(|f| places.at(f, e.t_strike - 1e-6))
                && let Some(at) = mv.path.first()
            {
                let way = dmath::atan2(f64::from(from.r - at.r), f64::from(from.c - at.c));
                self.blows.push((mv.who, e.t_strike, way));
            }
            match &e.what {
                What::Stuck { on, dir } => {
                    let Some(owner) = turn.mover else { continue };
                    let popped = later
                        .iter()
                        .flat_map(|x| &x.pops)
                        .find(|p| matches!(&p.what, What::Moved(mv) if mv.who == *on))
                        .map_or(f64::INFINITY, |p| p.t_strike);
                    let mut t1 = popped.min(gone(*on, e.t));
                    if m.kind == Kind::FreeForAll {
                        // a sticky whose owner is out never pops: it is not drawn
                        t1 = t1.min(gone(owner, e.t));
                    }
                    self.stickies.push(Sticky {
                        on: *on,
                        owner,
                        dir: *dir,
                        t0: e.t,
                        t1,
                    });
                }
                What::Guarded(who) => {
                    for &f in who {
                        // until its side moves again, or a bounce is used up
                        let next = later
                            .iter()
                            .find(|x| x.side == side_of(f) && x.mover.is_some())
                            .map_or(f64::INFINITY, |x| x.t_start);
                        let bounced = later
                            .iter()
                            .chain(std::iter::once(turn))
                            .flat_map(|x| &x.events)
                            .filter(|x| x.t > e.t)
                            .find(|x| matches!(&x.what, What::Moved(mv) if mv.who == f && mv.end == MoveEnd::Bounced))
                            .map_or(f64::INFINITY, |x| x.t);
                        self.braces.push((f, e.t, next.min(bounced).min(gone(f, e.t))));
                    }
                }
                What::Rooted(who) => {
                    for &f in who {
                        let next = later
                            .iter()
                            .find(|x| x.side == side_of(f) && x.mover.is_some())
                            .map_or(f64::INFINITY, |x| x.t_end);
                        self.roots.push((f, e.t, next.min(gone(f, e.t))));
                    }
                }
                What::Marked(sqs) => {
                    let last = turn.events.iter().map(|x| x.t).fold(turn.t_one, f64::max);
                    for &sq in sqs {
                        let span = Span {
                            sq,
                            t0: e.t,
                            t1: last + 0.2,
                        };
                        self.drops.push((span, turn.mover.unwrap_or(0)));
                    }
                }
                What::Moved(mv) if turn.mover != Some(mv.who) => {
                    let (t0, slide) = (fighters.sets_off(turn, e), slide_s(mv.path.len(), self.beat));
                    if mv.end == MoveEnd::Wall
                        && let Some(last) = mv.path.last()
                    {
                        self.bumps.push((f64::from(last.c), t0 + slide));
                    }
                    // stopped by a wall in its way
                    if let ([.., a, b], MoveEnd::Stopped) = (mv.path.as_slice(), mv.end)
                        && let Some(d) = Dir::of(*a, *b)
                        && let Some(&(_, kind)) =
                            (self.walls.iter()).find(|(s, _)| s.sq == *b + d && s.t0 < t0 && s.t1 > t0)
                    {
                        self.knocks.push((*b + d, kind, Some(d), t0 + slide));
                    }
                    if mv.path.len() > 1 {
                        self.scrapes.push((mv.path.clone(), t0, slide));
                    }
                }
                _ => {}
            }
        }
        if let (TurnPlay::Special { .. }, Some(mover), Some(sq)) = (&turn.play, turn.mover, special_spot(turn)) {
            self.marks.push((sq, turn.t_one, mover));
        }
        for o in turn.outs.iter().filter(|o| !o.hole) {
            let d = out_dir(m, &self.geo, places, turn, o);
            // the edge breaks as it goes over it
            let gone = |t: f64| {
                let ball = fighters.ball(o.who, t);
                ball.is_none_or(|((x, y), _)| x < self.geo.x0 || x > self.geo.x1() || y > self.geo.front())
            };
            let lands = fighters.lands(o.who, o.t);
            let from = o.t - self.beat;
            let over = (0..96)
                .map(|i| from + (lands - from) * f64::from(i) / 96.0)
                .find(|&t| gone(t));
            self.skids.push((o.over, d, over.unwrap_or(lands), o.who));
        }
    }

    /// The walls standing (or rising or sinking) at `t` between the fighters, as solid blocks.
    pub fn walls(&self, t: f64) -> Vec<Solid> {
        self.walls
            .iter()
            .filter(|(s, _)| t >= s.t0 - RISE && t < s.t1 + 0.4)
            .flat_map(|&(s, kind)| {
                let up =
                    ease_out(seg(t, s.t0 - RISE, s.t0)) * (1.0 - ease_in(seg(t, s.t1, s.t1 + 0.35))) * self.kept(t);
                if up > 0.02 {
                    wall(self.wall_at(s.sq), kind, WALL_H * up)
                } else {
                    Vec::new()
                }
            })
            .collect()
    }

    /// The floor point a wall on square `sq` stands at: in front of the square's middle, so it hides nothing of the ring of
    /// whoever stands behind it.
    fn wall_at(&self, sq: Sq) -> (f64, f64) {
        let (x, y) = self.mid(sq);
        (x, y + 14.0)
    }

    /// How much of the marks is left at `t`: all of it until the last bar, then fading to none over its first beat; or
    /// until the K.O., gone as the camera closes in on the winners.
    fn kept(&self, t: f64) -> f64 {
        let swept = self.swept.map_or(0.0, |(from, long)| seg(t, from, from + long));
        self.there(t) * (1.0 - swept)
    }

    /// How much of the holes is left at `t`, which stay open round the winners too: all until the last bar, then fading to
    /// none over its first beat.
    fn there(&self, t: f64) -> f64 {
        1.0 - seg(t, self.last, self.last + CLEAN_BEATS * self.beat)
    }

    /// How strong special mark `i` is at `t`, 1 at most: it keeps [`KEPT`] of its strength as each newer mark
    /// lands, never under [`FADED`].
    fn mark_strength(&self, i: usize, t: f64) -> f64 {
        let newer = self.marks.iter().skip(i + 1).filter(|m| t >= m.1);
        let kept = newer.fold(1.0, |k, m| k * (1.0 - (1.0 - KEPT) * seg(t, m.1, m.1 + 0.4)));
        kept.max(FADED)
    }

    /// The marks under the fighters at `t`, on the stage's `sheet`, lit as the boards are: scrapes, wet squares, the
    /// specials' marks, scuffs, drop marks, cracks, holes, the edge squares of whoever stands on them pulsing red, braces and
    /// ice at the feet of the fighters in `fighters`; `colors` and `rings` by fighter. What stands up off the boards is
    /// [`FloorMarks::draw_air`]'s.
    pub fn draw(&self, sheet: &mut Sheet, t: f64, fighters: &Fighters, colors: &[V3], rings: &[V3]) {
        let kept = self.kept(t);
        if self.there(t) <= 0.0 {
            return;
        }
        let col = |f: usize, of: &[V3]| of.get(f).copied().unwrap_or([200.0; 3]);
        // the specials' marks (marks11), under everything else
        for (i, &(sq, t0, f)) in self.marks.iter().enumerate().filter(|(_, m)| t >= m.1) {
            let a = seg(t, t0, t0 + 0.4) * self.mark_strength(i, t) * kept;
            burnt(sheet, self.mid(sq), col(f, colors), a, i as u64 * 7 + 3);
        }
        for (i, (path, t0, slide)) in self.scrapes.iter().enumerate().filter(|(_, s)| t >= s.1) {
            let newer = self.scrapes.iter().skip(i + 1).filter(|s| t >= s.1).count().min(20) as i32;
            let worn = (0..newer).fold(1.0f64, |k, _| k * 0.84).max(0.22);
            let far = 1.0 - (1.0 - seg(t, *t0, t0 + slide)) * (1.0 - seg(t, *t0, t0 + slide));
            self.scrape(sheet, path, far, worn * kept, i as u64);
        }
        for s in self.wet.iter().filter(|s| t >= s.t0 && t <= s.t1 + 0.4) {
            let a = seg(t, s.t0, s.t0 + 0.25) * (1.0 - seg(t, s.t1, s.t1 + 0.4)) * kept;
            let beside = |dc: i8, dr: i8| {
                let q = Sq::new(s.sq.c + dc, s.sq.r + dr);
                self.wet.iter().any(|w| w.sq == q && t >= w.t0 && t <= w.t1)
            };
            puddle(
                sheet,
                self.corner(s.sq),
                [beside(-1, 0), beside(1, 0), beside(0, -1), beside(0, 1)],
                a,
                t,
            );
        }
        for &(sq, d, t0, f) in self.skids.iter().filter(|s| t >= s.2) {
            self.scuff(sheet, sq, d, col(f, rings), seg(t, t0, t0 + 0.12) * kept);
        }
        for &(s, f) in self.drops.iter().filter(|d| t >= d.0.t0 && t < d.0.t1) {
            let a = seg(t, s.t0, s.t0 + 0.2) * kept;
            aim(sheet, self.mid(s.sq), col(f, rings), a, t);
        }
        for s in self.cracks.iter().filter(|s| t >= s.t0 && t < s.t1) {
            let late = self.giving_way(s, t);
            let shake = late * dmath::sin(t * 60.0) * 2.4;
            crack(sheet, self.mid(s.sq), seg(t, s.t0, s.t0 + 0.25), late, shake, kept);
            danger(
                sheet,
                self.corner(s.sq),
                [true; 4],
                (0.30 + 0.70 * late * pulse(t, 3.2)) * kept,
            );
        }
        let open = self.open(t);
        for s in self.holes.iter().filter(|s| t >= s.t0 && t < s.t1) {
            let deeper = open.contains(&self.corner(Sq::new(s.sq.c, s.sq.r - 1)));
            hole(
                sheet,
                self.corner(s.sq),
                ease_out(seg(t, s.t0, s.t0 + 0.18)),
                deeper,
                self.there(t),
            );
        }
        sheet.open = open;
        if t >= self.last {
            return;
        }
        self.edges(sheet, t, fighters);
        // at the fighters' feet: braces (the kit's brace) and ice
        for &(f, t0, _) in self.braces.iter().filter(|b| t >= b.1 && t < b.2) {
            let Some((at, r)) = fighters.ball(f, t) else {
                continue;
            };
            // (it lets go of a winner)
            let u = ease_out(seg(t, t0, t0 + 0.2)) * kept;
            let c = col(f, rings);
            // four clamps shut round it
            let reach = r * (2.1 - 0.62 * u);
            for i in 0..4 {
                let an = f64::from(i) * dmath::TAU / 4.0 + dmath::PI / 4.0;
                let (a0, a1) = (an - 0.42, an + 0.42);
                sheet.paint().arc(at, reach, 15.0, a0 - 0.05, a1 + 0.05, INK, 0.85 * u);
                sheet.paint().arc(at, reach, 9.0, a0, a1, mix(c, WHITE, 0.25), u);
                sheet.light().arc(at, reach, 9.0, a0, a1, c, 0.6 * u);
                let foot = polar(at, an, reach + 11.0);
                sheet.paint().disc(foot, 6.5, INK, 0.9 * u);
                sheet.paint().disc(foot, 4.0, [206.0, 208.0, 222.0], u);
            }
        }
        for &(f, t0, t1) in self.roots.iter().filter(|b| t >= b.1 && t < b.2 + 0.3) {
            let Some((at, r)) = fighters.ball(f, t) else {
                continue;
            };
            let a = seg(t, t0, t0 + 0.2) * (1.0 - seg(t, t1, t1 + 0.3)) * kept;
            ice(
                sheet,
                at,
                r * (1.2 + 0.75 * ease_out(seg(t, t0, t0 + 0.2))),
                a,
                f as u64,
            );
        }
    }

    /// The middle of square `q`.
    fn mid(&self, q: Sq) -> (f64, f64) {
        self.geo.tc(f64::from(q.c), f64::from(q.r))
    }

    /// The back-left corner of square `q`.
    fn corner(&self, q: Sq) -> (f64, f64) {
        let (x, y, ..) = self.geo.sq_rect(f64::from(q.c), f64::from(q.r), 0.0);
        (x, y)
    }

    /// The squares that are open at `t`, by their back-left corners: nothing lies on them.
    pub(super) fn open(&self, t: f64) -> Vec<(f64, f64)> {
        let open = self.holes.iter().filter(|s| t >= s.t0 && t < s.t1);
        open.map(|s| self.corner(s.sq)).collect()
    }

    /// How close cracked square `s` is to giving way at `t`, 0 to 1.
    fn giving_way(&self, s: &Span, t: f64) -> f64 {
        if s.t1.is_finite() {
            seg(t, s.t1 - 1.8, s.t1)
        } else {
            0.0
        }
    }

    /// The open edges beside square `q`: left, right, back (never open: the wall stands there), front.
    fn open_sides(&self, q: Sq) -> [bool; 4] {
        let last = self.geo.n as i8 - 1;
        [q.c == 0, q.c == last, false, q.r == last]
    }

    /// The edge squares with a fighter on them pulse red, their open side most: one more push will do.
    fn edges(&self, sheet: &mut Sheet, t: f64, fighters: &Fighters) {
        let mut f = 0;
        while let Some(pose) = fighters.pose_if(f, t) {
            f += 1;
            let Some(p) = pose else { continue };
            let q = Sq::new(p.c.round() as i8, p.r.round() as i8);
            let sides = self.open_sides(q);
            let away = dmath::hypot(p.c - f64::from(q.c), p.r - f64::from(q.r));
            if !sides.contains(&true) || p.fall.is_some() || p.lift.abs() > 1.0 || away > 0.35 {
                continue;
            }
            let k = (0.38 + 0.62 * pulse(t, 2.0)) * (1.0 - away / 0.35);
            danger(sheet, self.corner(q), sides, k * self.kept(t));
            // the hazard stripes and the rim beside it light up
            let (x, y, w, h) = self.geo.sq_rect(f64::from(q.c), f64::from(q.r), 0.0);
            let deep = RIM + 9.0;
            let mut pen = sheet.light();
            for (on, r) in sides.into_iter().zip([
                (x, y, deep, h),
                (x + w - deep, y, deep, h),
                (x, y, 0.0, 0.0),
                (x, y + h - deep, w, deep),
            ]) {
                if on {
                    pen.rect(r.0, r.1, r.2, r.3, RED, 0.85 * k);
                }
            }
        }
    }

    /// The scrape a push leaves along `path`, slid `far` of the way: rubbed boards with scratches in them.
    fn scrape(&self, sheet: &mut Sheet, path: &[Sq], far: f64, a: f64, seed: u64) {
        let (Some(&p), Some(&q)) = (path.first(), path.last()) else {
            return;
        };
        let (p, q) = (self.mid(p), self.mid(q));
        let q = along(p, q, far);
        let l = dmath::hypot(q.0 - p.0, q.1 - p.1);
        if l < 4.0 {
            return;
        }
        let d = ((q.0 - p.0) / l, (q.1 - p.1) / l);
        let at = |u: f64, v: f64| (p.0 + d.0 * u - d.1 * v, p.1 + d.1 * u + d.0 * v);
        let mut pen = sheet.paint();
        for (w, k) in [(30.0, 0.12), (19.0, 0.16)] {
            pen.poly(
                &[
                    at(6.0, -w * 0.5),
                    at(l, -w),
                    at(l + 8.0, 0.0),
                    at(l, w),
                    at(6.0, w * 0.5),
                ],
                [22.0, 17.0, 30.0],
                k * a,
            );
        }
        for i in 0..7u64 {
            let v = (i as f64 - 3.0) * 6.6 + 4.0 * (rnd(seed, i) - 0.5);
            let (u0, u1) = (l * 0.42 * rnd(seed, 20 + i), l * (0.62 + 0.36 * rnd(seed, 40 + i)));
            pen.line(at(u0 + 1.0, v + 1.8), at(u1 + 1.0, v + 1.8), 2.2, INK, 0.45 * a);
            pen.line(at(u0, v), at(u1, v), 1.0 + 1.4 * rnd(seed, 60 + i), SCRATCH, 0.34 * a);
        }
    }

    /// Where someone went over the edge from square `sq` the way `d`: the boards scraped pale in a fan of scratches, dust
    /// rubbed into them, the edge splintered and the rim's strip chipped, in `ring`'s light.
    fn scuff(&self, sheet: &mut Sheet, sq: Sq, d: Dir, ring: V3, a: f64) {
        let (x, y) = self.mid(sq);
        let l = dmath::hypot(f64::from(d.dc), f64::from(d.dr)).max(1.0);
        let (dx, dy) = (f64::from(d.dc) / l, f64::from(d.dr) / l);
        // out to the edge of its square the way it went
        let reach = Geo::SQ / 2.0 * l;
        let at = |u: f64, v: f64| (x + dx * u - dy * v, y + dy * u + dx * v);
        let seed = sq.c as u64 * 17 + sq.r as u64;
        let mut pen = sheet.paint();
        for (w, k) in [(40.0, 0.20), (28.0, 0.22), (17.0, 0.22)] {
            pen.poly(
                &[
                    at(-34.0, -w * 0.3),
                    at(reach * 0.4, -w * 0.72),
                    at(reach, -w),
                    at(reach, w),
                    at(reach * 0.4, w * 0.72),
                    at(-34.0, w * 0.3),
                ],
                [24.0, 18.0, 30.0],
                k * a,
            );
        }
        for i in 0..11u64 {
            let v = (i as f64 - 5.0) / 5.0;
            let (n0, n1) = (rnd(seed, i), rnd(seed, 30 + i));
            let (p, q) = (
                at(-30.0 + 46.0 * n0, v * 13.0),
                at(reach - 9.0 * n1, v * 31.0 + 5.0 * (n0 - 0.5)),
            );
            pen.line((p.0 + 1.0, p.1 + 2.2), (q.0 + 1.0, q.1 + 2.2), 2.4, INK, 0.5 * a);
            pen.line(p, q, 1.3 + 1.7 * n1, SCRATCH, 0.46 * a);
        }
        // the splintered lip and the nick in the rim
        let nick: Vec<(f64, f64)> = (0..9)
            .map(|i| {
                let v = (f64::from(i) / 8.0 - 0.5) * 46.0;
                at(
                    reach
                        - if i % 2 == 0 {
                            3.0
                        } else {
                            9.0 + 7.0 * rnd(seed, 50 + i as u64)
                        },
                    v,
                )
            })
            .chain([at(reach + 2.0, 23.0), at(reach + 2.0, -23.0)])
            .collect();
        // (it takes the strip's light with it)
        sheet.own().poly(&nick, [10.0, 8.0, 14.0], a);
        let mut pen = sheet.paint();
        for q in nick.windows(2).take(8) {
            pen.line(q[0], q[1], 1.8, SCRATCH, 0.6 * a);
        }
        let mut light = sheet.light();
        for i in 0..6u64 {
            let p = at(reach - 20.0 * rnd(seed, 70 + i) - 4.0, (rnd(seed, 80 + i) - 0.5) * 60.0);
            light.disc(p, 2.0 + 1.4 * rnd(seed, 90 + i), ring, 0.55 * a);
        }
    }

    /// What of the marks stands off the boards at `t`: the dust shaken out of a square about to give way, the splinters
    /// as it goes, the walls' dust and chips, the ice round a rooted fighter's foot, FOG BANK's fog and the chipped rim.
    pub fn draw_air(&self, fx: &mut Fx, t: f64, fighters: &Fighters, rings: &[V3]) {
        let kept = self.kept(t);
        if kept <= 0.0 {
            return;
        }
        for s in self.cracks.iter().filter(|s| t >= s.t0 && t < s.t1) {
            let at = self.mid(s.sq);
            let seed = s.sq.c as u64 * 11 + s.sq.r as u64;
            fx.chips(up(at, 4.0), None, t - s.t0, 0.5, 6, 150.0, BOARD_CHIP, seed);
            let late = self.giving_way(s, t);
            // little puffs jump out of the cracks, faster and faster
            for i in 0..5u64 {
                let u = ((t - s.t0) * (1.4 + 1.2 * late) + rnd(seed, i)).fract();
                if late * 5.0 > i as f64 + 0.4 {
                    let p = polar(at, i as f64 * 2.4 + rnd(seed, 9 + i), 14.0 + 24.0 * rnd(seed, 20 + i));
                    fx.puff(up(p, 6.0 + 22.0 * u), 11.0, DUST, u, seed + i);
                }
            }
        }
        for s in self.holes.iter().filter(|s| t >= s.t0 && t < s.t0 + 0.9) {
            let (at, age, seed) = (self.mid(s.sq), t - s.t0, s.sq.c as u64 * 13 + s.sq.r as u64);
            fx.chips(up(at, 10.0), None, age, 0.9, 16, 280.0, BOARD_CHIP, seed);
            fx.dust(at, 66.0, seg(age, 0.0, 0.7), seed);
            for i in 0..3u64 {
                fx.puff(
                    up(polar(at, i as f64 * 2.1, 18.0), 14.0 + 60.0 * age),
                    34.0,
                    DUST,
                    seg(age, 0.0, 0.7),
                    seed + i,
                );
            }
        }
        for &(s, kind) in self.walls.iter().filter(|(s, _)| t >= s.t0 - RISE && t < s.t1 + 0.4) {
            let (at, seed) = (self.wall_at(s.sq), s.sq.c as u64 * 19 + s.sq.r as u64);
            let (rise, sink) = (t - s.t0 + RISE, t - s.t1);
            if kind == WallKind::Fog {
                let a = seg(rise, 0.0, 0.3) * (1.0 - seg(sink, 0.0, 0.4)) * kept;
                fog(fx, self.mid(s.sq), a, t, seed);
                continue;
            }
            for (k, age) in [rise, sink].into_iter().enumerate() {
                let u = seg(age, 0.0, 0.55);
                if u > 0.0 && u < 1.0 {
                    for i in 0..6u64 {
                        let side = if i % 2 == 0 { 20.0 } else { -16.0 };
                        let p = (at.0 - 42.0 + 17.0 * i as f64, at.1 + side * (1.0 + 0.5 * u));
                        fx.puff(up(p, 6.0 + 8.0 * u), 19.0, DUST, u, seed + i + 40 * k as u64);
                    }
                }
            }
            fx.chips(
                up((at.0, at.1 + 18.0), 6.0),
                Some(dmath::PI / 2.0),
                rise - 0.04,
                0.5,
                6,
                170.0,
                BOARD_CHIP,
                seed,
            );
        }
        for &(sq, kind, d, t0) in &self.knocks {
            let age = t - t0;
            let d = d.map_or(dmath::PI / 2.0, |d| dmath::atan2(f64::from(d.dr), f64::from(d.dc)));
            let at = up(polar(self.wall_at(sq), d, -18.0), 30.0);
            let [body, edge] = palette(kind);
            fx.star(behind(at, -6.0), 34.0, edge, age, 7);
            fx.chips(at, Some(d + dmath::PI), age, 0.7, 7, 220.0, body, 3 + sq.c as u64);
            fx.chips(at, Some(d + dmath::PI), age, 0.7, 4, 250.0, edge, 9 + sq.r as u64);
            fx.flash(at, edge, 1.2, 60.0, age);
        }
        if t >= self.last {
            return;
        }
        for &(f, t0, t1) in self.braces.iter().filter(|b| t >= b.1 && t < b.2 + DOME_GOES) {
            let Some((at, _)) = fighters.ball(f, t) else {
                continue;
            };
            let blow = (self.blows.iter().rev())
                .find(|b| b.0 == f && t >= b.1 - 1e-6 && b.1 > t0 && b.1 < t1 + DOME_GOES)
                .map(|b| ((t - b.1).max(0.0), b.2));
            let ring = rings.get(f).copied().unwrap_or(WHITE);
            let n = self.braces.iter().filter(|b| b.1 == t0).count();
            super::feats::dome(fx, at, ring, (t - t0, t1 + DOME_GOES - t), blow, (kept, n));
        }
        for &(f, t0, t1) in self.roots.iter().filter(|b| t >= b.1 && t < b.2 + SHARDS) {
            let Some((at, r)) = fighters.ball(f, t) else {
                continue;
            };
            super::feats::ice_block(fx, at, r, ease_out(seg(t, t0, t0 + 0.14)), t - t1, f as u64 + 3);
        }
        for &(sq, d, t0, _) in self
            .skids
            .iter()
            .filter(|s| t >= s.2 && s.1.dr > 0 && s.0.r == self.geo.n as i8 - 1)
        {
            // the front strip chipped where it went over it
            let at = (self.mid(sq).0 + f64::from(d.dc) * 40.0, self.geo.front() + 5.0);
            let mut chip = super::fx::Tool::new(super::fx::Place::facing(up(at, -4.0), 0.0));
            chip.slab(
                &[
                    (-19.0, 5.0),
                    (-13.0, -5.0),
                    (-6.0, 1.0),
                    (0.0, -8.0),
                    (7.0, 0.0),
                    (14.0, -6.0),
                    (20.0, 5.0),
                ],
                [26.0, 22.0, 36.0],
            );
            if kept > 0.5 {
                fx.tool(chip);
            }
            let age = t - t0;
            fx.embers(
                up(at, 4.0),
                dmath::PI / 2.0,
                age,
                0.5,
                10,
                230.0,
                super::festival::LINE,
                sq.c as u64,
            );
        }
    }

    /// The sticky charges on the fighters at `t`: each a small charge in its owner's `rings` colour on the boards by its
    /// fighter's foot, blinking, with an arrow the way it will send it. It lies on the near side, beside the fighter, where
    /// no ball stands in front of it.
    pub fn draw_stickies(&self, fx: &mut Fx, t: f64, fighters: &Fighters, rings: &[V3]) {
        // on the fighters while they stand on the stage, until the line-up card takes them back
        for s in self.stickies.iter().filter(|s| t >= s.t0 && t < s.t1 && t < self.last) {
            let Some(((x, y), r)) = fighters.ball(s.on, t) else {
                continue;
            };
            let c = rings.get(s.owner).copied().unwrap_or([200.0; 3]);
            let way = dmath::atan2(f64::from(s.dir.dr), f64::from(s.dir.dc));
            // the side it was struck from, brought round to the near side
            let side = if s.dir.dc > 0 { -1.0 } else { 1.0 };
            let at = (x + side * r * (RING.1 + 0.24), y + r * 0.52);
            let blink = pulse(t, 2.6);
            let mut tool = super::fx::Tool::new(super::fx::Place::level(up(at, 6.0), way));
            tool.rod((8.0, 0.0), (25.0, 0.0), 3.6, mix(c, WHITE, 0.3))
                .slab(&[(22.0, 11.0), (38.0, 0.0), (22.0, -11.0)], mix(c, WHITE, 0.3))
                .oval((0.0, 0.0), 15.0, 15.0, mix(c, INK, 0.35));
            fx.tool(tool);
            let mut cap = super::fx::Tool::new(super::fx::Place::facing((at.0, at.1 + 1.0, 12.0), 0.0));
            cap.dot((0.0, 0.0), 8.5 + 1.5 * blink, mix(c, WHITE, 0.75 * blink));
            fx.tool(cap);
            // (small, so the ring it is stuck beside keeps its own side's colour)
            fx.glow(up(at, 12.0), 21.0, c, 0.3 + 0.5 * blink);
            fx.pool(at, 26.0, c, 0.5 + 0.6 * blink);
        }
    }

    /// The LED wall flashing where a fighter was pushed into it (JB1), at `t`: on the wall's own page, `size`
    /// wide and high: the cells round the blow burst white and a ripple runs out over the others.
    pub fn draw_bumps(&self, pen: &mut Pen, size: (f64, f64), t: f64) {
        for &(c, t0) in &self.bumps {
            let f = flash(t, t0, 0.7);
            if f <= 0.0 {
                continue;
            }
            let x = self.geo.tc(c, 0.0).0;
            let at = (x, size.1 - MID * 1.1);
            let age = t - t0;
            let hot = flash(t, t0, 0.28);
            for i in 0..3 {
                let r = 20.0 + 620.0 * (age - 0.07 * f64::from(i));
                if age > 0.07 * f64::from(i) {
                    let c = if i == 0 {
                        [190.0, 250.0, 255.0]
                    } else {
                        [58.0, 200.0, 240.0]
                    };
                    pen.ring(
                        at,
                        r,
                        26.0 - 6.0 * f64::from(i),
                        c,
                        0.8 * f * (1.0 - 0.25 * f64::from(i)),
                    );
                }
            }
            // broken cells round the blow, flickering out
            for i in 0..26u64 {
                let r = |k: u64| rnd(c as u64 * 7 + 1, k * 40 + i);
                let p = polar(at, r(0) * dmath::TAU, 16.0 + 74.0 * r(1));
                if r(2) < f && rnd((t * 30.0) as u64, i) < 0.8 {
                    pen.rect(p.0 - 5.0, p.1 - 5.0, 10.0, 10.0, WHITE, 0.9 * f);
                }
            }
            if hot > 0.0 {
                pen.disc(at, 52.0 + 40.0 * (1.0 - hot), [170.0, 240.0, 255.0], 0.75 * hot);
                pen.disc(at, 34.0 * (0.4 + 0.6 * hot), WHITE, hot);
            }
        }
    }

    /// The floor at `t` as the record has it, for the tests: holes and walls standing.
    #[cfg(test)]
    pub(super) fn standing(&self, t: f64) -> Floor {
        let on = |l: &[Span]| -> Vec<Sq> {
            let mut v: Vec<Sq> = l.iter().filter(|s| t >= s.t0 && t < s.t1).map(|s| s.sq).collect();
            v.sort();
            v
        };
        Floor {
            holes: on(&self.holes),
            walls: on(&self.walls.iter().map(|w| w.0).collect::<Vec<_>>()),
            cracks: on(&self.cracks),
            wet: on(&self.wet),
        }
    }
}

/// The spans of one kind of floor mark: a square in a turn's end floor (`pick`) that was not in the one before
/// comes at `start` (else the turn's start), and goes at `end` (else the turn's one, or a round card's end) of the
/// first turn whose floor does not have it.
fn spans(
    m: &Match,
    pick: fn(&Floor) -> &Vec<Sq>,
    start: impl Fn(&Turn, Sq) -> Option<f64>,
    end: impl Fn(&Turn, Sq) -> Option<f64>,
) -> Vec<Span> {
    let mut open: BTreeMap<Sq, f64> = BTreeMap::new();
    let mut out = Vec::new();
    for turn in &m.turns {
        let now = pick(&turn.floor);
        let gone: Vec<Sq> = open.keys().filter(|s| !now.contains(s)).copied().collect();
        for sq in gone {
            let t0 = open.remove(&sq).unwrap_or(turn.t_start);
            let t1 = end(turn, sq).unwrap_or(if matches!(turn.play, TurnPlay::RoundCard { .. }) {
                turn.t_end
            } else {
                turn.t_one
            });
            out.push(Span { sq, t0, t1 });
        }
        for &sq in now {
            open.entry(sq)
                .or_insert_with(|| start(turn, sq).unwrap_or(turn.t_start));
        }
    }
    out.extend(open.into_iter().map(|(sq, t0)| Span {
        sq,
        t0,
        t1: f64::INFINITY,
    }));
    out.sort_by(|a, b| a.t0.total_cmp(&b.t0).then(a.sq.cmp(&b.sq)));
    out
}

/// What the wall standing in `span` is made of: by the fighter that put it up, or FOG BANK's fog.
fn wall_kind(m: &Match, span: Span) -> WallKind {
    let up = m.turns.iter().find(|t| {
        t.events
            .iter()
            .any(|e| e.t == span.t0 && matches!(&e.what, What::WallUp(l) if l.contains(&span.sq)))
    });
    let Some(turn) = up else { return WallKind::Pads };
    if matches!(&turn.play, TurnPlay::Special { name, .. } if name == "FOG BANK") {
        return WallKind::Fog;
    }
    match turn.mover.map(|f| m.fighters[f].name.as_str()) {
        Some("HARP") => WallKind::Strings,
        Some("PIANO") => WallKind::Keys,
        _ => WallKind::Pads,
    }
}

/// Where a special's mark goes: where its first push landed on someone, else its first drop mark or wall, else
/// where its mover struck from.
fn special_spot(turn: &Turn) -> Option<Sq> {
    let mover = turn.mover?;
    turn.events
        .iter()
        .find_map(|e| match &e.what {
            What::Moved(mv) | What::Thrown(mv) if mv.who != mover => mv.path.first().copied(),
            _ => None,
        })
        .or_else(|| {
            turn.events.iter().find_map(|e| match &e.what {
                What::Marked(l) | What::WallUp(l) => l.first().copied(),
                _ => None,
            })
        })
        .or_else(|| turn.steps.last().map(|s| s.1))
}

/// The red of an edge that is about to cost someone the fight.
const RED: V3 = hex(0xff3a2c);
/// Bare wood where the boards are scratched open.
const SCRATCH: V3 = [196.0, 180.0, 206.0];
/// A splinter of the boards.
const BOARD_CHIP: V3 = [132.0, 116.0, 156.0];

/// A slow pulse, `n` times a second, 0 to 1.
fn pulse(t: f64, n: f64) -> f64 {
    0.5 + 0.5 * dmath::sin(t * n * dmath::TAU)
}

/// The square at `(x, y)` in danger, `k` strong: red light creeping in from its sides (left, right, back, front).
fn danger(sheet: &mut Sheet, (x, y): (f64, f64), sides: [bool; 4], k: f64) {
    let s = Geo::SQ;
    let mut pen = sheet.light();
    pen.rrect(x + 3.0, y + 3.0, s - 6.0, s - 6.0, 4.0, RED, 0.13 * k);
    for (deep, a) in [(46.0, 0.08), (32.0, 0.10), (20.0, 0.13), (10.0, 0.18), (4.0, 0.30)] {
        for (on, r) in sides.into_iter().zip([
            (x, y, deep, s),
            (x + s - deep, y, deep, s),
            (x, y, s, deep),
            (x, y + s - deep, s, deep),
        ]) {
            if on {
                pen.rect(r.0, r.1, r.2, r.3, RED, a * k);
            }
        }
    }
}

/// What a special leaves where it struck: the boards burnt dark in a ragged patch, flecks of the fighter's colour still
/// glowing in it.
fn burnt(sheet: &mut Sheet, at: (f64, f64), col: V3, a: f64, seed: u64) {
    let patch = |r: f64, k: u64| -> Vec<(f64, f64)> {
        (0..28u64)
            .map(|i| {
                let long = if i % 2 == 0 {
                    0.74 + 0.26 * rnd(seed + k, i)
                } else {
                    0.50 + 0.2 * rnd(seed + k, i)
                };
                polar(at, i as f64 * dmath::TAU / 28.0, r * long)
            })
            .collect()
    };
    let mut pen = sheet.paint();
    for (r, k) in [(112.0, 0.16), (86.0, 0.2), (56.0, 0.24)] {
        pen.poly(&patch(r, 0), [17.0, 12.0, 22.0], k * a);
    }
    pen.poly(&patch(44.0, 5), mix(col, INK, 0.45), 0.34 * a);
    for i in 0..22u64 {
        let (an, r) = (i as f64 * 2.4, 14.0 + 88.0 * rnd(seed, 40 + i));
        let p = polar(at, an, r);
        let size = 1.6 + 2.4 * rnd(seed, 70 + i);
        sheet.paint().disc(p, size + 1.6, INK, 0.5 * a);
        sheet.paint().disc(p, size, mix(col, WHITE, 0.3), 0.9 * a);
        sheet.light().disc(p, size, col, 0.4 * a);
    }
}

/// A wet square: the boards darkened under a skin of water with the lamps in it, a bright rim where it ends (not toward
/// the wet squares beside it: left, right, back, front) and ripples running over it.
fn puddle(sheet: &mut Sheet, (x, y): (f64, f64), beside: [bool; 4], a: f64, t: f64) {
    let s = Geo::SQ;
    let seed = (x / s) as u64 * 23 + (y / s) as u64;
    // its outline: straight where it runs on, wavy where it ends
    let edge = |ins: f64| -> Vec<(f64, f64)> {
        let mut pts = Vec::new();
        for (side, wet) in [(2, beside[2]), (1, beside[1]), (3, beside[3]), (0, beside[0])] {
            for i in 0..8 {
                let u = f64::from(i) / 8.0;
                let wave = 4.0
                    + ins
                    + 3.4 * dmath::sin(u * 9.0 + seed as f64 + f64::from(side))
                    + 3.0 * dmath::sin(u * dmath::PI);
                let deep = if wet { -0.5 } else { wave };
                let long = |v: f64, lo: bool, hi: bool| {
                    v.clamp(if lo { 0.0 } else { 5.0 + ins }, if hi { s } else { s - 5.0 - ins })
                };
                pts.push(match side {
                    2 => (x + long(u * s, beside[0], beside[1]), y + deep),
                    1 => (x + s - deep, y + long(u * s, beside[2], beside[3])),
                    3 => (x + long((1.0 - u) * s, beside[0], beside[1]), y + s - deep),
                    _ => (x + deep, y + long((1.0 - u) * s, beside[2], beside[3])),
                });
            }
        }
        pts
    };
    let whole = edge(0.0);
    let mut pen = sheet.paint();
    pen.poly(&whole, [16.0, 40.0, 84.0], 0.62 * a);
    pen.poly(&edge(9.0), [22.0, 66.0, 122.0], 0.35 * a);
    if a > 0.5 {
        sheet.gloss(&whole, 0.95, 90.0);
    }
    // the rim
    for (i, w) in whole.iter().zip(whole.iter().cycle().skip(1)).enumerate() {
        let side = [2, 1, 3, 0][i / 8];
        if !beside[side] {
            let near = side == 3 || side == 1;
            sheet.paint().line(
                *w.0,
                *w.1,
                3.0,
                if near {
                    [150.0, 222.0, 255.0]
                } else {
                    [12.0, 24.0, 52.0]
                },
                0.75 * a,
            );
            if near {
                sheet.light().line(*w.0, *w.1, 1.8, [90.0, 190.0, 255.0], 0.4 * a);
            }
        }
    }
    // the lamps' reflection: a broken streak down it, wobbling, and slow ripples
    let mut light = sheet.light();
    let mid = x + s * (0.30 + 0.4 * rnd(seed, 1));
    for i in 0..9 {
        let yy = y + 10.0 + 9.6 * f64::from(i);
        let wob = 6.0 * dmath::sin(t * 3.4 + yy * 0.11);
        let half = (13.0 - 1.1 * f64::from(i)) * (0.75 + 0.25 * dmath::sin(t * 5.0 + f64::from(i) * 1.9));
        light.line(
            (mid + wob - half, yy),
            (mid + wob + half, yy),
            3.2,
            [150.0, 214.0, 255.0],
            0.50 * a,
        );
    }
    for i in 0..3 {
        let u = (t * 0.35 + f64::from(i) / 3.0 + rnd(seed, 3)).fract();
        let c = (
            x + s * (0.28 + 0.46 * rnd(seed, 5 + i as u64)),
            y + s * (0.3 + 0.4 * rnd(seed, 9 + i as u64)),
        );
        light.ring(c, 4.0 + 20.0 * u, 2.2, [110.0, 200.0, 255.0], 0.42 * (1.0 - u) * a);
    }
}

/// Ice over the boards round `at`, `r` in radius: a cracked, frosted sheet with the lamps in it.
fn ice(sheet: &mut Sheet, at: (f64, f64), r: f64, a: f64, seed: u64) {
    let ragged = |k: f64| -> Vec<(f64, f64)> {
        (0..16u64)
            .map(|i| {
                polar(
                    at,
                    i as f64 * dmath::TAU / 16.0,
                    r * k
                        * if i % 2 == 0 {
                            0.9 + 0.2 * rnd(seed, i)
                        } else {
                            0.72 + 0.12 * rnd(seed, i)
                        },
                )
            })
            .collect()
    };
    let whole = ragged(1.0);
    let mut pen = sheet.paint();
    pen.poly(&ragged(1.05), [20.0, 44.0, 78.0], 0.8 * a);
    pen.poly(&whole, [120.0, 176.0, 214.0], 0.9 * a);
    pen.poly(&ragged(0.72), [176.0, 222.0, 244.0], 0.6 * a);
    for (i, p) in whole.iter().enumerate().step_by(2) {
        pen.line(polar(at, i as f64, r * 0.3), *p, 1.8, WHITE, 0.6 * a);
    }
    if a > 0.5 {
        sheet.gloss(&whole, 0.9, 60.0);
    }
    sheet.light().poly(&whole, [90.0, 170.0, 220.0], 0.22 * a);
}

/// A square marked for a drop: four chevrons closing on a cross, in the light of `col`.
fn aim(sheet: &mut Sheet, at: (f64, f64), col: V3, a: f64, t: f64) {
    let beat = pulse(t, 2.0);
    let r = 40.0 - 6.0 * beat;
    sheet.paint().ring(at, r, 8.0, INK, 0.8 * a);
    sheet.light().ring(at, r, 4.5, col, 0.95 * a);
    sheet.light().disc(at, r, col, (0.12 + 0.12 * beat) * a);
    for i in 0..4 {
        let an = f64::from(i) * dmath::TAU / 4.0;
        let (p, q) = (polar(at, an, r + 8.0), polar(at, an, r - 18.0));
        sheet.paint().line(p, q, 8.0, INK, 0.8 * a);
        sheet.light().line(p, q, 4.5, mix(col, WHITE, 0.4), a);
    }
}

/// A cracked square: cracks branching out from where it was struck, `grow` of the way, each a dark split with its lit
/// edge beside it, wider and deeper as `late` goes to 1; `shake` moves them.
fn crack(sheet: &mut Sheet, mid: (f64, f64), grow: f64, late: f64, shake: f64, a: f64) {
    /// One straight piece of a crack: from, to, how wide.
    type Piece = ((f64, f64), (f64, f64), f64);
    let seed = (mid.0 / Geo::SQ) as u64 * 7 + (mid.1 / Geo::SQ) as u64 + 3;
    let c = (mid.0 + shake, mid.1);
    let mut lines: Vec<Piece> = Vec::new();
    for i in 0..7u64 {
        let way = (i as f64 + 0.55 * rnd(seed, i)) * dmath::TAU / 7.0;
        let long = (34.0 + 17.0 * rnd(seed, 10 + i)) * grow;
        let mut p = polar(c, way, 3.0);
        for j in 0..4u64 {
            let bend = way + 1.1 * (rnd(seed + i, 20 + j) - 0.5);
            let next = polar(p, bend, long / 4.0);
            lines.push((p, next, 4.6 - 0.95 * j as f64));
            if j == 1 || (j == 2 && i % 2 == 0) {
                let side = if rnd(seed + i, 30 + j) < 0.5 { 0.8 } else { -0.8 };
                lines.push((next, polar(next, bend + side, long * 0.27), 2.4));
            }
            p = next;
        }
    }
    let k = 0.8 + 0.9 * late;
    let mut pen = sheet.paint();
    pen.disc(c, 20.0 * grow, [22.0, 16.0, 28.0], 0.35 * a);
    for &(p, q, w) in &lines {
        pen.line(
            (p.0 + 1.2, p.1 + 1.0 + w * k * 0.62),
            (q.0 + 1.2, q.1 + 1.0 + w * k * 0.62),
            2.2,
            SCRATCH,
            0.85 * a,
        );
    }
    for &(p, q, w) in &lines {
        pen.line(p, q, (w * k).max(2.2), [8.0, 5.0, 12.0], a);
    }
    let mut pit: Vec<(f64, f64)> = Vec::new();
    for i in 0..9u64 {
        pit.push(polar(
            c,
            i as f64 * dmath::TAU / 9.0,
            (5.0 + 7.0 * late) * (0.6 + 0.6 * rnd(seed, 40 + i)) * grow,
        ));
    }
    pen.poly(&pit, [8.0, 5.0, 12.0], a);
}

/// A square fallen in, `u` of the way open: the broken edge of the boards catching the light, the stage's thickness
/// under its back edge (unless the square behind it is open too, `deeper`), and down in the dark a truss glinting in
/// the glow of the rim's light.
fn hole(sheet: &mut Sheet, (x, y): (f64, f64), u: f64, deeper: bool, a: f64) {
    let mid = (x + Geo::SQ / 2.0, y + Geo::SQ / 2.0);
    let seed = (x / Geo::SQ) as u64 * 29 + (y / Geo::SQ) as u64 * 3 + 1;
    // the broken mouth, corner by corner, bitten a little into each side
    let mouth = |ins: f64| -> Vec<(f64, f64)> {
        let mut pts = Vec::new();
        for side in 0..4u64 {
            for i in 0..9u64 {
                let v = i as f64 / 9.0;
                let bite = if i == 0 { 2.0 } else { 1.0 + 7.0 * rnd(seed + side, i) } + ins;
                let bite = if side == 0 && deeper { -1.0 } else { bite };
                let long = 2.0 + 96.0 * v;
                let p = match side {
                    0 => (long, bite),
                    1 => (100.0 - bite, long),
                    2 => (100.0 - long, 100.0 - bite),
                    _ => (bite, 100.0 - long),
                };
                pts.push((mid.0 + (x + p.0 - mid.0) * u, mid.1 + (y + p.1 - mid.1) * u));
            }
        }
        pts
    };
    let outer = mouth(-2.5);
    // the splintered edge round it, then the dark
    sheet.own().poly(&outer, [0.0; 3], a);
    let mut pen = sheet.paint();
    pen.poly(&outer, [152.0, 134.0, 164.0], 0.95 * a);
    pen.poly(&mouth(1.0), [6.0, 4.0, 11.0], a);
    if a > 0.5 {
        sheet.gloss(&outer, 0.0, 32.0);
    }
    if u < 0.95 {
        return;
    }
    let mut pen = sheet.paint();
    let (l, r) = (x + 8.0, x + 92.0);
    if !deeper {
        // the cut through the stage: boards, ply, a steel edge
        let rows = [
            (7.0, 5.0, [172.0, 150.0, 176.0]),
            (12.0, 7.0, [98.0, 74.0, 104.0]),
            (19.0, 3.0, [140.0, 112.0, 134.0]),
            (22.0, 8.0, [66.0, 50.0, 78.0]),
            (30.0, 3.0, [96.0, 100.0, 128.0]),
            (33.0, 6.0, [24.0, 20.0, 34.0]),
        ];
        for (h, deep, c) in rows {
            pen.rect(l, y + h, r - l, deep, c, a);
        }
        // the breaks between the boards
        for i in 0..4u64 {
            let bx = l + 84.0 * (i as f64 + 0.3 + 0.5 * rnd(seed, 60 + i)) / 4.0;
            pen.line((bx, y + 7.0), (bx + 2.0, y + 30.0), 2.4, [20.0, 14.0, 26.0], 0.8 * a);
        }
    }
    // the truss under the stage
    let top = y + if deeper { 14.0 } else { 52.0 };
    let foot = y + 80.0;
    let steel = [58.0, 58.0, 84.0];
    for i in 0..4 {
        let (a0, a1) = (l + 21.0 * f64::from(i), l + 21.0 * f64::from(i + 1));
        let (h0, h1) = if i % 2 == 0 { (top, foot) } else { (foot, top) };
        pen.line((a0, h0), (a1, h1), 3.4, steel, 0.8 * a);
    }
    for h in [top, foot] {
        pen.line((l, h), (r, h), 5.0, steel, a);
        pen.line((l, h - 1.6), (r, h - 1.6), 1.8, [132.0, 138.0, 172.0], 0.9 * a);
    }
    let mut light = sheet.light();
    let glow = super::festival::LINE;
    for (h, k) in [(26.0, 0.05), (18.0, 0.06), (10.0, 0.08)] {
        light.rect(l, y + 94.0 - h, r - l, h, glow, k * a);
    }
    for i in 0..3u64 {
        light.disc(
            (l + 84.0 * rnd(seed, 80 + i), if i % 2 == 0 { top } else { foot } - 1.5),
            2.4,
            mix(glow, WHITE, 0.5),
            0.8 * a,
        );
    }
}

/// FOG BANK's fog standing on a square, `a` thick: soft banks rolling over each other.
fn fog(fx: &mut Fx, at: (f64, f64), a: f64, t: f64, seed: u64) {
    for i in 0..9u64 {
        let r = |k: u64| rnd(seed, k * 10 + i);
        let turn = t * (0.5 + 0.4 * r(0)) + 6.3 * r(1);
        let p = (
            at.0 - 40.0 + 80.0 * (i as f64 + 0.5) / 9.0 + 9.0 * dmath::sin(turn),
            at.1 + 16.0 * (r(2) - 0.5) + 6.0 * dmath::sin(turn * 1.3),
        );
        let h = 14.0 + 40.0 * r(3) + 5.0 * dmath::sin(turn * 0.8);
        // (a puff's cover falls with its age: a bank stands at the start of its life)
        fx.puff(
            up(p, h * a.max(0.2)),
            (24.0 + 13.0 * r(4)) * (0.4 + 0.6 * a),
            [186.0, 190.0, 220.0],
            0.42 + 0.5 * (1.0 - a),
            seed + i,
        );
    }
}

/// A wall's two colours, by what it is made of: its body and its lit edge.
fn palette(kind: WallKind) -> [V3; 2] {
    match kind {
        WallKind::Pads => [[122.0, 90.0, 176.0], [164.0, 134.0, 226.0]],
        WallKind::Strings => [[176.0, 104.0, 48.0], [240.0, 184.0, 84.0]],
        WallKind::Keys => [[206.0, 200.0, 190.0], [250.0, 246.0, 226.0]],
        WallKind::Fog => [[186.0, 190.0, 220.0], [230.0, 234.0, 250.0]],
    }
}

/// How long a wall takes to rise out of the boards, seconds.
const RISE: f64 = 0.15;

/// How high a wall between squares stands, floor units.
const WALL_H: f64 = 50.0;

/// A wall of `kind` on the square whose middle is `(x, y)`, `h` high of [`WALL_H`]: the Piano's keys, the Harp's strings
/// in their frame or the Bass Sax's pads, each on a dark foot with a lit top edge (FOG BANK's fog is no solid).
fn wall((x, y): (f64, f64), kind: WallKind, h: f64) -> Vec<Solid> {
    let half = 45.0;
    let [body, edge] = palette(kind);
    let block = |x0: f64, x1: f64, h0: f64, h1: f64, deep: f64, col: V3| {
        // it rises whole out of the boards: what is still under them is cut
        let down = WALL_H - h;
        let (h0, h1) = ((h0 - down).max(0.0), (h1 - down).max(0.2));
        Solid::block(x + x0, y - deep, x + x1, y + deep, h0, h1, col)
    };
    let foot = block(-half - 2.0, half + 2.0, 0.0, 6.0, 20.0, [44.0, 36.0, 58.0]);
    let lit = |x0: f64, x1: f64, h1: f64, deep: f64, k: f64| {
        block(x0, x1, h1, h1 + 4.0, deep, edge).glowing(edge.map(|c| c * k))
    };
    match kind {
        WallKind::Keys => {
            let mut all = vec![foot];
            for k in 0..5 {
                let at = -half + 18.0 * f64::from(k);
                all.push(block(at + 0.8, at + 17.2, 6.0, WALL_H - 4.0, 14.0, body));
                all.push(lit(at + 0.8, at + 17.2, WALL_H - 4.0, 14.0, 0.30));
            }
            for k in [0, 1, 3] {
                let at = -half + 12.5 + 18.0 * f64::from(k);
                all.push(block(at, at + 11.0, 22.0, WALL_H + 5.0, 17.0, [34.0, 30.0, 46.0]));
            }
            all
        }
        WallKind::Strings => {
            let mut all = vec![
                foot,
                block(-half, -half + 10.0, 6.0, WALL_H - 5.0, 8.0, body),
                block(half - 10.0, half, 6.0, WALL_H - 5.0, 8.0, body),
                block(-half - 2.0, half + 2.0, WALL_H - 8.0, WALL_H - 2.0, 7.0, body),
                lit(-half - 2.0, half + 2.0, WALL_H - 2.0, 7.0, 0.30),
            ];
            for k in 0..6 {
                let at = -half + 17.0 + 10.6 * f64::from(k);
                let c = [[255.0, 90.0, 80.0], [255.0, 246.0, 214.0], [255.0, 246.0, 214.0]][k as usize % 3];
                all.push(block(at, at + 3.2, 6.0, WALL_H - 8.0, 1.6, c).glowing(c.map(|v| v * 0.3)));
            }
            all
        }
        WallKind::Pads => {
            let mut all = vec![foot];
            for k in 0..3 {
                let at = -half + 30.0 * f64::from(k);
                all.push(block(at + 1.0, at + 29.0, 6.0, WALL_H - 4.0, 15.0, body));
                all.push(block(
                    at + 6.0,
                    at + 24.0,
                    14.0,
                    WALL_H - 12.0,
                    17.0,
                    mix(body, edge, 0.35),
                ));
                all.push(lit(at + 1.0, at + 29.0, WALL_H - 4.0, 15.0, 0.34));
            }
            all
        }
        WallKind::Fog => Vec::new(),
    }
}

fn ease_out(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    1.0 - (1.0 - u) * (1.0 - u)
}

fn ease_in(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u
}

#[cfg(test)]
mod tests {
    use super::super::tests::{cracking, flat_sheet, hand_made, hand_turn, lit};
    use super::*;
    use bf_stagedive::world::Moved;

    #[test]
    fn hole_stays() {
        let m = cracking();
        let geo = Geo::new(m.stage);
        let marks = FloorMarks::new(m, &geo);
        let fighters = Fighters::new(m, &geo);
        let falls: Vec<(f64, Sq)> = m.turns.iter().flat_map(|t| t.falls.iter().copied()).collect();
        assert!(!falls.is_empty(), "the match has squares giving way");
        // what stands at each turn's end is what the record says stands
        for turn in &m.turns {
            let floor = marks.standing(turn.t_end - 1e-6);
            assert_eq!(floor.holes, turn.floor.holes, "turn {} holes", turn.n);
            assert_eq!(floor.walls, turn.floor.walls, "turn {} walls", turn.n);
            assert_eq!(floor.cracks, turn.floor.cracks, "turn {} cracks", turn.n);
            assert_eq!(floor.wet, turn.floor.wet, "turn {} wet", turn.n);
        }
        // one pushed onto a square that gives way under it has come to it before it opens
        for (o, t) in m.turns.iter().flat_map(|t| t.outs.iter().map(move |o| (o, t))) {
            let gave = t.falls.iter().any(|f| f.1 == o.over);
            if let Some(over) = fighters.over_hole(o.who, o.t).filter(|_| o.hole && gave) {
                let hole = marks.holes.iter().find(|h| h.sq == o.over && h.t0 < t.t_end);
                assert!(
                    hole.is_some_and(|h| h.t0 >= over - 1e-6),
                    "{:?} opens before {over:.2}",
                    o.over
                );
            }
        }
        // a hole, once open, is drawn dark at every later turn's end and until the last bar
        let ends: Vec<f64> = m
            .turns
            .iter()
            .map(|t| t.t_end - 1e-6)
            .chain([marks.last - 1e-6])
            .filter(|&t| t < marks.last)
            .collect();
        let colours = vec![[200.0; 3]; m.fighters.len()];
        let boards = Sheet::boards(&geo);
        for &(t0, sq) in &falls {
            for &t in ends.iter().filter(|&&t| t > t0 + 0.2) {
                let mut sheet = boards.clone();
                marks.draw(&mut sheet, t, &fighters, &colours, &colours);
                // (above the truss that glints down in it)
                let (x, y) = geo.tc(f64::from(sq.c), f64::from(sq.r));
                let seen = sheet.shown(x as usize, y as usize - 5);
                assert!(seen.iter().all(|&v| v < 16), "hole {sq:?} at {t:.2}: {seen:?}");
            }
        }
    }

    /// The specials' marks stay to the end (XV2), but each fades as newer ones land, so a match full of specials
    /// does not cover the stage and the winners' close-up with them.
    #[test]
    fn older_special_marks_fade_but_stay() {
        let m = super::super::tests::matches()
            .iter()
            .find(|m| FloorMarks::new(m, &Geo::new(m.stage)).marks.len() >= 4)
            .expect("a match with four specials");
        let marks = FloorMarks::new(m, &Geo::new(m.stage));
        let (t1, end) = (marks.marks[1].1, 60.99);
        assert_eq!(marks.mark_strength(0, t1 - 1e-3), 1.0, "alone, at full strength");
        let last = marks.marks.len() - 1;
        assert_eq!(marks.mark_strength(last, end), 1.0, "the newest at full strength");
        let first = marks.mark_strength(0, end);
        assert!((FADED..0.5).contains(&first), "the first at the end: {first}");
        assert!(marks.mark_strength(last - 1, end) > first, "an older mark is fainter");
    }

    /// How much `draw` shows on a black stage: the pixels of its top, and what stands off it.
    fn shown(m: &Match, draw: impl Fn(&FloorMarks, &mut Sheet, &Fighters, &[V3]) -> usize) -> usize {
        let geo = Geo::new(m.stage);
        let (marks, fs) = (FloorMarks::new(m, &geo), Fighters::new(m, &geo));
        let mut sheet = Sheet::black(&geo);
        let off = draw(&marks, &mut sheet, &fs, &vec![[200.0; 3]; m.fighters.len()]);
        lit(&flat_sheet(&sheet, &geo)) + off
    }

    /// How many shapes `draw` files in the air.
    fn filed(m: &Match, sheet: &mut Sheet, draw: impl Fn(&mut Fx)) -> usize {
        let mut fx = Fx::new(sheet, &Geo::new(m.stage), Vec::new());
        draw(&mut fx);
        fx.out.air.len()
    }

    /// Rooted ice (no fixture roots anyone): it holds its fighter from the freeze to the end of its side's next turn.
    #[test]
    fn rooted_ice_holds_until_its_side_has_moved() {
        let m = hand_made(
            Kind::Squads,
            &[("CORNET", 0, (1, 2)), ("TUBA", 1, (3, 2)), ("TUBA", 1, (3, 4))],
            vec![
                hand_turn(1, 0, 0, vec![What::Rooted(vec![1])], &[]),
                hand_turn(2, 1, 2, vec![What::Nobody], &[]),
                hand_turn(3, 0, 0, vec![What::Nobody], &[]),
            ],
        );
        let marks = FloorMarks::new(&m, &Geo::new(m.stage));
        assert_eq!(marks.roots, vec![(1, m.turns[0].t_one, m.turns[1].t_end)]);
        // (its shards, not the edge squares' pulse under the others)
        let at = |t: f64| {
            shown(&m, |marks, sheet, fs, _| {
                filed(&m, sheet, |fx| marks.draw_air(fx, t, fs, &[]))
            })
        };
        assert!(at(m.turns[1].t_one) > 5, "the ice shows while it holds");
        assert_eq!(
            at(m.turns[1].t_end + 0.8),
            0,
            "and is gone, its shards too, after its side's turn"
        );
    }

    /// In a Free For All a sticky whose owner is out never pops: it is not drawn from the owner's dive on (no fixture
    /// puts a sticky's owner out). Elsewhere it stays.
    #[test]
    fn a_free_for_all_sticky_goes_with_its_owner() {
        let thrown_out = Moved {
            who: 0,
            path: vec![Sq::new(0, 1)],
            end: MoveEnd::Out {
                over: Sq::new(0, 1),
                hole: false,
            },
        };
        let turns = vec![
            hand_turn(1, 0, 0, vec![What::Stuck { on: 1, dir: Dir::E }], &[]),
            hand_turn(2, 2, 2, vec![What::Moved(thrown_out)], &[(0, 2, (0, 1))]),
        ];
        let fighters = [("CORNET", 0, (0, 1)), ("TUBA", 1, (2, 1)), ("TRUMPET", 2, (1, 3))];
        let ffa = hand_made(Kind::FreeForAll, &fighters, turns.clone());
        let squads = hand_made(Kind::Squads, &fighters, turns);
        let out = ffa.turns[1].outs[0].t;
        let stuck = |m: &Match| FloorMarks::new(m, &Geo::new(m.stage)).stickies;
        assert_eq!(
            stuck(&ffa).iter().map(|s| (s.on, s.owner, s.t1)).collect::<Vec<_>>(),
            vec![(1, 0, out)]
        );
        assert_eq!(stuck(&squads)[0].t1, f64::INFINITY, "outside a Free For All it stays");
        let at = |m: &Match, t: f64| {
            shown(m, |marks, sheet, fs, cols| {
                filed(m, sheet, |fx| marks.draw_stickies(fx, t, fs, cols))
            })
        };
        assert!(at(&ffa, out - 0.5) > 20, "drawn while its owner is in");
        assert_eq!(at(&ffa, out + 0.5), 0, "not drawn once its owner is out");
        assert!(at(&squads, out + 0.5) > 20);
    }

    /// Ruling 43: over the last bar every mark (the specials' marks, skids, holes, cracks, wet squares, walls,
    /// stickies, braces, ice) fades away, so the stage behind the returning line-up card is frame 0's clean stage.
    #[test]
    fn the_stage_is_clean_again_by_the_last_bar() {
        let lit = |marks: &FloorMarks, fighters: &Fighters, n: usize, t: f64| {
            let colours = vec![[200.0; 3]; n];
            let mut sheet = Sheet::black(&marks.geo);
            marks.draw(&mut sheet, t, fighters, &colours, &colours);
            let mut fx = Fx::new(&mut sheet, &marks.geo, Vec::new());
            marks.draw_air(&mut fx, t, fighters, &[]);
            marks.draw_stickies(&mut fx, t, fighters, &colours);
            let off = fx.out.air.len() + marks.walls(t).len();
            super::super::tests::lit(&flat_sheet(&sheet, &marks.geo)) + off
        };
        let mut marked = 0;
        for (i, m) in super::super::tests::matches().iter().chain([cracking()]).enumerate() {
            let geo = Geo::new(m.stage);
            let (marks, fighters) = (FloorMarks::new(m, &geo), Fighters::new(m, &geo));
            let n = m.fighters.len();
            // (the winners stand on clean boards)
            if let Some((from, long)) = marks.swept.filter(|_| marks.holes.is_empty()) {
                assert_eq!(
                    lit(&marks, &fighters, n, from + long),
                    0,
                    "match {i}: marks round the winners"
                );
            }
            if lit(&marks, &fighters, n, marks.swept.map_or(marks.last, |s| s.0) - 1e-3) > 0 {
                marked += 1;
            }
            let clean = marks.last + CLEAN_BEATS * marks.beat;
            for t in [clean, clean + 0.5, 60.99] {
                assert_eq!(lit(&marks, &fighters, n, t), 0, "match {i}: marks at {t:.2}");
            }
        }
        assert!(marked > 10, "{marked} matches with marks before the last bar");
    }
}
