//! SNARE DRUM's show ([`Show`]): its four attacks as Bar Fight's page draws them. All it has is two sticks, so the sticks
//! are everything: a beak, a tap on the shoulder, a tree trunk, a player's hand, a circular saw.
//!
//! - Ordinary, Paradiddle (straight, four quick hits): a drumstick looks out from behind its ball, and is the beak of a
//!   woodpecker: it flies over, sits down on the enemy and pecks, tok tok tok TOK, and is stuck.
//! - LV2, FLAM (2 shots): a little stick tiptoes up and taps the enemy on the shoulder. It looks round. A stick like a
//!   tree trunk was standing behind it.
//! - LV3, RIMSHOT (freeze): basketball. The enemy is whacked up at a hoop, runs round and round on its rim, drops into the
//!   net and hangs there for its next turn.
//! - LOW, BUZZ ROLL (big ring): its sticks roll so fast that they are a circular saw, which saws the enemy out of the page,
//!   once round. Silence. The piece drops: clonk, one centimetre.
//!
//! From Boxing: only the sticks, the pink and the wires of its snare. New: the rest.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    seg, sin, smooth,
};
use bf_picture::page::strike::{
    Act, Col, Fx, Hit, INK, LOW, MID, On, P3, Place, Pose, SCRAP, Shot, Show, Strike, Tool, WHITE, Wear, Worn, hex,
    mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(paradiddle).hit(TOK),
    lv2: Act::new(flam).marks(felled).hit(Hit {
        star: 0.0,
        light: 0.3,
        ..Hit::FULL.in_col(PINK)
    }),
    lv3: Act::new(rimshot).marks(court).hit(Hit {
        star: 0.0,
        light: 0.3,
        ..Hit::FULL.in_col(PINK)
    }),
    low: Act::new(buzz_roll).marks(sawn_out).hit(Hit {
        star: 0.0,
        light: 0.25,
        dust: 0.0,
        ..Hit::FULL.in_col(PINK)
    }),
    wears: Some(netted),
};

/// A peck: small, dry, with chips; its star is at the beak's tip.
const TOK: Hit = Hit {
    star: 0.0,
    light: 0.25,
    dust: 0.0,
    ..Hit::FULL.in_col(PINK)
};

const HICKORY: Col = hex(0xe8c890);
const HICKORY_LO: Col = hex(0xb98c4c);
const HICKORY_HI: Col = hex(0xfff2d0);
const PINK: Col = hex(0xff3d8c);
/// The light it gives: paler, for the page is no pink page.
const GLOW: Col = hex(0xffb3d4);
const PINK_LO: Col = hex(0xa81a56);
const COAT: Col = hex(0x2c2836);
const COAT_HI: Col = hex(0x544d66);
const CREAM: Col = hex(0xfbf4e4);
const CHROME: Col = hex(0xdde3ee);
const CHROME_LO: Col = hex(0x7e889c);
const WIRE: Col = hex(0xf3f5fa);
const DARK: Col = hex(0x2a1712);

/// A point `p` of a thing turned by `a` round `o`, up being up.
fn rot(o: P, a: f64, p: P) -> P {
    (o.0 + p.0 * cos(a) - p.1 * sin(a), o.1 + p.0 * sin(a) + p.1 * cos(a))
}

/// An egg round `o`, `rx` by `ry`, turned by `a`.
fn egg(o: P, a: f64, rx: f64, ry: f64) -> Vec<P> {
    (0..14)
        .map(|i| {
            let u = f64::from(i) * TAU / 14.0;
            rot(o, a, (rx * cos(u), ry * sin(u)))
        })
        .collect()
}

/// A drumstick from its butt to its tip, its shaft `w` in radius: a thick one has a grain.
fn stick(fx: &mut Fx, butt: P, tip: P, h: f64, w: f64) {
    let l = dist(butt, tip);
    if l < 5.0 * w {
        return;
    }
    let mut t = Tool::new(Place::along(up(butt, h), angle(butt, tip)));
    t.taper(&[(0.0, 0.0), (l - 3.2 * w, 0.0)], w, 0.85 * w, HICKORY)
        .taper(&[(l - 3.2 * w, 0.0), (l - 0.9 * w, 0.0)], 0.8 * w, 0.42 * w, HICKORY)
        .oval((l - 0.3 * w, 0.0), 1.2 * w, 0.84 * w, HICKORY_HI)
        .bar(0.7 * w, -w, 2.7 * w, w, PINK)
        .flat();
    if w > 0.4 {
        t.bar(3.2 * w, -w, 3.6 * w, w, PINK).flat();
        for i in 0..4u64 {
            let y = w * (0.55 - 0.36 * i as f64);
            let (a, b) = (4.6 * w + 1.6 * rnd(3, i), l - 4.2 * w - 2.0 * rnd(5, i));
            let mid = 0.5 * (a + b);
            t.taper(&[(mid, y), (a, y)], 0.035, 0.008, HICKORY_LO)
                .flat()
                .taper(&[(mid, y), (b, 0.9 * y)], 0.035, 0.008, HICKORY_LO)
                .flat();
        }
    }
    fx.tool(t);
}

/// The beat a shot leaves at.
fn leaves(s: &Strike, shot: &Shot) -> f64 {
    s.b - shot.gone / s.beat
}

/// The beat a shot lands on.
fn lands(s: &Strike, shot: &Shot) -> f64 {
    s.b - shot.age / s.beat
}

/// The middle of what a shot lands on.
fn struck(shot: &Shot) -> P {
    let (touch, way) = shot.at(1.0);
    let deep = if shot.on == On::Ball || shot.on == On::Dome {
        1.0
    } else {
        0.45
    };
    polar(touch, way, deep)
}

// ---- Paradiddle: a woodpecker

/// How the woodpecker holds itself.
#[derive(Clone, Copy)]
struct Bird {
    /// Where its feet are, and how high.
    feet: P3,
    /// 1 looking right, -1 left.
    face: f64,
    size: f64,
    /// How far its body leans forward, radians from upright.
    lean: f64,
    /// Where its beak points, radians up from straight ahead.
    nod: f64,
    /// How far its wings are up, radians; folded without.
    wings: Option<f64>,
    /// How far its crest stands up, 0 to 1.
    crest: f64,
    /// Its head is held at this point of its own page (its beak is stuck): its neck stretches.
    held: Option<P>,
    /// How far it is turned over, radians.
    roll: f64,
    /// How wide its eye is open: 1 as always, 1.5 aghast, 0 shut.
    eye: f64,
}

const PERCHED: Bird = Bird {
    feet: (0.0, 0.0, MID),
    face: 1.0,
    size: 1.12,
    lean: 0.0,
    nod: 0.0,
    wings: None,
    crest: 0.6,
    held: None,
    roll: 0.0,
    eye: 1.0,
};

