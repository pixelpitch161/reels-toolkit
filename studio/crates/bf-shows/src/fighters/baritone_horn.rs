//! BARITONE HORN's show ([`Show`]): the toreador. A baritone, like the bullfighter in the opera; a horn, like the bull. It
//! wears gold epaulettes and a rose and does almost nothing: the enemy wears horns from the party shop, and it is the enemy
//! that does all the running. The one real bull is never hurt.
//!
//! - Ordinary, Ole! (straight, split): the cape is shaken before the enemy, it snorts, scrapes and charges; the cape is
//!   whisked away, and what stood behind it is another thing from turn to turn: a cowbell as big as a door, a jelly that it
//!   sticks in up to the horns and that spits it out again, or a bull of coloured paper, full of sweets, whose head it
//!   wears after that. What comes off flies on into its friends.
//! - LV2, POINT TAKEN (3 shots): ring the bull, the old game of every bar: a hoop on its left horn; it likes that, and
//!   leaps up to catch the second with the other horn; it hops for the third, and that is a truck's tyre.
//! - LV3, LOVE AT FIRST SIGHT (trap): a real bull trots in, sees the horns, and licks the enemy from chin to brow. It walks
//!   round it, turns its behind on it, wiggles, and next turn it sits down on it, until the ball springs back.
//! - LOW, THE ROSE (giant): the cape is whirled till it is as big as the page, falls over the enemy and is spun up into a
//!   bud with two horn tips; nothing; and on the one it is a rose as big as the page with the enemy in its heart. It
//!   shuts, and spits it out.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, bump, cos, dist, ei, eio, eo, fade, lerp, polar, pop, ring, rnd, rnd2, seg, sin, smooth,
};
use bf_picture::page::strike::{
    Act, Col, Fx, Hit, INK, LOW, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, Wear, Worn, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(ole).hit(Hit { star: 0.7, ..Hit::FULL }),
    lv2: Act::new(point_taken).marks(trodden).hit(Hit { star: 0.7, ..Hit::FULL }),
    lv3: Act::new(first_sight)
        .marks(sat_here)
        .hit(Hit { star: 0.4, ..Hit::FULL }),
    low: Act::new(the_rose).marks(petals_left).hit(Hit {
        star: 0.0,
        light: 0.4,
        ..Hit::FULL
    }),
    wears: Some(worn),
};

/// The cape, its folds and its shine; its border and lining; the stick it hangs on.
const WINE: Col = hex(0xb8174a);
const WINE_LO: Col = hex(0x6f0c36);
const WINE_HI: Col = hex(0xe2476c);
const GOLD: Col = hex(0xf6b930);
const GOLD_HI: Col = hex(0xffe08a);
const GOLD_LO: Col = hex(0xb8741c);
const WOOD: Col = hex(0xa5622e);
/// The party shop's horns: plastic, their tips, the ribbon, the ears.
const HORN: Col = hex(0xf7ecd2);
const TIP: Col = hex(0x4a2f3a);
const RIBBON: Col = hex(0xd5303c);
/// The real bull: its hide and that in the shade, its muzzle, its tongue.
const HIDE: Col = hex(0x4f4a68);
const HIDE_LO: Col = hex(0x35304c);
const HIDE_HI: Col = hex(0x7a7498);
const MUZZLE: Col = hex(0xf6c9bd);
const TONGUE: Col = hex(0xff7d9c);
const LEAF: Col = hex(0x3f9e46);
const LEAF_LO: Col = hex(0x1c5432);

// ---- who plays

/// The beat on which the ball at `at` pops in this turn, if it does.
fn pops(s: &Strike, at: P) -> Option<f64> {
    (s.blows.iter())
        .find(|b| b.popped && dist(b.at, at) < 0.3)
        .map(|b| 0.5 * b.slot as f64)
}

/// Whether the ball at `at` still stands.
fn stands(s: &Strike, at: P) -> bool {
    pops(s, at).is_none_or(|b| s.b <= b + 1e-6)
}

/// The ball that stands at `at`.
fn ball_at(s: &Strike, at: P) -> Option<usize> {
    (s.foes.iter().chain(&s.mates))
        .find(|f| dist(f.at, at) < 0.3)
        .map(|f| f.ball)
}

/// The one it is all about: the ball the first blow is meant for, or the place where the shot goes.
fn mark(s: &Strike) -> P {
    s.blows.first().map(|b| b.at).or(s.aim).unwrap_or(s.to)
}

/// How the enemy stands as it plays along: how far off its place and how high, rolled by how much (radians, to the
/// right), and how flat it is pressed from above (below 0; above it is drawn up tall).
#[derive(Clone, Copy, Default)]
struct Plays {
    off: P,
    lift: f64,
    roll: f64,
    flat: f64,
}

impl Plays {
    /// Its head's own page: balls, y up, turned and pressed with it.
    fn head(&self, at: P, k: f64) -> Place {
        let c = (at.0 + self.off.0, at.1 + self.off.1);
        Place::facing(up(c, MID + 0.5 + self.lift), self.roll)
            .scaled(k * (1.0 - 0.4 * self.flat), k * (1.0 + 0.8 * self.flat))
    }

    /// The ball at `at` does it, and the horns on its head do it with it, `k` big.
    fn wear(&self, fx: &mut Fx, s: &Strike, at: P, k: f64) {
        self.ball(fx, s, at);
        horns(fx, self.head(at, k), k);
        chin_bell(fx, self.head(at, k), k, 0.45 * sin(9.0 * s.b));
    }

