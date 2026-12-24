//! UKULELE's show ([`Show`]): its four attacks as Bar Fight's page draws them. As in Boxing it surfs everything, on two
//! bare feet; what it stands on is another thing each time.
//!
//! - Ordinary, Surf's up (wave, area (small)): the page's staff rears up as a breaker and carries it over; the nose of
//!   its board goes into the enemy's glass, and the wave falls on both. The foam leaves the enemy as something else each
//!   time: in a pink flamingo for a swim ring, whose plug then goes; on the board, which it has stolen, while the
//!   Ukulele stands on its head in the foam; or in a sand castle with a pennant, which it shakes off.
//! - LV2 FACEPALM (area): a palm tree on an island of sand; it hauls the crown back by the leash of its board, a beat a
//!   notch, and lets go: on the way over the crown becomes a hand. Coconuts for whoever stands near, the last one for
//!   itself. The print of its leaf stays, seven narrow blades.
//! - LV3 FLOOR IS LAVA (two shots): the page between the two glows, the enemy hops on a rock; the board burns away
//!   under its feet, so it leaps on to the enemy and surfs that for two beats, a figure of eight over the lava with the
//!   second blow in its middle. A crab takes the stump. Black crust stays, with a seedling in it.
//! - LOW HANG TEN (wave): the sea goes out, further than it should, and the enemies roll off their mats to look: one puts a
//!   shell on, one pokes a starfish. Behind them stands the giant, with the Ukulele in its barrel, ten toes over the nose.
//!   An old boot comes down last, the shells stay on for good, and as the ripple comes once more they all jump.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, Kept, LOW, MID, Place, Pose, Show, Strike, Tool, WHITE, Wants, blob, grow,
    hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(surfs_up).hit(SPLASH).keeps(souvenir),
    lv2: Act::new(facepalm).marks(hand_print).hit(SLAP).keeps(souvenir),
    lv3: Act::new(floor_is_lava).marks(cooled).hit(STOMP).keeps(souvenir),
    low: Act::new(hang_ten)
        .marks(tide_mark)
        .hit(SPLASH)
        .keeps(souvenir)
        .camera(Wants::Foes(3.2), -3.8, 1.0),
    ..Show::STUB
};

/// The star is the board's nose's, where that goes in; water, no dust.
const SPLASH: Hit = Hit {
    star: 0.0,
    light: 0.4,
    dust: 0.0,
    ..Hit::FULL
};

/// Leaves, not dust; the star is under the hand.
const SLAP: Hit = Hit {
    star: 0.9,
    light: 0.6,
    dust: 0.3,
    ..Hit::FULL
};

/// Two feet from above.
const STOMP: Hit = Hit {
    star: 0.8,
    light: 0.5,
    dust: 0.0,
    ..Hit::FULL
};

/// Ukulele pink, its light and its shade; koa wood, its rail, and the pale stringer down its middle.
const PINK: Col = hex(0xff8ab2);
const ROSE: Col = hex(0xffc4d8);
const KOA: Col = hex(0xcf7c36);
const KOA_HI: Col = hex(0xf0a350);
const RIM: Col = hex(0x6b3316);
const CREAM: Col = hex(0xffe296);
const CHAR: Col = hex(0x2a1512);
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
    /// It stands on something that is drawn over the page's things: another ball.
    over: bool,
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
            over: false,
        }
    }

    fn place(&self) -> Place {
        let k = 1.0 + 0.075 * self.lift;
        let h = if self.over { MID + 0.3 } else { LOW + 0.4 };
        Place::facing(up(self.at, h), -self.pitch * self.dir).scaled(self.dir * k, k)
    }

    /// The middle of the board's deck, on its own page.
    fn deck(&self) -> P {
        (0.2 * self.left - 1.75 * self.toes, -1.12 - self.legs)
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
        if self.toes > 0.9 {
            // ten toes over the nose, for all to see
            for (hip, x) in [(-0.30, -0.66), (0.42, 0.66)] {
                let sole = (c.0 + LONG - 0.35 + x, c.1 + 0.26);
                t.taper(&[(hip, -0.8), (sole.0, sole.1 + 0.2)], 0.22, 0.20, PINK);
                t.oval((sole.0, sole.1), 0.66, 0.30, PINK);
                for i in 0..5 {
                    let u = f64::from(i) - 2.0;
                    t.dot((sole.0 + 0.25 * u, sole.1 - 0.30 + 0.035 * u * u), 0.165, ROSE);
                }
            }
            fx.tool(t);
            self.pose(fx, s);
            return;
        }
        let apart = if self.left > 0.0 { self.left.max(0.42) } else { 1.0 };
        for (hip, x, kick) in [(-0.42, -0.72, self.kick), (0.40, 0.42, -self.kick)] {
            foot(&mut t, (hip, -0.8), (apart * x + 0.30 * self.toes, c.1 + 0.05 + kick));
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

/// A koa longboard with a pink nose, the middle of its deck at `c`. `left` of it is still there: it burns from its tail
/// on, and its nose is the last to go.
fn board(t: &mut Tool, c: P, left: f64) {
    if left < 0.04 {
        return;
    }
    let c = (c.0 - LONG * (1.0 - left), c.1);
    let (a, b) = (1.0 - 2.0 * left, 1.0);
    let lower = |by: f64| -> Vec<P> { plan(c, a, b, 1.0).iter().map(|p| (p.0, p.1 - by)).collect() };
    t.slab(&lower(0.11), RIM).flat();
    t.slab(&plan(c, a, b, 1.0), KOA).flat();
    // the light falls on the far half of the deck
    let far: Vec<P> = (plan(c, a, b, 0.86).into_iter().take(13))
        .chain([(c.0 + 0.94 * LONG, c.1), (c.0 + LONG * (a + 0.06), c.1)])
        .collect();
    t.slab(&far, KOA_HI).flat();
    t.slab(&plan(c, a.max(0.56), b, 1.0), PINK);
    if a < 0.48 {
        t.slab(&plan(c, 0.48, 0.56, 1.0), CREAM).flat();
        let line = |u: f64| (c.0 + LONG * u, c.1 + 0.01);
        t.rod(line(a + 0.1), line(0.47), 0.04, CREAM).flat();
    }
    if a < -0.76 {
        t.slab(&plan(c, -0.76, -0.64, 1.0), PINK).flat();
    }
    if left < 0.98 {
        t.slab(&plan(c, a, a + 0.07, 1.0), CHAR).flat();
    }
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
#[allow(clippy::too_many_arguments)] // where it is, and what it is up to
fn crab(fx: &mut Fx, at: P, h: f64, roll: f64, dir: f64, k: f64, steps: f64, look: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, h), roll).scaled(dir * k, k));
    for i in 0..4 {
        let x = -0.45 + 0.30 * f64::from(i);
        let step = 0.14 * sin(TAU * (steps + 0.5 * f64::from(i % 2)));
        t.taper(
            &[(x + 0.1, 0.36), (x - 0.06, 0.22), (x + step, 0.0)],
            0.09,
            0.06,
            CRAB_LO,
        );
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
    t.taper(&[(0.55, 0.36), (0.80, 0.44)], 0.09, 0.09, CRAB_LO).slab(
        &[(0.74, 0.30), (1.16, 0.40), (0.92, 0.46), (1.12, 0.66), (0.76, 0.64)],
        CRAB,
    );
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
        t.taper(
            &[(0.0, 0.0), polar((0.0, 0.0), an, 0.86 * r)],
            0.34 * r,
            0.15 * r,
            STARFISH,
        );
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
    /// The colours of its body, its upper half, the light in its lip, the lines up its face, and its foam.
    cols: [Col; 5],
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
            p[from..]
                .iter()
                .copied()
                .chain(q[from..].iter().rev().copied())
                .collect()
        };
        let [body, upper, light, lines, _] = self.cols;
        if self.high > BIG {
            // one looks into its barrel: the dark far wall of it, with the water running round
            let tip = back[n - 1];
            let (foot, inner) = ((1.3 * self.high, 0.0), (0.62 * self.high, 0.02 * self.high));
            let edge: Vec<P> = (0..=16)
                .map(|i| curve_at(tip, inner, foot, f64::from(i) / 16.0))
                .collect();
            let mut wall: Vec<P> = face[2..].to_vec();
            wall.extend(&edge);
            t.slab(&wall, DEEP).flat();
            for k in 1..=5 {
                let pts: Vec<P> = (2..n)
                    .map(|i| {
                        let u = f64::from(i as u32) / f64::from(n as u32 - 1);
                        along(face[i], along_path(&edge, 1.0 - u).0, 0.17 * f64::from(k))
                    })
                    .collect();
                t.taper(&pts, 0.012 * self.high, 0.004 * self.high, mix(DEEP, body, 0.75))
                    .flat();
            }
        }
        t.slab(&strip(0.0, 1.0, 0), body);
        t.slab(&strip(0.42, 1.0, n / 4), upper).flat();
        t.slab(&strip(0.55, 1.0, n * 6 / 11), light).flat();
        // the staff's five lines run up its face
        let (many, apart) = if self.high > BIG { (9, 0.094) } else { (5, 0.155) };
        for k in 1..=many {
            let pts = line(0.06 + apart * f64::from(k));
            let r = (0.07 * apart * self.high).max(0.045);
            t.taper(&pts[1..n - 1], r, 0.7 * r, lines).flat();
        }
        self.foam(&mut t, &back, &face, n);
        fx.tool(t);
    }

    /// Lumps of foam along its lip and claws at its tip, white water at its foot, and two notes it has washed off the
    /// staff.
    fn foam(&self, t: &mut Tool, back: &[P], face: &[P], n: usize) {
        let h = self.high;
        let [.., foam] = self.cols;
        let open = self.curl.min(1.0);
        let lump = |i: u64| 0.8 + 0.5 * rnd(self.seed, i) + 0.10 * sin(self.t * 9.0 + 2.1 * i as f64);
        for i in 0..2u64 {
            let u = (0.33 * i as f64 + 0.42 * self.t).fract();
            let k = 0.24 + 0.36 * i as f64;
            let (p, q) = along_path(
                &(0..n).map(|j| along(face[j], back[j], k)).collect::<Vec<_>>(),
                0.12 + 0.7 * u,
            );
            let r = 0.062 * h * bump(u).sqrt();
            t.taper(&[p, polar(p, q + 0.5 * PI, 3.6 * r)], 0.28 * r, 0.28 * r, PRINT)
                .flat();
            t.dot(p, r, PRINT);
        }
        // claws hang from its lip, on a giant all along it
        let (claws, starts, long) = if h > BIG { (15u64, 0.42, 0.55) } else { (4, 0.90, 1.0) };
        for i in 0..claws {
            let u = lerp(starts, 1.0, i as f64 / (claws - 1) as f64);
            let (p, a) = along_path(back, u);
            let long = long * h * (0.12 + 0.09 * rnd(self.seed, 40 + i)) * open;
            // (they hang the straighter down the nearer they are to the tip)
            let hangs = turn(a, -0.42 * PI, 0.35 + 0.4 * u);
            let reach = polar(p, hangs, long);
            t.taper(&[p, reach], 0.42 * long.min(0.13 * h), 0.13 * long.min(0.13 * h), foam);
            if h > BIG {
                let side = polar(polar(p, hangs, 0.3 * long), hangs + 0.75, 0.6 * long);
                t.taper(&[polar(p, hangs, 0.2 * long), side], 0.24 * long, 0.09 * long, foam);
            }
        }
        let (lumps, size, apart) = if h > BIG { (96u64, 0.021, 150) } else { (12, 0.075, 26) };
        for i in (0..lumps).rev() {
            let at = back[(n - 1).saturating_sub(i as usize * n / apart)];
            let stray = if h > BIG { 0.03 * h } else { 0.0 };
            let at = (
                at.0 + stray * (rnd(self.seed, 100 + i) - 0.5) * 2.0,
                at.1 + stray * (rnd(self.seed, 200 + i) - 0.5),
            );
            t.dot(at, size * h * lump(i) * (1.0 - 0.6 * i as f64 / lumps as f64), foam);
        }
        let (lumps, size, rows) = if h > BIG { (72, 0.022, 2.4) } else { (16, 0.078, 0.9) };
        for i in 0..lumps {
            let v = i as f64 / (lumps - 1) as f64;
            let x = lerp(0.88 * back[0].0, 0.86 * face[0].0, v);
            let up = rows * size * h * rnd(self.seed, 60 + i);
            t.dot(
                (x, up - 0.02 * h),
                size * h * lump(20 + i) * (0.7 + 0.35 * bump(v)),
                foam,
            );
        }
    }
}

/// From this height on a wave is a giant, and drawn with more to it.
const BIG: f64 = 8.0;

/// The water of the sea.
const SEA: [Col; 5] = [BODY, TEAL, THIN, GLINT, FOAM];

// ---- Surf's up

/// The beats: its board slaps down, the wave takes it, it hangs in the lip for a moment, it is down again, and home.
const BOARDS: f64 = -3.5;
const GOES: f64 = -3.0;
const HANGS: f64 = -1.0;
const LANDS: f64 = 1.0;
const HOME: f64 = 3.2;

/// How high the wave is on the ride.
const HIGH_AS: f64 = 4.2;