/// The bird: a black coat with a cream front, a hot pink crest, and a drumstick for a beak.
fn woodpecker(fx: &mut Fx, w: &Bird) {
    let k = w.size;
    if k < 0.08 {
        return;
    }
    let mut t = Tool::new(Place::facing(w.feet, w.roll).scaled(k * w.face, k));
    let hip = (-0.3, 0.42);
    let body = |a: f64, b: f64| rot(hip, PI / 2.0 - w.lean, (a, -b));
    let of = |pts: &[P]| -> Vec<P> { smooth(&pts.iter().map(|p| body(p.0, p.1)).collect::<Vec<P>>(), 3) };
    let neck = body(1.1, 0.06);
    let head = w.held.unwrap_or_else(|| rot(neck, 0.6 * w.nod, (0.2, 0.36)));
    let hd = |x: f64, y: f64| rot(head, w.nod, (x, y));
    let wing = |t: &mut Tool, at: P, an: f64, col: Col, bars: bool| {
        let shape: Vec<P> = [
            (0.0, 0.3),
            (0.7, 0.42),
            (1.45, 0.3),
            (1.9, 0.02),
            (1.6, -0.1),
            (1.62, -0.3),
            (1.25, -0.24),
            (1.2, -0.46),
            (0.85, -0.32),
            (0.7, -0.5),
            (0.35, -0.34),
            (0.0, -0.26),
        ]
        .iter()
        .map(|&p| rot(at, an, p))
        .collect();
        t.slab(&shape, col);
        if bars {
            for x in [0.55, 0.95, 1.35] {
                t.slab(
                    &[
                        rot(at, an, (x, 0.2)),
                        rot(at, an, (x + 0.16, 0.2)),
                        rot(at, an, (x + 0.1, -0.2)),
                        rot(at, an, (x - 0.06, -0.2)),
                    ],
                    CREAM,
                )
                .flat();
            }
        }
    };
    if let Some(a) = w.wings {
        wing(&mut t, body(0.85, 0.1), PI + a * 0.9 - w.lean * 0.3, COAT_HI, false);
    }
    // its stiff tail and its feet
    t.slab(
        &[
            body(0.12, -0.2),
            body(-0.75, -0.62),
            body(-0.72, -0.4),
            body(-0.95, -0.36),
            body(-0.78, -0.18),
            body(-0.85, -0.02),
            body(0.0, 0.14),
        ],
        COAT,
    );
    if w.wings.is_none() {
        for x in [-0.12, 0.12] {
            t.taper(
                &[body(0.05, 0.12 + x), (x, 0.0), (x + 0.2, -0.05)],
                0.07 * k,
                0.05 * k,
                HICKORY_LO,
            );
        }
    }
    t.slab(
        &of(&[
            (-0.15, 0.0),
            (0.1, 0.36),
            (0.6, 0.52),
            (1.1, 0.36),
            (1.35, 0.0),
            (1.1, -0.34),
            (0.6, -0.44),
            (0.1, -0.3),
            (-0.15, 0.0),
        ]),
        COAT,
    )
    .slab(
        &of(&[
            (0.02, 0.12),
            (0.25, 0.37),
            (0.62, 0.49),
            (1.08, 0.34),
            (1.0, 0.08),
            (0.5, 0.1),
            (0.02, 0.12),
        ]),
        CREAM,
    )
    .flat();
    // the neck, and a white stripe down it
    t.taper(&[body(0.98, 0.02), head], 0.4 * k, 0.36 * k, COAT)
        .taper(
            &[body(0.95, 0.24), rot(head, w.nod, (0.05, -0.2))],
            0.13 * k,
            0.12 * k,
            CREAM,
        )
        .flat();
    match w.wings {
        Some(a) => wing(&mut t, body(0.8, -0.05), PI - a - w.lean * 0.3, COAT, true),
        None => {
            t.slab(
                &of(&[
                    (1.12, -0.06),
                    (0.9, -0.42),
                    (0.4, -0.52),
                    (-0.4, -0.46),
                    (-0.1, -0.16),
                    (0.5, 0.04),
                    (1.12, -0.06),
                ]),
                COAT_HI,
            );
            for a in [0.2, 0.45, 0.7] {
                t.taper(&[body(a, -0.42), body(a + 0.12, -0.12)], 0.05 * k, 0.05 * k, CREAM)
                    .flat();
            }
        }
    }
    let c = w.crest;
    t.slab(
        &[
            hd(0.34, 0.3),
            hd(0.12 - 0.1 * c, 0.5 + 0.62 * c),
            hd(-0.12, 0.5),
            hd(-0.42 - 0.12 * c, 0.5 + 0.55 * c),
            hd(-0.38, 0.34),
            hd(-0.85, 0.3 + 0.36 * c),
            hd(-0.45, 0.02),
        ],
        PINK,
    )
    .slab(&egg(head, w.nod, 0.48, 0.44), COAT)
    .slab(&egg(hd(-0.02, -0.17), w.nod - 0.1, 0.42, 0.16), CREAM)
    .flat()
    // the beak: a drumstick
    .taper(&[hd(0.34, -0.03), hd(1.12, -0.03)], 0.17 * k, 0.12 * k, HICKORY)
    .taper(&[hd(1.12, -0.03), hd(1.42, -0.03)], 0.11 * k, 0.06 * k, HICKORY)
    .slab(&egg(hd(1.55, -0.03), w.nod, 0.19, 0.13), HICKORY_HI)
    .slab(
        &[hd(0.46, 0.12), hd(0.62, 0.11), hd(0.62, -0.17), hd(0.46, -0.18)],
        PINK,
    )
    .flat();
    if w.eye > 0.2 {
        t.dot(hd(0.14, 0.17), 0.18 * w.eye * k, WHITE)
            .flat()
            .dot(hd(0.2, 0.17), 0.085 * k, INK)
            .flat();
    } else {
        t.taper(&[hd(0.0, 0.18), hd(0.28, 0.18)], 0.035 * k, 0.035 * k, CREAM)
            .flat();
    }
    fx.tool(t);
}

fn paradiddle(fx: &mut Fx, s: &Strike) {
    let Some(first) = s.shots.first() else { return };
    let go = leaves(s, first);
    if s.b < go {
        looks_out(fx, s, go);
        return;
    }
    // where it pecks, and on which beat
    let stops: Vec<(f64, P)> = s.shots.iter().map(|q| (lands(s, q), struck(q))).collect();
    let dir = if stops[0].1.0 < s.me.0 { -1.0 } else { 1.0 };
    let perch = |c: P| (c.0 - dir * 1.0, c.1 + 0.1);
    let last = stops.len() - 1;
    let (t_last, c_last) = stops[last];
    for (i, &(t, c)) in stops.iter().enumerate() {
        let k = if i == last { 1.9 } else { 1.25 };
        fx.star(
            up((c.0 + dir * 0.28, c.1 - 0.28), MID + 0.1),
            k,
            PINK,
            s.since(t),
            s.seed + 20 + i as u64,
        );
    }
    let gone = |b: f64| s.blows.iter().any(|q| q.popped && 0.5 * q.slot as f64 <= b);
    // on its way: over the page, wings beating
    let arrives = stops[0].0 - 0.36;
    let start = (s.me.0, s.me.1 - 0.95);
    if s.b < arrives {
        let u = seg(s.b, go, arrives);
        let p = along(start, perch(stops[0].1), 0.35 * u + 0.65 * eio(u));
        let near = seg(u, 0.78, 1.0);
        let at = up((p.0, p.1 - 1.5 * bump(u)), MID + 0.6 + 1.6 * bump(u));
        fx.streaks(
            up(off((at.0, at.1), first.way, -1.0, 0.0), at.2),
            first.way,
            2.4 * bump(u),
            1.1,
            WHITE,
            0.8,
        );
        woodpecker(
            fx,
            &Bird {
                feet: at,
                face: dir,
                lean: lerp(1.15, -0.35, eio(near)),
                nod: lerp(0.12, 0.3, near),
                wings: Some(0.45 + 1.05 * sin(TAU * 6.0 * first.gone)),
                crest: 0.2 + 0.8 * near,
                ..PERCHED
            },
        );
        return;
    }
    // it sits and pecks: which peck it is at
    let i = (0..=last).rev().find(|&i| s.b >= stops[i].0 - 0.25).unwrap_or(0);
    let (t, c) = stops[i];
    let dt = (s.b - t) * s.beat;
    let before = if i > 0 { stops[i - 1].1 } else { c };
    let hop = eio(seg(s.b, t - 0.25, t - 0.1));
    let feet = along(perch(before), perch(c), hop);
    let rear = if i == last { 1.0 } else { 0.4 };
    let v = if dt < 0.0 {
        lerp(
            -0.4 - (rear - 0.4) * seg(dt, -0.12, -0.07),
            1.0,
            ei(seg(dt, -0.05, 0.0)),
        )
    } else {
        lerp(1.0, -0.4, eio(seg(dt, 0.045, 0.12)))
    };
    let held_at = |v: f64| (lerp(-0.55, 0.3, 0.5 * (v + 1.0)), lerp(0.5, -1.08, 0.5 * (v + 1.0)));
    let on_ball = s.shots[last].on == On::Ball && !gone(t_last);
    let since = (s.b - t_last) * s.beat;
    let mut bird = Bird {
        feet: up(
            (feet.0, feet.1 - 0.9 * bump(hop) * f64::from(dist(before, c) > 0.2)),
            MID + 0.3,
        ),
        face: dir,
        ..PERCHED
    };
    if since < 0.045 || i < last {
        (bird.lean, bird.nod) = held_at(v);
        bird.crest = 0.35 + 0.65 * (-v).max(0.0);
        bird.eye = if v > 0.5 { 0.0 } else { 1.0 };
        if gone(s.b) {
            // nothing left to sit on
            bird.wings = Some(0.5 + 1.0 * sin(TAU * 7.0 * s.t));
        }
        woodpecker(fx, &bird);
        return;
    }
    if on_ball {
        stuck(fx, s, bird, c_last, since);
    } else {
        // off it goes, over the ball and out
        let u = seg(since, 0.1, 1.2);
        (bird.lean, bird.nod) = (lerp(-0.2, 0.9, eo(u)), 0.1);
        bird.wings = Some(0.5 + 1.0 * sin(TAU * 6.0 * since));
        bird.feet = up((feet.0 + dir * 7.0 * ei(u), feet.1 - 9.0 * ei(u)), MID + 0.6 + 4.0 * u);
        if u < 1.0 {
            woodpecker(fx, &bird);
        }
    }
}

