//! TROMBONE's show ([`Show`]): the artist. Every other horn plays dots, the trombone draws lines: it wears a crimson beret and
//! paints with a brush as long as a lane, whose handle is its own slide. All four come from its new world in Boxing (HMM.,
//! SAD TROMBONE, LOOK DOWN, JUST PAINT), told anew for a page that lies on a counter.
//!
//! - Ordinary, Hmm.: twirls the brush and paints one wet stroke right up to the enemy: SPLAT. It steps back,
//!   hmm, and adds what was missing: a moustache, and a top hat for the gentleman; the next time a gold picture frame, which
//!   hangs crooked; it puts it straight, and then it hangs crooked the other way; and then two eyes, which look at it.
//!   Who is gone gets a portrait from memory on the bare mat, wings and a halo to it, and that flutters off to heaven.
//! - LV2, SAD TROMBONE (big ring): paints a giant sad face on the page round the enemy; its ball is the nose. Honk, and wah,
//!   wah, wah, waaah: the face gets sadder and cries the whole ring wet. Who was hit has a small rain cloud of its own for as
//!   long as it is weak.
//! - LV3, LOOK DOWN (2 shots): paints a black hole under the enemy, and the hole is real: the paper's edge, the counter's
//!   wood, and then nothing. It looks down, falls in, and a beat later it falls out of the sky, back onto the page.
//! - LOW, JUST PAINT (crash): paints a tunnel and a railway. Nothing happens. Then a real steam train comes out of the
//!   paint, and the enemy bounces along over all its wagons.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, seg, sin, smooth,
    turn,
};
use bf_picture::page::strike::{
    Act, Col, Fx, Hit, INK, LOW, MID, On, P3, Pen, Place, Pose, Shot, Show, Strike, Tool, WHITE, Wear, Worn, blob, hex,
    mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(slide_lance).marks(stroke).hit(Hit {
        star: 0.0,
        dust: 0.4,
        ..Hit::FULL
    }),
    lv2: Act::new(sad_trombone).marks(sad_face).hit(Hit {
        star: 0.0,
        light: 0.4,
        dust: 0.3,
        ..Hit::FULL
    }),
    lv3: Act::new(power_slide).marks(spatter).hit(Hit {
        star: 0.0,
        jolt: 0.4,
        ..Hit::FULL
    }),
    low: Act::new(pedal_tone).marks(railway).hit(Hit {
        star: 0.0,
        dust: 1.4,
        jolt: 0.55,
        ..Hit::FULL
    }),
    wears: Some(worn),
};

const PINK: Col = hex(0xff4fa3);
const SKY: Col = hex(0x35a9f5);
const SUN: Col = hex(0xffd021);
const MINT: Col = hex(0x4fd6a0);
const CRIMSON: Col = hex(0xc8183c);
const BRASS: Col = hex(0xf0ac24);
const STEEL: Col = hex(0xd3dae6);
const BRISTLE: Col = hex(0x7a5236);
/// Black paint.
const TAR: Col = hex(0x17131f);
const GILT: Col = hex(0xe2a21c);

/// Which of its three paints is on the brush this time: never the one that is most like the ball it is meant for (yellow on
/// a gold ball is nothing), and of the two others now the one and now the other.
fn paint(s: &Strike) -> Col {
    let paints = [PINK, SKY, SUN];
    let Some(b) = s.blows.first() else {
        return paints[(s.seed % 3) as usize];
    };
    let like = |col: Col| -> f64 { (0..3).map(|i| (col[i] - b.glass[i]) * (col[i] - b.glass[i])).sum() };
    let nearest = (0..3).fold(0, |a, i| if like(paints[i]) < like(paints[a]) { i } else { a });
    paints[(nearest + 1 + s.nth % 2) % 3]
}

// ---- The artist and its brush

/// The beret drops onto the fighter's ball on the first beat, and stays till the turn is over.
fn beret(fx: &mut Fx, s: &Strike) {
    let k = pop(s.on(-4.0, -3.75)) * (1.0 - ei(s.on(3.7, 4.0)));
    if k <= 0.03 {
        return;
    }
    let dir = s.dir();
    let falls = 1.0 - ei(s.on(-4.0, -3.78));
    let at = (s.me.0 - 0.16 * dir, s.me.1 - 0.86 - 1.4 * falls);
    let mut t = Tool::new(Place::facing(up(at, MID + 0.4), -0.2 * dir).scaled(k, k));
    t.taper(&[(0.05, 0.4), (0.12, 0.78)], 0.09 * k, 0.07 * k, mix(CRIMSON, INK, 0.3));
    t.oval((-0.1 * dir, 0.16), 1.0, 0.44, CRIMSON);
    t.bar(-0.62, -0.26, 0.62, -0.04, mix(CRIMSON, INK, 0.45));
    fx.tool(t);
}

/// The brush with the tip of its hairs at `tip`, pointing to `ang`, `k` its size, `wet` the paint on it, its hairs spread by
/// `press`: silver round the hairs, and its handle the slide of a trombone.
fn brush(fx: &mut Fx, tip: P3, ang: f64, k: f64, wet: Col, press: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::along(tip, ang).scaled(k, k));
    for y in [-0.36, 0.36] {
        t.rod((-5.4, y), (-2.0, y), 0.15 * k, BRASS).metal();
    }
    t.taper(
        &[(-5.4, 0.36), (-5.78, 0.28), (-5.92, 0.0), (-5.78, -0.28), (-5.4, -0.36)],
        0.16 * k,
        0.16 * k,
        BRASS,
    )
    .metal();
    for x in [-4.6, -2.7] {
        t.bar(x - 0.12, -0.52, x + 0.12, 0.52, MINT);
    }
    t.slab(&[(-2.2, -0.46), (-1.4, -0.62), (-1.4, 0.62), (-2.2, 0.46)], STEEL)
        .metal();
    // its hairs: a point, or pressed on the page a broad end with a few tongues
    let fat = 0.62 + 0.3 * press;
    t.slab(
        &[
            (-1.45, -0.58),
            (-0.95, -fat),
            (-0.5, -0.8 * fat),
            (-0.5, 0.8 * fat),
            (-0.95, fat),
            (-1.45, 0.58),
        ],
        BRISTLE,
    );
    let half = [
        (-0.98, fat),
        (-0.5, 0.95 * fat),
        (-0.12 + 0.1 * press, lerp(0.45, 0.74, press) * fat),
        (-0.06 - 0.12 * press, lerp(0.16, 0.36, press) * fat),
    ];
    let mut hairs: Vec<P> = half.iter().map(|p| (p.0, -p.1)).collect();
    hairs.push((0.0, 0.0));
    hairs.extend(half.iter().rev());
    t.slab(&smooth(&hairs, 3), wet);
    fx.tool(t);
}

/// Where a shot ends: the middle of the ball it hits, or the place on the page; and whether it hits a ball.
fn end_of(shot: &Shot) -> (P, bool) {
    let (touch, end) = shot.at(1.0);
    let hits = matches!(shot.on, On::Ball | On::Dome);
    (if hits { off(touch, end, 1.0, 0.0) } else { touch }, hits)
}

/// The brush comes out behind the fighter, twirls twice like a baton, and is drawn back along `aim`.
fn twirls(fx: &mut Fx, s: &Strike, aim: f64, wet: Col, until: f64) {
    let k = pop(s.on(-3.6, -3.35)) * REACHES;
    let spin = eio(s.on(-3.5, until - 0.35));
    let back = eio(s.on(until - 0.4, until));
    let ang = aim - TAU * 2.0 * (1.0 - spin) * s.dir();
    // (it turns round its own middle; drawn back, its tip is at the fighter's rim)
    let tip = polar(s.me, ang, lerp(3.0 * k, 1.05, back));
    let dips = mix(BRISTLE, wet, s.on(-3.3, -3.1));
    brush(fx, up(tip, LOW), ang, k, dips, 0.0);
}

/// How big the brush is.
const REACHES: f64 = 0.92;

// ---- Hmm.: one stroke, and what was missing

