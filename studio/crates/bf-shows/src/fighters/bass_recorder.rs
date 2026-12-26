//! BASS RECORDER's show ([`Show`]): its four attacks as Bar Fight's page draws them. A recorder records: it is the hub of an
//! open reel of brown tape, and what it does it does twice.
//!
//! - Ordinary, Playback (boomerang, plain hit): out on its ribbon comes the enemy's own double, a reel of tape as big as he is,
//!   with his instrument and his eyes. It does all he does, half a beat late, the hop on to him too; or it shows him beforehand
//!   what is coming, a traffic cone; or it is played too fast, half as big and four times as quick, and winds him up.
//! - LV2, PAUSE (freeze): he dances, and at the top of his highest hop two white bars clap him between them: the pause sign,
//!   and he squeezed up out of it like toothpaste, his tongue out, all through his lost turn; then all of it goes on at once.
//! - LV3, STUCK ON REPEAT (three shots): a water balloon bursts on him, the tape is wound back, the splash runs home into the
//!   balloon and he is dry, and again; the third time it stops before his nose, and he has to know.
//! - LOW, HOT CROSS BUNS (every ball): a black tray, and on the tune's three notes a white cross on every one of them, baked
//!   to round shiny buns; and somebody made of brown tape could not wait.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2,
    seg, sin, smooth,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, Kept, LOW, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, Wants, Wear,
    Worn, blob, grow, hex, jagged, jolt, mix, up,
};

use super::parts::{CREAM, CREAM_LO, Eyes, STEEL, STEEL_LO};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(playback)
        .hit(OWN)
        .cold()
        .keeps(souvenirs)
        .camera(Wants::Foes(3.0), -2.75, -0.5),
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

/// The tape, its lit side, the line between two windings and the cool light that glides over it; the wood of a reel's hub.
const TAPE: Col = hex(0x3a2720);
const TAPE_HI: Col = hex(0x6a4c3e);
const GROOVE: Col = hex(0x1a100f);
const GLOSS: Col = hex(0xa9c0d8);
/// That light where it only grazes the tape.
const DIM: Col = hex(0x6d7788);
const WOOD: Col = hex(0xc98a4b);
/// The card of the double's mat: your cream one on a brown photograph.
const SEPIA: Col = hex(0xd8ae7a);
/// The window of a double, with your instrument in it.
const WINDOW: Col = hex(0xf2dcb0);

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
    /// How much further up on it the eyes sit than they do (balls).
    high: f64,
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
        high: 0.0,
    };

    fn eyes(&self, lid: Col) -> Eyes {
        Eyes {
            look: self.look,
            open: self.open,
            wide: self.wide,
            lid,
        }
    }

    /// Where the eyes sit on a ball `r` in radius round `at` that does this: over its instrument, which stays to be seen.
    fn brow(&self, at: P, r: f64) -> P {
        let (roll, on) = (self.roll.to_radians(), (0.24 + self.high) * r);
        (at.0 + on * sin(roll), at.1 - on * cos(roll))
    }
}

/// A double that acts: `at` is where it stands, `m` what it does there.
#[derive(Clone, Copy, Debug)]
struct Body {
    at: P,
    h: f64,
    r: f64,
    /// Whose instrument is on it.
    side: usize,
    m: Move,
}

impl Body {
    fn middle(&self) -> P {
        (self.at.0 + self.m.off.0, self.at.1 + self.m.off.1)
    }

    /// Its page: rolled, then squashed along the angle `m.way` of the screen, as a ball of glass is.
    fn place(&self, h: f64) -> Place {
        let m = &self.m;
        let at = up(self.middle(), self.h + m.lift + h);
        let mut place = Place::facing(at, m.roll.to_radians());
        let (c, s) = (cos(m.way), sin(m.way));
        let (on, across) = (
            (1.0 + m.squash).clamp(0.5, 1.6),
            (1.0 - 0.55 * m.squash).clamp(0.6, 1.4),
        );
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
        let low = (at.0 - 0.16 * k * sin(roll), at.1 + 0.16 * k * cos(roll));
        // (its shadow falls as far as it is high: it lies on the body, whatever that does)
        fx.instrument(self.side, up(low, h.min(MID)), 1.1 * k * grow(h), roll);
    }

    fn eyes(&self, fx: &mut Fx, lid: Col) {
        let m = &self.m;
        let k = self.r * m.size;
        m.eyes(lid).draw(
            fx,
            up(m.brow(self.middle(), k), self.h + m.lift + 0.06),
            k,
            m.roll.to_radians(),
        );
    }
}

/// A double: a full reel of tape in the shape of a ball. A cream rim, two windings in it, over which the cool light goes in three
/// beams, and a wide pale window with your instrument in it.
fn wound(fx: &mut Fx, b: &Body, eyes: bool) {
    if b.r * b.m.size < 0.08 {
        return;
    }
    full(fx, b, true);
    b.face(fx);
    if eyes {
        b.eyes(fx, TAPE_HI);
    }
}