    /// Only the ball.
    fn ball(&self, fx: &mut Fx, s: &Strike, at: P) {
        if let Some(i) = ball_at(s, at) {
            fx.pose(
                i,
                Pose {
                    off: self.off,
                    lift: self.lift,
                    roll: self.roll * 180.0 / PI,
                    squash: self.flat,
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
        }
    }
}

/// Horns from the party shop on a head's own page: two horns on a ribbon, two ears; `k` big.
fn horns(fx: &mut Fx, head: Place, k: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(head);
    for d in [-1.0, 1.0] {
        t.slab(
            &[
                (0.86 * d, 0.62),
                (1.22 * d, 0.7),
                (1.72 * d, 0.5),
                (1.5 * d, 0.24),
                (0.98 * d, 0.24),
            ],
            HIDE,
        );
        t.slab(
            &[(1.08 * d, 0.5), (1.5 * d, 0.47), (1.38 * d, 0.32), (1.08 * d, 0.34)],
            MUZZLE,
        )
        .flat();
        horn(&mut t, (0.62 * d, 0.78), d, k);
    }
    let band: Vec<P> = (0..=8)
        .map(|i| polar((0.0, 0.0), PI * (0.18 + 0.08 * f64::from(i)), 1.0))
        .collect();
    t.taper(&band, 0.13 * k, 0.13 * k, RIBBON);
    fx.tool(t);
}

/// The line of a horn, its root at `p`, bent out to the side `d`.
fn horn_line(p: P, d: f64) -> Vec<P> {
    smooth(
        &[
            p,
            (p.0 + 0.5 * d, p.1 + 0.2),
            (p.0 + 0.82 * d, p.1 + 0.62),
            (p.0 + 0.72 * d, p.1 + 1.1),
        ],
        4,
    )
}

/// One horn on the page of `t`.
fn horn(t: &mut Tool, p: P, d: f64, k: f64) {
    let line = horn_line(p, d);
    t.taper(&line, 0.3 * k, 0.07 * k, HORN);
    let n = line.len();
    t.taper(&line[n - 4..], 0.14 * k, 0.07 * k, TIP).flat();
}

/// The little bell at its chin.
fn chin_bell(fx: &mut Fx, head: Place, k: f64, swing: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(head);
    let q = |x: f64, y: f64| {
        let (c, s) = (cos(swing), sin(swing));
        (x * c - y * s, -0.9 + x * s + y * c)
    };
    t.slab(&[q(-0.2, 0.0), q(0.2, 0.0), q(0.38, -0.6), q(-0.38, -0.6)], GOLD)
        .metal();
    t.dot(q(0.0, -0.68), 0.12 * k, TIP);
    fx.tool(t);
}

/// Gold epaulettes and a rose: what the toreador wears while it is its turn.
fn toreador(fx: &mut Fx, s: &Strike) {
    let k = pop(s.on(-4.0, -3.7)) * (1.0 - ei(s.on(3.2, 3.8)));
    if k <= 0.03 {
        return;
    }
    let proud = bump(s.on(0.4, 1.6));
    fx.pose(
        s.who,
        Pose {
            off: (0.0, -0.18 * proud),
            squash: 0.1 * proud,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    let mut t = Tool::new(Place::facing(up((s.me.0, s.me.1 - 0.18 * proud), MID + 0.6), 0.0).scaled(k, k));
    for d in [-1.0, 1.0] {
        for i in 0..4 {
            let x = d * (0.72 + 0.19 * f64::from(i));
            t.rod((x, 0.5), (x + 0.03 * d, 0.02), 0.075 * k, mix(GOLD, INK, 0.12));
        }
        t.slab(
            &smooth(
                &[
                    (0.58 * d, 0.45),
                    (0.7 * d, 0.78),
                    (1.1 * d, 0.76),
                    (1.42 * d, 0.42),
                    (0.98 * d, 0.36),
                    (0.58 * d, 0.45),
                ],
                3,
            ),
            GOLD,
        )
        .metal();
    }
    t.slab(
        &smooth(&[(0.3, 1.0), (0.62, 1.28), (0.95, 1.2), (0.7, 0.98), (0.3, 1.0)], 3),
        LEAF,
    );
    t.dot((0.1, 1.16), 0.34 * k, WINE);
    t.dot((0.02, 1.22), 0.17 * k, WINE_HI).flat();
    fx.tool(t);
}

// ---- Ole!

/// The cape over its stick, its top's middle at `at`: turned by `roll`, spread by `wide` (0 a rag, 1 whole), its hem swung
/// to the side by `blow` (balls), rippling with `t`; the stick is held on the side away from `m` (1 or -1), where the
/// enemy is: on its side the cloth falls off the stick's end. `k` big.
#[allow(clippy::too_many_arguments)] // a cloth's own numbers
fn cape(fx: &mut Fx, at: P3, roll: f64, wide: f64, blow: f64, t: f64, m: f64, k: f64) {
    if k <= 0.03 {
        return;
    }
    let mut c = Tool::new(Place::facing(at, roll).scaled(k, k));
    let w = lerp(0.35, 1.35, wide);
    // across it from edge to edge (-1 to 1), and down from the stick (0) to the hem (1)
    let on = |v: f64, d: f64| {
        let ripple = (0.05 + 0.13 * d) * d * sin(5.4 * v + t);
        let past = (m * v + 0.1).max(0.0) / 1.1;
        let falls = 1.15 * past * past * (1.0 - 0.62 * d);
        (
            w * v * (1.0 + 0.26 * d) + blow * d * d,
            -2.5 * d + ripple + 0.12 * blow.abs() * d * d - falls,
        )
    };
    // the stick, as far as nobody's cloth hides it
    c.rod((-m * (w + 0.75), 0.02), (m * 0.1, 0.02), 0.1 * k, WOOD);
    c.dot((-m * (w + 0.75), 0.02), 0.17 * k, GOLD).metal();
    // its lee corner is turned over: there the lining shows
    let lee = if blow >= 0.0 { 1.0 } else { -1.0 };
    let mut line: Vec<P> = (0..=6).map(|i| on(-lee, f64::from(i) / 6.0)).collect();
    line.extend((1..=11).map(|i| on(-lee + lee * 0.13 * f64::from(i), 1.0)));
    line.extend((0..=3).rev().map(|i| on(lee, 0.52 * f64::from(i) / 3.0)));
    line.extend((1..=9).map(|i| on(lee - lee * 0.2 * f64::from(i), 0.0)));
    c.slab(&line, WINE);
    // its folds run together under the stick and spread out to the hem
    for (i, v) in [-0.78, -0.45, -0.1, 0.26, 0.62, 0.86].into_iter().enumerate() {
        let (r, col) = if i % 2 == 0 { (0.17, WINE_LO) } else { (0.12, WINE_HI) };
        let foot = if v * lee > 0.45 { 0.66 } else { 0.92 };
        let top = 0.62 * v - 0.12 * m;
        c.taper(
            &[on(top, 0.09), on(lerp(top, v, 0.6), 0.48), on(v, foot)],
            0.02 * k,
            r * k,
            col,
        )
        .flat();
    }
    let hem: Vec<P> = (0..=11).map(|i| on(-lee + lee * 0.13 * f64::from(i), 0.97)).collect();
    c.taper(&hem, 0.12 * k, 0.12 * k, GOLD);
    c.slab(
        &[on(0.43 * lee, 1.02), on(1.02 * lee, 0.5), on(0.5 * lee, 0.58)],
        GOLD_HI,
    );
    fx.tool(c);
}

/// The enemy's temper before the one: it looks after the cape, scrapes backward on -2.5, -2 and -1.5, crouches, and is off
/// at -1; `dir` is the way it backs.
fn angry(s: &Strike, dir: f64) -> Plays {
    let back =
        0.36 * (eo(s.on(-2.5, -2.25)) + eo(s.on(-2.0, -1.75)) + eo(s.on(-1.5, -1.25))) + 0.4 * eo(s.on(-1.2, -1.0));
    let u = s.on(-1.0, 0.0);
    let hop = if u > 0.0 && u < 1.0 {
        bump((u * 3.0).fract())
    } else {
        0.0
    };
    let runs = s.on(-1.05, -0.8);
    let follows = 0.16 * sin(TAU * s.b) * s.on(-3.4, -3.1) * (1.0 - s.on(-2.7, -2.5));
    let digs = bump(s.on(-2.5, -2.2)) + bump(s.on(-2.0, -1.7)) + bump(s.on(-1.5, -1.2));
    Plays {
        off: (back * (1.0 - u * u) * dir, -0.36 * hop),
        lift: 0.3 * hop,
        roll: follows - dir * (0.42 * runs + 0.24 * digs * (1.0 - runs)),
        flat: -0.16 * bump(s.on(-1.25, -0.95)),
    }
}

/// Steam out of the enemy's nose at every scrape, and the dust its feet throw up.
fn snorts(fx: &mut Fx, s: &Strike, at: P, who: &Plays, dir: f64) {
    let c = (at.0 + who.off.0, at.1 + who.off.1);
    for (i, b) in [-2.5, -2.0, -1.5, -1.15].into_iter().enumerate() {
        let u = seg(s.since(b), 0.0, 0.34);
        if u > 0.0 && u < 1.0 {
            for d in [-1.0, 1.0] {
                let p = (c.0 - dir * (1.1 + 1.0 * eo(u)), c.1 + 0.35 + d * (0.16 + 0.5 * u));
                fx.puff(up(p, MID + 0.8), 0.24 + 0.34 * eo(u), WHITE, u, s.seed + i as u64);
            }
        }
    }
    for (i, b) in [-2.5, -2.0, -1.5, -1.0, -0.67, -0.33].into_iter().enumerate() {
        let from = (at.0 + dir * [0.0, 0.4, 0.8, 1.5, 1.2, 0.6][i] - 0.9 * dir, at.1 + 0.95);
        fx.dust(from, 0.9, seg(s.since(b), 0.0, 0.42), s.seed + 10 + i as u64);
    }
}

/// What can stand behind the cape.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Behind {
    Cowbell,
    Jelly,
    Paper,
}

fn ole(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    fx.no_ring();
    toreador(fx, s);
    let at = mark(s);
    // (a turn of its own is one side's every second one, and its number is in the seed: never the same twice running)
    let what = [Behind::Cowbell, Behind::Jelly, Behind::Paper][(s.seed % 3) as usize];
    // the cape: over to the enemy's door, shaken there on every half beat, and whisked away
    let door = (at.0 - 2.45 * dir, at.1 - 1.75);
    let flies = eio(s.on(-4.0, -3.5));
    let shake = 0.85 * sin(TAU * s.b) * s.on(-3.5, -3.3) * (1.0 - s.on(-1.0, -0.8));
    let away = s.on(-0.24, 0.5);
    let hung = (
        lerp(lerp(s.me.0, door.0, flies), door.0 - 3.6 * dir, eo(away)),
        lerp(lerp(s.me.1 - 0.5, door.1, flies), door.1 - 3.4, eo(away)) - 1.2 * bump(flies),
    );
    let thing = |fx: &mut Fx| match what {
        Behind::Cowbell => rings_out(fx, s, at, dir),
        Behind::Jelly => sticks(fx, s, at, dir),
        Behind::Paper => bursts(fx, s, at, dir),
    };
    if s.b >= -0.24 {
        thing(fx);
    }
    if s.b < 0.9 {
        cape(
            fx,
            up(hung, MID + 1.6),
            -dir * 2.3 * eo(away) + 0.1 * shake,
            0.4 + 0.6 * s.on(-3.9, -3.4),
            1.25 * shake + 1.5 * dir * bump(away),
            TAU * 1.5 * s.b,
            dir,
            1.25 * (1.0 - ei(s.on(0.4, 0.85))),
        );
    }
    if s.b < 0.0 {
        let who = angry(s, dir);
        snorts(fx, s, at, &who, dir);
        who.wear(fx, s, at, pop(s.on(-3.5, -3.25)));
    }
}

/// The three things that come off at the blow: they fly on to the balls the pieces strike, or fall where there is room.
/// `one` draws the `i`th at a point, turned by an angle, so big.
fn pieces(fx: &mut Fx, s: &Strike, at: P, one: &dyn Fn(&mut Fx, usize, P3, f64, f64)) {
    if s.age <= 0.0 {
        return;
    }
    let mut next = s.shots.iter().filter(|q| q.from_hit);
    for i in 0..3usize {
        match next.next() {
            Some(q) if q.age < 0.0 => {
                let (p, _) = q.at(q.u.max(0.0));
                one(fx, i, up(p, MID + 1.0 + 1.4 * bump(q.u)), 13.0 * q.u, 1.0);
            }
            Some(q) => {
                // it bounces off whom it hit, and lies there a while
                let (p, way) = q.at(1.0);
                let u = seg(q.age, 0.0, 0.5);
                let p = polar(p, way + 0.9 * rnd2(s.seed, i as u64), 0.2 + 1.5 * eo(u));
                let p = (p.0, p.1 - 1.3 * bump(u));
                one(fx, i, up(p, MID + 0.6), 13.0 + 5.0 * eo(u), 1.0 - ei(s.on(2.6, 3.1)));
            }
            None => {
                let u = seg(s.age, 0.0, 0.85);
                let way = -PI / 2.0 + (i as f64 - 1.0) * 0.85;
                let p = polar(at, way, 3.6 * eo(u));
                one(
                    fx,
                    i,
                    up((p.0, p.1 + 3.6 * u * u), MID + 1.0),
                    9.0 * u,
                    1.0 - ei(s.on(2.0, 2.5)),
                );
            }
        }
    }
}

/// A cowbell as big as a door on its leather collar, hung up at `at`, swung by `swing` (radians, its mouth to the left).
fn cowbell(fx: &mut Fx, at: P3, swing: f64, k: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, swing).scaled(k, k));
    let collar: Vec<P> = (0..=10)
        .map(|i| polar((0.0, 0.1), PI * f64::from(i) / 10.0, 0.72))
        .map(|p| (p.0, 1.25 * p.1))
        .collect();
    t.taper(&collar, 0.2 * k, 0.2 * k, WOOD);
    t.bar(-0.2, 0.78, 0.2, 1.2, GOLD_HI).metal();
    t.dot((0.12 * sin(3.0 * swing), -3.25), 0.44 * k, TIP);
    t.slab(
        &smooth(
            &[
                (-0.85, 0.0),
                (0.0, 0.12),
                (0.85, 0.0),
                (1.05, -0.6),
                (1.55, -3.0),
                (0.0, -3.16),
                (-1.55, -3.0),
                (-1.05, -0.6),
                (-0.85, 0.0),
            ],
            3,
        ),
        GOLD,
    )
    .metal();
    t.slab(&[(-0.78, -0.55), (-0.42, -0.5), (-0.72, -2.4), (-1.12, -2.4)], GOLD_HI)
        .flat();
    t.taper(
        &[(-1.5, -2.7), (0.0, -2.86), (1.5, -2.7)],
        0.19 * k,
        0.19 * k,
        mix(GOLD, INK, 0.26),
    );
    for d in [-1.0, 1.0] {
        t.dot((0.72 * d, -0.3), 0.11 * k, GOLD_LO).flat();
    }
    fx.tool(t);
}

/// BONG: the cowbell. It swings away from the blow, and on two it is back.
fn rings_out(fx: &mut Fx, s: &Strike, at: P, dir: f64) {
    let swing = if s.b < 2.0 {
        0.62 * sin(PI / 2.0 * s.b.max(0.0))
    } else {
        0.3 * bump(s.on(2.0, 2.9))
    };
    let gone = ei(s.on(3.1, 3.6));
    let hung = (at.0 - 2.35 * dir, at.1 - 1.7 - 9.0 * gone);
    cowbell(fx, up(hung, LOW + 0.3), dir * swing, 1.0);
    let mouth = (hung.0, hung.1 + 2.4);
    for (from, n, far) in [(0.0, 3, 2.7), (2.0, 1, 1.6)] {
        for i in 0..n {
            let late = 0.08 * f64::from(i);
            let u = seg(if from == 0.0 { s.now } else { s.since(from) }, late, late + 0.45);
            if u > 0.0 && u < 1.0 {
                fx.ring3(up(mouth, MID + 0.2), 1.6 + far * eo(u), 0.12, GOLD, 0.8 * (1.0 - u));
            }
        }
    }
    if s.b < 0.0 {
        return;
    }
    pieces(fx, s, at, &|fx, i, p, a, k| {
        if k <= 0.03 {
            return;
        }
        let mut t = Tool::new(Place::facing(p, a).scaled(k, k));
        if i < 2 {
            horn(&mut t, (-0.4, -0.5), if i == 0 { 1.0 } else { -1.0 }, k);
        } else {
            t.slab(&[(-0.24, 0.35), (0.24, 0.35), (0.46, -0.38), (-0.46, -0.38)], GOLD)
                .metal();
        }
        fx.tool(t);
    });
    if s.age <= 0.0 {
        // (in the picture that stands still the horns are still on)
        Plays {
            flat: -0.1,
            roll: -0.42 * dir,
            ..Plays::default()
        }
        .wear(fx, s, at, 1.0);
        return;
    }
    if stands(s, at) {
        // it is still ringing; and there it comes again
        let hum = 0.17 * fade(s.now, 1.7 * s.beat) * sin(s.t * 95.0);
        let again = ring(s.since(2.0), 2.4, 0.8);
        Plays {
            off: (hum + 0.55 * dir * again.max(0.0), 0.0),
            roll: 0.2 * ring(s.now, 3.0, 1.3) + 0.35 * dir * again,
            flat: 0.12 * fade(s.now, 0.25),
            ..Plays::default()
        }
        .ball(fx, s, at);
    }
}

/// Where the point `p` of a jelly (balls, y up from its plate) is as it wobbles: its top `lean` to the side, the whole
/// `fat` broader and lower.
fn wobbles(p: P, lean: f64, fat: f64) -> P {
    let v = p.1 / 3.1;
    (p.0 * (1.0 + fat * (1.0 - 0.4 * v)) + lean * v * v, p.1 * (1.0 - fat))
}

const JELLY: Col = hex(0x35b53f);
const JELLY_LO: Col = hex(0x16803a);
const JELLY_HI: Col = hex(0x9df07a);
const CHERRY: Col = hex(0xe3283f);

/// A jelly as big as a door, the middle of its plate at `at`: what is behind whoever sticks in it, or (`front`) the clear
/// rest of it that lies over them.
fn jelly(fx: &mut Fx, at: P3, lean: f64, fat: f64, k: f64, front: bool) {
    if k <= 0.03 {
        return;
    }
    let q = |x: f64, y: f64| wobbles((x, y), lean, fat);
    // its side, from the plate up: a mould with a round shoulder
    let side = [
        (2.0, 0.0),
        (1.98, 0.5),
        (1.85, 1.3),
        (1.66, 2.1),
        (1.42, 2.75),
        (1.05, 3.05),
        (0.5, 3.12),
    ];
    let mut line: Vec<P> = side.iter().map(|p| q(p.0, p.1)).collect();
    line.extend(side.iter().rev().map(|p| q(-p.0, p.1)));
    let mut t = Tool::new(Place::facing(at, 0.0).scaled(k, k));
    if front {
        t.slab(&line, JELLY).glass(0.36);
        t.taper(&[q(-1.55, 0.7), q(-1.4, 1.7), q(-1.12, 2.5)], 0.13 * k, 0.09 * k, WHITE)
            .flat()
            .glass(0.75);
        t.taper(&[q(0.78, 1.9), q(0.68, 2.4)], 0.09 * k, 0.07 * k, WHITE)
            .flat()
            .glass(0.6);
        fx.tool(t);
        return;
    }
    t.oval((0.0, -0.08), 2.75, 0.42, hex(0xf4f1ea));
    t.oval((0.0, -0.02), 2.2, 0.26, hex(0xb9c4d2)).flat();
    t.slab(&line, JELLY);
    for x in [-1.36, -0.46, 0.46, 1.36] {
        t.taper(
            &[q(x, 0.12), q(0.92 * x, 1.3), q(0.78 * x, 2.3), q(0.62 * x, 2.86)],
            0.11 * k,
            0.05 * k,
            JELLY_LO,
        )
        .flat();
    }
    for x in [-0.92, 0.0, 0.92] {
        t.taper(
            &[q(x, 0.5), q(0.9 * x, 1.5), q(0.76 * x, 2.5)],
            0.13 * k,
            0.09 * k,
            JELLY_HI,
        )
        .flat();
    }
    let top = q(0.0, 2.98);
    t.oval(top, 1.12, 0.2, JELLY_HI);
    fx.tool(t);
}

/// The cherry on top of it.
fn cherry(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.taper(
        &smooth(&[(0.0, 0.3), (0.1, 0.8), (0.5, 1.1)], 4),
        0.06 * k,
        0.05 * k,
        LEAF_LO,
    );
    t.dot((0.0, 0.0), 0.46 * k, CHERRY);
    t.dot((-0.15, 0.17), 0.12 * k, WHITE).flat();
    fx.tool(t);
}

/// BLOOP: the jelly. It runs right into it, wobbles in it to the horns, is spat out on two, and has the cherry on its head.
fn sticks(fx: &mut Fx, s: &Strike, at: P, dir: f64) {
    let plate = (at.0 - 2.3 * dir, at.1 + 1.4);
    // (a later blow of the turn that breaks it finds it at home)
    let home = pops(s, at).filter(|&b| b > 0.0).map_or(1.9, |b| (b - 0.55).max(0.1));
    let inside = eo(seg(s.now, 0.0, 0.34)) * (1.0 - s.on(home, home + 0.45));
    let spits = s.since(home);
    let lean = -dir
        * (0.95 * ring(s.now, 2.7, 1.9) + 0.16 * sin(TAU * 2.0 * s.b) * s.on(-0.24, 0.0) * (1.0 - s.on(0.0, 0.1)))
        + dir * 0.7 * ring(spits, 3.0, 0.9);
    let fat =
        0.12 * ring(s.now, 3.6, 1.6) + 0.22 * bump(s.on(home - 0.3, home + 0.08)) - 0.12 * bump(s.on(home, home + 0.4));
    let k = 1.0 - ei(s.on(3.0, 3.5));
    jelly(fx, up(plate, LOW + 0.3), lean, fat, k, false);
    let peak = |lean: f64| {
        let q = wobbles((0.0, 3.4), lean, fat);
        (plate.0 + q.0, plate.1 - q.1)
    };
    if s.b >= 0.0 {
        pieces(fx, s, at, &|fx, i, p, a, k| {
            if k <= 0.03 {
                return;
            }
            let mut t = Tool::new(Place::facing(p, 0.3 * a).scaled(k, k));
            t.slab(&bf_blob(0.62, s.seed + i as u64), JELLY);
            t.oval((-0.18, 0.2), 0.17, 0.12, JELLY_HI).flat();
            fx.tool(t);
        });
        fx.splash(
            up((at.0 - 0.5 * dir, at.1), MID),
            None,
            s.age,
            0.6,
            9,
            6.0,
            JELLY,
            s.seed + 5,
        );
    }
    let deep = -2.2 * dir * inside;
    // it hangs in it as the jelly does
    let sway = wobbles((0.0, 1.5), lean, 0.0).0 * inside;
    if s.b >= 0.0 && stands(s, at) {
        let out = s.on(home, home + 0.45);
        let thud = s.since(home + 0.45);
        let flies = out > 0.0 && out < 1.0;
        Plays {
            off: (deep + sway, -1.7 * bump(out)),
            lift: 0.8 * bump(out),
            roll: -dir * 0.42 * (1.0 - s.on(0.0, 0.5)) + 0.3 * sway + if flies { TAU * dir * eio(out) } else { 0.0 },
            flat: -0.26 * fade(thud, 0.3) + 0.12 * bump(out),
        }
        .wear(fx, s, at, 1.0 - ei(s.on(3.4, 3.8)));
        fx.dust((at.0, at.1 + 0.9), 1.6, seg(thud, 0.0, 0.45), s.seed + 6);
    } else if s.b >= 0.0 {
        // only its horns are left in it
        horns(
            fx,
            Place::facing(up((plate.0 + sway, plate.1 - 1.5), MID + 0.4), 0.3 * sway).scaled(k, k),
            k,
        );
    }
    jelly(fx, up(plate, MID + 0.9), lean, fat, k, true);
    // the cherry goes up as it is spat out, and comes down on its head
    let u = s.on(home, home + 0.95);
    let (top, seat) = (peak(lean), (at.0 + 0.1 * dir, at.1 - 1.35));
    let p = along(top, seat, u);
    let hop = 0.35 * bump(s.on(home + 0.95, home + 1.25));
    cherry(
        fx,
        up((p.0, p.1 - 2.6 * bump(u) - hop), MID + 1.4),
        dir * TAU * eio(u) + 0.3 * lean,
        1.0 - ei(s.on(3.4, 3.8)),
    );
}

/// A blob of jelly as one of its pieces is, `r` round.
fn bf_blob(r: f64, seed: u64) -> Vec<P> {
    let pts: Vec<P> = (0..7u64)
        .map(|i| polar((0.0, 0.0), TAU * i as f64 / 7.0, r * (0.8 + 0.35 * rnd(seed, i))))
        .collect();
    let mut line = pts.clone();
    line.push(pts[0]);
    smooth(&line, 3)
}

/// The colours of the paper bull and of its sweets.
const PAPER: [Col; 5] = [
    hex(0xff4f9a),
    hex(0xffd02e),
    hex(0x22c3c0),
    hex(0xff8a2a),
    hex(0x7b5ce0),
];

/// What there is of the paper bull.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Paper {
    Whole,
    Rear,
    Head,
}