fn slide_lance(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    beret(fx, s);
    let wet = paint(s);
    let (c, hits) = end_of(shot);
    let (_, way) = shot.at(1.0);
    if s.b < LEAVES {
        twirls(fx, s, shot.at(0.0).1, wet, LEAVES);
        return;
    }
    let dir = s.dir();
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, -0.25 * fade(s.since(LEAVES), 0.4)),
            roll: -8.0 * dir,
            ..Pose::REST
        },
    );
    // (its handle passes under the fighter's own ball, then it rises)
    let rises = |u: f64| lerp(LOW, MID + 1.0, seg(u * shot.len, 4.0, 7.0));
    if s.b < 0.0 {
        stroke(fx, s);
        let u = ei(s.on(LEAVES, 0.0));
        let (p, a) = shot.at(u);
        brush(fx, up(p, rises(u)), a, REACHES, wet, 0.7);
        return;
    }
    // SPLAT
    let rim = off(c, way, if hits { -1.0 } else { 0.0 }, 0.0);
    fx.splash(up(rim, MID), Some(way), s.age, 0.6, 9, 10.0, wet, s.seed + 1);
    fx.splash(up(rim, LOW), None, s.age, 0.5, 9, 6.0, wet, s.seed + 2);
    // what was missing: a moustache, a frame, or eyes
    let missing = s.nth % 3;
    let framed = missing == 1;
    let stays = s.blows.first().is_some_and(|b| b.landed() && !b.popped && !b.shielded);
    // back a step; it looks at it from the left and from the right; and what was missing
    let steps = eo(s.on(0.12, 0.42));
    let home = if framed {
        eio(s.on(2.75, 3.4))
    } else {
        eio(s.on(2.5, 3.3))
    };
    let hangs = crooked(s.b) * dir;
    let hmm = (bump(s.on(0.35, 0.55)) - bump(s.on(0.5, 0.75))) * 0.3
        + if framed {
            // (its head to the side as the picture hangs)
            0.6 * hangs * (1.0 - home)
        } else {
            0.24 * bump(s.on(1.3, 1.8)) - 0.24 * bump(s.on(1.8, 2.3))
        };
    let dab = |t: f64| ei(s.on(t - 0.14, t)) * (1.0 - eo(s.on(t + 0.04, t + 0.18)));
    let (left, right) = if !stays {
        (0.0, 0.0)
    } else if framed {
        (dab(PUSHES.0), dab(PUSHES.1))
    } else {
        (dab(DABS.0), dab(DABS.1))
    };
    let stand = polar(c, way + PI, if hits { lerp(1.0, 3.0, steps) } else { 3.0 * steps });
    let dabs = left.max(right);
    let low = if missing == 2 { -0.2 } else { 0.5 };
    let spot = if framed {
        // the near corner: up from below, and down from above
        (c.0 - 2.1 * dir, c.1 + if left > right { 1.1 } else { -1.1 })
    } else {
        (c.0 + if left > right { -0.55 } else { 0.55 }, c.1 + low)
    };
    // (of one that is gone it paints a portrait from memory)
    let dead = s.blows.first().is_some_and(|b| b.landed() && b.popped);
    let paints = if dead {
        eio(s.on(0.2, PORTRAIT.0)) * (1.0 - eio(s.on(1.1, 1.35)))
    } else {
        0.0
    };
    let round = eio(s.on(PORTRAIT.0, PORTRAIT.1));
    let spot = if dead {
        polar(c, way + PI + dir * TAU * round, 0.9)
    } else {
        spot
    };
    let tip = along(along(stand, spot, dabs.max(paints)), polar(s.me, s.way, 1.5), home);
    let k = REACHES * (1.0 - ei(seg(home, 0.75, 1.0)));
    let ang = way + hmm * (1.0 - paints) + 0.12 * sin(s.b * PI) * steps * (1.0 - dabs) * (1.0 - paints);
    let high = lerp(rises(1.0), MID + 1.0, eio(s.on(0.1, 0.5))) + 1.4 * bump(home);
    brush(fx, up(tip, high), ang, k, wet, 0.8 * fade(s.age, 0.3) + 0.5 * dabs);
    if dead {
        in_memory(fx, s, c, way, wet);
    }
    let Some(b) = s.blows.first().filter(|_| stays) else {
        return;
    };
    // a dab of it on its cheek, and that runs
    let dries = 1.0 - s.on(3.2, 3.7);
    let mut t = Tool::new(Place::facing(up(off(c, way, -0.62, 0.0), MID + 0.05), 0.0));
    t.slab(&dab_of_paint(eo(s.on(0.1, 1.4)), s.seed), wet)
        .flat()
        .glass(0.95 * dries);
    fx.tool(t);
    if framed {
        frame(fx, s, c);
        let thud = fade(s.since(FRAMED), 0.24);
        fx.pose(
            b.ball,
            Pose {
                squash: -0.18 * thud,
                way: PI / 2.0,
                roll: 57.3 * hangs * (1.0 - s.on(3.0, 3.3)),
                ..Pose::REST
            },
        );
    } else {
        let gone = s.on(3.3, 3.8);
        let done = [DABS.0, DABS.1].map(|b| s.on(b - 0.02, b + 0.1));
        if missing == 2 {
            eyes(fx, c, done, gone, s.b, way + PI);
        } else {
            moustache(fx, c, done[0], done[1], gone, s.b);
            top_hat(fx, c, wet, gone, s.b, dir);
        }
        fx.pose(
            b.ball,
            Pose {
                roll: -9.0 * fade(s.since(DABS.0), 0.3) + 9.0 * fade(s.since(DABS.1), 0.3),
                squash: -0.08 * dabs,
                ..Pose::REST
            },
        );
    }
}

/// A dab of wet paint on glass, on a tool's page: a round splat with two drips of it, `runs` (0 to 1) of their way down.
fn dab_of_paint(runs: f64, seed: u64) -> Vec<P> {
    const R: f64 = 0.42;
    // each drip: how far beside the middle it runs, and how far down
    const DRIPS: [(f64, f64); 2] = [(-0.11, 0.70), (0.19, 0.34)];
    let edge = |x: f64, k: u64| {
        let round = (1.0 - (x / R) * (x / R)).max(0.0).sqrt();
        R * round * (1.0 + 0.16 * sin(13.0 * x + TAU * rnd(seed, 6 + k)))
    };
    let drips = |x: f64| -> f64 {
        (DRIPS.iter())
            .map(|&(at, long)| {
                let d = (x - at) / 0.1;
                long * (1.0 - d * d * d * d).max(0.0)
            })
            .sum()
    };
    let across = |i: i32| R * f64::from(i) / 20.0;
    let top = (-20..=20).map(|i| (across(i), edge(across(i), 0)));
    let low = (-20..=20)
        .rev()
        .map(|i| (across(i), -edge(across(i), 1) - runs * drips(across(i))));
    top.chain(low).collect()
}

/// When the brush leaves the fighter, in beats.
const LEAVES: f64 = -2.0;
/// When it dabs the two halves of the moustache on, and when the frame comes down.
const DABS: (f64, f64) = (0.75, 1.0);
const FRAMED: f64 = 1.0;
/// When it puts the picture straight: the near corner up, and the near corner down.
const PUSHES: (f64, f64) = (1.5, 2.5);

/// How crooked the picture hangs at the beat `b`, for an artist on its left: its near side low as it comes down; put
/// straight on 1.5; on 2 it sinks to the other side; put straight on 2.5.
fn crooked(b: f64) -> f64 {
    let sways = 1.0 + 0.3 * ring(b - FRAMED, 2.5, 0.25);
    let sinks = 1.0 + 0.3 * ring(b - 2.05, 2.5, 0.25);
    let put = |at: f64| eo(seg(b, at - 0.03, at + 0.12));
    0.4 * (put(PUSHES.0) - 1.0) * sways + 0.4 * eio(seg(b, 1.88, 2.05)) * (1.0 - put(PUSHES.1)) * sinks
}

/// From when to when it paints the ring of the portrait of one that is gone.
const PORTRAIT: (f64, f64) = (0.4, 0.9);

