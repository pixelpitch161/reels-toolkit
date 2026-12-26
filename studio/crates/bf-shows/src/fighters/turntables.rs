//! TURNTABLES's show ([`Show`]): its four attacks as Bar Fight's page draws them. It does not make the notes, it moves
//! them: everything turns, out and back.
//!
//! - Ordinary, The ring is the record (boomerang), out and back in three ways. A green record for a frisbee: a white terrier
//!   runs after it from ball to ball, leaps, has it, lifts its leg on the enemy and trots home. Its headphones: they shut on
//!   the enemy's ears, wub, wub, till the cable has them off again, and it cannot stop nodding. A yo-yo: it goes once
//!   round the enemy, and with one pull that is a top, and dizzy.
//! - LV2, SCRATCH (2 shots): the enemy is on the platter: a record slides in under it, a tone arm as long as the page
//!   swings over and sets its needle down, and it is jerked back and forth. Wicka, wacka.
//! - LV3, REWIND (trick): its own ball is a reel of a giant music cassette. A pencil in the other reel winds the loose
//!   tape in from all over the page, and what the last turn broke off flies home with it. The tape round the enemy is torn
//!   off, winds itself up on its head and is a bun; the pencil flies over and is the hairpin.
//! - LOW, BASS DROP (crash): the light goes down, the beat climbs, everything stops ... and a little fish plops down on
//!   the page, a bass. Then the record drops, as big as a room, the enemy stuck up through its hole.
//!
//! From Boxing: the ring that is a record under a tone arm, the scratch to and fro, the tape that runs backwards, the
//! giant record that drops and breaks in a zigzag. New: the dog, the headphones, the yo-yo, the cassette with its pencil,
//! the fish.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, LOW, MID, P3, Place, Pose, SCRAP, Shot, Show, Strike, Tool, WHITE, Wear,
    colour, hex, jagged, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(the_record).hit(SAWN),
    lv2: Act::new(scratch).marks(scratched).hit(Hit { star: 0.0, ..SAWN }),
    lv3: Act::new(rewind).marks(stamped).hit(Hit { star: 0.0, ..SAWN }),
    low: Act::new(bass_drop).marks(grooves).hit(Hit {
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

/// What a record is pressed in: its edge, its face, its grooves, the two tones of the light on it.
type Wax = [Col; 5];
/// Black, as records are; and the green one.
const BLACK: Wax = [SHEEN, VINYL, GROOVE, SHEEN, CHROME];
const GREEN: Wax = [hex(0x3d6a10), ACID, hex(0x5f9a14), hex(0xd8ff8a), WHITE];

/// A black record's face: see [`pressing`].
fn vinyl(t: &mut Tool, turned: f64, r: f64, label: Col) {
    pressing(t, turned, r, label, &BLACK);
}

/// A record's face on a page that is 1 out to its edge, `r` balls in truth: its grooves, two wedges of sheen that stand
/// still while its label turns.
fn pressing(t: &mut Tool, turned: f64, r: f64, label: Col, wax: &Wax) {
    let [edge, face, groove, sheen, shine] = *wax;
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
    t.oval(O, 1.0, 1.0, edge)
        .flat()
        .oval((0.01, -0.02), 0.975, 0.975, face)
        .flat();
    for (mid, half, col) in [
        (0.75, 0.3, groove),
        (0.75 + PI, 0.3, groove),
        (0.75, 0.13, sheen),
        (0.75 + PI, 0.13, sheen),
        (0.75, 0.035, shine),
        (0.75 + PI, 0.035, shine),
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
        t.taper(&hoop(k), line * r, line * r, mix(face, groove, 0.75)).flat();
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

// ---- The ordinary attack, out and back: one time a terrier brings it home, one time a cable, one time its own string

fn the_record(fx: &mut Fx, s: &Strike) {
    match s.nth % 3 {
        0 => fetch(fx, s),
        1 => cans(fx, s),
        _ => yo_yo(fx, s),
    }
}

/// A ball that what it throws strikes on its way: the beat, the ball's middle, and the blow (none where it met nobody).
type Stop = (f64, P, Option<Blow>);

/// The balls that `shot` strikes itself, one after the other; where it comes down, if there is nobody.
fn stops(s: &Strike, shot: &Shot) -> Vec<Stop> {
    let (touch, way) = shot.at(1.0);
    let first = s.blows.first().copied().filter(|b| b.slot == 0);
    let mut out: Vec<Stop> = vec![(0.0, first.map_or(polar(touch, way, 1.0), |b| b.at), first)];
    for b in s.blows.iter().filter(|b| b.slot > 0) {
        let own = !matches!(
            b.kind,
            HitKind::Chord(_) | HitKind::FlyOn(_) | HitKind::ThrownBack | HitKind::GoesOff
        );
        if own && dist(out[out.len() - 1].1, b.at) > 0.5 {
            out.push((0.5 * b.slot as f64, b.at, Some(*b)));
        }
    }
    out
}

/// How far from a ball's middle a round thing of the radius `r` stands that touches it, or its dome.
fn touching(hit: &Option<Blow>, r: f64) -> f64 {
    r + if hit.is_some_and(|b| b.shielded) { 1.8 } else { 0.92 }
}

// ---- Fetch: the record is a frisbee, and somebody has waited for it

/// The thrown record's radius: green vinyl with a pink label, for a black one is not seen in a bar.
const FRISBEE: f64 = 1.5;
/// Its own sleeve.
const HOME: (Col, Col) = (ACID, hex(0x14210a));
/// The dog: how big it is, its coat, its black ear and patch.
const DOG: f64 = 1.3;
const COAT: Col = hex(0xfffaf0);
const PATCH: Col = hex(0x2c2532);
const PEE: Col = hex(0xffe23a);

/// The wind-up: it digs through its records on the eighths. This one? No. This? No. This one!
fn digs(fx: &mut Fx, s: &Strike, go: f64, nest: P) {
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
    let gone = seg(s.b, go + 0.9, go + 1.8);
    if since < 0.0 || gone >= 1.0 {
        return;
    }
    let shown = pop(seg(since, 0.0, 0.14));
    let lean = 0.35 * eio(seg(s.b, go - 0.45, go - 0.08)) - 0.55 * fade(s.since(go), 0.2);
    let p = along(polar(along(s.me, nest, shown), s.way, -0.5 * lean), s.me, ei(gone));
    let roll = s.way + PI / 2.0 + 0.16 * lean;
    let k = 1.12 * (0.3 + 0.7 * shown) * (1.0 - 0.8 * ei(gone));
    // its record peeps out of it, more on every eighth; a flash of light runs over it as it is found
    let out = 0.35 * eo(seg(s.b, go - 0.8, go - 0.5)) + 0.6 * eo(seg(s.b, go - 0.45, go - 0.1));
    if s.b < go {
        let slot = polar(p, s.way, 0.95 * out + 0.25);
        let turned = 30.0 * eo(seg(s.b, go - 0.5, go));
        frisbee(fx, up(slot, MID + 0.1), s.way, 1.0, 0.9 * FRISBEE * k, turned);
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
    let nudge = 0.7 * fade(s.since(go), 0.2);
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, 0.3 * fade(s.since(go), 0.25)),
            squash: -0.14 * nudge,
            way: s.way,
            lift: 0.5 * bump(seg(since, 0.0, 0.25)),
            ..Pose::REST
        },
    );
}

/// The green record at `at`, its face `open` wide across the way `an`, turned by `turned`.
fn frisbee(fx: &mut Fx, at: P3, an: f64, open: f64, r: f64, turned: f64) {
    if r < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, an).scaled(r, r * open.abs().max(0.12)));
    pressing(&mut t, turned, r, hex(0xff4f9a), &GREEN);
    fx.tool(t);
}

