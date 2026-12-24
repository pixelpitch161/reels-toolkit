//! The raised notes hop (the better version, r02 3.4). As the ring of a blow runs out over the page every note it
//! reaches jumps, the harder the blow the higher; the match's last pop tosses them all. A note that a shot tears through
//! on its way ([`torn`]), or that stops one (in a record of the old rules), leaps and tips. A ball that is knocked over the
//! page tosses the notes it slides by. A note jumps whole, with the bites it has: its ink is looked up where it came from
//! ([`Hops::ink`]). Its shadow stays on the paper, which is what says that it is in the air.

use bf_barfight::Bite;
use bf_barfight::page::{BALL_R, CoverPiece, PieceKind};
use bf_core::dmath;

use super::balls::{Slid, Took};
use super::relief::Fields;
use super::strike::geom::{P, TAU, angle, bump, len};
use super::strike::ring_reach;
use super::{Draw, camera, pose};

/// How high a blow tosses the notes its ring reaches, in balls: by how much of a ball it takes, and the last pop's.
const HOPS: [f64; 3] = [0.08, 0.16, 0.24];
const LAST: f64 = 0.62;
/// How far past its ring's end a blow still tosses them, balls.
const PAST: f64 = 1.6;
/// How long the ring takes to a note, seconds for each ball it is away past the edge of the one that was hit; how long
/// the note is in the air, seconds; and how far out it is thrown meanwhile, balls: a blow's, and the last pop's.
const FLIES: (f64, f64, f64) = (0.055, 0.24, 0.0);
const LAST_FLIES: (f64, f64, f64) = (0.018, 0.34, 0.35);
/// Where the ring starts, in balls from the middle of the one that was hit.
const EDGE: f64 = 1.25;
/// A note that stops a shot: how far the shot pushes it, how high it leaps when it is let go, balls, and how long,
/// seconds; how far it is tipped while the picture stands still, and how far it swings then, radians. One that a shot
/// tears through does so much of it.
const STOPS: (f64, f64, f64, f64, f64) = (0.08, 0.31, 0.26, 0.10, 0.30);
const PASSED: f64 = 0.7;
/// The smallest hole that knocks a note, page units: a digging shot's tunnel is smaller, it eats its way.
const HOLE: f64 = 12.0;
/// How far from a note's box a shot may end that the note stopped, page units.
const NEAR: f64 = 6.0;
/// A ball that slides by, mat and all: how high it tosses a note, balls, how long the note is in the air, seconds, and from
/// how near the ball's way, balls; and how far the thud of its stop is felt.
const PASSES: (f64, f64, f64) = (0.55, 0.28, 2.1);
const THUD: f64 = 4.0;
/// Hops lower than this are not drawn, page units.
const LEAST: f64 = 0.05;
/// The box round a piece from its anchor, in units of its size: left, up, right and down. A note head's, a big note's.
const HEAD_BOX: [f64; 4] = [27.0, 27.0, 27.0, 27.0];
const NOTE_BOX: [f64; 4] = [24.0, 62.0, 42.0, 51.0];

/// A box on the page: its left, top, right and bottom.
type Box4 = [f64; 4];

/// A note in the air.
struct Hop {
    piece: CoverPiece,
    /// The box it stands in when it lies still, and the one it is in now.
    home: Box4,
    now: Box4,
    /// How far it is from its place, page units, and the cosine and sine of how far it is tipped about its anchor.
    by: P,
    tip: (f64, f64),
}

/// The notes in the air in one frame, and those that lie still.
pub(crate) struct Hops {
    up: Vec<Hop>,
    still: Vec<CoverPiece>,
}