/// The paper bull, fringed in stripes, looking to its own right, the middle of its body at the place's middle.
fn paper_bull(fx: &mut Fx, at: P3, roll: f64, dir: f64, k: f64, part: Paper) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(dir * k, k));
    let rear = matches!(part, Paper::Whole | Paper::Rear);
    let fore = part == Paper::Whole;
    if rear {
        t.taper(
            &smooth(&[(-1.6, 0.5), (-2.15, 0.35), (-2.3, -0.25)], 4),
            0.1 * k,
            0.08 * k,
            PAPER[4],
        );
        for (i, d) in [-0.24, 0.0, 0.24].into_iter().enumerate() {
            t.taper(&[(-2.3, -0.2), (-2.3 + d, -0.75)], 0.1 * k, 0.07 * k, PAPER[i]);
        }
    }
    // four legs in two colours, the far ones darker
    for (x, far) in [(-0.98, true), (0.72, true), (-1.42, false), (0.28, false)] {
        if (x < -0.4 && rear) || (x > -0.4 && fore) {
            let shade = if far { 0.3 } else { 0.0 };
            t.bar(x - 0.25, -1.05, x + 0.25, -0.5, mix(PAPER[3], INK, shade));
            t.bar(x - 0.25, -1.42, x + 0.25, -1.05, mix(PAPER[2], INK, shade));
            t.bar(x - 0.27, -1.75, x + 0.27, -1.42, mix(PAPER[0], INK, shade));
        }
    }
    // its body: stripes across, each with a fringe over the next one
    const X: [f64; 7] = [-1.75, -1.35, -0.92, -0.45, 0.02, 0.5, 1.0];
    const TOP: [f64; 7] = [0.5, 0.92, 1.05, 1.0, 0.95, 1.02, 1.25];
    const FOOT: [f64; 7] = [-0.35, -0.72, -0.82, -0.86, -0.86, -0.76, -0.4];
    for i in 0..6 {
        if (i < 3 && rear) || (i >= 3 && fore) {
            t.slab(
                &[
                    (X[i], TOP[i]),
                    (X[i + 1], TOP[i + 1]),
                    (X[i + 1], FOOT[i + 1]),
                    (X[i], FOOT[i]),
                ],
                PAPER[i % 5],
            );
        }
    }
    for i in 1..6 {
        if (i <= 3 && rear) || (i > 3 && fore) {
            let n = 5;
            let tall = (TOP[i] - FOOT[i]) / f64::from(n);
            for j in 0..n {
                let y = FOOT[i] + tall * f64::from(j);
                t.slab(
                    &[(X[i] - 0.02, y), (X[i] + 0.2, y + 0.5 * tall), (X[i] - 0.02, y + tall)],
                    PAPER[i - 1],
                )
                .flat();
            }
        }
    }
    if part == Paper::Whole {
        t.rod((-0.42, 0.95), (-0.42, 1.35), 0.1 * k, GOLD_HI);
    }
    if part != Paper::Rear {
        // its head: horns, an ear, a white muzzle, an eye that has seen better days
        let h = if part == Paper::Head {
            (-1.55, -0.85)
        } else {
            (0.0, 0.0)
        };
        let q = |x: f64, y: f64| (x + h.0, y + h.1);
        horn(&mut t, q(1.32, 1.42), -0.8, 0.85 * k);
        horn(&mut t, q(1.7, 1.4), 0.8, 0.85 * k);
        t.slab(
            &[
                q(0.86, 1.2),
                q(1.24, 1.56),
                q(1.86, 1.46),
                q(2.4, 1.0),
                q(2.44, 0.5),
                q(2.0, 0.26),
                q(1.3, 0.36),
                q(0.9, 0.26),
            ],
            PAPER[1],
        );
        t.slab(&[q(1.1, 1.44), q(1.4, 1.54), q(1.42, 0.34), q(1.12, 0.32)], PAPER[2]);
        t.slab(&[q(0.86, 1.2), q(1.1, 1.44), q(1.12, 0.32), q(0.9, 0.26)], PAPER[0]);
        t.oval(q(2.16, 0.68), 0.42, 0.38, hex(0xfff6e6));
        t.oval(q(2.3, 0.74), 0.09, 0.12, TIP).flat();
        t.oval(q(1.74, 1.08), 0.22, 0.25, WHITE).flat();
        t.oval(q(1.79, 1.06), 0.12, 0.14, INK).flat();
        t.slab(&[q(0.98, 1.2), q(0.6, 1.46), q(0.5, 1.1)], PAPER[3]);
    }
    fx.tool(t);
}

/// A wrapped sweet.
fn sweet(fx: &mut Fx, at: P3, roll: f64, k: f64, n: u64) {
    if k <= 0.03 {
        return;
    }
    let col = PAPER[(n % 5) as usize];
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    for d in [-1.0, 1.0] {
        t.slab(
            &[(0.3 * d, 0.0), (0.98 * d, 0.42), (0.82 * d, 0.0), (0.98 * d, -0.42)],
            mix(col, WHITE, 0.4),
        );
    }
    t.dot((0.0, 0.0), 0.5 * k, col);
    t.taper(&[(-0.2, 0.36), (0.12, 0.0), (0.0, -0.4)], 0.1 * k, 0.1 * k, WHITE)
        .flat();
    fx.tool(t);
}