fn fetch(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let go = leaves(s, shot);
    let nest = polar(s.me, s.way, 1.75);
    digs(fx, s, go, nest);
    if shot.gone < 0.0 {
        return;
    }
    let stops = stops(s, shot);
    let (b, c0) = (s.b, stops[0].1);
    let d = if c0.0 >= s.me.0 { 1.0 } else { -1.0 };
    let (_, way) = shot.at(1.0);
    // where the record touches each of them, and where it is caught at last
    let mut at: Vec<(f64, P)> = Vec::new();
    for (i, (beat, c, hit)) in stops.iter().enumerate() {
        let from = if i == 0 { way + PI } else { angle(*c, at[i - 1].1) };
        at.push((*beat, polar(*c, from, touching(hit, 0.92 * FRISBEE))));
    }
    let (last, c) = (stops[stops.len() - 1].0, stops[stops.len() - 1].1);
    let caught = last + 0.85;
    at.push((caught, (c.0 - 0.45 * d, c.1 - 1.95)));
    if shot.flies() {
        // (its edge is what arrives, not its middle)
        let p = along(
            nest,
            off(shot.head, shot.way, -0.92 * FRISBEE, 0.0),
            eo(seg(shot.u, 0.0, 0.2)),
        );
        let h = MID + 0.6 + 0.9 * bump(shot.u);
        fx.streaks(up(off(p, shot.way, -1.2, 0.0), h), shot.way, 3.4, 1.1, WHITE, 0.95);
        fx.pool(p, 2.4, ACID, 0.5);
        let tilt = shot.way + 0.2 * sin(6.0 * shot.gone);
        frisbee(fx, up(p, h), tilt, 0.68, FRISBEE, 19.0 * shot.gone);
    } else if b < caught {
        // off one head to the next, turning over in the air
        let i = at.windows(2).position(|q| b < q[1].0).unwrap_or(0);
        let ((b0, p), (b1, q)) = (at[i], at[i + 1]);
        let u = seg(b, b0, b1);
        let hop = bump(u);
        let bite = 0.06 * sin(s.now * 170.0) * fade(s.now, 0.2);
        let p = along(p, q, lerp(u, eo(u), 0.5));
        let open = lerp(0.68, 0.16 + 0.6 * cos(2.0 * TAU * u).abs(), hop.min(1.0));
        let tilt = if i == 0 { way } else { 0.0 } * (1.0 - u) + 0.5 * d * hop;
        frisbee(
            fx,
            up((p.0 + bite, p.1 - 1.5 * hop), MID + 0.8 + 2.4 * hop),
            tilt,
            open,
            FRISBEE,
            19.0 * s.now,
        );
    }
    for (_, c, hit) in &stops {
        let Some(hit) = hit.filter(|h| h.landed()) else {
            continue;
        };
        fx.embers(
            up(*c, MID + 0.6),
            None,
            hit.now,
            0.6,
            9,
            8.0,
            ACID,
            s.seed + hit.i as u64,
        );
        if !hit.popped && !hit.shielded {
            let spin = d * 400.0 * eo(seg(hit.age, 0.0, 1.4 * s.beat));
            fx.pose(
                hit.ball,
                Pose {
                    roll: spin,
                    ..Pose::REST
                },
            );
        }
    }
    good_boy(fx, s, shot, &stops, caught, d);
}

