//! PIANO's show ([`Show`]): its four attacks as Bar Fight's page draws them. The concert grand in evening dress, whose
//! keys are its teeth, its fan and its dominoes. All four are new: in Boxing it throws single keys.
//!
//! - Ordinary, The ivories (steps, plain hit): a pair of joke-shop chattering teeth, their teeth piano keys, is wound up
//!   and hops along the steps, clack, clack, clack, bites, chatters on the enemy till its spring has run down, grins,
//!   and falls over. The second time it takes the enemy for gum: it chews, and blows a pink bubble with the enemy in it,
//!   bigger, bigger, and it bursts in its own face. The third time they are brushed, as one should after a meal, with a
//!   toothbrush as long as a ruler, and the enemy in them with them, till all is foam.
//! - LV2, SUSTAIN (trap): a white grand piano comes in on a rope, its bench on its lid. The bench slides off, tonk, over
//!   the enemy, who stands there between its legs: was that all? But the rope loses a strand a beat. Then the last one
//!   goes, for a moment nothing holds it, and the piano comes down: lid off, keys out, the ball in its belly.
//! - LV3, GLISSANDO (fan): a keyboard that is a lady's folding fan: it fans itself, shuts it, and opens it once over the
//!   whole other side, prrrt, a key under every ball; shuts it, and they stick in it like peas in a pod, tap, tap; flicks
//!   them home, and fans itself again.
//! - LOW, 88 KEYS (wave): all eighty-eight stand on end as dominoes, round the shooter and past every enemy, where a
//!   slab of ebony waits. The first gets a push. The last one stays up, thinks about it, and falls too.

use bf_core::dmath::pow;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2,
    seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Col, Fx, Hit, INK, LOW, MID, On, P3, Place, Pose, Shot, Show, Strike, Tool, WHITE, Wear, Worn, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(roll).marks(bitten).hit(Hit {
        star: 0.8,
        dust: 0.5,
        ..Hit::FULL
    }),
    lv2: Act::new(sustain).marks(pressed).hit(Hit {
        star: 0.55,
        ..Hit::FULL
    }),
    lv3: Act::new(glissando).marks(curve_of_keys).hit(Hit {
        star: 0.9,
        dust: 0.5,
        ..Hit::FULL
    }),
    low: Act::new(dominoes).marks(road).hit(Hit {
        star: 1.0,
        dust: 0.5,
        ..Hit::FULL
    }),
    wears: Some(hanging),
};

/// Its keys, its lacquer, its brass and the blue felt it is lined with.
const IVORY: Col = hex(0xfff8e8);
const IVORY_LO: Col = hex(0xc9bfa8);
const EBONY: Col = hex(0x24242e);
const LACQUER: Col = hex(0x2b2b38);
const BRASS: Col = hex(0xe8b84a);
/// The concert grand on its rope is a white one: its lid, its case, the shine on it.
const LID: Col = hex(0xfffaf0);
const CASE: Col = hex(0xcdbfae);
const SHINE: Col = hex(0xe7ddd0);
const FELT: Col = hex(0x3f7fe8);

// ---- The ivories: a pair of chattering teeth

/// How big the teeth are, and how far from their hinge what they bite lies.
const TEETH: f64 = 0.96;
const GRIP: f64 = 2.05;
/// How far each jaw stands open: round a ball, and before the bite.
const ROUND: f64 = 0.51;
const WIDE: f64 = 0.86;
/// The hops from the ball to the enemy, one an eighth.
const HOPS: i32 = 6;

/// How the teeth stand: how far each jaw is open, how far the key in their back is wound, how far their feet hang down,
/// which tooth is out.
struct Jaws {
    open: f64,
    wound: f64,
    feet: f64,
    out: Option<usize>,
}

/// A pair of teeth with their hinge at `at`, their mouth toward `way`; `flip` -1 keeps the pair of the right-hand side on
/// its feet.
fn teeth(fx: &mut Fx, at: P, h: f64, way: f64, flip: f64, k: f64, j: &Jaws) {
    let mut t = Tool::new(Place::facing(up(at, h), way).scaled(k, k * flip));
    let (gum, felt, shine) = (LACQUER, FELT, hex(0x9a9ab8));
    // the key in its back, a butterfly of brass that turns
    let wing = cos(j.wound);
    t.rod((-0.4, 0.0), (-1.15, 0.0), 0.10 * k, BRASS).metal();
    for side in [1.0, -1.0] {
        t.oval((-1.38, side * 0.42 * wing), 0.30, 0.36 * wing.abs() + 0.07, BRASS)
            .metal();
    }
    // its feet, in patent leather and spats
    for x in [0.55, 1.75] {
        let p = |dx: f64, dy: f64| {
            let (c, s) = (cos(j.open), sin(j.open));
            let (x, y) = (x + dx, -1.0 - j.feet * 0.35 + dy);
            (x * c + y * s, y * c - x * s)
        };
        t.rod(p(0.0, 0.2), p(0.0, -0.22), 0.11 * k, IVORY);
        t.taper(&[p(-0.08, -0.36), p(0.42, -0.40)], 0.20 * k, 0.15 * k, EBONY);
    }
    for side in [-1.0, 1.0] {
        let p = |x: f64, y: f64| {
            let (c, s) = (cos(j.open), sin(j.open));
            (x * c - y * s, side * (y * c + x * s))
        };
        let plate = |pts: &[P]| -> Vec<P> { pts.iter().map(|q| p(q.0, q.1)).collect() };
        // the whites, one after the other, then the blacks between them, then the gum they stand in
        for i in 0..7usize {
            if side > 0.0 && j.out == Some(i) {
                continue;
            }
            let x = 0.16 + 0.37 * i as f64;
            t.slab(
                &plate(&[(x, 0.02), (x + 0.34, 0.02), (x + 0.34, 0.60), (x, 0.60)]),
                IVORY,
            );
            t.slab(
                &plate(&[(x + 0.30, 0.02), (x + 0.37, 0.02), (x + 0.37, 0.60), (x + 0.30, 0.60)]),
                INK,
            )
            .flat();
        }
        for i in [0, 1, 3, 4, 5] {
            let x = 0.16 + 0.37 * f64::from(i) + 0.24;
            t.slab(
                &plate(&[(x, 0.24), (x + 0.22, 0.24), (x + 0.22, 0.60), (x, 0.60)]),
                EBONY,
            );
        }
        t.slab(
            &plate(&[
                (-0.50, 0.0),
                (-0.52, 0.50),
                (-0.20, 0.88),
                (0.50, 1.10),
                (1.50, 1.16),
                (2.35, 0.98),
                (2.84, 0.66),
                (2.84, 0.54),
                (0.10, 0.54),
                (0.0, 0.0),
            ]),
            gum,
        );
        t.slab(&plate(&[(0.06, 0.52), (2.84, 0.52), (2.84, 0.66), (0.02, 0.66)]), felt)
            .flat();
        // the lamp along its back
        t.taper(
            &plate(&[(0.0, 0.84), (0.6, 0.98), (1.5, 1.03), (2.2, 0.90)]),
            0.035 * k,
            0.035 * k,
            shine,
        )
        .flat();
    }
    t.dot((-0.18, 0.0), 0.24 * k, BRASS).metal();
    fx.tool(t);
}

/// Which of its three endings this turn has: they come one after the other.
fn nth(s: &Strike) -> usize {
    s.nth % 3
}

fn roll(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let flip = s.dir();
    let k = TEETH * pop(s.on(-4.0, -3.72));
    let way = shot.tail_at(1.0, 99.0);
    if way.len() < 2 || k < 0.05 {
        return;
    }
    // where their hinge comes down, hop by hop: from beside the ball to a grip's length before the enemy
    let last = shot.len
        + if matches!(shot.on, On::Ball | On::Dome) {
            1.0
        } else {
            0.0
        }
        - GRIP;
    let stop = |i: i32| {
        let u = f64::from(i.clamp(0, HOPS)) / f64::from(HOPS);
        let s = lerp(1.55, last.max(1.7), u);
        along_path(&way, s / shot.len)
    };
    let x = 2.0 * (s.b + 3.0);
    let i = x.floor() as i32;
    let u = seg(x - x.floor(), 0.12, 0.92);
    if s.age < 0.0 {
        let ((p, a), (q, b)) = (stop(i), stop(i + 1));
        let going = s.b > -3.0;
        let leap = if i + 1 >= HOPS { ei(u).sqrt() } else { eio(u) };
        let (at, an) = if going {
            ((lerp(p.0, q.0, leap), lerp(p.1, q.1, leap)), turn(a, b, eio(u)))
        } else {
            (p, a)
        };
        // wound up by the ball, a turn a quarter of a beat; then the spring lets go
        let wind = 4.0 * s.on(-3.72, -3.0);
        let crank = wind.floor() + eo((wind - wind.floor()) * 1.6);
        let run = s.since(-3.0).max(0.0);
        let air = if going { bump(u) } else { 0.0 };
        let last_leap = going && i + 1 >= HOPS;
        let open = if !going {
            0.10 + 0.05 * crank + 0.03 * sin(s.t * 80.0) * s.on(-3.7, -3.0)
        } else if last_leap {
            lerp(0.05, WIDE, eo(u * 2.2)) - (WIDE - ROUND) * ei(seg(u, 0.8, 1.0))
        } else {
            0.62 * pow(air, 0.7)
        };
        let jaws = Jaws {
            open,
            wound: if going { -run * 13.0 } else { crank * PI / 2.0 },
            feet: air,
            out: None,
        };
        let h = MID + 0.3 + if last_leap { 1.6 } else { 0.9 } * air;
        teeth(fx, at, h, an, flip, k, &jaws);
        if going && i >= 1 {
            // clack: where it comes down
            let since = (x - x.floor()) * 0.5 * s.beat;
            clack(fx, polar(stop(i).0, stop(i).1, 2.0), stop(i).1, since, 0.8);
        }
        let turned =
            fade((wind - wind.floor()) / 4.0 * 0.72 * s.beat, 0.12) * if wind > 0.0 && wind < 4.0 { 1.0 } else { 0.0 };
        let kick = fade(s.since(-3.0), 0.3);
        fx.pose(
            s.who,
            Pose {
                roll: 14.0 * turned * flip,
                size: 1.0 + 0.06 * turned,
                off: polar((0.0, 0.0), s.way, -0.3 * kick),
                ..Pose::REST
            },
        );
        return;
    }
    after(fx, s, shot, k);
}

/// Three little strokes before the teeth where they clap shut, `since` seconds ago.
fn clack(fx: &mut Fx, at: P, way: f64, since: f64, k: f64) {
    let u = since / 0.16;
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let mut t = Tool::new(Place::page(MID + 0.5));
    for a in [-0.7, 0.0, 0.7] {
        let (r0, r1) = (0.6 + 0.9 * eo(u), 1.5 + 0.7 * u);
        t.taper(
            &[polar(at, way + a, r0 * k), polar(at, way + a, r1 * k)],
            0.17 * k * (1.0 - u),
            0.07 * k,
            WHITE,
        )
        .flat();
    }
    fx.tool(t);
}

