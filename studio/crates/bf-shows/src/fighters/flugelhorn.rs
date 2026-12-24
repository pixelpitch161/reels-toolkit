//! FLUGELHORN's show ([`Show`]): its four attacks as Bar Fight's page draws them. It is the moth of its Boxing: the glass
//! ball is the body of a fluffy sage-green luna moth, seen from above. It has nothing against anybody. It only wants the
//! lamp, and its enemy is wearing it.
//!
//! - Ordinary, Lamp (wave, small area): CLICK, there is a lampshade on the enemy's head and its glass lights up. The moth
//!   cannot help it: three wiggles, and BONK, face flat on the glass. The light is out. (One time in three it has a loose
//!   contact and goes out while the moth is on its way; one time in three the moth hugs it until it goes POP.)

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    smooth, turn,
};
use bf_picture::page::strike::{
    Act, Col, Fx, HIGH, Hit, INK, MID, Place, Pose, Show, Strike, Tool, WHITE, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(lamp).hit(Hit { dust: 0.5, ..Hit::FULL }),
    ..Show::STUB
};

/// Its wings, their wine-red edge and an eyespot; its fur and that in the shade; its feelers.
const SAGE: Col = hex(0xa8d092);
const SAGE_LO: Col = hex(0x7da876);
const WINE: Col = hex(0x8c2a54);
const SPOT: Col = hex(0xffd054);
const FUR: Col = hex(0xfdf4da);
const FUR_LO: Col = hex(0xdcc69c);
const COMB: Col = hex(0xa8683a);
/// The lampshade, dark and lit; its fringe; the light of a lamp.
const SHADE: Col = hex(0xa82c54);
const SHADE_LIT: Col = hex(0xff7a4e);
const GOLD: Col = hex(0xf6c445);
const AMBER: Col = hex(0xffb638);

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
    /// Which way its tails stream, on its own page (balls).
    lag: P,
    /// How far its ball is rolled, degrees.
    roll: f64,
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
    lag: (0.0, 0.0),
    roll: 0.0,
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
    fn draw(&self, fx: &mut Fx, t: f64) {
        if self.out < 0.05 {
            return;
        }
        let k = self.size;
        let own = |h: f64| Place::facing(up(self.at, h), self.way + PI / 2.0).scaled(k, k);
        // the wings, under the ball
        let mut w = Tool::new(own(MID - 0.06));
        for side in [-1.0, 1.0] {
            let to = |pts: &[P]| -> Vec<P> { pts.iter().map(|&p| self.wing_at(p, side)).collect() };
            w.slab(&to(&closed(&HIND, 3)), SAGE_LO);
            let rib = smooth(&[(20.0, 8.0), (32.0, 24.0), (31.0, 42.0), (38.0, 58.0)], 3);
            w.taper(&to(&rib), 0.06, 0.05, mix(SAGE, WHITE, 0.45)).flat();
            w.slab(&to(&closed(&FORE, 3)), SAGE);
            for q in [(54.0, -20.0), (46.0, -8.0)] {
                w.taper(&to(&[(14.0, -10.0), q]), 0.05, 0.04, SAGE_LO).flat();
            }
            w.taper(&to(&smooth(&FORE[..4], 3)), 0.14, 0.09, WINE);
            for (c, r) in [((44.0, -26.0), 0.38), ((35.0, 12.0), 0.27)] {
                let f = self.open[usize::from(side > 0.0)].clamp(0.35, 1.0);
                let c = self.wing_at(c, side);
                let r = r * self.out;
                w.oval(c, r * f, r, WINE).flat();
                w.oval(c, 0.74 * r * f, 0.74 * r, SPOT).flat();
                w.oval(c, 0.40 * r * f, 0.40 * r, INK).flat();
                w.dot((c.0 - 0.18 * r, c.1 + 0.2 * r), 0.14 * r, WHITE).flat();
            }
        }
        fx.tool(w);
        self.head(fx, t);
    }

    /// Its collar, head and feelers, over the ball.
    fn head(&self, fx: &mut Fx, t: f64) {
        let k = self.size;
        let mut c = Tool::new(Place::facing(up(self.at, MID + 0.2), self.way + PI / 2.0).scaled(k, k));
        for (lift, r, col) in [(0.0, 0.30, FUR_LO), (0.05, 0.25, FUR)] {
            for i in 0..9 {
                let a = PI / 2.0 + (f64::from(i) - 4.0) * 0.31;
                let far = 1.17 * self.out + lift + self.frizz * 0.16 * f64::from(i % 2);
                c.oval((far * cos(a), far * sin(a)), r * self.out, r * self.out, col).flat();
            }
        }
        if self.frizz > 0.0 {
            for i in 0..11 {
                let a = PI / 2.0 + (f64::from(i) - 5.0) * 0.29;
                let r = 1.3 + 0.5 * self.frizz * (0.7 + 0.3 * f64::from(i % 2));
                let p = |r: f64, a: f64| (r * cos(a), r * sin(a));
                c.taper(&[p(1.2, a), p(r, a + 0.05)], 0.13, 0.02, FUR);
            }
        }
        fx.tool(c);
        // its face stays nearly upright, whichever way it flies
        let gone = turn(0.0, self.way + PI / 2.0, 1.0);
        let tilt = (0.35 * gone).clamp(-0.55, 0.55);
        let at = polar(self.at, self.way, k * self.out * (NECK - 0.28 * self.press));
        let mut h = Tool::new(Place::facing(up(at, MID + 0.35), tilt).scaled(k * self.out, k * self.out));
        // two combs for feelers, leaning with the way it looks
        let lean = lerp(0.0, gone - tilt, 0.55);
        let quiver = if self.feel > 0.5 { 0.05 * sin(t * TAU * 7.0) } else { 0.0 };
        for side in [-1.0, 1.0] {
            let feel = self.feel.clamp(-2.0, 1.0);
            // where its middle and its tip are: up, as usual, flat back, drooping
            let (mid, tip): (P, P) = match feel {
                f if f >= 0.0 => ((0.42, 0.95), (lerp(0.98, 0.62, f), lerp(1.12, 1.62, f))),
                f if f >= -1.0 => ((lerp(0.42, 0.62, -f), lerp(0.95, 0.62, -f)), (lerp(0.98, 1.30, -f), lerp(1.12, 0.45, -f))),
                f => ((0.62, lerp(0.62, 0.85, -f - 1.0)), (lerp(1.30, 1.12, -f - 1.0), lerp(0.45, 0.05, -f - 1.0))),
            };
            let (c, s) = (cos(-lean), sin(-lean));
            let to = |(x, y): P| (x * c - y * s, x * s + y * c);
            let line = smooth(&[(side * 0.2, 0.3), (side * mid.0, mid.1), (side * tip.0 + quiver, tip.1)], 4);
            for (i, &p) in line.iter().enumerate().skip(2) {
                let l = 0.34 - 0.022 * i as f64;
                h.taper(&[to(p), to((p.0 + side * 0.12, p.1 - l))], 0.045, 0.03, COMB).flat();
                h.taper(&[to(p), to((p.0 - side * 0.14, p.1 + l))], 0.045, 0.03, COMB).flat();
            }
            let line: Vec<P> = line.iter().map(|&p| to(p)).collect();
            h.taper(&line, 0.085, 0.05, mix(COMB, INK, 0.35));
        }
        let (wide, high) = (0.68 * (1.0 + 0.20 * self.press), 0.52 * (1.0 - 0.24 * self.press));
        h.oval((0.0, 0.0), wide, high, FUR);
        for i in 0..5 {
            // a tuft on its brow
            let x = (f64::from(i) - 2.0) * 0.13;
            let up = 0.46 + 0.16 * (1.0 - (x * 2.4).abs()) + 0.3 * self.frizz;
            h.taper(&[(x, 0.36), (1.3 * x, up)], 0.09, 0.03, FUR);
        }
        for side in [-1.0, 1.0] {
            let e = (side * 0.31 + 0.10 * self.look.0, -0.05 + 0.09 * self.look.1);
            if self.shut {
                h.taper(&[(e.0 - 0.17, e.1 - 0.05), (e.0, e.1 + 0.09), (e.0 + 0.17, e.1 - 0.05)], 0.055, 0.055, INK).flat();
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
                h.slab(&[(e.0 - 0.5 * r, e.1 + 0.02), (e.0 + 0.5 * r, e.1 + 0.02), (e.0 + r, e.1 - 0.07), (e.0 - r, e.1 - 0.07)], AMBER).hot();
                h.oval((e.0, e.1 - 0.12), 0.9 * r, 0.5 * r, mix(AMBER, WHITE, 0.5)).hot();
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
                size: self.size,
                roll: self.roll,
                ..Pose::REST
            },
        );
    }

    /// Both.
    fn shown(&self, fx: &mut Fx, s: &Strike) {
        self.ball(fx, s);
        self.draw(fx, s.t);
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
        s.taper(&[(x, 0.08), (0.54 * x, 0.92)], 0.05, 0.04, mix(col, INK, 0.35)).flat();
    }
    s.bar(-0.60, 0.92, 0.60, 1.06, GOLD).bar(-1.08, -0.10, 1.08, 0.08, GOLD);
    for i in 0..9 {
        let x = (f64::from(i) - 4.0) * 0.25;
        s.taper(&[(x, -0.08), (x, -0.24)], 0.075, 0.05, mix(GOLD, INK, 0.12 * f64::from(i % 2))).flat();
    }
    s.dot((0.0, 1.14), 0.11, GOLD).metal();
    fx.tool(s);
}

