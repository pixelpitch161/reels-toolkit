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
use super::fighters::{Fighters, flash, seg};
use super::pen::Pen;
use super::places::Places;
use super::stage::{Geo, INK, LED_TOP, mix};
use crate::bold::px;
use crate::camera::V3;

const WHITE: V3 = [255.0, 255.0, 255.0];

/// A colour from its hex code.
const fn hex(h: u32) -> V3 {
    [((h >> 16) & 255) as f64, ((h >> 8) & 255) as f64, (h & 255) as f64]
}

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
    /// When the last bar starts: the marks fade from then, and the fighters have left the stage.
    last: f64,
}

/// How long before it lands a square that gives way starts to open, in beats.
const OPEN_BEATS: f64 = 0.5;

/// What a special's mark keeps of its strength as each newer mark lands.
const KEPT: f64 = 0.6;

/// The least a special's mark fades to: it stays until the last bar (XV2).
const FADED: f64 = 0.25;

/// How long the marks take to fade over the last bar, in beats.
const CLEAN_BEATS: f64 = 1.0;

impl FloorMarks {
    /// The floor's marks in the recorded match `m` on the stage `geo`.
    pub fn new(m: &Match, geo: &Geo) -> FloorMarks {
        let beat = m.clock.beat();
        let open = OPEN_BEATS * beat;
        let fell = |turn: &Turn, s: Sq| turn.falls.iter().find(|f| f.1 == s).map(|f| f.0 - open);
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
            roots: Vec::new(),
            drops: Vec::new(),
            marks: Vec::new(),
            skids: Vec::new(),
            bumps: Vec::new(),
            last: (f64::from(m.clock.bars) - 1.0) * m.clock.bar,
        };
        let places = Places::new(m);
        for (i, turn) in m.turns.iter().enumerate() {
            marks.turn(m, &places, i, turn);
        }
        marks
    }

    fn turn(&mut self, m: &Match, places: &Places, i: usize, turn: &Turn) {
        let later = &m.turns[i + 1..];
        let side_of = |f: usize| m.fighters.get(f).map_or(0, |x| x.side);
        // when a fighter leaves the stage after `t`, or the round ends
        let gone = |f: usize, t: f64| {
            later
                .iter()
                .chain(std::iter::once(turn))
                .flat_map(|x| {
                    let reset = matches!(x.play, TurnPlay::RoundCard { .. }).then_some(x.t_end);
                    x.outs.iter().filter(move |o| o.who == f).map(|o| o.t).chain(reset)
                })
                .filter(|&x| x > t)
                .fold(f64::INFINITY, f64::min)
        };
        for e in &turn.events {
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
                What::Moved(mv) if mv.end == MoveEnd::Wall => {
                    if let Some(last) = mv.path.last() {
                        self.bumps.push((f64::from(last.c), e.t + self.beat / 4.0));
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
            self.skids.push((o.over, d, o.t - self.beat / 2.0, o.who));
        }
    }

    /// The walls standing (or rising or sinking) at `t`, each with the world height it stands at among the
    /// fighters.
    pub fn walls_at(&self, t: f64) -> Vec<(f64, usize)> {
        self.walls
            .iter()
            .enumerate()
            .filter(|(_, (s, _))| t >= s.t0 - 0.1 && t < s.t1 + 0.4 && self.kept(t) > 0.0)
            .map(|(i, (s, _))| (self.geo.ball_at(f64::from(s.sq.c), f64::from(s.sq.r)).1 + 0.4, i))
            .collect()
    }

    /// Wall `i` of [`FloorMarks::walls_at`] at `t` (`wall9`): rising, standing, sinking.
    pub fn draw_wall(&self, pen: &mut Pen, i: usize, t: f64) {
        let Some(&(s, kind)) = self.walls.get(i) else { return };
        let geo = &self.geo;
        let k = geo.k();
        let (x, y) = geo.tc(f64::from(s.sq.c), f64::from(s.sq.r));
        let up = ease_out(seg(t, s.t0 - 0.1, s.t0 + 0.12)) * (1.0 - ease_in(seg(t, s.t1, s.t1 + 0.35))) * self.kept(t);
        if up <= 0.0 {
            return;
        }
        let hw = geo.cw / 2.0 - 3.0 * k;
        let base = y + geo.ch * 0.22;
        let h = 36.0 * k * up;
        let top = base - h;
        match kind {
            WallKind::Keys => {
                pen.rect(x - hw - 1.5, top - 1.5, hw * 2.0 + 3.0, h + 3.0, INK, 1.0);
                pen.rect(x - hw, top, hw * 2.0, h, hex(0xf4f2ea), 1.0);
                pen.rect(x - hw, top, hw * 2.0, 3.0 * k, WHITE, 1.0);
                pen.rect(x - 0.5, top, 1.0, h, hex(0xb8b4aa), 1.0);
                pen.rect(x - hw * 0.62, top, hw * 0.42, h * 0.56, hex(0x1a1a22), 1.0);
                pen.rect(x + hw * 0.2, top, hw * 0.42, h * 0.56, hex(0x1a1a22), 1.0);
                pen.rect(x - hw, base - 5.0 * k, hw * 2.0, 5.0 * k, hex(0xc8c4b8), 1.0);
            }
            WallKind::Strings => {
                for px in [x - hw, x + hw] {
                    pen.line((px, base), (px, top), 6.0 * k, INK, 1.0);
                    pen.line((px, base), (px, top), 3.5 * k, hex(0xa8542a), 1.0);
                }
                for i in 1..5 {
                    let xx = x - hw + f64::from(i) * hw * 2.0 / 5.0;
                    pen.line((xx, top + 2.0), (xx, base), 1.5 * k, hex(0xfff6d0), 1.0);
                }
                pen.line((x - hw - 2.0, top), (x + hw + 2.0, top), 5.0 * k, INK, 1.0);
                pen.line((x - hw - 2.0, top), (x + hw + 2.0, top), 3.0 * k, hex(0xe2b04a), 1.0);
            }
            WallKind::Pads => {
                pen.ellipse((x, base - h * 0.5), hw + 1.5, h * 0.5 + 1.5, INK, 1.0);
                pen.ellipse((x, base - h * 0.5), hw, h * 0.5, hex(0x7a5aa8), 1.0);
                pen.ellipse((x - hw * 0.3, base - h * 0.75), hw * 0.3, h * 0.12, hex(0xb89ae0), 0.8);
            }
            WallKind::Fog => {
                for j in 0..5 {
                    let (jx, jy) = (px::rnd(j, 1) - 0.5, px::rnd(j, 2));
                    let drift = dmath::sin(t * 1.3 + f64::from(j as u8) * 1.7) * 2.0 * k;
                    let r = hw * (0.45 + 0.25 * px::rnd(j, 3));
                    pen.disc(
                        (x + jx * hw * 1.2 + drift, base - h * (0.25 + 0.6 * jy)),
                        r,
                        hex(0xd8dcec),
                        0.55,
                    );
                }
            }
        }
        if t >= s.t0 && t < s.t0 + 0.4 {
            let c = pen.view().at((x, base));
            let z = pen.view().z;
            let seed = (s.sq.c as u64) * 5 + s.sq.r as u64;
            pen_chips(pen, c, t - s.t0, 6, 14.0 * k * z, seed);
        }
    }

    /// How much of the marks is left at `t`: all of it until the last bar, then fading to none over its first beat.
    fn kept(&self, t: f64) -> f64 {
        1.0 - seg(t, self.last, self.last + CLEAN_BEATS * self.beat)
    }

    /// How strong special mark `i` is at `t`, 1 at most: it keeps [`KEPT`] of its strength as each newer mark
    /// lands, never under [`FADED`].
    fn mark_strength(&self, i: usize, t: f64) -> f64 {
        let newer = self.marks.iter().skip(i + 1).filter(|m| t >= m.1);
        let kept = newer.fold(1.0, |k, m| k * (1.0 - (1.0 - KEPT) * seg(t, m.1, m.1 + 0.4)));
        kept.max(FADED)
    }

    /// The marks under the fighters at `t`: wet squares, the specials' marks, skids, drop marks, cracks, holes,
    /// braces and ice at the feet of the fighters in `fighters`; `colors` and `rings` by fighter.
    pub fn draw(&self, pen: &mut Pen, t: f64, fighters: &Fighters, colors: &[V3], rings: &[V3]) {
        let geo = &self.geo;
        let k = geo.k();
        let kept = self.kept(t);
        if kept <= 0.0 {
            return;
        }
        let col = |f: usize, of: &[V3]| of.get(f).copied().unwrap_or([200.0; 3]);
        // the specials' marks (marks11), under everything else
        for (i, &(sq, t0, f)) in self.marks.iter().enumerate().filter(|(_, m)| t >= m.1) {
            let a = seg(t, t0, t0 + 0.4) * self.mark_strength(i, t) * kept;
            let (x, y) = geo.tc(f64::from(sq.c), f64::from(sq.r));
            let sy = geo.ch / geo.cw;
            let c = col(f, colors);
            let pts: Vec<(f64, f64)> = (0..24)
                .map(|i| {
                    let r = if i % 2 == 1 {
                        26.0
                    } else {
                        64.0 + 10.0 * dmath::sin(f64::from(i) * 2.7)
                    } * k;
                    let an = f64::from(i) * dmath::TAU / 24.0;
                    (x + dmath::cos(an) * r, y + dmath::sin(an) * r * sy)
                })
                .collect();
            pen.poly(&pts, c, 0.22 * a);
            pen.ellipse((x, y), 30.0 * k, 30.0 * k * sy, mix(c, WHITE, 0.2), 0.12 * a);
            for i in 0..16 {
                let an = f64::from(i) * 2.4;
                let r = (20.0 + f64::from(i * 37 % 50)) * k;
                let dot = if i % 3 == 0 { WHITE } else { c };
                pen.disc(
                    (x + dmath::cos(an) * r, y + dmath::sin(an) * r * sy),
                    2.2 * k,
                    dot,
                    0.5 * a,
                );
            }
        }
        for s in self.wet.iter().filter(|s| t >= s.t0 && t <= s.t1 + 0.4) {
            let a = seg(t, s.t0, s.t0 + 0.25) * (1.0 - seg(t, s.t1, s.t1 + 0.4)) * kept;
            let (x, y, w, h) = geo.sq_rect(f64::from(s.sq.c), f64::from(s.sq.r), 2.0);
            let sh = (t * 0.6 + f64::from(s.sq.c) * 0.37 + f64::from(s.sq.r) * 0.21).rem_euclid(1.0);
            pen.rrect(x, y, w, h, 4.0 * k, hex(0x3ab8ff), 0.45 * a);
            pen.line(
                (x + w * (0.12 + 0.45 * sh), y + h * 0.32),
                (x + w * (0.36 + 0.45 * sh), y + h * 0.32),
                2.0 * k,
                hex(0xe8f8ff),
                0.8 * a,
            );
            pen.line(
                (x + w * 0.22, y + h * 0.7),
                (x + w * 0.44, y + h * 0.7),
                1.5 * k,
                hex(0xe8f8ff),
                0.5 * a,
            );
        }
        for &(sq, d, t0, f) in self.skids.iter().filter(|s| t >= s.2) {
            let a = seg(t, t0, t0 + 0.3) * kept;
            let (x, y) = geo.tc(f64::from(sq.c), f64::from(sq.r));
            let (dx, dy) = (f64::from(d.dc), f64::from(d.dr));
            let (px, py) = (-dy, dx);
            let at = |along: f64, side: f64| {
                (
                    x + dx * geo.cw * along + px * side * k,
                    y + dy * geo.ch * along + py * side * 0.7 * k,
                )
            };
            pen.poly(
                &[at(-0.1, -3.0), at(-0.1, 3.0), at(0.49, 11.0), at(0.49, -11.0)],
                [0.0; 3],
                0.28 * a,
            );
            for sd in [-5.0, 5.0] {
                pen.line(at(-0.05, sd * 0.5), at(0.48, sd * 1.4), 1.8 * k, hex(0x0a0a10), 0.6 * a);
            }
            pen.line(at(0.49, -10.0), at(0.49, 10.0), 3.0 * k, col(f, rings), 0.9 * a);
        }
        for &(s, f) in self.drops.iter().filter(|d| t >= d.0.t0 && t < d.0.t1) {
            let (x, y) = geo.tc(f64::from(s.sq.c), f64::from(s.sq.r));
            let pulse = 0.5 + 0.5 * dmath::sin(t * 12.0);
            let c = col(f, rings);
            let sy = geo.ch / geo.cw;
            pen.ellipse(
                (x, y),
                geo.cw * 0.42,
                geo.cw * 0.42 * sy,
                c,
                (0.18 + 0.12 * pulse) * kept,
            );
            for i in 0..4 {
                let an = f64::from(i) * dmath::TAU / 4.0 + dmath::PI / 4.0;
                let (r0, r1) = (geo.cw * 0.18, geo.cw * 0.4);
                pen.line(
                    (x + dmath::cos(an) * r0, y + dmath::sin(an) * r0 * sy),
                    (x + dmath::cos(an) * r1, y + dmath::sin(an) * r1 * sy),
                    2.4 * k,
                    c,
                    0.9 * kept,
                );
            }
        }
        for s in self.cracks.iter().filter(|s| t >= s.t0 && t < s.t1) {
            let (x, y, w, h) = geo.sq_rect(f64::from(s.sq.c), f64::from(s.sq.r), 3.0);
            let grow = seg(t, s.t0, s.t0 + 0.25);
            let late = if s.t1.is_finite() {
                seg(t, s.t1 - 1.8, s.t1)
            } else {
                0.0
            };
            let shake = late * dmath::sin(t * 60.0) * 1.6 * k;
            let (cx, cy) = (x + w / 2.0 + shake, y + h / 2.0);
            let seed = |a: i8, b: i8| (i64::from(a) * 7 + i64::from(b)).unsigned_abs();
            for i in 0..6u64 {
                let an = i as f64 * dmath::TAU / 6.0 + px::rnd(seed(s.sq.c, s.sq.r), i) * 0.7;
                let len = w * 0.5 * grow * (0.55 + 0.45 * px::rnd(seed(s.sq.r, s.sq.c) + 99, i));
                let mid = (
                    cx + dmath::cos(an + 0.35) * len * 0.5,
                    cy + dmath::sin(an + 0.35) * len * 0.4,
                );
                let end = (cx + dmath::cos(an) * len, cy + dmath::sin(an) * len * 0.8);
                pen.line((cx, cy), mid, 2.4 * k, INK, 0.92 * kept);
                pen.line(mid, end, 2.4 * k, INK, 0.92 * kept);
            }
            let edge = 0.55 + 0.45 * late * (0.5 + 0.5 * dmath::sin(t * 20.0));
            outline(pen, (x, y, w, h), 2.2 * k, hex(0xff4a3a), edge * kept);
        }
        for s in self.holes.iter().filter(|s| t >= s.t0 && t < s.t1) {
            let (x, y, w, h) = geo.sq_rect(f64::from(s.sq.c), f64::from(s.sq.r), 1.0);
            let u = ease_out(seg(t, s.t0, s.t0 + 0.18));
            pen.rect(
                x + w * 0.5 * (1.0 - u),
                y + h * 0.5 * (1.0 - u),
                w * u,
                h * u,
                hex(0x05030a),
                kept,
            );
            pen.rect(x, y, w, 4.0 * k * u, [0.0; 3], kept);
            pen.rect(x, y + h - 2.0 * k, w, 2.0 * k * u, hex(0x3a3040), 0.8 * kept);
            if t - s.t0 < 0.6 {
                let c = pen.view().at((x + w / 2.0, y + h / 2.0));
                let z = pen.view().z;
                let seed = (s.sq.c as u64) * 13 + s.sq.r as u64;
                pen_chips(pen, c, t - s.t0, 10, 30.0 * k * z, seed);
            }
        }
        // at the fighters' feet: braces (the kit's brace) and ice
        for &(f, t0, _) in self.braces.iter().filter(|b| t >= b.1 && t < b.2 && t < self.last) {
            let Some(((x, y), r)) = fighters.ball(f, t) else {
                continue;
            };
            let u = seg(t, t0, t0 + 0.25);
            let c = col(f, rings);
            pen.ellipse((x, y + r * 0.8), r * 1.5 * u, r * 0.55 * u, c, 0.35);
            for i in 0..4 {
                let an = f64::from(i) * dmath::TAU / 4.0 + 0.6;
                pen.line(
                    (x + dmath::cos(an) * r * 0.9, y + r * 0.75 + dmath::sin(an) * 4.0 * k),
                    (
                        x + dmath::cos(an) * r * 1.5 * u,
                        y + r * 0.85 + dmath::sin(an) * 8.0 * k * u,
                    ),
                    3.0 * k,
                    c,
                    0.9,
                );
            }
        }
        for &(f, t0, t1) in self.roots.iter().filter(|b| t >= b.1 && t < b.2 + 0.3 && t < self.last) {
            let Some(((x, y), r)) = fighters.ball(f, t) else {
                continue;
            };
            let a = seg(t, t0, t0 + 0.25) * (1.0 - seg(t, t1, t1 + 0.3));
            let ice = hex(0xbfeaff);
            pen.ellipse((x, y + r * 0.85), r * 1.25, r * 0.42, ice, 0.55 * a);
            for i in 0..5 {
                let sx = x + (f64::from(i) - 2.0) * r * 0.45;
                let tall = r * (0.35 + 0.25 * px::rnd(f as u64, i as u64));
                pen.poly(
                    &[
                        (sx - 3.0 * k, y + r * 0.9),
                        (sx, y + r * 0.9 - tall),
                        (sx + 3.0 * k, y + r * 0.9),
                    ],
                    mix(ice, WHITE, 0.4),
                    0.85 * a,
                );
            }
        }
    }

    /// The sticky charges on the fighters at `t`, over their balls: a charge in its owner's `rings` colour on
    /// the side it was struck from, with an arrow the way it will send them.
    pub fn draw_stickies(&self, pen: &mut Pen, t: f64, fighters: &Fighters, rings: &[V3]) {
        let k = self.geo.k();
        // on the fighters while they stand on the stage, until the line-up card takes them back
        for s in self.stickies.iter().filter(|s| t >= s.t0 && t < s.t1 && t < self.last) {
            let Some(((x, y), r)) = fighters.ball(s.on, t) else {
                continue;
            };
            let (dx, dy) = (f64::from(s.dir.dc), f64::from(s.dir.dr));
            let n = (dx * dx + dy * dy).sqrt().max(1.0);
            let (dx, dy) = (dx / n, dy / n);
            let c = rings.get(s.owner).copied().unwrap_or([200.0; 3]);
            let pulse = 0.85 + 0.15 * dmath::sin(t * 12.0);
            let at = (x - dx * r * 0.8, y - dy * r * 0.8);
            pen.disc(at, 6.0 * k * pulse + 1.2, INK, 1.0);
            pen.disc(at, 6.0 * k * pulse, c, 1.0);
            pen.disc((at.0 - 1.5 * k, at.1 - 1.5 * k), 1.8 * k, WHITE, 0.8);
            let tip = (x + dx * (r + 12.0 * k), y + dy * (r + 12.0 * k));
            let tail = (x + dx * (r + 3.0 * k), y + dy * (r + 3.0 * k));
            pen.line(tail, tip, 3.0 * k, c, 0.8 * pulse);
            let (lx, ly) = (-dy, dx);
            pen.poly(
                &[
                    (tip.0 + dx * 5.0 * k, tip.1 + dy * 5.0 * k),
                    (tip.0 + lx * 4.0 * k, tip.1 + ly * 4.0 * k),
                    (tip.0 - lx * 4.0 * k, tip.1 - ly * 4.0 * k),
                ],
                c,
                0.8 * pulse,
            );
        }
    }

    /// The LED wall flashing where a fighter was pushed into it (JB1), at `t`.
    pub fn draw_bumps(&self, pen: &mut Pen, t: f64) {
        let geo = &self.geo;
        for &(c, t0) in &self.bumps {
            let f = flash(t, t0, 0.45);
            if f <= 0.0 {
                continue;
            }
            let x = geo.tc(c, 0.0).0;
            let (top, bottom) = (LED_TOP, geo.led_bottom());
            let w = geo.cw * 1.6;
            pen.rrect(x - w / 2.0, top, w, bottom - top, 4.0, WHITE, 0.55 * f);
            pen.rect(46.0, top, 268.0, bottom - top, WHITE, 0.12 * f);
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

/// The outline of the rectangle `(x, y, w, h)`, `w` wide.
fn outline(pen: &mut Pen, (x, y, w, h): (f64, f64, f64, f64), sw: f64, col: V3, a: f64) {
    for (p, q) in [
        ((x, y), (x + w, y)),
        ((x + w, y), (x + w, y + h)),
        ((x + w, y + h), (x, y + h)),
        ((x, y + h), (x, y)),
    ] {
        pen.line(p, q, sw, col, a);
    }
}

/// Chips flying from the picture point `c` (the pen's own picture, not the world), `age` after they were struck.
fn pen_chips(pen: &mut Pen, c: (f64, f64), age: f64, n: u64, reach: f64, seed: u64) {
    pen.raw(|s| px::chips(s, c, age, 0.5, n, reach, seed, hex(0x8a7a6a)));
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
    use super::super::pen::View;
    use super::super::tests::{cracking, hand_made, hand_turn};
    use super::*;
    use crate::img::{Img, Rgb8};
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
        // a hole, once open, is drawn dark at every later turn's end and until the last bar
        let ends: Vec<f64> = m
            .turns
            .iter()
            .map(|t| t.t_end - 1e-6)
            .chain([marks.last - 1e-6])
            .filter(|&t| t < marks.last)
            .collect();
        let colours = vec![[200.0; 3]; m.fighters.len()];
        for &(t0, sq) in &falls {
            for &t in ends.iter().filter(|&&t| t > t0 + 0.2) {
                let mut img: Rgb8 = Img::new(360, 640, 3);
                marks.draw(
                    &mut Pen::new(&mut img, View::frame(180.0, 320.0, 1.0)),
                    t,
                    &fighters,
                    &colours,
                    &colours,
                );
                let (x, y) = geo.tc(f64::from(sq.c), f64::from(sq.r));
                assert_eq!(img.px(x as usize, y as usize), &[5, 3, 10], "hole {sq:?} at {t:.2}");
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

    /// What `draw` lights at `t` on a black frame of the whole stage: the pixels lit.
    fn lit(m: &Match, draw: impl Fn(&FloorMarks, &mut Pen, &Fighters, &[V3])) -> usize {
        let geo = Geo::new(m.stage);
        let (marks, fs) = (FloorMarks::new(m, &geo), Fighters::new(m, &geo));
        let mut img: Rgb8 = Img::new(360, 640, 3);
        let cols: Vec<V3> = (0..m.fighters.len()).map(|_| [200.0; 3]).collect();
        let mut pen = Pen::new(&mut img, View::frame(180.0, 320.0, 1.0));
        draw(&marks, &mut pen, &fs, &cols);
        img.data.chunks(3).filter(|p| p.iter().any(|&v| v > 0)).count()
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
        let at = |t: f64| lit(&m, |marks, pen, fs, cols| marks.draw(pen, t, fs, cols, cols));
        assert!(at(m.turns[1].t_one) > 50, "the ice shows while it holds");
        assert_eq!(at(m.turns[1].t_end + 0.5), 0, "and is gone after its side's turn");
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
        let at = |m: &Match, t: f64| lit(m, |marks, pen, fs, cols| marks.draw_stickies(pen, t, fs, cols));
        assert!(at(&ffa, out - 0.5) > 20, "drawn while its owner is in");
        assert_eq!(at(&ffa, out + 0.5), 0, "not drawn once its owner is out");
        assert!(at(&squads, out + 0.5) > 20);
    }

    /// Ruling 43: over the last bar every mark (the specials' marks, skids, holes, cracks, wet squares, walls,
    /// stickies, braces, ice) fades away, so the stage behind the returning line-up card is frame 0's clean stage.
    #[test]
    fn the_stage_is_clean_again_by_the_last_bar() {
        let lit = |marks: &FloorMarks, fighters: &Fighters, n: usize, t: f64| {
            let mut img: Rgb8 = Img::new(360, 640, 3);
            let colours = vec![[200.0; 3]; n];
            let mut pen = Pen::new(&mut img, View::frame(180.0, 320.0, 1.0));
            marks.draw(&mut pen, t, fighters, &colours, &colours);
            marks.draw_stickies(&mut pen, t, fighters, &colours);
            for (_, i) in marks.walls_at(t) {
                marks.draw_wall(&mut pen, i, t);
            }
            img.data.chunks(3).filter(|p| p.iter().any(|&v| v > 0)).count()
        };
        let mut marked = 0;
        for (i, m) in super::super::tests::matches().iter().chain([cracking()]).enumerate() {
            let geo = Geo::new(m.stage);
            let (marks, fighters) = (FloorMarks::new(m, &geo), Fighters::new(m, &geo));
            let n = m.fighters.len();
            if lit(&marks, &fighters, n, marks.last - 1e-3) > 0 {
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