/// The bite, and what the teeth do till their spring has run down.
fn after(fx: &mut Fx, s: &Strike, shot: &Shot, k: f64) {
    let flip = s.dir();
    let blow = s.blows.first();
    let (_, way) = shot.at(1.0);
    let last = shot.len
        + if matches!(shot.on, On::Ball | On::Dome) {
            1.0
        } else {
            0.0
        }
        - GRIP;
    let pts = shot.tail_at(1.0, 99.0);
    let (grip, _) = along_path(&pts, last.max(1.7) / shot.len);
    let popped = blow.is_some_and(|b| b.popped);
    let held = matches!(shot.on, On::Ball) && !popped;
    // its spring: it runs down over three beats, clack by clack
    let slow = 1.0 - eo(s.on(0.0, 3.0));
    let wound = 1.4 + 9.0 * eo(s.on(0.0, 3.2));
    // the second time what it bites is gum; the third time somebody brushes them, as one should after a meal
    let into = blow.map_or_else(|| off(grip, way, GRIP, 0.0), |b| b.at);
    match nth(s) {
        1 if !matches!(shot.on, On::Dome) => {
            gum(fx, s, into, way, k, blow.filter(|_| held));
            return;
        }
        2 if !matches!(shot.on, On::Dome) => {
            brushed(fx, s, into, way, k, blow.filter(|_| held));
            return;
        }
        _ => {}
    }
    let lets_go = s.on(1.5, 2.0);
    let topple = ei(s.on(3.05, 3.35));
    let clacks = [2.0, 2.5, 3.0];
    let snap = |b: f64| 1.0 - s.on(b - 0.32, b - 0.12) * (1.0 - s.on(b - 0.05, b));
    let open = match shot.on {
        On::Dome => 0.62 + 0.25 * ring(s.age, 6.0, 0.6),
        _ if held && lets_go <= 0.0 => {
            let chatter = seg(s.age, 0.10, 0.16) * (0.5 + 0.5 * sin(s.t * 62.0));
            ROUND - 0.05 + 0.20 * chatter
        }
        _ if held => {
            let up = 0.75 * bump(lets_go);
            let more = [2.5, 3.0].iter().map(|b| (1.0 - snap(*b)) * 0.40).fold(0.0, f64::max);
            0.03 + up + more
        }
        _ => {
            // nothing between them: they munch on it, or on air
            let munch = [0.5, 1.0, 1.5]
                .iter()
                .chain(&clacks)
                .map(|b| (1.0 - snap(*b)) * 0.45)
                .fold(0.0, f64::max);
            lerp(ROUND, 0.02, eo(s.age / 0.06)).max(munch)
        }
    };
    let back = if held || matches!(shot.on, On::Dome) { 2.3 } else { 0.0 };
    let gone = if matches!(shot.on, On::Dome) {
        eo(seg(s.age, 0.0, 0.35))
    } else {
        eio(lets_go)
    };
    let air = if matches!(shot.on, On::Dome) {
        bump(seg(s.age, 0.0, 0.35))
    } else if held {
        bump(lets_go)
    } else {
        0.0
    };
    let at = off(grip, way, -back * gone, 0.0);
    let shake = if held && lets_go <= 0.0 {
        0.06 * sin(s.t * 62.0)
    } else {
        0.0
    };
    let at = off(at, way, 0.0, shake);
    let over = topple * (1.0 + 0.16 * ring(s.since(3.35), 3.0, 0.5));
    let roll = way - flip * 1.45 * over + flip * 0.10 * ring(s.since(2.0), 5.0, 0.4);
    let jaws = Jaws {
        open: open.max(0.10 * topple),
        wound: wound + 0.5 * slow,
        feet: air.max(topple * (0.6 + 0.4 * sin(s.t * 40.0) * fade(s.since(3.35), 0.6))),
        out: matches!(shot.on, On::Dome).then_some(4),
    };
    teeth(fx, at, MID + 0.3 + 1.2 * air, roll, flip, k, &jaws);
    for b in clacks.iter().chain(if held { &[][..] } else { &[0.5, 1.0, 1.5][..] }) {
        clack(fx, polar(at, way, 2.0), way, s.since(*b), 0.8);
    }
    // shut again it grins, and something in the grin catches the lamp
    let gleam = s.since(2.0);
    let shine = seg(gleam, 0.02, 0.10) * (1.0 - seg(gleam, 0.16, 0.42));
    if shine > 0.0 && !matches!(shot.on, On::Dome) {
        let c = off(at, way, 2.2 * k, -0.25 * flip);
        let mut t = Tool::new(Place::facing(up(c, MID + 1.6), 0.5 * eo(gleam)));
        let points: Vec<P> = (0..8)
            .map(|i| {
                polar(
                    (0.0, 0.0),
                    f64::from(i) * PI / 4.0,
                    if i % 2 == 0 { 1.25 * shine } else { 0.22 * shine },
                )
            })
            .collect();
        t.slab(&points, WHITE).flat();
        fx.tool(t);
    }
    if let Some(b) = blow.filter(|_| held) {
        let nipped = 1.0 - lets_go;
        fx.pose(
            b.ball,
            Pose {
                squash: 0.14 * nipped.min(1.0),
                way,
                off: polar(
                    (0.0, 0.0),
                    way + PI / 2.0,
                    0.09 * sin(s.t * 62.0) * if lets_go <= 0.0 { 1.0 } else { 0.0 },
                ),
                roll: 5.0 * sin(s.t * 50.0) * if lets_go <= 0.0 { 1.0 } else { 0.0 },
                ..Pose::REST
            },
        );
    }
}

/// A great glint of gold light at `at`, `age` seconds ago, `r` out.
fn glints(fx: &mut Fx, at: P, age: f64, r: f64, col: Col) {
    let shine = seg(age, 0.0, 0.08) * (1.0 - eio(seg(age, 0.2, 0.55)));
    if shine <= 0.0 {
        return;
    }
    let star = |r: f64, thin: f64| -> Vec<P> {
        (0..8)
            .map(|i| {
                let d = if i % 2 == 0 { r } else { thin * r };
                polar((0.0, 0.0), f64::from(i) * PI / 4.0, d * shine)
            })
            .collect()
    };
    let mut t = Tool::new(Place::facing(up(at, MID + 2.0), 0.9 * eo(age / 0.55)));
    t.slab(&star(r, 0.20), col)
        .flat()
        .slab(&star(0.72 * r, 0.16), WHITE)
        .flat();
    fx.tool(t);
    fx.lit(up(at, 2.6), col, 0.9 * shine, 2.6);
}

/// The gum's pink, its shade and its light.
const PINK: Col = hex(0xff7fc0);
const PINK_LO: Col = hex(0xd8408c);
const PINK_HI: Col = hex(0xffd2ea);
/// When it blows (three puffs), and when it bursts, in beats.
const PUFFS: [f64; 3] = [0.2, 0.75, 1.25];
const BURSTS: f64 = 2.25;

/// What it has bitten is gum: it chews on the enemy at `c`, and blows a bubble as big as a house with the enemy inside,
/// until it bursts in its own face.
fn gum(fx: &mut Fx, s: &Strike, c: P, way: f64, k: f64, ball: Option<&bf_picture::page::strike::Blow>) {
    let flip = s.dir();
    let puff: f64 = PUFFS.iter().map(|b| pop(s.on(*b, b + 0.42))).sum();
    let r = (1.10 * eo(s.on(0.02, 0.2)) + 0.44 * puff) * (1.0 + 0.012 * sin(s.t * 23.0));
    let burst = s.b >= BURSTS;
    // its lips stay on the bubble's edge; then there is none
    let from = if burst {
        lerp(2.36, 1.05, eo(s.on(BURSTS, BURSTS + 0.35)))
    } else {
        r.max(1.05)
    };
    let blows: f64 = PUFFS.iter().map(|b| bump(s.on(*b, b + 0.42))).sum();
    let chews = fade(s.since(0.0), 0.12);
    let open = if burst {
        // it sits there with it all over its face; and chews on
        0.10 + 0.30 * bump(s.on(3.0, 3.25)) + 0.30 * bump(s.on(3.5, 3.75))
    } else {
        lerp(ROUND - 0.12 + 0.22 * chews, 0.24 + 0.14 * blows, eo(s.on(0.15, 0.45)))
    };
    let back = polar(c, way + PI, from + 1.02);
    let recoil = 0.5 * fade(s.since(BURSTS), 0.3);
    let at = polar(back, way + PI, recoil - 0.18 * blows);
    let jaws = Jaws {
        open,
        wound: 1.4 + 6.0 * eo(s.on(0.0, 3.2)),
        feet: 0.0,
        out: None,
    };
    let looks = -flip * 0.16 * ring(s.since(BURSTS), 2.0, 0.6);
    teeth(fx, at, MID + 0.3, way + looks, flip, k, &jaws);
    let floats = s.on(0.4, 1.6);
    if !burst && r > 0.3 {
        let h = MID + 2.6;
        let mut t = Tool::new(Place::facing(up(c, h), 0.0));
        t.dot((0.0, 0.0), r, PINK).flat().glass(0.46);
        fx.tool(t);
        let edge: Vec<(P, f64)> = (0..=40)
            .map(|i| (polar(c, TAU * f64::from(i) / 40.0, 0.96 * r), 0.10))
            .collect();
        fx.band(h + 0.05, edge, PINK, 0.0, true, 1.0);
        let mut t = Tool::new(Place::facing(up(c, h + 0.1), -0.7));
        t.oval((0.0, 0.66 * r), 0.34 * r, 0.11 * r, WHITE).flat();
        t.oval((0.52 * r, 0.42 * r), 0.09 * r, 0.07 * r, WHITE).flat();
        fx.tool(t);
        // the knot of it between the teeth
        let mut t = Tool::new(Place::facing(up(polar(c, way + PI, r + 0.12), h + 0.2), way));
        t.oval((0.0, 0.0), 0.34, 0.24, PINK);
        fx.tool(t);
    }
    if burst {
        let t = s.since(BURSTS);
        fx.star(up(c, MID + 1.0), 2.4, PINK_HI, t, s.seed + 71);
        fx.crown(up(c, MID + 0.6), 2.5, t / 0.42, PINK, s.seed + 72);
        fx.splash(up(c, MID + 1.0), None, t, 0.7, 14, 8.0, PINK, s.seed + 73);
        // the rest of it hangs in its face, and slips down
        let slips = s.on(BURSTS + 0.4, 3.9);
        let stays = pop(s.on(BURSTS, BURSTS + 0.15)) * (1.0 - ei(s.on(3.5, 4.0)));
        if stays > 0.02 {
            let front = polar(at, way, 1.45);
            let place = Place::facing(up((front.0, front.1 + 0.5 * slips), MID + 1.4), 0.0).scaled(stays, stays);
            let mut t = Tool::new(place);
            let rag: Vec<P> = (0..14)
                .map(|i| {
                    let a = TAU * f64::from(i) / 14.0;
                    // (round above, and hanging down in drips)
                    let drip = if sin(a) < -0.2 && i % 2 == 0 {
                        0.45 + 0.7 * slips
                    } else {
                        0.0
                    };
                    let far = 1.12 + 0.16 * rnd(s.seed, 80 + i as u64);
                    (far * cos(a), 0.86 * far * sin(a) - drip)
                })
                .collect();
            t.slab(&smooth(&rag, 3), PINK_LO);
            let inner: Vec<P> = rag.iter().map(|p| (0.84 * p.0, 0.84 * p.1 + 0.06)).collect();
            t.slab(&smooth(&inner, 3), PINK).flat();
            t.oval((-0.35, 0.42), 0.30, 0.13, PINK_HI).flat();
            fx.tool(t);
        }
    }
    if let Some(b) = ball {
        let falls = s.on(BURSTS, BURSTS + 0.3);
        let up_there = eio(floats) * (1.0 - ei(falls));
        let chewed = 0.24 * (1.0 - s.on(0.0, 0.25));
        fx.pose(
            b.ball,
            Pose {
                squash: chewed - 0.22 * fade(s.since(BURSTS + 0.3), 0.3),
                way: if s.b < 0.25 { way } else { PI / 2.0 },
                lift: 1.3 * up_there,
                off: (0.16 * up_there * sin(s.t * 3.1), 0.22 * up_there * sin(s.t * 4.3)),
                roll: 24.0 * up_there * sin(s.t * 2.3),
                ..Pose::REST
            },
        );
    }
}

