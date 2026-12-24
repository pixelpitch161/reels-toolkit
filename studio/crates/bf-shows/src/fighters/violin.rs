//! VIOLIN's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Bow blade (curve, plain hit): the bow arc.
//! - LV2, PIZZICATO (fan): five plucked notes in a fan.
//! - LV3, TREMOLO (3 shots): three quick bow strokes.
//! - LOW, SCREECH (wave): a screech across the enemy side.
//!
//! In Boxing the ring is its violin: it bows the ropes, lets them fire it, saws at them and makes all four scream. Here one
//! bow does everything. What is drawn:
//!
//! - Ordinary: it salutes with the bow and throws it like a sabre; a moment after the clean cut the ball notices what it is:
//!   a watermelon in two halves, an egg that fries on the page with the ball for its yolk, or an orange, peeled in one long
//!   curl.
//!   They take turns, and snap shut again; of a ball that is gone the rind stays on the mat.
//! - PIZZICATO, taken at its word: pizza. In a baker's hat it cuts one with the bow, four times right through; the slices are
//!   flicked up, hang on strings of cheese, are plucked off them, and land on the enemies' faces, point down.
//! - TREMOLO: it saws to and fro on the enemy until it smokes, sparks and burns, and toasts a fat marshmallow in the fire:
//!   white, golden, brown, and then that burns too.
//! - SCREECH: all its own balls put on ear defenders; a bow comes in slantwise, stands up as high as the page and is scraped
//!   over the staves: their lines go wild, the enemies huddle together, all glass cracks, and whoever it goes over, his hair
//!   stands on end; one of them has ear defenders too, half a beat too late.

use bf_barfight::page::PAGE_H;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, LOW, MID, On, P3, Place, Pose, SILVER, SMOKE, Shot, Show, Strike, Tool,
    WHITE, blob, hex, jolt, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(bow_blade).hit(CUT),
    lv2: Act::new(pizzicato).marks(greasy).hit(Hit::SOFT),
    lv3: Act::new(tremolo).marks(burnt).hit(RUB),
    low: Act::new(screech).marks(jangled).hit(CRAZE),
    wears: None,
};

/// A clean cut: the slash is its light, and nothing is smashed.
const CUT: Hit = Hit {
    star: 0.0,
    chips: 0.4,
    dust: 0.0,
    ..Hit::FULL
};

/// A stroke that rubs: sparks and smoke, and no dust.
const RUB: Hit = Hit {
    chips: 0.3,
    dust: 0.0,
    ..Hit::FULL
};

/// Glass that cracks from a noise.
const CRAZE: Hit = Hit {
    star: 0.0,
    dust: 0.0,
    ..Hit::FULL
};

const WOOD: Col = hex(0xc25a2c);
const HAIR: Col = hex(0xfbf3df);
const EBONY: Col = hex(0x3a3244);
const PEARL: Col = hex(0xd8f0ff);
const VIOLET: Col = hex(0xb062ff);
const LILAC: Col = hex(0xe2c4ff);
/// Printer's ink, wet.
const WET: Col = hex(0x2c2340);
/// Fire, from its edge to its heart.
const FIRE: [Col; 3] = [hex(0xf0601c), hex(0xffbe2e), hex(0xfff6cc)];

// ---- the bow

/// How it is held: how long it is, how many times as thick as a real one, which side its hair is on (1: the right of the
/// way its tip points, -1: the left), how far its stick is bent away from the hair, and what its grip is wound with. (The
/// VIOLA eats with two of them.)
#[derive(Clone, Copy)]
pub(super) struct Bow {
    pub(super) long: f64,
    pub(super) k: f64,
    pub(super) hair: f64,
    pub(super) bend: f64,
    pub(super) grip: Col,
}

/// The bow it fights with.
const BOW: Bow = Bow {
    long: 4.8,
    k: 1.0,
    hair: 1.0,
    bend: 0.0,
    grip: VIOLET,
};

/// The bow with its middle at `at`, its tip pointing at `way`: a polished stick, a broad ribbon of white hair, the black
/// frog with its pearl eye, the pale head.
pub(super) fn bow(fx: &mut Fx, at: P3, way: f64, b: Bow) {
    let (k, from, to) = (b.k, -0.5 * b.long, 0.5 * b.long);
    let mut t = Tool::new(Place::facing(at, way).scaled(1.0, b.hair));
    let arch = |x: f64, y: f64| (x, y + b.bend * (1.0 - (2.0 * x / b.long) * (2.0 * x / b.long)));
    t.taper(
        &[(from + 0.4 * k, -0.33 * k), (to - 0.1 * k, -0.33 * k)],
        0.14 * k,
        0.13 * k,
        HAIR,
    );
    let stick: Vec<P> = (0..=10)
        .map(|i| arch(lerp(from, to, f64::from(i) / 10.0), 0.12 * k))
        .collect();
    t.taper(&stick, 0.17 * k, 0.12 * k, WOOD).metal();
    // the grip, wound in its own colour
    t.taper(
        &[arch(from + 0.62 * k, 0.12 * k), arch(from + 1.05 * k, 0.12 * k)],
        0.19 * k,
        0.19 * k,
        b.grip,
    );
    // the head
    t.slab(
        &[
            (to - 0.34 * k, 0.26 * k),
            (to + 0.16 * k, 0.24 * k),
            (to + 0.06 * k, -0.5 * k),
            (to - 0.2 * k, -0.48 * k),
        ],
        HAIR,
    );
    // the frog, its eye, its button
    t.bar(from + 0.02 * k, -0.52 * k, from + 0.66 * k, 0.22 * k, EBONY)
        .dot((from + 0.34 * k, -0.2 * k), 0.13 * k, PEARL)
        .bar(from - 0.24 * k, 0.0, from + 0.02 * k, 0.26 * k, SILVER)
        .metal();
    fx.tool(t);
}

// ---- Bow blade: a salute, a throw, a clean cut

/// How far before the ball the arm that swings the bow would stand, and how far the bow's middle is from it.
const ARM: (f64, f64) = (3.3, 2.5);

fn bow_blade(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    // the side it is swung from: so that it is laid back towards the page's middle, where it is seen
    let hand = if s.me.1 < s.page.1 / 2.0 { s.dir() } else { -s.dir() };
    if shot.gone < 0.0 {
        salute(fx, s, shot, hand);
        return;
    }
    let (touch, way) = shot.at(1.0);
    let hit = s.blows.first();
    let c = hit.map_or(off(touch, way, 0.25, 0.0), |b| b.at);
    // it swings round a point before the ball, aslant, through the ball's middle
    let slant = way - 0.5 * hand;
    let arm = polar(c, slant, -ARM.0);
    let age = shot.age;
    let start = slant - 1.5 * hand;
    if age < 0.0 {
        // thrown like a sabre, it whirls over the page; at the end it is swung as if by a hand
        let whirl = ((start - s.way) * hand).rem_euclid(TAU) + 2.0 * TAU;
        let swing = seg(age, -0.2, 0.0);
        let turned = if swing <= 0.0 {
            s.way + hand * whirl * seg(age, -shot.age + shot.gone, 0.0).max(shot.u)
        } else {
            start
        };
        let turned = if swing > 0.0 {
            lerp(start, slant + 0.42 * hand, ei(swing).max(0.4 * swing))
        } else {
            turned
        };
        let k = eio(seg(age, -0.32, -0.12));
        let at = along(shot.head, polar(arm, turned, ARM.1), k);
        let h = MID + 0.7 + 2.0 * bump(shot.u);
        // both its ends draw a crescent
        if swing <= 0.0 {
            for side in [0.0, PI] {
                let a = turned + side;
                fx.blade(
                    up(at, h - 0.1),
                    2.15,
                    a - 1.5 * hand,
                    a - 0.08 * hand,
                    0.55,
                    VIOLET,
                    0.85,
                );
            }
        } else {
            fx.blade(up(arm, LOW), ARM.0 + 0.4, start, turned, 1.3, VIOLET, 1.0);
        }
        fx.pool(at, 2.6, VIOLET, 0.35);
        bow(fx, up(at, h), turned, Bow { hair: hand, ..BOW });
        return;
    }
    // the cut: the crescent it leaves lies under the ball, the bow stands past it
    let through = eo(seg(age, 0.0, 0.22));
    let turned = slant + (0.42 + 0.95 * through) * hand;
    let a = 1.0 - seg(s.now, 0.16, 0.42);
    fx.blade(
        up(arm, LOW),
        ARM.0 + 0.4,
        start + 0.9 * hand * seg(s.now, 0.12, 0.42),
        slant + (0.5 + 0.8 * through) * hand,
        1.5 * (0.4 + 0.6 * a),
        VIOLET,
        a,
    );
    // home it goes, twice round, and back into the glass
    let home = seg(s.b, 0.75, 2.0);
    let from = polar(arm, turned, ARM.1);
    let at = off(
        along(from, s.me, eio(home)),
        slant,
        -0.8 * bump(home),
        hand * 1.2 * bump(home),
    );
    let k = 1.0 - ei(seg(home, 0.8, 1.0));
    if k > 0.05 {
        let spun = turned - hand * 2.0 * TAU * eio(home);
        let h = MID + 0.7 + 3.0 * bump(home);
        if (0.1..0.9).contains(&home) {
            for side in [0.0, PI] {
                let a = spun + side;
                fx.blade(
                    up(at, h - 0.1),
                    2.0 * k,
                    a + 1.2 * hand,
                    a + 0.08 * hand,
                    0.4,
                    VIOLET,
                    0.6,
                );
            }
        }
        let b = Bow {
            long: BOW.long * k,
            k: BOW.k * k.max(0.5),
            hair: hand,
            bend: 0.14 * ring(age, 7.0, 0.5),
            ..BOW
        };
        bow(fx, up(at, h), spun, b);
    }
    let back = s.since(2.0);
    fx.pose(
        s.who,
        Pose {
            size: 1.0 + 0.12 * fade(back, 0.25),
            roll: 14.0 * ring(back, 3.0, 0.5),
            ..Pose::REST
        },
    );
    // the page is cut with it
    let edge = slant + PI / 2.0;
    let open = eo(seg(age, 0.0, 0.1)) * (1.0 - s.on(2.2, 3.4));
    let long = if shot.on == On::Note { 1.9 } else { 3.2 };
    slit(fx, c, edge, long, 0.075 * open);
    if let Some(b) = hit.filter(|b| !b.shielded && (b.popped || !b.shell)) {
        notices(fx, s, b, edge);
    }
}

/// The wind-up: the bow is drawn out of the glass and stands upright, a glint runs up it; then it is laid back over the
/// shoulder, trembles, and is thrown with a swing right round the ball.
fn salute(fx: &mut Fx, s: &Strike, shot: &Shot, hand: f64) {
    let leaves = s.b - shot.gone / s.beat;
    let out = eo(s.on(-4.0, -3.62));
    let back = s.way + PI - 0.75 * hand;
    let lay = eio(s.on(-3.45, -3.05));
    let swing = ei(s.on(leaves - 0.3, leaves));
    let still = s.on(leaves - 0.8, leaves - 0.3) * (1.0 - swing);
    let up_ = -PI / 2.0;
    let turned = turn(up_, back, lay) + hand * (PI - 0.75) * swing + 0.05 * still * sin(s.t * 75.0);
    // (upright beside the ball, all of it on the page; then round it)
    let beside = (
        s.me.0 + 1.35 * s.dir() * out,
        (s.me.1 - 0.2 - 0.9 * out).max(0.5 * BOW.long + 0.5),
    );
    let round = polar(s.me, turned, 3.0);
    let at = along(beside, round, lay);
    if swing > 0.0 {
        let a = back + hand * (PI - 0.75) * swing;
        fx.blade(up(s.me, MID + 0.4), 4.0, back, a, 1.2, VIOLET, 1.0);
    }
    bow(
        fx,
        up(at, MID + 0.8),
        turned,
        Bow {
            long: BOW.long * lerp(0.35, 1.0, out),
            hair: hand,
            ..BOW
        },
    );
    // the glint at its point, on the eighth
    let glint = s.since(-3.5);
    let point = polar(at, turned, 0.5 * BOW.long);
    fx.star(up(point, MID + 1.6), 1.15, WHITE, glint, s.seed);
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, -0.22 * lay * (1.0 - swing) + 0.3 * swing),
            roll: hand * (-12.0 * lay + 30.0 * swing),
            size: 1.0 + 0.06 * out,
            ..Pose::REST
        },
    );
}