/// Where on a ball the rim of its lampshade sits.
fn brow(c: P) -> P {
    (c.0, c.1 - 0.66)
}

/// The light of a lamp in the glass at `c`: `k` how bright, 0 to 1.
fn shining(fx: &mut Fx, c: P, k: f64, t: f64) {
    if k <= 0.0 {
        return;
    }
    fx.pool(c, 4.6, AMBER, 0.75 * k);
    fx.lit(up(c, 2.8), AMBER, 1.1 * k, 5.0);
    fx.glow(up(c, 2.0), 1.7, AMBER, 0.45 * k);
    let mut g = Tool::new(Place::facing(up(c, MID + 0.08), 0.0));
    g.dot((0.0, 0.0), 0.90, AMBER).flat().glass(0.42 * k);
    fx.tool(g);
    // the ticks round a lamp that is on, in a picture book
    let r = 1.42 + 0.05 * sin(t * 9.0);
    for i in 0..9 {
        let a = -0.35 + f64::from(i) * (PI + 0.7) / 8.0;
        let (p, q) = (polar(c, a, r), polar(c, a, r + 0.42 * k));
        fx.band(MID + 0.1, vec![(p, 0.075), (q, 0.055)], mix(AMBER, WHITE, 0.6), 0.6, true, 1.0);
    }
}

