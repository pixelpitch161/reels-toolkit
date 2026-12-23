//! What the director puts on the stage beside the acts: the signs on the balls, everything set up for later, what stands
//! and lies on the floor, and the lights and sparks of single moments.

use bf_dive::record::{Cause, Event, Guard, Lay, Plant, Sign, Stop, What};

use super::super::cue::{Cell, CellStyle, Keys, Kind, Place, Sq, Thing, Wall, WallKind};
use super::super::cue::{Dir, Spot as Light, Ways as _};
use super::{Show, near, round, spot};
use crate::camera::V3;

const GOLD: V3 = [255.0, 214.0, 60.0];
const RED: V3 = [255.0, 70.0, 60.0];
const GREEN: V3 = [96.0, 230.0, 120.0];
const ORANGE: V3 = [255.0, 130.0, 40.0];
const CYAN: V3 = [90.0, 220.0, 255.0];
const PINK: V3 = [255.0, 110.0, 190.0];
const STEEL: V3 = [168.0, 178.0, 200.0];
const BLUE: V3 = [96.0, 150.0, 255.0];
const TEAL: V3 = [70.0, 215.0, 235.0];
const LIME: V3 = [128.0, 232.0, 60.0];
const COPPER: V3 = [226.0, 128.0, 66.0];
const WOOD: V3 = [206.0, 104.0, 62.0];
const HONEY: V3 = [244.0, 178.0, 58.0];
const ICE: V3 = [170.0, 225.0, 255.0];
const GLASS: V3 = [150.0, 225.0, 255.0];
const WATER: V3 = [60.0, 170.0, 255.0];
const SWEAT: V3 = [150.0, 215.0, 255.0];
const FOG: V3 = [205.0, 212.0, 230.0];
const STONE: V3 = [198.0, 188.0, 210.0];
const SPOTLIGHT: V3 = [255.0, 226.0, 140.0];
const WHITE: V3 = [255.0, 255.0, 255.0];
const PALE: V3 = [235.0, 240.0, 255.0];
/// The black pool, and the light on its edge.
const POOL: (V3, V3) = ([70.0, 60.0, 150.0], [110.0, 120.0, 255.0]);

/// How long signs and lights take to come up and to go, in beats.
const UP: f64 = 0.12;
const DOWN: f64 = 0.25;
/// A sign is seen this long after it has ended, and one on somebody who is knocked out this long after that hit.
const AFTER: f64 = 0.2;
const AFTER_OUT: f64 = 0.15;

/// A sign or something set up that is there now.
struct Open<T> {
    what: T,
    /// On whom, or whose.
    who: usize,
    from: f64,
}