/// A cut through the paper at `c` along the angle `edge`, `long` to each side and `wide` open in its middle.
fn slit(fx: &mut Fx, c: P, edge: f64, long: f64, wide: f64) {
    if wide <= 0.005 {
        return;
    }
    let lens = |k: f64, by: f64| -> Vec<P> {
        let side = |v: f64| {
            move |i: i32| {
                let x = f64::from(i) / 8.0;
                off(c, edge, x * long, by + v * k * (1.0 - x * x))
            }
        };
        (-8..=8).map(side(1.0)).chain((-8..=8).rev().map(side(-1.0))).collect()
    };
    fx.paper()
        .poly(&lens(wide + 0.09, 0.0), WHITE, 0.9)
        .poly(&lens(wide, 0.0), hex(0x1c1018), 1.0);
}

/// When the cut ball falls open and when it is shut again, in beats after the hit.
const OPENS: f64 = 0.42;
const SHUTS: f64 = 1.85;

/// How big a melon is in balls, how far its halves lie apart, how far each has rolled over to show its flesh, and how big
/// the ball that sits between them is meanwhile, like the stone in the fruit: its instrument is seen all the time.
const MELON: f64 = 1.36;
const APART: f64 = 0.6;
const ROLLED: f64 = 0.56;
const STONE: f64 = 0.8;

/// A ball that has fallen open: its middle, the angle of the cut, the colour of its glass; how long it has been open
/// (seconds) and how far it is (1 all the way, a little more as it falls); whether the ball itself is gone, so that nothing
/// but its rind is left on the mat, and how much of that is still there.
struct Cut {
    c: P,
    edge: f64,
    skin: Col,
    falls: f64,
    open: f64,
    bare: bool,
    left: f64,
    seed: u64,
}

/// The ball as it notices: a bright line across the glass first; then it turns out what it is. A melon, an egg, an orange, in
/// turn: it lies there open, whatever else strikes it, and snaps shut again. If the ball is gone, what it was in stays on
/// its mat for a while.
fn notices(fx: &mut Fx, s: &Strike, b: &Blow, edge: f64) {
    let gone = (s.blows.iter()).find(|x| x.ball == b.ball && x.popped && x.landed());
    let at = if gone.is_some() { (0.0, 0.0) } else { shaken(s, b.ball) };
    let c = (b.at.0 + at.0, b.at.1 + at.1);
    let mut cut = Cut {
        c,
        edge,
        skin: b.glass,
        falls: s.since(OPENS),
        open: 0.0,
        bare: gone.is_some(),
        left: 1.0,
        seed: s.seed,
    };
    if let Some(x) = gone {
        // (what it lay in, from the moment there is room on the mat)
        cut.falls = s.since(if b.popped { 0.45 } else { OPENS });
        let since = (b.age - x.age) / s.beat;
        cut.left = 1.0 - ei(s.on((since + 1.3).max(2.7), (since + 1.8).max(3.3)));
        cut.open = pop(seg(cut.falls, 0.0, 0.18));
        if cut.falls >= 0.0 && cut.left > 0.05 {
            opened(fx, s, &cut, b);
        }
        return;
    }
    let shut = s.since(SHUTS);
    let line = eo(seg(b.now, 0.0, 0.07)) * (1.0 - seg(shut, 0.1, 0.35));
    if cut.falls < 0.0 || shut >= 0.0 {
        // the line the edge went along
        let ends = [-1.0, -0.4, 0.4, 1.0].map(|x| (off(c, edge, 1.04 * x * line, 0.0), 0.075 - 0.04 * f64::abs(x)));
        fx.band(MID + 0.5, ends.to_vec(), WHITE, 1.0, false, line);
        let back = shut - 0.02;
        for on in [-1.0, 1.0] {
            fx.star(up(off(c, edge, on * 1.2, 0.0), MID + 1.0), 0.8, WHITE, back, s.seed + 9);
        }
        fx.pose(
            b.ball,
            Pose {
                squash: 0.2 * ring(shut, 4.0, 0.4),
                way: edge,
                roll: 9.0 * ring(shut, 3.0, 0.45),
                ..Pose::REST
            },
        );
        return;
    }
    cut.open =
        pop(seg(cut.falls, 0.0, 0.16)) * (1.0 - ei(seg(shut, -0.09, 0.0))) + 0.14 * ring(cut.falls - 0.12, 2.6, 0.5);
    opened(fx, s, &cut, b);
}

/// The ball of the blow `b` lies open.
fn opened(fx: &mut Fx, s: &Strike, cut: &Cut, b: &Blow) {
    let juice = match s.nth % 3 {
        0 => {
            melon(fx, cut);
            FLESH
        }
        1 => {
            egg(fx, cut, s.t);
            YOLK
        }
        _ => {
            orange(fx, cut);
            JUICE
        }
    };
    fx.splash(up(cut.c, MID + 0.6), None, cut.falls, 0.45, 6, 6.5, juice, s.seed + 3);
    if !cut.bare {
        let small = if s.nth.is_multiple_of(3) { STONE } else { 0.86 };
        fx.pose(
            b.ball,
            Pose {
                size: lerp(1.0, small, cut.open.clamp(0.0, 1.0)),
                squash: if s.nth % 3 == 1 {
                    0.12 * ring(cut.falls, 3.2, 0.9)
                } else {
                    0.0
                },
                way: cut.edge,
                ..Pose::REST
            },
        );
    }
}

/// A watermelon in two halves, green and striped outside, red with black pips inside, which rock on the page beside the
/// ball, its stone.
fn melon(fx: &mut Fx, cut: &Cut) {
    // how far the halves have rolled back from each other, showing what is inside
    let tilt = ROLLED * cut.open.max(0.0);
    let gap = if cut.bare { 0.66 } else { APART } * cut.open.clamp(0.0, 1.2);
    let k = cut.left * lerp(1.0, MELON, cut.open.clamp(0.0, 1.0));
    let place = Place::facing(up(cut.c, LOW), cut.edge).scaled(k, k);
    for side in [-1.0, 1.0] {
        let mid = side * (gap + tilt);
        let mut t = Tool::new(place);
        let dome: Vec<P> = (0..=16)
            .map(|i| {
                let a = PI * f64::from(i) / 16.0;
                (cos(a), mid + side * sin(a))
            })
            .chain((1..16).map(|i| {
                let a = PI * f64::from(i) / 16.0;
                (-cos(a), mid - side * tilt * sin(a))
            }))
            .collect();
        t.slab(&dome, SKIN);
        // its stripes run together at the far end, in a zigzag
        for x in [-0.86, -0.46, 0.0, 0.46, 0.86] {
            let stripe: Vec<P> = (0..=6)
                .map(|i| {
                    let a = 0.47 * PI * f64::from(i) / 6.0;
                    let zag = if i % 2 == 0 { 0.05 } else { -0.05 };
                    ((x + zag) * cos(a), mid + side * 0.96 * sin(a))
                })
                .collect();
            t.taper(&stripe, 0.12, 0.03, STRIPE).flat();
        }
        // skin, rind, flesh, and its pips
        for (rx, ry, col) in [
            (0.99, 0.99, STRIPE),
            (0.92, 0.88, RIND),
            (0.8, 0.73, FLESH),
            (0.42, 0.36, mix(FLESH, WHITE, 0.25)),
        ] {
            t.oval((0.0, mid), rx, (ry * tilt).max(0.02), col).flat();
        }
        if tilt > 0.2 {
            for i in 0..8 {
                let a = TAU * (f64::from(i) + 0.25) / 8.0;
                let p = (0.6 * cos(a), mid + 0.54 * tilt * sin(a));
                t.oval(p, 0.075, 0.085, WET).flat();
            }
        }
        fx.tool(t);
    }
}

/// An egg: its shell cracks in two, its white runs out over the page and fries there, and the ball is the yolk.
fn egg(fx: &mut Fx, cut: &Cut, t: f64) {
    let k = cut.left * cut.open.clamp(0.0, 1.1);
    let runs = k * eo(seg(cut.falls, 0.0, 0.3));
    // the white, crisp and brown at its edge, not quite still
    let wobble = 1.0 + 0.02 * sin(t * 23.0);
    let mut w = Tool::new(Place::page(LOW));
    w.slab(
        &blob(cut.c, 2.3 * runs * wobble, 0.9, cut.seed),
        mix(CRUST, WHITE, 0.15),
    );
    w.slab(&blob(cut.c, 2.12 * runs * wobble, 0.9, cut.seed), hex(0xfffdf4))
        .flat();
    w.oval((cut.c.0 + 0.16, cut.c.1 + 0.2), 1.24 * runs, 1.16 * runs, hex(0xe6dfe4))
        .flat();
    for i in 0..7u64 {
        // it bubbles
        let own = (t * (1.6 + rnd(cut.seed, i)) + rnd(cut.seed, 10 + i)).fract();
        let p = polar(cut.c, TAU * (i as f64 + 0.6 * rnd(cut.seed, 20 + i)) / 7.0, 1.66 * runs);
        w.dot(p, 0.2 * own * k, mix(CRUST, WHITE, 0.45)).flat();
        w.dot(p, 0.12 * own * k, WHITE).flat();
    }
    fx.tool(w);
    if cut.bare {
        let mut y = Tool::new(Place::facing(up(cut.c, MID), 0.0));
        y.dot((0.0, 0.0), 0.86 * k * (1.0 + 0.05 * ring(cut.falls, 3.2, 0.9)), YOLK);
        y.oval((-0.3 * k, 0.34 * k), 0.24 * k, 0.15 * k, WHITE).flat();
        fx.tool(y);
    }
    for i in 0..3u64 {
        let own = (0.9 * t + i as f64 / 3.0).fract();
        let p = (cut.c.0 + 1.3 * rnd2(cut.seed, 40 + i), cut.c.1 - 1.0 - 1.4 * own);
        fx.puff(up(p, MID + 0.8), 0.34 * k, WHITE, own, cut.seed + i);
    }
    // the two halves of its shell, their edges jagged
    for side in [-1.0, 1.0] {
        let out = cut.edge + side * PI / 2.0;
        let at = polar(cut.c, out, 0.35 + 1.95 * cut.open);
        let rocks = 0.5 * side + 0.35 * ring(cut.falls - 0.1, 2.4, 0.7);
        let mut t =
            Tool::new(Place::facing(up(at, MID + 0.2), out + PI / 2.0 + rocks * cut.open).scaled(cut.left, cut.left));
        let half = |r: f64, y: f64| -> Vec<P> {
            (0..=14)
                .map(|i| PI * f64::from(i) / 14.0)
                .map(|a| (r * cos(a), 0.92 * r * sin(a) + y))
                .chain((0..=8).map(|i| {
                    let x = -1.0 + 0.25 * f64::from(i);
                    (r * x, y + if i % 2 == 0 { 0.2 } else { -0.2 })
                }))
                .collect()
        };
        t.slab(&half(0.92, -0.2), hex(0xfffdf4));
        t.slab(&half(0.98, 0.0), cut.skin);
        t.taper(&[(-0.52, 0.5), (-0.16, 0.76)], 0.05, 0.09, WHITE).flat();
        fx.tool(t);
    }
}