/// The toothbrush's green, and how it scrubs: when it comes, when it has done, in beats.
const MINT: Col = hex(0x2fd8a0);
const MINT_LO: Col = hex(0x0f9a78);
const SCRUBS: f64 = 0.35;
const CLEAN: f64 = 2.0;

/// Teeth want brushing after a meal: a toothbrush as long as a ruler scrubs them, and the enemy in them, till all is
/// foam. Then they gleam.
fn brushed(fx: &mut Fx, s: &Strike, c: P, way: f64, k: f64, ball: Option<&bf_picture::page::strike::Blow>) {
    let flip = s.dir();
    let grip = polar(c, way + PI, GRIP);
    let lets_go = s.on(CLEAN + 0.15, CLEAN + 0.6);
    let at = off(grip, way, if ball.is_some() { -0.9 * eio(lets_go) } else { 0.0 }, 0.0);
    // the way the brush lies: across the mouth, its handle toward the lower edge of the picture
    let across = if sin(way + PI / 2.0) >= sin(way - PI / 2.0) {
        way + PI / 2.0
    } else {
        way - PI / 2.0
    };
    let busy = s.on(SCRUBS, SCRUBS + 0.1) * (1.0 - s.on(CLEAN - 0.1, CLEAN));
    let stroke = sin(TAU * 2.0 * (s.b - SCRUBS)) * busy;
    let open = if ball.is_some() {
        lerp(ROUND - 0.04 + 0.05 * stroke.abs(), 0.03, eio(lets_go))
    } else {
        lerp(ROUND, 0.05, eo(s.age / 0.06)) + 0.10 * stroke.abs()
    };
    let jaws = Jaws {
        open,
        wound: 1.4 + 5.0 * eo(s.on(0.0, 3.2)),
        feet: 0.4 * busy,
        out: None,
    };
    let shaken = off(at, across, 0.16 * stroke, 0.0);
    teeth(
        fx,
        shaken,
        MID + 0.3 + 0.8 * bump(lets_go),
        way + 0.05 * stroke * flip,
        flip,
        k,
        &jaws,
    );
    // the foam: more with every stroke; then it runs off
    let mouth = polar(c, way + PI, 0.75);
    let more = s.on(SCRUBS, CLEAN);
    let less = ei(s.on(CLEAN + 0.25, CLEAN + 0.95));
    if more > 0.0 && less < 1.0 {
        let mut t = Tool::new(Place::facing(up(mouth, MID + 1.5), 0.0));
        for i in 0..17u64 {
            let born = seg(more, 0.05 * i as f64, 0.05 * i as f64 + 0.16);
            let a = TAU * rnd(s.seed, 90 + i);
            let far = 0.95 + 0.75 * rnd(s.seed, 120 + i);
            // (round the mouth, not on the enemy's face)
            let p = (far * cos(a) * 1.05, far * sin(a) - 1.4 * less);
            let ball_at = (c.0 - mouth.0, mouth.1 - c.1);
            let clear = dist(p, ball_at) > 0.85;
            let r = (0.26 + 0.30 * rnd(s.seed, 150 + i)) * pop(born) * (1.0 - less) * if clear { 1.0 } else { 0.55 };
            if r > 0.03 {
                t.dot(p, r, WHITE);
            }
        }
        fx.tool(t);
    }
    for i in 0..6u64 {
        // and a soap bubble now and then
        let b0 = 0.7 + 0.28 * i as f64;
        let u = s.on(b0, b0 + 1.3);
        if u > 0.0 && u < 1.0 {
            let q = off(
                mouth,
                way + PI,
                0.6 + 1.4 * rnd2(s.seed, 180 + i),
                1.6 * rnd2(s.seed, 190 + i),
            );
            let q = (q.0 + 0.2 * sin(6.0 * u + i as f64), q.1 - 2.2 * u);
            let mut t = Tool::new(Place::facing(up(q, MID + 2.4), 0.0));
            let r = 0.20 + 0.12 * rnd(s.seed, 200 + i);
            t.dot((0.0, 0.0), r, hex(0xcdf4ff))
                .flat()
                .dot((-0.3 * r, 0.35 * r), 0.35 * r, WHITE)
                .flat();
            fx.tool(t);
        }
    }
    // the brush
    let comes = eo(s.on(-0.15, SCRUBS));
    let goes = ei(s.on(CLEAN + 0.05, CLEAN + 0.6));
    if comes > 0.0 && goes < 1.0 {
        let far = 9.0 * (1.0 - comes) + 9.0 * goes;
        let head = off(polar(mouth, way + PI, 0.35), across, 0.85 * stroke + far, 0.0);
        // (its page: the handle along its right; the bristles look at the enemy)
        let toward = cos(across - PI / 2.0 - way);
        let side = if toward * 1.0 > 0.0 { 1.0 } else { -1.0 };
        let place = Place::facing(up(head, MID + 2.0), across).scaled(1.18, 1.25 * side);
        let mut t = Tool::new(place);
        for i in 0..6 {
            let x = -0.95 + 0.31 * f64::from(i);
            let col = if i % 3 == 1 { hex(0x58b8ff) } else { WHITE };
            t.bar(x, 0.10, x + 0.27, 0.86, col).flat();
        }
        t.slab(
            &smooth(
                &[
                    (-1.15, 0.0),
                    (-1.0, 0.24),
                    (0.8, 0.24),
                    (1.5, 0.13),
                    (2.4, 0.16),
                    (3.6, 0.30),
                    (5.4, 0.26),
                    (5.9, 0.0),
                    (5.4, -0.26),
                    (3.6, -0.30),
                    (2.4, -0.16),
                    (1.5, -0.13),
                    (0.8, -0.24),
                    (-1.0, -0.24),
                ],
                4,
            ),
            MINT,
        );
        t.taper(&[(3.0, 0.0), (5.3, 0.0)], 0.11, 0.11, WHITE).flat();
        t.taper(&[(-0.8, -0.10), (0.7, -0.10)], 0.05, 0.05, mix(MINT, WHITE, 0.6))
            .flat();
        t.dot((5.55, 0.0), 0.10, MINT_LO).flat();
        fx.tool(t);
    }
    // clean
    let gleam = CLEAN + 0.75;
    glints(fx, off(at, way, 2.0 * k, -0.3 * flip), s.since(gleam), 2.4, WHITE);
    glints(fx, off(at, way, 1.2 * k, 0.7 * flip), s.since(gleam + 0.5), 1.5, WHITE);
    if let Some(b) = ball {
        fx.pose(
            b.ball,
            Pose {
                squash: 0.12 * (1.0 - lets_go),
                way,
                off: polar((0.0, 0.0), across, 0.20 * stroke),
                roll: 14.0 * stroke,
                ..Pose::REST
            },
        );
    }
}

/// The bite in the paper round what they bit: a print of every tooth.
fn bitten(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    if matches!(shot.on, On::Note) || !fx.seen(touch, 4.0) {
        return;
    }
    let c = if matches!(shot.on, On::Page) {
        touch
    } else {
        off(touch, way, 1.0, 0.0)
    };
    let a = 0.55 * eo(s.now / 0.1);
    let mut pen = fx.stain();
    for side in [1.0, -1.0] {
        for i in 0..5 {
            let p = polar(c, way + PI - side * (0.75 + 0.33 * f64::from(i)), 1.45);
            let out = way + PI - side * (0.75 + 0.33 * f64::from(i));
            let corner = |x: f64, y: f64| off(p, out, x, y);
            pen.poly(
                &[
                    corner(-0.16, -0.17),
                    corner(0.26, -0.17),
                    corner(0.26, 0.17),
                    corner(-0.16, 0.17),
                ],
                hex(0x3a2a18),
                a,
            );
        }
    }
}

// ---- SUSTAIN: a grand piano on a rope

/// Half as wide and half as long as the grand is on its own page, and how big that page hangs over the match's.
const WIDTH: f64 = 2.35;
const LENGTH: f64 = 3.35;
const HUNG: f64 = 0.68;
/// How high it hangs, and how far from the ball its keys stay.
const HANGS: f64 = MID + 2.2;
const BESIDE: f64 = 0.35;
/// The strands its rope has where it frays, and how long before the crash the last one goes, seconds: for a moment
/// nothing holds it.
const STRANDS: usize = 4;
const LAST_S: f64 = 0.17;
const FALLS_S: f64 = 0.085;
const HEMP: Col = hex(0xc79a5a);
const HEMP_LO: Col = hex(0x7a5426);
const HEMP_HI: Col = hex(0xf0d098);

/// Points of a curve bent by two handles, from `a` to `d`.
fn bent(a: P, b: P, c: P, d: P) -> Vec<P> {
    (0..=10)
        .map(|i| {
            let u = f64::from(i) / 10.0;
            let v = 1.0 - u;
            let k = [v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u];
            (
                k[0] * a.0 + k[1] * b.0 + k[2] * c.0 + k[3] * d.0,
                k[0] * a.1 + k[1] * b.1 + k[2] * c.1 + k[3] * d.1,
            )
        })
        .collect()
}

/// A grand piano's edge from above, its keys at the lower end: the long straight side, the round tail, and the famous
/// curve. `inside` of it, its lower end at `low`.
fn grand_edge(inside: f64, low: f64) -> Vec<P> {
    let p = |x: f64, y: f64| (x * WIDTH * inside, y * LENGTH * inside);
    let mut pts = vec![p(-1.0, low)];
    pts.extend(bent(p(-1.0, 0.80), p(-1.0, 1.08), p(-0.10, 1.10), p(0.02, 0.72)));
    pts.extend(
        bent(p(0.02, 0.72), p(0.12, 0.10), p(1.0, 0.18), p(1.0, -0.42))
            .into_iter()
            .skip(1),
    );
    pts.push(p(1.0, low));
    pts
}

