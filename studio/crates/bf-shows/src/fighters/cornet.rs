//! CORNET's show ([`Show`]): the comedian of an old variety stage, and its props. All four come from its Boxing moves (the
//! plunger, the cup, the bowler, the time that stops), played out as gags.
//!
//! - Ordinary, Plunger mute (straight, sticky): it goes wah, wah on its own bell with a red sink plunger, then throws it on
//!   a cord. THWOCK: it sticks to the enemy's glass and nods there for a bar, until a tug at the cord: POP. One time in three
//!   it comes handle first, looks about, and turns round before it strikes.
//! - LV2, WA-WA (shield): a sink plunger claps down on the head of every ball of its side, a helmet each, and all of them go
//!   wa, wa together. What strikes one is flung off by the rubber: BOING.
//! - LV3, DERBY HAT (trap): it tips its bowler politely and flicks it over the page, down over the enemy's eyes. A bar
//!   later a circus mallet folds hat and ball flat: BONK.
//! - LOW, STOP-TIME (freeze): it clicks a pocket watch. The page goes grey, a clock's face lies round the enemy; its double
//!   strolls round and hangs four cream pies in the air, at XII, III, VI and IX. Click: the clock runs again. The enemy
//!   ends as a cake with a cherry on it, and sits out its next turn.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    smooth,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, HIGH, Hit, INK, LOW, MID, On, P3, Place, Pose, Shot, Show, Strike, Tool, WHITE, Wear, Worn,
    colour, hex, jolt, land, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(plunger_mute).hit(Hit {
        star: 1.45,
        ..Hit::FULL
    }),
    lv2: Act::new(wa_wa).marks(prints).hit(Hit { star: 0.0, ..Hit::FULL }),
    lv3: Act::new(derby_hat).marks(flat_hat).hit(Hit {
        star: 0.0,
        dust: 1.6,
        ..Hit::FULL
    }),
    low: Act::new(stop_time).marks(crumbs).hit(Hit::NONE),
    wears: Some(worn),
};

const RUBBER: Col = hex(0xe03a3f);
const RUBBER_HI: Col = hex(0xff7f78);
const RUBBER_LO: Col = hex(0x7c1220);
const WOOD: Col = hex(0xd59a55);
const WOOD_LO: Col = hex(0x8a5528);
const CORD: Col = hex(0xf4e7c8);
const FELT: Col = hex(0x40354f);
const FELT_HI: Col = hex(0x7b6a92);
const ROSE: Col = hex(0xff7f9c);
const CREAM: Col = hex(0xfffaf2);
const PINK: Col = hex(0xffc4cf);
const CRUST: Col = hex(0xe09a3c);
const CHERRY: Col = hex(0xd9152f);
const TIN: Col = hex(0xb9c4d6);
const IVORY: Col = hex(0xfdf4dc);
/// What the paper's colour turns to while the time stands still.
const GREY: Col = hex(0x7d9be6);

// ---- The plunger

/// How long the plunger is from its cup's mouth to where it turns over in the air, and to its handle's end.
const HUB: f64 = 1.05;
const LONG: f64 = 2.95;

/// A sink plunger, its cup's mouth at `at` and pointing at `way`, `k` its size; `flat` how far its rubber is pressed (1
/// flat, below 0 pulled long), its handle's end bent `nod` to one side.
fn plunger(fx: &mut Fx, at: P3, way: f64, k: f64, flat: f64, nod: f64) {
    let (x, y) = (1.0 - 0.52 * flat, 1.0 + 0.24 * flat.max(-0.6));
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    let neck = -x;
    let stick = smooth(
        &[
            (neck + 0.2, 0.0),
            (neck - 0.25, 0.04 * nod),
            (neck - 1.1, 0.42 * nod),
            (neck - 1.95, 1.05 * nod),
        ],
        4,
    );
    t.taper(&stick, 0.17 * k, 0.2 * k, WOOD);
    t.dot(stick[stick.len() - 1], 0.25 * k, WOOD);
    let side = |s: f64| {
        [
            (0.02, 0.98),
            (-0.16, 1.0),
            (-0.3, 0.88),
            (-0.52, 0.74),
            (-0.76, 0.5),
            (-0.9, 0.3),
            (-1.12, 0.26),
        ]
        .map(|(a, b)| (a * x, s * b * y))
    };
    let mut cup = side(1.0).to_vec();
    cup.extend(side(-1.0).into_iter().rev());
    t.slab(&cup, RUBBER);
    // its rolled lip, the dark inside of it, the light on the rubber
    t.oval((0.0, 0.0), 0.17, 1.04 * y, RUBBER_HI);
    if flat < 0.3 {
        t.oval((0.05, 0.0), 0.1, 0.84 * y, RUBBER_LO).flat();
    }
    t.taper(
        &[(-0.3 * x, 0.56 * y), (-0.62 * x, 0.36 * y)],
        0.09 * k,
        0.05 * k,
        mix(RUBBER_HI, WHITE, 0.6),
    )
    .flat();
    fx.tool(t);
}

/// Where the end of the plunger's handle is, its cup's mouth at `at`.
fn grip(at: P, way: f64, k: f64, nod: f64) -> P {
    let up_ = if cos(way) >= 0.0 { -1.0 } else { 1.0 };
    off(at, way, -LONG * k, up_ * 1.05 * nod * k)
}

/// How big it is thrown.
const BIG: f64 = 1.12;

/// When a plunger that comes handle first nudges its enemy, of its way through the air: on the beat before the one.
const BOOP: f64 = 0.5;

/// Whether this turn's plunger comes handle first and has to turn round.
fn wrong_way(s: &Strike) -> bool {
    s.level.is_none() && rnd(s.seed, 3) < 0.36
}

/// How many beats before it lands it leaves.
fn leaves(s: &Strike) -> f64 {
    if wrong_way(s) { 2.0 } else { 1.25 }
}

fn plunger_mute(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    mute(fx, s, shot, -4.0);
    thrown(fx, s, shot);
}

/// The wind-up: the plunger goes on its own bell, on the beat shut and on the eighth open: wah, wah. Then it is drawn back.
fn mute(fx: &mut Fx, s: &Strike, shot: &Shot, from: f64) {
    let gone = shot.age + leaves(s) * s.beat;
    let in_ = pop(s.on(from, from + 0.3));
    if gone < 0.0 && in_ > 0.05 {
        let b = s.b;
        let wahs = [from + 0.5, if wrong_way(s) { from + 1.0 } else { from + 1.5 }];
        let open = (wahs.iter())
            .map(|&w| eo(seg(b, w, w + 0.16)) * (1.0 - ei(seg(b, w + 0.22, w + 0.5))))
            .fold(0.0, f64::max);
        let shut = [from, wahs[0] + 0.5, wahs[1] + 0.5]
            .map(|w| fade(s.since(w), 0.2))
            .into_iter()
            .fold(0.0, f64::max);
        // it leans back with it before it lets fly, trembling
        let back = eio(seg(gone, -0.55 * s.beat, -0.1));
        let lean = -0.42 * back;
        let tremble = 0.04 * back * sin(s.t * 70.0);
        let d = lerp(0.98, 1.7, open) + 0.5 * (1.0 - in_) + lean;
        let mouth = off(s.me, s.way, d, tremble);
        for w in wahs {
            let u = s.since(w) / (0.8 * s.beat);
            fx.blast(up(polar(s.me, s.way, 1.0), MID + 0.1), s.way, 3.4, 0.85, ROSE, u, 3);
        }
        plunger(
            fx,
            up(mouth, MID + 0.5),
            s.way + PI + 0.16 * open * sin(s.t * 26.0),
            BIG * in_,
            0.75 * shut + 0.35 * back - 0.25 * open,
            0.3 * open * sin(s.t * 26.0),
        );
        fx.pose(
            s.who,
            Pose {
                off: off((0.0, 0.0), s.way, lean, tremble),
                size: 1.0 + 0.10 * open,
                squash: -0.16 * shut - 0.1 * back,
                way: s.way,
                ..Pose::REST
            },
        );
    } else if gone >= 0.0 {
        // it goes after its throw, and back
        let swing = fade(gone, 0.4);
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), s.way, 0.4 * swing),
                squash: 0.16 * swing,
                way: s.way,
                ..Pose::REST
            },
        );
    }
}

