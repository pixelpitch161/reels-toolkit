//! OCTOBASS's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Lever punch (straight, plain hit): slow and heavy.
//! - LV2, FOOT PEDAL (freeze): a lever stamp: the ball it hits skips its next turn.
//! - LV3, SEVEN LEVERS (fan): seven punches in a fan.
//! - LOW, BELOW HEARING (giant): a note too low to hear: one huge slow shot.
//!
//! It is three and a half metres tall, too big for hands, so it is played with levers and pedals, as in Boxing: a mad
//! wooden machine with a hatch for everything, that always goes click before it goes bang. What is drawn: a boxing glove on
//! a scissor arm, which opens click by click until it is right before the enemy's nose, waits, and punches (and gives a
//! thumbs-up); a boot that steps on the enemy and stays there, tapping its toe to the music, until the enemy's turn is
//! gone; seven arms that open round the ball like a peacock's tail and punch all at once; and a lever that opens a
//! trapdoor under the enemy: it falls in, nothing happens for as long as one can bear it, and then the cellar goes off.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    smooth, turn,
};
use bf_picture::page::strike::{
    Act, BRASS, BRASS_HI, BRASS_LO, Col, Fx, Hit, INK, LOW, MID, P3, Place, Pose, SILVER, Show, Strike, Tool, WHITE,
    Wear, Worn, hex, mix, thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(lever_punch).hit(PUNCH),
    lv2: Act::new(foot_pedal).marks(hobnails).hit(STAMP),
    lv3: Act::new(seven_levers).marks(knuckles).hit(PUNCHES),
    low: Act::new(below_hearing).marks(boarded_up).hit(CELLAR),
    wears: Some(boot_on),
};

/// A glove full of horsehair.
const PUNCH: Hit = Hit { dust: 0.6, ..Hit::FULL };

/// Seven of them: with their own stars, for a special's frame of ink in its dark brown would make the whole picture flash.
const PUNCHES: Hit = Hit { star: 0.0, ..PUNCH };

/// A boot from above.
const STAMP: Hit = Hit {
    star: 0.0,
    jolt: 0.4,
    dust: 1.4,
    ..Hit::FULL
};

/// What comes up out of the cellar has its own fire, and the ball its own flight.
const CELLAR: Hit = Hit {
    star: 0.0,
    jolt: 0.0,
    light: 0.4,
    ..Hit::FULL
};

/// Its wood, from the deep to the light side; the petrol blue felt of its gloves (red is for danger); their cuffs.
const UMBER: Col = hex(0x64401f);
const OAK: Col = hex(0x8c5a2e);
const OAK_HI: Col = hex(0xc08a4e);
const FELT: Col = hex(0x1d7f8e);
const FELT_HI: Col = hex(0x7fd6d6);
const FELT_LO: Col = hex(0x114e5c);
const CUFF: Col = hex(0xfff0d0);
/// The boot: its leather, its cap, its sole.
const BOOT: Col = hex(0x8a4a26);
const BOOT_HI: Col = hex(0xb7703c);
const SOLE: Col = hex(0x40302c);
/// The dark under the page.
const PIT: Col = hex(0x140d18);
/// What burns down there, from its edge to its heart.
const FIRE: [Col; 3] = [hex(0x8a3a16), hex(0xff8a2a), hex(0xffe08a)];
const SMOKE_LO: Col = hex(0x6a5248);

// ---- Lever punch: a boxing glove on a scissor arm

/// How long the slats of the scissor arm are, and how far its crosses open at the most.
const SLAT: f64 = 1.66;
const CROSS: f64 = 1.2;

/// The value on the stairs `steps` (a beat and what it is from there on) at the beat `b`: each step is taken at once, with
/// a click.
fn stairs(b: f64, steps: &[(f64, f64)]) -> f64 {
    let mut v = steps[0].1;
    for q in steps.windows(2) {
        let u = seg(b, q[1].0, q[1].0 + 0.16);
        v = lerp(v, q[1].1, pop(u));
    }
    v
}

/// How far the glove has come at the beat `b`, a share of the way to its enemy: four clicks, two a beat, and home the same
/// way.
fn reach(b: f64) -> f64 {
    if b < 0.0 {
        let clicks = stairs(b, &[(-4.0, 0.0), (-2.5, 0.24), (-2.0, 0.46), (-1.5, 0.68), (-1.0, 0.9)]);
        // right before its nose; back a little; and
        let back = 0.2 * eio(seg(b, -0.6, -0.25));
        return lerp(clicks - back, 1.0, ei(seg(b, -0.15, 0.0)));
    }
    stairs(
        b,
        &[(0.0, 1.0), (0.5, 0.8), (2.0, 0.6), (2.5, 0.4), (3.0, 0.2), (3.5, 0.0)],
    )
}

/// What the glove does on the beat after its punch, another thing by the turn's seed.
#[derive(Clone, Copy, PartialEq)]
enum Tag {
    /// A thumb up.
    WellDone,
    /// One more, very softly.
    OneMore,
    /// It waves.
    Goodbye,
}

