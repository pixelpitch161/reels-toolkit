//! TIMPANI's show ([`Show`]): a kettledrum IS a flying saucer. The fighter's own ball is its dome, the copper bowl its
//! belly, the tension screws its lamps, the two felt mallets its antennae; it came to steal a cow, and somebody was in the
//! way. All four come from its new world in Boxing (ABDUCTION, HOLY COW, CROP CIRCLE, MOTHERSHIP), told anew for a page
//! that lies on a counter: things stand on it as in a picture book, up the page is up in the air.
//!
//! - ordinary [`abduction`]: the enemy goes up in its light and is dropped on the one; and after it, on its head, the cow (on
//!   her feet, on her back, or with her pail over her face); or the cow with a tractor, which she drives off in; or it is
//!   dropped into a pail of milk that comes sliding down the bar.
//! - LV2 [`holy_cow`]: the enemy goes up, and the cow that grazed beside it; the ship stirs; and out comes one cow with
//!   the enemy's ball for a belly. She moos, bursts, and is a rug.
//! - LV3 [`crop_circle`]: wheat comes up round the enemy, the light drags it round the field as the pen of a landing pad,
//!   and the ship parks on it: askew, then once more properly; and as it flies off, a cow's face lights up in the wheat, with
//!   the enemy on its forehead, and winks.
//! - LOW [`mothership`]: the little one calls, and a ship as big as the page comes with a giant cow at the wheel. She takes
//!   every enemy away and leaves her calf; they fall out of the sky, each with a piece of a cow on it now (horns and ears,
//!   a bell on its strap, a tail), and the light comes back for the right one.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, seg,
    sin, smooth,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, LOW, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, blob, grow, hex,
    inside, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(abduction).hit(Hit {
        star: 0.0,
        dust: 1.3,
        ..Hit::FULL
    }),
    lv2: Act::new(holy_cow).marks(rug).hit(Hit {
        star: 0.0,
        light: 0.6,
        dust: 1.2,
        ..Hit::FULL
    }),
    lv3: Act::new(crop_circle).marks(crop).hit(Hit {
        star: 0.0,
        light: 0.6,
        ..Hit::FULL
    }),
    low: Act::new(mothership).marks(dents).hit(Hit {
        star: 0.0,
        light: 0.4,
        dust: 1.4,
        ..Hit::FULL
    }),
    wears: None,
};

const COPPER: Col = hex(0xdb7f36);
const COPPER_HI: Col = hex(0xffc27a);
const COPPER_LO: Col = hex(0x9a4a26);
const STEEL: Col = hex(0xb4bccd);
const SKIN: Col = hex(0xf6ecd2);
const LAMP: Col = hex(0xffc02e);
/// A lamp that is out.
const DEAD: Col = hex(0x4b4a60);
const FELT: Col = hex(0xf4ead6);
const WOOD: Col = hex(0xc88a48);
/// Its light, and the dark edge of it.
const MINT: Col = hex(0x9ff7d0);
/// What a thing in the dark is mixed with.
const NIGHT: Col = hex(0x1a1428);

// ---- The saucer

/// How far its hoop reaches from its middle, how much of its round we see from the side, how high its hoop is and how deep
/// its bowl, in balls; and how far under the dome's middle its skin lies.
const RIM: f64 = 1.92;
const SLANT: f64 = 0.29;
const HOOP: f64 = 0.30;
const BOWL: f64 = 1.42;
const SEAT: f64 = 0.66;
/// Where its bowl is widest, under the dome's middle (its own page looks up).
const BELLY: f64 = -SEAT - 0.6 * HOOP;
/// The height it flies at: it passes under the balls, its dome is one of them.
const FLIES: f64 = 1.5;
/// Where its hatch is: so far under the dome's middle.
const HATCH: f64 = SEAT + HOOP + BOWL - 0.14;

/// The saucer as it is now.
#[derive(Clone, Copy)]
struct Saucer {
    /// The middle of its dome, and how high it flies.
    at: P,
    h: f64,
    /// How far it leans, radians clockwise.
    lean: f64,
    /// How big it is across and up: 0 folded away under the ball.
    k: P,
    /// Its mallets: 0 up like antennae, 1 on the skin.
    down: [f64; 2],
    /// Which of its eight lamps burn, a bit each.
    lamps: u8,
    /// How far its hatch is open.
    hatch: f64,
    /// How far its belly bulges on the left and on the right.
    bulge: P,
    /// How far its landing legs are out.
    legs: f64,
    /// Seconds since its mallets last struck its skin.
    struck: f64,
    /// How dark it is, no light on it: 0 to 1.
    night: f64,
}

impl Saucer {
    fn new(at: P) -> Saucer {
        Saucer {
            at,
            h: FLIES,
            lean: 0.0,
            k: (1.0, 1.0),
            down: [0.0; 2],
            lamps: 0xff,
            hatch: 0.0,
            bulge: (0.0, 0.0),
            legs: 0.0,
            struck: 9.0,
            night: 0.0,
        }
    }

    fn place(&self) -> Place {
        Place::facing(up(self.at, self.h), self.lean).scaled(self.k.0, self.k.1)
    }

    /// Where its hatch is on the page.
    fn mouth(&self) -> P {
        self.place().point((0.0, -HATCH))
    }

    /// Its bowl's outline, from the right by the bottom to the left.
    fn bowl(&self) -> Vec<P> {
        let swell = |x: f64| 1.0 + if x < 0.0 { self.bulge.0 } else { self.bulge.1 } * x * x / (RIM * RIM);
        (0..=24)
            .map(|i| {
                let a = PI + PI * f64::from(i) / 24.0;
                let (x, y) = (0.93 * RIM * cos(a), (BOWL + 0.4 * HOOP) * sin(a));
                (x * swell(x), BELLY + y * (1.0 + 0.4 * (swell(x) - 1.0)))
            })
            .collect()
    }

    /// The blows of the hammer on its copper.
    fn hammered(&self, t: &mut Tool) {
        let swell = |x: f64| 1.0 + if x < 0.0 { self.bulge.0 } else { self.bulge.1 } * x * x / (RIM * RIM);
        for (row, n) in [(0.36, 7), (0.62, 6), (0.86, 4)] {
            for j in 0..n {
                let x = (f64::from(j) + 0.5) / f64::from(n) * 2.0 - 1.0;
                let wide = (1.0 - row * row * 0.92_f64).sqrt() * 0.86 * RIM;
                let q = (x * wide * swell(x), BELLY - row * BOWL * (1.0 - 0.22 * x * x));
                let col = if x < -0.15 { COPPER_HI } else { COPPER_LO };
                t.oval(q, 0.15 * (1.0 - 0.4 * x * x), 0.09, mix(COPPER, col, 0.55))
                    .flat();
            }
        }
    }

    /// Its legs, each with a plate for a foot.
    fn stilts(&self, t: &mut Tool) {
        if self.legs > 0.02 {
            let long = 0.5 + 1.55 * self.legs;
            for side in [-1.0, 1.0] {
                let (hip, foot) = ((side * 1.02, -1.75), (side * (1.2 + 0.62 * self.legs), -1.55 - long));
                t.rod(hip, foot, 0.13 * self.k.0.min(self.k.1), STEEL).metal();
                t.oval(foot, 0.46, 0.17, mix(STEEL, INK, 0.25));
            }
        }
    }

    /// Its belly once more, over the balls: it sits on one.
    fn sits(&self, fx: &mut Fx) {
        let mut t = Tool::new(Place::facing(up(self.at, MID + 0.2), self.lean).scaled(self.k.0, self.k.1));
        self.stilts(&mut t);
        let mut belly: Vec<P> = (0..=16)
            .map(|i| {
                let a = TAU - PI * f64::from(i) / 16.0;
                (0.93 * RIM * cos(a), -SEAT - HOOP + SLANT * RIM * sin(a))
            })
            .collect();
        belly.extend(self.bowl());
        t.slab(&belly, COPPER);
        self.hammered(&mut t);
        fx.tool(t);
    }

    fn draw(&self, fx: &mut Fx) {
        let k = self.k.0.min(self.k.1);
        if k < 0.05 {
            return;
        }
        let mut t = Tool::new(self.place());
        let round = |r: f64, y: f64, a: f64| (r * cos(a), y + SLANT * r * sin(a));
        let lamp = |t: &mut Tool, i: usize| {
            let a = TAU * (i as f64 + 0.5) / 8.0;
            let (x, y) = round(RIM * 1.02, -SEAT, a);
            let lit = self.lamps & (1 << i) != 0;
            if a > PI {
                t.rod((x, y + 0.02), (x, y - HOOP - 0.12), 0.07 * k, STEEL);
            }
            t.dot((x, y + 0.1), 0.215 * k, if lit { LAMP } else { DEAD }).flat();
            if lit {
                t.dot((x - 0.03, y + 0.14), 0.12 * k, hex(0xfff3b0)).flat();
            }
        };
        for i in 0..4 {
            lamp(&mut t, i);
        }
        self.stilts(&mut t);
        // the bowl: half an egg under the hoop, hammered
        t.slab(&self.bowl(), COPPER);
        t.oval((0.0, BELLY), 0.93 * RIM, 0.6 * SLANT * RIM, COPPER).flat();
        self.hammered(&mut t);
        // its hatch, a warm light in it
        if self.hatch > 0.02 {
            let y = -HATCH + 0.12;
            t.oval((0.0, y), 0.78 * self.hatch.max(0.4), 0.32 * self.hatch, INK)
                .flat();
            t.oval((0.0, y), 0.66 * self.hatch.max(0.4), 0.23 * self.hatch, hex(0xfff6c4))
                .flat();
        }
        // the hoop, and the skin in it
        let edge = |r: f64, y: f64, from: f64, to: f64| -> Vec<P> {
            (0..=22)
                .map(|i| round(r, y, lerp(from, to, f64::from(i) / 22.0)))
                .collect()
        };
        let mut hoop = edge(RIM, -SEAT, 0.0, PI);
        hoop.extend(edge(RIM, -SEAT - HOOP, PI, TAU));
        t.slab(&hoop, STEEL).metal();
        t.oval((0.0, -SEAT), RIM, SLANT * RIM, mix(STEEL, WHITE, 0.45)).flat();
        t.oval((0.0, -SEAT), 0.90 * RIM, 0.87 * SLANT * RIM, hex(0xc9b48d))
            .flat();
        t.oval((0.0, -SEAT - 0.03), 0.87 * RIM, 0.82 * SLANT * RIM, SKIN).flat();
        // a stroke runs out over it in rings
        for wait in [0.0, 0.09] {
            let u = seg(self.struck, wait, wait + 0.24);
            if u > 0.0 && u < 1.0 {
                let r = lerp(0.35, 0.84, eo(u));
                for (r, col) in [(r, hex(0xcdb58c)), (r - 0.10, SKIN)] {
                    t.oval((0.0, -SEAT - 0.03), r * RIM, r * SLANT * RIM, col).flat();
                }
            }
        }
        for i in 4..8 {
            lamp(&mut t, i);
        }
        // the mallets: from behind the dome up and out, or round it down on the skin
        for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
            let d = self.down[i].clamp(-0.3, 1.0);
            let a = lerp(-1.2, 0.30, d);
            let head = (side * (0.45 + 1.18 * cos(a)), 0.55 - 1.42 * sin(a));
            let head = if d > 0.8 {
                (head.0, lerp(head.1, -SEAT + 0.14, seg(d, 0.8, 1.0)))
            } else {
                head
            };
            let bend = (side * (0.62 + 0.5 * d.max(0.0)), 1.25 - 0.35 * d.max(0.0));
            let root = (side * 0.34, 0.75);
            t.taper(&[root, bend, head], 0.1 * k, 0.085 * k, WOOD);
            t.dot(head, 0.31 * k, FELT);
        }
        t.tint(NIGHT, self.night);
        fx.tool(t);
    }
}

/// How long a dart takes, in beats.
const DART: f64 = 0.24;

/// How something flies that darts from stop to stop and stands dead still there: where it is at the beat `b`, and how
/// far it leans. Each stop is the beat it is reached on, and the place.
fn darts(s: &Strike, stops: &[(f64, P)]) -> (P, f64) {
    let mut at = stops.first().map_or(s.me, |q| q.1);
    let mut lean = 0.0;
    for w in stops.windows(2) {
        let ((_, from), (lands, to)) = (w[0], w[1]);
        let u = s.on(lands - DART, lands);
        if u <= 0.0 {
            break;
        }
        at = along(from, to, eio(u));
        let far = ((to.0 - from.0) / 6.0).clamp(-1.0, 1.0);
        lean = if u < 1.0 {
            0.42 * far * bump(u)
        } else {
            -0.30 * far * ring(s.since(lands), 3.2, 0.42)
        };
    }
    (at, lean)
}

/// A bit for each of the eight lamps: one that is out runs round, `turns` a beat.
fn chase(b: f64, turns: f64) -> u8 {
    let out = (b * 8.0 * turns).rem_euclid(8.0) as u32;
    !(1u8 << out.min(7))
}

/// The light from the hatch at `from` down on the page round `to`, `r` to each side there: `k` of the way down.
fn light(fx: &mut Fx, s: &Strike, from: P, to: P, r: f64, k: f64) {
    if k <= 0.02 {
        return;
    }
    let to = along(from, to, k);
    let r = lerp(0.4, r, k);
    let flat = 0.42;
    // (its foot lies square to the page's rows, whatever way it leans)
    let mut cone = vec![(from.0 - 0.42, from.1), (from.0 + 0.42, from.1)];
    cone.extend((0..=16).map(|i| {
        let a = PI * f64::from(i) / 16.0;
        (to.0 + r * cos(a), to.1 + flat * r * sin(a))
    }));
    fx.light().oval(to, 1.12 * r, 1.12 * flat * r, 0.0, WHITE, 0.35 * k);
    let mut t = Tool::new(Place::page(LOW));
    t.slab(&cone, MINT).flat().glass(0.55);
    fx.tool(t);
    // rings of light climb up it
    for i in 0..3 {
        let u = (s.b * 1.0 + f64::from(i) / 3.0).rem_euclid(1.0);
        let c = along(to, from, u);
        let wide = lerp(r, 0.42, u);
        let arc: Vec<(P, f64)> = (0..=10)
            .map(|j| {
                let a = PI * f64::from(j) / 10.0;
                ((c.0 + 0.94 * wide * cos(a), c.1 + flat * wide * sin(a)), 0.05)
            })
            .collect();
        fx.band(LOW, arc, WHITE, 0.0, false, 0.75 * bump(u));
    }
    fx.lit(up(to, 1.2), MINT, 0.55 * k, 3.2);
}