/// The dog after it: it has run all the way under the record, leaps, has it, lands with a bump; and before it goes home it
/// lifts its leg on whoever is there.
fn good_boy(fx: &mut Fx, s: &Strike, shot: &Shot, stops: &[Stop], caught: f64, d: f64) {
    let b = s.b;
    let (_, c, hit) = stops[stops.len() - 1];
    let lands = caught + 0.4;
    // (no time for the leg after a long way round)
    let time = lands < 2.4;
    let (lifts, off_he_goes) = if time {
        (lands + 0.3, lands + 1.25)
    } else {
        (9.0, lands + 0.3)
    };
    let ground = 1.1;
    // where it runs: behind the record's shadow, then under each ball the record jumps from
    let behind = |u: f64| {
        let (p, _) = shot.at(u);
        (p.0 - 4.3 * d, p.1 + ground)
    };
    let leaps = (c.0 - 3.9 * d, c.1 - 1.05);
    let home = (c.0 - 3.55 * d, c.1 + 0.4);
    let mut keys: Vec<(f64, P)> = vec![(-0.05, behind(0.93))];
    for (i, (beat, q, _)) in stops.iter().enumerate() {
        if i + 1 < stops.len() {
            keys.push((beat + 0.4, (q.0 - 3.4 * d, q.1 + ground + 0.2)));
        }
    }
    keys.push((caught - 0.4, (c.0 - 5.2 * d, c.1 + ground)));
    keys.push((caught, leaps));
    keys.push((lands, (c.0 - 3.5 * d, c.1 + ground)));
    let at = |b: f64| -> P {
        if b < -0.05 {
            let u = seg(b, -2.0, 0.0);
            return along((s.me.0 - 4.5 * d, s.me.1 + ground), behind(u), eo(seg(b, -2.0, -1.5)));
        }
        match keys.windows(2).find(|q| b < q[1].0) {
            Some(q) => {
                let u = seg(b, q[0].0, q[1].0);
                let p = along(q[0].1, q[1].1, u);
                // (up in a bow, and down in one)
                let rise = if q[1].0 == caught {
                    (q[1].1.1 - q[0].1.1) * (eo(u) - u)
                } else if q[0].0 == caught {
                    (q[1].1.1 - q[0].1.1) * (ei(u) - u)
                } else {
                    0.0
                };
                (p.0, p.1 + rise)
            }
            None => {
                let to = along(keys[keys.len() - 1].1, home, eio(seg(b, lands + 0.05, lands + 0.3)));
                let run = seg(b, off_he_goes, off_he_goes + 1.0);
                (to.0 - 11.0 * d * (0.35 * run + 0.65 * run * run), to.1 + 0.4 * run)
            }
        }
    };
    let p = at(b);
    let v = at(b + 0.04).0 - at(b - 0.04).0;
    let turned = eio(seg(b, lands + 0.08, lands + 0.28));
    let dir = if b < lands {
        if v * d < -0.3 { -d } else { d }
    } else {
        d * (1.0 - 2.0 * turned)
    };
    let up_in_air = if b < caught {
        seg(b, caught - 0.4, caught)
    } else {
        1.0 - seg(b, caught, lands)
    };
    let leg = pop(seg(b, lifts, lifts + 0.16)) * (1.0 - eio(seg(b, off_he_goes - 0.18, off_he_goes - 0.04)));
    let runs = if b < lands {
        1.0 - 0.6 * up_in_air
    } else {
        seg(b, off_he_goes, off_he_goes + 0.2)
    };
    let dog = Dog {
        at: (p.0, p.1 - 0.12 * runs * (sin(TAU * 2.5 * b)).abs()),
        dir,
        nose: 0.45 * if b < caught { up_in_air } else { -0.5 * bump(up_in_air) },
        run: if up_in_air > 0.02 { 0.25 } else { 2.5 * b },
        runs: runs.max(0.9 * up_in_air),
        leg,
        wag: sin(s.t * 26.0) * (1.0 - runs),
        size: DOG * pop(seg(b, -2.0, -1.75)),
    };
    // it wets whoever stands there
    let wet = seg(b, lifts + 0.12, off_he_goes - 0.15);
    if time && wet > 0.0 {
        let from = dog.point((-0.8, -0.35));
        let to = (c.0 - 1.05 * d, c.1 + 0.95);
        let dry = 1.0 - eio(s.on(3.2, 4.2));
        fx.stain().oval(
            (to.0 - 0.3 * d, to.1 + 0.35),
            0.4 + 1.15 * eo(wet),
            0.24 + 0.5 * eo(wet),
            0.0,
            PEE,
            0.85 * dry,
        );
        if wet < 1.0 {
            let mid = (lerp(from.0, to.0, 0.6), from.1 - 0.5);
            let bow = curve(from, mid, to, 12);
            let all: Vec<(P, f64)> = bow.iter().map(|&q| (q, 0.13)).collect();
            fx.band(MID + 0.5, all, PEE, 0.25, true, 1.0);
            fx.splash(
                up(to, MID),
                None,
                (s.t * 3.0).fract() * 0.35,
                0.35,
                4,
                3.0,
                PEE,
                (s.t * 3.0) as u64,
            );
        }
        if let Some(hit) = hit.filter(|h| !h.popped && !h.shielded) {
            let k = eo(seg(wet, 0.0, 0.2)) * (1.0 - eio(s.on(off_he_goes, off_he_goes + 0.4)));
            fx.pose(
                hit.ball,
                Pose {
                    off: ((0.22 * d + 0.05 * sin(s.t * 60.0)) * k, -0.1 * k),
                    squash: -0.1 * k,
                    ..Pose::REST
                },
            );
        }
    }
    if b > caught {
        let m = dog.point((1.95, 0.5));
        let q = (m.0 + 0.72 * FRISBEE * dir, m.1);
        frisbee(fx, up(q, MID + 0.29), 0.12 * dir + 0.05 * dog.wag, 0.36, FRISBEE, 0.4);
    }
    if runs > 0.5 && b > -1.9 {
        let to = if dir > 0.0 { 0.0 } else { PI };
        fx.streaks(up((p.0 - 1.6 * dir, p.1), MID), to, 2.2, 0.8, WHITE, 0.6 * runs);
    }
    fx.dust((c.0 - 3.5 * d, c.1 + ground + 1.0), 1.5, s.since(lands) / 0.5, s.seed);
    terrier(fx, &dog);
}

