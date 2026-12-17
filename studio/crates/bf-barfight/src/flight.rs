//! How a shot flies across the page (design section 5.4): seven flights with no gravity, each drawn as a list of
//! points from the shooter's rim through the aim point and on. A turn walks a shot's path point by point to find what
//! the shot meets first, and times the shot so that its first contact lands on the one: [`beats`] is a flight's time
//! to it.
//!
//! Every path keeps the same rules. It starts on the shooter's rim, the shooter's middle plus [`BALL_R`] in the
//! direction the shot leaves in. It passes the aim point, then runs on in its direction there, three radii or to the
//! page's edge, whichever comes first. Its points are 2 units apart along it; the gap before its last point may be
//! shorter, and so may the gaps before a bank shot's point on the edge and a boomerang's turning point, which are
//! points of the path too. Every point is on the page: where a bend or a swing would leave it, the path runs along the
//! edge instead. A flight's variants ([`variants`]) are its shapes, and the team brain picks one: nothing here is
//! random.

use bf_core::dmath;
use serde::{Deserialize, Serialize};

use crate::geom::{SPACING, add, dist, dot, left_of, length, room, scale, sub, unit};
use crate::kit::Flight;
use crate::page::{BALL_R, PAGE_H, PAGE_W};

/// A shot's way across the page (see the module's notes).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Path {
    /// Its points in order, 2 units apart along the way: the first on the shooter's rim, the last where the way ends.
    pub pts: Vec<[f64; 2]>,
    /// Where a boomerang turns to come back: the index in `pts` of its turning point. `None` for every other flight.
    pub back_from: Option<usize>,
}

/// How far a path runs on past its aim point, unless the page's edge comes first: three radii.
const RUN_ON: f64 = 3.0 * BALL_R;
/// How many straight pieces a bend or a swing is drawn in before its points are put down.
const PIECES: u32 = 128;
/// How near the last point put down may lie to a corner that must be a point of the path (a bank shot's point on the
/// edge, a boomerang's turning point, the end) to be moved onto it rather than joined by another point.
const NEAR: f64 = 1e-9;

/// Curve's bends by variant: how far the bend's middle passes the line's middle, as a share of the line's length, to
/// the left where positive.
const CURVE_BENDS: [f64; 4] = [0.25, -0.25, 0.5, -0.5];
/// How far Wave swings to either side of its line.
const WAVE_SWING: f64 = 24.0;
/// How many waves Wave makes from the rim to the aim.
const WAVES: f64 = 2.5;
/// Wave's phases by variant, in waves: at 0 it swings to the left first, at a half to the right.
const WAVE_PHASES: [f64; 2] = [0.0, 0.5];
/// Homing's angles off the straight line as it leaves the rim by variant, in degrees, to the left where positive.
const HOMING_ANGLES: [f64; 4] = [35.0, -35.0, 70.0, -70.0];
/// Boomerang's bends by variant, as Curve's.
const BOOMERANG_BENDS: [f64; 2] = [0.35, -0.35];
/// The edges Bank reflects off by variant: the top (y 0) and the bottom.
const BANK_EDGES: [f64; 2] = [0.0, PAGE_H];
/// Steps' swing on its middle step by variant, taken back on the third: 30 up and 30 down (y grows down).
const STEPS_SWINGS: [f64; 2] = [-30.0, 30.0];

/// How many shapes a flight has, the variants [`path`] takes: Straight 1, Curve 4, Wave 2, Homing 4, Boomerang 2,
/// Bank 2, Steps 2.
pub fn variants(f: Flight) -> u8 {
    let n = match f {
        Flight::Straight => 1,
        Flight::Curve => CURVE_BENDS.len(),
        Flight::Wave => WAVE_PHASES.len(),
        Flight::Homing => HOMING_ANGLES.len(),
        Flight::Boomerang => BOOMERANG_BENDS.len(),
        Flight::Bank => BANK_EDGES.len(),
        Flight::Steps => STEPS_SWINGS.len(),
    };
    n as u8
}

/// A flight's time to its first contact, in beats: Straight 2, Curve 2.5, Wave 3, Homing 3.5, Boomerang 2, Bank 2.5,
/// Steps 3. A shot leaves that long before the one, so its first contact lands on it.
pub fn beats(f: Flight) -> f64 {
    match f {
        Flight::Straight => 2.0,
        Flight::Curve => 2.5,
        Flight::Wave => 3.0,
        Flight::Homing => 3.5,
        Flight::Boomerang => 2.0,
        Flight::Bank => 2.5,
        Flight::Steps => 3.0,
    }
}