/// Its keyboard: fourteen white keys and their black ones, on blue felt; those of `gone` are out.
fn keyboard(t: &mut Tool, gone: &[usize]) {
    let (x0, x1, y0, y1) = (-0.88 * WIDTH, 0.88 * WIDTH, -0.97 * LENGTH, -0.72 * LENGTH);
    let w = (x1 - x0) / 14.0;
    t.bar(x0, y0, x1, y1 + 0.16, hex(0x14141c))
        .bar(x0, y1, x1, y1 + 0.16, FELT)
        .flat();
    for i in (0..14usize).filter(|i| !gone.contains(i)) {
        let x = x0 + w * i as f64;
        t.bar(x + 0.03, y0, x + w - 0.03, y1, IVORY);
    }
    for i in (0..13usize).filter(|i| ![2, 6, 9].contains(i) && !gone.contains(i)) {
        let x = x0 + w * (i as f64 + 1.0);
        t.bar(x - 0.10, y0 + 0.36, x + 0.10, y1, EBONY);
    }
}

/// The whole grand, its lid shut.
fn grand(t: &mut Tool) {
    t.slab(&grand_edge(1.0, -1.0), CASE);
    keyboard(t, &[]);
    t.slab(&grand_edge(0.95, -0.64), LID);
    // the lamp in its lid, and along the curve
    let p = |x: f64, y: f64| (x * WIDTH, y * LENGTH);
    t.slab(
        &[p(-0.80, -0.36), p(-0.40, -0.36), p(-0.10, 0.62), p(-0.50, 0.74)],
        SHINE,
    )
    .flat();
    t.slab(
        &[p(-0.28, -0.36), p(-0.16, -0.36), p(0.03, 0.34), p(-0.05, 0.50)],
        SHINE,
    )
    .flat();
    t.taper(
        &[p(-0.84, 0.72), p(-0.78, 0.90), p(-0.52, 0.98), p(-0.22, 0.92)],
        0.04,
        0.05,
        CASE,
    )
    .flat();
    t.taper(
        &[p(0.18, 0.18), p(0.42, 0.02), p(0.70, -0.10), p(0.86, -0.30)],
        0.05,
        0.04,
        CASE,
    )
    .flat();
    t.bar(-0.30 * WIDTH, -0.60 * LENGTH, 0.30 * WIDTH, -0.57 * LENGTH, BRASS)
        .flat();
    for y in [0.52, 0.05, -0.42] {
        t.bar(
            -0.97 * WIDTH,
            (y - 0.05) * LENGTH,
            -0.90 * WIDTH,
            (y + 0.05) * LENGTH,
            BRASS,
        )
        .flat();
    }
}

/// Where the piano hangs over the page.
struct Berth {
    /// The ball it is meant for.
    at: P,
    /// Its middle, the way from the ball to it, and how it is turned: its keys always toward the ball.
    c: P,
    out: f64,
    roll: f64,
    /// The way its rope runs, up and out of the picture.
    rope: f64,
}

/// The place beside the ball at `at` where the piano covers no other ball and stays on the page. (It is looked for on a
/// page of one width: a zoom of the camera must not send the piano elsewhere.)
fn berth(at: P, balls: &[P], page: P) -> Berth {
    let k = 27.0 / page.0;
    let on = |p: P| (p.0 * k, p.1 * k);
    let (a, page) = (on(at), on(page));
    let far = 1.0 + BESIDE + LENGTH * HUNG;
    let bad = |out: f64| {
        let c = polar(a, out, far);
        let cover = |q: &P| {
            let (dx, dy) = (q.0 - c.0, q.1 - c.1);
            let (along, across) = (dx * cos(out) + dy * sin(out), dy * cos(out) - dx * sin(out));
            let (x, y) = (
                (across.abs() - WIDTH * HUNG).max(0.0),
                (along.abs() - LENGTH * HUNG).max(0.0),
            );
            (1.25 - dist((x, y), (0.0, 0.0))).max(0.0)
        };
        let covers: f64 = (balls.iter().map(|q| on(*q)).filter(|q| dist(*q, a) > 0.5))
            .map(|q| cover(&q))
            .sum();
        // (all of it on the page and in the picture, which has the ball in its middle and the score board over it)
        let (w, h) = ((LENGTH * cos(out)).abs() + 0.9, (LENGTH * sin(out)).abs() + 0.9);
        let over = (HUNG * w + 0.4 - c.0).max(0.0)
            + (c.0 - page.0 + HUNG * w + 0.4).max(0.0)
            + (HUNG * h + 0.9 - c.1).max(0.0)
            + (c.1 - page.1 + HUNG * h + 0.2).max(0.0)
            + (-sin(out) - 0.8).max(0.0);
        6.0 * covers + 2.0 * over + 0.5 * (1.0 + sin(out))
    };
    let best = |all: u32, bad: &dyn Fn(f64) -> f64| {
        (0..all)
            .map(|i| PI * 2.0 * f64::from(i) / f64::from(all))
            .min_by(|x, y| bad(*x).total_cmp(&bad(*y)))
            .unwrap_or(-PI / 2.0)
    };
    let out = best(24, &bad);
    let c = polar(a, out, far);
    let rope = best(24, &|way: f64| {
        let over = |q: P| {
            let (dx, dy) = (q.0 - c.0, q.1 - c.1);
            let (along, across) = (dx * cos(way) + dy * sin(way), dy * cos(way) - dx * sin(way));
            if along > 0.0 {
                (1.5 - across.abs()).max(0.0)
            } else {
                0.0
            }
        };
        2.0 * balls.iter().map(|q| over(on(*q))).sum::<f64>() + 1.2 * (1.0 + sin(way)) + (1.0 - cos(way - out)) * 0.5
    });
    Berth {
        at,
        c: polar(at, out, far),
        out,
        roll: out + PI / 2.0,
        rope,
    }
}

/// The rope from the hook at `hook`, up along `way` and out of the picture, `h` high; each strand of the thin place says
/// for how long it has been snapped.
fn rope(fx: &mut Fx, hook: P, way: f64, h: f64, snapped: &[f64; STRANDS]) {
    let gone = snapped.iter().filter(|t| **t >= 0.0).count() as f64;
    // (past the piano's tail, where the paper is behind it)
    let (near, wide) = (3.0, 1.15 + 0.22 * gone);
    let thick = |fx: &mut Fx, from: f64, to: f64| {
        let pts: Vec<(P, f64)> = [from, 0.5 * (from + to), to]
            .iter()
            .map(|d| (polar(hook, way, *d), 0.27 + 0.012 * d))
            .collect();
        fx.pipe(h, &pts, HEMP, 0.2);
        // its lay: a stroke across it every half ball
        let mut t = Tool::new(Place::page(h + 0.05));
        let mut d = from + 0.25;
        while d < to - 0.2 {
            let w = 0.23 + 0.012 * d;
            t.rod(
                off(hook, way, d - 0.13, -w),
                off(hook, way, d + 0.17, w),
                0.045,
                HEMP_LO,
            )
            .flat();
            t.rod(off(hook, way, d - 0.02, -w), off(hook, way, d + 0.28, w), 0.03, HEMP_HI)
                .flat();
            d += 0.52;
        }
        fx.tool(t);
    };
    thick(fx, 0.35, near);
    thick(fx, near + wide, 15.0);
    for (i, since) in snapped.iter().enumerate() {
        let across = -0.24 + 0.16 * i as f64;
        let (p, q) = (
            off(hook, way, near - 0.1, across),
            off(hook, way, near + wide + 0.1, across),
        );
        if *since < 0.0 {
            fx.pipe(h + 0.1, &[(p, 0.085), (q, 0.085)], HEMP_HI, 0.2);
            continue;
        }
        // it springs back to both ends and curls up
        let u = eo(since / 0.14);
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let long = lerp(0.5 * wide, 1.0, u);
        let hum = 0.25 * ring(*since, 6.0, 0.7);
        for (root, back) in [(p, 1.0), (q, -1.0)] {
            let pts: Vec<(P, f64)> = (0..=8)
                .map(|j| {
                    let v = f64::from(j) / 8.0;
                    let bend = side * u * ((0.5 + 0.25 * i as f64) * v + 1.0 * v * v + hum * v);
                    let r = long * v * (1.0 - 0.35 * u * v);
                    (off(root, way, back * r * cos(bend), r * sin(bend)), 0.075 - 0.02 * v)
                })
                .collect();
            fx.pipe(h + 0.1, &pts, HEMP_HI, 0.2);
        }
    }
}

/// The piano at `c`, turned by `roll`, `h` high, in its slings, on its hook; its soft shadow over `shade`.
fn hung(fx: &mut Fx, c: P, roll: f64, h: f64, shade: P, dark: f64) {
    let ground = Place::facing(up(shade, 0.0), roll).scaled(HUNG, HUNG);
    let mut pen = fx.stain();
    for grow in [1.12, 1.04, 0.96, 0.88] {
        let pts: Vec<P> = grand_edge(grow, -1.0).iter().map(|p| ground.point(*p)).collect();
        pen.poly(&pts, hex(0x000000), 0.13 * dark);
    }
    let place = Place::facing(up(c, h), roll).scaled(HUNG, HUNG);
    let mut t = Tool::new(place);
    grand(&mut t);
    fx.tool(t);
    let mut t = Tool::new(place);
    let hook = (0.0, 0.1);
    for q in [(-0.98, 0.42), (-0.98, -0.50), (0.24, 0.28), (0.98, -0.50)] {
        t.rod(hook, (q.0 * WIDTH, q.1 * LENGTH), 0.07, HEMP);
    }
    t.dot(hook, 0.36, hex(0x9aa2b0)).metal().dot(hook, 0.15, INK).flat();
    fx.tool(t);
}

/// Where its hook is.
fn hook_of(c: P, roll: f64, h: f64) -> P {
    Place::facing(up(c, h), roll).scaled(HUNG, HUNG).point((0.0, 0.1))
}

/// What becomes of the piano after its first knock.
#[derive(Clone, Copy, PartialEq)]
enum Fate {
    /// It stays, a charge that goes off later: [`hanging`] draws it from then on.
    Stays,
    /// The knock popped the ball: it hangs there over nothing, and falls all the same, too late.
    TooLate,
    /// A dome took the knock, or a note, or nobody: it is pulled up again.
    Leaves,
}

/// The beat a piano that comes too late falls on: at a K.O. the picture has gone on by two.
const TOO_LATE: f64 = 1.5;

/// Whom it is hung beside, and what becomes of it.
fn meant_for(s: &Strike) -> (P, Fate) {
    if let Some(g) = s.given.iter().find(|g| g.what == Wear::Left) {
        return (g.at, Fate::Stays);
    }
    match s.blows.first() {
        Some(b) if b.popped => (b.at, Fate::TooLate),
        Some(b) => (b.at, Fate::Leaves),
        None => (s.shots.first().map_or(s.to, |shot| shot.at(1.0).0), Fate::Leaves),
    }
}

/// How big the bench is.
const BENCH: f64 = 1.10;

