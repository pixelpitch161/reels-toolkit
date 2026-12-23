//! UKULELE's show ([`Show`]): its four attacks as Bar Fight's page draws them. As in Boxing it surfs everything, on two
//! bare feet; what it stands on is another thing each time.
//!
//! - Ordinary, Surf's up (wave, area (small)): the page's staff rears up as a breaker and carries it over; the nose of
//!   its board goes into the enemy's glass, and the wave falls on both. The foam leaves something behind: a crab, a
//!   starfish, or two soles.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, bump, ei, eio, eo, fade, lerp, polar, pop, rnd, seg, sin, smooth,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, LOW, MID, Place, Pose, Show, Strike, Tool, hex, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(surfs_up).hit(SPLASH),
    ..Show::STUB
};

/// The star is the board's nose's, where that goes in; water, no dust.
const SPLASH: Hit = Hit {
    star: 0.0,
    light: 0.4,
    dust: 0.0,
    ..Hit::FULL
};

/// Ukulele pink, its light and its shade; koa wood, its rail, and the pale stringer down its middle.
const PINK: Col = hex(0xff8ab2);
const ROSE: Col = hex(0xffc4d8);
const PLUM: Col = hex(0xd45488);
const KOA: Col = hex(0xcf7c36);
const KOA_HI: Col = hex(0xf0a350);
const RIM: Col = hex(0x6b3316);
const CREAM: Col = hex(0xffe296);
/// Water from the deep of its hollow to where the light comes through, and its foam.
const DEEP: Col = hex(0x0c3e70);
const BODY: Col = hex(0x1478a8);
const TEAL: Col = hex(0x28b0c0);
const THIN: Col = hex(0x82ecd0);
const GLINT: Col = hex(0xe2fff4);
const FOAM: Col = hex(0xfafcf6);
/// What flies up of it.
const WATER: Col = hex(0xa6e6f2);
/// The black of the page's own notes.
const PRINT: Col = hex(0x17121c);

// ---- The rider

/// Half the board's length and half its width, in balls.
const LONG: f64 = 2.3;
const WIDE: f64 = 0.46;

/// How it is on its board.
#[derive(Clone, Copy)]
struct Rider {
    /// The middle of its ball.
    at: P,
    /// 1 looking right, -1 left.
    dir: f64,
    /// How far its nose is up, radians.
    pitch: f64,
    /// How long its legs are: 0.15 crouching, 0.7 on tiptoe.
    legs: f64,
    /// How much of the board is left: 1 all of it, 0 none.
    left: f64,
    /// How far it has walked out to the nose, 0 to 1: at 1 its toes hang over it.
    toes: f64,
    /// How high it is off the page.
    lift: f64,
    /// How far its feet kick just now, in balls, one up as the other is down.
    kick: f64,
}

impl Rider {
    /// Standing at `at` on a whole board.
    fn on(at: P, dir: f64) -> Rider {
        Rider {
            at,
            dir,
            pitch: 0.0,
            legs: 0.45,
            left: 1.0,
            toes: 0.0,
            lift: 0.0,
            kick: 0.0,
        }
    }

    fn place(&self) -> Place {
        let k = 1.0 + 0.075 * self.lift;
        Place::facing(up(self.at, LOW + 0.4), -self.pitch * self.dir).scaled(self.dir * k, k)
    }

    /// The middle of the board's deck, on its own page.
    fn deck(&self) -> P {
        (0.2 - 1.75 * self.toes, -1.12 - self.legs)
    }

    /// Where the tip of its board is over the page.
    fn nose(&self) -> P {
        let c = self.deck();
        self.place().point((c.0 + LONG, c.1 + 0.30))
    }

    /// Its ball where it stands, its board and its feet.
    fn draw(&self, fx: &mut Fx, s: &Strike) {
        let mut t = Tool::new(self.place());
        let c = self.deck();
        if self.left > 0.0 {
            board(&mut t, c, self.left);
        }
        for (hip, x, kick) in [(-0.42, -0.72, self.kick), (0.40, 0.42, -self.kick)] {
            foot(&mut t, (hip, -0.8), (x + 0.30 * self.toes, c.1 + 0.05 + kick));
        }
        fx.tool(t);
        self.pose(fx, s);
    }