/// What the wave leaves behind: another thing each time.
#[derive(Clone, Copy, PartialEq)]
enum Left {
    /// The enemy sits in a blown-up flamingo, which loses its air.
    Flamingo,
    /// The enemy has the board and surfs on; its owner stands on its head in the foam.
    Thief,
    /// The enemy looks over the wall of a sand castle.
    Castle,
}

fn left_by(s: &Strike) -> Left {
    match s.nth % 3 {
        0 => Left::Flamingo,
        1 => Left::Thief,
        _ => Left::Castle,
    }
}

/// How long the thief rides, when the board is back on its owner's soles, and when that one is the right way up again.
const STEALS: (f64, f64) = (0.08, 1.8);
const BONK: f64 = 2.0;
const UPRIGHT: f64 = 2.45;

/// Where the thief is on its ride, from its own place: up with the wave and down again.
fn ridden_by(s: &Strike, dir: f64) -> P {
    let u = bump(s.on(STEALS.0, STEALS.1));
    (1.3 * dir * u, -1.5 * u)
}

fn surfs_up(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let hit = s.blows.iter().find(|b| b.kind == HitKind::Own);
    let foe = hit.map_or(shot.at(1.0).0, |b| b.at);
    let dir = if foe.0 >= s.me.0 { 1.0 } else { -1.0 };
    let leaves = hit.filter(|b| !b.shielded).map(|_| left_by(s));
    let stolen = leaves == Some(Left::Thief);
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
    // the wave: up out of the staff, a notch a beat, and over; with a thief on it, it runs on
    let grows = 0.38 * pop(s.on(GOES - 0.2, GOES + 0.35)) + 0.30 * pop(s.on(-2.0, -1.6)) + 0.32 * pop(s.on(-1.0, -0.6));
    let falls = if stolen { s.on(1.5, 2.4) } else { s.on(0.0, 1.2) };
    if grows > 0.0 && falls < 1.0 {
        let high = HIGH_AS * grows * (1.0 - ei(falls));
        let mut foot = (r.at.0 + dir * (2.6 * eo(falls) - 0.42 * HIGH_AS * grows), r.at.1 + 2.0);
        if stolen {
            let by = ridden_by(s, dir);
            let under = (foe.0 + by.0 + dir * (1.6 * eo(falls) - 1.6), foe.1 + 0.5 * by.1 + 1.9);
            foot = along(foot, under, eo(s.on(0.0, 0.6)));
        }
        fx.ridge(&[(foot.0, foot.1 - 3.0), (foot.0, foot.1 + 1.5)], 1.6, 0.25 * grows);
        fx.stain().oval(foot, 1.1 * high, 0.24 * high, 0.0, BODY, 0.5);
        let over = if stolen { s.on(1.4, 2.0) } else { s.on(0.0, 0.45) };
        Breaker {
            at: foot,
            dir,
            high,
            curl: 0.15 + 0.35 * eio(s.on(-2.0, -1.6)) + 0.5 * eio(s.on(-1.0, -0.5)) + eo(over),
            t: s.t,
            seed: s.seed,
            cols: SEA,
        }
        .draw(fx);
    }
    let stands = (s.me.0, s.me.1 - 0.9);
    // where it comes down again: beside the one it hit, where one can see it
    let back = if stolen {
        (there.at.0 - 0.5 * dir, there.at.1 + 0.9)
    } else {
        (there.at.0 - 2.4 * dir, there.at.1 + 0.4)
    };
    let starts = if stolen { UPRIGHT } else { LANDS };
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
    } else if stolen && s.b < starts {
        robbed(fx, s, &there, back, foe);
        return over_it(fx, s, hit, rim, dir);
    } else if s.b < LANDS {
        // over it goes, once round in the air
        let u = s.on(0.05, LANDS);
        r.at = along(there.at, back, eo(u));
        r.lift = 4.0 * bump(u);
        r.pitch = 0.16 * (1.0 - u) + TAU * eio(u);
        r.legs = 0.25;
    } else {
        // and home on what runs back
        let u = s.on(starts + 0.1, HOME);
        r.at = along(back, stands, eio(u));
        r.dir = -dir;
        r.pitch = 0.10 * sin(s.t * 6.0) * (1.0 - u);
        r.legs = 0.45 - 0.25 * fade(s.since(starts), 0.25);
        let small = 1.7 * bump(u).sqrt();
        fx.stain().oval(
            (r.at.0 + 1.2 * dir, r.at.1 + 1.9),
            1.1 * small,
            0.26 * small,
            0.0,
            BODY,
            0.45,
        );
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
    over_it(fx, s, hit, rim, dir);
}

/// The blow itself, and what the wave leaves behind.
fn over_it(fx: &mut Fx, s: &Strike, hit: Option<&Blow>, rim: P, dir: f64) {
    let Some(b) = hit.filter(|b| b.landed()) else { return };
    fx.star(up(rim, LOW + 0.2), 1.7, s.col, b.now, s.seed + 5);
    breaks(fx, s, b);
    if b.shielded {
        return;
    }
    match left_by(s) {
        Left::Flamingo => floats(fx, s, b),
        Left::Thief => rides(fx, s, b, dir),
        Left::Castle => besieged(fx, s, b),
    }
}

/// The thief on the board, in the barrel where its owner has just been. The ball that is gone leaves it empty.
fn rides(fx: &mut Fx, s: &Strike, b: &Blow, dir: f64) {
    if b.popped || s.b > STEALS.1 + 0.4 {
        return;
    }
    let by = ridden_by(s, dir);
    let on = s.on(STEALS.0, STEALS.1);
    // (it wobbles, finds its feet, and leans into it)
    let leans = 14.0 * sin(TAU * 1.5 * on) * (1.0 - on) - 10.0 * dir * bump(on);
    fx.pose(
        b.ball,
        Pose {
            off: by,
            roll: leans,
            lift: 1.2 * bump(s.on(0.05, 0.4)) + 1.6 * bump(s.on(1.55, 2.0)),
            ..Pose::REST
        },
    );
}

/// What becomes of the one whose board that was: head first into the foam, two legs kicking, till the board comes back.
fn robbed(fx: &mut Fx, s: &Strike, there: &Rider, back: P, foe: P) {
    let dir = there.dir;
    // its board goes on under the other one
    let deck = there.deck();
    let was = there.place().point(deck);
    let by = ridden_by(s, dir);
    let under = (foe.0 + by.0 + 0.15 * dir, foe.1 + by.1 + 1.25);
    let soles = (back.0 - 0.1 * dir, back.1 - 1.75);
    let (at, roll, h) = if s.b < STEALS.1 - 0.2 {
        let u = eo(s.on(0.02, 0.35));
        (
            along(was, under, u),
            -0.16 * dir * (1.0 - u) - 0.20 * dir * bump(s.on(0.2, 1.7)),
            LOW + 0.4,
        )
    } else if s.b < BONK {
        // it shoots out from under the thief, back to where it belongs
        let u = s.on(STEALS.1 - 0.2, BONK);
        let p = along((foe.0 + 0.15 * dir, foe.1 + 1.25), (soles.0, soles.1 - 0.2), u);
        ((p.0, p.1 - 1.6 * bump(u)), 6.0 * dir * (1.0 - u), MID + 0.6)
    } else {
        let u = s.on(BONK, UPRIGHT);
        (
            (soles.0, soles.1 - 1.4 * bump(u) + 3.2 * ei(u)),
            0.5 * dir * bump(u),
            MID + 0.2,
        )
    };
    let mut t = Tool::new(Place::facing(up(at, h), roll).scaled(dir, 1.0));
    board(&mut t, (0.0, 0.0), 1.0);
    fx.tool(t);
    if s.b >= BONK {
        fx.star(up(soles, LOW + 0.3), 1.2, FOAM, s.since(BONK), s.seed + 41);
    }
    // itself
    let flies = s.on(0.0, 0.5);
    if flies < 1.0 {
        let mut r = Rider::on(along(there.at, back, eo(flies)), dir);
        r.lift = 3.0 * bump(flies);
        r.pitch = 0.16 + (PI - 0.16) * eio(flies);
        r.left = 0.0;
        r.draw(fx, s);
        return;
    }
    let rises = ei(s.on(BONK + 0.1, UPRIGHT));
    fx.pose(
        s.who,
        Pose {
            off: (back.0 - s.me.0, back.1 - s.me.1 + 0.9 * (1.0 - rises)),
            size: if rises > 0.0 { 0.3 + 0.7 * rises } else { 0.01 },
            ..Pose::REST
        },
    );
    let line = (back.0, back.1 + 0.9);
    fx.stain().oval((line.0, line.1 + 0.2), 2.4, 0.7, 0.0, BODY, 0.6);
    fx.splash(up(line, MID), None, s.since(0.5), 0.6, 9, 7.0, WATER, s.seed + 21);
    let bonk = fade(s.since(BONK), 0.4);
    let up_to = (1.0 - rises) * eo(s.on(0.5, 0.8));
    if up_to > 0.05 {
        let mut t = Tool::new(Place::facing(up(line, MID + 0.3), PI + 0.10 * sin(s.t * 7.0)).scaled(-1.45 * dir, 1.45));
        for (hip, x, side) in [(-0.30, -0.62, 1.0), (0.34, 0.30, -1.0)] {
            let kick = 0.30 * side * sin(s.t * 19.0) * (1.0 - bonk);
            foot(&mut t, (hip, 0.4), (x, -1.55 * up_to + kick * up_to + 0.55 * bonk));
        }
        fx.tool(t);
    }
    foam_at(fx, line, s, 1.0 - rises);
}

/// A heap of foam that lies at `at`, `k` of its size.
fn foam_at(fx: &mut Fx, at: P, s: &Strike, k: f64) {
    let mut t = Tool::new(Place::facing(up(at, MID + 0.4), 0.0));
    for i in 0..9u64 {
        let x = -1.7 + 0.42 * i as f64;
        let r = 0.40 + 0.18 * rnd(s.seed, 80 + i) + 0.05 * sin(s.t * 8.0 + i as f64);
        t.dot((x, -0.25 + 0.35 * rnd(s.seed, 90 + i)), k * r, FOAM);
    }
    fx.tool(t);
}

// (the flamingo)

const FLAMINGO: Col = hex(0xff5c92);
const FLAMINGO_HI: Col = hex(0xffbdd2);
const FLAMINGO_LO: Col = hex(0xc92f68);
/// When it lets go of its air.
const LEAKS: f64 = 2.15;

/// The enemy in a blown-up flamingo: it fills in a moment, they bob, it looks about. Then it loses its air, and is off.
fn floats(fx: &mut Fx, s: &Strike, b: &Blow) {
    let fills = pop(s.on(0.12, 0.6));
    let goes = s.on(LEAKS, 3.7);
    let bobs = eio(s.on(0.4, 0.8)) * (1.0 - s.on(LEAKS - 0.1, LEAKS + 0.1));
    let roll = 9.0 * sin(PI * (s.b - 0.6)) * bobs;
    let lift = 0.5 * bobs * (0.5 + 0.5 * cos(TAU * s.b));
    if !b.popped && s.b > 0.1 {
        fx.pose(
            b.ball,
            Pose {
                lift: lift + 1.0 * bump(s.on(0.12, 0.5)),
                roll,
                ..Pose::REST
            },
        );
    }
    if fills <= 0.02 || goes >= 1.0 {
        return;
    }
    if goes <= 0.0 {
        // (it gives a start as the plug goes)
        let starts = s.on(LEAKS - 0.25, LEAKS);
        let k = fills * (1.0 + 0.05 * lift) * (1.0 - 0.10 * bump(starts));
        flamingo(fx, b.at, true, roll.to_radians(), (k, k), 1.0 - 0.35 * starts);
        return;
    }
    let way = [
        b.at,
        (b.at.0 + 1.7, b.at.1 - 2.0),
        (b.at.0 - 1.2, b.at.1 - 3.4),
        (b.at.0 - 3.4, b.at.1 - 1.0),
        (b.at.0 - 1.4, b.at.1 + 1.9),
        (b.at.0 + 1.6, b.at.1 + 2.6),
        (b.at.0 + 3.6, b.at.1 + 4.6),
    ];
    let way = smooth(&way, 6);
    let u = 0.25 * goes + 0.75 * goes * goes;
    for i in 1..7u64 {
        // the air it loses
        let past = u - 0.045 * i as f64;
        if past > 0.0 {
            fx.puff(
                up(along_path(&way, past).0, MID + 0.5),
                0.62 - 0.05 * i as f64,
                FOAM,
                0.12 * i as f64,
                s.seed + 30 + (24.0 * past) as u64,
            );
        }
    }
    let (at, _) = along_path(&way, u);
    let k = 1.0 - 0.72 * goes;
    flamingo(fx, at, false, 13.0 * goes, (k * (1.0 + 0.2 * sin(s.t * 40.0)), k), 0.2);
}