/// An orange, peeled in one go: its peel springs open round it in one long curl, its end still the little cap with the
/// navel, and the glass shows the fruit. If the ball is gone the curl lies empty on the mat.
fn orange(fx: &mut Fx, cut: &Cut) {
    const N: i32 = 60;
    const WOUND: f64 = 1.62 * TAU;
    let open = cut.open.max(0.0);
    let out = open * (1.0 + 0.2 * ring(cut.falls - 0.08, 2.2, 1.0));
    let k = cut.left * open.min(1.0);
    let near = if cut.bare { 0.3 } else { 1.22 };
    // the free end comes to lie down and away from where the numbers stand
    let curl = |v: f64, aside: f64| {
        let a = 0.72 * PI - WOUND * (1.0 - v) * (0.5 + 0.5 * open);
        polar(cut.c, a, cut.left * (near + 1.5 * out * v) + aside * k)
    };
    let line = |from: i32, to: i32, aside: f64| -> Vec<P> {
        (from..=to).map(|i| curl(f64::from(i) / f64::from(N), aside)).collect()
    };
    let mut t = Tool::new(Place::page(MID + 0.3));
    // its white inside, its outside with the pores
    t.taper(&line(0, N, -0.13), 0.17 * k, 0.32 * k, PITH);
    t.taper(&line(0, N, 0.07), 0.15 * k, 0.3 * k, ORANGE);
    let end = curl(1.0, 0.0);
    t.dot(end, 0.52 * k, ORANGE);
    t.taper(&line(N / 3, N - 6, 0.22), 0.02 * k, 0.045 * k, mix(ORANGE, WHITE, 0.6))
        .flat();
    for i in (6..N - 4).step_by(4) {
        let aside = if i % 8 == 2 { 0.12 } else { -0.02 };
        t.dot(
            curl(f64::from(i) / f64::from(N), aside),
            0.05 * k,
            mix(ORANGE, CRUST_LO, 0.55),
        )
        .flat();
    }
    t.dot(end, 0.17 * k, GREEN).flat();
    for i in 0..5 {
        let a = TAU * f64::from(i) / 5.0;
        t.taper(&[end, polar(end, a, 0.3 * k)], 0.06 * k, 0.03 * k, BASIL)
            .flat();
    }
    fx.tool(t);
    if cut.bare {
        return;
    }
    // the fruit: its slices, and the white between them
    let mut t = Tool::new(Place::page(MID + 0.45));
    t.dot(cut.c, 0.8 * k, JUICE).flat().glass(0.34);
    for i in 0..8 {
        let a = TAU * (f64::from(i) + 0.3) / 8.0;
        t.taper(&[polar(cut.c, a, 0.14), polar(cut.c, a, 0.8)], 0.02, 0.055, WHITE)
            .flat()
            .glass(0.8 * k);
    }
    fx.tool(t);
}

/// A melon's rind and its flesh; the yolk of an egg; an orange's juice and the white of its peel.
const SKIN: Col = hex(0x7ddc6a);
const STRIPE: Col = hex(0x2f8f4e);
const RIND: Col = hex(0xf6ffe0);
const FLESH: Col = hex(0xff5f74);
const YOLK: Col = hex(0xffb52e);
const JUICE: Col = hex(0xffa63a);
const ORANGE: Col = hex(0xff8a22);
const PITH: Col = hex(0xfff0cc);

// ---- PIZZICATO: a pizza

/// What it is baked of, and the board it lies on.
const CRUST: Col = hex(0xe9a048);
const CRUST_LO: Col = hex(0xb06428);
const SAUCE: Col = hex(0xf2662a);
const CHEESE: Col = hex(0xffdb5c);
const CHEESE_HI: Col = hex(0xfff4b8);
const SALAMI: Col = hex(0xd23c38);
const SALAMI_LO: Col = hex(0x8c1f2c);
const OLIVE: Col = hex(0x3b3a52);
const GREEN: Col = hex(0x9cb83a);
const BASIL: Col = hex(0x46b04c);
const BOARD: Col = hex(0xc98a4e);

/// How far from its ball the pizza lies, how big it is (its radius), and the angle of one of its eight slices.
const TABLE: f64 = 3.35;
const PAN: f64 = 2.05;
const EIGHTH: f64 = TAU / 8.0;
/// The beats it is cut on, each time right through; the one the slices are flicked up on; how long before it lands each is
/// plucked off its strings of cheese, in beats.
const CUTS: [f64; 4] = [-3.5, -3.0, -2.5, -2.0];
const FLICK: f64 = -1.5;
const PLUCK: f64 = 1.0;
/// How far from a slice's middle its point is, and how far its crust; how far from the middle of a ball the middle of the
/// slice lies that has hit it, its point over the ball's face.
const POINT: f64 = 1.5;
const RIM: f64 = 1.42;
const SITS: f64 = 1.3;

/// A slice of it: where its middle is, how high, how it is turned (0: its point down the screen), how big it is, and which
/// side of it is up (1 its cheese, -1 its bottom, between them it turns over).
#[derive(Clone, Copy)]
struct Slice {
    at: P,
    h: f64,
    roll: f64,
    k: f64,
    face: f64,
}

/// The roll that points a slice's point at the angle `way`.
fn pointing(way: f64) -> f64 {
    way - PI / 2.0
}

fn slice(fx: &mut Fx, s: Slice) {
    if s.k < 0.08 {
        return;
    }
    let wide = s.k * s.face.abs().max(0.14);
    let mut t = Tool::new(Place::facing(up(s.at, s.h), s.roll).scaled(wide, s.k));
    let edge = |x: f64, y: f64| -> [P; 5] {
        [
            (0.0, -POINT),
            (0.5 * x, 0.5 * (y - POINT)),
            (x, y),
            (-x, y),
            (-0.5 * x, 0.5 * (y - POINT)),
        ]
    };
    let crust = [(-1.16, 0.86), (-0.62, 1.12), (0.0, 1.2), (0.62, 1.12), (1.16, 0.86)];
    if s.face < 0.0 {
        // its bottom, baked brown and black, the cheese and the sauce coming out all round it
        for (x, y, long) in [
            (-0.7, 0.1, 0.5),
            (-0.42, -0.55, 0.5),
            (0.36, -0.75, 0.55),
            (0.78, 0.0, 0.45),
            (0.0, -1.3, 0.4),
        ] {
            t.taper(&[(0.7 * x, y), (1.5 * x, y - long)], 0.26 * s.k, 0.2 * s.k, CHEESE);
        }
        t.slab(&edge(1.12, 0.95), CRUST);
        t.slab(&edge(0.86, 0.72), CRUST_LO).flat();
        t.taper(&smooth(&crust, 3), 0.27 * s.k, 0.27 * s.k, CRUST);
        for (x, y, r) in [(-0.36, 0.42, 0.17), (0.3, 0.3, 0.22), (0.02, -0.34, 0.15)] {
            t.oval((x, y), r, 0.7 * r, mix(CRUST_LO, INK, 0.55)).flat();
        }
        fx.tool(t);
        return;
    }
    // cheese hangs off it
    for (x, y, long) in [(-0.5, -0.45, 0.4), (0.36, -0.75, 0.46), (0.78, 0.1, 0.3)] {
        t.taper(&[(x, y), (1.04 * x, y - long)], 0.17 * s.k, 0.13 * s.k, CHEESE);
    }
    t.slab(&edge(1.14, 0.95), SAUCE);
    t.slab(&edge(1.0, 0.82), CHEESE).flat();
    t.taper(&[(-0.62, 0.35), (-0.1, -0.9)], 0.05 * s.k, 0.09 * s.k, CHEESE_HI)
        .flat();
    for (x, y, r) in [(0.36, 0.34, 0.4), (-0.42, 0.5, 0.33), (-0.02, -0.52, 0.3)] {
        t.dot((x, y), r * s.k, SALAMI_LO).flat();
        t.dot((x, y), 0.8 * r * s.k, SALAMI).flat();
        t.dot((x - 0.3 * r, y + 0.3 * r), 0.22 * r * s.k, mix(SALAMI, WHITE, 0.6))
            .flat();
    }
    t.oval((-0.13, 0.06), 0.24, 0.13, BASIL).flat();
    t.dot((0.24, -0.16), 0.16 * s.k, OLIVE)
        .flat()
        .dot((0.24, -0.16), 0.07 * s.k, CHEESE)
        .flat();
    t.taper(&smooth(&crust, 3), 0.27 * s.k, 0.27 * s.k, CRUST);
    t.taper(
        &smooth(&crust.map(|(x, y)| (0.9 * x, y + 0.08)), 3),
        0.07 * s.k,
        0.07 * s.k,
        mix(CRUST, WHITE, 0.55),
    )
    .flat();
    fx.tool(t);
}

/// Where the pizza lies: beside the shooter, on its way.
fn table(s: &Strike) -> P {
    let c = polar(s.me, s.way, TABLE);
    (c.0, c.1.clamp(PAN + 0.4, s.page.1 - PAN - 0.4))
}

/// The angle of the `i`th of `n` slices that fly: side by side towards the enemy, the uppermost first.
fn eighth(s: &Strike, i: usize, n: usize) -> f64 {
    let first = if s.dir() > 0.0 { 0.0 } else { PI };
    first + s.dir() * EIGHTH * (i as f64 - 0.5 * (n as f64 - 1.0))
}

/// The shots in the order their balls stand in down the page, so that no slice crosses another's way.
fn in_rows(s: &Strike) -> Vec<&Shot> {
    let mut shots: Vec<&Shot> = s.shots.iter().take(5).collect();
    shots.sort_by(|a, b| a.at(1.0).0.1.total_cmp(&b.at(1.0).0.1));
    shots
}

/// How far everything that has struck the ball so far has it off its place now.
fn shaken(s: &Strike, ball: usize) -> P {
    (s.blows.iter().filter(|b| b.ball == ball))
        .map(|b| jolt(b, 1.0).off)
        .fold((0.0, 0.0), |a, o| (a.0 + o.0, a.1 + o.1))
}

fn pizzicato(fx: &mut Fx, s: &Strike) {
    let shots = in_rows(s);
    let n = shots.len();
    let pan = table(s);
    if s.b > -0.3 {
        fx.no_ring();
    }
    pizza(fx, s, pan, n);
    baker(fx, s, pan, n);
    for (i, shot) in shots.iter().enumerate() {
        served(fx, s, shot, pan, eighth(s, i, n));
    }
}

/// The pizza on its board: whole, cut, and without the slices that fly.
fn pizza(fx: &mut Fx, s: &Strike, c: P, n: usize) {
    let comes = s.on(-4.0, -3.7);
    let k = pop(comes) * (1.0 - ei(s.on(2.2, 2.8)));
    if k < 0.05 {
        return;
    }
    let flop = s.since(-3.7);
    let flick = s.since(FLICK);
    let hop = 0.5 * bump(seg(flick, -0.02, 0.22));
    let base = if s.dir() > 0.0 { 0.0 } else { PI };
    // the peel: a round board, its handle back past the shooter
    let back = angle(c, s.me);
    let mut t = Tool::new(Place::page(LOW));
    t.taper(
        &[polar(c, back, 1.6 * k), polar(c, back, (TABLE + 3.0) * k)],
        0.34,
        0.27,
        BOARD,
    );
    t.dot(c, (PAN + 0.36) * k, BOARD);
    t.dot(c, (PAN + 0.2) * k, mix(BOARD, WHITE, 0.22)).flat();
    fx.tool(t);
    let k = k * (1.0 + 0.07 * ring(flop, 4.0, 0.4) + 0.05 * hop);
    // what is left of it once the slices are up
    let gone = if flick < 0.0 { 0.0 } else { 0.5 * EIGHTH * n as f64 };
    let mut t = Tool::new(Place::page(MID + 0.15 + hop));
    let part = |r: f64| -> Vec<P> {
        let mut pts: Vec<P> = (0..=40)
            .map(|i| lerp(base + gone, base + TAU - gone, f64::from(i) / 40.0))
            .map(|a| polar(c, a, r * k))
            .collect();
        if gone > 0.0 {
            pts.push(c);
        }
        pts
    };
    t.slab(&part(PAN), CRUST);
    t.slab(&part(0.86 * PAN), SAUCE).flat();
    t.slab(&part(0.81 * PAN), CHEESE).flat();
    for j in 0..8 {
        let a = base + gone + EIGHTH * (f64::from(j) + 0.5);
        if gone > 0.0 && f64::from(j) > 7.9 - n as f64 {
            break;
        }
        let a = if gone > 0.0 { a } else { a + 0.5 * EIGHTH * n as f64 };
        t.dot(polar(c, a, 0.56 * PAN * k), 0.33 * k, SALAMI_LO).flat();
        t.dot(polar(c, a, 0.56 * PAN * k), 0.26 * k, SALAMI).flat();
        if j % 2 == 0 {
            t.dot(polar(c, a + 0.3, 0.25 * PAN * k), 0.13 * k, OLIVE).flat();
        } else {
            t.dot(polar(c, a - 0.32, 0.3 * PAN * k), 0.13 * k, BASIL).flat();
        }
    }
    // the cuts
    for (j, beat) in CUTS.iter().enumerate() {
        let long = eo(s.on(*beat - 0.06, *beat + 0.06));
        if long <= 0.0 {
            continue;
        }
        let a = base + 0.5 * EIGHTH * n as f64 + EIGHTH * j as f64;
        for side in [0.0, PI] {
            let a = a + side;
            let off_ = ((a - base + PI).rem_euclid(TAU) - PI).abs();
            if gone > 0.0 && off_ < gone + 0.01 {
                continue;
            }
            t.taper(
                &[c, polar(c, a, 1.02 * PAN * k * long)],
                0.05,
                0.075,
                mix(CRUST_LO, INK, 0.5),
            )
            .flat();
        }
    }
    fx.tool(t);
    // it steams
    for i in 0..4u64 {
        let own = (0.55 * s.t + i as f64 / 4.0).fract();
        let p = (
            c.0 + 1.1 * rnd2(s.seed, i) + 0.25 * sin(7.0 * own + i as f64),
            c.1 - 0.6 - 2.4 * own,
        );
        fx.puff(up(p, MID + 1.0), 0.42 * k, WHITE, own, s.seed + i);
    }
    // crumbs at every cut
    for (j, beat) in CUTS.iter().enumerate() {
        fx.chips(
            up(c, MID + 0.6),
            None,
            s.since(*beat),
            0.45,
            5,
            6.0,
            CRUST,
            s.seed + 7 * j as u64,
        );
    }
}