// ---- The cow

/// How many balls a pixel of her sheet in Boxing is.
const HIDE: f64 = 1.0 / 26.0;
const MILK: Col = hex(0xfaf8f2);
const GREY: Col = hex(0xc9c5d6);
const PATCH: Col = hex(0x2b2733);
const PINK: Col = hex(0xf5a3ac);
const ROSE: Col = hex(0xc96a7c);
const HORN: Col = hex(0xead39a);
const HOOF: Col = hex(0x3a2d33);
const BELL: Col = hex(0xf2bb35);
const STRAP: Col = hex(0xb52d33);
const MOUTH: Col = hex(0x5f1e2e);

/// Her four legs, each from the hip by the knee to the foot, on her sheet: the far pair first.
type Legs = [[P; 3]; 4];
const STAND: Legs = [
    [(10.0, 22.0), (10.0, 30.0), (10.0, 37.0)],
    [(34.0, 22.0), (34.0, 30.0), (34.0, 37.0)],
    [(5.0, 22.0), (5.0, 31.0), (5.0, 40.0)],
    [(29.0, 22.0), (29.0, 31.0), (29.0, 40.0)],
];
/// All four of them out, as she falls or hangs in the light, and as they kick the other way.
const SPLAY: [Legs; 2] = [
    [
        [(10.0, 20.0), (4.0, 27.0), (0.0, 34.0)],
        [(34.0, 20.0), (40.0, 26.0), (44.0, 32.0)],
        [(5.0, 20.0), (-3.0, 27.0), (-9.0, 32.0)],
        [(29.0, 20.0), (34.0, 29.0), (37.0, 37.0)],
    ],
    [
        [(10.0, 20.0), (9.0, 29.0), (4.0, 36.0)],
        [(34.0, 20.0), (36.0, 29.0), (41.0, 35.0)],
        [(5.0, 20.0), (1.0, 30.0), (-5.0, 36.0)],
        [(29.0, 20.0), (29.0, 30.0), (32.0, 39.0)],
    ],
];

/// The cow. There is one, black and white, with a bell.
#[derive(Clone, Copy)]
struct Cow {
    /// The middle of her body, and how high she is over the page.
    at: P3,
    /// Turned round her middle: half a turn lies her on her back.
    turn: f64,
    /// Across and up; the first below 0 has her look to the left.
    k: P,
    legs: Legs,
    /// How far her head is down at the grass.
    graze: f64,
    /// Her mouth: 0 shut, 1 chewing to a side, 2 a wide moo.
    mouth: u8,
    wide: bool,
    /// How far her bell swings.
    bell: f64,
}

impl Cow {
    fn new(at: P3) -> Cow {
        Cow {
            at,
            turn: 0.0,
            k: (1.0, 1.0),
            legs: STAND,
            graze: 0.0,
            mouth: 0,
            wide: false,
            bell: 0.0,
        }
    }

    fn draw(&self, fx: &mut Fx) {
        let k = self.k.0.abs().min(self.k.1);
        if k < 0.05 {
            return;
        }
        let mut t = Tool::new(Place::facing(self.at, self.turn).scaled(self.k.0, self.k.1));
        let q = |x: f64, y: f64| ((x - 21.0) * HIDE, (21.0 - y) * HIDE);
        let oval = |t: &mut Tool, x0: f64, y0: f64, x1: f64, y1: f64, col: Col, flat: bool| {
            let c = q((x0 + x1) / 2.0, (y0 + y1) / 2.0);
            t.oval(c, (x1 - x0) / 2.0 * HIDE, (y1 - y0) / 2.0 * HIDE, col);
            if flat {
                t.flat();
            }
        };
        let thick = |w: f64| w / 2.0 * HIDE * k;
        for (i, leg) in self.legs.iter().enumerate() {
            let col = if i < 2 { GREY } else { MILK };
            let pts = leg.map(|p| q(p.0, p.1));
            t.taper(&pts, thick(6.4), thick(5.6), col);
            t.dot(pts[2], thick(6.6), HOOF).flat();
        }
        // her tail, her body, her patches, her udder
        t.taper(
            &[q(1.0, 9.0), q(-5.0, 14.0), q(-5.0, 23.0)],
            thick(2.8),
            thick(2.4),
            MILK,
        );
        oval(&mut t, -8.5, 21.0, -1.5, 31.0, PATCH, true);
        oval(&mut t, 14.0, 22.0, 25.0, 32.0, PINK, false);
        let body: Vec<P> = (0..28)
            .map(|i| {
                let a = TAU * f64::from(i) / 28.0;
                let (c, z) = (cos(a), sin(a));
                // (a box with round corners)
                let far = 1.0 / (c * c * c * c + z * z * z * z).sqrt().sqrt();
                q(19.5 + 20.0 * c * far, 15.0 + 12.0 * z * far)
            })
            .collect();
        t.slab(&body, MILK);
        oval(&mut t, 3.0, 4.5, 16.0, 16.0, PATCH, true);
        oval(&mut t, 19.0, 13.0, 32.0, 25.0, PATCH, true);
        // her head
        let (x, y) = (lerp(34.0, 40.0, self.graze), lerp(-7.0, 17.0, self.graze));
        let at = |a: f64, b: f64| (x + a, y + b);
        let mut head = |x0: f64, y0: f64, x1: f64, y1: f64, col: Col, flat: bool| {
            let (a, b) = (at(x0, y0), at(x1, y1));
            oval(&mut t, a.0, a.1, b.0, b.1, col, flat);
        };
        head(-7.5, 1.0, 2.0, 8.0, PATCH, false);
        head(13.0, 1.0, 22.5, 8.0, GREY, false);
        for side in [(3.0, 0.0), (12.0, 15.0)] {
            let (a, b) = (at(side.0, 2.0), at(side.1, -6.0));
            t.taper(&[q(a.0, a.1), q(b.0, b.1)], thick(4.0), thick(2.0), HORN);
        }
        let mut head = |x0: f64, y0: f64, x1: f64, y1: f64, col: Col, flat: bool| {
            let (a, b) = (at(x0, y0), at(x1, y1));
            oval(&mut t, a.0, a.1, b.0, b.1, col, flat);
        };
        head(-1.0, -1.0, 16.0, 17.0, MILK, false);
        head(-0.6, 0.0, 6.6, 10.0, PATCH, true);
        if self.mouth == 2 {
            head(1.0, 12.0, 15.0, 27.0, PINK, false);
            head(3.4, 15.0, 12.6, 25.0, MOUTH, true);
        }
        let chew = if self.mouth == 1 { 1.8 } else { 0.0 };
        head(-2.0 + chew, 9.0, 18.0 + chew, 20.0, PINK, false);
        if self.mouth == 2 {
            head(3.4, 17.0, 12.6, 25.0, MOUTH, true);
        }
        head(3.0 + chew, 12.6, 5.6 + chew, 15.6, ROSE, true);
        head(10.4 + chew, 12.6, 13.0 + chew, 15.6, ROSE, true);
        let r = if self.wide { 4.2 } else { 2.9 };
        for ex in [4.0, 11.6] {
            if self.wide {
                head(ex - r - 1.0, 5.4 - r - 1.0, ex + r + 1.0, 5.4 + r + 1.0, INK, true);
            }
            head(ex - r, 5.4 - r, ex + r, 5.4 + r, WHITE, true);
            head(ex - 1.4, 4.2, ex + 1.6, 7.2, INK, true);
        }
        // her bell, under her chin
        let c = at(1.0 - 4.0 * self.graze, 19.0 - 9.0 * self.graze);
        let sway = 3.0 * self.bell;
        t.taper(
            &[q(c.0 - 6.0, c.1 - 5.0), q(c.0 + 0.4 * sway, c.1)],
            thick(3.0),
            thick(3.0),
            STRAP,
        );
        t.slab(
            &[
                q(c.0 - 3.2 + 0.4 * sway, c.1 - 1.0),
                q(c.0 + 3.2 + 0.4 * sway, c.1 - 1.0),
                q(c.0 + 6.0 + sway, c.1 + 8.0),
                q(c.0 - 6.0 + sway, c.1 + 8.0),
            ],
            BELL,
        );
        fx.tool(t);
    }
}

const GRASS: [Col; 3] = [hex(0x4d8a34), hex(0x6fb043), hex(0x9fd65c)];

/// A tuft of grass with daisies on the page, for a cow whose middle is at `at` to stand and graze on; `k` of it is up.
fn tuft(fx: &mut Fx, s: &Strike, at: P, k: f64) {
    let c = (at.0, at.1 + 0.95);
    if k <= 0.03 || !fx.seen(c, 2.6) {
        return;
    }
    let mut pen = fx.paper();
    pen.oval(c, 2.05 * k, 0.78 * k, 0.0, GRASS[0], 1.0);
    for i in 0..44 {
        let (a, r) = (TAU * rnd(s.seed, 60 + i), rnd(s.seed, 160 + i).sqrt());
        let q = (c.0 + 2.1 * k * r * cos(a), c.1 + 0.75 * k * r * sin(a) + 0.1);
        let tip = (
            q.0 + 0.4 * (rnd(s.seed, 260 + i) - 0.5),
            q.1 - k * (0.3 + 0.35 * rnd(s.seed, 360 + i)),
        );
        pen.line(q, tip, 0.13, GRASS[1 + (i % 2) as usize], 1.0);
    }
    for (x, y) in [(-1.35, 0.25), (1.5, -0.1), (0.35, 0.52)] {
        let q = (c.0 + x * k, c.1 + y * k);
        pen.disc(q, 0.17 * k, WHITE, 1.0).disc(q, 0.08 * k, LAMP, 1.0);
    }
}

/// How HOLY COW's cow stands: a pixel of her sheet in Boxing is so much of a ball, her belly's middle at 0.
const SUIT: f64 = 1.0 / 30.0;

/// The cow that comes out of the hatch: the enemy's own ball is her belly.
#[derive(Clone, Copy)]
struct Costume {
    /// The ball's middle.
    at: P,
    k: f64,
    /// Squashed up and down: 1 as she is.
    flat: f64,
    left: bool,
    /// Her legs all out: she falls.
    falls: bool,
    /// How far her head is moved: down to look at herself.
    nod: P,
    moo: bool,
    wide: bool,
    bell: f64,
}

impl Costume {
    fn place(&self, h: f64) -> Place {
        let side = if self.left { -1.0 } else { 1.0 };
        let feet = 1.5 * (1.0 - self.flat);
        Place::facing(up((self.at.0, self.at.1 + feet), h), 0.0)
            .scaled(side * self.k / self.flat.max(0.4).sqrt(), self.k * self.flat)
    }

    /// What of her is behind the ball: legs, tail, body, udder.
    fn back(&self, fx: &mut Fx) {
        let mut t = Tool::new(self.place(LOW + 0.3));
        let q = |x: f64, y: f64| (x * SUIT, -y * SUIT);
        let thick = |w: f64| w / 2.0 * SUIT * self.k;
        let legs: Legs = if self.falls {
            [
                [(-26.0, 14.0), (-44.0, 24.0), (-58.0, 34.0)],
                [(30.0, 14.0), (48.0, 22.0), (62.0, 28.0)],
                [(-34.0, 14.0), (-54.0, 28.0), (-66.0, 42.0)],
                [(22.0, 14.0), (42.0, 30.0), (56.0, 42.0)],
            ]
        } else {
            [
                [(-24.0, 16.0), (-24.0, 30.0), (-24.0, 43.0)],
                [(32.0, 16.0), (32.0, 30.0), (32.0, 43.0)],
                [(-38.0, 16.0), (-38.0, 32.0), (-38.0, 48.0)],
                [(18.0, 16.0), (18.0, 32.0), (18.0, 48.0)],
            ]
        };
        for (i, leg) in legs.iter().enumerate() {
            let pts = leg.map(|p| q(p.0, p.1));
            t.taper(&pts, thick(12.0), thick(10.0), if i < 2 { GREY } else { MILK });
            t.dot(pts[2], thick(12.0), HOOF).flat();
        }
        let tail = if self.falls {
            [q(-44.0, -14.0), q(-58.0, -24.0), q(-70.0, -20.0)]
        } else {
            [q(-44.0, -14.0), q(-57.0, -8.0), q(-58.0, 10.0)]
        };
        t.taper(&tail, thick(5.0), thick(4.0), MILK);
        t.oval(tail[2], 6.5 * SUIT, 7.5 * SUIT, PATCH);
        t.oval(q(-3.0, 33.0), 13.0 * SUIT, 9.0 * SUIT, PINK);
        for x in [-10.0, -3.0, 4.0] {
            t.oval(q(x, 41.0), 2.0 * SUIT, 3.4 * SUIT, ROSE).flat();
        }
        let body: Vec<P> = (0..32)
            .map(|i| {
                let a = TAU * f64::from(i) / 32.0;
                let (c, z) = (cos(a), sin(a));
                let far = 1.0 / (c * c * c * c + z * z * z * z).sqrt().sqrt();
                q(-1.0 + 49.0 * c * far, 34.0 * z * far)
            })
            .collect();
        t.slab(&body, MILK);
        for (x, y, a, b) in [
            (-36.0, -17.0, 12.0, 12.0),
            (-37.0, 18.0, 9.0, 10.0),
            (37.0, 17.0, 9.0, 12.0),
            (24.0, -26.0, 13.0, 7.0),
        ] {
            t.oval(q(x, y), a * SUIT, b * SUIT, PATCH).flat();
        }
        fx.tool(t);
    }

    /// A point of her head's own sheet.
    fn on_head(&self, a: f64, b: f64) -> P {
        ((58.0 + self.nod.0 + a) * SUIT, (31.0 - self.nod.1 - b) * SUIT)
    }

