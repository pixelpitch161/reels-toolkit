//! SNARE DRUM's show ([`Show`]): its four attacks as Bar Fight's page draws them. All it has is two sticks, so the sticks
//! are everything: a beak, what whacks you at a hoop, a circular saw; and a snare is a trap.
//!
//! - Ordinary, Paradiddle (straight, four quick hits): a drumstick looks out from behind its ball, and is the beak of a
//!   woodpecker: it flies over and pecks, tok tok tok TOK. What comes of it, by turns: it is stuck, and pulls itself out
//!   like a cork; the enemy sat in an egg cup, and out of its shell comes a chick that takes the bird for its mother; or it
//!   is a house: a roof, a door, a perch, and it moves in, until the house shakes it out again.
//! - LV2, FLAM (2 shots): a mousetrap with a wedge of cheese, its spring the snare's own wire. The enemy smells it, comes
//!   nearer, half a ball a beat, touches it: tick. Nothing happens; it looks at us. SNAP. It has a waist for a while.
//! - LV3, RIMSHOT (freeze): basketball. The enemy is whacked up at a hoop, runs round and round on its rim, and lies there.
//!   The stick stands beside it, looks closer, and gives it the smallest of pushes: it drops into the net and hangs there
//!   for its next turn.
//! - LOW, BUZZ ROLL (big ring): its sticks roll so fast that they are a circular saw, which saws the enemy out of the page,
//!   once round. Silence. The piece drops: clonk, one centimetre.
//!
//! From Boxing: only the sticks, the pink and the wires of its snare. New: the rest.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    seg, sin, smooth,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, INK, LOW, MID, On, P3, Place, Pose, SCRAP, Shot, Show, Strike, Tool, WHITE, Wear, Worn,
    hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(paradiddle).hit(TOK),
    lv2: Act::new(flam).marks(crumbs).hit(Hit {
        star: 0.0,
        light: 0.3,
        dust: 0.0,
        ..Hit::FULL.in_col(PINK)
    }),
    lv3: Act::new(rimshot).marks(court).hit(Hit {
        star: 0.0,
        light: 0.3,
        ..Hit::FULL.in_col(PINK)
    }),
    low: Act::new(buzz_roll).marks(sawn_out).hit(Hit {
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

/// A blade's steel, and the ring ground into it.
const STEEL: Col = hex(0xd5dfec);
const STEEL_LO: Col = hex(0x7f8fab);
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

/// How big it is: it stands a head higher than two balls.
const BIRD: f64 = 1.55;

const PERCHED: Bird = Bird {
    feet: (0.0, 0.0, MID),
    face: 1.0,
    size: BIRD,
    lean: 0.0,
    nod: 0.0,
    wings: None,
    crest: 0.6,
    held: None,
    roll: 0.0,
    eye: 1.0,
};

/// Its head round `head` on the page of `t`, its beak pointing `nod` up: hot pink with a crest, and a drumstick for a
/// beak; `k` is how big that page is drawn.
fn head_of(t: &mut Tool, head: P, nod: f64, crest: f64, eye: f64, k: f64) {
    let hd = |x: f64, y: f64| rot(head, nod, (x, y));
    let c = crest;
    t.slab(
        &[
            hd(0.36, 0.26),
            hd(0.2 - 0.1 * c, 0.52 + 0.68 * c),
            hd(-0.08, 0.5),
            hd(-0.4 - 0.12 * c, 0.52 + 0.66 * c),
            hd(-0.36, 0.34),
            hd(-0.92, 0.3 + 0.44 * c),
            hd(-0.45, 0.02),
        ],
        PINK,
    )
    .slab(&egg(head, nod, 0.5, 0.46), PINK)
    .slab(&egg(hd(0.06, -0.19), nod - 0.1, 0.36, 0.18), CREAM)
    .flat()
    // the beak: a drumstick
    .taper(&[hd(0.36, -0.03), hd(1.12, -0.03)], 0.19 * k, 0.14 * k, HICKORY)
    .taper(&[hd(1.12, -0.03), hd(1.42, -0.03)], 0.12 * k, 0.07 * k, HICKORY)
    .slab(&egg(hd(1.56, -0.03), nod, 0.22, 0.16), HICKORY_HI)
    .slab(&[hd(0.5, 0.15), hd(0.68, 0.14), hd(0.68, -0.2), hd(0.5, -0.21)], CREAM)
    .flat();
    if eye > 0.2 {
        t.dot(hd(0.14, 0.16), 0.21 * eye * k, WHITE)
            .flat()
            .dot(hd(0.21, 0.16), 0.1 * k, INK)
            .flat();
    } else {
        t.taper(&[hd(-0.02, 0.18), hd(0.3, 0.18)], 0.045 * k, 0.045 * k, INK)
            .flat();
    }
}

/// The bird: a pink head, a white front, dark wings barred with white, and a drumstick for a beak.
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
            for x in [0.4, 0.82, 1.24] {
                t.slab(
                    &[
                        rot(at, an, (x, 0.24)),
                        rot(at, an, (x + 0.24, 0.24)),
                        rot(at, an, (x + 0.16, -0.22)),
                        rot(at, an, (x - 0.08, -0.22)),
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
        CREAM,
    );
    // the neck: the longer it is pulled, the thinner
    let thin = (0.75 / dist(neck, head).max(0.75)).max(0.42) * k;
    t.taper(&[body(0.98, 0.02), head], 0.38 * thin, 0.36 * thin, PINK);
    match w.wings {
        Some(a) => wing(&mut t, body(0.8, -0.05), PI - a - w.lean * 0.3, COAT, true),
        None => {
            t.slab(
                &of(&[
                    (1.02, -0.1),
                    (0.84, -0.42),
                    (0.4, -0.52),
                    (-0.4, -0.46),
                    (-0.1, -0.2),
                    (0.5, -0.02),
                    (1.02, -0.1),
                ]),
                COAT,
            );
            for a in [0.06, 0.34, 0.62] {
                t.taper(&[body(a, -0.42), body(a + 0.12, -0.14)], 0.075 * k, 0.075 * k, CREAM)
                    .flat();
            }
        }
    }
    head_of(&mut t, head, w.nod, w.crest, w.eye, k);
    fx.tool(t);
}

/// How far from where its beak comes down its feet are, for a bird as big as 1.
const REACH: P = (1.23, 0.11);

/// Where its feet are, `k` big, when its beak is to come down on `tip`.
fn feet_for(tip: P, dir: f64, k: f64) -> P {
    (tip.0 - dir * REACH.0 * k, tip.1 + REACH.1 * k)
}

/// Its body as it pecks: `v` from -1, far back, to 1, its beak in the glass (how it leans, and where its beak points).
fn swung(v: f64) -> (f64, f64) {
    (lerp(-0.55, 0.3, 0.5 * (v + 1.0)), lerp(0.5, -1.08, 0.5 * (v + 1.0)))
}

/// It stands there and pecks: its beak comes down on each of `pecks` (the beat, and where), the last time from further back.
fn pecking(s: &Strike, pecks: &[(f64, P)], dir: f64, k: f64) -> Bird {
    let last = pecks.len() - 1;
    let feet = |p: P| feet_for(p, dir, k);
    let i = (0..=last).rev().find(|&i| s.b >= pecks[i].0 - 0.25).unwrap_or(0);
    let (t, tip) = pecks[i];
    let dt = (s.b - t) * s.beat;
    let before = if i > 0 { pecks[i - 1].1 } else { tip };
    let hop = eio(seg(s.b, t - 0.25, t - 0.1));
    let at = along(feet(before), feet(tip), hop);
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
    let (lean, nod) = swung(v);
    Bird {
        feet: up(
            (at.0, at.1 - 0.9 * bump(hop) * f64::from(dist(before, tip) > 0.6)),
            MID + 0.4,
        ),
        face: dir,
        size: k,
        lean,
        nod,
        crest: 0.35 + 0.65 * (-v).max(0.0),
        eye: if v > 0.5 { 0.0 } else { 1.0 },
        ..PERCHED
    }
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
    // (its three ways are for one enemy with nothing over it: a dome, a miss it only pecks at)
    let one = first.on == On::Ball
        && s.blows.iter().all(|b| !b.shielded)
        && stops.iter().all(|q| dist(q.1, stops[0].1) < 1.5);
    match s.nth % 3 {
        1 if one => hatches(fx, s, first, &stops, dir),
        2 if one => moves_in(fx, s, first, &stops, dir),
        _ => hammers(fx, s, first, &stops, dir),
    }
}

/// The beat from which the ball is gone, if it goes.
fn goes_at(s: &Strike) -> Option<f64> {
    (s.blows.iter())
        .filter(|q| q.popped && !q.friendly)
        .map(|q| 0.5 * q.slot as f64)
        .reduce(f64::min)
}

/// When it is over there, beats before the first peck.
const THERE: f64 = 0.36;

/// On its way over the page to where its feet `lands`, wings beating; what it brings is drawn at its claws. Whether it is
/// still on its way.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // a flight's own numbers
fn flies_over(
    fx: &mut Fx,
    s: &Strike,
    first: &Shot,
    lands_at: P,
    dir: f64,
    size: f64,
    brings: Option<&dyn Fn(&mut Fx, P3, f64)>,
) -> bool {
    let go = leaves(s, first);
    let arrives = lands(s, first) - THERE;
    if s.b >= arrives {
        return false;
    }
    let u = seg(s.b, go, arrives);
    let start = (s.me.0, s.me.1 - 0.95);
    let p = along(start, lands_at, 0.35 * u + 0.65 * eio(u));
    let near = seg(u, 0.78, 1.0);
    let at = up((p.0, p.1 - 1.5 * bump(u)), MID + 0.6 + 1.6 * bump(u));
    fx.streaks(
        up(off((at.0, at.1), first.way, -1.6, 0.0), at.2),
        first.way,
        2.8 * bump(u),
        1.5,
        WHITE,
        0.8,
    );
    if let Some(what) = brings {
        what(
            fx,
            up(claws((at.0, at.1), dir), at.2 - 0.1),
            0.2 * sin(TAU * 3.0 * first.gone),
        );
    }
    woodpecker(
        fx,
        &Bird {
            feet: at,
            face: dir,
            size: size * lerp(0.75, 1.0, eo(u)),
            lean: lerp(1.15, -0.35, eio(near)),
            nod: lerp(0.12, 0.3, near),
            wings: Some(0.45 + 1.05 * sin(TAU * 6.0 * first.gone)),
            crest: 0.2 + 0.8 * near,
            ..PERCHED
        },
    );
    true
}

/// Where what it carries hangs as it flies with its feet at `p`.
fn claws(p: P, dir: f64) -> P {
    (p.0 + 0.1 * dir, p.1 + 0.8)
}

/// The first way: it hammers the enemy into the page like a nail, and its beak gets stuck.
fn hammers(fx: &mut Fx, s: &Strike, first: &Shot, stops: &[(f64, P)], dir: f64) {
    let last = stops.len() - 1;
    // (down on its head, on the side where the bird stands)
    let head = |c: P| (c.0 - 0.12 * dir, c.1 - 0.5);
    let pecks: Vec<(f64, P)> = stops.iter().map(|&(t, c)| (t, head(c))).collect();
    let (t_last, c_last) = stops[last];
    let since = (s.b - t_last) * s.beat;
    for (i, &(t, c)) in pecks.iter().enumerate() {
        let k = if i == last { 1.5 } else { 1.05 };
        fx.star(up(c, MID + 0.1), k, PINK, s.since(t), s.seed + 20 + i as u64);
    }
    // the page cracks round it, further at every peck
    let hits = stops.iter().filter(|q| s.b >= q.0).count() as f64;
    if hits > 0.0 && first.on == On::Ball {
        let u = (hits - 1.0 + eo(seg(s.since(stops[hits as usize - 1].0), 0.0, 0.1))) / stops.len() as f64;
        let a = 1.0 - s.on(3.0, 3.9);
        fx.cracks(stops[0].1, 1.3 + 1.7 * u, 9, 1.0, 0.95 * a, s.seed + 5);
    }
    if flies_over(fx, s, first, feet_for(pecks[0].1, dir, BIRD), dir, BIRD, None) {
        return;
    }
    let mut bird = pecking(s, &pecks, dir, BIRD);
    if since < 0.045 {
        if goes_at(s).is_some_and(|b| s.b >= b) {
            // nothing left to sit on
            bird.wings = Some(0.5 + 1.0 * sin(TAU * 7.0 * s.t));
        }
        woodpecker(fx, &bird);
        return;
    }
    let on_ball = stops.len() == s.shots.len() && s.shots[last].on == On::Ball && goes_at(s).is_none_or(|b| b > t_last);
    if on_ball {
        stuck(fx, s, bird, c_last, since);
    } else {
        // off it goes, over the ball and out
        let u = seg(since, 0.1, 1.2);
        (bird.lean, bird.nod) = (lerp(-0.2, 0.9, eo(u)), 0.1);
        bird.wings = Some(0.5 + 1.0 * sin(TAU * 6.0 * since));
        let feet = bird.feet;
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
    let (lean, nod) = swung(1.0);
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
    let plop = (c.0 - dir * 0.35, c.1 - 0.7);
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
    tumbles_off(fx, bird, dir, t);
}

/// Head over heels, then it finds its wings, and is gone: `t` seconds since it was thrown off.
fn tumbles_off(fx: &mut Fx, bird: Bird, dir: f64, t: f64) {
    let u = seg(t, 0.0, 0.62);
    if u >= 1.0 {
        return;
    }
    let over = eo(seg(t, 0.0, 0.34));
    let p = (
        bird.feet.0 - dir * (2.6 * eo(u) + 6.0 * ei(u)),
        bird.feet.1 - 1.6 * bump(0.5 * u + 0.1) - 4.0 * ei(u),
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
            held: None,
            ..bird
        },
    );
}

// (the second way: an egg)

const SHELL: Col = hex(0xfffaf0);
const FLUFF: Col = hex(0xffe989);
const FLUFF_LO: Col = hex(0xf2bf45);
/// The rim of the broken shell round the ball's top: its corners from left to right, balls from the ball's middle, up
/// being up.
const TORN: [P; 9] = [
    (-1.0, 0.62),
    (-0.74, 0.3),
    (-0.5, 0.66),
    (-0.24, 0.32),
    (0.02, 0.7),
    (0.28, 0.3),
    (0.52, 0.64),
    (0.78, 0.3),
    (1.0, 0.62),
];

/// The top of the shell, lying `at` (where the ball's middle would be), its torn edge below: an egg's cap, a chick's hat.
fn shell_cap(fx: &mut Fx, at: P3, roll: f64, k: f64, cracks: usize) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let mut pts: Vec<P> = (0..=12)
        .map(|i| {
            let a = 0.5 + (PI - 1.0) * f64::from(i) / 12.0;
            (1.12 * cos(a), 0.02 + 1.36 * sin(a))
        })
        .collect();
    pts.extend(TORN);
    t.slab(&pts, SHELL);
    for (i, line) in [
        [(-0.36, 1.24), (-0.18, 0.98), (-0.44, 0.8), (-0.2, 0.52)],
        [(-0.36, 1.24), (0.0, 1.06), (0.12, 0.8), (0.42, 0.76)],
        [(-0.36, 1.24), (-0.6, 0.98), (-0.72, 0.72), (-0.98, 0.7)],
    ]
    .iter()
    .enumerate()
    {
        if i < cracks {
            t.taper(line, 0.05 * k, 0.035 * k, INK).flat();
        }
    }
    fx.tool(t);
}

/// An egg cup, white with pink stripes, its bowl round the ball at `at`.
fn egg_cup(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.slab(&[(-0.3, -1.2), (0.3, -1.2), (0.42, -1.72), (-0.42, -1.72)], WHITE)
        .oval((0.0, -1.78), 1.02, 0.26, WHITE)
        .slab(
            &smooth(
                &[
                    (-1.22, -0.42),
                    (-1.1, -0.86),
                    (-0.72, -1.26),
                    (0.0, -1.4),
                    (0.72, -1.26),
                    (1.1, -0.86),
                    (1.22, -0.42),
                    (0.6, -0.62),
                    (0.0, -0.68),
                    (-0.6, -0.62),
                    (-1.22, -0.42),
                ],
                2,
            ),
            WHITE,
        );
    for x in [-0.72, 0.0, 0.72] {
        let y = -0.68 + 0.12 * (x / 0.72) * (x / 0.72);
        t.slab(
            &[
                (1.05 * x - 0.15, y - 0.02),
                (1.05 * x + 0.15, y - 0.02),
                (0.78 * x + 0.12, -1.3 + 0.12 * f64::abs(x)),
                (0.78 * x - 0.12, -1.3 + 0.12 * f64::abs(x)),
            ],
            PINK,
        )
        .flat();
    }
    fx.tool(t);
}

/// The chick, its middle at `at`: yellow fluff, two big eyes, and a very small drumstick; its wings `flap`, its legs `run`
/// (without: it sits in the egg), its shell on its head.
fn chick(fx: &mut Fx, at: P3, face: f64, k: f64, flap: f64, run: Option<f64>, hat: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.0).scaled(k * face, k));
    if let Some(u) = run {
        for i in [0.0, 0.5] {
            let a = 0.9 * sin(TAU * (u + i));
            t.taper(
                &[(0.0, -0.4), (0.55 * sin(a), -0.95), (0.55 * sin(a) + 0.24, -0.95)],
                0.09 * k,
                0.07 * k,
                HICKORY_LO,
            );
        }
    }
    t.slab(&egg((0.0, 0.0), 0.0, 0.74, 0.7), FLUFF);
    for x in [-1.0, 1.0] {
        let a = 0.5 + 0.9 * flap;
        t.slab(
            &[
                (0.52 * x, 0.14),
                rot((0.6 * x, 0.0), x * a, (0.62 * x, 0.12)),
                rot((0.6 * x, 0.0), x * a, (0.5 * x, -0.2)),
                (0.56 * x, -0.3),
            ],
            FLUFF_LO,
        );
    }
    t.dot((-0.16, 0.14), 0.2 * k, WHITE)
        .flat()
        .dot((0.38, 0.14), 0.2 * k, WHITE)
        .flat()
        .dot((-0.1, 0.14), 0.1 * k, INK)
        .flat()
        .dot((0.44, 0.14), 0.1 * k, INK)
        .flat()
        .taper(&[(0.2, -0.1), (0.72, -0.16)], 0.12 * k, 0.09 * k, HICKORY)
        .dot((0.8, -0.17), 0.15 * k, HICKORY_HI);
    fx.tool(t);
    let top = Place::facing(at, 0.0).scaled(k * face, k).point((0.0, -0.08));
    shell_cap(fx, up(top, at.2 + 0.05), 0.12 * face * sin(TAU * hat), 0.74 * k, 1);
}