/// How the dog holds itself.
struct Dog {
    /// The middle of its body, on the page.
    at: P,
    /// The way it looks, 1 right, -1 left, between them it is turning round.
    dir: f64,
    /// How far its nose is up, radians.
    nose: f64,
    /// Where its legs are in their stride, in strides; how far it gallops, 0 to 1.
    run: f64,
    runs: f64,
    /// How far its hind leg is lifted, 0 to 1.
    leg: f64,
    /// Where its tail is, -1 to 1.
    wag: f64,
    size: f64,
}

impl Dog {
    fn place(&self) -> Place {
        let turn = if self.dir.abs() < 0.15 { 0.15 } else { self.dir };
        let roll = -self.nose * turn.signum();
        Place::facing(up(self.at, MID + 0.3), roll).scaled(self.size * turn, self.size)
    }

    fn point(&self, p: P) -> P {
        self.place().point(p)
    }
}

/// A white terrier with a black ear, seen from the side.
fn terrier(fx: &mut Fx, dog: &Dog) {
    let k = dog.size;
    if k < 0.1 {
        return;
    }
    let mut t = Tool::new(dog.place());
    let far = mix(COAT, INK, 0.28);
    let swing = |phase: f64| dog.runs * sin(TAU * (dog.run + phase));
    let (hip, shoulder) = ((-0.62, -0.1), (0.56, -0.12));
    let foot = |root: P, a: f64| -> [P; 3] {
        let knee = (root.0 + 0.44 * sin(0.8 * a), root.1 - 0.44 * cos(0.8 * a));
        let end = (knee.0 + 0.44 * sin(1.15 * a), knee.1 - 0.44 * cos(1.15 * a));
        [knee, end, (end.0 + 0.17, end.1 + 0.02)]
    };
    let leg = |t: &mut Tool, root: P, a: f64, col: Col| {
        let [knee, end, toe] = foot(root, a);
        t.taper(&[root, knee, end], 0.24 * k, 0.15 * k, col);
        t.rod(end, toe, 0.14 * k, col);
    };
    // the two on the far side, its tail
    leg(&mut t, (shoulder.0 + 0.1, shoulder.1), 0.24 + 1.0 * swing(0.14), far);
    leg(&mut t, (hip.0 + 0.1, hip.1), 0.22 - 1.0 * swing(0.1), far);
    t.taper(
        &[
            (-0.85, 0.22),
            (-1.12 + 0.2 * dog.leg, 0.62),
            (-1.22 + 0.2 * dog.wag + 0.45 * dog.leg, 1.1),
        ],
        0.16 * k,
        0.09 * k,
        COAT,
    );
    // its body, a black patch on it
    t.oval((-0.08, 0.05), 0.98, 0.47, COAT)
        .oval((0.45, 0.06), 0.55, 0.53, COAT);
    t.oval((-0.42, 0.24), 0.4, 0.24, PATCH).flat();
    leg(&mut t, shoulder, -0.05 + 1.0 * swing(0.0), COAT);
    if dog.leg > 0.02 {
        let up_by = |p: P, q: P| along(p, q, dog.leg);
        let knee = up_by((-0.62, -0.54), (-1.2, 0.12));
        let end = up_by((-0.62, -0.98), (-1.75, 0.5));
        t.taper(&[hip, knee, end], 0.3 * k, 0.17 * k, COAT);
    } else {
        leg(&mut t, hip, 0.02 - 1.0 * swing(0.0), COAT);
    }
    // its neck and head, the collar, one ear down
    t.taper(&[(0.6, 0.2), (1.02, 0.75)], 0.38 * k, 0.33 * k, COAT);
    t.rod((0.64, 0.68), (1.12, 0.36), 0.1 * k, hex(0xe8323c)).flat();
    t.dot((1.14, 0.92), 0.46 * k, COAT);
    t.taper(&[(1.25, 0.82), (1.8, 0.72)], 0.31 * k, 0.21 * k, COAT);
    t.dot((1.98, 0.8), 0.14 * k, INK).flat();
    t.dot((1.4, 1.06), 0.095 * k, INK).flat();
    let flaps = 0.25 * dog.runs * sin(TAU * dog.run);
    t.slab(
        &[
            (0.86, 1.32),
            (1.2, 1.36),
            (1.14, 0.98),
            (0.92 - flaps, 0.52 + flaps.abs()),
            (0.66 - flaps, 0.66 + flaps.abs()),
        ],
        PATCH,
    );
    fx.tool(t);
}

// ---- Its headphones: they shut on you, and the bass does the rest

const PINK: Col = hex(0xff3f92);
const CUSHION: Col = hex(0x34283e);

/// Its headphones round what stands at `at`, each cup `wide` further out than one that sits, turned by `roll`.
fn phones(fx: &mut Fx, at: P, h: f64, roll: f64, wide: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let x = 1.12 + wide;
    let mut t = Tool::new(Place::facing(up(at, h), roll).scaled(k, k));
    let arc: Vec<P> = (0..=16)
        .map(|i| PI * (1.0 - f64::from(i) / 16.0))
        .map(|a| ((x + 0.22) * cos(a), 0.2 + (1.42 - 0.22 * wide) * sin(a)))
        .collect();
    t.taper(&arc, 0.21 * k, 0.21 * k, CARD);
    t.taper(&arc[5..=11], 0.12 * k, 0.12 * k, PINK).flat();
    for side in [-1.0, 1.0] {
        t.oval((side * x, 0.0), 0.26, 0.66, CUSHION);
        t.oval((side * (x + 0.34), 0.0), 0.42, 0.82, PINK);
        t.oval((side * (x + 0.46), 0.0), 0.24, 0.52, WHITE).flat();
        t.oval((side * (x + 0.49), 0.0), 0.13, 0.3, ACID).flat();
    }
    fx.tool(t);
}