/// The plunger in the air, on what it strikes, and home again on its cord.
fn thrown(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let long = leaves(s) * s.beat;
    let v = seg(shot.age, -long, 0.0);
    if v <= 0.0 {
        return;
    }
    let (touch, end) = shot.at(1.0);
    if shot.age < 0.0 {
        let (mouth, way, h) = if wrong_way(s) {
            // handle first: it nudges the enemy with its stick, and nothing happens. It looks to both sides, turns
            // round, and goes again
            let from = HUB * BIG;
            let stop = (shot.len - (LONG - HUB) * BIG).max(from);
            let come = ei(seg(v, 0.0, BOOP));
            let go = ei(seg(v, 0.86, 1.0));
            let bounce = 0.55 * eo(seg(v, BOOP, BOOP + 0.12));
            let on = lerp(lerp(from, stop, come) - bounce, shot.len - HUB * BIG, go);
            let (p, a) = shot.at(on / shot.len.max(0.1));
            let look = 0.55 * sin(TAU * seg(v, 0.5, 0.68)) * bump(seg(v, 0.48, 0.70));
            let turned = pop(seg(v, 0.68, 0.84));
            let way = a + PI * (1.0 - turned) + look;
            if let Some(b) = s.blows.first() {
                let nudge = ring(shot.age + long * (1.0 - BOOP), 4.0, 0.4);
                fx.pose(
                    b.ball,
                    Pose {
                        off: polar((0.0, 0.0), a, 0.24 * nudge),
                        roll: 16.0 * nudge,
                        ..Pose::REST
                    },
                );
            }
            (polar(p, way, HUB * BIG), way, MID + 1.0 + 1.0 * bump(seg(v, 0.5, 0.95)))
        } else {
            // end over end, to arrive cup first
            let (p, a) = shot.at(lerp(v, v * v, 0.3));
            let way = a + 3.0 * PI * (1.0 - v);
            let hub = off(p, a, lerp(1.0, -1.0, v) * HUB * BIG, 0.0);
            (polar(hub, way, HUB * BIG), way, MID + 0.6 + 2.4 * bump(v))
        };
        cord(fx, s, shot, grip(mouth, way, BIG, 0.0), 1.0 - 0.6 * v);
        if !wrong_way(s) || v > 0.86 {
            let a = shot.at(v).1;
            fx.streaks(up(off(mouth, a, -2.2, 0.0), MID), a, 3.0, 0.9, WHITE, 0.9);
        }
        plunger(fx, up(mouth, h), way, BIG, -0.12, 0.0);
        fx.pool(mouth, 2.0, ROSE, 0.4);
        return;
    }
    let blow = s.blows.first();
    let stays = shot.on == On::Ball && s.given.iter().any(|g| g.what == Wear::Left);
    if !stays {
        drop_off(fx, s, shot, touch, end);
        return;
    }
    // it sticks: pressed flat, its handle whipping from side to side, then nodding on every beat
    let nods = [1.0, 2.0, 3.0]
        .map(|b| 0.4 * ring(s.since(b), 4.5, 0.5))
        .into_iter()
        .sum::<f64>();
    let whip = 1.15 * ring(s.now, 6.5, 0.9) + nods;
    // the ball tries to shake it off
    let shake = [1.5, 2.0, 2.5]
        .map(|b| ring(s.since(b), 6.0, 0.32))
        .into_iter()
        .sum::<f64>();
    let tug = eio(s.on(3.35, 3.9)) * (1.0 - s.on(4.0, 4.06));
    let home = ei(s.on(4.0, 4.42));
    if home >= 1.0 {
        return;
    }
    let knocked = blow.map_or((0.0, 0.0), |b| jolt(b, 1.0).off);
    let at = off(touch, end, -0.62 * tug, 0.2 * shake);
    let at = (at.0 + knocked.0, at.1 + knocked.1);
    if home > 0.0 {
        // POP: home along its cord, end over end
        fx.solid = 1.0;
        let (p, a) = shot.at((1.0 - home) * 0.93);
        let k = BIG * (1.0 - 0.75 * ei(seg(home, 0.6, 1.0)));
        cord(fx, s, shot, p, 0.0);
        plunger(
            fx,
            up(p, MID + 0.8 + 1.5 * bump(home)),
            a + TAU * 1.5 * home,
            k,
            -0.3,
            0.0,
        );
        return;
    }
    cord(fx, s, shot, grip(at, end, BIG, whip), 1.0 - tug);
    if tug > 0.02 {
        // the glass comes with the cup, as chewing gum does
        let glass = mix(blow.map_or(WHITE, |b| b.glass), WHITE, 0.3);
        let (long, waist) = (0.3 + 0.7 * tug, 0.74 - 0.36 * tug);
        let side = |k: f64| {
            [
                (-0.1, 0.84),
                (0.3 * long, 0.5 * (waist + 0.72)),
                (0.55 * long, waist),
                (0.9 * long, waist + 0.12),
                (long + 0.12, 0.72),
                (long + 0.34, 0.5),
                (long + 0.42, 0.0),
            ]
            .map(|(x, y)| (x, k * y))
        };
        let mut gum = smooth(&side(1.0), 4);
        gum.extend(smooth(&side(-1.0), 4).into_iter().rev());
        let mut t = Tool::new(Place::along(up(at, MID + 0.3), end));
        t.slab(&gum, glass);
        t.taper(&smooth(&side(0.5)[1..4], 4), 0.08, 0.08, WHITE).flat();
        fx.tool(t);
    }
    fx.pose(
        s.blows.first().map_or(s.who, |b| b.ball),
        Pose {
            off: off((0.0, 0.0), end, -0.26 * tug, 0.2 * shake),
            squash: 0.24 * tug,
            way: end,
            roll: 9.0 * shake,
            ..Pose::REST
        },
    );
    let flat = 0.3 + 0.7 * fade(s.age, 0.16) - 0.75 * tug + 0.1 * ring(s.now, 6.0, 0.5);
    plunger(fx, up(at, MID + 0.5), end, BIG, flat, whip * (1.0 - tug));
}

/// It could not stick (a dome, a note, a ball that burst, the bare page): it falls off and is reeled in over the page.
fn drop_off(fx: &mut Fx, s: &Strike, shot: &Shot, touch: P, end: f64) {
    let fall = seg(shot.age, 0.18, 0.5);
    let reel = eio(s.on(1.2, 2.9));
    if reel >= 1.0 {
        return;
    }
    let side = if rnd(s.seed, 5) > 0.5 { 1.0 } else { -1.0 };
    let lies = off(touch, end, -0.9 * eo(fall), 0.7 * side * fall);
    let (p, a) = shot.at((1.0 - reel) * 0.95);
    let at = if reel > 0.0 {
        along(lies, p, eo(reel * 4.0))
    } else {
        lies
    };
    let way = lerp(end, a, reel) + side * 0.7 * fall * (1.0 - reel) + 0.25 * sin(reel * 40.0) * bump(reel);
    let h = lerp(MID + 0.5, 0.5, fall) + 1.6 * bump(fall) + 0.35 * bump((reel * 5.0).fract()) * seg(reel, 0.0, 0.1);
    let flat = 0.9 * fade(shot.age, 0.2);
    let whip = 0.8 * ring(s.now, 6.5, 0.8);
    let k = BIG * (1.0 - 0.6 * ei(seg(reel, 0.8, 1.0)));
    cord(
        fx,
        s,
        shot,
        grip(at, way, k, whip),
        (1.0 - reel) * (1.0 - s.on(0.8, 1.2)),
    );
    plunger(fx, up(at, h), way, k, flat, whip);
}

/// The cord from the shooter to the plunger's handle at `to`, hanging by `slack`: taut at 0.
fn cord(fx: &mut Fx, s: &Strike, shot: &Shot, to: P, slack: f64) {
    let from = polar(s.me, shot.at(0.0).1, 0.95);
    let (l, a) = (dist(from, to), bf_picture::page::strike::geom::angle(from, to));
    let n = (l / 0.45).ceil().clamp(4.0, 40.0) as u32;
    let wild = slack * (0.12 * l).min(0.9);
    let pts: Vec<(P, f64)> = (0..=n)
        .map(|i| {
            let u = f64::from(i) / f64::from(n);
            let bend = bump(u) * wild * (0.75 * sin(u * 7.0 + 0.8) + 0.45 * sin(u * 13.0 + 6.0 * s.t * slack));
            (off(from, a, l * u, bend), 0.085)
        })
        .collect();
    fx.pipe(LOW, &pts, CORD, 0.0);
}