/// The way a shot of flight `f` takes from the shooter whose middle is `from` to the aim point `to`, both on the page,
/// in the shape `variant` (counted modulo [`variants`]). Bends, swings and angles go to the left of the way the shot
/// travels where positive, as the page is seen (y grows down): up, for a shot going right.
///
/// - Straight: a straight line from the rim through the aim.
/// - Curve: a smooth bend from the rim to the aim, a quadratic Bezier whose middle passes the middle of the line from
///   the shooter's middle to the aim by a share of that line's length: 0 +0.25, 1 -0.25, 2 +0.5, 3 -0.5. It leaves
///   the rim straight out from the shooter's middle.
/// - Wave: the straight line from the rim to the aim plus a swing to its side of 24 sin(2.5 waves along it), 0 at both
///   ends: 0 at phase 0 (to the left first), 1 at phase half.
/// - Homing: leaves the rim at an angle off the straight line, 0 +35, 1 -35, 2 +70, 3 -70 degrees, and curves in to
///   arrive at the aim along that line: a cubic Bezier whose two handles each reach a third of the way from the rim
///   to the aim.
/// - Boomerang: out on Curve's bend, 0 +0.35, 1 -0.35, through the aim and on to its turning point
///   ([`Path::back_from`]), then back on the way out mirrored in the line from the rim to the turning point, to the
///   first point where it meets the shooter's rim, where it ends: it never passes inside the shooter's ball.
/// - Bank: 0 off the top edge (y 0), 1 off the bottom (y 640): a straight line from the rim towards the aim mirrored in
///   that edge, reflecting where it meets the edge (a point of the path) and on through the aim.
/// - Steps: three steps from the rim to the aim, each a move up or down and then a move across. The moves across split
///   the way across evenly and the moves up or down the way down, with 30 more on the middle step (0 up, 1 down) taken
///   back on the third, so even a level shot reads as steps. The corners stay sharp. Where its last move goes back
///   along the line from the shooter's middle to the aim (an exactly vertical shot's, whose moves across have no
///   length), it runs on along that line instead.
///
/// It never panics, whatever two points of the page it is given.
pub fn path(f: Flight, variant: u8, from: [f64; 2], to: [f64; 2]) -> Path {
    let v = usize::from(variant % variants(f));
    let line = Line::new(from, to);
    match f {
        Flight::Straight => straight(&line),
        Flight::Curve => curve(&line, CURVE_BENDS[v]),
        Flight::Wave => wave(&line, WAVE_PHASES[v]),
        Flight::Homing => homing(&line, HOMING_ANGLES[v]),
        Flight::Boomerang => boomerang(&line, BOOMERANG_BENDS[v]),
        Flight::Bank => bank(&line, BANK_EDGES[v]),
        Flight::Steps => steps(&line, STEPS_SWINGS[v]),
    }
}

/// Straight: from the rim towards the aim, through it and on.
fn straight(line: &Line) -> Path {
    let mut pen = Pen::start(line, line.rim(line.along));
    pen.line_to(line.to);
    pen.run_on();
    pen.finish(None)
}

/// Curve: the bend by `share` ([`Line::bend`]) from the rim to the aim, and on.
fn curve(line: &Line, share: f64) -> Path {
    let bend = line.bend(share);
    let mut pen = Pen::start(line, bend[0]);
    pen.follow(|t| quad(bend, t), line.to);
    pen.run_on();
    pen.finish(None)
}

/// Wave: the straight line from the rim to the aim with a swing to its side of 24 sin(2 pi (2.5 t + `phase`)) at `t`
/// of the way along (0 to 1), and on.
fn wave(line: &Line, phase: f64) -> Path {
    let rim = line.rim(line.along);
    let way = sub(line.to, rim);
    let side = unit(way).map_or(line.left, left_of);
    let mut pen = Pen::start(line, rim);
    pen.follow(
        |t| {
            let swing = WAVE_SWING * dmath::sin(dmath::TAU * (WAVES * t + phase));
            add(add(rim, scale(way, t)), scale(side, swing))
        },
        line.to,
    );
    pen.run_on();
    pen.finish(None)
}

/// Homing: leaves the rim `degrees` to the left of the line and curves in to arrive at the aim along it, a cubic
/// Bezier with handles a third of the way from the rim to the aim long; and on.
fn homing(line: &Line, degrees: f64) -> Path {
    let angle = degrees * dmath::PI / 180.0;
    let out = add(
        scale(line.along, dmath::cos(angle)),
        scale(line.left, dmath::sin(angle)),
    );
    let rim = line.rim(out);
    let handle = dist(rim, line.to) / 3.0;
    let way = [
        rim,
        add(rim, scale(out, handle)),
        sub(line.to, scale(line.along, handle)),
        line.to,
    ];
    let mut pen = Pen::start(line, rim);
    pen.follow(|t| cubic(way, t), line.to);
    pen.run_on();
    pen.finish(None)
}

/// Boomerang: out on the bend by `share` ([`Line::bend`]) through the aim and on to its turning point, then back on
/// the way out mirrored in the line from the rim to the turning point, to the first point where it meets the
/// shooter's rim.
fn boomerang(line: &Line, share: f64) -> Path {
    let bend = line.bend(share);
    let rim = bend[0];
    let mut pen = Pen::start(line, rim);
    pen.follow(|t| quad(bend, t), line.to);
    pen.run_on();
    let turn = pen.at;
    let back_from = pen.mark();
    let axis = unit(sub(turn, rim)).unwrap_or(line.along);
    let mirror = |p: [f64; 2]| {
        let off = sub(p, rim);
        add(rim, sub(scale(axis, 2.0 * dot(off, axis)), off))
    };
    // the way out mirrored comes in through the shooter's ball to the rim it left from: the way back stops at the rim
    pen.home = Some(line.from);
    pen.line_to(mirror(line.to));
    pen.follow(|t| mirror(quad(bend, 1.0 - t)), rim);
    pen.finish(Some(back_from))
}