/// The bass out of both cups round `c` on every eighth since the beat `from`, until the beat `to`; `k` how strong.
fn bass_beat(fx: &mut Fx, s: &Strike, c: P, from: f64, to: f64, k: f64) {
    let now = (2.0 * s.b).floor() / 2.0;
    for i in 0..2 {
        let e = now - 0.5 * f64::from(i);
        if e < from - 0.01 || e > to {
            continue;
        }
        let u = s.since(e).max(if e == 0.0 { s.now } else { 0.0 }) / 0.42;
        if !(0.0..1.0).contains(&u) {
            continue;
        }
        let col = if (2.0 * e).rem_euclid(2.0) < 0.5 { PINK } else { ACID };
        for (x, an) in [(1.0, 0.0), (-1.0, PI)] {
            let at = up((c.0 + 1.5 * x, c.1), MID + 0.2);
            for j in 0..2 {
                let r = 0.75 + 0.62 * f64::from(j) + 1.7 * k * eo(u);
                fx.arc3(
                    at,
                    r,
                    an - 0.72,
                    an + 0.72,
                    0.42 * k * (1.0 - u) + 0.08,
                    col,
                    (1.0 - u * u).min(1.0),
                );
            }
        }
        fx.ripple(c, 1.2 + 5.0 * u, 1.0, 1.0, 0.2 * k * (1.0 - u));
    }
}

fn cans(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (go, b) = (leaves(s, shot), s.b);
    let stops = stops(s, shot);
    let d = if stops[0].1.0 >= s.me.0 { 1.0 } else { -1.0 };
    let thump = fade(s.since((2.0 * b).floor() / 2.0), 0.2);
    let odd = if (2.0 * b).floor().rem_euclid(2.0) < 0.5 {
        1.0
    } else {
        -1.0
    };
    // how long they sit on each of them
    let ends: Vec<f64> = (0..stops.len())
        .map(|i| match stops.get(i + 1) {
            Some(next) => next.0 - (0.5 * (next.0 - stops[i].0)).min(0.5),
            None => stops[i].0 + if i == 0 { 2.0 } else { 1.2 },
        })
        .collect();
    let (mut at, wide, roll);
    let (mut h, mut k) = (MID + 0.5, 1.0);
    if b < go {
        // it has them on itself, and nods; then takes them off
        let on = pop(s.on(-4.0, -3.75));
        let takes = eio(seg(b, go - 0.4, go));
        k = on;
        wide = 0.07 * thump + 0.75 * takes + 0.6 * (1.0 - on);
        at = (s.me.0, s.me.1 - 0.7 * takes);
        roll = d * (0.1 * odd * (1.0 - takes) - 0.5 * takes);
        bass_beat(fx, s, s.me, -3.51, go - 0.5, 0.75);
        fx.pose(
            s.who,
            Pose {
                off: (
                    0.0,
                    -0.22 * bump(seg(b, 0.0, 0.0)) - 0.16 * (1.0 - thump) * (1.0 - takes),
                ),
                squash: -0.16 * thump * (1.0 - takes),
                way: PI / 2.0,
                roll: 9.0 * odd * thump,
                ..Pose::REST
            },
        );
    } else if shot.flies() {
        let u = shot.u;
        let (p, _) = shot.at(lerp(u, ei(u), 0.25));
        at = along(
            along((s.me.0, s.me.1 - 0.7), p, eo(seg(u, 0.0, 0.15))),
            stops[0].1,
            ei(seg(u, 0.55, 1.0)),
        );
        wide = 0.75 + 0.5 * eo(seg(u, 0.0, 0.3)) - 0.15 * ei(seg(u, 0.9, 1.0));
        roll = d * lerp(-0.5, TAU, eio(seg(u, 0.0, 0.85)));
        h = MID + 0.6 + 1.6 * bump(u);
        fx.streaks(up(at, MID + 0.4), shot.way, 4.2, 1.2, WHITE, 0.8);
    } else {
        let i = (stops.iter().rposition(|q| b >= q.0 - 1e-9)).unwrap_or(0);
        let c = stops[i].1;
        if b < ends[i] || s.age <= 0.0 {
            let since = s.since(stops[i].0).max(if i == 0 { s.now } else { 0.0 });
            wide = 1.1 * (1.0 - eo(seg(since, 0.0, 0.03))) - 0.1 * fade(since, 0.15) + 0.08 * thump;
            at = (c.0, c.1 - 0.2 * (1.0 - thump));
            roll = 0.13 * odd * eo(seg(since, 0.15, 0.3));
        } else {
            // off with a pop, and on to the next one, or home on its cable
            let u = seg(b, ends[i], stops.get(i + 1).map_or(ends[i] + 1.1, |n| n.0));
            let next = stops.get(i + 1).map_or((s.me.0, s.me.1), |n| n.1);
            let last = i + 1 >= stops.len();
            let on = if last { 0.25 * u + 0.75 * u * u } else { eio(u) };
            at = along(c, next, on);
            at.1 -= 1.7 * bump(u);
            wide = 0.9 * eo(seg(u, 0.0, 0.15)) + 0.2 * bump(u);
            roll = -d * TAU * if last { 0.8 * u } else { -eio(u) };
            h = MID + 0.6 + 1.5 * bump(u);
            k = 1.0 - ei(seg(b, ends[i] + 0.9, ends[i] + 1.1)) * f64::from(last);
        }
    }
    // the cable: a lump runs down it on every eighth, and is a thump at its end
    if b > go - 0.4 && k > 0.1 {
        let to = Place::facing(up(at, h), roll).point((-d * (1.46 + wide), -0.8));
        let from = polar(s.me, angle(s.me, to), 0.95);
        let long = dist(from, to);
        let a = angle(from, to);
        let sag = off(along(from, to, 0.5), a, 0.0, 0.1 * long * d);
        let beat = seg(b, (2.0 * b).floor() / 2.0, (2.0 * b).floor() / 2.0 + 0.5);
        let turns = (long * 0.9).clamp(2.0, 11.0);
        let pts: Vec<(P, f64)> = curve(from, sag, to, 60)
            .iter()
            .enumerate()
            .map(|(i, &p)| {
                let u = i as f64 / 60.0;
                let lump = (1.0 - ((u - beat) * long / 0.8).abs()).max(0.0);
                let coil = 0.24 * bump(u).min(0.5) * sin(TAU * turns * u);
                (off(p, a, 0.0, coil), 0.1 + 0.2 * lump)
            })
            .collect();
        fx.pipe(LOW, &pts, PINK, 0.3);
    }
    phones(fx, at, h, roll, wide, k);
    // whom it has: he has to nod, and cannot stop when they are long gone
    for (i, (beat, c, hit)) in stops.iter().enumerate() {
        if b < *beat && s.age < 0.0 {
            continue;
        }
        bass_beat(fx, s, *c, *beat, ends[i] - 0.1, 1.0);
        let Some(hit) = hit.filter(|h| h.landed() && !h.popped && !h.shielded) else {
            continue;
        };
        let on = b < ends[i];
        let left = if on { 1.0 } else { 0.75 * (1.0 - s.on(3.2, 4.0)) };
        let clap = fade(hit.now, 0.16);
        fx.pose(
            hit.ball,
            Pose {
                off: (0.1 * odd * thump * left, -0.2 * (1.0 - thump) * left),
                lift: 0.35 * (1.0 - thump) * left,
                squash: if on { -0.2 * thump } else { -0.12 * thump * left } - 0.12 * clap,
                way: if on { 0.0 } else { PI / 2.0 },
                roll: 13.0 * odd * eo(seg(1.0 - thump, 0.0, 0.5)) * left,
                ..Pose::REST
            },
        );
    }
}