fn lever_punch(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let far = dist(s.me, touch);
    // the hatch in its front
    let open = eio(s.on(-3.9, -3.6)) * (1.0 - eio(s.on(3.75, 3.9)));
    let shut = s.since(3.9);
    hatch(fx, s.me, way, open);
    let looks = pop(s.on(-3.5, -3.2)) * (1.0 - s.on(3.7, 3.85));
    if looks <= 0.0 {
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), way, -0.12 * ring(shut, 6.0, 0.2) * f64::from(shut > 0.0)),
                ..Pose::REST
            },
        );
        return;
    }
    let tag = match s.blows.first() {
        Some(b) if !b.popped => [Tag::WellDone, Tag::OneMore, Tag::Goodbye][(s.seed % 3) as usize],
        _ => Tag::WellDone,
    };
    let does = |what: Tag| {
        if tag == what {
            eio(s.on(0.85, 1.0)) * (1.0 - eio(s.on(1.75, 1.95)))
        } else {
            0.0
        }
    };
    let more = if tag == Tag::OneMore {
        ei(s.on(0.84, 1.0)) * (1.0 - eo(s.on(1.0, 1.3)))
    } else {
        0.0
    };
    let r = reach(s.b) + 0.2 * more;
    let kick = 0.14 * ring(s.since(0.0), 7.0, 0.5) * f64::from(s.b >= 0.0);
    // where its knuckles are
    let tip = lerp(2.3, far + 0.15, r).max(1.2) - 1.1 * (1.0 - looks) + kick;
    let tip = tip - 0.5 * bump(s.on(-3.2, -2.8));
    let n = (far / CROSS).ceil().max(4.0) as usize;
    scissors(fx, s.me, way, (0.75, tip - 2.0), n, s.since(0.0));
    let flat = fade(s.since(0.0), 0.55) * f64::from(s.b >= 0.0);
    let thumb = does(Tag::WellDone);
    let waves = 0.5 * sin(TAU * 2.0 * (s.b - 0.85)) * does(Tag::Goodbye);
    let up_ = if cos(way) >= 0.0 { -0.22 } else { 0.22 };
    let at = off(s.me, way, tip - 1.15, 0.0);
    glove(fx, up(at, MID + 0.8), way + up_ * thumb + waves, 1.2, flat, thumb);
    let next = s.since(1.0);
    match tag {
        Tag::WellDone => {
            fx.star(
                up((at.0 + 0.1, at.1 - 2.3), MID + 1.4),
                0.8,
                hex(0xfff2c0),
                next,
                s.seed,
            );
        }
        Tag::OneMore => fx.star(up(touch, MID + 1.4), 0.6, WHITE, next, s.seed),
        Tag::Goodbye => {}
    }
    // who has it before its nose leans back; and one more turns it round
    if let Some(b) = s.blows.first() {
        let lean = eo(s.on(-0.95, -0.75)) * (1.0 - eio(s.on(-0.35, -0.1)));
        let shiver = 0.05 * sin(40.0 * s.t);
        let knock = if tag == Tag::OneMore { 1.0 } else { 0.0 };
        fx.pose(
            b.ball,
            Pose {
                off: polar((0.0, 0.0), way, (0.34 + shiver) * lean + 0.2 * knock * fade(next, 0.3)),
                roll: 14.0 * lean + 30.0 * knock * ring(next, 2.4, 0.7),
                ..Pose::REST
            },
        );
    }
    // each click shakes it, and the punch throws it back
    let click = [-2.5, -2.0, -1.5, -1.0, 2.0, 2.5, 3.0, 3.5].map(|b| fade(s.since(b), 0.12) * f64::from(s.b >= b));
    let shakes: f64 = click.iter().sum();
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), way, -0.12 * shakes - 0.4 * flat),
            roll: 9.0 * shakes,
            ..Pose::REST
        },
    );
}

/// The brass hatch in the front of the ball at `c`, `open` of the way.
fn hatch(fx: &mut Fx, c: P, way: f64, open: f64) {
    if open <= 0.02 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(c, MID + 0.3), way));
    t.oval((0.62, 0.0), 0.34, 0.62, BRASS_LO)
        .oval((0.64, 0.0), 0.24, 0.5, PIT)
        .flat();
    let y = 0.62 + 0.95 * open;
    t.slab(&[(0.42, 0.6), (0.86, 0.6), (0.98, y), (0.5, y)], BRASS).metal();
    t.dot((0.66, 0.62), 0.12, BRASS_HI);
    fx.tool(t);
}

/// The scissor arm from the ball at `c` towards `way`, from `x.0` to `x.1` balls off it, with `n` crosses; `hit` seconds
/// after the blow, whose kick runs back through it.
fn scissors(fx: &mut Fx, c: P, way: f64, x: (f64, f64), n: usize, hit: f64) {
    let w = ((x.1 - x.0) / n as f64).max(0.1);
    let tall = (SLAT * SLAT - w * w).max(0.12).sqrt();
    let mut t = Tool::new(Place::facing(up(c, MID + 0.5), way));
    let half = |i: usize| {
        // the kick, from the glove back to the ball
        let v = 1.0 - i as f64 / n as f64;
        let k = if hit > 0.0 {
            0.5 * bump(seg(hit, 0.28 * v, 0.28 * v + 0.16))
        } else {
            0.0
        };
        0.5 * tall * (1.0 + k)
    };
    let at = |i: usize, side: f64| (x.0 + w * i as f64, side * half(i));
    for i in 0..n {
        t.taper(&[at(i, -1.0), at(i + 1, 1.0)], 0.15, 0.15, OAK);
    }
    for i in 0..n {
        t.taper(&[at(i, 1.0), at(i + 1, -1.0)], 0.15, 0.15, OAK_HI);
    }
    for i in 0..=n {
        t.dot(at(i, 1.0), 0.14, BRASS).dot(at(i, -1.0), 0.14, BRASS);
        if i < n {
            t.dot((x.0 + w * (i as f64 + 0.5), 0.0), 0.14, BRASS_HI);
        }
    }
    fx.tool(t);
}

/// A boxing glove of felt with its wrist at `at`, `k` times as big as a ball or so; `flat` is how hard it is pressed
/// against what it hits, `thumb` how far its thumb is up.
fn glove(fx: &mut Fx, at: P3, way: f64, k: f64, flat: f64, thumb: f64) {
    let mut t = Tool::new(Place::along(at, way).scaled(k * (1.0 - 0.3 * flat), k * (1.0 + 0.32 * flat)));
    t.bar(-0.95, -0.5, -0.3, 0.5, CUFF)
        .bar(-0.78, -0.5, -0.6, 0.5, FELT)
        .flat();
    let hand = [
        (-0.42, 0.5),
        (0.1, 0.78),
        (0.7, 0.76),
        (1.05, 0.42),
        (1.14, -0.1),
        (0.98, -0.62),
        (0.5, -0.84),
        (-0.1, -0.76),
        (-0.42, -0.5),
        (-0.42, 0.5),
    ];
    t.slab(&smooth(&hand, 4), FELT);
    t.taper(
        &smooth(&[(0.72, 0.3), (0.86, -0.1), (0.72, -0.5)], 4),
        0.05,
        0.05,
        FELT_LO,
    )
    .flat();
    let tip = along((0.74, 0.8), (0.1, 1.72), thumb);
    let mid = along((0.3, 0.98), (0.02, 1.2), thumb);
    t.taper(&smooth(&[(-0.18, 0.5), mid, tip], 4), 0.3, 0.27, FELT);
    t.oval((0.44, 0.42), 0.3, 0.13, FELT_HI).flat();
    fx.tool(t);
}