/// Bank: from the rim straight towards the aim mirrored in the edge at `edge` (y 0 or 640), reflecting where that line
/// meets the edge, and on through the aim.
fn bank(line: &Line, edge: f64) -> Path {
    let ([x0, y0], [x1, y1]) = (line.from, line.to);
    let image = [x1, 2.0 * edge - y1];
    let rim = line.rim(unit(sub(image, line.from)).unwrap_or(line.along));
    // the line to the image crosses the edge near / (near + far) of the way along: the shooter's share of the two
    // points' distances from the edge
    let (near, far) = ((edge - y0).abs(), (edge - y1).abs());
    let k = if near + far > 0.0 { near / (near + far) } else { 0.5 };
    let mut pen = Pen::start(line, rim);
    pen.line_to([x0 + k * (x1 - x0), edge]);
    pen.mark();
    pen.line_to(line.to);
    pen.run_on();
    pen.finish(None)
}

/// Steps: from the rim, three times a move up or down and then a move across, with `swing` more on the middle step
/// and that much less on the third, to the aim; and on, along the line where the last move goes back along it.
fn steps(line: &Line, swing: f64) -> Path {
    let rim = line.rim(line.along);
    let ([x0, y0], [x3, y3]) = (rim, line.to);
    let (dx, dy) = (x3 - x0, y3 - y0);
    let (x1, x2) = (x0 + dx / 3.0, x0 + 2.0 * dx / 3.0);
    let (y1, y2) = (y0 + dy / 3.0, y0 + 2.0 * dy / 3.0 + swing);
    let mut pen = Pen::start(line, rim);
    for corner in [[x0, y1], [x1, y1], [x1, y2], [x2, y2], [x2, y3], [x3, y3]] {
        pen.line_to(corner);
    }
    // an exactly vertical shot's moves across have no length, and its third step can take it back up the shot
    if dot(pen.heading, line.along) < 0.0 {
        pen.heading = line.along;
    }
    pen.run_on();
    pen.finish(None)
}

/// The straight line from the shooter's middle to the aim point, which every flight's shape is set against.
struct Line {
    from: [f64; 2],
    to: [f64; 2],
    /// Its length.
    len: f64,
    /// Its direction, towards the aim (across to the right where the two points are one).
    along: [f64; 2],
    /// Square to it, to its left as the page is seen: up, for a line going right.
    left: [f64; 2],
}

impl Line {
    fn new(from: [f64; 2], to: [f64; 2]) -> Line {
        let along = unit(sub(to, from)).unwrap_or([1.0, 0.0]);
        Line {
            from,
            to,
            len: dist(from, to),
            along,
            left: left_of(along),
        }
    }

    /// The point of the shooter's rim in the direction `dir`, a unit vector.
    fn rim(&self, dir: [f64; 2]) -> [f64; 2] {
        add(self.from, scale(dir, BALL_R))
    }

    /// Curve's and Boomerang's bend by `share`: a quadratic Bezier from the rim to the aim, as its rim, the point it is
    /// pulled towards and the aim. Its middle (halfway in its parameter) passes the line's middle `share` of the line's
    /// length to the side. It leaves the rim straight out from the shooter's middle, towards the point twice that far
    /// to the side of the line's middle; its pull is half a radius short of that point, which keeps its middle there.
    fn bend(&self, share: f64) -> [[f64; 2]; 3] {
        let far = add(
            scale(add(self.from, self.to), 0.5),
            scale(self.left, 2.0 * share * self.len),
        );
        let out = unit(sub(far, self.from)).unwrap_or(self.along);
        [self.rim(out), sub(far, scale(out, 0.5 * BALL_R)), self.to]
    }
}

/// Puts a path's points down as its way is drawn: the way comes as corners, each kept on the page, and a point goes
/// down every [`SPACING`] along the straight pieces between them.
struct Pen {
    pts: Vec<[f64; 2]>,
    /// The last corner.
    at: [f64; 2],
    /// How far back along the way from `at` the last point lies.
    since: f64,
    /// The direction of the last piece that went somewhere: the way's direction at `at`.
    heading: [f64; 2],
    /// The middle of the ball whose rim ends the way, for a way going home: the way ends at the first point where it
    /// meets that rim. `None` for a way that ends where it is drawn to.
    home: Option<[f64; 2]>,
    /// Whether the way has met that rim and ended: the pen draws nothing more.
    home_reached: bool,
}