/// The bench that goes with it, seen from its side, the middle of its seat at `at`: a red cushion with gold buttons on
/// four legs, wide enough for a ball between them.
fn bench(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let (wood, far) = (hex(0xfff3dc), hex(0xb9a88e));
    for (x, long, r, col) in [
        (-0.74, 1.30, 0.14, far),
        (0.74, 1.30, 0.14, far),
        (-1.22, 1.72, 0.22, wood),
        (1.22, 1.72, 0.22, wood),
    ] {
        t.taper(
            &[(0.95 * x, 0.0), (x, -long)],
            (r + 0.05) * k,
            (0.72 * r + 0.05) * k,
            INK,
        )
        .flat();
        t.taper(&[(0.95 * x, 0.0), (x, -long)], r * k, 0.72 * r * k, col);
        t.dot((x, -long), 0.14 * k, BRASS).metal();
    }
    t.bar(-1.42, -0.12, 1.42, 0.28, INK).flat();
    t.bar(-1.36, -0.06, 1.36, 0.24, wood);
    t.bar(-1.36, 0.04, 1.36, 0.12, BRASS).flat();
    let cushion = |more: f64| -> Vec<P> {
        smooth(
            &[
                (-1.42 - more, 0.22 - more),
                (-1.50 - more, 0.52),
                (-1.30 - more, 0.80 + more),
                (0.0, 0.90 + more),
                (1.30 + more, 0.80 + more),
                (1.50 + more, 0.52),
                (1.42 + more, 0.22 - more),
            ],
            4,
        )
    };
    t.slab(&cushion(0.07), INK).flat();
    t.slab(&cushion(0.0), hex(0xf03a50));
    t.taper(
        &[(-1.15, 0.74), (0.0, 0.80), (1.05, 0.74)],
        0.05 * k,
        0.05 * k,
        hex(0xffa0a8),
    )
    .flat();
    for x in [-0.8, 0.0, 0.8] {
        t.dot((x, 0.50), 0.10 * k, hex(0xffd860)).flat();
    }
    fx.tool(t);
}

/// The bench's part: it stands on the lid, the piano sways, it slides; and on the one it is the bench that comes down
/// over the enemy, tonk, who stands there between its legs. It shakes it off.
fn falls_first(fx: &mut Fx, s: &Strike, b: &Berth, c: P, sway: f64, come: f64) {
    let away = if cos(b.out) > 0.0 { -1.0 } else { 1.0 };
    let domed = s.blows.first().is_some_and(|b| b.shielded);
    let gone = s.blows.first().is_none_or(|b| b.popped);
    let seat = (b.at.0, b.at.1 - if domed { 2.0 } else { 0.92 });
    let lid = polar(c, b.out, 0.55);
    let edge = polar(c, b.out + PI, 0.86 * LENGTH * HUNG);
    if s.age < 0.0 {
        // (it does not slip at once: it slides a little on every beat, and then it does)
        let slips = 0.2 * eo(s.on(-2.0, -1.7)) + 0.25 * eo(s.on(-1.5, -1.2)) + 0.55 * ei(s.on(-1.0, -0.5));
        let falls = s.on(-0.5, 0.0);
        let p = along(along(lid, edge, slips), seat, falls);
        let p = (p.0, p.1 - 0.9 * bump(falls));
        let h = lerp(HANGS + 0.8, MID + 0.6, ei(falls));
        let rocks = 0.5 * sway + 0.16 * bump(s.on(-2.0, -1.5)) - 0.2 * bump(s.on(-1.5, -1.0));
        let roll = rocks * (1.0 - falls) + away * 0.5 * ei(s.on(-0.9, -0.4)) * (1.0 - falls) + TAU * away * eio(falls);
        bench(fx, up(p, h), roll, BENCH * seg(come, 0.05, 0.3));
        return;
    }
    // it stands over it and rings; then it hops off, away from the piano, and lies there
    let off_it = if gone { 9.0 } else { 1.5 };
    let (u, hop) = (s.on(off_it, off_it + 0.9), s.on(off_it + 0.9, off_it + 1.3));
    let lies = (b.at.0 + 3.0 * away, b.at.1 + 1.0);
    let bounce = 0.35 * bump(seg(s.age, 0.02, 0.24));
    let p = along(seat, lies, 0.88 * u + 0.12 * hop);
    let p = (p.0, p.1 - bounce - 1.3 * bump(u) - 0.35 * bump(hop));
    let h = MID + 0.6 + 1.5 * bump(u) - 1.4 * seg(u, 0.8, 1.0);
    let roll = away * (1.75 * eio(u) + 0.10 * ring(s.now, 6.0, 0.6) + 0.12 * bump(hop));
    bench(fx, up(p, h), roll, BENCH * (1.0 - ei(s.on(3.7, 4.0))));
    fx.dust(
        (lies.0, lies.1 + 0.4),
        1.4,
        s.on(off_it + 0.85, off_it + 1.8),
        s.seed + 3,
    );
    for side in [-1.0, 1.0] {
        let way = if side < 0.0 { PI } else { 0.0 };
        clack(fx, (seat.0 + 0.9 * side, seat.1 - 0.3), way, s.now - 0.04, 0.8);
    }
}

/// The wind-up: the piano comes in on its rope over the edge of the picture and hangs beside the enemy, its bench on its
/// lid. On the one it is only the bench that falls.
fn sustain(fx: &mut Fx, s: &Strike) {
    fx.dim(0.22 * eo(s.on(-4.0, -3.0)) * (1.0 - s.on(0.6, 1.6)));
    let (at, fate) = meant_for(s);
    let balls: Vec<P> = s.foes.iter().chain(&s.mates).map(|b| b.at).collect();
    let b = berth(at, &balls, s.page);
    if s.age >= 0.0 {
        falls_first(fx, s, &b, b.c, 0.0, 1.0);
        // that was all? it looks up
        if let Some(hit) = s.blows.first().filter(|b| b.landed() && !b.popped && !b.shielded) {
            let looks = eio(s.on(1.0, 1.4)) * (1.0 - eio(s.on(3.2, 3.6)));
            let toward = if cos(b.out) > 0.0 { 1.0 } else { -1.0 };
            fx.pose(
                hit.ball,
                Pose {
                    squash: -0.14 * fade(s.age, 0.25),
                    way: PI / 2.0,
                    roll: 16.0 * toward * looks,
                    off: polar((0.0, 0.0), b.out + PI, 0.18 * looks),
                    ..Pose::REST
                },
            );
        }
    }
    if s.age >= 0.0 && fate == Fate::Stays {
        return;
    }
    if s.age >= 0.0 && fate == Fate::TooLate {
        let left = (TOO_LATE - s.b) * s.beat;
        let h = Hang {
            age: s.age,
            left: Some(left).filter(|l| *l > 0.0),
            ended: Some(-left).filter(|e| *e >= 0.0),
            strand_s: 0.36 * s.beat,
            seed: s.seed,
            page: s.page,
            ball: None,
        };
        hang(fx, &b, &h);
        return;
    }
    let come = eo(s.on(-4.0, -2.3)) * (1.0 - ei(s.on(1.0, 2.6)));
    let sway = (1.0 - come) * 0.5 + 0.22 * ring(s.since(-2.6), 0.9, 2.4);
    // (it is the lighter by a bench)
    let bob = -0.3 * bump(s.on(-0.5, 0.0)) + 0.25 * ring(s.age, 1.4, 0.8);
    let c = polar(
        polar(b.c, b.rope, 15.0 * (1.0 - come)),
        b.out,
        0.35 * (sway - 0.5 * (1.0 - come)) + bob,
    );
    let roll = b.roll + 0.35 * sway;
    let shade = (c.0 + 0.85 * (b.at.0 - b.c.0), c.1 + 0.85 * (b.at.1 - b.c.1));
    if come > 0.0 {
        shaded(fx, b.at, dist(shade, b.at));
        hung(fx, c, roll, HANGS, shade, 1.0);
        rope(fx, hook_of(c, roll, HANGS), b.rope, HANGS + 0.6, &[-1.0; STRANDS]);
        if s.age < 0.0 {
            falls_first(fx, s, &b, c, sway, come);
        }
    }
}

/// The shadow of what hangs over it on the ball at `at` itself, its middle `far` away.
fn shaded(fx: &mut Fx, at: P, far: f64) {
    let a = 0.36 * (1.0 - seg(far, 1.6, 3.6));
    if a > 0.01 {
        let mut t = Tool::new(Place::facing(up(at, MID - 0.2), 0.0));
        t.dot((0.0, 0.0), 1.02, hex(0x05050c)).flat().glass(a);
        fx.tool(t);
    }
}

/// How a piano hangs: for how many seconds already, for how many more (none: nobody will see it fall) or how long ago
/// it fell; the seconds between two strands; and the ball it falls on, if that is still there.
struct Hang {
    age: f64,
    left: Option<f64>,
    ended: Option<f64>,
    strand_s: f64,
    seed: u64,
    page: P,
    ball: Option<usize>,
}

/// The charge an enemy wears: the piano.
fn hanging(fx: &mut Fx, w: &Worn) {
    let h = Hang {
        age: w.age,
        left: w.left,
        ended: w.ended,
        strand_s: w.beat,
        seed: w.seed,
        page: w.page,
        ball: Some(w.ball),
    };
    hang(fx, &berth(w.at, &w.balls, w.page), &h);
}

/// It hangs there, creaks and turns a little, and on every beat a strand of its rope goes. Then the last one. For a
/// moment nothing holds it.
fn hang(fx: &mut Fx, b: &Berth, h: &Hang) {
    if let Some(since) = h.ended {
        crashed(fx, h, b, since);
        return;
    }
    let left = h.left.unwrap_or(99.0);
    let snapped: [f64; STRANDS] = std::array::from_fn(|i| match (i, h.left) {
        (0, _) => LAST_S - left,
        (_, Some(_)) => i as f64 * h.strand_s - left,
        (_, None) => h.age - (STRANDS - i) as f64 * h.strand_s,
    });
    let jolts: f64 = snapped.iter().map(|t| fade(*t, 0.35)).sum();
    let turns = 0.07 * sin(h.age * 2.3) + 0.09 * snapped.iter().map(|t| ring(*t, 2.2, 0.9)).sum::<f64>();
    let bob = 0.12 * sin(h.age * 1.7);
    let fall = ei(seg(-left, -FALLS_S, 0.0));
    let c = along(polar(b.c, b.out, bob - 0.25 * jolts), b.at, fall);
    let roll = b.roll + turns * (1.0 - fall);
    let high = lerp(HANGS + 0.7 * fade(LAST_S - left, 1.0) * (1.0 - fall), LOW, fall);
    if h.ball.is_some() {
        shaded(fx, b.at, 0.0);
    }
    let shade = along((c.0 + 0.85 * (b.at.0 - b.c.0), c.1 + 0.85 * (b.at.1 - b.c.1)), c, fall);
    hung(fx, c, roll, high, shade, 1.0 + 0.6 * fall);
    let hook = if left < LAST_S {
        hook_of(polar(b.c, b.out, bob), b.roll, HANGS)
    } else {
        hook_of(c, roll, high)
    };
    rope(fx, hook, b.rope, HANGS + 0.6, &snapped);
    // hemp dust where a strand has gone
    for (i, t) in snapped.iter().enumerate() {
        let at = polar(hook, b.rope, 3.6);
        fx.chips(up(at, HANGS), None, *t, 0.6, 7, 4.0, HEMP_HI, h.seed + i as u64);
        fx.shock(at, 1.5, seg(*t, 0.0, 0.2), HEMP_HI);
    }
}