/// The shooter: a baker's hat and a moustache, and the bow, that cuts and plucks.
fn baker(fx: &mut Fx, s: &Strike, c: P, n: usize) {
    let base = if s.dir() > 0.0 { 0.0 } else { PI };
    let nods = CUTS.iter().map(|b| fade(s.since(*b), 0.2)).fold(0.0, f64::max);
    let flick = s.since(FLICK);
    let tips = 0.22 * ring(flick, 2.2, 0.7);
    fx.pose(
        s.who,
        Pose {
            off: (0.0, 0.1 * nods),
            squash: -0.1 * nods,
            way: PI / 2.0,
            roll: 57.0 * tips * s.dir(),
            ..Pose::REST
        },
    );
    let k = pop(s.on(-4.0, -3.72)) * (1.0 - ei(s.on(2.4, 3.0)));
    if k > 0.05 {
        let at = (s.me.0, s.me.1 + 0.1 * nods);
        let mut t = Tool::new(Place::facing(up(at, MID + 0.5), tips * s.dir()).scaled(k, k));
        // the hat: a tall band and its cloud of cloth
        for (x, y, r) in [(-0.62, 1.95, 0.5), (0.62, 1.95, 0.5), (0.0, 2.2, 0.62)] {
            t.dot((x, y + 0.12 * nods), r * k, WHITE);
        }
        t.slab(&[(-0.74, 0.62), (0.74, 0.62), (0.84, 1.85), (-0.84, 1.85)], WHITE);
        t.bar(-0.76, 0.6, 0.76, 0.86, VIOLET).flat();
        for x in [-0.34, 0.06, 0.44] {
            t.taper(&[(x, 1.0), (1.12 * x, 1.7)], 0.03, 0.03, mix(WHITE, INK, 0.35))
                .flat();
        }
        // the moustache
        for side in [-1.0, 1.0] {
            t.taper(
                &smooth(
                    &[
                        (0.04 * side, -0.4),
                        (0.45 * side, -0.56),
                        (0.86 * side, -0.4),
                        (1.08 * side, -0.02),
                    ],
                    4,
                ),
                0.2 * k,
                0.05 * k,
                INK,
            );
        }
        fx.tool(t);
    }
    // the bow, across the whole of it
    let grows = pop(s.on(-3.95, -3.6));
    let home = ei(s.on(0.3, 1.0));
    let k = grows * (1.0 - home);
    if k < 0.05 {
        return;
    }
    let first = base + 0.5 * EIGHTH * n as f64;
    let (mut turned, mut stroke, mut lifted) = (first - EIGHTH, 0.0, 1.0);
    for (j, beat) in CUTS.iter().enumerate() {
        let u = s.on(*beat - 0.3, *beat);
        turned += EIGHTH * eio(u);
        let way = if j % 2 == 0 { 1.0 } else { -1.0 };
        stroke += way * 1.5 * eio(s.on(*beat - 0.12, *beat + 0.14)) * if j == 0 { 0.5 } else { 1.0 };
        lifted *= 1.0 - (seg(s.b, *beat - 0.1, *beat) - seg(s.b, *beat + 0.12, *beat + 0.24)).max(0.0);
    }
    // then upright before the strings, and down over them
    let upright = eio(s.on(-1.9, -1.35));
    let plucks = s
        .shots
        .iter()
        .map(|x| fade(x.age + PLUCK * s.beat, 0.18))
        .fold(0.0, f64::max);
    let stands = PI / 2.0 + 0.22 * s.dir() * plucks;
    let way = turn(turned, stands, upright);
    let at = polar(c, base, 2.35 * upright - 0.5 * plucks);
    let at = off(at, way, stroke * (1.0 - upright), -0.33 * (1.0 - upright));
    bow(
        fx,
        up(along(at, s.me, home), MID + 1.0 + 0.9 * lifted),
        way,
        Bow {
            long: 5.6 * k,
            k,
            hair: s.dir(),
            ..BOW
        },
    );
}

/// One of the slices, from the pizza to the ball it is served on: up, held by its strings of cheese, plucked off them, and
/// splat. Then it slips off the ball and lies there.
fn served(fx: &mut Fx, s: &Strike, shot: &Shot, pan: P, a: f64) {
    let seed = s.seed + 31 * shot.i as u64;
    let flick = s.since(FLICK);
    if flick < 0.0 {
        return;
    }
    let (touch, way) = shot.at(1.0);
    let hit = s
        .blows
        .iter()
        .find(|b| b.slot == shot_slot(s, shot) && dist(b.rim, touch) < 1.2);
    let k0 = PAN / (POINT + RIM);
    let small = |on: f64, k: f64| polar(pan, a, on + POINT * k);
    let lands = hit.map_or(off(touch, way, -0.4, 0.0), |b| polar(b.at, way, -SITS));
    if shot.age < 0.0 {
        let u = 1.0 + shot.age / (PLUCK * s.beat);
        let hover = pop(seg(flick, 0.0, 0.2));
        let k = lerp(k0, 0.9, hover);
        let shiver = 0.05 * sin(s.t * 70.0 + 2.0 * a) * hover;
        let from = off(small(1.75 * hover, k), a, 0.25 * seg(flick, 0.2, 0.6), shiver);
        let (roll0, roll1) = (a + PI / 2.0, pointing(way));
        if u <= 0.0 {
            strands(fx, s, pan, polar(from, a, -0.9 * k), 0.0, seed);
            let one = Slice {
                at: from,
                h: MID + 0.5 + 1.2 * hover,
                roll: roll0,
                k,
                face: 1.0,
            };
            slice(fx, one);
            return;
        }
        let at = along(from, lands, 0.35 * u + 0.65 * ei(u));
        strands(fx, s, pan, polar(at, a, -0.6), u, seed);
        fx.pool(at, 2.4, CHEESE, 0.4);
        fx.streaks(up(polar(at, way, -1.2), MID), way, 2.4, 1.3, CHEESE_HI, 0.8 * bump(u));
        let whirl = turn(roll0, roll1, 1.0) + s.dir() * TAU * (eio(seg(u, 0.05, 0.92)) - 1.0);
        let one = Slice {
            at,
            h: MID + 0.7 + 2.2 * bump(u),
            roll: lerp(roll0, whirl, seg(u, 0.0, 0.1)),
            k: lerp(k, 1.0, u),
            face: 1.0,
        };
        slice(fx, one);
        return;
    }
    let now = shot.age + s.now - s.age;
    let ball = hit.filter(|b| !b.shielded);
    let left = 1.0 - ei(s.on(3.5, 4.1));
    // sauce and cheese under it
    let c = hit.map_or(touch, |b| off(b.at, way, -0.3, 0.0));
    let big = if hit.is_some() { 2.5 } else { 1.9 };
    fx.crown(up(c, LOW), big, seg(now, -0.03, 0.62), SAUCE, seed);
    fx.crown(up(c, LOW + 0.05), 0.72 * big, seg(now, -0.03, 0.56), CHEESE, seed + 3);
    if shot.age > 0.012 {
        fx.splash(up(c, 1.7), None, shot.age, 0.7, 6, 7.0, SAUCE, seed + 1);
    }
    let Some(b) = ball else {
        // nobody there: on its cheese side, of course
        let u = seg(shot.age, 0.0, 0.3);
        slice(fx, dropped(lands, touch, pointing(way), u, left, seed));
        return;
    };
    let gone = (s.blows.iter()).find(|x| x.ball == b.ball && x.popped && x.landed());
    let free = now - b.held;
    let since = gone.map_or(shot.age, |x| (b.age - x.age).max(0.0));
    let hat = worn(b, way, since, s.beat, left);
    if let Some(x) = gone {
        // its ball is gone: it turns over and lies on the empty mat, on its cheese side
        let u = seg(x.age, 0.0, 0.34);
        slice(fx, dropped(hat.at, b.at, hat.roll, u, left, seed));
        olive(fx, b.at, x.age, left, seed);
        return;
    }
    let by = shaken(s, b.ball);
    if free > 0.0 {
        streak(fx, (b.at.0 + by.0, b.at.1 + by.1), way, free, s.on(2.4, 3.4), seed);
    }
    slice(
        fx,
        Slice {
            at: (hat.at.0 + by.0, hat.at.1 + by.1),
            ..hat
        },
    );
    olive(fx, b.at, shot.age - 0.25, left, seed);
}

/// The eighth of the hit bar the shot lands on.
fn shot_slot(s: &Strike, shot: &Shot) -> usize {
    ((s.age - shot.age) / (0.5 * s.beat) + 0.5).max(0.0) as usize
}

/// How a slice lies `age` seconds after it struck the ball of the blow `b` flying at the angle `way`: its point over the
/// ball's face; then it flops down over it like a hood, hangs there, and slips off round the ball's side.
fn worn(b: &Blow, way: f64, age: f64, beat: f64, left: f64) -> Slice {
    let flop = eio(seg(age, 0.16, 0.42));
    let wobble = 0.2 * ring(age - 0.36, 2.6, 0.6);
    // (the angle its middle lies at, seen from the ball's)
    let from = way + PI;
    let over = turn(from, -PI / 2.0, flop) + wobble;
    let slips = ei(seg(age, 1.1 * beat, 2.5 * beat));
    let side = if cos(way) > 0.0 { -1.0 } else { 1.0 };
    let at = over + side * 0.72 * PI * slips;
    let on = SITS + 0.95 * slips;
    Slice {
        at: polar(b.at, at, on),
        h: MID + 0.7 - 0.6 * slips,
        roll: pointing(at + PI) + side * 0.5 * slips,
        k: left,
        face: 1.0,
    }
}

/// A slice that falls from `from` to the page at `to`, turning over: it lands on its cheese side.
fn dropped(from: P, to: P, roll: f64, u: f64, left: f64, seed: u64) -> Slice {
    Slice {
        at: along(from, to, eio(u)),
        h: if u < 1.0 { MID + 0.7 + 2.4 * bump(u) } else { LOW + 0.2 },
        roll: roll + 1.1 * u * if seed.is_multiple_of(2) { 1.0 } else { -1.0 },
        k: left,
        face: cos(PI * eio(u)),
    }
}