impl Hops {
    /// The notes of the frame `d`, which the video has at its time `now`.
    pub(crate) fn new(d: &Draw, now: f64) -> Hops {
        let mut hops = Hops {
            up: Vec::new(),
            still: Vec::new(),
        };
        let (blows, stops, slides) = (blows(d, now), stops(d, now), slides(d, now));
        if blows.is_empty() && stops.is_empty() && slides.is_empty() {
            return hops;
        }
        let m = d.m();
        let written = m.turns.iter().flat_map(|t| &t.writes).filter(|w| w.t <= d.p);
        for piece in m.cover.iter().chain(written.map(|w| &w.piece)) {
            let home = boxed(piece);
            let (mut by, mut tip) = ((0.0, 0.0), 0.0);
            for b in &blows {
                let toss = b.toss((piece.x, piece.y));
                by = (by.0 + toss.0, by.1 + toss.1);
            }
            for slid in &slides {
                by.1 -= passes(slid, (piece.x, piece.y), now);
            }
            for s in stops.iter().filter(|s| within(&grown(home, NEAR), (s.at.0, s.at.1))) {
                let (leap, tipped) = s.leap();
                (by, tip) = ((by.0 + leap.0, by.1 + leap.1), tip + tipped);
            }
            if by.0.abs() + by.1.abs() < LEAST && tip == 0.0 {
                hops.still.push(*piece);
                continue;
            }
            let (cos, sin) = (dmath::cos(tip), dmath::sin(tip));
            // (a tipped note's corners stay within its reach times the sine of the tip)
            let reach = (home[2] - home[0]).max(home[3] - home[1]) * sin.abs();
            let there = [home[0] + by.0, home[1] + by.1, home[2] + by.0, home[3] + by.1];
            hops.up.push(Hop {
                piece: *piece,
                home,
                now: grown(there, reach + 1.0),
                by,
                tip: (cos, sin),
            });
        }
        hops
    }

    /// Where the ink stands that shows at the page point (`x`, `y`), on the cover as it lies (`f`): right there for a
    /// note that lies still, where it came from for one in the air. `None` where none shows.
    pub(crate) fn ink(&self, f: &Fields, x: f64, y: f64) -> Option<P> {
        for hop in self.up.iter().filter(|h| within(&h.now, (x, y))) {
            let (dx, dy) = (x - hop.by.0 - hop.piece.x, y - hop.by.1 - hop.piece.y);
            let (cos, sin) = hop.tip;
            let from = (hop.piece.x + dx * cos + dy * sin, hop.piece.y + dy * cos - dx * sin);
            if within(&hop.home, from) && f.ink(from.0, from.1) && !self.others(hop, from) {
                return Some(from);
            }
        }
        // (what stood here and is in the air is not here)
        let left =
            |p: P| self.up.iter().any(|h| within(&h.home, p)) && !self.still.iter().any(|q| q.contains(p.0, p.1));
        (f.ink(x, y) && !left((x, y))).then_some((x, y))
    }

    /// Whether the ink at `p` is another note's than that of `hop`: where two stand close, their boxes overlap.
    fn others(&self, hop: &Hop, p: P) -> bool {
        let others = (self.still.iter()).chain(self.up.iter().map(|h| &h.piece).filter(|q| **q != hop.piece));
        let mut near = others.filter(|q| within(&boxed(q), p));
        near.any(|q| q.contains(p.0, p.1)) && !hop.piece.contains(p.0, p.1)
    }
}

/// A blow whose ring is running: where, seconds since it let its ball go, how high it tosses, how far its ring reaches
/// (page units), and how it runs.
struct Blow {
    at: P,
    free: f64,
    high: f64,
    reach: f64,
    flies: (f64, f64, f64),
}

impl Blow {
    fn of(at: P, b: &Took, free: f64) -> Blow {
        let last = b.last;
        Blow {
            at,
            free,
            high: if last { LAST } else { HOPS[b.size as usize] } * BALL_R,
            reach: (ring_reach(b.size, b.bursts(), last) + PAST) * BALL_R,
            flies: if last { LAST_FLIES } else { FLIES },
        }
    }

    /// How far off its place the note whose anchor is at `p` is.
    fn toss(&self, p: P) -> P {
        let (dx, dy) = (p.0 - self.at.0, p.1 - self.at.1);
        let far = len(dx, dy);
        let (late, long, out) = self.flies;
        let u = (self.free - (far / BALL_R - EDGE).max(0.0) * late) / long;
        if far > self.reach || !(0.0..1.0).contains(&u) {
            return (0.0, 0.0);
        }
        let out = out * BALL_R * bump(u) / far.max(1e-6);
        (dx * out, dy * out - self.high * bump(u))
    }
}

