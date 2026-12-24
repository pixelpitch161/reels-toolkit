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
    Act, BRASS, BRASS_HI, BRASS_LO, Blow, Col, Fx, HIGH, Hit, HitKind, INK, LOW, MID, On, P3, Place, Pose, SILVER, Show,
    Strike, Tool, WHITE, Wants, Wear, Worn, hex, luma, mix, thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(lever_punch).hit(PUNCH),
    lv2: Act::new(foot_pedal).marks(hobnails).hit(STAMP),
    // (the machine stands between the two sides: its reels are what one waits for, its coins what one gets)
    lv3: Act::new(jackpot)
        .marks(loose_change)
        .hit(COINS)
        .camera(Wants::Shooter((4.9, -0.9), 3.3), -4.0, 3.4),
    low: Act::new(below_hearing).marks(boarded_up).hit(CELLAR),
    wears: Some(boot_on),
};

/// A glove full of horsehair.
const PUNCH: Hit = Hit { dust: 0.6, ..Hit::FULL };

/// A coin as big as a ball: gold rings, and little dust.
const COINS: Hit = Hit { dust: 0.4, ..Hit::FULL }.in_col(hex(0xffe9a0));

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

// ---- JACKPOT: a one-armed bandit, and you are what is on its reels

/// Its cherries, its gold, and their leaves.
const CHERRY: Col = hex(0xe5303c);
const GOLD: Col = hex(0xffce3a);
const GOLD_HI: Col = hex(0xfff4b8);
const GOLD_LO: Col = hex(0xb06a16);
const LEAF: Col = hex(0x3da34c);

/// The machine on its own page, its foot's middle at the origin, its arm to the left: half as wide as it is and as tall;
/// its three windows (how high their middles are, how far apart, half as wide and half as high as they are); the mouth
/// its coins come out of, its tray, the hub of its arm and how long that is.
const BANDIT: (f64, f64) = (2.4, 6.9);
const PANE: (f64, f64, f64, f64) = (4.05, 1.33, 0.58, 0.80);
const MOUTH: P = (0.0, 2.22);
const TRAY: P = (0.0, 0.95);
const HUB: P = (-2.5, 3.1);
const ARM: f64 = 2.8;
/// The beats it comes down on, its arm is pulled by, and its reels stop on: the third one takes its time.
const THUMPS: f64 = -3.5;
const PULLED: f64 = -3.0;
const STOPS: [f64; 3] = [-2.0, -1.5, -0.5];
/// How long a coin flies, in beats, and how big it is.
const FLIES: f64 = 0.42;
const COIN: f64 = 0.92;

/// Where the machine's foot stands: between the two sides, on the enemy's side of the middle, where it hides nobody.
fn stands(s: &Strike) -> P {
    let far = s.foes.iter().map(|b| b.at.1).sum::<f64>() / s.foes.len().max(1) as f64;
    let far = if s.foes.is_empty() { s.to.1 } else { far };
    let best = (s.me.0 + 5.1 * s.dir(), lerp(s.me.1, far, 0.4) + 0.5 * BANDIT.1);
    let mut found = (f64::INFINITY, best);
    for i in 0..=24 {
        for j in 0..=20 {
            let foot = (
                s.page.0 * (0.33 + 0.34 * f64::from(i) / 24.0),
                lerp(BANDIT.1 + 0.4, s.page.1 - 0.5, f64::from(j) / 20.0),
            );
            let mut costs = dist(foot, best);
            for (n, b) in s.mates.iter().chain(&s.foes).enumerate() {
                let (dx, dy) = (b.at.0 - foot.0, b.at.1 - (foot.1 - 0.5 * BANDIT.1));
                // (the arm is on the shooter's side, and it may brush the shooter)
                let wide = BANDIT.0 + if dx * s.dir() < 0.0 { 0.9 } else { 0.1 };
                let out = (dx.abs() - wide).max(dy.abs() - 0.5 * BANDIT.1 - 0.1);
                costs += 60.0 * (1.5 - out).max(0.0) * if n < s.mates.len() { 1.0 } else { 2.0 };
            }
            if costs < found.0 {
                found = (costs, foot);
            }
        }
    }
    found.1
}

/// The blows its coins strike: all that did not come from above.
fn paid(s: &Strike) -> Vec<Blow> {
    (s.blows.iter()).filter(|b| b.kind == HitKind::Own && !b.above).copied().collect()
}

