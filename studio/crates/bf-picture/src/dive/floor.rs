//! What the fight does to the stage's floor: squares that crack, break open and close again, walls that rise and sink,
//! wet squares, the marks that say where something falls, and what blows leave behind: the scrapes of a slide, the burnt
//! boards of a special, and the LED wall flashing where somebody is thrown into it.
//!
//! What stands, lies and gapes where, and when to the moment, is the cue sheet's ([`super::cue::Extras`]); what happens in
//! a turn is in its acts. Over the last bar all of it fades, so the stage behind the returning line-up card is the first
//! frame's clean stage again and the video loops. Every time here is the picture's time.

use bf_core::dmath;

use super::cue::{Act, Cues, Did, Dir, Plays, Sq, Wall, WallKind};
use super::fighters::flash;
use super::fx::{DUST, Fx, MID, Place, Tool, along, behind, polar, seg, up};
use super::geo::Geo;
use super::pen::{INK, Pen, mix};
use super::powers::slide_s;
use super::sheet::Sheet;
use crate::bold::px::rnd;
use crate::boxlook::Solid;
use crate::camera::V3;

const WHITE: V3 = [255.0, 255.0, 255.0];

/// Something on square `sq` from `t0` until `t1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    /// The square.
    pub sq: Sq,
    /// When it comes.
    pub t0: f64,
    /// When it goes.
    pub t1: f64,
}

/// Everything the fight does to the floor, worked out once.
#[derive(Clone, Debug, PartialEq)]
pub struct FloorMarks {
    geo: Geo,
    beat: f64,
    /// Broken squares, by when each is open.
    holes: Vec<Span>,
    wet: Vec<Span>,
    walls: Vec<Wall>,
    pipes: Vec<Pipe>,
    /// Squares something is about to fall on, and by whom.
    drops: Vec<(Span, usize)>,
    /// The specials' marks: where, from when, whose.
    marks: Vec<(Sq, f64, usize)>,
    /// Thrown into the LED wall: the column, when.
    bumps: Vec<(f64, f64)>,
    /// The scrapes a push leaves in the boards: the squares slid over, from when, how long the slide took.
    scrapes: Vec<(Vec<Sq>, f64, f64)>,
    /// Slid into a wall: the wall's square, what it is, the way, when.
    knocks: Vec<(Sq, WallKind, Dir, f64)>,
    /// When the last bar starts: the marks fade from then, and the fighters have left the stage.
    last: f64,
    /// When the marks fade for the winners' close-up, and how long that takes.
    swept: Option<(f64, f64)>,
}

/// The Contrabassoon's pipe lying over squares in a row.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pipe {
    /// Its first square and its last one.
    ends: (Sq, Sq),
    /// Its way from the first to the last.
    dir: Dir,
    /// From when until when it lies there.
    t: (f64, f64),
}

/// How long before it opens a square cracks, how long it takes to break open, and to close, seconds.
const CRACKS: f64 = 0.45;
const OPENS: f64 = 0.18;
const CLOSES: f64 = 0.40;

/// How long the crack over a square that has closed again takes to go, seconds.
const HEALS: f64 = 0.9;

/// How long a wall takes to rise out of the boards, and to sink, seconds.
const RISES: f64 = 0.15;
const SINKS: f64 = 0.35;

/// How long before something falls on it a square is marked, in beats.
const AIMED: f64 = 1.5;

/// What a special's mark keeps of its strength as each newer mark lands.
const KEPT: f64 = 0.6;

/// The least a special's mark fades to: it stays until the last bar.
const FADED: f64 = 0.25;

/// How long the marks take to fade over the last bar, in beats.
const CLEAN_BEATS: f64 = 1.0;

/// How long after the K.O. they start to fade for the winners' close-up, and how long that takes, seconds.
const SWEPT: (f64, f64) = (0.7, 1.8);

impl FloorMarks {
    /// What the fight of `cues` does to the floor of the stage `geo`.
    pub fn new(cues: &Cues, geo: &Geo) -> FloorMarks {
        let of = |all: &[(f64, f64, Sq)]| -> Vec<Span> {
            let on = all.iter().filter(|h| h.1 > h.0 && geo.on(h.2.c.into(), h.2.r.into()));
            on.map(|&(t0, t1, sq)| Span { sq, t0, t1 }).collect()
        };
        let x = &cues.extras;
        let mut marks = FloorMarks {
            geo: *geo,
            beat: cues.beat(),
            holes: of(&x.holes),
            wet: of(&x.wet),
            walls: x.walls.iter().filter(|w| w.t.1 > w.t.0).copied().collect(),
            pipes: Vec::new(),
            drops: Vec::new(),
            marks: Vec::new(),
            bumps: Vec::new(),
            scrapes: Vec::new(),
            knocks: Vec::new(),
            last: (f64::from(cues.clock.bars) - 1.0) * cues.clock.bar,
            swept: None,
        };
        marks.pipes = (marks.walls.iter()).filter_map(|w| marks.pipe_from(w)).collect();
        let ko = cues.ko().map(|o| o.lands);
        marks.swept = ko
            .filter(|k| k + SWEPT.0 + SWEPT.1 < marks.last)
            .map(|k| (k + SWEPT.0, SWEPT.1));
        for act in &cues.acts {
            marks.act(act);
        }
        marks
    }

