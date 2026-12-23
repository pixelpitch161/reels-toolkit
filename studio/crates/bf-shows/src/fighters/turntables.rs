//! TURNTABLES's show ([`Show`]): its four attacks as Bar Fight's page draws them. It does not make the notes, it moves
//! them: everything turns, out and back.
//!
//! - Ordinary, The ring is the record (boomerang): it digs through its records, throws two sleeves over its shoulder,
//!   and the third record saws the enemy, rolls round it like a cog and flies home into its sleeve.
//! - LV2, SCRATCH (2 shots): the enemy is on the platter: a record slides in under it, a tone arm as long as the page
//!   swings over and sets its needle down, and it is jerked back and forth. Wicka, wacka.
//! - LV3, REWIND (trick): its own ball is a reel of a giant music cassette. A pencil in the other reel winds the loose
//!   tape in from all over the page, and what the last turn broke off flies home with it.
//! - LOW, BASS DROP (crash): the light goes down, the beat climbs, everything stops ... and a little fish plops down on
//!   the page, a bass. Then the record drops, as big as a room, the enemy stuck up through its hole.
//!
//! From Boxing: the ring that is a record under a tone arm, the scratch to and fro, the tape that runs backwards, the
//! giant record that drops and breaks in a zigzag. New: the digging, the sleeve, the cassette with its pencil, the fish.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, INK, LOW, MID, P3, Place, Pose, SCRAP, Shot, Show, Strike, Tool, WHITE, Wear, colour, hex,
    mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(the_record).hit(SAWN),
    lv2: Act::new(scratch).marks(scratched).hit(Hit { star: 0.0, ..SAWN }),
    lv3: Act::new(rewind).marks(stamped).hit(Hit { star: 0.0, ..SAWN }),
    low: Act::new(bass_drop).marks(grooves).hit(Hit {
        star: 0.0,
        light: 0.8,
        dust: 0.0,
        chips: 0.6,
        ..Hit::FULL.in_col(ACID)
    }),
    wears: None,
};

/// A cut: a small star, no dust, sparks enough of its own.
const SAWN: Hit = Hit {
    star: 0.7,
    light: 0.7,
    dust: 0.3,
    ..Hit::FULL.in_col(ACID)
};

const ACID: Col = hex(0xa6ee2a);
const VINYL: Col = hex(0x1a1920);
const GROOVE: Col = hex(0x3d3b4a);
const SHEEN: Col = hex(0x77748c);
const CHROME: Col = hex(0xdbe1ec);
const CHROME_LO: Col = hex(0x7b8599);
const TAPE: Col = hex(0x6a3f24);
const CARD: Col = hex(0xf7f0dc);

// ---- The things: a record, its sleeve

/// A record of the radius `r` at `at`: its face is seen `open` wide (1 from above, 0 edge-on) across the way `an`, `turn`
/// how far it has turned, `label` the colour of its middle.
#[allow(clippy::too_many_arguments)] // a record's own numbers
fn record(fx: &mut Fx, at: P3, an: f64, open: f64, r: f64, turned: f64, label: Col) {
    if r < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, an).scaled(r, r * open.abs().max(0.05)));
    vinyl(&mut t, turned, r, label);
    fx.tool(t);
}

/// A record's face on a page that is 1 out to its edge, `r` balls in truth: black, its grooves, two wedges of sheen that
/// stand still while its label turns.
fn vinyl(t: &mut Tool, turned: f64, r: f64, label: Col) {
    const O: P = (0.0, 0.0);
    let hoop = |k: f64| -> Vec<P> { (0..=30).map(|i| polar(O, f64::from(i) * TAU / 30.0, k)).collect() };
    let fan = |mid: f64, half: f64| {
        [
            polar(O, mid, 0.3),
            polar(O, mid - half, 0.93),
            polar(O, mid - 0.4 * half, 0.955),
            polar(O, mid + 0.4 * half, 0.955),
            polar(O, mid + half, 0.93),
        ]
    };
    t.oval(O, 1.0, 1.0, SHEEN)
        .flat()
        .oval((0.01, -0.02), 0.975, 0.975, VINYL)
        .flat();
    for (mid, half, col) in [
        (0.75, 0.3, GROOVE),
        (0.75 + PI, 0.3, GROOVE),
        (0.75, 0.13, SHEEN),
        (0.75 + PI, 0.13, SHEEN),
        (0.75, 0.035, CHROME),
        (0.75 + PI, 0.035, CHROME),
    ] {
        t.slab(&fan(mid, half), col).flat();
    }
    let line = (0.03 / r).max(0.007);
    let rings: &[f64] = if r > 2.2 {
        &[0.9, 0.8, 0.7, 0.6, 0.5]
    } else {
        &[0.84, 0.66, 0.5]
    };
    for &k in rings {
        t.taper(&hoop(k), line * r, line * r, mix(VINYL, GROOVE, 0.75)).flat();
    }
    // its label, a dark half and a bar on it: by them it is seen to turn
    let half: Vec<P> = (0..=10)
        .map(|i| polar(O, turned + f64::from(i) * PI / 10.0, 0.33))
        .collect();
    t.oval(O, 0.38, 0.38, INK)
        .flat()
        .oval(O, 0.345, 0.345, label)
        .flat()
        .slab(&half, mix(label, INK, 0.42))
        .flat()
        .slab(
            &[
                polar(O, turned - 1.9, 0.29),
                polar(O, turned - 1.25, 0.29),
                polar(O, turned - 1.4, 0.18),
                polar(O, turned - 1.75, 0.18),
            ],
            WHITE,
        )
        .flat()
        .oval(O, 0.055, 0.055, CARD)
        .flat();
}

/// The colours of the sleeves it digs through: card, picture.
const SLEEVES: [(Col, Col); 5] = [
    (hex(0xff4f9a), hex(0x2a1240)),
    (hex(0x2fb4e8), hex(0xfff3c8)),
    (hex(0xff8a2a), hex(0x5a1530)),
    (hex(0x8f5be8), hex(0xffd84a)),
    (hex(0xf4ead0), hex(0xe04a3a)),
];

/// A record's sleeve at `at` turned by `roll`, `k` its size and `flat` how much of its height is seen, in the colours
/// `col`, the picture `art` on it.
fn sleeve(fx: &mut Fx, at: P3, roll: f64, k: f64, flat: f64, col: (Col, Col), art: u64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k * flat));
    let (card, ink) = col;
    t.bar(-1.42, -1.42, 1.42, 1.42, card)
        .flat()
        .bar(-1.42, -1.42, 1.42, -1.24, mix(card, INK, 0.35))
        .flat()
        .bar(-1.42, 1.28, 1.42, 1.42, mix(card, WHITE, 0.5))
        .flat();
    match art % 5 {
        // a sun over stripes, a bolt, a heart, a star, a big eye: seen for half a beat, so big and simple
        0 => {
            t.oval((0.0, 0.25), 0.78, 0.78, ink).flat();
            for y in [-0.2, -0.5, -0.8] {
                t.bar(-1.05, y - 0.08, 1.05, y + 0.08, ink).flat();
            }
        }
        1 => {
            t.slab(
                &[
                    (0.25, 1.1),
                    (-0.65, -0.1),
                    (-0.05, -0.1),
                    (-0.3, -1.05),
                    (0.7, 0.25),
                    (0.1, 0.25),
                ],
                ink,
            )
            .flat();
        }
        2 => {
            let heart = smooth(
                &[
                    (0.0, -0.95),
                    (-0.75, -0.15),
                    (-0.85, 0.45),
                    (-0.45, 0.8),
                    (0.0, 0.4),
                    (0.45, 0.8),
                    (0.85, 0.45),
                    (0.75, -0.15),
                    (0.0, -0.95),
                ],
                3,
            );
            t.slab(&heart, ink).flat();
        }
        3 => {
            let star: Vec<P> = (0..10)
                .map(|i| {
                    let r = if i % 2 == 0 { 1.05 } else { 0.45 };
                    polar((0.0, 0.0), f64::from(i) * TAU / 10.0 + PI / 2.0, r)
                })
                .collect();
            t.slab(&star, ink).flat();
        }
        _ => {
            t.oval((0.0, 0.0), 1.05, 0.62, ink)
                .flat()
                .oval((0.0, 0.0), 0.5, 0.5, card)
                .flat()
                .oval((0.0, 0.0), 0.24, 0.24, INK)
                .flat();
        }
    }
    fx.tool(t);
}