/// The machine's own page in this frame: it falls, thumps down, jumps at every reel that stops and every coin it spits.
fn bandit(s: &Strike, coins: &[Blow]) -> Place {
    let falls = ei(s.on(-4.0, THUMPS));
    let after = |t: f64, k: f64| k * ring(t, 5.0, 0.4) * f64::from(t >= 0.0);
    let mut low = after(s.since(THUMPS), 0.16);
    for stop in STOPS {
        low += after(s.since(stop), 0.06);
    }
    let mut kick = 0.0;
    for b in coins {
        let out = b.age + FLIES * s.beat;
        low += after(out, 0.09);
        kick += 0.05 * fade(out, 0.16) * f64::from(out >= 0.0);
    }
    // it trembles with the third reel, and coughs up the last one
    let shiver = 0.012 * sin(s.t * 70.0) * bump(s.on(-1.3, -0.3)) + 0.03 * sin(s.t * 60.0) * bump(s.on(3.25, 3.55));
    let h = LOW + HIGH * (1.0 - falls);
    Place::facing(up(stands(s), h), -s.dir() * kick.min(0.09) + shiver).scaled(s.dir() * (1.0 + 0.6 * low), 1.0 - low)
}

fn jackpot(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let coins = paid(s);
    let place = bandit(s, &coins);
    let foot = (place.at.0, place.at.1);
    // what comes down there?
    let falls = s.on(-4.0, THUMPS);
    if falls < 1.0 {
        fx.stain().oval(foot, 2.6 * (0.5 + 0.5 * falls), 0.8, 0.0, hex(0x5a3a30), 0.5 * falls);
    }
    thud(fx, foot, 3.0, s.since(THUMPS), s.seed);
    machine(fx, s, &place, &coins);
    gambler(fx, s, &place, &coins);
    // whose face is that?
    for (i, b) in s.foes.iter().enumerate() {
        let starts: f64 = STOPS.iter().map(|stop| bump(s.on(*stop, stop + 0.42))).sum();
        let fear = s.on(-1.4, -0.5) * f64::from(s.b < 0.0);
        fx.pose(
            b.ball,
            Pose {
                lift: 0.9 * starts * f64::from(s.b < 0.0),
                off: (0.06 * fear * sin(s.t * 52.0 + i as f64), 0.0),
                ..Pose::REST
            },
        );
    }
    let rests = lie(s, &coins);
    for (i, b) in coins.iter().enumerate() {
        pays(fx, s, &place, b, rests[i], i);
    }
    // a coin for nobody
    for shot in s.shots.iter().filter(|shot| !matches!(shot.on, On::Ball | On::Dome)) {
        let to = shot.at(1.0).0;
        let u = 1.0 + shot.age / (FLIES * s.beat);
        if u > 0.0 {
            let at = along(place.point(MOUTH), to, u.min(1.0));
            let face = if shot.age < 0.0 { cos(17.0 * shot.gone) } else { 1.0 - 0.6 * fade(shot.age, 0.6) };
            coin(fx, up(at, MID * f64::from(u8::from(shot.age < 0.0)) + 0.3), 9.0 * fade(shot.age, 0.6), COIN, face);
            thud(fx, to, 1.3, shot.age, s.seed + shot.i as u64);
        }
    }
    if let Some(b) = coins.last() {
        if b.popped {
            spins(fx, s, b);
        } else if coins.len() > 2 {
            heap(fx, s, &place, b);
        }
    }
    // and one more, a tiny one
    let last = s.since(3.5);
    if last >= 0.0 {
        let u = seg(last, 0.0, 0.3);
        let from = place.point(MOUTH);
        let to = place.point((1.2, -0.5));
        let at = along(from, to, u);
        let hops = 0.9 * bump(u) + 0.25 * bump(seg(last, 0.3, 0.42));
        coin(fx, up((at.0, at.1 - hops), MID + 0.4), 0.0, 0.34, cos(20.0 * last * (1.0 - u)));
    }
}

/// What is on its reels, one above the other: a mat is what is left of you.
#[derive(Clone, Copy, PartialEq)]
enum Fruit {
    You,
    Cherry,
    Bell,
    Lemon,
    Mat,
}