/// A swim ring with a flamingo's neck, `round` a ball at `at` or loose; `air` is how full its neck is.
fn flamingo(fx: &mut Fx, at: P, round: bool, roll: f64, k: (f64, f64), air: f64) {
    let ring = |a: f64| (1.62 * cos(a), -0.62 + 0.50 * sin(a));
    let half = |from: f64| -> Vec<P> { (0..=12).map(|i| ring(from + PI * f64::from(i) / 12.0)).collect() };
    let r = 0.50 * k.0.min(1.1);
    let back = Tool::new(Place::facing(up(at, if round { LOW + 0.2 } else { MID + 0.5 }), roll).scaled(k.0, k.1));
    let mut t = back;
    t.taper(&half(0.0), r, r, FLAMINGO_LO);
    fx.tool(t);
    let mut t = Tool::new(Place::facing(up(at, MID + 0.5), roll).scaled(k.0, k.1));
    // its tail
    for (x, y) in [(2.35, 0.55), (2.72, 0.18), (2.80, -0.28)] {
        t.taper(&[(1.65, -0.45), (x, y)], 0.34, 0.13, FLAMINGO);
    }
    t.taper(&half(PI), r, r, FLAMINGO);
    let shine: Vec<P> = (2..=6)
        .map(|i| ring(PI + PI * f64::from(i) / 12.0))
        .map(|p| (p.0, p.1 + 0.2))
        .collect();
    t.taper(&shine, 0.09, 0.05, FLAMINGO_HI).flat();
    // its neck, up in an S, or hanging down over the side
    let full = [
        (-1.66, -0.55),
        (-2.20, 0.25),
        (-2.10, 1.05),
        (-1.62, 1.65),
        (-1.62, 2.25),
        (-2.05, 2.55),
    ];
    let limp = [
        (-1.66, -0.55),
        (-2.25, 0.05),
        (-2.70, 0.0),
        (-2.95, -0.45),
        (-2.95, -0.95),
        (-3.05, -1.35),
    ];
    let neck: Vec<P> = (0..6).map(|i| along(limp[i], full[i], air)).collect();
    t.taper(&smooth(&neck, 4), 0.42, 0.30, FLAMINGO);
    let head = neck[5];
    let on = |x: f64, y: f64| (head.0 + x, head.1 + y);
    t.slab(
        &[
            on(-0.28, 0.24),
            on(-0.86, 0.10),
            on(-1.12, -0.30),
            on(-1.06, -0.72),
            on(-0.82, -0.62),
            on(-0.68, -0.24),
            on(-0.28, -0.22),
        ],
        FOAM,
    );
    t.slab(
        &[
            on(-1.04, -0.18),
            on(-1.12, -0.30),
            on(-1.06, -0.72),
            on(-0.82, -0.62),
            on(-0.72, -0.34),
        ],
        PRINT,
    )
    .flat();
    t.oval(on(-0.06, 0.02), 0.48, 0.42, FLAMINGO);
    t.dot(on(-0.12, 0.10), 0.17, FOAM).flat();
    t.dot(on(-0.17, 0.09), 0.09, PRINT).flat();
    fx.tool(t);
}

// (the sand castle)

const CASTLE: Col = hex(0xffe7ab);
const CASTLE_LO: Col = hex(0xd79f4c);
const GATE: Col = hex(0x5d3519);
/// When it falls to pieces.
const CRUMBLES: f64 = 2.5;

/// The enemy walled in: four walls and two towers of wet sand stand up round it, a pennant goes up; it shakes itself, and
/// that was the castle.
fn besieged(fx: &mut Fx, s: &Strike, b: &Blow) {
    let rises = pop(s.on(0.14, 0.55));
    let falls = s.on(CRUMBLES, 3.4);
    if rises <= 0.02 {
        return;
    }
    let shakes = bump(s.on(CRUMBLES - 0.45, CRUMBLES + 0.1)) * sin(s.t * 55.0);
    if !b.popped {
        // it looks over the wall, this way and that
        let looks = 0.35 * eio(s.on(0.55, 0.8)) * (1.0 - s.on(CRUMBLES - 0.5, CRUMBLES - 0.3));
        fx.pose(
            b.ball,
            Pose {
                off: (0.10 * shakes, -looks - 0.12 * sin(PI * s.b).abs()),
                roll: 7.0 * shakes + 12.0 * sin(PI * s.b) * looks,
                ..Pose::REST
            },
        );
    }
    let foot = (b.at.0 + 0.06 * shakes, b.at.1 + 1.85);
    let gone = 1.0 - ei(s.on(3.3, 4.2));
    let wide = eo(s.on(0.05, 0.4)) * gone;
    fx.paper()
        .oval(foot, 3.15 * wide, 0.82 * wide, 0.0, INK, 0.8)
        .oval(foot, 3.0 * wide, 0.70 * wide, 0.0, CASTLE_LO, 1.0)
        .oval((foot.0, foot.1 - 0.12), 2.6 * wide, 0.48 * wide, 0.0, CASTLE, 1.0);
    fx.chips(
        up(b.at, MID),
        None,
        s.since(CRUMBLES),
        0.8,
        14,
        6.0,
        CASTLE,
        s.seed + 51,
    );
    // it goes down into a heap
    let heap = eo(seg(falls, 0.08, 0.35)) * gone;
    if heap > 0.05 {
        let mut t = Tool::new(Place::facing(up(foot, MID + 0.3), 0.0).scaled(gone, heap));
        let edge = [
            (-2.6, -0.1),
            (-2.1, 0.42),
            (-1.3, 0.86),
            (-0.5, 0.62),
            (0.4, 0.84),
            (1.3, 0.62),
            (2.1, 0.40),
            (2.6, -0.1),
        ];
        t.slab(&smooth(&edge, 4), CASTLE);
        t.rod((-1.0, 0.45), (-2.1, 1.0), 0.07, RIM);
        t.slab(&[(-2.1, 1.05), (-1.55, 0.78), (-1.75, 0.20), (-2.35, 0.42)], FLAMINGO);
        t.dot((0.9, 0.32), 0.24, FLAMINGO);
        t.dot((0.9, 0.32), 0.10, CREAM).flat();
        fx.tool(t);
    }
    let k = (1.0 + 0.2 * eo(falls), rises * (1.0 - ei(seg(falls, 0.0, 0.32))) * gone);
    if k.1 < 0.12 {
        return;
    }
    // behind it two towers, and a pennant on one of them
    let mut t = Tool::new(Place::facing(up(foot, LOW + 0.1), 0.0).scaled(k.0, k.1));
    let flag = pop(s.on(0.75, 1.1));
    if flag > 0.05 {
        let pole = (-1.95, 3.35 + 1.05 * flag);
        let blows = 0.10 * sin(s.t * 13.0);
        t.rod((-1.95, 3.0), pole, 0.07, RIM);
        t.slab(
            &[
                (pole.0, pole.1),
                (pole.0 - 0.75 * flag, pole.1 - 0.18 + blows),
                (pole.0 - 1.35 * flag, pole.1 - 0.34 - blows),
                (pole.0 - 0.70 * flag, pole.1 - 0.50 + blows),
                (pole.0, pole.1 - 0.68),
            ],
            FLAMINGO,
        );
    }
    for x in [-1.95, 1.95] {
        t.slab(
            &[(x - 0.68, 0.0), (x + 0.68, 0.0), (x + 0.52, 2.7), (x - 0.52, 2.7)],
            CASTLE,
        );
        t.bar(x - 0.70, 2.62, x + 0.70, 2.95, CASTLE);
        for c in [-0.52, 0.0, 0.52] {
            t.bar(x + c - 0.17, 2.9, x + c + 0.17, 3.3, CASTLE);
        }
        t.slab(
            &[
                (x - 0.16, 1.85),
                (x + 0.16, 1.85),
                (x + 0.16, 2.2),
                (x, 2.36),
                (x - 0.16, 2.2),
            ],
            GATE,
        )
        .flat();
    }
    fx.tool(t);
    // before it the wall, with a gate and two shells
    let mut t = Tool::new(Place::facing(up(foot, MID + 0.3), 0.0).scaled(k.0, k.1));
    t.slab(&[(-2.05, -0.25), (2.05, -0.25), (1.95, 0.98), (-1.95, 0.98)], CASTLE);
    for i in 0..5 {
        let x = -1.6 + 0.8 * f64::from(i);
        t.bar(x - 0.24, 0.9, x + 0.24, 1.34, CASTLE);
    }
    t.slab(
        &[
            (-0.36, -0.25),
            (0.36, -0.25),
            (0.36, 0.32),
            (0.22, 0.58),
            (0.0, 0.68),
            (-0.22, 0.58),
            (-0.36, 0.32),
        ],
        GATE,
    )
    .flat();
    for x in [-1.18, 1.18] {
        t.dot((x, 0.35), 0.24, FLAMINGO);
        t.dot((x, 0.35), 0.10, CREAM).flat();
    }
    fx.tool(t);
}

/// The wave falls on the ball it hit: a crown of water, foam round its mat, and a line of foam running out as far as
/// the blast does. Before a castle it is all sand.
fn breaks(fx: &mut Fx, s: &Strike, b: &Blow) {
    let left = Some(left_by(s)).filter(|_| !b.shielded);
    let of = if left == Some(Left::Castle) { CASTLE } else { WATER };
    // (a thief is up and away before the water has settled)
    let lasts = if left == Some(Left::Thief) { 0.34 } else { 0.75 };
    fx.crown(up(b.at, LOW), 3.0, seg(b.now, 0.0, lasts), of, s.seed + 1);
    fx.splash(
        up(polar(b.at, b.way + PI, 1.0), MID),
        None,
        b.now,
        0.8,
        10,
        8.0,
        of,
        s.seed + 2,
    );
    let u = s.on(0.0, 1.0);
    if u > 0.0 && u < 1.0 {
        let r = 1.2 + (s.reach - 1.2).max(1.5) * eo(u);
        fx.paper()
            .ring(b.at, r, 0.28 * (1.0 - u), INK, 0.6)
            .ring(b.at, r, 0.2 * (1.0 - u), FOAM, 1.0);
    }
}

// ---- FACEPALM

const TRUNK: Col = hex(0xb4703c);
const TRUNK_LO: Col = hex(0x8a4f28);
const SAND: Col = hex(0xf2d488);
const LEAF: Col = hex(0x35a04a);
const LEAF_HI: Col = hex(0x74cf56);
const LEAF_LO: Col = hex(0x1c6e3c);
const HUSK: Col = hex(0x7d4a26);
const HUSK_LO: Col = hex(0x3a1e12);

/// The beats it hauls the tree back on, a notch each, and when it lets go.
const HAULS: [f64; 3] = [-3.0, -2.0, -1.0];
const LETS_GO: f64 = -0.5;
/// When the leash has it off its feet, when it sits down under the tree, and when the last coconut finds it there.
const YANKED: f64 = -0.3;
const SITS: f64 = 0.95;
const OWN: f64 = 3.0;
/// When the tree stands again, when it folds its fingers, and when it is gone.
const STANDS: f64 = 0.9;
const GREETS: f64 = 1.9;
const SINKS: f64 = 3.5;
/// How long its trunk is.
const TALL: f64 = 5.4;

/// How the crown is: 0 a palm tree's, 1 an open hand's.
#[derive(Clone, Copy)]
struct Crown {
    /// Where the trunk ends, and which way it points there.
    at: P,
    way: f64,
    hand: f64,
    /// How far the three middle fingers are folded, 0 to 1: at 1 it greets as surfers do.
    folds: f64,
    size: f64,
}

/// A palm leaf from `base`, setting out at the angle `an`, bending by `droop` over its length `long`, `wide` to each
/// side; the more `finger` it is, the smoother its edge and the rounder its tip.
#[allow(clippy::too_many_arguments)] // a leaf's own numbers
fn frond(t: &mut Tool, base: P, an: f64, droop: f64, long: f64, wide: f64, finger: f64, col: Col) {
    const N: i32 = 9;
    let mut rib = vec![base];
    for i in 0..N {
        let a = an + droop * (f64::from(i) + 0.5) / f64::from(N);
        let p = rib[i as usize];
        rib.push(polar(p, a, long / f64::from(N)));
    }
    // its edge is torn into teeth that point to its tip
    let side = |k: f64| -> Vec<P> {
        let mut out = Vec::new();
        for i in 0..N {
            let u = f64::from(i) / f64::from(N);
            let a = an + droop * u;
            let leaf = (1.0 - u * u * u) * (0.6 + 0.8 * u.min(0.5));
            let w = wide * lerp(leaf, (1.0 - u * u * u * u * u * u * u).sqrt(), finger);
            let p = rib[i as usize];
            out.push(off(p, a, 0.0, lerp(0.74, 0.88, finger) * k * w));
            out.push(off(p, a, 0.8 * long / f64::from(N), k * w));
        }
        out
    };
    let mut pts = side(1.0);
    pts.push(rib[N as usize]);
    pts.extend(side(-1.0).into_iter().rev());
    t.slab(&pts, col);
    t.taper(&rib[1..N as usize], 0.06, 0.03, LEAF_HI).flat();
}