/// Whom it has painted off the page gets a portrait from memory on its bare mat at `c`: a ring, a face, two wings, a halo; and
/// that flutters off to heaven.
fn in_memory(fx: &mut Fx, s: &Strike, c: P, way: f64, wet: Col) {
    let u = eio(s.on(PORTRAIT.0, PORTRAIT.1));
    let k = 1.0 - ei(s.on(2.7, 3.2));
    if u <= 0.02 || k < 0.05 {
        return;
    }
    let dir = s.dir();
    let rises = eio(s.on(1.6, 3.2));
    let sways = sin(TAU * 0.75 * (s.b - 1.6)) * seg(rises, 0.0, 0.2);
    let at = (c.0 + 0.45 * sways, c.1 - 3.0 * rises);
    let place = Place::facing(up(at, MID + 0.2 + 2.0 * rises), 0.14 * sways);
    let mut t = Tool::new(place.scaled(k, k));
    let wings = pop(s.on(1.2, 1.4));
    if wings > 0.05 {
        let flap = 0.4 * sin(TAU * 2.0 * s.b);
        for x in [-1.0, 1.0] {
            let q = |a: f64, b: f64| (x * (0.7 + wings * (a - 0.7)), wings * b);
            t.slab(
                &[
                    q(0.7, 0.35),
                    q(1.45, 0.95 + flap),
                    q(2.15, 0.95 + 1.6 * flap),
                    q(2.05, 0.45 + 1.3 * flap),
                    q(1.75, 0.12 + flap),
                    q(1.35, -0.2 + 0.5 * flap),
                    q(0.7, -0.35),
                ],
                WHITE,
            );
        }
    }
    let filled = 0.9 * pop(s.on(PORTRAIT.1 - 0.02, PORTRAIT.1 + 0.12));
    if filled > 0.05 {
        t.oval((0.0, 0.0), filled, filled, mix(wet, WHITE, 0.72));
    }
    let ring: Vec<P> = (0..=28)
        .map(|i| polar((0.0, 0.0), way + PI + dir * TAU * u * f64::from(i) / 28.0, 0.9))
        .map(|(x, y)| (x, -y))
        .collect();
    t.taper(&ring, 0.15, 0.15, wet);
    let face = pop(s.on(0.95, 1.08));
    if face > 0.05 {
        for x in [-0.33, 0.33] {
            t.oval((x, 0.18), 0.12 * face, 0.19 * face, INK).flat();
        }
        let smile = [(-0.36, -0.2), (-0.18, -0.4), (0.18, -0.4), (0.36, -0.2)];
        t.taper(&smooth(&smile, 4), 0.06 * face, 0.06 * face, INK).flat();
    }
    let halo = pop(s.on(1.42, 1.56));
    if halo > 0.05 {
        let round: Vec<P> = (0..=20)
            .map(|i| polar((0.0, 0.0), TAU * f64::from(i) / 20.0, 1.0))
            .map(|(x, y)| (0.62 * halo * x, 1.42 + 0.2 * halo * y))
            .collect();
        t.taper(&round, 0.09, 0.09, hex(0xffd84a));
    }
    fx.tool(t);
}

/// A top hat for the gentleman at `c`, its band in the colour `wet`: it drops onto him on 1.5, and he loses it as it is `gone`.
fn top_hat(fx: &mut Fx, c: P, wet: Col, gone: f64, b: f64, dir: f64) {
    let falls = ei(seg(b, 1.2, 1.5));
    if falls <= 0.0 || gone >= 1.0 {
        return;
    }
    let tilt = dir * (-0.3 - 0.9 * gone + 0.05 * sin(b * TAU));
    let at = polar(c, -PI / 2.0 + tilt, 0.98);
    let at = (
        at.0 - 1.4 * dir * gone,
        at.1 - 3.4 * (1.0 - falls) - 1.2 * bump(0.5 * gone),
    );
    let k = (1.0 - 0.7 * gone) * lerp(1.25, 1.0, falls);
    let sits = 1.0 - 0.2 * bump(seg(b, 1.5, 1.7));
    let mut t = Tool::new(Place::facing(up(at, MID + 0.35 + 2.0 * (1.0 - falls)), tilt).scaled(k, k * sits));
    let felt = hex(0x2b2433);
    t.oval((0.0, 0.0), 1.12, 0.26, felt);
    t.slab(
        &[(-0.66, 0.04), (0.66, 0.04), (0.74, 1.2), (0.0, 1.27), (-0.74, 1.2)],
        felt,
    );
    t.slab(&[(-0.67, 0.1), (0.67, 0.1), (0.695, 0.42), (-0.695, 0.42)], wet)
        .flat();
    t.slab(&[(-0.52, 0.5), (-0.36, 0.5), (-0.4, 1.12), (-0.58, 1.1)], hex(0x8d84a3))
        .flat();
    fx.tool(t);
}

/// A curled moustache on the ball at `c`: how much of its left and of its right half there is; it drops off as it is `gone`.
fn moustache(fx: &mut Fx, c: P, left: f64, right: f64, gone: f64, b: f64) {
    if left <= 0.0 || gone >= 1.0 {
        return;
    }
    let twitch = 0.08 * sin(b * TAU);
    let at = (c.0, c.1 + 0.42 + 2.2 * ei(gone));
    let mut t = Tool::new(Place::facing(up(at, MID + 0.1), twitch + 1.2 * gone));
    for (side, k) in [(-1.0, left), (1.0, right)] {
        if k <= 0.0 {
            continue;
        }
        let pts = [
            (0.02, 0.0),
            (0.4, 0.12),
            (0.86, -0.1),
            (1.28, 0.02),
            (1.44, 0.38),
            (1.2, 0.6),
        ];
        let n = 2 + (k * 4.0) as usize;
        let half: Vec<P> = smooth(&pts[..n], 4).iter().map(|p| (side * p.0, p.1)).collect();
        t.taper(&half, 0.28 * (1.0 - 0.6 * gone), 0.09, TAR);
    }
    fx.tool(t);
}

/// Two eyes on the ball at `c`, the second one too big: how much of each there is. They look at the painter (who stands the
/// way `there`), then at each other; they blink; and they run off as they are `gone`.
fn eyes(fx: &mut Fx, c: P, done: [f64; 2], gone: f64, b: f64, there: f64) {
    if done[0] <= 0.0 || gone >= 1.0 {
        return;
    }
    let mut t = Tool::new(Place::facing(up((c.0, c.1 + 1.6 * ei(gone)), MID + 0.1), 0.0));
    let crossed = eio(seg(b, 1.5, 1.65)) * (1.0 - eio(seg(b, 2.3, 2.45)));
    let shut = [1.38, 2.38, 2.62, 3.2]
        .map(|k| bump(seg(b, k - 0.1, k + 0.1)))
        .into_iter()
        .fold(0.0, f64::max);
    let look = polar((0.0, 0.0), there, 0.2 * (1.0 - seg(b, 2.4, 2.6)));
    for (i, (x, y, r)) in [(-0.56, 0.16, 0.52), (0.54, 0.3, 0.7)].into_iter().enumerate() {
        let r = r * pop(done[i]) * (1.0 - 0.6 * gone);
        if r < 0.05 {
            continue;
        }
        let open = (1.0 - 0.94 * shut).max(0.08);
        t.oval((x, y), r, 1.12 * r * open, WHITE);
        if shut < 0.6 {
            let q = (
                lerp(look.0, if i == 0 { 0.2 } else { -0.26 }, crossed),
                lerp(-look.1, -0.06, crossed),
            );
            t.dot((x + q.0, y + q.1), 0.46 * r, TAR).flat();
            t.dot((x + q.0 + 0.08, y + q.1 + 0.1), 0.14 * r, WHITE).flat();
        }
    }
    fx.tool(t);
}

/// A gold picture frame: it comes down round the ball at `c`, hangs crooked, is put straight, hangs crooked the other way, is
/// put straight, and then it falls off.
fn frame(fx: &mut Fx, s: &Strike, c: P) {
    let falls = ei(s.on(FRAMED - 0.45, FRAMED));
    let gone = ei(s.on(2.95, 3.5));
    if falls <= 0.0 || gone >= 1.0 {
        return;
    }
    let k = lerp(1.3, 1.0, falls) * (1.0 - 0.7 * gone);
    let crooked = s.dir() * (crooked(s.b) - 1.1 * gone);
    let at = (c.0, c.1 - 3.6 * (1.0 - falls) + 2.4 * gone);
    let mut t = Tool::new(Place::facing(up(at, MID + 0.3 + 0.6 * (1.0 - falls)), crooked).scaled(k, k));
    let (x, y, u, v) = (1.86, 1.7, 1.24, 1.14);
    for side in [
        [(-x, y), (x, y), (u, v), (-u, v)],
        [(-x, -y), (-x, y), (-u, v), (-u, -v)],
        [(x, y), (x, -y), (u, -v), (u, v)],
        [(x, -y), (-x, -y), (-u, -v), (u, -v)],
    ] {
        t.slab(&side, GILT).metal();
    }
    for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        t.dot((1.56 * a, 1.42 * b), 0.3 * k, hex(0xffcf4a)).metal();
    }
    fx.tool(t);
    fx.dust((c.0, c.1 + 1.6), 1.8, seg(s.since(FRAMED), 0.0, 0.4), s.seed + 8);
}