/// The reel alone: with that `window`, or full of tape down to its small hub, for a face with nothing on it.
fn full(fx: &mut Fx, b: &Body, window: bool) {
    let mut t = Tool::new(b.place(0.0));
    let o = (0.0, 0.0);
    t.oval(o, 1.05, 1.05, CREAM).oval(o, 0.89, 0.89, GROOVE).flat();
    let (windings, hub, pale) = if window {
        ([(0.88, 0.8), (0.76, 0.68)], 0.64, WINDOW)
    } else {
        ([(0.86, 0.66), (0.6, 0.42)], 0.34, CREAM_LO)
    };
    for (r1, r0) in windings {
        t.oval(o, r1, r1, TAPE_HI).flat();
        // (the light keeps its place, however the reel is turned)
        for mid in [1.57, 3.8, 5.62] {
            let mid = mid + b.m.roll.to_radians();
            let arc = |r: f64, a: f64, b: f64| (0..=5).map(move |j| polar(o, mid + lerp(a, b, f64::from(j) / 5.0), r));
            let beam: Vec<P> = arc(r1 - 0.03, -0.3, 0.3).chain(arc(r0 + 0.02, 0.3, -0.3)).collect();
            t.slab(&beam, GLOSS).flat();
        }
        t.oval(o, r0, r0, GROOVE).flat();
    }
    t.oval(o, hub, hub, pale).flat();
    fx.tool(t);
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

/// A mat like the balls', `turn`ed a little, `high` of its height as it unrolls: the double's own, its card a brown photograph.
fn mat(fx: &mut Fx, at: P3, turn: f64, high: f64) {
    let mut t = Tool::new(Place::facing(at, turn).scaled(1.0, high));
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
    t.slab(&square(1.38, 0.3), TAPE_HI);
    t.slab(&square(1.12, 0.16), SEPIA).flat();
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
            let at = up(m.brow(at, pose.size), MID + 0.3 + pose.lift);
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

/// How many balls of room are missing over you (at most `most`) for what needs you to stand `at` far down on the page: the score
/// hangs over its upper edge.
fn room_above(you: &You, at: f64, most: f64) -> f64 {
    (at - you.at.1).clamp(0.0, most)
}

/// How far from you the double stands.
const APART: f64 = 3.0;

/// Playback: the double, late, or early, or much too fast.
fn playback(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    fx.no_ring();
    let you = You::of(s);
    match s.nth % 3 {
        0 => echo(fx, s, &you),
        1 => spoiler(fx, s, &you),
        _ => fast_forward(fx, s, &you),
    }
}

/// The ribbon from the reel to the back of what hangs on it, `c`; `tight` 1 as it pulls.
fn leash(fx: &mut Fx, s: &Strike, c: P, tight: f64) {
    let pts = slack(s.me, c, 0.4 * (1.0 - tight), 2.0 * s.t);
    ribbon(fx, LOW + 0.3, &pts, 0.21, 3.0 * s.t);
}

/// What the tape does to whom it meets on its way back: a thin loop of it runs out low over the page from the back of what
/// hangs on it, `c`, and touches him.
fn lash(fx: &mut Fx, s: &Strike, c: P) {
    for b in s.blows.iter().filter(|b| b.kind == HitKind::Glance) {
        let at = 0.5 * b.slot as f64;
        let u = ei(s.on(at - 0.3, at)) * (1.0 - eo(s.on(at + 0.05, at + 0.3)));
        let tip = polar(b.at, angle(c, b.at), -1.0);
        if u > 0.05 {
            ribbon(fx, LOW - 0.3, &slack(c, along(c, tip, u), 0.25, 0.0), 0.09, 0.0);
        }
        let seed = s.seed + 7 + b.i as u64;
        fx.star(up(tip, LOW), 0.95, s.col, s.since_eighth(b.slot), seed);
    }
}

/// The double's own mat, `laid` flat under it at `at`.
fn its_mat(fx: &mut Fx, s: &Strike, at: P, laid: f64) {
    if laid > 0.05 {
        mat(fx, up(at, LOW), -0.09 * s.dir(), laid);
    }
}

/// What you do, by the beat, with the other one on the side `to` (1 to the right): you give a start; you duck, flat as a
/// pancake, and hop out of that; and after the blow you throw yourself on your head, stand up as tall as a pillar, and squint
/// at him, nose to nose. By `low` it all goes less high.
fn dance(b: f64, to: f64, low: f64) -> Move {
    let starts = bump(seg(b, -2.5, -2.15));
    let flat = pop(seg(b, -1.5, -1.3)) * (1.0 - seg(b, -0.55, -0.42));
    let hop = bump(seg(b, -0.5, -0.06));
    let over = seg(b, 1.0, 1.32);
    let tall = pop(seg(b, 2.06, 2.26)) * (1.0 - eio(seg(b, 2.94, 3.08)));
    let squint = eo(seg(b, 3.0, 3.2));
    let roll = 180.0 * (eio(over) + eio(seg(b, 2.0, 2.14)));
    let upside = cos(roll.to_radians());
    Move {
        off: (
            0.78 * to * squint,
            -0.45 * starts + 0.5 * flat - 1.2 * hop - (2.6 - low) * bump(over) - (1.02 - 0.7 * low) * tall,
        ),
        lift: 0.5 * starts + 1.6 * hop + 2.0 * bump(over),
        roll: roll + 9.0 * to * squint,
        squash: 0.16 * (starts + hop) - 0.45 * flat + 0.62 * tall - 0.3 * fade(b - 1.32, 0.35) * f64::from(b > 1.32),
        size: 1.0 + 0.2 * flat + 0.27 * tall + 0.14 * squint,
        look: (0.95 * to * upside, 0.0),
        open: 1.0 - 0.62 * squint,
        wide: 1.0 + 0.15 * starts + 0.12 * tall,
        high: 0.62 * tall * upside.max(0.0) - 0.05 * flat,
        ..Move::REST
    }
}

/// The first time it does all you do, half a beat late: also the hop, and that is on to you.
fn echo(fx: &mut Fx, s: &Strike, you: &You) {
    let d = s.dir();
    let home = (you.at.0 - APART * d, you.at.1 + 0.1);
    let gone = you.gone();
    // your part
    let low = room_above(you, 5.6, 1.0);
    let mut m = dance(s.b, -d, low);
    if (0.0..1.0).contains(&s.b) {
        (m.look, m.wide) = ((-0.75 * d, if s.b < 0.75 { 1.0 } else { 0.0 }), 1.2);
    } else if s.b > 3.75 {
        // (nobody there any more: where is it?)
        (m.open, m.wide) = (1.0, 1.2);
    }
    you.acts(fx, m, s.b > -3.2);
    // its part
    let comes = s.on(-4.0, -3.1);
    let mut it = dance(s.b - 0.5, d, low);
    let on_you = (d * (APART - 0.95), if you.domed() { -2.4 } else { -1.8 });
    let (go, back) = (s.on(-0.42, 0.0), s.on(0.5, 0.95));
    if (-0.42..1.0).contains(&s.b) || gone && s.b > 0.0 {
        let p = if s.b < 0.0 {
            along((0.0, 0.0), on_you, go)
        } else {
            along(on_you, (0.0, 0.0), eio(back))
        };
        it = Move {
            off: (p.0, p.1 - 1.5 * bump(go) - 0.7 * bump(back)),
            lift: 1.8 * bump(go) + 1.0 * bump(back),
            squash: 0.2 * bump(go) - 0.3 * fade(s.now, 0.3) * f64::from(s.b >= 0.0),
            look: (0.5 * d, -1.0),
            ..Move::REST
        };
    }
    let yank = if gone { 0.0 } else { s.on(3.62, 4.1) };
    let mut at = home;
    if comes < 1.0 {
        at = along(s.me, home, eo(comes));
        it.lift = 1.5 * bump(comes);
    }
    if yank > 0.0 {
        // (it squints all the way)
        at = along(home, s.me, 0.8 * ei(yank));
        (it.squash, it.way) = (0.5 * bump(yank), angle(home, s.me));
        it.size *= 1.0 - ei(s.on(3.85, 4.12));
    }
    if gone && s.b >= 1.0 {
        // (it looks at the empty mat; and at you, who are looking on)
        it.look = if s.b < 1.25 { (d, -0.1) } else { (0.0, 0.0) };
        it.wide = 1.0 + 0.3 * s.on(1.2, 1.35);
        it.size = 1.0 + 0.2 * s.on(1.3, 1.5);
    }
    let body = Body {
        at,
        // (over you while it is on you, else on its mat as you are on yours)
        h: if (-0.42..1.0).contains(&s.b) { MID } else { LOW },
        r: 1.0,
        side: you.side,
        m: it,
    };
    let c = body.middle();
    let bursts = gone && s.b >= 1.5;
    its_mat(fx, s, home, pop(s.on(-3.2, -2.9)) * (1.0 - ei(s.on(3.7, 4.0))));
    if !bursts {
        leash(fx, s, (c.0 - 0.7 * d, c.1), yank.max(1.0 - comes));
    }
    spool(fx, s, turning(s), 1.0);
    lash(fx, s, home);
    fx.star(up(along(c, you.at, 0.5), LOW), 2.5, s.col, s.now, s.seed);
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
    fx.star(up(at, MID), 2.6, GLOSS, age, s.seed + 31);
    fx.shock(at, 3.4, seg(age, 0.0, 0.5), GLOSS);
    let u = seg(age, 0.0, 0.8);
    for i in 0..9u64 {
        let way = (i as f64 + 0.6 * rnd(s.seed, 300 + i)) * TAU / 9.0;
        let far = (1.4 + 1.8 * rnd(s.seed, 320 + i)) * eo(u);
        let p = polar(at, way, far);
        curl(fx, up(p, LOW + 3.4 * bump(u)), 0.7, way + 5.0 * u, i % 2 == 0, 0.17);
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

/// A traffic cone, wound of tape (`brown`) or real, the middle of its foot at `at`, `k` big: a square foot, a tall body that
/// tapers to a blunt tip, two pale bands round it.
fn cone(fx: &mut Fx, at: P3, k: f64, roll: f64, brown: bool) {
    let (col, dark, pale) = if brown {
        (TAPE_HI, TAPE, CREAM)
    } else {
        (hex(0xff6d14), hex(0xc8430a), WHITE)
    };
    // half its width at the height y
    let half = |y: f64| lerp(0.86, 0.2, y / 2.3);
    // a piece of the body between two heights, round in front, from `u0` to `u1` across it
    let round = |y0: f64, y1: f64, u0: f64, u1: f64| -> Vec<P> {
        let edge = |y: f64| {
            (0..=8).map(move |i| {
                let u = lerp(u0, u1, f64::from(i) / 8.0);
                (half(y) * u, y - 0.26 * half(y) * (1.0 - u * u))
            })
        };
        let mut pts: Vec<P> = edge(y0).collect();
        let mut top: Vec<P> = edge(y1).collect();
        top.reverse();
        pts.append(&mut top);
        pts
    };
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.slab(&[(-1.3, -0.2), (1.3, -0.2), (1.12, 0.24), (-1.12, 0.24)], col)
        .slab(&[(-1.3, -0.2), (1.3, -0.2), (1.3, -0.4), (-1.3, -0.4)], dark)
        .flat()
        .oval((0.0, 2.3), 0.2, 0.12, dark)
        .slab(&round(0.14, 2.3, -1.0, 1.0), col);
    for (y0, y1) in [(0.62, 1.06), (1.44, 1.8)] {
        t.slab(&round(y0, y1, -1.0, 1.0), pale).flat();
    }
    // the side away from the lamp, and the light down the other
    t.slab(&round(0.14, 2.3, 0.62, 1.0), dark).flat();
    if brown {
        t.slab(&round(0.2, 2.2, -0.62, -0.34), GLOSS).flat();
    }
    fx.tool(t);
}

/// How far over a ball's middle the foot of a cone sits that came down over it: on its brow.
const DOWN_TO: f64 = 0.9;

/// A cone falling between the beats `from` and `lands`, out of the top of the picture, its foot on to `foot`.
fn falls(fx: &mut Fx, s: &Strike, foot: P3, (from, lands): P, k: f64, brown: bool) {
    if !(from..lands).contains(&s.b) {
        return;
    }
    let u = s.on(from, lands);
    let p = (foot.0, foot.1 - 7.0 * (1.0 - u * u));
    // (the lines behind it are gone as it lands)
    fx.streaks(
        up((p.0, p.1 - 2.3 * k), foot.2),
        PI / 2.0,
        2.6,
        0.9 * k,
        WHITE,
        0.8 * u * seg(1.0 - u, 0.05, 0.3),
    );
    let u = u * u;
    cone(fx, up(p, foot.2 + 2.0 * (1.0 - u)), k, 0.3 * (1.0 - u), brown);
}

/// The second time it is early. It pushes in beside you on your own mat, and a cone of tape drops over it; and however far you
/// step aside, a cone drops over you. It stands on your far side and you step toward the shooter: over there, on the far side,
/// stands what the blow takes.
fn spoiler(fx: &mut Fx, s: &Strike, you: &You) {
    const PUSHES: f64 = -2.5;
    const FIRST: f64 = -1.5;
    const SECOND: f64 = 2.0;
    const THIRD: f64 = 3.0;
    let d = s.dir();
    // (high up on the page both stand a little lower, or the tips of their cones are under the score)
    let low = room_above(you, 6.0, 0.95) * eo(s.on(-3.0, PUSHES));
    let on = |x: f64, y: f64| (you.at.0 + d * x, you.at.1 + low + y);
    let (gone, domed) = (you.gone(), you.domed());
    let back = 1.0 - eio(s.on(4.0, 4.4));
    // you: pushed along; and then one careful step away
    let steps = s.on(-1.0, -0.6);
    let stood = if domed { 0.0 } else { -2.25 };
    let x = 1.05 * eo(s.on(PUSHES, PUSHES + 0.25)) + 1.2 * eio(steps);
    let mut m = Move {
        off: (
            -d * x * f64::from(!domed) * back,
            (low * (1.0 + eio(steps)) * f64::from(!domed)) * back - 0.6 * bump(steps),
        ),
        lift: 0.9 * bump(steps),
        roll: -d * (16.0 * ring(s.since(PUSHES), 2.0, 0.6) + 10.0 * bump(steps)),
        squash: 0.14 * bump(steps),
        ..Move::REST
    };
    (m.look, m.open, m.wide) = match s.b {
        b if b < PUSHES - 0.35 => ((-d, 0.0), 1.0, 1.0),
        b if b < PUSHES => ((0.0, 1.0), 1.0, 1.1),
        b if b < -2.05 => ((d, 0.0), 1.0, 1.15),
        b if b < FIRST + 0.1 => ((0.0, 0.0), 1.0, 1.0),
        b if b < -1.2 => ((d, 0.5), 1.0, 1.15),
        b if b < -1.0 => ((0.2 * d, 1.0), 1.0, 1.15),
        b if b < -0.55 => ((-d, -0.5), 1.0, 1.0),
        b if b < 0.0 => ((0.0, 0.0), 0.7, 1.0),
        b if b < 0.5 => ((0.0, 1.0), 1.0, 1.25),
        b if b < 0.62 => ((0.0, 0.0), 0.05, 1.0),
        b if b < 0.9 => ((0.0, 0.0), 1.0, 1.0),
        b if b < 2.0 => ((d, 0.0), 1.0, 1.0),
        b if b < 2.15 => ((0.0, 0.0), 0.05, 1.0),
        b if b < 2.5 => ((0.0, 0.0), 1.0, 1.0),
        b if b < 3.0 => ((0.0, 1.0), 1.0, 1.15),
        b if b < 3.2 => ((0.0, 0.0), 0.05, 1.0),
        _ => ((0.0, 0.0), 0.55, 1.0),
    };
    // (each more cone presses you a little)
    for (at, how) in [(SECOND, 0.24), (THIRD, 0.14)] {
        if s.b >= at {
            m.squash = -how * fade(s.since(at), 0.3);
        }
    }
    // the double: in beside you, over your head; and then one step the other way, for it knows
    let away = if gone { 0.0 } else { s.on(1.3, 1.65) };
    let place = if domed { 2.75 } else { 1.15 };
    let waits = on(-3.6 * d, 0.2);
    let hops = s.on(-2.85, PUSHES);
    let at = along(along(s.me, waits, eo(s.on(-4.0, -3.1))), on(place, 0.05), hops);
    let mut it = Move {
        off: (1.7 * d * eio(away), -0.6 * bump(away) - 2.3 * bump(hops)),
        lift: 0.9 * bump(away) + 1.8 * bump(hops),
        squash: 0.14 * bump(away) - 0.3 * fade(s.since(FIRST), 0.3) - 0.2 * fade(s.since(PUSHES), 0.25),
        roll: 10.0 * d * bump(away),
        ..Move::REST
    };
    (it.look, it.open, it.wide) = match s.b {
        b if b < PUSHES => ((d, 0.0), 1.0, 1.0),
        b if b < -2.1 => ((-d, 0.0), 1.0, 1.0),
        b if b < FIRST => ((0.0, 0.0), 1.0, 1.0),
        // (it knows)
        b if b < -0.1 => ((0.0, 0.0), 0.55, 1.0),
        b if b < 1.1 => ((-d, 0.0), 1.0, 1.0),
        b if b < 1.3 => ((-0.2 * d, 1.0), 1.0, 1.15),
        b if b < 1.7 => ((d, -0.3), 1.0, 1.0),
        b if b < 3.2 => ((-d, 0.4), 1.0, 1.0),
        _ => ((-d, 0.5), 0.55, 1.0),
    };
    if gone && s.b > 0.5 {
        (it.look, it.open, it.wide) = match s.b {
            b if b < 1.1 => ((-d, 0.0), 1.0, 1.0),
            b if b < 1.5 => ((0.0, 0.0), 0.55, 1.0),
            _ => ((-d, -0.4), 1.0, 1.25),
        };
    }
    let body = Body {
        at,
        h: LOW,
        r: 1.0,
        side: you.side,
        m: it,
    };
    let c = body.middle();
    leash(fx, s, (c.0 - 0.7 * d, c.1), 1.0 - s.on(-4.0, -3.1));
    spool(fx, s, turning(s), 1.0);
    lash(fx, s, (c.0 - 0.7 * d, c.1));
    wound(fx, &body, false);
    let brow = |c: P, k: f64| (c.0, c.1 - DOWN_TO * k);
    // (a cone that has come down gives a little)
    let over = |fx: &mut Fx, c: P, h: f64, m: &Move, since: f64, brown: bool| {
        let roll = m.roll.to_radians();
        let far = DOWN_TO * (1.0 + 0.6 * m.squash);
        let foot = (c.0 + far * sin(roll), c.1 - far * cos(roll));
        cone(fx, up(foot, h + m.lift), 1.0, roll + 0.1 * ring(since, 3.0, 0.5), brown);
    };
    falls(
        fx,
        s,
        up(brow(on(place, 0.05), 1.0), LOW + 0.2),
        (-2.0, FIRST),
        1.0,
        true,
    );
    if s.b >= FIRST {
        over(fx, c, LOW + 0.05, &it, s.since(FIRST), true);
    }
    if s.b > -3.9 {
        body.eyes(fx, TAPE_HI);
    }
    // the real one
    you.acts(fx, m, s.b > -3.6 && s.b < 0.0);
    let to = brow(on(stood, low), if domed { 2.2 } else { 1.0 });
    falls(fx, s, up(to, MID + 0.2), (-0.45, 0.0), 1.0, false);
    if s.b < 0.0 {
        return;
    }
    fx.star(up(on(stood, low - 0.8), LOW), 2.4, s.col, s.now, s.seed);
    if gone {
        // (through where you were, on to the bare mat; and somebody is in it)
        let u = ei(s.on(0.0, 0.5));
        let lifts = pop(s.on(1.5, 1.66)) * (1.0 - ei(s.on(1.92, 2.06)));
        let stands = on(-1.3, 0.95);
        let p = along(if you.ball.is_some() { to } else { on(-1.3, -2.0) }, stands, u);
        fx.dust(stands, 1.9, seg(s.since(0.5), 0.0, 0.4), s.seed);
        fx.dust(stands, 1.5, seg(s.since(2.06), 0.0, 0.3), s.seed + 1);
        if lifts > 0.05 {
            let mut t = Tool::new(Place::facing(up(stands, LOW + 0.05), 0.0));
            t.bar(-0.92, -0.36, 0.92, 0.55, INK).flat();
            for side in [-0.34, 0.34] {
                eye(
                    &mut t,
                    (side, 0.02),
                    0.27,
                    (if s.b < 1.8 { 0.8 * d } else { 0.0 }, 0.1),
                    1.0,
                    INK,
                );
            }
            fx.tool(t);
        }
        cone(
            fx,
            up((p.0, p.1 - 0.62 * lifts), if u < 1.0 { MID + 0.4 } else { LOW + 0.1 }),
            1.0,
            0.08 * ring(s.since(0.5), 3.0, 0.5) + 0.1 * d * lifts,
            false,
        );
        return;
    }
    let j = you.jolted(m);
    let c = (you.at.0 + j.off.0, you.at.1 + j.off.1);
    let hat = Move {
        roll: j.roll,
        lift: j.lift,
        squash: j.squash,
        ..m
    };
    if domed {
        cone(fx, up(to, MID + 0.6), 1.0, 0.12 * ring(s.now, 3.0, 0.8), false);
    } else {
        over(fx, c, MID + 0.2, &hat, s.now, false);
    }
    // and one more, a smaller one, over the tip of that; and over the tip of that one more, a tiny one: a tower
    let mut foot = (
        c.0,
        if domed {
            to.1
        } else {
            c.1 - DOWN_TO * (1.0 + 0.6 * hat.squash)
        } - 1.5,
    );
    for (i, (lands, k)) in [(SECOND, 0.62), (THIRD, 0.4)].into_iter().enumerate() {
        let h = MID + 0.5 + 0.2 * i as f64;
        falls(fx, s, up(foot, h), (lands - 0.4, lands), k, false);
        if s.b >= lands {
            cone(fx, up(foot, h), k, 0.2 * ring(s.since(lands), 3.0, 0.6), false);
        }
        foot.1 -= 1.5 * k;
    }
    you.eyes(fx, m);
}

// ---- the third time: much too fast

/// How big it is when it is played too fast.
const SMALL: f64 = 0.77;
/// When it pulls the end of the tape, from when to when you spin, and when the tape is down on your head (beats).
const PULLS: f64 = 2.25;
const SPINS: (f64, f64) = (2.35, 3.3);
const HEAPED: f64 = 3.42;

/// Its feet, which nobody can count: three shoes going round under it.
fn feet(fx: &mut Fx, b: &Body, t: f64) {
    let c = b.middle();
    let mut f = Tool::new(Place::facing(up(c, b.h - 0.02), 0.0).scaled(b.r, b.r));
    for i in 0..3 {
        let a = 38.0 * t + f64::from(i) * TAU / 3.0;
        let foot = (0.75 * cos(a), -1.22 + 0.3 * sin(a));
        f.rod((0.0, -0.8), foot, 0.1, INK).flat().oval(foot, 0.36, 0.2, CREAM);
    }
    fx.tool(f);
}

/// One winding of the tape round a body: how high it lies there (its page's, y up), half how wide and half how thick it is, how
/// far its middle hangs down, and from where to where of its way across it is there (0 to 1).
#[derive(Clone, Copy, Debug)]
struct Turn {
    y: f64,
    wide: f64,
    thick: f64,
    sag: f64,
    part: (f64, f64),
}

/// Windings one on the other, as on a bobbin, round `at`: dark tape, each with a cool line along its upper edge, and one broad
/// gleam down over all of them.
fn coil(fx: &mut Fx, at: P3, roll: f64, turns: &[Turn]) {
    let mut t = Tool::new(Place::facing(at, roll));
    for w in turns.iter().filter(|w| w.part.1 - w.part.0 > 0.02) {
        let strip = |v0: f64, v1: f64, (u0, u1): P| -> Vec<P> {
            let edge = |v: f64| {
                (0..=10).map(move |i| {
                    let u = 2.0 * lerp(u0, u1, f64::from(i) / 10.0) - 1.0;
                    (w.wide * u, w.y + w.thick * v - w.sag * w.wide * (1.0 - u * u))
                })
            };
            let mut pts: Vec<P> = edge(v0).collect();
            let mut top: Vec<P> = edge(v1).collect();
            top.reverse();
            pts.append(&mut top);
            pts
        };
        t.slab(&strip(-1.1, 1.0, w.part), TAPE)
            .flat()
            .slab(&strip(0.3, 1.0, w.part), DIM)
            .flat();
        for (a, b, col) in [(0.13_f64, 0.36_f64, GLOSS), (0.17, 0.26, WHITE), (0.84, 0.92, GLOSS)] {
            let (a, b) = (a.clamp(w.part.0, w.part.1), b.clamp(w.part.0, w.part.1));
            if b - a > 0.01 {
                t.slab(&strip(-0.65, 1.0, (a, b)), col).flat();
            }
        }
    }
    fx.tool(t);
}

/// The third time it is half as big as you and four times as quick: it is there, it runs into your ankle, it runs round you, and
/// you are a bobbin; and then it pulls the end.
fn fast_forward(fx: &mut Fx, s: &Strike, you: &You) {
    let d = s.dir();
    let on = |x: f64, y: f64| (you.at.0 + d * x, you.at.1 + y);
    let (gone, domed) = (you.gone(), you.domed());
    let wide = if domed { 1.6 } else { 1.0 };
    // the way there: zip, zip, zip, and it runs on the spot in between
    let stops = [on(-6.6, -0.9), on(-5.1, 1.2), on(-3.8, -0.5), on(-2.9, 1.1)];
    let hits = on(-1.45 * wide, 0.74 * wide);
    let rest = on(-3.2 * wide, 0.75);
    let zips = |from: P, to: P, b: f64| along(from, to, eio(s.on(b, b + 0.15)));
    let mut runs = (0.0, 0.0);
    let mut at = match s.b {
        b if b < -2.0 => along(s.me, stops[0], eio(s.on(-2.5, -2.3))),
        b if b < -1.5 => zips(stops[0], stops[1], -2.0),
        b if b < -1.0 => zips(stops[1], stops[2], -1.5),
        b if b < -0.22 => zips(stops[2], stops[3], -1.0),
        _ => along(stops[3], hits, s.on(-0.22, 0.0)),
    };
    for (b, p, q) in [
        (-2.5, s.me, stops[0]),
        (-2.0, stops[0], stops[1]),
        (-1.5, stops[1], stops[2]),
        (-1.0, stops[2], stops[3]),
        (-0.22, stops[3], hits),
    ] {
        if (b..b + 0.3).contains(&s.b) {
            runs = (fade(s.b - b, 0.3), angle(p, q));
        }
    }
    // the laps: each winds two turns of tape on you, from below, the last one over your brow
    let ends = if gone { 1.25 } else { 1.5 };
    let laps = 3.0 * s.on(0.5, ends);
    let racing = s.b >= 0.5 && laps < 3.0;
    let mut front = true;
    let round = |laps: f64| {
        let a = if d > 0.0 { PI - TAU * laps } else { TAU * laps };
        let y = lerp(0.72, -0.5, laps / 3.0);
        let c = (you.at.0, you.at.1 + y);
        ((c.0 + 2.1 * wide * cos(a), c.1 + 0.9 * wide * sin(a)), sin(a) >= 0.0)
    };
    if racing {
        (at, front) = round(laps);
        let start = eio(s.on(0.5, 0.58));
        at = along(hits, at, start);
    } else if s.b >= ends {
        at = along(round(3.0).0, rest, eo(s.on(ends, ends + 0.15)));
    }
    let pulls = if gone { 0.0 } else { s.on(PULLS, PULLS + 0.35) };
    if pulls > 0.0 {
        at = along(rest, s.me, 0.9 * eio(pulls));
        runs = (bump(pulls), angle(rest, s.me));
    }
    let still = s.b >= ends + 0.15 && pulls <= 0.0;
    let trots = if s.b < -0.1 && s.b > -2.4 {
        0.1 * sin(TAU * 7.0 * s.t)
    } else {
        0.0
    };
    let pants = if still {
        0.13 * sin(TAU * 4.0 * s.t) * (1.0 - s.on(PULLS - 0.2, PULLS - 0.1))
    } else {
        0.0
    };
    let look = if s.b < ends {
        (0.9 * d, 0.0)
    } else if gone {
        (0.9 * d, if s.b < 1.5 { 0.3 } else { -0.5 })
    } else if s.b < 1.95 {
        (0.6 * d, 0.6)
    } else if s.b < PULLS {
        (0.0, 0.0)
    } else {
        (-d, 0.0)
    };
    let body = Body {
        at,
        h: if s.b >= 0.0 && front { MID + 0.6 } else { LOW },
        r: SMALL * (1.0 - pulls * pulls * pulls) * pop(s.on(-2.55, -2.35)),
        side: you.side,
        m: Move {
            off: (-0.2 * d * s.on(PULLS - 0.2, PULLS) * f64::from(still), trots),
            squash: pants + 0.3 * runs.0 - 0.3 * fade(s.now, 0.25) * f64::from(s.b >= 0.0),
            way: if runs.0 > 0.0 { runs.1 } else { PI / 2.0 },
            look,
            wide: if still { 1.25 } else { 1.1 },
            open: if still && s.b < 1.95 { 0.6 } else { 1.0 },
            ..Move::REST
        },
    };
    let c = body.middle();
    spool(fx, s, 9.0 * d * s.on(-4.0, -2.5) + 3.0 * turning(s), 1.0);
    lash(fx, s, you.at);
    // its ribbon: on the reel till it has you, then on you
    let lets_go = s.on(0.0, 0.5);
    if s.b > -2.5 && lets_go < 1.0 {
        let end = along(c, s.me, ei(lets_go));
        let n = slack(s.me, end, 0.25, 2.0 * s.t);
        ribbon(fx, LOW + 0.3, &n, 0.16, 3.0 * s.t);
    }
    // you, by the beat
    let off_it = s.on(SPINS.0, SPINS.0 + 0.5);
    let spins = s.on(SPINS.0, SPINS.1);
    let whirl = 4.0 * TAU * spins * (2.0 - spins).sqrt();
    let dizzy = s.b >= SPINS.0;
    let bonk = fade(s.now, 0.5) * f64::from(s.b >= 0.0);
    // (a top leans, and goes round on its foot; and what has been one sways)
    let leans = bump(spins);
    let sways = s.on(SPINS.1, SPINS.1 + 0.15) * (1.0 - s.on(4.0, 4.4));
    let m = Move {
        roll: d * (-13.0 * bonk + 13.0 * leans * sin(0.35 * whirl)) + 9.0 * sin(TAU * 1.2 * (s.b - SPINS.1)) * sways,
        off: (
            -0.14 * d * s.on(PULLS, PULLS + 0.05) * (1.0 - s.on(PULLS + 0.05, PULLS + 0.2))
                + 0.22 * leans * cos(0.35 * whirl),
            0.0,
        ),
        squash: 0.12 * leans - 0.2 * f64::from(s.b >= HEAPED) * fade(s.since(HEAPED), 0.3),
        look: match s.b {
            b if b < 0.0 => {
                let a = angle(you.at, c);
                (0.95 * cos(a), -0.95 * sin(a))
            }
            b if b < 0.5 => (-0.8 * d, -1.0),
            b if b < 1.6 => {
                let a = angle(you.at, c);
                (cos(a), -0.6 * sin(a))
            }
            _ => (-d, -0.3),
        },
        wide: if (0.0..SPINS.0).contains(&s.b) { 1.18 } else { 1.0 },
        open: if (1.62..1.76).contains(&s.b) { 0.05 } else { 1.0 },
        ..Move::REST
    };
    you.acts(fx, m, s.b > -3.2 && !dizzy);
    let mid = up(you.at, MID + 0.25);
    // the windings, from below, three a lap, and the last three over your brow
    let grown = |y: f64| 1.07 * (1.32 - y * y).max(0.1).sqrt();
    let turns: Vec<Turn> = (0..9)
        .map(|i| {
            let k = f64::from(i);
            // (it is laid on as the runner passes in front, in the first half of its lap)
            let from = f64::from(i / 3) + 0.11 * f64::from(i % 3);
            let laid = seg(laps, from, from + 0.28);
            let stays = 1.0 - seg(9.0 * off_it, 8.0 - k, 9.0 - k);
            let part = if d > 0.0 { (0.0, laid) } else { (1.0 - laid, 1.0) };
            let (y, wide, thick, sag) = if gone {
                // (round nothing: a vase, a foot, a belly, a neck and a lip; and it sinks together)
                let sinks = ei(s.on(1.5, 1.66));
                let shape = [0.66, 0.9, 1.1, 1.18, 1.08, 0.84, 0.62, 0.58, 0.78][i as usize];
                (
                    lerp(-0.86 + 0.25 * k, -0.86 + 0.06 * k, sinks),
                    lerp(shape, 1.5 - 0.05 * k + 0.12 * f64::from(i % 2), sinks),
                    lerp(0.135, 0.09, sinks),
                    0.17,
                )
            } else {
                let y = [-0.88, -0.71, -0.54, -0.37, -0.2, -0.03, 0.86, 0.98, 1.08][i as usize];
                (y, grown(y), 0.1, if i > 5 { 0.02 } else { 0.17 })
            };
            Turn {
                y,
                wide,
                thick,
                sag,
                part: (part.0 * stays, part.1 * stays),
            }
        })
        .collect();
    if s.b >= 0.5 && !domed {
        let roll = if gone { 0.0 } else { m.roll.to_radians() };
        let top = turns.iter().rfind(|w| w.part.1 - w.part.0 > 0.5);
        if let (true, Some(top)) = (gone && laps > 2.9, top) {
            // the vase is open above: one looks into it
            let mut t = Tool::new(Place::facing(up(you.at, LOW + 0.1), 0.0));
            t.oval((0.0, top.y + 0.1), 0.97 * top.wide, 0.3 * top.wide, TAPE_HI)
                .oval((0.0, top.y + 0.08), 0.8 * top.wide, 0.2 * top.wide, GROOVE)
                .flat();
            fx.tool(t);
            fx.dust(on(0.0, 0.9), 2.0, seg(s.since(1.64), 0.0, 0.4), s.seed);
        }
        coil(fx, if gone { up(you.at, LOW + 0.15) } else { mid }, roll, &turns);
    }
    // the tape between you and it
    if s.b >= 0.5 && !domed && pulls < 1.0 {
        let top = lerp(0.86, -0.75, (laps / 3.0).min(1.0));
        let y = if gone && laps >= 3.0 { 0.75 } else { top };
        let side = if (at.0 - you.at.0) > 0.0 { 1.0 } else { -1.0 };
        let from = (you.at.0 + side * 0.95, you.at.1 + if still { 0.5 } else { y });
        let mouth = (c.0 + 0.1 * d, c.1 + 0.55 * SMALL);
        let h = if front { MID + 0.7 } else { LOW + 0.1 };
        // (it hangs through, and is tight as it pulls)
        let hangs = if still {
            0.75 * (1.0 - s.on(PULLS - 0.2, PULLS))
        } else {
            0.0
        };
        let mid = along(from, mouth, 0.45);
        let pts = smooth(&[from, (mid.0, mid.1 + hangs), mouth], 8);
        ribbon(fx, h, &pts, 0.13, 0.8);
    }
    if dizzy && !gone && !domed && you.ball.is_some() {
        unwound(fx, s, you, &m, whirl);
    }
    if dizzy && !gone && you.ball.is_some() {
        spun(fx, you, &m, whirl, s);
    }
    fx.star(up(along(hits, you.at, 0.35), LOW), 2.0, s.col, s.now, s.seed);
    if runs.0 > 0.05 {
        fx.streaks(up(c, LOW + 0.1), runs.1, 3.4 * runs.0, 0.5, WHITE, 0.9);
    }
    if s.b > -2.5 {
        if s.b < 0.0 || racing || pulls > 0.0 {
            feet(fx, &body, s.t);
        }
        if racing {
            // (and where it was a moment ago)
            for k in [2, 1] {
                let (p, over) = round((laps - 0.09 * f64::from(k)).max(0.0));
                let h = if over { MID + 0.5 } else { LOW - 0.1 };
                fx.puff(up(p, h), 0.42 - 0.09 * f64::from(k), CREAM, 0.25 * f64::from(k), 5);
            }
        }
        wound(fx, &body, true);
        if still && !gone {
            // the end of the tape is in its mouth
            let mut t = Tool::new(Place::facing(up((c.0, c.1 + 0.52 * SMALL), body.h + 0.2), 0.0));
            t.bar(-0.24, -0.1, 0.24, 0.1, GLOSS)
                .bar(-0.07, -0.1, 0.07, 0.1, WHITE)
                .flat();
            fx.tool(t);
        }
    }
}

/// What comes off you: it whirls round you in one wide spiral as you spin, is thrown up, and comes down on your head in a heap.
fn unwound(fx: &mut Fx, s: &Strike, you: &You, m: &Move, whirl: f64) {
    let j = you.jolted(*m);
    let c = (you.at.0 + j.off.0, you.at.1 + j.off.1);
    let (opens, flies) = (eo(s.on(SPINS.0, SPINS.0 + 0.4)), s.on(SPINS.1 - 0.15, SPINS.1));
    if flies < 1.0 {
        let far = lerp(1.1, 3.3, opens) * (1.0 - 0.7 * eio(flies));
        // round you once and three quarters; what is further out lags behind
        let pts: Vec<(P, bool)> = (0..=48)
            .map(|k| f64::from(k) / 48.0)
            .map(|u| {
                let a = PI / 2.0 - 0.6 * whirl + 1.75 * TAU * u;
                let r = lerp(1.05, far, u);
                let y = lerp(0.25, 0.1, u) - 1.9 * ei(flies);
                ((c.0 + r * cos(a), c.1 + y + 0.46 * r * sin(a)), sin(a) >= 0.0)
            })
            .collect();
        let mut from = 0;
        for k in 1..pts.len() {
            if k + 1 == pts.len() || pts[k].1 != pts[from].1 {
                let part: Vec<P> = pts[from..=k].iter().map(|p| p.0).collect();
                let h = if pts[from].1 { MID + 0.9 } else { LOW - 0.1 };
                ribbon(fx, h, &part, 0.2, 0.4);
                from = k;
            }
        }
        return;
    }
    // the heap: a tangle, loops every way, and two ends that hang down beside your eyes
    let falls = s.on(SPINS.1, HEAPED);
    let k = 1.0 - ei(s.on(4.0, 4.3));
    if k < 0.05 {
        return;
    }
    let flat = 1.0 + 0.5 * j.squash;
    let head = Place::facing(up(c, MID + 0.6), j.roll.to_radians());
    let on = |x: f64, y: f64| head.point((s.dir() * x, (y + 1.6 * (1.0 - falls * falls)) * flat));
    let hangs = |fx: &mut Fx, pts: [P; 4]| {
        let end = smooth(&pts.map(|(x, y)| on(x, y)), 5);
        ribbon(fx, MID + 0.6, &end, 0.14 * k, 0.3);
    };
    hangs(fx, [(-0.8, 0.9), (-1.3, 0.6), (-1.12, 0.2), (-1.36, -0.05)]);
    for (x, y, rx, ry, tilt) in [
        (-0.62, 1.2, 0.62, 0.36, -0.7),
        (0.66, 1.26, 0.66, 0.34, 0.8),
        (0.1, 1.52, 0.36, 0.56, 0.25),
        (0.0, 0.98, 1.1, 0.26, 0.06),
        (-0.3, 1.16, 0.7, 0.24, 0.35),
        (0.42, 1.08, 0.6, 0.24, -0.3),
    ] {
        let pts: Vec<P> = (0..=20)
            .map(|i| 0.4 + f64::from(i) / 20.0 * (TAU + 0.3))
            .map(|a| off((x, y), tilt, k * rx * cos(a), k * ry * sin(a)))
            .map(|(x, y)| on(x, y))
            .collect();
        ribbon(fx, MID + 0.6, &pts, 0.13 * k, 3.0 * x);
    }
    hangs(fx, [(0.9, 1.0), (1.26, 0.5), (1.02, 0.0), (1.24, -0.5)]);
}

/// Your face while you spin like a top, `whirl` round so far, and after it: the eyes go round and round.
fn spun(fx: &mut Fx, you: &You, m: &Move, whirl: f64, s: &Strike) {
    let j = you.jolted(*m);
    let c = (you.at.0 + j.off.0, you.at.1 + j.off.1);
    let roll = j.roll.to_radians();
    let lid = mix(you.glass, INK, 0.45);
    let mut t = Tool::new(Place::facing(up(m.brow(c, j.size), MID + 0.3), roll));
    if s.b < SPINS.1 {
        for side in [-0.4, 0.4] {
            let a = whirl + side;
            if cos(a) > 0.2 {
                t.oval((0.95 * sin(a), 0.12), 0.3 * cos(a), 0.34, WHITE)
                    .flat()
                    .oval((1.02 * sin(a), 0.12), 0.14 * cos(a), 0.15, INK)
                    .flat();
            }
        }
        // and the lines it leaves
        for (y, long) in [(-0.35, 0.8), (-0.65, 0.6), (0.62, 0.62)] {
            t.taper(
                &[(-long, y + 0.06), (0.0, y - 0.06), (long, y + 0.06)],
                0.05,
                0.05,
                WHITE,
            )
            .flat();
        }
    } else {
        for (side, way) in [(-1.0, 1.0), (1.0, -1.0)] {
            let a = way * TAU * 1.5 * (s.b - 3.4) + 0.2 * way + if side > 0.0 { PI } else { 0.0 };
            eye(&mut t, (0.39 * side, 0.14), 0.38, (cos(a), sin(a)), 1.0, lid);
        }
    }
    fx.tool(t);
}

// ---- PAUSE

/// How high its last hop goes, and how high over its mat the middle of the pause sign hangs.
const HOPS: f64 = 1.05;
const HANGS: f64 = 0.12;
/// How far the middle of each bar stands from the middle of the sign, and how wide and how high they are.
const BESIDE: f64 = 1.14;
const BAR: P = (1.0, 3.4);
/// How much further out they stand with a ball between them that is itself, round a burst, and beside a dome.
const ROOM: f64 = 0.5;
const BLOWN: f64 = 1.05;
const DOME: f64 = 1.65;

/// The side of a ball at `at` on a page `wide` across, by where it stands.
fn side_at(at: P, wide: f64) -> usize {
    usize::from(at.0 > 0.5 * wide)
}

/// The two bars, `out` from the middle of `place`, one like the other; `lean` tips each away from the other (radians).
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
        t.slab(&[on(-w, 0.0), on(w, 0.0), on(w, h), on(-w, h)], WHITE).flat();
        fx.tool(t);
    }
}

/// The one drop of sweat that still gets away from you: where it starts on you and where it stops, in the air, off the middle of
/// the sign (toward the shooter's side, and up), and how big it is.
const DROP: (P, P, f64) = ((0.95, 2.2), (2.05, 2.5), 0.34);

/// That drop on the page `place`, `flies` of its way out, `falls` of its way down on to it.
fn drop(fx: &mut Fx, place: Place, d: f64, flies: f64, falls: f64) {
    if flies <= 0.0 || falls >= 1.0 {
        return;
    }
    let (from, to, r) = DROP;
    let r = r * (0.5 + 0.5 * flies);
    let (x, y) = along(from, to, flies);
    let c = (-d * x, lerp(y + 0.25 * bump(flies), -0.5 * BAR.1, falls * falls));
    // (its tail points back to where it came from, and up as it falls)
    let tail = if d > 0.0 { -0.5 } else { PI + 0.5 };
    let tail = lerp(tail, PI / 2.0, falls);
    let mut pts = vec![polar(c, tail, 1.9 * r)];
    pts.extend((0..=8).map(|i| polar(c, tail + 0.9 + f64::from(i) / 8.0 * (TAU - 1.8), r)));
    let mut t = Tool::new(place);
    t.slab(&pts, WATER_HI)
        .dot((c.0 - 0.3 * r, c.1 + 0.3 * r), 0.3 * r, WHITE)
        .flat();
    fx.tool(t);
}

/// How far out that drop is at the beat `b`: off it goes on 1, and there it stops too.
fn sweats(b: f64) -> f64 {
    eo(seg(b, 1.0, 1.3))
}

/// You between the bars, `k` of your size: flat where they press you, a round foot below, and all that has no room bulges out
/// over them, like toothpaste.
fn squeezed(k: f64) -> Vec<P> {
    // half its width at some heights, from its foot up
    const HALF: [P; 12] = [
        (-1.3, 0.0),
        (-1.24, 0.36),
        (-1.0, 0.62),
        (0.0, 0.66),
        (1.0, 0.66),
        (1.6, 0.68),
        (1.76, 1.0),
        (1.98, 1.3),
        (2.3, 1.36),
        (2.62, 1.14),
        (2.84, 0.66),
        (2.9, 0.0),
    ];
    let thin = 1.0 - k;
    let one = |side: f64| {
        (HALF.iter()).map(move |&(y, x)| {
            (
                side * (x - thin).max(0.0),
                y + thin * if y < 0.0 { 1.0 } else { -y / 2.9 },
            )
        })
    };
    let pts: Vec<P> = one(1.0).chain(one(-1.0).rev().skip(1)).collect();
    smooth(&pts, 4)
}

/// You, paused in mid-hop at your silliest: squeezed between the two bars of a pause sign.
struct Paused {
    at: P,
    side: usize,
    glass: Col,
    d: f64,
    /// How far it is tipped, radians.
    tilt: f64,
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
        let (place, d, glass) = (self.place(MID + 0.2), self.d, self.glass);
        // the glass: its bright rim, the drink in it, darker below, the light on it
        let mut t = Tool::new(place);
        t.slab(&squeezed(1.0), mix(glass, WHITE, 0.3))
            .slab(&squeezed(0.86), mix(glass, INK, 0.08))
            .flat()
            .slab(&cut(&squeezed(0.86), -9.0, -0.5), mix(glass, INK, 0.26))
            .flat();
        fx.tool(t);
        fx.instrument(self.side, up(place.point((0.0, 0.35)), MID), 0.95, self.tilt);
        bars(fx, place, BESIDE, 0.0);
        let mut t = Tool::new(place);
        // your mouth all on one side, your tongue out over the bar
        t.taper(&[(-0.5 * d, 2.02), (0.0, 1.95), (0.6 * d, 2.1)], 0.08, 0.08, INK)
            .flat()
            .taper(
                &[(0.3 * d, 1.96), (0.62 * d, 1.86), (0.86 * d, 1.5), (0.88 * d, 1.3)],
                0.18,
                0.27,
                hex(0xff6f9c),
            )
            .taper(
                &[(0.46 * d, 1.9), (0.74 * d, 1.7), (0.86 * d, 1.42)],
                0.04,
                0.04,
                hex(0xc23a6b),
            )
            .flat();
        // your eyes pop: one huge, one small, and they go two ways
        eye(&mut t, (-0.42 * d, 2.64), 0.55, (0.75 * d, 0.55), 1.0, INK);
        eye(&mut t, (0.56 * d, 2.62), 0.33, (-0.7 * d, -0.7), 1.0, INK);
        fx.tool(t);
    }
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
        glass: mix(w.glass, WHITE, 0.3 * fade(w.age, 0.2)),
        d,
        tilt: 0.26 * d * (pop(seg(nudged, 0.0, 0.16)) + 0.25 * ring(nudged - 0.1, 5.0, 0.6)),
    };
    // A ball that a later turn's act moves is itself again for as long, on its mat between the bars: that act draws a face on it,
    // and says what becomes of it.
    let rest = (w.balls.iter().copied()).min_by(|p, q| dist(*p, w.at).total_cmp(&dist(*q, w.at)));
    if let Some(rest) = rest.filter(|&p| w.b > 4.0 && w.ended.is_none() && dist(p, w.at) > 0.5 * STIRS) {
        you.at = rest;
        bars(fx, you.place(LOW), BESIDE + ROOM, 0.0);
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
        you.tilt = 0.0;
        drop(fx, you.place(MID + 0.25), d, sweats(w.b), 0.0);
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
    // (and so does the drop)
    drop(fx, you.place(MID + 0.25), d, 1.0, seg(ends, 0.0, 0.24));
    you.tilt *= 1.0 - u;
    let falls = seg(ends, 0.0, 0.5);
    if falls < 1.0 {
        let place = you.place(MID + 0.2);
        let k = 1.0 - ei(seg(ends, 0.3, 0.5));
        bars(fx, place.scaled(k, k), BESIDE + 1.1 * eo(falls), 1.5 * ei(falls / 0.7));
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
            (0.5 * eo(s.on(-1.0, -0.2)), HOPS)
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
    // the bars come in from both sides, and clap
    let middle = Place::facing(up((you.at.0, you.at.1 - HANGS), MID + 0.2), 0.0);
    // (a burst needs more room)
    let near = if you.gone() {
        BESIDE + BLOWN * eo(s.on(0.0, 0.2))
    } else {
        BESIDE
    };
    if (-0.75..0.0).contains(&s.b) {
        let u = s.on(-0.75, 0.0);
        let out = lerp(7.0, near, u * lerp(0.6, 1.0, u));
        bars(fx, middle, out, 0.0);
        for side in [-1.0, 1.0] {
            let p = (you.at.0 + side * (out + 0.9), you.at.1 - HANGS);
            fx.streaks(up(p, MID), if side > 0.0 { PI } else { 0.0 }, 2.2, 2.6, WHITE, 0.9);
        }
    }
    if s.b >= 0.0 {
        fx.star(up((you.at.0, you.at.1 - HANGS), LOW), 3.0, s.col, s.now, s.seed + 1);
    }
    if s.b >= 0.0 && !frozen {
        if you.domed() {
            // nothing pauses under a dome: they clang against it and fall over
            bars(
                fx,
                middle,
                BESIDE + DOME + 0.2 * eo(s.on(0.0, 0.4)),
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
    let there = if frozen { 2.1 } else { 1.15 };
    let step = |b: f64| {
        let n = seg(b, 0.6, there) * 3.0;
        (n.floor() + eio(seg(n.fract(), 0.3, 1.0))) / 3.0
    };
    let x = |b: f64| you.at.0 - d * lerp(7.0, near + 1.95, step(b));
    let hump = if s.b < there {
        0.25 + 0.95 * bump((3.0 * s.on(0.6, there)).fract())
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
        // it takes one splinter out; and with that everything goes on
        let (takes, looks) = (eio(s.on(1.15, 1.4)), eio(s.on(1.5, 1.6)));
        let there = splinter_at(&you, loose(d));
        head = along(head, (there.0 - 0.75 * d, there.1 + 0.1), takes);
        head.0 -= TAKEN * d * looks;
        look = if s.b > 2.1 { (0.0, 0.0) } else { (0.9 * d, 0.1) };
    }
    worm(fx, tail, head, hump, look, s.t);
}

/// How far out it takes the one splinter.
const TAKEN: f64 = 1.6;

/// Which of the ten splinters that is: the one on the side the tape comes from.
fn loose(d: f64) -> u32 {
    if d > 0.0 { 7 } else { 2 }
}

/// Where the splinter `i` of the paused burst hangs.
fn splinter_at(you: &You, i: u32) -> P {
    let a = -PI / 2.0 + TAU * f64::from(i) / 10.0 + 0.3;
    polar(
        (you.at.0, you.at.1 - HANGS),
        a,
        if i.is_multiple_of(2) { 1.75 } else { 1.4 },
    )
}

/// You burst in the very moment: so it is the burst that is paused, ten splinters in a ring round nothing; until somebody takes
/// one of them out.
fn burst_paused(fx: &mut Fx, s: &Strike, you: &You, middle: Place, near: f64) {
    let d = s.dir();
    let glass = mix(you.glass, WHITE, 0.15);
    if you.ball.is_some() {
        let core = 1.0 - s.on(1.5, 1.6);
        if core > 0.05 {
            let mut t = Tool::new(middle.scaled(core, core));
            t.slab(&jagged((0.0, 0.0), 0.92, 9, 0.5, 0.4, 0.2, s.seed), glass)
                .slab(&jagged((0.0, 0.0), 0.62, 9, 0.5, 0.4, 0.2, s.seed), WHITE)
                .flat();
            fx.tool(t);
        }
        let floor = you.at.1 + 1.0;
        for i in 0..10 {
            let mut p = splinter_at(you, i);
            let mut turn = TAU * f64::from(i) / 10.0 + 0.3;
            if i == loose(d) {
                let out = eio(s.on(1.5, 1.6));
                p = (p.0 - TAKEN * d * out, p.1);
                turn += 1.6 * out;
            } else {
                // (what hangs highest is the last one down)
                let lands = floor + 0.5 * rnd2(s.seed, 60 + u64::from(i));
                let down = s.on(1.5, 1.5 + 0.13 * (lands - p.1).max(0.4));
                turn += 2.4 * down * rnd2(s.seed, 80 + u64::from(i));
                p = (
                    p.0,
                    lerp(p.1, lands, down * down) - 0.3 * bump(s.on(2.05, 2.3)) * f64::from(i % 2),
                );
            }
            let mut t = Tool::new(Place::facing(up(p, MID + 0.3), turn));
            let k = if i % 2 == 0 { 1.0 } else { 0.7 };
            t.slab(&[(0.0, 0.74 * k), (0.36 * k, -0.4 * k), (-0.32 * k, -0.32 * k)], glass)
                .slab(&[(0.0, 0.42 * k), (0.04 * k, -0.24 * k), (-0.2 * k, -0.2 * k)], WHITE)
                .flat();
            fx.tool(t);
        }
        fx.dust((you.at.0, floor), 2.2, seg(s.since(1.9), 0.0, 0.35), s.seed);
    }
    let topples = s.on(1.75, 2.35);
    if topples < 1.0 {
        let k = 1.0 - ei(s.on(2.15, 2.35));
        bars(fx, middle.scaled(k, k), near + 0.4 * eo(topples), 1.5 * ei(topples));
    }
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
        eo(seg(b, -0.25, 0.2))
    } else {
        1.0 - eio(seg(b, REWIND, RUNS_BACK - 0.04))
    }
}

/// When the reels jerk back, in beats after a burst, and when the balloon is whole again.
const REWIND: f64 = 0.5;
const RUNS_BACK: f64 = 0.9;

/// How the water stands so many beats after a burst that nobody winds back: out in a flash, and then it runs together to
/// [`drips`].
fn ebbs(b: f64) -> f64 {
    eo(seg(b, -0.25, 0.2)) * (1.0 - eio(seg(b, 0.22, 0.5)))
}

/// What is left of such a burst round `at`, `b` beats after it: big drops round about, which dry up, and more of them that drip.
fn drips(fx: &mut Fx, at: P, b: f64, t: f64) {
    let (comes, dries) = (seg(b, 0.25, 0.45), ei(seg(b, 0.7, 1.4)));
    if comes <= 0.0 || dries >= 1.0 {
        return;
    }
    let k = comes * (1.0 - dries);
    let mut lie = Tool::new(Place::facing(up(at, LOW + 0.1), 0.0));
    for (x, y, r) in [
        (-1.75, 0.35, 0.26),
        (1.7, 0.6, 0.3),
        (-1.35, -1.2, 0.22),
        (1.3, -1.35, 0.26),
        (1.95, -0.45, 0.16),
        (-0.55, 1.6, 0.2),
    ] {
        let from = 1.0 + 0.25 * (1.0 - comes);
        let (c, r) = ((x * from, y * from), r * k);
        lie.oval(c, r, 0.85 * r, WATER_HI)
            .flat()
            .dot((c.0 - 0.3 * r, c.1 + 0.3 * r), 0.3 * r, WHITE)
            .flat();
    }
    fx.tool(lie);
    let mut fall = Tool::new(Place::facing(up(at, MID + 0.5), 0.0));
    for (x, late) in [(-0.45, 0.0), (0.1, 0.55), (0.55, 0.25)] {
        let u = (1.7 * t + late).fract();
        let (y, r) = (-0.75 - 1.0 * u * u, 0.17 * k * (1.0 - u * u));
        fall.slab(&[(x - 0.8 * r, y), (x, y + 2.2 * r), (x + 0.8 * r, y)], WATER_HI)
            .oval((x, y), r, r, WATER_HI)
            .flat();
    }
    fx.tool(fall);
}

/// The water of a burst round `c`, `u` out ([`tide`]), drawn together to where the balloon was, `home`: the same picture forward
/// and backward.
fn water(fx: &mut Fx, c: P, home: P, u: f64, seed: u64) {
    if u < 0.02 {
        return;
    }
    let (c, r) = (along(home, c, u), 2.9 * lerp(0.25, 1.0, u));
    fx.crown(up(c, LOW + 0.4), r, 0.06 + 0.3 * u, mix(WATER, WATER_HI, 0.35), seed);
    fx.splash(
        up(c, MID + 0.9),
        None,
        0.02 + 0.25 * u,
        0.8,
        16,
        9.0,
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

/// The balloon at a moment: where it is, how it leans, how long it is drawn and how big it is.
struct Flight {
    at: P,
    roll: f64,
    long: f64,
    size: f64,
}

/// Where each of the throws bursts: at your nose, on your crown, at your nose.
fn bursts(d: f64, all: &[Throw; 3]) -> [P; 3] {
    let [a, b, c] = all;
    [
        (a.you.at.0 - 0.94 * a.near() * d, a.you.at.1 - 0.34 * a.near()),
        (b.you.at.0 + 0.3 * d, b.you.at.1 - b.near()),
        (c.you.at.0 - (c.near() + STOPS) * d, c.you.at.1 - 0.1),
    ]
}

/// Where a balloon that has nobody to burst on waits and bursts by itself, beats after the blow that took him; when that is
/// known: not if there is another one to throw at first.
fn by_itself(all: &[Throw; 3]) -> Option<(f64, P)> {
    let [t0, t1, t2] = all;
    let on = if t1.you.ball.is_none() {
        t0
    } else if t1.pops() {
        t1
    } else {
        return None;
    };
    let b = on.b + 1.5;
    (t2.you.ball.is_none() || b < 2.0).then_some((b, (on.you.at.0, on.you.at.1 - 0.35)))
}

/// How far off your nose it stops the third time: a finger, and as far as you lean in.
const STOPS: f64 = 1.62;

fn flight(s: &Strike, all: &[Throw; 3]) -> Flight {
    let d = s.dir();
    let [t0, t1, t2] = all;
    let burst = bursts(d, all);
    let before = |t: &Throw| (t.you.at.0 - 3.9 * d, t.you.at.1 - 0.7);
    let perch = |t: &Throw| (t.you.at.0 - 1.9 * d, (t.you.at.1 - 3.1).max(2.8));
    let wobble = 0.1 * sin(TAU * 1.0 * s.b);
    let mut f = Flight {
        at: s.me,
        roll: 0.08 * sin(PI * s.b),
        long: wobble,
        size: 1.0,
    };
    // (it fills as the water runs home into it)
    let whole = |b: f64| eio(seg(b, REWIND, RUNS_BACK - 0.04)) * (1.0 + 0.12 * bump(seg(b, RUNS_BACK - 0.04, 1.1)));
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
        let lands = on.b + 1.15;
        let sits = (on.you.at.0, on.you.at.1 - 0.35);
        let away = eio(s.on(on.b + 0.75, lands));
        f.at = along(from, sits, away);
        f.at.1 -= 1.6 * bump(away);
        f.long = -0.12 * away + 0.18 * ring(s.since(lands), 2.5, 1.2);
        f.roll = 0.16 * ring(s.since(lands), 1.6, 1.4);
        if let Some((b, _)) = by_itself(all).filter(|own| s.b >= own.0) {
            // it could not wait; and if there is somebody else, the tape is wound back once more
            f.size = if t2.you.ball.is_some() { whole(s.b - b) } else { 0.0 };
        }
        if t2.you.ball.is_some() {
            let u = s.on(2.55, 3.0);
            f.at = along(f.at, burst[2], ei(u));
            f.at.1 -= 1.0 * bump(u);
        }
    } else if s.b < 1.0 - 1e-9 {
        // whole again it flies back up; and down it comes once more
        f.at = along(burst[0], perch(t1), eio(s.on(0.66, 0.9)));
        let u = s.on(0.9, 1.0);
        f.at = along(f.at, burst[1], u * u);
        f.size = whole(s.b);
        f.long = 0.24 * u;
    } else {
        // up it goes again, and back; in it rushes, and stops a finger before your nose
        f.size = whole(s.b - 1.0);
        let out = [burst[1], perch(t1), before(t2)];
        f.at = geom_path(&smooth(&out, 8), eio(s.on(1.62, 2.0)));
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
            ebbs(b)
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
        let c = along(burst[i], t.you.at, 0.55);
        let home = if runs_back(t) { burst[i] } else { c };
        water(fx, c, home, tide_of(t), s.seed + 60 + 7 * i as u64);
        if t.you.ball.is_some() && !runs_back(t) {
            drips(fx, t.you.at, s.b - t.b, s.t);
        }
        if t.you.ball.is_some() && runs_back(t) {
            // (the ring that ran out over the page runs in again)
            fx.shock(burst[i], 3.6, 1.0 - s.on(t.b + REWIND, t.b + RUNS_BACK), WATER_HI);
        }
        let age = if i == 0 { s.now } else { s.since(t.b) };
        if t.you.ball.is_some() || i == 0 {
            fx.star(up(burst[i], MID), 1.3, WATER, age, s.seed + i as u64);
        }
    }
    if let Some((b, at)) = by_itself(&all).filter(|own| s.b >= own.0) {
        let u = if t2.you.ball.is_some() {
            tide(s.b - b)
        } else {
            drips(fx, at, s.b - b, s.t);
            ebbs(s.b - b)
        };
        water(fx, at, at, u, s.seed + 95);
        fx.star(up(at, MID), 1.6, WATER, s.since(b), s.seed + 96);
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
        // (what nobody winds back leaves you wet)
        let u = if runs_back(t) || s.b < t.b {
            tide_of(t)
        } else {
            eo(seg(s.b - t.b, -0.25, 0.2)) * (1.0 - 0.35 * eio(s.on(3.2, 3.5))) * (1.0 - eio(s.on(3.85, 4.4)))
        };
        let mut m = Move {
            look: {
                let a = angle(me.at, f.at);
                (0.9 * cos(a), -0.9 * sin(a))
            },
            ..Move::REST
        };
        let flinches = eio(s.on(0.84, 0.96)) * (1.0 - eio(s.on(1.6, 1.8)));
        let mut one_eye = None;
        if i == 0 {
            m.wide = 1.0 + 0.25 * s.on(-0.6, -0.3);
        } else if i == 1 {
            // it is seen coming; that does not help
            m.off = (0.4 * d * flinches, 0.25 * flinches);
            m.lift = 1.6 * bump(s.on(1.0, 1.35)) * f64::from(!me.domed());
            m.squash = -0.2 * flinches * f64::from(s.b < 1.0);
            m.wide = 1.0 + 0.3 * flinches;
        } else if !me.gone() && me.ball.is_some() {
            // eyes shut, nose out; one eye opens; and then he has to know
            let (leans, opens) = (eio(s.on(1.85, 2.0)), eo(s.on(2.5, 2.6)));
            let pokes = ei(s.on(2.86, 3.0)) * (1.0 - eio(s.on(3.0, 3.3)));
            m.off = (-d * (0.45 * leans * (1.0 - s.on(3.0, 3.3)) + 0.32 * pokes), 0.0);
            m.roll = -d * (10.0 * leans + 10.0 * pokes) * (1.0 - s.on(3.0, 3.3));
            one_eye = (s.b < 3.0).then_some(opens);
            m.open = 0.05;
        }
        if u > 0.25 && s.b >= t.b {
            // (a moment of horror, a moment with the eyes shut, and then they see it all go home)
            let shut = (0.25..0.5).contains(&(s.b - t.b)) || i == 2 && s.b > 3.2 && s.b < 3.45;
            m.open = if shut { 0.05 } else { 1.0 };
            m.wide = 1.25;
            if i == 2 {
                m.look = (0.0, 0.0);
                m.open = if shut {
                    0.05
                } else if s.b >= 3.45 {
                    0.5
                } else {
                    1.0
                };
            }
        }
        let eyes = i == phase && s.b > -3.4;
        me.acts(fx, m, false);
        if me.gone() || me.ball.is_none() {
            continue;
        }
        let j = me.jolted(m);
        let c = (me.at.0 + j.off.0, me.at.1 + j.off.1);
        if !me.domed() {
            wet(fx, c, MID + 0.3 + j.lift, j.size, u);
        }
        // (over the water, that one sees them all the time)
        if let Some(opens) = one_eye.filter(|_| eyes) {
            let roll = j.roll.to_radians();
            let mut e = Tool::new(Place::facing(up(m.brow(c, j.size), MID + 0.45), roll));
            let lid = mix(me.glass, INK, 0.45);
            for (side, open) in [(-0.36, 0.05), (0.36, opens.max(0.05))] {
                eye(&mut e, (side, 0.12), 0.3, (-d, 0.0), open, lid);
            }
            fx.tool(e);
        } else if eyes {
            let at = up(m.brow(c, j.size), MID + 0.45 + j.lift);
            m.eyes(mix(me.glass, INK, 0.45))
                .draw(fx, at, j.size, j.roll.to_radians());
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
const RISES: (f64, f64) = (1.55, 2.2);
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
        let (back, front) = if d > 0.0 { (0.0, 1.0) } else { (1.0, 0.0) };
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
            (side, if d > 0.0 { PI } else { 0.0 }, 0.0),
            ((p.0, self.lo.1), -PI / 2.0, 3.0),
            ((p.0, self.hi.1), PI / 2.0, 0.6),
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

/// The outline of a layer of a bun: `reach` says how far out it goes at every angle, the bite `way` how far it still does; with
/// a `hole` so big in its middle, for the ball that looks out of it.
fn layer(reach: impl Fn(f64) -> f64, way: Option<f64>, deep: f64, hole: Option<f64>) -> Vec<P> {
    let rim = |a: f64| polar((0.0, 0.0), a, reach(a).min(to_bite(a, way, deep)));
    let mut pts: Vec<P> = (0..96).map(|i| rim(f64::from(i) * TAU / 96.0)).collect();
    if let Some(r) = hole {
        // (in along a seam, round the other way, and out again)
        pts.push(pts[0]);
        pts.extend((0..=40).map(|i| polar((0.0, 0.0), -TAU * f64::from(i) / 40.0, r)));
    }
    pts
}

/// A bun round `at` at the height `h`; with a `ring`, only what of it lies round a ball that big (shares of its own size).
fn bun(fx: &mut Fx, at: P, h: f64, b: &Baked, ring: Option<f64>, seed: u64) {
    if b.r < 0.05 {
        return;
    }
    let place = Place::facing(up(at, h), 0.0).scaled(b.r * (1.0 - 0.7 * b.squash), b.r * (1.0 + b.squash));
    let raw = |col: Col| mix(DOUGH, col, b.done);
    let mut t = Tool::new(place);
    // raw it is a lump, baked it is round
    let lump = |a: f64| 1.0 + (1.0 - b.done) * 0.07 * (cos(3.0 * a + rnd(seed, 1) * 6.0) + cos(5.0 * a + 1.0));
    t.slab(&layer(lump, b.bite, 0.0, ring), mix(hex(0xd9bd8c), CRUST, b.done));
    if b.bite.is_some() {
        t.slab(&layer(|_| 0.96, b.bite, 0.0, ring), CRUMB)
            .flat()
            .slab(&layer(|_| 0.96, b.bite, 0.1, ring), CRUST)
            .flat();
    }
    t.slab(&layer(|_| 0.86, b.bite, 0.1, ring), raw(mix(CRUST, TOP, 0.5)))
        .flat()
        .slab(&layer(|a| 0.72 + 0.06 * cos(a - 2.0), b.bite, 0.1, ring), raw(TOP))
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

/// The icing cross of a bun `r` big at `at`, `drop` over it (1 high up, 0 on it), bitten off with it.
fn icing(fx: &mut Fx, at: P, r: f64, drop: f64, bite: Option<f64>) {
    let h = LOW + 0.2 + 6.0 * drop;
    let place = Place::facing(up((at.0, at.1 - 3.5 * drop), h), 0.5 * drop).scaled(r, r);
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
            None,
        )
    };
    t.slab(&arm(0.06), CREAM).slab(&arm(PI / 2.0 + 0.04), CREAM);
    t.rod((-0.8, 0.02), (-0.5, 0.05), 0.035, WHITE)
        .flat()
        .rod((-0.04, 0.8), (-0.05, 0.5), 0.035, WHITE)
        .flat();
    fx.tool(t);
}

/// The same cross where a ball looks out of the bun: its four arms, from the ball's rim (`hole`) out.
fn arms(fx: &mut Fx, at: P, r: f64, hole: f64, bite: Option<f64>) {
    let mut t = Tool::new(Place::facing(up(at, MID + 0.12), 0.0).scaled(r, r));
    for i in 0..4 {
        let a = f64::from(i) * PI / 2.0 + if i % 2 == 0 { 0.05 } else { 0.02 };
        let end = to_bite(a, bite, 0.0).min(0.95);
        if end < hole + 0.1 {
            continue;
        }
        // (its inner end lies round the ball)
        let half = 0.17 / hole;
        let mut arm = vec![(end - 0.1, -0.185), (end, -0.12), (end, 0.12), (end - 0.1, 0.185)];
        arm.extend((0..=6).map(|j| polar((0.0, 0.0), lerp(half, -half, f64::from(j) / 6.0), hole + 0.01)));
        let arm: Vec<P> = arm.iter().map(|&(on, by)| off((0.0, 0.0), a, on, by)).collect();
        t.slab(&arm, CREAM);
    }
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
        // (one that is struck again gets another dab, and gives again)
        let again = |blow: &&Blow| Some(blow.ball) == you.ball && 0.5 * blow.slot as f64 > b.cross + 0.1;
        let dab = (s.blows.iter().filter(again))
            .map(|blow| s.since_eighth(blow.slot))
            .rfind(|&age| age > -1e-6)
            .map(|age| age.max(0.0));
        let baked = Baked {
            r,
            done,
            squash: -0.16 * fade(s.since(lands), 0.35) - 0.12 * fade(s.since(b.cross), 0.3) + 0.05 * proud
                - 0.12 * dab.map_or(0.0, |age| fade(age, 0.3)),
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
        if let Some(age) = dab {
            fx.star(up(b.at, 0.5), 3.2, s.col, age, seed + 5);
            fx.splash(up(b.at, MID + 0.5), None, age, 0.55, 11, 7.0, CREAM, seed + 5);
        }
        if s.b >= lands {
            bun(fx, b.at, LOW, &baked, None, seed);
            fx.dust(b.at, 2.0, seg(s.since(lands), 0.0, 0.26), seed);
        }
        // the hole the ball looks out of, a share of the bun: the bun lies round it, over the page's own signs
        let hole = lerp(1.0, IN_BUN, s.on(lands, lands + 0.15)) / r;
        if s.b >= lands + 0.15 && !gone {
            bun(fx, b.at, MID + 0.05, &baked, Some(hole), seed);
        }
        if s.b >= lands && !gone {
            let m = Move {
                size: lerp(1.0, IN_BUN, s.on(lands, lands + 0.15)),
                off: (0.0, -0.05),
                look: if s.b < -1.0 {
                    (0.6 * sin(3.0 * s.b), 0.3)
                } else if s.b < b.cross {
                    (0.0, 1.0)
                } else if s.b >= 2.25 && i == fat {
                    (cos(way), -sin(way))
                } else if s.b >= 2.5 {
                    let a = angle(b.at, all[fat].at);
                    (cos(a), -sin(a))
                } else {
                    (0.0, 0.0)
                },
                wide: if s.b >= 2.5 { 1.45 } else { 1.2 },
                open: if (b.cross..b.cross + 0.4).contains(&s.b) || (1.95..2.25).contains(&s.b) {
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
            if drop > 0.0 || gone && sinks <= 0.0 {
                icing(fx, b.at, r, drop, baked.bite);
            } else {
                // (nobody under it: the middle of the cross falls through the hole, a round dab)
                if gone && sinks < 1.0 {
                    let mut t = Tool::new(Place::facing(up(b.at, LOW + 0.2), 0.0));
                    t.slab(&blob((0.0, 0.0), 0.6 * (1.0 - sinks), 0.8, seed), CREAM);
                    fx.tool(t);
                }
                arms(fx, b.at, r, hole, baked.bite);
            }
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
    thief(fx, s, edge, way, &all[fat]);
}

/// Who cannot wait: somebody made of tape comes up whole from behind the tray's edge at `edge` (the way out there is `way`), opens
/// its mouth wide, bites into the bun, and chews.
fn thief(fx: &mut Fx, s: &Strike, edge: P, way: f64, bun: &Bun) {
    const R: f64 = 1.35;
    let there = pop(s.on(1.75, 2.0)) * (1.0 - eio(s.on(3.7, 3.95)));
    if there <= 0.0 {
        return;
    }
    let lunge = ei(s.on(2.25, 2.5)) * (1.0 - eio(s.on(2.62, 2.85)));
    let gapes = eio(s.on(2.05, 2.3)) * (1.0 - ei(s.on(2.42, 2.5)));
    let chewing = s.on(2.85, 2.95);
    let chews = chewing * sin(TAU * 4.0 * (s.b - 3.0)) * (1.0 - s.on(3.45, 3.55));
    // (it grows up out there, beside the tray, never over the bun)
    let stands = polar(edge, way, lerp(0.6, 1.0, there) * R);
    let bites = polar(bun.at, way, RISES.1 + 0.75);
    let to_bun = angle(edge, bun.at);
    let body = Body {
        at: along(stands, bites, lunge),
        h: if (2.0..3.6).contains(&s.b) { MID + 0.2 } else { 0.25 },
        r: R * there / grow(if (2.0..3.6).contains(&s.b) { MID + 0.2 } else { 0.25 }),
        side: bun.you.side,
        m: Move {
            off: (0.0, -0.3 * bump(s.on(2.25, 2.5))),
            squash: 0.16 * gapes + 0.1 * chews,
            roll: 5.0 * chews,
            look: if s.b < 2.6 {
                (0.95 * cos(to_bun), -0.95 * sin(to_bun))
            } else {
                (0.0, 0.0)
            },
            wide: 1.0 + 0.2 * gapes,
            open: match s.b {
                b if (2.46..2.85).contains(&b) => 0.05,
                b if b < 3.45 => 1.0 - 0.45 * chewing,
                _ => 1.0,
            },
            high: 0.16,
            ..Move::REST
        },
    };
    full(fx, &body, false);
    body.eyes(fx, TAPE_HI);
    let mut t = Tool::new(body.place(0.05));
    if gapes > 0.05 {
        // a mouth like a drawer, a row of teeth above and below
        let (y0, y1) = (-0.32 - 0.5 * gapes, -0.32 + 0.24 * gapes);
        t.slab(&round_box(0.66, y0, y1), INK).flat();
        for i in 0..4 {
            let x = -0.5 + 0.26 * f64::from(i);
            t.bar(x, y1 - 0.2 * gapes, x + 0.21, y1, WHITE)
                .flat()
                .bar(x, y0, x + 0.21, y0 + 0.17 * gapes, WHITE)
                .flat();
        }
    } else {
        // shut: a line, and its cheeks go up and down
        let y = -0.42 + 0.1 * chews;
        let full = seg(s.b, 2.5, 2.55);
        if full > 0.0 {
            t.oval((-0.55, y), 0.26, 0.3 + 0.06 * chews, TAPE_HI)
                .oval((0.55, y), 0.26, 0.3 - 0.06 * chews, TAPE_HI);
        }
        t.taper(
            &[(-0.38, y + 0.08), (0.0, y - 0.06), (0.38, y + 0.08)],
            0.08,
            0.08,
            CREAM,
        );
    }
    if s.b >= 2.5 {
        // crumbs all round its mouth
        for i in 0..7u64 {
            let p = (
                -0.72 + 0.24 * i as f64 + 0.08 * rnd2(s.seed, 500 + i),
                if i % 2 == 0 { -0.78 } else { -0.14 } + 0.1 * rnd2(s.seed, 520 + i),
            );
            let r = 0.09 + 0.05 * rnd(s.seed, 540 + i);
            t.dot(p, r, if i % 3 == 0 { CRUMB } else { TOP });
        }
    }
    fx.tool(t);
    let c = body.middle();
    for (b, n) in [(2.5, 9), (3.0, 4), (3.25, 4)] {
        fx.chips(
            up((c.0, c.1 + 0.8), MID + 0.6),
            Some(PI / 2.0),
            s.since(b),
            0.5,
            n,
            6.0,
            TOP,
            s.seed + 8,
        );
    }
}

/// A box half as wide as `w`, from `y0` to `y1`, its corners round.
fn round_box(w: f64, y0: f64, y1: f64) -> Vec<P> {
    let r = (0.45 * (y1 - y0)).min(0.2);
    [(w - r, y1 - r), (r - w, y1 - r), (r - w, y0 + r), (w - r, y0 + r)]
        .into_iter()
        .enumerate()
        .flat_map(|(i, c)| (0..=4).map(move |j| polar(c, (i as f64 + f64::from(j) / 4.0) * PI / 2.0, r)))
        .collect()
}

// ---- what stays

/// What stays of PAUSE: the two bars, pressed into the paper where they stood.
fn dented(fx: &mut Fx, s: &Strike) {
    if s.age < 0.0 {
        return;
    }
    let you = You::of(s);
    let out = if s.given.iter().any(|g| g.what == Wear::Frozen) {
        BESIDE
    } else if you.domed() {
        BESIDE + DOME
    } else {
        BESIDE + BLOWN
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
    let own = by_itself(&all).filter(|_| last.you.ball.is_none());
    let from = own.map_or(if last.pops() { 4.1 } else { 3.3 }, |own| own.0 + 0.4);
    let k = eo(s.on(from, from + 1.0));
    if k <= 0.0 {
        return;
    }
    let c = own.map_or(along(bursts(s.dir(), &all)[2], last.you.at, 0.4), |own| own.1);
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