impl Crown {
    /// Its parts, on the page itself.
    fn draw(&self, t: &mut Tool, dir: f64) {
        let (h, k) = (self.hand, self.size);
        let at = |x: f64, y: f64| off(self.at, self.way, k * x, k * y * dir);
        // the ones at the back, which a hand has no use for
        if h < 1.0 {
            for (an, droop) in [(-2.35, -0.9), (2.35, 0.9), (0.5, 0.7), (-0.5, -0.7)] {
                let long = 2.0 * k * (1.0 - h);
                frond(
                    t,
                    self.at,
                    self.way + dir * an,
                    dir * droop,
                    long,
                    0.42 * k * (1.0 - h),
                    0.0,
                    LEAF_LO,
                );
            }
        }
        // the hand's own middle, which is no part of a tree
        if h > 0.0 {
            let m = |x: f64, y: f64| at(h * x, h * y);
            t.slab(
                &[
                    m(-0.15, -0.36),
                    m(0.35, -0.78),
                    m(1.15, -0.86),
                    m(1.35, -0.40),
                    m(1.35, 0.40),
                    m(1.15, 0.86),
                    m(0.40, 0.72),
                    m(-0.15, 0.36),
                ],
                LEAF,
            );
            // (two creases)
            t.taper(&[m(0.98, -0.62), m(0.74, -0.1), m(0.86, 0.46)], 0.05, 0.05, LEAF_LO)
                .flat();
            t.taper(&[m(0.72, -0.60), m(0.50, -0.1), m(0.12, 0.12)], 0.05, 0.05, LEAF_LO)
                .flat();
        }
        // five leaves, five fingers: the thumb first
        let tree = [(-1.75, -1.15), (-0.95, -0.85), (0.0, 0.25), (0.95, 0.85), (1.75, 1.15)];
        let hand = [
            (-1.2, 0.5, 1.5),
            (-0.34, 0.0, 1.7),
            (-0.10, 0.0, 2.0),
            (0.14, 0.0, 1.9),
            (0.42, 0.0, 1.5),
        ];
        let roots = [(0.45, -0.62), (1.08, -0.68), (1.22, -0.23), (1.20, 0.24), (1.04, 0.70)];
        for i in 0..5 {
            let (a, d) = (lerp(tree[i].0, hand[i].0, h), lerp(tree[i].1, hand[i].1, h));
            let fold = if (1..4).contains(&i) {
                self.folds
            } else {
                -0.22 * self.folds
            };
            let long = lerp(2.45, hand[i].2, h) * (1.0 - 0.72 * fold.max(0.0)) * (1.0 - 0.6 * fold.min(0.0));
            let a = a + if i == 0 {
                -0.35 * self.folds
            } else if i == 4 {
                0.45 * self.folds
            } else {
                0.0
            };
            let base = at(h * roots[i].0, h * roots[i].1);
            frond(
                t,
                base,
                self.way + dir * a,
                dir * d,
                k * long,
                lerp(0.46, 0.33, h) * k,
                h,
                LEAF,
            );
        }
    }

    /// The outline of its hand, for its shadow and its print.
    fn shape(&self, dir: f64) -> Vec<Vec<P>> {
        let k = self.size;
        let at = |x: f64, y: f64| off(self.at, self.way, k * x, k * y * dir);
        let bar = |p: P, a: f64, long: f64, w: f64| -> Vec<P> {
            let an = self.way + dir * a;
            let q = polar(p, an, k * long);
            let mut out = vec![off(p, an, 0.0, k * w), off(q, an, -0.25 * k, 0.9 * k * w)];
            out.extend([off(q, an, 0.0, 0.4 * k * w), off(q, an, 0.0, -0.4 * k * w)]);
            out.extend([off(q, an, -0.25 * k, -0.9 * k * w), off(p, an, 0.0, -k * w)]);
            out
        };
        vec![
            vec![
                at(-0.1, -0.3),
                at(0.35, -0.7),
                at(1.2, -0.8),
                at(1.3, 0.0),
                at(1.2, 0.8),
                at(0.4, 0.65),
                at(-0.1, 0.3),
            ],
            bar(at(0.42, -0.55), -1.02, 1.35, 0.24),
            bar(at(1.05, -0.55), -0.30, 1.7, 0.23),
            bar(at(1.15, -0.18), -0.09, 1.95, 0.23),
            bar(at(1.15, 0.22), 0.11, 1.85, 0.23),
            bar(at(1.05, 0.58), 0.33, 1.45, 0.22),
        ]
    }
}

/// A coconut round `at`, turned by `turn`: its three dark dots are a startled face.
fn coconut(fx: &mut Fx, at: P, h: f64, turn: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, h), turn).scaled(k, k));
    t.dot((0.0, 0.0), 0.54, HUSK);
    for (x, y, r) in [(-0.2, 0.16, 0.10), (0.2, 0.16, 0.10), (0.0, -0.16, 0.13)] {
        t.dot((x, y), r, HUSK_LO).flat();
    }
    fx.tool(t);
}

/// A coconut on its way from `from` down on the ball at `at`, where it lands `age` seconds from now or ago after
/// `flies` seconds in the air; it jumps off to one side and lies there.
#[allow(clippy::too_many_arguments)] // a throw's own numbers
fn falls_on(fx: &mut Fx, s: &Strike, from: P, at: P, age: f64, flies: f64, side: f64, seed: u64) {
    if age < -flies {
        return;
    }
    let head = (at.0, at.1 - 0.55);
    if age < 0.0 {
        let u = 1.0 + age / flies;
        fx.paper().disc(at, 0.4 + 0.6 * u, INK, 0.3 * u);
        coconut(
            fx,
            along(from, head, u),
            MID + 0.6 + 2.6 * bump(u.sqrt()),
            side * 6.0 * (1.0 - u),
            1.0,
        );
        return;
    }
    let u = seg(age, 0.0, 1.5 * s.beat);
    let far = 2.7 + 0.8 * rnd(seed, 3);
    let hop = if u < 0.6 {
        2.4 * bump(u / 0.6)
    } else {
        0.6 * bump((u - 0.6) / 0.4)
    };
    let p = (
        head.0 + side * far * eo(u),
        head.1 + 2.0 * u - 0.8 * bump(seg(u, 0.0, 0.6)),
    );
    let h = 0.3 + hop.max(MID * (1.0 - seg(u, 0.1, 0.5)));
    coconut(fx, p, h, side * 9.0 * eo(u), 1.0 - ei(s.on(3.7, 4.3)));
}

/// Where its foot is, for the ball at `e`, and where its crown is when it stands, is hauled back, and slaps.
struct Palm {
    foot: P,
    stands: P,
    hauled: P,
    slaps: P,
}

impl Palm {
    fn by(e: P, dir: f64) -> Palm {
        let foot = (e.0 - 4.1 * dir, e.1 + 2.7);
        Palm {
            foot,
            stands: (foot.0, foot.1 - TALL),
            hauled: (foot.0 - 4.0 * dir, foot.1 - 2.0),
            slaps: (e.0 - 2.75 * dir, e.1 - 1.15),
        }
    }

    /// The trunk's line to a crown at `c`: up out of the ground, then over.
    fn trunk(&self, c: P, grown: f64) -> Vec<P> {
        let up = (self.foot.0, self.foot.1 - 0.72 * TALL * grown);
        curve(self.foot, up, c, 12)
    }

    fn slap(&self, e: P) -> Crown {
        Crown {
            at: self.slaps,
            way: angle(self.slaps, (e.0, e.1 - 0.1)),
            hand: 1.0,
            folds: 0.0,
            size: 1.0,
        }
    }
}

fn facepalm(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let hit = s.blows.iter().find(|b| b.kind == HitKind::Own);
    let e = hit.map_or(shot.at(1.0).0, |b| b.at);
    let dir = if e.0 >= s.me.0 { 1.0 } else { -1.0 };
    let palm = Palm::by(e, dir);
    // where the crown is
    let grown = pop(s.on(-4.0, -3.5)) * (1.0 - ei(s.on(SINKS, SINKS + 0.6)));
    let notch: f64 = HAULS.iter().map(|&b| pop(s.on(b, b + 0.3))).sum::<f64>() / 3.0;
    let top = (palm.stands.0, palm.foot.1 - TALL * grown);
    let (c, hand, folds) = if s.b < LETS_GO {
        let c = curve_at(top, (palm.foot.0 - 3.0 * dir, palm.stands.1 + 0.3), palm.hauled, notch);
        (c, 0.35 * s.on(-2.0, LETS_GO), 0.0)
    } else if s.b < 0.0 {
        let u = ei(s.on(LETS_GO, 0.0));
        let over = (palm.foot.0 - 0.8 * dir, palm.stands.1 - 2.6);
        (curve_at(palm.hauled, over, palm.slaps, u), 0.35 + 0.65 * u, 0.0)
    } else {
        let sways = 1.5 * dir * ring(s.since(STANDS), 2.6, 1.2);
        let greets = 0.55 * sin(TAU * (s.b - GREETS)) * bump(s.on(GREETS, SINKS));
        let c = along(palm.slaps, (top.0 + sways + greets, top.1), eio(s.on(0.4, STANDS)));
        (c, 1.0, pop(s.on(GREETS - 0.35, GREETS)))
    };
    let trunk = palm.trunk(c, grown.max(0.01));
    let n = trunk.len();
    let mut way = angle(trunk[n - 3], trunk[n - 1]);
    if s.b >= LETS_GO && s.b < STANDS {
        let u = if s.b < 0.0 {
            ei(s.on(LETS_GO, 0.0))
        } else {
            1.0 - eio(s.on(0.4, STANDS))
        };
        way = turn(way, palm.slap(e).way, u);
    }
    // its shadow lies on the enemy already: a hand
    let locks = s.on(-2.6, -1.0) * (1.0 - s.on(-0.1, 0.1));
    if locks > 0.0 {
        for part in in_its_palm(e, dir, 2.3 - 0.8 * locks).shape(dir) {
            fx.paper().poly(&part, INK, 0.30 * locks);
        }
    }
    let over = s.b >= -0.25 && s.b < 0.6;
    let mut t = Tool::new(Place::page(LOW - 0.1));
    // (the island it grows on)
    t.oval(
        (palm.foot.0, palm.foot.1 + 0.12),
        1.55 * grown.min(1.0),
        0.52 * grown.min(1.0),
        SAND,
    );
    t.taper(&trunk, 0.44, 0.27, TRUNK);
    for i in (1..n - 1).step_by(2) {
        let a = angle(trunk[i - 1], trunk[i + 1]);
        let r = lerp(0.44, 0.27, i as f64 / n as f64);
        t.taper(
            &[off(trunk[i], a, 0.0, 0.9 * r), off(trunk[i], a, 0.0, -0.9 * r)],
            0.045,
            0.045,
            TRUNK_LO,
        )
        .flat();
    }
    fx.tool(t);
    let crown = Crown {
        at: c,
        way,
        hand,
        folds,
        size: grown.clamp(0.0, 1.1),
    };
    let h = if over { MID + 0.5 } else { LOW + 0.1 };
    let mut t = Tool::new(Place::page(h));
    crown.draw(&mut t, dir);
    // two coconuts hang where the leaves begin, until the slap throws them off
    if s.b < 0.0 {
        for y in [-0.34, 0.34] {
            t.dot(off(c, way, 0.05, y), 0.34 * crown.size, HUSK);
        }
    }
    if crown.size > 0.05 {
        fx.tool(t);
    }
    if s.b < -3.3 {
        fx.dust(palm.foot, 1.6, s.since(-4.0) / 0.5, s.seed + 1);
        fx.cracks(palm.foot, 1.5, 7, s.on(-4.0, -3.7), 0.8, s.seed);
    }
    if s.b >= LETS_GO && s.b < 0.0 {
        let u = s.on(LETS_GO, 0.0);
        fx.blade(
            up(palm.foot, LOW),
            TALL + 1.2,
            -0.5 * PI - 1.1 * dir,
            -0.5 * PI + dir * (-1.1 + 1.6 * u),
            1.5,
            FOAM,
            0.55,
        );
    }
    // it hauls at its leash, further back each time
    let hauls_at = (s.me.0 - 1.35 * dir * notch, s.me.1 - 0.9);
    let mut r = Rider::on(along(s.me, hauls_at, eo(s.on(-3.95, -3.6))), dir);
    if s.b < LETS_GO {
        let tug = HAULS.iter().map(|&b| fade(s.since(b), 0.3)).fold(0.0, f64::max);
        r.legs = lerp(-0.7, 0.45, eo(s.on(-3.95, -3.6))) - 0.2 * tug;
        r.left = pop(s.on(-3.9, -3.5));
        r.pitch = 0.12 + 0.15 * notch + 0.16 * tug;
    } else {
        // and it has forgotten whose foot the leash is tied to
        let sits = (palm.foot.0 - 1.5 * dir, palm.foot.1 - 0.95);
        r.left = 0.0;
        let u = s.on(YANKED, SITS);
        r.at = along(hauls_at, sits, eio(u));
        r.lift = 3.4 * bump(u);
        r.pitch = 0.27 * (1.0 - u) - TAU * eio(u);
        r.kick = 0.26 * sin(s.t * 30.0) * bump(u);
        r.legs = lerp(0.45, -0.05, u);
        fx.dust((sits.0, sits.1 + 1.0), 1.8, s.since(SITS) / 0.45, s.seed + 6);
        let hurt = s.since(OWN);
        let squash = -0.25 * fade(s.since(SITS), 0.35) - 0.34 * fade(hurt, 0.45);
        fx.pose(
            s.who,
            Pose {
                squash,
                way: 0.5 * PI,
                ..Pose::REST
            },
        );
        let runs = s.on(OWN + 0.35, 4.3);
        if runs > 0.0 {
            r.at = along(sits, s.me, eio(runs));
            r.dir = -dir;
            r.legs = lerp(0.35, -0.7, ei(runs));
            r.kick = 0.24 * sin(s.t * 40.0);
        }
        if s.b >= SITS {
            falls_on(fx, s, c, sits, hurt, 0.7 * s.beat, -dir, s.seed + 71);
        }
        // its board stays where it was
        let mut t = Tool::new(Place::facing(up(hauls_at, LOW), 0.0).scaled(dir, 1.0));
        board(&mut t, (0.2, -1.6), 1.0);
        t.shrink(1.0 - ei(s.on(0.6, 1.4)));
        fx.tool(t);
    }
    let ankle = Place::facing(up(r.at, 0.0), -r.pitch * r.dir).point((0.5 * r.dir, -1.0 - r.legs));
    let out = eo(s.on(-3.5, -3.05));
    let slack = s.on(SITS, SITS + 0.6);
    if out > 0.0 && slack < 1.0 {
        let q = along(ankle, c, out * (1.0 - ei(slack)));
        let sag = 1.6 * (1.0 - s.on(-3.1, -2.8)) * bump(out)
            + 0.8 * s.on(LETS_GO, YANKED) * (1.0 - s.on(YANKED, 0.0))
            + slack;
        let mid = (0.5 * (ankle.0 + q.0), 0.5 * (ankle.1 + q.1) + sag);
        let line: Vec<(P, f64)> = curve(ankle, mid, q, 10).into_iter().map(|p| (p, 0.12)).collect();
        fx.pipe(LOW + 0.2, &line, PINK, 0.2);
        if out >= 1.0 && s.b < SITS {
            // it goes round the crown twice
            let mut t = Tool::new(Place::page(LOW + 0.25));
            for x in [-0.16, 0.12] {
                t.taper(&[off(c, way, x, 0.42), off(c, way, x, -0.42)], 0.11, 0.11, PINK);
            }
            fx.tool(t);
        }
    }
    r.draw(fx, s);
    // the slap
    if let Some(b) = hit.filter(|_| s.b < 0.0 && s.b > -2.2) {
        let shakes = 0.07 * s.on(-2.2, -1.0) * sin(s.t * 60.0);
        fx.pose(
            b.ball,
            Pose {
                off: (shakes, 0.0),
                ..Pose::REST
            },
        );
    }
    fx.scraps(up(e, MID + 1.0), s.now, 1.4, 16, 8.0, LEAF, s.seed + 4);
    for (i, b) in s.blows.iter().enumerate() {
        let own = b.kind == HitKind::Own;
        if (own && b.slot > 0) || b.kind == HitKind::Ring {
            let side = if b.at.0 + 0.3 * rnd(s.seed, 20 + i as u64) >= e.0 {
                1.0
            } else {
                -1.0
            };
            let flies = 0.5 * b.slot as f64 * s.beat;
            let side = if own { dir } else { side };
            falls_on(fx, s, palm.slaps, b.at, b.age, flies, side, s.seed + 30 + i as u64);
        }
    }
}