/// The blows whose rings are running over the page in the frame `d`, which the video has at its time `now`.
fn blows(d: &Draw, now: f64) -> Vec<Blow> {
    let mut out = Vec::new();
    for i in 0..d.m().balls.len() {
        for b in d.pic.scene.lives.took(i) {
            let free = now - b.t - b.held;
            if (0.0..1.0).contains(&free) {
                out.push(Blow::of(b.at, b, free));
            }
        }
    }
    // (a ball that slid to another place comes to rest there with a thud)
    out.extend(slides(d, now).into_iter().filter(|s| now >= s.until).map(|s| Blow {
        at: s.to,
        free: now - s.until,
        high: HOPS[1] * BALL_R,
        reach: THUD * BALL_R,
        flies: FLIES,
    }));
    out
}

/// The ways on which balls slide over the page in the frame `d`, which the video has at its time `now`, and those that have
/// come to rest just now.
fn slides(d: &Draw, now: f64) -> Vec<Slid> {
    (0..d.m().balls.len())
        .filter_map(|ball| d.pic.scene.lives.slid(ball, now).copied())
        .filter(|s| now < s.until + 1.0)
        .collect()
}

/// How high the note whose anchor is at `p` is in the air at the video's time `now`, page units, as a ball slides by on the
/// way `slid`.
fn passes(slid: &Slid, p: P, now: f64) -> f64 {
    let (high, long, near) = PASSES;
    let (dx, dy) = (slid.to.0 - slid.from.0, slid.to.1 - slid.from.1);
    let k = ((p.0 - slid.from.0) * dx + (p.1 - slid.from.1) * dy) / (dx * dx + dy * dy).max(1e-6);
    let at = slid.at(k.clamp(0.0, 1.0));
    // (it goes up as the mat's edge reaches it)
    let u = (now - slid.when(k)) / long + 0.3;
    if len(p.0 - at.0, p.1 - at.1) > near * BALL_R || !(0.0..1.0).contains(&u) {
        return 0.0;
    }
    high * BALL_R * bump(u)
}

/// A shot that struck a note: where, which way it flew, seconds since then and since the picture went on, and how much
/// of a stop it was.
struct Stop {
    at: P,
    way: f64,
    age: f64,
    free: f64,
    k: f64,
}

impl Stop {
    /// How far off its place the note is that stopped it, page units, and how far it is tipped, radians.
    fn leap(&self) -> (P, f64) {
        let (push, high, long, held, swings) = STOPS;
        let (cos, sin) = (dmath::cos(self.way), dmath::sin(self.way));
        let side = if cos >= 0.0 { 1.0 } else { -1.0 };
        if self.free < 0.0 {
            let k = push * BALL_R;
            return ((k * cos, k * sin - k), side * held);
        }
        let back = self.k * push * BALL_R * dmath::exp(-self.free / 0.08);
        let up = self.k * high * BALL_R * bump(self.free / long);
        let swing = self.k * swings * dmath::exp(-self.free / 0.2) * dmath::cos(TAU * self.free / long);
        ((back * cos, back * sin - up), side * swing)
    }
}

/// The notes that the shot of the turn `k` has torn through in passing less than a second before the picture's time of
/// the frame `d`: where, the way it flew, and how long ago; each note once, where the shot went in. (A tunnel is no hole
/// in a note, [`HOLE`].)
pub(crate) fn torn(d: &Draw, k: usize) -> Vec<(P, f64, f64)> {
    let m = d.m();
    let turn = &m.turns[k];
    let holes = |b: &&Bite| b.on_way && b.r >= HOLE;
    let mut out = Vec::new();
    for b in turn
        .bites
        .iter()
        .filter(holes)
        .filter(|b| (0.0..1.0).contains(&(d.p - b.t)))
    {
        let notes = m
            .cover
            .iter()
            .chain(m.turns.iter().flat_map(|t| &t.writes).map(|w| &w.piece));
        let Some(home) = notes.map(boxed).find(|home| within(home, (b.x, b.y))) else {
            continue;
        };
        let earlier = |o: &&Bite| o.t < b.t && within(&home, (o.x, o.y));
        if turn.bites.iter().filter(holes).any(|o| earlier(&o)) {
            continue;
        }
        let me = turn.ball.map(|i| m.place(i, turn.t_one));
        let way = me.map_or_else(|| pose::shot_way(d, k), |[x, y]| angle((x, y), (b.x, b.y)));
        out.push(((b.x, b.y), way, d.p - b.t));
    }
    out
}