/// The beat a shot leaves at.
fn leaves(s: &Strike, shot: &Shot) -> f64 {
    s.b - shot.gone / s.beat
}

// ---- The ring is the record: dug out, thrown, and home again

/// The thrown record's radius.
const DISC: f64 = 1.32;
/// Its own sleeve.
const HOME: (Col, Col) = (ACID, hex(0x14210a));

fn the_record(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let go = leaves(s, shot);
    let nest = polar(s.me, s.way, 1.75);
    let home = home(s);
    digs(fx, s, go, nest, home);
    if shot.gone < 0.0 {
        return;
    }
    let b = s.blows.first();
    if shot.flies() {
        let u = shot.u;
        let at = along(nest, shot.head, eo(seg(u, 0.0, 0.2)));
        let h = MID + 0.5 + 0.9 * bump(u);
        fx.streaks(up(off(at, shot.way, -1.1, 0.0), h), shot.way, 3.4, 1.0, WHITE, 0.95);
        fx.pool(at, 2.0, ACID, 0.5);
        record(
            fx,
            up(at, h),
            shot.way + 0.25 * sin(6.0 * shot.gone),
            0.72,
            DISC,
            19.0 * shot.gone,
            ACID,
        );
        return;
    }
    if shot.age >= 0.0 {
        saws(fx, s, shot, b, nest, home);
    }
}

/// The beat it is home again on: three, or soon after the last ball it cuts on its way back.
fn home(s: &Strike) -> f64 {
    let last = s.blows.iter().map(|b| b.slot).max().unwrap_or(0);
    if last == 0 { 2.0 } else { 0.5 * last as f64 + 0.95 }
}

/// The wind-up: it digs through its records on the eighths. This one? No. This? No. This one! And the sleeve waits there
/// for its record to come home.
fn digs(fx: &mut Fx, s: &Strike, go: f64, nest: P, home: f64) {
    let away = s.way + PI;
    for i in 0..2u64 {
        let since = s.since(go - 2.0 + 0.5 * i as f64);
        if since < 0.0 {
            continue;
        }
        let side = if i == 0 { -1.0 } else { 1.0 };
        let col = SLEEVES[((s.seed / 7 + 2 * i) % 5) as usize];
        let shown = pop(seg(since, 0.0, 0.12));
        let toss = seg(since, 0.42 * s.beat, 0.42 * s.beat + 0.75);
        if toss >= 1.0 {
            continue;
        }
        // held up before it, then over its shoulder, turning
        let from = along(s.me, nest, shown);
        let to = off(s.me, away, 4.6, side * 3.4);
        let p = along(from, to, eo(toss));
        let h = MID + 0.5 + 3.2 * bump(toss) - 1.6 * toss;
        sleeve(
            fx,
            up(p, h),
            0.12 * side + side * 7.0 * toss,
            (0.4 + 0.6 * shown) * (1.0 - ei(seg(toss, 0.7, 1.0))),
            (1.0 - 0.75 * bump(2.0 * toss).abs()).max(0.2),
            col,
            (s.seed / 3 + i) % 4,
        );
        let shake = ring(since, 5.0, 0.3);
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), s.way + PI / 2.0, 0.14 * shake),
                roll: 14.0 * side * shake,
                ..Pose::REST
            },
        );
    }
    // the one
    let since = s.since(go - 1.0);
    let gone = seg(s.b, home + 0.3, home + 1.2);
    if since < 0.0 || gone >= 1.0 {
        return;
    }
    let shown = pop(seg(since, 0.0, 0.14));
    let caught = s.since(home);
    let lean =
        0.35 * eio(seg(s.b, go - 0.45, go - 0.08)) - 0.55 * fade(s.since(go), 0.2) + 0.25 * ring(caught, 4.0, 0.5);
    let p = along(polar(along(s.me, nest, shown), s.way, -0.5 * lean), s.me, ei(gone));
    let roll = s.way + PI / 2.0 + 0.16 * lean;
    let k = 1.06 * (0.3 + 0.7 * shown) * (1.0 - 0.8 * ei(gone));
    // its record peeps out of it, more on every eighth; a flash of light runs over it as it is found
    let out = 0.35 * eo(seg(s.b, go - 0.8, go - 0.5)) + 0.6 * eo(seg(s.b, go - 0.45, go - 0.1));
    let slot = polar(p, s.way, 0.95 * out + 0.25);
    if s.b < go {
        record(
            fx,
            up(slot, MID + 0.1),
            s.way,
            1.0,
            DISC * k,
            30.0 * eo(seg(s.b, go - 0.5, go)),
            ACID,
        );
    } else if caught >= 0.0 {
        let in_ = eo(seg(caught, 0.0, 0.12));
        record(
            fx,
            up(polar(p, s.way, 1.2 * (1.0 - in_) + 0.1), MID + 0.1),
            s.way,
            1.0,
            DISC * k,
            2.0,
            ACID,
        );
    }
    sleeve(fx, up(p, MID + 0.3), roll, k, 1.0, HOME, 4);
    for i in 0..5u64 {
        let a = s.way + 0.9 * (i as f64 - 2.0) / 2.0;
        let u = seg(since, 0.02, 0.3);
        if u > 0.0 && u < 1.0 {
            let (q0, q1) = (polar(p, a, 2.1 + 0.8 * eo(u)), polar(p, a, 2.5 + 1.3 * eo(u)));
            fx.trail(MID + 1.0, &[q0, q1], 0.24, ACID, 1.0 - u);
        }
    }
    let nudge = fade(caught, 0.2) + 0.7 * fade(s.since(go), 0.2);
    fx.pose(
        s.who,
        Pose {
            off: polar(
                (0.0, 0.0),
                s.way,
                -0.28 * fade(caught, 0.2) + 0.3 * fade(s.since(go), 0.25),
            ),
            squash: -0.14 * nudge,
            way: s.way,
            lift: 0.5 * bump(seg(since, 0.0, 0.25)),
            ..Pose::REST
        },
    );
}

