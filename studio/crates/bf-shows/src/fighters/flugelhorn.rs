//! FLUGELHORN's show ([`Show`]): its four attacks as Bar Fight's page draws them. It is the moth of its Boxing: the glass
//! ball is the body of a fluffy sage-green luna moth, seen from above. It has nothing against anybody. It only wants the
//! lamp, and its enemy is wearing it.
//!
//! - Ordinary, Lamp (wave, small area): CLICK, there is a light on the enemy's head, another one each time, and the moth
//!   cannot help it: three wiggles, and off it goes. First a lampshade: BONK, face flat on the glass, light out. Then a
//!   candle: wax everywhere, and now it burns at both feelers: a light, right before its nose! It flies after it, round
//!   and round, till it is black. Then a paper lantern, and everybody else has seen it too: nine small ones come and sit
//!   round it like the petals of a sunflower. CLICK. They look at each other.
//! - LV2, LOOSE THREAD (chain): the whole enemy team gets a red Christmas jumper. The moth finds one loose thread, and that
//!   one undoes them all, one after the other. There they stand in their underpants, and the moth has a scarf.
//! - LV3, GLOW UP (2 shots): it winds the enemy up in silk. The cocoon splits, and the enemy has pink wings of its own. A
//!   violet bug zapper comes down on its chain, and now there are two who cannot look away: BZZT. The moth looks at that,
//!   looks at the zapper, and goes in too.
//! - LOW, BIG LAMP (every ball): it looks up and sees the lamp that lights this page, and flies to it. Its shadow grows till
//!   it is as big as the page, a moth with two burning eyes, and beats its wings down on everybody. Then the moth
//!   carries the lamp home and hugs it, and everybody else sits in the dark.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg,
    sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, HIGH, Hit, HitKind, INK, LOW, MID, P3, Place, Pose, SMOKE, Show, Strike, Tool, WHITE, hex, mix,
    thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(lamp).hit(Hit { dust: 0.5, ..Hit::FULL }),
    lv2: Act::new(loose_thread)
        .marks(wool_left)
        .hit(Hit { dust: 0.3, ..Hit::FULL }),
    lv3: Act::new(glow_up).marks(husks).hit(Hit::SOFT),
    low: Act::new(big_lamp).marks(dusted).hit(Hit {
        star: 0.7,
        dust: 0.6,
        ..Hit::FULL
    }),
    wears: None,
};

/// Its wings, their wine-red edge and an eyespot; its fur and that in the shade; its feelers.
const SAGE: Col = hex(0xa8d092);
const SAGE_LO: Col = hex(0x7da876);
const WINE: Col = hex(0x8c2a54);
const SPOT: Col = hex(0xffd054);
const FUR: Col = hex(0xfdf4da);
const FUR_LO: Col = hex(0xdcc69c);
const COMB: Col = hex(0xa8683a);
const BLUSH: Col = hex(0xf5a9a0);
/// The lampshade, dark and lit; its fringe; the light of a lamp.
const SHADE: Col = hex(0xa82c54);
const SHADE_LIT: Col = hex(0xff7a4e);
const GOLD: Col = hex(0xf6c445);
const AMBER: Col = hex(0xffb638);
/// The jumpers' wool, and that in the shade; their white wool and their mittens.
const WOOL: Col = hex(0xe5303e);
const WOOL_LO: Col = hex(0x9c1838);
const CREAM: Col = hex(0xfff6e4);
const MITTEN: Col = hex(0x2f9c5e);
/// Silk; the enemy's own wings and those in the shade; the zapper's light and its cage.
const SILK: Col = hex(0xf3efdf);
const SILK_LO: Col = hex(0xb9ae9c);
const PINK: Col = hex(0xff8fc4);
const PINK_LO: Col = hex(0xd8589a);
const ZAP: Col = hex(0x9b6cff);
const CAGE: Col = hex(0x3c3852);
const SOOT: Col = hex(0x2a2230);
/// The big lamp's enamel; what white paper turns in the shadow of a moth; the dust of a wing.
const ENAMEL: Col = hex(0x1f7f86);
const GLOOM: Col = hex(0x3a2a52);
const DUSTING: Col = hex(0xd9e3ad);

// ---- the moth

/// One pixel of its Boxing drawing (beside a ball of 22 pixels) in balls.
const PX: f64 = 0.84 / 22.0;
/// The outlines of its fore wing and of its hind wing with the tail, from the ball's middle outward, in those pixels, y
/// down: the ones it has in Boxing.
const FORE: [P; 10] = [
    (8.0, -14.0),
    (26.0, -32.0),
    (48.0, -46.0),
    (70.0, -48.0),
    (72.0, -40.0),
    (62.0, -24.0),
    (56.0, -8.0),
    (44.0, 2.0),
    (24.0, 4.0),
    (10.0, 2.0),
];
const HIND: [P; 14] = [
    (10.0, -4.0),
    (34.0, -2.0),
    (48.0, 6.0),
    (47.0, 20.0),
    (38.0, 30.0),
    (35.0, 42.0),
    (40.0, 56.0),
    (50.0, 66.0),
    (47.0, 71.0),
    (36.0, 66.0),
    (26.0, 52.0),
    (22.0, 36.0),
    (14.0, 24.0),
    (6.0, 8.0),
];
/// How far its head's middle is from its ball's, and from there to its brow (balls).
const NECK: f64 = 1.72;
const BROW: f64 = 0.46;

/// The moth round its ball.
#[derive(Clone, Copy)]
struct Moth {
    /// Its ball's middle on the page, and the way its head looks.
    at: P,
    way: f64,
    /// How big it is (1: as it is), and how far it has come out of its ball, 0 to 1.
    size: f64,
    out: f64,
    /// How far open its left and its right wing are (1 flat, 0 edge on), and how far they are swung forward (radians).
    open: [f64; 2],
    fwd: f64,
    /// Its feelers: 1 up and quivering, 0 as usual, -1 flat back, -2 drooping.
    feel: f64,
    /// Where its eyes look, a share of what they can, and how brightly a lamp shines in them, 0 to 1.
    look: P,
    shine: f64,
    /// Its eyes pressed shut; stars going round in them.
    shut: bool,
    daze: bool,
    /// How flat its face is pressed against something, and how far its fur stands on end, 0 to 1.
    press: f64,
    frizz: f64,
    /// How black its face is with soot, 0 to 1.
    soot: f64,
    /// Which way its tails stream, on its own page (balls).
    lag: P,
    /// How far its ball is rolled, degrees.
    roll: f64,
    /// Whether it is over everybody's heads: all of it is drawn over the balls then.
    high: bool,
}

const MOTH: Moth = Moth {
    at: (0.0, 0.0),
    way: -PI / 2.0,
    size: 1.0,
    out: 1.0,
    open: [1.0; 2],
    fwd: 0.0,
    feel: 0.0,
    look: (0.0, 0.0),
    shine: 0.0,
    shut: false,
    daze: false,
    press: 0.0,
    frizz: 0.0,
    soot: 0.0,
    lag: (0.0, 0.0),
    roll: 0.0,
    high: false,
};

/// How open its wings are as it flies: quick and fluffy. `calm` 1 for a slow beat of them.
fn flap(t: f64, calm: f64) -> [f64; 2] {
    let f = 0.68 + 0.38 * sin(t * TAU * lerp(6.0, 2.2, calm));
    [f, f]
}

/// A smooth closed line through `pts`, `n` stretches between each two.
fn closed(pts: &[P], n: u32) -> Vec<P> {
    let m = pts.len();
    let mut line = vec![pts[m - 1]];
    line.extend(pts);
    line.extend([pts[0], pts[1]]);
    let all = smooth(&line, n);
    let n = n as usize;
    all[n..all.len() - 1 - n].to_vec()
}

impl Moth {
    /// A point of its Boxing drawing's wing on its own page (balls, y up), on the side `side` (-1 left, 1 right).
    fn wing_at(&self, (x, y): P, side: f64) -> P {
        let f = self.open[usize::from(side > 0.0)].clamp(0.08, 1.15);
        // it shuts upward: the further out, the higher; and swings round its root
        let (x0, y0) = (x * f - 10.0, y - (1.0 - f) * x * 0.55 + 4.0);
        let (c, s) = (cos(-self.fwd), sin(-self.fwd));
        let (x1, y1) = (x0 * c - y0 * s + 10.0, x0 * s + y0 * c - 4.0);
        let tail = ((y - 26.0) / 45.0).clamp(0.0, 1.0);
        (
            side * x1 * PX * self.out + tail * self.lag.0,
            -y1 * PX * self.out + tail * self.lag.1,
        )
    }

    /// All of it but its ball, which [`Moth::ball`] moves along.
    fn draw(&self, fx: &mut Fx, side: usize, t: f64) {
        if self.out < 0.05 {
            return;
        }
        let k = self.size;
        // the wings, under the ball
        let h = if self.high { MID + 0.6 } else { MID - 0.06 };
        let mut w = Tool::new(Place::facing(up(self.at, h), self.way + PI / 2.0).scaled(k, k));
        for half in [-1.0, 1.0] {
            let to = |pts: &[P]| -> Vec<P> { pts.iter().map(|&p| self.wing_at(p, half)).collect() };
            w.slab(&to(&closed(&HIND, 3)), SAGE_LO);
            let rib = smooth(&[(20.0, 8.0), (32.0, 24.0), (31.0, 42.0), (38.0, 58.0)], 3);
            w.taper(&to(&rib), 0.06, 0.05, mix(SAGE, WHITE, 0.45)).flat();
            w.slab(&to(&closed(&FORE, 3)), SAGE);
            for q in [(54.0, -20.0), (46.0, -8.0)] {
                w.taper(&to(&[(14.0, -10.0), q]), 0.05, 0.04, SAGE_LO).flat();
            }
            w.taper(&to(&smooth(&FORE[..4], 3)), 0.14, 0.09, WINE);
            for (c, r) in [((44.0, -26.0), 0.38), ((35.0, 12.0), 0.27)] {
                let f = self.open[usize::from(half > 0.0)].clamp(0.35, 1.0);
                let c = self.wing_at(c, half);
                let r = r * self.out;
                w.oval(c, r * f, r, WINE).flat();
                w.oval(c, 0.74 * r * f, 0.74 * r, SPOT).flat();
                w.oval(c, 0.40 * r * f, 0.40 * r, INK).flat();
                w.dot((c.0 - 0.18 * r, c.1 + 0.2 * r), 0.14 * r, WHITE).flat();
            }
        }
        fx.tool(w);
        if self.high {
            fx.ghost(side, up(self.at, MID + 0.6), k, 1.0);
        }
        self.head(fx, t);
    }

