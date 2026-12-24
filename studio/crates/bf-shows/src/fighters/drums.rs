//! DRUMS's show ([`Show`]): its four attacks as Bar Fight's page draws them. As in its new Boxing it is THE WIND-UP
//! DRUMMER, the toy monkey with two cymbals and a key in its back: its ball is the glass belly, a small red drum is its
//! hat, its tail holds a stick and plays on it. You are what is between the cymbals.
//!
//! - Ordinary, Clap trap (straight, area): it hops over, stiff as a toy, opens its cymbals behind the enemy, krrk, and
//!   claps. (1) The enemy is as flat as a coin, and spins on its edge as one does on a table. (2) It squirts out like a
//!   cake of soap, close past the lamp, and comes down on the toy's own head, boing, bonk. (3) The cymbals are the
//!   two halves of a shell. It opens, and there lies the loveliest pearl in the world. And snap.
//! - LV2, HEAD EMPTY (freeze): it lifts its hat, and in its head sits a tiny monkey, and nothing else. That one jumps into
//!   the enemy's glass, throws out what was in there, and claps in it till the enemy has missed its turn.
//! - LV3, HAT TRICK (2 shots): the shell game. Its hat goes over the enemy; then there are three hats, and they change
//!   places faster than one can follow. Nothing; the tiny one; BOOM.
//! - LOW, ROUND OF APPLAUSE (crash): it runs down in the middle of the clap. Silence. Then a monkey as big as the page
//!   looks over the edge, and claps. The small one wakes up and applauds.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, polar, pop, ring, rnd, seg, sin, smooth,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, LOW, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, Wear, Worn, hex, land,
    mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(clap_trap).hit(CLAP),
    lv2: Act::new(head_empty).marks(emptied).hit(PLOP),
    lv3: Act::new(hat_trick).marks(tricked).hit(CLAP),
    low: Act::new(applause).marks(rims).hit(CLAP),
    wears: Some(tenant),
};

/// The cymbals (or the hat) are the star of it, and what presses the ball.
const CLAP: Hit = Hit {
    star: 0.0,
    jolt: 0.0,
    chips: 0.0,
    ..Hit::FULL
};

/// Head first into the enemy: the crown of its glass is the star of it.
const PLOP: Hit = Hit {
    star: 0.0,
    light: 0.0,
    chips: 0.0,
    dust: 0.0,
    jolt: 0.0,
    ..Hit::FULL
};

/// The toy's colours, as in Boxing: its fur, its face, its hat, its key, its sticks, its cymbals.
const FUR: Col = hex(0xec781e);
const FUR_LO: Col = hex(0xa8480e);
const FUR_HI: Col = hex(0xffa854);
const FACE: Col = hex(0xf4b878);
const FACE_LO: Col = hex(0xc87c3c);
const RED: Col = hex(0xce2234);
const RED_LO: Col = hex(0x8c1026);
const CORD: Col = hex(0xffd650);
const SKIN: Col = hex(0xfff0d0);
const STEEL: Col = hex(0xcedaec);
const STEEL_LO: Col = hex(0x7682a0);
const WOOD: Col = hex(0xfadeaa);
const BRASS: Col = hex(0xf0ba48);
const BRASS_LO: Col = hex(0xaa6a1a);
const BRASS_HI: Col = hex(0xfff4be);
const GROOVE: Col = hex(0xce9230);
const EYE: Col = hex(0x1c1420);

// ---- shapes

/// An ellipse round `c`, `rx` by `ry`, turned by `an`, from the angle `a0` on by `sweep`.
fn egg(c: P, (rx, ry): P, an: f64, a0: f64, sweep: f64, n: u32) -> Vec<P> {
    let (cs, sn) = (cos(an), sin(an));
    (0..=n)
        .map(|i| {
            let a = a0 + sweep * f64::from(i) / f64::from(n);
            let (x, y) = (rx * cos(a), ry * sin(a));
            (c.0 + x * cs - y * sn, c.1 + x * sn + y * cs)
        })
        .collect()
}

/// White strokes round `c` from `r0` to `r1`, `n` of them, where something rings: `u` through them (0 to 1).
fn ting(fx: &mut Fx, c: P, h: f64, (r0, r1): P, n: u32, turn: f64, u: f64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    for i in 0..n {
        let a = turn + TAU * f64::from(i) / f64::from(n);
        let far = if i % 2 == 0 { 1.0 } else { 0.78 };
        let (from, to) = (
            lerp(r0, r1 * far, eo(u)),
            lerp(r0 + 0.3 * (r1 - r0), r1 * far, eo(1.6 * u)),
        );
        let w = 0.075 * (1.0 - u);
        fx.band(
            h,
            vec![
                (polar(c, a, from), 0.4 * w),
                (polar(c, a, to.max(from + 0.02)), w + 0.02),
            ],
            WHITE,
            0.9,
            true,
            1.0,
        );
    }
}

// ---- the toy

/// What its face does.
#[derive(Clone, Copy, Debug)]
struct Face {
    /// Where its pupils look: to the right and up, -1 to 1.
    look: P,
    /// How far its pupils have drifted apart, 0 to 1: there is nobody home.
    daze: f64,
    /// How far its lids are down, 0 to 1.
    lids: f64,
    /// How far its teeth are apart, 0 to 1.
    gape: f64,
}

/// It looks at us, and grins.
const GRIN: Face = Face {
    look: (0.0, 0.0),
    daze: 0.0,
    lids: 0.0,
    gape: 0.0,
};

impl Face {
    /// From this face to the face `o`, `u` of the way.
    fn to(&self, o: &Face, u: f64) -> Face {
        Face {
            look: along(self.look, o.look, u),
            daze: lerp(self.daze, o.daze, u),
            lids: lerp(self.lids, o.lids, u),
            gape: lerp(self.gape, o.gape, u),
        }
    }
}

/// Its head on `t`, round the middle of its skull: a ball and a half wide.
fn head(t: &mut Tool, f: &Face) {
    for sg in [-1.0, 1.0] {
        t.oval((sg * 0.86, 0.0), 0.37, 0.37, FUR_LO)
            .oval((sg * 0.86, 0.02), 0.31, 0.31, FUR)
            .flat()
            .oval((sg * 0.88, -0.02), 0.18, 0.19, FACE)
            .flat();
    }
    t.oval((0.0, 0.03), 0.82, 0.77, FUR_LO)
        .oval((0.0, 0.08), 0.77, 0.7, FUR)
        .flat()
        .oval((-0.2, 0.5), 0.36, 0.13, FUR_HI)
        .flat();
    for sg in [-1.0, 1.0] {
        t.oval((sg * 0.27, 0.13), 0.33, 0.33, FACE).flat();
    }
    t.oval((0.0, -0.34), 0.6, 0.38, FACE_LO)
        .flat()
        .oval((0.0, -0.31), 0.58, 0.36, FACE)
        .flat();
    for sg in [-1.0, 1.0] {
        let c = (sg * 0.27, 0.15);
        const R: f64 = 0.23;
        t.oval(c, R + 0.035, R + 0.035, EYE).flat().oval(c, R, R, WHITE).flat();
        let p = (c.0 + 0.1 * f.look.0 + 0.11 * sg * f.daze, c.1 + 0.1 * f.look.1);
        t.oval(p, 0.105, 0.11, EYE).flat();
        if f.lids > 0.04 {
            // the lid comes down from the top: the part of the eye above its edge
            let cut = lerp(R, -R, f.lids.min(0.92));
            let a = angle((0.0, 0.0), ((R * R - cut * cut).max(0.0).sqrt(), cut));
            t.slab(&egg(c, (R + 0.035, R + 0.035), 0.0, a, PI - 2.0 * a, 12), FUR_LO)
                .flat();
            let w = (R * R - cut * cut).max(0.01).sqrt();
            t.bar(c.0 - w - 0.02, c.1 + cut - 0.04, c.0 + w + 0.02, c.1 + cut + 0.02, EYE)
                .flat();
        }
    }
    // its teeth, all of them
    let (w, top, row) = (0.38, -0.17, 0.135);
    let gap = 0.035 + 0.16 * f.gape;
    t.bar(-w - 0.045, top - 2.0 * row - gap - 0.045, w + 0.045, top + 0.045, EYE)
        .flat();
    for i in 0..4 {
        let x = -w + 0.5 * w * f64::from(i);
        for y in [top, top - row - gap] {
            t.bar(x + 0.016, y - row, x + 0.5 * w - 0.016, y, WHITE).flat();
        }
    }
}

/// A small red drum on `t`, the middle of its bottom at `c`, `w` to either side and `h` high; `k` is how big its page is.
fn drum(t: &mut Tool, c: P, w: f64, h: f64, k: f64) {
    let e = 0.27 * w;
    let foot = |a0: f64, a1: f64| egg(c, (w, e), 0.0, a0, a1 - a0, 10);
    let mut wall = foot(PI, TAU);
    wall.extend([(c.0 + w, c.1 + h), (c.0 - w, c.1 + h)]);
    t.slab(&wall, RED).flat();
    let mut dark = foot(1.68 * PI, TAU);
    dark.extend([(c.0 + w, c.1 + h), (dark[0].0, c.1 + h)]);
    t.slab(&dark, RED_LO).flat();
    // its cord, up and down between the hoops
    let zig: Vec<P> = (0..=8)
        .map(|i| {
            let x = -1.0 + f64::from(i) / 4.0;
            let dip = -e * (1.0 - x * x).max(0.0).sqrt();
            (c.0 + w * x, c.1 + dip + if i % 2 == 0 { 0.92 * h } else { 0.08 * h })
        })
        .collect();
    t.taper(&zig, 0.055 * w * k, 0.055 * w * k, CORD).flat();
    t.taper(&foot(PI, TAU), 0.075 * w * k, 0.075 * w * k, CORD);
    t.oval((c.0, c.1 + h), 1.07 * w, 0.36 * w, CORD)
        .oval((c.0, c.1 + h + 0.05 * w), 0.93 * w, 0.27 * w, SKIN)
        .flat();
}

/// A cymbal, `rx` by `ry`, turned by `turn`: the narrower it is, the more its edge looks at us.
fn cymbal(fx: &mut Fx, at: P3, (rx, ry): P, turn: f64) {
    if rx.min(ry) < 0.04 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, turn));
    let rim = (0.09 * ry).min(0.3 * rx);
    let o = (0.0, 0.0);
    t.oval(o, rx, ry, BRASS_LO).oval(o, rx - rim, ry - rim, BRASS).flat();
    let (x, y) = (rx - 1.4 * rim, ry - 1.4 * rim);
    for (a, wide, col) in [
        (200.0, 42.0, BRASS_HI),
        (20.0, 42.0, BRASS_HI),
        (100.0, 34.0, GROOVE),
        (280.0, 34.0, GROOVE),
    ] {
        let mut p = vec![o];
        p.extend(egg(o, (x, y), 0.0, a * PI / 180.0, wide * PI / 180.0, 6));
        t.slab(&p, col).flat();
    }
    for f in [0.8, 0.55] {
        t.taper(
            &egg(o, (rx * f, ry * f), 0.0, 0.0, TAU, 28),
            0.022 * ry,
            0.022 * ry,
            GROOVE,
        )
        .flat();
    }
    t.oval(o, 0.28 * rx, 0.27 * ry, BRASS_LO)
        .flat()
        .oval((-0.03 * rx, 0.05 * ry), 0.2 * rx, 0.19 * ry, BRASS_HI)
        .flat();
    fx.tool(t);
}

/// One of its cymbals as it holds it: its middle on the toy's own page, how wide and high it is seen, how it is turned.
#[derive(Clone, Copy, Debug)]
struct Plate {
    at: P,
    r: P,
    turn: f64,
}

impl Plate {
    /// From here to where `o` is, `u` of the way.
    fn to(&self, o: &Plate, u: f64) -> Plate {
        Plate {
            at: along(self.at, o.at, u),
            r: along(self.r, o.r, u),
            turn: lerp(self.turn, o.turn, u),
        }
    }
}

/// Both of them alike, to the left and to the right.
const fn pair(x: f64, y: f64, r: P, turn: f64) -> [Plate; 2] {
    [
        Plate {
            at: (-x, y),
            r,
            turn: -turn,
        },
        Plate { at: (x, y), r, turn },
    ]
}

/// The toy round its ball. Points are balls from the ball's middle, x to the right, y up.
#[derive(Clone, Copy, Debug)]
struct Toy {
    /// Where its ball is on the page, how high it hops, how far it leans (radians, clockwise).
    at: P,
    high: f64,
    tip: f64,
    /// How far head, arms, feet, tail and key have come out of the ball, 0 to 1.
    out: f64,
    face: Face,
    /// How far its head is let down on its chest, and leans to the right (radians).
    nod: P,
    /// How far its hat is off its head; below 0 there is none.
    hat: f64,
    /// Whether its hat is the lid of its head, and one sees into it.
    open: bool,
    plates: [Plate; 2],
    /// Whether it holds the cymbals; else its hands are bare where they would be.
    held: bool,
    /// How far its key is turned (turns), and whether it whirls.
    key: f64,
    whirl: f64,
    /// How far its tail's stick is off its hat, 0 on it, 1 up.
    tail: f64,
    /// How far each foot is up, and how far they are out to the sides (0 it stands, 1 it sits).
    feet: P,
    sits: f64,
}