    fn pose(&self, fx: &mut Fx, s: &Strike) {
        fx.pose(
            s.who,
            Pose {
                off: (self.at.0 - s.me.0, self.at.1 - s.me.1),
                roll: (-self.pitch * self.dir).to_degrees(),
                lift: self.lift,
                ..Pose::REST
            },
        );
    }
}

/// The board's outline between `u0` and `u1` along it (-1 its tail, 1 its nose), its middle at `c`, `k` times as wide.
fn plan(c: P, u0: f64, u1: f64, k: f64) -> Vec<P> {
    const N: i32 = 12;
    let half = |u: f64| {
        let tail = if u < 0.0 { 1.0 + 0.16 * u } else { 1.0 };
        let e = u.abs();
        k * WIDE * tail * (1.0 - e * e * e.sqrt()).max(0.0).sqrt()
    };
    let at = |i: i32| lerp(u0, u1, f64::from(i) / f64::from(N));
    // (its nose turns up, its tail a little)
    let p = |u: f64, side: f64| {
        let turns_up = if u > 0.0 { 0.34 * u * u * u } else { 0.10 * u * u };
        (c.0 + LONG * u, c.1 + side * half(u) + turns_up)
    };
    let mut out: Vec<P> = (0..=N).map(|i| p(at(i), 1.0)).collect();
    out.extend((0..=N).rev().map(|i| p(at(i), -1.0)));
    out
}

/// A koa longboard with a pink nose, the middle of its deck at `c`; `left` of it is still there, the rest is burnt off.
fn board(t: &mut Tool, c: P, left: f64) {
    let (a, b) = (-left, left);
    let lower = |k: f64, by: f64| -> Vec<P> { plan(c, a, b, k).iter().map(|p| (p.0, p.1 - by)).collect() };
    t.slab(&lower(1.0, 0.11), RIM).flat();
    t.slab(&plan(c, a, b, 1.0), KOA).flat();
    // the light falls on the far half of the deck
    let far: Vec<P> = (plan(c, a, b, 0.86).into_iter().take(13))
        .chain([(c.0 + 0.94 * LONG * b, c.1), (c.0 + 0.94 * LONG * a, c.1)])
        .collect();
    t.slab(&far, KOA_HI).flat();
    if b > 0.56 {
        t.slab(&plan(c, 0.56, b, 1.0), PINK)
            .slab(&plan(c, 0.48, 0.56, 1.0), CREAM)
            .flat();
    }
    if a < -0.76 {
        t.slab(&plan(c, -0.76, -0.64, 1.0), PINK).flat();
    }
    let line = |u: f64| (c.0 + LONG * u, c.1 + 0.01);
    t.rod(line(0.9 * a), line(b.min(0.47)), 0.04, CREAM).flat();
}

/// A bare pink leg from the hip `p` to its foot, whose sole is at `q`, toes forward.
fn foot(t: &mut Tool, p: P, q: P) {
    t.taper(&[p, (q.0 - 0.06, q.1 + 0.24)], 0.20, 0.17, PINK);
    let at = |x: f64, y: f64| (q.0 + x, q.1 + y);
    t.slab(
        &[
            at(-0.30, 0.02),
            at(-0.32, 0.22),
            at(-0.18, 0.38),
            at(0.12, 0.38),
            at(0.42, 0.24),
            at(0.62, 0.16),
            at(0.62, -0.06),
            at(-0.10, -0.08),
        ],
        PINK,
    );
    for i in 0..3 {
        t.dot(at(0.32 + 0.19 * f64::from(i), 0.01), 0.125, ROSE);
    }
}

// ---- What lives in it

const CRAB: Col = hex(0xf0642e);
const CRAB_LO: Col = hex(0xb23a18);
const SHELL: Col = hex(0xf4d59a);
const WHORL: Col = hex(0xa8683a);