/// An open hand of the size `size` flat on the page, the ball at `e` in the middle of its palm: the shadow that lies on
/// it before, and the print it stands in after.
fn in_its_palm(e: P, dir: f64, size: f64) -> Crown {
    let way = if dir > 0.0 { 0.42 } else { PI - 0.42 };
    Crown {
        at: polar(e, way, -0.75 * size),
        way,
        hand: 1.0,
        folds: 0.0,
        size,
    }
}

/// The point `u` along the bent line from `a` by `b` to `c`.
fn curve_at(a: P, b: P, c: P, u: f64) -> P {
    along(along(a, b, u), along(b, c, u), u)
}

/// What it leaves where it slapped: the print of its leaf, seven narrow blades from one stalk (no hand has seven).
fn hand_print(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.iter().find(|b| b.kind == HitKind::Own) else {
        return;
    };
    let dir = if b.at.0 >= s.me.0 { 1.0 } else { -1.0 };
    let a = 0.55 * eo(s.now / 0.15);
    let palm = in_its_palm(b.at, dir, 1.5);
    let mut pen = fx.stain();
    pen.stroke(&[polar(palm.at, palm.way, -1.5), palm.at], 0.12, 0.2, LEAF_LO, a);
    for i in -3..=3 {
        let k = f64::from(i) / 3.0;
        let long = 3.5 - 1.1 * k * k;
        let bends = 0.35 * k;
        // its middle line, and how wide it is along it: a blade, pointed at both ends
        let rib: Vec<(P, f64, f64)> = (0..=8)
            .map(|j| {
                let u = f64::from(j) / 8.0;
                let an = palm.way + 1.25 * k + bends * u;
                (
                    polar(palm.at, an, 0.3 + long * u),
                    an,
                    0.27 * bump(0.06 + 0.94 * u.sqrt()),
                )
            })
            .collect();
        let side = |x: f64| rib.iter().map(move |&(p, an, w)| off(p, an, 0.0, x * w));
        let blade: Vec<P> = side(1.0).chain(side(-1.0).rev()).collect();
        pen.poly(&blade, LEAF_LO, a);
    }
}

// ---- FLOOR IS LAVA

const EMBER: Col = hex(0xc92f0c);
const LAVA: Col = hex(0xff7a1a);
const MOLTEN: Col = hex(0xffd84a);
const CRUST: Col = hex(0x43363d);
const STONE: Col = hex(0x54495a);
const STEAM: Col = hex(0xe8eef4);
/// Lava has another body: dark red, glowing toward its lip, and it spits instead of foaming.
const MAGMA: [Col; 5] = [hex(0x4a1c1a), EMBER, LAVA, MOLTEN, LAVA];

/// The beats its board is a piece shorter on, and how much is left of it from then on.
const BURNS: [(f64, f64); 3] = [(-2.5, 0.72), (-1.75, 0.46), (-1.0, 0.24)];
/// When it leaves what is left of its board, when it has ridden the enemy round the lake's end, when round the other way as
/// well (a figure of eight, the second blow in its middle), and how long after its ride the lake is black.
const LEAPS: f64 = -0.5;
const ROUND: f64 = 1.0;
const EIGHT: f64 = 2.0;
const COOLS: f64 = 0.9;
/// Half how far out it rides it, and how high.
const ROUND_R: f64 = 1.9;
const ROUND_H: f64 = 1.5;

/// Till when it rides the enemy: till the second blow, if that pops it.
fn rides_till(s: &Strike, hit: Option<&Blow>) -> f64 {
    let pops = hit.is_some_and(|b| s.blows.iter().any(|w| w.ball == b.ball && w.popped));
    if pops { ROUND } else { EIGHT }
}

/// Where the enemy is, from the lake's end, at the beat `b` of its ride: round the lake's end, then up its stream.
fn ridden(b: f64, dir: f64) -> P {
    let far = if b < ROUND { ROUND_R } else { -0.85 * ROUND_R };
    (far * dir * (1.0 - cos(TAU * b)), -ROUND_H * sin(TAU * b))
}

/// The lake: where it comes from and the ball in the middle of its end.
struct Lake {
    from: P,
    e: P,
    dir: f64,
    seed: u64,
}

impl Lake {
    fn of(s: &Strike) -> Option<(Lake, Option<&Blow>)> {
        let shot = s.shots.first()?;
        let hit = s.blows.iter().find(|b| b.kind == HitKind::Own);
        let e = hit.map_or(shot.at(1.0).0, |b| b.at);
        let dir = if e.0 >= s.me.0 { 1.0 } else { -1.0 };
        let lake = Lake {
            from: s.me,
            e,
            dir,
            seed: s.seed,
        };
        Some((lake, hit))
    }

    /// Its shapes, `open` (0 to 1) of the way there, `more` wider all round: where it wells up, its stream, its round end.
    fn shapes(&self, open: f64, more: f64) -> [Vec<P>; 3] {
        const N: i32 = 12;
        let far = seg(open, 0.0, 0.7);
        let way = angle(self.from, self.e);
        let side = |k: f64| {
            move |i: i32| {
                let u = f64::from(i) / f64::from(N);
                let p = along(self.from, self.e, far * u);
                let w = 1.15 + 0.55 * rnd(self.seed, 300 + i as u64 + if k > 0.0 { 40 } else { 0 });
                off(p, way, 0.0, k * (w * (1.0 - 0.4 * (1.0 - u)) + more))
            }
        };
        let mut stream: Vec<P> = (0..=N).map(side(1.0)).collect();
        stream.extend((0..=N).rev().map(side(-1.0)));
        let r = (4.1 * pop(seg(open, 0.55, 1.0)) + more).max(0.0);
        let c = (self.e.0 + 0.9 * self.dir, self.e.1);
        let round = blob(c, r, 0.28, self.seed)
            .into_iter()
            .map(|p| (p.0, lerp(c.1, p.1, 0.78)))
            .collect();
        let well = blob(
            self.from,
            (2.3 * pop(seg(open, 0.0, 0.3)) + more).max(0.0),
            0.3,
            self.seed + 1,
        );
        [well, stream, round]
    }

    /// The black crust it cools down to, `a` strong.
    fn crust(&self, fx: &mut Fx, open: f64, a: f64) {
        for shape in self.shapes(open, 0.24) {
            fx.paper().poly(&shape, INK, a);
        }
        for shape in self.shapes(open, 0.0) {
            fx.paper().poly(&shape, CRUST, a);
        }
    }

    /// Its cracks once it is hard, `hot` still glowing.
    fn seams(&self, fx: &mut Fx, hot: f64, a: f64) {
        let col = mix(STONE, MOLTEN, hot);
        for i in 0..9u64 {
            let an = TAU * (i as f64 + 0.5 * rnd(self.seed, 340 + i)) / 9.0;
            let at = |r: f64, by: f64| {
                let p = polar((0.0, 0.0), an + by, r);
                (self.e.0 + 0.9 * self.dir + p.0, self.e.1 + 0.78 * p.1)
            };
            let bend = 0.5 * (rnd(self.seed, 360 + i) - 0.5);
            let pts = [at(1.2, 0.0), at(2.1, bend), at(2.9, bend - 0.2), at(3.7, bend + 0.1)];
            fx.paper().stroke(&pts, 0.09, 0.05, col, a);
            fx.paper().line(at(2.1, bend), at(2.5, bend + 0.42), 0.06, col, a);
        }
    }

    /// The glow on it: `hot` 1 all of it, 0 none.
    fn glows(&self, fx: &mut Fx, open: f64, hot: f64, t: f64) {
        if hot <= 0.0 {
            return;
        }
        for shape in self.shapes(open, -0.06) {
            fx.paper().poly(&shape, EMBER, hot);
        }
        for shape in self.shapes(open, -0.42) {
            fx.paper().poly(&shape, LAVA, hot);
        }
        // it shines by itself, all round the rock and up its stream
        let [_, stream, mut round] = self.shapes(open, -0.55);
        let cut = |p: &P| dist(*p, self.e) > 2.9 && dist(*p, self.from) > 2.0;
        let stream: Vec<P> = stream.into_iter().filter(cut).collect();
        if stream.len() > 2 {
            fx.light().poly(&stream, LAVA, 0.7 * hot);
        }
        if open > 0.8 {
            let rock = self.stone(2.45, -0.18, 1.0);
            // (one line round both: out along the lake's shore, in to the rock, round that, and back)
            round.push(round[0]);
            round.extend(rock.iter().rev());
            round.push(rock[rock.len() - 1]);
            fx.light().poly(&round, LAVA, 0.7 * hot * seg(open, 0.8, 1.0));
        }
        // bright flecks that drift along with it
        let way = angle(self.from, self.e);
        for i in 0..18u64 {
            let u = (rnd(self.seed, 380 + i) + 0.22 * t).fract();
            let on_way = i < 8;
            let (p, long) = if on_way {
                let across = 1.6 * (rnd(self.seed, 400 + i) - 0.5);
                (off(along(self.from, self.e, 0.72 * u), way, 0.0, across), 0.7)
            } else {
                let an = TAU * (rnd(self.seed, 420 + i) + 0.12 * t);
                let p = polar((0.0, 0.0), an, 2.1 + 1.5 * rnd(self.seed, 440 + i));
                ((self.e.0 + 0.9 * self.dir + p.0, self.e.1 + 0.74 * p.1), 0.55)
            };
            let shown = if on_way {
                seg(open, 0.72 * 0.7 * u, 0.72 * 0.7 * u + 0.1)
            } else {
                seg(open, 0.85, 1.0)
            };
            let long = long * bump(u) * shown;
            fx.light().line((p.0 - long, p.1), (p.0 + long, p.1), 0.13, MOLTEN, hot);
        }
    }

    /// The rock the struck ball stands on, `k` of it over the lava.
    fn rock(&self, fx: &mut Fx, k: f64) {
        if k <= 0.0 {
            return;
        }
        fx.paper()
            .poly(&self.stone(2.45, -0.18, k), INK, 1.0)
            .poly(&self.stone(2.3, -0.1, k), CRUST, 1.0)
            .poly(&self.stone(2.1, 0.12, k), STONE, 1.0);
    }

    /// Its outline, `r` out and `up` the screen.
    fn stone(&self, r: f64, up: f64, k: f64) -> Vec<P> {
        (0..9u64)
            .map(|i| {
                let an = TAU * i as f64 / 9.0;
                let r = r * (0.92 + 0.16 * rnd(self.seed, 460 + i));
                (self.e.0 + r * k * cos(an), self.e.1 + 0.9 * r * k * sin(an) - up)
            })
            .collect()
    }
}