    /// What is before it: the bell at her neck, and her head.
    fn front(&self, fx: &mut Fx) {
        let mut t = Tool::new(self.place(MID + 0.3));
        let q = |a: f64, b: f64| self.on_head(a, b);
        let thick = |w: f64| w / 2.0 * SUIT * self.k;
        let (bx, by) = (-15.0 + 5.0 * self.bell, 31.0);
        t.taper(
            &[q(-24.0, 14.0), q(bx, by), q(6.0, 22.0)],
            thick(6.0),
            thick(6.0),
            STRAP,
        );
        t.slab(
            &[
                q(bx - 7.0, by),
                q(bx + 7.0, by),
                q(bx + 12.0, by + 17.0),
                q(bx - 12.0, by + 17.0),
            ],
            BELL,
        )
        .metal();
        t.dot(q(bx + 3.0 * self.bell, by + 19.0), thick(7.0), mix(BELL, INK, 0.4));
        self.head(&mut t);
        fx.tool(t);
    }

    fn head(&self, t: &mut Tool) {
        let q = |a: f64, b: f64| self.on_head(a, b);
        let thick = |w: f64| w / 2.0 * SUIT * self.k;
        let oval = |t: &mut Tool, x0: f64, y0: f64, x1: f64, y1: f64, col: Col, flat: bool| {
            t.oval(
                q((x0 + x1) / 2.0, (y0 + y1) / 2.0),
                (x1 - x0) / 2.0 * SUIT,
                (y1 - y0) / 2.0 * SUIT,
                col,
            );
            if flat {
                t.flat();
            }
        };
        oval(t, -32.0, -10.0, -12.0, 4.0, PATCH, false);
        oval(t, 12.0, -10.0, 32.0, 4.0, GREY, false);
        for side in [-1.0, 1.0] {
            t.taper(
                &[q(9.0 * side, -12.0), q(16.0 * side, -20.0), q(13.0 * side, -31.0)],
                thick(8.0),
                thick(4.0),
                HORN,
            );
        }
        oval(t, -18.0, -19.0, 18.0, 19.0, MILK, false);
        oval(t, -17.5, -17.0, -1.0, 6.0, PATCH, true);
        if self.moo {
            oval(t, -13.0, 12.0, 13.0, 41.0, PINK, false);
        }
        oval(t, -20.0, 4.0, 20.0, 26.0, PINK, false);
        if self.moo {
            oval(t, -8.5, 19.0, 8.5, 37.0, MOUTH, true);
        }
        oval(t, -11.0, 9.0, -5.0, 16.0, ROSE, true);
        oval(t, 5.0, 9.0, 11.0, 16.0, ROSE, true);
        let r = if self.wide { 7.6 } else { 5.4 };
        for e in [-7.5, 7.5] {
            oval(t, e - r - 1.4, -7.4 - r, e + r + 1.4, -4.6 + r, INK, true);
            oval(t, e - r, -6.0 - r, e + r, -6.0 + r, WHITE, true);
            oval(t, e - 2.3, -8.0, e + 2.6, -3.1, INK, true);
        }
    }
}

// ---- What the four have in common

/// When it strikes its own skin on its mat (BOM, BOM), when it is off, and when it has got there.
const BOMS: [f64; 2] = [-3.5, -3.0];
const OFF: f64 = -2.5;
const THERE: f64 = OFF + DART;

/// How high over its mat it hangs before it is off: lower at the top of the page, where the picture ends.
fn deck(s: &Strike) -> f64 {
    s.me.1 + if s.me.1 < 7.0 { 0.9 } else { -1.9 }
}

/// Its way to `high`: up off its mat, a dart to one side and a dart to the other as they do, and there it is.
fn sets_out(s: &Strike, high: P) -> Vec<(f64, P)> {
    let (x, y, d) = (s.me.0, deck(s), s.dir());
    vec![
        (-4.0, s.me),
        (-3.6, (x, y)),
        (-3.18, (x + 1.5 * d, y - 0.5)),
        (-2.68, (x - 0.9 * d, y)),
        (THERE, high),
    ]
}

/// The ball it is about: the first that is hit, else where the shot ends.
fn victim(s: &Strike) -> P {
    s.blows.first().map_or_else(|| s.spot(), |b| b.at)
}

/// Beats from the hit on the video's clock, which runs on while the picture stands still on the one.
fn clock(s: &Strike) -> f64 {
    s.now / s.beat
}

/// Above this row of the page the picture ends before it could hang over a ball.
const TOP: f64 = 6.6;