/// The hermit crab that lives round here, `k` of its size: its feet at `at`, looking `dir`; `steps` is where its legs
/// are in their walk, turns, and `look` how far its eyes are out, 0 to 1.
fn crab(fx: &mut Fx, at: P, h: f64, roll: f64, dir: f64, k: f64, steps: f64, look: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, h), roll).scaled(dir * k, k));
    for i in 0..4 {
        let x = -0.45 + 0.30 * f64::from(i);
        let step = 0.14 * sin(TAU * (steps + 0.5 * f64::from(i % 2)));
        t.taper(&[(x + 0.1, 0.36), (x - 0.06, 0.22), (x + step, 0.0)], 0.09, 0.06, CRAB_LO);
    }
    t.dot((-0.36, 0.64), 0.52, SHELL);
    let whorl: Vec<P> = (0..=14)
        .map(|i| {
            let u = f64::from(i) / 14.0;
            polar((-0.38, 0.64), 0.4 + 9.0 * u, 0.40 * (1.0 - u))
        })
        .collect();
    t.taper(&whorl, 0.05, 0.035, WHORL).flat();
    t.oval((0.26, 0.42), 0.48, 0.28, CRAB);
    for x in [0.16, 0.46] {
        let eye = (x + 0.04, 0.62 + 0.36 * look);
        t.taper(&[(x, 0.56), eye], 0.06, 0.06, CRAB_LO)
            .dot(eye, 0.17, FOAM)
            .dot((eye.0 + 0.05, eye.1), 0.085, PRINT);
    }
    // its big claw, open
    t.taper(&[(0.55, 0.36), (0.80, 0.44)], 0.09, 0.09, CRAB_LO)
        .slab(&[(0.74, 0.30), (1.16, 0.40), (0.92, 0.46), (1.12, 0.66), (0.76, 0.64)], CRAB);
    fx.tool(t);
}

/// A starfish round `at`, `r` out, turned by `turn`.
fn starfish(fx: &mut Fx, at: P, h: f64, r: f64, turn: f64) {
    if r < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, h), turn));
    for i in 0..5 {
        let an = 0.5 * PI + TAU * f64::from(i) / 5.0;
        t.taper(&[(0.0, 0.0), polar((0.0, 0.0), an, 0.86 * r)], 0.34 * r, 0.15 * r, STARFISH);
    }
    for i in 0..5 {
        let an = 0.5 * PI + TAU * f64::from(i) / 5.0;
        t.dot(polar((0.0, 0.0), an, 0.5 * r), 0.08 * r, CREAM).flat();
    }
    t.dot((0.0, 0.0), 0.1 * r, CREAM).flat();
    fx.tool(t);
}
const STARFISH: Col = hex(0xff7d5a);

// ---- The water

/// A breaker cut across, in its own height: its back from its foot up over the crest to the tip of its lip, and its
/// face from its foot in front up under the lip to that tip. First as a swell, then with its barrel open, then fallen.
const BACKS: [[P; 11]; 3] = [
    [
        (-1.05, 0.0),
        (-0.86, 0.07),
        (-0.66, 0.20),
        (-0.47, 0.40),
        (-0.29, 0.63),
        (-0.12, 0.83),
        (0.03, 0.95),
        (0.15, 1.0),
        (0.26, 0.98),
        (0.35, 0.91),
        (0.40, 0.80),
    ],
    [
        (-1.0, 0.0),
        (-0.80, 0.08),
        (-0.60, 0.24),
        (-0.40, 0.49),
        (-0.17, 0.77),
        (0.08, 0.95),
        (0.36, 1.01),
        (0.62, 0.93),
        (0.82, 0.75),
        (0.92, 0.53),
        (0.90, 0.32),
    ],
    [
        (-0.95, 0.0),
        (-0.72, 0.10),
        (-0.48, 0.24),
        (-0.22, 0.40),
        (0.05, 0.54),
        (0.33, 0.62),
        (0.62, 0.62),
        (0.88, 0.53),
        (1.08, 0.38),
        (1.20, 0.20),
        (1.20, 0.04),
    ],
];
const FACES: [[P; 11]; 3] = [
    [
        (1.0, 0.0),
        (0.80, 0.03),
        (0.65, 0.08),
        (0.53, 0.16),
        (0.45, 0.26),
        (0.40, 0.37),
        (0.37, 0.48),
        (0.36, 0.58),
        (0.36, 0.67),
        (0.38, 0.74),
        (0.40, 0.80),
    ],
    [
        (1.05, 0.0),
        (0.70, 0.03),
        (0.40, 0.09),
        (0.19, 0.22),
        (0.10, 0.40),
        (0.14, 0.58),
        (0.30, 0.71),
        (0.50, 0.73),
        (0.67, 0.64),
        (0.80, 0.50),
        (0.90, 0.32),
    ],
    [
        (1.30, 0.0),
        (0.98, 0.02),
        (0.68, 0.05),
        (0.44, 0.12),
        (0.33, 0.22),
        (0.39, 0.32),
        (0.55, 0.38),
        (0.76, 0.36),
        (0.95, 0.27),
        (1.08, 0.15),
        (1.20, 0.04),
    ],
];