impl Show<'_> {
    /// Everything beside the acts, once those are staged.
    pub(super) fn set_up(&mut self) {
        // in the order it was played: some hits of a turn land when the next one is already on its way
        let m = self.m;
        let mut played: Vec<&Event> = m.log.iter().collect();
        played.sort_by_key(|e| e.sn);
        self.signs(&played);
        self.plants(&played);
        self.floor();
        self.moments();
        let from = |k: &Keys| k.0.first().map_or(0.0, |p| p.0);
        self.extras.things.sort_by(|a, b| from(&a.k).total_cmp(&from(&b.k)));
        self.extras.cells.sort_by(|a, b| from(&a.k).total_cmp(&from(&b.k)));
    }

    /// When everything that waits for something goes: just after the last knock-out, or as the line-up comes back.
    fn over(&self) -> f64 {
        let ko = self.outs.last().filter(|_| self.m.winner.is_some());
        ko.map_or(self.end, |o| (o.lands + 0.5).min(self.end))
    }

    /// When something on fighter `who` ends that the record ends at `beat`.
    fn ends_on(&self, who: usize, beat: f64) -> f64 {
        let out = self.outs.iter().find(|o| o.who == who);
        out.filter(|o| beat >= o.t - 1e-6 || beat >= self.end)
            .map_or(beat, |o| o.t)
    }

    /// When a hit on `who` that the record has at `beat` is seen.
    fn seen(&self, who: usize, beat: f64) -> f64 {
        let its = |l: &&super::Late| l.who == who && (l.t - beat).abs() < 1e-6;
        self.late.iter().find(its).map_or(beat, |l| beat + l.by)
    }

    fn thing(&mut self, what: Kind, at: Place, col: V3, k: Keys) -> &mut Thing {
        self.extras.things.push(Thing {
            what,
            at,
            col,
            k,
            size: Keys::one(1.0),
            seed: 0,
        });
        let last = self.extras.things.len() - 1;
        &mut self.extras.things[last]
    }

    fn cell(&mut self, sq: Sq, col: V3, k: Keys, style: CellStyle) {
        if self.geo.on(i32::from(sq.c), i32::from(sq.r)) {
            self.extras.cells.push(Cell { sq, col, k, style });
        }
    }

    /// Lights up `squares` at `t` for `dur`, each `step` later than the one before; `lead` beats before it their edges.
    fn area(&mut self, t: f64, squares: &[Sq], col: V3, k: f64, dur: f64, step: f64, lead: f64) {
        // (a white side's are bright enough without the flash)
        let k = if col.iter().all(|&v| v > 200.0) { 0.7 * k } else { k };
        let mut i = 0.0;
        for &q in squares {
            if !self.geo.on(i32::from(q.c), i32::from(q.r)) {
                continue;
            }
            let a = t + step * i;
            i += 1.0;
            self.cell(
                q,
                col,
                Keys(vec![(a - 0.05, 0.0), (a, 1.5 * k), (a + dur, 0.0)]),
                CellStyle::Lit,
            );
            if lead > 0.0 {
                let edge = vec![(t - lead, 0.0), (t - lead + 0.5, 0.5), (t, 0.9), (t + 0.1, 0.0)];
                self.cell(q, col, Keys(edge), CellStyle::Edge);
            }
        }
    }

    /// The signs on the balls, each from when it comes up until it goes, or its fighter does.
    fn signs(&mut self, played: &[&Event]) {
        let over = self.over();
        let mut up: Vec<Open<(Sign, usize)>> = Vec::new();
        for e in played {
            match e.what {
                What::On { who, sign, .. } => {
                    if !up.iter().any(|o| o.who == who && o.what.0 == sign) {
                        let (what, from) = ((sign, who), e.beat);
                        up.push(Open { what, who, from });
                    }
                }
                What::Link { a, b, .. } => up.push(Open {
                    what: (Sign::Link, b),
                    who: a,
                    from: e.beat,
                }),
                What::Off { who, sign } => {
                    let its = |o: &Open<(Sign, usize)>| {
                        o.what.0 == sign && (o.who == who || sign == Sign::Link && o.what.1 == who)
                    };
                    for o in up.extract_if(.., |o| its(o)).collect::<Vec<_>>() {
                        self.sign(o, e.beat + AFTER);
                    }
                }
                What::Out { who, .. } => {
                    let its = |o: &Open<(Sign, usize)>| o.who == who || o.what.0 == Sign::Link && o.what.1 == who;
                    let t = self.ends_on(who, e.beat) + AFTER_OUT;
                    for o in up.extract_if(.., |o| its(o)).collect::<Vec<_>>() {
                        self.sign(o, t);
                    }
                }
                What::Skip { who } => {
                    let on = Place::On(who);
                    self.thing(Kind::Stars, on, GOLD, Keys::span((e.beat, e.beat + 1.3), 1.0, UP, DOWN));
                }
                _ => {}
            }
        }
        for o in up {
            self.sign(o, over);
        }
    }

    /// One sign, until `until`.
    fn sign(&mut self, o: Open<(Sign, usize)>, until: f64) {
        let (who, from) = (o.who, o.from);
        let until = until.max(from + UP);
        let span = |from: f64, k: f64| Keys::span((from, until.max(from + UP)), k, UP, DOWN);
        let side = self.colour(who);
        let on = |what: Kind, col: V3, k: Keys, size: f64| Thing {
            what,
            at: Place::On(who),
            col,
            k,
            size: Keys::one(size),
            seed: who as u64,
        };
        let things = match o.what.0 {
            Sign::Burn => vec![on(Kind::Burn, ORANGE, span(from, 1.0), 1.0)],
            Sign::Poison => vec![on(Kind::Poison, LIME, span(from, 1.0), 1.0)],
            Sign::Freeze => vec![on(Kind::Ice, ICE, span(from, 1.0), 1.0)],
            Sign::Stuck | Sign::Dug => vec![on(Kind::Clamp, STEEL, span(from, 1.0), 1.0)],
            Sign::Slow => vec![on(Kind::Hobble, TEAL, span(from, 1.0), 0.92)],
            Sign::Shield(_) | Sign::Shut => vec![on(Kind::Shield, side, span(from, 0.8), 1.0)],
            Sign::Arch => vec![on(Kind::Arch, STONE, span(from, 1.0), 1.0)],
            Sign::Fog => vec![on(Kind::Fog, FOG, span(from, 1.0), 1.0)],
            Sign::Strong | Sign::Next => vec![on(Kind::Up, GOLD, span(from, 1.0), 1.0)],
            Sign::Weak => vec![on(Kind::Down, BLUE, span(from, 1.0), 1.0)],
            Sign::Mute => vec![on(Kind::Mute, RED, span(from, 1.0), 1.0)],
            Sign::Scared => vec![on(Kind::Sweat, SWEAT, span(from, 1.0), 1.0)],
            Sign::Shiver => vec![on(Kind::Note, PINK, span(from, 1.0), 0.7)],
            Sign::Hat => vec![on(Kind::Hat, RED, span(from + 0.2, 1.0), 1.0)],
            Sign::Sat => vec![on(Kind::Satellite, GOLD, span(from + 0.3, 1.0), 1.0)],
            Sign::Queen => vec![on(Kind::Crown, HONEY, span(from + 0.3, 1.0), 1.0)],
            Sign::Link => vec![on(Kind::Cable { to: o.what.1 }, TEAL, span(from, 1.0), 1.0)],
            Sign::Hot => vec![
                on(Kind::Up, ORANGE, span(from, 1.0), 1.0),
                on(Kind::Glow, ORANGE, span(from, 0.7), 1.0),
            ],
            Sign::Record => {
                self.grows(who, (from, until), 1.3, 0.4);
                vec![on(Kind::Up, GOLD, span(from, 1.0), 1.0)]
            }
            Sign::Small => {
                self.grows(who, (from + 0.4, until), 0.58, 0.4);
                Vec::new()
            }
            Sign::Hug => vec![
                on(Kind::Ring, PINK, Keys(vec![(from, 1.0), (from + 0.9, 0.0)]), 0.8),
                on(Kind::Glow, PINK, span(from, 0.5), 1.0),
            ],
            Sign::Flam => vec![on(Kind::Note, GOLD, span(from, 1.0), 0.7)],
            Sign::Sustain => vec![on(Kind::Note, PALE, span(from, 1.0), 0.7)],
            Sign::Mark => {
                let (x, y) = self.follow(who, (from, until));
                self.extras.spots.push(Light {
                    x,
                    y,
                    col: SPOTLIGHT,
                    k: Keys::span((from, until.max(from + 0.2)), 0.85, 0.2, 0.3),
                    r: 0.8,
                });
                Vec::new()
            }
            Sign::Skank => {
                self.ring_round(who, (from + 0.4, until), 1);
                Vec::new()
            }
        };
        self.extras.things.extend(things);
    }

    /// Fighter `who`'s ball is `size` big over the beats `t`; `takes` beats to get there.
    fn grows(&mut self, who: usize, t: (f64, f64), size: f64, takes: f64) {
        let until = t.1.max(t.0);
        let keys = vec![(t.0 - takes, 1.0), (t.0, size), (until, size), (until + 0.5, 1.0)];
        self.extras.sizes.push((who, Keys(keys)));
    }

    /// Where fighter `who` is over the beats `t`: its columns and its rows.
    fn follow(&self, who: usize, t: (f64, f64)) -> (Keys, Keys) {
        let track = &self.tracks[who];
        let mut at = vec![t.0];
        for l in track.legs.iter().filter(|l| l.t.1 > t.0 && l.t.0 < t.1) {
            at.extend([l.t.0.max(t.0), l.t.1.min(t.1)]);
        }
        at.push(t.1);
        at.dedup();
        let of = |pick: fn(super::Spot) -> f64| Keys(at.iter().map(|&t| (t, pick(track.at(t)))).collect());
        (of(|p| p.0), of(|p| p.1))
    }

    /// The edges of the squares up to `r` round fighter `who` over the beats `t`, wherever it goes.
    fn ring_round(&mut self, who: usize, t: (f64, f64), r: i8) {
        let track = &self.tracks[who];
        let legs = track.legs.iter().filter(|l| l.t.1 > t.0 && l.t.1 < t.1);
        let mut from = vec![(t.0, near(track.at(t.0)))];
        from.extend(legs.map(|l| (l.t.1, near(l.to))));
        from.dedup_by_key(|f| f.1);
        for i in 0..from.len() {
            let until = from.get(i + 1).map_or(t.1, |f| f.0);
            let (from, middle) = from[i];
            for q in round(middle, r).filter(|&q| q != middle || r > 1) {
                self.cell(q, GOLD, Keys::span((from, until), 0.7, UP, DOWN), CellStyle::Edge);
            }
        }
    }

    /// Everything that is set up and goes off later, or goes on for a while.
    fn plants(&mut self, played: &[&Event]) {
        let over = self.over();
        let mut open: Vec<Open<&Plant>> = Vec::new();
        for (i, e) in played.iter().enumerate() {
            match &e.what {
                What::Plant { by, what } => open.push(Open {
                    what,
                    who: *by,
                    from: e.beat,
                }),
                What::Boom { by, what } | What::Gone { by, what } => {
                    let booms = matches!(e.what, What::Boom { .. });
                    if booms {
                        self.boom(*by, what, e.beat);
                    }
                    if let Some(j) = open.iter().position(|o| o.who == *by && o.what == what) {
                        let o = open.remove(j);
                        // (with its fighter, or with the one it is on)
                        let with = played[..i]
                            .iter()
                            .rev()
                            .take_while(|b| b.sn == e.sn && b.beat == e.beat);
                        let out = with
                            .filter_map(|b| match b.what {
                                What::Out { who, .. } if !booms => Some(who),
                                _ => None,
                            })
                            .next();
                        let t = out.map_or(e.beat, |who| self.ends_on(who, e.beat) + AFTER_OUT);
                        self.plant(o, t, booms, played);
                    }
                }
                _ => {}
            }
        }
        for o in open {
            self.plant(o, over, false, played);
        }
    }

    /// One thing set up, until it `booms` or is gone at `until`, or the one it is on is knocked out.
    fn plant(&mut self, o: Open<&Plant>, until: f64, booms: bool, played: &[&Event]) {
        let (by, from) = (o.who, o.from);
        let until = match o.what {
            Plant::Pop { on } | Plant::Chord { on } | Plant::Coil { on } => {
                let out = self.outs.iter().find(|x| x.who == *on);
                out.map_or(until, |x| until.min(x.t + AFTER_OUT))
            }
            _ => until,
        };
        let span = |from: f64, until: f64, k: f64, down: f64| Keys::span((from, until.max(from + UP)), k, UP, down);
        match o.what {
            Plant::Pop { on } => {
                let k = span(from + 0.35, until + if booms { 0.1 } else { 0.0 }, 1.0, 0.1);
                self.thing(Kind::Plunger, Place::On(*on), RED, k);
            }
            Plant::Chord { on } => {
                self.thing(Kind::Chord, Place::On(*on), GOLD, span(from + 0.3, until, 1.0, 0.1));
            }
            Plant::Coil { on } => {
                self.thing(Kind::Coil, Place::On(*on), LIME, span(from + 0.3, until, 1.0, DOWN));
            }
            Plant::Echo { sq } => {
                let all = || self.geo.squares().map(|(c, r)| Sq::new(c as i8, r as i8)).collect();
                for q in sq.clone().unwrap_or_else(all) {
                    self.cell(q, GOLD, span(from + 0.3, until, 0.9, DOWN), CellStyle::Edge);
                }
            }
            Plant::Beam { sq } => {
                for &q in sq {
                    self.cell(q, GOLD, span(from, until, 1.0, DOWN), CellStyle::Lit);
                }
            }
            Plant::Buzz => self.ring_round(by, (from + 0.4, until), 2),
            Plant::Pool { at } => {
                for q in round(*at, 1) {
                    self.cell(q, POOL.0, span(from, until, 1.0, DOWN), CellStyle::Dark);
                    self.cell(q, POOL.1, span(from, until, 0.8, DOWN), CellStyle::Edge);
                }
            }
            Plant::Years { sq } => {
                let k = Keys(vec![(from, 0.0), (from + 0.3, 0.9), (until, 1.0), (until + 0.1, 0.0)]);
                for &q in sq {
                    self.cell(q, GOLD, k.clone(), CellStyle::Warn);
                }
            }
            Plant::Kettle { at, .. } => {
                let boom = booms.then_some(until);
                let k = span(from, until + 0.3, 1.0, DOWN);
                self.thing(Kind::Kettle { boom }, Place::square(*at), COPPER, k);
            }
            Plant::Hive { at, .. } => {
                self.thing(Kind::Hive, Place::square(*at), HONEY, span(from, until, 1.0, DOWN));
            }
            Plant::Spout { at, .. } => {
                let (mut x, mut y) = (vec![(from, f64::from(at.c))], vec![(from, f64::from(at.r))]);
                let to = played.iter().filter_map(|e| match e.what {
                    What::Spout { by: b, sq } if b == by && e.beat > from && e.beat <= until => Some((e.beat, sq)),
                    _ => None,
                });
                for (t, q) in to {
                    // (it wanders over within a beat)
                    let (px, py) = (x[x.len() - 1], y[y.len() - 1]);
                    x.extend([((t - 1.0).max(px.0), px.1), (t, f64::from(q.c))]);
                    y.extend([((t - 1.0).max(py.0), py.1), (t, f64::from(q.r))]);
                }
                let k = Keys::span((from, until.max(from + 0.7)), 1.0, 0.3, 0.4);
                self.thing(Kind::Spout, Place::At(Keys(x), Keys(y)), WATER, k);
            }
            // (folded shut: the sign says it)
            Plant::Spring => {}
        }
    }

    /// Something goes off at `t`.
    fn boom(&mut self, by: usize, what: &Plant, t: f64) {
        let col = self.colour(by);
        let (squares, at): (Vec<Sq>, Option<Sq>) = match what {
            Plant::Echo { sq: Some(sq) } | Plant::Years { sq } => (sq.clone(), None),
            Plant::Echo { sq: None } => {
                let here = self.tracks[by].at(t);
                for (col, size, k) in [
                    (GOLD, 3.4, vec![(t - 0.4, 0.0), (t - 0.399, 1.0), (t + 1.0, 0.0)]),
                    (WHITE, 2.6, vec![(t - 0.1, 0.0), (t - 0.099, 1.0), (t + 1.2, 0.0)]),
                ] {
                    let at = Place::At(Keys::one(here.0), Keys::one(here.1));
                    self.thing(Kind::Ring, at, col, Keys(k)).size = Keys::one(size);
                }
                (
                    self.geo.squares().map(|(c, r)| Sq::new(c as i8, r as i8)).collect(),
                    None,
                )
            }
            Plant::Pool { at } | Plant::Kettle { at, .. } => (round(*at, 1).collect(), Some(*at)),
            _ => return,
        };
        self.area(
            t,
            &squares,
            col,
            if squares.len() > 20 { 0.25 } else { 0.45 },
            0.8,
            0.0,
            0.0,
        );
        if let Some(q) = at {
            let k = Keys(vec![(t - 0.001, 0.0), (t, 1.0), (t + 0.9, 0.0)]);
            self.thing(Kind::Ring, Place::square(q), col, k).size = Keys::one(1.1);
        }
    }

    /// What stands and lies on the floor: until its time is up, or something else comes there or takes it away.
    fn floor(&mut self) {
        let m = self.m;
        let end = self.end;
        // when turn `sn` starts
        let turn = |sn: u32| (m.turns.get(sn as usize - 1)).map_or(end, |t| t.start().min(end));
        // when what comes to `q` at `t` has to make room
        let room = |q: Sq, t: f64| {
            let there = |e: &&Event| match &e.what {
                What::Lay { sq, .. } | What::Clear { sq } => sq.contains(&q),
                What::Hole { sq, .. } => *sq == q,
                _ => false,
            };
            let next = m.log.iter().filter(|e| e.beat > t + 1e-6).find(there);
            next.map_or(f64::INFINITY, |e| e.beat + 0.1)
        };
        for e in &m.log {
            let t = e.beat;
            match &e.what {
                What::Wall { by, sq, until } => {
                    let of = self.wall_of(*by, e.sn);
                    let t = (t, turn(*until));
                    self.extras.walls.extend(sq.iter().map(|&sq| Wall { sq, t, of }));
                }
                What::Hole { sq, until, .. } => self.extras.holes.push((t, turn(*until), *sq)),
                What::Lay {
                    what: Lay::Wet,
                    sq,
                    until,
                    ..
                } => {
                    let wet = sq.iter().map(|&q| (t, turn(*until).min(room(q, t)), q));
                    self.extras.wet.extend(wet);
                }
                What::Lay { what, sq, until, .. } => {
                    for (i, &q) in sq.iter().enumerate() {
                        let until = turn(*until).min(room(q, t));
                        self.lie(*what, q, sq, i, (t, until));
                    }
                }
                _ => {}
            }
        }
    }

    /// The wall that `by` puts up in turn `sn`: a long pipe along its row, or keys.
    fn wall_of(&self, by: usize, sn: u32) -> WallKind {
        let row = self.m.log.iter().find_map(|e| match e.what {
            What::Row { who, dir, .. } if who == by && e.sn == sn => Some(dir),
            _ => None,
        });
        match row {
            Some(dir) if self.m.fighters[by].name == "CONTRABASSOON" => WallKind::Pipe(dir),
            None if self.m.fighters[by].name == "CONTRABASSOON" => WallKind::Pipe(Dir::E),
            _ => WallKind::Keys,
        }
    }

    /// Something that lies on `q`, the `i`-th of the squares `all`, over the beats `t`.
    fn lie(&mut self, what: Lay, q: Sq, all: &[Sq], i: usize, (t, until): (f64, f64)) {
        let next = |c: i8, r: i8| all.contains(&Sq::new(q.c + c, q.r + r));
        let (what, col) = match what {
            Lay::Fire => (Kind::Fire, ORANGE),
            Lay::Glass => (Kind::Shards, GLASS),
            Lay::String => (Kind::String, GOLD),
            Lay::Wire => {
                let upright = (next(0, -1) || next(0, 1)) && !(next(-1, 0) && next(1, 0));
                (Kind::Wire { upright }, CYAN)
            }
            Lay::Bar => (Kind::Bar, WOOD),
            Lay::Bumper => (
                Kind::Bumper {
                    hit: self.bumped(q, (t, until)),
                },
                PINK,
            ),
            Lay::Wet => return,
        };
        let size = if what == Kind::Fire { 0.8 } else { 1.0 };
        let (from, down) = match what {
            Kind::Bumper { .. } => (t, 0.3),
            _ => (t + 0.06 * i as f64, DOWN),
        };
        let k = Keys::span((from, until.max(from + UP)), 1.0, UP, down);
        let thing = self.thing(what, Place::square(q), col, k);
        (thing.size, thing.seed) = (Keys::one(size), i as u64);
    }

    /// When somebody runs into the bumper on `q` over the beats `t`: 1 then, and gone half a beat later.
    fn bumped(&self, q: Sq, t: (f64, f64)) -> Keys {
        let mut keys = Vec::new();
        for e in &self.m.log {
            let What::Hurt {
                who,
                from: Cause::Bumper,
                ..
            } = e.what
            else {
                continue;
            };
            let (c, r) = self.tracks[who].at(e.beat + 0.25);
            let near = (c - f64::from(q.c)).abs().max((r - f64::from(q.r)).abs()) < 1.2;
            if near && e.beat >= t.0 && e.beat <= t.1 {
                keys.extend([(e.beat - 0.01, 0.0), (e.beat, 1.0), (e.beat + 0.5, 0.0)]);
            }
        }
        Keys(keys)
    }

    /// The lights and sparks of single moments: a row a strike runs along, a square something lands on, a jump of
    /// lightning, what hurts and what heals, and a hit that is stopped.
    fn moments(&mut self) {
        let m = self.m;
        for e in &m.log {
            let t = e.beat;
            match &e.what {
                What::Row { who, sq, .. } => self.area(t, sq, self.colour(*who), 0.42, 0.8, 0.04, 0.0),
                What::Land { who, sq, r } => {
                    let squares: Vec<Sq> = round(*sq, *r as i8).collect();
                    let k = if *r > 1 { 0.32 } else { 0.45 };
                    self.area(t, &squares, self.colour(*who), k, 0.7, 0.0, 1.0);
                }
                What::Chain { sq, .. } => {
                    for w in sq.windows(2) {
                        let k = Keys(vec![(t - 0.001, 0.0), (t, 1.0), (t + 0.5, 0.0)]);
                        let what = Kind::Bolt { to: spot(w[1]) };
                        self.thing(what, Place::square(w[0]), TEAL, k).size = Keys::one(0.7);
                    }
                }
                What::Hurt { who, by, from, .. } => {
                    let (what, col, dur, size) = match from {
                        Cause::Hit | Cause::Flam => continue,
                        Cause::Fire | Cause::Burn => (Kind::Sparks, ORANGE, 1.0, 1.0),
                        _ => (Kind::Burst, by.map_or(WHITE, |b| self.colour(b)), 0.8, 0.6),
                    };
                    self.moment(*who, t, what, col, dur, size);
                }
                What::Heal { who, .. } => {
                    self.moment(*who, t, Kind::Glow, GREEN, 1.3, 1.0);
                    self.moment(*who, t, Kind::Ring, GREEN, 0.9, 0.6);
                }
                What::Block { who, how, first, .. } => {
                    let col = match how {
                        Stop::Shield(Guard::Fire) => ORANGE,
                        Stop::Shield(Guard::Skin) => LIME,
                        Stop::Fog => FOG,
                        _ => PALE,
                    };
                    if *first {
                        self.moment(*who, t, Kind::Ring, col, 0.8, 0.8);
                    }
                    self.moment(*who, t, Kind::Sparks, col, 0.9, 1.0);
                }
                _ => {}
            }
        }
    }

    /// Something on fighter `who` that flares up at `t` and is gone `dur` beats later.
    fn moment(&mut self, who: usize, t: f64, what: Kind, col: V3, dur: f64, size: f64) {
        let t = self.seen(who, t);
        let k = Keys(vec![(t - 0.001, 0.0), (t, 1.0), (t + dur, 0.0)]);
        let thing = self.thing(what, Place::On(who), col, k);
        (thing.size, thing.seed) = (Keys::one(size), (7.0 * t) as u64);
    }
}