/// The strings of cheese between the pizza and a slice whose point is at `end`: they stretch and thin, hum, and once it is
/// plucked (`u` of its way gone) they snap.
fn strands(fx: &mut Fx, s: &Strike, pan: P, end: P, u: f64, seed: u64) {
    let whole = u < 0.4;
    let shrinks = seg(u, 0.4, 0.75);
    if shrinks >= 1.0 {
        return;
    }
    let (way, far) = (angle(pan, end), dist(pan, end));
    for i in 0..3u64 {
        let side = i as f64 - 1.0;
        let hum = (0.1 + 0.34 * fade(u, 0.5) * f64::from(u > 0.0)) * sin(s.t * 85.0 + 2.0 * side);
        let line = |v: f64| {
            let wide = 0.3 * side * (1.0 - 0.7 * bump(v));
            off(
                pan,
                way,
                0.3 + (far - 0.3) * v,
                wide + hum * bump(v) * if i == 1 { 1.0 } else { 0.6 },
            )
        };
        let thin = 1.0 / (1.0 + 0.1 * far);
        let mut draw = |from: f64, to: f64| {
            let pts: Vec<(P, f64)> = (0..=14)
                .map(|j| {
                    let v = lerp(from, to, f64::from(j) / 14.0);
                    // (thick where it hangs on, a thread in the middle)
                    (line(v), thin * (0.05 + 0.2 * (1.0 - bump(v)) * (1.0 - bump(v))))
                })
                .collect();
            fx.pipe(MID + 0.4, &pts, CHEESE, 0.25);
        };
        if whole {
            draw(0.0, 1.0);
        } else {
            let ends = 0.5 + 0.16 * rnd2(seed, i);
            draw(0.0, ends * (1.0 - shrinks));
            draw(1.0 - (1.0 - ends) * (1.0 - shrinks), 1.0);
        }
    }
}

/// Sauce and cheese on the glass at `c`, `age` seconds after a slice struck it from `way`: a smear on the side it came from,
/// and two drips that run down. `dry` of it is gone.
fn streak(fx: &mut Fx, c: P, way: f64, age: f64, dry: f64, seed: u64) {
    let left = 1.0 - dry;
    if left <= 0.02 {
        return;
    }
    let run = seg(age, 0.1, 1.2);
    let mut t = Tool::new(Place::page(MID + 0.4));
    t.slab(&blob(polar(c, way + PI, 0.42), 0.5 * left.sqrt(), 0.9, seed), SAUCE)
        .flat();
    for (i, (x, long)) in [(-0.36, 0.55), (0.12, 0.95)].into_iter().enumerate() {
        let foot = (c.0 + x, (c.1 - 0.1 + long * run).min(c.1 + 0.88));
        // (dry from the top down)
        let top = (c.0 + x, lerp(c.1 - 0.35, foot.1, dry));
        let col = if i == 1 { CHEESE } else { SAUCE };
        t.taper(&[top, foot], 0.06 * left, 0.12 * left, col).flat();
        t.dot(foot, 0.15 * left, col).flat();
    }
    fx.tool(t);
}

/// An olive that jumps off a slice and rolls away over the page.
fn olive(fx: &mut Fx, c: P, age: f64, left: f64, seed: u64) {
    if age < 0.0 {
        return;
    }
    let way = PI * (0.62 + 0.3 * rnd(seed, 3));
    let u = eo(seg(age, 0.0, 1.3));
    let p = polar(c, way, 0.7 + 2.5 * u);
    let hop = 1.6 * bump(seg(age, 0.0, 0.3)) + 0.5 * bump(seg(age, 0.3, 0.5));
    let mut t = Tool::new(Place::facing(up(p, MID + hop), 7.0 * u).scaled(left, left));
    t.dot((0.0, 0.0), 0.36 * left, GREEN);
    t.dot((0.1, 0.02), 0.15 * left, SALAMI).flat();
    t.dot((-0.12, 0.14), 0.07 * left, WHITE).flat();
    fx.tool(t);
}

/// What the pizza leaves: where each slice lay, its print in fat and sauce, the salami's rings still to be seen.
fn greasy(fx: &mut Fx, s: &Strike) {
    for shot in s.shots.iter().filter(|shot| shot.age >= 0.0) {
        let seed = s.seed + 31 * shot.i as u64;
        let (touch, way) = shot.at(1.0);
        let hit = s
            .blows
            .iter()
            .find(|b| b.slot == shot_slot(s, shot) && dist(b.rim, touch) < 1.2);
        let a = eio(s.on(3.1, 3.8));
        let (at, roll) = match hit {
            Some(b) if !b.popped && !b.shielded => {
                let lies = worn(b, way, 9.0, s.beat, 1.0);
                (lies.at, lies.roll)
            }
            Some(b) => (b.at, pointing(way)),
            None => (touch, pointing(way)),
        };
        let place = Place::facing(up(at, 0.0), roll);
        let side = |k: f64| {
            [
                (0.0, -POINT * k),
                (1.14 * k, 0.95 * k),
                (0.0, 1.3 * k),
                (-1.14 * k, 0.95 * k),
            ]
            .map(|p| place.point(p))
        };
        let mut pen = fx.stain();
        pen.poly(&side(1.12), hex(0xb9843a), 0.45 * a)
            .poly(&side(0.95), hex(0xe29a3e), 0.6 * a);
        for (x, y, r) in [(0.36, 0.34, 0.4), (-0.42, 0.5, 0.33), (-0.02, -0.52, 0.3)] {
            pen.ring(place.point((x, y)), r, 0.1, SALAMI_LO, 0.55 * a);
        }
        for j in 0..5u64 {
            let p = polar(at, rnd(seed, j) * TAU, 1.5 + 0.9 * rnd(seed, 20 + j));
            pen.disc(p, 0.08 + 0.12 * rnd(seed, 40 + j), hex(0xd0702c), 0.6 * a);
        }
    }
}

/// A quaver, solid and black with a rim of `edge`, `size` high, leaning by `tilt`.
pub(super) fn quaver(fx: &mut Fx, at: P3, size: f64, tilt: f64, edge: Col) {
    if size < 0.1 {
        return;
    }
    let k = size / 2.0;
    let mut t = Tool::new(Place::facing(at, tilt).scaled(k, k));
    for (grown, col) in [(0.12, edge), (0.0, WET)] {
        let w = grown * k;
        t.taper(&[(0.42, -0.5), (0.42, 1.0)], 0.11 * k + w, 0.11 * k + w, col);
        t.taper(
            &smooth(&[(0.44, 1.0), (0.78, 0.62), (1.02, 0.3), (0.86, -0.12)], 4),
            0.2 * k + w,
            0.07 * k + w,
            col,
        );
        t.oval((0.0, -0.62), 0.56 + grown, 0.42 + grown, col);
    }
    t.oval((-0.16, -0.48), 0.2, 0.1, mix(WET, WHITE, 0.6)).flat();
    fx.tool(t);
}

// ---- TREMOLO: a fire drill

/// How far to each side the bow is drawn, in balls.
const SAW: f64 = 1.5;

/// Where the bow stands in its stroke `b` beats after the first hit, -1 to 1: long strokes, then twice as many, then it is
/// drawn off for good.
fn stroke(b: f64) -> f64 {
    if b < 0.0 {
        0.0
    } else if b < 1.0 {
        sin(TAU * 2.0 * b)
    } else if b < 2.0 {
        sin(TAU * 3.0 * (b - 1.0))
    } else {
        1.7 * eo(seg(b, 2.0, 2.3))
    }
}

fn tremolo(fx: &mut Fx, s: &Strike) {
    let Some(first) = s.shots.first() else { return };
    let b0 = s.b - s.shots[0].gone / s.beat;
    if s.b < b0 {
        rosin(fx, s, b0);
        return;
    }
    // the stroke it is at, and where that lands
    let now = s.shots.iter().rposition(|shot| shot.age >= 0.0);
    let shot = now.map_or(first, |i| &s.shots[i]);
    let (touch, way) = shot.at(1.0);
    let across = way + PI / 2.0;
    let hair = Bow {
        long: 5.4,
        k: 1.1,
        hair: -1.0,
        bend: 0.12,
        ..BOW
    };
    if first.age < 0.0 {
        // over the page like a boomerang, and down across the glass
        let u = first.u;
        let (p, _) = first.at(u);
        let lands = eio(seg(u, 0.72, 1.0));
        let turned = across - (1.0 - eo(u)) * 2.5 * TAU;
        let at = along(p, polar(touch, way, -0.35), lands);
        fx.streaks(
            up(off(p, first.way, -1.0, 0.0), MID),
            first.way,
            2.6,
            1.1,
            LILAC,
            0.9 * (1.0 - lands),
        );
        for side in [0.0, PI] {
            fx.blade(
                up(at, MID + 0.6),
                2.7,
                turned + side - 1.2,
                turned + side - 0.05,
                0.5,
                VIOLET,
                0.8 * (1.0 - lands),
            );
        }
        bow(fx, up(at, MID + 0.8 + 2.2 * bump(u)), turned, hair);
        return;
    }
    // (its own: the fire does not jump to whom the drink of a popped ball strikes)
    let hit = (s.blows.iter().rev()).find(|b| b.age >= 0.0 && b.kind == HitKind::Own);
    let c = hit.map_or(off(touch, way, 1.0, 0.0), |b| b.at);
    let third = s.b >= 2.0;
    let x = SAW * stroke(s.b);
    let hot = s.on(0.0, 2.0);
    if !third {
        // the hair along the rim, to and fro
        let at = off(polar(c, way, -1.42), across, x, 0.0);
        for (k, a) in [(0.05, 0.5), (0.1, 0.3)] {
            let was = off(polar(c, way, -1.42), across, SAW * stroke((s.b - k).max(0.0)), 0.0);
            let (p, q) = (off(was, across, -2.6, -0.3), off(was, across, 2.6, -0.3));
            fx.band(MID + 0.4, vec![(p, 0.16), (q, 0.16)], LILAC, 0.5, false, a);
        }
        bow(fx, up(at, MID + 0.7), across, hair);
        rub(fx, s, c, way, x, hot);
    }
    if let Some(b) = hit.filter(|b| !b.popped) {
        // the ball turns under it like the stick of a fire drill
        let speed = if third { 0.0 } else { 1.0 };
        fx.pose(
            b.ball,
            Pose {
                roll: 75.0 * x * speed + 720.0 * eo(s.on(2.0, 3.4)) * f64::from(u8::from(third)),
                off: polar((0.0, 0.0), way, 0.05 * sin(s.t * 60.0) * speed),
                ..Pose::REST
            },
        );
    }
    let alive = hit.filter(|b| !b.popped).map(|b| b.ball);
    if third {
        campfire(fx, s, c, alive);
    } else if alive.is_some() {
        soot(fx, c, s.on(1.0, 2.0), s.seed);
    }
}

/// The wind-up: it chalks its bow like a billiard player, a cake of violet rosin going to and fro along the hair. The bow
/// is over the ball, or under it near the page's top.
fn rosin(fx: &mut Fx, s: &Strike, until: f64) {
    let out = pop(s.on(-4.0, -3.75));
    let over = if s.me.1 < 0.4 * s.page.1 { 1.0 } else { -1.0 };
    let at = (s.me.0 + 0.7 * s.dir(), s.me.1 + 1.75 * over);
    let throws = ei(s.on(until - 0.25, until));
    let tilt = s.dir() * over * (0.12 + 0.9 * throws);
    let way = if s.dir() > 0.0 { tilt } else { PI + tilt };
    let side = -over * s.dir();
    let b = Bow {
        long: 5.4 * out,
        k: 1.1 * out,
        hair: side,
        bend: 0.1,
        ..BOW
    };
    bow(fx, up(at, MID + 0.8), way, b);
    let x = 1.5 * sin(TAU * 1.0 * (s.b + 4.0) - PI / 2.0) * s.dir();
    if throws <= 0.0 && s.b > -3.85 {
        let p = off(at, way, x, 0.62 * side);
        let mut t = Tool::new(Place::facing(up(p, MID + 1.0), way).scaled(1.0, side));
        t.bar(-0.55, -0.3, 0.55, 0.34, hex(0x7b3fd0))
            .bar(-0.42, -0.06, 0.42, 0.36, LILAC)
            .glass(0.8);
        fx.tool(t);
        for i in 0..5u64 {
            let own = (s.t * 2.6 + i as f64 / 5.0).fract();
            let q = (p.0 + 0.5 * rnd2(s.seed, i), p.1 + 0.3 + 1.3 * own);
            fx.puff(up(q, MID), 0.4, mix(HAIR, LILAC, 0.4), own, s.seed + i);
        }
    }
    fx.pose(
        s.who,
        Pose {
            roll: 8.0 * x,
            off: (0.0, 0.12),
            ..Pose::REST
        },
    );
}