/// How far the reel `i` has run at the beat `b`, in pictures, and whether it is a blur: it comes to rest on 0, which is
/// you.
fn reel(b: f64, i: usize) -> (f64, bool) {
    // (all the pictures that go by, for each: what stands in its window before is a cherry, a bell, a lemon)
    const RUNS: [f64; 3] = [7.0, 10.0, 10.0];
    let stop = STOPS[i];
    let clack = |b: f64| 0.14 * sin(TAU * 2.2 * b.max(0.0)) * fade(b.max(0.0), 0.7);
    if b >= stop {
        return (clack(b - stop), false);
    }
    if i < 2 {
        return (-RUNS[i] * (1.0 - seg(b, PULLED, stop)), b > PULLED);
    }
    // the third: it slows down, a cherry, a bell, a lemon, and hangs between the lemon and you
    let slow = -1.5;
    if b < slow {
        return (-3.0 - RUNS[2] * (1.0 - seg(b, PULLED, slow)), b > PULLED);
    }
    let hangs = lerp(-3.0, -0.72, eo(seg(b, slow, -1.12)));
    let trembles = 0.07 * sin(TAU * 5.0 * b) * seg(b, -1.15, -1.0) + 0.20 * seg(b, -1.1, -0.62);
    (lerp(hangs + trembles, 0.0, ei(seg(b, -0.62, stop))), false)
}