// ---- ordinary: Lamp

/// CLICK, and here it comes.
fn lamp(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let blow = s.blows.first();
    let c = s.aim.unwrap_or(s.to);
    let ball = s.foes.iter().find(|f| dist(f.at, c) < 0.8).map(|f| f.ball);
    let how = (rnd(s.seed, 91) * 3.0) as usize;
    // the light: on with the click, off with the blow; a loose contact; the hug that squeezes it brighter
    let lit = match how {
        1 if (-1.25..-0.5).contains(&s.b) => 0.0,
        2 => s.on(-3.5, -3.4) * (0.75 + 0.55 * s.on(-1.0, 0.0)),
        _ => s.on(-3.5, -3.4),
    } * (1.0 - seg(s.now, 0.0, 0.10));
    fx.dim(0.42 * s.on(-3.9, -3.0) * (1.0 - s.on(0.3, 1.6)));
    // the shade drops on its head and clicks on; the blow leaves it askew
    let down = ei(s.on(-4.0, -3.55));
    let jolt = if blow.is_some() { ring(s.now, 2.5, 0.9) } else { 0.0 };
    let popped = blow.is_some_and(|b| b.popped && b.landed());
    let (at, tilt) = if popped {
        let u = seg(s.age, 0.0, 0.9);
        (off(brow(c), shot.way, 2.2 * eo(u), 0.5 * u), 0.16 + 5.0 * eo(u))
    } else {
        (brow(c), 0.16 + 0.35 * jolt + 0.22 * s.on(0.0, 0.3))
    };
    shade(fx, at, MID + 0.45 + HIGH * (1.0 - down), tilt, lit.min(1.0), s.t);
    if !popped {
        shining(fx, c, lit, s.t);
    }
    if let Some(ball) = ball {
        fx.pose(ball, Pose { glow: 0.6 * lit.min(1.0), ..Pose::REST });
    }
    let m = flight(s, how);
    m.shown(fx, s);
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
        let u = match how {
            1 if b < -1.25 => 0.5 * eio(s.on(-2.0, -1.25)),
            1 if b < -0.5 => 0.5,
            1 => 0.5 + 0.5 * ei(s.on(-0.5, 0.0)),
            2 => eio(s.on(-2.0, -1.0)),
            _ => {
                let u = s.on(-2.0, 0.0);
                0.30 * u + 0.70 * u * u * u
            }
        };
        let (at, w) = fly(u);
        let hangs = how == 1 && (-1.25..-0.5).contains(&b);
        let looks = if hangs { if b < -0.9 { -1.0 } else { 1.0 } } else { 0.0 };
        let near = if how == 2 { s.on(-1.1, -0.9) } else { s.on(-0.25, 0.0) };
        return Moth {
            at: (at.0, at.1 + wobble * (1.0 - near)),
            way: turn(to_lamp, turn(w, way, u), seg(u, 0.0, 0.3)),
            open: if near > 0.5 { [0.9; 2] } else { flap(s.t, 0.0) },
            fwd: 0.9 * near,
            feel: if hangs { 0.0 } else { lerp(1.0, -1.0, s.on(-0.6, -0.1)) },
            look: (looks, 0.0),
            shine: if hangs { 0.0 } else { 1.0 },
            press: 0.9 * near,
            lag: (0.0, -0.4),
            ..MOTH
        };
    }
    // BONK: flat on the glass, then thrown back, head over heels; it sits there; and goes home
    let hit = 1.0 - seg(s.now, s.held, s.held + 0.12);
    let thrown = eo(s.on(0.15, 0.9));
    let sits = off(stop, way, -1.5 * thrown, 0.3 * thrown);
    let home = eio(s.on(2.3, 4.2));
    let at = along(sits, s.me, home);
    let going = s.on(2.0, 2.4);
    Moth {
        at: (at.0, at.1 + (1.0 - (2.0 * home - 1.0).abs()) * wobble * 1.5),
        way: turn(way + TAU * thrown * (1.0 - going), angle(sits, s.me), eio(going)) ,
        open: if going > 0.0 { flap(s.t, 0.3) } else { [lerp(0.9, 1.1, thrown), lerp(0.9, 0.7, thrown)] },
        fwd: 0.9 * hit,
        feel: lerp(-1.0, -2.0, thrown),
        press: hit,
        shut: s.now < 0.25,
        daze: b < 2.0,
        lag: (0.0, -0.3 * home),
        roll: 360.0 * thrown,
        ..MOTH
    }
}