/// Where the hair rubs: smoke that grows from a wisp to a cloud, sparks thrown off to the side the bow goes.
fn rub(fx: &mut Fx, s: &Strike, c: P, way: f64, x: f64, hot: f64) {
    let p = polar(c, way, -1.05);
    let across = way + PI / 2.0;
    for i in 0..9u64 {
        let own = (s.t * 1.5 + i as f64 / 9.0).fract();
        if (i as f64) < 3.0 + 7.0 * hot {
            let q = (
                c.0 + 0.7 * rnd2(s.seed, i) + 0.6 * own * rnd2(s.seed, 20 + i),
                c.1 - 0.9 - (1.7 + 1.6 * hot) * own,
            );
            fx.puff(
                up(q, MID + 1.2),
                0.40 + 0.30 * hot,
                mix(SMOKE, WHITE, 0.45 - 0.4 * hot),
                own,
                s.seed + i,
            );
        }
    }
    // first a little flame, then three, behind the glass
    for (i, (x, from, high)) in [(-0.15, 0.5, 2.0), (-0.85, 1.0, 1.5), (0.75, 1.5, 1.6)]
        .into_iter()
        .enumerate()
    {
        let k = pop(s.on(from, from + 0.3)) * (0.75 + 0.35 * s.on(from, 2.0));
        flame(
            fx,
            up((c.0 + x, c.1 - 0.25), LOW),
            high * k,
            1.0 * k,
            s.t + 0.6 * i as f64,
            s.seed + 40 + i as u64,
        );
    }
    let to = if x > 0.0 { across } else { across + PI };
    for i in 0..3u64 {
        let every = 0.12;
        let age = (s.t / every + i as f64 / 3.0).fract() * every * 3.0;
        fx.embers(
            up(p, MID + 0.6),
            Some(to),
            age,
            0.36,
            4,
            8.0,
            FIRE[1],
            s.seed + i + (s.t / every) as u64,
        );
    }
    fx.lit(up(p, 2.2), FIRE[1], 0.5 + 0.8 * hot, 2.4);
}

/// A comic flame standing on `at`, `h` high and `w` wide, flickering by itself.
fn flame(fx: &mut Fx, at: P3, h: f64, w: f64, t: f64, seed: u64) {
    if h < 0.1 {
        return;
    }
    let mut tool = Tool::new(Place::facing(at, 0.0));
    let q = |n: u64| sin(t * (9.0 + 3.0 * rnd(seed, n)) + TAU * rnd(seed, 30 + n));
    for (i, col) in FIRE.into_iter().enumerate() {
        let k = [1.0, 0.68, 0.36][i];
        let (w, h) = (w * k, h * (k + 0.06));
        let sway = 0.16 * w * q(1);
        let pts = smooth(
            &[
                (0.0, -0.06 * h),
                (0.44 * w, 0.02 * h),
                (0.54 * w, 0.26 * h),
                (0.34 * w + 0.08 * w * q(2), 0.5 * h),
                (0.36 * w, 0.72 * h + 0.05 * h * q(3)),
                (0.12 * w + sway, 0.62 * h),
                (0.02 * w + 1.6 * sway, h * (1.0 + 0.08 * q(4))),
                (-0.2 * w + sway, 0.6 * h),
                (-0.38 * w, 0.8 * h + 0.06 * h * q(5)),
                (-0.4 * w, 0.45 * h),
                (-0.54 * w, 0.24 * h),
                (-0.42 * w, 0.02 * h),
                (0.0, -0.06 * h),
            ],
            3,
        );
        tool.slab(&pts, col).flat();
    }
    fx.tool(tool);
}

/// On three it burns: the ball sits in a fire, sooty, and the bow comes round at once with a fat marshmallow on its point.
/// White, golden, brown ... it looks away for a moment, and the marshmallow has caught fire itself. It goes home like a torch.
fn campfire(fx: &mut Fx, s: &Strike, c: P, ball: Option<usize>) {
    let lit = pop(seg(s.since(2.0), 0.0, 0.14)) * (1.0 - ei(s.on(3.55, 3.95)));
    for (i, (x, y, h)) in [
        (-0.95, 0.15, 1.5),
        (0.95, 0.15, 1.6),
        (-0.5, -0.45, 2.1),
        (0.55, -0.45, 2.0),
        (0.0, -0.6, 2.6),
    ]
    .into_iter()
    .enumerate()
    {
        let one = i as u64;
        flame(
            fx,
            up((c.0 + x, c.1 + y), LOW),
            h * lit,
            1.35,
            s.t + 0.7 * i as f64,
            s.seed + one,
        );
    }
    fx.lit(up(c, 2.6), FIRE[1], 1.5 * lit * (0.94 + 0.06 * sin(s.t * 23.0)), 4.0);
    fx.embers(
        up(c, MID),
        Some(-PI / 2.0),
        s.since(2.0),
        0.9,
        12,
        8.0,
        FIRE[1],
        s.seed + 5,
    );
    // out it goes, in a puff
    for i in (0..4u64).filter(|_| s.b > 3.55) {
        let q = (c.0 + 0.9 * rnd2(s.seed, 60 + i), c.1 - 0.9 - 1.6 * s.on(3.6, 4.5));
        fx.puff(
            up(q, MID + 0.6),
            0.75,
            mix(SMOKE, WHITE, 0.55),
            s.on(3.5 + 0.1 * i as f64, 4.45),
            s.seed + i,
        );
    }
    if ball.is_some() {
        soot(fx, c, s.on(1.4, 2.2) * (1.0 - s.on(3.6, 4.3)), s.seed);
    }
    // the bow, gone off to the shooter's side, holds its point into the flames, away from the numbers
    let d = s.dir();
    let comes = eo(s.on(1.98, 2.3));
    let goes = eio(s.on(3.7, 4.3));
    let burns = pop(s.on(3.35, 3.55));
    // (it starts: it burns! and it is waved about, which does not help)
    let waves = 0.34 * sin(TAU * 3.0 * (s.b - 3.45)) * s.on(3.45, 3.5) * (1.0 - s.on(3.75, 3.85));
    let held = -0.42 + 0.05 * sin(s.t * 6.0) + waves;
    let way = if d > 0.0 { held } else { PI - held };
    let over = if d > 0.0 {
        (c.0 - 1.75, c.1 - 1.25)
    } else {
        (c.0 + 2.05, c.1 - 0.35)
    };
    let near = off(over, way, -7.0 * (1.0 - comes), 0.0);
    let point = along(near, off(s.me, way, 2.0, 0.0), goes);
    let k = pop(s.on(1.95, 2.15)) * (1.0 - ei(s.on(4.1, 4.35)));
    if k <= 0.05 {
        return;
    }
    let spun = way - d * TAU * eio(s.on(3.7, 4.25));
    let b = Bow {
        long: 4.6 * k,
        k,
        hair: d,
        bend: 0.08,
        ..BOW
    };
    let h = MID + 1.4 + 2.0 * bump(goes);
    bow(fx, up(polar(point, spun, -0.5 * b.long), h), spun, b);
    let fat = 1.55 * k;
    let sits = polar(point, spun, 0.4 * fat);
    if burns > 0.05 {
        flame(
            fx,
            up((sits.0, sits.1 + 0.3), h + 0.05),
            2.7 * burns * k,
            1.9 * k,
            1.3 * s.t,
            s.seed + 9,
        );
        fx.lit(up(sits, h), FIRE[1], 0.8 * burns * k, 2.6);
    }
    marshmallow(fx, up(sits, h + 0.1), spun, fat, s.on(2.4, 3.3), s.t);
}

/// A marshmallow on the point of the bow, `done` from white to golden brown, turning as it toasts.
fn marshmallow(fx: &mut Fx, at: P3, way: f64, k: f64, done: f64, t: f64) {
    // (a square with round corners)
    let body = |rx: f64, ry: f64, c: P| -> Vec<P> {
        let round = |v: f64| if v < 0.0 { -(-v).sqrt() } else { v.sqrt() };
        (0..24)
            .map(|i| TAU * f64::from(i) / 24.0)
            .map(|a| (c.0 + rx * round(cos(a)), c.1 + ry * round(sin(a))))
            .collect()
    };
    let white = hex(0xfff6ee);
    // (white, golden, and in the end nearly black)
    let toast = if done < 0.6 {
        mix(white, hex(0xf2b04e), done / 0.6)
    } else {
        mix(hex(0xf2b04e), hex(0x6e3a1e), (done - 0.6) / 0.4)
    };
    let mut m = Tool::new(Place::facing(at, way).scaled(k, k));
    m.slab(&body(0.52, 0.44, (0.0, 0.0)), toast);
    // the browned side of it comes round and goes again
    let side = 0.2 * sin(t * 5.0);
    m.slab(&body(0.4, 0.13, (0.02, side)), mix(toast, hex(0x8a4a1c), 0.75 * done))
        .flat();
    m.slab(&body(0.3, 0.05, (-0.04, 0.29)), WHITE).flat();
    fx.tool(m);
}

/// Soot on the glass at `c`, `a` strong.
fn soot(fx: &mut Fx, c: P, a: f64, seed: u64) {
    if a < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::page(MID + 0.4));
    for (i, (x, y, r)) in [(-0.32, -0.42, 0.42), (0.4, -0.2, 0.34), (-0.1, 0.45, 0.3)]
        .into_iter()
        .enumerate()
    {
        t.slab(&blob((c.0 + x, c.1 + y), r, 1.0, seed + i as u64), INK)
            .flat()
            .glass(0.42 * a);
    }
    fx.tool(t);
}

/// What the tremolo leaves: the bow's burnt track in the paper, brown at its edge, and its hair's five fine lines.
fn burnt(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first() else { return };
    let a = s.on(0.2, 2.2);
    if a <= 0.0 {
        return;
    }
    let way = s.shots.first().map_or(s.way, |shot| shot.at(1.0).1);
    let c = polar(m.at, way, -0.15);
    let across = way + PI / 2.0;
    let long = |r: f64, k: f64| -> Vec<P> {
        (0..=14)
            .map(|i| f64::from(i) / 7.0 - 1.0)
            .map(|x| (x, 1.0))
            .chain((0..=14).map(|i| (1.0 - f64::from(i) / 7.0, -1.0)))
            .enumerate()
            .map(|(i, (x, v))| {
                let wild = 0.8 + 0.4 * rnd(s.seed, i as u64);
                off(c, across, r * x, v * k * wild * (1.0 - 0.75 * x * x))
            })
            .collect()
    };
    fx.stain()
        .poly(&long(2.7, 0.8), hex(0xb98a4e), 0.5 * a)
        .poly(&long(2.3, 0.52), hex(0x6b4426), 0.6 * a)
        .poly(&long(1.8, 0.26), hex(0x2c1c18), 0.7 * a);
}

// ---- SCREECH: a bow as long as the page is high

/// The page's staves as it prints them, in page units: the top line of each, how far apart its five lines are, and where
/// they start and end across the page.
const STAVES: [f64; 4] = [38.0, 130.0, 222.0, 314.0];
const GAP: f64 = 9.0;
const ENDS: (f64, f64) = (112.0, 608.0);

/// How many balls a page unit is.
fn unit(s: &Strike) -> f64 {
    s.page.1 / PAGE_H
}

/// When the great bow lands on the page, starts and has run off it, in beats; how many beats of its way before the first
/// ball it stands.
const LANDS: f64 = -2.0;
const STARTS: f64 = -1.5;
const LEAVES: f64 = 1.25;
const BEFORE: f64 = 1.9;
/// How many strokes it is drawn a beat, and how far each way, in balls.
const STROKES: f64 = 2.0;
const DRAWN: f64 = 1.1;

/// Where the great bow is.
struct Great {
    /// How many balls a beat it runs over the page.
    speed: f64,
    /// The straight line that comes nearest to the wave's own front: how far it is ahead in the page's middle row, and how
    /// much it leans, in balls a ball down the page.
    line: (f64, f64),
    /// How far it has run since the first ball was reached, and how far short of it it stood before it started.
    ahead: f64,
    stood: f64,
    /// How far it is drawn down the page.
    drawn: f64,
    /// The rows its tip and its frog are in: past the first and the last of those it runs over, so that one sees all of it.
    top: f64,
    foot: f64,
}