// ---- FOOT PEDAL: a boot that keeps time

/// How long the boot is from its heel to its toe, and how far from the heel the ball's middle is that it stands on.
const LONG: f64 = 4.62;
const STANDS: f64 = 5.45;

/// The angle the boot stands at on the ball at `at`: from below, its toe up the page; from above on one in the lowest row.
fn stance(at: P) -> f64 {
    const MIDDLE: f64 = 16.4;
    let tilt = if at.0 < MIDDLE { -0.42 } else { 0.42 };
    if at.1 < 11.5 { -PI / 2.0 - tilt } else { PI / 2.0 + tilt }
}

/// The boot with its heel at `heel`, pointing at `way`, its toe `lift` of the way up: a laced leather boot with a wooden
/// leg in it.
fn boot(fx: &mut Fx, heel: P3, way: f64, lift: f64, k: f64) {
    if k <= 0.05 {
        return;
    }
    let place = Place::facing((heel.0, heel.1, heel.2 + 0.7 * lift), way).scaled(k * (1.0 - 0.3 * lift), k);
    let mut t = Tool::new(place);
    let half = [
        (-0.95, 0.0),
        (-0.75, 0.68),
        (0.1, 0.96),
        (1.3, 0.78),
        (2.3, 0.88),
        (3.3, 1.08),
        (4.1, 0.94),
        (4.52, 0.46),
        (LONG, 0.0),
    ];
    let shape = |grown: f64, from: f64| -> Vec<P> {
        let line: Vec<P> = smooth(&half, 4).into_iter().filter(|p| p.0 >= from).collect();
        let side = |s: f64| {
            line.iter()
                .map(move |p| (p.0 + grown * (p.0 - 2.0) / 2.6, s * (p.1 + grown * p.1.min(0.5) * 2.0)))
        };
        side(1.0).chain(side(-1.0).rev()).collect()
    };
    t.slab(&shape(0.16, -9.0), SOLE);
    t.slab(&shape(0.0, -9.0), BOOT);
    // the cap, sewn on
    t.slab(&shape(-0.04, 3.35), BOOT_HI);
    t.taper(&[(3.3, -0.98), (3.42, 0.0), (3.3, 0.98)], 0.05, 0.05, SOLE)
        .flat();
    t.oval((3.9, 0.36), 0.36, 0.17, mix(BOOT_HI, WHITE, 0.4)).flat();
    // the tongue and the laces
    t.bar(1.0, -0.36, 3.0, 0.36, mix(BOOT, INK, 0.35)).flat();
    for i in 0..4 {
        let x = 1.55 + 0.44 * f64::from(i);
        t.taper(&[(x, -0.46), (x + 0.24, 0.46)], 0.07, 0.07, CUFF);
        t.taper(&[(x, 0.46), (x + 0.24, -0.46)], 0.07, 0.07, CUFF);
    }
    // a wooden leg
    t.oval((0.12, 0.0), 1.02, 1.0, BOOT_HI);
    t.oval((0.12, 0.0), 0.8, 0.78, OAK_HI);
    t.oval((0.12, 0.0), 0.56, 0.54, OAK)
        .flat()
        .oval((0.12, 0.0), 0.42, 0.4, OAK_HI)
        .flat();
    t.dot((0.12, 0.0), 0.2, BRASS).metal();
    // the bow in the laces
    for side in [-1.0, 1.0] {
        t.taper(
            &smooth(
                &[
                    (1.35, 0.0),
                    (1.2, 0.5 * side),
                    (1.55, 0.72 * side),
                    (1.62, 0.3 * side),
                    (1.38, 0.0),
                ],
                4,
            ),
            0.07,
            0.07,
            CUFF,
        );
    }
    fx.tool(t);
}

/// The brass pedal that folds out of the page under the ball at `c`, `k` of the way.
fn pedal(fx: &mut Fx, c: P, way: f64, k: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(c, LOW), way).scaled(k, 1.0));
    t.bar(-2.05, -1.42, 1.95, 1.42, BRASS).metal();
    for i in 0..7 {
        let x = -1.6 + 0.52 * f64::from(i);
        t.bar(x, -1.14, x + 0.2, 1.14, BRASS_LO).flat();
    }
    t.taper(&[(-2.1, -1.6), (-2.1, 1.6)], 0.24, 0.24, SILVER).metal();
    fx.tool(t);
}