/// A wave seen from the side, as it stands in a picture book.
struct Breaker {
    /// The point of the page its crest stands over, at its foot.
    at: P,
    /// Which way it runs, 1 to the right.
    dir: f64,
    /// How high it is.
    high: f64,
    /// 0 a swell, 1 with its barrel open, 2 fallen.
    curl: f64,
    /// What its foam and its notes go by, seconds.
    t: f64,
    seed: u64,
    /// The colours of its body, its upper half, and the light in its lip.
    cols: [Col; 3],
}

impl Breaker {
    /// The point `i` of its two sides as it is now.
    fn sides(&self) -> (Vec<P>, Vec<P>) {
        let c = self.curl.clamp(0.0, 2.0);
        let (k, u) = if c < 1.0 { (0, c) } else { (1, c - 1.0) };
        let mixed = |all: &[[P; 11]; 3]| -> Vec<P> {
            let pts: Vec<P> = (0..11).map(|i| along(all[k][i], all[k + 1][i], u)).collect();
            let high = |p: P| (p.0 * self.high, p.1 * self.high);
            smooth(&pts, 3).into_iter().map(high).collect()
        };
        (mixed(&BACKS), mixed(&FACES))
    }

    fn draw(&self, fx: &mut Fx) {
        if self.high < 0.15 {
            return;
        }
        let (back, face) = self.sides();
        let n = back.len().min(face.len());
        let place = Place::facing(up(self.at, LOW), 0.0).scaled(self.dir, 1.0);
        let mut t = Tool::new(place);
        // from the line `a` to the line `b` of its body (0 its face, 1 its back), from the point `from` on
        let line = |k: f64| -> Vec<P> { (0..n).map(|i| along(face[i], back[i], k)).collect() };
        let strip = |a: f64, b: f64, from: usize| -> Vec<P> {
            let (p, q) = (line(a), line(b));
            p[from..].iter().copied().chain(q[from..].iter().rev().copied()).collect()
        };
        let [body, upper, light] = self.cols;
        t.slab(&strip(0.0, 1.0, 0), body);
        t.slab(&strip(0.42, 1.0, n / 4), upper).flat();
        t.slab(&strip(0.55, 1.0, n * 6 / 11), light).flat();
        // the staff's five lines run up its face
        for k in 1..=5 {
            let pts = line(0.06 + 0.155 * f64::from(k));
            let r = (0.014 * self.high).max(0.045);
            t.taper(&pts[1..n - 1], r, 0.7 * r, GLINT).flat();
        }
        self.foam(&mut t, &back, &face, n);
        fx.tool(t);
    }

    /// Lumps of foam along its lip and claws at its tip, white water at its foot, and two notes it has washed off the
    /// staff.
    fn foam(&self, t: &mut Tool, back: &[P], face: &[P], n: usize) {
        let h = self.high;
        let open = self.curl.min(1.0);
        let lump = |i: u64| 0.8 + 0.5 * rnd(self.seed, i) + 0.10 * sin(self.t * 9.0 + 2.1 * i as f64);
        for i in 0..2u64 {
            let u = (0.33 * i as f64 + 0.42 * self.t).fract();
            let k = 0.24 + 0.36 * i as f64;
            let (p, q) = along_path(&(0..n).map(|j| along(face[j], back[j], k)).collect::<Vec<_>>(), 0.12 + 0.7 * u);
            let r = 0.062 * h * bump(u).sqrt();
            t.taper(&[p, polar(p, q + 0.5 * PI, 3.6 * r)], 0.28 * r, 0.28 * r, PRINT).flat();
            t.dot(p, r, PRINT);
        }
        let tip = back[n - 1];
        for i in 0..4u64 {
            let x = tip.0 + h * (0.06 - 0.09 * i as f64);
            let y = tip.1 + h * (0.055 * i as f64 + 0.03);
            let long = h * (0.13 + 0.08 * rnd(self.seed, 40 + i)) * open;
            t.taper(&[(x, y), (x + 0.2 * long, y - long)], 0.055 * h, 0.02 * h, FOAM);
        }
        for i in (0..12u64).rev() {
            let at = back[(n - 1).saturating_sub(i as usize * n / 26)];
            t.dot(at, 0.075 * h * lump(i) * (1.0 - 0.05 * i as f64), FOAM);
        }
        for i in 0..13u64 {
            let x = lerp(back[0].0, face[0].0, i as f64 / 12.0);
            let up = 0.05 * h * rnd(self.seed, 60 + i);
            t.dot((x, up - 0.02 * h), 0.085 * h * lump(20 + i) * (0.55 + 0.45 * bump(i as f64 / 12.0)), FOAM);
        }
    }
}