    /// Its collar, head and feelers, over the ball.
    fn head(&self, fx: &mut Fx, t: f64) {
        let k = self.size;
        let h0 = if self.high { MID + 0.65 } else { MID + 0.2 };
        let mut c = Tool::new(Place::facing(up(self.at, h0), self.way + PI / 2.0).scaled(k, k));
        let p = |r: f64, a: f64| (r * self.out * cos(a), r * self.out * sin(a));
        let sooty = |col: Col| mix(col, SOOT, 0.88 * self.soot);
        for (n, from, to, col) in [(10, 1.12, 1.60, FUR_LO), (9, 1.08, 1.50, sooty(FUR))] {
            // two rows of tufts, the longest at the nape
            for i in 0..n {
                let v = (f64::from(i) - 0.5 * f64::from(n - 1)) / (0.5 * f64::from(n - 1));
                let a = PI / 2.0 + 1.36 * v;
                let tip = lerp(to, from + 0.16, v * v) + 0.42 * self.frizz * (0.6 + 0.4 * f64::from(i % 2));
                c.taper(
                    &[p(from, a), p(tip, a + 0.10 * v)],
                    0.21,
                    0.07 * (1.0 - 0.6 * self.frizz),
                    col,
                )
                .flat();
            }
        }
        fx.tool(c);
        // its face stays nearly upright, whichever way it flies
        let gone = turn(0.0, self.way + PI / 2.0, 1.0);
        let tilt = (0.35 * gone).clamp(-0.55, 0.55);
        let at = polar(self.at, self.way, k * self.out * (NECK - 0.28 * self.press));
        let mut h = Tool::new(Place::facing(up(at, h0 + 0.15), tilt).scaled(k * self.out, k * self.out));
        // two combs for feelers, leaning with the way it looks
        let lean = lerp(0.0, gone - tilt, 0.55);
        let quiver = if self.feel > 0.5 {
            0.05 * sin(t * TAU * 7.0)
        } else {
            0.0
        };
        for side in [-1.0, 1.0] {
            let feel = self.feel.clamp(-2.0, 1.0);
            // where its middle and its tip are: up, as usual, flat back, drooping
            let (mid, tip): (P, P) = match feel {
                f if f >= 0.0 => ((0.42, 0.95), (lerp(0.98, 0.62, f), lerp(1.12, 1.62, f))),
                f if f >= -1.0 => (
                    (lerp(0.42, 0.62, -f), lerp(0.95, 0.62, -f)),
                    (lerp(0.98, 1.30, -f), lerp(1.12, 0.45, -f)),
                ),
                f => (
                    (0.62, lerp(0.62, 0.85, -f - 1.0)),
                    (lerp(1.30, 1.12, -f - 1.0), lerp(0.45, 0.05, -f - 1.0)),
                ),
            };
            let (c, s) = (cos(-lean), sin(-lean));
            let to = |(x, y): P| (x * c - y * s, x * s + y * c);
            let line = smooth(
                &[(side * 0.2, 0.3), (side * mid.0, mid.1), (side * tip.0 + quiver, tip.1)],
                4,
            );
            for (i, &p) in line.iter().enumerate().skip(2) {
                let l = 0.34 - 0.022 * i as f64;
                h.taper(&[to(p), to((p.0 + side * 0.12, p.1 - l))], 0.045, 0.03, COMB)
                    .flat();
                h.taper(&[to(p), to((p.0 - side * 0.14, p.1 + l))], 0.045, 0.03, COMB)
                    .flat();
            }
            let line: Vec<P> = line.iter().map(|&p| to(p)).collect();
            h.taper(&line, 0.085, 0.05, mix(COMB, INK, 0.35));
        }
        let (wide, high) = (0.68 * (1.0 + 0.20 * self.press), 0.52 * (1.0 - 0.24 * self.press));
        for i in 0..5 {
            // a tuft on its brow
            let x = (f64::from(i) - 2.0) * 0.13;
            let up = 0.50 + 0.18 * (1.0 - (x * 2.4).abs()) + 0.34 * self.frizz;
            h.taper(&[(x, 0.36), (1.4 * x, up)], 0.10, 0.03, sooty(FUR)).flat();
        }
        h.oval((0.0, -0.03), wide, high, sooty(FUR_LO)).flat();
        h.oval((0.0, 0.03), 0.97 * wide, 0.93 * high, sooty(FUR)).flat();
        for side in [-1.0, 1.0] {
            h.oval((side * 0.52 + 0.05 * self.look.0, -0.24), 0.12, 0.08, BLUSH)
                .flat();
            let e = (side * 0.29 + 0.10 * self.look.0, 0.0 + 0.09 * self.look.1);
            if self.shut {
                h.taper(
                    &[(e.0 - 0.17, e.1 - 0.05), (e.0, e.1 + 0.09), (e.0 + 0.17, e.1 - 0.05)],
                    0.055,
                    0.055,
                    INK,
                )
                .flat();
                continue;
            }
            if self.soot > 0.5 {
                // two white eyes in all that black
                h.oval(e, 0.25, 0.3, WHITE).flat();
                h.oval((e.0, e.1 - 0.02), 0.1, 0.13, INK).flat();
                continue;
            }
            h.oval(e, 0.215, 0.275, INK).flat();
            if self.daze {
                let a = t * TAU * 1.5 + side;
                h.dot((e.0 + 0.10 * cos(a), e.1 + 0.13 * sin(a)), 0.065, WHITE).flat();
                h.dot((e.0 - 0.10 * cos(a), e.1 - 0.13 * sin(a)), 0.045, WHITE).flat();
                continue;
            }
            h.dot((e.0 - 0.07, e.1 + 0.12), 0.07, WHITE).flat();
            if self.shine > 0.0 {
                // a little lamp in each eye
                let r = 0.13 * self.shine;
                h.slab(
                    &[
                        (e.0 - 0.5 * r, e.1 + 0.02),
                        (e.0 + 0.5 * r, e.1 + 0.02),
                        (e.0 + r, e.1 - 0.07),
                        (e.0 - r, e.1 - 0.07),
                    ],
                    AMBER,
                )
                .hot();
                h.oval((e.0, e.1 - 0.12), 0.9 * r, 0.5 * r, mix(AMBER, WHITE, 0.5))
                    .hot();
            }
        }
        fx.tool(h);
    }

    /// Its own ball goes where it is.
    fn ball(&self, fx: &mut Fx, s: &Strike) {
        fx.pose(
            s.who,
            Pose {
                off: (self.at.0 - s.me.0, self.at.1 - s.me.1),
                size: if self.high { 0.0 } else { self.size },
                roll: self.roll,
                ..Pose::REST
            },
        );
    }

    /// Both.
    fn shown(&self, fx: &mut Fx, s: &Strike) {
        self.ball(fx, s);
        self.draw(fx, s.side, s.t);
    }

    /// The tips of its feelers, up as they are when it is excited ([`Moth::head`] draws them so).
    fn feelers(&self) -> [P; 2] {
        let gone = turn(0.0, self.way + PI / 2.0, 1.0);
        let tilt = (0.35 * gone).clamp(-0.55, 0.55);
        let k = self.size * self.out;
        let at = polar(self.at, self.way, k * (NECK - 0.28 * self.press));
        let place = Place::facing(up(at, MID), tilt).scaled(k, k);
        let lean = 0.55 * (gone - tilt);
        let (c, s) = (cos(-lean), sin(-lean));
        [-0.62, 0.62].map(|x| place.point((x * c - 1.62 * s, x * s + 1.62 * c)))
    }

    /// The point before its mouth.
    fn mouth(&self) -> P {
        polar(self.at, self.way, self.size * (NECK + BROW))
    }
}

// ---- the lamp on the enemy's head

/// The lampshade: the middle of its lower rim at `at`, turned by `tilt`, `h` over the page, `lit` how brightly the lamp
/// under it burns, 0 to 1.
fn shade(fx: &mut Fx, at: P, h: f64, tilt: f64, lit: f64, t: f64) {
    let mut s = Tool::new(Place::facing(up(at, h), tilt));
    let col = mix(SHADE, SHADE_LIT, lit);
    // the chain with its little ball, swinging
    let swing = 0.12 * sin(t * 5.0);
    s.rod((0.78, 0.05), (0.80 + swing, -0.62), 0.045, GOLD).flat();
    s.dot((0.80 + swing, -0.70), 0.12, GOLD).metal();
    s.slab(&[(-1.06, 0.0), (1.06, 0.0), (0.56, 0.98), (-0.56, 0.98)], col);
    for x in [-0.55, 0.0, 0.55] {
        s.taper(&[(x, 0.08), (0.54 * x, 0.92)], 0.05, 0.04, mix(col, INK, 0.35))
            .flat();
    }
    s.bar(-0.60, 0.92, 0.60, 1.06, GOLD).bar(-1.08, -0.10, 1.08, 0.08, GOLD);
    for i in 0..9 {
        let x = (f64::from(i) - 4.0) * 0.25;
        s.taper(
            &[(x, -0.08), (x, -0.24)],
            0.075,
            0.05,
            mix(GOLD, INK, 0.12 * f64::from(i % 2)),
        )
        .flat();
    }
    s.dot((0.0, 1.14), 0.11, GOLD).metal();
    fx.tool(s);
}

/// Where on a ball the rim of its lampshade sits.
fn brow(c: P) -> P {
    (c.0, c.1 - 0.66)
}

/// The light of a lamp in the glass at `c`: `k` how bright, 0 to 1, in the colour `col`.
fn shining(fx: &mut Fx, c: P, k: f64, t: f64, col: Col) {
    if k <= 0.0 {
        return;
    }
    fx.pool(c, 4.6, col, 0.75 * k);
    fx.lit(up(c, 2.8), col, 1.1 * k, 5.0);
    fx.glow(up(c, 2.0), 1.7, col, 0.45 * k);
    let mut g = Tool::new(Place::facing(up(c, MID + 0.08), 0.0));
    g.dot((0.0, 0.0), 0.90, col).flat().glass(0.42 * k);
    fx.tool(g);
    // the ticks round a lamp that is on, in a picture book
    let r = 1.42 + 0.05 * sin(t * 9.0);
    for i in 0..9 {
        let a = -0.35 + f64::from(i) * (PI + 0.7) / 8.0;
        let (p, q) = (polar(c, a, r), polar(c, a, r + 0.42 * k));
        fx.band(
            MID + 0.1,
            vec![(p, 0.075), (q, 0.055)],
            mix(col, WHITE, 0.6),
            0.6,
            true,
            1.0,
        );
    }
}

/// A tongue of flame with its foot at `at`, blown toward `way`, `long` balls long.
fn flame(fx: &mut Fx, at: P3, way: f64, long: f64) {
    if long <= 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way));
    for (k, col) in [(1.0, hex(0xf0561c)), (0.7, hex(0xffb02c)), (0.4, hex(0xfff6d0))] {
        let (l, w) = (long * k, 0.36 * long * k);
        t.slab(
            &closed(
                &[
                    (-0.12 * l, 0.0),
                    (0.12 * l, w),
                    (0.45 * l, 0.75 * w),
                    (l, 0.0),
                    (0.45 * l, -0.75 * w),
                    (0.12 * l, -w),
                ],
                3,
            ),
            col,
        )
        .flat();
    }
    fx.tool(t);
}

/// Wax, warm and in the shade.
const WAX: Col = hex(0xfff8e8);
const WAX_LO: Col = hex(0xe2cfa8);
/// How far over the ball's middle the foot of the candle's flame is, balls.
const WICK: f64 = 2.35;

/// A fat candle on a ball's head at `c`, `h` over the page, leaning by `tilt`, its flame `lit` high (0 to 1); its wax has
/// run down over the glass as far as `runs`.
fn candle(fx: &mut Fx, c: P, h: f64, tilt: f64, lit: f64, runs: f64, t: f64) {
    let place = Place::facing(up(c, h), tilt);
    let mut w = Tool::new(place);
    w.bar(-0.42, 0.5, 0.42, 2.02, WAX);
    w.bar(0.18, 0.5, 0.42, 1.95, WAX_LO).flat();
    w.oval((0.0, 2.02), 0.42, 0.15, WAX_LO);
    w.rod((0.0, 2.0), (0.04, WICK - 0.08), 0.06, INK);
    // the wax over its brow, and down
    let d = |y: f64| y - 0.75 * runs;
    w.slab(
        &closed(
            &[
                (-0.96, 0.2),
                (-0.86, 0.6),
                (-0.4, 0.98),
                (0.4, 0.98),
                (0.86, 0.6),
                (0.98, 0.2),
                (0.84, d(0.3)),
                (0.66, 0.42),
                (0.44, 0.44),
                (0.26, d(0.42)),
                (0.08, 0.46),
                (-0.16, 0.48),
                (-0.36, d(0.5) - 0.2 * runs),
                (-0.54, 0.4),
                (-0.76, d(0.34) + 0.1 * runs),
            ],
            2,
        ),
        WAX,
    );
    w.rod((-0.42, 1.8), (-0.42, 1.3), 0.1, WAX)
        .rod((0.3, 1.9), (0.3, 1.55), 0.09, WAX);
    fx.tool(w);
    if lit > 0.0 {
        let foot = place.point((0.02, WICK - 0.12));
        flame(
            fx,
            up(foot, h + 0.1),
            -PI / 2.0 + 0.14 * sin(t * 13.0),
            lit * (1.55 + 0.16 * sin(t * 31.0)),
        );
        fx.pool(c, 4.6, FIRE, 0.75 * lit);
        fx.lit(up(foot, 3.4), FIRE, 1.1 * lit, 5.0);
        fx.glow(up((foot.0, foot.1 - 0.5), h), 1.6, FIRE, 0.5 * lit);
    }
}