impl Great {
    fn new(s: &Strike) -> Great {
        // as fast as the balls it hits lie apart, so that its hair stays as straight as it can
        let n = s.blows.len().max(1) as f64;
        let (x, slot) = (s.blows.iter()).fold((0.0, 0.0), |(x, t), b| (x + b.at.0 / n, t + b.slot as f64 / n));
        let (up_, down) = s.blows.iter().fold((0.0, 0.0), |(a, d), b| {
            let t = b.slot as f64 - slot;
            (a + t * (b.at.0 - x) * s.dir(), d + t * t)
        });
        let speed = if down > 0.0 {
            (2.0 * up_ / down).clamp(3.0, 7.0)
        } else {
            4.0
        };
        let mid = s.page.1 / 2.0;
        let leads: Vec<P> = (s.blows.iter())
            .map(|b| (b.at.1 - mid, b.at.0 * s.dir() - speed * 0.5 * b.slot as f64))
            .collect();
        let line = if leads.is_empty() {
            (s.to.0 * s.dir(), 0.0)
        } else {
            nearest_line(&leads)
        };
        // from rest to its speed as the first ball is reached, and off with a rush at the end
        let h = -STARTS;
        let u = seg(s.b, STARTS, 0.0);
        let way = if s.b < 0.0 {
            -BEFORE * (2.0 * u * u * u - 3.0 * u * u + 1.0) + h * (u * u * u - u * u)
        } else {
            let more = (s.b - LEAVES).max(0.0);
            s.b + 3.0 * more * more
        };
        // over all it strikes, and no farther: its tip would be under the bars
        let rows = |i: &dyn Fn(f64, f64) -> f64, from: f64| {
            (s.blows.iter().map(|b| b.at.1))
                .chain(s.foes.iter().map(|f| f.at.1))
                .fold(from, |a, y| i(a, y))
        };
        let (first, last) = (rows(&|a, y| a.min(y), s.to.1), rows(&|a, y| a.max(y), s.to.1));
        let spare = (3.6 - 0.5 * (last - first)).max(0.0);
        let top = (first - 2.0 - spare).max(-0.6);
        let foot = (last + 3.4 + spare).min(s.page.1 + 0.6);
        // one short scratch to try it, then to and fro without a rest
        let tries = bump(s.on(-1.9, -1.6)) * 0.6;
        let goes = seg(s.b, STARTS, STARTS + 0.3);
        Great {
            speed,
            line,
            ahead: speed * way,
            stood: -speed * BEFORE,
            drawn: DRAWN * goes * sin(TAU * STROKES * (s.b - STARTS)) + tries,
            top,
            foot,
        }
    }

    /// The line of its hair in the page's row `y` as it reaches the balls: nearly straight, bent a little by those it
    /// hangs on.
    fn row(&self, s: &Strike, y: f64) -> f64 {
        let straight = s.dir() * (self.line.0 + self.line.1 * (y - s.page.1 / 2.0));
        let bent = s.front(y, self.speed) - s.dir() * self.speed * s.b;
        lerp(straight, bent, 0.3)
    }

    /// Where its hair is in the row `y`.
    fn hair(&self, s: &Strike, y: f64) -> f64 {
        self.row(s, y) + s.dir() * self.ahead
    }

    /// Where it stood in that row.
    fn start(&self, s: &Strike, y: f64) -> f64 {
        self.row(s, y) + s.dir() * self.stood
    }
}

/// The straight line nearest to these points: its height at 0 and how steep it is, which is held so that a bow still
/// stands more or less upright.
fn nearest_line(pts: &[P]) -> (f64, f64) {
    let n = pts.len() as f64;
    let (x, y) = pts.iter().fold((0.0, 0.0), |(x, y), p| (x + p.0 / n, y + p.1 / n));
    let (up_, down) = (pts.iter()).fold((0.0, 0.0), |(a, d), p| {
        (a + (p.0 - x) * (p.1 - y), d + (p.0 - x) * (p.0 - x))
    });
    let steep = if down > 0.0 { (up_ / down).clamp(-0.3, 0.3) } else { 0.0 };
    (y - steep * x, steep)
}

fn screech(fx: &mut Fx, s: &Strike) {
    let great = Great::new(s);
    for (i, m) in s.mates.iter().enumerate() {
        let b = -4.0 + 0.22 * i as f64;
        muffs(fx, s, m.ball, m.at, [b, 3.5], i == 0, VIOLET);
    }
    jagged_staves(fx, s, &great);
    shiver(fx, s);
    for (i, b) in s.blows.iter().enumerate() {
        crazed(fx, s, b);
        if !s.blows[..i].iter().any(|x| x.ball == b.ball) {
            on_end(fx, s, b, i);
        }
    }
    // and one of them has ear defenders too, and puts them on half a beat too late
    let gone = |b: &Blow| (s.blows.iter()).any(|x| x.ball == b.ball && (x.popped || x.shell));
    if let Some(b) = (s.blows.iter().rev()).find(|b| b.kind == HitKind::Own && !gone(b) && !b.friendly && !b.shielded) {
        let on = 0.5 * b.slot as f64 + 0.5;
        muffs(fx, s, b.ball, b.at, [on, 3.3], false, mix(b.glass, WHITE, 0.25));
    }
    great_bow(fx, s, &great);
}

/// How hard the enemies shiver as they hear it coming.
fn afraid(s: &Strike) -> f64 {
    eio(s.on(STARTS, STARTS + 0.6)) * (1.0 - s.on(1.6, 2.2))
}

/// Where the ball `ball` at `at` leans to then: over to the one that stands nearest; how far from its place that takes it, and
/// at what angle.
fn huddles(s: &Strike, ball: usize, at: P) -> (P, f64) {
    let near = (s.foes.iter())
        .filter(|o| o.ball != ball)
        .min_by(|a, b| dist(a.at, at).total_cmp(&dist(b.at, at)));
    let to = near.map_or(if s.dir() > 0.0 { 0.0 } else { PI }, |o| angle(at, o.at));
    let k = afraid(s);
    let shakes = 0.06 * sin(s.t * 92.0 + 2.0 * ball as f64);
    (off((0.0, 0.0), to, 0.42 * k, shakes * k), to)
}

/// The enemies hear it coming: each of them shivers, and leans over to the one that stands nearest.
fn shiver(fx: &mut Fx, s: &Strike) {
    let k = afraid(s);
    if k <= 0.0 {
        return;
    }
    for (i, f) in s.foes.iter().enumerate() {
        let (by, to) = huddles(s, f.ball, f.at);
        fx.pose(
            f.ball,
            Pose {
                off: by,
                roll: 5.0 * k * sin(s.t * 77.0 + i as f64),
                squash: -0.08 * k,
                way: to,
                ..Pose::REST
            },
        );
    }
}

/// How thick the great bow is next to the one it fights with, how far its stick is bent away from the hair, and the beats it
/// comes in from beyond the page's upper edge and is there, slantwise, all of it to be seen from its tip to its frog.
const HUGE: f64 = 2.6;
const BENT: f64 = 0.75;
const COMES: [f64; 2] = [-3.6, -3.1];

/// The great bow over the whole height of the page: it comes in slantwise, all of it, stands up with a thump, is tried once,
/// and runs over the enemy.
fn great_bow(fx: &mut Fx, s: &Strike, g: &Great) {
    let d = s.dir();
    if s.b < COMES[0] || s.b > 2.6 {
        return;
    }
    if s.b < LANDS {
        let mid = 0.5 * (g.top + g.foot);
        let comes = eo(s.on(COMES[0], COMES[1]));
        let stands = ei(s.on(-2.4, LANDS));
        // (where it will stand; where it lies in the picture before)
        let last = (g.hair(s, mid) - 0.33 * HUGE * d, mid);
        // (the camera is on its way from the shooter to the enemies: the bow goes along, so that all of it is seen)
        let first = (
            s.me.0 + (1.3 + 1.3 * s.on(COMES[1], -2.4)) * d,
            0.5 * (s.me.1 + 0.62 * s.page.1),
        );
        let at = along((first.0 - 7.0 * d, first.1 - 21.0), first, comes);
        let at = along(at, last, stands);
        let slant = 0.66 + 0.05 * ring(s.since(COMES[1]), 2.0, 0.5);
        let way = -PI / 2.0 + d * slant * (1.0 - stands);
        let long = lerp(12.6, g.foot - g.top, stands);
        bow(
            fx,
            up(at, MID + 1.2 + 2.0 * (1.0 - comes) + 1.5 * bump(stands)),
            way,
            Bow {
                long,
                k: HUGE * lerp(0.8, 1.0, stands),
                hair: d,
                bend: BENT,
                ..BOW
            },
        );
        // a glint runs to its tip
        let tip = polar(at, way, 0.5 * long);
        fx.star(up(tip, MID + 3.0), 2.0, WHITE, s.since(COMES[1]), s.seed + 2);
        return;
    }
    let (top, foot) = (g.top, g.foot);
    let h = MID + 0.9 + 0.5 * bump(s.on(LANDS, LANDS + 0.25));
    let row = |y: f64| g.hair(s, y.clamp(1.0, s.page.1 - 1.0));
    const N: i32 = 16;
    let rows: Vec<P> = (0..=N)
        .map(|i| {
            let y = lerp(top, foot, f64::from(i) / f64::from(N));
            (row(y), y + g.drawn)
        })
        .collect();
    // the stick runs behind the hair, bent away from it in its middle
    let behind = |p: &P, i: usize| {
        let v = i as f64 / f64::from(N) * 2.0 - 1.0;
        (p.0 - d * (1.3 + 0.75 * (1.0 - v * v)), p.1)
    };
    let stick: Vec<P> = rows.iter().enumerate().map(|(i, p)| behind(p, i)).collect();
    let mut t = Tool::new(Place::page(h));
    t.taper(&rows, 0.36, 0.36, HAIR);
    for by in [-0.13, 0.13] {
        let line: Vec<P> = rows.iter().map(|p| (p.0 + by, p.1)).collect();
        t.taper(&line, 0.035, 0.035, mix(HAIR, WOOD, 0.35)).flat();
    }
    t.taper(&stick, 0.34, 0.5, WOOD).metal();
    t.taper(&stick[13..16], 0.56, 0.56, VIOLET);
    // its head at the top, its frog at the foot
    let (a, b) = (rows[0], stick[0]);
    t.slab(
        &[
            (b.0 - 0.5 * d, b.1 + 0.9),
            (b.0 - 0.45 * d, b.1 - 0.5),
            (a.0 + 0.65 * d, a.1 - 0.2),
            (a.0 + 0.6 * d, a.1 + 0.55),
        ],
        HAIR,
    );
    let (a, b) = (rows[N as usize], stick[N as usize]);
    let (x0, x1) = (b.0 - 0.75 * d, a.0 + 0.6 * d);
    t.bar(x0.min(x1), a.1 - 1.9, x0.max(x1), a.1 + 0.4, EBONY)
        .dot((0.5 * (x0 + x1), a.1 - 0.8), 0.5, PEARL)
        .bar(b.0 - 0.4, a.1 + 0.4, b.0 + 0.4, a.1 + 1.1, SILVER)
        .metal();
    fx.tool(t);
    // it thumps down, and rosin snows off it
    let c = (row(0.5 * (top + foot)), 0.5 * (top + foot));
    let down = s.since(LANDS);
    for i in 0..5u64 {
        let p = rows[2 + 3 * i as usize];
        fx.dust((p.0, p.1), 1.5, seg(down, -0.02, 0.7), s.seed + i);
    }
    let moves = s.on(STARTS, STARTS + 0.4) * (1.0 - s.on(1.8, 2.2));
    for i in 0..(12.0 * moves) as u64 {
        let own = (s.t * 2.2 + rnd(s.seed, i)).fract();
        let p = rows[1 + (i as usize * 5) % 14];
        let q = (p.0 - d * (3.0 + 2.2 * own), p.1 + 0.8 * rnd2(s.seed, 30 + i));
        fx.puff(up(q, MID + 0.4), 0.42, mix(HAIR, LILAC, 0.25), own, s.seed + i);
    }
    // the noise runs ahead of it in jagged fronts
    for i in 0..3 {
        let own = (s.b * 2.0 + f64::from(i) / 3.0).rem_euclid(1.0);
        let a = moves * (1.0 - own) * 0.9;
        let line: Vec<(P, f64)> = (0..=36)
            .map(|j| {
                let y = lerp(top, foot, f64::from(j) / 36.0);
                let spike = if j % 2 == 0 { 0.45 } else { -0.45 };
                ((row(y) + d * (0.9 + 4.2 * own + spike), y), 0.07 + 0.05 * (1.0 - own))
            })
            .collect();
        fx.band(LOW, line, VIOLET, 0.4, false, a);
    }
    fx.lit(up(c, 2.4), LILAC, 1.1 * moves, 5.0);
}