/// The crash, `t` seconds after it.
fn crashed(fx: &mut Fx, h: &Hang, b: &Berth, t: f64) {
    let c = b.at;
    let place = Place::facing(up(c, 0.35), b.roll).scaled(HUNG, HUNG);
    fx.cracks(
        c,
        4.6,
        12,
        0.6 + 0.4 * eo(t / 0.1),
        0.9 * (1.0 - seg(t, 0.8, 1.2)),
        h.seed,
    );
    let give = fade(t, 0.12);
    let mut tool = Tool::new(place);
    // its belly open: the iron frame, the strings, and a hole with the ball in it
    tool.slab(&grand_edge(1.0 + 0.05 * give, -1.0), CASE);
    keyboard(&mut tool, &[1, 4, 5, 8, 11, 12]);
    tool.slab(&grand_edge(0.88, -0.62), hex(0xb07f2e));
    for i in 0..9 {
        let x = lerp(-0.76, 0.66, f64::from(i) / 8.0) * WIDTH;
        let top = if i < 5 {
            0.70 - 0.02 * f64::from(i)
        } else {
            0.36 - 0.17 * f64::from(i - 5)
        } * LENGTH;
        tool.rod((x, -0.52 * LENGTH), (x * 0.9 - 0.1, top), 0.022, hex(0xf4e6bc))
            .flat();
    }
    let hole: Vec<P> = (0..18u64)
        .map(|i| {
            let r = if i % 2 == 0 { 1.75 + 0.5 * rnd(h.seed, i) } else { 1.35 };
            polar((0.0, 0.0), i as f64 * PI / 9.0, r)
        })
        .collect();
    tool.slab(&hole, hex(0x0a0a10)).flat();
    fx.tool(tool);
    // the lid goes over the side, rocks, and lies there
    let u = seg(t, 0.0, 0.42);
    let right = b.roll + 0.5;
    let lid = Place::facing(
        up(polar(c, right, 3.6 * eo(u)), LOW + 2.6 * bump(u)),
        b.roll + 0.9 * eo(u) + 0.05 * ring(t - 0.42, 5.0, 0.4),
    );
    let turned = cos(PI * eio(u));
    let mut tool = Tool::new(lid.scaled(HUNG * if turned.abs() < 0.12 { 0.12 } else { turned }, HUNG));
    tool.slab(&grand_edge(0.95, -0.64), if turned > 0.0 { LID } else { hex(0xb98a50) });
    fx.tool(tool);
    keys_fly(fx, c, h.page, b.roll, t, KEYS_SEED);
    // a wheel rolls away and nobody goes after it
    let v = eo(seg(t, 0.1, 1.15));
    let run = polar(
        polar(c, b.roll + 2.4, 1.6 + 4.6 * v),
        b.roll + 2.4 + PI / 2.0,
        1.1 * bump(0.6 * v),
    );
    let mut tool = Tool::new(Place::facing(up(run, 0.4), 14.0 * v));
    tool.dot((0.0, 0.0), 0.36, BRASS)
        .metal()
        .dot((0.0, 0.0), 0.14, INK)
        .flat()
        .rod((0.0, 0.0), (0.0, 0.3), 0.05, INK)
        .flat();
    fx.tool(tool);
    fx.dust(c, 4.6, seg(t, 0.0, 0.8), h.seed + 1);
    fx.chips(up(c, MID), None, t, 1.1, 16, 12.0, LID, h.seed + 2);
    if let Some(ball) = h.ball {
        let jumps = Pose {
            lift: 1.8 * bump(seg(t, 0.06, 0.40)) + 0.4 * bump(seg(t, 0.40, 0.58)),
            roll: 30.0 * eo(seg(t, 0.06, 0.40)) * (1.0 - eo(seg(t, 0.5, 0.9))),
            ..Pose::REST
        };
        fx.pose(ball, jumps);
    }
}

/// The keys the crash knocks out of it: where the `i`th lies in the end, how it is turned, and whether it is a black one.
fn loose(c: P, page: P, roll: f64, i: u64, seed: u64) -> (P, f64, bool) {
    let a = roll + PI / 2.0 + 1.5 * rnd2(seed, 90 + i);
    let from = off(c, roll, (rnd(seed, 60 + i) - 0.5) * 3.2, 2.3);
    let to = polar(from, a, 1.4 + 3.0 * rnd(seed, 30 + i));
    // (on the page: it is there that they are found later)
    let to = (to.0.clamp(0.8, page.0 - 0.8), to.1.clamp(0.8, page.1 - 0.8));
    (to, 6.3 * rnd(seed, 120 + i), i % 3 == 2)
}

/// How many there are, and what chance throws them by: the same number for the crash and for the mark it leaves.
const LOOSE: u64 = 13;
const KEYS_SEED: u64 = 77;

fn keys_fly(fx: &mut Fx, c: P, page: P, roll: f64, t: f64, seed: u64) {
    for i in 0..LOOSE {
        let (to, an, black) = loose(c, page, roll, i, seed);
        let from = off(c, roll, (rnd(seed, 60 + i) - 0.5) * 3.2, 2.3);
        let lasts = 0.42 + 0.25 * rnd(seed, 150 + i);
        let (u, hop) = (seg(t, 0.0, lasts), seg(t, lasts, lasts + 0.18));
        let high = 0.4 + (2.0 + 3.0 * rnd(seed, 160 + i)) * bump(u) + 0.5 * bump(hop);
        let spin = an + 9.0 * rnd2(seed, 170 + i) * (1.0 - eo(u));
        key(fx, along(from, to, 0.92 * eo(u) + 0.08 * hop), high, spin, black);
    }
}

/// One key by itself.
fn key(fx: &mut Fx, at: P, h: f64, roll: f64, black: bool) {
    let mut t = Tool::new(Place::facing(up(at, h), roll));
    if black {
        t.bar(-0.11, -0.42, 0.11, 0.42, EBONY);
    } else {
        t.bar(-0.16, -0.62, 0.16, 0.62, IVORY)
            .bar(-0.16, 0.42, 0.16, 0.62, hex(0xb98a50));
    }
    fx.tool(t);
}

/// What stays: a grand piano pressed into the paper, and its loose keys.
fn pressed(fx: &mut Fx, s: &Strike) {
    let (at, fate) = meant_for(s);
    let fell = match fate {
        Fate::Stays => s.given.iter().find(|g| g.what == Wear::Left).and_then(|g| g.ended),
        Fate::TooLate => Some((s.b - TOO_LATE) * s.beat),
        Fate::Leaves => None,
    };
    let a = seg(fell.unwrap_or(0.0), 0.45, 0.75);
    if a <= 0.0 || !fx.seen(at, 6.0) {
        return;
    }
    let balls: Vec<P> = s.foes.iter().chain(&s.mates).map(|b| b.at).collect();
    let b = berth(at, &balls, s.page);
    let place = Place::facing(up(b.at, 0.0), b.roll).scaled(HUNG, HUNG);
    let lay = |pts: &[P]| -> Vec<P> { pts.iter().map(|p| place.point(*p)).collect() };
    let mut pen = fx.paper();
    let edge = lay(&grand_edge(1.0, -1.0));
    pen.poly(&edge, hex(0x3a3140), 0.62 * a);
    let mut ring = edge.clone();
    ring.push(edge[0]);
    pen.stroke(&ring, 0.13, 0.13, INK, 0.8 * a);
    let (x0, x1, y0, y1) = (-0.88 * WIDTH, 0.88 * WIDTH, -0.94 * LENGTH, -0.72 * LENGTH);
    for i in (0..14).filter(|i| ![1, 4, 5, 8, 11, 12].contains(i)) {
        let (p, q) = (
            lerp(x0, x1, f64::from(i) / 14.0) + 0.03,
            lerp(x0, x1, f64::from(i + 1) / 14.0) - 0.03,
        );
        pen.poly(&lay(&[(p, y0), (q, y0), (q, y1), (p, y1)]), WHITE, a);
    }
    for i in 0..LOOSE {
        let (to, an, black) = loose(b.at, s.page, b.roll, i, KEYS_SEED);
        let (w, l, col) = if black {
            (0.11, 0.42, EBONY)
        } else {
            (0.16, 0.62, WHITE)
        };
        let flat = Place::facing(up(to, 0.0), an);
        let corner =
            |k: f64| [(-w - k, -l - k), (w + k, -l - k), (w + k, l + k), (-w - k, l + k)].map(|p| flat.point(p));
        pen.poly(&corner(0.07), INK, a).poly(&corner(0.0), col, a);
    }
}

// ---- GLISSANDO: a keyboard that opens like a lady's fan

/// Its white keys, and between which of them a black one lies.
const BLADES: usize = 14;
const BLACKS: [usize; 9] = [0, 1, 3, 4, 5, 7, 8, 10, 11];
/// How long it is while it only fans its own ball, and how far it then opens to each side.
const SMALL: f64 = 3.1;
const POLITE: f64 = 0.72;

/// The fan: its rivet, the angles its first and its last key point at, how long it is, how far it is open (0 shut, 1
/// all the way), and how high it lies.
struct Fan {
    rivet: P,
    from: f64,
    to: f64,
    long: f64,
    open: f64,
    h: f64,
    /// Which way its tassel hangs.
    tassel: f64,
}

fn draw_fan(fx: &mut Fx, f: &Fan, swing: f64) {
    let last = BLADES as f64 - 1.0;
    let lead = lerp(0.0, last, f.open);
    let at = |i: f64| lerp(f.from, f.to, i.min(lead) / last);
    let step = (f.to - f.from).abs() / last;
    let mut t = Tool::new(Place::page(f.h));
    // a key from `r0` to `r1` of the fan's length, as wide as the fan is there
    let blade = |i: f64, r0: f64, r1: f64, w: f64| {
        let a = at(i);
        let half = |r: f64| (0.5 * step * r * f.long * w).max(0.10 + 0.07 * r);
        // (the key the finger is on just now stands out a little)
        let out = 1.0 + 0.05 * (1.0 - (lead - i - 1.0).abs() / 2.0).max(0.0);
        let p = |r: f64, side: f64| off(f.rivet, a, r * f.long * out, side * half(r));
        [p(r0, -1.0), p(r1, -1.0), p(r1, 1.0), p(r0, 1.0)]
    };
    t.slab(&blade(0.0, 0.05, 0.98, 0.9), LACQUER);
    for i in (0..BLADES).rev() {
        let x = i as f64;
        t.slab(&blade(x, 0.10, 1.0, 0.94), IVORY);
        t.slab(&blade(x, 0.94, 1.0, 0.90), IVORY_LO).flat();
        t.slab(&blade(x, 0.10, 0.34, 0.94), FELT).flat();
    }
    for i in BLACKS {
        if lead >= i as f64 + 0.9 {
            t.slab(&blade(i as f64 + 0.5, 0.34, 0.72, 0.56), EBONY);
        }
    }
    t.dot(f.rivet, 0.24, BRASS).metal();
    fx.tool(t);
    // its tassel
    let knot = polar(f.rivet, f.tassel + 0.3 * swing, 0.75);
    fx.pipe(f.h - 0.1, &[(f.rivet, 0.05), (knot, 0.05)], FELT, 0.2);
    for i in -1..=1 {
        let a = f.tassel + 0.35 * f64::from(i) + 0.8 * swing;
        fx.pipe(f.h - 0.1, &[(knot, 0.13), (polar(knot, a, 0.75), 0.08)], FELT, 0.3);
    }
}