/// The water of the sea.
const SEA: [Col; 3] = [BODY, TEAL, THIN];

// ---- Surf's up

/// The beats: its board slaps down, the wave takes it, it hangs in the lip for a moment, it is down again, and home.
const BOARDS: f64 = -3.5;
const GOES: f64 = -3.0;
const HANGS: f64 = -1.0;
const LANDS: f64 = 1.0;
const HOME: f64 = 3.2;

/// How high the wave is on the ride.
const HIGH_AS: f64 = 4.2;

fn surfs_up(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let hit = s.blows.iter().find(|b| b.kind == HitKind::Own);
    let foe = hit.map_or(shot.at(1.0).0, |b| b.at);
    let dir = if foe.0 >= s.me.0 { 1.0 } else { -1.0 };
    // where it is as its nose goes into the glass
    let mut there = Rider::on((0.0, 0.0), dir);
    there.pitch = 0.16;
    there.legs = 0.25;
    let nose = there.nose();
    let rim = (foe.0 - 0.93 * dir, foe.1 + 0.34);
    there.at = (rim.0 - nose.0, rim.1 - nose.1);
    let way = |u: f64| {
        let (p, end) = (shot.at(u).0, shot.at(1.0).0);
        let k = eio(u);
        (p.0 + k * (there.at.0 - end.0), p.1 + k * (there.at.1 - end.1))
    };
    let far = 0.56 * eio(s.on(GOES, HANGS)) + 0.44 * ei(s.on(HANGS, 0.0));
    let mut r = Rider::on(way(far), dir);
    // the wave: up out of the staff, a notch a beat, and over
    let grows = 0.38 * pop(s.on(GOES - 0.2, GOES + 0.35))
        + 0.30 * pop(s.on(-2.0, -1.6))
        + 0.32 * pop(s.on(-1.0, -0.6));
    let falls = s.on(0.0, 1.2);
    if grows > 0.0 && falls < 1.0 {
        let high = HIGH_AS * grows * (1.0 - ei(falls));
        let foot = (r.at.0 + dir * (2.6 * eo(falls) - 0.42 * HIGH_AS * grows), r.at.1 + 2.0);
        fx.ridge(&[(foot.0, foot.1 - 3.0), (foot.0, foot.1 + 1.5)], 1.6, 0.25 * grows);
        fx.stain().oval(foot, 1.1 * high, 0.24 * high, 0.0, BODY, 0.5);
        Breaker {
            at: foot,
            dir,
            high,
            curl: 0.15 + 0.35 * eio(s.on(-2.0, -1.6)) + 0.5 * eio(s.on(-1.0, -0.5)) + eo(s.on(0.0, 0.45)),
            t: s.t,
            seed: s.seed,
            cols: SEA,
        }
        .draw(fx);
    }
    let stands = (s.me.0, s.me.1 - 0.9);
    // where it comes down again: beside the one it hit, where one can see it
    let back = if left_by(s) == Left::Soles {
        (there.at.0 - 0.2 * dir, there.at.1 + 0.8)
    } else {
        (there.at.0 - 2.4 * dir, there.at.1 + 0.4)
    };
    if s.b < GOES {
        // it hops, two feet come out, and a board slaps down under them
        r.at = along(s.me, stands, eo(s.on(-4.0, -3.7)));
        r.lift = 2.0 * bump(s.on(-4.0, BOARDS));
        r.legs = lerp(-0.7, 0.45, eo(s.on(-3.95, -3.7))) - 0.28 * fade(s.since(BOARDS), 0.25);
        r.left = if s.b < BOARDS { 0.0 } else { 1.0 };
        let comes = s.on(-3.95, BOARDS);
        if comes < 1.0 {
            let mut t = Tool::new(Place::facing(up(stands, LOW + 0.4), 0.9 * dir * (1.0 - comes)).scaled(dir, 1.0));
            board(&mut t, (0.2 - 9.0 * (1.0 - eo(comes)), -1.57 + 1.5 * bump(comes)), 1.0);
            fx.tool(t);
        }
        fx.dust((stands.0, stands.1 + 1.6), 2.4, s.since(BOARDS) / 0.4, s.seed + 3);
    } else if s.b < 0.0 {
        r.pitch = 0.28 * bump(s.on(GOES, -1.6)) - 0.2 * bump(s.on(-1.9, -0.6)) + 0.16 * s.on(-0.6, 0.0);
        r.legs = 0.45 - 0.2 * s.on(HANGS, 0.0);
    } else if s.b < LANDS {
        // over it goes, once round in the air
        let u = s.on(0.05, LANDS);
        r.at = along(there.at, back, eo(u));
        r.lift = 4.0 * bump(u);
        r.pitch = 0.16 * (1.0 - u) + TAU * eio(u);
        r.legs = 0.25;
    } else {
        let starts = if left_by(s) == Left::Soles { UPRIGHT } else { LANDS };
        let u = s.on(starts + 0.1, HOME);
        r.at = along(back, stands, eio(u));
        if s.b < starts {
            // head first: two soles look out of the foam, and the board comes down on them
            let down = (back.0, back.1 + 0.7);
            r.at = down;
            r.left = 0.0;
            r.pitch = PI + 0.12 * sin(s.t * 9.0);
            r.kick = 0.24 * sin(s.t * 21.0);
            r.legs = 0.2 - 0.5 * fade(s.since(BONK), 0.35);
            let falls = s.on(LANDS - 0.3, BONK);
            let after = s.on(BONK, starts);
            let high = if s.b < BONK { 5.0 * (1.0 - ei(falls)) } else { 1.2 * bump(after) };
            let at = (down.0 - 2.4 * dir * eo(after), down.1 - 1.75 - 0.6 * high + 2.4 * ei(after));
            let mut t = Tool::new(Place::facing(up(at, MID + high), dir * (0.2 + 5.5 * (1.0 - falls) - 0.9 * after)).scaled(dir, 1.0));
            board(&mut t, (0.0, 0.0), 1.0);
            fx.tool(t);
        } else {
            // and home on what runs back
            r.dir = -dir;
            r.pitch = 0.10 * sin(s.t * 6.0) * (1.0 - u);
            r.legs = 0.45 - 0.25 * fade(s.since(starts), 0.25);
            let small = 1.7 * bump(u).sqrt();
            fx.stain()
                .oval((r.at.0 + 1.2 * dir, r.at.1 + 1.9), 1.1 * small, 0.26 * small, 0.0, BODY, 0.45);
            Breaker {
                at: (r.at.0 + 1.5 * dir, r.at.1 + 1.95),
                dir: -dir,
                high: small,
                curl: 0.4,
                t: s.t,
                seed: s.seed + 9,
                cols: SEA,
            }
            .draw(fx);
        }
        // it hops down on its mat, the board slides away
        let off = s.on(HOME + 0.1, HOME + 0.6);
        if off > 0.0 {
            r.left = 0.0;
            r.at = along(stands, s.me, ei(off));
            r.legs = lerp(0.45, -0.7, off);
            let mut t = Tool::new(Place::facing(up(stands, LOW), 0.0).scaled(-dir, 1.0));
            board(&mut t, (0.2 - 5.0 * ei(off), -1.57), 1.0);
            t.shrink(1.0 - ei(off));
            fx.tool(t);
        }
    }
    r.draw(fx, s);
    if left_by(s) == Left::Soles && s.b >= LANDS - 0.1 && s.b < UPRIGHT + 0.4 {
        // the foam it stands in, up to its neck
        let at = (back.0, back.1 + 0.8);
        let k = pop(s.on(LANDS - 0.1, LANDS + 0.1)) * (1.0 - ei(s.on(UPRIGHT, UPRIGHT + 0.4)));
        let mut t = Tool::new(Place::facing(up(at, MID + 0.3), 0.0));
        for i in 0..9u64 {
            let x = -1.7 + 0.42 * i as f64;
            let r = 0.36 + 0.16 * rnd(s.seed, 80 + i) + 0.05 * sin(s.t * 8.0 + i as f64);
            t.dot((x, -0.55 + 0.35 * rnd(s.seed, 90 + i)), k * r, FOAM);
        }
        fx.tool(t);
    }
    if let Some(b) = hit.filter(|b| b.landed()) {
        fx.star(up(rim, LOW + 0.2), 1.7, s.col, b.now, s.seed + 5);
        breaks(fx, s, b);
        if !b.popped && !b.shielded {
            leaves_behind(fx, s, b, dir);
        }
    }
}