/// The machine: its reels, its face over them, its lamps, its arm.
fn machine(fx: &mut Fx, s: &Strike, place: &Place, coins: &[Blow]) {
    let (high, apart, wide, half) = PANE;
    let roll = if s.dir() > 0.0 { place.angle() } else { place.angle() + PI };
    let small = dist((0.0, 0.0), place.y);
    let on_page = |p: P| place.point(p);
    let h = place.at.2;
    // the reels run behind its face
    let gone = coins.iter().filter(|b| b.popped).map(|b| b.age).fold(-1.0, f64::max);
    let mut back = Tool::new(*place);
    let won = s.b >= STOPS[2];
    let you = (s.blows.iter()).find(|b| !b.friendly).map_or(GOLD, |b| b.glass);
    let behind = if luma(you) > 105.0 { hex(0x9c1830) } else { hex(0xffd23c) };
    for (i, stop) in STOPS.iter().enumerate() {
        let x = apart * (i as f64 - 1.0) * s.dir();
        // (a window that shows you is lit in the colour you stand out from)
        let flash = fade(s.since(*stop), 0.35) * f64::from(s.b >= *stop);
        let col = if s.b < *stop {
            hex(0xfff8ea)
        } else {
            mix(behind, WHITE, if won { 0.0 } else { 0.8 * flash })
        };
        back.bar(x - wide - 0.1, high - half - 0.1, x + wide + 0.1, high + half + 0.1, col).flat();
    }
    fx.tool(back);
    for (i, stop) in STOPS.iter().enumerate() {
        let x = apart * (i as f64 - 1.0) * s.dir();
        let (mut at, blurred) = reel(s.b, i);
        // you are gone: what there was of you is a mat
        at += 1.0 * pop(seg(gone, 0.12 + 0.07 * i as f64, 0.34 + 0.07 * i as f64));
        let leaps = 0.24 * bump(s.on(*stop, stop + 0.4));
        for n in (at - 1.04).ceil() as i64..=(at + 1.04).floor() as i64 {
            let what = match n.rem_euclid(4) {
                0 => Fruit::You,
                1 if n == 1 && gone > 0.0 => Fruit::Mat,
                1 => Fruit::Cherry,
                2 => Fruit::Bell,
                _ => Fruit::Lemon,
            };
            let y = high + 1.28 * (n as f64 - at);
            let q = on_page((x, y));
            let k = small * (1.0 + if n == 0 { leaps } else { 0.0 });
            fruit(fx, s, up(q, h), roll, k, (what, blurred, you));
        }
    }
    // the face, its windows left open
    let (w, top) = (BANDIT.0, 5.55);
    let mut t = Tool::new(*place);
    t.bar(-w - 0.28, -0.05, w + 0.28, 0.42, OAK);
    t.bar(-w, 0.36, w, high - half - 0.14, FELT);
    t.bar(-w, high + half + 0.14, w, top + 0.2, FELT);
    for side in [-1.0, 1.0] {
        let x = side * 0.5 * (w + apart + wide + 0.14);
        let r = 0.5 * (w - apart - wide - 0.14);
        t.bar(x - r, high - half - 0.2, x + r, high + half + 0.2, FELT);
    }
    // its gilt frame round them
    let edge = apart + wide;
    for y in [high - half - 0.16, high + half] {
        t.bar(-edge - 0.16, y, edge + 0.16, y + 0.16, GOLD).flat();
    }
    for x in [-edge - 0.16, -0.5 * apart - 0.085, 0.5 * apart - 0.085, edge] {
        t.bar(x, high - half - 0.16, x + 0.17, high + half + 0.16, GOLD).flat();
    }
    // its crown
    let arch = |k: f64| -> Vec<P> {
        let n = 18;
        (0..=n)
            .map(|i| PI * f64::from(i) / f64::from(n))
            .map(|a| (k * w * cos(a), top + (BANDIT.1 - top) * k * sin(a)))
            .collect()
    };
    t.slab(&arch(1.0), GOLD).metal();
    t.slab(&arch(0.62), hex(0xfff0cc)).flat();
    // the mouth: brass lips round the dark
    t.oval(MOUTH, 1.12, 0.52, BRASS).metal();
    t.oval(MOUTH, 0.9, 0.33, PIT).flat();
    // the tray, which drops open for the heap
    let drops = coins.last().map_or(0.0, |b| pop(seg(b.age, -0.05, 0.08)));
    t.bar(-1.75, TRAY.1 - 0.4, 1.75, TRAY.1 + 0.42, PIT).flat();
    let lip = lerp(0.42, -0.3, drops);
    t.slab(
        &[
            (-1.75, TRAY.1 - 0.42),
            (1.75, TRAY.1 - 0.42),
            (1.75 + 0.16 * drops, TRAY.1 + lip),
            (-1.75 - 0.16 * drops, TRAY.1 + lip),
        ],
        CHERRY,
    );
    t.oval((0.0, TRAY.1 + 0.5 * (lip - 0.42) + 0.04), 0.42, 0.13, GOLD).flat();
    fx.tool(t);
    // whose it is: its own ball in the crown
    fx.ghost(s.side, up(on_page((0.0, top + 0.42)), h), 0.52 * small, 1.0);
    // the lamps race round the crown, and all go off at once
    let mut lamps = Tool::new(*place);
    for i in 0..9 {
        let a = PI * (f64::from(i) + 0.5) / 9.0;
        let p = (0.82 * w * cos(a), top + 0.82 * (BANDIT.1 - top) * sin(a) + 0.02);
        let on = if s.b < PULLED {
            false
        } else if s.b < STOPS[2] {
            (f64::from(i) + (s.b * 12.0).floor()).rem_euclid(3.0) < 1.0
        } else if s.b < 3.4 {
            (f64::from(i) + (s.b * 4.0).floor()).rem_euclid(2.0) < 1.0
        } else {
            false
        };
        lamps.dot(p, 0.2, if on { hex(0xff5a4a) } else { hex(0x9c4a20) });
        if on {
            lamps.hot();
        } else {
            lamps.flat();
        }
    }
    fx.tool(lamps);
    if won {
        let k = 0.6 * (1.0 - s.on(3.0, 3.6));
        fx.lit(up(on_page((0.0, 6.0)), 2.0), GOLD, k, 5.0);
    }
    lever_arm(fx, place, pulls(s.b));
}

/// How far the machine's arm is pulled at the beat `b`: its owner hangs on it; at the end it gives itself one more.
fn pulls(b: f64) -> f64 {
    if b < 3.0 {
        let back = seg(b, -2.72, -2.4);
        return ei(seg(b, -3.25, PULLED)) * (1.0 - eo(back)) + 0.10 * ring(b + 2.5, 3.0, 0.9) * f64::from(b > -2.5);
    }
    ei(seg(b, 3.2, 3.45)) * (1.0 - eio(seg(b, 3.55, 3.85)))
}

/// The knob of its arm on the machine's own page, pulled `u` of the way.
fn knob(u: f64) -> P {
    let a = lerp(1.74, 3.95, u);
    (HUB.0 + ARM * cos(a), HUB.1 + ARM * sin(a))
}

/// The arm: a brass elbow on its side, a rod, a red knob.
fn lever_arm(fx: &mut Fx, place: &Place, u: f64) {
    let q = knob(u);
    let mut t = Tool::new(*place);
    t.bar(-2.72, HUB.1 - 0.5, -2.2, HUB.1 + 0.5, BRASS).metal();
    t.taper(&[HUB, q], 0.22, 0.16, SILVER).metal();
    t.dot(HUB, 0.36, BRASS).metal();
    t.dot(q, 0.56, CHERRY).metal();
    t.oval((q.0 - 0.18, q.1 + 0.2), 0.16, 0.12, WHITE).flat();
    fx.tool(t);
}