fn foot_pedal(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let caught = s.given.iter().find(|g| g.what == Wear::Frozen);
    let c = caught.map_or_else(|| shot.at(1.0).0, |g| g.at);
    let line = angle(s.me, c);
    let way = stance(c);
    let clack = s.since(-3.75);
    if s.b < 0.0 || caught.is_none() {
        let k = eo(s.on(-4.0, -3.75)) - 0.12 * ring(clack, 6.0, 0.3) * f64::from(clack > 0.0);
        pedal(fx, c, way, k * (1.0 - ei(s.on(3.2, 3.6))));
    }
    // it stands beside its ball and gets into the beat
    let side = if s.me.1 < s.page.1 / 2.0 { 1.0 } else { -1.0 } * s.dir();
    let there = off(s.me, line, -2.0, 2.5 * side);
    let grown = pop(s.on(-3.9, -3.55));
    let goes = eio(s.on(-1.55, -0.3));
    let on = polar(c, way, -STANDS);
    let turned = turn(line, way, goes);
    let taps = bump(seg((s.b + 0.4).rem_euclid(1.0), 0.0, 0.4)) * f64::from(s.b < -1.6 && s.b > -3.5);
    let lift = (0.8 * taps).max(eio(s.on(-1.6, -1.3)) * (1.0 - ei(s.on(-0.14, 0.0))));
    if s.b < 0.0 {
        let at = along(there, on, goes);
        boot(fx, up(at, MID + 0.6 + 4.4 * bump(goes)), turned, lift, grown);
        for b in [-3.0, -2.0] {
            thud(fx, polar(there, line, 3.8), 0.9, s.since(b), s.seed);
        }
        if s.b > -1.0 {
            // it looks up
            if let Some(g) = caught {
                fx.pose(
                    g.ball,
                    Pose {
                        roll: 24.0 * sin(TAU * 1.5 * s.b),
                        size: 1.0 - 0.1 * s.on(-0.6, 0.0),
                        ..Pose::REST
                    },
                );
            }
        }
        return;
    }
    if caught.is_none() {
        // on a note: tap, tap, and off
        let u = seg(s.b, 2.4, 3.6);
        walks_off(fx, on, way, u, tapping(s.b.min(2.4)));
    }
    let hit = s.since(0.0);
    fx.ripple(c, 1.5 + 14.0 * hit, 1.7, 2.0, 0.6 * fade(hit, 0.5));
    let hinge = polar(c, way, -2.1);
    fx.embers(up(hinge, 0.6), None, hit, 0.6, 9, 7.0, hex(0xffd070), s.seed);
}

/// How high its toe is at the beat `b`: down on every beat.
fn tapping(b: f64) -> f64 {
    0.72 * bump(seg(b.rem_euclid(1.0), 0.42, 1.0)).max(0.0)
}

/// The boot, done with, `u` of its way off: two hops back, and gone.
fn walks_off(fx: &mut Fx, heel: P, way: f64, u: f64, lift: f64) {
    let hop = bump((2.0 * u).rem_euclid(1.0)) * f64::from(u > 0.0 && u < 1.0);
    let at = polar(heel, way, -4.0 * u);
    boot(
        fx,
        up(at, MID + 0.6 + 1.4 * hop),
        way,
        lift.max(0.6 * hop),
        1.0 - ei(seg(u, 0.72, 1.0)),
    );
}

/// What holds the enemy until its turn is over: the boot's toe on it, tapping to the music; it looks out each time the
/// toe is up.
fn boot_on(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Frozen {
        return;
    }
    let way = stance(w.at);
    let heel = polar(w.at, way, -STANDS);
    let gone = w.ended.unwrap_or(0.0);
    let u = seg(gone, 0.0, 1.1);
    pedal(fx, w.at, way, 1.0 - eio(seg(gone, 0.25, 0.6)));
    if w.ended.is_some() {
        walks_off(fx, heel, way, u, 0.0);
        return;
    }
    let lift = tapping(w.age / w.beat);
    let since = (w.age / w.beat).rem_euclid(1.0) * w.beat;
    let press = fade(since, 0.16);
    fx.pose(
        w.ball,
        Pose {
            size: 0.93 - 0.06 * press,
            squash: -0.14 * press,
            way,
            roll: 16.0 * lift * if (w.age / w.beat) as i64 % 2 == 0 { 1.0 } else { -1.0 },
            ..Pose::REST
        },
    );
    boot(fx, up(heel, MID + 0.6), way, lift, 1.0);
}

/// What stays: the print of a hobnailed sole.
fn hobnails(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first() else { return };
    let k = s.on(0.1, 0.5);
    if k <= 0.02 {
        return;
    }
    let c = s.blows.first().map_or(m.at, |b| b.at);
    let way = stance(c);
    let heel = polar(c, way, -STANDS);
    let at = |x: f64, y: f64| off(heel, way, x, y);
    let sole = |x0: f64, x1: f64, w0: f64, w1: f64| -> Vec<P> {
        (0..=16)
            .map(|i| {
                let a = PI / 2.0 + PI * f64::from(i) / 16.0;
                at(x0 + 0.55 * cos(a), w0 * sin(a))
            })
            .chain((0..=16).map(|i| {
                let a = -PI / 2.0 + PI * f64::from(i) / 16.0;
                at(x1 + 0.7 * cos(a), w1 * sin(a))
            }))
            .collect()
    };
    let brown = hex(0x9c7a58);
    for part in [sole(-0.4, 0.5, 0.95, 0.9), sole(2.1, 3.95, 0.92, 1.05)] {
        fx.press(&part, 0.7 * k);
        fx.stain().poly(&part, brown, 0.55 * k);
    }
    let mut pen = fx.stain();
    for i in 0..3 {
        let a = TAU * f64::from(i) / 3.0;
        pen.disc(at(0.1 + 0.42 * cos(a), 0.42 * sin(a)), 0.13, SOLE, 0.7 * k);
    }
    for i in 0..5 {
        for y in [-0.5, 0.0, 0.5] {
            pen.disc(at(2.0 + 0.5 * f64::from(i), y), 0.13, SOLE, 0.7 * k);
        }
    }
}

// ---- SEVEN LEVERS: a peacock's tail of fists

/// How many arms it has; how long an upper arm is.
const ARMS: usize = 7;
const UPPER: f64 = 2.5;

/// One of the seven: the angle it punches at, how far its knuckles get, and whether they find something there.
struct Arm {
    way: f64,
    far: f64,
    finds: bool,
}