/// After the last peck its beak is stuck in the glass: it quivers, tugs, tugs with its neck as long as a hose, and comes
/// off like a cork.
fn stuck(fx: &mut Fx, s: &Strike, mut bird: Bird, c: P, since: f64) {
    const FREE: f64 = 0.84;
    let dir = bird.face;
    let ball = s.blows.last().map(|b| b.ball);
    // (its head stays where the last peck put it)
    let (lean, nod) = (0.3, -1.08);
    let hip = (-0.3, 0.42);
    let neck = rot(hip, PI / 2.0 - lean, (1.1, -0.06));
    let head = rot(neck, 0.6 * nod, (0.2, 0.36));
    if since < FREE {
        let quiver = 0.16 * sin(since * 95.0) * fade(since, 0.13);
        let tug = |t0: f64, k: f64| k * bump(seg(since, t0, t0 + 0.24)).max(0.0);
        let pull = tug(0.24, 0.8)
            .max(tug(0.46, 1.0))
            .max(1.25 * eo(seg(since, 0.68, FREE)));
        bird.lean = lean + quiver - 1.1 * pull;
        bird.nod = nod + 0.25 * pull;
        bird.held = Some((head.0 - 0.1 * pull, head.1 + 0.04 * pull));
        bird.crest = 1.0;
        bird.eye = if pull > 0.35 { 0.0 } else { 1.45 };
        bird.feet.0 -= dir * 0.08 * pull;
        woodpecker(fx, &bird);
        if let Some(ball) = ball {
            fx.pose(
                ball,
                Pose {
                    off: (-dir * 0.2 * pull + 0.05 * quiver, -0.06 * pull),
                    roll: -dir * 11.0 * pull,
                    squash: 0.12 * pull,
                    way: 0.0,
                    ..Pose::REST
                },
            );
        }
        return;
    }
    let t = since - FREE;
    let plop = (c.0 - dir * 0.35, c.1 - 0.4);
    fx.star(up(plop, MID + 0.6), 1.7, PINK, t, s.seed + 3);
    fx.chips(
        up(plop, MID + 0.6),
        Some(angle(c, plop)),
        t,
        0.8,
        7,
        7.0,
        HICKORY_HI,
        s.seed + 4,
    );
    if let Some(ball) = ball {
        fx.pose(
            ball,
            Pose {
                off: (dir * 0.2 * ring(t, 4.0, 0.3), 0.0),
                roll: dir * 26.0 * ring(t, 2.6, 0.45),
                ..Pose::REST
            },
        );
    }
    // head over heels, then it finds its wings
    let u = seg(t, 0.0, 0.62);
    if u >= 1.0 {
        return;
    }
    let over = eo(seg(t, 0.0, 0.34));
    let p = (
        bird.feet.0 - dir * (2.6 * eo(u) + 5.0 * ei(u)),
        bird.feet.1 - 2.4 * bump(0.5 * u + 0.1) - 5.5 * ei(u),
    );
    woodpecker(
        fx,
        &Bird {
            feet: up(p, MID + 1.0 + 3.0 * u),
            face: if over < 0.95 { dir } else { -dir },
            lean: lerp(-0.6, 0.9, seg(u, 0.5, 0.8)),
            nod: 0.3,
            wings: Some(0.6 + 1.1 * sin(TAU * 7.0 * t)),
            crest: 1.0,
            eye: 1.45,
            roll: -dir * TAU * over,
            ..bird
        },
    );
}