    /// The pipe that starts with wall `w`, if it is one's first square.
    fn pipe_from(&self, w: &Wall) -> Option<Pipe> {
        let WallKind::Pipe(dir) = w.of else { return None };
        let on = |sq: Sq| self.walls.contains(&Wall { sq, ..*w });
        let step = |q: Sq, by: i8| Sq::new(q.c + by * dir.dc(), q.r + by * dir.dr());
        if on(step(w.sq, -1)) {
            return None;
        }
        let mut last = w.sq;
        while on(step(last, 1)) {
            last = step(last, 1);
        }
        Some(Pipe {
            ends: (w.sq, last),
            dir,
            t: w.t,
        })
    }

    /// What `act` leaves on the floor.
    fn act(&mut self, act: &Act) {
        for d in &act.does {
            match &d.what {
                Did::Marked(sqs) => {
                    for (i, &sq) in sqs.iter().enumerate() {
                        let lands = d.t + i as f64 * self.beat;
                        let span = Span {
                            sq,
                            t0: (lands - AIMED * self.beat).max(act.t_start),
                            t1: lands,
                        };
                        self.drops.push((span, act.who));
                    }
                }
                Did::Hit { path, wall, .. } if path.len() > 1 || *wall => {
                    let slide = slide_s(path.len(), self.beat);
                    let Some(&last) = path.last() else { continue };
                    if *wall {
                        self.bumps.push((f64::from(last.c), d.t + slide));
                    }
                    // stopped by a wall in its way
                    if let [.., a, b] = path.as_slice()
                        && let Some(dir) = Dir::ALL
                            .into_iter()
                            .find(|w| a.c + w.dc() == b.c && a.r + w.dr() == b.r)
                    {
                        let next = Sq::new(last.c + dir.dc(), last.r + dir.dr());
                        let there = |w: &&Wall| w.sq == next && w.t.0 < d.t && w.t.1 > d.t;
                        if let Some(w) = self.walls.iter().find(there) {
                            self.knocks.push((next, w.of, dir, d.t + slide));
                        }
                    }
                    if path.len() > 1 {
                        self.scrapes.push((path.clone(), d.t, slide));
                    }
                }
                _ => {}
            }
        }
        if let (Plays::Special { .. }, Some(sq)) = (act.plays, struck_at(act)) {
            self.marks.push((sq, act.t_one, act.who));
        }
    }

    /// The walls standing (or rising or sinking) at `t` between the fighters, as solid blocks. A pipe is no block: it is
    /// [`FloorMarks::draw_air`]'s.
    pub fn walls(&self, t: f64) -> Vec<Solid> {
        let there = |w: &&Wall| w.of == WallKind::Keys && self.up(w.t, t) > 0.02;
        self.walls
            .iter()
            .filter(there)
            .flat_map(|w| {
                // side by side they are one wall: along its row, or from the back to the front
                let beside = |dc: i8, dr: i8| {
                    let sq = Sq::new(w.sq.c + dc, w.sq.r + dr);
                    self.walls.contains(&Wall { sq, ..*w })
                };
                let across = beside(-1, 0) || beside(1, 0) || !(beside(0, -1) || beside(0, 1));
                let joined = match across {
                    true => (beside(-1, 0), beside(1, 0)),
                    false => (beside(0, -1), beside(0, 1)),
                };
                keys(self.wall_at(w.sq, across), across, joined, KEYS_H * self.up(w.t, t))
            })
            .collect()
    }

    /// How far a wall that stands over the times `on` is up at `t`: 1 from the first on until the second.
    fn up(&self, on: (f64, f64), t: f64) -> f64 {
        let down = seg(t, on.1, on.1 + SINKS);
        ease_out(seg(t, on.0 - RISES, on.0)) * (1.0 - down * down) * self.kept(t)
    }