/// Little flames round `at`, `k` high.
fn flames(fx: &mut Fx, at: P, h: f64, k: f64, t: f64, seed: u64) {
    if k < 0.05 {
        return;
    }
    let mut f = Tool::new(Place::facing(up(at, h), 0.0));
    for (size, col) in [(1.0, EMBER), (0.72, LAVA), (0.42, MOLTEN)] {
        for i in 0..3u64 {
            let x = (i as f64 - 1.0) * 0.26 * k;
            let tall = k
                * size
                * (0.75
                    + 0.35 * sin(t * (17.0 + 5.0 * rnd(seed, i)) + 2.0 * i as f64)
                    + if i == 1 { 0.45 } else { 0.0 });
            f.slab(
                &[
                    (x - 0.22 * k * size, -0.1),
                    (x + 0.22 * k * size, -0.1),
                    (x + 0.1 * k * size, 0.5 * tall),
                    (x, tall),
                ],
                col,
            )
            .flat();
        }
    }
    fx.tool(f);
}

fn floor_is_lava(fx: &mut Fx, s: &Strike) {
    let Some((lake, hit)) = Lake::of(s) else { return };
    let (e, dir) = (lake.e, lake.dir);
    let open = eio(s.on(-3.95, -2.9));
    let till = rides_till(s, hit);
    let cool = eio(s.on(till, till + COOLS));
    fx.dim(0.2 * s.on(-4.0, -2.4) * (1.0 - s.on(till, till + 1.6)));
    if s.b < 0.0 {
        lake.crust(fx, open, 1.0);
    }
    lake.glows(fx, open, 1.0 - cool, s.t);
    lake.rock(fx, eo(s.on(-3.2, -2.7)));
    fx.lit(up(e, 1.6), MOLTEN, 0.8 * open * (1.0 - cool), 6.0);
    // the enemy hops from foot to foot: it is hot down there
    let rides = hit.is_some_and(|b| !b.popped);
    if let Some(b) = hit.filter(|_| s.b < 0.0 && s.b > -3.0) {
        let hop = (2.0 * s.b).rem_euclid(1.0);
        let k = s.on(-3.0, -2.6);
        fx.pose(
            b.ball,
            Pose {
                off: (
                    0.22 * k
                        * if (2.0 * s.b).floor().rem_euclid(2.0) < 1.0 {
                            1.0
                        } else {
                            -1.0
                        },
                    -0.3 * k * bump(hop),
                ),
                lift: 1.5 * k * bump(hop),
                roll: 14.0
                    * k
                    * bump(hop)
                    * if (2.0 * s.b).floor().rem_euclid(2.0) < 1.0 {
                        1.0
                    } else {
                        -1.0
                    },
                squash: -0.16 * k * fade(hop, 0.25),
                way: 0.5 * PI,
                ..Pose::REST
            },
        );
        for i in 0..2u64 {
            let u = (hop + 0.5 * i as f64).fract();
            let x = if i == 0 { -0.9 } else { 0.9 };
            fx.puff(up((e.0 + x, e.1 + 1.1 - 1.3 * u), 0.6), 0.42, STEAM, u, s.seed + 50 + i);
        }
    }
    // it comes on a fat red wave, on less and less of a board
    let shore = (e.0 - 3.4 * dir, e.1 - 0.9);
    let starts = (s.me.0, s.me.1 - 0.9);
    let far = eio(s.on(-3.2, -0.7));
    let bends = |u: f64| {
        let p = along(starts, shore, u);
        (p.0, p.1 + 0.5 * sin(TAU * 1.5 * u) * (1.0 - u))
    };
    let mut r = Rider::on(bends(far), dir);
    r.left = 1.0;
    for (b, left) in BURNS {
        r.left = lerp(r.left, left, pop(s.on(b, b + 0.2)));
    }
    let wave = pop(s.on(-3.4, -2.8)) * (1.0 - ei(s.on(-0.5, 0.4)));
    if wave > 0.0 {
        Breaker {
            at: (bends(far).0 - 1.5 * dir, bends(far).1 + 2.1),
            dir,
            high: 3.0 * wave,
            curl: 0.45 + 0.1 * sin(s.t * 5.0),
            t: 0.6 * s.t,
            seed: s.seed + 3,
            cols: MAGMA,
        }
        .draw(fx);
    }
    if s.b < -3.3 {
        r.at = along(s.me, starts, eo(s.on(-3.95, -3.6)));
        r.legs = lerp(-0.7, 0.45, eo(s.on(-3.95, -3.6)));
        r.left = pop(s.on(-3.9, -3.5));
        fx.cracks(s.me, 3.0, 9, s.on(-4.0, -3.6), 0.9, s.seed + 8);
    }
    // where the enemy is while it is ridden, and how far round it is
    let u = s.b.clamp(0.0, till);
    let out = ridden(u, dir);
    let on_it = |r: &Rider| (e.0 + out.0, e.1 + out.1 - 2.0 - r.legs);
    if s.b < LEAPS {
        r.pitch = 0.10 * sin(s.t * 7.0);
        // it looks at what is left of it
        let looks = s.on(-1.0, -0.8) * (1.0 - s.on(-0.7, LEAPS));
        r.pitch -= 0.35 * looks;
        r.legs += 0.12 * looks;
    } else if s.b < 0.0 {
        let v = s.on(LEAPS, 0.0);
        let from = r.at;
        r.legs = 0.35 - 0.25 * bump(v);
        let to = on_it(&r);
        r.at = along(from, to, v);
        r.at.1 -= 1.6 * bump(v);
        r.lift = 2.6 * bump(v);
        r.left = 0.0;
        r.over = true;
    } else if rides && s.b < till {
        r.left = 0.0;
        r.legs = 0.22;
        r.at = on_it(&r);
        r.over = true;
        r.pitch = 0.32 * sin(TAU * u + 0.6);
        if let Some(b) = hit {
            fx.pose(
                b.ball,
                Pose {
                    off: out,
                    roll: -dir * 24.0 * sin(TAU * u),
                    squash: -0.12 * bump(u.fract()),
                    way: 0.5 * PI,
                    ..Pose::REST
                },
            );
            let at = (e.0 + out.0, e.1 + out.1 + 1.0);
            fx.splash(
                up(at, LOW),
                Some(PI * 0.5 + 0.8 * dir),
                0.12 + 0.1 * (s.t * 9.0).fract(),
                0.5,
                6,
                6.0,
                MOLTEN,
                s.seed + (s.t * 9.0) as u64,
            );
            for i in 0..5 {
                let p = ridden((u - 0.05 * f64::from(i)).max(0.0), dir);
                let p = (e.0 + p.0, e.1 + p.1 + 0.9);
                fx.paper().disc(p, 0.8 - 0.12 * f64::from(i), MOLTEN, 0.8);
            }
        }
    } else {
        // and now the floor is hot for it too: home, on tiptoe, hop, hop, hop
        r.left = 0.0;
        let lands = (e.0 - 2.9 * dir, e.1 + 0.3);
        let from = if rides { (e.0, e.1 - 2.2) } else { on_it(&r) };
        let down = if rides { till + 0.45 } else { 1.5 };
        let v = s.on(if rides { till } else { 0.0 }, down);
        if v < 1.0 {
            r.at = along(from, lands, v);
            r.lift = 2.2 * bump(v);
            r.kick = 0.2 * sin(s.t * 26.0);
        } else {
            const HOPS: f64 = 5.0;
            let w = s.on(down, 4.2);
            let hop = (HOPS * w).fract();
            let n = (HOPS * w).floor();
            r.at = along(lands, s.me, (n + eio(hop)) / HOPS);
            r.at.1 -= 0.5 * bump(hop);
            r.lift = 1.3 * bump(hop);
            r.dir = -dir;
            r.legs = lerp(0.4, -0.7, s.on(3.8, 4.2));
            r.kick = 0.26 * if n as i64 % 2 == 0 { 1.0 } else { -1.0 };
            r.pitch = 0.16 * if n as i64 % 2 == 0 { 1.0 } else { -1.0 };
            if w < 1.0 {
                let left_at = along(lands, s.me, n / HOPS);
                fx.puff(
                    up((left_at.0, left_at.1 + 1.4 - 0.8 * hop), 0.5),
                    0.5,
                    STEAM,
                    hop,
                    s.seed + 60 + n as u64,
                );
            }
        }
    }
    r.draw(fx, s);
    if r.left > 0.0 && r.left < 0.98 {
        let c = r.deck();
        let tail = r.place().point((c.0 - LONG * r.left, c.1 + 0.1));
        flames(fx, tail, LOW + 0.5, 0.85, s.t, s.seed);
    }
    // steam as it goes black
    for i in 0..9u64 {
        let u = seg(s.since(till) - 0.05 * i as f64, 0.0, 0.9);
        let an = TAU * i as f64 / 9.0;
        let p = (e.0 + 0.9 * dir + 3.2 * cos(an), e.1 + 2.4 * sin(an) - 1.6 * u);
        if u > 0.0 {
            fx.puff(up(p, 1.0), 1.1, STEAM, u, s.seed + 90 + i);
        }
    }
    stump(fx, s, &lake, shore);
}

/// What is left of the board lies in the lava; the crab comes by, has a look, and takes it home.
fn stump(fx: &mut Fx, s: &Strike, lake: &Lake, shore: P) {
    if s.b < LEAPS {
        return;
    }
    let dir = lake.dir;
    let falls = s.on(LEAPS, 0.0);
    let lies = (lake.e.0 - 3.3 * dir, lake.e.1 + 1.9);
    let at = along((shore.0, shore.1 + 1.6), lies, eo(falls));
    let (comes, goes) = (s.on(2.2, 2.8), s.on(3.0, 4.4));
    let walks = (
        lies.0 + 7.0 * dir * goes - 3.5 * dir * (1.0 - eo(comes)),
        lies.1 + 0.5 + 0.9 * goes,
    );
    let held = pop(s.on(2.8, 3.0));
    let c = along(
        (at.0, at.1 + 0.1 * sin(s.t * 5.0) * (1.0 - s.on(EIGHT, EIGHT + COOLS))),
        (walks.0, walks.1 - 1.75),
        held,
    );
    if comes > 0.0 {
        crab(
            fx,
            walks,
            LOW + 0.2,
            0.0,
            dir,
            1.15 * eo(seg(comes, 0.0, 0.2)),
            2.6 * s.t * if held < 0.5 && comes >= 1.0 { 0.0 } else { 1.0 },
            1.0,
        );
    }
    let mut t = Tool::new(
        Place::facing(up(c, LOW + 0.3), dir * (0.25 * (1.0 - held) + 2.0 * (1.0 - eo(falls)))).scaled(dir, 1.0),
    );
    board(&mut t, (0.0, 0.0), 0.24);
    fx.tool(t);
    flames(
        fx,
        (c.0 - 0.5 * dir, c.1),
        LOW + 0.35,
        0.6 * (1.0 - s.on(1.6, 2.4)),
        s.t,
        s.seed + 5,
    );
}

/// The black crust stays, its seams going out; and something green has a try at it.
fn cooled(fx: &mut Fx, s: &Strike) {
    let Some((lake, _)) = Lake::of(s) else { return };
    let since = s.now / s.beat;
    let a = lerp(1.0, 0.5, seg(since, 2.0, 5.0));
    lake.crust(fx, 1.0, a);
    let hot = 1.0 - seg(since, 2.0, 5.0);
    lake.seams(fx, hot, a * seg(since, 2.0, 2.6));
    let grown = pop(seg(since, 3.3, 3.9));
    if grown > 0.0 {
        let c = (lake.e.0 + 2.9 * lake.dir, lake.e.1 + 1.1);
        let leaf = |k: f64| {
            [
                c,
                (c.0 + 0.28 * k * grown, c.1 - 0.50 * grown),
                (c.0 + 0.62 * k * grown, c.1 - 0.62 * grown),
                (c.0 + 0.46 * k * grown, c.1 - 0.20 * grown),
            ]
        };
        fx.paper()
            .poly(&leaf(1.0), LEAF_HI, 1.0)
            .poly(&leaf(-1.0), LEAF, 1.0)
            .line(c, (c.0, c.1 + 0.4), 0.08, LEAF, 1.0);
    }
}

// ---- HANG TEN

/// The beats: the last small wave runs up the beach, the sea goes out, they go and look, they see it, they run.
const SWASH: (f64, f64) = (-4.0, -3.55);
const EBBS: (f64, f64) = (-3.55, -2.85);
const LOOKS: (f64, f64) = (-2.95, -2.35);
const HAT: (f64, f64) = (-2.35, -2.05);
const SEES: f64 = -0.95;
const RUNS: (f64, f64) = (-0.5, -0.03);
/// The beats the ripple touches the enemy on, before and after; and the wave: out of the sea, hanging, gone.
const BLIP: f64 = -1.5;
const AGAIN: f64 = 3.4;
const RISES: f64 = -2.5;
const HANGS_ON: f64 = -0.7;
const GONE: f64 = 2.5;
/// How high the wave is.
const GIANT: f64 = 13.5;
/// The sand as it is dry and wet, and the old boot in it.
const DRY: Col = hex(0xe9c683);
const WET: Col = hex(0xb08a58);
const BOOT: Col = hex(0x5b3a2e);
const BOOT_HI: Col = hex(0x9a6a4c);