/// The wind-up: a drumstick looks out from behind the ball, taps on it twice; then what it belongs to comes up.
fn looks_out(fx: &mut Fx, s: &Strike, go: f64) {
    let b = s.b - go;
    let dir = s.dir();
    let peep = pop(seg(b, -2.0, -1.8)) * (1.0 - ei(seg(b, -1.12, -1.0)));
    if peep > 0.02 && b < -1.0 {
        // to one side, to the other
        let an = -PI / 2.0 + dir * (0.75 - 1.5 * eio(seg(b, -1.62, -1.42)));
        let nod = 0.18 * (fade(s.since(go - 1.75), 0.08) + fade(s.since(go - 1.25), 0.08));
        stick(fx, s.me, polar(s.me, an, 0.8 + 1.25 * peep - nod), LOW, 0.17);
        fx.star(
            up(polar(s.me, an, 2.0), MID),
            0.6,
            HICKORY_HI,
            s.since(go - if b < -1.5 { 1.75 } else { 1.25 }),
            s.seed,
        );
    }
    let since = s.since(go - 1.0);
    if since < 0.0 {
        return;
    }
    // up it comes on top of the ball, looks back, looks ahead, ducks, and is off
    let rise = pop(seg(since, 0.0, 0.16));
    let back = b > -0.72 && b < -0.42;
    let duck = eio(seg(b, -0.26, -0.04));
    let feet = (s.me.0, s.me.1 + 1.0 - 1.95 * rise);
    woodpecker(
        fx,
        &Bird {
            feet: up(feet, MID + 0.3),
            face: if back { -dir } else { dir },
            size: PERCHED.size * (0.6 + 0.4 * rise),
            lean: -0.1 + 0.95 * duck,
            nod: 0.25 - 0.3 * duck,
            wings: (duck > 0.4).then_some(-0.2 + 1.7 * duck),
            crest: pop(seg(since, 0.08, 0.22)) * (1.0 - 0.7 * duck),
            eye: 1.0 + 0.3 * fade(since, 0.2),
            ..PERCHED
        },
    );
    fx.scraps(up(s.me, MID), since, 0.7, 6, 5.0, PINK, s.seed + 1);
    fx.pose(
        s.who,
        Pose {
            squash: -0.16 * fade(since, 0.14) - 0.1 * duck,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

// ---- FLAM: the little one, and the big one

/// How long the big stick is, and half how thick.
const TRUNK: P = (8.2, 0.62);

/// The ball the stroke falls on, and the way the big stick lies: its butt is on the far side.
fn behind(s: &Strike) -> (P, f64) {
    let c = s
        .blows
        .first()
        .map_or_else(|| s.shots.last().map_or(s.to, struck), |b| b.at);
    // (flatter than the shot's own way, so that it falls down the screen)
    let far = if cos(s.way) < 0.0 { PI } else { 0.0 };
    (c, far - 0.22 * if far == 0.0 { 1.0 } else { -1.0 })
}

fn flam(fx: &mut Fx, s: &Strike) {
    let (c, far) = behind(s);
    let dir = -cos(far).signum();
    // (dir: from the ball toward the little one)
    let shoulder = (c.0 + dir * 0.62, c.1 - 0.68);
    let stands = (c.0 + dir * 1.55, c.1 + 0.75);
    trunk(fx, s, c, far);
    tiptoe(fx, s, stands, shoulder, dir, far, c);
    // the ball: tapped, it turns round to see who it was; then it is hit
    let Some(b) = s.blows.first() else { return };
    let whack = s.since(1.0);
    if whack < 0.0 && s.age >= 0.0 && !b.popped {
        let looks = eio(seg(s.age, 0.05, 0.22));
        fx.pose(
            b.ball,
            Pose {
                off: (dir * 0.22 * looks, 0.0),
                roll: dir * 62.0 * looks + 5.0 * ring(s.age, 5.0, 0.2),
                squash: 0.1 * bump(seg(s.age, 0.0, 0.2)),
                ..Pose::REST
            },
        );
    } else if whack >= 0.0 && !b.popped && !s.blows.iter().any(|q| q.popped) {
        fx.pose(
            b.ball,
            Pose {
                squash: -0.42 * fade(whack, 0.22) + 0.14 * ring(whack - 0.12, 4.0, 0.35),
                way: PI / 2.0,
                off: (dir * 0.45 * fade(whack, 0.3), 0.3 * fade(whack, 0.2)),
                roll: dir * (62.0 - 422.0 * eo(seg(whack, 0.1, 1.1))),
                ..Pose::REST
            },
        );
    }
}

/// Where the big stick's butt and tip are, how high its tip is and how far it is shown.
fn swing(s: &Strike, c: P, far: f64) -> (P, P, f64, f64) {
    let since = s.since(1.0);
    let come = eo(s.on(-0.9, 0.15));
    let leave = ei(s.on(2.3, 3.5));
    // it is raised over the screen's upper side, trembles there, falls on two
    let falls = ei(seg(since, -0.13, 0.0));
    let up_ = eio(s.on(-0.7, 0.45)) * (1.0 - falls) + 0.05 * bump(seg(since, 0.0, 0.16)) * f64::from(since > 0.0);
    let shiver = 0.012 * sin(s.t * 70.0) * s.on(0.4, 0.8) * (1.0 - falls);
    let sign = if cos(far) > 0.0 { -1.0 } else { 1.0 };
    let an = far + PI - sign * (0.62 * up_ + shiver);
    let butt = polar(polar(c, far, 0.72 + TRUNK.0), far, 9.0 * (1.0 - come) + 11.0 * leave);
    (
        butt,
        polar(butt, an, TRUNK.0),
        MID + 0.5 + 5.0 * up_,
        come * (1.0 - leave),
    )
}

/// The big stick: nothing but its shadow, then it stands over the ball from behind; WHACK; it lies there, and draws back.
fn trunk(fx: &mut Fx, s: &Strike, c: P, far: f64) {
    let (butt, tip, h, shown) = swing(s, c, far);
    if s.b < -0.9 || shown <= 0.0 {
        return;
    }
    stick(fx, butt, tip, h, TRUNK.1);
    let since = s.since(1.0);
    if since >= 0.0 {
        let at = polar(c, far, 0.5);
        fx.star(up(polar(c, far + PI, 0.25), MID + 0.3), 2.8, PINK, since, s.seed + 7);
        fx.ripple(c, 1.0 + 9.0 * since, 1.6, 2.0, 0.55 * (1.0 - seg(since, 0.0, 0.9)));
        fx.dust(c, 2.4, seg(since, 0.0, 0.7), s.seed + 8);
        fx.chips(up(at, MID + 1.0), None, since, 1.0, 14, 10.0, HICKORY, s.seed + 9);
        fx.flash(up(c, 3.0), GLOW, 1.3, 4.5, since);
    }
}

/// The little stick: it peeps out, tiptoes over, taps, and is very pleased.
fn tiptoe(fx: &mut Fx, s: &Strike, stands: P, shoulder: P, dir: f64, far: f64, c: P) {
    const W: f64 = 0.15;
    const TALL: f64 = 2.1;
    let peep = bump(s.on(-4.0, -3.4));
    if s.b < -3.45 {
        // out from behind the ball, and back at once (and as it is gone behind it, it stands beside it)
        let an = -PI / 2.0 - dir * 0.9;
        stick(fx, s.me, polar(s.me, an, 0.7 + 1.2 * peep), LOW, W);
        return;
    }
    let start = (s.me.0 - dir * 1.3, s.me.1 + 0.5);
    let out = pop(s.on(-3.55, -3.25));
    let run = s.on(-3.0, -0.32) * 9.0;
    let hop = run.fract();
    let (mut foot, mut lift, mut lean) = (
        along(start, stands, (run.floor() + eio(hop)) / 9.0),
        0.42 * bump(hop),
        -dir * (0.22 - 0.3 * hop),
    );
    if s.b > -0.32 {
        (foot, lift) = (stands, 0.0);
        // it bends back, and tik
        let back = eio(s.on(-0.32, -0.1)) * (1.0 - ei(seg(s.age, -0.045, 0.0)));
        lean = dir * 0.35 * back;
    }
    let mut h = MID + 0.2;
    let whack = s.since(1.0);
    // it ducks away from under the big one, hops for joy, and rides off on it
    if s.age > 0.12 {
        lean = dir * 0.12;
        let away = eio(seg(s.age, 0.14, 0.42));
        foot = (foot.0 + dir * 1.1 * away, foot.1 + 0.35 * away);
    }
    if whack > 0.0 {
        let joy = seg(whack, 0.2, 0.86) * 3.0;
        lift = 1.0 * bump(joy.fract()) * f64::from(joy < 3.0);
        lean = 0.24 * sin(TAU * joy * 0.5);
        let (butt, tip, high, shown) = swing(s, c, far);
        let on = eio(s.on(1.95, 2.3));
        if on > 0.0 {
            let seat = along(tip, butt, 0.3);
            foot = along(foot, (seat.0, seat.1 - 0.5), on);
            lift = 1.5 * bump(on);
            h = high + 0.6;
        }
        if shown < 0.02 {
            return;
        }
    }
    let foot = (foot.0, foot.1 - lift);
    let tall = TALL * out * (1.0 - 0.12 * fade(s.age, 0.1) * f64::from(s.age > 0.0));
    let mut tip = (foot.0 + tall * sin(lean), foot.1 - tall * cos(lean));
    let tap = ei(seg(s.age, -0.045, 0.0)) * (1.0 - eio(seg(s.age, 0.05, 0.14)));
    tip = along(tip, shoulder, tap);
    stick(fx, foot, tip, h, W);
    if lift < 0.05 && s.b < -0.32 {
        fx.puff(up(foot, 0.4), 0.28, SCRAP, seg(hop, 0.0, 0.4), s.seed + run as u64);
    }
    fx.star(up(shoulder, MID + 0.5), 0.8, HICKORY_HI, s.age, s.seed + 1);
}

/// What it leaves: the dot of the little one, and the trunk's print with the acorn at its end.
fn felled(fx: &mut Fx, s: &Strike) {
    let since = s.since(1.0);
    let (c, far) = behind(s);
    if since < 0.0 || !fx.seen(c, 9.0) {
        return;
    }
    let to = |x: f64, y: f64| off(polar(c, far, 0.3), far, x, y);
    let w = TRUNK.1;
    let shape = [
        to(0.0, 0.0),
        to(0.3, 0.8 * w),
        to(1.0, 0.75 * w),
        to(1.6, 0.4 * w),
        to(2.2, w),
        to(5.6, w),
        to(5.9, 0.0),
        to(5.6, -w),
        to(2.2, -w),
        to(1.6, -0.4 * w),
        to(1.0, -0.75 * w),
        to(0.3, -0.8 * w),
    ];
    let mut line = smooth(&shape, 3);
    line.push(line[0]);
    fx.press(&shape, 0.35);
    fx.stain().stroke(&line, 0.13, 0.13, hex(0xc79a62), 0.75);
    let dir = -cos(far).signum();
    fx.stain().disc((c.0 + dir * 1.75, c.1 - 0.6), 0.16, hex(0xb98c5c), 0.8);
}

// ---- RIMSHOT: basketball

/// The hoop round the ball at (0, 0), up being up: the middle of its rim and the rim's half width and height.
const RIM: (P, P) = ((0.0, 1.32), (1.14, 0.36));

/// Its back: the board with its square, the pole, the far half of the rim, and the far side of the net.
fn board(fx: &mut Fx, at: P, tilt: f64, k: f64, rattle: f64, h: f64) {
    if k < 0.05 {
        return;
    }
    let ((_, y), (rx, ry)) = RIM;
    let mut t = Tool::new(Place::facing(up(at, h), tilt).scaled(k, k));
    t.bar(-0.16, -0.7, 0.16, 1.6, CHROME_LO).slab(
        &[
            (-1.75, 1.42),
            (1.75, 1.42),
            (2.0, 1.7),
            (2.0, 3.5),
            (1.6, 3.95),
            (-1.6, 3.95),
            (-2.0, 3.5),
            (-2.0, 1.7),
        ],
        CREAM,
    );
    // the square: four bars of pink, and a pink edge
    let glow = mix(PINK, WHITE, 0.6 * rattle.abs().min(1.0));
    for (x0, y0, x1, y1) in [
        (-0.78, 1.72, 0.78, 1.88),
        (-0.78, 2.8, 0.78, 2.96),
        (-0.78, 1.72, -0.62, 2.96),
        (0.62, 1.72, 0.78, 2.96),
        (-1.55, 3.72, 1.55, 3.84),
        (-1.7, 1.5, 1.7, 1.6),
    ] {
        t.bar(x0, y0, x1, y1, glow).flat();
    }
    t.bar(-0.3, y - 0.1, 0.3, y + 0.42, CHROME).metal();
    let y = y + 0.1 * rattle;
    let far: Vec<P> = (0..=12)
        .map(|i| {
            let a = f64::from(i) * PI / 12.0;
            (rx * cos(a), y + ry * sin(a))
        })
        .collect();
    t.taper(&far, 0.1 * k, 0.1 * k, PINK_LO);
    fx.tool(t);
    net(fx, at, tilt, k, rattle, h, false, 0.0);
}

/// Half of the net under the rim: the `near` one with the rim's near half, or the far one. `drop` is how far it is
/// stretched by what falls through it.
#[allow(clippy::too_many_arguments)] // a net's own numbers
fn net(fx: &mut Fx, at: P, tilt: f64, k: f64, rattle: f64, h: f64, near: bool, drop: f64) {
    let ((_, y), (rx, ry)) = RIM;
    let y = y + 0.1 * rattle;
    let side = if near { -1.0 } else { 1.0 };
    let mut t = Tool::new(Place::facing(up(at, h), tilt).scaled(k, k));
    // knots: rows down the net, each half a mesh on from the one above; it is wide enough to see the ball in it
    const ROWS: f64 = 3.0;
    const MESH: f64 = 4.0;
    let knot = |row: f64, i: f64| -> P {
        let u = row / ROWS;
        let wide = lerp(1.0, 0.62, u * u) + if near { 0.1 * bump(u) } else { 0.0 };
        let a = PI * (i + 0.5 * (row % 2.0)) / MESH;
        let low = y - (2.15 + 0.9 * drop) * u;
        (wide * rx * cos(a), low + side * wide * ry * sin(a))
    };
    let col = if near { WIRE } else { mix(WIRE, CHROME_LO, 0.55) };
    let w = if near { 0.045 } else { 0.035 } * k;
    for row in 0..ROWS as i32 {
        for i in 0..=MESH as i32 {
            let (r, a) = (f64::from(row), f64::from(i));
            if a + 0.5 * (r % 2.0) > MESH {
                continue;
            }
            for j in if row % 2 == 0 { [a - 1.0, a] } else { [a, a + 1.0] } {
                if (0.0..=MESH).contains(&(j + 0.5 * ((r + 1.0) % 2.0))) {
                    t.taper(&[knot(r, a), knot(r + 1.0, j)], w, w, col);
                }
            }
        }
    }
    if near {
        let front: Vec<P> = (0..=12)
            .map(|i| {
                let a = f64::from(i) * PI / 12.0;
                (rx * cos(a), y - ry * sin(a))
            })
            .collect();
        t.taper(&front, 0.115 * k, 0.115 * k, PINK);
    }
    fx.tool(t);
}

/// Where the whacked ball is on its way up, round the rim and into the net, `t` beats after the one: from its place, up
/// being up, and how high off the page.
fn rebounds(t: f64, dir: f64) -> (P, f64) {
    let ((_, y), (rx, ry)) = RIM;
    let on = |a: f64, k: f64| (0.66 * k * rx * cos(a), y + 0.62 + 0.9 * k * ry * sin(a));
    let a0 = if dir > 0.0 { PI } else { 0.0 };
    if t < 1.0 {
        // up past the board's top, and down on the rim
        let u = t;
        let (x, top) = on(a0, 1.0);
        (
            (x * eio(u) + dir * 0.7 * bump(u), lerp(0.0, top, u) + 3.6 * bump(u)),
            0.5 + 2.4 * bump(u),
        )
    } else if t < 2.35 {
        // round and round, slower and slower
        let u = seg(t, 1.0, 2.35);
        let a = a0 + dir * TAU * 2.25 * eo(u);
        let p = on(a, lerp(1.0, 0.72, u));
        ((p.0, p.1 + 0.5 * bump(seg(t, 1.0, 1.16))), 0.9)
    } else {
        let u = seg(t, 2.35, 2.62);
        let p = on(a0 + dir * TAU * 2.25, 0.72);
        let sway = ring((t - 2.62).max(0.0), 1.6, 0.8) * f64::from(t > 2.62);
        (along(p, (0.0, -0.14 * sway), ei(u)), 0.9 * (1.0 - u))
    }
}

/// How the rim rattles at `t` beats.
fn rattles(t: f64) -> f64 {
    let hit = |t0: f64, k: f64| if t > t0 { k * ring(t - t0, 5.0, 0.4) } else { 0.0 };
    hit(1.0, 1.0) + hit(1.4, 0.5) + hit(1.9, 0.35) + hit(2.62, 0.6)
}

fn rimshot(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let go = leaves(s, shot);
    let dir = s.dir();
    dribbles(fx, s, go, dir);
    let c = struck(shot);
    // the stick flies over, end over end, and hits from below
    if shot.gone >= 0.0 && shot.age < 0.3 * s.beat {
        let u = shot.u;
        let p = along(
            polar(s.me, s.way, 1.2),
            (c.0 - dir * 0.7, c.1 + 1.5),
            eo(seg(u, 0.0, 0.18)) * 0.0 + u,
        );
        let an = -PI / 2.0 + dir * (0.55 + TAU * 2.0 * (1.0 - u));
        let through = eo(seg(shot.age, 0.0, 0.12));
        let p = (p.0 + dir * 0.35 * through, p.1 - 0.7 * through);
        let k = 1.0 - ei(seg(shot.age, 0.12, 0.3 * s.beat));
        let h = MID + 0.5 + 2.4 * bump(u);
        stick(fx, polar(p, an, -1.5 * k), polar(p, an, 1.5 * k), h, 0.2);
        if u < 1.0 {
            fx.streaks(up(off(p, shot.way, -1.0, 0.0), h), shot.way, 2.4, 1.4, WHITE, 0.85);
        }
    }
    let Some(b) = s.blows.first() else { return };
    let caught = s.given.iter().any(|g| g.what == Wear::Frozen) && !b.popped && !b.shielded;
    let c = b.at;
    // the hoop drops in behind it
    let falls = seg(s.b, -1.35, -0.85);
    if s.age < 0.0 && falls > 0.0 {
        let land = s.since(-0.85);
        let y = c.1 - 11.0 * (1.0 - ei(falls));
        board(
            fx,
            (c.0, y),
            0.05 * ring(land, 4.0, 0.3),
            1.0,
            0.4 * ring(land, 6.0, 0.25),
            LOW,
        );
        fx.dust((c.0, c.1 + 0.4), 1.9, seg(land, 0.0, 0.5), s.seed);
        fx.pose(
            b.ball,
            Pose {
                lift: 0.5 * bump(seg(land, 0.0, 0.22)),
                ..Pose::REST
            },
        );
    }
    if s.age < 0.0 {
        return;
    }
    // CRACK: nothing round, nothing soft
    crack(fx, up((c.0 - dir * 0.3, c.1 + 0.8), MID + 1.2), s.now, dir);
    let t = s.age / s.beat;
    if caught {
        let (p, lift) = rebounds(t, dir);
        fx.pose(
            b.ball,
            Pose {
                off: (p.0, -p.1),
                lift,
                roll: dir * (720.0 * eo(seg(t, 0.0, 2.6)) + 14.0 * ring((t - 2.62).max(0.0), 1.6, 0.8)),
                squash: 0.22 * fade(s.age, 0.12) - 0.2 * fade((t - 1.0).max(0.0), 0.12) * f64::from(t >= 1.0),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        for (t0, k) in [(1.0, 1.5), (1.4, 0.7), (1.9, 0.6)] {
            let (q, _) = rebounds(t0, dir);
            fx.star(
                up((c.0 + 1.4 * q.0, c.1 - q.1 + 0.6), MID + 0.6),
                k,
                PINK,
                s.since(t0),
                s.seed + 5,
            );
        }
        // swish
        let since = s.since(2.6);
        for i in 0..6u64 {
            let u = seg(since, 0.0, 0.35);
            if u > 0.0 && u < 1.0 {
                let x = c.0 + 0.9 * (i as f64 - 2.5) / 2.5;
                let y = c.1 + 1.0 + 1.4 * eo(u);
                fx.trail(MID, &[(x, y - 0.9 * (1.0 - u)), (x, y)], 0.12, WHITE, 1.0 - u);
            }
        }
    } else {
        // nobody comes down: the rim still trembles, and it all folds away
        let k = 1.0 - ei(s.on(1.4, 2.2));
        board(fx, c, 0.3 * (1.0 - k), k, 0.4 * ring(s.age, 6.0, 0.4), LOW);
    }
}

/// A rifle's crack: a black-edged white cross with thin arms.
fn crack(fx: &mut Fx, at: P3, now: f64, dir: f64) {
    let u = seg(now, 0.0, 0.17);
    if u >= 1.0 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, dir * 0.2));
    for i in 0..8 {
        let a = f64::from(i) * PI / 4.0;
        let long = if i % 2 == 0 { 3.6 } else { 1.7 } * (0.75 + 0.35 * eo(u));
        let w = 0.3 * (1.0 - ei(u));
        t.slab(
            &[
                polar((0.0, 0.0), a - 0.9, 0.5 * w),
                polar((0.0, 0.0), a, long),
                polar((0.0, 0.0), a + 0.9, 0.5 * w),
            ],
            WHITE,
        )
        .flat();
    }
    t.dot((0.0, 0.0), 0.55 * (1.0 - u), PINK).flat();
    fx.tool(t);
}

/// The wind-up: its own ball is dribbled, the stick the hand.
fn dribbles(fx: &mut Fx, s: &Strike, go: f64, dir: f64) {
    let b = s.b - go;
    if b >= 0.0 {
        return;
    }
    let on = pop(seg(b, -2.0, -1.8));
    let u = (2.0 * b).rem_euclid(1.0);
    let lift = bump(u);
    let bounce = s.since((s.b * 2.0).floor() / 2.0);
    let ready = eio(seg(b, -0.35, 0.0));
    fx.pose(
        s.who,
        Pose {
            off: (0.0, -1.5 * lift * on),
            lift: 1.1 * lift * on,
            squash: (-0.26 * fade(bounce, 0.07) - 0.1 * bump(seg(u, 0.4, 0.6))) * on,
            way: PI / 2.0,
            roll: 24.0 * dir * sin(PI * 2.0 * b),
            ..Pose::REST
        },
    );
    fx.shock((s.me.0, s.me.1 + 0.7), 1.35, seg(bounce, 0.0, 0.22), PINK);
    fx.puff(
        up((s.me.0 - 0.9, s.me.1 + 0.9), 0.4),
        0.35,
        SCRAP,
        seg(bounce, 0.0, 0.4),
        s.seed,
    );
    fx.puff(
        up((s.me.0 + 0.9, s.me.1 + 0.9), 0.4),
        0.35,
        SCRAP,
        seg(bounce, 0.0, 0.4),
        s.seed + 1,
    );
    // the stick on top of it: it goes with it, and pushes it down
    let top = s.me.1 - 1.18 - 1.75 * lift * on;
    let tip = (s.me.0 + 0.1 * dir, top - 0.25 * (1.0 - lift));
    let butt = (s.me.0 - dir * (2.2 - 0.8 * ready), top - 1.9 + 0.5 * (1.0 - lift));
    stick(fx, along(tip, butt, on.max(0.4)), tip, MID + 1.4, 0.2);
}

/// What a caught ball wears for its next turn: the hoop, with the ball in its net.
fn netted(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Frozen {
        return;
    }
    let t = w.age / w.beat;
    let out = w.ended.map_or(0.0, |e| seg(e, 0.0, 0.55));
    if out >= 1.0 {
        return;
    }
    // at the end it is hauled up and off, and the ball drops out of the net
    let at = (w.at.0, w.at.1 - 9.0 * ei(out));
    let rattle = rattles(t) + 0.12 * fade(w.t - (w.t / w.beat).floor() * w.beat, 0.1) * f64::from(t > 3.0);
    let tilt = 0.03 * rattle;
    board(fx, at, tilt, 1.0, rattle, LOW);
    if t > 2.44 {
        let drop = 0.7 * bump(seg(t, 2.5, 2.95)) + 0.12 * ring((t - 2.95).max(0.0), 1.6, 0.6);
        net(fx, at, tilt, 1.0, rattle, MID + 0.2, true, drop);
    } else {
        net(fx, at, tilt, 1.0, rattle, LOW + 0.1, true, 0.0);
    }
}

/// What it leaves: the lines of a court round the place, painted on the page.
fn court(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.first() else { return };
    let a = 0.75 * seg(s.age, 0.2, 0.7);
    if a <= 0.0 || !fx.seen(b.at, 5.0) {
        return;
    }
    let (x, y) = b.at;
    let line = hex(0xf08cb4);
    let mut pen = fx.stain();
    pen.arc((x, y), 3.7, 0.16, 0.12, PI - 0.12, line, a)
        .arc((x, y + 2.3), 1.25, 0.13, 0.0, PI, line, a)
        .line((x - 1.25, y - 0.9), (x - 1.25, y + 2.3), 0.13, line, a)
        .line((x + 1.25, y - 0.9), (x + 1.25, y + 2.3), 0.13, line, a)
        .line((x - 1.25, y + 2.3), (x + 1.25, y + 2.3), 0.13, line, a)
        .line((x - 4.4, y - 0.95), (x + 4.4, y - 0.95), 0.16, line, a)
        .line((x - 3.67, y + 0.4), (x - 3.67, y - 0.95), 0.16, line, a)
        .line((x + 3.67, y + 0.4), (x + 3.67, y - 0.95), 0.16, line, a);
}

// ---- BUZZ ROLL: a saw from below

/// The cut: how far round the enemy it runs, the way the saw comes to it, and which way round it goes.
struct Cut {
    c: P,
    r: f64,
    /// From before the shooter to the circle, meeting it along its edge.
    comes: Vec<P>,
    /// Where on the circle it comes in, and 1 clockwise or -1.
    from: f64,
    turn: f64,
}

fn cut(s: &Strike) -> Cut {
    let c = s.spot();
    let r = (0.78 * s.reach).clamp(2.5, 3.1);
    let from = angle(c, s.me);
    // (so that it stands up from the page on its way over, not down)
    let turn = if cos(from) < 0.0 { -1.0 } else { 1.0 };
    let edge = polar(c, from, r);
    let start = polar(s.me, s.way, 1.7);
    let l = dist(start, edge);
    let comes = curve(start, polar(edge, from - turn * PI / 2.0, 0.55 * l), edge, 26);
    Cut {
        c,
        r,
        comes,
        from,
        turn,
    }
}

impl Cut {
    /// How far round it is at the beat `b`, 0 to 1: a quarter an eighth, each with a bite.
    fn round(&self, b: f64) -> f64 {
        let q = (b * 2.0).clamp(0.0, 4.0);
        (q.floor() + 0.45 * q.fract() + 0.55 * eio(q.fract())).min(4.0) / 4.0
    }

    /// Where the saw is at the beat `b`, and the way it runs.
    fn at(&self, b: f64) -> (P, f64) {
        if b < 0.0 {
            let u = seg(b, -2.0, 0.0);
            along_path(&self.comes, 0.55 * u + 0.45 * ei(u))
        } else {
            let a = self.from + self.turn * TAU * self.round(b);
            (polar(self.c, a, self.r), a + self.turn * PI / 2.0)
        }
    }

    /// The slit it has cut by the beat `b`: on its way over, and round.
    fn slit(&self, b: f64) -> (Vec<P>, Vec<P>) {
        let u = seg(b, -2.0, 0.0);
        let n = ((0.55 * u + 0.45 * ei(u)) * self.comes.len() as f64) as usize;
        let to = self.round(b);
        let arc = (0..=(48.0 * to) as usize)
            .map(|i| polar(self.c, self.from + self.turn * TAU * (i as f64 / 48.0).min(to), self.r))
            .collect();
        (self.comes[..n.min(self.comes.len())].to_vec(), arc)
    }
}

/// The saw: a steel blade with the two sticks it is still turning in it, standing `out` (0 to 1) of the page along the
/// way `way`, its round side to the `side` it leans to.
#[allow(clippy::too_many_arguments)] // a saw's own numbers
fn saw(fx: &mut Fx, at: P, h: f64, r: f64, way: f64, side: f64, turned: f64, out: f64) {
    if out < 0.04 {
        return;
    }
    const TEETH: f64 = 18.0;
    let to = |a: f64, k: f64| -> P {
        // round from the slit's one end over the top to the other
        off(
            at,
            way,
            k * r * cos(a),
            side * (k * r * sin(a) - (1.0 - out) * r).max(0.0),
        )
    };
    let tooth = |a: f64| {
        let u = ((a + turned) * TEETH / TAU).rem_euclid(1.0);
        0.87 + 0.13 * u
    };
    let arc = |k: f64, teeth: bool| -> Vec<P> {
        (0..=90)
            .map(|i| {
                let a = f64::from(i) * PI / 90.0;
                to(a, if teeth { tooth(a) } else { k })
            })
            .collect()
    };
    let mut t = Tool::new(Place::page(h));
    t.slab(&arc(1.0, true), CHROME)
        .slab(&arc(0.8, false), mix(CHROME, CHROME_LO, 0.55))
        .flat()
        .slab(&arc(0.74, false), CHROME)
        .flat();
    for i in 0..2 {
        // the sticks, blurred: a fan and a rod
        let a = (-turned + f64::from(i) * PI).rem_euclid(TAU);
        if a < PI {
            let fan = |by: f64| to((a + by).clamp(0.0, PI), 0.78);
            t.slab(&[at, fan(-0.05), fan(0.25), fan(0.5)], mix(PINK, WHITE, 0.55))
                .glass(0.6);
            t.taper(&[at, to(a, 0.78)], 0.13, 0.09, HICKORY).flat();
        }
    }
    t.slab(&arc(0.26, false), PINK)
        .flat()
        .slab(&arc(0.1, false), INK)
        .flat();
    fx.tool(t);
}

fn buzz_roll(fx: &mut Fx, s: &Strike) {
    let k = cut(s);
    let r = k.r - 0.95;
    for q in s.blows.iter().filter(|q| q.landed()) {
        // (the shared star of a special has a frame of ink behind it: a flash)
        fx.star(up(q.rim, MID + 1.0), 1.0, PINK, q.now, s.seed + q.i as u64);
    }
    fx.no_ring();
    rolls(fx, s, r);
    // the piece of page inside: it shakes as it is cut round, then hangs by nothing; then it drops
    let drop = s.since(2.75);
    let fell = pop(seg(drop, 0.0, 0.14));
    let buzz = if s.b < 2.0 { seg(s.b, 0.0, 0.1) } else { 0.0 };
    let shake = (0.05 * buzz * sin(s.t * 160.0), 0.05 * buzz * cos(s.t * 131.0));
    if s.b > 0.0 {
        let loose = 0.02 * sin(s.t * 9.0) * s.on(1.0, 2.0);
        let disc: Vec<P> = (0..28).map(|i| polar(k.c, f64::from(i) * TAU / 28.0, k.r)).collect();
        fx.slide(
            &disc,
            k.turn * (loose * (1.0 - fell) + 0.15 * fell),
            (shake.0, shake.1 + 0.1 * fell),
        );
    }
    slit(fx, &k, s.b, fell);
    // the saw runs
    let up_ = pop(s.on(-2.15, -1.9)) * (1.0 - ei(s.on(2.0, 2.35)));
    let (at, way) = k.at(s.b.min(2.0));
    if s.b > -2.15 && up_ > 0.0 {
        let turned = 34.0 * s.t;
        saw(fx, at, MID - 0.2, r, way, k.turn, turned, up_);
        // sawdust: a fan thrown back out of the slit
        for i in 0..16u64 {
            let own = (s.t * 4.5 + rnd(s.seed, i)).fract();
            let a = way + PI - k.turn * (0.15 + 0.75 * rnd(s.seed + 1, i));
            let p = polar(at, a, 0.7 + 4.2 * eo(own));
            let col = [HICKORY_HI, SCRAP, HICKORY, PINK][(i % 4) as usize];
            fx.band(
                MID + 0.4 + 1.4 * bump(own),
                vec![(p, 0.13 * (1.0 - own)), (polar(p, a, 0.24), 0.11 * (1.0 - own))],
                col,
                0.0,
                i % 4 == 0,
                1.0,
            );
        }
        fx.lit(up(at, 2.0), GLOW, 0.5 * up_, 3.0);
    }
    // a bite on every eighth, where the blade is on the glass
    if let Some(b) = s.blows.first() {
        let there = !s.blows.iter().any(|q| q.ball == b.ball && q.popped);
        for i in 0..4 {
            let since = s.since(0.5 * f64::from(i));
            let a = k.from + k.turn * TAU * 0.25 * f64::from(i);
            let bite = polar(k.c, a, 1.0);
            fx.embers(
                up(bite, MID + 0.5),
                Some(a - k.turn * 1.2),
                since,
                0.5,
                14,
                11.0,
                PINK,
                s.seed + i as u64,
            );
        }
        if there {
            let look = k.round(s.b) * 360.0 * k.turn;
            let brace = s.on(2.2, 2.7) * (1.0 - seg(drop, 0.0, 0.08));
            fx.pose(
                b.ball,
                Pose {
                    off: (1.6 * shake.0, 1.6 * shake.1 + 0.1 * fell),
                    roll: look,
                    squash: -0.12 * eio(brace) - 0.22 * fade(drop, 0.1) + 0.08 * ring(drop, 5.0, 0.3),
                    way: PI / 2.0,
                    size: 1.0 - 0.07 * fell * (1.0 - s.on(3.7, 4.3)),
                    ..Pose::REST
                },
            );
        }
    }
    if drop > 0.0 {
        // clonk
        fx.ripple(k.c, k.r + 4.0 * drop, 1.0, 1.0, 0.3 * (1.0 - seg(drop, 0.0, 0.5)));
        for j in 0..13u64 {
            let an = (j as f64 + 0.6 * rnd(s.seed, j)) * TAU / 13.0;
            let u = seg(drop, 0.0, 0.32 + 0.22 * rnd(s.seed, 40 + j));
            fx.puff(
                up(polar(k.c, an, k.r + 0.1 + 0.8 * eo(u)), 0.4),
                0.45 + 0.25 * rnd(s.seed, 60 + j),
                SCRAP,
                u,
                s.seed + j,
            );
        }
    }
    clatter(fx, s, &k);
}

/// The slit in the page: dark, with a pale torn edge; when the piece has dropped, its hole's shadow.
fn slit(fx: &mut Fx, k: &Cut, b: f64, fell: f64) {
    let (comes, arc) = k.slit(b);
    let mut pen = fx.paper();
    for line in [&comes, &arc] {
        if line.len() > 1 {
            let edge: Vec<P> = line.iter().map(|p| (p.0 + 0.05, p.1 + 0.07)).collect();
            pen.stroke(&edge, 0.2, 0.2, WHITE, 0.75)
                .stroke(line, 0.17, 0.17, DARK, 1.0);
        }
    }
    if fell > 0.0 {
        pen.arc(k.c, k.r - 0.02, 0.28, 0.0, TAU, DARK, 1.0)
            .arc(k.c, k.r - 0.3, 0.42, PI * 0.95, PI * 1.85, DARK, 0.42 * fell)
            .arc(k.c, k.r + 0.22, 0.1, PI * 0.05, PI * 0.8, WHITE, 0.8 * fell);
    }
}

/// The wind-up: a roll on its own head, faster and faster; the sticks are two fans, are a wheel, are a saw, and it drops
/// into the page.
fn rolls(fx: &mut Fx, s: &Strike, r: f64) {
    if s.b >= -1.9 {
        return;
    }
    let out = pop(s.on(-4.0, -3.75));
    // how often it has struck: from six a second to thirty
    let v = s.on(-4.0, -2.75);
    let struck = 2.0 * s.beat * (6.0 * v + 11.0 * v * v);
    let wheel = eio(s.on(-2.85, -2.55));
    let falls = ei(s.on(-2.3, -2.05));
    let hub = along((s.me.0, s.me.1 - 1.3), polar(s.me, s.way, 1.7), eio(s.on(-2.75, -2.1)));
    let hub = (hub.0, hub.1 - 1.9 * bump(s.on(-2.85, -2.05)));
    let turned = 34.0 * s.t;
    if wheel < 1.0 {
        for side in [-1.0, 1.0] {
            let beat = sin(PI * struck + if side > 0.0 { PI / 2.0 } else { 0.0 }).abs();
            let butt = (s.me.0 + side * 1.75, s.me.1 - 1.75);
            let tip = (s.me.0 - side * 0.3, s.me.1 - 0.95 - 0.95 * beat);
            let spin = turned + if side > 0.0 { PI } else { 0.0 };
            let (butt, tip) = (along(butt, hub, wheel), along(tip, polar(hub, spin, 0.9 * r), wheel));
            // the blur of it: a fan that fills as it gets faster
            if v > 0.25 && wheel <= 0.0 {
                let mut t = Tool::new(Place::page(MID + 0.9));
                let low = (s.me.0 - side * 0.3, s.me.1 - 0.95);
                t.slab(
                    &[butt, (low.0, low.1 - 1.0), (low.0 - side * 0.2, low.1 - 0.4), low],
                    mix(PINK, WHITE, 0.6),
                )
                .glass(0.55 * v);
                fx.tool(t);
            }
            stick(fx, along(tip, butt, out), tip, MID + 1.0, 0.16);
        }
    }
    if wheel > 0.3 {
        // the whole wheel: two halves of a saw
        let size = r * seg(wheel, 0.3, 1.0) * lerp(0.8, 1.0, falls);
        let h = MID + 1.0 + 1.5 * bump(s.on(-2.85, -2.05));
        saw(fx, hub, h, size, s.way, -1.0, -turned, 1.0);
        if falls < 0.6 {
            saw(fx, hub, h, size, s.way + PI, -1.0, -turned + PI, 1.0);
        }
    }
    let shake = 0.08 * v * (1.0 - wheel);
    fx.pose(
        s.who,
        Pose {
            off: (shake * sin(s.t * 150.0), 0.06 * v * sin(PI * 2.0 * struck).abs()),
            squash: -0.14 * wheel * (1.0 - falls),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

/// When the saw has gone under, its two sticks are thrown out of the slit, smoking, and roll off.
fn clatter(fx: &mut Fx, s: &Strike, k: &Cut) {
    let since = s.since(2.3);
    let leave = ei(s.on(3.7, 4.4));
    if since <= 0.0 || leave >= 1.0 {
        return;
    }
    let from = polar(k.c, k.from, k.r);
    let u = seg(since, 0.0, 0.42);
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let lie = off(polar(from, k.from, 1.5), k.from, 0.3 * side, 0.55 * side);
        let p = along(from, lie, eo(u));
        let p = (p.0, p.1 - 2.6 * bump(u) + 7.0 * leave);
        let an = 0.5 + 1.9 * i as f64 + side * TAU * (1.0 - eo(u)) + 3.0 * leave;
        let h = 0.5 + 0.2 * i as f64 + 2.8 * bump(u);
        stick(
            fx,
            polar(p, an, -1.35),
            polar(p, an, 1.35),
            if u < 1.0 { h.max(MID) } else { h },
            0.16,
        );
        for j in 0..3u64 {
            let v = (since * 1.6 + f64::from(j as u32) / 3.0).fract();
            if u >= 1.0 {
                let q = polar(p, an, 1.3);
                fx.puff(
                    up((q.0 + 0.2 * sin(4.0 * v), q.1 - 1.3 * v), 1.0),
                    0.26,
                    hex(0xcfc8c4),
                    0.25 + 0.75 * v,
                    s.seed + j,
                );
            }
        }
    }
}

/// What it leaves: the ball lives on its sunken piece of page from now on, and the slit leads there.
fn sawn_out(fx: &mut Fx, s: &Strike) {
    let k = cut(s);
    if s.b < 4.4 || !fx.seen(k.c, 9.0) {
        return;
    }
    slit(fx, &k, s.b, 1.0);
}