/// CRACK: the paper bull. The two of them butt heads, it bursts, and it rains sweets; on two its head comes down on the
/// enemy's.
fn bursts(fx: &mut Fx, s: &Strike, at: P, dir: f64) {
    let hangs = (at.0 - 3.45 * dir, at.1 - 0.1);
    let sways = 0.07 * sin(TAU * s.b);
    if s.age <= 0.0 {
        // it hangs on a rope from somewhere above
        fx.pipe(
            LOW + 0.2,
            &[
                ((hangs.0 - 0.5 * dir, hangs.1 - 1.3), 0.07),
                ((hangs.0 - 0.3 * dir, -4.0), 0.07),
            ],
            GOLD_HI,
            0.0,
        );
        paper_bull(fx, up(hangs, LOW + 0.3), sways, dir, 1.0, Paper::Whole);
        if s.b >= 0.0 {
            Plays {
                flat: -0.1,
                roll: -0.42 * dir,
                ..Plays::default()
            }
            .wear(fx, s, at, 1.0);
        }
        return;
    }
    // its behind goes on swinging on the rope, the rest flies
    let u = seg(s.age, 0.0, 0.7);
    let back = (hangs.0 - 2.6 * dir * eo(u), hangs.1 - 1.4 * bump(u) + 2.2 * u * u);
    paper_bull(
        fx,
        up(back, LOW + 0.3),
        -dir * 3.4 * u,
        dir,
        1.0 - ei(seg(u, 0.6, 1.0)),
        Paper::Rear,
    );
    let mid = (at.0 - 1.9 * dir, at.1 - 0.1);
    for i in 0..15u64 {
        let r = |j: u64| rnd(s.seed + 31 * i, j);
        let a = TAU * (i as f64 + 0.7 * r(0)) / 15.0;
        let far = 1.6 + 3.6 * r(1);
        let mut to = polar(mid, a, far);
        // (none comes to lie on the one that was hit)
        let near = dist(to, at);
        if near < 1.7 {
            to = along(at, to, 1.7 / near.max(0.2));
        }
        let u = seg(s.age, 0.0, 0.5 + 0.4 * r(2));
        let p = along(mid, to, eo(u));
        let hop = 0.25 * bump(seg(s.age, 0.95, 1.2));
        sweet(
            fx,
            up(
                (p.0, p.1 - 1.5 * bump(u) - hop),
                if u < 1.0 { MID + 0.8 + 2.4 * bump(u) } else { LOW - 0.4 },
            ),
            TAU * r(3) + 11.0 * (r(4) - 0.5) * eo(u),
            0.62 * (1.0 - ei(s.on(3.1 + 0.4 * r(5), 3.6 + 0.4 * r(5)))),
            i,
        );
    }
    for (i, col) in PAPER.into_iter().enumerate() {
        fx.scraps(up(mid, MID + 0.5), s.age, 1.25, 7, 7.5, col, s.seed + 60 + i as u64);
    }
    pieces(fx, s, at, &|fx, i, p, a, k| {
        sweet(fx, p, a, 1.15 * k, i as u64 + s.seed % 5)
    });
    // its head goes straight up, and comes down on two
    let falls = s.on(0.0, 2.0);
    let bonk = s.since(2.0);
    let lands = stands(s, at);
    let seat = (at.0 - 0.1 * dir, at.1 - 1.0);
    let from = (at.0 - 1.9 * dir, at.1 - 1.0);
    let p = along(from, seat, eo(falls));
    let k = 1.0 - ei(s.on(3.4, 3.8));
    if s.b < 2.0 {
        let high = MID + 1.4 + 9.0 * bump(falls);
        paper_bull(
            fx,
            up((p.0, p.1 - 5.5 * bump(falls)), high),
            dir * TAU * 1.0 * falls,
            dir,
            k,
            Paper::Head,
        );
    } else {
        let tips = if lands { 0.3 * ring(bonk, 2.4, 0.9) } else { 0.0 };
        let y = if lands { 0.0 } else { 1.2 };
        paper_bull(
            fx,
            up((seat.0, seat.1 + y), MID + 1.0),
            -0.16 * dir + tips,
            dir,
            k,
            Paper::Head,
        );
    }
    if lands {
        Plays {
            off: (
                0.45 * dir * fade(s.age, 0.5) * sin(9.0 * s.age.min(0.35)),
                0.12 * fade(bonk, 0.4),
            ),
            roll: 0.3 * dir * ring(s.age, 1.8, 0.9),
            flat: -0.3 * fade(bonk, 0.3) + 0.14 * bump(seg(bonk, 0.2, 0.45)),
            ..Plays::default()
        }
        .ball(fx, s, at);
        if s.b < 2.0 {
            // (its own horns are knocked askew)
            let head = Plays {
                roll: 0.5 * dir * eo(seg(s.age, 0.0, 0.2)) + 0.3 * dir * ring(s.age, 1.8, 0.9),
                ..Plays::default()
            };
            horns(fx, head.head(at, 1.0), 1.0 - ei(s.on(1.8, 2.0)));
        }
    }
}

// ---- POINT TAKEN

/// The two hoops, two colours each; the tyre, its tread, its white wall.
const HOOPS: [[Col; 2]; 2] = [[hex(0x1fb6c9), hex(0xfdf6e6)], [hex(0xff9a1f), hex(0xfdf6e6)]];
const RUBBER: Col = hex(0x3b3848);
const TREAD: Col = hex(0x232030);

/// How big a hoop is round, and how thick.
const HOOP: (f64, f64) = (0.92, 0.17);

/// A half or all of a hoop on the page of `t`: its middle `c`, `rx` by `ry`, lying at the angle `lie`, turned on itself by
/// `spin`; `near` its half on this side, or the far one.
#[allow(clippy::too_many_arguments)] // where a hoop hangs, and which half of it
fn hoop(t: &mut Tool, c: P, (rx, ry): P, lie: f64, spin: f64, cols: [Col; 2], near: Option<bool>, k: f64) {
    const N: usize = 12;
    let (co, si) = (cos(lie), sin(lie));
    let at = |a: f64| {
        let (x, y) = (rx * cos(a), ry * sin(a));
        (c.0 + x * co - y * si, c.1 + x * si + y * co)
    };
    // (the paint goes round with it, the halves stay where they are)
    for i in 0..N {
        let a = TAU * i as f64 / N as f64;
        let mid = a + PI / N as f64;
        if near.is_some_and(|near| (sin(mid) < 0.0) != near) {
            continue;
        }
        let turned = (mid + spin).rem_euclid(TAU) / TAU * 8.0;
        let arc: Vec<P> = (0..=3).map(|j| at(a + TAU / N as f64 * f64::from(j) / 3.0)).collect();
        t.taper(&arc, HOOP.1 * k, HOOP.1 * k, cols[turned as usize % 2]);
    }
}

/// How a hoop hangs on the horn of the side `d` of a head `age` seconds after it was caught: it whirls round it and comes
/// to rest at its foot. Its middle, its two halves' reach, the angle it lies at and how far it has spun.
fn hangs(d: f64, age: f64) -> (P, P, f64, f64) {
    let wild = fade(age, 1.3);
    let round = 17.0 * age.min(1.3) * (1.0 - 0.3 * age.min(1.3));
    let down = eo(seg(age, 0.0, 0.3));
    let foot = (d * lerp(1.34, 1.12, down), lerp(1.75, 1.13, down));
    (
        (foot.0 + 0.2 * wild * cos(round), foot.1 + 0.1 * wild * sin(round)),
        (HOOP.0, 0.34 + 0.12 * wild),
        d * (-0.62 + 0.5 * wild * sin(round)),
        round,
    )
}

/// A truck's tyre lying flat, its middle at `at`: `r` its size next to its own, `turn` how far it has rolled, `tilt` how
/// round it is seen (1 from right above, 0 from its side).
fn tyre(fx: &mut Fx, at: P3, turn: f64, tilt: f64, lie: f64, r: f64) {
    if r <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, lie).scaled(r, r * tilt));
    let circle = |q: f64, n: i32| -> Vec<P> {
        (0..=n)
            .map(|i| polar((0.0, 0.0), TAU * f64::from(i) / f64::from(n), q))
            .collect()
    };
    let thin = 0.45 + 0.55 * tilt;
    for i in 0..22 {
        let a = turn + TAU * f64::from(i) / 22.0;
        t.taper(
            &[polar((0.0, 0.0), a, 1.9), polar((0.0, 0.0), a + 0.05, 2.26)],
            0.15 * r * thin,
            0.13 * r * thin,
            TREAD,
        );
    }
    t.taper(&circle(1.66, 30), 0.52 * r * thin, 0.52 * r * thin, RUBBER);
    t.taper(&circle(1.5, 30), 0.12 * r * thin, 0.12 * r * thin, hex(0xf2ead8))
        .flat();
    t.taper(&circle(1.22, 24), 0.07 * r * thin, 0.07 * r * thin, TREAD)
        .flat();
    fx.tool(t);
}

/// How the enemy takes the game: a look round; a hoop that pulls its near horn down; a hop, and a great leap for the
/// second; three more for the third, which it stretches up to; then flat under the tyre; and again, again.
fn delighted(s: &Strike, dir: f64) -> Plays {
    let two = s.since(1.0);
    let three = s.since(2.0);
    let hops = [
        (0.42, 0.68, 0.55),
        (0.72, 1.28, 1.9),
        (1.3, 1.5, 0.65),
        (1.5, 1.7, 0.75),
        (1.7, 1.88, 0.85),
        (2.72, 2.98, 0.6),
        (3.05, 3.3, 0.7),
        (3.36, 3.6, 0.7),
    ];
    let hop: f64 = hops.iter().map(|&(a, b, high)| high * bump(s.on(a, b))).sum();
    let lands: f64 = hops
        .iter()
        .map(|&(_, b, high)| 0.22 * high.min(1.0) * fade(s.since(b), 0.12))
        .sum();
    let looks = 0.2 * sin(PI * s.b) * s.on(-3.4, -3.1) * (1.0 - s.on(-0.4, -0.1));
    let pulled = -dir
        * 0.62
        * (if s.b >= 0.0 {
            1.0 - eo(seg(s.age, 0.1, 0.42))
        } else {
            0.0
        });
    let caught = dir * 0.42 * fade(two, 0.45);
    let wags = 0.2 * sin(TAU * 2.0 * s.b) * s.on(1.28, 1.35) * (1.0 - s.on(1.85, 1.95));
    let reach = 0.26 * bump(s.on(1.86, 2.06));
    Plays {
        off: (0.1 * dir * fade(two, 0.3), -0.78 * hop + 0.25 * fade(three, 0.5)),
        lift: 0.35 * hop,
        roll: looks + pulled + caught + wags,
        flat: 0.1 * hop.min(1.0) - lands + if three < 0.0 { reach } else { -0.5 * fade(three, 0.55) },
    }
}