/// The shots that struck a note less than a second ago in the frame `d`, which the video has at its time `now`: those a
/// note stopped, and those that tore through one.
fn stops(d: &Draw, now: f64) -> Vec<Stop> {
    let m = d.m();
    let mut out = Vec::new();
    for k in d.turns() {
        let turn = &m.turns[k];
        out.extend(torn(d, k).into_iter().map(|(at, way, age)| Stop {
            at,
            way,
            age,
            free: age,
            k: PASSED,
        }));
        let near = |i: usize, b: &Bite| {
            let [x, y] = m.place(i, turn.t_one);
            len(x - b.x, y - b.y) < BALL_R
        };
        let balls = |b: &Bite| (0..m.balls.len()).any(|i| near(i, b));
        for b in (turn.bites.iter()).filter(|b| !b.on_way && b.t <= d.p && !balls(b)) {
            let on_one = (b.t - turn.t_one).abs() < 1e-6 && camera::lands(turn);
            let age = now - b.t;
            let free = age - if on_one { d.bar() / 16.0 } else { 0.0 };
            if free < 1.0 {
                let me = turn.ball.map(|i| m.place(i, turn.t_one));
                let way = me.map_or_else(|| pose::shot_way(d, k), |[x, y]| angle((x, y), (b.x, b.y)));
                out.push(Stop {
                    at: (b.x, b.y),
                    way,
                    age,
                    free,
                    k: 1.0,
                });
            }
        }
    }
    out.retain(|s| s.age >= 0.0);
    out
}

/// The box round the piece as it lies.
fn boxed(piece: &CoverPiece) -> Box4 {
    let all = match piece.kind {
        PieceKind::NoteHead => HEAD_BOX,
        PieceKind::BigNote => NOTE_BOX,
    };
    // (a turned one keeps to its farthest corner)
    let far = all.iter().copied().fold(0.0, f64::max) * 1.25;
    let [l, u, r, w] = if piece.rot == 0.0 { all } else { [far; 4] }.map(|v| v * piece.s + 1.0);
    [piece.x - l, piece.y - u, piece.x + r, piece.y + w]
}

/// The box `b` grown by `by` on every side.
fn grown(b: Box4, by: f64) -> Box4 {
    [b[0] - by, b[1] - by, b[2] + by, b[3] + by]
}

/// Whether the point `p` lies in the box `b`.
fn within(b: &Box4, p: P) -> bool {
    p.0 >= b[0] && p.0 <= b[2] && p.1 >= b[1] && p.1 <= b[3]
}

#[cfg(test)]
mod tests {
    use super::super::strike::geom::PI;
    use super::*;

    #[test]
    fn a_ring_tosses_a_note_once_and_lets_it_lie() {
        let blow = |last: bool, free: f64| Blow {
            at: (100.0, 100.0),
            free,
            high: if last { LAST } else { HOPS[2] } * BALL_R,
            reach: if last { 20.0 } else { 4.0 } * BALL_R,
            flies: if last { LAST_FLIES } else { FLIES },
        };
        for (last, p) in [(false, (150.0, 110.0)), (true, (400.0, 160.0))] {
            let up = |free: f64| -blow(last, free).toss(p).1;
            assert_eq!(up(0.0), 0.0, "it waits for the ring");
            assert_eq!(up(1.0), 0.0, "it lies again");
            let top = (0..60).map(|i| up(f64::from(i) / 60.0)).fold(0.0, f64::max);
            assert!(top > 0.5 * if last { LAST } else { HOPS[2] } * BALL_R, "{last}: {top}");
        }
        // out of the ring's reach it lies still
        assert_eq!(blow(false, 0.2).toss((300.0, 100.0)), (0.0, 0.0));
    }

    #[test]
    fn a_note_that_stops_a_shot_comes_to_rest() {
        let stop = |free: f64| Stop {
            at: (0.0, 0.0),
            way: PI,
            age: free + 0.12,
            free,
            k: 1.0,
        };
        let (by, tip) = stop(-0.05).leap();
        assert!(by.0 < 0.0 && tip < 0.0, "pushed and tipped the way it flew");
        let (by, tip) = stop(0.13).leap();
        assert!(by.1 < -0.2 * BALL_R && tip.abs() > 0.05, "it leaps: {by:?} {tip}");
        let (by, tip) = stop(0.98).leap();
        assert!(len(by.0, by.1) < 0.05 && tip.abs() < 0.01, "{by:?} {tip}");
    }
}