/// Its cymbals at its sides; clapped together before its belly; wide open.
const AT_REST: [Plate; 2] = pair(1.62, -0.2, (0.42, 0.95), 0.12);
const TOGETHER: [Plate; 2] = pair(0.24, -0.15, (0.24, 1.0), 0.0);
const WIDE: [Plate; 2] = pair(2.35, -0.55, (0.62, 1.2), 0.42);
/// Round what stands before it.
const SHUT: [Plate; 2] = pair(0.86, -2.3, (0.4, 1.42), 0.0);

/// It stands and grins.
const STANDS: Toy = Toy {
    at: (0.0, 0.0),
    high: 0.0,
    tip: 0.0,
    out: 1.0,
    face: GRIN,
    nod: (0.0, 0.0),
    hat: 0.0,
    open: false,
    plates: AT_REST,
    held: true,
    key: 0.0,
    whirl: 0.0,
    tail: 0.6,
    feet: (0.0, 0.0),
    sits: 0.0,
};

/// How big its head is, and where the middle of its skull is over the ball's.
const HEAD: f64 = 1.1;
const NECK: f64 = 1.62;
/// Where on its head its hat sits, and the middle of the hole in it that the hat is the lid of.
const BROW: f64 = 0.7;
const HOLE: f64 = 0.64;
/// The heights of what is behind its ball, its head and arms, and its cymbals.
const BEHIND: f64 = LOW;
const BEFORE: f64 = MID + 0.3;

impl Toy {
    /// From how it stands to how `o` stands, `u` of the way.
    fn to(&self, o: &Toy, u: f64) -> Toy {
        let l = |a: f64, b: f64| lerp(a, b, u);
        Toy {
            at: along(self.at, o.at, u),
            high: l(self.high, o.high),
            tip: l(self.tip, o.tip),
            out: l(self.out, o.out),
            face: self.face.to(&o.face, u),
            nod: along(self.nod, o.nod, u),
            hat: l(self.hat, o.hat),
            open: if u < 0.5 { self.open } else { o.open },
            plates: [self.plates[0].to(&o.plates[0], u), self.plates[1].to(&o.plates[1], u)],
            held: if u < 0.5 { self.held } else { o.held },
            key: l(self.key, o.key),
            whirl: l(self.whirl, o.whirl),
            tail: l(self.tail, o.tail),
            feet: along(self.feet, o.feet, u),
            sits: l(self.sits, o.sits),
        }
    }

    /// Its own page, `h` over the real one.
    fn place(&self, h: f64) -> Place {
        let at = (self.at.0, self.at.1 - 0.7 * self.high);
        Place::facing(up(at, h + 0.6 * self.high), self.tip)
    }

    /// The page of its head, in the head's own units, when it has come `k` of the way out of its ball.
    fn skull(&self, k: f64) -> Place {
        let c = (self.place(BEFORE)).point((0.0, lerp(0.5, NECK, k.min(1.0)) + 0.35 * self.nod.0));
        Place::facing(up(c, BEFORE + 0.6 * self.high), self.tip + self.nod.1).scaled(HEAD * k, HEAD * k)
    }
}

/// Draws the toy, and has its ball (`s.who`) where it is.
fn toy(fx: &mut Fx, s: &Strike, y: &Toy) {
    if not_there_yet(s) {
        return;
    }
    let home = (y.at.0 - s.me.0, y.at.1 - s.me.1);
    fx.pose(
        s.who,
        Pose {
            off: (home.0, home.1 - 0.7 * y.high),
            lift: 0.6 * y.high,
            roll: y.tip * 180.0 / PI,
            ..Pose::REST
        },
    );
    let k = y.out.clamp(0.0, 1.15);
    if k < 0.05 {
        return;
    }
    behind(fx, y, k);
    let pl = y.place(BEFORE);
    // its arms, and what it holds in them
    let hands = y.plates.map(|p| {
        let sg = p.at.0.signum();
        let in_hand = if y.held { 0.55 * p.r.0 } else { 0.0 };
        (p.at.0 * k + sg * in_hand, p.at.1 * k)
    });
    for (i, hand) in hands.into_iter().enumerate() {
        let sg = if i == 0 { -1.0 } else { 1.0 };
        let from = (sg * 0.86 * k, 0.42 * k);
        let bow = 0.32 + 0.2 * dist(from, hand);
        let mid = (0.5 * (from.0 + hand.0) + sg * bow, 0.5 * (from.1 + hand.1) + 0.06);
        let line = curve(from, mid, hand, 8);
        let mut t = Tool::new(pl);
        t.taper(&line, 0.21 * k, 0.18 * k, FUR);
        let lit: Vec<P> = line.iter().map(|p| (p.0 - 0.03, p.1 + 0.07)).collect();
        t.taper(&lit[1..8], 0.05 * k, 0.05 * k, FUR_HI).flat();
        t.oval(hand, 0.25 * k, 0.25 * k, FACE);
        fx.tool(t);
    }
    // its head
    let hp = y.skull(k);
    let mut t = Tool::new(hp);
    head(&mut t, &y.face);
    if y.open {
        t.oval((0.0, HOLE), 0.58, 0.21, FUR_HI)
            .flat()
            .oval((0.0, HOLE), 0.5, 0.15, EYE)
            .flat();
    }
    fx.tool(t);
    if y.hat >= 0.0 {
        let mut t = Tool::new(hp);
        drum(&mut t, (0.0, BROW + y.hat / HEAD), 0.6, 0.56, HEAD * k);
        fx.tool(t);
    }
    if y.held {
        for p in y.plates {
            let at = pl.point((p.at.0 * k, p.at.1 * k));
            cymbal(
                fx,
                up(at, BEFORE + 0.2 + 0.6 * y.high),
                (p.r.0 * k, p.r.1 * k),
                y.tip + p.turn,
            );
        }
    }
}

/// What of the toy is behind its ball: its tail with the stick, its key, its feet.
fn behind(fx: &mut Fx, y: &Toy, k: f64) {
    let pl = y.place(BEHIND);
    let mut t = Tool::new(pl);
    // its tail comes round and plays on its hat
    let top = NECK + HEAD * (BROW + 0.6) + y.hat.clamp(0.0, 0.4);
    let hold = (-1.5 * k, (top - 0.05 + 0.25 * y.tail) * k);
    let tail = smooth(
        &[
            (-0.5 * k, -0.75 * k),
            (-1.5 * k, -1.05 * k),
            (-2.3 * k, -0.1 * k),
            (-2.3 * k, 1.3 * k),
            (-1.85 * k, 2.3 * k),
            hold,
        ],
        5,
    );
    t.taper(&tail, 0.17 * k, 0.13 * k, FUR);
    fx.tool(t);
    let mut t = Tool::new(pl);
    let tap = (-0.4 * k, (top + 0.12 + 0.7 * y.tail) * k);
    let butt = along(hold, tap, -0.22);
    t.taper(&[butt, tap], 0.1 * k, 0.075 * k, WOOD)
        .oval(tap, 0.14 * k, 0.13 * k, WOOD)
        .oval(hold, 0.17 * k, 0.17 * k, FUR);
    fx.tool(t);
    key(fx, pl, (0.72 * k, 0.62 * k), 0.62, y.key, y.whirl, 1.12 * k);
    let mut t = Tool::new(pl);
    for (sg, lifted) in [(-1.0, y.feet.0), (1.0, y.feet.1)] {
        let c = (sg * (0.55 + 0.65 * y.sits) * k, (-1.12 + 0.2 * y.sits + lifted) * k);
        t.oval(c, 0.44 * k, 0.27 * k, FUR_LO)
            .oval((c.0, c.1 + 0.05), 0.38 * k, 0.2 * k, FUR)
            .flat()
            .oval((c.0 - 0.08, c.1 + 0.1), 0.18 * k, 0.07 * k, FUR_HI)
            .flat();
    }
    fx.tool(t);
}

/// A wind-up key on the page `pl`, its shaft from `c` along `an` (up from the right), turned by `turn` (turns) and
/// whirling so fast (0 to 1), `s` big.
fn key(fx: &mut Fx, pl: Place, c: P, an: f64, turn: f64, whirl: f64, s: f64) {
    let at = |on: f64, across: f64| {
        (
            c.0 + s * (on * cos(an) - across * sin(an)),
            c.1 + s * (on * sin(an) + across * cos(an)),
        )
    };
    let mut t = Tool::new(pl);
    t.taper(&[at(0.0, 0.0), at(0.62, 0.0)], 0.13 * s, 0.13 * s, STEEL_LO)
        .metal();
    let open = cos(TAU * turn);
    for sg in [-1.0, 1.0] {
        let m = at(0.82, 0.42 * open * sg);
        let wide = (0.44 * open.abs()).max(0.12);
        t.slab(&egg(m, (0.38 * s, wide * s), an, 0.0, TAU, 20), STEEL).metal();
        if wide > 0.24 {
            t.slab(&egg(m, (0.16 * s, 0.42 * wide * s), an, 0.0, TAU, 14), INK)
                .flat();
        }
    }
    fx.tool(t);
    if whirl > 0.05 {
        let mut t = Tool::new(pl);
        t.slab(&egg(at(0.82, 0.0), (0.4 * s, 0.92 * s), an, 0.0, TAU, 24), STEEL)
            .flat()
            .glass(0.55 * whirl);
        fx.tool(t);
    }
}

/// When the balls of a match's first turn land on their mats: it aims under the fight bill.
const LANDED: f64 = -0.15;

/// Whether this is a match's first turn.
fn opening(s: &Strike) -> bool {
    s.t - s.now < 4.5 * s.beat
}

/// Whether its ball is still on its way from the bill to its mat.
fn not_there_yet(s: &Strike) -> bool {
    opening(s) && s.b < LANDED
}

/// How it gets from `from` to `to` between the beats `b0` and `b1` in `n` hops, stiff as a toy: where it is, how high,
/// how far it leans; and the dust it lands in.
fn hops(fx: &mut Fx, s: &Strike, (from, to): (P, P), (b0, b1): P, n: u32, high: f64) -> (P, f64, f64) {
    let u = s.on(b0, b1) * f64::from(n);
    let i = u.floor().min(f64::from(n) - 1.0);
    let f = u - i;
    let each = (b1 - b0) / f64::from(n);
    for j in 1..=n {
        let age = s.since(b0 + each * f64::from(j));
        if (0.0..0.32).contains(&age) {
            let p = along(from, to, f64::from(j) / f64::from(n));
            fx.dust((p.0, p.1 + 1.25), 0.75, age / 0.32, s.seed + 40 + u64::from(j));
        }
    }
    let lean = if i as i64 % 2 == 0 { 1.0 } else { -1.0 };
    (
        along(from, to, (i + eio(f)) / f64::from(n)),
        high * bump(f),
        0.2 * lean * bump(f),
    )
}

// ---- Clap trap: you are what is between the cymbals

/// How far behind the enemy it stands to clap, balls up the page.
const BACK: f64 = 2.3;

/// The act of Clap trap.
fn clap_trap(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let Some(shot) = s.shots.first() else { return };
    let c = s.aim.unwrap_or(shot.at(1.0).0);
    let over = (c.0, c.1 - BACK);
    let first = s.blows.first().filter(|b| b.slot == 0);
    let y = trapper(fx, s, over);
    toy(fx, s, &y);
    if not_there_yet(s) {
        // (its cymbals are there before it)
        let pl = y.place(BEFORE);
        for p in y.plates {
            let shake = 0.04 * sin(70.0 * s.t);
            cymbal(fx, up(pl.point((p.at.0 + shake, p.at.1)), BEFORE), p.r, p.turn);
        }
    }
    if s.age >= 0.0 {
        fx.star(up(c, LOW), 2.9, s.col, s.now, s.seed);
        for (sg, a) in [(-1.0, PI), (1.0, 0.0)] {
            for i in 0..2 {
                let n = f64::from(i);
                let u = seg(s.now, 0.05 * n, 0.4 + 0.1 * n);
                if u < 1.0 {
                    fx.arc3(
                        up((c.0 + sg * 0.9, c.1), BEFORE),
                        0.9 + 0.5 * n + 0.9 * eo(u),
                        a - 0.6,
                        a + 0.6,
                        0.15 * (1.0 - u),
                        BRASS_HI,
                        1.0,
                    );
                }
            }
        }
    }
    if let Some(b) = first.filter(|b| !(b.popped && b.landed()) && !b.shielded) {
        match ends(s) {
            Ends::Soap if s.b >= SPINS.0 => slips(fx, s, b.ball, c),
            Ends::Pearl if s.b >= SPINS.0 => pearl(fx, s, b.ball, c),
            _ => pressed(fx, s, b.ball, b.glass, c),
        }
    }
    blasts(fx, s);
}

/// The blows of its blast on the balls round the one it claps look as they do everywhere.
fn blasts(fx: &mut Fx, s: &Strike) {
    for b in s
        .blows
        .iter()
        .filter(|b| matches!(b.kind, HitKind::Ring | HitKind::Splash))
    {
        let hit = Hit {
            light: 0.0,
            dust: 0.0,
            ..Hit::FULL
        };
        land(fx, s, b, &hit);
    }
}

/// What the enemy is once it has been clapped; one after the other.
#[derive(Clone, Copy, PartialEq)]
enum Ends {
    /// Thin as a coin, and it spins on its edge.
    Coin,
    /// As slippery as a cake of soap: out it squirts, and comes down on the toy's own head.
    Soap,
    /// A pearl: the cymbals are a shell, it opens, and there it lies; and it snaps shut.
    Pearl,
}

