//! BASS RECORDER's show ([`Show`]): its four attacks as Bar Fight's page draws them. A recorder records: it is the hub of an
//! open reel of brown tape, and what it does it does twice.
//!
//! - Ordinary, Playback (boomerang, plain hit): out on its ribbon runs the enemy's own double, wound of glossy brown tape. It
//!   does all he does, half a beat late, the hop on to him too; or it shows him beforehand what is coming, a lemon; or it is
//!   a copy of a copy of a copy, and he ends up as one more. If he is gone, it bursts as he did, a beat and a half late.
//! - LV2, PAUSE (freeze): he dances, and at the top of his highest hop two cream bars slam in: he hangs there, pear-shaped,
//!   a tear or two across the picture, all through his lost turn, until the rest of the hop comes at once.
//! - LV3, STUCK ON REPEAT (three shots): a water balloon bursts on him, the tape is wound back and he is dry, and again; the
//!   third time it stops before his nose, and he has to know.
//! - LOW, HOT CROSS BUNS (every ball): a black tray, and on the tune's three notes a white cross on every one of them, baked
//!   to round shiny buns; and somebody made of brown tape could not wait.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, smooth,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, Kept, LOW, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, Wear, Worn,
    blob, grow, hex, jagged, jolt, mix, up,
};

use super::parts::{CREAM, CREAM_LO, Eyes, STEEL, STEEL_LO};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(playback).hit(OWN).cold().keeps(souvenirs),
    lv2: Act::new(pause).marks(dented).hit(OWN).cold().keeps(souvenirs),
    lv3: Act::new(on_repeat).marks(puddle).hit(OWN).cold().keeps(souvenirs),
    low: Act::new(hot_cross_buns)
        .marks(baked_here)
        .hit(OWN)
        .cold()
        .keeps(souvenirs),
    wears: Some(worn),
};

/// Its hits: the star where the double touches is drawn by the act, and the ball's jolt goes into the act's own pose, so
/// that its eyes go with it.
const OWN: Hit = Hit {
    star: 0.0,
    jolt: 0.0,
    ..Hit::FULL
};

// ---- tape

/// The tape, its lit side, the line between two windings and the light on it; the wood of a reel's hub.
const TAPE: Col = hex(0x4a2614);
const TAPE_HI: Col = hex(0x86502c);
const GROOVE: Col = hex(0x2a130c);
const GLOSS: Col = hex(0xffe9c4);
const WOOD: Col = hex(0xc98a4b);
/// The card of the double's mat: your cream one on a brown photograph.
const SEPIA: Col = hex(0xd8ae7a);

/// What a body looks like from outside: how far its rim is from its middle at an angle of its own page (y up).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    Ball,
    /// Drawn out long, and crooked.
    Egg,
    /// Five bumps, and no two the same.
    Potato,
    /// Thin above and fat below.
    Pear,
}

impl Shape {
    fn reach(self, a: f64) -> f64 {
        match self {
            Shape::Ball => 1.0,
            Shape::Egg => 1.02 + 0.2 * cos(2.0 * (a - 1.3)) + 0.06 * cos(3.0 * a + 0.6),
            Shape::Potato => 1.0 + 0.13 * cos(2.0 * a + 0.3) + 0.09 * cos(3.0 * a - 0.9) + 0.07 * cos(5.0 * a + 1.4),
            Shape::Pear => 1.0,
        }
    }

    /// Whether its own point `p` lies in it.
    fn holds(self, p: P) -> bool {
        dist((0.0, 0.0), p) <= self.reach(angle((0.0, 0.0), p))
    }

    /// Its outline, `k` of its size.
    fn rim(self, k: f64) -> Vec<P> {
        if self == Shape::Pear {
            // half its width at some heights, from its foot up
            const HALF: [P; 9] = [
                (-1.12, 0.0),
                (-1.02, 0.52),
                (-0.72, 0.9),
                (-0.3, 0.98),
                (0.06, 0.78),
                (0.4, 0.52),
                (0.85, 0.47),
                (1.2, 0.3),
                (1.32, 0.0),
            ];
            let one = |side: f64| HALF.iter().map(move |&(y, x)| (side * k * x, k * y));
            let pts: Vec<P> = one(1.0).chain(one(-1.0).rev().skip(1)).collect();
            return smooth(&pts, 4);
        }
        (0..44)
            .map(|i| f64::from(i) * TAU / 44.0)
            .map(|a| polar((0.0, 0.0), a, k * self.reach(a)))
            .collect()
    }
}

/// How a ball acts: what is asked of the real one and of its double is the same thing.
#[derive(Clone, Copy, Debug)]
struct Move {
    off: P,
    lift: f64,
    /// Degrees, as a ball is rolled.
    roll: f64,
    squash: f64,
    way: f64,
    size: f64,
    look: P,
    open: f64,
    wide: f64,
}

impl Move {
    const REST: Move = Move {
        off: (0.0, 0.0),
        lift: 0.0,
        roll: 0.0,
        squash: 0.0,
        way: PI / 2.0,
        size: 1.0,
        look: (0.0, 0.0),
        open: 1.0,
        wide: 1.0,
    };

    fn eyes(&self, lid: Col) -> Eyes {
        Eyes {
            look: self.look,
            open: self.open,
            wide: self.wide,
            lid,
        }
    }
}

/// Where the eyes sit on a ball `r` in radius round `at`, rolled by `roll`: over its instrument, which stays to be seen.
fn brow(at: P, r: f64, roll: f64) -> P {
    (at.0 + 0.24 * r * sin(roll), at.1 - 0.24 * r * cos(roll))
}

/// A body that acts: `at` is where it stands, `m` what it does there.
#[derive(Clone, Copy, Debug)]
struct Body {
    at: P,
    h: f64,
    r: f64,
    shape: Shape,
    /// Whose instrument is on it, and how far that is turned round (radians).
    side: usize,
    turned: f64,
    m: Move,
}

impl Body {
    fn middle(&self) -> P {
        (self.at.0 + self.m.off.0, self.at.1 + self.m.off.1)
    }

    /// Its page: rolled, then squashed along the angle `m.way` of the screen.
    fn place(&self, h: f64) -> Place {
        let m = &self.m;
        let at = up(self.middle(), self.h + m.lift + h);
        let mut place = Place::facing(at, m.roll.to_radians());
        let (c, s) = (cos(m.way), sin(m.way));
        let (on, across) = (1.0 + m.squash, 1.0 - 0.75 * m.squash);
        let k = self.r * m.size;
        let press = |v: P| {
            let (a, b) = (v.0 * c + v.1 * s, v.1 * c - v.0 * s);
            let (a, b) = (k * a * on, k * b * across);
            (a * c - b * s, a * s + b * c)
        };
        (place.x, place.y) = (press(place.x), press(place.y));
        place
    }

    /// Its instrument, which lies on it.
    fn face(&self, fx: &mut Fx) {
        let m = &self.m;
        let (at, roll) = (self.middle(), m.roll.to_radians());
        let h = self.h + m.lift;
        let k = self.r * m.size;
        let low = (at.0 - 0.12 * k * sin(roll), at.1 + 0.12 * k * cos(roll));
        // (its shadow falls as far as it is high: it lies on the body, whatever that does)
        fx.instrument(self.side, up(low, h.min(MID)), 1.15 * k * grow(h), roll + self.turned);
    }

    fn eyes(&self, fx: &mut Fx, lid: Col) {
        let m = &self.m;
        let (at, roll, k) = (self.middle(), m.roll.to_radians(), self.r * m.size);
        m.eyes(lid)
            .draw(fx, up(brow(at, k, roll), self.h + m.lift + 0.06), k, roll);
    }
}

/// A body wound of tape: the windings lie across it, two more go round the other way, and each has its light.
fn wound(fx: &mut Fx, b: &Body, eyes: bool) {
    if b.r * b.m.size < 0.08 {
        return;
    }
    let mut t = Tool::new(b.place(0.0));
    t.slab(&b.shape.rim(1.0), TAPE).slab(&b.shape.rim(0.97), GROOVE).flat();
    let strip = |t: &mut Tool, slant: f64, v0: f64, v1: f64, col: Col, part: (f64, f64)| {
        let (c, s) = (cos(slant), sin(slant));
        let on = |u: f64, v: f64| (u * c - v * s, u * s + v * c);
        // how far along it goes before it is off the body
        let far = |v: f64, way: f64| {
            let mut u = 0.0;
            while u < 1.6 && b.shape.holds(on(way * (u + 0.05), v)) {
                u += 0.05;
            }
            way * u
        };
        let edge = |v: f64, back: bool| -> Vec<P> {
            let (p, q) = (far(v, -1.0), far(v, 1.0));
            (0..=8)
                .map(|i| f64::from(if back { 8 - i } else { i }) / 8.0)
                .map(|u| lerp(part.0, part.1, u))
                .map(|u| on(lerp(p, q, u), v - 0.12 * bump(u)))
                .collect()
        };
        let mut pts = edge(v0, false);
        pts.extend(edge(v1, true));
        t.slab(&pts, col).flat();
    };
    // each winding lies half on the one before: a dark edge, the brown, and the light on it at one place, as on a spool
    for i in 0..4 {
        let v = -0.98 + 0.5 * f64::from(i);
        strip(&mut t, 0.3, v + 0.06, v + 0.42, TAPE_HI, (0.0, 1.0));
        strip(&mut t, 0.3, v + 0.1, v + 0.3, GLOSS, (0.09, 0.2));
        strip(&mut t, 0.3, v + 0.1, v + 0.3, GLOSS, (0.25, 0.29));
    }
    fx.tool(t);
    b.face(fx);
    if eyes {
        b.eyes(fx, TAPE_HI);
    }
}

/// One eye alone, `r` big round `c`, for a face whose two are not a pair.
fn eye(t: &mut Tool, c: P, r: f64, look: P, open: f64, lid: Col) {
    t.oval(c, r, 1.12 * r, WHITE).flat();
    if open > 0.15 {
        let p = (c.0 + 0.45 * r * look.0, c.1 + 0.45 * r * look.1);
        t.oval(p, 0.45 * r, 0.48 * r, INK).flat();
    }
    if open < 0.98 {
        let shut = open < 0.15;
        let edge = if shut { -1.2 } else { 2.0 * open - 1.0 };
        let all: Vec<P> = (0..20)
            .map(|i| f64::from(i) * TAU / 20.0)
            .map(|a| (c.0 + 1.04 * r * cos(a), c.1 + 1.16 * r * sin(a)))
            .collect();
        t.slab(&cut(&all, c.1 + 1.12 * r * edge, c.1 + 9.0), lid).flat();
        let (half, y) = if shut {
            (0.95 * r, c.1 - 0.2 * r)
        } else {
            (r * (1.0 - 0.5 * edge.abs()), c.1 + 1.12 * r * edge)
        };
        let sag = if shut { 0.5 * r } else { 0.0 };
        t.taper(&[(c.0 - half, y), (c.0, y - sag), (c.0 + half, y)], 0.06, 0.06, INK)
            .flat();
    }
}

/// What of the shape `pts` lies between the heights `y0` and `y1` of its own page.
fn cut(pts: &[P], y0: f64, y1: f64) -> Vec<P> {
    let clip = |pts: &[P], y: f64, up: f64| -> Vec<P> {
        let mut out = Vec::with_capacity(pts.len() + 2);
        for (i, &p) in pts.iter().enumerate() {
            let q = pts[(i + 1) % pts.len()];
            let (a, b) = (up * (p.1 - y), up * (q.1 - y));
            if a >= 0.0 {
                out.push(p);
            }
            if (a > 0.0 && b < 0.0) || (a < 0.0 && b > 0.0) {
                out.push(along(p, q, a / (a - b)));
            }
        }
        out
    };
    clip(&clip(pts, y0, 1.0), y1, -1.0)
}

/// The parts of a body of glass, for a ball that is not round any more: its bright rim, its drink, the light on it. Only what
/// lies between `y0` and `y1` of it, moved by `by`.
fn blown(t: &mut Tool, shape: Shape, glass: Col, y0: f64, y1: f64, by: f64) {
    let part = |k: f64, lo: f64, hi: f64| -> Vec<P> {
        (cut(&shape.rim(k), lo.max(y0), hi.min(y1)).into_iter())
            .map(|p| (p.0 + by, p.1))
            .collect()
    };
    let mut lay = |k: f64, lo: f64, hi: f64, col: Col, flat: bool| {
        let pts = part(k, lo, hi);
        if pts.len() > 2 {
            t.slab(&pts, col);
            if flat {
                t.flat();
            }
        }
    };
    lay(1.0, -9.0, 9.0, mix(glass, WHITE, 0.2), false);
    lay(0.88, -9.0, 9.0, mix(glass, INK, 0.14), true);
    lay(0.88, -9.0, -0.25, mix(glass, INK, 0.3), true);
    if (y0..y1).contains(&0.6) {
        t.oval((by - 0.42, 0.58), 0.2, 0.13, WHITE).flat();
    }
}