/// The shooter plays: the thump throws it up onto the knob, its weight pulls that down; and it is glad of every coin.
fn gambler(fx: &mut Fx, s: &Strike, place: &Place, coins: &[Blow]) {
    let sits = |u: f64| {
        let q = place.point(knob(u));
        (q.0 - s.me.0, q.1 - 1.25 - s.me.1)
    };
    let jumps = s.on(THUMPS, -3.25);
    let home = s.on(-2.85, -2.5);
    let (mut off_, mut lift, mut roll) = ((0.0, 0.0), 0.0, 0.0);
    if jumps > 0.0 && home < 1.0 {
        if s.b < -3.25 {
            off_ = along((0.0, 0.0), sits(0.0), eo(jumps));
            lift = 1.2 * jumps;
        } else if home <= 0.0 {
            off_ = sits(pulls(s.b));
            lift = 1.2;
            roll = 40.0 * pulls(s.b) * s.dir();
        } else {
            off_ = along(sits(1.0), (0.0, 0.0), eio(home));
            off_.1 -= 0.9 * bump(home);
            lift = 1.2 * (1.0 - home);
            roll = 40.0 * (1.0 - home) * s.dir();
        }
    }
    // it cannot look, it has to look
    let waits = s.on(-1.5, -0.9) * f64::from(s.b < STOPS[2]);
    off_.0 += 0.07 * waits * sin(s.t * 46.0);
    let joy: f64 = (coins.iter()).map(|b| bump(seg(b.age, 0.0, 0.42 * s.beat))).sum::<f64>()
        + bump(s.on(STOPS[2], -0.1)) * f64::from(s.b < 0.0);
    fx.pose(
        s.who,
        Pose {
            off: (off_.0, off_.1 - 0.35 * joy),
            lift: lift + 1.6 * joy,
            roll: roll + 24.0 * joy * if (s.b * 1.0).floor() as i64 % 2 == 0 { 1.0 } else { -1.0 },
            squash: -0.16 * fade(s.since(-2.5), 0.25) * f64::from(s.b >= -2.5),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

/// One picture of a reel, its middle at `at`, `k` times its size; `blurred` as it goes by; `you` is the enemy's colour.
fn fruit(fx: &mut Fx, s: &Strike, at: P3, roll: f64, k: f64, (what, blurred, you): (Fruit, bool, Col)) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k * if blurred { 1.5 } else { 1.0 }));
    match what {
        Fruit::You => {
            t.dot((0.0, 0.0), 0.56, you).flat();
            fx.tool(t);
            fx.ghost(1 - s.side, at, 0.55 * k, 1.0);
            return;
        }
        Fruit::Cherry => {
            t.taper(&smooth(&[(-0.24, -0.1), (-0.12, 0.3), (0.12, 0.5)], 3), 0.05, 0.05, LEAF)
                .flat();
            t.taper(&smooth(&[(0.24, -0.16), (0.22, 0.2), (0.12, 0.5)], 3), 0.05, 0.05, LEAF)
                .flat();
            t.oval((0.32, 0.42), 0.2, 0.1, LEAF);
            t.dot((-0.24, -0.2), 0.25, CHERRY).dot((0.25, -0.26), 0.25, CHERRY);
        }
        Fruit::Bell => {
            t.dot((0.0, -0.42), 0.12, GOLD_LO);
            let half = [(0.0, 0.5), (0.2, 0.42), (0.28, 0.1), (0.32, -0.18), (0.48, -0.36)];
            let pts: Vec<P> = half.into_iter().chain(half.into_iter().rev().map(|p| (-p.0, p.1))).collect();
            t.slab(&pts, GOLD).metal();
        }
        Fruit::Lemon => {
            t.oval((0.0, 0.0), 0.44, 0.31, hex(0xffe23c));
            t.dot((0.44, 0.0), 0.11, hex(0xffe23c)).dot((-0.44, 0.0), 0.11, hex(0xffe23c));
            t.oval((-0.12, 0.12), 0.14, 0.06, WHITE).flat();
        }
        Fruit::Mat => {
            t.slab(&[(-0.42, -0.36), (0.36, -0.44), (0.44, 0.36), (-0.36, 0.44)], hex(0x8f8a80));
            t.slab(&[(-0.31, -0.26), (0.26, -0.33), (0.33, 0.26), (-0.26, 0.33)], hex(0xfff8ea))
                .flat();
        }
    }
    fx.tool(t);
}