const FIRE: Col = hex(0xff9a2c);
/// A paper lantern's light, its paper's ribs and its lacquer.
const MINT: Col = hex(0x6ff2d4);
const RIBS: Col = hex(0x1f9c94);
const LACQUER: Col = hex(0xd83a4c);

/// A paper lantern round the ball at `c`: ribs, two caps, a tassel; `h` over the page, `lit` or not.
fn lantern(fx: &mut Fx, c: P, h: f64, tilt: f64, lit: f64, t: f64) {
    let mut l = Tool::new(Place::facing(up(c, h), tilt));
    l.oval((0.0, 0.0), 1.12, 1.02, mix(hex(0xd6f6ee), WHITE, 0.6 * lit))
        .glass(0.36);
    for side in [-1.0, 1.0] {
        for r in [0.42, 0.82, 1.1] {
            let line: Vec<P> = (0..=8)
                .map(|i| -0.94 + 1.88 * f64::from(i) / 8.0)
                .map(|y| (side * r * (1.0 - y * y).max(0.0).sqrt(), y))
                .collect();
            l.taper(&line, 0.045, 0.045, RIBS).flat();
        }
    }
    let swing = 0.14 * sin(t * 4.0);
    for x in [-0.14, 0.0, 0.14] {
        l.taper(&[(x, -1.1), (1.3 * x + swing, -1.85)], 0.09, 0.06, GOLD);
    }
    l.bar(-0.5, -1.2, 0.5, -0.9, LACQUER).bar(-0.5, 0.9, 0.5, 1.2, LACQUER);
    l.bar(-0.52, -1.0, 0.52, -0.9, GOLD)
        .flat()
        .bar(-0.52, 0.9, 0.52, 1.0, GOLD)
        .flat();
    l.rod((0.0, 1.2), (0.0, 1.5), 0.05, GOLD).dot((0.0, 1.56), 0.13, GOLD);
    fx.tool(l);
}

/// One of the others: a small moth with its head at `at` toward `way`, `k` its size, its fur `col`, its wings open by
/// `open` (0 to 1); it looks `look` far to the side (-1 to 1).
#[allow(clippy::too_many_arguments)] // a moth's own numbers
fn other(fx: &mut Fx, at: P, h: f64, way: f64, k: f64, col: Col, open: f64, look: f64) {
    let mut m = Tool::new(Place::facing(up(at, h), way + PI / 2.0).scaled(k, k));
    let f = lerp(0.35, 1.0, open);
    for side in [-1.0, 1.0] {
        m.slab(
            &closed(
                &[
                    (0.12 * side, -0.9),
                    (0.9 * f * side, -1.0),
                    (1.15 * f * side, -1.75),
                    (0.6 * f * side, -2.1),
                    (0.15 * side, -1.6),
                ],
                2,
            ),
            mix(col, COMB, 0.35),
        );
        m.slab(
            &closed(
                &[
                    (0.15 * side, -0.35),
                    (1.0 * f * side, 0.1),
                    (1.75 * f * side, -0.25),
                    (1.4 * f * side, -1.0),
                    (0.3 * side, -1.05),
                ],
                2,
            ),
            mix(col, COMB, 0.14),
        );
        m.oval((1.12 * f * side, -0.42), 0.24 * f, 0.24, WINE).flat();
    }
    m.oval((0.0, -0.95), 0.36, 0.8, col);
    m.oval((0.0, -0.42), 0.52, 0.34, mix(col, WHITE, 0.6)).flat();
    for side in [-1.0, 1.0] {
        m.taper(&[(0.16 * side, 0.3), (0.5 * side, 0.72)], 0.09, 0.05, COMB);
    }
    m.oval((0.0, 0.05), 0.56, 0.46, col);
    for side in [-1.0, 1.0] {
        m.oval((0.24 * side + 0.05 * look, 0.08), 0.2, 0.24, WHITE).flat();
        m.oval((0.24 * side + 0.14 * look, 0.1), 0.11, 0.15, INK).flat();
    }
    fx.tool(m);
}

// ---- ordinary: Lamp

/// How many others come, and the beat the first one sits down on; when the light goes out on them, when they leave.
const OTHERS: usize = 9;
const FIRST: f64 = 0.25;
const DARK: f64 = 2.5;
const LEAVE: f64 = 3.0;

/// CLICK, and here it comes. First to a lampshade, then to a candle, then to a lantern that everybody else has seen too.
fn lamp(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let blow = s.blows.first();
    let c = s.aim.unwrap_or(s.to);
    let ball = s.foes.iter().find(|f| dist(f.at, c) < 0.8).map(|f| f.ball);
    let how = s.nth % 3;
    let popped = blow.is_some_and(|b| b.popped && b.landed());
    // the light: on with the click, off with the blow (or once everybody has come)
    let on = s.on(-3.5, -3.4);
    let lit = if how == 2 && !popped {
        on * (1.0 - s.on(DARK, DARK + 0.05))
    } else {
        on * (1.0 - seg(s.now, 0.0, 0.10))
    };
    let dark = if how == 2 { (2.2, 3.4) } else { (0.3, 1.6) };
    fx.dim(0.42 * s.on(-3.9, -3.0) * (1.0 - s.on(dark.0, dark.1)));
    // it drops on its head and goes on; the blow leaves it askew
    let down = ei(s.on(-4.0, -3.55));
    let jolt = if blow.is_some() { ring(s.now, 2.5, 0.9) } else { 0.0 };
    let from_above = HIGH * (1.0 - down);
    match how {
        0 => {
            let (at, tilt) = if popped {
                let u = seg(s.age, 0.0, 0.9);
                (off(brow(c), shot.way, 2.2 * eo(u), 0.5 * u), 0.16 + 5.0 * eo(u))
            } else {
                (brow(c), 0.16 + 0.35 * jolt + 0.22 * s.on(0.0, 0.3))
            };
            shade(fx, at, MID + 0.45 + from_above, tilt, lit.min(1.0), s.t);
            if !popped {
                shining(fx, c, lit, s.t, AMBER);
            }
        }
        1 => {
            let u = seg(s.age, 0.0, 0.7);
            let (at, tilt) = if popped {
                (off(c, shot.way, 1.4 * eo(u), 0.0), s.dir() * 1.5 * eo(u))
            } else {
                (c, 0.3 * jolt + 0.2 * s.dir() * s.on(0.0, 0.3))
            };
            let runs = 0.35 * s.on(-3.0, -0.2) + 0.65 * eo(s.on(0.0, 1.0));
            candle(fx, at, MID + 0.45 + from_above, tilt, lit, runs, s.t);
            let (touch, way) = shot.at(1.0);
            if s.age >= 0.0 {
                // hot wax everywhere
                fx.crown(
                    up(off(touch, way, -0.2, 0.0), LOW),
                    3.0,
                    seg(s.now, 0.02, 0.8),
                    WAX,
                    s.seed + 21,
                );
                fx.splash(up(touch, MID + 0.6), None, s.age, 0.7, 10, 8.0, WAX, s.seed + 22);
            }
            let wick = polar(at, -PI / 2.0 + tilt, WICK);
            for i in 0..4u64 {
                let b = 0.3 + 0.35 * i as f64;
                let u = s.on(b, b + 1.1);
                if u > 0.0 && u < 1.0 {
                    let p = (wick.0 + 0.3 * sin(4.0 * u + i as f64), wick.1 - 1.7 * u);
                    fx.puff(up(p, MID + 1.0), 0.5, SMOKE, u, s.seed + 24 + i);
                }
            }
        }
        _ => {
            if !popped {
                shining(fx, c, lit, s.t, MINT);
            }
            let tilt = 0.12 * sin(s.t * 3.0) * (1.0 - s.on(-0.5, 0.0)) + 0.25 * jolt;
            let at = if popped {
                off(c, shot.way, 2.0 * eo(seg(s.age, 0.0, 0.9)), 0.0)
            } else {
                c
            };
            lantern(fx, at, MID + 0.3 + from_above, tilt, lit, s.t);
        }
    }
    if let Some(ball) = ball {
        fx.pose(
            ball,
            Pose {
                glow: 0.6 * lit.min(1.0),
                ..Pose::REST
            },
        );
    }
    let m = flight(s, how);
    m.shown(fx, s);
    if how == 1 && s.b > 0.05 {
        // now it has a light of its own
        let burns = pop(s.on(0.05, 0.3)) * (1.0 - s.on(2.2, 2.3));
        for (i, p) in m.feelers().into_iter().enumerate() {
            let way = -PI / 2.0 + 0.2 * sin(s.t * 17.0 + i as f64);
            flame(
                fx,
                up(p, MID + 1.4),
                way,
                burns * (1.15 + 0.12 * sin(s.t * 37.0 + 2.0 * i as f64)),
            );
            let u = s.on(2.2, 3.2);
            if u > 0.0 && u < 1.0 {
                fx.puff(
                    up((p.0, p.1 - 1.3 * u), MID + 1.4),
                    0.6,
                    SMOKE,
                    u,
                    s.seed + 30 + i as u64,
                );
            }
        }
        if burns > 0.0 {
            fx.lit(up(m.mouth(), 3.0), FIRE, 0.9 * burns, 3.0);
        }
    }
    if how == 2 {
        everybody(fx, s, c, shot.at(1.0).1);
    }
}

/// Nine others come from all round and sit down on the lantern at `c` too, till it wears them like a sunflower. Then the
/// light goes out; they look at each other; and off they go.
fn everybody(fx: &mut Fx, s: &Strike, c: P, way: f64) {
    const FURS: [Col; 5] = [
        hex(0xfff2dc),
        hex(0xf7c9d8),
        hex(0xffe08a),
        hex(0xd9c6f4),
        hex(0xf2b98a),
    ];
    // (the two places beside our moth first, the one over against it last)
    const PLACES: [usize; OTHERS] = [1, 9, 2, 8, 3, 7, 4, 6, 5];
    for (i, &place) in PLACES.iter().enumerate() {
        let n = i as f64;
        let sits = FIRST + 0.25 * n;
        let u = s.on(sits - 1.2, sits);
        let goes = ei(s.on(LEAVE + 0.04 * n, LEAVE + 0.85));
        if u <= 0.0 || goes >= 1.0 {
            continue;
        }
        let an = way + PI + TAU * place as f64 / (OTHERS as f64 + 1.0);
        let air = if u < 1.0 || goes > 0.0 { 1.0 } else { 0.0 };
        // (it turns round to go: then its behind is where its head was)
        let round = if goes > 0.0 { 1.5 } else { 0.0 };
        let far = 1.42 + 7.0 * (1.0 - eo(u)) + round + 9.0 * goes;
        let p = polar(c, an + 0.25 * air * sin(5.0 * u + n) * (1.0 - u), far);
        let p = (p.0, p.1 + 0.18 * air * sin(s.t * 24.0 + n));
        let since = s.since(sits);
        let open = if air > 0.0 {
            0.5 + 0.5 * sin(s.t * 40.0 + 2.0 * n)
        } else {
            0.72 + 0.2 * ring(since, 3.0, 0.4)
        };
        let look = if s.b < DARK + 0.12 {
            0.0
        } else if s.b < DARK + 0.32 {
            -1.0
        } else {
            1.0
        };
        let turned = if goes > 0.0 { an } else { an + PI };
        let k = 0.74 * pop(seg(u, 0.0, 0.2));
        other(fx, p, MID + 0.5, turned, k, FURS[i % 5], open, look);
    }
}