// ---- WA-WA: a plunger on every head

/// How far over the ball's middle the helmet's lip sits.
const BROW: f64 = 0.6;

/// A plunger worn as a helmet on the ball at `c`: lifted by `lift`, tilted, its rubber pressed by `flat`, its handle bent
/// by `nod`.
fn helmet(fx: &mut Fx, c: P, h: f64, lift: f64, tilt: f64, flat: f64, nod: f64) {
    let base = (c.0 + 0.5 * sin(tilt), c.1 - BROW - lift + 0.25 * flat);
    helm(fx, up(base, h), tilt, 1.0, flat, nod);
}

/// The helmet itself, the middle of its lip at `at`, turned by `roll`.
fn helm(fx: &mut Fx, at: P3, roll: f64, k: f64, flat: f64, nod: f64) {
    let (x, y) = (1.0 + 0.22 * flat, 1.0 - 0.5 * flat);
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let top = 1.12 * y;
    let stick = smooth(
        &[
            (0.0, top - 0.1),
            (0.05 * nod, top + 0.4),
            (0.4 * nod, top + 0.85),
            (0.9 * nod, top + 1.25),
        ],
        4,
    );
    t.taper(&stick, 0.17 * k, 0.2 * k, WOOD);
    t.dot(stick[stick.len() - 1], 0.25 * k, WOOD);
    let side = |s: f64| {
        [
            (1.13, -0.02),
            (1.1, 0.2),
            (0.96, 0.5),
            (0.7, 0.78),
            (0.38, 0.95),
            (0.26, 1.02),
            (0.25, 1.2),
        ]
        .map(|(a, b)| (s * a * x, b * y))
    };
    let mut cup = side(1.0).to_vec();
    cup.extend(side(-1.0).into_iter().rev());
    // (its lip runs round in front of the face)
    cup.extend([(-0.8 * x, -0.14), (0.0, -0.22), (0.8 * x, -0.14)]);
    t.slab(&cup, RUBBER);
    let lip = smooth(
        &[
            (-1.13 * x, 0.02),
            (-0.8 * x, -0.13),
            (0.0, -0.21),
            (0.8 * x, -0.13),
            (1.13 * x, 0.02),
        ],
        4,
    );
    t.taper(&lip, 0.15 * k, 0.15 * k, RUBBER_HI);
    t.taper(
        &smooth(&[(-0.74 * x, 0.3 * y), (-0.58 * x, 0.56 * y), (-0.34 * x, 0.74 * y)], 3),
        0.09 * k,
        0.05 * k,
        mix(RUBBER_HI, WHITE, 0.6),
    )
    .flat();
    fx.tool(t);
}

/// The beats all of them go "wa" on, together.
const WAS: [f64; 3] = [-2.0, -1.5, -0.5];