/// A gold coin of the radius `r` at `at`, tilted by `face` round a line at the angle `way` (1 flat towards us, 0 on its
/// edge): a star on it, and nothing else.
fn coin(fx: &mut Fx, at: P3, way: f64, r: f64, face: f64) {
    let thin = face.abs().clamp(0.14, 1.0);
    let mut t = Tool::new(Place::facing(at, way).scaled(r, r * thin));
    t.oval((0.0, -0.16 * (1.0 - thin * thin) / thin.max(0.3)), 1.0, 1.0, GOLD_LO);
    t.oval((0.0, 0.0), 1.0, 1.0, GOLD_HI);
    t.oval((0.0, 0.0), 0.86, 0.86, GOLD_LO).flat();
    t.oval((0.0, 0.0), 0.78, 0.78, GOLD).metal();
    if thin > 0.3 && r > 0.5 {
        let star: Vec<P> = (0..10)
            .map(|i| {
                let a = PI / 2.0 + PI * f64::from(i) / 5.0;
                let q = if i % 2 == 0 { 0.56 } else { 0.25 };
                (q * cos(a), q * sin(a))
            })
            .collect();
        t.slab(&star, GOLD_HI).flat();
    }
    fx.tool(t);
}

/// Where each coin comes to lie: beside the ball it struck, on nobody.
fn lie(s: &Strike, coins: &[Blow]) -> Vec<P> {
    let all: Vec<P> = s.mates.iter().chain(&s.foes).map(|b| b.at).collect();
    let mut out: Vec<P> = Vec::new();
    for (i, b) in coins.iter().enumerate() {
        let n = i as u64;
        let mut best = (f64::INFINITY, b.at);
        for j in 0..14u64 {
            let a = b.way + PI + 0.45 * (j.div_ceil(2) as f64) * if j % 2 == 0 { 1.0 } else { -1.0 };
            let p = polar(b.at, a + 0.3 * rnd2(s.seed, 40 + n), 2.5 + 0.7 * rnd(s.seed, 60 + n + 7 * j));
            let near = |q: &P, room: f64| (room - dist(p, *q)).max(0.0);
            let mut costs = 0.1 * j as f64;
            costs += 9.0 * all.iter().map(|q| near(q, 2.2)).sum::<f64>();
            costs += 6.0 * out.iter().map(|q| near(q, 2.0)).sum::<f64>();
            if p.0 < 1.0 || p.0 > s.page.0 - 1.0 || p.1 < 1.0 || p.1 > s.page.1 - 1.0 {
                costs += 40.0;
            }
            if costs < best.0 {
                best = (costs, p);
            }
        }
        out.push(best.1);
    }
    out
}

/// One coin: out of the mouth, onto the ball, and off it to `rest`, where it wobbles and lies down.
fn pays(fx: &mut Fx, s: &Strike, place: &Place, b: &Blow, rest: P, i: usize) {
    let u = 1.0 + b.age / (FLIES * s.beat);
    if u <= 0.0 {
        return;
    }
    let from = place.point(MOUTH);
    let touch = polar(b.at, b.way + PI, if b.shielded { 1.8 } else { 1.0 } + 0.72 * COIN);
    if b.age < 0.0 {
        let at = along(from, touch, u);
        let way = angle(from, touch);
        fx.streaks(up(polar(at, way, -1.0), MID), way, 2.6, 0.8, GOLD_HI, 0.9);
        coin(fx, up(at, MID + 0.8), way + PI / 2.0, COIN * lerp(0.6, 1.0, u), cos(TAU * 1.25 * (1.0 - u)));
        return;
    }
    let v = seg(b.age, 0.0, 0.42);
    let at = along(touch, rest, eo(v));
    let wobble = fade(b.age - 0.3, 0.75);
    let (way, face) = if v < 1.0 {
        (b.way + PI / 2.0 + 3.0 * v, cos(TAU * 1.5 * v))
    } else {
        (b.way + 26.0 * (1.0 - wobble), 1.0 - 0.62 * wobble * (0.6 + 0.4 * cos(b.age * 30.0)))
    };
    let h = if v < 1.0 { MID + 0.8 + 2.4 * bump(v) } else { 0.25 };
    coin(fx, up(at, h), way, COIN, face);
    fx.dust(rest, 0.9, seg(b.age, 0.42, 0.8), s.seed + i as u64);
}