/// The record at the glass: its edge saws, sparks fly off sideways, the ball is turned by it like a cog; it rolls half round
/// it and flies home on a bow.
fn saws(fx: &mut Fx, s: &Strike, shot: &Shot, b: Option<&Blow>, nest: P, home: f64) {
    let (touch, way) = shot.at(1.0);
    let c = b.map_or(polar(touch, way, 1.0), |b| b.at);
    let (age, now) = (shot.age, b.map_or(shot.age, |b| b.now));
    let hue = b.map_or(ACID, |b| colour(s, b, Some(ACID)));
    let side = if s.seed.is_multiple_of(2) { 1.0 } else { -1.0 };
    let from = way + PI;
    let far = 1.0 + 0.92 * DISC;
    let goes = 0.45 * s.beat;
    let round = seg(age, 0.0, goes);
    let an = from + side * (0.2 + 2.3) * eio(round) - side * 0.2;
    if round < 1.0 {
        let p = polar(c, an, far);
        // the bite: it trembles in the glass while it is held there
        let bite = 0.05 * sin(now * 170.0) * fade(now, 0.2);
        record(
            fx,
            up((p.0 + bite, p.1), MID + 0.4),
            an,
            0.94,
            DISC,
            -side * (26.0 * now + 6.0),
            ACID,
        );
        fx.arc3(
            up(c, MID + 0.2),
            far + DISC + 0.25,
            an - side * 1.0,
            an - side * 0.2,
            0.2,
            hue,
            0.8 * (1.0 - round),
        );
    } else if s.b < home {
        flies_home(fx, s, polar(c, an, far), nest, side, home);
    }
    // the sparks: a tail off the point of touch, along the edge that bites
    let at = polar(c, an, 1.0);
    let off_way = an + side * PI / 2.0;
    if round < 1.0 {
        for i in 0..11u64 {
            let own = (now * 9.0 + rnd(s.seed, i)).fract();
            let a = off_way + 0.45 * rnd2(s.seed + (now * 9.0) as u64, 20 + i) - side * 0.15;
            let (r0, r1) = (0.2 + 2.9 * own, 0.7 + 3.6 * own);
            let w = 0.075 * (1.0 - 0.6 * own);
            let col = if i % 3 == 0 { WHITE } else { hue };
            fx.band(
                MID + 0.5,
                vec![(polar(at, a, r0), 0.3 * w), (polar(at, a, r1), w)],
                col,
                0.4,
                true,
                1.0,
            );
        }
        fx.lit(up(at, 2.4), hue, 1.2 * (1.0 - round), 3.0);
    }
    fx.embers(
        up(at, MID + 0.4),
        Some(off_way),
        age - 0.02,
        0.8,
        12,
        9.0,
        hue,
        s.seed + 5,
    );
    if let Some(b) = b.filter(|b| !b.popped && !b.shielded) {
        fx.pose(
            b.ball,
            Pose {
                roll: -side * 540.0 * eo(seg(age, 0.0, 1.5 * s.beat)),
                ..Pose::REST
            },
        );
    }
}

/// Its way home: from `from` past every other ball it cuts, on the beat it cuts it, and in a bow into its sleeve at `nest`.
fn flies_home(fx: &mut Fx, s: &Strike, from: P, nest: P, side: f64, home: f64) {
    let mut stops = vec![(0.45, from)];
    for b in s.blows.iter().filter(|b| b.slot > 0) {
        let (_, last) = stops[stops.len() - 1];
        let p = off(b.at, angle(last, b.at), 0.0, side * (0.85 + 0.9 * DISC));
        stops.push((0.5 * b.slot as f64, p));
        fx.embers(
            up(along(b.at, p, 0.45), MID + 0.6),
            Some(angle(last, b.at)),
            b.age,
            0.8,
            14,
            10.0,
            ACID,
            s.seed + b.i as u64,
        );
        if !b.popped && !b.shielded {
            fx.pose(
                b.ball,
                Pose {
                    roll: side * 400.0 * eo(seg(b.age, 0.0, 1.3 * s.beat)),
                    ..Pose::REST
                },
            );
        }
    }
    let (t, last) = stops[stops.len() - 1];
    let l = dist(last, nest);
    let bow = off(along(last, nest, 0.5), angle(last, nest), 0.0, side * (0.3 * l + 0.8));
    stops.push((0.5 * (t + home), bow));
    stops.push((home, nest));
    const STEPS: usize = 12;
    let path = smooth(&stops.iter().map(|q| q.1).collect::<Vec<P>>(), STEPS as u32);
    let leg = stops.windows(2).position(|q| s.b < q[1].0).unwrap_or(stops.len() - 2);
    let u = seg(s.b, stops[leg].0, stops[leg + 1].0);
    let u = if leg == 0 { 0.4 * u + 0.6 * u * u } else { u };
    let at = (leg as f64 + u) * STEPS as f64;
    let i = (at as usize).min(path.len().saturating_sub(2));
    let p = along(path[i], path[i + 1], at - i as f64);
    let dir = angle(path[i], path[i + 1]);
    let all = seg(s.b, 0.45, home);
    let h = MID + 0.5 + 0.8 * bump(all);
    fx.streaks(
        up(off(p, dir, -1.1, 0.0), h),
        dir,
        2.6 * bump(all).min(0.5) * 2.0,
        0.9,
        WHITE,
        0.9,
    );
    record(fx, up(p, h), dir, 0.74, DISC, 20.0 * s.age, ACID);
}

// ---- SCRATCH: the enemy on the platter, under a tone arm as long as the page

/// The record under the enemy.
const PLATTER: f64 = 3.05;

/// How far the record under the enemy is turned: slowly round, jerked back on the one, forth on two.
fn scratching(s: &Strike) -> f64 {
    let slow = 1.6 * s.on(-2.0, 0.0);
    let jerk = |t: f64| eo(seg(s.age - t, 0.0, 0.17)) + 0.12 * ring(s.age - t - 0.1, 6.0, 0.3);
    slow - 1.9 * jerk(0.0) + 2.6 * jerk(s.beat) + 1.4 * eio(s.on(1.6, 2.75))
}

fn scratch(fx: &mut Fx, s: &Strike) {
    let c = s.blows.first().map_or(s.to, |b| b.at);
    let hue = s.blows.first().map_or(ACID, |b| colour(s, b, Some(ACID)));
    for q in s.blows.iter().filter(|q| q.landed()) {
        // (the shared star of a special has a frame of ink behind it: a flash)
        fx.star(up(q.rim, MID + 1.0), 1.3, hue, q.now, s.seed + q.i as u64);
    }
    let turned = scratching(s);
    // it slides in over the page from the shooter, and the enemy hops on; at the end it is whipped out from under it like
    // a cloth from a laid table
    let (come, whip) = (s.on(-3.6, -2.0), s.on(2.75, 3.6));
    let way = angle(s.me, c);
    let at = off(along(s.me, c, eio(come)), way, -16.0 * ei(whip), 0.0);
    let on = lerp(0.3, 1.0, eo(come)) * f64::from(come > 0.0 && whip < 1.0);
    let hop = bump(s.on(-2.35, -1.9));
    if on > 0.05 {
        let spun = turned - 9.0 * (1.0 - eo(come)) + 8.0 * ei(whip);
        record(fx, up(at, LOW), 0.0, 1.0, PLATTER * on, spun, hue);
        // (the strobe dots on the platter's edge)
        let mut t = Tool::new(Place::facing(up(at, LOW + 0.1), 0.0).scaled(on, on));
        for i in 0..24 {
            t.dot(
                polar((0.0, 0.0), -spun + f64::from(i) * TAU / 24.0, 0.955 * PLATTER),
                0.075,
                CHROME,
            )
            .flat();
        }
        fx.tool(t);
        if come < 1.0 {
            fx.streaks(
                up(off(at, way, -PLATTER * on, 0.0), LOW),
                way,
                3.0 * bump(come),
                2.0,
                WHITE,
                0.9,
            );
        }
        if whip > 0.0 {
            fx.streaks(
                up(off(at, way, PLATTER, 0.0), LOW),
                way + PI,
                4.5 * bump(whip),
                2.6,
                WHITE,
                0.9,
            );
        }
    }
    for (i, t) in [0.0, s.beat].into_iter().enumerate() {
        let (age, dir) = (s.age - t, if i == 0 { 1.0 } else { -1.0 });
        // the record torn round under the needle: crescents running the way it is jerked
        let u = seg(age, 0.0, 0.34);
        if age >= 0.0 && u < 1.0 {
            for j in 0..3 {
                let a = 0.7 + f64::from(j) * TAU / 3.0 + dir * 1.9 * eo(u);
                let r = PLATTER + 0.35 + 0.5 * f64::from(j % 2) + 0.3 * eo(u);
                fx.blade(
                    up(c, MID + 0.2),
                    r,
                    a - dir * 1.35 * (1.0 - 0.5 * u),
                    a,
                    0.62 * (1.0 - u),
                    hue,
                    1.0,
                );
            }
            fx.ripple(c, PLATTER + 5.0 * u, 1.0, 1.6, 0.24 * (1.0 - u));
        }
    }
    if let Some(b) = s.blows.first() {
        let popped = s.blows.iter().any(|b| b.popped && b.landed());
        if !popped {
            // it turns with the record, and spins on where it stands when the record is gone
            let spin = turned - 1.6 * s.on(-2.0, 0.0) + 9.0 * eo(s.on(3.0, 4.4));
            fx.pose(
                b.ball,
                Pose {
                    roll: -spin.to_degrees(),
                    lift: 0.9 * hop + 0.35 * bump(s.on(3.0, 3.4)),
                    ..Pose::REST
                },
            );
        }
    }
    arm(fx, s, c, hue);
}