fn point_taken(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    fx.no_ring();
    toreador(fx, s);
    let at = mark(s);
    let own: Vec<_> = s.shots.iter().filter(|q| !q.from_hit).take(3).collect();
    // which of them are caught: not what a dome throws off, or what comes when nobody is left
    let caught = |i: usize| {
        let b = i as f64;
        let hit = s
            .blows
            .iter()
            .any(|h| h.slot == 2 * i && dist(h.at, at) < 0.3 && !h.shielded);
        s.b >= b && hit && pops(s, at).is_none_or(|p| s.b <= p + 1e-6)
    };
    let there = stands(s, at);
    let who = delighted(s, dir);
    let k = pop(s.on(-3.5, -3.25)) * (1.0 - ei(s.on(3.55, 3.95)));
    let head = who.head(at, 1.0);
    let horn_of = |i: usize| if i == 0 { -dir } else { dir };
    // the game as it is played: a hoop is weighed, once, twice, three times, and thrown
    let swing = |t: f64| bump(s.on(t - 0.24, t + 0.2));
    if s.b < -2.0 {
        let reach = 1.75 + 0.95 * (swing(-3.5) + swing(-3.0) + swing(-2.5)) - 0.5 * s.on(-2.3, -2.02);
        let k = pop(s.on(-3.95, -3.7));
        let mut t = Tool::new(Place::facing(up(polar(s.me, s.way, reach), MID + 1.0), 0.0).scaled(k, k));
        hoop(&mut t, (0.0, 0.0), (HOOP.0, HOOP.0), 0.0, 2.0 * s.b, HOOPS[0], None, k);
        fx.tool(t);
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), s.way, 0.2 * (reach - 1.75)),
                ..Pose::REST
            },
        );
    } else if s.b < -1.0 {
        let k = pop(s.on(-1.95, -1.75));
        let reach = 1.75 + 0.95 * swing(-1.5) - 0.5 * s.on(-1.25, -1.02);
        let mut t = Tool::new(Place::facing(up(polar(s.me, s.way, reach), MID + 1.0), 0.0).scaled(k, k));
        hoop(&mut t, (0.0, 0.0), (HOOP.0, HOOP.0), 0.0, 2.0 * s.b, HOOPS[1], None, k);
        fx.tool(t);
    }
    // the far halves of the hoops that hang on its horns, the horns, and the near halves over them
    let halves = |fx: &mut Fx, near: bool| {
        for (i, cols) in HOOPS.into_iter().enumerate() {
            if caught(i) {
                let age = s.since(i as f64);
                let jump = 1.1 * bump(s.on(2.0, 2.5));
                let (c, r, lie, spin) = hangs(horn_of(i), age.max(0.0));
                let mut t = Tool::new(head.scaled(k, k));
                hoop(&mut t, (c.0, c.1 + jump), r, lie, spin, cols, Some(near), k);
                fx.tool(t);
            }
        }
    };
    if there && s.b >= 2.0 {
        let u = s.since(2.0);
        let rocks = ring(u, 3.4, 1.0);
        tyre(
            fx,
            up((at.0, at.1 + 0.18), LOW + 0.3),
            1.2 * eo(seg(u, 0.0, 0.7)),
            1.0 - 0.16 * rocks.abs(),
            0.7 * u,
            1.0 - ei(s.on(3.55, 3.95)),
        );
        fx.dust((at.0, at.1 + 0.3), 3.4, seg(u, 0.0, 0.6), s.seed + 3);
    }
    halves(fx, false);
    if there {
        who.ball(fx, s, at);
        horns(fx, who.head(at, k), k);
        chin_bell(fx, who.head(at, k), k, 0.5 * sin(11.0 * s.b));
    } else {
        // nobody left to play with: the horns come down where it stood
        let u = seg(s.b, pops(s, at).unwrap_or(0.0), pops(s, at).unwrap_or(0.0) + 1.0);
        let p = (at.0, at.1 - 3.2 * bump(u) + 0.5 * u);
        horns(
            fx,
            Place::facing(up(p, MID + 0.5), dir * 6.0 * u * (1.0 - u) + 0.2).scaled(k, k),
            k,
        );
    }
    halves(fx, true);
    for (i, b) in [(0usize, 0.0), (1, 1.0)] {
        if caught(i) {
            let u = seg(if i == 0 { s.now } else { s.since(b) }, 0.0, 0.32);
            let (c, ..) = hangs(horn_of(i), 0.0);
            if u < 1.0 {
                fx.ring3(
                    up(head.point(c), MID + 1.0),
                    0.9 + 1.5 * eo(u),
                    0.12,
                    HOOPS[i][0],
                    0.9 * (1.0 - u),
                );
            }
        }
    }
    // what is in the air
    for (i, shot) in own.iter().enumerate() {
        let on = i as f64;
        let on_dome = s.blows.iter().any(|h| h.slot == 2 * i && h.shielded);
        if shot.flies() && i < 2 {
            let (p, _) = shot.at(shot.u);
            // it comes down over the horn, tilting as that does
            let aim = Plays { roll: 0.0, ..who };
            let (c, r, lie, spin) = hangs(horn_of(i), 0.0);
            let near = ei(seg(shot.u, 0.62, 1.0));
            let own = aim.head(at, 1.0);
            let over = along(
                (p.0, p.1 - 2.4 * bump(shot.u)),
                own.point((c.0, c.1 + 1.7)),
                eio(seg(shot.u, 0.35, 0.86)),
            );
            let p = if on_dome {
                p
            } else {
                along(over, own.point(c), ei(seg(shot.u, 0.8, 1.0)))
            };
            let mut t = Tool::new(Place::facing(up(p, MID + 1.0 + 3.0 * bump(shot.u)), 0.0));
            let size = (HOOP.0 * 1.05, lerp(HOOP.0 * 1.05, r.1, near));
            hoop(
                &mut t,
                (0.0, 0.0),
                size,
                lie * near,
                spin + 15.0 * shot.gone,
                HOOPS[i],
                None,
                1.0,
            );
            fx.tool(t);
        } else if i < 2 && s.b >= on && !caught(i) {
            // it falls off, rolls round on its rim and lies there
            let u = seg(s.since(on), 0.0, 0.9);
            let (p, way) = shot.at(1.0);
            let p = polar(p, way + PI + 0.7 * horn_of(i), 0.6 + 2.1 * eo(u));
            let tilt = 1.0 - 0.6 * ring(s.since(on), 3.0, 0.9).abs();
            let mut t = Tool::new(Place::facing(up((p.0, p.1 - 0.9 * bump(u)), LOW), 3.0 * eo(u)));
            hoop(
                &mut t,
                (0.0, 0.0),
                (HOOP.0, HOOP.0 * tilt),
                0.0,
                5.0 * eo(u),
                HOOPS[i],
                None,
                k,
            );
            fx.tool(t);
        } else if i == 2 && shot.flies() {
            // the third comes over and over like a coin, and lies flat as it falls over the horns
            let (p, _) = shot.at(shot.u);
            let near = ei(seg(shot.u, 0.7, 1.0));
            let p = along((p.0, p.1 - 1.4 * bump(shot.u)), (at.0, at.1 + 0.18), near);
            let flips = cos(TAU * 1.5 * shot.u).abs().max(0.3);
            let tilt = lerp(flips, 1.0, seg(shot.u, 0.72, 0.9));
            tyre(
                fx,
                up(p, MID + 0.9 + 5.5 * bump(shot.u)),
                5.0 * shot.gone,
                tilt,
                0.5 * (1.0 - near),
                1.0,
            );
        } else if i == 2 && s.b >= 2.0 && !there {
            // over an empty mat it rocks to rest
            let u = s.since(2.0);
            tyre(
                fx,
                up((at.0, at.1 + 0.18), LOW),
                0.0,
                1.0 - 0.3 * ring(u, 3.2, 1.0).abs(),
                0.6 * u,
                1.0 - ei(s.on(3.4, 3.9)),
            );
            fx.dust(at, 3.2, seg(u, 0.0, 0.6), s.seed + 3);
        }
    }
}

/// What stays of it: the tyre's tread, pressed into the page round the mat.
fn trodden(fx: &mut Fx, s: &Strike) {
    if s.b < 2.0 {
        return;
    }
    let at = mark(s);
    let a = 0.62 * eo(s.on(2.0, 2.4));
    for i in 0..26 {
        let an = TAU * f64::from(i) / 26.0 + 0.1;
        fx.paper()
            .line(polar(at, an, 1.95), polar(at, an + 0.09, 2.4), 0.17, hex(0x4a3b46), a)
            .line(
                polar(at, an + 0.03, 1.56),
                polar(at, an + 0.1, 1.74),
                0.12,
                hex(0x4a3b46),
                0.7 * a,
            );
    }
}

// ---- LOVE AT FIRST SIGHT

/// How its eye is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Eye {
    /// Big, and wet with love.
    Open,
    /// Shut for joy.
    Shut,
    /// Wide with surprise.
    Wide,
}

/// What the bull is doing as it is seen from its side.
#[derive(Clone, Copy)]
struct Bull {
    /// The way it looks: 1 right, -1 left; in between it is turning round.
    face: f64,
    /// How far through its trot's step it is, turns; and how much of a trot it is.
    step: f64,
    gait: f64,
    /// Its tongue: 0 in, 1 all of it.
    tongue: f64,
    /// Its tail wags by so much.
    wag: f64,
    /// Its head hangs by so much.
    sad: f64,
    eye: Eye,
}

/// How big it is next to how it is drawn.
const BULL: f64 = 0.86;

/// An eye on the page of `t` round `c`, `r` big, looking to the side `d`.
fn eye(t: &mut Tool, c: P, r: f64, d: f64, how: Eye, k: f64) {
    match how {
        Eye::Shut => {
            let arc: Vec<P> = (0..=6)
                .map(|i| polar(c, PI * (0.08 + 0.14 * f64::from(i)), 1.05 * r))
                .collect();
            t.taper(&arc, 0.52 * r * k, 0.52 * r * k, INK).flat();
        }
        Eye::Open | Eye::Wide => {
            let (white, black) = if how == Eye::Wide { (1.35, 0.42) } else { (1.0, 0.72) };
            t.oval(c, 0.9 * white * r, 1.08 * white * r, WHITE).flat();
            t.oval((c.0 + 0.14 * r * d, c.1), 0.82 * black * r, black * r, INK)
                .flat();
            t.oval((c.0 - 0.1 * r * d, c.1 + 0.34 * r), 0.24 * r, 0.28 * r, WHITE)
                .flat();
        }
    }
}

/// A daisy round `c`.
fn daisy(t: &mut Tool, c: P, r: f64) {
    for i in 0..6 {
        t.oval(polar(c, TAU * f64::from(i) / 6.0, 0.62 * r), 0.46 * r, 0.46 * r, WHITE)
            .flat();
    }
    t.oval(c, 0.42 * r, 0.42 * r, GOLD).flat();
}

/// The bull, its middle at `at`, seen from the side: a barrel of a body, a white blaze, horns, a tail.
fn bull(fx: &mut Fx, at: P3, b: Bull, k: f64) {
    if k <= 0.03 {
        return;
    }
    let k = BULL * k;
    let place = Place::facing(at, 0.0).scaled(b.face * k, k);
    let mut t = Tool::new(place);
    // its tail, its four short legs
    t.taper(
        &smooth(
            &[
                (-2.2, 0.7),
                (-2.85, 1.25 + 0.5 * b.wag),
                (-3.05, 0.5),
                (-3.25 - 0.3 * b.wag, -0.2),
            ],
            4,
        ),
        0.13 * k,
        0.1 * k,
        HIDE,
    );
    t.dot((-3.27 - 0.32 * b.wag, -0.4), 0.3 * k, HIDE_LO);
    for (i, x) in [-1.75, 1.0, -1.05, 1.62].into_iter().enumerate() {
        let a = 0.6 * b.gait * sin(TAU * (b.step + 0.25 * i as f64));
        let lift = 0.3 * b.gait * cos(TAU * (b.step + 0.25 * i as f64)).max(0.0);
        let foot = (x + 1.2 * a, -2.0 + lift);
        t.taper(
            &[(x, -0.7), foot],
            0.42 * k,
            0.33 * k,
            if i < 2 { HIDE_LO } else { HIDE },
        );
        t.bar(foot.0 - 0.36, foot.1 - 0.24, foot.0 + 0.36, foot.1 + 0.14, TIP);
    }
    // its body: a high shoulder, a round behind
    t.slab(
        &smooth(
            &[
                (-2.3, 0.2),
                (-2.0, 1.1),
                (-1.0, 1.2),
                (0.3, 1.5),
                (1.3, 1.75),
                (2.1, 1.0),
                (2.0, -0.4),
                (0.8, -1.15),
                (-1.0, -1.15),
                (-2.1, -0.75),
                (-2.3, 0.2),
            ],
            4,
        ),
        HIDE,
    );
    t.oval((-1.35, 0.55), 0.52, 0.27, HIDE_HI).flat();
    // its head: horns, ears, a blaze, a muzzle as pink as a peach, a daisy behind the ear
    let h = (2.6, 0.72 - 0.5 * b.tongue - 1.0 * b.sad);
    horn(&mut t, (h.0 - 0.5, h.1 + 0.66), -1.0, 1.15 * k);
    horn(&mut t, (h.0 + 0.3, h.1 + 0.72), 1.0, 1.15 * k);
    t.oval((h.0 - 1.02, h.1 + 0.3 - 0.35 * b.sad), 0.5, 0.25, HIDE_LO);
    t.oval(h, 1.0, 1.05, HIDE);
    t.slab(
        &smooth(
            &[
                (h.0 + 0.1, h.1 + 0.98),
                (h.0 + 0.55, h.1 + 0.3),
                (h.0 + 0.6, h.1 - 0.7),
                (h.0 - 0.1, h.1 - 0.5),
                (h.0 - 0.14, h.1 + 0.35),
                (h.0 + 0.1, h.1 + 0.98),
            ],
            3,
        ),
        HORN,
    )
    .flat();
    t.oval((h.0 + 0.5, h.1 - 0.62), 0.76, 0.54, MUZZLE);
    for d in [-0.22, 0.32] {
        t.oval((h.0 + 0.5 + d, h.1 - 0.5), 0.1, 0.14, TIP).flat();
    }
    t.oval((h.0 - 0.36, h.1 - 0.3), 0.24, 0.15, hex(0xd9708c)).flat();
    eye(&mut t, (h.0 + 0.2, h.1 + 0.36), 0.3, 1.0, b.eye, k);
    daisy(&mut t, (h.0 - 0.72, h.1 + 0.82), 0.36);
    fx.tool(t);
}

/// The tongue of the bull that stands at `at` as `b` says, over whoever stands there: from the chin up past the brow, the
/// horns and all.
fn licks(fx: &mut Fx, at: P3, b: Bull, k: f64) {
    if b.tongue <= 0.03 || k <= 0.03 {
        return;
    }
    let k = BULL * k;
    let mut t = Tool::new(Place::facing((at.0, at.1, MID + 1.1), 0.0).scaled(b.face * k, k));
    let q = (3.32, 0.72 - 0.5 * b.tongue - 1.0 * b.sad - 0.98);
    let out = b.tongue;
    let line = smooth(
        &[
            q,
            (q.0 + 0.95 * out, q.1 - 0.42),
            (q.0 + 1.75 * out, q.1 + lerp(-0.4, 0.55, out)),
            (q.0 + 1.72 * out, q.1 + lerp(-0.4, 2.1, out)),
            (q.0 + 1.95 * out, q.1 + lerp(-0.4, 3.0, out)),
        ],
        5,
    );
    t.taper(&line, 0.36 * k, 0.56 * k, TONGUE);
    let n = line.len();
    t.taper(&line[1..n - 1], 0.05 * k, 0.08 * k, hex(0xd84a72)).flat();
    // it shines
    let wet: Vec<P> = line[2..n - 2].iter().map(|p| (p.0 - 0.2, p.1 + 0.1)).collect();
    t.taper(&wet, 0.03 * k, 0.07 * k, hex(0xffc4d2)).flat();
    fx.tool(t);
}