/// A mat like the balls', `turn`ed a little, its frame `frame` and its card `card`: the double's own of tape, or a real one that
/// somebody has picked up: then it is seen from the side, less `wide` or `high` than as it lies (1).
fn mat(fx: &mut Fx, at: P3, turn: f64, (wide, high): P, frame: Col, card: Col) {
    let mut t = Tool::new(Place::facing(at, turn).scaled(wide, high));
    let square = |h: f64, r: f64| -> Vec<P> {
        [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .iter()
            .flat_map(|&(x, y): &P| {
                let c = (x * (h - r), y * (h - r));
                let from = angle((0.0, 0.0), (x, y)) - PI / 4.0;
                (0..=4).map(move |i| polar(c, from + PI / 8.0 * f64::from(i), r))
            })
            .collect()
    };
    t.slab(&square(1.38, 0.3), frame);
    t.slab(&square(1.12, 0.16), card).flat();
    fx.tool(t);
}

/// The ribbon through `pts`: flat tape that turns over as it runs, `turned` along, from its underside to its glossy one.
fn ribbon(fx: &mut Fx, h: f64, pts: &[P], w: f64, turned: f64) {
    let w = w * fx.solid;
    if pts.len() < 2 || w < 0.02 {
        return;
    }
    let mut on = 0.0;
    let mut band = Vec::with_capacity(pts.len());
    let mut gloss = Vec::with_capacity(pts.len());
    for (i, &p) in pts.iter().enumerate() {
        if i > 0 {
            on += dist(pts[i - 1], p);
        }
        let flat = cos(1.1 * on - turned);
        let half = w * (0.45 + 0.55 * flat.abs());
        band.push((p, half));
        gloss.push((p, 0.34 * half * seg(flat, 0.0, 0.5)));
    }
    fx.band(h, band, TAPE_HI, 0.0, true, 1.0);
    fx.band(h, gloss, GLOSS, 0.0, false, 0.9);
}

/// The way of a slack ribbon from `p` to `q`: waves of `amp` running along it, still at both ends.
fn slack(p: P, q: P, amp: f64, phase: f64) -> Vec<P> {
    let (way, long) = (angle(p, q), dist(p, q));
    let n = (3.0 * long).clamp(6.0, 60.0) as u32;
    (0..=n)
        .map(|i| f64::from(i) / f64::from(n))
        .map(|u| {
            let ends = seg(u, 0.0, 0.12) * seg(1.0 - u, 0.0, 0.1);
            off(along(p, q, u), way, 0.0, amp * ends * sin(1.5 * u * long + phase))
        })
        .collect()
}

/// An open reel round `at`, `r` in radius and turned by `turn`, `full` of tape: a pale flange with three windows, through
/// which one sees the brown pack. Its hub is what lies on it, or (`hub`) the head of a recorder, of wood with its little window.
fn reel(fx: &mut Fx, at: P3, r: f64, turn: f64, full: f64, hub: bool) {
    let mut t = Tool::new(Place::facing(at, turn).scaled(r, r));
    t.oval((0.0, 0.0), 1.0, 1.0, CREAM);
    for i in 0..3 {
        let mid = f64::from(i) * TAU / 3.0;
        let window = |r0: f64, r1: f64, half: f64| -> Vec<P> {
            let arc = |r: f64, a: f64, b: f64| {
                (0..=8).map(move |k| polar((0.0, 0.0), mid + lerp(a, b, f64::from(k) / 8.0), r))
            };
            arc(r1, -half, half).chain(arc(r0, 0.8 * half, -0.8 * half)).collect()
        };
        t.slab(&window(0.3, 0.86, 0.8), INK).flat();
        t.slab(&window(0.3, lerp(0.42, 0.82, full), 0.76), TAPE).flat();
        t.slab(&window(0.5, 0.56, 0.72), TAPE_HI).flat();
        t.slab(&window(0.68, 0.74, 0.72), TAPE_HI).flat();
    }
    if hub {
        t.oval((0.0, 0.0), 0.36, 0.36, WOOD)
            .bar(-0.13, -0.02, 0.13, 0.16, INK)
            .flat()
            .slab(&[(-0.13, -0.02), (0.13, -0.02), (0.08, -0.2), (-0.08, -0.2)], CREAM)
            .flat();
    }
    fx.tool(t);
}

// ---- who is struck

/// The ball it is all about: the first one that is struck, or the bare place it went for.
#[derive(Clone, Copy, Debug)]
struct You {
    blow: Option<Blow>,
    /// The blow of the turn that bursts it, if one does: this one, or a later one that comes with it.
    ends: Option<Blow>,
    ball: Option<usize>,
    at: P,
    side: usize,
    glass: Col,
}

/// How far a ball that acts is always off its place, too little to be seen: what it wears can tell by it that it does
/// ([`worn`]).
const STIRS: f64 = 0.002;

impl You {
    /// The first one this turn's shot strikes itself.
    fn of(s: &Strike) -> You {
        let to = s.shots.first().map_or(s.to, |shot| shot.at(1.0).0);
        You::by(s, s.blows.iter().find(|b| b.kind == HitKind::Own), to)
    }

    /// The one `blow` strikes; without one, nobody, at `to`.
    fn by(s: &Strike, blow: Option<&Blow>, to: P) -> You {
        You {
            blow: blow.copied(),
            ends: blow.and_then(|own| s.blows.iter().find(|b| b.ball == own.ball && b.popped).copied()),
            ball: blow.map(|b| b.ball),
            at: blow.map_or(to, |b| b.at),
            side: if blow.is_some_and(|b| b.friendly) {
                s.side
            } else {
                1 - s.side
            },
            glass: blow.map_or(WHITE, |b| b.glass),
        }
    }

    /// Whether it is gone by now. (While the picture stands still on the blow that bursts it, it is still there.)
    fn gone(&self) -> bool {
        self.blow.is_none() || self.burst().is_some()
    }

    /// Seconds since it burst, if it has.
    fn burst(&self) -> Option<f64> {
        self.ends.map(|b| b.age).filter(|&age| age > 1e-6)
    }

    /// Whether this very blow bursts it.
    fn pops(&self) -> bool {
        self.blow.is_none_or(|b| b.popped)
    }

    fn domed(&self) -> bool {
        self.blow.is_some_and(|b| b.shielded)
    }

    /// What becomes of `m` with the blow's jolt on top.
    fn jolted(&self, m: Move) -> Pose {
        let j = self.blow.filter(|b| !b.shielded).map_or(Pose::REST, |b| jolt(&b, 1.0));
        let pressed = j.squash.abs() > m.squash.abs();
        Pose {
            off: (m.off.0 + j.off.0 + STIRS, m.off.1 + j.off.1),
            lift: m.lift + j.lift,
            size: m.size * j.size,
            squash: if pressed { j.squash } else { m.squash },
            way: if pressed { j.way } else { m.way },
            roll: m.roll + j.roll,
            white: j.white,
            glow: 0.0,
        }
    }

    /// The real ball does `m`, the blow's jolt on top, and has eyes if it is to have them.
    fn acts(&self, fx: &mut Fx, m: Move, eyes: bool) {
        let (Some(ball), false) = (self.ball, self.gone()) else {
            return;
        };
        fx.pose(ball, self.jolted(m));
        if eyes {
            self.eyes(fx, m);
        }
    }

    /// Its eyes where the ball is as it does `m`.
    fn eyes(&self, fx: &mut Fx, m: Move) {
        if self.ball.is_some() && !self.gone() {
            let pose = self.jolted(m);
            let at = (self.at.0 + pose.off.0, self.at.1 + pose.off.1);
            let roll = pose.roll.to_radians();
            let at = up(brow(at, pose.size, roll), MID + 0.3 + pose.lift);
            m.eyes(mix(self.glass, INK, 0.45)).draw(fx, at, pose.size, roll);
        }
    }
}

/// The shooter is the hub of its own reel, which jumps out round it at `opens` and turns by `turn`.
fn spool(fx: &mut Fx, s: &Strike, turn: f64, full: f64) {
    let k = pop(s.on(-4.0, -3.6)) * (1.0 - ei(s.on(3.9, 4.3)));
    if k > 0.05 {
        reel(fx, up(s.me, LOW), 2.15 * k, turn, full, false);
    }
}

// ---- PLAYBACK

/// How far from you the double stands.
const APART: f64 = 3.0;

/// Playback: the double, late, or early, or worse every time.
fn playback(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    fx.no_ring();
    let you = You::of(s);
    match s.nth % 3 {
        0 => echo(fx, s, &you),
        1 => spoiler(fx, s, &you),
        _ => copies(fx, s, &you),
    }
}

/// The ribbon from the reel to the back of what hangs on it, `c`; `tight` 1 as it pulls.
fn leash(fx: &mut Fx, s: &Strike, c: P, tight: f64) {
    let pts = slack(s.me, c, 0.45 * (1.0 - tight), 2.0 * s.t);
    ribbon(fx, LOW + 0.3, &pts, 0.24, 3.0 * s.t);
}

/// What the tape does to whom it meets on its way back: a loop of the ribbon between the reel and the back of what hangs on
/// it, `c`, runs out and cracks like a whip.
fn lash(fx: &mut Fx, s: &Strike, c: P) {
    let from = along(c, s.me, (2.2 / dist(c, s.me).max(0.1)).min(0.5));
    for b in s.blows.iter().filter(|b| b.kind == HitKind::Glance) {
        let at = 0.5 * b.slot as f64;
        let (out, back) = (ei(s.on(at - 0.5, at)), eo(s.on(at + 0.12, at + 0.6)));
        let u = out * (1.0 - back);
        if u < 0.03 {
            continue;
        }
        let way = angle(from, b.at);
        let tip = along(from, polar(b.at, way, -1.0), u);
        let side = if b.at.1 < from.1 { 1.6 } else { -1.6 };
        let mid = off(from, way, 0.55 * dist(from, tip), side * bump(0.3 + 0.7 * u));
        ribbon(fx, LOW + 0.3, &curve(from, mid, tip, 18), 0.22, 5.0 * s.t);
        fx.star(
            up(tip, MID + 0.2),
            1.1,
            s.col,
            s.since_eighth(b.slot),
            s.seed + 7 + b.i as u64,
        );
    }
}

/// The double's own mat, `laid` flat under it at `at`.
fn its_mat(fx: &mut Fx, s: &Strike, at: P, laid: f64) {
    if laid > 0.05 {
        mat(fx, up(at, LOW), -0.09 * s.dir(), (1.0, laid), TAPE_HI, SEPIA);
    }
}

/// What you do, by the beat: lean left, lean right, hop; and after the blow shake yourself, and squint at the other one, who
/// is on the side `to` (1 to the right).
fn dance(b: f64, to: f64) -> Move {
    let lean = eo(seg(b, -2.5, -2.25)) * -1.0 + 2.0 * eo(seg(b, -1.5, -1.25)) - eo(seg(b, -0.5, -0.35));
    let hop = bump(seg(b, -0.5, -0.06));
    let shakes = (1.0..1.45).contains(&b);
    let shake = f64::from(shakes) * sin(TAU * 3.0 * (b - 1.0) / 0.45);
    let squint = eo(seg(b, 2.0, 2.2));
    Move {
        off: (
            0.5 * lean + 0.24 * shake + 0.5 * to * squint,
            -1.2 * hop + 0.1 * lean.abs(),
        ),
        lift: 1.6 * hop,
        roll: 20.0 * lean + 32.0 * shake + 19.0 * to * squint,
        squash: 0.16 * hop,
        look: if lean.abs() > 0.3 {
            (0.9 * lean, 0.0)
        } else {
            (0.95 * to, 0.0)
        },
        open: if shakes { 0.05 } else { 1.0 - 0.6 * squint },
        ..Move::REST
    }
}

/// The first time it does all you do, half a beat late: also the hop, and that is on to you.
fn echo(fx: &mut Fx, s: &Strike, you: &You) {
    let d = s.dir();
    let home = (you.at.0 - APART * d, you.at.1 + 0.15);
    let gone = you.gone();
    // your part
    let mut m = dance(s.b, -d);
    if (0.0..1.0).contains(&s.b) {
        (m.look, m.wide) = ((-0.7 * d, 0.9), 1.2);
    } else if s.b > 3.55 {
        (m.open, m.wide) = (1.0, 1.25);
    }
    you.acts(fx, m, s.b > -3.2);
    // its part
    let comes = s.on(-4.0, -3.1);
    let mut it = dance(s.b - 0.5, d);
    let on_you = (d * (APART - 1.0), if you.domed() { -1.9 } else { -1.05 });
    let (go, back) = (s.on(-0.42, 0.0), s.on(0.5, 0.95));
    if (-0.5..1.0).contains(&s.b) || gone && s.b > 0.0 {
        let p = if s.b < 0.0 {
            along((0.0, 0.0), on_you, go)
        } else {
            along(on_you, (0.0, 0.0), eio(back))
        };
        it = Move {
            off: (p.0, p.1 - 1.3 * bump(go) - 0.7 * bump(back)),
            lift: 1.8 * bump(go) + 1.0 * bump(back),
            roll: 14.0 * d * go * (1.0 - back),
            squash: 0.18 * bump(go) - 0.22 * fade(s.now, 0.35) * f64::from(s.b >= 0.0),
            look: (0.6 * d, -0.9),
            ..Move::REST
        };
    }
    let yank = if gone { 0.0 } else { s.on(3.5, 4.0) };
    let mut at = home;
    if comes < 1.0 {
        at = along(s.me, home, eo(comes));
        it.lift = 1.5 * bump(comes);
    }
    if yank > 0.0 {
        at = along(home, s.me, 0.75 * ei(yank));
        (it.squash, it.way) = (0.35 * bump(yank), angle(home, s.me));
        (it.open, it.wide) = (1.0, 1.3);
        it.size = 1.0 - ei(s.on(3.8, 4.1));
    }
    if gone && s.b >= 1.0 {
        // (it looks at the empty mat; and at you, who are looking on)
        it.look = if s.b < 1.3 { (d, -0.1) } else { (0.0, 0.0) };
        it.wide = 1.0 + 0.3 * s.on(1.25, 1.4);
        it.size = 1.0 + 0.12 * s.on(1.3, 1.5);
    }
    let body = Body {
        at,
        // (over you while it is on you, else on its mat as you are on yours)
        h: if (-0.42..1.0).contains(&s.b) { MID } else { LOW },
        r: 1.0,
        shape: Shape::Ball,
        side: you.side,
        turned: 0.0,
        m: it,
    };
    let c = body.middle();
    let bursts = gone && s.b >= 1.5;
    its_mat(fx, s, home, pop(s.on(-3.2, -2.9)) * (1.0 - ei(s.on(3.4, 3.7))));
    if !bursts {
        leash(fx, s, (c.0 - 0.7 * d, c.1), yank.max(1.0 - comes));
    }
    spool(fx, s, turning(s), 1.0);
    lash(fx, s, home);
    fx.star(up(along(c, you.at, 0.5), MID), 1.7, s.col, s.now, s.seed);
    if !bursts {
        wound(fx, &body, s.b > -3.8);
    } else {
        curls(fx, s, home, s.since(1.5));
    }
}

/// How far the shooter's reel has turned: forward by jerks on the beats as it plays out, and back as it winds in.
fn turning(s: &Strike) -> f64 {
    let step = s.b.floor() + eo(seg(s.b - s.b.floor(), 0.0, 0.6));
    s.dir() * (0.7 * step - 9.0 * ei(s.on(3.4, 4.2)))
}

/// It bursts as you did, `age` seconds ago: the star, and in place of splinters curls of tape.
fn curls(fx: &mut Fx, s: &Strike, at: P, age: f64) {
    fx.star(up(at, MID), 2.2, TAPE_HI, age, s.seed + 31);
    fx.shock(at, 3.4, seg(age, 0.0, 0.5), TAPE_HI);
    let u = seg(age, 0.0, 0.8);
    for i in 0..9u64 {
        let way = (i as f64 + 0.6 * rnd(s.seed, 300 + i)) * TAU / 9.0;
        let far = (1.4 + 1.8 * rnd(s.seed, 320 + i)) * eo(u);
        let p = polar(at, way, far);
        curl(fx, up(p, LOW + 3.4 * bump(u)), 0.6, way + 5.0 * u, i % 2 == 0, 0.13);
    }
}

/// A curl of tape, `r` big and `wide`: a turn and a half, one end out.
fn curl(fx: &mut Fx, at: P3, r: f64, turn: f64, other: bool, wide: f64) {
    let place = Place::facing(at, turn).scaled(if other { -r } else { r }, r);
    let pts: Vec<P> = (0..=16)
        .map(|i| f64::from(i) / 16.0)
        .map(|u| place.point(off(polar((0.0, 0.0), 7.4 * u, lerp(0.3, 0.85, u)), 0.0, 1.1 * u, 0.0)))
        .collect();
    ribbon(fx, at.2, &pts, wide, 0.6);
}

// ---- the second time: it shows what is coming

/// What runs out of a lemon, and out of one of tape.
const JUICE: Col = hex(0xfff27a);
const JUICE_LO: Col = hex(0xe0ac66);

/// A lemon, wound of tape (`brown`) or real, `k` big; `flat` 1 as it lies burst.
fn lemon(fx: &mut Fx, at: P3, k: f64, roll: f64, brown: bool, flat: f64) {
    let (skin, light, leaf) = if brown {
        (hex(0xc58645), GLOSS, TAPE_HI)
    } else {
        (hex(0xffe21f), WHITE, hex(0x2fae4a))
    };
    let place = Place::facing(at, roll).scaled(k * (1.0 + 0.4 * flat), k * (1.0 - 0.5 * flat));
    let mut t = Tool::new(place);
    // two noses, a fat body, a leaf: a lemon and no ball
    t.taper(&[(-0.95, 0.02), (-0.6, 0.0)], 0.13, 0.3, skin)
        .taper(&[(0.95, 0.06), (0.6, 0.02)], 0.13, 0.3, skin)
        .oval((0.0, 0.0), 0.78, 0.58, skin);
    if brown {
        for x in [-0.45, -0.1, 0.25] {
            t.taper(&[(x - 0.12, -0.5), (x + 0.1, 0.0), (x + 0.2, 0.5)], 0.05, 0.05, TAPE)
                .flat();
        }
    }
    t.oval((-0.26, 0.24), 0.24, 0.11, light)
        .flat()
        .slab(&[(0.88, 0.1), (1.0, 0.5), (1.5, 0.62), (1.32, 0.2)], leaf);
    fx.tool(t);
}

/// The juice of a lemon burst on what lies under it: fingers of it out over the edge, as far as `r`, `u` out.
fn juice(fx: &mut Fx, at: P3, r: f64, u: f64, brown: bool, seed: u64) {
    let col = if brown { JUICE_LO } else { JUICE };
    let mut pts = Vec::new();
    for i in 0..9u64 {
        let a = (i as f64 + 0.4 * rnd2(seed, i)) * TAU / 9.0;
        // (it runs down: the lower fingers are the longer ones)
        let long = r * u * (0.85 + 0.2 * rnd(seed, 20 + i) - 0.3 * sin(a));
        pts.push(polar((0.0, 0.0), a - 0.2, 0.6 * r * u));
        for by in [-0.13, 0.0, 0.13] {
            pts.push(polar((0.0, 0.0), a + by, long + 0.08 * (1.0 - by.abs() * 7.0)));
        }
    }
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.slab(&pts, col)
        .oval((-0.3 * r, 0.24 * r), 0.2 * r, 0.09 * r, WHITE)
        .flat();
    fx.tool(t);
}

/// The juice of a lemon burst on the page: a round splash and the drops that flew on, `u` out.
fn splat(fx: &mut Fx, at: P3, r: f64, u: f64, seed: u64) {
    let mut t = Tool::new(Place::facing(at, 0.0));
    for i in 0..11u64 {
        let a = (i as f64 + 0.5 * rnd(seed, i)) * TAU / 11.0;
        let far = r * u * (0.85 + 0.35 * rnd(seed, 20 + i));
        t.taper(
            &[polar((0.0, 0.0), a, 0.5 * r * u), polar((0.0, 0.0), a, far)],
            0.24,
            0.13,
            JUICE,
        );
        t.dot(
            polar((0.0, 0.0), a, far + 0.4 * u),
            0.08 + 0.08 * rnd(seed, 40 + i),
            JUICE,
        );
    }
    t.slab(&blob((0.0, 0.0), 0.82 * r * u, 0.5, seed), JUICE);
    fx.tool(t);
}

/// A lemon burst on the head of the ball `k` in radius round `c`, which is rolled by `roll`: what is left of it sits there like
/// a cap, the juice runs out from under it, and three pips stick to the nose.
#[derive(Clone, Copy, Debug)]
struct Hat {
    c: P,
    h: f64,
    k: f64,
    roll: f64,
    brown: bool,
}

impl Hat {
    fn on(&self, x: f64, y: f64) -> P {
        let (sn, cs) = (sin(self.roll), cos(self.roll));
        (
            self.c.0 + self.k * (x * cs + y * sn),
            self.c.1 + self.k * (x * sn - y * cs),
        )
    }

    /// The cap and the juice, `age` seconds after: what goes under the eyes.
    fn draw(&self, fx: &mut Fx, age: f64, seed: u64) {
        if age < 0.0 {
            return;
        }
        let out = pop(seg(age, 0.0, 0.14));
        juice(fx, up(self.on(0.0, 0.78), self.h), 0.72 * self.k, out, self.brown, 5);
        lemon(
            fx,
            up(self.on(0.0, 1.0), self.h + 0.02),
            0.95 * self.k,
            self.roll - 0.1,
            self.brown,
            0.55,
        );
        let col = if self.brown { JUICE_LO } else { JUICE };
        fx.splash(up(self.on(0.0, 1.0), self.h + 0.4), None, age, 0.55, 12, 6.5, col, seed);
    }

    /// The pips: over the eyes.
    fn pips(&self, fx: &mut Fx, age: f64) {
        if age < 0.0 {
            return;
        }
        for (x, y, roll) in [(-0.36, -0.2, -0.9), (0.02, -0.02, 0.1), (0.38, -0.26, 0.8)] {
            let at = up(self.on(x, y), self.h + 0.1);
            let mut t = Tool::new(Place::facing(at, self.roll + roll).scaled(self.k, self.k));
            t.oval((0.0, 0.0), 0.1, 0.19, if self.brown { GLOSS } else { CREAM });
            fx.tool(t);
        }
    }
}

/// A lemon falling on to `to` between the beats `from` and `lands`, out of the top of the picture.
fn falls(fx: &mut Fx, s: &Strike, to: P, from: f64, lands: f64, brown: bool) {
    if !(from..lands).contains(&s.b) {
        return;
    }
    let u = s.on(from, lands);
    let u = u * u;
    let p = (to.0, to.1 - 6.0 * (1.0 - u));
    fx.streaks(up((p.0, p.1 - 1.0), MID + 0.5), PI / 2.0, 2.4, 0.8, WHITE, 0.8 * u);
    lemon(fx, up(p, MID + 2.0 * (1.0 - u)), 1.0, 3.0 * (1.0 - u), brown, 0.0);
}

/// The second time it is early: a lemon of tape falls on the double, and then a lemon falls on you.
fn spoiler(fx: &mut Fx, s: &Strike, you: &You) {
    const FIRST: f64 = -2.5;
    let d = s.dir();
    let home = (you.at.0 - (APART - 0.15) * d, you.at.1 + 0.1);
    let gone = you.gone();
    let comes = s.on(-4.0, -3.5);
    // you: pushed a little, bent over to see, and then one careful step away
    let bends = eio(s.on(-2.2, -1.9)) * (1.0 - eio(s.on(-1.2, -1.0)));
    let steps = s.on(-1.0, -0.65);
    let hides = eio(s.on(3.3, 3.6)) * (1.0 - s.on(4.05, 4.25));
    let mut m = Move {
        off: (
            d * (0.35 * fade(s.since(-3.5), 0.3) - 0.35 * bends + 0.8 * eio(steps)),
            -0.45 * bump(steps),
        ),
        lift: 0.7 * bump(steps),
        roll: d * (-12.0 * bends + 9.0 * bump(steps)),
        look: (-d, 0.0),
        ..Move::REST
    };
    if (-1.5..-1.0).contains(&s.b) {
        m.look = if s.b < -1.35 { (-d, 0.2) } else { (0.0, 1.0) };
    } else if (-1.0..0.0).contains(&s.b) {
        (m.look, m.wide) = ((-0.5 * d, 1.0), 1.12);
    } else if (0.0..1.0).contains(&s.b) {
        m.open = 0.05;
    } else if s.b >= 3.2 {
        (m.look, m.wide) = ((0.0, 0.9), 1.25);
    }
    let first = s.since(FIRST);
    let mut it = Move {
        look: (0.0, 0.0),
        roll: -5.0 * d,
        squash: -0.3 * fade(first, 0.3),
        ..Move::REST
    };
    if (FIRST..-2.0).contains(&s.b) {
        it.open = 0.05;
    } else if (-2.0..2.0).contains(&s.b) {
        // (it knows)
        (it.look, it.open) = ((d, 0.0), 0.6);
    } else if (2.0..3.0).contains(&s.b) {
        it.look = (d, 0.0);
    } else if s.b >= 3.0 {
        (it.look, it.roll) = ((0.2 * d, 1.0), 6.0 * d);
        it.off = (0.0, 0.08);
    }
    if gone && s.b > 0.6 {
        // that is how it goes: it nods
        let nod = bump(s.on(0.9, 1.3)) + bump(s.on(1.4, 1.8));
        it.off = (0.0, 0.22 * nod);
        (it.squash, it.look, it.open) = (-0.14 * nod, (0.6 * d, -0.6), 0.55);
    }
    let at = along(s.me, home, eo(comes));
    let body = Body {
        at,
        h: LOW,
        r: 1.0,
        shape: Shape::Ball,
        side: you.side,
        turned: 0.0,
        m: it,
    };
    let c = body.middle();
    its_mat(fx, s, home, pop(s.on(-3.6, -3.3)));
    leash(fx, s, (c.0 - 0.7 * d, c.1), 1.0 - comes);
    spool(fx, s, turning(s), 1.0);
    lash(fx, s, home);
    wound(fx, &body, false);
    let head = |c: P| (c.0, c.1 - 0.95);
    falls(fx, s, head(home), -3.1, FIRST, true);
    let hat = Hat {
        c,
        h: LOW + 0.1,
        k: 1.0,
        roll: it.roll.to_radians(),
        brown: true,
    };
    hat.draw(fx, first, s.seed + 3);
    if s.b > -3.9 {
        body.eyes(fx, TAPE_HI);
    }
    hat.pips(fx, first);
    // the real one
    you.acts(fx, m, s.b > -3.6 && s.b < 0.0);
    let aside = if you.ball.is_some() { 0.8 * d } else { 0.0 };
    let stood = (you.at.0 + aside, you.at.1);
    falls(fx, s, head(stood), -0.4, 0.0, false);
    if s.b >= 0.0 {
        fx.star(up(head(stood), MID), 1.7, s.col, s.now, s.seed);
        let age = s.now;
        if gone {
            // (through where you were, on to the bare mat)
            let u = if you.ball.is_some() { ei(s.on(0.0, 0.5)) } else { 1.0 };
            if u >= 1.0 {
                splat(fx, up(you.at, LOW), 1.25, pop(s.on(0.5, 0.75)), s.seed);
                fx.splash(up(you.at, MID), None, s.since(0.5), 0.6, 12, 7.0, JUICE, s.seed);
            }
            let p = along(head(stood), you.at, u);
            let h = if u < 1.0 { MID + 0.4 } else { LOW + 0.1 };
            lemon(fx, up(p, h), 1.05, -0.15, false, 0.55 * f64::from(u >= 1.0));
        } else {
            let j = you.jolted(m);
            let c = (you.at.0 + j.off.0, you.at.1 + j.off.1);
            let hat = Hat {
                c,
                h: MID + 0.2 + j.lift,
                k: j.size,
                roll: j.roll.to_radians(),
                brown: false,
            };
            hat.draw(fx, age, s.seed + 9);
            if hides > 0.0 {
                // and over its head goes the mat
                if let Some(ball) = you.ball.filter(|_| s.b < 4.15) {
                    fx.no_mat(ball);
                }
                let over = (lerp(you.at.0, c.0, hides), lerp(you.at.1, c.1 - 1.2, hides));
                mat(
                    fx,
                    up(over, MID + 0.6),
                    0.1 * d,
                    (1.0, lerp(1.0, 0.58, hides)),
                    you.glass,
                    CREAM_LO,
                );
            }
            you.eyes(fx, m);
            hat.pips(fx, age);
        }
    }
}

// ---- the third time: a copy of a copy of a copy

/// The potato's two eyes: at two heights, one twice as big as the other.
fn odd_eyes(fx: &mut Fx, b: &Body, look: P, open: f64, lid: Col) {
    let mut t = Tool::new(b.place(0.06));
    eye(&mut t, (-0.34, 0.34), 0.3, look, open, lid);
    eye(&mut t, (0.36, 0.12), 0.16, (look.0, look.1 - 0.4), open, lid);
    fx.tool(t);
}

/// The third time: out of the good double comes a crooked one, and out of that a potato; and it is the potato that hits.
fn copies(fx: &mut Fx, s: &Strike, you: &You) {
    let d = s.dir();
    let gone = you.gone();
    let on = |x: f64, y: f64| (you.at.0 + d * x, you.at.1 + y);
    let (good, bad) = (on(-6.1, 0.5), on(-4.6, -0.7));
    let waits = on(-2.85, 0.35);
    let hits = on(if you.domed() { -2.6 } else { -1.75 }, -0.35);
    let wind = ei(s.on(3.5, 4.05));
    let copy = |at: P, r: f64, shape: Shape, m: Move| Body {
        at: along(at, s.me, 0.8 * wind),
        h: if shape == Shape::Potato { MID } else { LOW },
        r: r * (1.0 - 0.85 * wind),
        shape,
        side: you.side,
        turned: 0.0,
        m,
    };
    // the good one, out of the reel
    let comes = eo(s.on(-4.0, -3.1));
    let glance = if s.b < -0.6 { (0.2 * d, 0.0) } else { (d, 0.0) };
    let first = copy(
        along(s.me, good, comes),
        0.85,
        Shape::Ball,
        Move {
            squash: -0.2 * fade(s.since(-2.0), 0.3),
            look: glance,
            ..Move::REST
        },
    );
    // the crooked one, out of it
    let two = pop(s.on(-2.0, -1.6));
    let second = copy(
        along(good, bad, eo(s.on(-2.0, -1.6))),
        1.0 * two,
        Shape::Egg,
        Move {
            roll: 22.0 * d,
            squash: -0.2 * fade(s.since(-1.0), 0.3),
            look: glance,
            ..Move::REST
        },
    );
    // the potato, out of that
    let three = pop(s.on(-1.0, -0.6));
    let leaps = s.on(-0.3, 0.0);
    let mut p = Move {
        look: (0.3 * d, 0.1),
        roll: 6.0 * sin(5.0 * s.t) * fade(s.since(-1.0), 1.0),
        ..Move::REST
    };
    let mut at = if s.b < -0.3 {
        along(bad, waits, eo(s.on(-1.0, -0.6)))
    } else {
        along(waits, hits, ei(leaps))
    };
    let mut turned = PI;
    if s.b >= 0.0 {
        p.squash = -0.2 * fade(s.now, 0.4);
        let sees = s.on(2.0, 2.2);
        p.look = if s.b < 2.0 { (0.5 * d, -0.4) } else { (d, 0.0) };
        p.size = 1.0 + 0.06 * ring(s.since(2.0), 3.0, 0.5);
        p.wide = 1.0 + 0.2 * sees;
        at = along(hits, on(-3.0, 0.15), eio(s.on(0.6, 0.95)));
        if gone {
            // it sits down on your mat, and puts its instrument straight
            at = along(hits, on(0.0, -0.3), eio(s.on(0.5, 0.95)));
            p.off.1 -= 1.2 * bump(s.on(0.5, 0.95));
            p.squash -= 0.2 * fade(s.since(0.95), 0.3);
            p.look = if s.b < 1.4 { (0.0, 0.0) } else { (0.0, -1.0) };
            turned = lerp(PI, 1.35, pop(s.on(1.4, 1.65)));
        } else {
            // cheek to cheek
            let snug = eio(s.on(2.9, 3.15));
            at = along(at, on(-2.5, 0.0), snug);
            p.roll = 12.0 * d * snug + 3.0 * snug * sin(TAU * 1.5 * (s.b - 3.0));
            p.open = 1.0 - 0.95 * snug;
        }
    }
    let mut third = copy(at, 1.75 * three, Shape::Potato, p);
    third.turned = turned;
    spool(fx, s, turning(s), 1.0);
    leash(fx, s, first.middle(), (1.0 - comes).max(wind));
    if s.b > -2.0 {
        ribbon(
            fx,
            LOW + 0.3,
            &slack(first.middle(), second.middle(), 0.2, 0.0),
            0.22,
            0.0,
        );
    }
    lash(fx, s, bad);
    if s.b > -1.0 {
        ribbon(
            fx,
            LOW + 0.3,
            &slack(second.middle(), third.middle(), 0.2, 1.0),
            0.22,
            0.0,
        );
    }
    // you: a ball till it hits, then a potato as well
    let snug = eio(s.on(2.9, 3.15));
    let mut m = Move {
        look: if s.b < -2.6 { (-d, 0.0) } else { (-d, 0.1) },
        wide: if s.b > -1.0 { 1.25 } else { 1.0 },
        ..Move::REST
    };
    let same = (0.62..3.6).contains(&s.b) && !you.domed();
    if same && !gone {
        m.size = 0.05;
    }
    you.acts(fx, m, s.b > -3.2 && !same);
    wound(fx, &first, s.b > -3.8);
    if s.b > -2.0 {
        wound(fx, &second, true);
    }
    if same && !gone && you.ball.is_some() {
        let k = 1.22 * lerp(0.8, 1.0, pop(s.on(0.62, 0.95)));
        let b = Body {
            at: you.at,
            h: MID,
            r: k,
            shape: Shape::Potato,
            side: you.side,
            turned: PI,
            m: Move {
                off: (0.12 * d * snug, 0.0),
                roll: 14.0 * d * snug - 10.0 * d,
                squash: -0.08 * snug,
                way: 0.0,
                ..Move::REST
            },
        };
        let mut t = Tool::new(b.place(0.0));
        blown(&mut t, Shape::Potato, you.glass, -9.0, 9.0, 0.0);
        fx.tool(t);
        b.face(fx);
        let look = if s.b < 1.5 {
            (0.0, -1.0)
        } else if s.b < 2.6 {
            (-d, 0.0)
        } else {
            (0.0, 0.0)
        };
        odd_eyes(fx, &b, look, 1.0, mix(you.glass, INK, 0.45));
    }
    if s.b >= 0.0 {
        fx.star(up(on(-0.6, -0.1), MID), 2.0, s.col, s.now, s.seed);
    }
    if s.b > -1.0 {
        wound(fx, &third, false);
        odd_eyes(fx, &third, p.look, p.open, TAPE_HI);
    }
}

// ---- PAUSE

/// How high over its mat it hangs, how far the two bars stand from its middle, how wide and how high they are.
const HANGS: f64 = 1.05;
const BESIDE: f64 = 2.05;
const BAR: P = (0.92, 4.4);
/// How big the pear is.
const PEAR: f64 = 1.34;

/// The side of a ball at `at` on a page `wide` across, by where it stands.
fn side_at(at: P, wide: f64) -> usize {
    usize::from(at.0 > 0.5 * wide)
}

/// The two bars, `out` from the middle of `place`; `lean` tips each away from the other (radians).
fn bars(fx: &mut Fx, place: Place, out: f64, lean: f64) {
    for side in [-1.0, 1.0] {
        let foot = (side * (out + 0.5 * BAR.0), -0.5 * BAR.1);
        let (c, s) = (cos(side * lean), sin(side * lean));
        // (they fall over the edge they stand on)
        let on = |x: f64, y: f64| {
            let (x, y) = (x - 0.5 * side * BAR.0, y);
            (foot.0 + x * c + y * s, foot.1 - x * s + y * c)
        };
        let (w, h) = (0.5 * BAR.0, BAR.1);
        let mut t = Tool::new(place);
        t.slab(&[on(-w, 0.0), on(w, 0.0), on(w, h), on(-w, h)], CREAM)
            .slab(&[on(0.4 * w, 0.0), on(w, 0.0), on(w, h), on(0.4 * w, h)], CREAM_LO)
            .flat()
            .slab(
                &[
                    on(-0.66 * w, 0.5),
                    on(-0.42 * w, 0.5),
                    on(-0.42 * w, h - 0.3),
                    on(-0.66 * w, h - 0.3),
                ],
                WHITE,
            )
            .flat();
        fx.tool(t);
    }
}

/// A torn white stripe across at the height `y` of its page, from `x0` to `x1`, thin at both ends: where the picture on a worn
/// tape stands still.
fn torn(t: &mut Tool, y: f64, (x0, x1): P, seed: u64) {
    let n = 9;
    let edge = |up: f64, k: u64| {
        (0..=n).map(move |i| {
            let u = f64::from(i) / f64::from(n);
            let thick = (0.06 + 0.11 * rnd(seed + k, i as u64)) * (5.0 * u.min(1.0 - u)).min(1.0);
            (lerp(x0, x1, u), y + up * thick)
        })
    };
    let mut pts: Vec<P> = edge(1.0, 0).collect();
    let mut low: Vec<P> = edge(-1.0, 40).collect();
    low.reverse();
    pts.extend(low);
    t.slab(&pts, WHITE).flat();
}

/// From where to where the two stripes go: neither right across.
const TORN: [P; 2] = [(-1.0, 0.72), (-0.62, 1.02)];

/// You, paused in mid-hop at your silliest: a pear between two bars, the picture torn in two places (`tears`: their heights).
struct Paused {
    at: P,
    side: usize,
    glass: Col,
    d: f64,
    /// How far it is tipped, radians.
    tilt: f64,
    tears: [f64; 2],
}

impl Paused {
    /// The page it is on: it tips over the foot of the bars.
    fn place(&self, h: f64) -> Place {
        let foot = (self.at.0, self.at.1 - HANGS + 0.5 * BAR.1);
        let mid = (
            foot.0 + 0.5 * BAR.1 * sin(self.tilt),
            foot.1 - 0.5 * BAR.1 * cos(self.tilt),
        );
        Place::facing(up(mid, h), self.tilt)
    }

    fn draw(&self, fx: &mut Fx) {
        let place = self.place(MID + 0.2);
        let mut tears = self.tears;
        tears.sort_by(f64::total_cmp);
        // three slices of one pear, each slipped its own way
        let slices = [
            (-9.0, tears[0], -0.2),
            (tears[0], tears[1], 0.06),
            (tears[1], 9.0, 0.24),
        ];
        let by = |y: f64| slices.iter().find(|s| y < s.1).map_or(0.0, |s| s.2) * self.d;
        let body = place.scaled(PEAR, PEAR);
        let mut t = Tool::new(body);
        for (y0, y1, _) in slices {
            blown(
                &mut t,
                Shape::Pear,
                self.glass,
                y0,
                y1,
                by(0.5 * (y0.max(-1.2) + y1.min(1.3))),
            );
        }
        // its tongue is out
        let x = by(0.42) + 0.12 * self.d;
        let y = 0.42;
        t.taper(
            &[(x, y), (x + 0.34 * self.d, y + 0.04), (x + 0.66 * self.d, y + 0.3)],
            0.13,
            0.18,
            hex(0xff6f9c),
        );
        t.taper(
            &[(x - 0.36 * self.d, y + 0.02), (x + 0.12 * self.d, y)],
            0.06,
            0.06,
            INK,
        )
        .flat();
        fx.tool(t);
        fx.instrument(self.side, up(body.point((by(-0.3), -0.27)), MID), 1.4, self.tilt);
        let mut t = Tool::new(body);
        // and its eyes go two ways
        eye(&mut t, (by(0.8) - 0.27, 0.84), 0.33, (0.7, 0.6), 1.0, INK);
        eye(&mut t, (by(0.8) + 0.32, 0.9), 0.24, (-0.8, -0.7), 1.0, INK);
        for (i, y) in tears.into_iter().enumerate() {
            if (-1.05..1.3).contains(&y) {
                torn(&mut t, y, TORN[i], 11 + i as u64);
            }
        }
        fx.tool(t);
        bars(fx, place, BESIDE - 0.5 * BAR.0, 0.0);
    }
}

/// Where the two tears are at the beat `b`: still at first, later they creep up through you, one after the other.
fn creep(b: f64) -> [f64; 2] {
    let on = 0.16 * (b - 4.0).max(0.0);
    [0.2, 0.56].map(|u| lerp(-1.15, 1.35, (u + on).fract()))
}

/// What the ball wears that it froze: itself, paused.
fn worn(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Frozen {
        return;
    }
    let d = if w.side == 0 { 1.0 } else { -1.0 };
    let nudged = (w.b - 3.0) * w.beat;
    let mut you = Paused {
        at: w.at,
        side: side_at(w.at, w.page.0),
        glass: mix(w.glass, WHITE, 0.8 * fade(w.age, 0.2)),
        d,
        tilt: 0.24 * d * (pop(seg(nudged, 0.0, 0.16)) + 0.25 * ring(nudged - 0.1, 5.0, 0.6)),
        tears: creep(w.b),
    };
    // A ball that a later turn's act moves is itself again for as long, on its mat between the bars: that act draws a face on it,
    // and says what becomes of it.
    let rest = (w.balls.iter().copied()).min_by(|p, q| dist(*p, w.at).total_cmp(&dist(*q, w.at)));
    if let Some(rest) = rest.filter(|&p| w.b > 4.0 && w.ended.is_none() && dist(p, w.at) > 0.5 * STIRS) {
        you.at = rest;
        bars(fx, you.place(MID + 0.2), BESIDE - 0.5 * BAR.0, 0.0);
        return;
    }
    let Some(ends) = w.ended else {
        fx.pose(
            w.ball,
            Pose {
                size: 0.05,
                ..Pose::REST
            },
        );
        you.draw(fx);
        return;
    };
    // it goes on where it stopped: the rest of the hop all at once, and as it hangs crooked, on to its nose
    let u = seg(ends, 0.0, 0.16);
    let up_again = eio(seg(ends, 0.55, 0.85));
    fx.pose(
        w.ball,
        Pose {
            off: (
                0.35 * d * bump(seg(ends, 0.0, 0.85)),
                -HANGS * (1.0 - u * u) - 0.8 * bump(seg(ends, 0.55, 0.85)),
            ),
            roll: d * (14.0 + 150.0 * u + 196.0 * up_again),
            squash: 0.2 * bump(u) - 0.3 * fade(ends - 0.16, 0.3),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    fx.dust((w.at.0, w.at.1 + 0.6), 1.8, seg(ends, 0.16, 0.6), w.seed);
    you.tilt *= 1.0 - u;
    let falls = seg(ends, 0.0, 0.5);
    if falls < 1.0 {
        let place = you.place(MID + 0.2);
        let k = 1.0 - ei(seg(ends, 0.3, 0.5));
        bars(
            fx,
            place.scaled(k, k),
            BESIDE - 0.5 * BAR.0 + 0.8 * eo(falls),
            1.5 * ei(falls / 0.7),
        );
    }
}

/// A loose end of tape that has a will: it goes like an inchworm, its tail at `tail` and its head at `head`, humped up in
/// between by `hump`, and looks to `look`.
fn worm(fx: &mut Fx, tail: P, head: P, hump: f64, look: P, t: f64) {
    let mid = along(tail, head, 0.45);
    let neck = (lerp(tail.0, head.0, 0.82), head.1.max(tail.1 - 0.2));
    let pts = smooth(&[tail, (mid.0, mid.1.max(tail.1 - 0.3) - hump), neck, head], 6);
    let pts: Vec<(P, f64)> = pts.into_iter().map(|p| (p, 0.24 * fx.solid)).collect();
    let gloss: Vec<(P, f64)> = pts.iter().map(|&((x, y), r)| ((x, y - 0.35 * r), 0.3 * r)).collect();
    fx.band(MID + 0.5, pts, TAPE_HI, 0.0, true, 1.0);
    fx.band(MID + 0.5, gloss, GLOSS, 0.0, false, 0.9);
    let mut e = Tool::new(Place::facing(
        up((head.0, head.1 - 0.1), MID + 0.55),
        0.04 * sin(9.0 * t),
    ));
    eye(&mut e, (-0.2, 0.1), 0.22, look, 1.0, TAPE);
    eye(&mut e, (0.22, 0.1), 0.22, look, 1.0, TAPE);
    fx.tool(e);
}

/// It plays, and you dance, higher every beat; and in the middle of the highest hop it presses pause.
fn pause(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let d = s.dir();
    let you = You::of(s);
    // its reel turns to the music, and it hops along; it does not stop: only you do
    let hop = bump(s.b.rem_euclid(1.0)) * (1.0 - s.on(3.5, 4.0));
    spool(fx, s, 1.6 * d * s.b, 0.8);
    fx.pose(
        s.who,
        Pose {
            off: (0.0, -0.35 * hop),
            squash: 0.12 * hop - 0.1 * fade(s.b.rem_euclid(1.0), 0.25),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    let frozen = s.given.iter().any(|g| g.what == Wear::Frozen);
    if s.b < 0.0 {
        // three hops; the last one stops at its top
        let (u, high) = if s.b < -2.0 {
            (s.on(-3.0, -2.1), 0.5)
        } else if s.b < -1.0 {
            (s.on(-2.0, -1.1), 0.9)
        } else {
            (0.5 * eo(s.on(-1.0, -0.2)), HANGS)
        };
        let side = if (-2.0..-1.0).contains(&s.b) { -1.0 } else { 1.0 };
        you.acts(
            fx,
            Move {
                off: (0.3 * d * side * bump(u) * f64::from(s.b < -1.0), -high * bump(u)),
                lift: 1.2 * high * bump(u),
                roll: 24.0 * d * side * bump(u) * f64::from(s.b < -1.0),
                squash: 0.22 * bump(u) - 0.16 * fade(s.b.rem_euclid(1.0) * s.beat, 0.12) * f64::from(s.b > -3.0),
                look: (0.3 * d * side, 0.8),
                wide: 1.0 + 0.15 * s.on(-1.0, -0.3),
                ..Move::REST
            },
            s.b > -3.6,
        );
    }
    // the bars come in from both sides
    let middle = Place::facing(up((you.at.0, you.at.1 - HANGS), MID + 0.2), 0.0);
    // (a burst needs more room)
    let near = BESIDE - 0.5 * BAR.0 + if you.gone() { 0.85 } else { 0.0 };
    if (-0.5..0.0).contains(&s.b) {
        let out = lerp(6.5, near, ei(s.on(-0.5, 0.0)));
        bars(fx, middle, out, 0.0);
        for side in [-1.0, 1.0] {
            let p = (you.at.0 + side * (out + 1.6), you.at.1 - HANGS);
            fx.streaks(up(p, MID), if side > 0.0 { PI } else { 0.0 }, 2.6, 3.0, WHITE, 0.9);
        }
    }
    if s.b >= 0.0 {
        for side in [-1.0, 1.0] {
            let p = (you.at.0 + side * (near - 0.1), you.at.1 - HANGS);
            fx.star(up(p, MID), 1.9, s.col, s.now, s.seed + 1);
        }
    }
    if s.b >= 0.0 && !frozen {
        if you.domed() {
            // nothing pauses under a dome: they clang against it and fall over
            bars(
                fx,
                middle,
                near + 0.75 + 0.2 * eo(s.on(0.0, 0.4)),
                1.5 * ei(s.on(0.4, 1.1)),
            );
            you.acts(
                fx,
                Move {
                    look: (0.0, 0.6),
                    ..Move::REST
                },
                s.b < 3.5,
            );
        } else if let Some(ball) = you.ball.filter(|_| !you.gone()) {
            // (while the picture stands still on the blow that bursts you, you hang there as ever)
            fx.pose(
                ball,
                Pose {
                    size: 0.05,
                    ..Pose::REST
                },
            );
            let hangs = Paused {
                at: you.at,
                side: you.side,
                glass: you.glass,
                d,
                tilt: 0.0,
                tears: creep(0.0),
            };
            hangs.draw(fx);
        } else {
            burst_paused(fx, s, &you, middle, near);
        }
    }
    if s.b < 0.6 || you.domed() {
        return;
    }
    // the loose end strolls up in three humps, looks, and pushes the bar
    let floor = you.at.1 + 1.15;
    let step = |b: f64| {
        let n = seg(b, 0.6, 2.1) * 3.0;
        (n.floor() + eio(seg(n.fract(), 0.3, 1.0))) / 3.0
    };
    let x = |b: f64| you.at.0 - d * lerp(8.0, near + 2.46, step(b));
    let walks = s.b < 2.1;
    let hump = if walks {
        0.25 + 0.95 * bump((3.0 * s.on(0.6, 2.1)).fract())
    } else {
        0.35
    };
    let (tail, mut head) = ((x(s.b) - 1.1 * d, floor), (x(s.b) + 0.75 * d, floor - 0.55));
    let mut look = (0.7 * d, 0.7);
    if frozen {
        let (rears, butts) = (
            eio(s.on(2.2, 2.7)),
            ei(s.on(2.8, 3.0)) * (1.0 - 0.7 * eio(s.on(3.1, 3.4))),
        );
        head = (head.0 - 0.35 * d * rears + 0.75 * d * butts, head.1 - 1.9 * rears);
    } else {
        // it takes one splinter out, looks at it, and puts it back
        let (takes, looks) = (eio(s.on(1.1, 1.5)), eio(s.on(1.5, 1.8)) * (1.0 - eio(s.on(2.5, 2.9))));
        let there = splinter_at(&you, LOOSE);
        let on = (there.0 - 0.75 * d, there.1 + 0.1);
        head = along(head, on, takes * (1.0 - eio(s.on(2.95, 3.3))));
        head.0 -= TAKEN * d * looks;
        look = if looks > 0.4 { (0.9 * d, -0.1) } else { (0.8 * d, 0.5) };
    }
    worm(fx, tail, head, hump, look, s.t);
}

/// Which of the ten splinters is taken out, and how far.
const TAKEN: f64 = 2.5;
const LOOSE: u32 = 7;

/// Where the splinter `i` of the paused burst hangs.
fn splinter_at(you: &You, i: u32) -> P {
    let a = -PI / 2.0 + TAU * f64::from(i) / 10.0 + 0.3;
    polar((you.at.0, you.at.1 - HANGS), a, if i % 2 == 0 { 1.75 } else { 1.4 })
}

/// You burst in the very moment: so it is the burst that is paused, ten splinters in a ring round nothing.
fn burst_paused(fx: &mut Fx, s: &Strike, you: &You, middle: Place, near: f64) {
    let d = s.dir();
    let glass = mix(you.glass, WHITE, 0.15);
    if you.ball.is_some() {
        let mut t = Tool::new(middle);
        t.slab(&jagged((0.0, 0.0), 0.92, 9, 0.5, 0.4, 0.2, s.seed), glass)
            .slab(&jagged((0.0, 0.0), 0.62, 9, 0.5, 0.4, 0.2, s.seed), WHITE)
            .flat();
        fx.tool(t);
        for i in 0..10 {
            let mut p = splinter_at(you, i);
            let mut turn = TAU * f64::from(i) / 10.0 + 0.3;
            if i == LOOSE {
                let out = eio(s.on(1.5, 1.8)) * (1.0 - eio(s.on(2.5, 2.9)));
                p = (p.0 - TAKEN * d * out, p.1);
                turn += 1.6 * out;
            }
            let mut t = Tool::new(Place::facing(up(p, MID + 0.3), turn));
            let k = if i % 2 == 0 { 1.0 } else { 0.7 };
            t.slab(&[(0.0, 0.74 * k), (0.36 * k, -0.4 * k), (-0.32 * k, -0.32 * k)], glass)
                .slab(&[(0.0, 0.42 * k), (0.04 * k, -0.24 * k), (-0.2 * k, -0.2 * k)], WHITE)
                .flat();
            fx.tool(t);
        }
    }
    bars(fx, middle, near, 0.0);
}

// ---- STUCK ON REPEAT

const WATER: Col = hex(0x2f8cff);
const WATER_HI: Col = hex(0xa6dcff);

/// A water balloon, its middle at `at`, `k` big, leaning by `roll`, drawn long (above 0) or wide by `long`.
fn balloon(fx: &mut Fx, at: P3, k: f64, roll: f64, long: f64, t: f64) {
    if k < 0.05 {
        return;
    }
    let mut b = Tool::new(Place::facing(at, roll).scaled(k * (1.0 - 0.7 * long), k * (1.0 + long)));
    let skin: Vec<P> = (0..36)
        .map(|i| f64::from(i) * TAU / 36.0)
        .map(|a| {
            // a drop: its upper end drawn in to the knot
            let u = seg(sin(a), 0.1, 1.0);
            polar((0.0, 0.0), a, 1.12 - 0.1 * bump(u) + 0.16 * u * u * u)
        })
        .collect();
    // the knot, its lip, the skin, and the water in it, that slops
    b.slab(&[(0.0, 1.1), (-0.32, 1.62), (0.0, 1.5), (0.32, 1.62)], WATER)
        .slab(&skin, WATER_HI);
    let level = |x: f64| 0.42 + 0.09 * sin(4.0 * x + 9.0 * t);
    let mut water = cut(
        &skin.iter().map(|p| (0.93 * p.0, 0.93 * p.1)).collect::<Vec<_>>(),
        -9.0,
        0.42,
    );
    for p in &mut water {
        if p.1 > 0.4 {
            p.1 = level(p.0);
        }
    }
    b.slab(&water, WATER)
        .flat()
        .oval((-0.42, 0.3), 0.2, 0.34, WHITE)
        .flat()
        .dot((-0.2, -0.32), 0.1, WHITE)
        .flat();
    fx.tool(b);
}

/// How the water stands so many beats after a burst: how far it is out (0 to 1), out in a flash, a moment there, and then
/// all the way back.
fn tide(b: f64) -> f64 {
    if b < 0.0 {
        0.0
    } else if b < REWIND {
        // (in the very frame of the blow it is out already)
        eo(seg(b, -0.05, 0.25))
    } else {
        1.0 - eio(seg(b, REWIND, RUNS_BACK))
    }
}

/// When the reels jerk back, in beats after a burst, and when the balloon is whole again.
const REWIND: f64 = 0.5;
const RUNS_BACK: f64 = 0.74;

/// The water of a burst at `c`, `u` out ([`tide`]): the same picture forward and backward.
fn water(fx: &mut Fx, c: P, u: f64, seed: u64) {
    if u < 0.02 {
        return;
    }
    fx.crown(up(c, LOW + 0.4), 2.9, 0.06 + 0.3 * u, mix(WATER, WATER_HI, 0.35), seed);
    fx.splash(
        up(c, MID + 0.6),
        None,
        0.03 + 0.24 * u,
        0.8,
        14,
        8.0,
        WATER_HI,
        seed + 1,
    );
}

/// A ball wet through, `k` in radius round `at` at the height `h`: the water runs down over it, `u` of it.
fn wet(fx: &mut Fx, at: P, h: f64, k: f64, u: f64) {
    if u < 0.05 {
        return;
    }
    let mut pts: Vec<P> = (0..=12)
        .map(|i| polar((0.0, 0.0), lerp(-0.25, PI + 0.25, f64::from(i) / 12.0), 1.02))
        .collect();
    // its lower edge: three runs, the middle one the longest
    for (x, y) in [
        (-0.8, -0.5),
        (-0.62, -0.05),
        (-0.36, 0.1),
        (-0.2, -0.62),
        (0.0, -0.78),
        (0.16, -0.55),
        (0.34, 0.06),
        (0.6, -0.1),
        (0.8, -0.55),
    ] {
        pts.push((x, lerp(0.6, y, u)));
    }
    let mut t = Tool::new(Place::facing(up(at, h), 0.0).scaled(k, k));
    t.slab(&pts, WATER).flat().glass(0.55);
    fx.tool(t);
    let mut t = Tool::new(Place::facing(up(at, h), 0.0).scaled(k, k));
    for (x, y) in [(-0.72, -0.62), (0.0, -0.92), (0.74, -0.66)] {
        t.dot((x, lerp(0.4, y, u)), 0.15, WATER_HI);
    }
    fx.tool(t);
}

/// The two open reels at the picture's foot and the tape between them, `turn`ed so far.
fn deck(fx: &mut Fx, c: P, turn: f64, k: f64) {
    let y = c.1 + 1.6 * (1.0 - k);
    let (l, r) = ((c.0 - 4.1, y), (c.0 + 4.1, y));
    let run = [
        (l.0 + 0.6, y - 1.5),
        (c.0 - 1.4, y - 0.55),
        (c.0 + 1.4, y - 0.55),
        (r.0 - 0.6, y - 1.5),
    ];
    ribbon(fx, LOW + 0.1, &smooth(&run, 8), 0.2, 1.6 * turn);
    reel(fx, up(l, LOW + 0.2), 1.9 * k, turn, 0.9, true);
    reel(fx, up(r, LOW + 0.2), 1.9 * k, turn, 0.45, true);
}

/// One of its three throws: when it lands, where, and on whom.
#[derive(Clone, Copy, Debug)]
struct Throw {
    b: f64,
    you: You,
}

impl Throw {
    /// The three of them. One that finds nobody goes where the last one went.
    fn all(s: &Strike) -> [Throw; 3] {
        let mut last = You::of(s);
        [0, 2, 6].map(|slot| {
            let blow = s.blows.iter().find(|b| b.kind == HitKind::Own && b.slot == slot);
            last = You::by(s, blow, last.at);
            Throw {
                b: 0.5 * slot as f64,
                you: last,
            }
        })
    }

    /// How far from its middle the balloon meets it: at its dome, if it has one.
    fn near(&self) -> f64 {
        if self.you.domed() { 2.3 } else { 1.35 }
    }

    /// Whether the ball is gone by the end of this throw.
    fn pops(&self) -> bool {
        self.you.pops()
    }
}

/// The balloon: where it is at the beat `b`, how it leans and how it is drawn, and where it bursts.
struct Flight {
    at: P,
    roll: f64,
    long: f64,
    size: f64,
}

/// Where each of the throws bursts: at your nose, from under your mat, at your nose.
fn bursts(d: f64, all: &[Throw; 3]) -> [P; 3] {
    let [a, b, c] = all;
    [
        (a.you.at.0 - 0.94 * a.near() * d, a.you.at.1 - 0.34 * a.near()),
        (b.you.at.0 - 0.3 * b.near() * d, b.you.at.1 + 0.95 * b.near()),
        (c.you.at.0 - (c.near() + STOPS) * d, c.you.at.1 - 0.1),
    ]
}

/// How far off your nose it stops the third time: a finger, and as far as you lean in.
const STOPS: f64 = 1.62;

fn flight(s: &Strike, all: &[Throw; 3]) -> Flight {
    let d = s.dir();
    let [t0, t1, t2] = all;
    let burst = bursts(d, all);
    let before = |t: &Throw| (t.you.at.0 - 3.9 * d, t.you.at.1 - 0.7);
    let wobble = 0.1 * sin(TAU * 1.0 * s.b);
    let mut f = Flight {
        at: s.me,
        roll: 0.08 * sin(PI * s.b),
        long: wobble,
        size: 1.0,
    };
    let whole = |b: f64| pop(seg(b, 0.6, 0.85));
    if s.b < -0.6 {
        // up it wobbles, a hop a beat
        let n = 3.0 * s.on(-3.0, -0.6);
        let u = ((n.min(2.99)).floor() + eio(n.min(2.99).fract())) / 3.0;
        let start = (s.me.0, s.me.1 - 1.4);
        f.at = along(start, before(t0), u);
        f.at.1 -= 0.9 * bump(n.fract());
        f.size = pop(s.on(-3.7, -3.0));
        f.long = 0.16 * sin(TAU * n) + wobble;
    } else if s.b < 0.0 {
        let back = bump(s.on(-0.6, -0.2));
        let u = ei(s.on(-0.35, 0.0));
        let p = along(before(t0), burst[0], u);
        f.at = (p.0 - 0.5 * d * back, p.1);
        f.long = -0.12 * back - 0.16 * u;
    } else if t1.you.ball.is_none() || s.b >= 1.0 - 1e-9 && t1.pops() {
        // nobody there any more: whole again it sits down on the mat; and gets up once more if there is somebody else
        let (on, from) = if t1.you.ball.is_none() {
            (t0, burst[0])
        } else {
            (t1, burst[1])
        };
        f.size = whole(s.b - on.b);
        let lands = on.b + 1.1;
        let away = eio(s.on(on.b + 0.72, lands));
        f.at = along(from, (on.you.at.0, on.you.at.1 - 0.35), away);
        f.at.1 -= 1.3 * bump(away);
        f.long = -0.12 * away + 0.16 * ring(s.since(lands), 2.5, 1.2);
        f.roll = 0.16 * ring(s.since(lands), 1.6, 1.4);
        if t2.you.ball.is_some() {
            let u = s.on(2.55, 3.0);
            f.at = along(f.at, burst[2], ei(u));
            f.at.1 -= 1.0 * bump(u);
        }
    } else if s.b < 1.0 - 1e-9 {
        // whole again, and round under the mat
        let u = s.on(0.74, 1.0);
        let dips = curve(burst[0], (t1.you.at.0 - 3.0 * d, t1.you.at.1 + 3.4), burst[1], 14);
        (f.at, f.size) = (geom_path(&dips, u * u * (1.6 - 0.6 * u)), whole(s.b));
        f.long = 0.2 * bump(u);
    } else {
        // back it goes, in it rushes, and stops a finger before your nose
        f.size = whole(s.b - 1.0);
        let out = curve(burst[1], (t2.you.at.0 - 3.2 * d, t2.you.at.1 + 2.6), before(t2), 12);
        f.at = geom_path(&out, eio(s.on(1.75, 2.0)));
        let u = s.on(2.0, 2.16);
        f.at = along(f.at, burst[2], eo(u));
        f.long = 0.2 * bump(u) - 0.24 * ring(s.since(2.16), 4.0, 0.4);
        if s.b > 2.45 {
            (f.roll, f.long) = (0.0, 0.0);
        }
    }
    if s.b >= 3.0 - 1e-9 && t2.you.ball.is_some() {
        f.size = 0.0;
        if t2.pops() {
            // (the water runs back all the same, and it sits down)
            f.size = whole(s.b - 3.0);
            f.at = along(burst[2], (t2.you.at.0, t2.you.at.1 - 0.35), eio(s.on(3.7, 3.95)));
        }
    }
    f
}

/// The point `u` along the line `pts`.
fn geom_path(pts: &[P], u: f64) -> P {
    along_path(pts, u).0
}

/// The same water balloon three times, for the tape is wound back each time.
fn on_repeat(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    fx.no_ring();
    let d = s.dir();
    let all = Throw::all(s);
    let [t0, _, t2] = &all;
    let burst = bursts(d, &all);
    let runs_back = |t: &Throw| t.b < 2.0 || t.pops();
    let tide_of = |t: &Throw| {
        if t.b > 0.0 && t.you.ball.is_none() {
            return 0.0;
        }
        // (the first one lives through the standstill)
        let b = if t.b > 0.0 {
            s.b - t.b
        } else {
            s.b.max((s.now / s.beat).min(0.3))
        };
        if b >= -1e-9 && !runs_back(t) {
            eo(seg(b, -0.05, 0.25)) * (1.0 - eio(s.on(3.85, 4.4)))
        } else {
            tide(b.max(0.0) - f64::from(b < -1e-9))
        }
    };
    // the deck: forward at an even pace, and with a jerk back
    let jerks: f64 = [0.0, 1.0]
        .iter()
        .chain(if t2.pops() { [3.0].iter() } else { [].iter() })
        .map(|b| eio(s.on(b + REWIND, b + RUNS_BACK)))
        .sum();
    let foot = (
        lerp(t0.you.at.0, t2.you.at.0, eio(s.on(1.8, 2.4))),
        lerp(t0.you.at.1, t2.you.at.1, eio(s.on(1.8, 2.4))) + 4.9,
    );
    deck(
        fx,
        foot,
        d * (1.1 * s.b - 4.5 * jerks),
        eo(s.on(-3.6, -3.0)) * (1.0 - ei(s.on(3.9, 4.4))),
    );
    // it lifts the balloon out over its own head
    let lifts = bump(s.on(-3.8, -2.8));
    fx.pose(
        s.who,
        Pose {
            squash: 0.16 * lifts,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    for (i, t) in all.iter().enumerate() {
        water(
            fx,
            along(burst[i], t.you.at, 0.55),
            tide_of(t),
            s.seed + 60 + 7 * i as u64,
        );
        let age = if i == 0 { s.now } else { s.since(t.b) };
        if t.you.ball.is_some() || i == 0 {
            fx.star(up(burst[i], MID), 1.3, WATER, age, s.seed + i as u64);
        }
    }
    // you, each time a little wiser
    let f = flight(s, &all);
    let phase = if s.b < 0.78 {
        0
    } else if s.b < 1.78 {
        1
    } else {
        2
    };
    for (i, t) in all.iter().enumerate() {
        // (somebody else's turn: this one only drips)
        let same = |a: &Throw, b: &Throw| a.you.ball == b.you.ball;
        if i != phase && (i > phase || all[i + 1..=phase].iter().any(|o| same(o, t))) {
            continue;
        }
        let me = &t.you;
        let u = tide_of(t);
        let mut m = Move {
            look: {
                let a = angle(me.at, f.at);
                (0.9 * cos(a), -0.9 * sin(a))
            },
            ..Move::REST
        };
        let hides = eio(s.on(0.78, 0.92)) * (1.0 - eio(s.on(1.6, 1.8)));
        let mut one_eye = None;
        if i == 0 {
            m.wide = 1.0 + 0.25 * s.on(-0.6, -0.3);
        } else if i == 1 {
            m.off = (0.45 * d * hides, 0.2 * hides);
            m.lift = 1.6 * bump(s.on(1.0, 1.35)) * f64::from(!me.domed());
            m.squash = -0.14 * hides * f64::from(s.b < 1.0);
            m.look.1 = if s.b < 0.95 { 0.2 } else { m.look.1 };
        } else if !me.gone() && me.ball.is_some() {
            // eyes shut, nose out; one eye opens; and then it has to know
            let (leans, opens) = (eio(s.on(1.85, 2.0)), eo(s.on(2.5, 2.6)));
            let pokes = ei(s.on(2.86, 3.0)) * (1.0 - eio(s.on(3.0, 3.3)));
            m.off = (-d * (0.45 * leans * (1.0 - s.on(3.0, 3.3)) + 0.32 * pokes), 0.0);
            m.roll = -d * (10.0 * leans + 10.0 * pokes) * (1.0 - s.on(3.0, 3.3));
            one_eye = (s.b < 3.0).then_some(opens);
            m.open = 0.05;
        }
        if u > 0.25 && s.b > t.b {
            m.open = 0.05;
        }
        let eyes = i == phase && s.b > -3.4;
        me.acts(fx, m, eyes && one_eye.is_none());
        if me.gone() || me.ball.is_none() {
            continue;
        }
        let j = me.jolted(m);
        let c = (me.at.0 + j.off.0, me.at.1 + j.off.1);
        if let Some(opens) = one_eye.filter(|_| eyes) {
            let roll = j.roll.to_radians();
            let mut e = Tool::new(Place::facing(up(brow(c, j.size, roll), MID + 0.3), roll));
            let lid = mix(me.glass, INK, 0.45);
            let far = if d > 0.0 { [0.05, opens] } else { [opens, 0.05] };
            eye(
                &mut e,
                (-0.36, 0.12),
                0.3,
                (-d, 0.0),
                far[1 - usize::from(d > 0.0)].max(0.05),
                lid,
            );
            eye(
                &mut e,
                (0.36, 0.12),
                0.3,
                (-d, 0.0),
                far[usize::from(d > 0.0)].max(0.05),
                lid,
            );
            fx.tool(e);
        }
        if !me.domed() {
            wet(fx, c, MID + 0.4 + j.lift, j.size, u);
        }
        if i == 1 && hides > 0.0 {
            // the mat for a shield; and the water comes from below
            if let Some(ball) = me.ball {
                fx.no_mat(ball);
            }
            let p = (me.at.0 - 1.25 * d * hides, me.at.1 - 0.1 * hides);
            mat(
                fx,
                up(p, MID + 0.7),
                0.12 * d * hides,
                (1.0 - 0.42 * hides, 1.0),
                me.glass,
                CREAM_LO,
            );
        }
    }
    balloon(fx, up(f.at, MID + 1.0), 1.05 * f.size, f.roll, f.long, s.t);
}

// ---- HOT CROSS BUNS

const TRAY: Col = hex(0x24202c);
const CRUST: Col = hex(0xb85c1e);
const TOP: Col = hex(0xeb9f3e);
const SHINE: Col = hex(0xffdc9a);
const DOUGH: Col = hex(0xf8e6c0);
const CRUMB: Col = hex(0xfff0c8);

/// How big a bun is before it has risen and after, and how big the ball in it is.
const RISES: (f64, f64) = (1.55, 2.05);
const IN_BUN: f64 = 0.72;

/// One bun: where it is, when its cross lands (beats), and the ball in it.
#[derive(Clone, Copy, Debug)]
struct Bun {
    at: P,
    cross: f64,
    you: You,
}

/// A bun for every enemy that stands, in the order their crosses land.
fn buns(s: &Strike) -> Vec<Bun> {
    let own = |ball: usize| s.blows.iter().find(|b| b.kind == HitKind::Own && b.ball == ball);
    let mut all: Vec<Bun> = (s.foes.iter())
        .map(|f| {
            let blow = own(f.ball).copied();
            Bun {
                at: f.at,
                cross: blow.map_or(0.0, |b| 0.5 * b.slot as f64),
                you: You {
                    ball: Some(f.ball),
                    ..You::by(s, blow.as_ref(), f.at)
                },
            }
        })
        .collect();
    all.sort_by(|a, b| a.cross.total_cmp(&b.cross));
    all
}

/// The tray: its corners, and the side it is nearest to from a place on it: which way out that is, and how far.
#[derive(Clone, Copy, Debug)]
struct Tray {
    lo: P,
    hi: P,
}

impl Tray {
    /// Round all of them, and never a small one.
    fn under(all: &[Bun], d: f64) -> Tray {
        let mut t = Tray {
            lo: (f64::MAX, f64::MAX),
            hi: (f64::MIN, f64::MIN),
        };
        for b in all {
            t.lo = (t.lo.0.min(b.at.0 - 2.7), t.lo.1.min(b.at.1 - 2.6));
            t.hi = (t.hi.0.max(b.at.0 + 2.7), t.hi.1.max(b.at.1 + 2.6));
        }
        // (it grows away from the shooter, and up: who comes from behind it is close to the bun)
        let more = (9.6 - (t.hi.0 - t.lo.0)).max(0.0);
        let (back, front) = if d > 0.0 { (0.35, 0.65) } else { (0.65, 0.35) };
        (t.lo.0, t.hi.0) = (t.lo.0 - back * more, t.hi.0 + front * more);
        let more = (7.6 - (t.hi.1 - t.lo.1)).max(0.0);
        (t.lo.1, t.hi.1) = (t.lo.1 - 0.95 * more, t.hi.1 + 0.05 * more);
        t
    }

    /// The nearest edge from `p`: where, and the way out over it. Not that of the far side, and the upper one only where the
    /// others are far (up there the score hangs over the page).
    fn edge(&self, p: P, d: f64) -> (P, f64) {
        let side = if d > 0.0 { (self.lo.0, p.1) } else { (self.hi.0, p.1) };
        [
            (side, if d > 0.0 { PI } else { 0.0 }, 0.5),
            ((p.0, self.lo.1), -PI / 2.0, 3.0),
            ((p.0, self.hi.1), PI / 2.0, 0.0),
        ]
        .into_iter()
        .min_by(|a, b| (dist(p, a.0) + a.2).total_cmp(&(dist(p, b.0) + b.2)))
        .map_or((p, 0.0), |e| (e.0, e.1))
    }

    /// Half as wide and half as high as it is.
    fn half(&self) -> P {
        (0.5 * (self.hi.0 - self.lo.0), 0.5 * (self.hi.1 - self.lo.1))
    }

    /// Its outline round its own middle, `k` further in, the corners `r` round.
    fn round(&self, k: f64, r: f64) -> Vec<P> {
        let half = self.half();
        [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .iter()
            .enumerate()
            .flat_map(|(i, &(x, y)): (usize, &P)| {
                let c = (x * (half.0 - k - r), y * (half.1 - k - r));
                (0..=5).map(move |j| polar(c, (i as f64 + f64::from(j) / 5.0) * PI / 2.0, r))
            })
            .collect()
    }

    fn draw(&self, fx: &mut Fx, by: f64) {
        let mid = (0.5 * (self.lo.0 + self.hi.0) + by, 0.5 * (self.lo.1 + self.hi.1));
        let half = self.half();
        let round = |k: f64, r: f64| self.round(k, r);
        let mut t = Tool::new(Place::facing(up(mid, 0.3), 0.0));
        // a handle at each end, the rim, the black sheet, a dull gleam across it
        t.rod((-half.0 - 0.25, 1.1), (-half.0 - 0.25, -1.1), 0.24, STEEL)
            .rod((half.0 + 0.25, 1.1), (half.0 + 0.25, -1.1), 0.24, STEEL)
            .slab(&round(0.0, 1.1), STEEL)
            .slab(&round(0.24, 0.9), STEEL_LO)
            .flat()
            .slab(&round(0.4, 0.8), TRAY)
            .flat();
        for x in [-0.3, 0.05] {
            let (a, b) = (x * half.0, (x + 0.16) * half.0);
            t.slab(
                &[
                    (a, 0.45 - half.1),
                    (b, 0.45 - half.1),
                    (b + 0.5 * half.0, half.1 - 0.45),
                    (a + 0.5 * half.0, half.1 - 0.45),
                ],
                hex(0x37313f),
            )
            .flat();
        }
        fx.tool(t);
    }
}

/// How a bun is at a moment.
struct Baked {
    r: f64,
    /// From raw (0) to golden (1).
    done: f64,
    squash: f64,
    /// The hole its ball has left.
    hole: bool,
    /// The way a bite is out of it.
    bite: Option<f64>,
}

/// How far from a bun's middle one gets at the angle `a` (its page's, a bun is 1 in radius) before the bite `way` out, whose
/// teeth went `deep`: three bows, side by side.
fn to_bite(a: f64, way: Option<f64>, deep: f64) -> f64 {
    let Some(way) = way else { return 9.0 };
    let mut far: f64 = 9.0;
    for x in [-0.4, 0.0, 0.4] {
        let c = off((0.0, 0.0), way, 1.02 - 0.5 * x * x, x);
        let r = 0.3 + deep;
        // where the ray at `a` goes into this tooth's round
        let (on, by) = (c.0 * cos(a) + c.1 * sin(a), c.1 * cos(a) - c.0 * sin(a));
        if on > 0.0 && by.abs() < r {
            far = far.min(on - (r * r - by * by).sqrt());
        }
    }
    far
}

/// The outline of a layer of a bun: `reach` says how far out it goes at every angle, the bite `way` how far it still does.
fn layer(reach: impl Fn(f64) -> f64, way: Option<f64>, deep: f64) -> Vec<P> {
    (0..96)
        .map(|i| f64::from(i) * TAU / 96.0)
        .map(|a| polar((0.0, 0.0), a, reach(a).min(to_bite(a, way, deep))))
        .collect()
}

fn bun(fx: &mut Fx, at: P, b: &Baked, seed: u64) {
    if b.r < 0.05 {
        return;
    }
    let place = Place::facing(up(at, LOW), 0.0).scaled(b.r * (1.0 - 0.7 * b.squash), b.r * (1.0 + b.squash));
    let raw = |col: Col| mix(DOUGH, col, b.done);
    let mut t = Tool::new(place);
    // raw it is a lump, baked it is round
    let lump = |a: f64| 1.0 + (1.0 - b.done) * 0.07 * (cos(3.0 * a + rnd(seed, 1) * 6.0) + cos(5.0 * a + 1.0));
    t.slab(&layer(lump, b.bite, 0.0), mix(hex(0xd9bd8c), CRUST, b.done));
    if b.bite.is_some() {
        t.slab(&layer(|_| 0.96, b.bite, 0.0), CRUMB)
            .flat()
            .slab(&layer(|_| 0.96, b.bite, 0.1), CRUST)
            .flat();
    }
    t.slab(&layer(|_| 0.86, b.bite, 0.1), raw(mix(CRUST, TOP, 0.5)))
        .flat()
        .slab(&layer(|a| 0.72 + 0.06 * cos(a - 2.0), b.bite, 0.1), raw(TOP))
        .flat();
    if b.done > 0.5 {
        // the glaze: a broad light at its shoulder, a small hard one
        let arc: Vec<P> = (0..=8)
            .map(|i| polar((0.0, 0.0), lerp(2.0, 3.0, f64::from(i) / 8.0), 0.74))
            .collect();
        t.taper(&arc, 0.17, 0.08, SHINE)
            .flat()
            .oval(polar((0.0, 0.0), 1.7, 0.76), 0.07, 0.06, WHITE)
            .flat();
    }
    for i in 0..4u64 {
        let a = 0.8 + i as f64 * PI / 2.0 + 0.4 * rnd2(seed, i);
        if to_bite(a, b.bite, 0.1) > 0.7 {
            t.oval(polar((0.0, 0.0), a, 0.6), 0.085, 0.07, hex(0x4a1f14)).flat();
        }
    }
    if b.hole {
        t.oval((0.0, 0.0), 0.42, 0.42, hex(0x7a3412))
            .flat()
            .oval((0.0, -0.04), 0.37, 0.36, TRAY)
            .flat();
    }
    fx.tool(t);
}

/// The icing cross of a bun `r` big at `at`, `drop` over it (1 high up, 0 on it), fallen in by `sinks`, bitten off with it.
fn icing(fx: &mut Fx, at: P, r: f64, drop: f64, sinks: f64, bite: Option<f64>) {
    let k = 1.0 - 0.75 * sinks;
    let h = LOW + 0.2 + 6.0 * drop;
    let place = Place::facing(up((at.0, at.1 - 3.5 * drop), h), 0.5 * drop + 0.9 * sinks).scaled(r * k, r * k);
    let mut t = Tool::new(place);
    // two bars squeezed out of a bag: their ends round, their edges not quite straight
    let arm = |turn: f64| -> Vec<P> {
        layer(
            |a| {
                let (c, s) = (cos(a - turn).abs(), sin(a - turn).abs());
                let wide = 0.165 + 0.02 * sin(7.0 * a);
                (0.95 - 0.5 * s * s).min(wide / s.max(0.01)) * if c < 0.02 { 0.99 } else { 1.0 }
            },
            bite,
            0.0,
        )
    };
    t.slab(&arm(0.06), CREAM).slab(&arm(PI / 2.0 + 0.04), CREAM);
    t.rod((-0.8, 0.02), (-0.5, 0.05), 0.035, WHITE)
        .flat()
        .rod((-0.04, 0.8), (-0.05, 0.5), 0.035, WHITE)
        .flat();
    fx.tool(t);
}

/// The tune everybody had to learn: on its three notes you become three hot cross buns. And somebody cannot wait.
fn hot_cross_buns(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let d = s.dir();
    let all = buns(s);
    spool(fx, s, turning(s), 1.0);
    let note = [-4.0, -3.0, -2.0, -1.0]
        .iter()
        .map(|&b| fade(s.since(b), 0.3))
        .fold(0.0, f64::max);
    fx.pose(
        s.who,
        Pose {
            off: (0.0, -0.3 * note),
            squash: 0.16 * note,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    if all.is_empty() {
        return;
    }
    let tray = Tray::under(&all, d);
    // the fattest is the one that is looked at last; the way to the edge is where the bite comes from
    let last = s.blows.last().map(|b| b.ball);
    let fat = all.iter().position(|b| b.you.ball == last).unwrap_or(all.len() - 1);
    let (edge, way) = tray.edge(all[fat].at, d);
    // who did it, from behind the tray
    let peeps = pop(s.on(2.85, 3.05)) * (1.0 - eio(s.on(3.75, 3.95)));
    if peeps > 0.0 {
        let chews = sin(TAU * 4.0 * (s.b - 3.0));
        let body = Body {
            at: polar(edge, way, lerp(-1.6, 1.15, peeps)),
            h: 0.25,
            r: 1.45,
            shape: Shape::Ball,
            side: all[fat].you.side,
            turned: 0.0,
            m: Move {
                squash: 0.12 * chews,
                roll: 6.0 * chews,
                look: (0.0, 0.0),
                open: if s.b > 3.45 { 1.0 } else { 0.5 },
                ..Move::REST
            },
        };
        wound(fx, &body, true);
        let c = body.middle();
        let mut t = Tool::new(Place::facing(up(c, 0.26), 0.0));
        for i in 0..6u64 {
            // (round its mouth, under its eyes)
            let p = (
                -0.95 + 0.38 * i as f64 + 0.1 * rnd2(s.seed, 500 + i),
                -0.62 + 0.24 * rnd2(s.seed, 520 + i),
            );
            t.dot(
                p,
                0.13 + 0.08 * rnd(s.seed, 540 + i),
                if i % 2 == 0 { TOP } else { CRUMB },
            );
        }
        fx.tool(t);
        fx.chips(up(c, 0.8), None, s.since(3.0), 0.45, 5, 5.0, TOP, s.seed + 8);
    }
    let comes = eo(s.on(-4.0, -3.6));
    tray.draw(fx, 14.0 * d * (1.0 - comes));
    let glow = s.on(-2.2, -1.6) * (1.0 - s.on(-0.6, 0.0));
    for (i, b) in all.iter().enumerate() {
        let seed = s.seed + 17 * i as u64;
        let you = &b.you;
        let since = s.b - b.cross;
        // (seconds since it burst)
        let burst = you.burst();
        let gone = burst.is_some();
        // dough, dropped round it on the third beat
        let lands = -3.0 + 0.12 * i as f64;
        let dropped = s.on(lands - 0.25, lands);
        let swells = pop(s.on(-1.0, -0.55));
        let proud = bump(s.on(1.9, 2.5));
        let r = lerp(RISES.0, RISES.1, swells) + 0.08 * proud + if i == fat { 0.12 * swells } else { 0.0 };
        let done = eio(s.on(-2.0, -0.8));
        if glow > 0.0 {
            fx.lit(up(b.at, 1.2), hex(0xff9a3a), 0.9 * glow, 5.0);
        }
        let baked = Baked {
            r,
            done,
            squash: -0.16 * fade(s.since(lands), 0.35) - 0.12 * fade(s.since(b.cross), 0.3) + 0.05 * proud,
            hole: gone,
            // (the way out over the page, as its own page has it)
            bite: (i == fat && s.b >= 2.5).then_some(-way),
        };
        if dropped > 0.0 && dropped < 1.0 {
            // (it falls in from above as a ring, so that who is in it is always seen)
            let mut t = Tool::new(Place::facing(up((b.at.0, b.at.1 - 4.0 * (1.0 - dropped)), 3.0), 0.0));
            t.slab(&blob((0.0, 0.0), 1.2, 0.8, seed), DOUGH);
            fx.tool(t);
        }
        if you.blow.is_some() {
            let age = if b.cross > 0.0 { s.since(b.cross) } else { s.now };
            fx.star(up(b.at, 0.5), 3.5, s.col, age, seed);
        }
        if s.b >= lands {
            bun(fx, b.at, &baked, seed);
            fx.dust(b.at, 2.0, seg(s.since(lands), 0.0, 0.26), seed);
        }
        if s.b >= lands && !gone {
            let m = Move {
                size: lerp(1.0, IN_BUN, s.on(lands, lands + 0.15)),
                off: (0.0, -0.05),
                look: if s.b < -1.0 {
                    (0.6 * sin(3.0 * s.b), 0.3)
                } else if s.b < b.cross {
                    (0.0, 1.0)
                } else if s.b >= 2.5 && i == fat {
                    (cos(way), -sin(way))
                } else if s.b >= 2.5 {
                    let a = angle(b.at, all[fat].at);
                    (cos(a), -sin(a))
                } else {
                    (0.0, 0.0)
                },
                wide: if s.b >= 2.5 { 1.45 } else { 1.2 },
                open: if (b.cross..b.cross + 0.4).contains(&s.b) || (1.95..2.45).contains(&s.b) {
                    0.05
                } else {
                    1.0
                },
                ..Move::REST
            };
            if you.blow.is_some() {
                you.acts(fx, m, true);
            } else if let Some(ball) = you.ball {
                fx.pose(
                    ball,
                    Pose {
                        size: m.size,
                        off: m.off,
                        ..Pose::REST
                    },
                );
            }
        }
        if since >= -0.3 && you.blow.is_some() {
            let drop = 1.0 - ei(seg(since, -0.3, 0.0));
            let sinks = burst.map_or(0.0, |age| ei(seg(age / s.beat, 1.4, 1.65)));
            icing(fx, b.at, r, drop, sinks, baked.bite);
            fx.splash(up(b.at, MID + 0.5), None, s.since(b.cross), 0.55, 11, 7.0, CREAM, seed);
        }
        if baked.bite.is_some() {
            fx.chips(
                up(polar(b.at, way, r), MID),
                Some(way),
                s.since(2.5),
                0.5,
                8,
                7.0,
                TOP,
                seed,
            );
        }
    }
}

// ---- what stays

/// What stays of PAUSE: the two bars, pressed into the paper where they slammed in.
fn dented(fx: &mut Fx, s: &Strike) {
    if s.age < 0.0 {
        return;
    }
    let you = You::of(s);
    let out = if s.given.iter().any(|g| g.what == Wear::Frozen) || you.domed() {
        BESIDE
    } else {
        BESIDE + 0.85
    };
    for side in [-1.0, 1.0] {
        let c = (you.at.0 + side * out, you.at.1 - HANGS);
        let bar = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(x, y)| (c.0 + x * BAR.0, c.1 + y * BAR.1));
        fx.paper().poly(&bar, CREAM, 0.4);
        fx.press(&bar, 0.9);
    }
}

/// What stays of STUCK ON REPEAT: the water of the last throw, which nobody winds back, and the rags of the balloon.
fn puddle(fx: &mut Fx, s: &Strike) {
    let all = Throw::all(s);
    let last = &all[2];
    let from = if last.pops() { 4.1 } else { 3.3 };
    let k = eo(s.on(from, from + 1.0));
    if k <= 0.0 {
        return;
    }
    let c = along(bursts(s.dir(), &all)[2], last.you.at, 0.4);
    fx.soak(
        (c.0, c.1 + 0.8),
        2.3 * k,
        mix(WATER, WATER_HI, 0.5),
        0.8 * k,
        s.seed + 90,
    );
    let mut pen = fx.paper();
    for (i, (x, y)) in [(-1.5, 1.9), (0.5, 2.5), (1.9, 1.2)].into_iter().enumerate() {
        let rag = jagged(
            (c.0 + x, c.1 + y),
            0.36,
            4,
            0.55,
            0.9 * i as f64,
            0.5,
            s.seed + i as u64,
        );
        for w in [0.1, 0.0] {
            let mid = (c.0 + x, c.1 + y);
            let pts: Vec<P> = rag.iter().map(|&p| along(mid, p, 1.0 + w / 0.3)).collect();
            pen.poly(&pts, if w > 0.0 { INK } else { WATER }, k);
        }
    }
}

/// What stays of HOT CROSS BUNS: the tray's sooty edge, a round greasy spot for every bun, and crumbs where the bite was.
fn baked_here(fx: &mut Fx, s: &Strike) {
    let all = buns(s);
    let k = eo(s.on(3.9, 4.6));
    if k <= 0.0 || all.is_empty() {
        return;
    }
    let tray = Tray::under(&all, s.dir());
    let mid = (0.5 * (tray.lo.0 + tray.hi.0), 0.5 * (tray.lo.1 + tray.hi.1));
    let mut edge: Vec<P> = tray
        .round(0.15, 1.0)
        .iter()
        .map(|p| (mid.0 + p.0, mid.1 + p.1))
        .collect();
    edge.push(edge[0]);
    let mut pen = fx.paper();
    for (a, b) in edge.iter().zip(&edge[1..]) {
        pen.line(*a, *b, 0.22, hex(0x3a2018), 0.45 * k);
    }
    for (i, b) in all.iter().enumerate() {
        fx.soak(b.at, 1.9 * k, TOP, 0.55 * k, s.seed + 40 + i as u64);
        let mut pen = fx.paper();
        for j in 0..5u64 {
            let p = polar(
                b.at,
                TAU * rnd(s.seed, 700 + 9 * i as u64 + j),
                1.7 + 0.8 * rnd(s.seed, 740 + 9 * i as u64 + j),
            );
            pen.disc(p, 0.11 + 0.03 * j as f64, GROOVE, 0.9 * k);
        }
    }
}

/// What a ball keeps of it: a curl of brown tape that stuck to it, the knot of the balloon, a dab of icing with a crumb.
fn souvenirs(fx: &mut Fx, w: &Kept) {
    if w.gone.is_some() || w.size < 0.2 {
        return;
    }
    let r = w.size * grow(MID + w.lift);
    // a place on its rim, so far round from its top
    let on = |a: f64| polar(w.at, w.roll - PI / 2.0 + a, 0.97 * r);
    let h = MID + 0.5 + w.lift;
    for &(level, age) in &w.had {
        let k = r * pop(seg(age / w.beat, 4.1, 4.5));
        if k < 0.05 {
            continue;
        }
        let bounce = 0.14 * ring(age - 4.2 * w.beat, 4.0, 0.4);
        match level {
            None => curl(fx, up(on(-0.65), h), 0.42 * k, w.roll - 1.9 + bounce, false, 0.1 * k),
            Some(Level::Lv3) => {
                let mut t = Tool::new(Place::facing(up(on(0.6), h), w.roll + 0.6 + bounce).scaled(k, k));
                t.slab(&[(0.0, 0.0), (-0.24, 0.42), (0.0, 0.32), (0.24, 0.42)], WATER)
                    .slab(
                        &[
                            (-0.42, -0.16),
                            (-0.12, 0.12),
                            (0.12, 0.12),
                            (0.4, -0.1),
                            (0.14, -0.05),
                            (0.0, -0.28),
                            (-0.16, -0.04),
                        ],
                        WATER,
                    );
                fx.tool(t);
            }
            Some(Level::Low) => {
                let mut t = Tool::new(Place::facing(up(on(0.0), h), w.roll + bounce).scaled(k, k));
                t.slab(&blob((0.0, 0.0), 0.34, 0.5, 5), CREAM)
                    .dot((0.2, 0.12), 0.1 * k, TOP);
                fx.tool(t);
            }
            _ => {}
        }
    }
}