/// How far up and down the lines of the staves have been thrown where the bow went over them `by` balls ago: wild behind
/// it, and jagged for good.
fn wild(by: f64) -> f64 {
    0.16 + 0.75 * fade(by.max(0.0), 6.0)
}

/// The staves' lines in the enemy's half, from where the bow stood to `to(y)`: each a jagged line, thrown about by `how`
/// at the point the bow left so many balls ago.
fn jagged_lines(s: &Strike, g: &Great, to: impl Fn(f64) -> f64, how: impl Fn(f64) -> f64) -> Vec<Vec<P>> {
    let (d, u) = (s.dir(), unit(s));
    let far = if d > 0.0 { ENDS.1 } else { ENDS.0 } * u;
    let mut all = Vec::new();
    for (k, top) in STAVES.into_iter().enumerate() {
        for i in 0..5 {
            let y = (top + GAP * f64::from(i)) * u;
            let (from, now) = (g.start(s, y), to(y));
            let to = if (now - far) * d > 0.0 { far } else { now };
            let long = (to - from) * d;
            if long < 0.4 {
                continue;
            }
            let n = (long / 0.36).ceil() as u64;
            let one = s.seed + 100 * k as u64 + 7 * i as u64;
            let pts = (0..=n)
                .map(|j| {
                    let x = lerp(from, to, j as f64 / n as f64);
                    let edge = seg((x - from) * d, 0.0, 1.2);
                    let up_ = if j % 2 == 0 { 1.0 } else { -1.0 };
                    let throw = up_ * (0.45 + 0.75 * rnd(one, j)) * how((now - x) * d) * edge;
                    (x, y + throw)
                })
                .collect();
            all.push(pts);
        }
    }
    all
}

/// The lines go wild behind the bow.
fn jagged_staves(fx: &mut Fx, s: &Strike, g: &Great) {
    if s.b < STARTS || s.b > 4.0 {
        return;
    }
    let shakes = 0.6 + 0.4 * sin(s.t * 70.0);
    let calm = 1.0 - s.on(1.5, 3.5);
    let lines = jagged_lines(
        s,
        g,
        |y| g.hair(s, y),
        |by| wild(by) * lerp(1.0, shakes, calm * fade(by.max(0.0), 5.0)),
    );
    let dry = s.on(1.4, 3.4);
    let mut pen = fx.paper();
    for pts in &lines {
        pen.stroke(
            pts,
            lerp(0.1, FINE, dry),
            lerp(0.1, FINE, dry),
            mix(VIOLET, PRINT, dry),
            1.0,
        );
    }
}

/// How the lines are printed once they are dry again: a little darker than the page's own.
const PRINT: Col = hex(0x7a6a68);
const FINE: f64 = 0.06;

/// What the screech leaves: the enemy's staves will never be straight again.
fn jangled(fx: &mut Fx, s: &Strike) {
    if s.b < 3.4 {
        return;
    }
    let g = Great::new(s);
    let end = if s.dir() > 0.0 { s.page.0 } else { 0.0 };
    let lines = jagged_lines(s, &g, |_| end, |_| wild(99.0));
    let mut pen = fx.stain();
    for pts in &lines {
        pen.stroke(pts, FINE, FINE, PRINT, 0.9);
    }
}

/// Ear defenders in the colour `col`, clapped on the ball `ball` at `at` at the first of the two beats `when` and taken off at
/// the second; when all is quiet the first of its own side lifts one side of them to listen (`curious`).
fn muffs(fx: &mut Fx, s: &Strike, ball: usize, at: P, when: [f64; 2], curious: bool, col: Col) {
    let b = when[0];
    let on = ei(s.on(b, b + 0.22));
    let away = ei(s.on(when[1], when[1] + 0.5));
    if on <= 0.0 || away >= 1.0 {
        return;
    }
    let clapped = s.since(b + 0.22);
    let shut = ring(clapped, 6.0, 0.3);
    let listens = if curious {
        eio(s.on(2.5, 2.75)) * (1.0 - eio(s.on(3.2, 3.4)))
    } else {
        0.0
    };
    let wince = 0.07 * (s.on(STARTS, STARTS + 0.2) - s.on(1.6, 2.0) + bump(s.on(-2.0, -1.6)));
    let y = -3.0 * (1.0 - on) - 3.0 * away;
    let wide = 1.12 + 0.35 * (1.0 - on) + 0.12 * shut + 0.3 * away - wince;
    let k = 1.0 - away;
    let shake = wince * sin(s.t * 88.0 + ball as f64);
    let mut t = Tool::new(Place::facing(up((at.0 + shake, at.1 + y), MID + 0.7), 0.0).scaled(k, k));
    let band: Vec<P> = (0..=12)
        .map(|j| {
            let an = PI * f64::from(j) / 12.0;
            (wide * cos(an), 0.1 + 1.12 * sin(an))
        })
        .collect();
    t.taper(&band, 0.14, 0.14, EBONY).metal();
    for side in [-1.0, 1.0] {
        let lifted = if side > 0.0 { listens } else { 0.0 };
        let x = side * (wide + 0.75 * lifted);
        let y = 0.55 * lifted;
        t.oval((x - 0.14 * side, y), 0.26, 0.56, EBONY)
            .oval((x + 0.12 * side, y), 0.32, 0.64, col)
            .oval((x + 0.18 * side, y + 0.1), 0.1, 0.3, mix(col, WHITE, 0.6));
    }
    fx.tool(t);
    fx.pose(
        ball,
        Pose {
            off: (shake, 0.0),
            squash: -0.12 * fade(clapped, 0.2) - wince,
            way: 0.0,
            roll: -12.0 * listens,
            ..Pose::REST
        },
    );
}

/// The screech goes through them to the bone: a short stubble as they hear it coming, and as the bow goes over the ball all
/// its hair stands on end, a shock of it in a colour of its own (the `i`th); then it goes limp and hangs down.
fn on_end(fx: &mut Fx, s: &Strike, b: &Blow, i: usize) {
    if b.shielded || b.friendly {
        return;
    }
    const TUFTS: usize = 9;
    let d = s.dir();
    // (if the ball goes, its hair still stands there for a moment, and then drops on the bare mat)
    let bare = (s.blows.iter()).find(|x| x.ball == b.ball && x.popped && x.landed());
    let drops = bare.map_or(0.0, |x| ei(seg(x.age, 0.5, 0.74)));
    let limp = eio(s.on(2.3, 2.75)).max(0.8 * drops);
    let (long, blown) = if b.age < 0.0 {
        (0.3 * pop(s.on(-1.35, -1.1)), 0.05 * sin(s.t * 90.0 + i as f64))
    } else {
        (
            lerp(0.3, 1.0, pop(seg(b.now, 0.0, 0.16))) * (1.0 - 0.45 * limp),
            0.42 * d * ring(b.now, 3.2, 0.35) + 0.03 * sin(s.t * 96.0) * (1.0 - limp),
        )
    };
    let k = 1.0 - ei(s.on(3.0, 3.4));
    if long <= 0.02 || k <= 0.03 {
        return;
    }
    let by = if b.age < 0.0 {
        huddles(s, b.ball, b.at).0
    } else {
        (0.12 * sin(b.now * 190.0) * fade(b.now, 1.3), 0.0)
    };
    let by = (by.0, by.1 + drops);
    let one = s.seed + 31 * b.ball as u64;
    // a tuft's root, or its tip: in the middle they are the longest; as they go limp they part and hang down on both sides
    let at = |v: f64, out: f64| {
        let a = PI * (0.5 - 0.4 * v);
        let far = 1.0 + out * (1.0 - 0.35 * v * v);
        let p = (
            far * cos(a) * (1.0 + 0.35 * limp) + blown * out,
            far * sin(a) - limp * out * (0.35 + 1.3 * v * v),
        );
        (p.0 * k, p.1 * k)
    };
    let part = |j: usize| (j as f64 + 0.5) / TUFTS as f64 * 2.0 - 1.0;
    let tip = |j: usize| at(part(j), long * (1.65 + 0.55 * rnd(one, j as u64)));
    let mut edge = vec![
        at(-1.0, 0.0),
        at(-0.6, -0.25),
        at(0.0, -0.3),
        at(0.6, -0.25),
        at(1.0, 0.0),
    ];
    edge.reverse();
    let mut crown: Vec<P> = Vec::new();
    for j in 0..TUFTS {
        crown.push(tip(j));
        if j + 1 < TUFTS {
            crown.push(at(0.5 * (part(j) + part(j + 1)), 0.78 * long));
        }
    }
    crown.extend(edge);
    let col = HAIRS[(i + (s.seed % 4) as usize) % HAIRS.len()];
    let mut t = Tool::new(Place::facing(up((b.at.0 + by.0, b.at.1 + by.1), LOW + 0.1), 0.0));
    t.slab(&crown, col);
    for j in 0..TUFTS {
        let v = part(j);
        t.taper(&[at(v, 0.0), at(v, 0.9 * long)], 0.09 * k, 0.03 * k, mix(col, INK, 0.3))
            .flat();
        t.taper(
            &[at(v + 0.07, 0.3 * long), at(v + 0.05, 1.05 * long)],
            0.05 * k,
            0.02 * k,
            mix(col, WHITE, 0.6),
        )
        .flat();
    }
    fx.tool(t);
}

/// The colours their hair turns out to have: no two beside each other have the same, and each time others.
const HAIRS: [Col; 4] = [hex(0xff7ab8), hex(0xb6e34c), hex(0x6aa8ff), hex(0x4fe0c8)];

/// The ball's glass crazed from rim to rim, trembling; it has healed by the end of the bar.
fn crazed(fx: &mut Fx, s: &Strike, b: &Blow) {
    if b.age < 0.0 || b.popped || b.shielded {
        return;
    }
    let left = 1.0 - seg(s.b, 2.6, 3.6);
    let rings_ = sin(b.now * 190.0) * fade(b.now, 1.3);
    fx.pose(
        b.ball,
        Pose {
            off: (0.12 * rings_, 0.0),
            roll: 5.0 * rings_,
            ..Pose::REST
        },
    );
    if left <= 0.0 {
        return;
    }
    let grown = eo(seg(b.now, 0.0, 0.12));
    let c = (b.at.0 + 0.12 * rings_, b.at.1);
    let seed = s.seed + 13 * b.ball as u64;
    let heart = polar(c, TAU * rnd(seed, 1), 0.22);
    const RAYS: u64 = 7;
    let ray = |i: u64, step: u64| {
        let a = TAU * ((i % RAYS) as f64 + 0.7 * rnd(seed, 10 + i % RAYS)) / RAYS as f64;
        let bent = 0.5 * rnd2(seed, 40 + i % RAYS + 9 * step);
        // (from the heart of it out to the rim)
        along(
            heart,
            polar(c, a + bent, 0.97),
            [0.0, 0.42, 0.72, 1.0][step as usize] * grown,
        )
    };
    let mut lines: Vec<Vec<P>> = (0..RAYS).map(|i| (0..4).map(|step| ray(i, step)).collect()).collect();
    // two arcs between them, neither quite round
    lines.push((0..5).map(|i| ray(i, 1)).collect());
    lines.push((3..8).map(|i| ray(i, 2)).collect());
    for pts in &lines {
        for (by, wide, col) in [(0.05, 0.045, WHITE), (0.0, 0.032, mix(INK, VIOLET, 0.3))] {
            let line: Vec<(P, f64)> = pts.iter().map(|p| ((p.0 + by, p.1 + by), wide * left)).collect();
            fx.band(MID + 0.4, line, col, 0.0, false, 1.0);
        }
    }
}