/// The giant wave at the beat `b`: its crest's own page, for whoever rides on it.
fn giant(s: &Strike, first: P, dir: f64) -> Breaker {
    let b = s.b;
    let grows = eo(s.on(RISES, -0.9));
    let falls = s.on(0.0, GONE);
    let high = GIANT * grows * (1.0 - 0.72 * ei(falls).powf(0.6));
    // its lip is at the first of them on the one
    let meets = first.0 - dir * 0.93 * GIANT;
    let from = if dir > 0.0 { -9.0 } else { s.page.0 + 9.0 };
    let x = if b < 0.0 {
        lerp(
            from,
            meets,
            0.9 * eio(s.on(RISES, HANGS_ON)) + 0.1 * ei(s.on(HANGS_ON, 0.0)),
        )
    } else {
        meets + dir * (30.0 * falls * (0.45 + 0.55 * falls))
    };
    Breaker {
        at: (x, s.page.1 - 0.4),
        dir,
        high,
        curl: 0.1 + 0.9 * eio(s.on(-1.9, HANGS_ON)) + 0.85 * eio(s.on(-0.2, 0.9)),
        t: 0.5 * s.t,
        seed: s.seed,
        cols: SEA,
    }
}

impl Breaker {
    /// The point of the page `u` of the way up its back and over to its tip, and how steep it is there.
    fn on_its_back(&self, u: f64) -> (P, f64) {
        let (back, _) = self.sides();
        let (p, a) = along_path(&back, u);
        ((self.at.0 + self.dir * p.0, self.at.1 - p.1), a)
    }
}

/// The ripple, four pixels high and shaped like the one that is still to come: at the ball at `e` on the beat `touches`,
/// then it runs back.
fn blip(fx: &mut Fx, s: &Strike, e: P, dir: f64, touches: f64) {
    let comes = s.on(touches - 1.1, touches);
    let back = s.on(touches + 0.1, touches + 0.7);
    if comes <= 0.0 || back >= 1.0 {
        return;
    }
    let x = e.0 - dir * (1.95 + 7.0 * (1.0 - comes) + 1.5 * back);
    let high = 1.15 * eo(seg(comes, 0.0, 0.25)) * (1.0 - back);
    Breaker {
        at: (x, e.1 + 1.0),
        dir,
        high,
        curl: 0.9,
        t: s.t,
        seed: s.seed + 21,
        cols: SEA,
    }
    .draw(fx);
    let t = s.since(touches);
    fx.splash(
        up((e.0 - 0.95 * dir, e.1 + 0.4), MID),
        Some(if dir > 0.0 { 2.4 } else { 0.7 }),
        t,
        0.5,
        3,
        4.0,
        WATER,
        s.seed + 22,
    );
}

/// A scallop shell `k` of its size, its hinge at the lower side of `at`: a ball's hat.
fn scallop(fx: &mut Fx, at: P, h: f64, roll: f64, k: f64, col: Col) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, h), roll).scaled(k, k));
    let rim = |i: u32| {
        let r = if i % 2 == 1 { 1.0 } else { 0.86 };
        let a = lerp(-0.12 * PI, 1.12 * PI, f64::from(i) / 14.0);
        (1.02 * r * cos(a), 0.1 + r * sin(a))
    };
    let mut fan: Vec<P> = (0..=14).map(rim).collect();
    fan.extend([(-0.3, -0.36), (0.3, -0.36)]);
    t.slab(
        &[(-0.46, -0.5), (0.46, -0.5), (0.34, -0.16), (-0.34, -0.16)],
        mix(col, INK, 0.25),
    )
    .slab(&fan, col);
    for i in 0..7 {
        // its ribs, light, and the dark between them
        let p = rim(2 * i + 1);
        t.taper(
            &[(0.16 * p.0, -0.24), (0.86 * p.0, 0.86 * p.1)],
            0.03,
            0.1 * k,
            mix(col, WHITE, 0.55),
        )
        .flat();
    }
    fx.tool(t);
}

/// The colour of the shell that the ball `ball` has found.
fn shell_of(ball: usize) -> Col {
    [PINK, hex(0xffb066), hex(0xb99cff)][ball % 3]
}

/// What the sea gave whoever it rolled over: the shell stays on its head to the end of the match; with the ball gone it lies
/// on the empty mat.
fn souvenir(fx: &mut Fx, k: &Kept) {
    let Some(&(_, age)) = k.had.iter().find(|(level, _)| *level == Some(Level::Low)) else {
        return;
    };
    let col = shell_of(k.ball);
    match k.gone {
        // it was on in time, and it stays on
        None => {
            let r = k.size * grow(MID + k.lift);
            let flat = 1.0 + k.squash * sin(k.way) * sin(k.way);
            let at = polar(k.at, k.roll - 0.5 * PI, 0.98 * r * flat);
            let bounce = 0.12 * ring(age, 4.0, 0.4);
            scallop(fx, at, MID + 0.5, k.roll + bounce, 0.72 * r, col);
        }
        // it comes home by itself, on the last foam
        Some(gone) if age >= gone => {
            let u = eo(seg(gone, 0.2 * k.beat, 2.4 * k.beat));
            let side = if k.side == 0 { 1.0 } else { -1.0 };
            let at = (
                k.at.0 + side * 3.6 * bump(0.5 + 0.5 * u),
                k.at.1 + 0.15 + 0.5 * sin(TAU * u) * (1.0 - u),
            );
            if u > 0.0 {
                scallop(fx, at, LOW, side * (0.5 + 5.0 * (1.0 - u)), 0.72, col);
            }
        }
        Some(_) => {}
    }
}

/// An old boot, `k` of its size, its sole at the lower side of `at`; its toe gapes by `gapes`.
fn old_boot(fx: &mut Fx, at: P, h: f64, roll: f64, dir: f64, k: f64, gapes: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, h), roll).scaled(dir * k, k));
    let low = -0.24 * gapes;
    t.slab(
        &[
            (-0.6, -0.5),
            (0.5, -0.5),
            (1.25, -0.5 + low),
            (1.2, -0.28 + low),
            (-0.6, -0.26),
        ],
        SHELL,
    )
    .slab(
        &[
            (-0.62, -0.3),
            (-0.66, 1.05),
            (-0.5, 1.15),
            (0.0, 1.08),
            (0.16, 1.14),
            (0.14, 0.3),
            (0.7, 0.16),
            (1.12, -0.02),
            (1.2, -0.26),
        ],
        BOOT,
    )
    .slab(&[(0.66, 0.16), (1.12, -0.02), (1.2, -0.26), (0.62, -0.28)], BOOT_HI)
    .flat()
    .slab(
        &[
            (-0.62, 0.86),
            (-0.65, 1.05),
            (-0.5, 1.15),
            (0.0, 1.08),
            (0.16, 1.14),
            (0.15, 0.86),
        ],
        BOOT_HI,
    )
    .flat();
    for i in 0..3 {
        let y = 0.3 + 0.2 * f64::from(i);
        t.taper(&[(-0.12, y + 0.06), (0.16, y - 0.04)], 0.05 * k, 0.05 * k, CREAM)
            .flat();
    }
    fx.tool(t);
}

/// The edge of the sea down the whole page, at `x`.
fn shore(s: &Strike, x: f64) -> Vec<P> {
    (0..=20u64)
        .map(|i| {
            let y = -1.0 + (s.page.1 + 2.0) * i as f64 / 20.0;
            (
                x + 0.55 * sin(0.8 * y + rnd(s.seed, 1) * TAU) + 0.3 * sin(2.1 * y + 1.0),
                y,
            )
        })
        .collect()
}

/// The beach: the last small wave runs up it, and then the sea goes out, further than it should.
fn beach(fx: &mut Fx, s: &Strike, wave: &Breaker, dir: f64) {
    let far = if dir > 0.0 { s.page.0 + 1.0 } else { -1.0 };
    let home = if dir > 0.0 { -1.0 } else { s.page.0 + 1.0 };
    let near = s.foes.iter().map(|f| dir * f.at.0).fold(dir * s.to.0, f64::min);
    let (low, high) = (dir * (near - 5.4), dir * (near + 5.0));
    let start = s.me.0 - 6.0 * dir;
    let mut x = lerp(
        lerp(start, high, eo(s.on(SWASH.0, SWASH.1))),
        low,
        eio(s.on(EBBS.0, EBBS.1)),
    );
    x += 0.25 * dir * sin(1.6 * s.t) * s.on(EBBS.1, EBBS.1 + 0.3);
    // the giant takes the sand with it
    let foot = wave.at.0 + 0.55 * dir * wave.high;
    if s.b > RISES && dir * foot > dir * x {
        x = foot;
    }
    let gone = s.on(0.4, 1.8);
    let seen = |x: f64| (x - far) * dir < 0.0;
    let fill = |edge: &[P], to: f64| -> Vec<P> {
        let mut pts = edge.to_vec();
        pts.extend([(to, s.page.1 + 1.0), (to, -1.0)]);
        pts
    };
    // the sand is where the water has been: wet, and from a little further up on dry
    let bared = s.on(EBBS.0, EBBS.0 + 0.1);
    if bared > 0.0 && seen(x) {
        let edge = shore(s, x);
        let top = high + 1.2 * dir;
        let up_ = shore(s, top);
        // (it ends in a ragged line up the beach)
        let strip = |a: &[P], b: &[P]| -> Vec<P> { a.iter().copied().chain(b.iter().rev().copied()).collect() };
        let dries = lerp(high, dir * (near - 2.2), eo(s.on(EBBS.0 + 0.35, EBBS.1 + 0.4)));
        let dries = if dir * dries > dir * x { dries } else { x };
        let mut inner = shore(s, dries + 0.3 * dir);
        for (i, p) in inner.iter_mut().enumerate() {
            p.0 += 0.4 * dir * sin(1.9 * i as f64);
        }
        let dry = (dir * (top - dries) > 0.4).then(|| strip(&inner, &shore(s, top - 0.35 * dir)));
        // (painted, and with some light of its own: the bar is red by now, and sand must be sand)
        for (glows, a) in [(false, 0.92), (true, 0.3)] {
            let mut pen = if glows { fx.light() } else { fx.paper() };
            pen.poly(&strip(&edge, &up_), WET, a * bared);
            if let Some(dry) = &dry {
                pen.poly(dry, DRY, a * bared);
            }
        }
        let mut pen = fx.paper();
        for i in 0..26u64 {
            // pebbles and broken shell
            let p = (
                dir * (near + lerp(-4.6, 5.0, rnd(s.seed, 300 + i))),
                s.page.1 * rnd(s.seed, 340 + i),
            );
            if (p.0 - x) * dir > 0.5 {
                let col = [CREAM, WHORL, WET][(i % 3) as usize];
                pen.disc(p, 0.07 + 0.07 * rnd(s.seed, 380 + i), col, 0.9 * bared);
            }
        }
    }
    // the water itself, thin, with the light in it
    let a = 0.62 * s.on(SWASH.0, SWASH.0 + 0.3) * (1.0 - gone);
    if a > 0.0 {
        let edge = shore(s, x);
        fx.paper()
            .poly(&fill(&edge, home), BODY, a)
            .stroke(&edge, 0.66, 0.66, INK, 0.7 * a);
        let mut pen = fx.light();
        pen.poly(&fill(&edge, home), TEAL, 0.32 * a);
        for i in 1..4 {
            let d = 1.3 * f64::from(i) + 0.4 * sin(2.0 * s.t + f64::from(i));
            let line: Vec<P> = edge.iter().map(|p| (p.0 - dir * d, p.1)).collect();
            pen.stroke(&line, 0.5 / f64::from(i), 0.5 / f64::from(i), THIN, 0.5 * a);
        }
        pen.stroke(&edge, 0.42, 0.42, FOAM, a);
    }
}

/// Where one of them is while the sea is out, from its mat: over to what lies there, and back as fast as it can. How far it is
/// (0 at home, 1 there) comes with it.
fn strolls(s: &Strike, dir: f64, i: usize) -> (P, f64) {
    let late = 0.14 * i as f64;
    let there = eio(s.on(LOOKS.0 + late, LOOKS.1 + late));
    let runs = s.on(RUNS.0, RUNS.1);
    let u = there * (1.0 - runs * (0.4 + 0.6 * runs));
    let hop = 0.55 * sin(PI * (2.0 * runs)).abs() * f64::from(runs > 0.0 && runs < 1.0);
    ((-1.5 * dir * u, 0.25 * u - hop), u)
}