/// The small coins of the heap: where each lies, from the ball's middle.
fn small_change() -> Vec<P> {
    let mut all = Vec::new();
    for (row, n) in [7, 6, 5, 3].into_iter().enumerate() {
        for i in 0..n {
            let x = 0.62 * (i as f64 - 0.5 * (n - 1) as f64);
            all.push((x, 1.42 - 0.44 * row as f64 + 0.05 * x.abs()));
        }
    }
    all
}

/// The last one pays it all out: the tray drops open, and a heap of small coins buries the ball up to the top of its glass.
fn heap(fx: &mut Fx, s: &Strike, place: &Place, b: &Blow) {
    if b.age < 0.0 {
        return;
    }
    let from = place.point(TRAY);
    for (i, p) in small_change().into_iter().enumerate() {
        let n = i as u64;
        let out = b.age - 0.010 * i as f64;
        if out < 0.0 {
            continue;
        }
        let u = seg(out, 0.0, 0.17);
        let to = (b.at.0 + p.0 + 0.08 * rnd2(s.seed, n), b.at.1 + p.1 + 0.06 * rnd2(s.seed, 30 + n));
        let at = along(from, to, u);
        let hop = 0.12 * bump(seg(out, 0.17, 0.27));
        let face = if u < 1.0 { cos(14.0 * out + i as f64) } else { 0.86 };
        coin(
            fx,
            up((at.0, at.1 - 1.3 * bump(u) - hop), MID + 0.6 + 0.01 * i as f64),
            0.25 * rnd2(s.seed, 60 + n),
            0.44,
            face,
        );
    }
    fx.pose(
        b.ball,
        Pose {
            off: (0.04 * sin(s.t * 40.0) * fade(b.age, 0.6), 0.0),
            ..Pose::REST
        },
    );
}

/// There is nobody left to pay: the last coin spins on the bare mat until it falls over.
fn spins(fx: &mut Fx, s: &Strike, b: &Blow) {
    let t = b.age - 0.3;
    if t < 0.0 {
        return;
    }
    let u = seg(t, 0.0, 1.9 * s.beat);
    let mut k = cos(26.0 * t * (1.0 - 0.45 * u));
    let falls = ei(seg(u, 0.72, 1.0));
    if k.abs() < 0.14 {
        k = 0.14;
    }
    let at = up((b.at.0, b.at.1 - 0.8 * COIN * (1.0 - falls)), MID + 0.4);
    // (upright it turns about its own height, lying it shows its face)
    if falls < 0.5 {
        let mut t = Tool::new(Place::facing(at, 0.0).scaled(COIN * k, COIN * (1.0 - 0.5 * falls)));
        t.oval((0.0, 0.0), 1.0, 1.0, GOLD_HI);
        t.oval((0.0, 0.0), 0.86, 0.86, GOLD_LO).flat();
        t.oval((0.0, 0.0), 0.78, 0.78, GOLD).metal();
        fx.tool(t);
    } else {
        coin(fx, at, 0.0, COIN, 0.5 + 0.5 * falls);
    }
}

/// What stays: the coins lie about, flat on the paper.
fn loose_change(fx: &mut Fx, s: &Strike) {
    let k = s.on(3.7, 4.0);
    if k <= 0.02 {
        return;
    }
    let coins = paid(s);
    let rests = lie(s, &coins);
    let mut pen = fx.paper();
    for c in rests {
        pen.disc((c.0 + 0.05, c.1 + 0.08), COIN + 0.07, INK, 0.9 * k)
            .disc(c, COIN, hex(0xe0a93a), k)
            .disc(c, 0.84 * COIN, hex(0x9a5c18), k)
            .disc(c, 0.76 * COIN, hex(0xd9992c), k);
        let star: Vec<P> = (0..10)
            .map(|i| polar(c, -PI / 2.0 + PI * f64::from(i) / 5.0, COIN * if i % 2 == 0 { 0.54 } else { 0.24 }))
            .collect();
        pen.poly(&star, hex(0xf2cf74), k);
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