/// The seven, from the left of the way it looks to the right: one for each shot, the rest beat the bare page beside them.
fn arms(s: &Strike) -> Vec<Arm> {
    let mut all: Vec<Arm> = (s.shots.iter())
        .map(|shot| {
            let q = shot.at(1.0).0;
            Arm {
                way: angle(s.me, q),
                far: dist(s.me, q),
                finds: true,
            }
        })
        .collect();
    let look = s.way;
    let turned = |a: f64| (a - look + PI).rem_euclid(TAU) - PI;
    all.sort_by(|p, q| turned(p.way).total_cmp(&turned(q.way)));
    let mut side = 0;
    while all.len() < ARMS {
        let first = side % 2 == 0;
        let next = if first { &all[0] } else { &all[all.len() - 1] };
        let way = next.way + if first { -0.42 } else { 0.42 };
        let arm = Arm {
            way,
            far: 4.6 + 1.2 * rnd(s.seed, side),
            finds: false,
        };
        if first {
            all.insert(0, arm)
        } else {
            all.push(arm)
        }
        side += 1;
    }
    all
}

fn seven_levers(fx: &mut Fx, s: &Strike) {
    let all = arms(s);
    let n = all.len();
    let middle = (n - 1) as f64 / 2.0;
    let look = angle(
        (0.0, 0.0),
        all.iter().fold((0.0, 0.0), |p, a| (p.0 + cos(a.way), p.1 + sin(a.way))),
    );
    let mut shakes = 0.0;
    for (i, arm) in all.iter().enumerate() {
        let i_ = i as f64;
        // clack, one a sixteenth: up they go
        let opens = -4.0 + 0.25 * i_;
        let k = pop(s.on(opens, opens + 0.25));
        shakes += fade(s.since(opens), 0.1) * f64::from(s.b > opens);
        // and home again one after the other; the last one is stuck, and has to be pulled
        let last = i == n - 1;
        let homes = if last { 3.5 } else { 2.0 + 0.2 * i_ };
        let home = eio(s.on(homes, homes + 0.35));
        let tugs = if last {
            0.5 * (bump(s.on(2.75, 3.0)) + bump(s.on(3.05, 3.3)))
        } else {
            0.0
        };
        if k <= 0.02 || home >= 1.0 {
            continue;
        }
        let tail = look + (i_ - middle) * 0.5;
        let aims = eio(s.on(-1.5, -0.9));
        let way = lerp(tail, near(arm.way, tail), aims);
        let drawn = eio(s.on(-1.0, -0.45));
        let punch = ei(s.on(-0.32, 0.0));
        let shiver = 0.12 * ring(s.since(0.0) - 0.03 * i_, 8.0, 0.7) * f64::from(s.b > 0.0);
        let rest = 3.7 + 0.12 * sin(9.0 * s.t + i_) * (1.0 - punch);
        let tip = lerp(lerp(rest, 2.9, drawn), arm.far + 0.1, punch) + shiver - tugs;
        let tip = lerp(tip, 1.4, home) * k;
        // well done, all of you
        let thumb = eio(s.on(0.8 + 0.07 * i_, 0.95 + 0.07 * i_)) * (1.0 - eio(s.on(1.55, 1.75)));
        fist_arm(fx, s, way, tip, (k * (1.0 - 0.6 * home), thumb), i);
        if s.b >= 0.0 {
            let q = polar(s.me, way, arm.far);
            let hit = s.blows.iter().any(|b| dist(b.at, q) < 1.4);
            if !hit || !arm.finds {
                thud(fx, q, 1.4, s.since(0.0), s.seed + i as u64);
            }
        }
    }
    for (i, b) in s.blows.iter().enumerate() {
        fx.star(up(b.rim, MID + 1.3), 1.7, hex(0xfff2c0), b.age, s.seed + i as u64);
    }
    let kick = fade(s.since(0.0), 0.3) * f64::from(s.b >= 0.0);
    let back = polar((0.0, 0.0), look, -0.45 * kick);
    fx.pose(
        s.who,
        Pose {
            off: back,
            roll: 10.0 * shakes,
            ..Pose::REST
        },
    );
    crank(fx, s, look);
}

/// The angle `a`, a whole turn on or back, whichever is nearest to `to`.
fn near(a: f64, to: f64) -> f64 {
    to + (a - to + PI).rem_euclid(TAU) - PI
}

/// One arm of the machine out to `tip` balls at the angle `way`: a wooden upper arm, a brass elbow, a forearm that slides
/// out of it, a fist `k` times its size with its `thumb` that far up.
fn fist_arm(fx: &mut Fx, s: &Strike, way: f64, tip: f64, (k, thumb): (f64, f64), i: usize) {
    let mut t = Tool::new(Place::facing(up(s.me, MID + 0.4 + 0.05 * i as f64), way));
    let wrist = (tip - 1.5).max(0.9);
    let elbow = UPPER.min(wrist);
    if wrist > elbow {
        t.taper(&[(elbow - 0.4, 0.0), (wrist, 0.0)], 0.17, 0.17, OAK_HI);
    }
    t.taper(&[(0.8, 0.0), (elbow, 0.0)], 0.27, 0.25, OAK);
    t.dot((0.95, 0.0), 0.26, BRASS)
        .metal()
        .bar(elbow - 0.16, -0.36, elbow + 0.14, 0.36, BRASS)
        .metal();
    fx.tool(t);
    let flat = 0.8 * fade(s.since(0.0), 0.45) * f64::from(s.b >= 0.0);
    glove(
        fx,
        up(polar(s.me, way, tip - 0.95), MID + 0.6 + 0.05 * i as f64),
        way,
        0.88 * k,
        flat,
        thumb,
    );
}

/// The crank at its back that all seven hang on: it is wound up on every beat, and spins free on the one.
fn crank(fx: &mut Fx, s: &Strike, look: f64) {
    let k = pop(s.on(-4.0, -3.7)) * (1.0 - ei(s.on(3.6, 4.0)));
    if k <= 0.05 {
        return;
    }
    let a = if s.b < 0.0 {
        stairs(s.b, &[(-4.0, 0.0), (-3.0, 1.6), (-2.0, 3.2), (-1.0, 4.8)])
    } else {
        4.8 - 22.0 * eo(s.on(0.0, 2.6))
    };
    let c = polar(s.me, look + PI, 1.25);
    let mut t = Tool::new(Place::facing(up(c, MID + 0.9), a).scaled(k, k));
    t.dot((0.0, 0.0), 0.55, BRASS).metal();
    for j in 0..8 {
        let a = TAU * f64::from(j) / 8.0;
        t.taper(
            &[(0.5 * cos(a), 0.5 * sin(a)), (0.74 * cos(a), 0.74 * sin(a))],
            0.12,
            0.09,
            BRASS,
        );
    }
    t.taper(&[(0.0, 0.0), (1.15, 0.0)], 0.13, 0.11, SILVER)
        .metal()
        .dot((1.15, 0.0), 0.24, FELT);
    fx.tool(t);
}