/// The stroke stays, and dries: the page turns into its picture, a line a turn.
fn stroke(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    // (under the brush's hairs, not before them)
    let done = if s.b < 0.0 {
        ei(s.on(LEAVES, 0.0)) - 0.6 / shot.len.max(0.7)
    } else {
        1.0
    };
    if done <= 0.0 {
        return;
    }
    let wet = paint(s);
    let dry = 1.0 - 0.58 * s.on(2.0, 4.2);
    let (c, hits) = end_of(shot);
    let far = if hits {
        (shot.len + 0.6) / shot.len.max(0.1)
    } else {
        1.0
    };
    let pts: Vec<P> = (0..=16)
        .map(|i| {
            let u = f64::from(i) / 16.0 * done;
            let (p, a) = shot.at(u);
            // (a hand that paints a line wavers)
            off(
                p,
                a,
                if u >= 1.0 { (far - 1.0) * shot.len } else { 0.0 },
                0.14 * sin(9.0 * u + s.seed as f64),
            )
        })
        .collect();
    let beside = |by: f64| -> Vec<P> { pts.windows(2).map(|q| off(q[0], angle(q[0], q[1]), 0.0, by)).collect() };
    let mut pen = fx.paper();
    pen.stroke(&pts, 1.12, 1.0, mix(wet, INK, 0.28), dry)
        .stroke(&pts, 0.98, 0.86, wet, dry);
    for (by, w) in [(-0.3, 0.1), (-0.08, 0.07), (0.16, 0.12), (0.34, 0.06)] {
        pen.stroke(&beside(by), w, w, mix(wet, WHITE, 0.5), 0.7 * dry);
    }
    if s.b >= 0.0 {
        blot(&mut pen, c, 1.5, wet, dry, s.seed + 3);
    }
}

/// A blot of wet paint round `c`, about `r` out: round lobes, and the drops that flew off it.
fn blot(pen: &mut Pen<'_>, c: P, r: f64, wet: Col, a: f64, seed: u64) {
    let edge = mix(wet, INK, 0.3);
    for i in 0..9 {
        let far = r * (1.16 + 0.42 * rnd(seed, 10 + i));
        let q = polar(c, (i as f64 + 0.7 * rnd(seed, 20 + i)) * TAU / 9.0, far);
        let size = r * (0.05 + 0.08 * rnd(seed, 30 + i));
        // (a drop is long the way it flew)
        pen.oval(q, 1.7 * size + 0.05, size + 0.05, angle(c, q), edge, a).oval(
            q,
            1.7 * size,
            size,
            angle(c, q),
            wet,
            a,
        );
    }
    pen.poly(&blob(c, 1.05 * r, 1.0, seed), edge, a)
        .poly(&blob(c, 0.98 * r, 1.0, seed), wet, a);
}

// ---- SAD TROMBONE: a face, and whose nose it has