fn wa_wa(fx: &mut Fx, s: &Strike) {
    // (the star is its own: the shared one of a special comes with a frame of ink, and the page must not flash)
    for b in &s.blows {
        // (on a dome it stands on the dome, in ice)
        let (at, col) = if b.shielded {
            (polar(b.at, b.way + PI, 1.8), hex(0xa8e2ff))
        } else {
            (b.rim, colour(s, b, None))
        };
        fx.star(up(at, LOW), 1.35, col, b.now, s.seed + 70 + b.i as u64);
    }
    let domes = || s.given.iter().filter(|g| g.what == Wear::Shield);
    let wa = WAS
        .map(|b| eo(seg(s.b, b, b + 0.12)) * (1.0 - ei(seg(s.b, b + 0.18, b + 0.42))))
        .into_iter()
        .fold(0.0, f64::max);
    for (j, g) in domes().enumerate() {
        let seed = s.seed + 40 * j as u64;
        if g.age >= 0.0 {
            // the last clap: they are shut
            fx.shock(g.at, 2.6, seg(g.age, 0.0, 0.34), ROSE);
            continue;
        }
        // one after another it claps down on every head, an eighth apart
        let from = -4.0 + 0.5 * (j % 4) as f64;
        let u = s.on(from, from + 0.4);
        if u <= 0.0 {
            continue;
        }
        let since = s.since(from + 0.4);
        let (pressed, wobble) = (fade(since, 0.16), ring(since, 5.0, 0.6));
        let tilt = 0.10 * if j % 2 == 0 { 1.0 } else { -1.0 } + 0.10 * wobble;
        let h = MID + 0.7 + HIGH * (1.0 - ei(u));
        let fall = 1.9 * (1.0 - ei(u));
        helmet(
            fx,
            g.at,
            h,
            fall + 0.62 * wa,
            tilt * (1.0 - wa),
            0.8 * pressed - 0.12 * wa,
            wobble + 0.35 * wa * sin(s.t * 30.0),
        );
        fx.pose(
            g.ball,
            Pose {
                off: (0.0, 0.16 * pressed),
                squash: -0.26 * pressed + 0.1 * wa,
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        fx.dust(g.at, 1.5, seg(since, 0.0, 0.42), seed);
        // the sound comes out under the lip to both sides
        for b in WAS {
            let u = s.since(b) / 0.34;
            if (0.0..1.0).contains(&u) && b > from + 0.4 {
                for (a, side) in [(0.35, 1.0), (PI - 0.35, -1.0)] {
                    let q = up((g.at.0 + 0.5 * side, g.at.1 - 0.1), MID + 0.3);
                    fx.arc3(
                        q,
                        0.9 + 1.3 * eo(u),
                        a - 0.5,
                        a + 0.5,
                        0.26 * (1.0 - 0.6 * u),
                        ROSE,
                        (1.0 - u) * 1.6,
                    );
                }
            }
        }
    }
    let Some(shot) = s.shots.first() else { return };
    mute(fx, s, shot, -2.0);
    thrown(fx, s, shot);
}

/// The helmet for as long as it is worn, and as the blow that comes is flung off by it.
fn worn_helmet(fx: &mut Fx, w: &Worn) {
    let lean = 0.10 * if w.ball.is_multiple_of(2) { 1.0 } else { -1.0 };
    let Some(gone) = w.ended else {
        // it breathes with the beat
        let since = (w.b - w.b.floor()) * w.beat;
        let clap = fade(w.age, 0.2);
        let lift = 0.16 * bump(seg(since, 0.0, 0.3)) * seg(w.age, 0.3, 0.6);
        helmet(
            fx,
            w.at,
            MID + 0.7,
            lift,
            lean + 0.05 * sin(w.t * 2.6 + w.ball as f64),
            0.6 * clap + 0.1 * ring(w.age, 6.0, 0.5),
            0.5 * ring(w.age, 5.0, 0.7) + 0.25 * ring(since, 5.0, 0.4),
        );
        return;
    };
    // BOING: pressed flat by the blow it stands straight up again and jumps off, end over end
    let way = w.blow.unwrap_or(0.4);
    let flat = fade(gone, 0.14) - 0.6 * ring(gone - 0.05, 5.0, 0.3);
    let fly = seg(gone, 0.14, 0.85);
    let again = seg(gone, 0.85, 1.05);
    let left = 1.0 - ei(seg(gone, 1.02, 1.2));
    let side = if cos(way) >= 0.0 { 1.0 } else { -1.0 };
    let base = (w.at.0, w.at.1 - BROW);
    let at = (
        base.0 + side * (2.9 * eo(fly) + 0.3 * again),
        base.1 + 1.3 * fly - 2.4 * bump(fly) - 0.25 * bump(again),
    );
    let roll = side * (1.45 * TAU * fly) + lean * (1.0 - fly);
    let h = MID + 0.7 + 3.0 * bump(fly) - 1.9 * fly;
    helm(
        fx,
        up(at, h),
        roll,
        left,
        flat * (1.0 - fly),
        1.2 * ring(gone, 7.0, 0.9),
    );
    if fly < 0.6 {
        for (i, r) in [1.5, 2.1].into_iter().enumerate() {
            let a = 0.9 * (1.0 - fly / 0.6);
            for s in [0.0, PI] {
                fx.arc3(
                    up(w.at, MID + 0.4),
                    r + 0.4 * fly,
                    s - 0.5,
                    s + 0.5,
                    0.2,
                    WHITE,
                    a - 0.2 * i as f64,
                );
            }
        }
    }
}

/// What the helmets leave: the ring a wet plunger prints, round each ball.
fn prints(fx: &mut Fx, s: &Strike) {
    for (j, g) in s.given.iter().enumerate().filter(|(_, g)| g.what == Wear::Shield) {
        let a = seg(g.age, 0.0, 0.3);
        if a <= 0.0 || !fx.seen(g.at, 2.0) {
            continue;
        }
        let mut pen = fx.stain();
        for i in 0..7u64 {
            let seed = s.seed + 10 * j as u64;
            let a0 = i as f64 * TAU / 7.0 + 0.3 * rnd(seed, i);
            pen.arc(
                g.at,
                1.36,
                0.13,
                a0,
                a0 + 0.5 + 0.35 * rnd(seed, 20 + i),
                hex(0xd2b7a0),
                0.7 * a,
            );
        }
    }
}

// ---- DERBY HAT: a bowler over the eyes, and a bar later a mallet

/// How big the bowler is on the enemy, and how far over the ball's middle its brim sits there.
const WIDE: f64 = 1.16;
const SEAT: f64 = 0.52;

/// A bowler hat, the middle of its brim at `at`, turned by `roll`, `k` its size, `tall` its crown's height (1 whole), its
/// ribbon's bow turned `round` to where it is seen.
fn bowler(fx: &mut Fx, at: P3, roll: f64, k: f64, tall: f64, round: f64) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let brim = smooth(
        &[
            (-1.55, 0.3),
            (-1.42, 0.06),
            (-0.9, -0.1),
            (0.0, -0.18),
            (0.9, -0.1),
            (1.42, 0.06),
            (1.55, 0.3),
        ],
        4,
    );
    let half = [
        (0.95, -0.06),
        (1.0, 0.3),
        (0.96, 0.66),
        (0.8, 1.0),
        (0.5, 1.24),
        (0.0, 1.32),
    ];
    let mut crown: Vec<P> = half.iter().map(|p| (p.0, p.1 * tall)).collect();
    crown.extend(half.iter().rev().skip(1).map(|p| (-p.0, p.1 * tall)));
    t.slab(&smooth(&crown, 3), FELT);
    // the ribbon with its bow, the light on the felt
    let band = |y: f64| (y * tall.max(0.55), 0.985);
    let ((y0, w), (y1, _)) = (band(0.06), band(0.44));
    t.slab(
        &[
            (-w, y0),
            (-0.5, y0 - 0.1),
            (0.5, y0 - 0.1),
            (w, y0),
            (w, y1),
            (0.5, y1 - 0.08),
            (-0.5, y1 - 0.08),
            (-w, y1),
        ],
        ROSE,
    );
    let (bx, near) = (0.86 * sin(round), cos(round));
    if near > 0.0 {
        let y = 0.5 * (y0 + y1) - 0.06;
        let n = 0.45 + 0.55 * near;
        t.slab(
            &[(bx, y), (bx - 0.36 * n, y + 0.3), (bx - 0.36 * n, y - 0.24)],
            mix(ROSE, WHITE, 0.45),
        );
        t.slab(
            &[(bx, y), (bx + 0.36 * n, y + 0.3), (bx + 0.36 * n, y - 0.24)],
            mix(ROSE, WHITE, 0.45),
        );
        t.dot((bx, y), 0.13 * k, ROSE);
    }
    if tall > 0.7 {
        t.taper(
            &smooth(&[(-0.72, 0.66), (-0.56, 0.94), (-0.24, 1.12)], 3),
            0.09 * k,
            0.05 * k,
            FELT_HI,
        )
        .flat();
    }
    t.taper(&brim, 0.17 * k, 0.17 * k, FELT);
    t.taper(&brim[3..13], 0.05 * k, 0.04 * k, FELT_HI).flat();
    fx.tool(t);
}

fn derby_hat(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let brow = |c: P| (c.0, c.1 - SEAT);
    let (touch, end) = shot.at(1.0);
    let on_ball = matches!(shot.on, On::Ball | On::Dome);
    let to = if on_ball { off(touch, end, 1.0, 0.0) } else { touch };
    let long = 1.5 * s.beat;
    let v = seg(shot.age, -long, 0.0);
    if v <= 0.0 {
        // it drops on its own head, is tipped with a bow, and taken off
        let u = s.on(-4.0, -3.6);
        let since = s.since(-3.6);
        let tip = bump(s.on(-3.0, -2.2));
        let off_ = eio(s.on(-2.0, -1.55));
        let me = brow(s.me);
        let at = (
            me.0 + s.dir() * (0.55 * tip - 0.5 * off_),
            me.1 - 2.0 * (1.0 - ei(u)) - 0.95 * tip - 0.5 * off_,
        );
        let roll = s.dir() * (0.55 * tip - 0.6 * off_) + 0.10 * ring(since, 4.0, 0.5);
        let h = MID + 0.7 + HIGH * (1.0 - ei(u));
        bowler(
            fx,
            up(at, h),
            roll,
            1.0,
            1.0 - 0.22 * fade(since, 0.16),
            0.4 * s.dir() + 7.0 * off_,
        );
        fx.dust(s.me, 1.4, seg(since, 0.0, 0.4), s.seed);
        fx.pose(
            s.who,
            Pose {
                off: (-0.2 * s.dir() * off_, 0.14 * fade(since, 0.16)),
                squash: -0.2 * fade(since, 0.16) - 0.10 * tip,
                way: PI / 2.0,
                roll: s.dir() * (16.0 * tip - 14.0 * off_),
                ..Pose::REST
            },
        );
        return;
    }
    if shot.age < 0.0 {
        // spinning flat, on a bow over the page; over the enemy's head it stops for a moment, and drops
        let fly = eio(seg(v, 0.0, 0.8));
        let from = (s.me.0 - 0.5 * s.dir(), s.me.1 - SEAT - 0.5);
        let over = (to.0, to.1 - 2.7);
        let mid = along(from, over, 0.5);
        let path = curve(from, (mid.0, mid.1 - 2.6), over, 24);
        let i = (fly * 24.0).min(23.999);
        let p = along(path[i as usize], path[i as usize + 1], i.fract());
        let fall = ei(seg(v, 0.82, 1.0));
        let at = (p.0, lerp(p.1, to.1 - if on_ball { SEAT } else { 0.0 }, fall));
        let spin = 26.0 * v * (1.0 - 0.3 * v);
        let tail: Vec<P> = path[..=i as usize].iter().rev().take(9).rev().copied().collect();
        if fall <= 0.0 {
            fx.trail(MID, &tail, 1.1, ROSE, 0.6);
        }
        bowler(
            fx,
            up(at, MID + 0.8 + 3.0 * bump(v) + 1.2 * (1.0 - fall) * v),
            -0.3 * s.dir() * bump(fly) + 0.1 * sin(spin),
            lerp(1.0, WIDE, v),
            1.0,
            spin,
        );
        if on_ball {
            fx.paper().oval(to, 1.9 * v, 1.9 * v, 0.0, INK, 0.16 * v);
        }
        return;
    }
    fx.pose(
        s.who,
        Pose {
            squash: 0.1 * fade(shot.age, 0.3),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    let stays = s.given.iter().any(|g| g.what == Wear::Left);
    if stays {
        // (what is worn draws it from now on)
        return;
    }
    // nobody under it: it bounces once, and lies there rocking on its brim
    let age = shot.age;
    let side = if rnd(s.seed, 6) > 0.5 { 1.0 } else { -1.0 };
    let fly = seg(age, 0.05, 0.6);
    let far = if on_ball { 2.7 } else { 0.9 };
    let at = off(
        (to.0, to.1 - if on_ball { SEAT } else { 0.0 }),
        end,
        far * eo(fly) * 0.5,
        side * far * fly,
    );
    let rock = ring(age - 0.6, 2.4, 1.4);
    bowler(
        fx,
        up(at, 0.6 + 3.2 * bump(fly) + 1.4 * (1.0 - fly)),
        side * TAU * fly + 0.35 * rock,
        WIDE,
        1.0 - 0.2 * fade(age, 0.14),
        0.6,
    );
    fx.dust(at, 1.4, seg(age, 0.6, 1.0), s.seed + 4);
}

/// The mallet, its handle's end at `at` and pointing at `an`, its head `LEVER` away.
const LEVER: f64 = 3.0;

fn mallet(fx: &mut Fx, at: P3, an: f64, k: f64) {
    let mut t = Tool::new(Place::facing(at, an).scaled(k, k));
    t.rod((0.0, 0.0), (LEVER, 0.0), 0.2 * k, WOOD_LO);
    t.bar(LEVER - 0.86, -1.12, LEVER + 0.86, 1.12, WOOD);
    for y in [-0.78, 0.78] {
        t.bar(LEVER - 0.9, y - 0.17, LEVER + 0.9, y + 0.17, ROSE);
    }
    for (x, w) in [(-0.4, 0.05), (0.1, 0.04), (0.5, 0.05)] {
        t.bar(LEVER + x - w, -0.55, LEVER + x + w, 0.5, WOOD_LO).flat();
    }
    fx.tool(t);
}

/// The bowler on its enemy: too big, down over the eyes, and somebody is in there. Then the mallet.
fn worn_hat(fx: &mut Fx, w: &Worn) {
    let c = w.at;
    // where the mallet swings from
    let hinge = (c.0 + LEVER, c.1 - 1.86);
    let Some(gone) = w.ended else {
        let clap = fade(w.age, 0.16);
        let since = (w.b - w.b.floor()) * w.beat;
        // it hops on every beat, the hat a little later than who wears it
        let calm = seg(w.b, 0.6, 1.0) * (1.0 - seg(w.b, 3.4, 3.8));
        let (hop, late) = (
            0.42 * calm * bump(seg(since, 0.0, 0.22)),
            0.52 * calm * bump(seg(since, 0.05, 0.32)),
        );
        let peek = 0.22 * bump(seg(w.b, 2.4, 3.3));
        bowler(
            fx,
            up((c.0, c.1 - SEAT - late - peek + 0.24 * clap), MID + 0.8),
            0.06 * sin(w.t * 5.0) * calm + 0.16 * ring(w.age, 3.0, 0.8),
            WIDE,
            1.0 - 0.3 * clap + 0.06 * ring(w.age, 6.0, 0.5),
            0.5,
        );
        fx.pose(
            w.ball,
            Pose {
                off: (0.0, -hop),
                lift: hop,
                squash: -0.12 * fade(since - 0.22, 0.12) * calm,
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        // the mallet comes up behind it, a little back on every eighth, and holds its breath
        let in_ = pop(seg(w.b, 2.5, 2.9));
        if in_ > 0.02 {
            let back = 0.5 * eo(seg(w.b, 3.0, 3.2)) + 0.45 * eo(seg(w.b, 3.5, 3.7));
            let swing = ei(seg(w.b, 3.8, 4.0));
            let an = PI + lerp(0.62 + back, 0.0, swing);
            mallet(fx, up(hinge, MID + 1.0 + 2.6 * (1.0 - swing)), an, in_);
            if swing > 0.0 {
                smear(fx, hinge, an, 1.0);
            }
        }
        return;
    };
    // BONK: both flat, the hat in folds like an accordion; it springs up, jumps off and lies there
    let press = 1.0 - eo(seg(gone, 0.06, 0.2));
    let spring = ring(gone - 0.08, 3.6, 0.6);
    let up_ = seg(gone, 0.3, 0.86);
    let lies = 1.0 - ei(seg(gone, 1.05, 1.2));
    fx.pose(
        w.ball,
        Pose {
            off: (0.0, 0.34 * press),
            squash: -0.42 * press + 0.24 * spring,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    let at = (
        c.0 - 2.6 * eo(up_),
        c.1 - SEAT + 0.42 * press - 0.4 * spring.max(0.0) - 2.2 * bump(up_) + 1.5 * up_,
    );
    folded(
        fx,
        up(at, MID + 0.8 - 1.6 * up_ + 2.4 * bump(up_)),
        -0.35 * up_ - 0.2 * ring(gone - 0.86, 3.0, 0.4),
        WIDE,
        0.25 + 0.75 * (1.0 - press) + 0.4 * spring * (1.0 - up_),
        lies,
    );
    let leave = ei(seg(gone, 0.16, 0.5));
    if leave < 1.0 {
        let an = PI + 0.16 * bump(seg(gone, 0.0, 0.16)) + 1.1 * leave;
        mallet(fx, up(hinge, MID + 1.0 + 4.0 * leave), an, 1.0 - 0.5 * leave);
        smear(fx, hinge, PI, fade(gone, 0.14));
    }
    fx.star(up((c.0, c.1 - 0.6), LOW), 3.0, hex(0xffb03a), gone, w.seed);
    // the stars it sees
    for i in 0..5 {
        let u = seg(gone, 0.1, 1.15);
        if u > 0.0 && u < 1.0 {
            let a = f64::from(i) * TAU / 5.0 + 5.0 * gone;
            let p = (c.0 + 1.5 * cos(a), c.1 - 1.2 + 0.45 * sin(a));
            star5(
                fx,
                up(p, MID + if sin(a) > 0.0 { 1.0 } else { 0.1 }),
                0.36 * bump(0.12 + 0.88 * u).sqrt(),
                a,
            );
        }
    }
}

/// The arc a swung mallet leaves behind its head.
fn smear(fx: &mut Fx, hinge: P, an: f64, a: f64) {
    for (r, w) in [(LEVER + 0.5, 0.42), (LEVER - 0.5, 0.3)] {
        fx.blade(up(hinge, MID + 0.6), r, an + 1.0, an + 0.05, w, WHITE, 0.95 * a);
    }
}

/// A little five-pointed star.
fn star5(fx: &mut Fx, at: P3, r: f64, roll: f64) {
    let pts: Vec<P> = (0..10)
        .map(|i| {
            let k = if i % 2 == 0 { 1.0 } else { 0.48 };
            polar((0.0, 0.0), f64::from(i) * TAU / 10.0, r * k)
        })
        .collect();
    let mut t = Tool::new(Place::facing(at, roll));
    t.slab(&pts, hex(0xffe169));
    fx.tool(t);
}

/// The bowler folded like an accordion, `open` how far it has sprung up again.
fn folded(fx: &mut Fx, at: P3, roll: f64, k: f64, open: f64, left: f64) {
    if left <= 0.02 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k * left, k * left));
    let step = 0.1 + 0.16 * open;
    for i in 0..4 {
        let y = 0.06 + step * f64::from(i);
        let w = if i % 2 == 0 { 1.12 } else { 0.86 };
        t.slab(
            &[(-w, y), (-w + 0.16, y + step), (w - 0.16, y + step), (w, y)],
            if i == 1 {
                ROSE
            } else {
                mix(FELT, FELT_HI, if i == 2 { 0.35 } else { 0.0 })
            },
        );
    }
    let y = 0.06 + 4.0 * step;
    t.oval((0.0, y), 0.72, 0.14, FELT);
    let brim = smooth(
        &[(-1.7, 0.02), (-1.2, -0.12), (0.0, -0.16), (1.2, -0.1), (1.72, 0.12)],
        4,
    );
    t.taper(&brim, 0.17 * k * left, 0.17 * k * left, FELT);
    fx.tool(t);
}

/// What the hat leaves: trodden flat beside whom it sat on, for the rest of the match.
fn flat_hat(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.first() else { return };
    let a = seg(s.b, 6.0, 6.4);
    let c = (b.at.0 - 2.6, b.at.1 + 1.15);
    if a <= 0.0 || !fx.seen(c, 2.5) {
        return;
    }
    // (its brim, and on it the crown in its folds, the ribbon and its bow to the front)
    let t = -0.22;
    let at = |dy: f64| (c.0 + 0.05 * dy, c.1 + dy);
    let mut pen = fx.paper();
    pen.oval((c.0 + 0.16, c.1 + 0.24), 1.9, 0.78, t, hex(0x4a3526), 0.45 * a)
        .oval(c, 1.9, 0.78, t, INK, a)
        .oval(c, 1.8, 0.68, t, FELT, a)
        .oval(at(-0.05), 1.55, 0.5, t, FELT_HI, a)
        .oval(at(-0.02), 1.5, 0.48, t, FELT, a);
    for (i, (r, col)) in [(1.16, ROSE), (1.0, FELT), (1.1, mix(FELT, FELT_HI, 0.3)), (0.94, FELT)]
        .into_iter()
        .enumerate()
    {
        let p = at(-0.2 - 0.21 * i as f64);
        pen.oval(p, r + 0.1, 0.44, t, INK, a).oval(p, r, 0.35, t, col, a);
    }
    pen.line(at(-0.98), (c.0 + 0.5, c.1 - 0.84), 0.1, INK, a);
    let bow = (c.0 + 0.45, c.1 + 0.02);
    for side in [-1.0, 1.0] {
        let wing = |k: f64| {
            [
                bow,
                (bow.0 + side * 0.44 * k, bow.1 - 0.3 * k),
                (bow.0 + side * 0.44 * k, bow.1 + 0.2 * k),
            ]
        };
        pen.poly(&wing(1.3), INK, a).poly(&wing(1.0), mix(ROSE, WHITE, 0.45), a);
    }
    pen.disc(bow, 0.2, INK, a).disc(bow, 0.13, ROSE, a);
}

// ---- STOP-TIME: it stops the clock, hangs four pies in the air, and starts it again

/// When the watch is clicked to stop the time, and to let it go on.
const STOP: f64 = -3.5;
const GOES: f64 = -0.5;
/// Where each pie hangs: at XII, III, VI and IX, and when it is hung there.
const HOURS: [f64; 4] = [-PI / 2.0, 0.0, PI / 2.0, PI];
const HUNG: [f64; 4] = [-3.0, -2.5, -2.0, -1.5];
/// How far out the pies hang, and how big the clock's face is.
const HANGS: f64 = 2.15;
const FACE: f64 = 3.9;

/// Where the clock's face lies: round whom the turn hits, else where its shot ends.
fn centre(s: &Strike) -> P {
    s.blows
        .first()
        .map(|b| b.at)
        .or_else(|| {
            s.shots
                .first()
                .map(|shot| off(shot.at(1.0).0, shot.at(1.0).1, 1.0, 0.0))
        })
        .unwrap_or(s.to)
}

fn stop_time(fx: &mut Fx, s: &Strike) {
    let c = centre(s);
    let (since, on) = (s.since(STOP), s.since(GOES));
    // the grey runs out over the page from the watch, and fades as the time goes on (slowly: nothing may flash)
    let grey = seg(since, 0.0, 0.7) * (1.0 - seg(on, 0.0, 0.8));
    let watch_at = (s.me.0 + 1.15 * s.dir(), s.me.1 - 1.5);
    if grey > 0.0 {
        fx.stain()
            .disc(watch_at, 2.0 + 32.0 * seg(since, 0.0, 0.7), GREY, 0.8 * grey);
    }
    fx.dim(0.22 * grey);
    for t in [since, on] {
        fx.shock(watch_at, 5.0, seg(t, 0.0, 0.4), WHITE);
    }
    let face = pop(seg(since, 0.05, 0.4)) * (1.0 - ei(s.on(2.7, 3.5)));
    if face > 0.02 {
        clock(fx, s, c, face);
    }
    stopped(fx, s, c, since, on);
    stroll(fx, s, c);
    for i in 0..4 {
        the_pie(fx, s, c, i);
    }
    for b in s.blows.iter().filter(|b| !pied(b, c)) {
        // (a dome's answer, a note that joins in, what flew on: no pie's)
        land(fx, s, b, &Hit { star: 0.0, ..Hit::FULL });
    }
    pocket_watch(fx, s, watch_at);
}

/// Whether the blow `b` is one of the four pies': they all go for the ball in the clock's middle `c`.
fn pied(b: &Blow, c: P) -> bool {
    !b.friendly && b.slot < 4 && dist(b.at, c) < 0.7
}

/// The clock's face printed round `c`, `k` of its size, its hands standing still while the time does.
fn clock(fx: &mut Fx, s: &Strike, c: P, k: f64) {
    let r = FACE * k;
    let mut pen = fx.paper();
    pen.disc((c.0 + 0.16, c.1 + 0.24), 1.06 * r, hex(0x2b1c1c), 0.35)
        .disc(c, 1.06 * r, INK, 1.0)
        .disc(c, 1.035 * r, mix(BRASSY, INK, 0.25), 1.0)
        .disc(c, 1.0 * r, BRASSY, 1.0)
        .disc(c, 0.945 * r, INK, 1.0)
        .disc(c, 0.93 * r, IVORY, 1.0);
    for i in 0..60 {
        let a = f64::from(i) * TAU / 60.0;
        let hour = i % 5 == 0;
        if i % 15 == 0 {
            continue;
        }
        let (r0, w) = if hour { (0.76, 0.17) } else { (0.86, 0.06) };
        pen.line(
            polar(c, a, r0 * r),
            polar(c, a, 0.9 * r),
            w * k,
            if hour { INK } else { hex(0x8a7a78) },
            1.0,
        );
    }
    // the four numbers come as their pies are hung
    for (i, digits) in ["XII", "III", "VI", "IX"].into_iter().enumerate() {
        let lit = pop(s.on(HUNG[i], HUNG[i] + 0.2));
        if lit > 0.05 {
            numeral(&mut pen, polar(c, HOURS[i], 0.77 * r), digits, 0.62 * k * lit, INK);
        }
    }
    // its hands: a moment to twelve, until the time runs again; then a quarter an eighth
    let run = (s.b - GOES).max(0.0) / 0.5;
    let quarter = if run <= 0.0 {
        -0.12
    } else if run < 1.0 {
        -0.12 * (1.0 - ei(run))
    } else {
        let q = (run - 1.0).min(4.0);
        q.floor() + ei(q.fract())
    };
    let big = -PI / 2.0 + quarter * PI / 2.0;
    let small = -PI / 2.0 - 0.32 + 0.1 * quarter;
    for (a, long, w) in [(small, 0.56 * r, 0.34), (big, 0.84 * r, 0.26)] {
        let mut t = Tool::new(Place::facing(up(c, 0.35), a));
        t.slab(
            &[
                (-0.5, -0.5 * w),
                (long * 0.62, -0.42 * w),
                (long * 0.72, -1.15 * w),
                (long, 0.0),
                (long * 0.72, 1.15 * w),
                (long * 0.62, 0.42 * w),
                (-0.5, 0.5 * w),
            ],
            hex(0x3a3350),
        );
        fx.tool(t);
    }
}

/// The clock's rim.
const BRASSY: Col = hex(0xd7a13a);

/// The Roman number `digits` standing upright round `c`, `h` half as high.
fn numeral(pen: &mut bf_picture::page::strike::Pen<'_>, c: P, digits: &str, h: f64, col: Col) {
    let wide = |d: char| if d == 'I' { 0.5 } else { 1.05 };
    let total: f64 = digits.chars().map(wide).sum();
    let mut x = -0.5 * total;
    for d in digits.chars() {
        let mid = x + 0.5 * wide(d);
        let p = |dx: f64, dy: f64| (c.0 + (mid + dx) * h, c.1 + dy * h);
        match d {
            'X' => {
                pen.line(p(-0.42, -1.0), p(0.42, 1.0), 0.34 * h, col, 1.0).line(
                    p(0.42, -1.0),
                    p(-0.42, 1.0),
                    0.2 * h,
                    col,
                    1.0,
                );
            }
            'V' => {
                pen.line(p(-0.42, -1.0), p(0.0, 1.0), 0.34 * h, col, 1.0).line(
                    p(0.42, -1.0),
                    p(0.0, 1.0),
                    0.2 * h,
                    col,
                    1.0,
                );
            }
            _ => {
                pen.line(p(0.0, -1.0), p(0.0, 1.0), 0.32 * h, col, 1.0);
            }
        }
        x += wide(d);
    }
    let w = 0.5 * total * h;
    for y in [-1.0, 1.0] {
        pen.line((c.0 - w, c.1 + y * h), (c.0 + w, c.1 + y * h), 0.16 * h, col, 1.0);
    }
}

/// What hangs in the air while the time stands still: the enemy in the middle of a hop, scraps of paper round it.
fn stopped(fx: &mut Fx, s: &Strike, c: P, since: f64, on: f64) {
    if since < 0.0 {
        return;
    }
    // (their own time: it runs for a moment, stands, and runs on)
    let own = since.min(0.17) + on.max(0.0);
    fx.scraps(up(c, 0.4), own, 0.9, 12, 9.0, hex(0xfaf1da), s.seed + 7);
    let hop = if on < 0.0 {
        eo(seg(since, 0.0, 0.17))
    } else {
        1.0 - ei(seg(on, 0.0, 0.2))
    };
    if let Some(b) = s.blows.first().filter(|b| b.age < 0.0) {
        fx.pose(
            b.ball,
            Pose {
                lift: 1.6 * hop,
                roll: 14.0 * hop * s.dir(),
                ..Pose::REST
            },
        );
    }
}

/// Its double strolls round the enemy with its hands behind its back, so to say, and hangs a pie at each quarter.
fn stroll(fx: &mut Fx, s: &Strike, c: P) {
    let out = HANGS + 2.35;
    let stop = |i: usize| polar(c, HOURS[i], out);
    // from its place to the first, round to the last, and home
    let legs: [(f64, f64); 5] = [
        (-3.4, -3.05),
        (-2.9, -2.55),
        (-2.4, -2.05),
        (-1.9, -1.55),
        (-1.35, -0.85),
    ];
    if s.b < legs[0].0 || s.b > legs[4].1 {
        return;
    }
    let i = legs.iter().rposition(|l| s.b >= l.0).unwrap_or(0);
    let u = eio(s.on(legs[i].0, legs[i].1));
    let p = match i {
        0 => along(s.me, stop(0), u),
        4 => along(stop(3), s.me, u),
        _ => polar(c, lerp(HOURS[i - 1], HOURS[i], u), out),
    };
    let hop = bump((2.0 * u).fract()) * if u > 0.0 && u < 1.0 { 1.0 } else { 0.0 };
    for (back, a) in [(0.10, 0.25), (0.05, 0.4)] {
        // (after-images of where it was)
        let w = eio(seg(s.b - back, legs[i].0, legs[i].1));
        let q = match i {
            0 => along(s.me, stop(0), w),
            4 => along(stop(3), s.me, w),
            _ => polar(c, lerp(HOURS[i - 1], HOURS[i], w), out),
        };
        if u < 1.0 && dist(p, q) > 0.2 {
            fx.ghost(s.side, up(q, MID + 0.6), 0.94, a);
        }
    }
    fx.ghost(s.side, up((p.0, p.1 - 0.45 * hop), MID + 0.7 + hop), 1.0, 0.92);
}

/// A cream pie in its tin, its cherry's tip at `at` and pointing at `way`, `k` its size.
fn pie(fx: &mut Fx, at: P3, way: f64, k: f64) {
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    t.slab(&[(-1.62, -0.66), (-1.1, -1.12), (-1.1, 1.12), (-1.62, 0.66)], TIN)
        .metal();
    for y in [-1.0, -0.6, -0.2, 0.2, 0.6, 1.0] {
        t.dot((-1.02, y), 0.27 * k, CRUST);
    }
    for (x, y, r) in [
        (-0.84, -0.72, 0.36),
        (-0.84, 0.72, 0.36),
        (-0.8, 0.0, 0.46),
        (-0.56, -0.36, 0.38),
        (-0.56, 0.36, 0.38),
    ] {
        t.dot((x, y), r * k, CREAM);
    }
    t.dot((-0.4, 0.0), 0.36 * k, CREAM);
    t.taper(&[(-0.18, 0.1), (-0.06, 0.42)], 0.04 * k, 0.03 * k, hex(0x4d7a2f));
    t.dot((-0.2, 0.0), 0.21 * k, CHERRY);
    t.dot((-0.14, 0.09), 0.07 * k, WHITE).flat();
    fx.tool(t);
}

/// The pie that hangs at the quarter `i`: it pops up there, hangs still, and as the clock's hand comes round it goes.
fn the_pie(fx: &mut Fx, s: &Strike, c: P, i: usize) {
    let a = HOURS[i];
    let hung = s.since(HUNG[i]);
    if hung < 0.0 {
        return;
    }
    let slot = i as f64 / 2.0;
    let age = s.since(slot);
    let way = a + PI;
    let seed = s.seed + 11 * i as u64;
    if age < 0.0 {
        // (it draws back a little before it goes)
        let go = seg(age, -0.16, 0.0);
        let back = bump(seg(age, -0.34, -0.1)) * 0.35;
        let d = lerp(HANGS, 1.0, ei(go)) + back;
        let k = pop(seg(hung, 0.0, 0.16)) * 0.98;
        let still = s.b < GOES;
        let nod = if still {
            0.12 * ring(hung, 4.0, 0.5)
        } else {
            0.04 * sin(s.t * 60.0)
        };
        let p = polar(c, a, d);
        if go > 0.0 {
            fx.streaks(up(polar(c, a, d + 1.4), MID), way, 1.8, 0.9, WHITE, 0.9);
        }
        pie(fx, up(p, MID + 1.6 - 0.8 * go), way + nod, k);
        return;
    }
    // SPLAT
    let blow = s.blows.iter().find(|b| b.slot == i && pied(b, c));
    if let Some(b) = blow {
        let from = Blow {
            way,
            rim: polar(b.at, a, 1.0),
            ..*b
        };
        land(
            fx,
            s,
            &from,
            &Hit {
                star: 0.0,
                dust: 0.0,
                chips: 0.7,
                light: 0.6,
                ..Hit::FULL
            },
        );
    }
    let gone = !s.blows.iter().any(|b| b.landed() && !b.popped);
    let hits = if gone && blow.is_none() { 0.2 } else { 1.0 };
    let p = polar(c, a, hits);
    let u = seg(age, -0.03, 0.62);
    fx.crown(up(p, LOW + 0.1 * i as f64), 2.5, u, PINK, seed + 1);
    fx.crown(up(p, LOW + 0.1 * i as f64 + 0.05), 1.9, u, CREAM, seed + 2);
    if age > 0.012 {
        fx.splash(up(p, 1.4), Some(a), age, 0.8, 8, 8.0, CREAM, seed + 3);
        fx.chips(up(p, 1.6), Some(a), age, 0.9, 5, 6.5, CRUST, seed + 4);
    }
    // the tin sticks for a moment, slides off and rolls to rest
    let slide = seg(age, 0.28, 0.85);
    let q = polar(p, a + 0.5 * eo(slide), 0.16 + 1.9 * eo(slide));
    let mut t = Tool::new(Place::along(
        up(q, lerp(MID + 0.6, 0.4, slide) + 1.2 * bump(slide)),
        way + 2.2 * eo(slide),
    ));
    let wide = 1.12;
    t.slab(&[(-0.42, -0.66), (0.06, -wide), (0.06, wide), (-0.42, 0.66)], TIN)
        .metal();
    for y in [-0.92, -0.3, 0.35, 0.95] {
        t.dot((0.12, y), 0.22, CRUST);
    }
    for (y, r) in [(-0.6, 0.26), (0.05, 0.32), (0.66, 0.24)] {
        t.dot((0.16, y), r, CREAM);
    }
    fx.tool(t);
}

/// The pocket watch in its hand, over its shoulder on a chain: it is held up, clicked, and clicked again.
fn pocket_watch(fx: &mut Fx, s: &Strike, at: P) {
    let out = pop(s.on(-4.0, -3.7)) * (1.0 - ei(s.on(0.3, 0.8)));
    if out <= 0.03 {
        return;
    }
    let press = [STOP, GOES]
        .map(|b| fade(s.since(b), 0.22))
        .into_iter()
        .fold(0.0, f64::max);
    let k = out * (1.0 + 0.16 * press);
    let from = polar(s.me, -PI / 2.0 + 0.5 * s.dir(), 0.9);
    let chain: Vec<(P, f64)> = curve(from, (from.0 + 0.2 * s.dir(), at.1 - 0.6), (at.0, at.1 - 0.95 * k), 8)
        .into_iter()
        .map(|p| (p, 0.07))
        .collect();
    fx.pipe(MID + 0.8, &chain, BRASSY, 0.3);
    let mut t = Tool::new(Place::facing(up(at, MID + 1.0), 0.08 * sin(s.t * 3.0)).scaled(k, k));
    t.rod((0.0, 0.7), (0.0, 1.08 - 0.16 * press), 0.13 * k, BRASSY).metal();
    t.dot((0.0, 1.12 - 0.16 * press), 0.17 * k, hex(0xffe08a));
    t.oval((0.0, 0.0), 0.86, 0.86, BRASSY).metal();
    t.oval((0.0, 0.0), 0.68, 0.68, IVORY);
    for i in 0..4 {
        let p = polar((0.0, 0.0), f64::from(i) * PI / 2.0, 0.53);
        t.dot(p, 0.07 * k, INK).flat();
    }
    // its hand runs, but for the time that stands
    let run = if s.b < STOP {
        s.since(-4.0) * 9.0
    } else if s.b < GOES {
        (STOP + 4.0) * s.beat * 9.0
    } else {
        (STOP + 4.0) * s.beat * 9.0 + s.since(GOES) * 14.0
    };
    t.taper(
        &[(0.0, 0.0), polar((0.0, 0.0), PI / 2.0 - run, 0.5)],
        0.08 * k,
        0.05 * k,
        INK,
    )
    .flat();
    fx.tool(t);
    fx.pose(
        s.who,
        Pose {
            squash: -0.12 * press,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

/// The enemy as a cake: cream all round it and dripping over its glass, a cherry on top, until it has missed its turn;
/// then it shakes it all off.
fn worn_cream(fx: &mut Fx, w: &Worn) {
    let grown = 0.35 + 0.65 * eo(seg(w.age, 0.0, 1.6 * w.beat));
    let k = match w.ended {
        None => grown,
        Some(gone) => grown * (1.0 - eo(seg(gone, 0.0, 0.1))),
    };
    if let Some(gone) = w.ended {
        fx.crown(up(w.at, LOW), 2.9, seg(gone, 0.0, 0.6), CREAM, w.seed);
        fx.splash(up(w.at, 1.6), None, gone, 0.9, 14, 9.0, CREAM, w.seed + 1);
        let fly = seg(gone, 0.0, 0.75);
        if fly < 1.0 {
            let p = (w.at.0 + 2.6 * fly, w.at.1 - 1.3 - 2.2 * bump(fly) + 2.6 * fly);
            cherry(fx, up(p, MID + 2.0 * bump(fly)), 1.0 - 0.6 * ei(fly), 6.0 * fly);
        }
        let shake = ring(gone, 8.0, 0.5);
        fx.pose(
            w.ball,
            Pose {
                off: (0.22 * shake, 0.0),
                roll: 14.0 * shake,
                ..Pose::REST
            },
        );
    }
    if k <= 0.03 {
        return;
    }
    let mut back = Tool::new(Place::facing(up(w.at, MID - 0.2), 0.0));
    let mut front = Tool::new(Place::facing(up(w.at, MID + 0.5), 0.0));
    const N: u64 = 11;
    for i in 0..N {
        let a = (i as f64 + 0.3 * rnd(w.seed, i)) * TAU / N as f64;
        let r = (0.42 + 0.12 * rnd(w.seed, 20 + i)) * k;
        back.dot(
            polar((0.0, 0.0), a, 1.02 + 0.06 * rnd2(w.seed, 40 + i)),
            r,
            if i % 3 == 0 { PINK } else { CREAM },
        );
    }
    fx.tool(back);
    // the icing on its head, running down in tongues
    let drips = [
        (-1.02, 0.1),
        (-0.78, -0.18),
        (-0.52, 0.34),
        (-0.26, 0.06),
        (0.02, 0.42),
        (0.3, 0.0),
        (0.56, 0.3),
        (0.8, -0.24),
        (1.02, 0.12),
    ];
    let mut icing: Vec<P> = drips
        .iter()
        .map(|&(x, y)| (x * (0.7 + 0.3 * k), 1.0 - (1.0 - y) * k))
        .collect();
    icing.extend([(0.86, 0.72), (0.5, 1.06), (0.0, 1.2), (-0.5, 1.06), (-0.86, 0.72)]);
    icing.push(icing[0]);
    front.slab(&smooth(&icing, 3), CREAM);
    for (x, y, r) in [(-0.46, 1.0, 0.36), (0.44, 1.02, 0.36), (0.0, 1.24, 0.42)] {
        front.dot((x, y), r * k, CREAM);
    }
    front.dot((-0.62, 0.62), 0.1 * k, PINK).flat();
    front.dot((0.5, 0.56), 0.12 * k, PINK).flat();
    fx.tool(front);
    if w.ended.is_none() {
        let sits = pop(seg(w.age, 1.5 * w.beat, 1.5 * w.beat + 0.2));
        let fall = 2.6 * (1.0 - ei(seg(w.age, 1.2 * w.beat, 1.5 * w.beat)));
        if w.age > 1.2 * w.beat {
            let p = (
                w.at.0,
                w.at.1 - 1.72 - fall - 0.06 * ring(w.age - 1.5 * w.beat, 5.0, 0.5),
            );
            cherry(fx, up(p, MID + 1.0), 0.6 + 0.4 * sits, 0.0);
        }
    }
}

/// A cherry on its stem.
fn cherry(fx: &mut Fx, at: P3, k: f64, roll: f64) {
    let mut t = Tool::new(Place::facing(at, roll));
    t.taper(
        &smooth(&[(0.04 * k, 0.2 * k), (0.12 * k, 0.5 * k), (0.36 * k, 0.74 * k)], 3),
        0.06 * k,
        0.045 * k,
        hex(0x4d7a2f),
    );
    t.dot((0.0, 0.0), 0.33 * k, CHERRY);
    t.dot((-0.11 * k, 0.12 * k), 0.09 * k, WHITE).flat();
    fx.tool(t);
}

/// What the pies leave: the clock's four numbers in the paper, cream and crumbs between them.
fn crumbs(fx: &mut Fx, s: &Strike) {
    let c = centre(s);
    let a = seg(s.b, 2.9, 3.6);
    if !fx.seen(c, 4.5) {
        return;
    }
    if a > 0.0 {
        let mut pen = fx.stain();
        for (i, digits) in ["XII", "III", "VI", "IX"].into_iter().enumerate() {
            numeral(
                &mut pen,
                polar(c, HOURS[i], 0.77 * FACE),
                digits,
                0.62,
                mix(hex(0xb49c88), WHITE, 1.0 - 0.75 * a),
            );
        }
    }
    let mut pen = fx.paper();
    for i in 0..4u64 {
        let age = s.since(i as f64 / 2.0);
        let out = eo(seg(age, 0.1, 0.4));
        if out <= 0.0 {
            continue;
        }
        let seed = s.seed + 11 * i;
        let p = polar(c, HOURS[i as usize], 1.55);
        let shape = |k: f64| bf_picture::page::strike::blob(p, 1.0 * out * k, 1.6, seed);
        pen.poly(&shape(1.12), hex(0xb79a92), 0.8).poly(&shape(1.0), CREAM, 1.0);
        for j in 0..4 {
            let q = polar(p, TAU * rnd(seed, j), 1.1 + 0.6 * rnd(seed, 10 + j));
            pen.disc(q, 0.13, hex(0xb79a92), 0.8)
                .disc(q, 0.1, if j % 2 == 0 { CRUST } else { CREAM }, 1.0);
        }
    }
}

/// What its attacks leave on a ball.
fn worn(fx: &mut Fx, w: &Worn) {
    match (w.what, w.level) {
        (Wear::Shield, _) => worn_helmet(fx, w),
        (Wear::Left, Some(Level::Lv3)) => worn_hat(fx, w),
        (Wear::Frozen, _) => worn_cream(fx, w),
        // (the plunger is drawn by its own turn, to the end of its cord)
        _ => {}
    }
}