/// What stays: the prints of its knuckles, four dents each.
fn knuckles(fx: &mut Fx, s: &Strike) {
    let k = s.on(0.1, 0.5);
    if k <= 0.02 {
        return;
    }
    for arm in arms(s) {
        let q = polar(s.me, arm.way, arm.far);
        for y in [-0.6_f64, -0.2, 0.2, 0.6] {
            let p = off(q, arm.way, 0.1 - 0.25 * y.abs(), y);
            let dent: Vec<P> = (0..=12).map(|i| polar(p, TAU * f64::from(i) / 12.0, 0.2)).collect();
            fx.press(&dent, 0.8 * k);
            fx.stain().disc(p, 0.18, hex(0x9c7a58), 0.5 * k);
        }
    }
}

// ---- BELOW HEARING: there is a cellar under the page

/// Half as wide as the trapdoor is.
const HATCH: f64 = 2.35;
/// The beats the lever is thrown, the doors open, the ball falls, the doors are shut again and it comes down on them.
const CLUNK: f64 = -3.0;
const OPENS: f64 = -1.5;
const FALLS: f64 = -1.0;
const SHUTS: f64 = 1.3;
const LANDS: f64 = 2.0;

fn below_hearing(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let hit = s.blows.first();
    let c = hit.map_or_else(|| shot.at(1.0).0, |b| b.at);
    let line = angle(s.me, c);
    // the lever beside it
    let side = if s.me.1 < s.page.1 / 2.0 { 1.0 } else { -1.0 } * s.dir();
    let foot = off(s.me, line, 0.6, 2.3 * side);
    slot(fx, foot, c, eo(s.on(CLUNK, CLUNK + 0.7)), 1.0);
    lever(fx, s, foot, line);
    // the square draws itself round the enemy; it hops
    let drawn = s.on(CLUNK + 0.6, OPENS - 0.15);
    let open = if s.b < SHUTS {
        eo(s.on(OPENS, OPENS + 0.22))
    } else {
        1.0 - ei(s.on(SHUTS, SHUTS + 0.2))
    };
    trapdoor(fx, s, c, drawn, open);
    if let Some(b) = hit {
        falls(fx, s, b.ball, c);
    }
    let gone = s.since(0.0);
    if gone >= 0.0 {
        cellar(fx, s, c, gone);
    }
}

/// The floor lever: it comes up out of the page beside its ball, and is thrown over.
fn lever(fx: &mut Fx, s: &Strike, foot: P, line: f64) {
    let k = pop(s.on(-4.0, -3.65)) * (1.0 - ei(s.on(3.4, 3.9)));
    if k <= 0.05 {
        return;
    }
    let thrown = ei(s.on(CLUNK - 0.32, CLUNK)) - 0.08 * ring(s.since(CLUNK), 7.0, 0.35) * f64::from(s.b > CLUNK);
    let d = if cos(line) >= 0.0 { 1.0 } else { -1.0 };
    let lean = d * lerp(-0.75, 0.95, thrown);
    let mut t = Tool::new(Place::facing(up(foot, LOW), 0.0).scaled(k, k));
    t.bar(-0.95, -0.42, 0.95, 0.42, BRASS_LO)
        .metal()
        .bar(-0.6, -0.14, 0.6, 0.14, PIT)
        .flat();
    fx.tool(t);
    let mut t = Tool::new(Place::facing(up(foot, MID + 1.0), lean).scaled(k, k));
    t.taper(&[(0.0, 0.0), (0.0, 3.3)], 0.24, 0.18, OAK);
    t.bar(-0.3, 0.7, 0.3, 0.98, BRASS).metal();
    t.taper(&[(0.0, 3.1), (0.0, 4.1)], 0.3, 0.3, FELT)
        .dot((0.0, 4.2), 0.3, FELT);
    t.oval((-0.1, 3.7), 0.08, 0.3, FELT_HI).flat();
    fx.tool(t);
    let clunk = s.since(CLUNK);
    thud(fx, (foot.0 + 1.2 * d, foot.1), 1.2, clunk, s.seed + 2);
    fx.pose(
        s.who,
        Pose {
            off: (0.0, 0.0),
            roll: 14.0 * d * ring(clunk, 5.0, 0.4) * f64::from(clunk > 0.0),
            ..Pose::REST
        },
    );
}

/// The slot its rod runs along under the page, `u` of the way from the lever's `foot` to the ball at `c`.
fn slot(fx: &mut Fx, foot: P, c: P, u: f64, k: f64) {
    if u <= 0.02 {
        return;
    }
    let way = angle(foot, c);
    let far = (dist(foot, c) - HATCH).max(0.5);
    let to = polar(foot, way, far * u);
    let mut pen = fx.paper();
    pen.line(foot, to, 0.3, hex(0x8f7a5e), 0.8 * k)
        .line(foot, to, 0.17, PIT, 0.95 * k);
    if u < 1.0 {
        // the rod's brass end, rattling along
        let mut t = Tool::new(Place::facing(up(to, LOW), way));
        t.bar(-0.7, -0.15, 0.25, 0.15, BRASS)
            .metal()
            .dot((0.25, 0.0), 0.2, BRASS_HI);
        fx.tool(t);
        fx.puff(
            up(polar(foot, way, far * (u - 0.1).max(0.0)), 0.4),
            0.5,
            hex(0xefe4cc),
            0.4,
            7,
        );
    }
}