/// Which it is this time. (A ball that is gone, a dome and one of its own have ways of their own.)
fn ends(s: &Strike) -> Ends {
    let goes_on = |b: &Blow| b.ball != s.who && !b.shielded && !b.popped;
    if opening(s) || s.blows.is_empty() || !s.blows.iter().filter(|b| b.slot == 0).all(goes_on) {
        return Ends::Coin;
    }
    match s.nth % 3 {
        0 => Ends::Coin,
        1 => Ends::Soap,
        _ => Ends::Pearl,
    }
}

/// When the soap squirts out, when it comes down on the toy's drum, first and for good, and when it climbs off, in beats.
const SQUIRTS: f64 = 0.24;
const BONKS: P = (1.0, 1.7);
const CLIMBS: f64 = 2.6;

/// Where the toy waits for it: on the enemy's own mat, a little nearer to us; and where a ball lies on its drum.
fn waits(c: P) -> (P, P) {
    ((c.0, c.1 + 1.0), (c.0, c.1 - 2.6))
}

/// The ball `ball` out of the cymbals like a cake of soap: close past the lamp, down on the toy's drum, once more up,
/// and it sits in it; then it climbs down to its mat at `c`.
fn slips(fx: &mut Fx, s: &Strike, ball: usize, c: P) {
    let (_, crown) = waits(c);
    let side = -s.dir();
    let (p, lift, roll) = if s.b < BONKS.0 {
        let u = s.on(SQUIRTS, BONKS.0);
        let p = along(c, crown, eio(u));
        (
            (p.0 + side * 2.9 * bump(u), p.1 - 0.4 * bump(u)),
            8.5 * bump(u),
            540.0 * u,
        )
    } else if s.b < BONKS.1 {
        let u = s.on(BONKS.0, BONKS.1);
        (
            (crown.0 - side * 0.5 * bump(u), crown.1 - 0.9 * bump(u)),
            5.0 * bump(u),
            540.0 + 360.0 * u,
        )
    } else if s.b < CLIMBS {
        let rocks = ring(s.since(BONKS.1), 4.0, 0.7);
        ((crown.0, crown.1 + 0.35), 0.0, 900.0 + 14.0 * rocks)
    } else {
        let u = s.on(CLIMBS, CLIMBS + 0.55);
        let p = along((crown.0, crown.1 + 0.35), c, eio(u));
        ((p.0, p.1 - 0.5 * bump(u)), 3.2 * bump(u), 900.0 + 180.0 * eio(u))
    };
    let flat = fade(s.since(BONKS.0), 0.14) + fade(s.since(BONKS.1), 0.2) + fade(s.since(CLIMBS + 0.55), 0.2);
    let long = if s.b < BONKS.0 {
        0.30 * (1.0 - s.on(SQUIRTS, 0.6))
    } else {
        0.0
    };
    fx.pose(
        ball,
        Pose {
            off: (p.0 - c.0, p.1 - c.1),
            lift,
            roll,
            squash: long - 0.24 * flat,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    // it is wet: suds behind it, and drops where it slipped out
    if s.b < BONKS.0 {
        fx.splash(
            up(c, MID),
            Some(-PI / 2.0 + 0.5 * side),
            s.since(SQUIRTS),
            0.5,
            12,
            8.0,
            hex(0xa8e4ff),
            s.seed + 21,
        );
        for i in 0..6u64 {
            let b0 = SQUIRTS + 0.09 * i as f64;
            let u = s.on(b0, b0 + 0.55);
            if u > 0.0 && u < 1.0 {
                let v = seg(b0, SQUIRTS, BONKS.0);
                let q = along(c, crown, eio(v));
                let q = (q.0 + side * 2.9 * bump(v), q.1 - 0.4 * bump(v) + 0.5 * u);
                let r = (0.22 + 0.16 * rnd(s.seed, 30 + i)) * (1.0 - ei(u));
                let mut t = Tool::new(Place::facing(up(q, BEFORE), 0.0));
                t.dot((0.0, 0.0), r, hex(0xeafaff))
                    .flat()
                    .dot((-0.3 * r, 0.3 * r), 0.32 * r, WHITE)
                    .flat();
                fx.tool(t);
            }
        }
    }
    let top = (crown.0, crown.1 + 0.8);
    ting(fx, top, BEFORE + 1.0, (1.2, 2.6), 11, 0.1, s.since(BONKS.0) / 0.26);
    ting(fx, top, BEFORE + 1.0, (1.2, 2.9), 13, 0.3, s.since(BONKS.1) / 0.30);
}

/// How the toy takes it: it looks at its empty cymbals, looks up, steps where the enemy was, and has it on its head.
fn bonked(fx: &mut Fx, s: &Strike, over: P, c: P, shut: Toy) -> Toy {
    let (front, _) = waits(c);
    let looks_up = Face {
        look: (0.0, 1.0),
        gape: 0.35,
        ..GRIN
    };
    if s.b < BONKS.0 {
        let u = s.on(0.35, 0.8);
        let far = -s.dir() * bump(s.on(SQUIRTS, BONKS.0));
        let waiting = Toy {
            at: along(over, front, eio(u)),
            high: 0.9 * bump(u),
            face: Face {
                look: (far, 1.0),
                ..looks_up
            },
            plates: pair(2.0, 0.15, (0.5, 1.05), 0.55),
            nod: (0.12, 0.10 * far),
            hat: 0.0,
            ..STANDS
        };
        if (0.0..0.3).contains(&s.since(0.8)) {
            fx.dust((front.0, front.1 + 1.25), 0.9, s.since(0.8) / 0.3, s.seed + 61);
        }
        return shut.to(&waiting, eo(s.on(0.2, 0.55)));
    }
    let hit = fade(s.since(BONKS.0), 0.35).max(fade(s.since(BONKS.1), 0.45));
    let dazed = pop(s.on(BONKS.1, BONKS.1 + 0.25)) * (1.0 - s.on(CLIMBS + 0.1, CLIMBS + 0.35));
    let first = 1.0 - s.on(BONKS.1, BONKS.1 + 0.1);
    let y = Toy {
        at: (front.0, front.1 + 0.25 * hit),
        tip: 0.06 * dazed.min(1.0) * sin(TAU * s.b),
        face: Face {
            look: (0.0, 1.0 * first),
            daze: dazed.clamp(0.0, 1.0),
            lids: (0.85 * hit).max(0.3 * dazed).min(1.0),
            gape: 0.3 + 0.7 * hit,
        },
        nod: (-0.45 * hit - 0.15 * dazed.min(1.0), 0.0),
        plates: pair(2.0, 0.15, (0.5, 1.05), 0.55),
        sits: dazed.clamp(0.0, 1.0),
        key: 1.5 * eo(s.on(BONKS.0, CLIMBS)),
        ..STANDS
    };
    let y = y.to(&Toy { plates: AT_REST, ..y }, eo(s.on(BONKS.1, BONKS.1 + 0.3)));
    let (at, high, tip) = hops(fx, s, (front, s.me), (2.75, 3.6), 3, 1.0);
    Toy {
        at: if s.b < 2.75 { y.at } else { at },
        high: y.high + high,
        tip: y.tip + tip,
        out: 1.0 - ei(s.on(3.65, 4.0)),
        ..y
    }
}

/// The shell: when it stirs, when it opens, when it snaps shut, and when it is a pair of cymbals again, in beats.
const STIRS: P = (0.45, 0.75);
const PARTS: P = (0.75, 1.0);
const BITES: f64 = 1.95;
const SNAPS: f64 = 2.6;

/// The edge of a scallop shell on its hinge `c`, `rx` to either side and `ry` high (below 0 it hangs down), in eight ribs.
fn scallop(c: P, rx: f64, ry: f64) -> Vec<P> {
    (0..=48)
        .map(|i| {
            let a = PI * f64::from(i) / 48.0;
            let r = 0.92 + 0.10 * sin(8.0 * a).abs();
            (c.0 + rx * r * cos(a), c.1 + ry * r * sin(a))
        })
        .collect()
}

/// One half of the shell on `t`: brass as the cymbal it was, its ribs from the hinge to the edge.
fn half_shell(t: &mut Tool, c: P, rx: f64, ry: f64) {
    t.slab(&scallop(c, rx, ry), BRASS);
    t.slab(
        &scallop((c.0 - 0.10 * rx, c.1 + 0.10 * ry), 0.62 * rx, 0.74 * ry),
        BRASS_HI,
    )
    .flat();
    for i in 1..8 {
        let a = PI * f64::from(i) / 8.0;
        let on = |r: f64| (c.0 + rx * r * cos(a), c.1 + ry * r * sin(a));
        t.rod(on(0.18), on(0.90), 0.05, GROOVE).flat();
    }
}

/// The cymbals have shut on the enemy like the two halves of a shell. It stirs; it opens; and on pink velvet there lies the
/// loveliest pearl in the world. And snap.
fn pearl(fx: &mut Fx, s: &Strike, ball: usize, c: P) {
    /// The pink inside, and the same in the shade.
    const VELVET: Col = hex(0xff8fbe);
    const SHADE: Col = hex(0xd9588f);
    /// Where the two halves meet, under the ball's middle.
    const LIP: P = (0.0, -0.42);
    if s.b >= SNAPS {
        fx.pose(
            ball,
            Pose {
                squash: 0.5 * ring(s.since(SNAPS), 3.5, 0.8),
                ..Pose::REST
            },
        );
        ting(fx, c, BEFORE, (1.1, 2.3), 12, 0.1, s.since(SNAPS) / 0.26);
        return;
    }
    let open = pop(s.on(PARTS.0, PARTS.1)) * (1.0 - s.on(BITES - 0.06, BITES + 0.02));
    let stirs = bump(s.on(STIRS.0, STIRS.1)) + bump(s.on(BITES + 0.15, SNAPS));
    let roll = 0.10 * stirs * sin(s.t * 46.0);
    let k = lerp(0.62, 1.0, pop(s.on(SPINS.0, SPINS.0 + 0.2))) * (1.0 + 0.10 * fade(s.since(BITES), 0.2));
    let place = |h: f64| Place::facing(up(c, h), roll).scaled(k, k);
    let lies = seg(open, 0.3, 1.0);
    fx.pose(
        ball,
        Pose {
            off: (0.0, -0.10 * lies),
            size: lerp(0.80, 0.96, lies),
            white: 0.42 * lies,
            roll: 5.0 * sin(TAU * 0.5 * s.b) * lies,
            ..Pose::REST
        },
    );
    if open > 0.3 {
        // the upper half stands up behind it
        let mut t = Tool::new(place(LOW));
        half_shell(&mut t, LIP, 2.20, 2.08 * open);
        t.slab(&scallop(LIP, 1.90, 1.79 * open), SHADE).flat();
        t.slab(&scallop(LIP, 1.72, 1.60 * open), VELVET).flat();
        for i in 1..8 {
            let a = PI * f64::from(i) / 8.0;
            t.rod(
                (LIP.0 + 0.5 * cos(a), LIP.1 + 0.5 * open * sin(a)),
                (LIP.0 + 1.60 * cos(a), LIP.1 + 1.48 * open * sin(a)),
                0.05,
                SHADE,
            )
            .flat();
        }
        t.oval(LIP, 1.80, 0.42, SHADE)
            .flat()
            .oval((LIP.0, LIP.1 + 0.05), 1.55, 0.30, VELVET)
            .flat();
        fx.tool(t);
    }
    let mut t = Tool::new(place(BEFORE + 0.5));
    if open <= 0.3 {
        half_shell(&mut t, LIP, 1.95, 1.85 * (1.0 - open));
    }
    half_shell(&mut t, LIP, 2.0, -1.05);
    t.rod((-1.75, LIP.1), (1.75, LIP.1), 0.07, BRASS_LO).flat();
    fx.tool(t);
    if lies > 0.0 {
        // how it gleams: rays behind it, and a star that wanders over it
        let gleam = lies * (1.0 - s.on(BITES - 0.1, BITES));
        let mut t = Tool::new(Place::facing(up((c.0, c.1 - 0.1), BEFORE + 0.6), 0.0));
        t.taper(
            &egg((0.0, 0.0), (0.80, 0.80), 0.0, 1.9, 1.1, 8),
            0.10 * gleam,
            0.03,
            WHITE,
        )
        .flat();
        for (i, (x, y)) in [(-0.55, 0.62), (0.68, 0.30), (0.05, 0.90)].into_iter().enumerate() {
            let twinkles = bump(s.on(1.0 + 0.28 * i as f64, 1.4 + 0.28 * i as f64)) * gleam;
            if twinkles > 0.05 {
                let r = 0.62 * twinkles;
                let star: Vec<P> = (0..8)
                    .map(|j| polar((x, y), PI * f64::from(j) / 4.0, if j % 2 == 0 { r } else { 0.24 * r }))
                    .collect();
                t.slab(&star, WHITE).flat();
            }
        }
        fx.tool(t);
        ting(
            fx,
            (c.0, c.1 - 0.4),
            BEFORE,
            (2.2, 3.5),
            15,
            0.05,
            s.since(PARTS.0 + 0.1) / 0.34,
        );
        fx.lit(up(c, 2.6), hex(0xffd0e4), 0.7 * gleam, 3.4);
    }
    ting(fx, c, BEFORE + 0.6, (1.7, 3.0), 12, 0.2, s.since(BITES) / 0.26);
}

/// How the toy takes that: puzzled; then it claps its paws to its cheeks and bends over it; and jumps out of its skin.
fn adores(fx: &mut Fx, s: &Strike, over: P, shut: Toy) -> Toy {
    let paws = |x: f64, y: f64| {
        [
            Plate {
                at: (-x, y),
                ..AT_REST[0]
            },
            Plate {
                at: (x, y),
                ..AT_REST[1]
            },
        ]
    };
    let puzzled = Toy {
        // (half a step back: there is something in it)
        at: (over.0, over.1 - 0.5),
        face: Face {
            look: (0.0, -1.0),
            gape: 0.1,
            ..GRIN
        },
        nod: (-0.25, 0.10 * sin(TAU * s.b)),
        plates: paws(1.35, -0.35),
        held: false,
        ..STANDS
    };
    let smitten = Toy {
        face: Face {
            look: (0.0, -1.0),
            gape: 0.85,
            ..GRIN
        },
        nod: (-0.40, 0.10 * sin(TAU * 0.5 * s.b)),
        plates: paws(1.02, 0.95),
        tail: 1.0,
        ..puzzled
    };
    let leaps = bump(s.on(BITES, BITES + 0.45));
    let shocked = Toy {
        face: Face {
            look: (0.0, -1.0),
            gape: 1.0,
            ..GRIN
        },
        hat: 0.7 * leaps,
        high: 1.5 * leaps,
        plates: paws(1.75, 1.45),
        ..puzzled
    };
    if s.b < SNAPS {
        let grip = Toy { held: false, ..shut };
        let y = grip.to(&puzzled, eo(s.on(SPINS.0, 0.5)));
        let y = y.to(&smitten, eo(s.on(PARTS.0 + 0.1, PARTS.1 + 0.1)));
        let y = y.to(&shocked, eo(s.on(BITES, BITES + 0.08)));
        let reaches = Toy {
            at: over,
            plates: paws(1.0, -1.6),
            ..puzzled
        };
        return y.to(&reaches, eio(s.on(BITES + 0.42, SNAPS)));
    }
    let y = Toy {
        plates: SHUT,
        held: true,
        ..puzzled
    }
    .to(&STANDS, eo(s.on(SNAPS, 2.9)));
    let (at, high, tip) = hops(fx, s, (over, s.me), (2.9, 3.65), 2, 1.0);
    Toy {
        at,
        high,
        tip,
        out: 1.0 - ei(s.on(3.65, 4.0)),
        ..y
    }
}

/// The radius of the coin the enemy has become.
const COIN: f64 = 1.2;

/// What becomes of the ball `ball` between the cymbals: it looks up, it is clapped, it is as thin as a coin, spins on
/// its edge as one does on a table, slower and slower, and springs back.
fn pressed(fx: &mut Fx, s: &Strike, ball: usize, glass: Col, c: P) {
    if s.b < 0.0 {
        let fear = s.on(-1.4, -0.9);
        fx.pose(
            ball,
            Pose {
                off: (0.05 * fear * sin(75.0 * s.t), 0.0),
                size: 1.0 - 0.06 * fear,
                ..Pose::REST
            },
        );
        return;
    }
    if s.age <= 0.0 || s.b < SPINS.0 {
        fx.pose(
            ball,
            Pose {
                squash: -0.5,
                white: 0.85,
                ..Pose::REST
            },
        );
        return;
    }
    if s.b >= SPINS.1 {
        // plop: it is round again
        fx.pose(
            ball,
            Pose {
                size: 1.0 + 0.3 * ring(s.since(SPINS.1), 3.0, 0.6),
                ..Pose::REST
            },
        );
        ting(fx, c, BEFORE, (1.1, 1.9), 10, 0.3, s.since(SPINS.1) / 0.22);
        return;
    }
    let u = s.on(SPINS.0, SPINS.1);
    let face = cos(PI * (0.5 + 3.5 * u * (1.5 - 0.5 * u))).abs();
    let wide = (COIN * face).max(0.05);
    let hop = 0.5 * bump(s.on(SPINS.0, SPINS.0 + 0.3));
    if wide > 0.4 * COIN {
        let q = (wide - COIN) / (COIN + 0.55 * wide);
        fx.pose(
            ball,
            Pose {
                off: (0.0, -hop),
                size: COIN / (1.0 - 0.55 * q),
                squash: q,
                white: 0.5 * (1.0 - face) * (1.0 - u),
                ..Pose::REST
            },
        );
        // its rim: it is as flat as money
        let mut t = Tool::new(Place::facing(up((c.0, c.1 - hop), MID + 0.1), 0.0));
        let ring = |k: f64| egg((0.0, 0.0), (wide - k, COIN - k), 0.0, 0.0, TAU, 32);
        t.taper(&ring(0.05), 0.09, 0.09, mix(glass, WHITE, 0.35));
        t.taper(&ring(0.22), 0.03, 0.03, mix(glass, INK, 0.45)).flat();
        fx.tool(t);
    } else {
        fx.pose(
            ball,
            Pose {
                size: 0.0,
                ..Pose::REST
            },
        );
        coin(fx, up((c.0, c.1 - hop), MID + 0.1), (wide, COIN), glass);
    }
}

/// While the enemy spins as a coin, in beats.
const SPINS: P = (0.24, 1.5);

/// The enemy clapped flat, nearly on its edge to us: `wide` is how much of its face one sees, `r` its radius.
fn coin(fx: &mut Fx, at: P3, (wide, r): P, glass: Col) {
    const THICK: f64 = 0.1;
    let mut t = Tool::new(Place::facing(at, 0.0));
    let mut all = egg((THICK, 0.0), (wide, r), 0.0, -0.5 * PI, PI, 14);
    all.extend(egg((-THICK, 0.0), (wide, r), 0.0, 0.5 * PI, PI, 14));
    t.slab(&all, mix(glass, INK, 0.3))
        .oval((-THICK, 0.0), wide, r, mix(glass, WHITE, 0.35))
        .flat()
        .oval((-THICK, 0.0), 0.75 * wide, 0.85 * r, glass)
        .flat();
    fx.tool(t);
}

/// The dome it clapped has thrown it back: over and over from `over` through the air to its mat, where it lands on the
/// beat `lands` and does not know what has hit it.
fn thrown_back(s: &Strike, over: P, lands: f64) -> Toy {
    let u = s.on(0.25, lands);
    let daze = 1.0 - s.on(3.0, 3.4);
    Toy {
        at: along(over, s.me, u),
        high: 5.0 * bump(u),
        tip: -TAU * s.dir() * u,
        face: Face {
            look: (0.0, 0.0),
            daze,
            lids: 0.35 * daze * u,
            gape: 0.6 * (1.0 - s.on(lands, lands + 0.4)),
        },
        plates: WIDE,
        key: 3.0 * u,
        out: 1.0 - ei(s.on(3.65, 4.0)),
        ..STANDS
    }
}

/// How the toy stands through Clap trap; `over` is where it claps.
fn trapper(fx: &mut Fx, s: &Strike, over: P) -> Toy {
    let down = Face {
        look: (0.0, -1.0),
        ..GRIN
    };
    let turned = 1.2 * s.b;
    let open = Toy {
        at: over,
        face: Face { gape: 0.4, ..down },
        plates: WIDE,
        key: turned,
        ..STANDS
    };
    let shut = Toy {
        at: over,
        face: Face { gape: 1.0, ..down },
        plates: SHUT,
        ..STANDS
    };
    if opening(s) && s.b < 0.0 {
        // (no time to walk up: it is simply there)
        return open.to(&shut, ei(s.on(LANDED, -0.01)));
    }
    if s.b < -3.5 {
        return Toy {
            at: s.me,
            out: pop(s.on(-4.0, -3.72)),
            plates: pair(lerp(1.62, 0.24, ei(s.on(-3.66, -3.5))), -0.17, (0.36, 0.97), 0.0),
            key: turned,
            ..STANDS
        };
    }
    if s.b < -1.5 {
        // tink; and then it comes, hop by hop
        let y = Toy {
            at: s.me,
            plates: TOGETHER,
            key: turned,
            ..STANDS
        }
        .to(&STANDS, eo(s.on(-3.45, -3.1)));
        let (at, high, tip) = hops(fx, s, (s.me, over), (-3.5, -1.5), 4, 1.0);
        ting(
            fx,
            (s.me.0, s.me.1),
            BEFORE + 0.5,
            (1.1, 2.0),
            10,
            0.2,
            s.since(-3.5) / 0.2,
        );
        return Toy {
            at,
            high,
            tip,
            face: GRIN.to(&down, s.on(-2.1, -1.7)),
            tail: 0.5 + 0.5 * cos(TAU * 2.0 * s.b),
            feet: (0.25 * tip.max(0.0) / 0.2, 0.25 * (-tip).max(0.0) / 0.2),
            key: turned,
            ..y
        };
    }
    if s.b < -0.2 {
        // krr-r-r-k: three clicks of the ratchet
        let n = 3.0;
        let u = s.on(-1.45, -0.98) * n;
        let click = (u.floor() + pop(((u - u.floor()) * 2.2).min(1.0))) / n;
        let y = Toy {
            at: over,
            face: down,
            key: turned,
            ..STANDS
        }
        .to(&open, click.min(1.05));
        let holds = s.on(-0.95, -0.2);
        return Toy {
            at: (over.0 + 0.035 * holds * sin(90.0 * s.t), over.1),
            nod: (-0.2 * holds, 0.0),
            whirl: holds,
            ..y
        };
    }
    if s.age <= 0.0 {
        return open.to(&shut, ei(s.on(-0.2, -0.01)));
    }
    let thrown = s.blows.iter().find(|b| b.ball == s.who);
    if let Some(b) = thrown.filter(|_| s.b > 0.25) {
        return thrown_back(s, over, 0.5 * b.slot as f64);
    }
    let shaken = 0.05 * sin(120.0 * s.t) * fade(s.age, 0.3);
    let hat = 1.15 * bump(s.on(0.0, 0.55)) + 0.2 * bump(s.on(0.55, 0.75));
    let shut = Toy {
        at: (over.0 + shaken, over.1),
        hat,
        ..shut
    };
    if s.b > SPINS.0 {
        match ends(s) {
            Ends::Soap => return bonked(fx, s, over, (over.0, over.1 + BACK), shut),
            Ends::Pearl => return adores(fx, s, over, shut),
            Ends::Coin => {}
        }
    }
    let away = Toy {
        at: over,
        hat,
        face: Face { gape: 0.5, ..down },
        plates: pair(2.1, -1.1, (0.55, 1.1), 0.3),
        key: turned,
        ..STANDS
    };
    if s.b < 1.7 {
        return shut.to(&away, eo(s.on(0.18, 0.6)));
    }
    let y = away.to(&STANDS, eo(s.on(1.65, 1.95)));
    let (at, high, tip) = hops(fx, s, (over, s.me), (2.0, 3.5), 3, 1.0);
    Toy {
        at,
        high,
        tip,
        key: turned,
        out: 1.0 - ei(s.on(3.65, 4.0)),
        ..y
    }
}

// ---- HEAD EMPTY: there is somebody in its head

/// The tiny one that lives under its hat, round the middle of its chest: a ball and a half high.
#[derive(Clone, Copy, Debug)]
struct Tiny {
    /// How far its cymbals are shut, 0 to 1.
    shut: f64,
    /// How far its lids are down, and where it looks.
    lids: f64,
    look: P,
    /// How far its hat is off its head.
    hat: f64,
}

/// It looks at us, its cymbals open.
const TINY: Tiny = Tiny {
    shut: 0.0,
    lids: 0.0,
    look: (0.0, 0.0),
    hat: 0.0,
};

/// Draws the tiny one at `at`, turned by `roll`, `k` big.
fn tiny(fx: &mut Fx, at: P3, roll: f64, k: f64, y: &Tiny) {
    if k < 0.05 {
        return;
    }
    let pl = Place::facing(at, roll).scaled(k, k);
    let mut t = Tool::new(pl);
    // its feet, its belly, its arms
    for sg in [-1.0, 1.0] {
        t.oval((sg * 0.2, -0.72), 0.19, 0.11, FUR_LO);
    }
    t.oval((0.0, -0.4), 0.36, 0.36, FUR)
        .oval((0.0, -0.42), 0.21, 0.24, FACE)
        .flat();
    let x = lerp(0.72, 0.13, y.shut);
    for sg in [-1.0, 1.0] {
        t.taper(
            &[
                (sg * 0.28, -0.22),
                (sg * (0.5 * x + 0.32), -0.2),
                (sg * (x + 0.06), -0.3),
            ],
            0.09 * k,
            0.08 * k,
            FUR,
        );
    }
    // its head: mostly eyes and teeth
    for sg in [-1.0, 1.0] {
        t.oval((sg * 0.47, 0.22), 0.21, 0.21, FUR_LO)
            .oval((sg * 0.47, 0.22), 0.13, 0.13, FACE)
            .flat();
    }
    t.oval((0.0, 0.22), 0.46, 0.42, FUR)
        .oval((0.0, 0.05), 0.35, 0.23, FACE)
        .flat();
    for sg in [-1.0, 1.0] {
        let c = (sg * 0.17, 0.3);
        t.oval(c, 0.175, 0.175, EYE).flat().oval(c, 0.145, 0.145, WHITE).flat();
        if y.lids > 0.5 {
            t.oval(c, 0.15, 0.15, FUR_LO)
                .flat()
                .bar(c.0 - 0.15, c.1 - 0.03, c.0 + 0.15, c.1 + 0.02, EYE)
                .flat();
        } else {
            t.oval((c.0 + 0.06 * y.look.0, c.1 + 0.06 * y.look.1), 0.065, 0.07, EYE)
                .flat();
        }
    }
    t.bar(-0.25, -0.12, 0.25, 0.09, EYE).flat();
    for i in 0..3 {
        let x = -0.215 + 0.147 * f64::from(i);
        t.bar(x, 0.0, x + 0.125, 0.06, WHITE).flat();
        t.bar(x, -0.09, x + 0.125, -0.03, WHITE).flat();
    }
    fx.tool(t);
    let mut t = Tool::new(pl);
    drum(&mut t, (0.0, 0.6 + y.hat), 0.27, 0.27, k);
    fx.tool(t);
    for sg in [-1.0, 1.0] {
        let p = pl.point((sg * x, -0.3));
        cymbal(fx, up(p, at.2 + 0.05), (0.19 * k, 0.46 * k), roll);
    }
}

/// The same from behind and head down: it is looking for something at the bottom of the glass, and all one sees of it is
/// what one sees of a monkey then: two pink cheeks, two feet that kick, a tail.
fn digging(fx: &mut Fx, at: P3, roll: f64, k: f64, t0: f64) {
    const CHEEK: Col = hex(0xf78f86);
    let pl = Place::facing(at, roll).scaled(k, k);
    let sway = 0.10 * sin(0.5 * t0);
    let mut t = Tool::new(pl);
    t.taper(
        &smooth(
            &[
                (0.0, 0.30),
                (0.10 + sway, 0.85),
                (0.02 + 2.0 * sway, 1.45),
                (0.48 + 2.0 * sway, 1.72),
                (0.66 + 2.0 * sway, 1.34),
                (0.38 + 2.0 * sway, 1.24),
            ],
            5,
        ),
        0.13 * k,
        0.09 * k,
        FUR,
    );
    fx.tool(t);
    let mut t = Tool::new(pl);
    for sg in [-1.0, 1.0] {
        let kick = 0.20 * sg * sin(t0);
        let foot = (sg * (0.78 + 0.5 * kick), 0.98 + kick);
        t.taper(
            &[(sg * 0.32, 0.12), (sg * 0.62, 0.52 + 0.4 * kick), foot],
            0.17 * k,
            0.13 * k,
            FUR,
        );
        // its sole looks at us, with three toes
        t.oval((foot.0 + 0.05 * sg, foot.1 + 0.12), 0.25, 0.29, FACE);
        for i in -1..=1 {
            t.oval(
                (foot.0 + 0.05 * sg + 0.16 * f64::from(i), foot.1 + 0.42),
                0.09,
                0.10,
                FACE,
            );
        }
    }
    t.oval((0.0, -0.28), 0.76, 0.62, FUR);
    for sg in [-1.0, 1.0] {
        t.oval((sg * 0.22, -0.02), 0.40, 0.38, FUR_LO).flat();
    }
    for sg in [-1.0, 1.0] {
        t.oval((sg * 0.22, -0.02), 0.34, 0.32, CHEEK).flat();
    }
    t.rod((0.0, 0.26), (0.0, -0.20), 0.045 * k, FUR_LO).flat();
    fx.tool(t);
}

/// What was in the enemy's head, in the order it is thrown out: when, and where to, from the ball.
const THROWN: [(f64, P); 3] = [(0.5, (-2.7, -1.2)), (1.0, (2.7, -0.5)), (1.5, (-2.3, 1.9))];

/// A light bulb, its glass up, `lit` 0 to 1; `k` big.
fn bulb(fx: &mut Fx, at: P3, roll: f64, k: f64, lit: f64) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.bar(-0.2, -0.62, 0.2, -0.3, STEEL)
        .metal()
        .bar(-0.21, -0.44, 0.21, -0.39, STEEL_LO)
        .flat()
        .bar(-0.21, -0.56, 0.21, -0.51, STEEL_LO)
        .flat();
    let glass = mix(hex(0x9a93a4), hex(0xffe14a), lit);
    t.slab(&[(-0.2, -0.32), (0.2, -0.32), (0.36, 0.0), (-0.36, 0.0)], glass)
        .flat()
        .oval((0.0, 0.16), 0.47, 0.45, glass)
        .oval((-0.15, 0.32), 0.13, 0.1, WHITE)
        .flat();
    t.taper(
        &[(-0.09, -0.3), (-0.13, 0.1), (0.0, -0.02), (0.13, 0.1), (0.09, -0.3)],
        0.035 * k,
        0.035 * k,
        mix(EYE, hex(0xe0701c), lit),
    )
    .flat();
    fx.tool(t);
}

/// A cogwheel's outline, `r` to the tips of its teeth.
fn cog(c: P, r: f64, turn: f64) -> Vec<P> {
    const TEETH: u32 = 8;
    (0..4 * TEETH)
        .map(|i| {
            let a = turn + TAU * (f64::from(i) + if i % 2 == 0 { 0.12 } else { -0.12 }) / f64::from(4 * TEETH);
            polar(c, a, if i % 4 < 2 { r } else { 0.72 * r })
        })
        .collect()
}

/// One of the things out of the enemy's head: the `n`th, `long` how far it is stretched (the spring).
fn oddment(fx: &mut Fx, n: usize, at: P3, roll: f64, lit: f64, long: f64) {
    match n {
        0 => bulb(fx, at, roll, 1.0, lit),
        1 => {
            let mut t = Tool::new(Place::facing(at, 0.0));
            t.slab(&cog((0.0, 0.0), 0.66, roll), BRASS)
                .oval((0.0, 0.0), 0.33, 0.33, BRASS_LO)
                .flat()
                .oval((0.0, 0.0), 0.17, 0.17, EYE)
                .flat();
            fx.tool(t);
        }
        _ => {
            let mut t = Tool::new(Place::facing(at, roll));
            let turns: Vec<P> = (0..=12)
                .map(|i| {
                    let x = if i == 0 || i == 12 {
                        0.0
                    } else if i % 2 == 0 {
                        0.3
                    } else {
                        -0.3
                    };
                    (x, long * (f64::from(i) / 12.0 - 0.5))
                })
                .collect();
            t.taper(&turns, 0.075, 0.075, STEEL).metal();
            fx.tool(t);
        }
    }
}

/// The act of HEAD EMPTY, until the tiny one is at home in the enemy ([`tenant`]).
fn head_empty(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let Some(shot) = s.shots.first() else { return };
    let hit = s.blows.first();
    let c = hit.map_or(shot.at(1.0).0, |b| b.at);
    let y = landlord(s);
    toy(fx, s, &y);
    // the way from its head to the enemy, hop by hop
    let loft = y.place(BEFORE + 0.15).point((0.0, NECK + HEAD * (BROW + 0.38)));
    let on = |u: f64| {
        let p = shot.at(u).0;
        (p.0, p.1 + 0.9)
    };
    let steps = [loft, on(0.36), on(0.58), on(0.8), (c.0, c.1 - 1.15)];
    if s.b < JUMPS {
        if !not_there_yet(s) {
            at_home(fx, s, &y, loft);
        }
        return;
    }
    if s.age <= 0.0 {
        jumps(fx, s, &steps);
        if let Some(b) = hit.filter(|_| s.age < 0.0) {
            fx.pose(
                b.ball,
                Pose {
                    squash: -0.12 * s.on(-1.0, -0.5),
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
        }
        return;
    }
    let Some(b) = hit else { return };
    fx.crown(
        up((c.0, c.1 - 0.85), BEFORE + 0.2),
        2.3,
        seg(s.now, 0.0, 0.55),
        b.glass,
        s.seed,
    );
    fx.splash(
        up((c.0, c.1 - 0.9), BEFORE + 0.2),
        Some(-PI / 2.0),
        s.age,
        0.7,
        9,
        7.0,
        b.glass,
        s.seed + 3,
    );
    let burst = homeless(s);
    if burst.is_none_or(|at| s.b < at) {
        if s.b < 0.42 {
            // in it goes, its feet last
            let u = ei(s.on(0.1, 0.42));
            let at = up((c.0, c.1 - lerp(1.02, 0.2, u)), BEFORE + 0.1);
            digging(fx, at, 0.15 * sin(38.0 * s.t), 1.15, 40.0 * s.t);
        } else if burst.is_some() {
            digs(fx, c, s.b, s.t, 1.0);
        }
    }
    for (n, (at, to)) in THROWN.into_iter().enumerate() {
        if s.b >= at && burst.is_none_or(|end| at < end) {
            throws(fx, s, n, at, (c, (c.0 + to.0 * s.dir(), c.1 + to.1)));
        }
    }
    if let Some(at) = burst.filter(|&at| s.b >= at) {
        let taken = b.shielded || !b.popped && s.blows.iter().all(|b| !b.popped);
        let from = if taken { (c.0 - 2.0 * s.dir(), c.1 + 0.5) } else { c };
        goes_home(fx, s, at, &[(from.0, from.1 - 0.1), steps[3], steps[2], steps[1], loft]);
    }
}

/// When the tiny one has nothing to live in any more, in beats: the ball has popped, or a dome has taken the blow. None
/// if it stays.
fn homeless(s: &Strike) -> Option<f64> {
    let stays = s.given.iter().any(|g| g.what == Wear::Frozen) || s.blows.is_empty();
    let pops = s
        .blows
        .iter()
        .find(|b| b.popped && Some(b.ball) == s.blows.first().map(|b| b.ball));
    (!stays).then(|| pops.map_or(0.1, |b| 0.5 * b.slot as f64 + 0.1))
}

/// Tink, tink: under the hat, at `loft`, sits the tiny one, and that is all that goes on in there.
fn at_home(fx: &mut Fx, s: &Strike, y: &Toy, loft: P) {
    let claps = |b: f64| ei(s.on(b - 0.2, b)) * (1.0 - s.on(b + 0.05, b + 0.3));
    let there = pop(s.on(-3.6, -3.35));
    tiny(
        fx,
        up(loft, BEFORE + 0.4),
        0.0,
        0.95 * there,
        &Tiny {
            shut: claps(-3.0).max(claps(-2.5)),
            ..TINY
        },
    );
    // (the near rim of the hole it stands in)
    let mut t = Tool::new(y.skull(1.0));
    let mut lip = egg((0.0, HOLE), (0.58, 0.21), 0.0, PI, PI, 12);
    lip.extend(egg((0.0, HOLE), (0.5, 0.13), 0.0, TAU, -PI, 12));
    t.slab(&lip, FUR_HI).flat();
    fx.tool(t);
    for b in [-3.0, -2.5] {
        ting(fx, loft, BEFORE + 0.6, (0.7, 1.6), 8, 0.2, s.since(b) / 0.2);
    }
}

/// How the tiny one gets along the `steps`, a hop each, `u` of the way (0 to 1): where it is, how high, how far through
/// the hop it is in, and which that is.
fn hop_by_hop(steps: &[P; 5], u: f64) -> (P, f64, f64, usize) {
    let u = 4.0 * u.min(0.999);
    let (i, f) = (u.floor(), u - u.floor());
    let n = i as usize;
    (along(steps[n], steps[n + 1], f), bump(f), f, n)
}

/// Hop, hop, hop, and head first into the enemy.
fn jumps(fx: &mut Fx, s: &Strike, steps: &[P; 5]) {
    let (at, up_, f, n) = hop_by_hop(steps, s.on(JUMPS, 0.0));
    let (high, turns) = if n == 3 {
        (2.6, PI * eio(seg(f, 0.25, 0.95)))
    } else {
        (1.5, 0.0)
    };
    let high = high * up_;
    let look = if cos(s.way) >= 0.0 { 1.0 } else { -1.0 };
    for (j, p) in steps.iter().enumerate().skip(1).take(3) {
        let age = s.since(JUMPS * (1.0 - 0.25 * j as f64));
        if (0.0..0.3).contains(&age) {
            fx.dust((p.0, p.1 + 0.7), 0.55, age / 0.3, s.seed + j as u64);
        }
    }
    tiny(
        fx,
        up((at.0, at.1 - 0.7 * high), BEFORE + 0.3 + 0.6 * high),
        turns * look + 0.15 * look * up_,
        1.12,
        &Tiny {
            shut: 0.2,
            look: (look, -0.4),
            hat: 0.25 * f * (1.0 - f),
            ..TINY
        },
    );
}

/// It sits there from the beat `at` on, with nothing round it any more; it applauds that as well, and goes home along
/// the `steps`.
fn goes_home(fx: &mut Fx, s: &Strike, at: f64, steps: &[P; 5]) {
    let falls = s.on(at, at + 0.35);
    let clap = |b: f64| ei(s.on(b - 0.2, b)) * (1.0 - s.on(b + 0.05, b + 0.3));
    let (p, high, f, _) = hop_by_hop(steps, s.on(HOME.0, HOME.1));
    let start = if s.b < HOME.0 { bump(falls) } else { 1.5 * high };
    let into = s.on(HOME.1, HOME.1 + 0.15);
    let looks = sin(TAU * s.on(at + 0.4, at + 1.4));
    for b in [2.0, 2.5] {
        ting(fx, steps[0], BEFORE + 0.5, (0.8, 1.6), 8, 0.2, s.since(b) / 0.2);
    }
    tiny(
        fx,
        up((p.0, p.1 - 0.7 * start), BEFORE + 0.3 + 0.6 * start),
        PI * s.dir() * (1.0 - eo(falls)) - 0.15 * s.dir() * high,
        1.12 * (1.0 - into),
        &Tiny {
            shut: clap(2.0).max(clap(2.5)),
            look: (if s.b < HOME.0 { looks } else { -s.dir() }, 0.0),
            hat: 0.25 * f * (1.0 - f) + 0.5 * bump(falls),
            ..TINY
        },
    );
}

/// While the tiny one that has nowhere to stay hops home, in beats.
const HOME: P = (2.7, 3.6);

/// The `n`th thing out of the enemy's head, thrown at the beat `at` from the ball at `from` to where it stays lying.
fn throws(fx: &mut Fx, s: &Strike, n: usize, at: f64, (from, to): (P, P)) {
    let age = s.since(at);
    let u = seg(age, 0.0, 0.62 * s.beat);
    let hop = seg(age, 0.62 * s.beat, 1.0 * s.beat);
    let high = 2.6 * bump(u) + 0.5 * bump(hop);
    let p = along((from.0, from.1 - 0.7), to, u);
    let spin = (1.0 - u) * 9.0 * if n.is_multiple_of(2) { -1.0 } else { 1.0 };
    let lies = [1.15, 0.4, 1.3][n] * s.dir();
    let lit = 1.0 - seg(age, 0.9 * s.beat, 1.5 * s.beat);
    let long = 1.5 + 0.7 * bump(u) + 0.35 * ring(age - 0.62 * s.beat, 5.0, 0.7);
    let h = if u < 1.0 { BEFORE + 0.3 + 0.6 * high } else { LOW };
    oddment(fx, n, up((p.0, p.1 - 0.7 * high), h), lies + spin, lit, long);
    if u >= 1.0 {
        fx.dust(
            to,
            0.8,
            seg(age, 0.62 * s.beat, 0.62 * s.beat + 0.3),
            s.seed + 70 + n as u64,
        );
    }
    if n == 0 && lit > 0.05 {
        fx.pool(p, 1.5, hex(0xffe14a), 0.4 * lit);
    }
}

/// When the tiny one jumps off its head, in beats.
const JUMPS: f64 = -2.0;

/// How the big one stands through HEAD EMPTY: its hat goes up, and when its tenant has left nobody is at home. (If that
/// one comes back, it waits for it.)
fn landlord(s: &Strike) -> Toy {
    let lid = |b0: f64, b1: f64| pop(s.on(b0, b0 + 0.24)) * (1.0 - ei(s.on(b1, b1 + 0.28)));
    let waits = homeless(s).is_some() && s.b > 0.0;
    let (lifted, leaves) = if waits {
        (lid(HOME.1 - 0.4, HOME.1 + 0.02), 3.82)
    } else {
        (lid(-3.62, JUMPS + 0.1), 0.9)
    };
    let bounce =
        0.25 * bump(s.on(-3.0, -2.75)) + 0.25 * bump(s.on(-2.5, -2.25)) + 0.2 * bump(s.on(JUMPS + 0.38, JUMPS + 0.6));
    let gone = s.on(JUMPS, JUMPS + 0.4) * if waits { 1.0 - s.on(HOME.1, HOME.1 + 0.15) } else { 1.0 };
    Toy {
        at: s.me,
        out: pop(s.on(-4.0, -3.72)) * (1.0 - ei(s.on(leaves, leaves + if waits { 0.18 } else { 0.4 }))),
        tip: 0.07 * sin(PI * s.b) * gone,
        face: Face {
            look: (0.0, lerp(1.0, 0.0, gone) * s.on(-3.6, -3.4)),
            daze: s.on(-3.6, -3.2).max(gone),
            lids: 0.4 * gone,
            gape: 0.0,
        },
        nod: (0.0, 0.12 * gone),
        hat: 1.45 * lifted + bounce,
        open: lifted > 0.1,
        key: 0.4 * s.b,
        tail: 0.5 + 0.5 * cos(TAU * s.b),
        ..STANDS
    }
}

/// How big the ball is with the tiny one in it.
const FULL: f64 = 1.32;

/// What the ball is until it has missed its turn: the tiny one is at home in it, and it is a tight fit.
fn tenant(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Frozen || w.b < 0.42 {
        return;
    }
    let c = w.at;
    if let Some(ends) = w.ended {
        thrown_out(fx, w, ends);
        return;
    }
    let k = lerp(1.0, FULL, pop(seg(w.b, 0.42, 0.62)));
    let mut pose = Pose {
        size: k,
        way: PI / 2.0,
        ..Pose::REST
    };
    if w.b < 1.95 {
        pose.squash = 0.14 * digs(fx, c, w.b, w.t, k);
    } else {
        // then it turns round, very pleased with itself, and claps: on every beat of its own turn, on every other one
        // after it
        let (each, loud) = if w.b < 4.4 { (1.0, 1.0) } else { (2.0, 0.5) };
        let from = (w.b / each).fract() * each;
        let clap = (1.0 - seg(from, 0.04, 0.32)).max(ei(seg(from, each - 0.18, each)));
        let since = from * w.beat;
        empty_glass(fx, c, k);
        tiny(
            fx,
            up((c.0, c.1 + 0.1 * k), MID + 0.12),
            0.0,
            0.96 * k * pop(seg(w.b, 1.95, 2.15)),
            &Tiny {
                shut: clap,
                lids: if (0.45..0.52).contains(&(w.b / 5.0).fract()) {
                    1.0
                } else {
                    0.0
                },
                ..TINY
            },
        );
        ting(
            fx,
            c,
            MID + 0.3,
            (1.06 * k, 1.75 * k),
            10,
            0.31,
            since / 0.2 + 1.0 - loud,
        );
        pose.squash = 0.13 * loud * fade(since, 0.25);
    }
    fx.pose(w.ball, pose);
    // the glass before it
    let mut t = Tool::new(Place::facing(up(c, MID + 0.4), 0.0));
    t.taper(
        &egg((0.0, 0.0), (0.83 * k, 0.83 * k), 0.0, 0.6 * PI, 0.28 * PI, 8),
        0.06,
        0.1,
        WHITE,
    )
    .flat()
    .taper(
        &egg((0.0, 0.0), (0.84 * k, 0.84 * k), 0.0, 1.7 * PI, 0.16 * PI, 6),
        0.03,
        0.05,
        WHITE,
    )
    .flat();
    fx.tool(t);
}

/// The ball at `c`, `k` big, with nothing in it.
fn empty_glass(fx: &mut Fx, c: P, k: f64) {
    let mut t = Tool::new(Place::facing(up(c, MID + 0.05), 0.0));
    t.oval((0.0, 0.0), 0.8 * k, 0.8 * k, hex(0xe8d2ac))
        .flat()
        .oval((0.0, -0.06 * k), 0.76 * k, 0.72 * k, hex(0xfff4da))
        .flat();
    fx.tool(t);
}

/// It rummages in the ball at `c`, `k` big, at the beat `b` (`t` seconds into the video): how far it is through a throw,
/// 0 to 1.
fn digs(fx: &mut Fx, c: P, b: f64, t: f64, k: f64) -> f64 {
    empty_glass(fx, c, k);
    let throw: f64 = (THROWN.iter()).map(|(at, _)| bump(seg(b, at - 0.22, at + 0.2))).sum();
    let shake = sin(26.0 * t);
    digging(
        fx,
        up((c.0 + 0.06 * shake, c.1 + k * (0.24 - 0.26 * throw)), MID + 0.12),
        0.1 * shake,
        1.08 * k,
        26.0 * t,
    );
    throw
}

/// `ends` seconds after the ball has missed its turn: out the tiny one shoots, like a cork; and the light goes on again.
fn thrown_out(fx: &mut Fx, w: &Worn, ends: f64) {
    let c = w.at;
    let u = seg(ends, 0.0, 0.8);
    let away = if c.0 > 0.5 * w.page.0 { -1.0 } else { 1.0 };
    if u < 1.0 {
        let high = 4.5 * bump(0.9 * u);
        let at = (c.0 + 5.0 * away * u, c.1 - 0.8 + 1.5 * u - 0.7 * high);
        tiny(
            fx,
            up(at, BEFORE + 0.6 * high),
            away * 9.0 * u,
            1.2 * (1.0 - ei(seg(u, 0.75, 1.0))),
            &Tiny {
                look: (0.0, 1.0),
                hat: 0.4 * u,
                ..TINY
            },
        );
    }
    ting(fx, (c.0, c.1 - 0.9), BEFORE, (0.4, 1.7), 9, 0.1, ends / 0.25);
    let falls = seg(ends, 0.35, 0.6);
    if falls > 0.0 && falls < 1.0 {
        bulb(fx, up((c.0, c.1 - lerp(4.2, 0.2, ei(falls))), BEFORE), 0.0, 0.9, 1.0);
    }
    ting(fx, c, BEFORE, (1.1, 2.0), 12, 0.1, (ends - 0.6) / 0.35);
}

/// What stays of HEAD EMPTY: where its light bulb, its cogwheel and its spring came down.
fn emptied(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.first() else { return };
    if !s.given.iter().any(|g| g.what == Wear::Frozen) {
        return;
    }
    let place = |n: usize| {
        let to = THROWN[n].1;
        (b.at.0 + to.0 * s.dir(), b.at.1 + to.1)
    };
    if s.b > 2.0 {
        let c = place(1);
        fx.paper()
            .poly(&cog(c, 0.66, 0.4 * s.dir()), hex(0x6b4a2a), 0.4)
            .disc(c, 0.3, SKIN, 0.5);
        fx.soak(place(0), 0.7, hex(0xe0c060), 0.4, s.seed);
    }
}

// ---- HAT TRICK: which one is it in?

/// How far apart the three hats stand, how wide (to either side) and how high they are, and how far under the ball's
/// middle they stand.
const APART: f64 = 3.15;
const CUP: P = (1.36, 1.75);
const SILL: f64 = 1.0;
/// How far behind the hats it stands.
const DEALS: f64 = 2.4;
/// How high over the page the hat is as it strikes, so that one sees what it strikes; and how high the empty ones are
/// lifted.
const HANGS: f64 = 2.1;
const SHOWS: f64 = 3.1;
/// When two hats change places, and which places those are (-1 left, 0 the middle, 1 right): the one with the ball
/// begins in the middle.
const SWAPS: [(P, (f64, f64)); 3] = [
    ((0.7, 1.07), (0.0, -1.0)),
    ((1.09, 1.49), (-1.0, 1.0)),
    ((1.51, 1.92), (1.0, 0.0)),
];
/// When the left one is lifted, when the right one, and when it comes out.
const EMPTY: f64 = 2.3;
const TENANT: f64 = 2.62;
const BANG: f64 = 3.0;

/// Where the hat that began at the place `from` is now: across, and how far it passes before (above 0) or behind the
/// other.
fn slot(s: &Strike, from: f64) -> P {
    let mut at = from;
    let mut dip = 0.0;
    for ((b0, b1), (p, q)) in SWAPS {
        let u = eio(s.on(b0, b1));
        let way = if (at - p).abs() < 0.1 {
            Some((q, 1.0))
        } else if (at - q).abs() < 0.1 {
            Some((p, -1.0))
        } else {
            None
        };
        let Some((to, front)) = way.filter(|_| u > 0.0) else {
            continue;
        };
        if u < 1.0 {
            dip = front * bump(u);
            at = lerp(at, to, u);
            break;
        }
        at = to;
    }
    (at, dip)
}

/// One of the three hats: the middle of its foot on the page, lifted by `high`, turned by `roll`, pressed by `flat`, `k`
/// of its size.
fn cup(fx: &mut Fx, foot: P, high: f64, roll: f64, flat: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let at = up((foot.0, foot.1 - 0.7 * high), BEFORE + 0.2 + 0.6 * high);
    let mut t = Tool::new(Place::facing(at, roll).scaled(k * (1.0 + 0.4 * flat), k * (1.0 - flat)));
    drum(&mut t, (0.0, 0.0), CUP.0, CUP.1, k);
    fx.tool(t);
}

/// Its hat on its side, the open end to us: there is nothing in it.
fn nothing_in_it(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    const FAR: P = (0.66, 0.4);
    const BACK_R: f64 = 0.62;
    const FRONT_R: f64 = 0.76;
    let o = (0.0, 0.0);
    let to = angle(o, FAR);
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let mut wall = egg(o, (FRONT_R, FRONT_R), 0.0, to + 0.5 * PI, PI, 14);
    wall.extend(egg(FAR, (BACK_R, BACK_R), 0.0, to - 0.5 * PI, PI, 14));
    t.slab(&wall, RED).flat();
    let zig: Vec<P> = (0..=6)
        .map(|i| {
            let a = to + PI * (f64::from(i) / 6.0 - 0.5);
            if i % 2 == 0 {
                polar(o, a, FRONT_R)
            } else {
                polar(FAR, a, 0.93 * BACK_R)
            }
        })
        .collect();
    t.taper(&zig, 0.035 * k, 0.035 * k, CORD).flat();
    t.taper(
        &egg(FAR, (BACK_R, BACK_R), 0.0, to - 0.5 * PI, PI, 14),
        0.055 * k,
        0.055 * k,
        CORD,
    )
    .flat();
    t.oval(o, FRONT_R, FRONT_R, CORD)
        .oval(o, 0.65, 0.65, RED_LO)
        .flat()
        .oval((0.09, 0.055), 0.5, 0.5, EYE)
        .flat();
    fx.tool(t);
}

/// The act of HAT TRICK.
fn hat_trick(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let Some(shot) = s.shots.first() else { return };
    let c = s.blows.first().map_or(shot.at(1.0).0, |b| b.at);
    let over = (c.0, c.1 - DEALS);
    let y = conjurer(s, over);
    toy(fx, s, &y);
    let foot = (c.0, c.1 + SILL);
    let gone = s.blows.first().is_some_and(|b| b.popped && b.landed());
    if s.b < 0.0 && s.age < 0.0 {
        before_the_trick(fx, s, &y, foot);
        if let Some(b) = s.blows.first() {
            let fear = s.on(-1.2, -0.6);
            fx.pose(
                b.ball,
                Pose {
                    off: (0.04 * fear * sin(70.0 * s.t), 0.0),
                    squash: -0.15 * s.on(-0.6, -0.1),
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
        }
        return;
    }
    // down it goes over the enemy; and out of it come two more
    let down = eio(s.on(0.25, 0.42));
    let bang = s.since(BANG);
    fx.star(up(c, LOW), 3.0, s.col, s.now, s.seed);
    if !gone {
        fx.star(up(c, LOW), 3.9, s.col, bang, s.seed + 1);
    }
    if bang < 0.0 {
        let split = pop(s.on(0.42, 0.66));
        let mut hats: Vec<(P, f64, f64)> = [0.0, -1.0, 1.0]
            .into_iter()
            .map(|from| {
                let (x, dip) = if s.b < SWAPS[0].0.0 {
                    (from * split, 0.0)
                } else {
                    slot(s, from)
                };
                let lifted = match x {
                    x if x < -0.6 => pop(s.on(EMPTY, EMPTY + 0.2)),
                    x if x > 0.6 => pop(s.on(TENANT, TENANT + 0.2)),
                    _ => 0.0,
                };
                ((foot.0 + APART * x, foot.1 + 0.95 * dip), lifted, from)
            })
            .collect();
        hats.sort_by(|a, b| a.0.1.total_cmp(&b.0.1));
        // nothing; and who is that?
        let left = (foot.0 - APART, foot.1);
        let right = (foot.0 + APART, foot.1);
        if s.b > EMPTY {
            fx.paper().ring(left, 0.75, 0.05, FUR_LO, 0.5);
        }
        if s.b > TENANT {
            let clap = 1.0 - s.on(TENANT + 0.18, TENANT + 0.3);
            tiny(
                fx,
                up((right.0, right.1 - 0.55), BEFORE),
                0.0,
                1.0,
                &Tiny {
                    shut: clap.max(s.on(TENANT + 0.05, TENANT + 0.12)) * s.on(TENANT + 0.05, TENANT + 0.12),
                    ..TINY
                },
            );
            ting(
                fx,
                (right.0, right.1 - 0.5),
                BEFORE + 0.4,
                (0.8, 1.7),
                9,
                0.2,
                s.since(TENANT + 0.14) / 0.2,
            );
        }
        for (p, lifted, from) in hats {
            // the one with the ball in it gets the drum roll
            let here = from == 0.0;
            let rolls = if here { s.on(2.0, 2.3) } else { 0.0 };
            let flat = if here {
                0.12 * bump(s.on(0.38, 0.62)) + 0.04 * rolls * sin(80.0 * s.t).abs()
            } else {
                0.0
            };
            let high = SHOWS * lifted + if here { HANGS * (1.0 - down) } else { 0.0 };
            if here || split > 0.05 {
                cup(fx, p, high, 0.0, flat, if here { 1.0 } else { split.min(1.0) });
            }
            for ((b0, b1), _) in SWAPS {
                let u = s.on(b0, b1);
                if u > 0.0 && u < 1.0 {
                    let (x, _) = slot(s, from);
                    if (x - x.round()).abs() > 0.02 {
                        fx.dust((p.0, p.1 + 0.2), 0.9, u, s.seed + 90);
                    }
                }
            }
        }
        if s.b > 2.0 {
            drum_roll(fx, s, &y, (foot.0, foot.1 - CUP.1 - 0.05));
        }
    } else {
        // up it goes, over and over, and home on its head; the other two were never there
        let u = seg(bang, 0.0, 0.8 * s.beat);
        let to = y.place(BEFORE).point((0.0, NECK + HEAD * BROW));
        if u < 1.0 {
            let p = along(foot, to, u);
            let k = lerp(1.0, 0.45, eio(u));
            let high = 1.4 * HANGS * (1.0 - u) + 3.6 * bump(u);
            cup(
                fx,
                p,
                high,
                s.dir() * -TAU * eio(seg(u, 0.1, 1.0)),
                -0.12 * fade(bang, 0.15),
                k,
            );
        }
        for sg in [-1.0, 1.0] {
            let at = (foot.0 + sg * APART, foot.1 - 0.9);
            for i in 0..5u64 {
                let a = TAU * (i as f64 + 0.3) / 5.0;
                let u = seg(bang, 0.0, 0.5);
                if u < 1.0 {
                    fx.puff(
                        up(polar(at, a, 0.5 + 0.9 * eo(u)), BEFORE),
                        0.75 * (1.0 - 0.5 * u),
                        hex(0xf3ead8),
                        u,
                        s.seed + i,
                    );
                }
            }
        }
    }
    // the ball: under the hat it is out of sight
    let Some(b) = s.blows.first() else { return };
    if gone {
        return;
    }
    if down > 0.75 && bang < 0.0 {
        fx.pose(
            b.ball,
            Pose {
                size: 0.0,
                ..Pose::REST
            },
        );
    } else if bang < 0.0 {
        fx.pose(
            b.ball,
            Pose {
                squash: -0.35,
                way: PI / 2.0,
                off: (0.0, 0.35),
                ..Pose::REST
            },
        );
    } else {
        // the loudest place there is: it has been in a drum
        let rings = fade(bang, 0.9);
        fx.pose(
            b.ball,
            Pose {
                off: (0.14 * rings * sin(85.0 * bang), 0.0),
                squash: 0.34 * ring(bang, 3.0, 0.7),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
}

/// What stays of HAT TRICK: the rings of three hats, stamped into the paper.
fn tricked(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.first() else { return };
    if s.b < BANG {
        return;
    }
    let mut p = fx.paper();
    for x in [-1.0, 0.0, 1.0] {
        let ring: Vec<P> = egg(
            (b.at.0 + APART * x, b.at.1 + SILL),
            (CUP.0, 0.27 * CUP.0),
            0.0,
            0.0,
            TAU,
            28,
        );
        for q in ring.windows(2) {
            p.line(q[0], q[1], 0.09, RED_LO, 0.4);
        }
    }
}

/// The two sticks that play a roll on the hat whose skin is at `skin`, until the last stroke.
fn drum_roll(fx: &mut Fx, s: &Strike, y: &Toy, skin: P) {
    let last = s.on(BANG - 0.22, BANG);
    for (i, p) in y.plates.iter().enumerate() {
        let sg = if i == 0 { -1.0 } else { 1.0 };
        let hand = y.place(BEFORE).point(p.at);
        let beat = 0.5 + 0.5 * sin(58.0 * s.t + PI * i as f64);
        let lifted = 0.55 * beat * (1.0 - last) + 1.7 * bump(last);
        let tip = (skin.0 + sg * 0.3, skin.1 - lifted);
        let mut t = Tool::new(Place::page(BEFORE + 0.6));
        t.taper(&[along(hand, tip, -0.35), tip], 0.15, 0.1, WOOD)
            .oval(tip, 0.2, 0.17, WOOD)
            .oval(hand, 0.26, 0.26, FACE);
        fx.tool(t);
    }
}

/// The hat before the trick: off its head, turned to us, empty; and over it goes.
fn before_the_trick(fx: &mut Fx, s: &Strike, y: &Toy, foot: P) {
    if not_there_yet(s) {
        return;
    }
    let pl = y.place(BEFORE);
    let shown = pl.point((1.9, 0.7));
    let held = pl.point((0.0, NECK + HEAD * BROW + 0.55));
    if s.b < LIFTS.1 {
        let raised = eio(s.on(LIFTS.0, LIFTS.1));
        let off_ = pop(s.on(-3.68, -3.4)) * (1.0 - raised);
        let from = along(pl.point((0.0, NECK + HEAD * BROW)), held, raised);
        let at = along(from, shown, off_);
        if off_ < 0.5 {
            let mut t = Tool::new(Place::facing(up(at, BEFORE + 0.3), 0.5 * off_).scaled(HEAD, HEAD));
            drum(&mut t, (0.0, 0.0), 0.6, 0.56, HEAD);
            fx.tool(t);
        } else {
            // knock, knock: nothing in it
            let knock = fade(s.since(-3.0), 0.2) + fade(s.since(-2.5), 0.2);
            nothing_in_it(fx, up(at, BEFORE + 0.4), 0.12 * knock + 0.5 * raised, 1.05);
            for b in [-3.0, -2.5] {
                ting(fx, shown, BEFORE + 0.6, (0.95, 1.7), 8, 0.2, s.since(b) / 0.2);
            }
        }
    } else {
        // in both hands over its head, and it grows on the way
        let k = lerp(0.49, 1.0, eo(s.on(LEAPS, -0.02)));
        let slam = ei(s.on(-0.3, -0.01));
        cup(fx, along(held, foot, slam), HANGS * slam, 0.0, 0.0, k);
    }
}

/// While it lifts its hat over its head, in beats.
const LIFTS: P = (-2.1, -1.75);

/// When it leaps with its hat, in beats.
const LEAPS: f64 = -1.5;

/// How the conjurer stands through HAT TRICK: at home, behind its three hats at `over`, and home again.
fn conjurer(s: &Strike, over: P) -> Toy {
    let bare = |a: P, b: P| {
        [
            Plate {
                at: a,
                r: (0.0, 0.0),
                turn: 0.0,
            },
            Plate {
                at: b,
                r: (0.0, 0.0),
                turn: 0.0,
            },
        ]
    };
    let base = Toy {
        held: false,
        hat: -1.0,
        key: 0.7 * s.b,
        plates: bare((-1.35, -0.5), (1.35, -0.5)),
        ..STANDS
    };
    if opening(s) && s.b < 0.0 {
        return Toy {
            at: over,
            plates: bare((-0.9, 3.0), (0.9, 3.0)),
            ..base
        };
    }
    if s.b < LEAPS {
        let off_ = pop(s.on(-3.68, -3.4));
        let knock = bump(s.on(-3.2, -2.85)) + bump(s.on(-2.7, -2.35));
        let crouch = s.on(-2.0, LEAPS);
        let shows = bare(
            (lerp(-1.35, -0.2, knock.min(1.0)), lerp(-0.5, 0.35, knock.min(1.0))),
            (1.35, 0.15),
        );
        let lifts = bare((-0.75, 2.55), (0.75, 2.55));
        let y = Toy {
            at: s.me,
            out: pop(s.on(-4.0, -3.72)),
            hat: if s.b < -3.66 { 0.0 } else { -1.0 },
            face: Face {
                look: (0.7 * off_ * (1.0 - crouch), 0.0),
                ..GRIN
            },
            plates: shows,
            ..base
        };
        return Toy {
            at: (s.me.0, s.me.1 + 0.18 * crouch),
            ..y.to(&Toy { plates: lifts, ..y }, eio(s.on(LIFTS.0, LIFTS.1)))
        };
    }
    if s.b < 0.0 {
        let u = s.on(LEAPS, -0.05);
        let high = 4.2 * bump(u);
        let slam = ei(s.on(-0.3, -0.01));
        let hands = along((0.75, 2.55), (1.25, -1.2), slam);
        return Toy {
            at: along(s.me, over, eio(u) * 0.35 + u * 0.65),
            high,
            tip: 0.12 * s.dir() * bump(u),
            face: Face {
                look: (0.0, -0.8),
                gape: u,
                ..GRIN
            },
            plates: bare((-hands.0, hands.1), hands),
            feet: (0.25 * bump(u), 0.25 * bump(u)),
            ..base
        };
    }
    if s.b < BANG {
        // its hands are on the two that move
        let top = |x: f64, dip: f64| (APART * x, -(DEALS + SILL + 0.95 * dip - CUP.1 - 0.05));
        let mut hands = [(-1.25, -2.1), (1.25, -2.1)];
        let mut look = (0.0, -0.7);
        for ((b0, b1), (p, q)) in SWAPS {
            let u = s.on(b0 - 0.1, b1);
            if u > 0.0 && u < 1.0 {
                let v = eio(s.on(b0, b1));
                let one = top(lerp(p, q, v), bump(v));
                let two = top(lerp(q, p, v), -bump(v));
                // (its left hand takes the one that begins on the left)
                hands = if p < q { [one, two] } else { [two, one] };
                look = (one.0 / APART, -0.7);
            }
        }
        // hands off: well?
        let asks = eo(s.on(1.95, 2.1));
        let slams = 1.0 - eo(s.on(0.42, 0.66));
        let (rest, u) = if slams > 0.0 {
            ((1.25, -1.2 - 0.9 * s.on(0.25, 0.42)), slams)
        } else {
            ((0.95, -0.35), asks)
        };
        hands = [along(hands[0], (-rest.0, rest.1), u), along(hands[1], rest, u)];
        let glance = if s.b > TENANT {
            (1.0, -0.5)
        } else if s.b > EMPTY {
            (-1.0, -0.5)
        } else {
            (0.0, 0.0)
        };
        return Toy {
            at: over,
            face: Face {
                look: along(look, glance, asks),
                gape: 0.35 * s.on(TENANT, BANG),
                ..GRIN
            },
            plates: bare(hands[0], hands[1]),
            ..base
        };
    }
    // and home in one leap; its hat comes after it
    let u = s.on(BANG + 0.25, BANG + 0.85);
    Toy {
        at: along(over, s.me, eio(u)),
        high: 3.0 * bump(u),
        tip: -0.15 * s.dir() * bump(u),
        hat: if s.b >= BANG + 0.8 { 0.0 } else { -1.0 },
        out: 1.0 - ei(s.on(3.88, 4.0)),
        face: Face { gape: 1.0 - u, ..GRIN },
        plates: bare((-1.2, 1.1 - 1.4 * u), (1.2, 1.1 - 1.4 * u)),
        ..base
    }
}

// ---- ROUND OF APPLAUSE: it runs down, and somebody bigger wakes up

/// Where the small one runs down, from the enemy: before it, between it and us; and how far to the side at most, for
/// it is not to stand on anybody.
const STOPS: [P; 5] = [(0.0, 4.9), (-1.7, 4.9), (1.9, 4.9), (-3.2, 4.7), (3.4, 4.7)];
/// How far over the enemy the big one's face is, and the highest place on the page where one still sees it whole (over
/// it are the players' panels); and how big it is next to the small one's.
const LOOMS: f64 = 4.0;
const HIGHEST: f64 = 1.3;
const BIG: f64 = 2.75;
/// How big its cymbals are (their faces' half widths open and shut, and their half height), and where their middles are
/// under the enemy's.
const PLATE: (f64, f64, f64) = (2.3, 1.55, 4.1);
const UNDER: f64 = 1.5;

/// The act of ROUND OF APPLAUSE.
fn applause(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let c = s.blows.first().map_or(s.spot(), |b| b.at);
    fx.dim(0.34 * s.on(-2.4, -0.6) * (1.0 - s.on(1.6, 3.4)));
    blasts(fx, s);
    // the small one is nearer to us: it is drawn over the big one's cymbals
    the_big_one(fx, s, c);
    let stops = STOPS.map(|p| (c.0 + p.0 * s.dir(), c.1 + p.1));
    let free = |p: &P| (s.foes.iter().chain(&s.mates)).all(|m| m.ball == s.who || dist(m.at, *p) > 3.1);
    let y = runs_down(fx, s, stops.into_iter().find(free).unwrap_or(stops[0]));
    toy(fx, s, &y);
    let held = s.b < 0.0;
    let first = s.blows.first();
    if let Some(b) = first.filter(|b| !(b.popped && b.landed()) && !b.shielded) {
        if held {
            // it was afraid; then it is only curious; then there is a shadow
            let fear = s.on(-3.8, -3.6) * (1.0 - s.on(-2.4, -2.0));
            let peeps = eio(s.on(-2.0, -1.6)) * (1.0 - eo(s.on(-1.25, -1.1)));
            let small = s.on(-1.2, -0.9);
            fx.pose(
                b.ball,
                Pose {
                    off: (0.05 * (fear + small) * sin(75.0 * s.t), 0.6 * peeps + 0.12 * small),
                    size: 1.0 - 0.1 * small,
                    ..Pose::REST
                },
            );
        } else {
            flattened(fx, s, b.ball);
        }
    }
    if s.age >= 0.0 {
        fx.star(up(c, LOW), 5.8, s.col, s.now, s.seed);
        fx.ripple(c, 13.0 * s.on(0.2, 1.6), 1.6, 2.0, 0.4 * (1.0 - s.on(0.2, 1.6)));
        for i in 0..3 {
            let n = f64::from(i);
            let u = seg(s.now, 0.08 * n, 0.5 + 0.12 * n);
            for a in [0.0, PI] {
                if u < 1.0 {
                    fx.arc3(
                        up((c.0 + 2.6 * cos(a), c.1), BEFORE + 1.0),
                        1.2 + 1.1 * n + 1.6 * eo(u),
                        a - 0.7,
                        a + 0.7,
                        0.26 * (1.0 - u),
                        BRASS_HI,
                        1.0,
                    );
                }
            }
        }
        // the whole table jumps
        for (i, m) in s.foes.iter().chain(s.mates.iter()).enumerate() {
            if first.is_some_and(|b| b.ball == m.ball) || m.ball == s.who {
                continue;
            }
            let late = 0.03 * dist(m.at, c);
            let u = seg(s.age, late, late + 0.38);
            fx.pose(
                m.ball,
                Pose {
                    lift: 0.7 * bump(u),
                    off: (0.0, -0.5 * bump(u)),
                    roll: 14.0 * bump(u) * if i % 2 == 0 { 1.0 } else { -1.0 },
                    ..Pose::REST
                },
            );
        }
    }
}

/// The enemy after the big one's clap: thin as paper it rocks down on its mat, lies there, and springs back.
fn flattened(fx: &mut Fx, s: &Strike, ball: usize) {
    if s.b < OPENS + 0.1 {
        fx.pose(
            ball,
            Pose {
                squash: -0.5,
                white: if s.now < 0.16 { 0.9 } else { 0.0 },
                ..Pose::REST
            },
        );
        return;
    }
    let u = s.on(OPENS + 0.1, 2.7);
    let round = s.on(3.0, 3.1);
    let rock = sin(TAU * 1.75 * u) * (1.0 - u);
    let high = 3.4 * (1.0 - u);
    let wide = 1.5 * (1.0 - round) + round * (1.0 + 0.25 * ring(s.since(3.05), 3.0, 0.6));
    fx.pose(
        ball,
        Pose {
            off: (1.7 * rock, -0.7 * high * u.min(0.35) / 0.35),
            lift: 0.5 * high * u.min(0.35) / 0.35,
            size: wide,
            squash: -0.36 * (cos(TAU * 1.75 * u).abs() * (1.0 - u) + 0.35 * u) * (1.0 - round),
            way: PI / 2.0 + 0.5 * rock,
            roll: 25.0 * rock,
            ..Pose::REST
        },
    );
}

/// When the big cymbals open again, in beats.
const OPENS: f64 = 0.9;

/// The big one: its face over the edge of the light, its two cymbals from outside the picture.
fn the_big_one(fx: &mut Fx, s: &Strike, c: P) {
    let comes = eo(s.on(-1.75, -1.05)) * (1.0 - ei(s.on(2.5, 3.5)));
    let shaken = if s.age >= 0.0 { fade(s.now, 0.8) } else { 0.0 };
    let shake = 0.09 * shaken * sin(95.0 * s.t);
    if comes > 0.01 {
        let at = (c.0 + shake, (c.1 - LOOMS).max(HIGHEST) - 8.5 * (1.0 - comes));
        let blink = bump(s.on(1.9, 2.4));
        let f = Face {
            look: (0.0, lerp(0.0, -1.0, s.on(-0.95, -0.8)) + 0.3 * s.on(1.0, 1.4)),
            daze: 0.0,
            lids: (1.0 - eo(s.on(-1.05, -0.9))).max(blink),
            gape: 0.25 * s.on(-0.6, -0.3) + 0.6 * if s.age >= 0.0 { 1.0 - s.on(0.8, 1.4) } else { 0.0 },
        };
        let pl = Place::facing(up(at, BEFORE + 0.25), 0.0).scaled(BIG, BIG);
        let mut t = Tool::new(pl);
        head(&mut t, &f);
        fx.tool(t);
        let mut t = Tool::new(pl);
        drum(&mut t, (0.0, BROW), 0.6, 0.56, BIG);
        fx.tool(t);
    }
    let there = eo(s.on(-1.35, -0.6)) * (1.0 - ei(s.on(1.5, 2.5)));
    if there < 0.01 {
        return;
    }
    let shut = if s.b < 0.0 {
        ei(s.on(-0.24, -0.01))
    } else {
        1.0 - eio(s.on(OPENS, OPENS + 0.55))
    };
    let wide = lerp(PLATE.0, PLATE.1, shut);
    let hold = 0.1 * s.on(-0.6, -0.3) * (1.0 - shut) * sin(50.0 * s.t) * if s.b < 0.0 { 1.0 } else { 0.0 };
    for sg in [-1.0, 1.0] {
        let x = lerp(5.4 + 6.0 * (1.0 - there), 0.5 + PLATE.1, shut) + hold + shake;
        let turn = sg * 0.16 * (1.0 - shut);
        let at = up((c.0 + sg * x, c.1 + UNDER), BEFORE + 0.75);
        cymbal(fx, at, (wide, PLATE.2), turn);
        if s.age >= 0.0 {
            // what is between them shows through the brass
            let k = wide / PLATE.2;
            let r = 1.2 * pop(seg(s.now, 0.0, 0.1));
            let o = (0.0, UNDER);
            let mut t = Tool::new(Place::facing(up((at.0, at.1), BEFORE + 0.8), turn));
            t.oval(o, 1.12 * r * k, 1.1 * r, BRASS_LO)
                .flat()
                .oval((0.0, UNDER + 0.05 * r), r * k, r, BRASS)
                .flat()
                .oval((-0.2 * r * k, UNDER + 0.42 * r), 0.55 * r * k, 0.36 * r, BRASS_HI)
                .flat();
            fx.tool(t);
        }
    }
}

/// How the small one goes through it: it claps on its way, slower and slower, and stands still in the middle of a
/// clap; the bang wakes it, and it applauds.
fn runs_down(fx: &mut Fx, s: &Strike, stops: P) -> Toy {
    let sleepy = |u: f64| Face {
        look: (0.0, -0.6 * u),
        lids: 0.95 * u,
        ..GRIN
    };
    let half = pair(0.95, -0.35, (0.36, 0.95), 0.05);
    let claps = |b: f64, close: f64, open: f64| ei(s.on(b - close, b)) * (1.0 - eo(s.on(b + 0.04, b + open)));
    if s.b < 0.0 {
        if opening(s) {
            return Toy { at: s.me, ..STANDS };
        }
        // three hops, each one slower than the last
        const LEGS: [(P, P); 3] = [
            ((-3.8, -3.5), (0.0, 0.4)),
            ((-3.42, -3.0), (0.4, 0.76)),
            ((-2.72, -2.0), (0.76, 1.0)),
        ];
        let mut at = s.me;
        let (mut high, mut tip) = (0.0, 0.0);
        for (i, ((b0, b1), (u0, u1))) in LEGS.into_iter().enumerate() {
            let u = s.on(b0, b1);
            if u > 0.0 {
                let slow = 1.0 - 0.25 * i as f64;
                at = along(s.me, stops, lerp(u0, u1, eio(u)));
                high = 0.95 * slow * bump(u);
                tip = 0.18 * slow * bump(u) * if i % 2 == 0 { 1.0 } else { -1.0 };
            }
            let age = s.since(b1);
            if (0.0..0.3).contains(&age) {
                let p = along(s.me, stops, u1);
                fx.dust((p.0, p.1 + 1.25), 0.7, age / 0.3, s.seed + i as u64);
            }
        }
        let clap = claps(-3.5, 0.15, 0.25).max(claps(-3.0, 0.2, 0.3));
        for b in [-3.5, -3.0] {
            ting(fx, at, BEFORE + 0.5, (1.1, 1.9), 9, 0.2, s.since(b) / 0.2);
        }
        let last = ei(s.on(-2.75, -1.95));
        let rest = Toy {
            at,
            high,
            tip,
            out: pop(s.on(-4.0, -3.78)),
            face: sleepy(s.on(-2.7, -1.75)),
            nod: (-0.35 * eio(s.on(-2.0, -1.7)), 0.1 * s.on(-2.0, -1.7)),
            key: 1.5 * eo(s.on(-4.0, -1.95)),
            tail: 0.6 * (1.0 - s.on(-2.3, -1.8)),
            ..STANDS
        };
        let y = Toy {
            plates: [AT_REST[0].to(&TOGETHER[0], clap), AT_REST[1].to(&TOGETHER[1], clap)],
            ..rest
        };
        return y.to(&Toy { plates: half, ..y }, last);
    }
    // what was that? Oh, bravo
    let wakes = s.on(0.05, 0.25);
    let start = 0.8 * bump(s.on(0.1, 0.55));
    let clap = [1.5, 2.0, 2.5, 3.0]
        .iter()
        .map(|&b| claps(b, 0.2, 0.3))
        .fold(0.0, f64::max);
    let from = Toy {
        at: stops,
        face: sleepy(1.0),
        nod: (-0.35, 0.1),
        plates: half,
        tail: 0.0,
        ..STANDS
    };
    let awake = Toy {
        at: stops,
        high: start,
        face: Face {
            look: (0.0, s.on(0.5, 0.7)),
            gape: 0.7 * (1.0 - s.on(0.8, 1.2)),
            ..GRIN
        },
        plates: [AT_REST[0].to(&TOGETHER[0], clap), AT_REST[1].to(&TOGETHER[1], clap)],
        key: s.b,
        tail: 0.5 + 0.5 * cos(TAU * s.b),
        ..STANDS
    };
    for b in [1.5, 2.0, 2.5, 3.0] {
        ting(fx, stops, BEFORE + 0.5, (1.1, 1.8), 8, 0.2, s.since(b) / 0.2);
    }
    let y = Toy {
        high: start,
        ..from.to(&awake, wakes)
    };
    let (at, high, tip) = hops(fx, s, (stops, s.me), (3.1, 3.8), 2, 0.9);
    Toy {
        at,
        high: high + start,
        tip,
        out: 1.0 - ei(s.on(3.8, 4.0)),
        ..y
    }
}

/// What stays of ROUND OF APPLAUSE: the rims of two cymbals as high as the page, stamped into it.
fn rims(fx: &mut Fx, s: &Strike) {
    let c = s.blows.first().map_or(s.spot(), |b| b.at);
    let c = (c.0, c.1 + UNDER);
    for sg in [-1.0, 1.0] {
        let p = (c.0 + sg * (0.5 + PLATE.1), c.1);
        let ring: Vec<P> = egg(p, (PLATE.1, PLATE.2), 0.0, 0.0, TAU, 40);
        for q in ring.windows(2) {
            fx.paper().line(q[0], q[1], 0.09, hex(0x7a5a2c), 0.32);
        }
    }
}