/// Where the moth is on its way to the lamp and back, and how it feels about it.
fn flight(s: &Strike, how: usize) -> Moth {
    let Some(shot) = s.shots.first() else { return MOTH };
    let (touch, way) = shot.at(1.0);
    // its brow stops at the glass
    let reach = NECK + BROW - 0.28;
    let end = (1.0 - reach / shot.len.max(reach + 0.5)).max(0.0);
    let stop = polar(touch, way + PI, reach);
    let to_lamp = angle(s.me, touch);
    let fly = |u: f64| -> (P, f64) {
        let (p, w) = shot.at(end * u);
        (along(p, stop, seg(u, 0.8, 1.0)), w)
    };
    let b = s.b;
    let out = pop(s.on(-4.0, -3.55));
    let sees = s.on(-3.5, -3.3);
    let wobble = 0.12 * sin(s.t * 23.0);
    let up = -PI / 2.0;
    if b < -2.0 {
        // CLICK: it stares; then its behind goes left, right, left
        let wig = s.on(-3.0, -2.0);
        let swing = if wig > 0.0 { sin(wig * TAU * 1.5) } else { 0.0 };
        let back = 0.5 * eo(wig);
        let way = turn(up, to_lamp, eio(sees) * 0.85 + 0.15 * wig);
        return Moth {
            at: off(s.me, to_lamp, -back, 0.16 * swing),
            way: way + 0.22 * swing,
            out,
            open: [lerp(1.0, 0.42, eo(wig)); 2],
            feel: lerp(sees, 0.9, wig),
            shine: sees,
            lag: (0.45 * swing, -0.1),
            ..MOTH
        };
    }
    if b < 0.0 {
        let u = s.on(-2.0, 0.0);
        let u = 0.30 * u + 0.70 * u * u * u;
        let (at, w) = fly(u);
        let near = s.on(-0.25, 0.0);
        return Moth {
            at: (at.0, at.1 + wobble * (1.0 - near)),
            way: turn(to_lamp, turn(w, way, u), seg(u, 0.0, 0.3)),
            open: if near > 0.5 { [0.9; 2] } else { flap(s.t, 0.0) },
            fwd: 0.9 * near,
            feel: lerp(1.0, -1.0, s.on(-0.6, -0.1)),
            shine: 1.0,
            press: 0.9 * near,
            lag: (0.0, -0.4),
            ..MOTH
        };
    }
    let hit = 1.0 - seg(s.now, s.held, s.held + 0.12);
    let popped = s.blows.first().is_some_and(|b| b.popped);
    if how == 2 && !popped && b < LEAVE {
        // it has got there, it hugs it, it is happy; and then it is dark
        let dark = b >= DARK;
        return Moth {
            at: off(stop, way, 0.05 * sin(s.t * 5.0), 0.0),
            way,
            open: [0.95; 2],
            fwd: 0.9,
            feel: if dark { 0.3 } else { -1.0 },
            press: lerp(0.35, 0.9, hit),
            shut: !dark,
            look: (if b < DARK + 0.25 { -1.0 } else { 1.0 }, 0.0),
            ..MOTH
        };
    }
    if how == 1 && b < 2.75 {
        // it burns at both feelers: a light! before its very nose! it flies after it, and it flies on before it
        let thrown = eo(s.on(0.12, 0.55));
        let sits = off(stop, way, -0.7 * thrown, 0.0);
        let chase = s.on(0.6, 2.2);
        let round = way + s.dir() * TAU * 2.0 * chase;
        let wide = 1.25 * (seg(chase, 0.0, 0.12) - seg(chase, 0.9, 1.0));
        let mid = off(sits, way, -0.1 * thrown, 0.0);
        let flies = chase > 0.0 && chase < 1.0;
        return Moth {
            at: polar(mid, round - s.dir() * PI / 2.0, wide),
            way: round,
            open: if flies { flap(s.t, 0.0) } else { [0.9; 2] },
            fwd: 0.9 * hit,
            feel: 1.0,
            look: (0.0, if b < 2.2 { 1.0 } else { 0.0 }),
            shine: if flies { 0.9 } else { 0.0 },
            press: hit,
            shut: s.now < 0.2,
            soot: if b >= 2.2 { 1.0 } else { 0.0 },
            lag: (0.0, if flies { -0.35 } else { 0.0 }),
            ..MOTH
        };
    }
    // BONK: flat on the glass, then thrown back, head over heels; it sits there; and goes home
    let thrown = if how == 0 || popped { eo(s.on(0.15, 0.9)) } else { 1.0 };
    let (sits, roll) = match how {
        1 => (off(stop, way, -0.8, 0.0), 0.0),
        2 if !popped => (stop, 0.0),
        _ => (off(stop, way, -1.5 * thrown, 0.3 * thrown), thrown),
    };
    let home = eio(match how {
        1 => s.on(2.75, 4.2),
        2 if !popped => s.on(LEAVE, 4.2),
        _ => s.on(2.3, 4.2),
    });
    let at = along(sits, s.me, home);
    let going = match how {
        1 => s.on(2.75, 2.95),
        2 if !popped => s.on(LEAVE, LEAVE + 0.2),
        _ => s.on(2.0, 2.4),
    };
    Moth {
        at: (at.0, at.1 + (1.0 - (2.0 * home - 1.0).abs()) * wobble * 1.5),
        way: turn(way + TAU * roll * (1.0 - going), angle(sits, s.me), eio(going)),
        open: if going > 0.0 {
            flap(s.t, 0.3)
        } else {
            [lerp(0.9, 1.1, thrown), lerp(0.9, 0.7, thrown)]
        },
        fwd: 0.9 * hit,
        feel: lerp(-1.0, -2.0, thrown),
        press: hit,
        shut: s.now < 0.25,
        daze: how == 0 && b < 2.0,
        soot: if how == 1 { 1.0 - s.on(3.7, 4.2) } else { 0.0 },
        lag: (0.0, -0.3 * home),
        roll: 360.0 * roll,
        ..MOTH
    }
}

// ---- LV2: LOOSE THREAD

/// The jumper's collar on the ball (balls over its middle), and how wide round the ball it is.
const COLLAR: f64 = 0.40;
const KNIT: f64 = 1.20;
/// How long the scarf is when all of a team's jumpers are in it.
const SCARF: f64 = 6.0;

/// How far from the ball's middle a round of radius `r` reaches at the height `y`.
fn half(r: f64, y: f64) -> f64 {
    (r * r - y * y).max(0.0).sqrt()
}

/// A red Christmas jumper on the ball at `c`, `h` over the page: `left` of its rows are still there (1 all, 0 none, they go
/// from the hem up), its sleeves `arms` up (radians), `sx` how wide it is seen as it spins.
fn jumper(fx: &mut Fx, c: P, h: f64, tilt: f64, left: f64, arms: f64, sx: f64) {
    if left <= 0.03 {
        return;
    }
    let mut j = Tool::new(Place::facing(up(c, h), tilt).scaled(sx, 1.0));
    let sleeve = seg(left, 0.28, 0.72);
    if sleeve > 0.05 {
        for side in [-1.0, 1.0] {
            let a = arms * if side > 0.0 { 1.0 } else { 0.8 };
            let to = |on: f64, over: f64| {
                (
                    side * (0.96 + on * cos(a) - over * sin(a)),
                    0.06 + on * sin(a) + over * cos(a),
                )
            };
            let long = 1.0 * sleeve;
            j.taper(&[to(0.0, 0.0), to(long, 0.0)], 0.37, 0.31, WOOL);
            j.taper(&[to(0.35 * long, -0.26), to(0.35 * long, 0.26)], 0.055, 0.055, CREAM)
                .flat();
            j.dot(to(long + 0.30, 0.0), 0.27, MITTEN);
            j.taper(&[to(long + 0.02, -0.24), to(long + 0.02, 0.24)], 0.12, 0.12, CREAM);
        }
    }
    let hem = lerp(COLLAR, -1.16, left);
    let edge = |side: f64| {
        (0..=8).map(move |i| {
            let y = lerp(COLLAR, hem, f64::from(i) / 8.0);
            (side * half(KNIT, y), y)
        })
    };
    let body: Vec<P> = edge(1.0).chain(edge(-1.0).rev()).collect();
    j.slab(&body, WOOL);
    for (y, tall) in [(0.02, 0.10), (-0.62, 0.10)] {
        if hem < y - 0.16 {
            // a zigzag of white wool all round
            let w = half(KNIT, y) - 0.10;
            let line: Vec<P> = (0..=10)
                .map(|i| {
                    (
                        lerp(-w, w, f64::from(i) / 10.0),
                        y + if i % 2 == 0 { tall } else { -tall },
                    )
                })
                .collect();
            j.taper(&line, 0.055, 0.055, CREAM).flat();
        }
    }
    if hem < -0.45 {
        for i in 0..6 {
            j.dot(((f64::from(i) - 2.5) * 0.36, -0.30), 0.075, CREAM).flat();
        }
    }
    // the hem, or the row that is going now
    let w = half(KNIT, hem) + 0.02;
    j.taper(
        &[(-w.max(0.3), hem + 0.05), (w.max(0.3), hem + 0.05)],
        0.11,
        0.11,
        mix(WOOL, WOOL_LO, 0.6),
    );
    // the roll of its collar, ribbed
    j.oval((0.0, COLLAR + 0.04), 1.04, 0.21, mix(WOOL, WHITE, 0.10));
    for i in 0..7 {
        let x = (f64::from(i) - 3.0) * 0.28;
        j.taper(&[(x, COLLAR - 0.08), (x, COLLAR + 0.16)], 0.035, 0.035, WOOL_LO)
            .flat();
    }
    fx.tool(j);
}

/// A pair of underpants on the ball at `c`: everybody has their own (`kind`). `flap` how far the legs stand out.
fn underpants(fx: &mut Fx, c: P, h: f64, tilt: f64, kind: usize, flap: f64) {
    let mut t = Tool::new(Place::facing(up(c, h), tilt));
    let (cloth, print) = [(WHITE, WOOL), (hex(0x8fd0f2), WHITE), (hex(0xfff0a8), hex(0x3f8f6a))][kind % 3];
    let out = 0.16 * flap;
    let body = [
        (-1.05, -0.34),
        (1.05, -0.34),
        (1.24 + out, -1.32),
        (0.20 + out, -1.46),
        (0.0, -1.00),
        (-0.20 - out, -1.46),
        (-1.24 - out, -1.32),
    ];
    t.slab(&body, cloth);
    match kind % 3 {
        0 => {
            for (x, y) in [
                (-0.78, -0.76),
                (-0.28, -0.72),
                (0.28, -0.72),
                (0.78, -0.76),
                (-0.92, -1.14),
                (-0.46, -1.16),
                (0.46, -1.16),
                (0.92, -1.14),
            ] {
                t.dot((x, y), 0.125, print).flat();
            }
        }
        1 => {
            for x in [-0.95, -0.62, -0.28, 0.28, 0.62, 0.95] {
                t.taper(&[(x, -0.5), (x * 1.12, -1.32)], 0.075, 0.075, print).flat();
            }
        }
        _ => {
            for x in [-0.72, 0.0, 0.72] {
                t.taper(
                    &[(x, -0.5), (x * 1.14, if x == 0.0 { -0.94 } else { -1.34 })],
                    0.055,
                    0.055,
                    print,
                )
                .flat();
            }
            for y in [-0.70, -1.08] {
                for side in [-1.0, 1.0] {
                    t.taper(&[(side * 0.16, y), (side * 1.14, y)], 0.055, 0.055, print)
                        .flat();
                }
            }
        }
    }
    t.bar(-1.09, -0.52, 1.09, -0.26, mix(cloth, INK, 0.18));
    t.dot((0.0, -0.68), 0.07, mix(cloth, INK, 0.55)).flat();
    fx.tool(t);
}

/// A thread of red wool.
fn yarn(fx: &mut Fx, h: f64, pts: &[P]) {
    if pts.len() > 1 {
        let line: Vec<(P, f64)> = pts.iter().map(|&p| (p, 0.085)).collect();
        fx.pipe(h, &line, WOOL, 0.0);
    }
}