/// The tone arm: it rises beside the shooter, swings over the whole page, its needle drops on the one, bends and jumps with
/// the record, lifts and lies down again.
fn arm(fx: &mut Fx, s: &Strike, c: P, hue: Col) {
    let on = pop(s.on(-4.0, -3.5)) * (1.0 - ei(s.on(3.5, 4.1)));
    if on < 0.05 {
        return;
    }
    let way = angle(s.me, c);
    // it stands beside the shooter, on the side the page has more room, and comes in from outside
    let below = off(s.me, way, 0.0, 1.0).1 > s.me.1;
    let across = if below == (s.me.1 < c.1) { 1.0 } else { -1.0 };
    let base = off(s.me, way, -0.3, across * 2.1);
    // where its needle stands: on the record, on the shooter's side of the enemy, clear of the ball
    let reach = angle(c, base);
    let sits = polar(c, reach + across * 0.45, 1.95);
    let over = eio(s.on(-3.3, -1.3)) * (1.0 - eio(s.on(2.2, 3.4)));
    let aim = angle(base, sits);
    let rests = aim + across * 1.25;
    let an = turn(rests, aim, over) - 0.06 * across * ring(s.since(-1.3), 2.5, 0.5);
    let long = dist(base, sits);
    // the needle: held over it, down on the one, up again after the second
    let down = ei(seg(s.age, -0.12, 0.0)) * (1.0 - eo(s.on(1.7, 2.1)));
    let jump = 0.42 * (fade(s.age, 0.2) - fade(s.age - s.beat, 0.24));
    let head = off(polar(base, an, long), an, 0.0, jump);
    let h = MID + 0.5 + 2.2 * (1.0 - down);
    // its shadow runs closer as it comes down; the tube has a bend before its head
    let elbow = off(polar(base, an, 0.72 * long), an, 0.0, -across * 0.55 + 0.5 * jump);
    let tube = curve(base, elbow, polar(head, angle(elbow, head), -0.75), 14);
    let tube: Vec<(P, f64)> = tube.into_iter().map(|p| (along(base, p, on), 0.19)).collect();
    fx.pipe(h, &tube, CHROME, 0.3);
    // the head shell with its finger hook and needle
    let dir = angle(elbow, head);
    let mut t = Tool::new(Place::along(up(along(base, head, on), h + 0.05), dir));
    t.rod((0.1, 0.32), (0.75, 0.75), 0.08, CHROME)
        .metal()
        .slab(
            &[
                (-0.85, -0.26),
                (-0.6, -0.42),
                (0.55, -0.42),
                (0.7, -0.25),
                (0.7, 0.25),
                (0.55, 0.42),
                (-0.6, 0.42),
                (-0.85, 0.26),
            ],
            VINYL,
        )
        .bar(-0.42, -0.26, 0.42, 0.26, hue)
        .flat()
        .bar(0.5, -0.12, 0.66, 0.12, CHROME)
        .flat();
    fx.tool(t);
    // its bearing and counterweight
    let mut t = Tool::new(Place::along(up(base, h.min(MID + 1.0)), an));
    t.rod((-1.5, 0.0), (0.0, 0.0), 0.17, CHROME)
        .metal()
        .bar(-1.75, -0.52, -0.95, 0.52, VINYL)
        .bar(-1.35, -0.52, -1.22, 0.52, SHEEN)
        .flat();
    fx.tool(t);
    let mut t = Tool::new(Place::facing(up(base, MID + 1.1), 0.0).scaled(on, on));
    t.dot((0.0, 0.0), 0.72, CHROME_LO)
        .metal()
        .dot((0.0, 0.0), 0.5, CHROME)
        .metal()
        .dot((0.0, 0.0), 0.16, INK)
        .flat();
    fx.tool(t);
    if down > 0.5 {
        for t0 in [0.0, s.beat] {
            let age = s.age - t0;
            fx.embers(up(head, MID + 0.6), None, age, 0.6, 12, 8.0, hue, s.seed + 9);
            fx.star(up(head, MID + 0.6), 1.2, hue, age, s.seed + 11);
        }
    }
    let lift = bump(s.on(-4.0, -3.5)) + 0.8 * fade(s.since(3.45), 0.2);
    fx.pose(
        s.who,
        Pose {
            squash: -0.12 * lift,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

/// What the scratch leaves: two fans of arcs torn in the paper round where the enemy stood, one to the left, one to the
/// right.
fn scratched(fx: &mut Fx, s: &Strike) {
    let c = s.blows.first().map_or(s.to, |b| b.at);
    if !fx.seen(c, 5.0) {
        return;
    }
    for (i, t0) in [0.0, s.beat].into_iter().enumerate() {
        let u = eo(seg(s.age - t0, 0.0, 0.2));
        if u <= 0.0 {
            continue;
        }
        let dir = if i == 0 { 1.0 } else { -1.0 };
        let mut pen = fx.paper();
        for j in 0..6u64 {
            let r = 1.35 + 0.34 * j as f64;
            let a0 = if i == 0 { -0.6 } else { PI + 0.6 } + 0.12 * rnd2(s.seed, j + 10 * i as u64);
            let long = 1.0 + 0.4 * rnd(s.seed, 30 + j);
            let arc = |by: f64| -> Vec<P> {
                (0..=10)
                    .map(|k| polar(c, a0 + dir * long * u * f64::from(k) / 10.0, r + by))
                    .collect()
            };
            pen.stroke(&arc(0.05), 0.11, 0.02, WHITE, 0.6)
                .stroke(&arc(0.0), 0.1, 0.02, hex(0x3a3126), 0.75);
        }
    }
}

// ---- REWIND: a cassette, a pencil, and the loose tape comes home

/// How the cassette lies: half its width and height, how far from its middle its reels are.
const CASE: P = (2.75, 1.75);
const REELS: f64 = 1.32;

fn rewind(fx: &mut Fx, s: &Strike) {
    // its ball is the left reel, so the case lies to its right on the left side of the page, to its left on the other
    let side = s.dir();
    let mid = (s.me.0 + side * REELS, s.me.1 + 0.18);
    let other = (s.me.0 + side * 2.0 * REELS, s.me.1);
    let land = s.since(-4.0) - 0.12;
    let on = 1.0 - ei(s.on(3.2, 4.1));
    if on < 0.05 {
        return;
    }
    // how much is wound in: faster and faster, all of it on the one
    let wound = 0.12 * s.on(-3.0, -2.0) + 0.28 * s.on(-2.0, -1.0) + 0.6 * ei(s.on(-1.2, 0.0));
    let turns = 26.0 * wound + 0.6 * s.on(0.0, 1.0);
    tracking(fx, s, mid);
    loose(fx, s, mid, wound, on);
    let fall = 1.0 - ei(seg(land, -0.12, 0.0));
    cassette(
        fx,
        up(mid, LOW - 0.3 + 5.0 * fall),
        side,
        on * (1.0 + 0.02 * ring(land, 8.0, 0.3)),
        turns,
        wound,
    );
    fx.dust(mid, 2.9, seg(land, 0.0, 0.5), s.seed + 2);
    pencil(fx, s, other, turns);
    // the ball is a reel: it turns as the tape comes in
    fx.pose(
        s.who,
        Pose {
            roll: -side * (turns * 57.3).rem_euclid(360.0) * f64::from(s.b < 0.0),
            squash: -0.1 * fade(land, 0.2),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    for (i, g) in s.given.iter().filter(|g| g.what == Wear::Healed).enumerate() {
        healed(fx, s, g.at, g.ball, g.age, i as u64);
    }
    for b in &s.blows {
        lashed(fx, s, b, mid);
    }
    // on the one it is wound in to the end: click, and the loose end flaps
    if s.age >= 0.0 {
        fx.shock(mid, 4.2, seg(s.age, 0.0, 0.4), ACID);
        fx.flash(up(mid, 2.6), ACID, 1.3, 4.0, s.now);
        let u = s.on(0.0, 2.4);
        let flap = (s.age * 7.0 * (1.0 - 0.45 * u)).fract();
        let end = polar(
            (mid.0, mid.1 + CASE.1),
            PI / 2.0 + 1.25 * cos(TAU * flap) * (1.0 - 0.6 * u),
            1.35,
        );
        let root = (mid.0 - 0.3 * side, mid.1 + CASE.1 - 0.1);
        let tail = curve(root, (root.0, root.1 + 0.8), end, 8);
        ribbon(fx, &tail, on);
    }
}

/// A strip of tape along `pts`.
fn ribbon(fx: &mut Fx, pts: &[P], on: f64) {
    let line: Vec<(P, f64)> = pts.iter().map(|&p| (p, 0.13 * on)).collect();
    fx.band(LOW + 0.5, line, TAPE, 0.0, true, 1.0);
    // (a thread of sheen along it)
    let shine: Vec<(P, f64)> = pts.iter().map(|&p| ((p.0, p.1 - 0.04), 0.03 * on)).collect();
    fx.band(LOW + 0.5, shine, hex(0xc99a72), 0.0, false, 1.0);
}

/// The loose tape: curls of it lie all over the page round its balls, and are drawn in as `wound` goes from 0 to 1.
fn loose(fx: &mut Fx, s: &Strike, mid: P, wound: f64, on: f64) {
    if s.age >= 0.0 {
        return;
    }
    let out = eo(s.on(-4.0, -3.2)) * on;
    let side = s.dir();
    let mouth = (mid.0 + 0.2 * side, mid.1 + CASE.1 - 0.1);
    // each strand curls out from the case along a line of its own, and what is wound in is gone from its far end
    let lines: [([P; 3], f64); 3] = [
        ([(0.6, 1.5), (4.2, 2.2), (9.5, 0.6)], 7.0),
        ([(-0.3, 1.6), (-1.6, 3.4), (3.2, 5.6)], 6.0),
        ([(1.6, 1.0), (5.6, 0.4), (6.2, -4.6)], 6.5),
    ];
    for (i, (way, curls)) in lines.into_iter().enumerate() {
        let left = (1.0 - wound * (1.0 + 0.18 * i as f64)).clamp(0.0, 1.0) * out;
        if left < 0.02 {
            continue;
        }
        let page = |p: P| (mouth.0 + side * p.0, mouth.1 + p.1);
        let guide = curve(mouth, page(way[0]), page(way[1]), 14);
        let on_ = curve(
            page(way[1]),
            page((2.0 * way[1].0 - way[0].0, 2.0 * way[1].1 - way[0].1)),
            page(way[2]),
            14,
        );
        let guide: Vec<P> = guide.into_iter().chain(on_.into_iter().skip(1)).collect();
        // it is pulled straight as it goes in, and jerks on the eighths
        let tug = fade(s.since((s.b * 2.0).floor() / 2.0), 0.16);
        let n = (150.0 * left) as usize + 2;
        let pts: Vec<P> = (0..n)
            .map(|j| {
                let u = j as f64 / 151.0;
                let (p, _) = along_path(&guide, u);
                let wild = 0.5 + 0.35 * sin(5.0 * u + 2.0 * i as f64 + s.seed as f64);
                let r = 0.95 * wild * seg(u, 0.0, 0.12) * (1.0 - 0.3 * tug) * (1.0 - 0.45 * wound);
                let a = curls * TAU * u + 1.7 * i as f64;
                (p.0 + r * cos(a), p.1 + 0.85 * r * sin(a))
            })
            .collect();
        ribbon(fx, &pts, 1.0);
    }
}

/// The page is a video that runs back: a band of it is torn sideways, full of snow, and runs up over it, a second one
/// and faster to the one.
fn tracking(fx: &mut Fx, s: &Strike, mid: P) {
    let k = if s.b < 0.0 { s.on(-2.9, -0.6) } else { fade(s.now, 0.14) };
    if k < 0.05 {
        return;
    }
    let (l, r) = (mid.0 - 30.0, mid.0 + 30.0);
    let shot = (s.t * 24.0) as u64;
    for i in 0..2u64 {
        let run = (s.since(-3.0) * (0.55 + 0.35 * k) + 0.5 * i as f64).fract();
        let y = mid.1 + 12.0 - 24.0 * run;
        let high = [0.95, 0.45][i as usize] * (0.4 + 0.6 * k);
        let by = [1.5, -0.9][i as usize] * k * (0.65 + 0.35 * rnd(s.seed + shot, i));
        fx.slide(
            &[(l, y - high), (r, y - high), (r, y + high), (l, y + high)],
            0.0,
            (by, 0.0),
        );
        // the snow in it: dashes that are somewhere else in every frame
        for j in 0..30u64 {
            let own = s.seed + 100 * i + j + 641 * shot;
            let (x, up_) = (mid.0 + 14.0 * rnd2(own, 1), rnd2(own, 3));
            let edge = up_ * up_ * up_;
            let long = 0.25 + 1.5 * rnd(own, 2);
            let col = [WHITE, SHEEN, WHITE, ACID, VINYL][(j % 5) as usize];
            let q = y + high * (0.25 * up_ + 0.8 * edge);
            fx.band(
                0.1,
                vec![((x, q), 0.05), ((x + long, q), 0.05)],
                col,
                0.0,
                false,
                0.9 * k,
            );
        }
    }
}

/// The cassette at `at`: its case, the window with both reels, its label with two triangles that point back, `turns` how
/// far its reels have turned, `wound` how much tape is on the one its ball sits in. `side` is where its other reel lies.
fn cassette(fx: &mut Fx, at: P3, side: f64, k: f64, turns: f64, wound: f64) {
    let (w, h) = CASE;
    let mut t = Tool::new(Place::facing(at, 0.0).scaled(k * side, k));
    let cut = 0.28;
    t.slab(
        &[
            (-w + cut, -h),
            (w - cut, -h),
            (w, -h + cut),
            (w, h - cut),
            (w - cut, h),
            (-w + cut, h),
            (-w, h - cut),
            (-w, -h + cut),
        ],
        hex(0x34313f),
    )
    .bar(-w + 0.28, -0.98, w - 0.28, h - 0.3, ACID)
    .flat()
    .bar(-w + 0.28, h - 0.75, w - 0.28, h - 0.3, CARD)
    .flat();
    // the two triangles on its label: back
    for x in [-0.55, 0.1] {
        t.slab(&[(x - 0.32, h - 0.525), (x + 0.2, h - 0.36), (x + 0.2, h - 0.69)], INK)
            .flat();
    }
    // the window, the tape on both reels
    t.bar(-2.35, -0.82, 2.35, 0.82, hex(0x1b1822)).flat();
    let (full, empty) = (1.06 + 0.22 * wound, 0.95 - 0.35 * wound);
    t.oval((-REELS, 0.0), full + 0.1, full + 0.1, TAPE)
        .flat()
        .oval((REELS, 0.0), empty, empty, TAPE)
        .flat()
        .oval((REELS, 0.0), 0.5, 0.5, CARD);
    for i in 0..6 {
        let a = f64::from(i) * TAU / 6.0 - turns;
        t.rod(polar((REELS, 0.0), a, 0.42), polar((REELS, 0.0), a, 0.24), 0.07, INK)
            .flat();
    }
    // its foot with the holes, four screws
    t.slab(
        &[(-1.5, -h), (1.5, -h), (1.25, -h + 0.55), (-1.25, -h + 0.55)],
        hex(0x4a4658),
    );
    for x in [-0.85, 0.85] {
        t.dot((x, -h + 0.26), 0.12, INK).flat();
    }
    for (x, y) in [
        (-w + 0.2, h - 0.18),
        (w - 0.2, h - 0.18),
        (-w + 0.2, -h + 0.18),
        (w - 0.2, -h + 0.18),
    ] {
        t.dot((x, y), 0.09, CHROME_LO).flat();
    }
    fx.tool(t);
}

/// The pencil: it drops into the free reel, and winds; at the end it is flicked away.
fn pencil(fx: &mut Fx, s: &Strike, reel: P, turns: f64) {
    let come = seg(s.b, -3.5, -3.0);
    let fly = seg(s.age, 0.35 * s.beat, 0.35 * s.beat + 0.8);
    if come <= 0.0 || fly >= 1.0 {
        return;
    }
    // it stands in the reel and is twirled: from above it leans out and its end runs round
    let lean = 0.85 + 0.12 * sin(turns);
    let a = -turns * s.dir() + 0.6;
    let tip = polar(reel, a, 0.12);
    let high = 6.0 * (1.0 - ei(come));
    let (p, q, h) = if fly > 0.0 {
        let c = off(reel, -PI / 2.0 + 0.5 * s.dir(), 6.0 * eo(fly), 0.0);
        let spin = a + 16.0 * fly;
        (polar(c, spin, -1.6), polar(c, spin, 1.6), MID + 2.0 + 3.5 * bump(fly))
    } else {
        (tip, polar(reel, a, 3.1 * lean), MID + 1.0 + high)
    };
    let l = dist(p, q);
    let mut t = Tool::new(Place::along(up(p, h), angle(p, q)));
    let r = 0.24;
    t.slab(&[(0.0, 0.0), (0.6, -r), (0.6, r)], hex(0xf2d2a0))
        .slab(&[(0.0, 0.0), (0.22, -0.09), (0.22, 0.09)], INK)
        .flat()
        .bar(0.6, -r, l - 0.55, r, hex(0xffc21e))
        .flat()
        .bar(0.6, -r, l - 0.55, -0.4 * r, hex(0xd98a10))
        .flat()
        .bar(0.6, 0.45 * r, l - 0.55, r, hex(0xffe27a))
        .flat()
        .bar(l - 0.6, -r - 0.02, l - 0.32, r + 0.02, CHROME)
        .metal()
        .bar(l - 0.32, -r, l, r, hex(0xff8fa8));
    fx.tool(t);
    // round it goes: a mark behind its end
    if s.b > -3.0 && s.age < 0.0 {
        let speed = seg(s.b, -3.0, -0.4);
        let dir = s.dir();
        fx.arc3(
            up(reel, MID + 0.9),
            3.2,
            a + dir * 0.25,
            a + dir * (0.5 + 1.1 * speed),
            0.3,
            WHITE,
            0.4 + 0.5 * speed,
        );
    }
}

/// A ball whose last wound is wound back: its splinters lie round it, get up and fly home into it, and it is whole.
fn healed(fx: &mut Fx, s: &Strike, at: P, ball: usize, age: f64, i: u64) {
    let seed = s.seed + 31 * i;
    if age < 0.0 {
        // the throw of its glass, played backwards
        let u = seg(age, -2.6 * s.beat, -0.02);
        let life = 1.6;
        let back = (life * 0.62) * (1.0 - ei(u)).max(0.0) + 0.012;
        let grown = eo(s.on(-4.0, -3.5));
        if grown > 0.2 {
            fx.chips(up(at, 1.8), None, back, life, 11, 8.5, mix(s.col, WHITE, 0.35), seed);
        }
        let closing = 1.0 - u;
        for j in 0..3 {
            let v = (3.0 * u + f64::from(j) / 3.0).fract();
            if u > 0.05 {
                fx.ring3(
                    up(at, LOW),
                    1.1 + 2.0 * (1.0 - v),
                    0.16 * v + 0.03,
                    ACID,
                    v * (1.0 - 0.3 * closing),
                );
            }
        }
        return;
    }
    fx.star(up(at, LOW), 2.5, ACID, s.now - (s.age - age), seed);
    fx.shock(at, 3.2, seg(age, 0.0, 0.4), ACID);
    fx.pool(at, 2.6, ACID, 0.8 * (1.0 - s.on(0.4, 2.4)));
    fx.pose(
        ball,
        Pose {
            size: 1.0 + 0.16 * fade(age, 0.3) + 0.06 * ring(age, 3.0, 0.6),
            glow: fade(age, 1.2),
            ..Pose::REST
        },
    );
}

/// The one who did it: the tape lies round it, and as the last of it is reeled in it is pulled tight and spun like a top.
fn lashed(fx: &mut Fx, s: &Strike, b: &Blow, mid: P) {
    let hue = colour(s, b, Some(TAPE));
    let laid = eio(s.on(-3.4, -2.0));
    let gone = seg(b.age, 0.0, 0.8 * s.beat);
    if laid <= 0.0 || gone >= 1.0 {
        return;
    }
    let mouth = (mid.0, mid.1 + CASE.1);
    let from = angle(b.at, mouth);
    let tight = seg(b.age, -0.12, 0.0);
    let r = lerp(1.9, 1.12, tight);
    let mut line: Vec<P> = curve(
        mouth,
        off(along(mouth, b.at, 0.5), from, 0.0, 1.6 * (1.0 - tight)),
        polar(b.at, from + 0.4, r),
        12,
    );
    let loops = 26;
    for i in 0..=loops {
        let u = f64::from(i) / f64::from(loops);
        line.push(polar(
            b.at,
            from + 0.4 + TAU * 1.6 * u,
            r + 0.12 * sin(9.0 * u) * (1.0 - tight),
        ));
    }
    let n = ((line.len() as f64 * laid * (1.0 - ei(gone))) as usize).max(2);
    let pts: Vec<(P, f64)> = line[..n.min(line.len())].iter().map(|&p| (p, 0.13)).collect();
    fx.band(MID + 0.3, pts, hue, 0.0, true, 1.0);
    if b.landed() && !b.popped {
        fx.pose(
            b.ball,
            Pose {
                roll: 720.0 * eo(gone),
                ..Pose::REST
            },
        );
    }
}

/// What the rewind leaves: its two triangles, stamped in green beside every ball that was healed.
fn stamped(fx: &mut Fx, s: &Strike) {
    for g in s.given.iter().filter(|g| g.what == Wear::Healed && g.age >= 0.0) {
        let c = (g.at.0, g.at.1 + 1.95);
        let mut pen = fx.stain();
        for x in [-0.42, 0.42] {
            pen.poly(
                &[
                    (c.0 + x - 0.42, c.1),
                    (c.0 + x + 0.34, c.1 - 0.42),
                    (c.0 + x + 0.34, c.1 + 0.42),
                ],
                hex(0x9cc24a),
                0.85,
            );
        }
    }
}

// ---- BASS DROP: the climb, the silence, a fish, the record

/// The record that drops.
const ROOM: f64 = 5.3;
/// The size of the fish.
const FISH: f64 = 1.3;

fn bass_drop(fx: &mut Fx, s: &Strike) {
    let c = s.spot();
    fx.no_ring();
    // (the light comes back late and slowly: the picture runs at twice its pace after its standstill)
    fx.dim(0.58 * eio(s.on(-4.0, -1.8)) * (1.0 - eio(seg(s.age, 0.1, 1.5))));
    climb(fx, s, c);
    // the light left in the silence stands on the enemy
    let hush = eio(s.on(-2.2, -1.5)) * (1.0 - eo(seg(s.age, 0.0, 0.3)));
    fx.pool(c, 3.6, hex(0xf2ffd0), 0.9 * hush);
    let falls = 0.5;
    let to_go = seg(s.age, -falls, 0.0);
    if s.age < 0.0 {
        // its shadow comes first, slowly
        let near = s.on(-1.9, -0.2);
        fx.paper()
            .disc(c, ROOM * (0.5 + 0.5 * near), hex(0x0b0912), 0.34 * eio(near));
        fish(fx, s);
        if to_go > 0.0 {
            // over and over like a coin, flat as it lands
            let open = lerp(0.06, 1.0, eio(to_go));
            let h = 7.5 * (1.0 - ei(to_go)) + MID + 0.4;
            let slide = -5.5 * (1.0 - eo(to_go));
            record(
                fx,
                up((c.0, c.1 + slide), h),
                0.35 * (1.0 - to_go),
                open,
                ROOM * lerp(0.75, 1.0, to_go),
                0.0,
                ACID,
            );
        }
        return;
    }
    dropped(fx, s, c);
}

/// The climb: a ring closes in on the enemy, once on the first beat, twice on the second, and faster; the shooter hops
/// higher every time. Then nothing.
fn climb(fx: &mut Fx, s: &Strike, c: P) {
    const RINGS: [(f64, f64); 6] = [
        (-4.0, 1.0),
        (-3.0, 0.5),
        (-2.5, 0.5),
        (-2.0, 0.25),
        (-1.75, 0.25),
        (-1.5, 0.0),
    ];
    for (i, &(b, long)) in RINGS.iter().enumerate() {
        let u = seg(s.b, b, b + long);
        if long > 0.0 && u > 0.0 && u < 1.0 {
            let k = 0.4 + 0.12 * i as f64;
            let r = lerp(7.5, 1.35, ei(0.35 + 0.65 * u));
            fx.ring3(up(c, LOW), r, (0.12 + 0.34 * u) * k + 0.08, ACID, (0.4 + u).min(1.0));
        }
        let since = s.since(b);
        if (0.0..0.4).contains(&since) && i < 5 {
            fx.pose(
                s.who,
                Pose {
                    lift: (0.5 + 0.35 * i as f64) * bump(seg(since, 0.0, 0.24)),
                    glow: 0.15 * i as f64,
                    ..Pose::REST
                },
            );
            fx.shock(s.me, 2.0 + 0.35 * i as f64, seg(since, 0.0, 0.3), ACID);
        }
    }
    // its own platter spins up under it, and stops dead
    let on = pop(s.on(-4.0, -3.6)) * (1.0 - ei(s.on(1.5, 2.3)));
    if on > 0.05 {
        let v = s.on(-4.0, -1.5);
        record(fx, up(s.me, LOW), 0.0, 1.0, 2.0 * on, 5.0 * v + 34.0 * v * v * v, ACID);
    }
}

/// Where the fish falls: before the shooter, on its way to the enemy.
fn puddle(s: &Strike) -> P {
    polar(s.me, s.way, (0.5 * dist(s.me, s.spot())).min(3.3))
}

/// The bass: in the silence a little fish plops down before the shooter and flaps there. Is that all? It bends over to see.
fn fish(fx: &mut Fx, s: &Strike) {
    let since = s.since(-1.5);
    let fall = seg(since, -0.2, 0.0);
    if fall <= 0.0 {
        return;
    }
    let at = puddle(s);
    // it flaps on the eighths, turning a little each time
    let hop = |t: f64| bump(seg(since - t, 0.0, 0.2));
    let flips = [0.5 * s.beat, 1.0 * s.beat];
    let jump = flips.iter().map(|&t| hop(t)).fold(0.0, f64::max);
    let h = 0.5 + 8.0 * (1.0 - ei(fall)) + 0.9 * jump;
    let turned = flips.iter().map(|&t| eio(seg(since - t, 0.0, 0.2))).sum::<f64>();
    let bend = 0.55 * sin(since * 34.0) * (0.35 + jump).min(1.0);
    fx.soak(at, 1.5 * eo(seg(since, 0.0, 0.25)), hex(0x7fb4d8), 0.6, s.seed);
    bass(
        fx,
        up(at, h),
        0.3 - 0.75 * turned,
        FISH,
        bend,
        1.0 - 0.3 * fade(since, 0.12),
    );
    fx.shock(at, 2.0, seg(since, 0.0, 0.3), hex(0x9fd8ff));
    fx.splash(up(at, 0.6), None, since, 0.5, 9, 5.0, hex(0x7fc4f4), s.seed + 1);
    // the shooter rolls up to it and looks
    let looks = eio(seg(since, 0.06, 0.3)) * (1.0 - eio(seg(since, 1.05 * s.beat, 1.35 * s.beat)));
    fx.pose(
        s.who,
        Pose {
            roll: s.dir() * 26.0 * looks,
            off: polar((0.0, 0.0), s.way, 0.4 * looks),
            ..Pose::REST
        },
    );
}

/// The fish, a largemouth bass, seen from its side: `an` its way, `k` its size, `bend` how its tail is thrown, `flat` its
/// height.
fn bass(fx: &mut Fx, at: P3, an: f64, k: f64, bend: f64, flat: f64) {
    let mut t = Tool::new(Place::facing(at, an).scaled(k, k * flat));
    let bent = |pts: &[P]| -> Vec<P> {
        pts.iter()
            .map(|&(x, y)| {
                let far = (0.25 - x).max(0.0);
                (x + 0.12 * bend.abs() * far, y + bend * far * far)
            })
            .collect()
    };
    let (back, belly, fin, dark) = (hex(0x6f9a35), hex(0xf6f2d2), hex(0xa8b845), hex(0x2f4a1e));
    let body = smooth(
        &[
            (1.12, -0.02),
            (0.98, 0.24),
            (0.6, 0.44),
            (0.1, 0.46),
            (-0.4, 0.28),
            (-0.82, 0.12),
            (-0.85, -0.1),
            (-0.45, -0.22),
            (0.05, -0.42),
            (0.55, -0.45),
            (0.95, -0.28),
            (1.12, -0.02),
        ],
        3,
    );
    let under = smooth(
        &[
            (1.02, -0.12),
            (0.5, -0.12),
            (-0.2, -0.08),
            (-0.82, -0.02),
            (-0.45, -0.22),
            (0.05, -0.42),
            (0.55, -0.45),
            (0.95, -0.28),
            (1.02, -0.12),
        ],
        3,
    );
    t.slab(
        &bent(&[(-0.75, 0.08), (-1.4, 0.56), (-1.2, 0.02), (-1.42, -0.5), (-0.75, -0.08)]),
        fin,
    )
    .slab(
        &bent(&[
            (0.5, 0.38),
            (0.4, 0.78),
            (0.22, 0.6),
            (0.08, 0.8),
            (-0.08, 0.56),
            (-0.24, 0.62),
            (-0.45, 0.24),
        ]),
        fin,
    )
    .slab(&bent(&[(0.0, -0.36), (-0.22, -0.72), (-0.35, -0.24)]), fin)
    .slab(&bent(&body), back)
    .slab(&bent(&under), belly)
    .flat()
    .taper(
        &bent(&[(0.55, 0.06), (0.1, 0.08), (-0.35, 0.04), (-0.8, 0.02)]),
        0.09,
        0.05,
        dark,
    )
    .flat()
    // the big mouth, the gill, the eye
    .taper(&[(1.1, -0.05), (0.86, -0.12), (0.7, -0.1)], 0.055, 0.04, INK)
    .flat()
    .taper(&[(0.5, 0.26), (0.42, 0.0), (0.5, -0.24)], 0.035, 0.035, dark)
    .flat()
    .dot((0.76, 0.17), 0.15, WHITE)
    .flat()
    .dot((0.79, 0.17), 0.075, INK)
    .flat();
    fx.tool(t);
}

/// It has dropped: the record lies round the enemy, which stands up through its hole; the page goes down and up in hard
/// waves, everything jumps, the fish flies; it turns with them on it, slower and slower, and breaks across.
fn dropped(fx: &mut Fx, s: &Strike, c: P) {
    let age = s.age;
    for b in &s.blows {
        if b.i == 0 && !b.popped {
            fx.pose(
                b.ball,
                Pose {
                    size: 1.0 - 0.12 * fade(b.now, 0.2),
                    ..Pose::REST
                },
            );
        }
    }
    let turned = 7.0 * eo(age / (2.6 * s.beat));
    let breaks = s.since(2.0);
    let sink = 0.1 * fade(age, 0.2) + 0.03 * ring(age, 6.0, 0.4);
    if breaks < 0.0 {
        record(fx, up(c, LOW), 0.0, 1.0, ROOM * (1.0 + sink), turned, ACID);
        // the crack runs across it on the eighth before
        let u = seg(breaks, -0.5 * s.beat, 0.0);
        if u > 0.0 {
            let line = zigzag(c, turned, 1.0);
            let n = ((line.len() as f64 * u) as usize).max(2);
            let pts: Vec<(P, f64)> = line[..n].iter().map(|&p| (p, 0.09)).collect();
            fx.band(LOW + 0.05, pts, ACID, 0.5, true, 1.0);
        }
        if let Some(b) = s.blows.iter().find(|b| !b.popped) {
            fx.pose(
                b.ball,
                Pose {
                    roll: -(turned.to_degrees()),
                    ..Pose::REST
                },
            );
        }
    } else {
        broken(fx, c, turned, breaks);
    }
    // hard waves: square, three of them (each swells as it leaves: as broad as this and there at once, one of them lights
    // up the whole picture)
    for i in 0..3 {
        let since = age - 0.13 * f64::from(i);
        let u = seg(since, 0.0, 0.75);
        if u > 0.0 && u < 1.0 {
            fx.ripple(c, ROOM + 8.0 * u, 1.5, 1.0, 0.5 * (1.0 - u));
            fx.ring3(
                up(c, 0.2),
                ROOM + 0.4 + 5.0 * eo(u),
                (0.36 * (1.0 - u) + 0.04) * seg(since, 0.0, 0.24).max(0.12),
                if i == 1 { WHITE } else { ACID },
                (1.6 * (1.0 - u)).min(1.0),
            );
        }
    }
    for j in 0..18u64 {
        let u = seg(age, 0.0, 0.5 + 0.25 * rnd(s.seed, j));
        let an = (j as f64 + 0.7 * rnd(s.seed, 30 + j)) * TAU / 18.0;
        fx.puff(
            up(polar(c, an, ROOM + 0.1 + 1.6 * eo(u)), 0.3),
            0.5 + 0.6 * rnd(s.seed, 60 + j),
            hex(0xe9dcc3),
            u,
            s.seed + j,
        );
    }
    fx.scraps(up(c, 0.4), age, 1.0, 14, 13.0, SCRAP, s.seed + 8);
    let hop = bump(seg(age, 0.02, 0.3));
    for m in s.foes.iter().chain(&s.mates) {
        if s.blows.iter().all(|b| b.ball != m.ball) {
            fx.pose(
                m.ball,
                Pose {
                    lift: 2.2 * hop,
                    roll: 10.0 * hop * rnd2(s.seed, m.ball as u64),
                    ..Pose::REST
                },
            );
        }
    }
    // the fish: thrown up by it, it comes down on the record and rides round, flapping
    let toss = seg(age, 0.0, 0.62);
    let ride = (turned - 7.0 * eo(0.62 / (2.6 * s.beat))) * f64::from(toss >= 1.0);
    let spot = polar(c, s.way + PI + 0.5 * s.dir() - ride, 3.3);
    let p = along(puddle(s), spot, eio(toss));
    let slip = ei(seg(breaks, 0.0, 0.7));
    let p = (p.0, p.1 + 3.0 * slip);
    let h = if toss < 1.0 { 1.0 + 6.5 * bump(toss) } else { 1.0 };
    let flap = 0.5 * sin(age * 30.0) * (1.0 - s.on(2.0, 3.0));
    bass(
        fx,
        up(p, h),
        0.3 - ride + 9.0 * toss,
        FISH * (1.0 - 0.9 * slip),
        flap,
        1.0,
    );
}

/// The zigzag a record breaks along, across the page round `c`, turned with it.
fn zigzag(c: P, turned: f64, k: f64) -> Vec<P> {
    (0..=14)
        .map(|i| {
            let x = (f64::from(i) / 7.0 - 1.0) * ROOM;
            let y = if i % 2 == 0 { 0.42 } else { -0.42 };
            off(c, 0.5 - 0.25 * turned.fract(), x * k, y)
        })
        .collect()
}

/// The two halves of the record, `age` seconds after it broke, sliding apart and off.
fn broken(fx: &mut Fx, c: P, turned: f64, age: f64) {
    let out = seg(age, 0.0, 0.9);
    if out >= 1.0 {
        return;
    }
    let axis = 0.5 - 0.25 * turned.fract();
    for dir in [-1.0, 1.0] {
        // (a half: the edge round one side, the zigzag back)
        let away = eo(out);
        let by = off((0.0, 0.0), axis, 0.6 * dir * away, dir * (0.5 + 3.4 * ei(out)));
        let place = Place::facing(up((c.0 + by.0, c.1 + by.1), LOW + 0.6 * bump(out)), dir * 0.3 * away)
            .scaled(1.0 - 0.85 * ei(out), 1.0 - 0.85 * ei(out));
        let own = |p: P| (p.0 - c.0, -(p.1 - c.1));
        let mut edge: Vec<P> = (0..=16)
            .map(|i| own(polar(c, axis + dir * f64::from(i) * PI / 16.0, ROOM)))
            .collect();
        let mut zig: Vec<P> = zigzag(c, turned, 1.0).into_iter().map(own).collect();
        zig.remove(0);
        zig.pop();
        edge.extend(zig);
        let mut t = Tool::new(place);
        t.slab(&edge, VINYL).flat();
        let arc = |k: f64, from: f64, to: f64| -> Vec<P> {
            (0..=14)
                .map(|i| own(polar(c, axis + dir * lerp(from, to, f64::from(i) / 14.0), ROOM * k)))
                .collect()
        };
        t.taper(&arc(0.985, 0.03, PI - 0.03), 0.13, 0.13, SHEEN).flat();
        for k in [0.88, 0.76, 0.64, 0.52] {
            t.taper(&arc(k, 0.14, PI - 0.14), 0.05, 0.05, GROOVE).flat();
        }
        t.slab(&arc(0.35, 0.3, PI - 0.3), ACID).flat();
        let line = |k: f64| -> Vec<P> { zigzag(c, turned, k).into_iter().map(own).collect() };
        t.taper(&line(0.97), 0.1, 0.1, SHEEN).flat();
        fx.tool(t);
    }
    fx.chips(up(c, 1.0), None, age, 0.9, 16, 9.0, VINYL, 77);
}

/// What the drop leaves: the record's grooves pressed in the paper and the zigzag it broke along.
fn grooves(fx: &mut Fx, s: &Strike) {
    let c = s.spot();
    let a = seg(s.age, 0.1, 0.5);
    if a <= 0.0 || !fx.seen(c, ROOM + 1.0) {
        return;
    }
    let mut pen = fx.stain();
    for (k, w) in [
        (1.0, 0.16),
        (0.88, 0.07),
        (0.76, 0.07),
        (0.64, 0.07),
        (0.52, 0.07),
        (0.36, 0.14),
    ] {
        pen.ring(c, ROOM * k, w, hex(0xb9ab92), 0.8 * a);
    }
    pen.disc(c, ROOM * 0.35, hex(0xd9e8a8), 0.7 * a);
    let broke = seg(s.age, 2.0 * s.beat, 2.2 * s.beat);
    if broke > 0.0 {
        let line = zigzag(c, 7.0 * eo(2.0 / 2.6), 1.0);
        fx.paper().stroke(&line, 0.14, 0.1, hex(0x4a4034), 0.7 * broke);
    }
}