/// Which way it holds the small fan: ahead, or a little aside where one of its own stands there.
fn poised(s: &Strike) -> f64 {
    let room = |a: f64| {
        let p = polar(s.me, s.way + a, 3.0);
        let mates = (s.mates.iter().filter(|m| m.ball != s.who))
            .map(|m| dist(m.at, p))
            .fold(9.0, f64::min);
        mates.min(3.4) - 0.5 * a.abs() + 0.05 * a.signum() * s.dir()
    };
    s.way
        + [0.0, 0.5, -0.5, 1.0, -1.0, 1.5, -1.5]
            .into_iter()
            .max_by(|a, b| room(*a).total_cmp(&room(*b)))
            .unwrap_or(0.0)
}

/// The angles the giant fan opens from and to, seen from its rivet, and how long it is: past every ball it hits.
fn arc_of(s: &Strike) -> (P, f64, f64, f64) {
    let rivet = polar(s.me, s.way, 1.25);
    let (lo, hi) = (s.blows.iter().map(|b| turn(s.way, angle(rivet, b.at), 1.0)))
        .fold((s.way - 0.55, s.way + 0.55), |(lo, hi), a| (lo.min(a), hi.max(a)));
    let long = s.blows.iter().map(|b| dist(rivet, b.at) + 1.2).fold(6.5, f64::max);
    if s.dir() > 0.0 {
        (rivet, lo - 0.16, hi + 0.16, long)
    } else {
        (rivet, hi + 0.16, lo - 0.16, long)
    }
}

/// When the giant fan snaps shut with everybody in it, when it is flicked open again, and how long they fly home: beats.
const SHUTS: P = (1.05, 1.45);
const FLICKS: f64 = 1.9;
const HOME: f64 = 0.45;

/// It shuts, and sweeps up whom it has struck: they stick in it side by side like peas in a pod, are tapped on the page,
/// and flicked home. `shut` is how far it is shut, `tap` how far it is turned as it taps.
fn swept(fx: &mut Fx, s: &Strike, shut: f64, tap: f64) {
    if s.b < SHUTS.0 {
        return;
    }
    let (rivet, from, to, long) = arc_of(s);
    // who is in it, each of them once, the farthest first
    let mut peas: Vec<(usize, P, f64)> = Vec::new();
    for b in &s.blows {
        let gone = s.blows.iter().any(|o| o.ball == b.ball && (o.popped || o.shielded));
        if b.landed() && !gone && !b.friendly && !peas.iter().any(|p| p.0 == b.ball) {
            peas.push((b.ball, b.at, dist(rivet, b.at)));
        }
    }
    peas.sort_by(|a, b| b.2.total_cmp(&a.2));
    let u = eio(s.on(SHUTS.0, SHUTS.1));
    for (j, (ball, at, far)) in peas.into_iter().enumerate() {
        let n = j as f64;
        // (the edge of the fan takes it along as it gets there; both of them meet in the middle)
        let lies = (turn(s.way, angle(rivet, at), 1.0) - from) / (to - from);
        let edge = if s.b < FLICKS { 0.5 * shut.clamp(0.0, 1.0) } else { 0.5 };
        let share = lies.max(edge).min(1.0 - edge);
        let r = lerp(far, (long - 1.25 - 2.15 * n).max(1.4), u);
        let caught = polar(rivet, lerp(from, to, share) + if s.b < FLICKS { tap } else { 0.0 }, r);
        let lands = FLICKS + HOME + 0.12 * n;
        let v = s.on(FLICKS + 0.12 * n, lands);
        let p = along(caught, at, eo(v));
        let squeezed = pop(s.on(SHUTS.1 - 0.1, SHUTS.1 + 0.1)) * (1.0 - s.on(FLICKS, FLICKS + 0.1));
        fx.pose(
            ball,
            Pose {
                off: (p.0 - at.0, p.1 - at.1),
                lift: 0.4 * u * (1.0 - v) + 3.4 * bump(v),
                squash: 0.26 * squeezed,
                way: 0.5 * (from + to),
                roll: 360.0 * eo(v) * s.dir(),
                ..Pose::REST
            },
        );
        let down = s.since(lands);
        fx.pose(
            ball,
            Pose {
                squash: -0.22 * fade(down, 0.2),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        fx.dust((at.0, at.1 + 0.8), 1.2, seg(down, 0.0, 0.4), s.seed + 70 + j as u64);
    }
    // its outermost key lies over them
    let held = s.on(SHUTS.1 - 0.12, SHUTS.1) * (1.0 - s.on(FLICKS, FLICKS + 0.08));
    if held > 0.0 {
        let a = 0.5 * (from + to) + tap;
        let q = |r: f64, side: f64| off(rivet, a, r, side * (0.12 + 0.02 * r) * held);
        let mut t = Tool::new(Place::page(MID + 0.6));
        t.slab(&[q(0.3, -1.0), q(long, -1.0), q(long, 1.0), q(0.3, 1.0)], LACQUER);
        t.slab(
            &[q(0.5, -0.5), q(long - 0.3, -0.5), q(long - 0.3, 0.0), q(0.5, 0.0)],
            hex(0x5a5a70),
        )
        .flat();
        fx.tool(t);
    }
}

fn glissando(fx: &mut Fx, s: &Strike) {
    let (rivet, from, to, long) = arc_of(s);
    let (dir, held) = (s.dir(), poised(s));
    let small = SMALL * pop(s.on(-4.0, -3.75)) * (1.0 - ei(s.on(3.6, 4.0)));
    // it fans itself before, and coolly after
    let fanning = |b0: f64, b1: f64| s.on(b0, b0 + 0.3) * (1.0 - s.on(b1 - 0.2, b1));
    let before = fanning(-3.4, -2.5);
    let after = fanning(2.95, 3.6);
    let wave = (before + after) * sin(s.since(-3.4) / s.beat * PI * 2.0);
    let polite = (held - dir * POLITE + 0.34 * wave, held + dir * POLITE + 0.34 * wave);
    // how much of the small fan and how much of the giant it is
    let giant = eio(s.on(-1.9, -0.7)) * (1.0 - eio(s.on(2.45, 2.85)));
    let slots: Vec<f64> = {
        let mut all: Vec<usize> = s.blows.iter().map(|b| b.slot).collect();
        all.sort_unstable();
        all.dedup();
        all.iter().map(|k| 0.5 * *k as f64).collect()
    };
    let snaps = if slots.is_empty() { vec![0.0] } else { slots };
    let big_open = {
        let first = snaps[0];
        let u = s.on(first - 0.36, first);
        let mut v = u * u.sqrt();
        for next in snaps.iter().skip(1) {
            v *= 1.0 - 0.5 * eio(s.on(next - 0.46, next - 0.2)) * (1.0 - eo(s.on(next - 0.2, next + 0.02)));
        }
        v * (1.0 - eio(s.on(2.2, 2.5)))
    };
    let small_open =
        eo(s.on(-3.6, -3.35)) * (1.0 - eo(s.on(-2.35, -2.15))) + eo(s.on(2.8, 2.95)) * (1.0 - eo(s.on(3.5, 3.65)));
    // with everybody in it it shuts from both sides
    // (it opens again over ten frames: it is the biggest white thing there is, and all at once it is a flash)
    let shut = eio(s.on(SHUTS.0, SHUTS.1)) * (1.0 - eio(s.on(FLICKS, FLICKS + 0.34)));
    let mid = 0.5 * (from + to);
    let (first, last) = (lerp(from, mid, shut), lerp(to, mid, shut));
    let half = dir * 0.02;
    let folded = turn(held, from, eio(s.on(-1.9, -0.9)) * (1.0 - eio(s.on(2.45, 2.85))));
    // tap, tap, with everybody in it
    let tap = 0.12 * dir * (bump(s.on(1.50, 1.68)) + bump(s.on(1.70, 1.88)));
    let f = Fan {
        rivet: along(polar(s.me, held, 1.25), rivet, giant),
        from: if giant > 0.0 {
            lerp(folded, first, giant) + tap
        } else {
            lerp(folded - half, polite.0, small_open)
        },
        to: if giant > 0.0 {
            lerp(folded + half, last, giant) + tap
        } else {
            lerp(folded + half, polite.1, small_open)
        },
        long: lerp(small, long, giant),
        open: if giant > 0.0 { big_open } else { 1.0 },
        h: lerp(MID + 0.5, LOW, seg(giant, 0.5, 1.0)),
        tassel: lerp(held, s.way, giant) + 1.9 * dir,
    };
    if f.long > 0.2 {
        draw_fan(fx, &f, 0.4 * wave + 0.6 * ring(s.age, 3.0, 0.6));
    }
    // whom a key goes under it throws up
    for b in s.blows.iter().filter(|b| b.landed() && !b.popped) {
        let hop = Pose {
            lift: 1.5 * bump(seg(b.age, 0.02, 0.36)) + 0.4 * bump(seg(b.age, 0.36, 0.52)),
            roll: 24.0 * dir * bump(seg(b.age, 0.02, 0.5)),
            ..Pose::REST
        };
        fx.pose(b.ball, hop);
    }
    swept(fx, s, shut, tap);
    // it is a cool one: it leans back, and sways with its fan
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), held + PI / 2.0, 0.10 * wave),
            roll: 7.0 * wave,
            ..Pose::REST
        },
    );
}

/// The ends of its keys, printed in a wide curve.
fn curve_of_keys(fx: &mut Fx, s: &Strike) {
    let (rivet, from, to, long) = arc_of(s);
    let a = 0.5 * eo(s.now / 0.1);
    let step = (to - from) / (BLADES as f64 - 1.0);
    let mut pen = fx.stain();
    for i in 0..BLADES {
        let an = from + step * i as f64;
        let half = 0.42 * step.abs() * long;
        let end = polar(rivet, an, long);
        let p = |on: f64, across: f64| off(end, an, on, across);
        pen.poly(
            &[p(-0.9, -0.92 * half), p(0.0, -half), p(0.0, half), p(-0.9, 0.92 * half)],
            hex(0x3a2a18),
            0.35 * a,
        );
        pen.stroke(
            &[p(-0.9, -0.92 * half), p(0.0, -half), p(0.0, half), p(-0.9, 0.92 * half)],
            0.10,
            0.10,
            hex(0x3a2a18),
            a,
        );
    }
}

// ---- 88 KEYS: all of them, on end, in one long line

/// A piano's keys, and which of an octave's twelve are black, counted from the A a keyboard begins with.
const KEYS: usize = 88;
const BLACK: [bool; 12] = [
    false, true, false, false, true, false, true, false, false, true, false, true,
];
/// How far apart they stand, and how long a white and a black one is, each with half its width.
const APART: f64 = 0.33;
const LONG: P = (1.65, 0.135);
const SHORT: P = (1.12, 0.115);
/// How a thing that stands up on the page looks on the picture: that much of its height runs up the screen.
const STANDS: f64 = 0.92;
/// How near the line winds round its own ball, and how far from an enemy it passes.
const RING: f64 = 1.75;
const PASSES: f64 = 2.45;
/// The beat the first key gets its push, how long a key takes to fall, and how long a slab does, beats.
const PUSH: f64 = -1.75;
const KEY_FALLS: f64 = 0.24;
const SLAB_FALLS: f64 = 0.28;
/// The beat on which the last key, which stayed up, understands.
const LATE: f64 = 3.0;