/// The bull from behind, looking back over its shoulder at the one it loves: the lowest point of its behind at `at`.
#[derive(Clone, Copy)]
struct Seat {
    /// Which side it looks over its shoulder to.
    face: f64,
    /// Its behind goes to the side by so much, its tail the other way.
    wag: f64,
    /// 0 it stands, 1 it sits, its feet out to the sides.
    sits: f64,
    /// How flat it is pressed by its own weight.
    flat: f64,
    eye: Eye,
}

fn behind(fx: &mut Fx, at: P3, roll: f64, wide: f64, b: Seat, k: f64) {
    if k <= 0.03 {
        return;
    }
    let k = BULL * k;
    let mut t = Tool::new(Place::facing(at, roll).scaled(wide * k * (1.0 + 0.2 * b.flat), k * (1.0 - 0.24 * b.flat)));
    let w = 0.5 * b.wag;
    // its head, looking back at whom it loves
    let h = (0.3 * b.face - 0.6 * w, 3.72);
    let f = b.face;
    for d in [-1.0, 1.0] {
        let line: Vec<P> = horn_line((h.0 + 0.45 * d, h.1 + 0.55), d).to_vec();
        t.taper(&line, 0.34 * k, 0.08 * k, HORN);
        let n = line.len();
        t.taper(&line[n - 4..], 0.16 * k, 0.08 * k, TIP).flat();
        t.oval((h.0 + 1.0 * d, h.1 + 0.18), 0.46, 0.22, HIDE_LO);
    }
    t.oval(h, 0.98, 0.95, HIDE);
    t.slab(
        &smooth(
            &[
                (h.0 + 0.05 * f, h.1 + 0.9),
                (h.0 + 0.5 * f, h.1 + 0.3),
                (h.0 + 0.6 * f, h.1 - 0.5),
                (h.0 - 0.02 * f, h.1 - 0.45),
                (h.0 - 0.12 * f, h.1 + 0.3),
                (h.0 + 0.05 * f, h.1 + 0.9),
            ],
            3,
        ),
        HORN,
    )
    .flat();
    t.oval((h.0 + 0.62 * f, h.1 - 0.5), 0.72, 0.5, MUZZLE);
    for d in [0.42, 0.92] {
        t.oval((h.0 + d * f, h.1 - 0.4), 0.1, 0.14, TIP).flat();
    }
    t.oval((h.0 - 0.3 * f, h.1 - 0.22), 0.24, 0.15, hex(0xd9708c)).flat();
    eye(&mut t, (h.0 + 0.2 * f, h.1 + 0.34), 0.3, f, b.eye, k);
    // its hind legs: under it, or out to the sides
    for d in [-1.0, 1.0] {
        let hip = (0.8 * d + w, 0.75);
        let foot = (lerp(0.85, 2.0, b.sits) * d, lerp(-1.0, 0.28, b.sits));
        t.taper(&[hip, foot], 0.42 * k, 0.33 * k, HIDE_LO);
        t.oval((foot.0, foot.1 - 0.06), 0.42, 0.28, TIP);
    }
    // its back, and the behind: two cheeks as round as drums, and the tail between them
    t.slab(
        &smooth(
            &[
                (-1.45 + w, 1.0),
                (-1.42 + 0.7 * w, 2.0),
                (-1.1, 2.95),
                (0.0, 3.25),
                (1.1, 2.95),
                (1.42 + 0.7 * w, 2.0),
                (1.45 + w, 1.0),
                (0.0 + w, 0.7),
                (-1.45 + w, 1.0),
            ],
            4,
        ),
        HIDE,
    );
    for d in [-1.0, 1.0] {
        t.oval((0.74 * d + w, 1.08), 1.02, 1.08, HIDE);
    }
    for d in [-1.0, 1.0] {
        t.oval((0.82 * d + w - 0.12, 1.55), 0.34, 0.18, HIDE_HI).flat();
    }
    t.taper(&[(w, 0.18), (w, 1.0), (w, 1.75)], 0.09 * k, 0.05 * k, HIDE_LO)
        .flat();
    let tail = -1.5 * b.wag;
    let line = smooth(
        &[
            (w, 2.25),
            (w + 0.35 * tail, 2.0),
            (w + 0.85 * tail, 1.35),
            (w + 1.1 * tail, 0.7),
        ],
        5,
    );
    t.taper(&line, 0.15 * k, 0.11 * k, HIDE_LO);
    let end = line[line.len() - 1];
    t.dot((end.0, end.1 - 0.12), 0.32 * k, TIP);
    fx.tool(t);
}

/// Where the bull stops, its middle from the ball it loves: nose to nose.
const NOSE: P = (3.95, -0.62);

fn first_sight(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    fx.no_ring();
    toreador(fx, s);
    let at = mark(s);
    let on = pop(s.on(-3.5, -3.25));
    // it trots in from the side of the page, and stops dead as it sees the horns
    let comes = eio(s.on(-3.6, -1.35));
    let from = if dir > 0.0 { -4.5 } else { s.page.0 + 4.5 };
    let stop = (at.0 - NOSE.0 * dir, at.1 + NOSE.1);
    let trots = s.on(-3.7, -3.5) * (1.0 - s.on(-1.5, -1.3));
    let mut tongue = None;
    if s.b < 0.5 || !worn_by(s) {
        // nobody left to love: it hangs its head, turns round and goes
        let alone = s.b >= 0.5;
        let turned = s.on(1.7, 2.1);
        let edge = if turned < 0.5 { dir } else { -dir } * (2.0 * turned - 1.0).abs().max(0.12);
        let leaves = ei(s.on(2.0, 4.2));
        let lick = if s.b < 0.0 {
            ei(s.on(-0.42, 0.0))
        } else {
            1.0 - ei(s.on(0.22, 0.6))
        };
        let b = Bull {
            face: if alone { edge } else { dir },
            step: 1.5 * s.b,
            gait: if alone { s.on(2.0, 2.3) } else { trots },
            tongue: lick,
            wag: sin(TAU * 1.5 * s.b) * if alone { 0.0 } else { s.on(-1.4, -1.0) },
            sad: if alone {
                eo(s.on(0.8, 1.2))
            } else {
                -0.25 * bump(s.on(-1.3, -0.9))
            },
            eye: if alone { Eye::Shut } else { Eye::Open },
        };
        let hop = 0.28 * (sin(TAU * 1.5 * s.b).abs()) * trots;
        let x = lerp(from, stop.0, comes) - 13.0 * dir * leaves;
        bull(fx, up((x, stop.1 - hop), LOW + 0.2), b, 1.0);
        tongue = Some((up((x, stop.1 - hop), LOW + 0.2), b));
        // it skids to a stop
        fx.dust(
            (stop.0 + 1.2 * dir, stop.1 + 1.7),
            1.3,
            seg(s.since(-1.4), 0.0, 0.5),
            s.seed + 1,
        );
    }
    for (i, b) in [-3.0, -2.5, -2.0, -1.5].into_iter().enumerate() {
        let x = lerp(from, stop.0, eio(seg(b, -3.6, -1.35)));
        fx.dust(
            (x - dir, stop.1 + 1.75),
            0.8,
            seg(s.since(b), 0.0, 0.4),
            s.seed + 2 + i as u64,
        );
    }
    if s.b < 0.0 {
        // it does not know what to make of it: it backs, a little, and holds still
        let shy = 0.45 * eo(s.on(-1.25, -0.95)) * (1.0 - ei(s.on(-0.3, 0.0)));
        let looks = 0.14 * sin(PI * 2.0 * s.b) * s.on(-3.3, -3.1) * (1.0 - s.on(-1.5, -1.3));
        Plays {
            off: (shy * dir, 0.0),
            roll: looks + 0.3 * dir * shy,
            ..Plays::default()
        }
        .wear(fx, s, at, on);
    } else {
        fx.splash(
            up((at.0 - 0.6 * dir, at.1 - 0.6), MID + 0.5),
            Some(-PI / 2.0 + 0.5 * dir),
            s.age,
            0.7,
            9,
            6.0,
            hex(0xbfe6f5),
            s.seed + 7,
        );
    }
    // (while the trap is on its ball that shows the tongue, over the horns it wears)
    if let Some((p, b)) = tongue.filter(|_| s.b < 0.0 || !worn_by(s)) {
        licks(fx, p, b, 1.0);
    }
}

/// The trap is on its ball: the bull stays with it.
fn worn_by(s: &Strike) -> bool {
    s.given.iter().any(|g| g.what == Wear::Left)
}

/// How long the bull sits on the one it loves, seconds, before the ball springs back.
const SAT: f64 = 0.62;