/// The moth's scarf: once round its neck, and `long` balls of it streaming away along `way`.
fn scarf(fx: &mut Fx, m: &Moth, long: f64, way: f64, t: f64) {
    if long < 0.15 {
        return;
    }
    let ring: Vec<(P, f64)> = (0..=8)
        .map(|i| m.way + (f64::from(i) - 4.0) * 0.36)
        .map(|a| (polar(m.at, a, 1.34), 0.17))
        .collect();
    let from = polar(m.at, m.way + 1.40, 1.36);
    let n = (long / 0.36).ceil().max(2.0) as i32;
    let tail: Vec<P> = (0..=n)
        .map(|i| f64::from(i) / f64::from(n))
        .map(|u| off(from, way, long * u, 0.42 * u.sqrt() * sin(long * u * 1.5 - t * 11.0)))
        .collect();
    let of = |pts: &[P], r: f64| -> Vec<(P, f64)> { pts.iter().map(|&p| (p, r)).collect() };
    fx.pipe(MID + 0.28, &of(&tail, 0.24), WOOL, 0.0);
    // white stripes across it, and its fringe
    for i in (2..tail.len()).step_by(3) {
        let (a, b) = (tail[i - 1], tail[i]);
        fx.pipe(
            MID + 0.29,
            &of(&[along(a, b, 0.35), along(a, b, 0.65)], 0.23),
            CREAM,
            0.0,
        );
    }
    if let [.., a, b] = tail[..] {
        let w = angle(a, b);
        for k in [-1.0, 0.0, 1.0] {
            let p = off(b, w, 0.0, 0.15 * k);
            fx.pipe(
                MID + 0.28,
                &[(p, 0.07), (off(p, w, 0.34, 0.05 * k), 0.05)],
                WOOL_LO,
                0.0,
            );
        }
    }
    fx.pipe(MID + 0.30, &ring, WOOL, 0.0);
    for i in [1, 3, 5, 7] {
        let (a, b) = (ring[i].0, ring[i + 1].0);
        fx.pipe(
            MID + 0.31,
            &[(along(a, b, 0.4), 0.165), (along(a, b, 0.55), 0.165)],
            CREAM,
            0.0,
        );
    }
}

/// How far a victim's jumper is undone, 0 to 1: the first one's goes in three pulls, those behind it all at once.
fn undone(s: &Strike, k: usize, b: &Blow) -> f64 {
    let before = (s.age - b.age) / s.beat;
    if b.landed() {
        1.0
    } else if k == 0 {
        0.30 * eo(s.on(-1.0, -0.72)) + 0.32 * eo(s.on(-0.5, -0.24)) + 0.38 * ei(s.on(-0.22, 0.0))
    } else {
        let u = seg(s.b, before - 0.5, before);
        0.2 * u + 0.8 * u * u
    }
}