/// A slab of ebony that comes down on a ball: its foot, the way it falls, how long and half how wide it is, the beat it
/// lands.
struct Slab {
    foot: P,
    way: f64,
    long: f64,
    half: f64,
    lands: f64,
}

/// The line of dominoes: where each key stands, which way the line runs there and the beat it is knocked over; and the
/// slabs, one a ball.
struct Row {
    keys: Vec<(P, f64, f64)>,
    slabs: Vec<Slab>,
}

/// The last key of the line, which stays up when all the others have gone.
const LAST: usize = KEYS - 1;

/// The line: round the shooter first, then over the page in a soft bend, and past every ball it hits.
fn row(s: &Strike) -> Row {
    let first = s.blows.first().map_or(s.to, |b| b.at);
    let away = angle(s.me, first);
    let leaves = polar(s.me, away, RING + 0.55);
    let last = s.blows.len().saturating_sub(1);
    // past the balls: from the side it comes from, round to the side it goes on
    let mut line = vec![leaves];
    let mut at = Vec::new();
    let mut slabs = Vec::new();
    for (i, b) in s.blows.iter().enumerate() {
        let from = line[line.len() - 1];
        let a = angle(b.at, from);
        let near = polar(b.at, a, PASSES);
        if i == 0 {
            // a soft bend on the long stretch
            let (d, an) = (dist(from, near), angle(from, near));
            for (u, across) in [(0.33, 0.22), (0.67, -0.22)] {
                line.push(off(from, an, u * d, across * d.min(6.0) * s.dir()));
            }
        }
        line.push(near);
        at.push(path_long(&smooth(&line, 4)));
        let on = match s.blows.get(i + 1) {
            Some(next) => turn(a, angle(b.at, next.at), 1.0) - a,
            None => {
                2.0 * if (b.at.1 > 0.5 * s.page.1) == (s.dir() > 0.0) {
                    1.0
                } else {
                    -1.0
                }
            }
        };
        let on = on.signum() * on.abs().clamp(0.8, 2.0);
        line.extend((1..=3).map(|j| polar(b.at, a + on * f64::from(j) / 3.0, PASSES)));
        let (long, half) = if i == last { (2.5, 0.52) } else { (1.75, 0.36) };
        // (beside the ball rather than above or below it: there one sees it come over)
        let level = if cos(a) * s.dir() < 0.35 { PI } else { 0.0 } + if s.dir() > 0.0 { 0.0 } else { PI };
        let side = turn(a, level, 0.75);
        slabs.push(Slab {
            foot: polar(b.at, side, long + 0.85),
            way: side + PI,
            long,
            half,
            lands: 0.5 * b.slot as f64,
        });
    }
    if s.blows.is_empty() {
        line.push(polar(leaves, away, 9.0));
    }
    let line = smooth(&line, 4);
    // what is left of the eighty-eight stands round the shooter, in a ring that opens
    let need = APART * KEYS as f64;
    let round = (need - path_long(&line)).max(4.0);
    let turns = round / (RING + 0.27);
    let steps = 40;
    let mut pts: Vec<P> = (0..steps)
        .map(|j| {
            let u = f64::from(j) / f64::from(steps);
            polar(s.me, away - s.dir() * turns * (1.0 - u), RING + 0.55 * u)
        })
        .collect();
    pts.extend(&line);
    let long = path_long(&pts);
    let ahead = long - path_long(&line);
    let mut knots = vec![(0.0, PUSH)];
    knots.extend(
        s.blows
            .iter()
            .zip(&at)
            .map(|(b, d)| (ahead + d - 1.0, 0.5 * b.slot as f64 - SLAB_FALLS)),
    );
    let knocked = |d: f64| {
        let k = knots.partition_point(|n| n.0 <= d).max(1) - 1;
        match (knots[k], knots.get(k + 1)) {
            (a, Some(b)) => lerp(a.1, b.1, seg(d, a.0, b.0)),
            (a, None) => a.1 + (d - a.0) / 9.0,
        }
    };
    let keys = (0..KEYS)
        .map(|i| {
            let d = long * (i as f64 + 0.3) / KEYS as f64;
            let (p, a) = along_path(&pts, d / long);
            (p, a, knocked(d))
        })
        .collect();
    Row { keys, slabs }
}

fn path_long(pts: &[P]) -> f64 {
    pts.windows(2).map(|w| dist(w[0], w[1])).sum()
}

/// A thing that stands at `foot` and leans over toward `way` by `lean` (0 upright, a quarter turn flat), as the picture
/// has it: its four corners. `long` tall, `half` as wide.
fn standing(foot: P, way: f64, lean: f64, long: f64, half: f64) -> [P; 4] {
    let (up, over) = (long * STANDS * cos(lean), long * sin(lean));
    let top = (foot.0 + over * cos(way), foot.1 + over * sin(way) - up);
    let an = if dist(foot, top) > 1e-6 { angle(foot, top) } else { way };
    [
        off(foot, an, -0.5 * half, -half),
        off(top, an, 0.5 * half, -half),
        off(top, an, 0.5 * half, half),
        off(foot, an, -0.5 * half, half),
    ]
}

/// How far the key `i` leans at the beat `b`, and which way it falls: none lies quite straight.
fn leans(r: &Row, i: usize, b: f64) -> (f64, f64) {
    let (_, way, knocked) = r.keys[i];
    let way = way + 0.42 * rnd2(KEYS_SEED, 400 + i as u64);
    let fall = |from: f64| {
        let u = seg(b, from, from + KEY_FALLS);
        0.5 * PI * u * u
    };
    if i != LAST {
        return (fall(knocked), way);
    }
    // it sways as the others go, stands there by itself, begins to doubt, and falls
    let doubts = 0.16 * seg(b, LATE - 1.0, LATE - 0.1) * sin(b * 13.0);
    (0.35 * ring(b - knocked, 2.0, 1.2) + doubts + fall(LATE - 0.05), way)
}

fn size_of(i: usize) -> P {
    if BLACK[i % 12] { SHORT } else { LONG }
}

fn dominoes(fx: &mut Fx, s: &Strike) {
    let r = row(s);
    fx.dim(0.20 * eo(s.on(-4.0, -3.2)) * (1.0 - s.on(1.8, 2.8)));
    // they set themselves up, one after the other
    let grown = |i: usize| {
        let b = -4.0 + 2.0 * i as f64 / KEYS as f64;
        pop(s.on(b, b + 0.2))
    };
    let mut pen = fx.stain();
    let mut shade = |foot: P, lean: f64, long: f64, half: f64| {
        let far = 0.8 * long * cos(lean).max(0.0);
        if far > 0.1 {
            let to = (foot.0 + 0.80 * far, foot.1 + 0.42 * far);
            pen.line(foot, to, 2.0 * half, hex(0x000000), 0.20);
        }
    };
    for i in 0..KEYS {
        let (long, half) = size_of(i);
        shade(r.keys[i].0, leans(&r, i, s.b).0, long * grown(i), half);
    }
    // those that lie, the last first; then those that stand, the ones further down the page in front
    let layer = |i: usize| {
        let lies = leans(&r, i, s.b).0 > 1.0;
        if lies { (0.0, -(i as f64)) } else { (1.0, r.keys[i].0.1) }
    };
    let mut order: Vec<(P, usize)> = (0..KEYS).filter(|i| grown(*i) > 0.05).map(|i| (layer(i), i)).collect();
    order.sort_by(|(a, _), (b, _)| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut t = Tool::new(Place::page(0.5));
    for (_, i) in order {
        let ((lean, way), (long, half)) = (leans(&r, i, s.b), size_of(i));
        let q = standing(r.keys[i].0, way, lean, long * grown(i), half);
        t.slab(&q, if BLACK[i % 12] { EBONY } else { IVORY });
    }
    fx.tool(t);
    // the slabs, one a ball: they come down on its head
    for (i, sl) in r.slabs.iter().enumerate() {
        let b0 = -2.2 + 0.15 * i as f64;
        let k = pop(s.on(b0, b0 + 0.25)) * (1.0 - ei(s.on(3.4, 4.0)));
        if k < 0.05 {
            continue;
        }
        let u = seg(s.b, sl.lands - SLAB_FALLS, sl.lands);
        let lean = 0.5 * PI * u * u - 0.16 * bump(seg(s.b, sl.lands, sl.lands + 0.35));
        let mut pen = fx.stain();
        let far = 0.8 * sl.long * k * cos(lean).max(0.0);
        pen.line(
            sl.foot,
            (sl.foot.0 + 0.8 * far, sl.foot.1 + 0.42 * far),
            2.0 * sl.half,
            hex(0x000000),
            0.25,
        );
        let q = standing(sl.foot, sl.way, lean, sl.long * k, sl.half * k);
        let mut t = Tool::new(Place::page(MID + 0.6));
        t.slab(&q, LACQUER);
        let on = |x: f64, y: f64| along(along(q[0], q[1], x), along(q[3], q[2], x), y);
        t.slab(
            &[on(0.12, 0.16), on(0.92, 0.16), on(0.92, 0.32), on(0.12, 0.32)],
            hex(0x6a6a8a),
        )
        .flat();
        fx.tool(t);
    }
    // the one that stayed up, in the end
    let (at, _, _) = r.keys[LAST];
    let tick = s.since(LATE + 0.18);
    let (_, way) = leans(&r, LAST, s.b);
    clack(fx, polar(at, way, 1.0), way, tick, 0.9);
    fx.dust(polar(at, way, 1.4), 0.8, seg(tick, 0.0, 0.4), s.seed);
    // the shooter counts them in, a hop an eighth, and gives the first a push
    let hop = [-4.0, -3.5, -3.0, -2.5]
        .iter()
        .map(|b| bump(s.since(*b) / (0.4 * s.beat)))
        .fold(0.0, f64::max);
    let push = bump(s.on(PUSH - 0.35, PUSH + 0.25));
    fx.pose(
        s.who,
        Pose {
            lift: 0.35 * hop,
            off: polar((0.0, 0.0), angle(s.me, r.keys[0].0), 0.5 * push),
            ..Pose::REST
        },
    );
}

/// What stays: the eighty-eight, lying as they fell.
fn road(fx: &mut Fx, s: &Strike) {
    let a = seg(s.b, 3.9, 4.4);
    if a <= 0.0 {
        return;
    }
    let r = row(s);
    let mut pen = fx.paper();
    for i in (0..KEYS).rev() {
        let ((_, way), (long, half)) = (leans(&r, i, 9.0), size_of(i));
        let lying = |more: f64| standing(r.keys[i].0, way, 0.5 * PI, long + more, half + more);
        pen.poly(&lying(0.045), INK, a);
        pen.poly(&lying(0.0), if BLACK[i % 12] { EBONY } else { WHITE }, a);
    }
}