// ---- Two records on one axle: a yo-yo

const YOYO: f64 = 1.2;
const LOLLY: Col = hex(0xff5a1f);

/// Its yo-yo at `at`, `r` in radius, turned by `turned`: two halves, a dark slot between them, a star on its face.
fn halves(fx: &mut Fx, at: P3, r: f64, turned: f64, dir: f64) {
    const O: P = (0.0, 0.0);
    let mut t = Tool::new(Place::facing(at, 0.0).scaled(r, r));
    let back = |x: f64| (x * dir, 0.1 * x);
    t.oval(back(0.62), 0.94, 0.98, mix(LOLLY, INK, 0.3));
    t.oval(back(0.5), 0.92, 0.96, mix(LOLLY, INK, 0.12)).flat();
    t.oval(back(0.3), 0.8, 0.86, INK).flat();
    t.oval(back(0.14), 0.96, 0.99, mix(LOLLY, INK, 0.25)).flat();
    t.oval(O, 0.95, 0.98, LOLLY).oval(O, 0.72, 0.75, CARD).flat();
    let star: Vec<P> = (0..10)
        .map(|i| {
            let r = if i % 2 == 0 { 0.7 } else { 0.31 };
            polar(O, turned + f64::from(i) * TAU / 10.0, r)
        })
        .collect();
    t.slab(&star, hex(0x2f6df0)).flat();
    t.oval((-0.5, 0.6), 0.2, 0.09, WHITE).flat();
    fx.tool(t);
}