/// What it leaves on a ball: whoever is weak has a small rain cloud of its own, a drop on every beat, till it has got over it.
fn worn(fx: &mut Fx, w: &Worn) {
    // (it comes up when the big face has cried itself out)
    let comes = eo(seg(w.b, 2.6, 3.1));
    let goes = w.ended.map_or(0.0, |gone| ei(seg(gone, 0.0, 0.6)));
    if w.what != Wear::Weak || comes <= 0.0 || goes >= 1.0 {
        return;
    }
    const RAIN: Col = hex(0x7fd0ff);
    let at = (
        w.at.0 - 0.2 - 2.6 * (1.0 - comes) + 0.12 * sin(1.3 * w.t),
        w.at.1 - 1.32 + 0.06 * sin(2.3 * w.t) - 1.4 * goes,
    );
    let wet = seg(w.b, 3.1, 3.3) * (1.0 - goes);
    if wet >= 1.0 {
        // thin rain, and the one fat drop of the beat
        for i in 0..4 {
            let u = (2.3 * w.t + 0.27 * f64::from(i)).fract();
            let p = (at.0 - 0.6 + 0.4 * f64::from(i), at.1 + 0.3 + 1.7 * u);
            fx.band(
                MID + 0.9,
                [(p, 0.03), ((p.0 - 0.05, p.1 + 0.3), 0.045)],
                RAIN,
                0.0,
                true,
                bump(u),
            );
        }
        let u = w.b.rem_euclid(1.0);
        let top = w.at.1 - 0.55;
        if u < 0.4 {
            let y = lerp(at.1 + 0.3, top, ei(u / 0.4));
            let mut drop = Tool::new(Place::facing(up((at.0 + 0.15, y), MID + 1.0), 0.0));
            drop.slab(
                &[
                    (0.0, 0.42),
                    (0.2, 0.05),
                    (0.15, -0.16),
                    (0.0, -0.22),
                    (-0.15, -0.16),
                    (-0.2, 0.05),
                ],
                RAIN,
            );
            fx.tool(drop);
        }
        let since = (u - 0.4) * w.beat;
        fx.splash(
            up((at.0 + 0.15, top), MID + 0.6),
            None,
            since,
            0.4,
            6,
            3.6,
            RAIN,
            w.seed + 5,
        );
        fx.pose(
            w.ball,
            Pose {
                squash: -0.07 * fade(since, 0.2),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
    let k = 1.0 - 0.8 * goes;
    let mut t = Tool::new(Place::facing(up(at, MID + 1.3), 0.0).scaled(k, k));
    let grey = hex(0x8d97ad);
    for (x, y, r) in [
        (-0.62, -0.02, 0.36),
        (0.62, -0.04, 0.38),
        (-0.2, 0.2, 0.48),
        (0.3, 0.12, 0.42),
    ] {
        t.oval((x, y), 1.1 * r, r, if x > 0.5 { mix(grey, INK, 0.12) } else { grey });
    }
    t.bar(-0.7, -0.36, 0.7, 0.0, grey).flat();
    t.oval((-0.3, 0.34), 0.24, 0.12, mix(grey, WHITE, 0.55)).flat();
    fx.tool(t);
}

/// When each part of the face is painted, in beats: its round, its eyes, its mouth; and the nose, on the one.
const ROUND: (f64, f64) = (-3.0, -2.0);
const EYES: [(f64, f64); 2] = [(-1.75, -1.5), (-1.25, -1.0)];
const MOUTH: (f64, f64) = (-0.72, -0.3);
/// How far the brush twirls between the eyes and the mouth: from its body up to its body down, the long way round.
const TWIRL: f64 = TAU - 0.7 - (PI / 2.0 - 0.8);
/// The wahs: at each the face is a little sadder.
const WAHS: [f64; 4] = [0.0, 0.5, 1.0, 1.5];

/// The face: its middle, its size, and how sad it is by now.
fn sitter(s: &Strike) -> (P, f64, f64) {
    let c = s.shots.first().map_or(s.to, |shot| end_of(shot).0);
    let sad = WAHS.iter().map(|&b| pop(s.on(b, b + 0.16))).sum::<f64>();
    (c, 0.94 * s.reach.max(2.6), sad)
}

/// The face's mouth, `u` of it from the far end, for a painter who comes the way `dir`.
fn mouth(c: P, r: f64, sad: f64, u: f64, dir: f64) -> Vec<P> {
    let wide = (0.42 + 0.02 * sad) * r;
    (0..=12)
        .map(|i| {
            let x = dir * (1.0 - 2.0 * u * f64::from(i) / 12.0);
            (c.0 + wide * x, c.1 + r * (0.52 + (0.12 + 0.055 * sad) * x * x))
        })
        .collect()
}

/// Its eyes: the first the near one, for a painter who comes the way `dir`.
fn eye(c: P, r: f64, i: usize, dir: f64) -> P {
    (c.0 + if i == 0 { -0.44 } else { 0.44 } * dir * r, c.1 - 0.4 * r)
}

fn sad_trombone(fx: &mut Fx, s: &Strike) {
    beret(fx, s);
    let dir = s.dir();
    let (c, r, sad) = sitter(s);
    let wet = if s.b < EYES[0].0 {
        SKY
    } else if s.b < MOUTH.0 {
        TAR
    } else {
        PINK
    };
    // the brush goes from part to part
    let side = PI / 2.0 - 0.8 * dir;
    let round = |u: f64| polar(c, -PI / 2.0 + dir * TAU * u, r);
    let dot = |i: usize, u: f64| polar(eye(c, r, i, dir), TAU * 2.0 * u, 0.16 * r * (1.0 - u));
    let out = pop(s.on(-3.95, -3.7));
    let lips = |u: f64| mouth(c, r, 0.0, u.max(0.02), dir)[12];
    // (the nose is dabbed on from the side, between its eye and its mouth)
    let nose = (c.0 - 1.05 * dir, c.1);
    let stops = [
        (-4.0, (s.me.0 + 1.6 * dir, s.me.1 - 1.2)),
        (ROUND.0, round(0.0)),
        (ROUND.1, round(1.0)),
        (EYES[0].0, dot(0, 0.0)),
        (EYES[0].1, dot(0, 1.0)),
        (EYES[1].0, dot(1, 0.0)),
        (EYES[1].1, dot(1, 1.0)),
        (MOUTH.0, lips(0.0)),
        (MOUTH.1, lips(1.0)),
        (-0.12, (c.0 - 2.3 * dir, c.1)),
        (0.0, nose),
        (0.35, (c.0 - (r + 0.6) * dir, c.1)),
        (2.6, (c.0 - (r + 0.6) * dir, c.1)),
        (3.4, (s.me.0 + 1.6 * dir, s.me.1 - 1.2)),
    ];
    let j = stops.iter().rposition(|q| s.b >= q.0).unwrap_or(0).min(stops.len() - 2);
    let u = seg(s.b, stops[j].0, stops[j + 1].0);
    let (p, paints) = match j {
        1 => (round(eio(u)), true),
        3 => (dot(0, u), true),
        5 => (dot(1, u), true),
        7 => (lips(eio(u)), true),
        9 => (along(stops[9].1, nose, ei(u)), false),
        _ => (along(stops[j].1, stops[j + 1].1, eio(u)), false),
    };
    let k = 0.86 * out * (1.0 - ei(s.on(3.1, 3.4)));
    // (it nods with every wah)
    let nods = 0.1 * WAHS.iter().map(|&b| ring(s.since(b), 2.0, 0.4)).sum::<f64>() * f64::from(u8::from(s.b > 0.1));
    // the round and the eyes from above; a twirl; the mouth from below and the nose from the side, so it never hides the ball
    let (below, level) = if dir > 0.0 { (-0.7, 0.0) } else { (PI + 0.7, PI) };
    let ang = if s.b < EYES[1].1 {
        side
    } else if s.b < MOUTH.0 {
        side + dir * TWIRL * eio(s.on(EYES[1].1, MOUTH.0))
    } else {
        turn(turn(below, level, eio(s.on(MOUTH.1, -0.12))), side, eio(s.on(2.6, 3.2)))
    };
    brush(
        fx,
        up(p, MID + if paints { 0.9 } else { 1.5 }),
        ang + nods * dir,
        k,
        wet,
        if paints { 0.8 } else { 0.0 },
    );
    if s.b < 0.0 {
        sad_face(fx, s);
        return;
    }
    // honk; and it cries: two fountains, on every wah
    for (i, b) in WAHS.into_iter().enumerate() {
        let age = s.since(b);
        for j in 0..2 {
            let e = eye(c, r, j, dir);
            let way = if e.0 < c.0 { PI * 0.82 } else { PI * 0.18 };
            fx.splash(
                up((e.0, e.1 + 0.4), MID),
                Some(way),
                age,
                0.8,
                7 + i as u64,
                7.0 + i as f64,
                SKY,
                s.seed + (10 * i + j) as u64,
            );
        }
    }
    for (i, b) in s.blows.iter().enumerate() {
        // (a ball that is struck twice wilts once)
        let again = s.blows[..i].iter().any(|o| o.ball == b.ball);
        if again || !b.landed() || b.popped || b.shielded {
            continue;
        }
        let nose = dist(b.at, c) < 0.7;
        let honk = WAHS.iter().map(|&t| ring(s.since(t), 1.5, 0.34)).sum::<f64>();
        let wilts = s.on(0.2, 1.8) * (1.0 - s.on(3.4, 3.9));
        fx.pose(
            b.ball,
            Pose {
                off: (0.0, 0.1 * wilts),
                size: if nose { 1.0 + 0.1 * honk } else { 1.0 },
                squash: if nose {
                    -0.3 * fade(b.age, 0.2) - 0.07 * sad.min(4.0) * wilts
                } else {
                    -0.12 * wilts
                },
                way: PI / 2.0,
                roll: 12.0 * wilts * sin(s.b * PI),
                ..Pose::REST
            },
        );
    }
}

/// The face on the paper: painted part by part, sadder at every wah; then it runs, and a pale one stays.
fn sad_face(fx: &mut Fx, s: &Strike) {
    let (c, r, sad) = sitter(s);
    let dir = s.dir();
    if s.b < ROUND.0 || !fx.seen(c, 1.4 * r) {
        return;
    }
    let runs = eio(s.on(2.6, 4.2));
    let a = 1.0 - 0.82 * s.on(2.8, 4.4);
    // what it has cried
    let wet = eo(s.on(0.0, 2.0));
    if wet > 0.0 {
        let (r, k) = (s.reach * (0.35 + 0.75 * wet), 1.0 - 0.8 * s.on(2.5, 4.6));
        (fx.paper()
            .poly(&blob(c, r, 1.0, s.seed), mix(SKY, WHITE, 0.35), 0.4 * k))
        .poly(&blob(c, 0.93 * r, 1.0, s.seed), mix(SKY, WHITE, 0.72), 0.42 * k);
    }
    let whole = eio(s.on(ROUND.0, ROUND.1));
    let mut pen = fx.paper();
    let edge: Vec<P> = (0..=96)
        .map(|i| {
            let u = f64::from(i) / 96.0 * whole;
            polar(
                c,
                -PI / 2.0 + dir * TAU * u,
                r * (1.0 + 0.018 * sin(3.0 * u * TAU + s.seed as f64)),
            )
        })
        .collect();
    pen.stroke(&edge, 0.5, 0.42, mix(SKY, INK, 0.3), a)
        .stroke(&edge, 0.38, 0.3, SKY, a);
    for (i, (from, to)) in EYES.into_iter().enumerate() {
        let u = s.on(from, to);
        if u <= 0.0 {
            continue;
        }
        let e = eye(c, r, i, dir);
        let side = if e.0 < c.0 { -1.0 } else { 1.0 };
        // tears run down from it, longer with every wah
        let fall = 0.16 * sad + 0.4 * runs;
        if sad > 0.0 {
            pen.stroke(
                &[
                    (e.0, e.1),
                    (e.0 + 0.05 * side * r, e.1 + fall * r),
                    (e.0 + 0.04 * side * r, e.1 + 1.3 * fall * r),
                ],
                0.3,
                0.46,
                SKY,
                a,
            );
        }
        pen.oval(e, 0.085 * r * u, 0.14 * r * u, 0.0, TAR, a);
        pen.disc((e.0 - 0.03 * r, e.1 - 0.05 * r), 0.03 * r * u, WHITE, a);
        // its brows, higher in the middle, and higher still
        let lift = (0.1 + 0.035 * sad) * r;
        let brow = [
            (e.0 + 0.2 * side * r, e.1 - 0.17 * r),
            (e.0 - 0.16 * side * r, e.1 - 0.17 * r - lift),
        ];
        pen.line(brow[0], along(brow[0], brow[1], u), 0.26, TAR, a);
    }
    let u = eio(s.on(MOUTH.0, MOUTH.1));
    if u > 0.0 {
        let lips = mouth(c, r, sad, u, dir);
        pen.stroke(&lips, 0.56, 0.56, mix(PINK, INK, 0.35), a)
            .stroke(&lips, 0.42, 0.42, PINK, a);
        for q in [lips[0], lips[4], lips[8], lips[12]] {
            // it runs
            let long = 0.5 * runs * r * (0.4 + 0.6 * rnd(s.seed, (q.0 * 7.0).abs() as u64));
            pen.stroke(
                &[q, (q.0, q.1 + long)],
                0.2,
                0.12,
                PINK,
                a * f64::from(u8::from(runs > 0.0)),
            );
        }
    }
    // and the nose
    let honk = pop(s.on(-0.06, 0.04));
    if honk > 0.0 {
        pen.disc(c, 1.5 * honk, mix(PINK, INK, 0.35), a)
            .disc(c, 1.38 * honk, PINK, a);
    }
}

// ---- LOOK DOWN: the hole is real

/// When the hole is painted, in beats; when it is pulled shut; how long the ball falls from the sky.
const DIGS: (f64, f64) = (-2.0, -0.55);
const SHUTS: (f64, f64) = (0.62, 0.8);
const DROPS: f64 = 0.24;
/// How wide the hole is: the mat goes into it with whoever stands on it. And how high over the page its paint lies: over
/// the mat, under the ball.
const WELL: f64 = 1.95;
const COAT: f64 = 0.03;

/// Where the hole lies: under the ball the first shot hits.
fn well(s: &Strike) -> Option<P> {
    s.shots.first().map(|shot| {
        let c = end_of(shot).0;
        (c.0, c.1 + 0.3)
    })
}

/// How wide the hole is open now, a share of all of it.
fn opened(s: &Strike) -> f64 {
    eo(s.on(DIGS.0, DIGS.1)) * (1.0 - ei(s.on(SHUTS.0, SHUTS.1)))
}

fn power_slide(fx: &mut Fx, s: &Strike) {
    beret(fx, s);
    let (Some(shot), Some(hole)) = (s.shots.first(), well(s)) else {
        return;
    };
    let dir = s.dir();
    let ang = PI / 2.0 - 0.75 * dir;
    let aim = shot.at(0.0).1;
    if s.b < -3.0 {
        twirls(fx, s, aim, TAR, -3.0);
    } else {
        // over to it, three times round under it, a step back; and it takes the hole away again
        let r = WELL * 0.8 * opened(s);
        let far = (hole.0 - 3.4 * dir, hole.1 - 2.3);
        let start = polar(polar(s.me, aim, -0.7), aim, 2.6);
        let round = polar(hole, TAU * 3.0 * dir * s.on(DIGS.0, DIGS.1) + PI, r);
        let beside = polar(hole, ang + PI, 2.2);
        let p = if s.b < DIGS.0 {
            let u = eio(s.on(-3.0, DIGS.0));
            let q = along(start, beside, u);
            (q.0, q.1 - 1.6 * bump(u))
        } else if s.b < DIGS.1 {
            along(beside, round, eio(s.on(DIGS.0, DIGS.0 + 0.2)))
        } else {
            let back = eio(s.on(DIGS.1, DIGS.1 + 0.3)) * (1.0 - eio(s.on(0.4, SHUTS.0)));
            let q = along(polar(hole, PI, r), far, back);
            along(q, far, eio(s.on(SHUTS.0, SHUTS.1 + 0.05)))
        };
        let home = eio(s.on(2.2, 3.1));
        let p = along(p, (s.me.0 + 1.4 * dir, s.me.1 - 1.0), home);
        let a = turn(aim, ang, eio(s.on(-3.0, -2.3)));
        let paints = s.b > DIGS.0 && s.b < DIGS.1;
        let k = 0.92 * (1.0 - ei(seg(home, 0.75, 1.0)));
        // (it is pleased with itself)
        let nod = 0.14 * dir * (ring(s.since(1.05), 3.0, 0.8) + bump(s.on(-0.5, 0.0)));
        // (it paints under the ball's feet)
        let high = lerp(LOW - 0.1, MID + 1.4, seg(dist(p, hole), 2.1, 3.2));
        brush(fx, up(p, high), a + nod, k, TAR, if paints { 0.8 } else { 0.0 });
    }
    if s.b < 0.0 {
        spatter(fx, s);
    }
    painted_hole(fx, s, hole);
    falls(fx, s, hole);
}

/// Whoever stands over the hole: a look down, in it goes, and out of the sky on the next blow (or a beat later).
fn falls(fx: &mut Fx, s: &Strike, hole: P) {
    for foe in s.foes.iter().filter(|f| dist((f.at.0, f.at.1 + 0.3), hole) < 0.7) {
        // it does not notice... it does
        let looks = eio(s.on(-0.5, -0.3)) * (1.0 - s.on(0.0, 0.1));
        let shakes = if s.b > -0.3 && s.b < 0.0 {
            0.05 * sin(s.t * 70.0)
        } else {
            0.0
        };
        fx.pose(
            foe.ball,
            Pose {
                off: (shakes, -0.12 * looks),
                squash: 0.12 * looks,
                way: PI / 2.0,
                roll: 16.0 * looks * s.dir(),
                ..Pose::REST
            },
        );
    }
    let Some(first) = s.blows.first().filter(|b| b.landed()) else {
        return;
    };
    let again = s.blows.iter().skip(1).find(|b| b.ball == first.ball);
    let lands = again.map_or(1.0, |b| s.b - b.age / s.beat);
    let sinks = ei(s.on(0.12, SHUTS.0 - 0.04));
    if !first.popped && !first.shielded && dist((first.at.0, first.at.1 + 0.3), hole) < 0.7 {
        if s.b < lands - DROPS {
            // down, down, down
            fx.pose(
                first.ball,
                Pose {
                    off: (0.0, 0.12 + 0.22 * sinks),
                    size: lerp(0.88, 0.16, sinks) * (1.0 - s.on(SHUTS.0 - 0.02, SHUTS.0 + 0.06)),
                    squash: 0.2 * fade(first.age, 0.16),
                    way: PI / 2.0,
                    roll: 540.0 * sinks * s.dir(),
                    ..Pose::REST
                },
            );
        } else {
            let u = s.on(lands - DROPS, lands);
            let flat = fade(s.since(lands), 0.34);
            fx.pose(
                first.ball,
                Pose {
                    lift: 9.0 * (1.0 - u),
                    off: (0.0, 0.2 * flat - 0.3 * ring(s.since(lands + 0.12), 1.0, 0.4).max(0.0)),
                    squash: -0.42 * flat + 0.2 * (1.0 - u),
                    way: PI / 2.0,
                    roll: 20.0 * ring(s.since(lands), 3.0, 1.0),
                    ..Pose::REST
                },
            );
            if u < 1.0 {
                fx.streaks(up((first.at.0, first.at.1 - 1.2), MID), PI / 2.0, 3.0, 1.8, WHITE, 0.9);
            }
        }
    }
    let age = s.since(lands);
    if age >= 0.0 && dist((first.at.0, first.at.1 + 0.3), hole) < 0.7 {
        // (its star lies round it: it comes from above)
        fx.star(up(first.at, LOW), 2.4, s.col, age, s.seed + 9);
        fx.dust(first.at, 2.8, seg(age, 0.0, 0.6), s.seed + 4);
        fx.cracks(
            first.at,
            2.6,
            8,
            eo(seg(age, 0.0, 0.12)),
            1.0 - 0.4 * s.on(2.5, 4.0),
            s.seed + 5,
        );
        fx.ripple(
            first.at,
            6.0 * eo(seg(age, 0.0, 0.5)),
            1.4,
            2.0,
            0.24 * (1.0 - seg(age, 0.0, 0.5)),
        );
    }
}

/// The hole: black paint, wet at its edge, over the mat and whatever else lies there, until it is pulled shut. On the
/// one, as somebody goes in, the paint splashes up round it.
fn painted_hole(fx: &mut Fx, s: &Strike, hole: P) {
    let r = WELL * opened(s);
    if r < 0.06 || !fx.seen(hole, 4.0) {
        return;
    }
    let wild = |a: f64| 1.0 + 0.06 * sin(3.0 * a + TAU * rnd(s.seed, 29)) + 0.035 * sin(7.0 * a);
    let at = |a: f64, k: f64| (k * r * wild(a) * cos(a), 0.9 * k * r * wild(a) * sin(a));
    let round = |k: f64| -> Vec<P> { (0..60).map(|i| at(f64::from(i) * TAU / 60.0, k)).collect() };
    let mut t = Tool::new(Place::facing(up(hole, COAT), 0.0));
    let swallows =
        (s.blows.first()).is_some_and(|b| b.landed() && !b.shielded && dist((b.at.0, b.at.1 + 0.3), hole) < 0.7);
    if swallows {
        let leaps = 1.0 - ei(s.on(0.25, SHUTS.0));
        for i in 0..TONGUES {
            // (no two alike: some long and thin, some short and fat, and a drop that has come off)
            let r = |k: u64| rnd(s.seed, 60 + 20 * k + i);
            let a = (i as f64 + 0.8 * r(0)) * TAU / TONGUES as f64;
            let long = leaps * (0.10 + 0.52 * r(1) * r(1));
            let bent = a + 0.10 * (r(2) - 0.5);
            let tip = at(bent, 1.0 + long);
            t.taper(
                &[at(a, 0.88), at(a, 1.0 + 0.4 * long), tip],
                0.46 - 0.3 * r(1),
                0.10,
                TAR,
            )
            .flat();
            if r(1) > 0.55 {
                t.dot(tip, 0.18 * leaps, TAR).flat();
            } else {
                t.dot(
                    at(bent, 1.14 + long + 0.3 * r(3) * leaps),
                    (0.08 + 0.09 * r(2)) * leaps,
                    TAR,
                )
                .flat();
            }
        }
        let flies = s.since(0.25);
        fx.splash(up(hole, LOW), None, flies, 0.55, 12, 8.0, TAR, s.seed + 11);
    }
    t.slab(&round(1.0), mix(TAR, WHITE, 0.34)).flat();
    t.slab(&round(0.9), hex(0x05040a)).flat();
    // it was only paint; but as somebody looks down there are walls in it: the paper is so thick, under it is the counter's
    // wood, and then comes nothing
    let deep = eo(s.on(-0.55, -0.25));
    if deep > 0.0 {
        let wall = |d: f64| -> Vec<P> {
            let a = |i: i32| PI * (0.03 + 0.94 * f64::from(i) / 24.0);
            let rim = (0..=24).map(|i| at(a(i), 0.9));
            let foot = (0..=24).rev().map(|i| {
                let (x, y) = at(a(i), 0.9);
                (0.98 * x, y - d * deep * r * sin(a(i)))
            });
            rim.chain(foot).collect()
        };
        for (d, col) in [(0.62, WOOD[0]), (0.46, WOOD[1]), (0.15, WOOD[2])] {
            t.slab(&wall(d), col).flat();
        }
    }
    fx.tool(t);
}

/// What one sees in the hole's wall, from below: wood in the dark, wood, and the page's cut edge.
const WOOD: [Col; 3] = [hex(0x24121c), hex(0x5c3322), hex(0xe6d3a8)];

/// How many tongues of paint leap up round it.
const TONGUES: u64 = 13;

/// The drops of black paint that stay round where the hole was.
fn spatter(fx: &mut Fx, s: &Strike) {
    let Some(hole) = well(s).filter(|&c| s.b >= DIGS.0 && fx.seen(c, 4.0)) else {
        return;
    };
    let a = s.on(DIGS.0 + 0.3, DIGS.1);
    let mut pen = fx.paper();
    for i in 0..9 {
        let q = polar(
            hole,
            (i as f64 + rnd(s.seed, 30 + i)) * TAU / 9.0,
            WELL * (1.1 + 0.35 * rnd(s.seed, 40 + i)),
        );
        pen.disc(q, 0.07 + 0.11 * rnd(s.seed, 50 + i), TAR, a);
    }
}

// ---- JUST PAINT: and a real train comes out of it

/// When the tunnel and the rails are painted, in beats; when the train comes out; how fast it goes before and after the
/// blow, balls a beat.
const TUNNEL: (f64, f64) = (-3.6, -2.7);
const RAILS: (f64, f64) = (-2.6, -1.7);
const COMES: f64 = -0.36;
const RUSH: f64 = 15.0;
const ROLLS: f64 = 7.0;
/// How big the train is, how long its engine and each of its wagons are.
const GAUGE: f64 = 0.8;
const ENGINE: f64 = 4.8;
const WAGON: f64 = 3.1;
const WAGONS: usize = 4;

/// The line: where the tunnel's mouth is, where the rails end, the height they lie at, and which way the train goes.
struct Line {
    from: f64,
    to: f64,
    y: f64,
    dir: f64,
    c: P,
}

impl Line {
    fn new(s: &Strike) -> Line {
        let (c, dir) = (s.to, s.dir());
        let edge = if dir > 0.0 { s.page.0 } else { 0.0 };
        Line {
            from: (c.0 - 6.4 * dir).clamp(1.6, s.page.0 - 1.6),
            to: edge,
            y: c.1 + 2.05,
            dir,
            c,
        }
    }

    /// Where the train's front is at the beat `b`.
    fn front(&self, b: f64) -> f64 {
        self.c.0 + self.dir * (-0.5 + if b < 0.0 { RUSH * b } else { ROLLS * b })
    }
}

fn pedal_tone(fx: &mut Fx, s: &Strike) {
    beret(fx, s);
    let line = Line::new(s);
    let dir = line.dir;
    // the brush: an arch, the rails, and away
    let ang = PI / 2.0 - 0.7 * dir;
    if s.b < RAILS.1 + 0.6 {
        let out = pop(s.on(-3.95, -3.75));
        let away = eio(s.on(RAILS.1, RAILS.1 + 0.6));
        let start = (s.me.0 + 1.2 * dir, s.me.1 - 1.6);
        let arch = |u: f64| polar((line.from, line.y - 0.6), PI + PI * u, 1.7);
        let u = s.on(TUNNEL.0, TUNNEL.1);
        let p = if s.b < TUNNEL.0 {
            along(start, arch(0.0), eio(s.on(-3.95, TUNNEL.0)))
        } else if s.b < TUNNEL.1 {
            // to and fro, filling it
            along(
                arch((u * 3.0).min(1.0)),
                (line.from + 0.9 * sin(u * TAU * 4.0), line.y - 0.4 - 1.4 * (1.0 - u)),
                seg(u, 0.34, 0.45),
            )
        } else {
            let v = eio(s.on(RAILS.0, RAILS.1));
            (
                lerp(line.from, line.to - 0.6 * dir, v),
                line.y + 0.16 * sin(v * TAU * 5.0),
            )
        };
        let p = along(p, (s.me.0 + 1.2 * dir, s.me.1 - 1.6), away);
        brush(
            fx,
            up(p, MID + 0.9 + 1.2 * bump(away)),
            ang,
            0.9 * out * (1.0 - ei(seg(away, 0.8, 1.0))),
            if s.b < RAILS.0 { TAR } else { CRIMSON },
            0.7,
        );
    }
    if s.b < 0.0 {
        railway(fx, s);
    }
    waits(fx, s, &line);
    if s.b >= COMES {
        train(fx, s, &line);
    }
    if s.blows.iter().any(|b| b.landed()) {
        // (it opens where the engine's front meets the ball)
        fx.star(
            up((line.c.0 - 0.9 * dir, line.c.1 + 0.5), LOW),
            1.9,
            s.col,
            s.now,
            s.seed,
        );
    }
    let Some(b) = s.blows.first().filter(|b| b.landed() && !b.popped && !b.shielded) else {
        return;
    };
    // up it goes, and down on the roofs: bump, bump, bump, and off the last one
    let passes = (ENGINE + WAGON * WAGONS as f64) * GAUGE / ROLLS;
    let ends = (passes * 2.0).ceil() / 2.0;
    let hop = |from: f64, to: f64| bump(s.on(from, to));
    let mut high = 1.5 * hop(0.0, 0.5) + 1.1 * hop(ends, ends + 0.4);
    let mut lands = fade(s.since(ends + 0.4), 0.3);
    let mut t = 0.5;
    while t < ends {
        high += 0.65 * hop(t, t + 0.5);
        lands += fade(s.since(t), 0.14);
        t += 0.5;
    }
    let rides = eo(s.on(0.02, 0.3)) * (1.0 - s.on(ends + 0.1, ends + 0.4));
    fx.pose(
        b.ball,
        Pose {
            // (pressed on a roof, it stays on it)
            off: (0.0, -0.75 * rides - 0.7 * high + 0.24 * lands),
            lift: 0.5 * rides + 0.9 * high,
            squash: -0.24 * lands,
            way: PI / 2.0,
            roll: -dir * (360.0 * s.on(0.0, 0.5) + 180.0 * eio(s.on(0.5, ends)) + 180.0 * eio(s.on(ends, ends + 0.4))),
            ..Pose::REST
        },
    );
}

/// Nothing happens. The enemies look at it. Then there is a light in the paint, and the rails tremble.
fn waits(fx: &mut Fx, s: &Strike, line: &Line) {
    let looks = eio(s.on(-1.9, -1.7)) * (1.0 - s.on(0.0, 0.2));
    let shivers = s.on(-0.9, -0.3) * (1.0 - s.on(-0.02, 0.0));
    for foe in &s.foes {
        let near = 1.0 - (dist(foe.at, line.c) / 7.0).min(1.0);
        fx.pose(
            foe.ball,
            Pose {
                off: (0.07 * shivers * near * sin(s.t * 90.0), 0.0),
                roll: -20.0 * line.dir * looks * near.sqrt(),
                ..Pose::REST
            },
        );
    }
    let light = 0.5 * s.on(-1.1, -0.95) + 0.5 * ei(s.on(-0.95, COMES));
    if light > 0.0 && s.b < COMES + 0.1 {
        let at = (line.from, line.y - 1.2);
        let mut t = Tool::new(Place::facing(up(at, LOW - 0.2), 0.0));
        let r = 0.18 + 0.5 * light;
        t.dot((0.0, 0.0), r, SUN).flat();
        t.dot((0.0, 0.0), 0.6 * r, WHITE).flat();
        fx.tool(t);
        fx.glow(up(at, LOW), 1.2 + 1.6 * light, SUN, 0.5 * light);
    }
}

/// The train: an engine and its wagons, each a paint of its own, out of the tunnel's mouth and off the page.
fn train(fx: &mut Fx, s: &Strike, line: &Line) {
    let front = line.front(s.b);
    let turned = (front - line.from) / (0.42 * GAUGE);
    let shake = 0.05 * sin(s.b * TAU * 4.0);
    for i in (0..=WAGONS).rev() {
        let (long, ahead) = if i == 0 {
            (ENGINE, 0.0)
        } else {
            (WAGON, ENGINE + WAGON * (i as f64 - 1.0))
        };
        let x = front - line.dir * GAUGE * ahead;
        // (how much of it is out of the paint)
        let out = ((x - line.from) * line.dir / (GAUGE * long)).clamp(0.0, 1.0);
        if out <= 0.02 || (x - line.dir * GAUGE * long - line.to) * line.dir > 4.0 {
            continue;
        }
        let at = up(
            (x, line.y + shake * if i % 2 == 0 { 1.0 } else { -1.0 }),
            LOW - 0.25 + 0.01 * (WAGONS - i) as f64,
        );
        let place = Place::facing(at, 0.0).scaled(line.dir * GAUGE * out, GAUGE);
        if i == 0 {
            engine(fx, place, turned)
        } else {
            wagon(fx, place, turned, i)
        }
    }
    // smoke, left standing over the line
    for i in 0..9 {
        let b = COMES + 0.12 + 0.24 * f64::from(i);
        let age = s.since(b);
        let x = line.front(b) - line.dir * 1.0 * GAUGE;
        if (0.0..0.9).contains(&age) && (x - line.to) * line.dir < 1.0 {
            fx.puff(
                up((x, line.y - 2.4 * GAUGE - 0.9 * age), LOW + 0.3),
                0.75,
                hex(0xe9e6f0),
                seg(age, 0.0, 0.9),
                s.seed + i as u64,
            );
        }
    }
}

/// A wheel at `c`, `r` in radius, turned by `a`.
fn wheel(t: &mut Tool, c: P, r: f64, a: f64) {
    t.dot(c, r * GAUGE, TAR);
    t.dot(c, 0.62 * r * GAUGE, CRIMSON).flat();
    t.rod(polar(c, a, -0.6 * r), polar(c, a, 0.6 * r), 0.07 * GAUGE, SUN)
        .flat();
}

/// The engine on the tool's page `place`: its front at 0, all of it behind that, the rails at 0.
fn engine(fx: &mut Fx, place: Place, turned: f64) {
    let mut t = Tool::new(place);
    t.slab(&[(0.12, 0.08), (-0.85, 0.08), (-0.85, 0.72), (-0.5, 0.72)], CRIMSON);
    t.bar(-4.7, 0.46, -0.5, 0.8, TAR);
    t.slab(&[(-1.42, 1.7), (-0.98, 1.7), (-0.78, 2.7), (-1.62, 2.7)], TAR);
    t.dot((-2.2, 1.9), 0.36 * GAUGE, BRASS).metal();
    t.bar(-3.3, 0.78, -0.62, 1.96, SKY);
    for x in [-1.1, -2.7] {
        t.bar(x - 0.08, 0.8, x + 0.08, 1.95, BRASS).flat();
    }
    t.oval((-0.6, 1.36), 0.2, 0.62, TAR);
    t.dot((-0.42, 2.05), 0.27 * GAUGE, SUN);
    t.bar(-4.6, 0.78, -3.2, 2.6, PINK);
    t.bar(-4.25, 1.6, -3.55, 2.28, hex(0xfff3c2)).flat();
    t.slab(&[(-4.85, 2.55), (-2.95, 2.55), (-3.1, 2.85), (-4.7, 2.85)], CRIMSON);
    for (x, r) in [(-1.15, 0.36), (-2.1, 0.46), (-3.1, 0.46), (-4.1, 0.46)] {
        wheel(&mut t, (x, r), r, -turned * 0.46 / r);
    }
    let crank = polar((0.0, 0.46), -turned, 0.26);
    t.rod(
        (-4.1 + crank.0, crank.1),
        (-2.1 + crank.0, crank.1),
        0.09 * GAUGE,
        STEEL,
    )
    .metal();
    fx.tool(t);
}

/// The `i`th wagon on the tool's page `place`.
fn wagon(fx: &mut Fx, place: Place, turned: f64, i: usize) {
    let mut t = Tool::new(place);
    let col = [SUN, PINK, MINT, SKY][i % 4];
    t.bar(-0.2, 0.6, 0.12, 0.78, TAR);
    t.bar(-2.95, 0.52, -0.15, 0.82, TAR);
    t.bar(-2.9, 0.8, -0.2, 2.2, col);
    for x in [-2.2, -1.55, -0.9] {
        t.bar(x - 0.05, 0.86, x + 0.05, 2.1, mix(col, INK, 0.35)).flat();
    }
    t.slab(
        &[(-3.0, 2.15), (-0.1, 2.15), (-0.3, 2.42), (-2.8, 2.42)],
        mix(col, INK, 0.3),
    );
    for x in [-2.35, -0.75] {
        wheel(&mut t, (x, 0.36), 0.36, -turned * 0.46 / 0.36);
    }
    fx.tool(t);
}

/// The tunnel and the rails: paint, and a little of it for good.
fn railway(fx: &mut Fx, s: &Strike) {
    let line = Line::new(s);
    if s.b < TUNNEL.0 || !fx.seen(line.c, 9.0) {
        return;
    }
    let a = 1.0 - 0.75 * s.on(3.0, 4.6);
    let mut pen = fx.paper();
    let v = eio(s.on(RAILS.0, RAILS.1));
    if v > 0.0 {
        let to = lerp(line.from, line.to, v);
        let n = ((to - line.from).abs() / 0.8) as i32;
        for i in 0..=n {
            let x = line.from + line.dir * 0.8 * f64::from(i);
            pen.line((x - 0.1, line.y - 0.24), (x + 0.1, line.y + 0.5), 0.2, hex(0x8a5a3a), a);
        }
        for y in [-0.04, 0.32] {
            pen.line(
                (line.from, line.y + y),
                (to, line.y + y),
                0.13,
                mix(CRIMSON, INK, 0.2),
                a,
            );
        }
    }
    let u = s.on(TUNNEL.0, TUNNEL.1);
    arch(&mut pen, (line.from, line.y + 0.45), u, a, s.seed);
}

/// The tunnel's mouth, painted on the page: stones round a black arch, `u` of it done.
fn arch(pen: &mut Pen<'_>, foot: P, u: f64, a: f64, seed: u64) {
    let shape = |k: f64, share: f64| -> Vec<P> {
        let mut pts = vec![(foot.0 - 1.4 * k, foot.1)];
        pts.extend((0..=16).map(|i| {
            let an = PI + PI * f64::from(i) / 16.0 * share;
            (foot.0 + 1.4 * k * cos(an), foot.1 - 1.3 + 1.5 * k * sin(an))
        }));
        pts.push((pts[pts.len() - 1].0, foot.1));
        pts
    };
    let ringed = (u * 3.0).min(1.0);
    pen.poly(&shape(1.36, ringed), mix(INK, STEEL, 0.25), a);
    // its stones, each a dab
    for i in 0..9 {
        let an = PI + PI * (f64::from(i) + 0.5) / 9.0;
        if an > PI + PI * ringed {
            break;
        }
        let q = (foot.0 + 1.66 * cos(an), foot.1 - 1.3 + 1.78 * sin(an));
        pen.oval(
            q,
            0.26,
            0.2,
            an + PI / 2.0,
            mix(hex(0xa79bb4), WHITE, 0.3 * rnd(seed, i as u64)),
            a,
        );
    }
    for side in [-1.0, 1.0] {
        for y in [0.3, 0.85] {
            if side < 0.0 || ringed >= 1.0 {
                pen.oval((foot.0 + 1.66 * side, foot.1 - y), 0.2, 0.22, 0.0, hex(0xb4a9c0), a);
            }
        }
    }
    let filled = seg(u, 0.34, 1.0);
    if filled > 0.0 {
        let inner = shape(1.0, 1.0);
        let low = lerp(foot.1 - 2.8, foot.1, filled);
        let pts: Vec<P> = inner.iter().map(|p| (p.0, p.1.min(low))).collect();
        pen.poly(&pts, TAR, a);
    }
}