/// The trapdoor round the ball at `c`: its outline `drawn` of the way round, its two doors `open` of theirs, and what one
/// sees between them. It takes the ball's mat with it, so it lies over it; at the end it lets the mat be seen again.
fn trapdoor(fx: &mut Fx, s: &Strike, c: P, drawn: f64, open: f64) {
    if drawn <= 0.0 {
        return;
    }
    let left = 1.0 - eio(s.on(3.6, 4.3));
    if s.b < OPENS {
        let corners = [
            (-HATCH, -HATCH),
            (HATCH, -HATCH),
            (HATCH, HATCH),
            (-HATCH, HATCH),
            (-HATCH, -HATCH),
        ];
        let corner = |i: usize| (c.0 + corners[i].0, c.1 + corners[i].1);
        let mut pen = fx.paper();
        for i in 0..4 {
            let u = seg(drawn * 4.0, i as f64, i as f64 + 1.0);
            if u > 0.0 {
                pen.line(corner(i), along(corner(i), corner(i + 1), u), 0.2, PIT, 0.95);
            }
        }
        if drawn >= 1.0 {
            pen.line((c.0, c.1 - HATCH), (c.0, c.1 + HATCH), 0.16, PIT, 0.95);
        }
        return;
    }
    if open > 0.0 {
        // the shaft: beams at its edge, black below
        let square = |r: f64, y: f64| {
            [
                (c.0 - r, c.1 - r + y),
                (c.0 + r, c.1 - r + y),
                (c.0 + r, c.1 + r),
                (c.0 - r, c.1 + r),
            ]
        };
        let mut t = Tool::new(Place::page(LOW));
        t.slab(&square(HATCH, 0.0), UMBER).flat();
        t.slab(&square(HATCH - 0.28, 0.2), mix(UMBER, PIT, 0.6)).flat();
        t.slab(&square(HATCH - 0.5, 0.5), PIT).flat();
        let glow = fade(s.since(0.0), 1.1) * f64::from(s.b >= 0.0);
        if glow > 0.0 {
            t.slab(&square(HATCH - 0.28, 0.2), FIRE[1]).flat().glass(glow);
            t.slab(&square(HATCH - 0.9, 0.6), FIRE[2]).flat().glass(glow);
        }
        fx.tool(t);
    }
    for side in [-1.0, 1.0] {
        door(fx, c, side, open, s.on(0.0, 0.2), left);
    }
}

/// One of its doors (`side` -1 the left one), hinged at the outer edge, `open` of the way: four boards and two brass
/// straps, `burnt` along the middle, and `left` of it to be seen.
fn door(fx: &mut Fx, c: P, side: f64, open: f64, burnt: f64, left: f64) {
    if left <= 0.02 {
        return;
    }
    let wide = HATCH * cos(open * PI * 0.94);
    let h = if open > 0.05 && open < 0.95 { MID + 0.4 } else { LOW };
    let mut t = Tool::new(Place::page(h));
    let x = |v: f64| c.0 + side * (HATCH - wide * v);
    let y = |v: f64| c.1 - HATCH + 2.0 * HATCH * v;
    t.slab(
        &[(x(0.0), y(0.0)), (x(1.0), y(0.0)), (x(1.0), y(1.0)), (x(0.0), y(1.0))],
        OAK,
    )
    .glass(left);
    for i in 1..4 {
        let v = f64::from(i) / 4.0;
        t.taper(&[(x(v), y(0.02)), (x(v), y(0.98))], 0.035, 0.035, UMBER)
            .flat()
            .glass(left);
    }
    if burnt > 0.0 {
        t.slab(
            &[(x(0.72), y(0.0)), (x(1.0), y(0.0)), (x(1.0), y(1.0)), (x(0.8), y(1.0))],
            mix(OAK, INK, 0.75),
        )
        .flat()
        .glass(0.8 * burnt * left);
    }
    for v in [0.2, 0.8] {
        t.taper(&[(x(-0.02), y(v)), (x(0.62), y(v))], 0.17, 0.12, BRASS)
            .metal()
            .glass(left);
        t.dot((x(0.0), y(v)), 0.24, BRASS_HI).glass(left);
    }
    fx.tool(t);
}

/// What the enemy does: it hops as the line runs round it, hangs in the air for a moment, looks down, is gone; comes up
/// again bigger than it ever was, turns over twice, and lands on the doors.
fn falls(fx: &mut Fx, s: &Strike, ball: usize, c: P) {
    if s.b < OPENS {
        fx.pose(
            ball,
            Pose {
                lift: 0.5 * bump(s.on(CLUNK + 0.7, CLUNK + 1.0)),
                ..Pose::REST
            },
        );
        return;
    }
    if s.b < 0.0 {
        let u = ei(s.on(FALLS, FALLS + 0.55));
        let looks = sin(TAU * 1.5 * s.on(OPENS + 0.15, FALLS)) * f64::from(s.b < FALLS);
        fx.pose(
            ball,
            Pose {
                size: lerp(1.0, 0.1, u),
                roll: 22.0 * looks + 200.0 * u,
                ..Pose::REST
            },
        );
        // the dark closes over it
        if u > 0.05 {
            let mut t = Tool::new(Place::page(MID + 0.1));
            t.dot(c, lerp(1.0, 0.3, u), PIT).flat().glass((1.3 * u).min(1.0));
            fx.tool(t);
        }
        fx.puff(up(c, 0.6), 1.4, hex(0xb9a48c), s.on(FALLS + 0.55, FALLS + 1.3), s.seed);
        return;
    }
    let u = s.on(0.0, LANDS);
    let after = s.since(LANDS);
    let bounce = 0.6 * bump(seg(after, 0.0, 0.2)) + 0.2 * bump(seg(after, 0.2, 0.32));
    fx.pose(
        ball,
        Pose {
            size: 1.0 - 0.12 * fade(after, 0.12) * f64::from(after >= 0.0),
            lift: 7.5 * bump(u) + bounce,
            roll: 720.0 * u,
            ..Pose::REST
        },
    );
    thud(fx, c, 2.0, after, s.seed + 9);
    // and it smokes
    for i in 0..5 {
        let i_ = f64::from(i);
        let v = (0.55 * s.age + 0.2 * i_).rem_euclid(1.0);
        if (0.1..3.9).contains(&s.b) {
            let at = (c.0 + 0.4 * sin(5.0 * i_ + 2.0 * s.age) + 0.3 * v, c.1 - 0.5 - 1.7 * v);
            fx.puff(
                up(at, MID + 0.6 + 7.0 * bump(u)),
                0.42 + 0.3 * v,
                SMOKE_LO,
                v,
                s.seed + 50 + i as u64,
            );
        }
    }
}