/// When the board comes down on its soles, and when it is the right way up again.
const BONK: f64 = 1.5;
const UPRIGHT: f64 = 2.1;

/// What the foam leaves behind: another thing from time to time.
#[derive(Clone, Copy, PartialEq)]
enum Left {
    Crab,
    Star,
    Soles,
}

fn left_by(s: &Strike) -> Left {
    match s.seed % 3 {
        0 => Left::Crab,
        1 => Left::Soles,
        _ => Left::Star,
    }
}

/// The crab sits on the glass it was washed on, looks round, and has somewhere to be; the starfish holds on for a while.
fn leaves_behind(fx: &mut Fx, s: &Strike, b: &Blow, dir: f64) {
    let comes = s.on(0.25, 0.9);
    if comes <= 0.0 {
        return;
    }
    match left_by(s) {
        Left::Crab => {
            let sits = (b.at.0 + 0.1 * dir, b.at.1 - 0.62);
            let goes = s.on(2.6, 4.2);
            let at = if comes < 1.0 {
                (lerp(b.at.0 - 3.0 * dir, sits.0, comes), sits.1 - 2.6 * bump(comes))
            } else {
                // it walks down over the rim and off, sideways, as they do
                (sits.0 + 9.0 * dir * ei(goes), sits.1 + 2.2 * eo(seg(goes, 0.0, 0.5)))
            };
            let roll = 4.0 * (1.0 - comes) * -dir;
            // (it looks this way and that on the beats)
            let way = if (1.4..2.0).contains(&s.b) { -dir } else { dir };
            let look = 0.35 + 0.65 * eio(s.on(1.0, 1.25));
            crab(fx, at, MID + 0.6, roll, way, 1.0 - ei(s.on(3.8, 4.3)), 3.2 * s.t * goes.min(0.2) * 5.0, look);
        }
        Left::Star => {
            let slides = ei(s.on(1.4, 3.4));
            let at = if comes < 1.0 {
                (lerp(b.at.0 - 3.0 * dir, b.at.0, comes), b.at.1 - 0.3 - 2.4 * bump(comes))
            } else {
                (b.at.0, b.at.1 - 0.3 + 1.9 * slides)
            };
            starfish(fx, at, MID + 0.5, 0.92 * (1.0 - ei(s.on(3.8, 4.3))), 7.0 * (1.0 - comes) + 0.4 * slides);
        }
        Left::Soles => {}
    }
}

/// The wave falls on the ball it hit: a crown of water, foam round its mat, and a line of foam running out as far as
/// the blast does.
fn breaks(fx: &mut Fx, s: &Strike, b: &Blow) {
    fx.crown(up(b.at, LOW), 3.0, seg(b.now, 0.0, 0.75), WATER, s.seed + 1);
    fx.splash(up(polar(b.at, b.way + PI, 1.0), MID), None, b.now, 0.8, 10, 8.0, WATER, s.seed + 2);
    let u = s.on(0.0, 1.0);
    if u > 0.0 && u < 1.0 {
        let r = 1.2 + (s.reach - 1.2).max(1.5) * eo(u);
        fx.paper()
            .ring(b.at, r, 0.28 * (1.0 - u), INK, 0.6)
            .ring(b.at, r, 0.2 * (1.0 - u), FOAM, 1.0);
    }
}