/// What it leaves on a ball: a bull that has fallen in love with it.
fn worn(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Left || w.level != Some(Level::Lv3) {
        return;
    }
    let dir = if w.side == 0 { 1.0 } else { -1.0 };
    let b = w.age / w.beat;
    let on = |b0: f64, b1: f64| seg(b, b0, b1);
    // whoever it loves may be gone before it sat down on it
    let sat = w.ended.filter(|g| w.age - g > 3.4 * w.beat);
    let lost = w.ended.filter(|_| sat.is_none());
    let head = |p: &Plays, k: f64| p.head(w.at, k);
    let pose = |fx: &mut Fx, p: &Plays| {
        fx.pose(
            w.ball,
            Pose {
                off: p.off,
                lift: p.lift,
                roll: p.roll * 180.0 / PI,
                squash: p.flat,
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    };
    if let Some(g) = sat {
        sits_down(fx, w, g, dir);
        return;
    }
    if let Some(g) = lost {
        let u = g / 1.2;
        let sad = Bull {
            face: -dir,
            step: 2.4 * u,
            gait: 1.0,
            tongue: 0.0,
            wag: 0.0,
            sad: 1.0,
            eye: Eye::Shut,
        };
        bull(
            fx,
            up((w.at.0 - (NOSE.0 + 9.0 * ei(u)) * dir, w.at.1 + NOSE.1), LOW + 0.2),
            sad,
            1.0 - ei(seg(u, 0.7, 1.0)),
        );
        return;
    }
    // first it licks it, then it walks round behind it, turning its back on it, and wiggles
    let stop = (w.at.0 - NOSE.0 * dir, w.at.1 + NOSE.1);
    let walks = on(1.15, 2.05);
    let hop = 0.3 * sin(TAU * 1.5 * b).abs() * bump(walks);
    if walks < 0.5 {
        let edge = 1.0 - 0.85 * ei(seg(walks, 0.2, 0.5));
        let b = Bull {
            face: dir * edge,
            step: 1.6 * b,
            gait: seg(walks, 0.0, 0.15),
            tongue: 1.0 - ei(on(0.22, 0.6)),
            wag: sin(TAU * 1.5 * b),
            sad: -0.2 * bump(on(0.6, 1.1)),
            eye: if on(0.62, 0.7) > 0.5 && walks <= 0.0 {
                Eye::Shut
            } else {
                Eye::Open
            },
        };
        if w.age >= 0.5 * w.beat {
            let p = along(stop, (w.at.0, w.at.1 - 1.6), eio(walks));
            bull(fx, up((p.0, p.1 - hop), LOW + 0.2), b, 1.0);
        }
    } else {
        // on every half beat to the other side, a little lower each time; and up it goes to sit down
        let wag = sin(TAU * b + PI / 2.0) * on(2.0, 2.2) * (1.0 - on(3.55, 3.75));
        let low = lerp(0.95, 0.66, on(2.2, 3.5)) + 1.5 * eo(on(3.55, 3.86)) - 1.9 * ei(on(3.86, 4.0));
        let from = along(stop, (w.at.0, w.at.1 - 1.6), eio(walks));
        let p = along(from, (w.at.0, w.at.1 - low), eio(seg(walks, 0.5, 1.0)));
        let seat = Seat {
            face: -dir,
            wag,
            sits: on(3.7, 3.95),
            flat: 0.0,
            eye: Eye::Open,
        };
        let edge = lerp(0.15, 1.0, eo(seg(walks, 0.5, 0.85)));
        behind(fx, up((p.0 + 0.3 * wag, p.1 - hop), LOW + 0.2), 0.0, edge, seat, 1.0);
    }
    let wet = ring(w.age, 3.0, 0.8);
    // it sees what is coming, and makes itself small
    let fears = eo(on(3.5, 3.9));
    let p = Plays {
        off: (0.05 * sin(70.0 * w.t) * fears, 0.0),
        roll: 0.5 * dir * wet + 0.3 * dir * bump(on(0.0, 0.5)),
        flat: 0.2 * bump(on(0.0, 0.45)) - 0.14 * fears,
        ..Plays::default()
    };
    pose(fx, &p);
    horns(fx, head(&p, 1.0), 1.0);
    chin_bell(fx, head(&p, 1.0), 1.0, 0.3 * sin(7.0 * b));
    given_daisy(fx, head(&p, 1.0), 1.0, wet);
    let lick = Bull {
        face: dir,
        step: 0.0,
        gait: 0.0,
        tongue: 1.0 - ei(on(0.22, 0.6)),
        wag: 0.0,
        sad: 0.0,
        eye: Eye::Open,
    };
    licks(fx, up(stop, LOW + 0.2), lick, 1.0);
}

/// The daisy that came off with the tongue, stuck to the enemy's brow.
fn given_daisy(fx: &mut Fx, head: Place, k: f64, wet: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(head);
    daisy(&mut t, (0.42 + 0.1 * wet, 0.86), 0.42);
    fx.tool(t);
}

/// It sits down on the one it loves, `g` seconds ago: only the horns stick out. Then the ball springs back.
fn sits_down(fx: &mut Fx, w: &Worn, g: f64, dir: f64) {
    let there = w.at;
    let down = eo(seg(g, 0.0, 0.05));
    let up_ = seg(g, SAT, 1.16);
    let press = if g < SAT { 1.0 } else { 0.0 };
    let bounce = fade(g, 0.4);
    // whoever is under it: as flat as a coin, and then as tall as an egg
    let p = Plays {
        off: (0.0, 0.62 * press - 0.5 * bump(seg(g, SAT, SAT + 0.3))),
        roll: 0.16 * dir * ring(g - SAT, 3.0, 0.5),
        flat: -0.5 * press + 0.42 * ring(g - SAT + 0.04, 2.6, 0.55),
        ..Plays::default()
    };
    fx.pose(
        w.ball,
        Pose {
            off: p.off,
            squash: p.flat,
            way: PI / 2.0,
            roll: p.roll * 180.0 / PI,
            ..Pose::REST
        },
    );
    if g < SAT {
        fx.cracks((there.0, there.1 + 0.4), 3.3, 9, eo(seg(g, 0.0, 0.12)), 0.8, w.seed);
        // the horns stick out on both sides
        for d in [-1.0, 1.0] {
            let mut t = Tool::new(Place::facing(
                up((there.0 + 1.05 * d, there.1 + 0.72), MID + 0.4),
                0.9 * d,
            ));
            horn(&mut t, (0.0, 0.0), d, 1.0);
            fx.tool(t);
        }
        let mut t = Tool::new(Place::facing(up((there.0 - 1.9 * dir, there.1 + 1.1), MID + 0.4), 0.0));
        daisy(&mut t, (0.0, 0.0), 0.42);
        fx.tool(t);
    } else {
        horns(fx, p.head(there, 1.0), 1.0);
        given_daisy(fx, p.head(there, 1.0), 1.0, 0.0);
    }
    let rises = 1.2 * up_ + 12.5 * up_ * up_;
    let seat = Seat {
        face: -dir,
        wag: 0.22 * ring(g, 3.0, 0.5),
        sits: 1.0,
        flat: (0.55 * press + 0.75 * bounce).min(1.2) - 0.6 * bump(seg(up_, 0.0, 0.4)),
        eye: if g < SAT - 0.12 { Eye::Shut } else { Eye::Wide },
    };
    behind(
        fx,
        up(
            (there.0 + 2.2 * dir * -up_, there.1 + lerp(-0.2, 0.72, down) - rises),
            MID + 1.2 + 3.0 * up_,
        ),
        -1.3 * dir * up_ * up_,
        1.0,
        seat,
        1.0,
    );
    fx.dust((there.0, there.1 + 0.9), 3.6, seg(g, 0.0, 0.55), w.seed);
    fx.dust((there.0, there.1 + 0.6), 2.2, seg(g, SAT, SAT + 0.4), w.seed + 1);
}

/// What stays of it: the page is pressed in where it sat, two round prints and the cracks round them, and a daisy.
fn sat_here(fx: &mut Fx, s: &Strike) {
    let sat = (s.given.iter()).find_map(|g| Some((g.at, g.ended.filter(|e| g.age - e > 3.4 * s.beat)?)));
    let Some((at, g)) = sat.filter(|&(_, g)| g > 0.0) else {
        return;
    };
    let a = eo(seg(g, 0.0, 0.1));
    for d in [-1.0, 1.0] {
        fx.paper()
            .oval((at.0 + 0.95 * d, at.1 + 0.25), 1.35, 1.6, 0.0, hex(0x5b4256), 0.34 * a);
    }
    fx.cracks((at.0, at.1 + 0.4), 3.3, 9, 1.0, 0.62 * a, s.seed);
    let c = (at.0 - 2.3 * s.dir(), at.1 + 1.6);
    for i in 0..6 {
        fx.paper().disc(polar(c, TAU * f64::from(i) / 6.0, 0.26), 0.24, INK, a);
    }
    for i in 0..6 {
        fx.paper()
            .disc(polar(c, TAU * f64::from(i) / 6.0, 0.26), 0.18, WHITE, a);
    }
    fx.paper().disc(c, 0.17, GOLD, a);
}

// ---- THE ROSE

/// The wine of its petals from their dark throat to the shine on a lip, as in Boxing, a shade brighter.
const PETAL: [Col; 6] = [
    hex(0x3a0620),
    hex(0x660c33),
    hex(0x971243),
    hex(0xc41d52),
    hex(0xe93f6d),
    hex(0xff86a0),
];

/// How far the rose reaches from its middle, balls: all of the picture's width.
const ROSE: f64 = 6.3;
/// Its rings from the outside in: how far each reaches (a share of the whole), how many petals it has, where its first one
/// is; shut in the bud, and open.
const BUD: [(f64, i32, f64); 5] = [
    (0.50, 3, 0.5),
    (0.44, 3, 1.5),
    (0.37, 3, 0.2),
    (0.29, 3, 1.2),
    (0.2, 3, 0.3),
];
const OPEN: [(f64, i32, f64); 5] = [
    (1.0, 6, 0.30),
    (0.85, 6, 0.82),
    (0.70, 5, 0.35),
    (0.555, 5, 0.98),
    (0.42, 4, 0.50),
];

/// A petal's outline round the middle of the rose: it points at `a`, reaches `r`, is `half` wide to each side (radians) of
/// which it fills `wide`, and starts `from` the middle. Round, with a small point in its middle, and no two alike.
fn petal(a: f64, r: f64, half: f64, wide: f64, from: f64, i: i32) -> Vec<P> {
    const N: i32 = 9;
    let mut out: Vec<P> = (-N..=N)
        .map(|j| {
            let t = f64::from(j) / f64::from(N);
            let b = t.abs();
            let point = (1.0 - (t / 0.24) * (t / 0.24)).max(0.0);
            let k = (1.0 - 0.27 * b * b * b) * (1.0 + 0.03 * sin(5.0 * t + 1.7 * f64::from(i))) + 0.05 * point;
            polar((0.0, 0.0), a + half * wide * t, r * k)
        })
        .collect();
    for s in [0.5, -0.5] {
        out.push(polar((0.0, 0.0), a + half * s, from));
    }
    out
}

/// The rose round `at`, `open` from a tight bud (0) to full bloom (1), `size` of its own, turned by `roll`; its leaves as
/// far out as `leaves` says (0 to 1).
fn rose(fx: &mut Fx, at: P3, open: f64, size: f64, roll: f64, leaves: f64) {
    if size <= 0.03 {
        return;
    }
    let r0 = ROSE * size;
    let mut t = Tool::new(Place::facing(at, roll));
    for a in [2.62, -0.62, -2.2] {
        let long = r0 * lerp(0.5, 1.2, leaves);
        if leaves > 0.03 {
            let q = |u: f64, v: f64| {
                let p = polar((0.0, 0.0), a, u * long);
                polar(p, a + PI / 2.0, v * long)
            };
            t.slab(
                &smooth(
                    &[
                        q(0.4, 0.0),
                        q(0.62, 0.21),
                        q(0.86, 0.15),
                        q(1.0, 0.0),
                        q(0.86, -0.15),
                        q(0.62, -0.21),
                        q(0.4, 0.0),
                    ],
                    3,
                ),
                LEAF,
            );
            t.slab(
                &smooth(
                    &[
                        q(0.4, 0.0),
                        q(0.62, -0.2),
                        q(0.86, -0.14),
                        q(1.0, 0.0),
                        q(0.7, 0.0),
                        q(0.4, 0.0),
                    ],
                    3,
                ),
                mix(LEAF, LEAF_LO, 0.55),
            )
            .flat();
            t.taper(&[q(0.45, 0.0), q(0.95, 0.0)], 0.07, 0.03, LEAF_LO).flat();
        }
    }
    for li in 0..5usize {
        // (the outer rings are ahead of the inner ones)
        let o = (open * 1.24 - 0.06 * li as f64).clamp(0.0, 1.12);
        let (shut, wide) = (BUD[li], OPEN[li]);
        let (n, half) = if o > 0.3 {
            (wide.1, PI / f64::from(wide.1) * 1.45)
        } else {
            (shut.1, PI / f64::from(shut.1) * 1.45)
        };
        let r = r0 * lerp(shut.0, wide.0, o);
        let turn = wide.2 - 1.1 * (1.0 - o.min(1.0)) + if o > 0.3 { 0.0 } else { shut.2 };
        let from = r0 * lerp(0.03, 0.17, o);
        // the ones at the back first: each lies on the one behind it
        let mut order: Vec<i32> = (0..n).collect();
        let a = |i: i32| turn + TAU * f64::from(i) / f64::from(n);
        order.sort_by(|&p, &q| sin(a(q)).total_cmp(&sin(a(p))));
        for i in order {
            let a = a(i);
            let who = i + 7 * li as i32;
            // lit from the upper left
            let lit = 0.5 * (cos(a - 2.35) + 1.0);
            let b = ((1.0 + 2.1 * lit) as usize + usize::from(li == 4)).min(3);
            let edge = 0.035 * r0.min(6.3);
            t.slab(&petal(a, r + 0.09, half, 1.05, from, who), PETAL[0]).flat();
            t.slab(
                &petal(a, r, half, 0.985, from, who),
                if lit > 0.55 { GOLD } else { GOLD_LO },
            )
            .flat();
            let r = r - 0.62 * edge;
            t.slab(&petal(a, r, half, 0.945, from, who), PETAL[(b + 1).min(5)])
                .flat();
            let r = r - 0.085 * r - 0.02;
            t.slab(&petal(a, r, half, 0.88, from, who), PETAL[b]).flat();
            t.slab(&petal(a, 0.70 * r, half, 0.68, from, who), PETAL[b.saturating_sub(1)])
                .flat();
            t.slab(&petal(a, 0.52 * r, half, 0.52, from, who), PETAL[b.saturating_sub(2)])
                .flat();
        }
    }
    // the throat whoever is in it sits in
    let throat = r0 * lerp(0.03, 0.235, open.min(1.0));
    t.dot((0.0, 0.0), throat, PETAL[1]).flat();
    t.dot((0.03 * r0, -0.03 * r0), 0.86 * throat, PETAL[0]).flat();
    fx.tool(t);
}

/// The small petals curled up round whoever sits in its heart: the two `behind` the ball, or the three before it, over its
/// lower rim. `open` as the rose.
fn cup(fx: &mut Fx, at: P3, open: f64, behind: bool) {
    if open <= 0.3 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.0).scaled(open, open));
    // (a petal's lip is its inner edge: round, and bent in over the ball; its corners run out thin)
    let lip = |a: f64, half: f64, inner: f64, outer: f64| -> Vec<P> {
        const N: i32 = 8;
        let side = |near: bool, i: i32| {
            let v = f64::from(i) / f64::from(N);
            let bent = 0.2 * v * v * v.abs();
            let far = outer * (1.0 - bent);
            let r = if near {
                (inner * (1.0 + bent)).min(far - 0.03)
            } else {
                far
            };
            polar((0.0, 0.0), a + half * v, r)
        };
        let mut line: Vec<P> = (-N..=N).map(|i| side(true, i)).collect();
        line.extend((-N..=N).rev().map(|i| side(false, i)));
        line
    };
    let all: &[(f64, f64, usize)] = if behind {
        &[(0.5, 0.8, 2), (2.64, 0.8, 4), (1.57, 0.7, 3)]
    } else {
        &[(-0.5, 0.74, 2), (-2.64, 0.74, 4), (-1.57, 0.8, 3)]
    };
    for &(a, half, b) in all {
        let (inner, outer) = (0.95, 1.9);
        t.slab(&lip(a, 1.07 * half, inner - 0.09, outer + 0.09), PETAL[0])
            .flat();
        t.slab(&lip(a, half, inner, outer), GOLD).flat();
        t.slab(&lip(a, 0.95 * half, inner + 0.13, outer - 0.03), PETAL[(b + 1).min(5)])
            .flat();
        t.slab(&lip(a, 0.86 * half, inner + 0.32, outer - 0.06), PETAL[b])
            .flat();
        t.slab(&lip(a, 0.72 * half, inner + 0.56, outer - 0.09), PETAL[b - 1])
            .flat();
    }
    fx.tool(t);
}