    /// The floor point a wall on square `sq` stands at: one along its row in front of the square's middle, so it hides
    /// nothing of the ring of whoever stands behind it.
    fn wall_at(&self, sq: Sq, across: bool) -> (f64, f64) {
        let (x, y) = self.mid(sq);
        (x, y + if across { 14.0 } else { 0.0 })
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

    /// What lies on the boards at `t`, under the fighters and lit as the boards are, on the stage's `sheet`: scrapes, wet
    /// squares, the specials' marks, where something is about to fall, cracks and holes; `colors` and `rings` by fighter.
    /// What stands up off the boards is [`FloorMarks::draw_air`]'s.
    pub fn draw(&self, sheet: &mut Sheet, t: f64, colors: &[V3], rings: &[V3]) {
        let kept = self.kept(t);
        if self.there(t) <= 0.0 {
            return;
        }
        let col = |f: usize, of: &[V3]| of.get(f).copied().unwrap_or([200.0; 3]);
        // the specials' marks, under everything else
        for (i, &(sq, t0, f)) in self.marks.iter().enumerate().filter(|(_, m)| t >= m.1) {
            let a = seg(t, t0, t0 + 0.4) * self.mark_strength(i, t) * kept;
            burnt(sheet, self.mid(sq), col(f, colors), a, i as u64 * 7 + 3);
        }
        for (i, (path, t0, slide)) in self.scrapes.iter().enumerate().filter(|(_, s)| t >= s.1) {
            let newer = self.scrapes.iter().skip(i + 1).filter(|s| t >= s.1).count().min(20) as i32;
            let worn = (0..newer).fold(1.0f64, |k, _| k * 0.84).max(0.22);
            self.scrape(sheet, path, ease_out(seg(t, *t0, t0 + slide)), worn * kept, i as u64);
        }
        for s in self.wet.iter().filter(|s| t >= s.t0 && t <= s.t1 + 0.4) {
            let a = seg(t, s.t0, s.t0 + 0.25) * (1.0 - seg(t, s.t1, s.t1 + 0.4)) * kept;
            let is_wet = |q: Sq| self.wet.iter().any(|w| w.sq == q && t >= w.t0 && t <= w.t1);
            puddle(sheet, self.corner(s.sq), beside(s.sq, is_wet), a, t);
        }
        for &(s, f) in self.drops.iter().filter(|d| t >= d.0.t0 && t < d.0.t1) {
            let a = seg(t, s.t0, s.t0 + 0.2) * kept;
            aim(sheet, self.mid(s.sq), col(f, rings), a, t);
        }
        for s in &self.holes {
            // it cracks, louder and louder, until it gives way; the last of it is seen for a while where it has closed
            let late = seg(t, s.t0 - CRACKS, s.t0);
            let healed = seg(t, s.t1 + CLOSES, s.t1 + CLOSES + HEALS);
            if t >= s.t0 - CRACKS && t < s.t0 {
                let shake = late * dmath::sin(t * 60.0) * 2.4;
                crack(sheet, self.mid(s.sq), seg(late, 0.0, 0.6), late, shake, kept);
            } else if t >= s.t1 + CLOSES && healed < 1.0 {
                crack(sheet, self.mid(s.sq), 1.0, 0.0, 0.0, 0.7 * (1.0 - healed) * kept);
            }
        }
        let open: Vec<&Span> = self.gaping(t).collect();
        let whole = |s: &Span| t >= s.t0 + OPENS && t < s.t1;
        let runs_on = |s: &Span| beside(s.sq, |q| open.iter().any(|o| o.sq == q && whole(o)));
        for s in &open {
            // it breaks open from its middle; it closes like a door, from both sides
            let u = ease_out(seg(t, s.t0, s.t0 + OPENS));
            let shut = ease_out(seg(t, s.t1, s.t1 + CLOSES));
            let edge = if self.on_bridge(s.sq) {
                TORN.1
            } else {
                [152.0, 134.0, 164.0]
            };
            hole(
                sheet,
                self.corner(s.sq),
                (u * (1.0 - shut), u),
                runs_on(s),
                edge,
                self.there(t),
            );
        }
        for s in open.iter().filter(|s| whole(s)) {
            match self.on_bridge(s.sq) {
                true => torn(sheet, self.corner(s.sq), runs_on(s), self.there(t)),
                false => under(sheet, self.corner(s.sq), runs_on(s), self.there(t)),
            }
        }
        sheet.open = self.open(t);
    }

    /// The holes that gape at `t`, from the moment one breaks open until it has closed.
    fn gaping(&self, t: f64) -> impl Iterator<Item = &Span> {
        self.holes.iter().filter(move |s| t >= s.t0 && t < s.t1 + CLOSES)
    }

    fn on_bridge(&self, q: Sq) -> bool {
        self.geo.is_bridge(q.c.into(), q.r.into())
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
    pub fn open(&self, t: f64) -> Vec<(f64, f64)> {
        self.gaping(t).map(|s| self.corner(s.sq)).collect()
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

    /// What of the marks stands off the boards at `t`: the dust shaken out of a square about to give way, the splinters as
    /// it goes, the walls' dust and chips, the pipes, and the stars where somebody slides into a wall.
    pub fn draw_air(&self, fx: &mut Fx, t: f64) {
        let kept = self.kept(t);
        if kept <= 0.0 {
            return;
        }
        for s in &self.holes {
            let (at, seed) = (self.mid(s.sq), s.sq.c as u64 * 13 + s.sq.r as u64);
            let (late, age) = (seg(t, s.t0 - CRACKS, s.t0), t - s.t0);
            let chip = if self.on_bridge(s.sq) { TORN.1 } else { BOARD_CHIP };
            if late > 0.0 && age < 0.0 {
                fx.chips(up(at, 4.0), None, age + CRACKS, 0.5, 6, 150.0, chip, seed);
                // little puffs jump out of the cracks, faster and faster
                for i in 0..5u64 {
                    let u = ((age + CRACKS) * 2.6 + rnd(seed, i)).fract();
                    if late * 5.0 > i as f64 + 0.4 {
                        let p = polar(at, i as f64 * 2.4 + rnd(seed, 9 + i), 14.0 + 24.0 * rnd(seed, 20 + i));
                        fx.puff(up(p, 6.0 + 22.0 * u), 11.0, DUST, u, seed + i);
                    }
                }
            }
            if (0.0..0.9).contains(&age) {
                fx.chips(up(at, 10.0), None, age, 0.9, 16, 280.0, chip, seed);
                fx.dust(at, 66.0, seg(age, 0.0, 0.7), seed);
                for i in 0..3u64 {
                    let p = polar(at, i as f64 * 2.1, 18.0);
                    fx.puff(up(p, 14.0 + 60.0 * age), 34.0, DUST, seg(age, 0.0, 0.7), seed + i);
                }
            }
            let shut = t - s.t1 - 0.6 * CLOSES;
            if (0.0..0.5).contains(&shut) {
                fx.dust(at, 56.0, seg(shut, 0.0, 0.5), seed + 5);
            }
        }
        for w in self.walls.iter().filter(|w| w.of == WallKind::Keys) {
            let (at, seed) = (self.wall_at(w.sq, true), w.sq.c as u64 * 19 + w.sq.r as u64);
            let (rise, sink) = (t - w.t.0 + RISES, t - w.t.1);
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
            let foot = up((at.0, at.1 + 18.0), 6.0);
            fx.chips(
                foot,
                Some(dmath::PI / 2.0),
                rise - 0.04,
                0.5,
                6,
                170.0,
                BOARD_CHIP,
                seed,
            );
        }
        for p in &self.pipes {
            self.pipe(fx, p, t);
        }
        for &(sq, kind, d, t0) in &self.knocks {
            let age = t - t0;
            let d = dmath::atan2(f64::from(d.dr()), f64::from(d.dc()));
            let at = up(polar(self.wall_at(sq, true), d, -18.0), 30.0);
            let [body, edge] = palette(kind);
            fx.star(behind(at, -6.0), 34.0, edge, age, 7);
            fx.chips(at, Some(d + dmath::PI), age, 0.7, 7, 220.0, body, 3 + sq.c as u64);
            fx.chips(at, Some(d + dmath::PI), age, 0.7, 4, 250.0, edge, 9 + sq.r as u64);
            fx.flash(at, edge, 1.2, 60.0, age);
        }
    }

    /// The pipe `p` at `t`: it is laid down from above, a ring of steel at every joint and its keys along its back, and
    /// goes into the boards when its time is up.
    fn pipe(&self, fx: &mut Fx, p: &Pipe, t: f64) {
        const FALLS: f64 = 0.22;
        let gone = seg(t, p.t.1, p.t.1 + SINKS);
        let there = (1.0 - gone * gone) * self.kept(t);
        if t < p.t.0 - FALLS || there <= 0.05 {
            return;
        }
        let across = p.dir.dr() == 0;
        let (a, b) = (self.wall_at(p.ends.0, across), self.wall_at(p.ends.1, across));
        let ang = dmath::atan2(f64::from(p.dir.dr()), f64::from(p.dir.dc()));
        // (its rounded ends reach a little further than its line does)
        let (a, b) = (polar(a, ang, -30.0), polar(b, ang, 30.0));
        let long = dmath::hypot(b.0 - a.0, b.1 - a.1);
        let left = 1.0 - seg(t, p.t.0 - FALLS, p.t.0);
        let (r, lift) = (PIPE_R * there, 190.0 * left * left);
        let at = |d: f64, h: f64| up(polar(a, ang, d), h * there + lift);
        let [wood, steel] = palette(WallKind::Pipe(p.dir));
        let n = (long / 34.0).ceil().max(1.0);
        let tube: Vec<_> = (0..=n as u32)
            .map(|i| (at(long * f64::from(i) / n, PIPE_R), r))
            .collect();
        fx.pipe(&tube, wood, 0.12);
        // a rod along its back
        let rod = [8.0, long - 8.0].map(|d| (at(d, 2.0 * PIPE_R + 3.0), 2.6 * there));
        fx.pipe(&rod, steel, 0.2);
        // what is on it faces the camera: a ring round it where its joints are, at both ends and between the squares, and
        // two keys on every square
        let (cos, sin) = (dmath::cos(ang), dmath::sin(ang));
        let wide = (0.5 * cos * cos + sin * sin).sqrt();
        let page = |d: f64, out: f64| {
            let (x, y, h) = at(d, PIPE_R);
            Place {
                at: (x, y + 0.7 * out * there, h + 0.7 * out * there),
                x: (cos, sin, 0.0),
                y: (sin / wide * 0.71, -cos / wide * 0.71, cos / wide * 0.71),
            }
        };
        let squares = (long / (Geo::SQ * dmath::hypot(p.dir.dc().into(), p.dir.dr().into()))).round();
        let part = long / (squares + 1.0).max(1.0);
        for i in 0..=squares as u32 + 1 {
            let (d, w, r) = (part * f64::from(i), 5.5 * there, 1.14 * r);
            let mut ring = Tool::new(page(d, PIPE_R));
            ring.slab(&[(-w, -r), (w, -r), (w, r), (-w, r)], steel).metal();
            fx.tool(ring);
        }
        for i in 0..=squares as u32 {
            for off in [0.33, 0.67] {
                let mut key = Tool::new(page(part * (f64::from(i) + off), PIPE_R + 5.0));
                key.dot((0.0, 0.0), 7.0 * there, mix(steel, INK, 0.12)).metal();
                fx.tool(key);
            }
        }
        // dust where it comes down, and as it goes
        for (k, age) in [t - p.t.0, t - p.t.1].into_iter().enumerate() {
            let u = seg(age, 0.0, 0.55);
            if u > 0.0 && u < 1.0 {
                for i in 0..(3 * squares as u64 + 3) {
                    let d = long * (i as f64 + 0.5) / (3.0 * squares + 3.0);
                    let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let q = polar(polar(a, ang, d), ang + dmath::PI / 2.0, side * (18.0 + 16.0 * u));
                    fx.puff(up(q, 6.0 + 8.0 * u), 20.0, DUST, u, i + 50 * k as u64);
                }
            }
        }
        if t >= p.t.0 {
            fx.flash(up(along(a, b, 0.5), 40.0), steel, 0.9, 0.6 * long, t - p.t.0);
        }
    }

    /// The LED wall flashing where a fighter was thrown into it at `t`: on the wall's own page, `size`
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
}

/// Which of the squares beside `q` are `so`: left, right, back, front.
fn beside(q: Sq, so: impl Fn(Sq) -> bool) -> [bool; 4] {
    [(-1, 0), (1, 0), (0, -1), (0, 1)].map(|(dc, dr)| so(Sq::new(q.c + dc, q.r + dr)))
}

/// Where a special's mark goes: where its first hit found somebody, else where something of it first came down, else where
/// its fighter struck from.
fn struck_at(act: &Act) -> Option<Sq> {
    let hit = act.does.iter().find_map(|d| match &d.what {
        Did::Hit { who, path, .. } | Did::Threw { who, path } if *who != act.who => path.first().copied(),
        _ => None,
    });
    let left = || {
        act.does.iter().find_map(|d| match &d.what {
            Did::Marked(l) | Did::Raised(l) | Did::Broke(l) | Did::Wet(l) => l.first().copied(),
            Did::Landed(q) => Some(*q),
            _ => None,
        })
    };
    hit.or_else(left).or_else(|| act.steps.last().map(|s| s.to))
}

/// Bare wood where the boards are scratched open.
const SCRATCH: V3 = [196.0, 180.0, 206.0];
/// A splinter of the boards.
const BOARD_CHIP: V3 = [132.0, 116.0, 156.0];

/// A slow pulse, `n` times a second, 0 to 1.
fn pulse(t: f64, n: f64) -> f64 {
    0.5 + 0.5 * dmath::sin(t * n * dmath::TAU)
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

/// The dark of a square broken open, `u` of its width and of its depth, its broken edge (`edge`) catching the light.
/// `beside`: which of the squares left, right, behind and in front are open too, which it runs into.
fn hole(sheet: &mut Sheet, (x, y): (f64, f64), u: (f64, f64), beside: [bool; 4], edge: V3, a: f64) {
    let mid = (x + Geo::SQ / 2.0, y + Geo::SQ / 2.0);
    let seed = (x / Geo::SQ) as u64 * 29 + (y / Geo::SQ) as u64 * 3 + 1;
    let [left, right, back, front] = beside;
    // the broken mouth, corner by corner, bitten a little into each side where the boards go on
    let mouth = |ins: f64| -> Vec<(f64, f64)> {
        let mut pts = Vec::new();
        for (side, open) in [(0u64, back), (1, right), (2, front), (3, left)] {
            for i in 0..9u64 {
                let v = i as f64 / 9.0;
                let bite = if i == 0 { 2.0 } else { 1.0 + 7.0 * rnd(seed + side, i) } + ins;
                let bite = if open { -1.0 } else { bite };
                let long = 2.0 + 96.0 * v;
                let p = match side {
                    0 => (long, bite),
                    1 => (100.0 - bite, long),
                    2 => (100.0 - long, 100.0 - bite),
                    _ => (bite, 100.0 - long),
                };
                pts.push((mid.0 + (x + p.0 - mid.0) * u.0, mid.1 + (y + p.1 - mid.1) * u.1));
            }
        }
        pts
    };
    let outer = mouth(-2.5);
    let dark = [6.0, 4.0, 11.0];
    // the splintered edge round it, then the dark
    sheet.own().poly(&outer, [0.0; 3], a);
    let mut pen = sheet.paint();
    pen.poly(&outer, edge, 0.95 * a);
    pen.poly(&mouth(1.0), dark, a);
    // (where it runs into the next one, nothing of the boards is left between them)
    for (open, r) in beside.into_iter().zip([
        (x - 4.0, y + 8.0, 12.0, 84.0),
        (x + 92.0, y + 8.0, 12.0, 84.0),
        (x + 8.0, y - 4.0, 84.0, 12.0),
        (x + 8.0, y + 92.0, 84.0, 12.0),
    ]) {
        if open {
            pen.rect(r.0, r.1, r.2, r.3, dark, a);
        }
    }
    if a > 0.5 {
        sheet.gloss(&outer, 0.0, 32.0);
    }
}

/// What is seen down in the hole at `(x, y)`: the stage's thickness under its back edge, and in the dark a truss glinting
/// in the glow of the rim's light. `beside` as in [`hole`].
fn under(sheet: &mut Sheet, (x, y): (f64, f64), beside: [bool; 4], a: f64) {
    let [left, right, back, front] = beside;
    let seed = (x / Geo::SQ) as u64 * 29 + (y / Geo::SQ) as u64 * 3 + 1;
    let (l, r) = (x + if left { 0.0 } else { 8.0 }, x + if right { 100.0 } else { 92.0 });
    let mut pen = sheet.paint();
    if !back {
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
            let bx = l + (r - l) * (i as f64 + 0.3 + 0.5 * rnd(seed, 60 + i)) / 4.0;
            pen.line((bx, y + 7.0), (bx + 2.0, y + 30.0), 2.4, [20.0, 14.0, 26.0], 0.8 * a);
        }
    }
    // the truss under the stage
    let top = y + if back { 14.0 } else { 52.0 };
    let foot = y + 80.0;
    let steel = [58.0, 58.0, 84.0];
    for i in 0..4 {
        let part = (r - l) / 4.0;
        let (a0, a1) = (l + part * f64::from(i), l + part * f64::from(i + 1));
        let (h0, h1) = if i % 2 == 0 { (top, foot) } else { (foot, top) };
        pen.line((a0, h0), (a1, h1), 3.4, steel, 0.8 * a);
    }
    for h in [top, foot] {
        pen.line((l, h), (r, h), 5.0, steel, a);
        pen.line((l, h - 1.6), (r, h - 1.6), 1.8, [132.0, 138.0, 172.0], 0.9 * a);
    }
    let mut light = sheet.light();
    let glow = super::festival::LINE;
    if !front {
        for (h, k) in [(26.0, 0.05), (18.0, 0.06), (10.0, 0.08)] {
            light.rect(l, y + 94.0 - h, r - l, h, glow, k * a);
        }
    }
    for i in 0..3u64 {
        let at = (l + 84.0 * rnd(seed, 80 + i), if i % 2 == 0 { top } else { foot } - 1.5);
        light.disc(at, 2.4, mix(glow, WHITE, 0.5), 0.8 * a);
    }
}

/// The steel of a bridge's torn grating: its body and its lit edge.
const TORN: (V3, V3) = ([84.0, 90.0, 116.0], [176.0, 184.0, 212.0]);

/// The torn bars of a bridge's grating at `(x, y)`: stumps of all lengths from its back and its front edge, some of them
/// bent, and the two girders at its sides, which hold. `beside` as in [`hole`].
fn torn(sheet: &mut Sheet, (x, y): (f64, f64), beside: [bool; 4], a: f64) {
    let seed = (x / Geo::SQ) as u64 * 29 + (y / Geo::SQ) as u64 * 3 + 1;
    let [left, right, back, front] = beside;
    let mut pen = sheet.paint();
    for (on, at) in [(left, x + 2.0), (right, x + 93.0)] {
        if !on {
            pen.rect(at, y - 1.0, 5.0, 102.0, TORN.0, a);
            pen.rect(at, y - 1.0, 1.6, 102.0, TORN.1, 0.9 * a);
        }
    }
    for i in 0..8u64 {
        let at = x + 13.0 + 10.4 * i as f64;
        for (k, on, edge, way) in [(0u64, back, y + 2.0, 1.0), (20, front, y + 98.0, -1.0)] {
            if on {
                continue;
            }
            let long = 9.0 + 25.0 * rnd(seed, 100 + k + i);
            let bent = 7.0 * (rnd(seed, 140 + k + i) - 0.5);
            let (p, q) = ((at, edge), (at + bent, edge + way * long));
            pen.line(p, q, 5.6, [10.0, 8.0, 16.0], a);
            pen.line(p, q, 4.0, TORN.0, a);
            pen.line((p.0 - 1.2, p.1), (q.0 - 1.2, q.1), 1.3, TORN.1, 0.9 * a);
        }
    }
}

/// A wall's two colours, by what it is made of: its body and its lit edge.
fn palette(kind: WallKind) -> [V3; 2] {
    match kind {
        WallKind::Keys => [[206.0, 200.0, 190.0], [250.0, 246.0, 226.0]],
        WallKind::Pipe(_) => [[142.0, 58.0, 44.0], [186.0, 194.0, 214.0]],
    }
}

/// How high the wall of piano keys stands, and how thick the pipe is (its radius), floor units.
const KEYS_H: f64 = 50.0;
const PIPE_R: f64 = 17.0;

/// The Piano's keys on the square they stand on at `(x, y)`, `h` high of [`KEYS_H`], each on a dark foot with a lit top edge:
/// `across` the stage or from the back to the front, `joined` to the next square's at either end.
fn keys((x, y): (f64, f64), across: bool, joined: (bool, bool), h: f64) -> Vec<Solid> {
    let (from, to) = (if joined.0 { -50.0 } else { -45.0 }, if joined.1 { 50.0 } else { 45.0 });
    let [body, edge] = palette(WallKind::Keys);
    let block = |a0: f64, a1: f64, h0: f64, h1: f64, deep: f64, col: V3| {
        // it rises whole out of the boards: what is still under them is cut
        let down = KEYS_H - h;
        let (h0, h1) = ((h0 - down).max(0.0), (h1 - down).max(0.2));
        match across {
            true => Solid::block(x + a0, y - deep, x + a1, y + deep, h0, h1, col),
            false => Solid::block(x - deep, y + a0, x + deep, y + a1, h0, h1, col),
        }
    };
    let past = |on: bool| if on { 0.0 } else { 2.0 };
    let mut all = vec![block(
        from - past(joined.0),
        to + past(joined.1),
        0.0,
        6.0,
        20.0,
        [44.0, 36.0, 58.0],
    )];
    let wide = (to - from) / 5.0;
    for k in 0..5 {
        let at = from + wide * f64::from(k);
        let (a0, a1) = (at + 0.8, at + wide - 0.8);
        all.push(block(a0, a1, 6.0, KEYS_H - 4.0, 14.0, body));
        all.push(block(a0, a1, KEYS_H - 4.0, KEYS_H, 14.0, edge).glowing(edge.map(|c| 0.3 * c)));
    }
    for k in [1, 2, 4] {
        let at = from + wide * f64::from(k);
        all.push(block(at - 5.5, at + 5.5, 22.0, KEYS_H + 5.0, 17.0, [34.0, 30.0, 46.0]));
    }
    all
}

fn ease_out(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    1.0 - (1.0 - u) * (1.0 - u)
}

#[cfg(test)]
mod tests {
    use super::super::cue::{Deed, Extras};
    use super::*;
    use bf_dive::clock::Clock;
    use bf_dive::kit::Slot;
    use bf_dive::stage::StageMap;

    /// A stage with a pit in its middle and a bridge over it.
    fn pit() -> Geo {
        let rows = ["######", "##..##", "##==##", "##..##", "######", "######"];
        Geo::of(&StageMap::parse(&rows).unwrap())
    }

    /// A fight in which `acts` happen, with `extras`.
    fn told(extras: Extras, acts: Vec<Act>) -> Cues {
        Cues {
            clock: Clock::of_tempo(118.0),
            fighters: Vec::new(),
            acts,
            extras,
            outs: Vec::new(),
            winner: None,
            victory: None,
            late: Vec::new(),
        }
    }

    /// Fighter 0's special at `t`, which does `what`.
    fn special(sn: u32, t: f64, what: Vec<Did>) -> Act {
        Act {
            own: false,
            sn,
            who: 0,
            t_start: t - 1.5,
            t_one: t,
            plays: Plays::Special {
                slot: Slot::Lv2,
                of: None,
            },
            steps: Vec::new(),
            does: what.into_iter().map(|what| Deed { t, struck: t, what }).collect(),
            face: None,
            row: Vec::new(),
        }
    }

    fn walls(of: WallKind, t: (f64, f64), sqs: &[(i8, i8)]) -> Vec<Wall> {
        sqs.iter()
            .map(|&(c, r)| Wall {
                sq: Sq::new(c, r),
                t,
                of,
            })
            .collect()
    }

    /// The box that `solids` fill: from the least x, y and height to the most.
    fn extent(solids: &[Solid]) -> [(f64, f64); 3] {
        let all = || {
            solids
                .iter()
                .flat_map(|s| &s.faces)
                .flat_map(|f| f.0.iter().map(|p| [p.0, p.1, p.2]))
        };
        std::array::from_fn(|i| {
            let (lo, hi) = (f64::INFINITY, f64::NEG_INFINITY);
            all().fold((lo, hi), |m, p| (m.0.min(p[i]), m.1.max(p[i])))
        })
    }

    #[test]
    fn a_wall_is_up_from_its_first_moment_to_its_last() {
        let extras = Extras {
            walls: walls(WallKind::Keys, (10.0, 14.0), &[(1, 4)]),
            ..Extras::default()
        };
        let marks = FloorMarks::new(&told(extras, Vec::new()), &pit());
        assert!(marks.walls(10.0 - RISES - 0.01).is_empty());
        for t in [10.0, 12.0, 14.0] {
            assert_eq!(extent(&marks.walls(t))[2], (0.0, KEYS_H + 5.0), "at {t}");
        }
        assert!(extent(&marks.walls(14.0 + 0.7 * SINKS))[2].1 < 0.7 * KEYS_H, "it sinks");
        assert!(marks.walls(14.0 + SINKS).is_empty());
    }

    /// Along a row and from the back to the front, on boards and on a bridge: no gap between two squares' keys, and none of
    /// them off their squares.
    #[test]
    fn walls_side_by_side_are_one_wall() {
        let geo = pit();
        for (sqs, across) in [([(1, 2), (2, 2), (3, 2)], true), ([(0, 1), (0, 2), (0, 3)], false)] {
            let extras = Extras {
                walls: walls(WallKind::Keys, (10.0, 14.0), &sqs),
                ..Extras::default()
            };
            let marks = FloorMarks::new(&told(extras, Vec::new()), &geo);
            let all = marks.walls(12.0);
            let each: Vec<_> = all.chunks(all.len() / 3).map(extent).collect();
            let along = usize::from(!across);
            for (i, (a, b)) in each.iter().zip(&each[1..]).enumerate() {
                let (x, y, w, h) = geo.sq_rect(f64::from(sqs[i].0), f64::from(sqs[i].1), 0.0);
                let border = if across { x + w } else { y + h };
                assert_eq!((a[along].1, b[along].0), (border, border), "{sqs:?}");
            }
            let thick = each[0][1 - along];
            assert!(thick.1 - thick.0 < 45.0, "it stands across the way: {thick:?}");
        }
    }

    #[test]
    fn a_pipe_is_one_over_all_the_squares_it_lies_on() {
        let row = [(0, 4), (1, 4), (2, 4), (4, 4)];
        let extras = Extras {
            walls: [
                walls(WallKind::Pipe(Dir(0)), (10.0, 14.0), &row),
                walls(WallKind::Pipe(Dir(2)), (20.0, 24.0), &[(4, 1), (4, 2)]),
            ]
            .concat(),
            ..Extras::default()
        };
        let marks = FloorMarks::new(&told(extras, Vec::new()), &pit());
        let ends = |p: &Pipe| [p.ends.0, p.ends.1].map(|q| (q.c, q.r));
        let all: Vec<_> = marks.pipes.iter().map(ends).collect();
        assert_eq!(all, [[(0, 4), (2, 4)], [(4, 4), (4, 4)], [(4, 1), (4, 2)]]);
        assert!(marks.walls(12.0).is_empty(), "it is no block");
        let air = |t: f64| {
            let mut sheet = Sheet::black(&marks.geo);
            let mut fx = Fx::new(&mut sheet, &marks.geo, Vec::new());
            marks.draw_air(&mut fx, t);
            fx.done().air.len()
        };
        assert_eq!([air(9.0), air(16.0)], [0, 0]);
        assert!(air(12.0) > air(22.0) && air(22.0) > 5);
    }

    /// The part of square `q` that is dark on `sheet`, 0 to 1.
    fn dark(sheet: &Sheet, geo: &Geo, q: (i8, i8)) -> f64 {
        let (x, y) = geo.tc(f64::from(q.0), f64::from(q.1));
        let at = |i: usize| (x - 45.0 + 10.0 * (i % 10) as f64, y - 45.0 + 10.0 * (i / 10) as f64);
        let is = |i: &usize| {
            let (x, y) = at(*i);
            sheet.shown(x as usize, y as usize).iter().all(|&v| v < 20)
        };
        (0..100).filter(is).count() as f64 / 100.0
    }

    #[test]
    fn a_hole_is_open_from_its_first_moment_to_its_last() {
        let geo = pit();
        // on the boards, two side by side, and on the bridge
        let sqs = [(0, 0), (3, 4), (4, 4), (2, 2)];
        let extras = Extras {
            holes: sqs.iter().map(|&(c, r)| (10.0, 14.0, Sq::new(c, r))).collect(),
            ..Extras::default()
        };
        let marks = FloorMarks::new(&told(extras, Vec::new()), &geo);
        let boards = Sheet::boards(&geo);
        let at = |t: f64| {
            let mut sheet = boards.clone();
            marks.draw(&mut sheet, t, &[], &[]);
            sheet
        };
        assert!(at(10.0 - CRACKS - 0.01) == boards, "nothing before it cracks");
        assert!(at(9.9) != boards, "it cracks");
        for t in [10.0 + OPENS, 12.0, 14.0 - 1e-6] {
            let sheet = at(t);
            for q in sqs {
                assert!(
                    dark(&sheet, &geo, q) > 0.3,
                    "{q:?} at {t:.2}: {}",
                    dark(&sheet, &geo, q)
                );
            }
            assert!(dark(&sheet, &geo, (1, 4)) < 0.05, "the square beside them is whole");
            // nothing is left standing between the two side by side
            let (x, y) = (geo.sq_rect(4.0, 4.0, 0.0).0, geo.tc(4.0, 4.0).1);
            let light = |i: usize| {
                sheet
                    .shown(x as usize, y as usize - 30 + i)
                    .iter()
                    .map(|&v| f64::from(v))
                    .sum::<f64>()
            };
            let mean = (0..60).map(light).sum::<f64>() / 180.0;
            assert!(mean < 60.0, "at {t:.2}: {mean}");
            assert_eq!(sheet.open.len(), 4);
        }
        assert_eq!(at(14.0 + CLOSES).open.len(), 0);
        assert!(at(14.0 + CLOSES + HEALS) == boards, "and it is whole again");
    }

    #[test]
    fn a_slide_into_a_wall_is_a_knock_and_one_into_the_leds_a_flash() {
        let hit = |path: &[(i8, i8)], wall: bool| Did::Hit {
            who: 1,
            path: path.iter().map(|&(c, r)| Sq::new(c, r)).collect(),
            wall,
        };
        let extras = Extras {
            walls: walls(WallKind::Keys, (8.0, 14.0), &[(3, 4)]),
            ..Extras::default()
        };
        let acts = vec![
            special(1, 10.0, vec![hit(&[(0, 4), (1, 4), (2, 4)], false)]),
            special(2, 12.0, vec![hit(&[(1, 1), (1, 0)], true)]),
            special(3, 20.0, vec![hit(&[(1, 4), (2, 4)], false)]),
        ];
        let cues = told(extras, acts);
        let marks = FloorMarks::new(&cues, &pit());
        let slide = |n: usize| slide_s(n, cues.beat());
        assert_eq!(
            marks.knocks,
            [(Sq::new(3, 4), WallKind::Keys, Dir(0), 10.0 + slide(3))],
            "only while the wall stands"
        );
        assert_eq!(marks.bumps, [(1.0, 12.0 + slide(2))]);
        assert_eq!(marks.scrapes.len(), 3);
        let spots: Vec<_> = marks.marks.iter().map(|m| (m.0.c, m.0.r)).collect();
        assert_eq!(
            spots,
            [(0, 4), (1, 1), (1, 4)],
            "each special leaves its mark where it hit"
        );
    }

    /// The specials' marks stay to the end, but each fades as newer ones land, so a fight full of specials does not cover
    /// the stage and the winner's close-up with them.
    #[test]
    fn older_special_marks_fade_but_stay() {
        let acts = (0..6).map(|i| special(i, 10.0 + 2.0 * f64::from(i), vec![Did::Raised(vec![Sq::new(1, 1)])]));
        let marks = FloorMarks::new(&told(Extras::default(), acts.collect()), &pit());
        assert_eq!(marks.mark_strength(0, 11.9), 1.0, "alone, at full strength");
        assert_eq!(marks.mark_strength(5, 60.0), 1.0, "the newest at full strength");
        assert_eq!(marks.mark_strength(0, 60.0), FADED);
        assert!(marks.mark_strength(4, 60.0) > marks.mark_strength(3, 60.0));
    }

    /// Over the last bar everything the fight did to the floor fades away, so the stage behind the returning line-up card is
    /// the first frame's clean stage.
    #[test]
    fn the_stage_is_clean_again_by_the_last_bar() {
        let geo = pit();
        let hit = Did::Hit {
            who: 1,
            path: vec![Sq::new(4, 1), Sq::new(4, 0)],
            wall: true,
        };
        let forever = |sqs: &[(i8, i8)]| sqs.iter().map(|&(c, r)| (20.0, 99.0, Sq::new(c, r))).collect();
        let extras = Extras {
            walls: [
                walls(WallKind::Keys, (20.0, 99.0), &[(1, 4), (2, 4)]),
                walls(WallKind::Pipe(Dir(0)), (20.0, 99.0), &[(0, 5), (1, 5)]),
            ]
            .concat(),
            holes: forever(&[(0, 0), (2, 2)]),
            wet: forever(&[(5, 4), (5, 5)]),
            ..Extras::default()
        };
        let marked = Did::Marked(vec![Sq::new(1, 1)]);
        let acts = vec![special(1, 20.0, vec![hit, marked])];
        let marks = FloorMarks::new(&told(extras, acts), &geo);
        let boards = Sheet::boards(&geo);
        let left = |t: f64| {
            let mut sheet = boards.clone();
            marks.draw(&mut sheet, t, &[], &[]);
            let painted = sheet != boards;
            let mut fx = Fx::new(&mut sheet, &geo, Vec::new());
            marks.draw_air(&mut fx, t);
            (painted, fx.done().air.len() + marks.walls(t).len())
        };
        let before = left(marks.last - 0.01);
        assert!(before.0 && before.1 > 10, "{before:?}");
        for t in [marks.last + marks.beat, 60.99] {
            assert_eq!(left(t), (false, 0), "at {t:.2}");
        }
    }
}