fn yo_yo(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (go, b) = (leaves(s, shot), s.b);
    let stops = stops(s, shot);
    let d = if stops[0].1.0 >= s.me.0 { 1.0 } else { -1.0 };
    let (_, way) = shot.at(1.0);
    let side = -d;
    // on each of them: from where it comes round to it, how long it stays, how far it goes round
    let mut rounds: Vec<(f64, f64, f64, f64)> = Vec::new();
    let mut from = polar(stops[0].1, way + PI, 3.0);
    for (i, (beat, c, hit)) in stops.iter().enumerate() {
        let a = angle(*c, from);
        let stays = stops.get(i + 1).map_or(1.15, |n| 0.55 * (n.0 - beat));
        let round = side * TAU * if i + 1 == stops.len() { 1.0 } else { 0.6 * stays };
        let far = touching(hit, 0.95 * YOYO);
        rounds.push((a, stays, round, far));
        from = polar(*c, a + round, far);
    }
    let me = |p: P| polar(s.me, angle(s.me, p), 0.95);
    let mut line: Vec<P> = Vec::new();
    let (at, h);
    let mut home = false;
    if b < go {
        // down and up again on its string, and then right round the shooter
        let drop = bump(s.on(-4.0, -3.1)).max(0.0);
        let whirl = eio(seg(b, go - 1.0, go));
        let a = lerp(PI / 2.0, s.way + if s.way < PI / 2.0 { 0.0 } else { -TAU }, whirl) - 0.0;
        let a = if whirl > 0.0 { a - d * 0.0 } else { PI / 2.0 };
        let r = 1.35 + 2.5 * drop + 1.7 * bump(whirl) + 0.5 * whirl;
        at = polar(s.me, a, r);
        h = MID + 0.6;
        let dip = fade(s.since(-4.0), 0.2) + fade(s.since(-3.05), 0.2) + fade(s.since(go), 0.2);
        fx.pose(
            s.who,
            Pose {
                off: (0.0, 0.18 * dip - 0.25 * bump(s.on(-3.6, -3.05))),
                squash: -0.12 * dip,
                way: PI / 2.0,
                roll: 40.0 * d * bump(whirl),
                ..Pose::REST
            },
        );
        if whirl > 0.05 && whirl < 0.98 {
            fx.blade(up(s.me, MID + 0.3), r, a + 1.5, a + 0.25, 0.55, WHITE, 0.8);
        }
    } else if shot.flies() {
        let start = polar(s.me, s.way, 1.85);
        at = along(
            start,
            off(shot.head, shot.way, -0.95 * YOYO, 0.0),
            eo(seg(shot.u, 0.0, 0.25)),
        );
        h = MID + 0.6 + 0.8 * bump(shot.u);
        fx.streaks(up(off(at, shot.way, -0.9, 0.0), h), shot.way, 3.0, 0.9, WHITE, 0.8);
    } else {
        let i = (stops.iter().rposition(|q| b >= q.0 - 1e-9)).unwrap_or(0);
        let ((beat, c, _), (a, stays, round, far)) = (stops[i], rounds[i]);
        let u = seg(b, beat + if i == 0 { 0.12 } else { 0.0 }, beat + stays);
        let now = a + round * lerp(u, eio(u), 0.4);
        h = MID + 0.6;
        if b < beat + stays || s.age <= 0.0 {
            at = polar(c, now, far);
            // the string goes round with it
            let n = ((now - a).abs() / 0.25).ceil() as usize;
            line = (0..=n)
                .map(|j| (j as f64 / n.max(1) as f64) * (now - a))
                .map(|t| polar(c, a + t, 1.12 + 0.05 * t.abs() / 2.0))
                .collect();
            let tail = now - side * 0.35;
            fx.arc3(
                up(c, MID + 0.2),
                far + YOYO + 0.2,
                tail - side * 1.1,
                tail,
                0.24,
                LOLLY,
                0.9 * bump(u),
            );
        } else {
            let left = polar(c, a + round, far);
            let (to, until) = match stops.get(i + 1) {
                Some(n) => {
                    let (a, _, _, far) = rounds[i + 1];
                    (polar(n.1, a, far), n.0)
                }
                None => (polar(s.me, angle(s.me, left), 1.6), beat + stays + 1.0),
            };
            let u = seg(b, beat + stays, until);
            home = i + 1 >= stops.len() && u >= 1.0;
            let on = if i + 1 < stops.len() { u } else { 0.2 * u + 0.8 * u * u };
            at = along(left, to, on);
            let to = angle(left, to);
            fx.streaks(up(off(at, to, -0.9, 0.0), h), to, 3.0 * bump(u), 0.9, WHITE, 0.8);
        }
    }
    // the string, and where it has wound itself round somebody
    if !home {
        let mut string = vec![me(line.first().copied().unwrap_or(at))];
        string.extend(line);
        string.push(at);
        // (it swings: a straight white line would be a stick)
        let (p, q) = (string[0], string[1]);
        let swing = 0.035 * dist(p, q) * (1.0 + 0.5 * sin(s.t * 21.0));
        let mut thread: Vec<P> = (0..14)
            .map(|i| f64::from(i) / 14.0)
            .map(|u| {
                off(
                    along(p, q, u),
                    angle(p, q),
                    0.0,
                    -d * swing * (bump(u) + 0.35 * sin(3.0 * TAU * u)),
                )
            })
            .collect();
        thread.extend(&string[1..]);
        let thread: Vec<(P, f64)> = thread.into_iter().map(|p| (p, 0.05)).collect();
        fx.band(MID + 0.5, thread, WHITE, 0.9, true, 1.0);
        // (a loop at its other end, on the ball that plays with it)
        fx.ring3(up(string[0], MID + 0.5), 0.2, 0.1, WHITE, 1.0);
        halves(fx, up(at, h), YOYO, side * 21.0 * s.now, -d);
    }
    // and with one pull whoever was wound up is a top
    for ((beat, c, hit), (_, stays, ..)) in stops.iter().zip(&rounds) {
        let since = s.since(beat + stays);
        let Some(hit) = hit.filter(|h| since >= 0.0 && !h.popped && !h.shielded) else {
            continue;
        };
        let u = seg(since, 0.0, 1.5 * s.beat);
        let ends = 1.0 - eio(s.on(3.1, 3.5));
        // (fast and upright at first; then it reels, wider and slower)
        let reel = 0.5 * eio(seg(u, 0.1, 0.9)) * ends;
        let slow = lerp(13.0, 7.0, u) * since;
        fx.pose(
            hit.ball,
            Pose {
                off: polar((0.0, 0.0), -side * slow, reel),
                roll: -side * (2160.0 * eo(u) - 14.0 * sin(slow) * reel),
                lift: 0.5 * bump(seg(since, 0.0, 0.3)),
                ..Pose::REST
            },
        );
        for j in 0..3 {
            let a = -side * (20.0 * since + f64::from(j) * TAU / 3.0);
            let k = 1.0 - seg(u, 0.35, 0.8);
            fx.arc3(
                up(*c, MID + 0.3),
                1.45,
                a,
                a + 1.2,
                0.26 * k,
                if j == 0 { LOLLY } else { WHITE },
                k,
            );
            let shown = pop(seg(u, 0.45, 0.65)) * ends;
            let a = 5.0 * since + f64::from(j) * TAU / 3.0;
            let head = (c.0 + 1.15 * cos(a), c.1 - 1.15 + 0.34 * sin(a));
            if shown > 0.05 {
                let mut t = Tool::new(Place::facing(up(head, MID + 0.9 + 0.3 * sin(a)), a));
                t.slab(&jagged((0.0, 0.0), 0.42 * shown, 5, 0.45, 0.0, 0.0, 1), hex(0xffe23a));
                fx.tool(t);
            }
        }
    }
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
        // (over the record, which covers the shared one)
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
    if let Some(b) = combed(s) {
        hairdo(fx, s, b, other);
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

/// The pencil: it drops into the free reel, and winds; at the end it is flicked away ([`hairdo`] has it then, if there is
/// anybody to wear it).
fn pencil(fx: &mut Fx, s: &Strike, reel: P, turns: f64) {
    let come = seg(s.b, -3.5, -3.0);
    let fly = seg(s.age, 0.35 * s.beat, 0.35 * s.beat + 0.8);
    // (it is off to be a hairpin)
    let wanted = fly > 0.0 && combed(s).is_some();
    if come <= 0.0 || fly >= 1.0 || wanted {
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
    stick(fx, p, q, h);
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

/// The pencil itself, from its point at `p` to its rubber at `q`.
fn stick(fx: &mut Fx, p: P, q: P, h: f64) {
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
}

/// The one who gets its hair done: the first that is hit, still stands and has no dome over it.
fn combed(s: &Strike) -> Option<&Blow> {
    s.blows.iter().find(|b| b.landed() && !b.shielded && !b.popped)
}

/// When the tape has wound itself up on the enemy's head, when the pencil sticks in it, and when it comes undone, in beats
/// after the hit.
const BUN: f64 = 0.75;
const PINNED: f64 = 1.3;
const UNDONE: f64 = 3.1;

/// Where the bun sits on the head of the one at `c`.
fn bun_at(c: P) -> P {
    (c.0 - 0.42, c.1 - 1.36)
}

/// The tape on its head: a bun, two curls before its ears; and the pencil that came flying from the reel at `reel`, right
/// through it.
fn hairdo(fx: &mut Fx, s: &Strike, b: &Blow, reel: P) {
    let n = b.age / s.beat;
    if !(0.0..UNDONE + 0.5).contains(&n) {
        return;
    }
    let off_ = ei(seg(n, UNDONE, UNDONE + 0.4));
    let k = pop(seg(n, BUN - 0.35, BUN)) * (1.0 - off_);
    let jolt = ring((n - PINNED) * s.beat, 3.2, 0.45);
    // it turns its head to one side and to the other, as before a glass
    let shows = f64::from(u8::from(n > PINNED + 0.25)) * (1.0 - seg(n, UNDONE - 0.3, UNDONE));
    let turn_ = 13.0 * shows * sin(PI * (n - PINNED - 0.25));
    fx.pose(
        b.ball,
        Pose {
            roll: 1080.0 * eo(seg(n, 0.0, 1.0)) + turn_,
            off: (0.1 * jolt, -0.1 * jolt.abs()),
            squash: -0.12 * fade((n - PINNED) * s.beat, 0.16),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    let nod = turn_.to_radians();
    let c = (b.at.0 + 0.1 * jolt, b.at.1 - 0.1 * jolt.abs());
    let bun = bun_at(c);
    let bun = (bun.0 + 1.3 * sin(nod), bun.1 + 0.12 * jolt);
    // the pencil, end over end over the page, and then under the bun's loops
    let fly = seg(n, 0.35, PINNED);
    let pin = 0.42;
    let (mid, an, h) = if fly < 1.0 {
        let u = lerp(fly, eo(fly), 0.3);
        let p = along(reel, bun, u);
        (
            (p.0, p.1 - 3.4 * bump(u)),
            PI - pin + s.dir() * 2.5 * TAU * (1.0 - u),
            MID + 2.0 + 3.5 * bump(u),
        )
    } else {
        let falls = seg(n, UNDONE, UNDONE + 0.45);
        let at = (
            bun.0 - 1.4 * falls,
            bun.1 - 1.1 * bump(0.6 * falls) + 2.4 * falls * falls,
        );
        (at, PI - pin + nod + 0.06 * jolt - 5.0 * falls, MID + 0.45)
    };
    let half = 1.55 * (1.0 - ei(seg(n, UNDONE + 0.15, UNDONE + 0.45)));
    if half > 0.2 && n > 0.35 {
        stick(fx, polar(mid, an, half), polar(mid, an, -half), h);
    }
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::page(MID + 0.5));
    // hair over its head, from the one ear to the other, and a corkscrew curl before each
    let over = |from: f64, to: f64, r: f64| -> Vec<P> {
        (0..=14)
            .map(|i| polar(c, -PI / 2.0 + nod + lerp(from, to, f64::from(i) / 14.0), r))
            .collect()
    };
    for v in [-1.0, 1.0] {
        let ear = polar(c, -PI / 2.0 + nod + 1.18 * v, 1.06);
        let curl: Vec<P> = (0..=24)
            .map(|i| {
                let u = f64::from(i) / 24.0;
                (
                    ear.0 + v * 0.1 + 0.17 * sin(19.0 * u + 2.0 * jolt) * seg(u, 0.0, 0.2),
                    ear.1 + (0.95 + 0.12 * jolt) * u * k,
                )
            })
            .collect();
        t.taper(&curl, 0.12 * k, 0.09 * k, TAPE);
    }
    t.taper(&over(-1.22, 1.22, 0.93), 0.36 * k, 0.36 * k, TAPE);
    for r in [0.78, 1.0] {
        t.taper(&over(-1.12, 1.12, r), 0.035 * k, 0.035 * k, hex(0xb27a50))
            .flat();
    }
    // the bun: it is wound, one sees the spiral
    t.dot(bun, 0.7 * k, TAPE);
    let wound: Vec<P> = (0..=44)
        .map(|i| {
            let u = f64::from(i) / 44.0;
            polar(bun, 0.6 + nod + 2.6 * TAU * u, (0.06 + 0.5 * u) * k)
        })
        .collect();
    t.taper(&wound, 0.05 * k, 0.06 * k, hex(0xd8a878)).flat();
    fx.tool(t);
    if n > PINNED && n < PINNED + 0.6 {
        fx.dust(bun, 1.0, seg(n, PINNED, PINNED + 0.5), s.seed + 21);
    }
    fx.scraps(
        up(bun, MID + 1.0),
        (n - UNDONE) * s.beat,
        0.6,
        9,
        5.5,
        TAPE,
        s.seed + 22,
    );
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
    let done = combed(s).is_some_and(|c| c.ball == b.ball && c.slot == b.slot);
    if done && b.age >= 0.0 {
        // it is torn off, and what is on the enemy winds itself up on its head
        let n = b.age / s.beat;
        let u = eio(seg(n, 0.15, BUN));
        if u < 1.0 {
            let to = bun_at(b.at);
            let c = along(b.at, to, u);
            let pts: Vec<(P, f64)> = line[(12.0 * seg(n, 0.0, 0.2)) as usize..]
                .iter()
                .map(|&p| {
                    let (a, r) = (angle(b.at, p), dist(b.at, p));
                    (polar(c, a + 14.0 * n, r * lerp(1.0, 0.42, u)), 0.13)
                })
                .collect();
            fx.band(MID + 0.3, pts, hue, 0.0, true, 1.0);
        }
        return;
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