/// The cellar going off, `gone` seconds after: the page is lit from below, fire and brown smoke and boards come up out of
/// the hole.
fn cellar(fx: &mut Fx, s: &Strike, c: P, gone: f64) {
    // (it grows for some frames: all at once it would make the whole picture flash)
    let glow = eio(seg(gone, -0.02, 0.17)) * fade(gone, 1.2);
    fx.pool(c, 6.0, FIRE[1], 0.75 * glow);
    fx.lit(up(c, 1.2), FIRE[1], 1.1 * glow, 5.0);
    fx.ripple(c, 2.0 + 15.0 * gone, 2.0, 3.0, 1.1 * fade(gone, 0.8));
    // light through the cracks round the hole
    for i in 0..12u64 {
        let a = TAU * (i as f64 + 0.6 * rnd(s.seed, i)) / 12.0;
        let long = (2.0 + 3.4 * rnd(s.seed, 20 + i)) * eo(seg(gone, 0.0, 0.18));
        let p = polar(c, a, HATCH + 0.2);
        fx.light()
            .stroke(&[p, polar(p, a, long)], 0.5, 0.04, FIRE[1], 0.75 * glow);
    }
    // it goes off in the middle, and then in its four corners, one after the other: the fire rolls through the cellar (and
    // all of it at once would make the whole picture flash)
    let fire = [SMOKE_LO, FIRE[1], FIRE[2]];
    fx.boom(up(c, LOW), 2.4, gone, fire, s.seed);
    for (i, (x, y)) in [(-1.8, 1.6), (1.8, -1.6), (1.7, 1.7), (-1.7, -1.7)]
        .into_iter()
        .enumerate()
    {
        let late = gone - 0.08 * (i + 1) as f64;
        fx.boom(up((c.0 + x, c.1 + y), LOW), 2.1, late, fire, s.seed + 5 + i as u64);
    }
    for i in 0..6u64 {
        let v = seg(gone, 0.05 * i as f64, 0.62 + 0.05 * i as f64);
        let at = polar(c, TAU * (i as f64 + rnd(s.seed, 30 + i)) / 6.0, 1.4 + 2.4 * eo(v));
        fx.puff(
            up((at.0, at.1 - 0.8 * v), LOW + 1.0 + 2.0 * v),
            0.8 + 0.7 * v,
            SMOKE_LO,
            v,
            s.seed + 60 + i,
        );
    }
    // boards
    for i in 0..7u64 {
        let u = seg(gone, 0.0, 0.9 + 0.35 * rnd(s.seed, 70 + i));
        let left = 1.0 - ei(seg(s.b, 3.4, 4.2));
        let a = TAU * (i as f64 + 0.5 * rnd(s.seed, 80 + i)) / 7.0;
        let at = polar(c, a, 1.0 + (2.6 + 2.6 * rnd(s.seed, 90 + i)) * eo(u));
        let h = LOW + 6.0 * bump(u);
        let mut t = Tool::new(Place::facing(up(at, h), a + 9.0 * rnd2(s.seed, 100 + i) * u).scaled(left, left));
        t.bar(-0.95, -0.2, 0.95, 0.2, if i % 2 == 0 { OAK } else { OAK_HI });
        t.dot((0.7, 0.0), 0.06, INK).flat().dot((-0.7, 0.0), 0.06, INK).flat();
        if left > 0.05 {
            fx.tool(t);
        }
    }
    fx.embers(up(c, 1.5), None, gone, 0.9, 14, 9.0, FIRE[1], s.seed);
}

/// What stays: the trapdoor, shut, burnt along its middle, and the slot that leads back to where the lever stood.
fn boarded_up(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first() else { return };
    let k = eio(s.on(3.6, 4.2));
    if k <= 0.02 {
        return;
    }
    let c = s.blows.first().map_or(m.at, |b| b.at);
    let side = if s.me.1 < s.page.1 / 2.0 { 1.0 } else { -1.0 } * s.dir();
    let foot = off(s.me, angle(s.me, c), 0.6, 2.3 * side);
    slot(fx, foot, c, 1.0, 0.55 * k);
    let mut pen = fx.paper();
    let r = HATCH;
    let square = |r: f64| {
        [
            (c.0 - r, c.1 - r),
            (c.0 + r, c.1 - r),
            (c.0 + r, c.1 + r),
            (c.0 - r, c.1 + r),
        ]
    };
    pen.poly(&square(r + 0.1), mix(UMBER, INK, 0.4), 0.9 * k)
        .poly(&square(r), hex(0x9a7a58), 0.95 * k);
    for i in 1..8 {
        let x = c.0 - r + 2.0 * r * f64::from(i) / 8.0;
        let w = if i == 4 { 0.16 } else { 0.07 };
        pen.line((x, c.1 - r), (x, c.1 + r), w, UMBER, 0.85 * k);
    }
    pen.oval(c, 0.85, 1.05 * r, 0.0, mix(UMBER, INK, 0.5), 0.5 * k);
    for (x, d) in [(-r, 1.0), (r, -1.0)] {
        for y in [-0.6 * r, 0.6 * r] {
            pen.line(
                (c.0 + x, c.1 + y),
                (c.0 + x + 1.2 * d, c.1 + y),
                0.26,
                hex(0xa8843c),
                0.9 * k,
            );
        }
    }
}