impl Pen {
    /// A pen on `start` (kept on the page), the path's first point, heading along `line` until a piece goes somewhere.
    fn start(line: &Line, start: [f64; 2]) -> Pen {
        let start = on_page(start);
        // room for a way twice the line's length and a little, so that most paths never need more
        let mut pts = Vec::with_capacity((2.0 * line.len.min(PAGE_W + PAGE_H) / SPACING) as usize + 64);
        pts.push(start);
        Pen {
            pts,
            at: start,
            since: 0.0,
            heading: line.along,
            home: None,
            home_reached: false,
        }
    }

    /// Draws on to `p` (kept on the page) in a straight piece, putting down the points that fall on it; for a way
    /// going home, only as far as the first point where it meets the home ball's rim, and nothing after that.
    fn line_to(&mut self, p: [f64; 2]) {
        if self.home_reached {
            return;
        }
        let mut p = on_page(p);
        if let Some(rim) = self.home.and_then(|middle| meets_rim(self.at, p, middle)) {
            p = on_page(rim);
            self.home_reached = true;
        }
        let piece = sub(p, self.at);
        let long = length(piece);
        if long > 0.0 {
            // how far along this piece the next point falls
            let mut s = SPACING - self.since;
            while s <= long {
                self.pts.push(on_page(add(self.at, scale(piece, s / long))));
                s += SPACING;
            }
            self.since = long + SPACING - s;
            self.heading = [piece[0] / long, piece[1] / long];
        }
        self.at = p;
    }

    /// Runs on in the way's direction, [`RUN_ON`] or to the page's edge, whichever comes first.
    fn run_on(&mut self) {
        let ([x, y], [hx, hy]) = (self.at, self.heading);
        let run = RUN_ON.min(room(self.at, self.heading));
        self.line_to([x + hx * run, y + hy * run]);
    }

    /// Puts a point down on the last corner, unless the last point is on it already (then that point moves onto the
    /// corner exactly), and returns its index; the next point goes down [`SPACING`] after it.
    fn mark(&mut self) -> usize {
        if self.since > NEAR {
            self.pts.push(self.at);
        } else if let Some(last) = self.pts.last_mut() {
            *last = self.at;
        }
        self.since = 0.0;
        self.pts.len() - 1
    }

    /// Draws the way `point_at` gives, from where the pen is (`point_at(0)`) to `end` (`point_at(1)`), in [`PIECES`]
    /// straight pieces.
    fn follow(&mut self, point_at: impl Fn(f64) -> [f64; 2], end: [f64; 2]) {
        for i in 1..PIECES {
            self.line_to(point_at(f64::from(i) / f64::from(PIECES)));
        }
        self.line_to(end);
    }

    /// The path drawn, its end a point, with a boomerang's turning point.
    fn finish(mut self, back_from: Option<usize>) -> Path {
        self.mark();
        Path {
            pts: self.pts,
            back_from,
        }
    }
}

/// The point `t` (0 to 1) of the way along the quadratic Bezier from `p[0]` to `p[2]` pulled towards `p[1]`.
fn quad(p: [[f64; 2]; 3], t: f64) -> [f64; 2] {
    let s = 1.0 - t;
    weigh(p, [s * s, 2.0 * s * t, t * t])
}

/// The point `t` (0 to 1) of the way along the cubic Bezier from `p[0]` to `p[3]` with handles `p[1]` and `p[2]`.
fn cubic(p: [[f64; 2]; 4], t: f64) -> [f64; 2] {
    let s = 1.0 - t;
    weigh(p, [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t])
}

/// The points `p` weighted by `w` and added up.
fn weigh<const N: usize>(p: [[f64; 2]; N], w: [f64; N]) -> [f64; 2] {
    p.iter().zip(w).fold([0.0, 0.0], |sum, (&q, w)| add(sum, scale(q, w)))
}