/// How far it leans so that its hatch looks at `c` from `high`: not at all while it hangs over it.
fn aims(high: P, c: P) -> f64 {
    if c.1 < TOP {
        angle((0.0, 0.0), (c.1 - high.1, high.0 - c.0)).clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

/// Where it can hang over `c` with nobody behind it: the first of a few places up the page from it that is free, else
/// the freest.
fn over(s: &Strike, c: P) -> P {
    if c.1 < TOP {
        let d = s.dir();
        return pick(s, c, &[(3.8 * d, -2.0), (-3.8 * d, -2.0)], (0.0, 0.7), 2.2);
    }
    const SPOTS: [P; 7] = [
        (0.0, -4.9),
        (1.5, -4.7),
        (-1.5, -4.7),
        (2.7, -4.1),
        (-2.7, -4.1),
        (3.7, -3.3),
        (-3.7, -3.3),
    ];
    pick(s, c, &SPOTS, (0.0, 0.7), 2.9)
}

/// Where somebody has room beside `c`, on the page.
fn beside(s: &Strike, c: P) -> P {
    const SPOTS: [P; 6] = [
        (3.4, 0.5),
        (-3.4, 0.5),
        (2.9, 2.2),
        (-2.9, 2.2),
        (2.9, -2.0),
        (-2.9, -2.0),
    ];
    pick(s, c, &SPOTS, (0.0, 0.0), 2.5)
}

/// The first of the `spots` round `c` that has `room` between its middle, `by` off it, and every ball, else the
/// freest.
fn pick(s: &Strike, c: P, spots: &[P], by: P, room: f64) -> P {
    let free = |d: P| {
        let q = (c.0 + d.0 + by.0, c.1 + d.1 + by.1);
        if q.0 < 1.4 || q.0 > s.page.0 - 1.4 || q.1 > s.page.1 - 1.0 {
            return 0.0;
        }
        (s.foes.iter().chain(&s.mates))
            .filter(|b| b.ball != s.who && dist(b.at, c) > 0.5)
            .map(|b| dist(b.at, q))
            .fold(9.0, f64::min)
    };
    let best = (spots.iter().copied())
        .find(|&d| free(d) > room)
        .unwrap_or_else(|| (spots.iter().copied()).fold(spots[0], |a, b| if free(b) > free(a) { b } else { a }));
    (c.0 + best.0, c.1 + best.1)
}

/// How far a mallet is down that strikes on the beat `at`: it swings back, comes down on it, and goes up again.
fn stroke(b: f64, at: f64) -> f64 {
    let back = 0.3 * bump(seg(b, at - 0.4, at - 0.1));
    ei(seg(b, at - 0.16, at)) * (1.0 - eio(seg(b, at + 0.06, at + 0.4))) - back
}

/// Its mallets as they strike on the `beats`: both of them, or one and then the other; and how long ago the last
/// stroke was.
fn plays(ship: &mut Saucer, s: &Strike, b: f64, beats: &[f64], turns: bool) {
    for (i, &at) in beats.iter().enumerate() {
        let d = stroke(b, at);
        for (j, arm) in ship.down.iter_mut().enumerate() {
            if (!turns || i % 2 == j) && d.abs() > arm.abs() {
                *arm = d;
            }
        }
        if b >= at {
            ship.struck = (b - at) * s.beat;
        }
    }
}

/// The fighter itself is the dome: its ball flies with its ship.
fn dome(fx: &mut Fx, s: &Strike, ship: &Saucer) {
    let beaten = ship.down[0].max(ship.down[1]).max(0.0);
    fx.pose(
        s.who,
        Pose {
            off: (ship.at.0 - s.me.0, ship.at.1 - s.me.1 + 0.08 * beaten),
            lift: 0.4 * ship.k.0,
            squash: -0.10 * beaten,
            way: PI / 2.0,
            roll: ship.lean.to_degrees() * 0.9,
            ..Pose::REST
        },
    );
}

/// Whether the ball at `c` can be lifted now, and which it is: one that stands there, with no dome over it.
fn loose(s: &Strike, c: P) -> Option<usize> {
    (s.foes.iter())
        .find(|f| dist(f.at, c) < 0.5 && !f.domed)
        .map(|f| f.ball)
}

/// Whether a ball still stands at `c`.
fn stands(s: &Strike, c: P) -> bool {
    let there = |at: P| dist(at, c) < 0.5;
    s.foes.iter().any(|f| there(f.at)) && !s.blows.iter().any(|b| there(b.at) && b.landed() && b.popped)
}

/// Out of sight: in the ship.
fn aboard(fx: &mut Fx, ball: usize) {
    fx.pose(
        ball,
        Pose {
            off: (0.0, -200.0),
            ..Pose::REST
        },
    );
}

/// Something heavy lands at `c`, `age` seconds ago: the paper cracks and shivers, dust.
fn slam(fx: &mut Fx, s: &Strike, c: P, r: f64, age: f64, seed: u64) {
    if age < 0.0 {
        return;
    }
    let u = seg(age, 0.0, 0.5);
    fx.cracks(c, r, 8, eo(seg(age, 0.0, 0.1)), 1.0 - seg(s.b, 2.6, 3.8), seed);
    fx.dust(c, 1.15 * r, seg(age, 0.0, 0.55), seed + 1);
    fx.ripple(c, 2.6 * r * eo(u), 1.3, 2.0, 0.22 * (1.0 - u));
}

// ---- ABDUCTION: up in its light, down on the one, and what else was in there

/// When its light comes on, and when it goes home.
const SHINES: f64 = -2.12;
const HOME: f64 = 3.0;

fn abduction(fx: &mut Fx, s: &Strike) {
    let c = victim(s);
    let n = clock(s);
    let high = over(s, c);
    let mut stops = sets_out(s, high);
    stops.extend([(HOME, (s.me.0, deck(s))), (HOME + 0.3, s.me)]);
    let (mut at, lean) = darts(s, &stops);
    // (rid of the weight it leaps up)
    let hangs = s.b > THERE && s.b < HOME - 0.3;
    if s.nth % 3 == 1 {
        at.1 -= 1.5 * eo(seg(n, 0.2, 0.5)) * (1.0 - eio(seg(n, 1.9, 2.5)));
    }
    at.1 -= 0.8 * bump(seg(n, 0.0, 0.9)) + if hangs { 0.07 * sin(n * PI) } else { 0.0 };
    let out = pop(s.on(-4.0, -3.72)) * (1.0 - ei(s.on(HOME + 0.3, HOME + 0.55)));
    let leans = aims(high, c) * eo(s.on(THERE - 0.12, THERE + 0.1)) * (1.0 - eio(s.on(HOME - 0.4, HOME - 0.24)));
    let mut ship = Saucer {
        lean: lean + leans,
        k: (out, out),
        lamps: chase(n, if s.b > SHINES && s.b < 0.0 { 1.0 } else { 0.5 }),
        ..Saucer::new(at)
    };
    plays(&mut ship, s, n, &[BOMS[0], BOMS[1], 0.0], false);
    if s.b > SHINES && s.b < -0.45 {
        // the light is a roll on its own skin
        let r = 0.78 + 0.22 * sin(n * TAU * 4.0);
        ship.down = [r, 1.56 - r];
        ship.struck = (n * 4.0).rem_euclid(1.0) * 0.3;
    }
    let shines = eo(s.on(SHINES, SHINES + 0.2)) * (1.0 - s.on(-0.2, -0.1));
    ship.hatch = eo(s.on(SHINES - 0.2, SHINES)) * (1.0 - eio(s.on(HOME - 0.35, HOME - 0.15)));
    let mouth = ship.mouth();
    light(fx, s, mouth, (c.0, c.1 + 0.5), 1.75, shines);
    let ball = loose(s, c).filter(|_| s.b < 0.0);
    if let Some(ball) = ball {
        // up, a little at a time, turning; and down
        let far = (dist(mouth, c) - 1.05).max(0.5);
        let u = s.on(SHINES + 0.1, -0.2);
        let rises = (0.8 * eio(u) + 0.2 * u) * (1.0 - ei(s.on(-0.2, 0.0)));
        let sways = sin(n * TAU * 0.6);
        fx.pose(
            ball,
            Pose {
                off: off((0.0, 0.0), angle(c, mouth), far * rises, 0.14 * sways * rises),
                lift: 1.2 * rises,
                roll: 30.0 * sways * rises,
                squash: 0.14 * s.on(-0.2, 0.0),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
    dome(fx, s, &ship);
    ship.draw(fx);
    slam(fx, s, c, 2.3, s.age, s.seed);
    match s.nth % 3 {
        0 => comes_after(fx, s, c, &ship),
        1 => the_tractor(fx, s, c, &ship),
        _ => in_milk(fx, s, c, &ship),
    }
}

/// When the cow falls out after the enemy, when she lands, when the light fetches her, and when she is in.
const FALLS: f64 = 0.08;
const LANDS: f64 = 0.5;
const FETCHES: (f64, f64) = (1.9, 2.6);

/// How big she is there, and how high the middle of a cow of the size `k` is over that of the ball she stands on, or
/// over the mat where the ball is gone.
const HER: f64 = 1.25;
fn perched(on_ball: bool, k: f64) -> f64 {
    0.73 * k + if on_ball { 0.92 } else { -0.5 }
}

/// Half a beat after the enemy the cow comes down on its head: on her feet, or (the next time that it is her) on her back, or
/// with her pail coming after her. Then the ship remembers what it came for.
fn comes_after(fx: &mut Fx, s: &Strike, c: P, ship: &Saucer) {
    let n = clock(s);
    if !(FALLS..FETCHES.1).contains(&n) {
        return;
    }
    let kind = (s.nth / 3) % 3;
    let mouth = ship.mouth();
    let perch = (c.0, c.1 - perched(stands(s, c), HER));
    let left = perch.0 < mouth.0 + 0.01 && rnd(s.seed, 4) < 0.5;
    let rolls = seg(n, LANDS, LANDS + 0.55);
    fx.dust(c, 3.0, rolls, s.seed + 9);
    fx.ripple(c, 5.6 * eo(rolls), 1.3, 2.0, 0.24 * (1.0 - rolls));
    let u = seg(n, FALLS, LANDS);
    let flat = fade((n - LANDS) * s.beat, 0.24);
    let mut cow = Cow::new(up(along((mouth.0, mouth.1 - 0.2), perch, ei(u)), MID + 1.0));
    let k = lerp(0.35, HER, eo(seg(n, FALLS, 0.3)));
    cow.k = (k * (1.0 + 0.34 * flat), k * (1.0 - 0.36 * flat));
    cow.at.1 += 0.3 * flat;
    cow.bell = ring((n - LANDS) * s.beat, 2.2, 1.2);
    let kicks = SPLAY[(n * 6.0).rem_euclid(2.0) as usize];
    let chews = u8::from((n * 4.0).rem_euclid(2.0) < 1.0);
    let stood = n > LANDS + 0.12;
    if !stood {
        (cow.legs, cow.wide, cow.mouth) = (kicks, true, 2);
    } else {
        (cow.mouth, cow.wide) = (chews, n < 1.0);
    }
    if kind == 1 {
        // over she goes, and there she lies
        cow.turn = PI * eio(u) + 0.16 * ring((n - LANDS) * s.beat, 1.6, 1.4);
        cow.legs = kicks;
        if stood {
            cow.at.1 += 0.2;
        }
    }
    if left {
        cow.k.0 = -cow.k.0;
    }
    let up_again = eio(seg(n, FETCHES.0, FETCHES.1));
    if n > FETCHES.0 - 0.2 {
        let foot = (c.0, c.1 - 0.4);
        light(fx, s, mouth, foot, 1.7, eo(seg(n, FETCHES.0 - 0.2, FETCHES.0)));
        let q = along((cow.at.0, cow.at.1), (mouth.0, mouth.1 + 0.4), up_again);
        cow.at = up(q, cow.at.2);
        let small = 1.0 - 0.72 * ei(up_again);
        cow.k = (cow.k.0 * small, cow.k.1 * small);
        if n > FETCHES.0 {
            (cow.legs, cow.wide, cow.mouth) = (kicks, true, 2);
            cow.turn += 0.3 * sin(n * TAU);
        }
    }
    cow.draw(fx);
    if kind == 2 {
        pail(fx, s, &cow, n);
    }
}

const RED: Col = hex(0xe8392e);
const RED_HI: Col = hex(0xff8a6a);
const YELLOW: Col = hex(0xffd23f);
const TIN: Col = hex(0xc3ccda);
const ZINC: Col = hex(0x7f93b4);

/// A red tractor from its side, the page under the middle of its belly at `at`: `k` across (below 0 it looks to the left) and
/// up, leaning by `lean`, its wheels rolled as far as `rolled`.
fn tractor(fx: &mut Fx, at: P3, k: P, lean: f64, rolled: f64) {
    let small = k.0.abs().min(k.1);
    if small < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, lean).scaled(k.0, k.1));
    let bar = |t: &mut Tool, pts: &[P], r: f64, col: Col| {
        t.taper(pts, r * small, r * small, col);
    };
    // its pipe, its steering wheel, the axle in front
    bar(&mut t, &[(1.05, 2.1), (1.05, 3.3)], 0.12, STEEL);
    bar(&mut t, &[(1.05, 3.3), (1.05, 3.42)], 0.19, PATCH);
    bar(&mut t, &[(-0.5, 2.2), (-0.92, 2.95)], 0.08, STEEL);
    bar(&mut t, &[(-1.22, 2.80), (-0.62, 3.12)], 0.10, PATCH);
    bar(&mut t, &[(1.75, 1.5), (1.75, 0.8)], 0.17, STEEL);
    // the bonnet, the light on it, its grille and its lamp
    t.slab(
        &smooth(
            &[
                (-2.2, 1.40),
                (-2.2, 1.95),
                (-0.8, 2.05),
                (-0.6, 2.42),
                (2.1, 2.36),
                (2.55, 2.1),
                (2.62, 1.40),
            ],
            2,
        ),
        RED,
    );
    t.taper(&[(-0.3, 2.18), (2.0, 2.14)], 0.09 * small, 0.09 * small, RED_HI)
        .flat();
    for i in 0..3 {
        let x = 2.02 + 0.2 * f64::from(i);
        t.taper(
            &[(x, 1.95 - 0.05 * f64::from(i)), (x, 1.62)],
            0.055 * small,
            0.055 * small,
            INK,
        )
        .flat();
    }
    t.dot((2.56, 2.02), 0.22 * small, MILK);
    // the wheels, and the mudguard over the big one
    for (c, r) in [((-1.95, 1.2), 1.2), ((1.75, 0.72), 0.72)] {
        for i in 0..11 {
            let a = TAU * f64::from(i) / 11.0 - rolled / r;
            t.taper(
                &[polar(c, a, 0.8 * r), polar(c, a, 1.05 * r)],
                0.15 * r * small,
                0.13 * r * small,
                PATCH,
            );
        }
        t.oval(c, r, r, PATCH);
        t.oval(c, 0.62 * r, 0.62 * r, YELLOW);
        for i in 0..5 {
            let a = TAU * f64::from(i) / 5.0 - rolled / r;
            t.oval(polar(c, a, 0.4 * r), 0.1 * r, 0.1 * r, PATCH).flat();
        }
        t.oval(c, 0.16 * r, 0.16 * r, RED).flat();
    }
    let guard: Vec<P> = (0..=10)
        .map(|i| polar((-1.95, 1.2), 0.25 + (PI - 0.75) * f64::from(i) / 10.0, 1.42))
        .collect();
    t.taper(&guard, 0.17 * small, 0.17 * small, RED);
    fx.tool(t);
}

/// When the tractor drives off, and when it is out of the picture.
const DRIVES: (f64, f64) = (1.85, 3.0);

/// Half a beat after the enemy a tractor falls out, the cow at the wheel: he is under it. It coughs, and starts; and she drives
/// off, before the light has found her.
fn the_tractor(fx: &mut Fx, s: &Strike, c: P, ship: &Saucer) {
    let n = clock(s);
    if !(FALLS..DRIVES.1).contains(&n) {
        return;
    }
    let side = s.dir();
    let mouth = ship.mouth();
    let ground = (c.0 - 0.25 * side, c.1 + 1.0);
    let u = seg(n, FALLS, LANDS);
    let since = (n - LANDS) * s.beat;
    let flat = fade(since, 0.22);
    let k = 0.92 * lerp(0.3, 1.0, eo(seg(n, FALLS, 0.34)));
    // off she goes, and the big wheel goes over him once more
    let gone = 19.0 * ei(seg(n, DRIVES.0, DRIVES.1));
    let over_him = bump(seg(gone, 0.6, 3.2));
    let runs = seg(n, 0.95, 1.05);
    let shakes = 0.05 * runs * sin(s.t * 95.0);
    let p = along((mouth.0, mouth.1 + 0.6), ground, ei(u));
    let p = (p.0 + side * gone, p.1 - 0.55 * over_him + shakes);
    let lean = side
        * (0.32 * (1.0 - ei(u)) + 0.05 * ring(since, 2.4, 0.4) + 0.16 * over_him - 0.10 * bump(seg(gone, 0.0, 0.9)));
    let size = (side * k * (1.0 + 0.16 * flat), k * (1.0 - 0.24 * flat));
    // the light comes for her, and stays where she was
    let shines = eo(seg(n, 1.62, 1.8)) * (1.0 - seg(n, 2.55, 2.7));
    light(fx, s, mouth, (c.0 + side * gone.min(2.4), c.1 + 0.4), 1.7, shines);
    let turned = Place::facing(up(p, MID + 1.0), lean).scaled(size.0, size.1);
    let mut cow = Cow::new(up(turned.point((-1.85, 3.28)), MID + 0.9));
    cow.k = (0.98 * size.0, 0.98 * size.1);
    cow.turn = lean;
    cow.bell = ring(since, 2.2, 1.2) + 0.5 * runs * sin(n * TAU * 4.0);
    if n < LANDS + 0.35 {
        (cow.wide, cow.mouth) = (true, 2);
    } else {
        cow.mouth = u8::from((n * 4.0).rem_euclid(2.0) < 1.0);
    }
    cow.draw(fx);
    tractor(fx, up(p, MID + 1.0), size, lean, gone / k.max(0.1));
    fx.dust((c.0, c.1 + 0.9), 3.4, seg(n, LANDS, LANDS + 0.55), s.seed + 9);
    // it coughs on every eighth, then smokes away
    for i in 0..9u64 {
        let on = 1.0 + 0.25 * i as f64;
        let u = seg(n, on, on + 0.55);
        if u > 0.0 && u < 1.0 {
            let was = 19.0 * ei(seg(on, DRIVES.0, DRIVES.1));
            let from = (ground.0 + side * (was + 1.05 * k), ground.1 - 3.5 * k);
            fx.puff(
                up((from.0 - 0.8 * side * u, from.1 - 1.3 * u), MID + 1.4),
                if i % 2 == 0 { 0.72 } else { 0.5 },
                hex(0xbdb8c8),
                u,
                s.seed + 60 + i,
            );
        }
    }
    if let Some(b) = (s.blows.iter())
        .find(|b| dist(b.at, c) < 0.5 && !b.shielded)
        .filter(|_| stands(s, c))
    {
        // flat under its belly; round again when it is off him
        let pressed = eo(seg(n, LANDS - 0.02, LANDS + 0.04)) * (1.0 - eo(seg(n, 2.05, 2.3)));
        fx.pose(
            b.ball,
            Pose {
                off: (0.3 * shakes, 0.30 * pressed),
                squash: -0.36 * pressed - 0.2 * ring((n - 2.3) * s.beat, 2.6, 0.5),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
}

/// One half of a big tin pail full of milk, the middle of its rim at `at`: the far one with the milk in it, or the near one
/// (`front`). `k` of its size, tipped by `tip`; its handle stands up at 0, and lies on what is in there at 1.
fn milk_pail(fx: &mut Fx, at: P, k: f64, tip: f64, front: bool, falls: f64) {
    if k < 0.05 {
        return;
    }
    const R: P = (1.72, 0.46);
    let h = if front { MID + 0.9 } else { LOW + 0.2 };
    let mut t = Tool::new(Place::facing(up(at, h), tip).scaled(k, k));
    let arc = |c: f64, r: P, a0: f64, a1: f64| -> Vec<P> {
        (0..=16)
            .map(|i| {
                let a = lerp(a0, a1, f64::from(i) / 16.0);
                (r.0 * cos(a), c + r.1 * sin(a))
            })
            .collect()
    };
    let handle = |t: &mut Tool, high: f64| {
        let line: Vec<P> = arc(0.0, (R.0 - 0.02, high), 0.0, PI);
        t.taper(&line, 0.075 * k, 0.075 * k, mix(TIN, INK, 0.35));
        t.taper(&line[6..=10], 0.17 * k, 0.17 * k, WOOD);
    };
    if front {
        let mut wall = arc(0.0, R, PI, TAU);
        wall.extend(arc(-1.75, (1.22, 0.3), TAU, PI));
        t.slab(&wall, ZINC);
        // the light on it, a hoop round it, the milk up to the brim, and what has run over
        let lit = [(-1.36, -0.62), (-1.02, -0.72), (-0.86, -1.86), (-1.08, -1.78)];
        t.slab(&lit, TIN).flat();
        let hoop = arc(-1.36, (1.33, 0.32), PI + 0.03, TAU - 0.03);
        t.taper(&hoop, 0.07 * k, 0.07 * k, mix(ZINC, INK, 0.4)).flat();
        let mut milk = arc(0.0, (R.0 - 0.12, R.1 - 0.08), PI, TAU);
        milk.push((R.0 - 0.12, 0.10));
        milk.push((-R.0 + 0.12, 0.10));
        t.slab(&milk, MILK).flat();
        t.taper(&arc(0.0, R, PI, TAU), 0.10 * k, 0.10 * k, TIN);
        for (x, long) in [(-0.35, 0.5), (0.85, 0.8)] {
            let y = -R.1 * (1.0 - x * x / (R.0 * R.0)).max(0.0).sqrt();
            t.taper(&[(x, y + 0.06), (x, y - long)], 0.13 * k, 0.17 * k, MILK)
                .flat();
        }
        if falls > 0.4 {
            handle(&mut t, lerp(1.95, 1.18, seg(falls, 0.4, 1.0)));
        }
    } else {
        t.oval((0.0, 0.0), R.0, R.1, mix(TIN, INK, 0.35));
        t.oval((0.0, 0.0), R.0 - 0.12, R.1 - 0.08, MILK).flat();
        if falls <= 0.4 {
            handle(&mut t, lerp(1.35, 1.95, seg(falls, 0.0, 0.4)));
        }
    }
    fx.tool(t);
}

/// While he hangs in the light, a pail of milk comes sliding down the bar and stops under him. In he goes; and its handle comes
/// down on his head. At last the light takes the pail.
fn in_milk(fx: &mut Fx, s: &Strike, c: P, ship: &Saucer) {
    const SLIDES: (f64, f64) = (-1.8, -0.7);
    let n = clock(s);
    if s.b < SLIDES.0 || n > 3.7 {
        return;
    }
    let d = s.dir();
    let mouth = ship.mouth();
    let left = 13.0 * (1.0 - eo(seg(s.b, SLIDES.0, SLIDES.1)));
    let up_ = eio(seg(n, FETCHES.0, FETCHES.1));
    let rim = (c.0 + d * left, c.1 + 0.45);
    let at = along(rim, (mouth.0, mouth.1 + 0.5), up_);
    let k = 1.0 - 0.78 * ei(up_);
    let splash = ring(s.age, 2.6, 0.4);
    let tip = d * (0.13 * ring(s.since(SLIDES.1 - 0.25), 2.0, 0.45) - 0.05 * seg(left, 0.0, 3.0))
        + 0.05 * splash
        + 2.1 * d * bump(seg(n, FETCHES.0, FETCHES.1));
    let falls = ei(seg(n, 0.2, LANDS)) - 0.12 * ring((n - LANDS) * s.beat, 3.0, 0.3).abs();
    if n < FETCHES.1 {
        milk_pail(fx, at, k, tip, false, falls);
        milk_pail(fx, at, k, tip, true, falls);
        if left > 0.3 {
            let way = if d > 0.0 { PI } else { 0.0 };
            fx.streaks(up((at.0 + 1.6 * d, at.1 + 0.9), LOW), way, 0.35 * left, 1.1, WHITE, 0.8);
        }
    }
    let shines = eo(seg(n, FETCHES.0 - 0.2, FETCHES.0)) * (1.0 - seg(n, FETCHES.1, FETCHES.1 + 0.15));
    light(fx, s, mouth, (c.0, c.1 + 1.0), 1.8, shines);
    if s.b < 0.0 {
        return;
    }
    // the milk: up it goes, and out over the bar
    fx.crown(up((c.0, c.1 + 0.3), LOW), 4.0, seg(n, 0.0, 1.0), MILK, s.seed + 5);
    fx.splash(
        up((c.0, c.1 - 0.2), MID + 1.0),
        None,
        s.age,
        1.1,
        13,
        9.5,
        MILK,
        s.seed + 6,
    );
    let puddle = eo(seg(n, 0.1, 0.6)) * (1.0 - s.on(3.0, 3.8));
    fx.paper()
        .oval((c.0, c.1 + 1.0), 2.9 * puddle, 1.35 * puddle, 0.0, MILK, 0.75 * puddle);
    if n < FETCHES.0 {
        fx.star(
            up((c.0, c.1 - 0.85), MID + 1.2),
            0.75,
            WHITE,
            (n - LANDS) * s.beat,
            s.seed + 8,
        );
        fx.splash(
            up((c.0, c.1 + 0.2), MID + 1.0),
            None,
            (n - LANDS) * s.beat,
            0.8,
            6,
            6.5,
            MILK,
            s.seed + 7,
        );
    }
    if let Some(b) = (s.blows.iter())
        .find(|b| dist(b.at, c) < 0.5 && !b.shielded)
        .filter(|_| stands(s, c))
    {
        // he bobs in it, white from top to toe; the pail gone, he sits in a puddle and shakes himself
        let bobs = (1.0 - seg(n, FETCHES.0, FETCHES.0 + 0.2)) * eo(seg(n, 0.0, 0.1));
        let shakes = seg(n, 2.75, 2.85) * (1.0 - seg(n, 3.2, 3.35));
        let clonk = fade((n - LANDS) * s.beat, 0.16);
        fx.pose(
            b.ball,
            Pose {
                off: (
                    0.12 * shakes * sin(s.t * 70.0),
                    bobs * (0.26 * splash + 0.10 * sin(n * TAU * 0.75) + 0.3 * clonk) - 0.7 * bump(seg(n, 2.2, 2.6)),
                ),
                squash: -0.18 * clonk,
                way: PI / 2.0,
                roll: 9.0 * bobs * sin(n * TAU * 0.5),
                white: 0.55 * eo(seg(n, 0.0, 0.1)) * (1.0 - s.on(2.8, 3.3)),
                ..Pose::REST
            },
        );
    }
}

/// A tin pail falls out last and sits down over the cow's face.
fn pail(fx: &mut Fx, s: &Strike, cow: &Cow, n: f64) {
    const CLONK: f64 = 1.0;
    let u = ei(seg(n, 0.62, CLONK));
    if u <= 0.0 {
        return;
    }
    let side = cow.k.0.signum();
    let k = cow.k.1;
    let head = (cow.at.0 + 0.80 * side * k, cow.at.1 - 0.82 * k);
    let at = (head.0, head.1 - 2.6 * (1.0 - u));
    let nods = 0.3 * ring((n - CLONK) * s.beat, 3.0, 0.6) + 0.14;
    let mut t = Tool::new(Place::facing(up(at, MID + 1.2), side * nods).scaled(k, k));
    let tin = hex(0xc3ccda);
    t.taper(
        &[(-0.42, 0.34), (-0.3, 0.86), (0.3, 0.86), (0.42, 0.34)],
        0.05 * k,
        0.05 * k,
        mix(tin, INK, 0.3),
    );
    t.slab(&[(-0.36, 0.46), (0.36, 0.46), (0.52, -0.46), (-0.52, -0.46)], tin)
        .metal();
    t.bar(-0.55, -0.52, 0.55, -0.36, mix(tin, INK, 0.25));
    t.bar(-0.42, 0.06, 0.42, 0.16, mix(tin, INK, 0.3)).flat();
    fx.tool(t);
}

// ---- HOLY COW: an enemy and a cow go in, and one comes out

/// When the enemy is in the ship and when the cow is; the beats it stirs them on; when it lets them out; when she moos,
/// and when her costume bursts.
const FIRST: f64 = -1.5;
const SECOND: f64 = -1.0;
const STIRS: [f64; 3] = [-0.75, -0.5, -0.25];
const OUT: f64 = -0.17;
const MOO: (f64, f64) = (1.0, 2.0);
const BURSTS: f64 = 2.75;

fn holy_cow(fx: &mut Fx, s: &Strike) {
    let c = victim(s);
    let n = clock(s);
    let grass = beside(s, c);
    let both = along(c, grass, 0.42);
    let high = over(s, both);
    let mut stops = sets_out(s, high);
    stops.extend([(1.3, (s.me.0, deck(s))), (1.6, s.me)]);
    let (at, lean) = darts(s, &stops);
    let out = pop(s.on(-4.0, -3.72)) * (1.0 - ei(s.on(1.6, 1.85)));
    // it has swallowed one; it has swallowed the other; it stirs
    let gulp = |at: f64| ring((n - at) * s.beat, 3.0, 0.3);
    let stir = seg(s.b, -0.85, -0.75) * (1.0 - seg(s.b, OUT, 0.0));
    let shove = |i: usize| bump(seg(s.b, STIRS[i], STIRS[i] + 0.24));
    let mut ship = Saucer {
        lean: lean
            + aims(high, both) * eo(s.on(THERE - 0.12, THERE + 0.1)) * (1.0 - eio(s.on(0.8, 0.95)))
            + 0.13 * stir * sin(s.b * TAU * 4.0),
        k: (
            out * (1.0 + 0.10 * gulp(FIRST) + 0.10 * gulp(SECOND)),
            out * (1.0 - 0.12 * gulp(FIRST) - 0.12 * gulp(SECOND) + 0.05 * stir * sin(s.b * TAU * 8.0)),
        ),
        bulge: (0.34 * (shove(0) + shove(2)), 0.34 * (shove(1) + shove(2))),
        lamps: chase(n, if stir > 0.0 { 4.0 } else { 0.5 }),
        ..Saucer::new(at)
    };
    plays(&mut ship, s, n, &BOMS, false);
    plays(&mut ship, s, n, &STIRS, true);
    let ball = loose(s, c);
    let shines = eo(s.on(-2.15, -1.95)) * (1.0 - s.on(SECOND, SECOND + 0.08));
    ship.hatch = shines.max(1.4 * s.on(OUT - 0.05, OUT) * (1.0 - s.on(0.3, 0.6)));
    let mouth = ship.mouth();
    tuft(fx, s, grass, pop(s.on(-4.0, -3.75)) * (1.0 - ei(s.on(3.9, 4.3))));
    if s.b < SECOND + 0.1 {
        let wide = 0.5 * dist(c, grass) + 1.25;
        light(
            fx,
            s,
            mouth,
            (0.5 * (c.0 + grass.0), 0.5 * (c.1 + grass.1) + 0.7),
            wide,
            shines,
        );
    }
    // both of them go up in it, the enemy first
    let climbs = |u: f64| ei(0.3 * u + 0.7 * u * u);
    if let Some(ball) = ball {
        let u = s.on(-2.05, FIRST);
        if s.b < FIRST {
            fx.pose(
                ball,
                Pose {
                    off: polar((0.0, 0.0), angle(c, mouth), dist(mouth, c) * climbs(u)),
                    lift: 1.0 * bump(u),
                    size: lerp(1.0, 0.24, ei(seg(u, 0.4, 1.0))),
                    roll: 300.0 * u * u * s.dir(),
                    ..Pose::REST
                },
            );
        } else if s.b < OUT {
            aboard(fx, ball);
        }
    }
    if s.b < SECOND {
        // she grazes, looks up after it, and there she goes herself
        let u = s.on(-1.7, SECOND);
        let k = HER * pop(s.on(-4.0, -3.8)) * lerp(1.0, 0.26, ei(seg(u, 0.4, 1.0)));
        let looks = s.on(-2.1, -1.95);
        let mut cow = Cow::new(up(
            along(grass, mouth, climbs(u)),
            if u > 0.0 { MID + 0.6 } else { LOW },
        ));
        cow.k = (if c.0 < grass.0 { -k } else { k }, k);
        cow.graze = 1.0 - looks;
        cow.mouth = u8::from((n * 4.0).rem_euclid(2.0) < 1.0);
        cow.wide = looks > 0.5;
        if u > 0.0 {
            (cow.legs, cow.mouth) = (SPLAY[(n * 6.0).rem_euclid(2.0) as usize], 2);
            cow.turn = 0.5 * sin(n * TAU);
        }
        cow.draw(fx);
    }
    dome(fx, s, &ship);
    ship.draw(fx);
    if ball.is_none() {
        // (no light gets at one under a dome: the cow alone comes down on it)
        if s.b >= OUT && n < 3.0 {
            let mut cow = Cow::new(up(along(mouth, (c.0, c.1 - 2.5), ei(s.on(OUT, 0.0))), MID + 1.0));
            let flat = fade(s.now, 0.25);
            let k = 1.5 * (1.0 - ei(seg(n, 2.6, 3.0)));
            cow.k = (k * (1.0 + 0.3 * flat), k * (1.0 - 0.3 * flat));
            (cow.wide, cow.bell) = (true, ring(s.now, 2.0, 1.2));
            cow.draw(fx);
        }
        return;
    }
    costume(fx, s, c, mouth, ball);
}

/// Down she comes, the enemy's ball for a belly: lands on four feet, looks at herself, looks at us, moos, and bursts.
fn costume(fx: &mut Fx, s: &Strike, c: P, mouth: P, ball: Option<usize>) {
    let n = clock(s);
    if n < OUT || n > BURSTS + 0.6 {
        return;
    }
    let u = s.on(OUT, 0.0);
    let at = along(mouth, c, ei(u));
    let k = lerp(0.3, 1.0, u);
    if let Some(ball) = ball.filter(|_| s.b < 0.0) {
        fx.pose(
            ball,
            Pose {
                off: (at.0 - c.0, at.1 - c.1),
                size: k,
                ..Pose::REST
            },
        );
    }
    let whole = stands(s, c);
    if n >= 0.0 {
        slam(fx, s, c, 2.9, s.age, s.seed);
        // her landing runs out to whoever stands round her
        fx.dust(c, 5.4, s.on(0.0, 0.7), s.seed + 9);
        // (four hooves)
        for (i, x) in [-1.3, -0.8, 0.6, 1.1].into_iter().enumerate() {
            fx.puff(
                up((c.0 + x * 1.5, c.1 + 1.6), LOW),
                0.7,
                hex(0xe9dcc3),
                seg(s.now, 0.0, 0.5),
                s.seed + i as u64,
            );
        }
    }
    let ends = if whole { BURSTS } else { 0.5 };
    let away = seg(n, ends, ends + 0.5);
    if away > 0.0 {
        halves(fx, s, c, away);
        return;
    }
    let down = eio(seg(n, 0.45, 0.6)) * (1.0 - eio(seg(n, 0.8, 0.95)));
    let moos = n > MOO.0 && n < MOO.1;
    let swells = if moos { 0.05 * sin(n * TAU * 6.0) } else { 0.0 };
    let cow = Costume {
        at,
        k,
        flat: 1.0 - 0.34 * fade(s.now, 0.3) + 0.12 * ring(s.now - 0.2, 2.0, 0.6) + swells,
        left: rnd(s.seed, 8) < 0.5,
        falls: s.b < 0.0,
        nod: (-4.0 * down, 16.0 * down - if moos { 5.0 } else { 0.0 }),
        moo: moos || s.b < 0.0,
        wide: s.b < 0.0 || n > 0.7,
        bell: ring(s.now, 1.8, 1.6)
            + if n > BURSTS - 0.5 {
                0.8 * sin(n * TAU * 3.0)
            } else {
                0.0
            },
    };
    cow.back(fx);
    cow.front(fx);
    if moos {
        // the moo: it goes round her in fat rings
        let side = if cow.left { -1.0 } else { 1.0 };
        let mouth = (at.0 + 2.0 * side, at.1 - 0.4);
        for i in 0..4 {
            let t = MOO.0 + 0.2 * f64::from(i);
            let u = seg(n, t, t + 0.6);
            if u > 0.0 && u < 1.0 {
                let way = if cow.left { PI } else { 0.0 };
                let keep = 1.0 - ei(seg(u, 0.5, 1.0));
                fx.arc3(
                    up(mouth, MID + 0.4),
                    0.6 + 2.9 * u,
                    way - 0.7,
                    way + 0.7,
                    0.34 * keep + 0.08,
                    hex(0xffe3ea),
                    keep,
                );
            }
        }
    }
}

/// The two halves of the empty costume fly apart, `u` of their way, its zip open.
fn halves(fx: &mut Fx, s: &Strike, c: P, u: f64) {
    let keep = 1.0 - ei(seg(u, 0.7, 1.0));
    for side in [-1.0, 1.0] {
        let at = (c.0 + side * (1.2 + 2.0 * eo(u)), c.1 - 1.6 * bump(u) + 0.6 * u);
        let mut t = Tool::new(Place::facing(up(at, MID + 0.5), side * 1.3 * u).scaled(side * keep, keep));
        let q = |x: f64, y: f64| (x * SUIT, -y * SUIT);
        t.taper(
            &[q(8.0, 12.0), q(6.0, 28.0), q(12.0, 42.0)],
            0.2 * keep,
            0.17 * keep,
            MILK,
        );
        t.taper(
            &[q(20.0, 10.0), q(28.0, 26.0), q(24.0, 40.0)],
            0.2 * keep,
            0.17 * keep,
            GREY,
        );
        t.slab(
            &[
                q(-20.0, -26.0),
                q(16.0, -30.0),
                q(32.0, -12.0),
                q(26.0, 20.0),
                q(-20.0, 26.0),
                q(-8.0, 12.0),
                q(-14.0, 0.0),
                q(-7.0, -13.0),
            ],
            MILK,
        );
        t.slab(
            &[
                q(-20.0, -26.0),
                q(-6.0, -26.0),
                q(2.0, -12.0),
                q(-3.0, 2.0),
                q(3.0, 14.0),
                q(-6.0, 24.0),
                q(-20.0, 26.0),
                q(-8.0, 12.0),
                q(-14.0, 0.0),
                q(-7.0, -13.0),
            ],
            hex(0x6d9ce0),
        )
        .flat();
        t.oval(q(17.0, -12.0), 9.0 * SUIT, 8.0 * SUIT, PATCH).flat();
        t.oval(q(14.0, 12.0), 6.0 * SUIT, 6.0 * SUIT, PATCH).flat();
        if side > 0.0 {
            t.oval(q(38.0, -22.0), 14.0 * SUIT, 14.0 * SUIT, MILK);
            t.oval(q(33.0, -27.0), 6.0 * SUIT, 7.0 * SUIT, PATCH).flat();
            t.oval(q(41.0, -12.0), 13.0 * SUIT, 8.0 * SUIT, PINK);
        }
        fx.tool(t);
    }
    fx.chips(up(c, MID), None, u * 0.5 * s.beat, 0.6, 8, 7.0, STEEL, s.seed + 31);
}

/// What stays of HOLY COW: her hide, as a rug under the enemy's mat.
fn rug(fx: &mut Fx, s: &Strike) {
    let c = victim(s);
    let n = clock(s);
    let lies = pop(seg(n, BURSTS, BURSTS + 0.4));
    if lies <= 0.0 || !fx.seen(c, 4.5) {
        return;
    }
    let half = [
        (0.0, -1.75),
        (0.9, -1.72),
        (1.7, -2.05),
        (2.5, -2.75),
        (3.05, -2.55),
        (2.75, -1.8),
        (2.45, -1.0),
        (2.5, 0.0),
        (2.5, 1.0),
        (2.85, 1.85),
        (3.1, 2.6),
        (2.5, 2.75),
        (1.8, 2.0),
        (0.9, 1.7),
        (0.0, 1.72),
    ];
    let shape = |k: f64| -> Vec<P> {
        let at = |p: P| (c.0 + p.0 * k * lies, c.1 + p.1 * k * lies);
        let mut pts: Vec<P> = half.iter().map(|&p| at(p)).collect();
        pts.extend(half.iter().rev().map(|&(x, y)| at((-1.04 * x, y))));
        pts
    };
    let mut pen = fx.paper();
    pen.poly(&shape(1.05), INK, 1.0).poly(&shape(1.0), hex(0xf1ece2), 1.0);
    for (x, y, a, b, turn) in [
        (-2.0, -1.2, 0.62, 0.42, 0.4),
        (2.1, 0.7, 0.42, 0.62, 0.2),
        (-2.05, 1.35, 0.5, 0.36, -0.5),
        (1.7, -1.55, 0.55, 0.34, -0.3),
        (0.2, 1.62, 0.5, 0.14, 0.0),
        (2.62, -2.2, 0.26, 0.2, 0.7),
        (-2.7, 2.3, 0.3, 0.2, 0.8),
    ] {
        pen.oval((c.0 + x * lies, c.1 + y * lies), a * lies, b * lies, turn, PATCH, 1.0);
    }
}

// ---- CROP CIRCLE: the enemy draws the landing pad, and is what it lands on

/// The field round the enemy, how far the wheat stands out, in balls; and how wide a line is trodden.
const FIELD: f64 = 5.5;
const TRODDEN: f64 = 0.4;
/// The picture is a cow's face, the enemy is the star on her forehead. The right half of her outline, from the enemy's
/// middle, down the page; her ears and her horns (the mallets stamp them); her eyes, her patch, her muzzle and what is in it.
const FACE: [P; 11] = [
    (0.0, -2.15),
    (1.2, -2.2),
    (2.25, -1.8),
    (2.72, -0.8),
    (2.42, 0.4),
    (1.8, 1.35),
    (1.9, 2.1),
    (2.12, 2.95),
    (1.6, 3.75),
    (0.65, 4.08),
    (0.0, 4.12),
];
const EARS: P = (3.5, -1.5);
const HORNS: P = (1.75, -3.0);
const EYES: P = (1.98, -0.25);
const NOSTRILS: P = (0.74, 2.55);
/// When the wheat comes up, when the enemy is dragged round, when the mallets stamp her ears and her horns, when the
/// ship sits down on the enemy, and again; and when it lifts off and shows what it has printed.
const SPROUTS: (f64, f64) = (-3.7, -2.9);
const DRAGS: (f64, f64) = (-1.95, -1.15);
const STAMPS: [f64; 4] = [-1.0, -0.875, -0.75, -0.625];
const PARKS: (f64, f64) = (0.0, 1.0);
const SHOWN: f64 = 1.62;

/// How much of her outline is trodden now: the enemy is at the end of it.
fn dragged(s: &Strike) -> f64 {
    eio(s.on(DRAGS.0, DRAGS.1))
}

/// Her outline all round, from the enemy's middle, the way the enemy is dragged.
fn face(s: &Strike) -> Vec<P> {
    let half = smooth(&FACE, 3);
    let mut pts: Vec<P> = half.iter().map(|&(x, y)| (x * s.dir(), y)).collect();
    pts.extend(half.iter().rev().skip(1).map(|&(x, y)| (-x * s.dir(), y)));
    pts
}

/// Whether `q` lies in the oval round `c`, `rx` by `ry`, turned by `turn`.
fn within(q: P, c: P, (rx, ry): P, turn: f64) -> bool {
    let (x, y) = (q.0 - c.0, q.1 - c.1);
    let (a, b) = (
        (x * cos(turn) + y * sin(turn)) / rx,
        (y * cos(turn) - x * sin(turn)) / ry,
    );
    a * a + b * b < 1.0
}

/// Where a mallet stamps an ear or a horn of hers, as `i` counts them: left ear, right ear, left horn, right horn.
fn tip(i: usize) -> P {
    let (x, y) = if i < 2 { EARS } else { HORNS };
    (if i.is_multiple_of(2) { -x } else { x }, y)
}

/// Its outline.
fn ear_or_horn(i: usize) -> Vec<P> {
    let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
    if i < 2 {
        let turn = -0.32;
        return (0..18)
            .map(|j| f64::from(j) * TAU / 18.0)
            .map(|a| (1.14 * cos(a), 0.52 * sin(a)))
            .map(|(x, y)| {
                (
                    EARS.0 + x * cos(turn) - y * sin(turn),
                    EARS.1 + x * sin(turn) + y * cos(turn),
                )
            })
            .map(|(x, y)| (side * x, y))
            .collect();
    }
    let horn = [
        (1.0, -2.2),
        (1.45, -2.85),
        (1.55, -3.4),
        (1.3, -4.15),
        (1.95, -3.75),
        (2.3, -3.0),
        (2.15, -2.3),
        (1.9, -1.95),
    ];
    horn.map(|(x, y)| (side * x, y)).to_vec()
}

/// Whether the wheat still stands at `q` (from the enemy's middle) though the ship has sat on it: her eyes, the patch
/// round one of them, her nostrils and her mouth.
fn stays_up(q: P) -> bool {
    let mirrored = (q.0.abs(), q.1);
    let patch = within(q, (2.05, -0.55), (0.95, 1.25), 0.15) && !within(q, EYES, (0.6, 0.68), 0.0);
    let mouth = (q.1 - 3.32 - 0.1 * q.0 * q.0).abs() < 0.15 && q.0.abs() < 1.25;
    within(mirrored, EYES, (0.4, 0.52), 0.0) || patch || within(mirrored, NOSTRILS, (0.29, 0.39), 0.0) || mouth
}

fn crop_circle(fx: &mut Fx, s: &Strike) {
    let c = victim(s);
    let n = clock(s);
    let high = over(s, c);
    // sat down it stands askew; then square over it
    let seat = HATCH + if c.1 < TOP { 0.12 } else { 0.34 };
    let askew = (c.0 + 0.62 * s.dir(), c.1 - seat);
    let square = (c.0, c.1 - seat);
    let deck = deck(s);
    let (mut at, mut lean) = darts(s, &sets_out(s, high));
    lean += aims(high, c) * eo(s.on(THERE - 0.12, THERE + 0.1)) * (1.0 - eio(s.on(-0.75, -0.6)));
    if s.b > -0.6 {
        // it lowers itself in three jerks, like a lorry that backs up; sits; gets up; and sits again
        let steps =
            [-0.5, -0.25].iter().map(|&t| 0.28 * eo(s.on(t, t + 0.12))).sum::<f64>() + 0.44 * ei(s.on(-0.13, 0.0));
        at = along(high, askew, steps);
        lean = 0.17 * s.dir() * eo(s.on(-0.5, 0.0));
        let again = eo(seg(n, 0.42, 0.62));
        let sits = ei(seg(n, PARKS.1 - 0.16, PARKS.1));
        at = along(at, (square.0, square.1 - 1.1), again * (1.0 - sits));
        if sits > 0.0 {
            at = along((square.0, square.1 - 1.1), square, sits);
        }
        lean *= 1.0 - again;
        let home = SHOWN;
        if n > home {
            at = darts(
                s,
                &[
                    (home, square),
                    (home + 0.25, (square.0, square.1 - 1.2)),
                    (home + 0.5, (s.me.0, deck)),
                    (home + 0.75, s.me),
                ],
            )
            .0;
        }
    }
    let out = pop(s.on(-4.0, -3.72)) * (1.0 - ei(s.on(3.75, 4.0)));
    let squeal = |t: f64| ring((n - t) * s.beat, 3.0, 0.4);
    let press = squeal(PARKS.0) + squeal(PARKS.1);
    let mut ship = Saucer {
        lean: lean + 0.02 * press,
        k: (out * (1.0 + 0.06 * press), out * (1.0 - 0.08 * press)),
        lamps: chase(n, 0.5),
        legs: eo(s.on(-0.6, -0.45)) * (1.0 - eio(seg(n, SHOWN, SHOWN + 0.3))),
        ..Saucer::new(at)
    };
    // the lamps: amber, on and off, as it backs up; all of them once it has it
    if s.b > -0.6 {
        let on = (n * 4.0).rem_euclid(1.0) < 0.5;
        ship.lamps = match n {
            n if n < 1.1 => 0xff * u8::from(on),
            n if n < SHOWN => 0xff,
            _ => chase(n, 0.5),
        };
    }
    plays(&mut ship, s, n, &BOMS, false);
    let ball = loose(s, c);
    let shines = eo(s.on(-2.2, -2.08)) * (1.0 - s.on(DRAGS.1 + 0.12, DRAGS.1 + 0.2));
    ship.hatch = eo(s.on(-2.26, -2.2)) * (1.0 - s.on(-0.9, -0.7));
    // the enemy is the pen: out to her outline, all the way round, and home
    let far = eio(s.on(DRAGS.0 - 0.15, DRAGS.0)) * (1.0 - eio(s.on(DRAGS.1, DRAGS.1 + 0.18)));
    let on_line = along_path(&face(s), dragged(s)).0;
    let pen = (on_line.0 * far, on_line.1 * far);
    let foot = (c.0 + pen.0, c.1 + pen.1);
    if s.b < 0.0 {
        crop(fx, s);
    }
    grazes(fx, s, c, foot);
    light(
        fx,
        s,
        ship.mouth(),
        (foot.0, foot.1 + 0.6),
        1.6,
        if ball.is_some() { shines } else { 0.0 },
    );
    if let Some(ball) = ball {
        if s.b < 0.0 {
            let runs = s.on(DRAGS.0 - 0.15, DRAGS.0) * (1.0 - s.on(DRAGS.1, DRAGS.1 + 0.18));
            let dizzy = s.on(-1.0, -0.9);
            fx.pose(
                ball,
                Pose {
                    off: pen,
                    lift: 0.35 * runs,
                    roll: 720.0 * dragged(s) * s.dir() + 24.0 * dizzy * sin(n * TAU * 1.5),
                    ..Pose::REST
                },
            );
            fx.scraps(
                up((foot.0, foot.1 + 0.5), LOW),
                (s.b * 5.0).rem_euclid(1.0) * 0.3,
                0.32,
                (5.0 * runs) as u64,
                5.0,
                EAR,
                s.seed + (s.b * 5.0).floor().abs() as u64,
            );
        } else if stands(s, c) {
            // sat on: flat under the belly
            let under = |t: f64, to: f64| eo(seg(n, t, t + 0.06)) * (1.0 - eo(seg(n, to, to + 0.15)));
            let flat = under(PARKS.0, 0.42).max(under(PARKS.1, SHOWN));
            fx.pose(
                ball,
                Pose {
                    squash: -0.34 * flat,
                    way: PI / 2.0,
                    off: (0.0, 0.26 * flat),
                    ..Pose::REST
                },
            );
        }
    }
    // her ears and her horns: both mallets, tuck, tuck, tuck, tuck
    for (i, &t) in STAMPS.iter().enumerate() {
        let u = ei(s.on(t - 0.12, t)) * (1.0 - eo(s.on(t + 0.04, t + 0.2)));
        if u > 0.0 {
            let q = tip(i);
            let q = (c.0 + q.0, c.1 + q.1);
            let mut arm = Tool::new(Place::facing(
                up((q.0, q.1 - 1.5 * (1.0 - u)), MID + 1.4 - u),
                0.25 * s.dir(),
            ));
            arm.rod((0.0, 0.0), (0.4, 5.0), 0.13, WOOD);
            arm.dot((0.0, 0.0), 0.56, FELT);
            fx.tool(arm);
        }
    }
    dome(fx, s, &ship);
    ship.draw(fx);
    if s.b > -0.3 && n < SHOWN {
        ship.sits(fx);
    }
    for t in [PARKS.0, PARKS.1] {
        let age = if t > 0.0 { s.since(t) } else { s.age };
        if age >= 0.0 {
            fx.dust((c.0, c.1 + 0.9), 2.6, seg(age, 0.0, 0.5), s.seed + 3);
            fx.scraps(up((c.0, c.1 + 0.6), LOW), age, 0.8, 9, 8.0, EAR, s.seed + 5 + t as u64);
            fx.ripple(
                c,
                6.0 * eo(seg(age, 0.0, 0.5)),
                1.3,
                2.0,
                0.2 * (1.0 - seg(age, 0.0, 0.5)),
            );
        }
    }
}

/// The cow is in the wheat too: she chews, and her head goes round after the enemy.
fn grazes(fx: &mut Fx, s: &Strike, c: P, foe: P) {
    let n = clock(s);
    let d = s.dir();
    let at = pick(
        s,
        c,
        &[
            (-4.7 * d, 0.4),
            (4.7 * d, 0.4),
            (-3.6 * d, 3.4),
            (3.6 * d, 3.4),
            (-4.4 * d, -2.4),
        ],
        (0.0, 0.0),
        2.6,
    );
    let k = HER * pop(s.on(-3.3, -3.05)) * (1.0 - ei(s.on(3.6, 3.9)));
    if k < 0.05 || (s.foes.iter()).any(|f| dist(f.at, at) < 1.8) {
        return;
    }
    let mut cow = Cow::new(up(at, LOW + 0.2));
    cow.k = (if foe.0 < at.0 { -k } else { k }, k);
    cow.mouth = u8::from((n * 4.0).rem_euclid(2.0) < 1.0);
    // she sees whom it is of; then she eats it
    cow.wide = (n > 0.0 && n < 0.8) || (n > SHOWN + 0.2 && n < 2.7);
    cow.graze = eio(s.on(2.7, 3.0));
    cow.draw(fx);
}

/// The wheat is ripe: a gold field with pale ears, which shows in every light the room has; what is trodden into it is dark.
const EAR: Col = hex(0xfff0b4);
const STRAW: Col = hex(0xe6ae3a);
const EARTH: Col = hex(0xb27a20);
const LAID: Col = hex(0x52300f);

/// The picture in the wheat, all lit up: a cow, `outline` and `tips` (ears and horns) round the enemy at `c`, `k` bright. She
/// looks at whoever looks at her, and winks.
fn shining(fx: &mut Fx, c: P, outline: &[P], tips: &[Vec<P>], n: f64, k: f64) {
    let at = |q: P| (c.0 + q.0, c.1 + q.1);
    let round = |q: P, rx: f64, ry: f64| -> Vec<P> {
        (0..20)
            .map(|i| f64::from(i) * TAU / 20.0)
            .map(|a| at((q.0 + rx * cos(a), q.1 + ry * sin(a))))
            .collect()
    };
    let mut t = Tool::new(Place::page(LOW - 0.35));
    let mut lay = |pts: &[P], col: Col, a: f64| {
        t.slab(pts, col).flat().glass(a * k);
    };
    for (i, tip) in tips.iter().enumerate() {
        let tip: Vec<P> = tip.iter().map(|&q| at(q)).collect();
        lay(&tip, if i < 2 { MINT } else { HORN }, 0.8);
    }
    lay(outline, WHITE, 0.62);
    // a patch round one eye, her muzzle, and the eyes, one of which she shuts for a moment
    lay(&round((2.0, -0.45), 0.66, 1.05), PATCH, 0.8);
    lay(&round((0.0, 3.0), 1.85, 1.08), PINK, 0.9);
    let wink = bump(seg(n, 2.3, 2.75)).min(0.92);
    for side in [-1.0, 1.0] {
        let shut = if side > 0.0 { wink } else { 0.0 };
        let eye = (side * EYES.0, EYES.1);
        lay(&round(eye, 0.62, 0.72 * (1.0 - shut)), WHITE, 1.0);
        lay(
            &round((eye.0 - 0.12 * side, eye.1 + 0.1), 0.32, 0.38 * (1.0 - shut)),
            INK,
            1.0,
        );
        lay(&round((side * NOSTRILS.0, NOSTRILS.1), 0.27, 0.36), ROSE, 1.0);
    }
    let smile: Vec<P> = (0..=20)
        .map(|i| {
            let x = if i <= 10 {
                -1.2 + 0.24 * f64::from(i)
            } else {
                1.2 - 0.24 * f64::from(i - 10)
            };
            let low = if i <= 10 {
                0.0
            } else {
                0.2 * (1.0 - (x / 1.2) * (x / 1.2))
            };
            at((x, 3.42 - 0.16 * x * x + low))
        })
        .collect();
    lay(&smile, MOUTH, 1.0);
    fx.tool(t);
}

/// The wheat: it comes up out of the page round the enemy's mat, is trodden flat where the enemy is dragged and where
/// the mallets stamp, and once the ship is gone it is stubble, with the picture in it to the end.
fn crop(fx: &mut Fx, s: &Strike) {
    let c = victim(s);
    let up_now = eo(s.on(SPROUTS.0, SPROUTS.1));
    if up_now <= 0.0 || !fx.seen(c, FIELD + 1.0) {
        return;
    }
    let cut = s.on(3.6, 4.4);
    let n = clock(s);
    let r = FIELD * up_now;
    let line = face(s);
    let gone = dragged(s);
    let at = |q: P| (c.0 + q.0, c.1 + q.1);
    // how far from the enemy the ship has pressed it flat
    let flat = 5.2 * eo(seg(n, PARKS.1, PARKS.1 + 0.3));
    let mut pen = fx.paper();
    pen.poly(&blob(c, r, 0.35, s.seed), EARTH, 0.9 - 0.5 * cut);
    // (dark all through where it is trodden)
    let bare = mix(LAID, STRAW, 0.08 * (1.0 - cut));
    let trail = (gone * (line.len() - 1) as f64) as usize;
    if flat <= 0.0 {
        let trail: Vec<P> = line[..=trail].iter().map(|&q| at(q)).collect();
        if trail.len() > 1 {
            pen.stroke(&trail, 2.0 * TRODDEN, 2.0 * TRODDEN, bare, 1.0);
        }
    }
    let tips: Vec<Vec<P>> = (0..4).map(ear_or_horn).collect();
    for (tip, &t) in tips.iter().zip(&STAMPS) {
        if s.b >= t {
            let tip: Vec<P> = tip.iter().map(|&q| at(q)).collect();
            pen.poly(&tip, bare, 1.0);
        }
    }
    if flat > 0.0 {
        let head: Vec<P> = (line.iter())
            .map(|&q| {
                let far = dist(q, (0.0, 0.0)).max(0.01);
                at((q.0 * (flat / far).min(1.0), q.1 * (flat / far).min(1.0)))
            })
            .collect();
        pen.poly(&head, bare, 1.0);
        if flat > 4.0 {
            // what stands: her patch, her eyes, her nostrils, her mouth
            let dark = mix(STRAW, EAR, 0.25);
            pen.oval(at((2.05, -0.55)), 0.95, 1.25, 0.15, dark, 1.0)
                .oval(at(EYES), 0.6, 0.68, 0.0, bare, 1.0);
            for side in [-1.0, 1.0] {
                pen.oval(at((side * EYES.0, EYES.1)), 0.42, 0.54, 0.0, dark, 1.0).oval(
                    at((side * NOSTRILS.0, NOSTRILS.1)),
                    0.3,
                    0.4,
                    0.0,
                    dark,
                    1.0,
                );
            }
            let smile: Vec<P> = (0..=10)
                .map(|i| -1.25 + 0.25 * f64::from(i))
                .map(|x| at((x, 3.32 + 0.1 * x * x)))
                .collect();
            pen.stroke(&smile, 0.32, 0.32, dark, 1.0);
            let nose: Vec<P> = (0..=14)
                .map(|i| PI + PI * f64::from(i) / 14.0)
                .map(|a| at((1.85 * cos(a), 2.75 + 1.05 * sin(a))))
                .collect();
            pen.stroke(&nose, 0.2, 0.2, dark, 0.8);
        }
    }
    // it shines as the ship lets go of it
    let glows = seg(n, SHOWN, SHOWN + 0.2) * (1.0 - seg(n, 3.3, 3.9));
    if glows > 0.0 {
        let all: Vec<P> = line.iter().map(|&q| at(q)).collect();
        let mut lamp = fx.light();
        lamp.stroke(&all, 0.3, 0.3, MINT, 0.7 * glows);
        for tip in &tips {
            let round: Vec<P> = tip.iter().chain(tip.first()).map(|&q| at(q)).collect();
            lamp.stroke(&round, 0.24, 0.24, MINT, 0.7 * glows);
        }
        shining(fx, c, &all, &tips, n, glows);
    }
    if cut >= 1.0 {
        return;
    }
    let mut pen = fx.paper();
    // is a place trodden, and which way do the stalks lie there?
    let laid = |q: P| -> Option<f64> {
        let q = (q.0 - c.0, q.1 - c.1);
        for (i, (tip, &t)) in tips.iter().zip(&STAMPS).enumerate() {
            if s.b >= t && inside(q, tip) {
                return Some(if i < 2 { 0.0 } else { PI / 2.0 });
            }
        }
        if flat > 0.0 {
            let there = dist(q, (0.0, 0.0)) < flat && inside(q, &line) && !stays_up(q);
            return there.then(|| angle((0.0, 0.0), q) + PI / 2.0);
        }
        (gone > 0.0 && line[..=trail].iter().any(|&p| dist(p, q) < TRODDEN)).then_some(0.6)
    };
    // row by row, the far ones first: standing stalks with an ear, and flat ones
    let (dx, dy) = (0.30, 0.34);
    let rows = (r / dy) as i32;
    for j in -rows..=rows {
        let y = f64::from(j) * dy;
        let wide = (r * r - y * y).max(0.0).sqrt();
        let cols = (wide / dx) as i32;
        for i in -cols..=cols {
            let one = ((i + 60) * 131 + (j + 60)) as u64;
            let q = (
                c.0 + f64::from(i) * dx + 0.2 * rnd(s.seed, one),
                c.1 + y + 0.14 * rnd(s.seed, one + 7),
            );
            // (nobody sees what is under the mat)
            if (q.0 - c.0).abs() < 1.2 && (q.1 - c.1).abs() < 1.1 {
                continue;
            }
            let tone = rnd(s.seed, one + 13);
            if let Some(way) = laid(q) {
                let col = if tone < 0.3 {
                    mix(LAID, STRAW, 0.35)
                } else {
                    mix(LAID, STRAW, 0.12)
                };
                pen.line(polar(q, way, -0.24), polar(q, way, 0.24), 0.13, col, 1.0 - cut);
            } else {
                let tall = 0.52 * lerp(up_now, 0.22, cut);
                let sway = 0.07 * sin(s.b * PI + 0.9 * q.0) * (1.0 - cut);
                let top = (q.0 + sway, q.1 - tall);
                pen.line(
                    q,
                    top,
                    0.11,
                    if tone < 0.5 { STRAW } else { mix(STRAW, EARTH, 0.4) },
                    1.0 - cut,
                );
                if cut < 0.6 {
                    pen.line(
                        top,
                        (top.0 + 0.3 * sway, top.1 - 0.12),
                        0.17,
                        if tone < 0.33 { mix(EAR, WHITE, 0.3) } else { EAR },
                        1.0 - cut,
                    );
                }
            }
        }
    }
}

// ---- MOTHERSHIP: she has come for her calf, and takes everybody else

/// When the big one is there, when it plays on itself, when it is gone; how long somebody falls; and when its light
/// takes the calf up.
const ARRIVES: (f64, f64) = (-3.1, -2.2);
const SOLO: [f64; 2] = [-2.0, -1.5];
const LEAVES: (f64, f64) = (-1.35, -0.4);
const PLUNGE: f64 = 0.42;
const CALF: (f64, f64) = (2.2, 3.4);

/// Where the big one's dome stands over the enemies, and how many times the little one it is: nobody looks out from
/// under it.
fn fleet(s: &Strike) -> (P, f64) {
    let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    for f in &s.foes {
        lo = (lo.0.min(f.at.0), lo.1.min(f.at.1));
        hi = (hi.0.max(f.at.0), hi.1.max(f.at.1));
    }
    if s.foes.is_empty() {
        (lo, hi) = (s.to, s.to);
    }
    let k = ((hi.1 - lo.1 + 3.4) / 3.38).max((hi.0 - lo.0 + 3.0) / 3.4).max(2.9);
    ((0.5 * (lo.0 + hi.0), 0.5 * (lo.1 + hi.1) - 0.69 * k), k)
}

/// The beat the ball `foe` is back on its mat, the `i`th of them.
fn back_at(s: &Strike, foe: usize, i: usize) -> f64 {
    let own = |b: &&Blow| b.ball == foe && b.kind == HitKind::Own;
    (s.blows.iter().find(own))
        .or(s.blows.iter().find(|b| b.ball == foe))
        .map_or(0.5 * i as f64, |b| s.b - b.age / s.beat)
}

fn mothership(fx: &mut Fx, s: &Strike) {
    let n = clock(s);
    let (c, k) = fleet(s);
    let high = deck(s);
    let (at, lean) = darts(
        s,
        &[(-4.0, s.me), (-3.6, (s.me.0, high)), (3.7, (s.me.0, high)), (4.0, s.me)],
    );
    let out = pop(s.on(-4.0, -3.72)) * (1.0 - ei(s.on(4.0, 4.25)));
    // the little one calls: BOM, bom, BOM, and all its lamps at once
    let mut ship = Saucer {
        lean,
        k: (out, out),
        lamps: if s.b < ARRIVES.1 {
            0xff * u8::from((n * 4.0).rem_euclid(1.0) < 0.6)
        } else {
            chase(n, 0.5)
        },
        ..Saucer::new(at)
    };
    plays(&mut ship, s, n, &[BOMS[0], -3.25, BOMS[1]], true);
    dome(fx, s, &ship);
    ship.draw(fx);
    // (light again before the last one falls: a K.O. lights the room by itself)
    fx.dim(0.5 * eio(s.on(-3.2, -2.2)) * (1.0 - eio(s.on(0.1, 1.8))));
    // the big one comes in from the top of the picture, stops dead over them, plays, and is off again
    let slide = |u: f64| u * u * (1.6 - 0.6 * u);
    let away = slide(1.0 - s.on(ARRIVES.0, ARRIVES.1)).max(slide(s.on(LEAVES.0, LEAVES.1)));
    if s.b > ARRIVES.0 && s.b < LEAVES.1 {
        let lit = eio(s.on(ARRIVES.1 - 0.45, ARRIVES.1)) * (1.0 - eio(s.on(LEAVES.0, LEAVES.0 + 0.55)));
        giant(fx, s, (c.0, c.1 - (c.1 + 2.4 * k + 7.0) * away), k, 0.82 * (1.0 - lit));
    }
    // whoever it stood over is gone when it has gone; and then they fall out of the sky, each on its own hit
    let mut last = (s.to, -1.0);
    for (i, foe) in s.foes.iter().enumerate() {
        let lands = back_at(s, foe.ball, i);
        if lands > last.1 {
            last = (foe.at, lands);
        }
        // (nothing gets one out from under a dome)
        if foe.domed {
            continue;
        }
        let u = s.on(lands - PLUNGE, lands);
        if s.b > LEAVES.0 - 0.2 && u <= 0.0 {
            aboard(fx, foe.ball);
        } else if u > 0.0 && u < 1.0 {
            let up_there = 1.0 - u * u;
            fx.pose(
                foe.ball,
                Pose {
                    off: (0.0, -3.4 * up_there),
                    lift: 9.0 * up_there,
                    squash: 0.2,
                    way: PI / 2.0,
                    roll: 240.0 * up_there * s.dir(),
                    ..Pose::REST
                },
            );
            fx.streaks(
                up((foe.at.0, foe.at.1 - 1.0 - 3.4 * up_there), MID),
                PI / 2.0,
                3.4,
                1.0,
                WHITE,
                0.8,
            );
        }
        // (its shadow is there first)
        let shade = seg(s.b, (lands - 1.0).max(LEAVES.1 - 0.2), lands);
        if shade > 0.0 && shade < 1.0 {
            let mut t = Tool::new(Place::page(0.05));
            t.oval(foe.at, 1.15 * shade, 1.05 * shade, INK).flat().glass(0.5);
            fx.tool(t);
        }
        slam(fx, s, foe.at, 2.7, s.since(lands), s.seed + 20 * i as u64);
        if u > 0.0 {
            let popped = s.blows.iter().any(|b| b.ball == foe.ball && b.popped && b.landed());
            souvenir(fx, s, foe.at, i, lands, popped);
        }
    }
    calf(fx, s, last.0);
}

/// What the ball that stood at `c` has brought back from up there, the `i`th of them: a piece of a cow. It has it on as it
/// falls, and for the rest of the turn; where the ball bursts (`popped`), that is all that lies on its mat.
fn souvenir(fx: &mut Fx, s: &Strike, c: P, i: usize, lands: f64, popped: bool) {
    let u = s.on(lands - PLUNGE, lands);
    let up_there = 1.0 - u * u;
    let since = s.since(lands);
    let lies = if popped { eo(seg(since, 0.0, 0.3)) } else { 0.0 };
    let at = (c.0, c.1 - 3.4 * up_there + 0.35 * lies - 1.1 * bump(lies));
    let turn = 240.0 / 360.0 * TAU * up_there * s.dir();
    // it still swings from the fall
    let swing = 0.5 * ring(since, 2.2, 1.1) + 0.1 * sin(s.t * 5.0);
    let stand = |h: f64| Place::facing(up(at, MID + 9.0 * up_there + h), turn).scaled(1.0, 1.0 - 0.3 * lies);
    match i % 3 {
        0 => {
            // her horns, and an ear to each side
            let mut t = Tool::new(stand(0.25));
            for x in [-1.0, 1.0] {
                t.slab(
                    &[
                        (0.72 * x, 0.52),
                        (1.3 * x, 0.72 + 0.3 * swing * x),
                        (1.72 * x, 0.42 + 0.5 * swing * x),
                        (1.34 * x, 0.2 + 0.4 * swing * x),
                        (0.92 * x, 0.18),
                    ],
                    MILK,
                );
                t.slab(
                    &[
                        (0.98 * x, 0.46),
                        (1.3 * x, 0.56 + 0.3 * swing * x),
                        (1.5 * x, 0.42 + 0.45 * swing * x),
                        (1.26 * x, 0.32 + 0.35 * swing * x),
                    ],
                    PINK,
                )
                .flat();
                t.slab(
                    &[
                        (0.2 * x, 0.94),
                        (0.3 * x, 1.3),
                        (0.62 * x, 1.52),
                        (0.72 * x, 1.98),
                        (0.98 * x, 1.6),
                        (0.92 * x, 1.12),
                        (0.6 * x, 0.76),
                    ],
                    HORN,
                );
            }
            t.oval((0.0, 0.95), 0.36, 0.2, PATCH);
            fx.tool(t);
        }
        1 => {
            // her bell on its red strap
            let mut t = Tool::new(stand(0.25));
            let strap: Vec<P> = (0..=8)
                .map(|j| polar((0.0, 0.25), PI + 0.3 + (PI - 0.6) * f64::from(j) / 8.0, 1.04))
                .collect();
            t.taper(&strap, 0.17, 0.17, STRAP);
            fx.tool(t);
            let hang = stand(0.3);
            let q = hang.point((0.0, -0.8));
            let mut t = Tool::new(Place::facing(up(q, MID + 9.0 * up_there + 0.35), turn + 1.1 * swing));
            t.dot((0.0, -0.98), 0.17, PATCH);
            t.slab(
                &[
                    (-0.24, 0.05),
                    (0.24, 0.05),
                    (0.36, -0.5),
                    (0.56, -0.92),
                    (-0.56, -0.92),
                    (-0.36, -0.5),
                ],
                BELL,
            )
            .metal();
            t.rod((-0.16, 0.12), (0.16, 0.12), 0.1, STRAP);
            fx.tool(t);
        }
        _ => {
            // her tail, which goes on swishing
            let swish = swing + 0.35 * sin(s.t * 7.0);
            let place = stand(-0.2);
            let line = [
                (0.85, -0.3),
                (1.35, -0.1),
                (1.6, 0.5 + 0.3 * swish),
                (1.95 + 0.2 * swish, 1.05 + 0.5 * swish),
            ];
            let line: Vec<(P, f64)> = smooth(&line, 4).iter().map(|&p| (place.point(p), 0.13)).collect();
            fx.pipe(MID + 9.0 * up_there + 0.1, &line, MILK, 0.0);
            let mut t = Tool::new(stand(0.2));
            let end = (1.95 + 0.2 * swish, 1.05 + 0.5 * swish);
            t.slab(
                &[
                    (end.0 - 0.2, end.1 - 0.1),
                    (end.0 - 0.25, end.1 + 0.35),
                    (end.0 + 0.1, end.1 + 0.85),
                    (end.0 + 0.4, end.1 + 0.3),
                    (end.0 + 0.2, end.1 - 0.1),
                ],
                PATCH,
            );
            // (and a patch of her hide)
            t.slab(
                &[(-0.75, 0.55), (-0.35, 0.86), (0.05, 0.7), (-0.05, 0.3), (-0.5, 0.15)],
                PATCH,
            )
            .flat();
            fx.tool(t);
        }
    }
}

/// Her calf stood in the middle of them all the time, grazing by the ball at `by`. It looks after the big one, it
/// starts at every thud; and then the light is back, for the right one.
fn calf(fx: &mut Fx, s: &Strike, by: P) {
    let n = clock(s);
    let grass = beside(s, by);
    tuft(fx, s, grass, pop(s.on(-4.0, -3.75)) * (1.0 - ei(s.on(3.9, 4.3))));
    if n > CALF.1 + 0.3 {
        return;
    }
    let mouth = (grass.0, grass.1 - 11.0);
    let shines = eo(seg(n, CALF.0 - 0.45, CALF.0 - 0.2)) * (1.0 - eio(seg(n, CALF.1 - 0.3, CALF.1 + 0.3)));
    light(fx, s, mouth, (grass.0, grass.1 + 0.9), 1.9, shines);
    let u = seg(n, CALF.0, CALF.1);
    if u >= 1.0 {
        return;
    }
    let starts = (s.foes.iter().enumerate())
        .map(|(i, f)| bump(seg(n, back_at(s, f.ball, i), back_at(s, f.ball, i) + 0.3)))
        .fold(0.0, f64::max);
    let at = along(grass, mouth, ei(u));
    let mut cow = Cow::new(up((at.0, at.1 - 0.4 * starts), if u > 0.0 { MID + 0.6 } else { LOW }));
    let looks = s.on(LEAVES.0, LEAVES.1) * (1.0 - eio(seg(n, 1.5, 1.7))) + eio(seg(n, CALF.0 - 0.4, CALF.0 - 0.2));
    let k = HER * pop(s.on(-4.0, -3.8));
    cow.k = (if by.0 < grass.0 { -k } else { k }, k);
    cow.graze = 1.0 - looks.min(1.0);
    cow.wide = looks > 0.5;
    cow.mouth = u8::from((n * 4.0).rem_euclid(2.0) < 1.0);
    if u > 0.0 {
        (cow.legs, cow.mouth) = (SPLAY[(n * 5.0).rem_euclid(2.0) as usize], 2);
        cow.turn = 0.22 * sin(n * TAU * 0.8);
        cow.bell = sin(n * TAU * 1.6);
    }
    cow.draw(fx);
}

/// The big one: the little one's shape `k` times over, and in its dome the cow's mother at the wheel; `night` dark.
fn giant(fx: &mut Fx, s: &Strike, at: P, k: f64, night: f64) {
    let n = clock(s);
    let high = 4.0;
    let sways = 0.05 * ring(s.since(ARRIVES.1), 1.6, 0.8);
    let z = k / grow(high);
    let mut ship = Saucer {
        h: high,
        lean: sways,
        k: (z, z),
        lamps: chase(n, 0.75),
        night,
        ..Saucer::new(at)
    };
    plays(&mut ship, s, n, &SOLO, true);
    ship.draw(fx);
    let place = |h: f64| Place::facing(up(at, h), sways).scaled(k / grow(h), k / grow(h));
    // in its dome: her shoulders, her collar with the bell, her head, and her hooves on the wheel
    let h = high + 0.1;
    let thick = |w: f64| w * k / grow(h);
    let steers = sin(n * TAU * 0.5);
    let mut t = Tool::new(place(h));
    t.dot((0.0, 0.0), thick(1.0), hex(0x4d7f95));
    t.oval((0.0, -0.74), 0.60, 0.24, MILK);
    t.oval((-0.34, -0.72), 0.17, 0.12, PATCH).flat();
    t.taper(&[(0.0, -0.10), (0.0, -0.60)], thick(0.24), thick(0.30), MILK);
    t.taper(
        &[(-0.29, -0.40), (0.0, -0.50), (0.29, -0.40)],
        thick(0.05),
        thick(0.05),
        STRAP,
    );
    t.tint(NIGHT, night);
    fx.tool(t);
    // (the costume's head, in the middle of the dome)
    let face = 0.62 * k;
    let moos = SOLO.iter().any(|&t| (t - 0.08..t + 0.3).contains(&n));
    let h = high + 0.2;
    let mother = Costume {
        at: (at.0 - 58.0 * SUIT * face, at.1 + 17.0 * SUIT * face),
        k: face / grow(h),
        flat: 1.0,
        left: false,
        falls: false,
        nod: (5.0 * steers, if moos { -4.0 } else { 1.5 * sin(n * TAU * 2.0) }),
        moo: moos,
        wide: true,
        bell: 0.0,
    };
    let mut t = Tool::new(mother.place(h));
    mother.head(&mut t);
    t.tint(NIGHT, night);
    fx.tool(t);
    let h = high + 0.25;
    let mut t = Tool::new(place(h));
    let wheel: Vec<P> = (0..=20)
        .map(|i| polar((0.0, -0.78), TAU * f64::from(i) / 20.0, 1.0))
        .map(|p| (0.40 * p.0, -0.78 + 0.13 * (p.1 + 0.78)))
        .collect();
    t.taper(&wheel, 0.045 * k / grow(h), 0.045 * k / grow(h), hex(0x3a3547));
    for side in [-1.0, 1.0] {
        let hoof = (0.38 * side, -0.76 + 0.07 * side * steers);
        t.taper(
            &[(0.56 * side, -0.62), hoof],
            0.085 * k / grow(h),
            0.085 * k / grow(h),
            MILK,
        );
        t.dot(hoof, 0.10 * k / grow(h), HOOF);
    }
    t.tint(NIGHT, night);
    fx.tool(t);
    let mut t = Tool::new(place(high + 0.3));
    t.dot((0.0, 0.0), k / grow(high + 0.3), hex(0xdff6ff)).glass(0.16);
    t.tint(NIGHT, night);
    fx.tool(t);
    let mut t = Tool::new(place(high + 0.35));
    t.taper(
        &[(-0.78, 0.18), (-0.62, 0.52), (-0.34, 0.74)],
        0.05 * k,
        0.06 * k,
        WHITE,
    )
    .flat();
    t.dot((-0.80, -0.06), 0.05 * k, WHITE).flat();
    t.tint(NIGHT, night);
    fx.tool(t);
}

/// What stays: the dents they made.
fn dents(fx: &mut Fx, s: &Strike) {
    for (i, foe) in s.foes.iter().enumerate() {
        if s.since(back_at(s, foe.ball, i)) < 0.0 || foe.domed || !fx.seen(foe.at, 3.0) {
            continue;
        }
        fx.cracks(foe.at, 2.5, 7, 1.0, 0.8, s.seed + 20 * i as u64);
        fx.scorch(foe.at, 1.9, 0.5, s.seed + i as u64);
    }
}