/// The cape seen from above, spread out flat round `at`: `r` out, turned by `turn`, its folds wound up by `wound` (radians),
/// `lump` how far somebody's head stands up in its middle; tipped by `tip` (1 flat, 0 on its edge).
#[allow(clippy::too_many_arguments)] // a cloth's own numbers
fn cloth(fx: &mut Fx, at: P3, r: f64, turn: f64, wound: f64, lump: f64, tip: f64, lie: f64) {
    if r <= 0.1 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, lie).scaled(1.0, tip));
    const N: i32 = 48;
    // a square with round corners, its hem in waves
    let edge = |a: f64, less: f64| {
        let b = a - turn;
        let far = (r - less) * (0.94 + 0.09 * cos(4.0 * b)) * (1.0 + 0.045 * sin(12.0 * b + 3.0 * turn));
        polar((0.0, 0.0), a, far)
    };
    let whole = |less: f64| -> Vec<P> { (0..N).map(|i| edge(TAU * f64::from(i) / f64::from(N), less)).collect() };
    t.slab(&whole(0.0), GOLD);
    t.slab(&whole(0.055 * r + 0.08), WINE).flat();
    for i in 0..12 {
        let a = turn + TAU * f64::from(i) / 12.0;
        let line: Vec<P> = (0..=6)
            .map(|j| {
                let u = lerp(0.16, 0.86, f64::from(j) / 6.0);
                let a = a - wound * (1.0 - u);
                polar((0.0, 0.0), a, u * dist((0.0, 0.0), edge(a, 0.0)))
            })
            .collect();
        let (col, w) = if i % 2 == 0 { (WINE_LO, 0.055) } else { (WINE_HI, 0.035) };
        t.taper(&line, 0.012 * r, w * r, col).flat();
    }
    if lump > 0.03 {
        t.dot((0.0, 0.0), 1.22 * lump, WINE);
        t.oval((-0.35, 0.4), 0.42 * lump, 0.24 * lump, WINE_HI).flat();
    }
    fx.tool(t);
}

/// The whirl of the cape round the toreador: how far it reaches on each beat, balls.
fn whirls(s: &Strike) -> f64 {
    1.7 * pop(s.on(-4.0, -3.7)) + 1.1 * pop(s.on(-3.5, -3.2)) + 1.5 * pop(s.on(-3.0, -2.7))
}

fn the_rose(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    fx.no_ring();
    toreador(fx, s);
    let at = mark(s);
    // the room holds its breath with it
    fx.dim(0.4 * eio(s.on(-2.6, -0.9)) * (1.0 - eio(s.on(0.2, 2.6))));
    const OPENS: f64 = -0.3;
    if s.b < OPENS {
        let on = pop(s.on(-3.4, -3.15));
        let flies = s.on(-2.5, -1.9);
        let spun = s.on(-1.75, -1.0);
        let turn = dir * (6.0 * (s.b + 4.0) + 2.2 * (s.b + 4.0) * (s.b + 4.0) * 0.5);
        if flies <= 0.0 {
            // round and round him, wider on every beat
            cloth(fx, up(s.me, LOW), whirls(s), turn, -1.1 * dir, 0.0, 1.0, 0.0);
        } else if spun < 1.0 {
            // over it goes, falls on the enemy, and is spun up
            let p = along(s.me, at, eio(flies));
            let tip = 1.0 - 0.45 * bump(flies);
            let r = lerp(whirls(s).max(4.3), 0.52 * ROSE, ei(spun)) * (1.0 + 0.06 * ring(s.since(-1.9), 3.0, 0.4));
            cloth(
                fx,
                up((p.0, p.1 - 1.6 * bump(flies)), MID + 0.9 + 3.6 * bump(flies)),
                r,
                turn + dir * 9.0 * spun * spun,
                dir * lerp(-1.1, 0.0, flies) + dir * 2.6 * eo(spun),
                eo(s.on(-1.95, -1.75)) * (1.0 - spun),
                tip,
                0.35 * dir * bump(flies),
            );
            fx.dust(at, 4.6, seg(s.since(-1.9), 0.0, 0.5), s.seed);
        }
        // silence: only the tips of two horns, and they tremble
        let shakes = 0.09 * sin(s.t * 60.0) * (bump(s.on(-0.85, -0.6)) + bump(s.on(-0.6, -0.36)));
        if spun > 0.72 {
            let k = eo(seg(spun, 0.72, 1.0));
            let holds = 1.0 + 0.035 * sin(TAU * s.b) * k;
            rose(
                fx,
                up((at.0 + shakes, at.1), MID + 1.2),
                0.0,
                holds * lerp(1.06, 1.0, k),
                dir * 1.4 * (1.0 - k),
                0.0,
            );
        }
        let covered = s.on(-1.95, -1.8);
        let who = Plays {
            off: (shakes, 0.0),
            roll: 5.0 * shakes
                + if covered <= 0.0 {
                    0.14 * sin(PI * 2.0 * s.b)
                } else {
                    dir * 0.5 * bump(spun)
                },
            ..Plays::default()
        };
        if covered <= 0.0 {
            who.wear(fx, s, at, on);
        } else {
            who.ball(fx, s, at);
            // (its ribbon and its ears are under the cloth)
            let mut t = Tool::new(Place::facing(up((at.0 + shakes, at.1), MID + 2.0), who.roll));
            for d in [-1.0, 1.0] {
                horn(&mut t, (0.42 * d, 0.32), d, 0.95);
            }
            fx.tool(t);
        }
        return;
    }
    // it is open on the one, and a hair more: then it breathes out
    let blooms = pop(s.on(OPENS, 0.0));
    let shut = ei(s.on(2.45, 2.85));
    let open = blooms * (1.0 - shut);
    let gone = ei(s.on(3.15, 3.6));
    let breath = 1.0 + 0.035 * ring(s.now, 1.3, 1.6);
    let swallowed = shut > 0.75 && s.b < 2.95;
    rose(
        fx,
        up(at, if swallowed { MID + 1.2 } else { LOW }),
        open,
        breath * (1.0 - gone) * (1.0 + 0.12 * bump(s.on(2.85, 3.1))),
        dir * 0.1 * (1.0 - blooms.min(1.0)) + dir * 2.6 * gone,
        open.min(1.0),
    );
    for i in 0..16u64 {
        let u = seg(s.now, 0.0, 1.2 + 0.7 * rnd(s.seed, i));
        if u > 0.0 && u < 1.0 {
            let a = TAU * i as f64 / 16.0 + 0.5 * rnd(s.seed, 30 + i);
            let p = polar(at, a, ROSE * (0.82 + (0.24 + 0.3 * rnd(s.seed, 60 + i)) * eo(u)));
            loose_petal(
                fx,
                up((p.0, p.1 + 1.6 * u * u), MID + 0.8),
                a + 5.0 * u * rnd2(s.seed, 90 + i),
                0.95 * (1.0 - ei(u)),
                i,
            );
        }
    }
    if !swallowed {
        cup(fx, up(at, LOW), eo(s.on(OPENS, 0.0)) * (1.0 - shut), true);
    }
    let there = stands(s, at);
    if there {
        let spat = s.on(2.95, 3.55);
        let k = if spat > 0.0 { 1.0 } else { 1.0 - shut };
        let glad = s.on(OPENS, 0.0);
        let thud = s.since(3.55);
        let who = Plays {
            off: (0.0, -3.3 * bump(spat)),
            lift: 3.0 * bump(spat),
            roll: 0.13 * sin(PI * s.b) * s.on(0.5, 1.0) * (1.0 - shut) + dir * TAU * eio(spat),
            flat: 0.16 * fade(s.now, 0.5) - 0.34 * fade(thud, 0.3) + 0.14 * bump(spat),
        };
        // (it comes up out of the heart as that opens)
        if let Some(i) = ball_at(s, at).filter(|_| s.b < -0.05) {
            let size = lerp(0.45, 1.0, eo(s.on(OPENS, -0.05)));
            fx.pose(i, Pose { size, ..Pose::REST });
        }
        if k > 0.05 {
            who.wear(fx, s, at, lerp(0.8, 1.0, glad) * (1.0 - ei(s.on(3.7, 4.0))));
        }
        fx.dust((at.0, at.1 + 0.9), 1.8, seg(thud, 0.0, 0.45), s.seed + 4);
        cup(fx, up(at, MID + 0.9), eo(glad) * (1.0 - shut), false);
    } else {
        // the horns are all that is left in its heart; it spits them out as well
        let spat = s.on(2.95, 3.55);
        let since = seg(s.b, pops(s, at).unwrap_or(0.0), pops(s, at).unwrap_or(0.0) + 0.9);
        let p = (at.0, at.1 + 0.25 - 2.0 * bump(since) - 3.2 * bump(spat));
        let hidden = shut > 0.75 && spat <= 0.0;
        if !hidden {
            horns(
                fx,
                Place::facing(up(p, MID + 1.0), 0.2 + dir * TAU * (eio(since) + eio(spat))),
                1.0 - ei(s.on(3.6, 3.95)),
            );
        }
        cup(fx, up(at, MID + 0.9), 1.0 - shut, false);
    }
}

/// A petal that has come off, its middle at `at`.
fn loose_petal(fx: &mut Fx, at: P3, roll: f64, k: f64, i: u64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let line = [
        (-0.62, 0.0),
        (-0.2, 0.42),
        (0.34, 0.4),
        (0.62, 0.06),
        (0.4, -0.36),
        (-0.16, -0.38),
        (-0.62, 0.0),
    ];
    let col = PETAL[3 + (i % 2) as usize];
    t.slab(&smooth(&line, 3), col);
    t.taper(&[(0.34, 0.38), (0.6, 0.06), (0.4, -0.34)], 0.08 * k, 0.08 * k, GOLD)
        .flat();
    fx.tool(t);
}

/// What stays of it: petals, lying where they fell.
fn petals_left(fx: &mut Fx, s: &Strike) {
    let at = mark(s);
    for i in 0..13u64 {
        let u = seg(s.now, 1.1 + 0.6 * rnd(s.seed, i), 1.5 + 0.7 * rnd(s.seed, i));
        if u <= 0.0 {
            continue;
        }
        let a = TAU * i as f64 / 13.0 + 0.9 * rnd2(s.seed, 30 + i);
        let p = polar(at, a, 2.1 + 3.7 * rnd(s.seed, 60 + i));
        let turn = TAU * rnd(s.seed, 90 + i);
        let r = 0.44 * (0.8 + 0.4 * rnd(s.seed, 120 + i));
        let line = |k: f64| -> Vec<P> {
            [
                (-1.3, 0.0),
                (-0.4, 0.9),
                (0.7, 0.82),
                (1.25, 0.1),
                (0.8, -0.75),
                (-0.35, -0.8),
            ]
            .iter()
            .map(|q: &P| (r * k * q.0, r * k * q.1))
            .map(|q| {
                (
                    p.0 + q.0 * cos(turn) - q.1 * sin(turn),
                    p.1 + q.0 * sin(turn) + q.1 * cos(turn),
                )
            })
            .collect()
        };
        fx.paper()
            .poly(&line(1.18), PETAL[0], u)
            .poly(&line(1.0), GOLD_LO, u)
            .poly(&line(0.82), PETAL[2 + (i % 2) as usize], u);
    }
}