/// One loose thread, and a whole team stands there in its underpants.
fn loose_thread(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let d = s.dir();
    let hits: Vec<&Blow> = (s.blows.iter())
        .filter(|b| matches!(b.kind, HitKind::Own | HitKind::Jump))
        .collect();
    let mut all: Vec<(usize, P, Option<&Blow>)> = hits.iter().map(|&b| (b.ball, b.at, Some(b))).collect();
    for f in &s.foes {
        if all.iter().all(|a| a.0 != f.ball) {
            all.push((f.ball, f.at, None));
        }
    }
    let gone: Vec<f64> = hits.iter().enumerate().map(|(k, b)| undone(s, k, b)).collect();
    let last = hits.last().map_or(0.0, |b| (s.age - b.age) / s.beat);
    let cosy = 0.07 * sin(s.b * PI);
    for (i, &(ball, c, blow)) in all.iter().enumerate() {
        let on = -4.0 + 0.5 * i.min(2) as f64;
        let down = ei(seg(s.b, on, on + 0.42));
        let off_ = gone
            .get(i)
            .copied()
            .unwrap_or(0.0)
            .min(if blow.is_some() { 1.0 } else { 0.0 });
        let since = blow.map_or(-1.0, |b| b.now);
        let popped = blow.is_some_and(|b| b.popped && b.landed());
        let puff = fade(s.since(on + 0.42), 0.3);
        // it spins as it is undone, and spins out
        let spun = 360.0 * off_
            + if since > 0.0 {
                720.0 * eo(seg(since, 0.0, 0.9))
            } else {
                0.0
            };
        // then it looks down at itself, and is ashamed
        let shame = if since > 0.0 {
            seg(s.b, last + 0.7, last + 0.95) * (1.0 - seg(s.b, 3.9, 4.3))
        } else {
            0.0
        };
        let hop = if since > 0.0 {
            bump(seg(s.b, last + 0.7, last + 1.05))
        } else {
            0.0
        };
        if !popped {
            fx.pose(
                ball,
                Pose {
                    off: (0.05 * shame * sin(s.t * 60.0), -0.35 * hop),
                    roll: spun + 8.0 * cosy * (1.0 - off_),
                    squash: -0.14 * puff * down - 0.05 * shame,
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
        }
        let at = (c.0 + 0.05 * shame * sin(s.t * 60.0), c.1 - 0.35 * hop);
        if off_ > 0.02 {
            // what comes to light under it; of one that is gone they float down alone
            let sail = if popped { eo(seg(since, 0.0, 1.1)) } else { 0.0 };
            let p = (at.0 + 0.7 * sail * sin(since.max(0.0) * 7.0), at.1 + 0.2 * sail);
            let flap = bump(seg(since, 0.0, 0.5)) + 0.8 * hop;
            underpants(
                fx,
                p,
                MID + 0.10,
                0.10 * sin(spun.to_radians()) * (1.0 - shame),
                i,
                flap,
            );
        }
        if s.b >= on {
            let quick = seg(off_, 0.02, 0.2);
            let spin = spun.to_radians();
            let arms = lerp(
                -0.45 + 0.5 * puff + 0.22 * sin(s.b * PI + i as f64),
                0.55 * sin(spin * 2.0 + 0.6),
                quick,
            );
            let sx = 1.0 - 0.22 * quick * (0.5 + 0.5 * cos(spin * 2.0));
            jumper(
                fx,
                at,
                MID + 0.16 + HIGH * (1.0 - down),
                cosy * (1.0 - quick),
                1.0 - off_,
                arms,
                sx,
            );
        }
        if (0.0..0.5).contains(&s.since(on + 0.42)) {
            fx.dust(c, 1.9, seg(s.since(on + 0.42), 0.0, 0.5), s.seed + i as u64);
        }
        if shame > 0.0 && !popped {
            // drops of shame
            for (k, a) in [(-2.5, 0.0), (-0.64, 0.35)] {
                let u = (s.now * 1.6 + a).fract();
                let p = polar(at, k, 1.25 + 0.55 * eo(u));
                let mut t = Tool::new(Place::facing(up(p, MID + 0.3), k + PI / 2.0));
                t.taper(&[(0.0, 0.10), (0.0, -0.16)], 0.05, 0.14, hex(0x7fd4f5));
                t.shrink(1.0 - 0.5 * u);
                fx.tool(t);
            }
        }
    }

    // the moth: over to the first, the thread between its lips, and pull
    let Some(&(_, c0, _)) = all.first() else { return };
    let hem = (c0.0 - 0.75 * d, c0.1 + 0.92);
    let grip = polar(hem, angle(hem, (c0.0 - 3.0 * d, c0.1 + 2.0)), NECK + BROW + 0.12);
    let look = angle(grip, hem);
    // (no further than the picture reaches)
    let pulls = 0.45 * eo(s.on(-1.0, -0.7))
        + 0.45 * eo(s.on(-0.5, -0.2))
        + 0.6 * eo(s.on(-0.1, 0.4))
        + 0.3 * eio(s.on(0.4, last + 0.5));
    let there = off(grip, look, -pulls, 0.0);
    let flown = eio(s.on(-2.7, -1.5));
    let home = eio(s.on(2.9, 4.25));
    let bob = 0.13 * sin(s.t * 21.0);
    let at = if home > 0.0 {
        along(there, s.me, home)
    } else {
        along(s.me, there, flown)
    };
    let smells = s.on(-3.6, -3.2);
    let pleased = s.on(last + 0.7, last + 1.0);
    let to_c = angle(s.me, c0);
    let way = if home > 0.0 || s.b > 2.6 {
        turn(look, angle(there, s.me), eio(s.on(2.6, 3.0)))
    } else {
        turn(turn(-PI / 2.0, to_c, eio(smells)), look, seg(flown, 0.5, 1.0))
    };
    let strain = s.on(-1.0, -0.8) * (1.0 - s.on(0.0, 0.2));
    let m = Moth {
        at: (at.0, at.1 + bob * flown.max(home) * (1.0 - strain)),
        way,
        out: pop(s.on(-4.0, -3.5)),
        open: if flown > 0.0 {
            flap(s.t, 0.35 * pleased * (1.0 - home))
        } else {
            [lerp(1.0, 0.7, smells); 2]
        },
        feel: lerp(smells, -1.0, strain) * (1.0 - pleased) + pleased * 0.8,
        shut: strain > 0.5 || (pleased > 0.5 && home < 0.05),
        lag: (0.25 * sin(s.t * 9.0), 0.25 * strain),
        ..MOTH
    };
    let taken: f64 = gone.iter().sum::<f64>() / hits.len().max(1) as f64;
    // the thread: a loose end at the hem that nobody should ever pull; then from its mouth to the row that goes now
    let mouth = m.mouth();
    let row = |i: usize| -> P {
        let (_, c, _) = all[i];
        let g = gone.get(i).copied().unwrap_or(0.0);
        let y = lerp(1.10, -COLLAR, g);
        let x = half(1.1, y.min(1.05)).max(0.4);
        (c.0 + x * cos(PI + 0.5 * d + g * TAU * 3.0), c.1 + y)
    };
    if s.b >= -3.4 && s.b < -1.45 {
        let u = pop(s.on(-3.4, -3.1));
        let curl: Vec<P> = (0..=9)
            .map(|i| f64::from(i) / 9.0)
            .map(|v| {
                (
                    hem.0 - d * 0.85 * v * u,
                    hem.1 + 0.28 * u * sin(v * 6.0 + s.t * 3.0) + 0.25 * v,
                )
            })
            .collect();
        yarn(fx, MID + 0.12, &curl);
    } else if s.b >= -1.45 && !hits.is_empty() {
        match gone.iter().position(|&g| g < 1.0) {
            Some(i) => {
                let a = row(i);
                // taut as it pulls, humming
                let hum = 0.10 * sin(s.t * 80.0) * (1.0 - strain * 0.5);
                let mid = along(mouth, a, 0.5);
                yarn(fx, MID + 0.42, &curve(mouth, (mid.0, mid.1 + hum), a, 8));
                // and on, slack still, to those who are next
                for j in i..hits.len().saturating_sub(1) {
                    let (p, q) = (row(j), row(j + 1));
                    let mid = along(p, q, 0.5);
                    let sag = 1.0 - seg(gone[i], 0.4, 1.0) * if j == i { 1.0 } else { 0.0 };
                    let mid = (mid.0 - d * 1.5 * sag, mid.1);
                    if s.b > -3.0 + 0.3 * j as f64 {
                        yarn(fx, LOW + 0.4, &curve(p, mid, q, 9));
                    }
                }
            }
            None => {
                // its end whips home
                let u = seg(s.b, last, last + 0.45);
                if u < 1.0 {
                    let (_, c, _) = all[hits.len() - 1];
                    let e = along((c.0, c.1 - 0.4), mouth, ei(u));
                    let mid = along(e, mouth, 0.5);
                    yarn(fx, MID + 0.42, &curve(e, (mid.0, mid.1 - 1.6 * bump(u)), mouth, 8));
                }
            }
        }
    }
    m.shown(fx, s);
    let away = if home > 0.0 {
        m.way + PI
    } else {
        turn(look + PI, PI / 2.0 + 0.5 * d, 0.35)
    };
    scarf(
        fx,
        &m,
        SCARF * taken * (hits.len() as f64 / 3.0).clamp(0.6, 1.0),
        away,
        s.t,
    );
}

/// What is left of it on the page: a length of red wool, in loops.
fn wool_left(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.first() else { return };
    let a = seg(s.age, 0.6, 1.2);
    let c = (b.at.0 - 2.5 * s.dir(), b.at.1 + 2.1);
    let pts: Vec<P> = (0..=34)
        .map(|i| f64::from(i) / 34.0)
        .map(|u| {
            (
                c.0 + 3.4 * (u - 0.5) + 0.55 * sin(u * TAU * 3.0),
                c.1 + 0.5 * cos(u * TAU * 3.0) + 0.3 * sin(u * 5.0),
            )
        })
        .collect();
    fx.paper()
        .stroke(&pts, 0.24, 0.24, INK, 0.7 * a)
        .stroke(&pts, 0.13, 0.13, WOOL, a);
}

// ---- LV3: GLOW UP

/// The beats between which it flies round and round its enemy with the silk: when the camera is there too.
const ROUND: (f64, f64) = (-1.95, -0.62);
/// Where the zapper hangs, seen from the enemy it is there for, on the side the moth comes from.
const HANGS: P = (-1.15, -2.65);

/// An egg of silk round the ball at `c`: `done` how much of it is wound, 0 to 1; `crack` how far it has cracked.
fn cocoon(fx: &mut Fx, c: P, done: f64, crack: f64, tilt: f64) {
    let mut t = Tool::new(Place::facing(up(c, MID + 0.15), tilt));
    let whole = seg(done, 0.72, 1.0);
    if whole > 0.0 {
        t.oval((0.0, 0.08), 1.08 + 0.14 * whole, 1.12 + 0.36 * whole, SILK);
    }
    // the windings, from below up
    for i in 0..9 {
        let u = f64::from(i) / 9.0;
        if done * 1.25 < u {
            continue;
        }
        let y = lerp(-1.02, 1.12, u);
        let w = half(1.22 + 0.06 * whole, y * lerp(1.0, 0.80, whole)) * 0.98;
        let lean = if i % 2 == 0 { 0.12 } else { -0.12 };
        let col = if i % 2 == 0 { SILK } else { mix(SILK, SILK_LO, 0.35) };
        t.taper(&[(-w, y - lean), (0.0, y - 0.10), (w, y + lean)], 0.17, 0.17, col);
    }
    if crack > 0.0 {
        let line: Vec<P> = (0..=8)
            .map(|i| f64::from(i) / 8.0)
            .filter(|&u| u <= crack)
            .map(|u| {
                (
                    0.17 * if (u * 8.0) as i32 % 2 == 0 { 1.0 } else { -1.0 },
                    lerp(1.45, -1.05, u),
                )
            })
            .collect();
        if line.len() > 1 {
            t.taper(&line, 0.09, 0.05, INK).flat();
        }
    }
    fx.tool(t);
}

/// Half of the empty cocoon, on the side `side`: its outline round its own middle (balls, y up).
fn husk(side: f64) -> Vec<P> {
    let mut pts: Vec<P> = (0..=8)
        .map(|i| (f64::from(i) - 4.0) / 4.0 * PI / 2.0)
        .map(|a| (side * 1.2 * cos(a), 1.45 * sin(a)))
        .collect();
    // its torn edge
    pts.extend((1..8).map(|i| {
        (
            side * if i % 2 == 0 { 0.02 } else { 0.34 },
            1.45 - 2.9 * f64::from(i) / 8.0,
        )
    }));
    pts
}

/// Where the half on the side `side` lies in the end, from the enemy's middle, and how it is turned.
fn husk_lies(side: f64) -> (P, f64) {
    ((side * 3.1, 1.75 - 0.35 * side), side * 1.15)
}

/// The enemy's own wings behind its ball at `c`, `k` their size, and the feelers on it: `open` how far, `burnt` how black.
fn pink_wings(fx: &mut Fx, c: P, k: f64, open: f64, burnt: f64, lit: bool, t: f64) {
    if k < 0.05 {
        return;
    }
    const UPPER: [P; 8] = [
        (0.45, 0.10),
        (0.75, 1.10),
        (1.55, 1.85),
        (2.40, 1.75),
        (2.62, 1.05),
        (2.25, 0.35),
        (1.45, -0.02),
        (0.6, -0.1),
    ];
    const LOWER: [P; 7] = [
        (0.45, 0.0),
        (1.35, -0.08),
        (2.02, -0.55),
        (1.95, -1.25),
        (1.35, -1.62),
        (0.78, -1.15),
        (0.45, -0.5),
    ];
    let (hi, lo) = if lit {
        (SOOT, SOOT)
    } else {
        (mix(PINK, SOOT, burnt), mix(PINK_LO, SOOT, burnt))
    };
    let line = if lit { WHITE } else { mix(WHITE, SOOT, 0.8 * burnt) };
    let mut w = Tool::new(Place::facing(up(c, MID - 0.05), 0.0).scaled(k, k));
    for side in [-1.0, 1.0] {
        let f = open.clamp(0.1, 1.1);
        let rag = |i: usize| 1.0 - burnt * 0.35 * f64::from(i as i32 % 2);
        let to = |pts: &[P]| -> Vec<P> {
            let pts: Vec<P> = pts
                .iter()
                .enumerate()
                .map(|(i, &(x, y))| (x * rag(i), y * rag(i)))
                .collect();
            closed(&pts, 3)
                .iter()
                .map(|&(x, y)| (side * x * f, y + (1.0 - f) * 0.5 * x))
                .collect()
        };
        w.slab(&to(&LOWER), lo).slab(&to(&UPPER), hi);
        let at = |x: f64, y: f64| (side * x * f, y + (1.0 - f) * 0.5 * x);
        for (p, q) in [
            ((0.6, 0.25), (2.1, 1.35)),
            ((0.6, 0.1), (2.05, 0.65)),
            ((0.6, -0.2), (1.6, -1.05)),
        ] {
            w.taper(
                &[at(p.0, p.1), at(q.0, q.1)],
                if lit { 0.08 } else { 0.045 },
                0.04,
                mix(hi, line, if lit { 1.0 } else { 0.35 }),
            )
            .flat();
        }
        if burnt < 0.5 && !lit {
            for (x, y, r) in [(1.85, 1.30, 0.26), (1.45, -0.95, 0.20)] {
                w.oval(at(x, y), r * f, r, SPOT).flat();
                w.oval(at(x, y), 0.45 * r * f, 0.45 * r, WHITE).flat();
            }
        }
    }
    fx.tool(w);
    let mut f = Tool::new(Place::facing(up(c, MID + 0.12), 0.0).scaled(k, k));
    for side in [-1.0, 1.0] {
        let sway = 0.08 * sin(t * 8.0 + side);
        let tip = (side * 0.78 + sway, 1.95 - 0.45 * burnt);
        let line = if burnt > 0.5 {
            vec![(side * 0.28, 0.92), (side * 0.62, 1.22), (side * 0.40, 1.42), tip]
        } else {
            smooth(&[(side * 0.28, 0.92), (side * 0.38, 1.50), tip], 4)
        };
        f.taper(
            &line,
            0.075,
            0.05,
            if lit {
                WHITE
            } else {
                mix(PINK_LO, SOOT, 0.3 + 0.7 * burnt)
            },
        );
        f.dot(tip, 0.17, if lit { WHITE } else { mix(SPOT, SOOT, burnt) });
    }
    fx.tool(f);
}

/// The bug zapper, its middle at `z`, hanging on its chain; `lit` how brightly, 0 to 1.
fn zapper(fx: &mut Fx, z: P, tilt: f64, lit: f64, t: f64) {
    let mut b = Tool::new(Place::facing(up(z, MID + 0.75), tilt));
    b.rod((0.0, 1.4), (0.0, 16.0), 0.05, CAGE);
    for i in 0..34 {
        b.oval(
            (0.0, 1.62 + 0.42 * f64::from(i)),
            if i % 2 == 0 { 0.13 } else { 0.06 },
            0.17,
            mix(CAGE, WHITE, 0.35),
        );
    }
    let light = mix(hex(0x4a3f78), mix(ZAP, WHITE, 0.25), lit);
    b.bar(-0.78, -0.98, 0.78, 1.06, light).flat();
    for x in [-0.45, 0.0, 0.45] {
        b.rod((x, -0.86), (x, 0.96), 0.135, mix(light, WHITE, 0.30 + 0.55 * lit))
            .flat();
    }
    for i in 0..5 {
        let x = (f64::from(i) - 2.0) * 0.37;
        b.taper(&[(x, -1.0), (x, 1.08)], 0.05, 0.05, CAGE).flat();
    }
    for y in [-0.42, 0.28] {
        b.taper(&[(-0.80, y), (0.80, y)], 0.045, 0.045, CAGE).flat();
    }
    b.slab(&[(-1.02, 1.0), (1.02, 1.0), (0.46, 1.46), (-0.46, 1.46)], CAGE);
    b.bar(-0.96, -1.28, 0.96, -0.98, CAGE);
    b.oval((0.0, -1.30), 0.62, 0.13, mix(CAGE, INK, 0.3));
    fx.tool(b);
    if lit > 0.0 {
        let hum = 0.94 + 0.06 * sin(t * 40.0);
        fx.pool(z, 5.5, ZAP, 0.8 * lit * hum);
        fx.lit(up(z, 3.0), mix(ZAP, WHITE, 0.2), 1.15 * lit * hum, 6.0);
        fx.glow(up(z, 2.5), 1.6, ZAP, 0.5 * lit);
    }
}

/// A gleam: a star with four points, `u` through its life.
fn gleam(fx: &mut Fx, at: P, r: f64, u: f64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let k = bump(u) * r;
    let pts: Vec<P> = (0..8)
        .map(|i| (f64::from(i) * PI / 4.0, if i % 2 == 0 { k } else { 0.26 * k }))
        .map(|(a, r)| (r * cos(a), r * sin(a)))
        .collect();
    let mut g = Tool::new(Place::facing(up(at, MID + 0.9), 0.4 * u));
    g.slab(&pts, WHITE).hot();
    fx.tool(g);
}

/// A shock: crooked sparks from the cage at `z` all over the one that touches it at `p`.
fn sparks(fx: &mut Fx, z: P, p: P, r: f64, now: f64, k: f64) {
    let flick = (now * 15.0) as u64;
    for i in 0..5u64 {
        let a = TAU * (i as f64 + rnd(flick, i)) / 5.0;
        let q = polar(p, a, r * (1.25 + 0.5 * rnd(flick, 10 + i)));
        let from = if i % 2 == 0 {
            along(z, p, 0.45)
        } else {
            polar(p, a + 1.9, 0.9 * r)
        };
        fx.bolt(MID + 0.8, &[from, q], 0.20 * k, ZAP, 1.0, flick * 7 + i);
    }
    fx.lit(up(p, 2.6), mix(ZAP, WHITE, 0.45), 1.2 * k, 5.0);
}

/// It makes a beauty of the enemy, and then there are two who cannot look away.
fn glow_up(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let d = s.dir();
    let own: Vec<&Blow> = s.blows.iter().filter(|b| b.kind == HitKind::Own).collect();
    let first = own.first().copied();
    let second = own.get(1).copied();
    let c = first.map_or(s.aim.unwrap_or(s.to), |b| b.at);
    let ball = first
        .map(|b| b.ball)
        .or(s.foes.iter().find(|f| dist(f.at, c) < 0.8).map(|f| f.ball));
    let over = first.is_some_and(|b| b.last && b.popped);
    let bare = first.is_some_and(|b| b.popped && b.landed());
    // whom the zapper gets: the same ball, or, if that one is gone, the next
    let (zc, victim) = second.map_or((c, ball), |b| (b.at, Some(b.ball)));
    let bzzt = second.map_or(2.0, |b| (s.age - b.age) / s.beat);

    // ---- the silk, and what comes out of it
    let wound = s.on(-1.95, -0.62);
    let crack = s.on(-0.5, -0.1);
    if s.b < 0.0 {
        let shakes = 0.10 * sin(s.t * 45.0) * bump(s.on(-0.6, -0.25)) + 0.10 * sin(s.t * 60.0) * s.on(-0.2, 0.0);
        if wound > 0.0 {
            cocoon(fx, c, wound, crack, shakes);
        }
    } else {
        let u = seg(s.now, 0.0, 0.5);
        for side in [-1.0, 1.0] {
            let (lies, turned) = husk_lies(side);
            let p = (c.0 + lies.0 * eo(u), c.1 + lies.1 * u - 1.3 * bump(u));
            let mut t = Tool::new(Place::facing(up(p, 0.25 + 1.2 * bump(u)), turned * eo(u)));
            let pts = husk(side);
            t.slab(&pts, SILK);
            for y in [-0.75, -0.25, 0.25, 0.75] {
                t.taper(
                    &[(side * 0.36, y), (side * 1.12 * half(1.0, y * 0.72), y + 0.1)],
                    0.045,
                    0.045,
                    SILK_LO,
                )
                .flat();
            }
            fx.tool(t);
        }
    }

    // ---- the lamp for insects
    let comes = s.on(0.7, 1.25);
    let goes = ei(s.on(3.7, 4.3));
    let z0 = (zc.0 + HANGS.0 * d, zc.1 + HANGS.1);
    let z = (z0.0, z0.1 - 12.0 * (1.0 - eo(comes)) - 12.0 * goes);
    let struck = fade(s.since(bzzt), 0.5) + fade(s.since(3.25), 0.4);
    if s.b > 0.7 && !over {
        let swing = 0.09 * ring(s.since(1.15), 2.0, 1.2) + 0.12 * struck * sin(s.t * 40.0);
        zapper(
            fx,
            z,
            swing,
            s.on(1.0, 1.25) * (1.0 - 0.6 * struck * f64::from((s.t * 20.0) as i32 % 2)),
            s.t,
        );
        fx.dim(0.5 * s.on(0.5, 1.4) * (1.0 - s.on(2.9, 4.1)));
    }

    // ---- the enemy with wings
    let has = second.is_some() || !bare;
    if s.b >= 0.0 && has && !over && ball.is_some() {
        let (who, at0, born) = if bare {
            (victim, zc, seg(s.now, 0.3, 0.6))
        } else {
            (ball, c, seg(s.now, 0.0, 0.32))
        };
        let touch = (z0.0 + 0.35 * d - at0.0, z0.1 + 2.22 - at0.1);
        // it preens itself; it sees the light; it is there first; and it drops
        let sees = eio(s.on(1.1, 1.7));
        let darts = ei(s.on(1.62, bzzt));
        let drops = ei(s.on(bzzt + 0.42, bzzt + 0.75));
        let zapped = second.is_some_and(|b| b.landed()) || (second.is_none() && s.b >= bzzt);
        let u = if zapped {
            1.0 - drops
        } else {
            0.30 * sees + 0.70 * darts
        };
        let floats = if zapped { 0.0 } else { 0.16 * sin(s.b * PI) };
        let gone = second.is_some_and(|b| b.popped && b.landed());
        let held = zapped && s.b < bzzt + 0.42;
        let o = (touch.0 * u, touch.1 * u + floats);
        let p = (at0.0 + o.0, at0.1 + o.1);
        let burnt = if zapped && !held { 1.0 } else { 0.0 };
        if let Some(who) = who
            && !gone
        {
            let land = fade(s.since(bzzt + 0.75), 0.3) * f64::from(i32::from(zapped));
            fx.pose(
                who,
                Pose {
                    off: o,
                    white: if held { 0.85 } else { 0.0 },
                    glow: if held { 1.0 } else { 0.0 },
                    squash: -0.25 * land,
                    way: PI / 2.0,
                    roll: if zapped { 0.0 } else { 7.0 * sin(s.b * PI) },
                    ..Pose::REST
                },
            );
            let open = if held {
                1.0
            } else if burnt > 0.0 {
                0.62
            } else {
                lerp(0.80 + 0.22 * sin(s.b * TAU), 0.75 + 0.25 * sin(s.t * 38.0), sees)
            };
            pink_wings(fx, p, pop(born) * (1.0 - 0.42 * burnt), open, burnt, held, s.t);
        }
        if held {
            sparks(fx, z, p, 1.2, s.now, 1.0);
        }
        if burnt > 0.0 && !gone {
            for i in 0..3u64 {
                let u = (s.now * 0.9 + i as f64 / 3.0).fract();
                fx.puff(
                    up((p.0 + 0.5 * rnd2(s.seed, i) + 0.3 * u, p.1 - 0.9 - 1.5 * u), MID + 0.4),
                    0.42 + 0.3 * u,
                    SOOT,
                    0.25 + 0.7 * u,
                    s.seed + i,
                );
            }
            if s.since(bzzt + 0.75) >= 0.0 {
                fx.dust(at0, 1.8, seg(s.since(bzzt + 0.75), 0.0, 0.5), s.seed + 9);
            }
        }
        // see how it shines
        if !zapped {
            for (i, (x, y)) in [(1.9, -1.5), (-1.7, -1.7), (2.3, 0.9), (-2.1, 1.0), (0.2, -2.3)]
                .into_iter()
                .enumerate()
            {
                gleam(
                    fx,
                    (p.0 + x, p.1 + y),
                    0.62,
                    seg(s.now, 0.12 + 0.13 * i as f64, 0.55 + 0.13 * i as f64),
                );
            }
        }
    }

    // ---- the moth: round and round; then it cannot look away either
    let a0 = angle(c, s.me);
    let laps = s.on(ROUND.0, ROUND.1);
    let a = a0 + d * TAU * 2.0 * laps;
    let ring_at = polar(c, a, 2.55);
    let start = polar(c, a0, 2.55);
    // it looks on from below, clear of the new wings
    let watch = (zc.0 - 4.6 * d, zc.1 + 1.7);
    let dash = (z0.0 - d * (0.80 + NECK + BROW - 0.2), z0.1 + 0.25);
    let too = 3.25;
    let bob = (0.0, 0.14 * sin(s.t * 19.0));
    let kicked = s.on(too + 0.12, 4.3);
    let (at, way, roll) = if s.b < ROUND.0 {
        // it looks at the poor thing, has an idea, and gets out its silk
        let wig = s.on(-3.45, -2.8);
        let sways = 0.16 * sin(wig * TAU * 1.5) * f64::from(i32::from(wig < 1.0));
        (
            off(along(s.me, start, eio(s.on(-2.8, ROUND.0))), a0, 0.0, sways),
            turn(-PI / 2.0, a0 + PI, eio(s.on(-3.8, -3.4))) - 0.8 * sways,
            0.0,
        )
    } else if s.b < ROUND.1 {
        (ring_at, a + d * PI / 2.0, 0.0)
    } else if s.b < too {
        let back = eio(s.on(ROUND.1, -0.2));
        let goes = ei(s.on(2.95, too));
        let to_c = angle(watch, zc);
        // at the beauty; at the light; at what has become of it; at the light
        let w = turn(to_c, angle(watch, z0), eio(s.on(1.0, 1.4)));
        let w = turn(
            w,
            to_c,
            eio(s.on(bzzt + 0.35, bzzt + 0.55)) * (1.0 - eio(s.on(bzzt + 0.72, bzzt + 0.9))),
        );
        (
            along(along(start, watch, back), dash, goes),
            turn(a0 + d * PI / 2.0, w, back),
            0.0,
        )
    } else {
        // and is kicked home by it, head over heels
        let u = eo(kicked);
        (
            along(dash, s.me, u),
            turn(angle(watch, z0), -PI / 2.0, 0.0) + -(TAU * d * 2.0 * u),
            720.0 * u,
        )
    };
    let too_held = s.b >= too && s.b < too + 0.12;
    let lights = s.on(1.0, 1.3) * f64::from(i32::from(s.b < too));
    let gone_home = kicked >= 1.0;
    let m = Moth {
        at: if s.b < too { (at.0 + bob.0, at.1 + bob.1) } else { at },
        way: if gone_home { -PI / 2.0 } else { way },
        out: pop(s.on(-4.0, -3.5)),
        open: if too_held || gone_home {
            [1.0; 2]
        } else {
            flap(s.t, if (-0.3..2.95).contains(&s.b) { 0.6 } else { 0.0 })
        },
        feel: if s.b < 1.0 {
            0.3
        } else if (bzzt..bzzt + 0.8).contains(&s.b) {
            -0.6
        } else {
            1.0
        },
        shine: lights
            * if (bzzt + 0.3..bzzt + 0.75).contains(&s.b) {
                0.0
            } else {
                1.0
            },
        daze: s.b > too,
        press: if too_held { 0.8 } else { 0.0 },
        frizz: s.on(too, too + 0.05),
        roll,
        ..MOTH
    };
    // the silk: from its own mat to it, then from it to the cocoon
    let thread = if (-3.4..ROUND.0).contains(&s.b) {
        let from = (s.me.0 - 0.9 * d, s.me.1 + 1.5);
        let tail = polar(m.at, m.way + PI, 1.2);
        let slack = 1.0 - s.on(-2.8, -2.4);
        let line = curve(from, (along(from, tail, 0.5).0, from.1 + 0.9 * slack), tail, 12);
        let n = line.len() as f64 - 1.0;
        (line.iter().enumerate())
            .map(|(i, &p)| (i as f64 / n, p))
            .map(|(u, p)| {
                (
                    p.0 + 0.30 * slack * sin(u * TAU * 2.0),
                    p.1 + 0.30 * slack * (cos(u * TAU * 2.0) - 1.0),
                )
            })
            .collect()
    } else if (ROUND.0..ROUND.1).contains(&s.b) {
        curve(
            polar(c, a, 1.15),
            polar(c, a - d * 0.5, 2.3),
            polar(c, a - d * 0.12, 2.5),
            6,
        )
    } else {
        vec![]
    };
    if thread.len() > 1 {
        let line: Vec<(P, f64)> = thread.iter().map(|&p| (p, 0.06)).collect();
        fx.pipe(MID + 0.2, &line, SILK, 0.0);
    }
    m.shown(fx, s);
    if too_held || (s.b >= too && s.since(too) < 0.16) {
        sparks(fx, z, m.at, 1.3, s.now, 0.8);
    }
}

/// What is left of it on the page: the two halves of the husk, and a burnt spot where somebody dropped.
fn husks(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.iter().find(|b| b.kind == HitKind::Own) else {
        return;
    };
    let a = seg(s.b, 2.7, 3.2);
    if a <= 0.0 {
        return;
    }
    fx.scorch((b.at.0, b.at.1 + 0.4), 1.9, 0.7 * a, s.seed);
    for side in [-1.0, 1.0] {
        let (lies, turned) = husk_lies(side);
        let c = (b.at.0 + lies.0, b.at.1 + lies.1);
        let (cs, sn) = (cos(turned), sin(turned));
        let to = |k: f64| -> Vec<P> {
            (husk(side).iter())
                .map(|&(x, y)| ((x - side * 0.5) * k + side * 0.5, -y * k))
                .map(|(x, y)| (c.0 + x * cs - y * sn, c.1 + x * sn + y * cs))
                .collect()
        };
        fx.paper()
            .poly(&to(1.06), INK, 0.6 * a)
            .poly(&to(0.98), mix(SILK, SILK_LO, 0.35), a);
    }
}

// ---- LOW: BIG LAMP

/// How big the shadow is when it is as big as the page (1: the moth itself).
const VAST: f64 = 2.2;

/// The shadow of the moth on the page: its middle, how big it is, how open its wings, `k` how dark; `eyes` how its eyespots
/// burn, 0 to 1.
fn giant(fx: &mut Fx, c: P, size: f64, open: f64, k: f64, eyes: f64, t: f64) {
    if k <= 0.0 || size <= 0.0 {
        return;
    }
    let m = Moth {
        open: [open; 2],
        ..MOTH
    };
    let col = mix(WHITE, GLOOM, k);
    let page = |(x, y): P| (c.0 + x * size, c.1 - y * size);
    let mut pen = fx.stain();
    for side in [-1.0, 1.0] {
        for form in [&HIND[..], &FORE[..]] {
            let pts: Vec<P> = closed(form, 4).iter().map(|&p| page(m.wing_at(p, side))).collect();
            pen.poly(&pts, col, 1.0);
        }
    }
    // its body, its head with the tuft, its two combs
    pen.oval(page((0.0, 0.0)), 1.12 * size, 1.05 * size, 0.0, col, 1.0);
    pen.oval(page((0.0, 1.62)), 0.80 * size, 0.62 * size, 0.0, col, 1.0);
    for side in [-1.0, 1.0] {
        let comb = smooth(&[(side * 0.2, 1.9), (side * 0.5, 2.65), (side * 1.0, 3.05)], 5);
        for (i, &(x, y)) in comb.iter().enumerate().skip(2) {
            let l = 0.40 - 0.02 * i as f64;
            pen.line(
                page((x + side * 0.14, y - l)),
                page((x - side * 0.16, y + l)),
                0.075 * size,
                col,
                1.0,
            );
        }
        let line: Vec<P> = comb.iter().map(|&p| page(p)).collect();
        pen.stroke(&line, 0.20 * size, 0.10 * size, col, 1.0);
    }
    if eyes > 0.0 {
        // light comes through where its eyespots are
        for side in [-1.0, 1.0] {
            for (p, r) in [((44.0, -26.0), 0.46), ((35.0, 12.0), 0.22)] {
                let p = page(m.wing_at(p, side));
                let f = open.clamp(0.12, 1.0);
                let r = r * size * (0.55 + 0.45 * eyes);
                let burn = 0.96 + 0.04 * sin(t * 31.0 + side);
                fx.stain()
                    .oval(p, 1.22 * r * f, 1.22 * r, 0.0, mix(WINE, WHITE, 0.15), 1.0);
                let mut pen = fx.light();
                pen.oval(p, r * f, r, 0.0, hex(0xff8a1e), 0.95 * eyes);
                pen.oval(p, 0.86 * r * f * burn, 0.86 * r * burn, 0.0, hex(0xffcf4a), 0.95 * eyes);
                pen.oval(p, 0.60 * r * f, 0.60 * r, 0.0, hex(0xfff1b0), 0.8 * eyes);
                pen.oval(p, 0.36 * r * f, 0.40 * r, 0.0, INK, eyes);
                pen.disc((p.0 - 0.14 * r * f, p.1 - 0.16 * r), 0.09 * r, WHITE, eyes);
            }
        }
    }
}

/// How open the wings of the shadow are on the beat `b`, when they come down on every eighth up to the beat `last`.
fn beats_down(b: f64, last: f64, t: f64) -> f64 {
    if b < -0.8 {
        0.88 + 0.12 * sin(t * TAU * 5.0)
    } else if b < 0.0 {
        // up, and held; and down
        let lifted = lerp(1.0, 0.24, eio(seg(b, -0.8, -0.35)));
        lerp(lifted, 1.12, ei(seg(b, -0.15, 0.0)))
    } else if b < last {
        let u = (b * 2.0).fract();
        lerp(lerp(1.12, 0.36, eio(seg(u, 0.12, 0.58))), 1.12, ei(seg(u, 0.66, 1.0)))
    } else {
        1.08
    }
}

/// The lamp that lights the page, its rim's middle at `at`, turned by `tilt`; `k` its size.
fn lamp_itself(fx: &mut Fx, at: P, h: f64, tilt: f64, k: f64, lit: f64) {
    let mut l = Tool::new(Place::facing(up(at, h), tilt).scaled(k, k));
    // its cord, pulled out of the ceiling, with a bit of the ceiling on it
    let cord = smooth(&[(0.0, 1.6), (0.15, 2.3), (0.95, 2.75), (1.75, 2.35), (2.05, 1.55)], 5);
    l.taper(&cord, 0.075, 0.075, INK);
    l.slab(
        &[(1.75, 1.60), (2.35, 1.66), (2.50, 1.30), (2.20, 1.08), (1.82, 1.22)],
        hex(0xe9e2d4),
    );
    l.dot((0.0, -0.08), 0.52, mix(AMBER, WHITE, 0.65)).hot();
    l.slab(
        &[
            (-0.34, 1.36),
            (0.34, 1.36),
            (0.62, 1.02),
            (1.52, 0.10),
            (-1.52, 0.10),
            (-0.62, 1.02),
        ],
        ENAMEL,
    );
    l.slab(
        &[(-0.30, 1.02), (-0.10, 1.02), (-0.55, 0.16), (-1.05, 0.16)],
        mix(ENAMEL, WHITE, 0.45),
    )
    .flat();
    l.bar(-1.60, -0.06, 1.60, 0.16, CREAM);
    l.bar(-0.24, 1.30, 0.24, 1.66, hex(0xd9893b)).metal();
    fx.tool(l);
    if lit > 0.0 {
        let p = (at.0, at.1 + 0.3 * k);
        fx.pool(p, 6.0, AMBER, 0.9 * lit);
        fx.lit(up(p, 3.0), mix(AMBER, WHITE, 0.25), 1.35 * lit, 6.0);
        fx.glow(up(p, 2.2), 1.6 * k, AMBER, 0.55 * lit);
    }
}

/// It only wants the lamp; its shadow does the rest.
fn big_lamp(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let d = s.dir();
    let own: Vec<&Blow> = s.blows.iter().filter(|b| b.kind == HitKind::Own).collect();
    let last = own.last().map_or(0.0, |b| (s.age - b.age) / s.beat);
    let over = s.blows.iter().any(|b| b.last);
    let n = s.foes.len().max(1) as f64;
    let mid = (s.foes.iter()).fold((0.0, 0.0), |m, f| (m.0 + f.at.0 / n, m.1 + f.at.1 / n));
    let mid = if s.foes.is_empty() { s.to } else { mid };

    // ---- the shadow: the nearer it is to the lamp, the bigger; and it goes as the moth goes
    let nears = s.on(-2.9, -0.95);
    let leaves = eio(s.on(last + 0.55, last + 1.35));
    let size = lerp(0.8 + (VAST - 0.8) * ei(nears), 0.8, leaves);
    let spot = if over { s.me } else { room_near(s, mid) };
    let c = along(along(s.me, mid, eio(nears)), spot, leaves);
    let open = beats_down(s.b, last, s.t);
    let jolts: f64 = own.iter().map(|b| fade(b.now, 0.22)).fold(0.0, f64::max);
    let tremble = (0.10 * jolts * sin(s.t * 70.0), 0.10 * jolts * cos(s.t * 63.0));
    giant(
        fx,
        (c.0 + tremble.0, c.1 + tremble.1 + 0.5 * size * (1.0 - leaves)),
        size,
        open,
        s.on(-2.9, -2.3) * (1.0 - s.on(last + 1.0, last + 1.35)),
        s.on(-1.7, -1.0) * (1.0 - s.on(last + 0.5, last + 0.9)),
        s.t,
    );
    for (i, b) in own.iter().enumerate() {
        if b.age >= 0.0 && b.now < 0.9 {
            // the wind of it: the page shivers, dust and paper fly up all along the wings
            fx.ripple(b.at, 16.0 * b.now, 2.2, 2.0, 0.34 * (1.0 - b.now / 0.9));
            thud(fx, b.at, 3.2, b.age, s.seed + 7 * i as u64);
        }
    }
    // they see it come
    for f in &s.foes {
        let afraid = s.on(-2.0, -1.0) * (1.0 - s.on(-0.05, 0.0));
        if afraid > 0.0 {
            fx.pose(
                f.ball,
                Pose {
                    off: (0.07 * afraid * sin(s.t * 58.0 + f.at.1), 0.0),
                    size: 1.0 - 0.10 * afraid * s.on(-0.8, -0.3),
                    ..Pose::REST
                },
            );
        }
    }

    // ---- the moth: it sees the lamp, and flies at us
    if s.b < -0.85 {
        let sees = s.on(-3.8, -3.3);
        let flies = s.on(-3.1, -1.05);
        // past the lens and far out of the picture, never so fast that the picture flashes
        let u = ((s.b + 3.1) / 2.05).max(0.0);
        let (cx, cy) = (lerp(s.me.0, mid.0, 0.42), s.me.1.min(mid.1 + 3.0) - 19.0);
        let at = (lerp(s.me.0, cx, flies), s.me.1 + (cy - s.me.1) * u * (0.25 + 0.75 * u));
        Moth {
            at: (at.0, at.1 + 0.10 * sin(s.t * 20.0)),
            size: 1.0 + 1.7 * ei(flies),
            out: pop(s.on(-4.0, -3.5)),
            open: if flies > 0.0 {
                flap(s.t, 0.4)
            } else {
                [lerp(1.0, 0.75, sees); 2]
            },
            feel: sees,
            shine: sees,
            look: (0.0, 0.7 * sees),
            high: flies > 0.02,
            ..MOTH
        }
        .shown(fx, s);
        return;
    }
    // ---- it comes down with it, there where we look, and everybody else sits in the dark; and it takes it home
    let down = s.on(last + 0.6, last + 1.5);
    let home = eio(s.on(3.35, 4.3));
    let lights = eio(s.on(3.7, 4.4));
    if !over {
        fx.dim(0.72 * eio(s.on(last + 0.6, last + 1.6)) * (1.0 - lights));
    }
    if down <= 0.0 {
        fx.pose(
            s.who,
            Pose {
                size: 0.0,
                ..Pose::REST
            },
        );
        return;
    }
    // (it sails in, so that nothing flashes)
    let u = 0.5 - 0.5 * cos(PI * down);
    let landed = s.since(last + 1.5);
    let sits = f64::from(i32::from(landed >= 0.0));
    let lies = lerp(1.18, 1.0, home);
    let size = lerp(2.4, lies, u) + 0.35 * bump(home);
    // (it and its lamp together stand in the middle of the spot)
    let at = (spot.0 - d * 1.35 * lies, spot.1 - 14.0 * (1.0 - u));
    let at = if over { (s.me.0, at.1) } else { along(at, s.me, home) };
    let squash = 0.10 * ring(landed.max(0.0), 2.0, 0.5) * sits;
    let hugs = s.on(last + 1.5, last + 1.8);
    // it rubs its cheek on it
    let purr = sin(s.t * 26.0) * sits;
    let rub = 0.10 * sin(s.b * TAU) * hugs * (1.0 - home);
    let lamp_at = (at.0 + d * (2.55 - 0.15 * hugs) * size, at.1 + 0.75 * size);
    // (under it: its cheek lies on the shade, its wings go round it)
    lamp_itself(
        fx,
        lamp_at,
        MID + 0.72,
        0.10 * d - 0.16 * squash + 0.3 * rub,
        size * 1.12,
        down * down * (1.0 - lights),
    );
    Moth {
        at,
        way: angle((0.0, 0.0), (2.5 * d, -0.45)) + rub,
        size: size * (1.0 + 0.012 * purr),
        open: if down < 1.0 || home > 0.0 {
            flap(s.t, 0.2)
        } else {
            [0.80 + 0.10 * sin(s.t * 4.0); 2]
        },
        fwd: 0.55 + 0.55 * hugs * (1.0 - home),
        feel: 0.75,
        shut: down >= 1.0 && home < 0.4,
        shine: 1.0,
        press: 0.45 * hugs,
        high: !over && home < 1.0,
        ..MOTH
    }
    .shown(fx, s);
    if (0.0..0.6).contains(&landed) {
        fx.dust((lamp_at.0, lamp_at.1 + 0.3), 2.2, seg(landed, 0.0, 0.6), s.seed);
    }
}

/// Where there is room for the moth and its lamp near `mid`: the place that is furthest from every ball and not far away.
fn room_near(s: &Strike, mid: P) -> P {
    let mut best = (mid, f64::MIN);
    for i in -3..=3 {
        for j in -5..=5 {
            let p = (mid.0 + 0.9 * f64::from(i), mid.1 + 0.9 * f64::from(j));
            let clear = (s.foes.iter().chain(&s.mates))
                .map(|f| dist(((f.at.0 - p.0) * 0.7, f.at.1 - p.1), (0.0, 0.0)))
                .fold(3.4, f64::min);
            let good = clear - 0.22 * dist(p, mid);
            if good > best.1 {
                best = (p, good);
            }
        }
    }
    best.0
}

/// What it leaves on the page: its own print, in the dust of its wings.
fn dusted(fx: &mut Fx, s: &Strike) {
    let a = 0.5 * seg(s.age, 0.1, 0.6);
    if a <= 0.0 || s.foes.is_empty() {
        return;
    }
    let n = s.foes.len() as f64;
    let mid = (s.foes.iter()).fold((0.0, 0.0), |m, f| (m.0 + f.at.0 / n, m.1 + f.at.1 / n));
    let page = |(x, y): P| (mid.0 + x * VAST, mid.1 + (0.5 - y) * VAST);
    let mut pen = fx.stain();
    for side in [-1.0, 1.0] {
        for form in [&HIND[..], &FORE[..]] {
            let pts: Vec<P> = closed(form, 3).iter().map(|&p| page(MOTH.wing_at(p, side))).collect();
            pen.poly(&pts, mix(DUSTING, WHITE, 0.3), a);
        }
    }
}