/// The first point of the straight piece from `a` to `b` on the rim of the ball whose middle is `c`, coming in from
/// outside the ball: `a` itself where `a` is inside it already, `None` where the piece stays outside it.
fn meets_rim(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Option<[f64; 2]> {
    // the piece is a + u (b - a) for u from 0 to 1, on the rim where |a - c + u (b - a)| is a radius: where
    // long u^2 + 2 away u + outside is 0
    let (off, piece) = (sub(a, c), sub(b, a));
    let (long, away, outside) = (dot(piece, piece), dot(off, piece), dot(off, off) - BALL_R * BALL_R);
    if outside < 0.0 {
        return Some(a);
    }
    let under_root = away * away - long * outside;
    if away >= 0.0 || under_root < 0.0 {
        // going away from the middle, or passing the ball by
        return None;
    }
    // the nearer of the two, written so that it keeps its digits where `a` is near the rim
    let u = outside / (under_root.sqrt() - away);
    (u <= 1.0).then(|| add(a, scale(piece, u)))
}

/// `p` kept on the page: moved to the nearest point of the page where it is off it.
fn on_page(p: [f64; 2]) -> [f64; 2] {
    [p[0].clamp(0.0, PAGE_W), p[1].clamp(0.0, PAGE_H)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_core::rng::Generator;

    /// Every flight.
    const ALL: [Flight; 7] = [
        Flight::Straight,
        Flight::Curve,
        Flight::Wave,
        Flight::Homing,
        Flight::Boomerang,
        Flight::Bank,
        Flight::Steps,
    ];

    /// The distance between two points.
    fn gap(a: [f64; 2], b: [f64; 2]) -> f64 {
        length(sub(b, a))
    }

    /// The index of the point of `pts` nearest `p`.
    fn nearest(pts: &[[f64; 2]], p: [f64; 2]) -> usize {
        (0..pts.len())
            .min_by(|&i, &j| gap(pts[i], p).total_cmp(&gap(pts[j], p)))
            .expect("a point")
    }

    /// Whether a way through `p` put down as `pts` passes it: a point within 1 of it (and a rounding's width).
    fn passes(pts: &[[f64; 2]], p: [f64; 2]) -> bool {
        gap(pts[nearest(pts, p)], p) <= 1.0 + 1e-9
    }

    /// How far `q` is from the stretch from `a` to `b`.
    fn off(q: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
        let ab = sub(b, a);
        let t = if dot(ab, ab) > 0.0 {
            (dot(sub(q, a), ab) / dot(ab, ab)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        gap(q, add(a, scale(ab, t)))
    }

    /// The direction from `a` to `b` in degrees up from across to the right (y grows down).
    fn rise(a: [f64; 2], b: [f64; 2]) -> f64 {
        dmath::atan2(a[1] - b[1], b[0] - a[0]) * 180.0 / dmath::PI
    }

    /// The most a run of offsets goes to the side `want` is on: its highest if `want` is above 0, else its lowest.
    fn farthest(offsets: impl Iterator<Item = f64>, want: f64) -> f64 {
        if want > 0.0 {
            offsets.fold(f64::MIN, f64::max)
        } else {
            offsets.fold(f64::MAX, f64::min)
        }
    }

    /// 100 pairs of balls' middles from a fixed seed, a shooter's and its target's: each a radius inside the page, the
    /// two at least two radii apart.
    fn random_pairs() -> Vec<([f64; 2], [f64; 2])> {
        let mut rng = Generator::new(17);
        let mut pairs = Vec::with_capacity(100);
        while pairs.len() < 100 {
            let mut ball = || {
                [
                    rng.uniform(BALL_R, PAGE_W - BALL_R),
                    rng.uniform(BALL_R, PAGE_H - BALL_R),
                ]
            };
            let (from, to) = (ball(), ball());
            if gap(from, to) >= 2.0 * BALL_R {
                pairs.push((from, to));
            }
        }
        pairs
    }

    /// The flights' shapes and flight times to the first contact, in beats.
    #[test]
    fn variants_and_flight_times() {
        let want = [
            (Flight::Straight, 1, 2.0),
            (Flight::Curve, 4, 2.5),
            (Flight::Wave, 2, 3.0),
            (Flight::Homing, 4, 3.5),
            (Flight::Boomerang, 2, 2.0),
            (Flight::Bank, 2, 2.5),
            (Flight::Steps, 2, 3.0),
        ];
        for (f, n, b) in want {
            assert_eq!((variants(f), beats(f)), (n, b), "{f:?}");
        }
    }

    /// A straight shot leaves the rim towards the aim and flies on the line through it, a point every 2 units (the
    /// last gap shorter), three radii past the aim; aimed near the page's edge it runs on only to the edge.
    #[test]
    fn straight_reaches_aim() {
        let (from, to) = ([120.0, 330.0], [600.0, 300.0]);
        let p = path(Flight::Straight, 0, from, to);
        let along = unit(sub(to, from)).expect("two points");
        let end = add(to, scale(along, RUN_ON));
        assert!(
            gap(p.pts[0], add(from, scale(along, BALL_R))) < 1e-9,
            "starts on the rim: {:?}",
            p.pts[0]
        );
        assert!(p.pts.iter().all(|&q| off(q, from, end) < 1e-9), "on the line");
        assert!(passes(&p.pts, to), "through the aim");
        assert!(gap(*p.pts.last().expect("points"), end) < 1e-9, "three radii past it");
        let gaps: Vec<f64> = p.pts.windows(2).map(|w| gap(w[0], w[1])).collect();
        let (last, rest) = gaps.split_last().expect("gaps");
        assert!(rest.iter().all(|g| (g - 2.0).abs() < 1e-9), "2 apart");
        assert!(*last > 0.0 && *last <= 2.0 + 1e-9, "the last gap: {last}");
        assert_eq!(p.back_from, None);
        let near_edge = path(Flight::Straight, 0, [120.0, 330.0], [700.0, 330.0]);
        assert_eq!(near_edge.pts.last(), Some(&[PAGE_W, 330.0]), "runs on only to the edge");
    }

    /// A curve's middle passes the line's middle by its variant's share of the distance, to the left of the way the
    /// shot travels where positive: up for a shot going right, down for one going left.
    #[test]
    fn curves_bend_both_ways() {
        // the shot's ends, and which way is to the left of it (y grows down)
        for (from, to, left) in [
            ([120.0, 320.0], [600.0, 320.0], -1.0),
            ([600.0, 320.0], [120.0, 320.0], 1.0),
        ] {
            for (v, share) in [(0, 0.25), (1, -0.25), (2, 0.5), (3, -0.5)] {
                let p = path(Flight::Curve, v, from, to);
                assert!(passes(&p.pts, to), "{v}: through the aim");
                let k = nearest(&p.pts, to);
                let want = left * share * 480.0;
                let far = farthest(p.pts[..=k].iter().map(|q| q[1] - 320.0), want);
                assert!((far - want).abs() < 1.0, "{from:?} {v}: bends {far}, not {want}");
            }
        }
    }

    /// A wave swings 24 either side of the line from the rim to the aim, 2.5 waves (it changes side 4 times): at phase
    /// 0 to the left first (up, for a shot going right), at phase half to the right.
    #[test]
    fn wave_swings_24_either_side() {
        let (from, to) = ([120.0, 320.0], [600.0, 320.0]);
        for (v, first) in [(0, -1.0), (1, 1.0)] {
            let p = path(Flight::Wave, v, from, to);
            // the swing up to the aim, which the line reaches 600 across
            let swing: Vec<f64> = p
                .pts
                .iter()
                .take_while(|q| q[0] <= 600.0)
                .map(|q| q[1] - 320.0)
                .collect();
            let (lo, hi) = (
                farthest(swing.iter().copied(), -1.0),
                farthest(swing.iter().copied(), 1.0),
            );
            assert!(
                (lo + 24.0).abs() < 0.1 && (hi - 24.0).abs() < 0.1,
                "{v}: swings {lo} to {hi}"
            );
            let sides: Vec<f64> = swing.iter().filter(|s| s.abs() > 1e-6).map(|s| s.signum()).collect();
            assert_eq!(sides[0], first, "{v}: which side first");
            assert_eq!(sides.windows(2).filter(|w| w[0] != w[1]).count(), 4, "{v}: 2.5 waves");
            assert!(passes(&p.pts, to), "{v}: through the aim");
        }
    }

    /// A homing shot leaves the rim at its variant's angle off the straight line (to the left of the way it travels
    /// where positive: up, for a shot going right) and curves in to the aim, arriving along the line.
    #[test]
    fn homing_leaves_at_its_angle() {
        let (from, to) = ([120.0, 320.0], [600.0, 320.0]);
        for (v, deg) in [(0, 35.0), (1, -35.0), (2, 70.0), (3, -70.0)] {
            let p = path(Flight::Homing, v, from, to);
            assert!(
                (rise(from, p.pts[0]) - deg).abs() < 1e-9,
                "{v}: leaves the rim at {deg}"
            );
            assert!((rise(p.pts[0], p.pts[1]) - deg).abs() < 2.0, "{v}: flies off at {deg}");
            assert!(passes(&p.pts, to), "{v}: through the aim");
            let end = *p.pts.last().expect("points");
            assert!(
                rise(to, end).abs() < 1.0,
                "{v}: arrives along the line and runs on: {end:?}"
            );
        }
    }

    /// A boomerang flies out on its bend (0.35 of the distance, to the left where positive) through the aim, turns
    /// three radii past it ([`Path::back_from`]) and comes back on the way out mirrored in the line from the rim to
    /// the turning point, ending where it meets the shooter's rim; no other flight turns back.
    #[test]
    fn boomerang_comes_back() {
        let (from, to) = ([120.0, 320.0], [600.0, 320.0]);
        for (v, want) in [(0, -0.35 * 480.0), (1, 0.35 * 480.0)] {
            let p = path(Flight::Boomerang, v, from, to);
            let k = p.back_from.expect("a boomerang turns");
            let (out, back) = (&p.pts[..=k], &p.pts[k..]);
            assert!(passes(out, to), "{v}: out through the aim");
            assert!(
                (gap(p.pts[k], to) - RUN_ON).abs() < 1e-9,
                "{v}: turns three radii past it"
            );
            let far = farthest(out.iter().map(|q| q[1] - 320.0), want);
            assert!((far - want).abs() < 1.0, "{v}: bends {far}, not {want}");
            let (rim, axis) = (
                p.pts[0],
                unit(sub(p.pts[k], p.pts[0])).expect("a turn away from the rim"),
            );
            let mirror = |q: [f64; 2]| {
                let d = sub(q, rim);
                add(rim, sub(scale(axis, 2.0 * dot(d, axis)), d))
            };
            for &q in back {
                assert!(passes(out, mirror(q)), "{v}: back mirrored: {q:?}");
            }
            let end = gap(*p.pts.last().expect("points"), from);
            assert!(
                (end - BALL_R).abs() < 1e-6,
                "{v}: ends on the rim, {end} from the middle"
            );
        }
        for f in ALL.into_iter().filter(|&f| f != Flight::Boomerang) {
            for v in 0..variants(f) {
                assert_eq!(path(f, v, from, to).back_from, None, "{f:?} {v}");
            }
        }
    }

    /// A boomerang's way back ends where it first meets the shooter's rim and never passes inside the shooter's
    /// ball: every point after its turning point is at least a radius from the shooter's middle, and its last point
    /// is on the rim.
    #[test]
    fn boomerang_ends_where_it_meets_its_rim() {
        let shots = [
            ([120.0, 320.0], [600.0, 320.0]),
            ([600.0, 320.0], [120.0, 320.0]),
            ([150.0, 420.0], [570.0, 260.0]),
            ([360.0, 100.0], [360.0, 540.0]),
            ([200.0, 500.0], [260.0, 470.0]),
        ];
        for (from, to) in shots.into_iter().chain(random_pairs()) {
            for v in 0..variants(Flight::Boomerang) {
                let p = path(Flight::Boomerang, v, from, to);
                let k = p.back_from.expect("a boomerang turns");
                let what = format!("{v} from {from:?} to {to:?}");
                for &q in &p.pts[k + 1..] {
                    assert!(
                        gap(q, from) >= BALL_R - 1e-9,
                        "{what}: {q:?} is inside the shooter's ball"
                    );
                }
                let end = gap(*p.pts.last().expect("points"), from);
                assert!(
                    (end - BALL_R).abs() < 1e-6,
                    "{what}: ends {end} from the shooter's middle"
                );
            }
        }
    }

    /// A bank shot flies straight at the edge, aimed at the aim mirrored in it, touches it (a point on the edge) and
    /// flies straight on through the aim: 0 off the top, 1 off the bottom.
    #[test]
    fn bank_touches_an_edge() {
        let (from, to) = ([120.0, 330.0], [600.0, 300.0]);
        for (v, edge) in [(0, 0.0), (1, PAGE_H)] {
            let p = path(Flight::Bank, v, from, to);
            let k = p.pts.iter().position(|q| q[1] == edge).expect("a point on the edge");
            let (rim, bounce, end) = (p.pts[0], p.pts[k], *p.pts.last().expect("points"));
            let image = [to[0], 2.0 * edge - to[1]];
            assert!(
                off(bounce, from, image) < 1e-9,
                "{v}: aimed at the aim mirrored in the edge"
            );
            assert!(
                p.pts[..=k].iter().all(|&q| off(q, rim, bounce) < 1e-9),
                "{v}: straight in"
            );
            assert!(
                p.pts[k..].iter().all(|&q| off(q, bounce, end) < 1e-9),
                "{v}: straight out"
            );
            assert!(
                passes(&p.pts, to) && nearest(&p.pts, to) > k,
                "{v}: through the aim after the edge"
            );
        }
    }

    /// Steps go in three steps, each a move up or down and then a move across: the moves across split the way across
    /// evenly, the moves up or down split the way down evenly, plus 30 on the middle step (0 up, 1 down) taken back on
    /// the third, so even a level shot reads as steps.
    #[test]
    fn steps_go_up_or_down_and_across() {
        for (from, to) in [([120.0, 320.0], [600.0, 320.0]), ([120.0, 500.0], [600.0, 200.0])] {
            for (v, swing) in [(0, -30.0), (1, 30.0)] {
                let p = path(Flight::Steps, v, from, to);
                let rim = p.pts[0];
                let [dx, dy] = sub(to, rim);
                let (x1, x2) = (rim[0] + dx / 3.0, rim[0] + 2.0 * dx / 3.0);
                let (y1, y2) = (rim[1] + dy / 3.0, rim[1] + 2.0 * dy / 3.0 + swing);
                let end = *p.pts.last().expect("points");
                let corners = [rim, [rim[0], y1], [x1, y1], [x1, y2], [x2, y2], [x2, to[1]], to, end];
                for &c in &corners[1..7] {
                    assert!(passes(&p.pts, c), "{from:?} {v}: by the corner {c:?}");
                }
                for &q in &p.pts {
                    let on_a_move = corners.windows(2).any(|w| off(q, w[0], w[1]) < 1e-9);
                    assert!(on_a_move, "{from:?} {v}: {q:?} off the steps");
                }
            }
        }
    }

    /// An exactly vertical steps shot has moves across of no length, and where its third step takes back the middle
    /// one's swing its last move goes back up the shot: it still runs on past the aim away from the shooter, along
    /// the shot.
    #[test]
    fn vertical_steps_run_on_away_from_the_shooter() {
        let from = [300.0, 200.0];
        for to in [[300.0, 266.0], [300.0, 300.0]] {
            let p = path(Flight::Steps, 1, from, to);
            let end = *p.pts.last().expect("points");
            assert!(gap(end, from) > gap(to, from), "to {to:?}: runs on to {end:?}");
        }
    }

    /// For 100 random pairs, every flight and variant starts on the shooter's rim, passes within 1 of the aim, puts
    /// its points at most 2 apart and runs on three radii past the aim or to the page's edge; only a boomerang turns
    /// back, and it ends on the shooter's rim.
    #[test]
    fn paths_start_on_the_rim_and_pass_the_aim() {
        let on_edge = |q: [f64; 2]| q[0].min(q[1]) < 1e-9 || q[0] > PAGE_W - 1e-9 || q[1] > PAGE_H - 1e-9;
        for (from, to) in random_pairs() {
            for f in ALL {
                for v in 0..variants(f) {
                    let p = path(f, v, from, to);
                    let what = format!("{f:?} {v} from {from:?} to {to:?}");
                    assert!((gap(p.pts[0], from) - BALL_R).abs() < 1e-9, "{what}: starts on the rim");
                    assert!(passes(&p.pts, to), "{what}: passes the aim");
                    assert!(
                        p.pts.windows(2).all(|w| gap(w[0], w[1]) <= 2.0 + 1e-9),
                        "{what}: 2 apart"
                    );
                    assert_eq!(p.back_from.is_some(), f == Flight::Boomerang, "{what}: turns back");
                    let run_end = p.back_from.map_or(*p.pts.last().expect("points"), |k| p.pts[k]);
                    let run = gap(run_end, to);
                    let ran = run <= RUN_ON + 1e-9 && (run >= RUN_ON - 1e-9 || on_edge(run_end));
                    assert!(ran, "{what}: runs on {run} to {run_end:?}");
                    if p.back_from.is_some() {
                        let end = gap(*p.pts.last().expect("points"), from);
                        assert!((end - BALL_R).abs() < 1e-6, "{what}: comes back to the rim");
                    }
                }
            }
        }
    }

    /// Every flight and variant stays on the page for 100 random pairs, and where a bend would leave it (a curve
    /// along the top) it runs along the edge.
    #[test]
    fn paths_stay_on_page() {
        let on_page = |q: &[f64; 2]| (0.0..=PAGE_W).contains(&q[0]) && (0.0..=PAGE_H).contains(&q[1]);
        for (from, to) in random_pairs() {
            for f in ALL {
                for v in 0..variants(f) {
                    let p = path(f, v, from, to);
                    assert!(
                        !p.pts.is_empty() && p.pts.iter().all(on_page),
                        "{f:?} {v} from {from:?} to {to:?}"
                    );
                }
            }
        }
        let p = path(Flight::Curve, 2, [120.0, 60.0], [600.0, 60.0]);
        assert!(
            p.pts.iter().all(on_page) && p.pts.iter().any(|q| q[1] == 0.0),
            "along the top edge"
        );
        assert!(
            p.pts.windows(2).all(|w| gap(w[0], w[1]) <= 2.0 + 1e-9),
            "2 apart along the edge"
        );
        assert!(passes(&p.pts, [600.0, 60.0]), "still through the aim");
    }

    /// Every flight and variant draws a path of points that are numbers on the page, without panicking, from odd
    /// points of the page too: its corners, points on its edges, a shot aimed at the shooter's own middle and one
    /// aimed inside the shooter's ball.
    #[test]
    fn odd_points_never_leave_the_page() {
        let corners = [[0.0, 0.0], [PAGE_W, 0.0], [0.0, PAGE_H], [PAGE_W, PAGE_H]];
        let edges = [[360.0, 0.0], [PAGE_W, 320.0], [360.0, PAGE_H], [0.0, 320.0]];
        let points: Vec<[f64; 2]> = corners.into_iter().chain(edges).chain([[360.0, 320.0]]).collect();
        let mut shots = Vec::new();
        for &from in &points {
            // every other point and this one (from and to the same)
            shots.extend(points.iter().map(|&to| (from, to)));
            // 10 from the shooter's middle, toward the page's middle: inside its ball
            let inward = unit(sub([360.0, 320.0], from)).unwrap_or([1.0, 0.0]);
            shots.push((from, add(from, scale(inward, 10.0))));
        }
        let on_page = |q: &[f64; 2]| (0.0..=PAGE_W).contains(&q[0]) && (0.0..=PAGE_H).contains(&q[1]);
        for (from, to) in shots {
            for f in ALL {
                for v in 0..variants(f) {
                    let p = path(f, v, from, to);
                    assert!(
                        !p.pts.is_empty() && p.pts.iter().all(|q| q[0].is_finite() && q[1].is_finite() && on_page(q)),
                        "{f:?} {v} from {from:?} to {to:?}: {:?}",
                        p.pts
                    );
                }
            }
        }
    }

    /// A path depends on its flight, variant and two points alone (nothing random): the same input draws the same
    /// path, a variant counts modulo the flight's variants, and each variant is its own shape.
    #[test]
    fn same_input_same_path() {
        let (from, to) = ([150.0, 420.0], [570.0, 260.0]);
        for f in ALL {
            let n = variants(f);
            for v in 0..n {
                let p = path(f, v, from, to);
                assert_eq!(path(f, v, from, to), p, "{f:?} {v}");
                assert_eq!(path(f, v + n, from, to), p, "{f:?} {v} + {n}");
                for w in v + 1..n {
                    assert_ne!(path(f, w, from, to), p, "{f:?} {v} and {w}");
                }
            }
        }
    }
}