fn hang_ten(fx: &mut Fx, s: &Strike) {
    let own: Vec<&Blow> = s.blows.iter().filter(|b| b.kind == HitKind::Own).collect();
    let first = own.first().map_or(s.to, |b| b.at);
    let dir = if first.0 >= s.me.0 { 1.0 } else { -1.0 };
    let wave = giant(s, first, dir);
    // the sea goes out
    beach(fx, s, &wave, dir);
    blip(fx, s, first, dir, BLIP);
    // the wave, and its shadow before it
    if s.b > RISES && s.b < GONE {
        let dark = s.on(-2.0, HANGS_ON) * (1.0 - s.on(0.0, 1.0));
        let x = wave.at.0 + dir * 0.5 * wave.high;
        for i in 0..4 {
            let w = 4.0 + 2.2 * f64::from(i);
            fx.paper().poly(
                &[
                    (x, -1.0),
                    (x + dir * w, -1.0),
                    (x + dir * (w + 1.5), s.page.1 + 1.0),
                    (x, s.page.1 + 1.0),
                ],
                INK,
                0.10 * dark,
            );
        }
        wave.draw(fx);
    }
    // its own ones float up on it, and nothing happens to them
    for m in s.mates.iter().filter(|m| m.ball != s.who) {
        let u = seg((wave.at.0 - m.at.0) * dir, -0.55 * GIANT, 1.1 * GIANT);
        if s.b > RISES && u > 0.0 && u < 1.0 {
            fx.pose(
                m.ball,
                Pose {
                    off: (0.5 * dir * bump(u), -1.2 * bump(u)),
                    lift: 1.5 * bump(u),
                    roll: 16.0 * sin(TAU * u),
                    ..Pose::REST
                },
            );
        }
    }
    // the Ukulele: in the barrel, out to the nose of its board, and out of it as the lip comes down
    let mut r = Rider::on((s.me.0, s.me.1 - 0.9), dir);
    let tube = (wave.at.0 + 0.68 * GIANT * dir, wave.at.1 - 0.17 * GIANT - 1.75);
    r.toes = eio(s.on(-1.4, HANGS_ON));
    if s.b < RISES + 0.3 {
        let up_ = eo(s.on(-2.95, -2.6));
        r.at = along(s.me, r.at, up_);
        r.legs = lerp(-0.7, 0.45, up_);
        r.left = pop(s.on(-2.9, -2.5));
    } else if s.b < GONE - 0.2 {
        let rides = eio(s.on(RISES + 0.3, -0.9));
        r.at = along(r.at, tube, rides);
        r.pitch = 0.22 * bump(rides) + 0.05 * sin(s.t * 5.0);
        if s.b > 0.0 {
            let there = (first.0 - 0.25 * GIANT * dir, tube.1);
            let u = s.on(0.0, 1.7);
            r.at = (
                there.0 + 15.0 * dir * u * (0.5 + 0.5 * u),
                there.1 + 1.6 * eio(s.on(0.0, 0.5)),
            );
            r.pitch = 0.14 * sin(TAU * u);
            fx.streaks(
                up((r.at.0 - 2.4 * dir, r.at.1 + 1.6), LOW + 0.3),
                if dir > 0.0 { 0.0 } else { PI },
                3.0,
                0.8,
                FOAM,
                0.9 * (1.0 - u),
            );
        }
    } else {
        // once round the world, and home on the ripple
        let u = s.on(GONE - 0.2, 4.0);
        let far = s.me.0 - 11.0 * dir;
        r.toes = 0.0;
        r.at = (lerp(far, s.me.0, eo(u)), r.at.1);
        r.pitch = 0.08 * sin(s.t * 6.0);
        let off = s.on(3.8, 4.2);
        r.at.1 = lerp(r.at.1, s.me.1, off);
        r.legs = lerp(0.45, -0.7, off);
        r.left = 1.0 - off;
        Breaker {
            at: (r.at.0 - 1.6 * dir, r.at.1 + 2.0),
            dir,
            high: 1.6 * (1.0 - eo(off)),
            curl: 0.4,
            t: s.t,
            seed: s.seed + 23,
            cols: SEA,
        }
        .draw(fx);
    }
    r.draw(fx, s);
    // and behind it, on a stump it has found somewhere, the crab
    if s.b > -0.5 && s.b < GONE {
        let (p, a) = wave.on_its_back(0.36);
        let mut t = Tool::new(Place::facing(up((p.0, p.1 - 0.35), LOW + 0.3), -0.7 * a * dir).scaled(dir, 1.0));
        board(&mut t, (0.0, 0.0), 0.3);
        fx.tool(t);
        crab(fx, (p.0, p.1 - 0.3), LOW + 0.35, -0.7 * a * dir, dir, 1.15, 0.0, 1.0);
    }
    // what lies there now that the sea is out, and who finds it: the shell is for one that will live to wear it
    let vain = own.iter().position(|b| !b.popped).unwrap_or(0);
    let mut rest = 0;
    for (i, q) in own.iter().enumerate() {
        let (e, hit) = (q.at, 0.5 * q.slot as f64);
        let (at, u) = strolls(s, dir, i);
        let c = (e.0 + at.0, e.1 + at.1);
        let find = (e.0 - 3.0 * dir, e.1 + 0.55);
        let mine = i == vain;
        if !mine {
            rest += 1;
        }
        // (the wave takes along what still lies there)
        let washed = dir * (wave.at.0 + 0.6 * dir * wave.high) > dir * find.0;
        let bare = s.on(EBBS.0, EBBS.0 + 0.2);
        let pokes = bump(s.on(-2.0, -1.75)) + bump(s.on(-1.6, -1.35));
        let looks_up = eio(s.on(SEES, SEES + 0.2)) * (1.0 - s.on(RUNS.0, RUNS.1));
        if s.b < hit {
            // the groove its ball leaves in the sand
            if u > 0.02 && !washed {
                fx.stain().stroke(&[e, (c.0, c.1 + 0.5)], 0.5, 0.62, WET, 0.5);
            }
            if mine {
                // it puts the shell on, and turns to one side and to the other: it suits it
                let on = s.on(HAT.0, HAT.1);
                let shows = 9.0 * (bump(s.on(-2.0, -1.6)) - bump(s.on(-1.6, -1.2)));
                let up_ = 0.4 * looks_up;
                let head = (c.0, c.1 - 0.98 - up_);
                let p = along(find, head, eio(on));
                let p = (p.0, p.1 - 1.3 * bump(on));
                let lean = lerp(-0.5 * dir, shows.to_radians(), on);
                if on > 0.0 || !washed {
                    scallop(fx, p, MID + 0.5, lean, 0.72 * bare.max(on), shell_of(q.ball));
                }
            } else if !washed && s.b < 0.0 {
                if rest == 1 {
                    // it is poked at, and squirms
                    starfish(
                        fx,
                        find,
                        LOW,
                        0.85 * bare * (1.0 + 0.16 * pokes),
                        0.5 + 0.5 * pokes * dir,
                    );
                } else {
                    old_boot(fx, find, LOW, -0.12 * dir, -dir, 0.9 * bare, 1.0 + 2.0 * pokes);
                }
            }
            let poke = if mine { 0.0 } else { -0.45 * dir * pokes };
            let shows = if mine {
                9.0 * (bump(s.on(-2.0, -1.6)) - bump(s.on(-1.6, -1.2)))
            } else {
                0.0
            };
            let quake = 0.05 * sin(s.t * 60.0 + i as f64) * f64::from(s.b > SEES);
            fx.pose(
                q.ball,
                Pose {
                    off: (at.0 + poke + quake, at.1),
                    squash: -0.12 * looks_up - 0.16 * bump(s.on(HAT.1 - 0.05, HAT.1 + 0.15)) * f64::from(mine),
                    way: PI / 2.0,
                    roll: 57.0 * at.0 + shows,
                    ..Pose::REST
                },
            );
        }
        if q.landed() {
            fx.crown(
                up(e, LOW + 0.3),
                2.8,
                seg(q.age, 0.0, 0.7),
                WATER,
                s.seed + 24 + i as u64,
            );
        }
    }
    // it rolls them round and round and drops them where it likes: two of them on each other's mats
    let calm = |q: &&&Blow| {
        let again = |o: &Blow| o.ball == q.ball && o.i != q.i;
        !q.popped && !q.shielded && !s.blows.iter().any(again)
    };
    let two: Vec<&&Blow> = own.iter().filter(calm).take(2).collect();
    for b in own.iter().filter(|b| b.landed() && !b.popped) {
        let wrong = match two.as_slice() {
            [p, q] if p.ball == b.ball => (q.at.0 - p.at.0, q.at.1 - p.at.1),
            [p, q] if q.ball == b.ball => (p.at.0 - q.at.0, p.at.1 - q.at.1),
            _ => (0.0, 0.0),
        };
        let u = seg(b.age, 0.0, (2.5 - 0.5 * b.slot as f64).max(1.2) * s.beat);
        let back = s.on(2.85, 3.3);
        let there = eio(u) * (1.0 - eio(back));
        // (they pass each other, one a little above, one a little below)
        let side = if wrong.1 > 0.0 { 1.0 } else { -1.0 };
        fx.pose(
            b.ball,
            Pose {
                off: (
                    2.6 * dir * sin(TAU * u) * (1.0 - u)
                        + wrong.0 * there
                        + 1.3 * side * bump(back) * f64::from(wrong.1 != 0.0),
                    -2.0 * bump(u) + wrong.1 * there - 0.5 * bump(back) * f64::from(wrong.1 != 0.0),
                ),
                lift: 4.0 * bump(u) + 0.8 * bump(back) * f64::from(wrong.1 != 0.0),
                roll: dir * 720.0 * eio(u),
                ..Pose::REST
            },
        );
    }
    let nudged = fade(s.since(BLIP), 0.35);
    if let (Some(b), true) = (own.first(), nudged > 0.0) {
        fx.pose(
            b.ball,
            Pose {
                off: (0.18 * dir * nudged, 0.0),
                roll: 9.0 * dir * nudged,
                ..Pose::REST
            },
        );
    }
    // and last of all the old boot comes down on somebody's head
    let stands = |ball: usize| !s.blows.iter().any(|b| b.popped && b.ball == ball);
    let falls = s.blows.iter().find(|b| b.above && b.slot > 2 && b.kind != HitKind::Own);
    let (bonks, on) = match falls {
        Some(b) => (0.5 * b.slot as f64, Some((b.ball, b.at))),
        None => {
            let one = s.foes.iter().rfind(|f| stands(f.ball));
            (2.5, one.map(|f| (f.ball, f.at)))
        }
    };
    let onto = on.map_or(first, |(_, at)| at);
    if s.b > bonks - 1.3 {
        let u = s.on(bonks - 1.3, bonks);
        let hit = (onto.0 + 0.15 * dir, onto.1 - if on.is_some() { 1.35 } else { 0.3 });
        let from = (onto.0 - 3.5 * dir, onto.1 - 5.0);
        let since = s.since(bonks);
        if since < 0.0 {
            let p = along(from, hit, u * (0.4 + 0.6 * u));
            let h = MID + 1.0 + 5.0 * (1.0 - ei(u));
            old_boot(fx, p, h, dir * (7.5 * (1.0 - u)), dir, 0.95 * eo(seg(u, 0.0, 0.2)), 1.0);
        } else {
            let v = eo(s.on(bonks, bonks + 0.6));
            let lies = (onto.0 + 2.3 * dir, onto.1 + 1.0);
            let p = along(hit, lies, v);
            let p = (p.0, p.1 - 1.2 * bump(s.on(bonks, bonks + 0.6)));
            let k = 0.95 * (1.0 - ei(s.on(3.7, 4.0)));
            old_boot(
                fx,
                p,
                lerp(MID + 1.0, LOW, v),
                dir * 6.4 * v,
                dir,
                k,
                1.0 + 2.0 * fade(since, 0.3),
            );
            fx.star(up(hit, MID + 0.3), 1.2, CREAM, since, s.seed + 60);
            if let Some((ball, _)) = on.filter(|&(ball, _)| stands(ball)) {
                fx.pose(
                    ball,
                    Pose {
                        squash: -0.26 * fade(since, 0.16),
                        way: PI / 2.0,
                        ..Pose::REST
                    },
                );
            }
        }
    }
    // the same ripple once more, at whoever is left: and now they all jump
    let left = own.iter().find(|b| !b.popped).map(|b| b.at);
    let left = left.or_else(|| s.foes.iter().find(|f| stands(f.ball)).map(|f| f.at));
    if let Some(at) = left {
        blip(fx, s, at, dir, AGAIN);
    }
    let u = s.on(AGAIN, AGAIN + 0.55);
    if u > 0.0 && u < 1.0 {
        for foe in s.foes.iter().filter(|f| stands(f.ball)) {
            let k = 0.8 + 0.4 * rnd(s.seed, 30 + foe.ball as u64);
            fx.pose(
                foe.ball,
                Pose {
                    off: (0.0, -k * bump(u)),
                    lift: 4.2 * k * bump(u),
                    roll: 20.0 * dir * sin(TAU * u),
                    ..Pose::REST
                },
            );
        }
    }
}

/// How far the water came stays on the page, and a starfish's print.
fn tide_mark(fx: &mut Fx, s: &Strike) {
    let since = s.now / s.beat;
    let a = 0.4 * seg(since, 1.0, 2.0);
    let to = s.to.0 + 4.0 * s.dir();
    let mut pen = fx.stain();
    for (k, col) in [(0.0, BODY), (0.7, TEAL)] {
        let pts: Vec<P> = (0..=22u64)
            .map(|i| {
                let y = s.page.1 * i as f64 / 22.0;
                (to + k + 0.6 * sin(0.8 * y + rnd(s.seed, 2) * TAU), y)
            })
            .collect();
        pen.stroke(&pts, 0.16, 0.16, col, a);
    }
}