/// The second way: the enemy is an egg in its cup; a peck, a crack; and out of it comes a chick, which takes the
/// woodpecker for its mother.
fn hatches(fx: &mut Fx, s: &Strike, first: &Shot, stops: &[(f64, P)], dir: f64) {
    let c = stops[0].1;
    let last = stops.len() - 1;
    let gone = goes_at(s);
    // it hatches at the last peck; out of one that is gone at once
    let hatch = gone.map_or(stops[last].0, |b| b.min(stops[last].0)) + 0.08;
    let jumps = hatch + 0.3;
    let flees = jumps + 0.62;
    // (it stands higher here: a size smaller, or its crest is behind the bars)
    const K: f64 = 1.36;
    let pecks: Vec<(f64, P)> = stops
        .iter()
        .enumerate()
        .filter(|(_, q)| q.0 < hatch)
        .map(|(i, &(t, _))| (t, (c.0 - dir * (0.42 - 0.1 * (i % 2) as f64), c.1 - 1.12)))
        .collect();
    let feet = feet_for(pecks[0].1, dir, K);
    // the cup: it comes in its claws, and is under the enemy as that comes down again
    let (cup, set) = (
        |fx: &mut Fx, at: P3, roll: f64| egg_cup(fx, up((at.0, at.1 + 0.7), at.2), roll, 0.9),
        -THERE,
    );
    let there = eio(s.on(set, set + 0.24));
    let leaves_ = ei(s.on(flees + 0.7, flees + 1.1));
    if s.b >= set {
        let from = claws(feet, dir);
        let p = along((from.0, from.1 + 0.7), c, there);
        egg_cup(
            fx,
            up((p.0, p.1 + 0.3 * leaves_), MID + 0.25),
            0.1 * (1.0 - there),
            lerp(0.9, 1.0, there) * (1.0 - leaves_),
        );
    }
    let hits = pecks.iter().filter(|q| s.b >= q.0).count();
    // the ball: an egg, taller than wide, until it is let go
    let home = eio(s.on(flees + 0.6, flees + 0.9));
    if let Some(b) = s.blows.first() {
        let hop = bump(s.on(set - 0.1, set + 0.24));
        let after = s.since(hatch);
        fx.pose(
            b.ball,
            Pose {
                off: (0.0, -0.75 * hop),
                lift: 1.0 * hop,
                squash: (0.13 * there + 0.12 * ring(after, 3.5, 0.4)) * (1.0 - home),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
    // its shell: whole at first; then only its torn rim, with somebody in it
    let shell = pop(s.on(set, set + 0.3)) * (1.0 - leaves_);
    if s.b < hatch {
        let hop = 0.75 * bump(s.on(set - 0.1, set + 0.24));
        let shakes = 0.05 * hits as f64 * sin(38.0 * s.t) * f64::from(hits > 1);
        shell_cap(
            fx,
            up((c.0 + 0.4 * shakes, c.1 - hop), MID + 0.35),
            0.6 * shakes,
            shell,
            hits,
        );
    }
    for (i, &(t, p)) in pecks.iter().enumerate() {
        let k = if i + 1 == pecks.len() { 1.35 } else { 0.95 };
        fx.star(up(p, MID + 0.5), k, PINK, s.since(t), s.seed + 20 + i as u64);
        fx.chips(
            up(p, MID + 0.6),
            None,
            s.since(t),
            0.6,
            5,
            5.0,
            SHELL,
            s.seed + 30 + i as u64,
        );
    }
    // the chick
    let out = s.since(hatch);
    if out >= 0.0 {
        let (d, sits) = (-dir, (c.0, c.1 - 1.2));
        let j = s.on(jumps, jumps + 0.3);
        // down beside the cup, where it looks up to her; and after her
        let runs = s.on(flees + 0.12, flees + 1.05);
        let down = (c.0 + d * 2.5, c.1 + 1.15);
        let (p, step) = if j < 1.0 {
            let p = along(sits, down, j);
            ((p.0, p.1 - 1.5 * bump(j) + 1.0 * (1.0 - pop(seg(out, 0.0, 0.14)))), 0.0)
        } else {
            let step = (s.since(jumps + 0.3) * 4.5).fract();
            ((down.0 + d * 8.5 * runs, down.1 - 0.5 * bump(step)), step)
        };
        // it looks at us; and then only at her
        let looks = if j < 1.0 { -d } else { d };
        let flap = if j > 0.0 { 0.2 + 0.8 * sin(TAU * 7.0 * s.t) } else { 0.0 };
        if runs < 1.0 {
            chick(
                fx,
                up(p, MID + 0.42 + 1.2 * bump(j)),
                looks,
                1.22,
                flap,
                (j > 0.0).then_some(if runs > 0.0 { 5.0 * s.since(flees) } else { 0.5 * step }),
                2.0 * s.b,
            );
        }
        // the torn rim before it
        let mut t = Tool::new(Place::facing(up(c, MID + 0.48), 0.0).scaled(1.0 - leaves_, 1.0 - leaves_));
        let mut rim: Vec<P> = TORN.to_vec();
        rim.extend((0..=8).map(|i| {
            let x = lerp(1.02, -1.02, f64::from(i) / 8.0);
            (x, 0.08 + 0.24 * (x / 1.02) * (x / 1.02))
        }));
        t.slab(&rim, SHELL);
        if leaves_ < 0.95 {
            fx.tool(t);
        }
        fx.chips(up(sits, MID + 0.8), None, out, 0.8, 9, 7.0, SHELL, s.seed + 40);
    }
    // the bird
    if flies_over(fx, s, first, feet, dir, K, Some(&cup)) {
        return;
    }
    let mut bird = pecking(s, &pecks, dir, K);
    let shock = s.since(hatch + 0.1);
    if shock > 0.0 {
        // aghast; it looks at us; and away, as fast as it can
        let u = s.on(flees, flees + 1.0);
        let back = pop(seg(shock, 0.0, 0.14));
        bird.lean = lerp(-0.2, -0.5, back) + 1.5 * eio(seg(u, 0.0, 0.25));
        bird.nod = lerp(0.2, -0.1, back);
        bird.crest = 1.0;
        bird.eye = 1.55;
        let f = bird.feet;
        bird.feet = up(
            (
                f.0 - dir * (0.4 * back + 10.0 * u * u),
                f.1 - 0.5 * bump(seg(shock, 0.0, 0.2)) - 3.4 * eo(u) * u,
            ),
            MID + 0.6 + 2.0 * u,
        );
        if u > 0.0 {
            bird.face = -dir;
            bird.wings = Some(0.6 + 1.1 * sin(TAU * 8.0 * s.t));
        }
        if u >= 1.0 {
            return;
        }
        // drops of sweat
        fx.splash(
            up((f.0 - 0.2 * dir, f.1 - 3.2), MID + 1.0),
            Some(-PI / 2.0),
            shock,
            0.5,
            6,
            5.0,
            hex(0xbfe6ff),
            s.seed + 50,
        );
    }
    woodpecker(fx, &bird);
}

// (the third way: a house)

/// The roof of a nesting box over the ball at `at`: pink, its gable white.
fn roof(fx: &mut Fx, at: P3, turned: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, turned).scaled(k, k));
    t.slab(&[(-1.16, 0.56), (0.0, 1.62), (1.16, 0.56), (0.0, 0.42)], CREAM)
        .slab(
            &[
                (0.0, 2.12),
                (1.86, 0.5),
                (1.62, 0.18),
                (0.0, 1.56),
                (-1.62, 0.18),
                (-1.86, 0.5),
            ],
            PINK,
        )
        .taper(
            &[(-1.66, 0.42), (0.0, 1.86), (1.66, 0.42)],
            0.06 * k,
            0.06 * k,
            hex(0xffa6cb),
        )
        .flat()
        .dot((0.0, 0.96), 0.17 * k, PINK)
        .flat();
    fx.tool(t);
}

/// The third way: it brings a roof, pecks a round door, knocks in a perch, and has moved in; until the enemy shakes itself
/// like a wet dog.
fn moves_in(fx: &mut Fx, s: &Strike, first: &Shot, stops: &[(f64, P)], dir: f64) {
    let c = stops[0].1;
    let at = |i: usize| stops[i.min(stops.len() - 1)].0;
    let gone = goes_at(s).filter(|b| *b <= at(3));
    let (door, peg, inside) = (at(1), at(2), at(3));
    let throws = inside + 1.35;
    let is = |b: f64| s.b >= b && gone.is_none_or(|g| b <= g);
    // it stands on the left and pecks at the front of it
    let mut pecks = vec![
        (door, (c.0 - 0.3 * dir, c.1 + 0.02)),
        (peg, (c.0 - 0.1 * dir, c.1 + 0.62)),
        (inside, (c.0 - 0.1 * dir, c.1 + 0.05)),
    ];
    if let Some(g) = gone {
        pecks.retain(|q| q.0 <= g);
    }
    let feet = feet_for((c.0 - 0.3 * dir, c.1 + 0.05), dir, BIRD);
    let carries = |fx: &mut Fx, at: P3, roll: f64| roof(fx, up((at.0, at.1 + 1.6), at.2), roll, 0.95);
    let shake = s.on(throws - 0.45, throws - 0.36) * (1.0 - s.on(throws - 0.02, throws));
    let shake = if gone.is_none() { shake } else { 0.0 };
    let (sway, tilt) = (0.16 * shake * sin(62.0 * s.t), 0.3 * shake * sin(62.0 * s.t + 0.6));
    // the roof: thrown over from its claws, and down on the enemy on the one
    let set = -THERE;
    if s.b >= set {
        let u = s.on(set, 0.0);
        let from = claws(feet, dir);
        let p = along((from.0, from.1 + 1.6), c, u);
        let sits = 0.12 * ring(s.age, 5.0, 0.25) * f64::from(s.b >= 0.0);
        let mut lies = (
            (p.0, p.1 - 1.5 * bump(u) - sits),
            MID + 0.45 + 2.0 * bump(u),
            dir * TAU * u,
        );
        let mut k = 1.0;
        let off_ = s.on(throws, throws + 0.75);
        if let Some(g) = gone.filter(|g| s.b > *g) {
            // nobody under it any more: down it comes, on the bare mat; or on the bird's own head
            let falls = s.since(g);
            lies.0.1 += lerp(0.0, 0.85, ei(seg(falls, 0.05, 0.2))) - 0.35 * bump(seg(falls, 0.2, 0.34));
            lies.2 = 0.1 * ring(falls - 0.2, 4.0, 0.3);
            let worn = eio(s.on(g + 0.85, g + 1.1));
            lies.0.1 -= 2.1 * worn;
            lies.1 += 0.3 * worn;
            k = 1.0 - ei(s.on(3.1, 3.5));
        } else if gone.is_none() && off_ > 0.0 {
            lies.0 = (c.0 + dir * 5.0 * off_, c.1 - 3.0 * bump(0.8 * off_));
            lies.1 = MID + 0.6 + 2.0 * bump(off_);
            lies.2 = dir * 7.0 * off_;
            k = 1.0 - ei(seg(off_, 0.6, 1.0));
        } else {
            lies.0.0 += 1.3 * sway;
            lies.2 += tilt;
        }
        roof(fx, up(lies.0, lies.1), lies.2, k);
        fx.star(
            up((c.0 + 1.1 * dir, c.1 - 1.0), MID + 0.1),
            1.15,
            PINK,
            s.age,
            s.seed + 3,
        );
        fx.dust((c.0, c.1 + 0.5), 1.8, seg(s.age, 0.0, 0.5), s.seed + 4);
    }
    let here = (c.0 + sway, c.1);
    // the round door, and the perch: one of its own sticks
    let shut = 1.0 - eio(s.on(throws + 0.1, throws + 0.4));
    if is(door) && gone.is_none_or(|g| s.b <= g) && shut > 0.05 {
        let k = pop(seg(s.since(door), 0.0, 0.1)) * shut;
        let mut t = Tool::new(Place::facing(up(here, MID + 0.36), tilt).scaled(k, k));
        t.dot((0.0, 0.0), 0.56 * k, HICKORY)
            .dot((0.0, 0.0), 0.43 * k, DARK)
            .flat();
        fx.tool(t);
    }
    if is(peg) && gone.is_none_or(|g| s.b <= g) && shut > 0.05 {
        let falls = s.on(throws, throws + 0.4);
        let knock = 0.25 * fade(s.since(peg), 0.12);
        let q = (here.0, here.1 + 0.78 + 1.4 * falls * falls);
        stick(
            fx,
            (q.0, q.1 - 0.12),
            (q.0 - 0.5 * dir, q.1 + 0.62 + knock),
            MID + 0.5,
            0.15 * shut.max(0.1),
        );
    }
    for (i, &(t, p)) in pecks.iter().enumerate() {
        fx.star(
            up(p, MID + 0.5),
            if i == 2 { 1.4 } else { 1.0 },
            PINK,
            s.since(t),
            s.seed + 20 + i as u64,
        );
        fx.chips(
            up(p, MID + 0.6),
            None,
            s.since(t),
            0.45,
            4,
            7.0,
            HICKORY_HI,
            s.seed + 30 + i as u64,
        );
    }
    if let Some(b) = s.blows.first().filter(|_| gone.is_none()) {
        let u = s.since(throws);
        fx.pose(
            b.ball,
            Pose {
                off: (sway, -0.5 * bump(seg(u, 0.0, 0.25))),
                roll: tilt * 57.0 + dir * 20.0 * ring(u, 2.4, 0.5),
                squash: -0.2 * fade(s.age, 0.14) * f64::from(s.b >= 0.0)
                    + 0.18 * bump(s.on(throws - 0.7, throws - 0.45))
                    + 0.16 * ring(u, 4.0, 0.4),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
    // the bird
    if flies_over(fx, s, first, feet, dir, BIRD, Some(&carries)) {
        return;
    }
    let mut bird = if pecks.is_empty() {
        Bird {
            feet: up(feet, MID + 0.4),
            face: dir,
            ..PERCHED
        }
    } else {
        pecking(s, &pecks, dir, BIRD)
    };
    if s.b < 0.3 && gone.is_none_or(|g| g > 0.0) {
        // it looks how it sits
        (bird.lean, bird.nod, bird.crest) = (-0.3, -0.25 + 0.2 * fade(s.age, 0.3), 1.0);
        bird.eye = 1.2;
    }
    if let Some(g) = gone.filter(|g| s.b > *g + 0.1) {
        // it looks at what is left of its house, goes under it, and wears it
        let goes_in = s.on(g + 0.6, g + 0.95);
        let to = (c.0 - 0.2 * dir, c.1 + 0.95);
        let f = along((bird.feet.0, bird.feet.1), to, eio(goes_in));
        let flies = ei(s.on(3.0, 3.5));
        bird.feet = up((f.0, f.1 - 0.8 * bump(goes_in) - 1.2 * flies), MID + 0.4);
        (bird.lean, bird.nod) = (lerp(0.15, 0.0, goes_in), lerp(-0.45, 0.0, goes_in));
        bird.size = BIRD * lerp(1.0, 0.8, goes_in) * (1.0 - flies);
        bird.crest = 1.0 - goes_in;
        bird.eye = 1.5 - 1.5 * f64::from((s.b * 2.0).rem_euclid(1.0) > 0.8 && goes_in >= 1.0);
        woodpecker(fx, &bird);
        return;
    }
    if s.b < inside - 0.02 || gone.is_some() {
        woodpecker(fx, &bird);
        return;
    }
    let u = s.since(inside);
    let dives = seg(u, 0.0, 0.13);
    if dives < 1.0 {
        // TOK: and it is in
        let p = along((bird.feet.0, bird.feet.1), (c.0, c.1 + 0.4), ei(dives));
        bird.feet = up(p, MID + 0.45);
        (bird.lean, bird.nod) = (1.2, -0.1);
        bird.size = BIRD * (1.0 - 0.8 * ei(dives));
        woodpecker(fx, &bird);
    } else if s.b < throws {
        // it looks out of the door, to one side, to the other, and is at home
        let out = pop(s.on(inside + 0.25, inside + 0.4)) * (1.0 - ei(s.on(throws - 0.45, throws - 0.36)));
        if out > 0.05 {
            let face = if s.b < inside + 0.62 { -dir } else { dir };
            let mut t = Tool::new(
                Place::facing(up((here.0, here.1 + 0.1), MID + 0.6), tilt).scaled(0.92 * out * face, 0.92 * out),
            );
            let calm = s.b > inside + 0.62;
            head_of(
                &mut t,
                (0.0, 0.0),
                0.08,
                0.75,
                if calm { 0.0 } else { 1.15 },
                0.92 * out,
            );
            fx.tool(t);
        }
    } else {
        let t = s.since(throws);
        fx.star(up(c, MID + 0.5), 1.6, PINK, t, s.seed + 61);
        fx.scraps(up(c, MID + 0.6), t, 0.8, 9, 6.0, CREAM, s.seed + 62);
        bird.feet = up((c.0 - 1.7 * dir, c.1 + 0.3), MID + 0.6);
        tumbles_off(fx, bird, dir, t);
    }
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
        stick(fx, s.me, polar(s.me, an, 0.8 + 1.5 * peep - nod), LOW, 0.22);
        fx.star(
            up(polar(s.me, an, 2.0), MID),
            0.7,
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
            size: 0.75 * BIRD * (0.6 + 0.4 * rise),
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

// ---- FLAM: a mousetrap

/// The trap, from its middle toward the one it is for: where its spring lies, how long its bar's arms are, and its board
/// (its two ends, and half its width).
const SPRING: f64 = -0.3;
const ARM: f64 = 2.1;
const BOARD: (f64, f64, f64) = (-2.8, 2.55, 1.5);
/// Where the ball lies as the bar comes down on its middle, and how far it has come from its mat for the cheese.
const CLOSES: f64 = SPRING + ARM;
const LURED: f64 = 1.5;
/// The beats: it lies there, it snaps, it lets go.
const LAID: f64 = -3.45;
const SNAP: f64 = 1.0;
const PLOP: f64 = 2.5;

const PLANK: Col = hex(0xf0cf96);
const PLANK_LO: Col = hex(0xc79a5c);
const CHEESE: Col = hex(0xffc933);
const CHEESE_HI: Col = hex(0xfff0a6);
const CHEESE_LO: Col = hex(0xd98f1a);

/// The ball the trap is for, the trap's middle, and the way from the one to the other (1 right, -1 left).
fn baited(s: &Strike) -> (P, P, f64) {
    let c = s
        .blows
        .first()
        .map_or_else(|| s.shots.last().map_or(s.to, struck), |b| b.at);
    let dir = if c.0 >= s.me.0 { 1.0 } else { -1.0 };
    (c, (c.0 - dir * (LURED + CLOSES), c.1 + 0.1), dir)
}

/// How far the one that smells the cheese has come: half a ball a beat, and then its nose is on it.
fn lured(b: f64) -> (f64, f64) {
    let mut far = 0.0;
    let mut hop = 0.0;
    for t in [-3.0, -2.0, -1.0] {
        far += eio(seg(b, t, t + 0.4)) * LURED / 3.0;
        hop += bump(seg(b, t, t + 0.4));
    }
    (far, hop)
}

/// A wedge of cheese, `k` of its size, its middle at `at`.
fn cheese(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.slab(
        &[(-0.78, 0.02), (0.34, 0.56), (0.78, 0.1), (0.78, -0.46), (-0.78, -0.46)],
        CHEESE,
    )
    .slab(&[(-0.78, 0.02), (0.34, 0.56), (0.78, 0.1)], CHEESE_HI)
    .flat()
    .slab(
        &[(-0.78, -0.46), (0.78, -0.46), (0.78, -0.34), (-0.78, -0.34)],
        CHEESE_LO,
    )
    .flat();
    for (x, y, r) in [
        (-0.42, -0.16, 0.13),
        (0.12, -0.2, 0.17),
        (0.54, -0.08, 0.11),
        (0.3, 0.27, 0.09),
    ] {
        t.oval((x, y), r, 0.8 * r, CHEESE_LO).flat();
    }
    fx.tool(t);
}

/// The trap without its bar, at `at`, `k` of its size: the board, the plate for the cheese, and the spring, which is the
/// snare's own silver wire.
fn board_of(fx: &mut Fx, at: P3, roll: f64, dir: f64, k: f64, plate: f64) {
    let (x0, x1, w) = BOARD;
    let mut t = Tool::new(Place::facing(at, roll).scaled(dir * k, k));
    // (one flat tone but for its lower edge: a plate as big as this is all shade else)
    t.bar(x0, -w, x1, w, PLANK_LO)
        .flat()
        .bar(x0, -w + 0.17, x1, w, PLANK)
        .flat()
        .bar(x0, w - 0.1, x1, w, mix(PLANK, WHITE, 0.6))
        .flat();
    for (y, a, b) in [
        (-0.85, -2.4, 0.4),
        (0.7, -1.2, 2.1),
        (-1.2, 0.3, 2.3),
        (1.18, -2.5, -0.7),
    ] {
        t.taper(
            &[(a, y), (b, y + 0.05)],
            0.03 * k,
            0.012 * k,
            mix(PLANK, PLANK_LO, 0.55),
        )
        .flat();
    }
    // a pink band at each end, as its shell has
    t.bar(x0 + 0.12, -w + 0.06, x0 + 0.36, w - 0.06, PINK)
        .flat()
        .bar(x1 - 0.36, -w + 0.06, x1 - 0.12, w - 0.06, PINK)
        .flat();
    // the plate, on its hinge
    t.bar(0.0, -0.62 + 0.05 * plate, 0.98, 0.5 + 0.05 * plate, CHROME_LO)
        .metal();
    t.taper(&[(SPRING, -1.2), (SPRING, 1.2)], 0.3 * k, 0.3 * k, CHROME)
        .metal();
    for i in 0..8 {
        let y = -1.02 + 0.29 * f64::from(i);
        t.taper(
            &[(SPRING - 0.24, y - 0.08), (SPRING + 0.24, y + 0.08)],
            0.045 * k,
            0.045 * k,
            COAT,
        )
        .flat();
    }
    fx.tool(t);
}

/// Its bar, a bow of thick wire, turned by `over` on the spring: 0 cocked, `PI` closed.
fn bow(fx: &mut Fx, at: P3, roll: f64, dir: f64, k: f64, over: f64) {
    let (c, z) = (cos(over), sin(over).max(0.0));
    let x = SPRING - ARM * c;
    // (it comes up toward us on its way over)
    let w = 1.12 * (1.0 + 0.2 * z);
    let mut t = Tool::new(Place::facing(at, roll).scaled(dir * k, k));
    let r = 0.13 * k * (1.0 + 0.5 * z);
    t.taper(&[(SPRING, -1.12), (x, -w), (x, w), (SPRING, 1.12)], r, r, WIRE)
        .metal();
    // two knobs at its corners: what lies under it is pinched between them
    for y in [-w, w] {
        t.dot((x, 0.92 * y), 0.36 * k * (1.0 + 0.3 * z), CHROME).metal();
    }
    fx.tool(t);
}

fn flam(fx: &mut Fx, s: &Strike) {
    let (c, trap, dir) = baited(s);
    let b = s.b;
    let first = s.blows.iter().find(|q| dist(q.at, c) < 0.1);
    let ball = first.map(|q| q.ball);
    let mine = |q: &&Blow| Some(q.ball) == ball;
    // (it is gone from the beat on which it pops; one under a dome does not come at all)
    let gone = s
        .blows
        .iter()
        .filter(mine)
        .filter(|q| q.popped)
        .map(|q| 0.5 * q.slot as f64)
        .fold(9.0, f64::min);
    let domed = s.blows.iter().filter(mine).any(|q| q.shielded);
    let held = ball.is_some() && !domed && gone > SNAP;
    let since = s.since(SNAP);
    // it comes sliding over the page and stops before the enemy's mat
    let slides = eo(s.on(-4.0, LAID));
    let mut at = along((s.me.0 + 1.5 * dir, s.me.1), trap, slides);
    let mut roll = dir * (0.35 * (1.0 - slides) + 0.05 * ring(s.since(LAID).max(0.0), 3.0, 0.25));
    let mut h = LOW;
    // the plate gives a hair; and then all of it jumps
    let tick = if b >= 0.0 { ring(s.age, 6.0, 0.2) } else { 0.0 };
    if since > 0.0 {
        at.1 -= 0.5 * bump(seg(since, 0.0, 0.16));
        roll += dir * 0.07 * ring(since, 4.0, 0.3);
    }
    let mut k = pop(s.on(-4.0, -3.8));
    if held && b >= PLOP {
        // it springs off the page on its spring, head over heels
        let u = s.on(PLOP, PLOP + 1.1);
        at = (at.0 - dir * 8.5 * u, at.1 - 3.4 * bump(0.72 * u));
        roll -= dir * 5.4 * u;
        h = MID + 1.0 + 3.0 * bump(u);
        k *= 1.0 - ei(seg(u, 0.6, 1.0));
    } else if !held && b >= SNAP {
        // it has caught nobody, and hops about for rage
        let hops = s.on(1.6, 3.1) * 3.0;
        at.1 -= 0.55 * bump(hops.fract()) * f64::from(hops < 3.0);
        roll += dir * 0.09 * sin(TAU * hops * 0.5) * f64::from(hops < 3.0);
        k *= 1.0 - ei(s.on(3.4, 3.9));
    }
    if k < 0.03 {
        return;
    }
    let trembles = 0.03 * sin(s.t * 75.0) * s.on(0.3, 0.9) * f64::from(b < SNAP);
    let snaps = ei(seg(since, -0.07, 0.0));
    let over = PI * snaps + trembles - 0.16 * (ring(since.max(0.0), 5.0, 0.16).abs()) * f64::from(since > 0.0);
    board_of(fx, up(at, h), roll, dir, k, -tick);
    let there = |x: f64, y: f64| Place::facing(up(at, h), roll).scaled(dir * k, k).point((x, y));
    // the bar, cocked under a hook, or over whoever it has
    let bar = if snaps > 0.0 && b < PLOP { MID + 0.7 } else { h + 0.05 };
    bow(fx, up(at, bar), roll, dir, k, over);
    if b < 0.0 || since < 0.0 {
        // the hook that holds it: it springs off at the tick
        let away = if b < 0.0 { 0.0 } else { eo(seg(s.age, 0.0, 0.3)) };
        let mut t = Tool::new(Place::facing(up(at, h + 0.1), roll).scaled(dir * k, k));
        t.taper(
            &[(-2.62, 0.9 * away), (0.1, 0.02 + 1.7 * away)],
            0.07 * k,
            0.05 * k,
            WIRE,
        );
        if away < 1.0 {
            fx.tool(t);
        }
    }
    // the cheese: it smells; it hops at the tick; the snap throws it up, and it comes down on a head
    let sits = there(0.42, 0.2 + 0.06 * tick);
    let (far, hop) = lured(b);
    let head = if held {
        (trap.0 + dir * CLOSES, c.1 - 1.0)
    } else {
        (c.0 + 0.4 * dir, c.1 + 0.4)
    };
    let bonk = 2.0;
    if since < 0.0 {
        cheese(
            fx,
            up(sits, h + 0.3),
            0.06 * dir * sin(TAU * 0.5 * b) + 0.12 * tick,
            1.1 * k,
        );
        scent(fx, s, (sits.0, sits.1 - 0.5), (c.0 - dir * (far + 0.8), c.1 - 0.35));
    } else {
        let u = s.on(SNAP, bonk);
        let v = s.on(bonk, bonk + 0.9);
        let rolls = (head.0 + dir * 3.0 * eo(v), head.1 + 2.2 * v - 1.0 * bump(v));
        let p = if v > 0.0 { rolls } else { along(sits, head, u) };
        let p = (p.0, p.1 - 3.0 * bump(u) * f64::from(v <= 0.0));
        let gone = 1.0 - ei(s.on(3.4, 3.8));
        cheese(
            fx,
            up(p, MID + 0.8 + 2.5 * bump(u)),
            dir * (TAU * u + 5.0 * eo(v)),
            gone,
        );
        fx.star(
            up((head.0, head.1 + 0.2), MID + 0.3),
            1.0,
            CHEESE_HI,
            s.since(bonk),
            s.seed + 5,
        );
    }
    if since >= 0.0 {
        let hit = (trap.0 + dir * CLOSES, c.1);
        fx.star(
            up(hit, LOW + 0.2),
            if held { 2.9 } else { 2.0 },
            PINK,
            since,
            s.seed + 7,
        );
        fx.dust(at, 2.6, seg(since, 0.0, 0.7), s.seed + 8);
        fx.chips(
            up(there(BOARD.1, 0.0), MID),
            None,
            since,
            0.8,
            9,
            8.0,
            PLANK,
            s.seed + 9,
        );
        fx.flash(up(hit, 3.0), GLOW, 1.0, 4.0, since);
    }
    if b >= 0.0 {
        fx.star(up(there(1.0, 0.1), MID + 0.2), 0.8, CHEESE_HI, s.age, s.seed + 1);
    }
    let Some(ball) = ball.filter(|_| !domed && b < gone) else {
        return;
    };
    // what it is for: it sniffs, it comes, it touches; nothing happens, it looks at us; and then
    let sniffs = 0.09 * bump((4.0 * b).rem_euclid(1.0)) * f64::from(b > -3.3 && b < -0.2) * (1.0 - hop);
    let nose = 0.12 * ei(s.on(-0.3, 0.0)) * (1.0 - eio(s.on(0.12, 0.35)));
    let looks = eio(s.on(0.3, 0.5)) * f64::from(b < SNAP);
    let mut pose = Pose {
        off: (-dir * (far + nose), -0.35 * hop),
        roll: -dir * 57.0 * far * (1.0 - looks),
        size: 1.0 + 0.07 * looks,
        lift: 0.5 * looks,
        squash: sniffs,
        way: PI / 2.0,
        ..Pose::REST
    };
    if since >= 0.0 && b < PLOP {
        // it is wider than it was: a bulge to each side of the bar; it tugs on two and a half
        let tug = bump(s.on(1.45, 1.75)) + ei(s.on(2.15, PLOP));
        pose = Pose {
            off: (-dir * LURED + dir * 0.35 * tug, 0.05 * ring(since, 5.0, 0.3)),
            squash: 0.34 + 0.12 * tug + 0.1 * ring(since, 4.0, 0.3),
            way: 0.0,
            ..Pose::REST
        };
        fx.pose(ball, pose);
        return;
    }
    if b >= PLOP {
        // plop: home it flies, with a waist
        let u = s.on(PLOP, PLOP + 0.45);
        let since = s.since(PLOP);
        let landed = s.since(PLOP + 0.45);
        pose = Pose {
            off: (-dir * LURED * (1.0 - eo(u)), -1.5 * bump(u)),
            lift: 1.6 * bump(u),
            squash: 0.34 * ring(since, 2.6, 0.55) - 0.16 * fade(landed, 0.14) * f64::from(landed >= 0.0),
            way: 0.0,
            roll: dir * 20.0 * ring(since, 1.5, 0.6),
            ..Pose::REST
        };
        let at = (c.0 + pose.off.0, c.1 + pose.off.1);
        let a = 1.0 - s.on(3.2, 3.8);
        // the groove round its middle
        let groove: Vec<(P, f64)> = (0..=8)
            .map(|i| {
                let v = lerp(-1.0, 1.0, f64::from(i) / 8.0);
                (
                    (at.0 + 0.16 * dir * (1.0 - v * v), at.1 + 0.9 * v),
                    0.085 * (1.0 - 0.6 * v * v),
                )
            })
            .collect();
        fx.band(MID + 0.3 + pose.lift, groove, COAT, 0.0, false, 0.75 * a);
        fx.star(up((c.0 - dir * LURED, c.1), MID + 0.2), 1.3, WIRE, since, s.seed + 12);
    }
    fx.pose(ball, pose);
}

/// What it smells: a ribbon that winds from the cheese to its nose.
fn scent(fx: &mut Fx, s: &Strike, from: P, to: P) {
    let u = eo(s.on(-3.5, -2.9));
    let a = u * (1.0 - s.on(-0.6, -0.2));
    if a <= 0.0 {
        return;
    }
    let pts: Vec<(P, f64)> = (0..=14)
        .map(|i| {
            let v = f64::from(i) / 14.0 * u;
            let p = along(from, to, v);
            let wave = 0.3 * sin(TAU * (1.6 * v - 1.2 * s.t)) * bump(0.15 + 0.7 * v);
            ((p.0, p.1 - 1.1 * bump(v) + wave), 0.11 * bump(0.12 + 0.76 * v) + 0.02)
        })
        .collect();
    fx.band(MID + 0.8, pts, CHEESE_HI, 0.0, true, 0.9 * a);
}

/// What it leaves: the print of its board, and crumbs.
fn crumbs(fx: &mut Fx, s: &Strike) {
    let since = s.since(SNAP);
    let (c, trap, dir) = baited(s);
    if since < 0.0 || !fx.seen(c, 6.0) {
        return;
    }
    let (x0, x1, w) = BOARD;
    let corners = [(x0, -w), (x1, -w), (x1, w), (x0, w)].map(|(x, y)| (trap.0 + dir * x, trap.1 + y));
    fx.press(&corners, 0.4);
    let mut pen = fx.stain();
    for i in 0..4 {
        pen.line(corners[i], corners[(i + 1) % 4], 0.12, PLANK_LO, 0.5);
    }
    for i in 0..9u64 {
        let p = (
            trap.0 + dir * lerp(0.2, 3.4, rnd(s.seed, 70 + i)),
            trap.1 + 1.9 * (rnd(s.seed, 90 + i) - 0.5),
        );
        pen.disc(p, 0.08 + 0.09 * rnd(s.seed, 110 + i), CHEESE, 0.9);
    }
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

/// When, in beats after the one, it has run itself out and lies on the front of the rim; when the stick gives it a push;
/// and when it hangs in the net.
const LIES: f64 = 2.15;
const PUSH: f64 = 3.0;
const IN: f64 = 3.27;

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
    } else if t < LIES {
        // round and round, slower and slower
        let u = seg(t, 1.0, LIES);
        let a = a0 + dir * TAU * 2.25 * eo(u);
        let p = on(a, lerp(1.0, 0.72, u));
        ((p.0, p.1 + 0.5 * bump(seg(t, 1.0, 1.16))), 0.9)
    } else {
        // there it lies, to and fro, and will not fall; a push, and it does
        let p = on(a0 + dir * TAU * 2.25, 0.72);
        let still = 1.0 - eio(seg(t, PUSH - 0.45, PUSH - 0.2));
        let p = (p.0 + 0.3 * dir * still * sin(TAU * 1.7 * (t - LIES)), p.1);
        let u = seg(t, PUSH, IN);
        let sway = ring((t - IN).max(0.0), 1.6, 0.8) * f64::from(t > IN);
        (along(p, (0.0, -0.14 * sway), ei(u)), 0.9 * (1.0 - u))
    }
}

/// How the rim rattles at `t` beats.
fn rattles(t: f64) -> f64 {
    let hit = |t0: f64, k: f64| if t > t0 { k * ring(t - t0, 5.0, 0.4) } else { 0.0 };
    hit(1.0, 1.0) + hit(1.4, 0.5) + hit(1.9, 0.35) + hit(IN, 0.6)
}

fn rimshot(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let go = leaves(s, shot);
    let dir = s.dir();
    dribbles(fx, s, go, dir);
    let c = struck(shot);
    // the stick flies over, end over end, and hits from below (off a dome it only goes on, and is gone)
    let stays = s.blows.first().is_some_and(|b| !b.shielded);
    let gone_by = if stays { 0.0 } else { 0.3 * s.beat };
    if shot.gone >= 0.0 && shot.age < gone_by {
        let u = shot.u;
        let p = along(polar(s.me, s.way, 1.2), (c.0 - dir * 0.7, c.1 + 1.5), u);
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
    if stays {
        by_the_hoop(fx, s, c, t, caught);
    }
    if caught {
        let (p, lift) = rebounds(t, dir);
        fx.pose(
            b.ball,
            Pose {
                off: (p.0, -p.1),
                lift,
                roll: dir * (720.0 * eo(seg(t, 0.0, LIES)) + 14.0 * ring((t - IN).max(0.0), 1.6, 0.8))
                    + if t > LIES { 57.0 * p.0 } else { 0.0 },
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
        let since = s.since(IN - 0.02);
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

/// The stick after its whack, `t` beats on: it comes down on its butt beside the hoop and looks after the ball as that runs
/// round the rim. When the ball lies there and will not fall, it bends over, looks closer, and gives it a push, as small
/// as a push can be. Then it goes home, end over end. (If nobody comes down it stands and looks up, and goes.)
fn by_the_hoop(fx: &mut Fx, s: &Strike, c: P, t: f64, caught: bool) {
    let dir = s.dir();
    let foot = (c.0 - 2.5 * dir, c.1 + 0.6);
    let goes = if caught { 3.45 } else { 2.2 };
    if t >= goes + 0.5 {
        return;
    }
    let falls = seg(t, 0.0, 0.85);
    let away = seg(t, goes, goes + 0.5);
    // how far it leans to the hoop, radians
    let lean = if caught {
        let looks = seg(t, 0.95, 1.05) * (1.0 - seg(t, LIES - 0.1, LIES));
        0.16 * looks * dir * rebounds(t, dir).0.0 + 0.24 * eio(seg(t, LIES, 2.5)) - 0.42 * eio(seg(t, 2.62, 2.86))
            + 0.78 * ei(seg(t, 2.88, PUSH))
            - 0.6 * eo(seg(t, PUSH + 0.04, 3.35))
    } else {
        -0.2 * eio(seg(t, 0.95, 1.2))
    };
    let up_right = -0.5 * PI;
    let stands = polar(foot, up_right + dir * lean, 1.5);
    let hop = 0.4 * bump(seg(t, 0.85, 1.08)) + 0.3 * bump(seg(t, goes - 0.25, goes));
    let mut p = along((c.0 - 0.7 * dir, c.1 + 1.5), stands, eio(falls));
    p.1 -= 2.0 * bump(falls) + hop;
    let mut an = up_right + dir * (lean + lerp(0.55, TAU, falls));
    p.0 -= 7.0 * dir * away;
    p.1 -= 1.8 * bump(away);
    an -= dir * TAU * 1.5 * away;
    let k = 1.0 - ei(seg(away, 0.75, 1.0));
    stick(
        fx,
        polar(p, an, -1.5 * k),
        polar(p, an, 1.5 * k),
        MID + 0.5 + 1.2 * bump(falls) + bump(away),
        0.2,
    );
    fx.puff(up(foot, LOW), 0.5, SCRAP, seg(t, 0.85, 1.35), s.seed + 41);
    if caught {
        fx.star(up(polar(p, an, 1.5), MID + 1.4), 0.5, WHITE, s.since(PUSH), s.seed + 43);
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
    let rattle = rattles(t) + 0.12 * fade(w.t - (w.t / w.beat).floor() * w.beat, 0.1) * f64::from(t > 4.0);
    let tilt = 0.03 * rattle;
    board(fx, at, tilt, 1.0, rattle, LOW);
    if t > PUSH + 0.09 {
        let drop = 0.7 * bump(seg(t, 3.15, 3.6)) + 0.12 * ring((t - 3.6).max(0.0), 1.6, 0.6);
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

/// The saw: a circular blade, big teeth and all, standing `out` (0 to 1) of the page along the way `way`, its round side
/// to the `side` it leans to.
#[allow(clippy::too_many_arguments)] // a saw's own numbers
fn saw(fx: &mut Fx, at: P, h: f64, r: f64, way: f64, side: f64, turned: f64, out: f64) {
    if out < 0.04 {
        return;
    }
    const TEETH: i32 = 12;
    let to = |a: f64, k: f64| -> P {
        // round from the slit's one end over the top to the other
        off(
            at,
            way,
            k * r * cos(a),
            side * (k * r * sin(a) - (1.0 - out) * r).max(0.0),
        )
    };
    let arc = |k: f64| -> Vec<P> { (0..=36).map(|i| to(f64::from(i) * PI / 36.0, k)).collect() };
    let each = TAU / f64::from(TEETH);
    let first = (-turned).rem_euclid(each);
    // each tooth leans the way it runs: a long back, and a front that stands up
    let mut teeth = vec![to(0.0, 0.84)];
    for i in -1..=TEETH / 2 {
        let a = first + each * f64::from(i);
        for (da, k) in [(0.0, 0.8), (0.72, 1.13), (0.86, 1.13), (0.99, 0.8)] {
            let a = a + da * each;
            if (0.0..=PI).contains(&a) {
                teeth.push(to(a, k));
            }
        }
    }
    teeth.push(to(PI, 0.84));
    let mut t = Tool::new(Place::page(h));
    t.slab(&teeth, STEEL)
        .slab(&arc(0.77), STEEL_LO)
        .flat()
        .slab(&arc(0.71), STEEL)
        .flat()
        // (a ring of the drum's own pink, near its rim: in its middle it would make an eye of it)
        .slab(&arc(0.64), PINK)
        .flat()
        .slab(&arc(0.55), STEEL)
        .flat();
    // the light on it stands still while it turns: that is how one sees that it does
    for (a, wide) in [(0.75, 0.13), (1.05, 0.05), (2.25, 0.1)] {
        t.slab(&[to(a, 0.28), to(a - wide, 0.77), to(a + wide, 0.77)], WHITE)
            .flat();
    }
    // its slots, and the nut it is held by
    for i in 0..TEETH / 2 {
        let a = first + each * f64::from(i);
        if (0.12..PI - 0.12).contains(&a) && i % 2 == 0 {
            t.taper(&[to(a, 0.5), to(a, 0.8)], 0.055, 0.055, INK).flat();
        }
    }
    t.slab(&arc(0.27), STEEL_LO).slab(&arc(0.1), INK).flat();
    fx.tool(t);
}

fn buzz_roll(fx: &mut Fx, s: &Strike) {
    let k = cut(s);
    let r = k.r - 0.95;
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
        // sawdust: a plume thrown back out of the slit
        for i in 0..26u64 {
            let own = (s.t * 4.5 + rnd(s.seed, i)).fract();
            let a = way + PI - k.turn * (0.1 + 0.7 * rnd(s.seed + 1, i));
            let p = polar(at, a, 0.7 + 5.4 * eo(own));
            let col = [HICKORY_HI, SCRAP, HICKORY][(i % 3) as usize];
            let w = (0.24 - 0.004 * i as f64) * (1.0 - own);
            fx.band(
                MID + 0.4 + 1.4 * bump(own),
                vec![(p, w), (polar(p, a, 0.34), 0.7 * w)],
                col,
                0.0,
                i % 2 == 0,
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
