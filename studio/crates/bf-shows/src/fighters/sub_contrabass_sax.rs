//! SUB-CONTRABASS SAX's show ([`Show`]): its four attacks as Bar Fight's page draws them. The biggest saxophone there is:
//! black lacquer, gold keys, and never in a hurry.
//!
//! - Ordinary, 26 Hertz (lacquer) (wave, sticky): a fat blob of black lacquer comes hopping over the page, flop, flop, and
//!   the last flop is on your head. It runs down you like chocolate on ice cream and sets; you cannot shake it off; on your
//!   turn it cracks and bursts. (Boxing's lacquer.)
//! - LV2, 13 METRES (beam): somebody wants to measure it. A tape measure as big as a ball shoots out under everything to
//!   the far edge of the page, knocks you onto itself, and is snatched home from under you like a tablecloth. (New.)
//! - LV3, WORLD RECORD (giant): the tallest saxophone in the world stands up, is given its sash and its rosette, sways,
//!   and falls over like a tree. You sit in its bell like an egg in its cup, till it blows. (Boxing's timber.)
//! - LOW, 164 YEARS (trap): the plan it was drawn on in 1846 unfolds itself under you, the parts come down on it one by
//!   one, and it stands finished round you at last. It tries its first note: pff. Then the real one. (Boxing's plan.)

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, INK, LOW, MID, On, P3, Place, Pose, SILVER, SMOKE, Show, Strike, Tool, WHITE, Wants, Wear,
    Worn, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(flops),
    lv2: Act::new(tape).marks(scale),
    // (the tallest horn there is stands up at the shooter's, is honoured, and falls on the enemy's head)
    lv3: Act::new(timber)
        .marks(rosette_left)
        .camera(Wants::Shooter((0.0, -1.6), 2.9), -4.0, 1.0),
    low: Act::new(plan).marks(traced),
    wears: Some(bursts),
};

/// Its lacquer, the light on it, and its keys.
const LACQUER: Col = hex(0x1e1b26);
const SHEEN: Col = hex(0xc0b6e4);
const GOLD: Col = hex(0xecbe54);
/// The record's ribbon.
const RIBBON: Col = hex(0xd62c34);
/// The plan's paper, and the lines on it.
const PLAN: Col = hex(0x2a4c9c);
const CHALK: Col = hex(0xdfe8ff);
/// How long the light of what goes off takes to come up, seconds: all of it in one frame would be a flash of the whole
/// picture.
const COMES_UP: f64 = 0.1;

/// All the balls that stand, but `not`: where nothing should lie down.
fn balls(s: &Strike, not: P) -> Vec<P> {
    let all = s.foes.iter().chain(&s.mates).map(|b| b.at);
    all.filter(|&p| dist(p, not) > 0.1).collect()
}

// ---- 26 Hertz: flop, flop, flop

/// The places it touches down, along its way, and when: beats.
const FLOPS: [(f64, f64); 4] = [(-3.0, 0.0), (-2.0, 0.36), (-1.0, 0.7), (0.0, 1.0)];

/// A blob of lacquer at `at`, `wide` along `ang` and `high` across it (1 is a ball's radius), its tail drawn out by
/// `tail`.
fn blob_of(fx: &mut Fx, at: P3, ang: f64, wide: f64, high: f64, tail: f64, t: f64) {
    let mut b = Tool::new(Place::along(at, ang));
    let round = |k: f64, dx: f64, dy: f64| -> Vec<P> {
        (0..26)
            .map(|i| f64::from(i) * TAU / 26.0)
            .map(|a| {
                let r = 1.0 + 0.07 * sin(3.0 * a + 11.0 * t) + 0.05 * sin(2.0 * a - 7.0 * t);
                let back = (-cos(a)).max(0.0);
                let x = r * cos(a) * wide * (1.0 + tail * back);
                let y = r * sin(a) * high * (1.0 - 0.55 * tail.min(1.0) * back * back);
                (k * x + dx, k * y + dy)
            })
            .collect()
    };
    b.slab(&round(1.0, 0.0, 0.0), LACQUER);
    fx.tool(b);
    // its sheen always lies on the side of the light: up
    let h = at.2 + 0.001;
    let c = (at.0, at.1 - 0.1 * high);
    let arc = |r: f64, a0: f64, a1: f64, w: f64| -> Vec<(P, f64)> {
        (0..=8)
            .map(|i| f64::from(i) / 8.0)
            .map(|u| {
                let a = lerp(a0, a1, u);
                (
                    (c.0 + r * wide.max(high) * cos(a), c.1 + r * wide.min(high) * sin(a)),
                    w * bump(0.1 + 0.8 * u),
                )
            })
            .collect()
    };
    fx.band(h, arc(0.66, -2.75, -1.35, 0.13), SHEEN, 0.0, false, 1.0);
    fx.band(h, arc(0.7, -1.1, -0.85, 0.09), SHEEN, 0.0, false, 1.0);
}

/// What it leaves where it touched down: a black puddle that shines, dries and is gone.
fn puddle(fx: &mut Fx, s: &Strike, at: P, since: f64, r: f64, k: u64) {
    if since < 0.0 {
        return;
    }
    let beats = since / s.beat;
    let a = 0.9 * (1.0 - seg(beats, 1.2, 2.6));
    if a > 0.0 {
        let grown = r * eo(seg(since, 0.0, 0.12));
        fx.soak(at, grown, LACQUER, a, s.seed + 40 + k);
    }
    fx.splash(up(at, LOW), None, since, 0.5, 9, 6.5, LACQUER, s.seed + 50 + k);
    fx.crown(up(at, LOW), 1.5 * r, seg(since, 0.0, 0.32), LACQUER, s.seed + 60 + k);
}

fn flops(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let hit = s.blows.first();
    let over = match (hit, shot.on) {
        (Some(b), On::Ball) => (b.at.0, b.at.1 - 0.75),
        _ => touch,
    };
    // the lowest note there is: one does not hear it, the paper does
    let hum = s.on(-4.0, -2.8);
    fx.ripple(s.me, 9.0 * hum, 1.0, 6.0, 0.28 * (1.0 - hum) * s.on(-4.0, -3.8));
    for (i, &(b0, u)) in FLOPS.iter().enumerate().skip(1).take(2) {
        puddle(fx, s, shot.at(u).0, s.since(b0), 1.15, i as u64);
    }
    if s.b < FLOPS[0].0 {
        // it wells out over the rim, and hangs there
        let u = eio(s.on(-4.2, -3.05));
        let wob = 0.08 * sin(s.b * TAU * 2.0) * u;
        let r = 1.15 * u;
        let p = polar(s.me, s.way, 0.65 + 0.85 * u);
        if u > 0.05 {
            blob_of(
                fx,
                up(p, MID + 0.3),
                s.way,
                r * (1.0 + wob),
                r * (0.95 - wob),
                0.35,
                s.t,
            );
        }
        fx.pose(
            s.who,
            Pose {
                // (it squeezes it out of itself)
                squash: -0.17 * bump(s.on(-4.1, -3.2)),
                way: s.way,
                size: 1.0 + 0.08 * bump(u),
                off: (0.04 * sin(s.t * 60.0), 0.03 * sin(s.t * 71.0)),
                ..Pose::REST
            },
        );
        return;
    }
    if s.age < 0.0 {
        let i = ((s.b + 3.0) as usize).min(2);
        let ((b0, u0), (b1, u1)) = (FLOPS[i], FLOPS[i + 1]);
        let v = seg(s.b, b0, b1);
        // it lies there like a wet cloth, gathers itself, and jumps
        let fly = seg(v, 0.3, 1.0);
        let start = if i == 0 { polar(s.me, s.way, 1.5) } else { shot.at(u0).0 };
        let end = if i == 2 { over } else { shot.at(u1).0 };
        let p = along(start, end, lerp(fly, eio(fly), 0.4));
        let h = MID + 0.3 + 3.6 * bump(fly);
        let flat = 1.0 - eo(seg(v, 0.0, 0.3));
        let gather = bump(seg(v, 0.05, 0.4));
        let (wide, high) = if fly <= 0.0 {
            (1.15 + 0.55 * flat - 0.12 * gather, 1.05 - 0.3 * flat - 0.1 * gather)
        } else {
            (1.1 + 0.45 * bump(fly), 1.05 - 0.22 * bump(fly))
        };
        let tail = 0.7 * bump(fly);
        blob_of(fx, up(p, h), angle(start, end), wide, high, tail, s.t);
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), s.way, -0.4 * bump(s.on(-3.0, -2.5))),
                squash: 0.2 * ring(s.since(-2.7), 3.0, 0.4),
                way: s.way,
                ..Pose::REST
            },
        );
        return;
    }
    // flop
    let ends = s.given.first().is_some_and(|g| g.age >= 0.0);
    match hit {
        Some(b) if shot.on == On::Ball => {
            if b.popped {
                puddle(fx, s, b.at, s.now, 1.7, 7);
                return;
            }
            fx.splash(up(over, MID + 1.0), None, s.now, 0.6, 12, 8.0, LACQUER, s.seed);
            fx.crown(
                up((b.at.0, b.at.1 + 0.2), LOW),
                2.4,
                seg(s.now, 0.0, 0.35),
                LACQUER,
                s.seed,
            );
            if ends && s.b < 4.0 {
                hood(fx, s, b);
            }
        }
        _ => {
            // on a note or a dome: it lies over that, slides off, and dries
            puddle(fx, s, touch, s.now, 1.5, 8);
            let u = s.on(0.0, 1.6);
            if u < 1.0 {
                let k = 1.0 - ei(u);
                blob_of(
                    fx,
                    up((touch.0, touch.1 + 0.8 * u), MID + 0.2),
                    way,
                    1.35 * k,
                    0.8 * k,
                    0.0,
                    s.t * (1.0 - u),
                );
            }
        }
    }
}

/// The hood of lacquer on a ball it flopped on: it runs down it, sets, will not be shaken off, and cracks.
fn hood(fx: &mut Fx, s: &Strike, b: &Blow) {
    if s.blows.iter().any(|o| o.ball == b.ball && o.popped && o.landed()) {
        return;
    }
    let runs = eo(s.on(0.0, 1.6));
    let falls = eo(seg(s.now, 0.0, 0.12));
    // (shake, shake: it stays on)
    let shake = bump(s.on(2.0, 2.3)) - bump(s.on(2.3, 2.6)) + 0.8 * bump(s.on(2.6, 2.9));
    let off_by = (0.35 * shake + 0.05 * sin(s.t * 70.0) * s.on(3.0, 4.0), 0.0);
    fx.pose(
        b.ball,
        Pose {
            off: off_by,
            roll: 16.0 * shake,
            squash: -0.3 * ring(s.age, 3.0, 0.5),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    let c = (b.at.0 + off_by.0, b.at.1);
    hooded(
        fx,
        c,
        -0.28 * shake,
        lerp(0.75, 1.0, falls),
        runs,
        s.on(1.4, 2.2),
        s.seed,
    );
    // the last drop: it hangs, and hangs, and falls
    let x = FINGERS[3].0;
    let drop = s.on(1.3, 1.75);
    if drop > 0.0 {
        let tip = (c.0 + x, c.1 + 0.72);
        let lands = (tip.0, b.at.1 + 1.75);
        if drop < 1.0 {
            blob_of(
                fx,
                up(along(tip, lands, ei(drop)), MID + 0.2),
                PI / 2.0,
                0.22,
                0.17,
                0.8,
                0.0,
            );
        }
        let since = s.since(1.75);
        let a = 1.0 - s.on(3.4, 4.0);
        fx.soak(lands, 0.38 * eo(seg(since, 0.0, 0.1)), LACQUER, 0.9 * a, s.seed + 9);
    }
    // it has set, and cannot hold: two cracks, gold light behind them
    for (i, b0) in [3.0, 3.5].into_iter().enumerate() {
        let k = eo(seg(s.since(b0), 0.0, 0.08));
        if k <= 0.0 {
            continue;
        }
        let a0 = -PI / 2.0 + [0.55, -0.7][i];
        let mut p = polar(c, a0, 1.04);
        let mut line = vec![(p, 0.07)];
        for j in 0..4u64 {
            let a = a0 + PI + 0.9 * rnd2(s.seed, 80 + 7 * i as u64 + j);
            p = polar(p, a, 0.3 * k);
            line.push((p, 0.06 - 0.012 * j as f64));
        }
        fx.band(MID + 0.32, line, GOLD, 0.4, false, 1.0);
        fx.chips(
            up(polar(c, a0, 1.0), MID + 0.5),
            Some(a0),
            s.since(b0),
            0.4,
            4,
            5.0,
            LACQUER,
            s.seed + 90 + i as u64,
        );
        fx.lit(up(c, 2.5), GOLD, 0.5 * k, 2.5);
    }
}

/// Where the lacquer runs down a ball, how far, and how wide.
const FINGERS: [(f64, f64, f64); 5] = [
    (-0.8, 0.3, 0.15),
    (-0.42, 0.72, 0.16),
    (-0.04, 0.4, 0.15),
    (0.34, 0.95, 0.17),
    (0.76, 0.34, 0.14),
];

/// Lacquer over the top of the ball at `c`, turned by `roll`, its fingers `runs` far down, its shine gone dull by `dry`.
fn hooded(fx: &mut Fx, c: P, roll: f64, k: f64, runs: f64, dry: f64, seed: u64) {
    let edge = 0.34;
    let mut t = Tool::new(Place::facing(up(c, MID + 0.3), roll).scaled(k, k));
    let side = angle((0.0, 0.0), ((1.09f64 * 1.09 - edge * edge).sqrt(), edge));
    let mut line: Vec<P> = (0..=16)
        .map(|i| polar((0.0, 0.0), lerp(side, PI - side, f64::from(i) / 16.0), 1.09))
        .collect();
    for i in 1..44 {
        let x = -1.02 + 2.04 * f64::from(i) / 44.0;
        let down = FINGERS
            .iter()
            .map(|&(at, long, w)| long * runs * (1.0 - ((x - at) / w) * ((x - at) / w)).max(0.0).sqrt())
            .fold(0.0, f64::max);
        line.push((x, edge - down));
    }
    t.slab(&line, LACQUER);
    let dull = mix(SHEEN, LACQUER, 0.55 * dry);
    let arc = |r: f64, w: f64, a0: f64, a1: f64| -> Vec<P> {
        let q = |r: f64, u: f64| polar((0.0, 0.0), lerp(a0, a1, u), r);
        let out = (0..=6).map(|i| q(r, f64::from(i) / 6.0));
        out.chain(
            (0..=6)
                .rev()
                .map(|i| q(r - w * bump(f64::from(i) / 6.0) - 0.02, f64::from(i) / 6.0)),
        )
        .collect()
    };
    t.slab(&arc(0.93, 0.2, 1.75, 2.6), dull).flat();
    t.slab(&arc(0.93, 0.1, 1.3, 1.5), dull).flat();
    if seed.is_multiple_of(3) {
        // now and then one of its gold pearls comes along, like the cherry on it
        t.dot((0.0, 1.16), 0.24 * k, GOLD).metal();
    }
    fx.tool(t);
}

/// What goes off on the ball it left something on, and throws it up in the air: the lacquer's shell in black splinters, or
/// the horn of 1846 with all its gold keys.
fn bursts(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Left {
        return;
    }
    let built = w.level.is_some();
    let Some(gone) = w.ended else {
        if w.b >= 4.4 && !built {
            // (it waits longer than its own turn: it is dry)
            hooded(fx, w.at, 0.0, 1.0, 1.0, 1.0, w.seed);
        }
        return;
    };
    let (many, few) = if built { (GOLD, LACQUER) } else { (LACQUER, SHEEN) };
    fx.chips(up(w.at, MID + 1.0), None, gone, 0.9, 18, 10.0, many, w.seed);
    fx.chips(up(w.at, MID + 1.0), None, gone, 0.7, 8, 7.0, few, w.seed + 1);
    fx.lit(
        up(w.at, 3.0),
        GOLD,
        1.3 * fade(gone, 0.5) * seg(gone, 0.0, COMES_UP),
        4.5,
    );
    fx.shock(w.at, 5.0 * eo(seg(gone, 0.0, 0.4)), seg(gone, 0.0, 0.45), LACQUER);
    let fly = seg(gone, 0.0, 0.75);
    fx.pose(
        w.ball,
        Pose {
            lift: 3.4 * bump(fly),
            roll: 360.0 * eio(fly),
            squash: -0.3 * ring(gone - 0.75, 4.0, 0.4),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

// ---- 13 METRES

/// Half the tape's width, and where the case's mouth is: balls from the middle of its ball.
const TAPE: f64 = 0.46;
const MOUTH: f64 = 3.35;
/// When the lock is pressed and the tape comes home.
const HOME: f64 = 2.0;

/// How far it is from `p` along `way` to the page's edge.
fn to_edge(s: &Strike, p: P, way: f64) -> f64 {
    let (dx, dy) = (cos(way), sin(way));
    let one = |d: f64, p: f64, page: f64| {
        if d > 1e-6 {
            (page - p) / d
        } else if d < -1e-6 {
            -p / d
        } else {
            99.0
        }
    };
    one(dx, p.0, s.page.0).min(one(dy, p.1, s.page.1)).max(0.0)
}

/// The tape along `line`, from the case to its hook: black, with a gold tick for every bit of it, counted from the hook.
fn tape_along(fx: &mut Fx, line: &[P], h: f64) {
    let long: f64 = line.windows(2).map(|q| dist(q[0], q[1])).sum();
    if long < 0.08 {
        return;
    }
    fx.band(
        h,
        line.iter().map(|&p| (p, TAPE)).collect::<Vec<_>>(),
        LACQUER,
        0.0,
        true,
        1.0,
    );
    let at = |d: f64| bf_picture::page::strike::geom::along_path(line, (d / long).clamp(0.0, 1.0));
    let shine: Vec<(P, f64)> = (0..=24)
        .map(|i| at(long * f64::from(i) / 24.0))
        .map(|(p, a)| (off(p, a, 0.0, -0.15), 0.05))
        .collect();
    fx.band(h + 0.001, shine, mix(SHEEN, LACQUER, 0.35), 0.0, false, 1.0);
    let n = (long / 0.36) as u32;
    for i in 1..=n {
        let (p, a) = at(long - 0.36 * f64::from(i));
        let (deep, w) = if i % 4 == 0 { (0.62, 0.07) } else { (0.3, 0.045) };
        let q = |y: f64| (off(p, a, 0.0, y), w);
        fx.band(
            h + 0.002,
            [q(0.92 * TAPE), q(0.92 * TAPE - deep)],
            GOLD,
            0.0,
            false,
            1.0,
        );
    }
    let (p, a) = at(long);
    let mut hook = Tool::new(Place::along(up(p, h + 0.1), a));
    hook.bar(-0.5, -0.62 * TAPE, 0.05, 0.62 * TAPE, SILVER)
        .metal()
        .bar(-0.02, -1.3 * TAPE, 0.22, 1.3 * TAPE, SILVER)
        .metal();
    fx.tool(hook);
}

/// The case, its mouth on the way: black lacquer with a gold lid and a red lock, `k` its size, `pressed` the lock.
fn case(fx: &mut Fx, at: P3, way: f64, k: f64, pressed: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    t.oval((0.55, 1.86 - 0.16 * pressed), 0.42, 0.34, RIBBON);
    t.slab(
        &[
            (-1.2, -0.35),
            (-0.95, -0.6),
            (1.3, -0.6),
            (1.3, 0.55),
            (1.05, 1.35),
            (0.55, 1.75),
            (-0.7, 1.75),
            (-1.2, 1.3),
        ],
        LACQUER,
    );
    t.slab(
        &[
            (-1.0, 1.15),
            (-0.62, 1.55),
            (0.2, 1.55),
            (0.2, 1.45),
            (-0.55, 1.45),
            (-0.9, 1.1),
        ],
        SHEEN,
    )
    .flat();
    t.dot((0.0, 0.55), 0.84 * k, GOLD).metal();
    t.dot((0.0, 0.55), 0.62 * k, LACQUER);
    for i in 0..13 {
        // thirteen of them
        let a = TAU * f64::from(i) / 13.0;
        t.dot(polar((0.0, 0.55), a, 0.44), 0.05 * k, GOLD).flat();
    }
    t.bar(1.05, -0.62, 1.42, 0.62, GOLD).metal();
    fx.tool(t);
}

fn tape(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, _) = shot.at(1.0);
    let hit = s.blows.first();
    let way = angle(s.me, hit.map_or(touch, |b| b.at));
    let mouth = polar(s.me, way, MOUTH);
    let rim = (dist(s.me, touch) - MOUTH).max(0.6);
    let edge = (to_edge(s, s.me, way) - MOUTH - 0.2).max(rim);
    // zip, zip, it buckles; back; and then
    let out = if s.b < -0.55 {
        let two = 1.5 * eo(s.on(-3.35, -3.15)) + 1.8 * eo(s.on(-2.9, -2.65));
        lerp(two.min(rim - 0.3), 0.45, eio(s.on(-2.0, -1.6)))
    } else if s.age <= 0.0 {
        lerp(0.45, rim, ei(s.on(-0.55, 0.0)))
    } else if s.b < HOME {
        lerp(rim, edge, eo(seg(s.age, 0.0, 0.22)))
    } else {
        edge * (1.0 - ei(s.on(HOME, HOME + 0.6)))
    };
    let sags = 1.5 * (pop(s.on(-2.6, -2.35)) * (1.0 - eo(s.on(-2.0, -1.75))));
    let hums = 0.16 * fade(s.age, 0.7) * sin(s.t * 60.0);
    let whips = 1.5 * bump(s.on(HOME - 0.02, HOME + 0.6));
    let line: Vec<P> = (0..=28)
        .map(|i| f64::from(i) / 28.0)
        .map(|v| {
            let across = sags * v * v * v
                + hums * sin(PI * v)
                + whips * sin(11.0 * v - 26.0 * s.age) * bump(v)
                + 0.03 * sin(s.t * 80.0) * s.on(-1.6, -1.4) * v;
            off(mouth, way, out * v, across)
        })
        .collect();
    tape_along(fx, &line, LOW + 0.1);
    // the case: clack, down it comes; at the end it swallows its hook, and is put away
    let falls = ei(s.on(-4.0, -3.75));
    let knock = ring(s.since(HOME + 0.6), 3.0, 0.35);
    let away = ei(s.on(3.1, 3.8));
    let kick = 0.5 * bump(s.on(-0.1, 0.5));
    let at = off(s.me, way, MOUTH - 1.35 - 0.6 * knock - kick, 0.0);
    let pressed = bump(s.on(HOME - 0.25, HOME + 0.8)).max(s.on(-3.4, -3.3) * (1.0 - s.on(-0.1, 0.2)));
    case(
        fx,
        up(at, LOW + 0.3 + 6.0 * (1.0 - falls)),
        way + 0.2 * knock,
        (1.0 - away) * s.on(-4.0, -3.9),
        pressed,
    );
    fx.dust(at, 1.8, s.since(-3.75) / 0.5, s.seed);
    fx.star(up(mouth, MID + 0.4), 1.2, SHEEN, s.since(HOME + 0.6), s.seed + 2);
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), way, -0.5 * knock.max(0.0) - kick),
            lift: 0.5 * bump(s.on(-3.75, -3.4)),
            ..Pose::REST
        },
    );
    if s.age > 0.0 {
        // its hook bites into the page's edge
        let end = polar(mouth, way, edge);
        fx.scraps(up(end, LOW + 0.5), s.age - 0.2, 0.7, 7, 6.0, hex(0xfaf1da), s.seed + 3);
        fx.dust(end, 1.4, (s.age - 0.2) / 0.5, s.seed + 4);
    }
    if let Some(b) = hit.filter(|b| b.landed() && !b.popped) {
        // up, and down on the tape; and then that goes from under it
        let hop = bump(s.on(0.05, 0.85));
        let spun = s.on(HOME + 0.1, HOME + 1.7);
        let drunk = bump(spun) * 0.35;
        fx.pose(
            b.ball,
            Pose {
                lift: 2.6 * hop + 0.5 * bump(s.on(HOME + 0.1, HOME + 0.4)),
                squash: -0.35 * ring(s.age, 3.0, 0.35) - 0.25 * ring(s.since(0.85), 4.0, 0.4),
                way: if s.b < 0.8 { way } else { PI / 2.0 },
                roll: 1080.0 * eo(spun) + hums * 40.0,
                off: (drunk * sin(20.0 * spun), 0.4 * drunk * cos(20.0 * spun)),
                ..Pose::REST
            },
        );
    }
}

/// What it leaves: a scale printed over the page, a long tick for each of its thirteen metres.
fn scale(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let to = s.blows.first().map_or(shot.at(1.0).0, |b| b.at);
    let way = angle(s.me, to);
    let k = s.on(HOME, HOME + 0.5);
    if k <= 0.0 {
        return;
    }
    let edge = to_edge(s, s.me, way);
    let mut pen = fx.paper();
    for y in [-TAPE, TAPE] {
        pen.line(
            off(s.me, way, MOUTH, y),
            off(s.me, way, edge, y),
            0.07,
            LACQUER,
            0.55 * k,
        );
    }
    let n = ((edge - MOUTH) / 0.47) as u32;
    for i in 0..n {
        let x = MOUTH + 0.47 * f64::from(i);
        let deep = if i % 3 == 0 { 0.62 } else { 0.3 };
        pen.line(
            off(s.me, way, x, TAPE),
            off(s.me, way, x, TAPE - deep),
            0.07,
            LACQUER,
            0.55 * k,
        );
    }
}

// ---- WORLD RECORD

/// How long the horn is as it is drawn, from its foot to the middle of its bell: balls.
const HORN: f64 = 11.0;
/// How long it looks when it stands: seen from so high up.
const STANDS: f64 = 0.62;
/// When it begins to fall, and when it blows.
const FALLS: f64 = -0.95;
const BLOWS: f64 = 1.5;

/// The horn along `ang` from its foot at `at`, `long` to the middle of its bell, `k` across; `dressed` its sash and
/// `honoured` its rosette, 0 to 1.
fn horn(fx: &mut Fx, at: P3, ang: f64, long: f64, k: f64, dressed: f64, honoured: f64) {
    if long < 0.2 {
        return;
    }
    let mut t = Tool::new(Place::along(at, ang).scaled(long / HORN, k));
    let r = |x: f64| x * k;
    // its neck and mouthpiece, over the top and down again
    t.taper(
        &[(9.3, 0.78), (10.2, 1.25), (10.5, 2.2), (9.9, 2.8)],
        r(0.26),
        r(0.17),
        GOLD,
    )
    .metal();
    t.rod((9.9, 2.8), (9.3, 3.1), r(0.2), INK);
    // the body, and the tube that comes back up from the bow
    t.oval((0.7, 0.0), 0.95, 1.42, LACQUER);
    t.slab(&[(0.7, 0.16), (9.5, 0.46), (9.5, 1.06), (0.7, 1.42)], LACQUER);
    t.slab(&[(0.9, 1.22), (9.3, 0.94), (9.3, 0.86), (0.9, 1.06)], SHEEN)
        .flat();
    t.slab(
        &[
            (0.7, -0.14),
            (6.4, -0.06),
            (8.4, 0.28),
            (9.7, 0.85),
            (10.5, 1.6),
            (10.5, -1.6),
            (9.7, -1.35),
            (8.4, -1.38),
            (6.4, -1.42),
            (0.7, -1.42),
        ],
        LACQUER,
    );
    t.slab(
        &[
            (0.9, -0.36),
            (6.4, -0.3),
            (8.8, 0.1),
            (8.8, -0.02),
            (6.4, -0.46),
            (0.9, -0.54),
        ],
        SHEEN,
    )
    .flat();
    // its rings, rods and keys
    for x in [1.5, 4.2, 6.9] {
        t.bar(x, 0.1, x + 0.3, 1.42 - 0.04 * x, GOLD).metal();
        t.bar(x, -1.46, x + 0.3, -0.08, GOLD).metal();
    }
    t.rod((1.8, 0.02), (8.6, 0.24), r(0.08), GOLD).metal();
    for (x, y, d) in [
        (2.5, 0.72, 0.42),
        (3.5, 0.72, 0.42),
        (5.6, 0.7, 0.38),
        (6.4, 0.7, 0.34),
        (7.9, 0.7, 0.3),
        (2.9, -0.8, 0.48),
        (7.7, -0.6, 0.46),
    ] {
        t.dot((x, y), r(d), GOLD).metal();
        t.dot((x, y), r(0.45 * d), mix(GOLD, INK, 0.45)).flat();
    }
    // the bell: a gold rim round the dark
    t.oval((HORN, 0.0), 1.72, 1.9, GOLD).metal();
    t.oval((HORN, 0.0), 1.42, 1.58, mix(LACQUER, INK, 0.5));
    if dressed > 0.02 {
        // the sash comes down over it
        let x = 4.75 + 3.0 * (1.0 - dressed);
        t.slab(
            &[(x - 0.55, 1.5), (x + 0.35, 1.5), (x + 1.25, -1.55), (x + 0.35, -1.55)],
            RIBBON,
        );
        t.slab(
            &[(x - 0.45, 1.5), (x - 0.33, 1.5), (x + 0.57, -1.55), (x + 0.45, -1.55)],
            GOLD,
        )
        .flat();
        t.slab(
            &[(x + 0.13, 1.5), (x + 0.25, 1.5), (x + 1.15, -1.55), (x + 1.03, -1.55)],
            GOLD,
        )
        .flat();
    }
    fx.tool(t);
    if honoured > 0.02 {
        let p = off((at.0, at.1), ang, 5.2 * long / HORN, 0.0);
        rosette(fx, up(p, at.2 + 0.4), 0.0, honoured * k, 1.0);
    }
}

/// The record's rosette: pleated red, a cream heart, two tails; `flat` how much of it one sees (1 its face, 0 its edge).
fn rosette(fx: &mut Fx, at: P3, roll: f64, k: f64, flat: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k * flat.max(0.12), k));
    for x in [-1.0, 1.0] {
        t.slab(
            &[
                (0.1 * x, -0.4),
                (0.62 * x, -0.4),
                (0.9 * x, -1.9),
                (0.6 * x, -1.65),
                (0.3 * x, -1.9),
            ],
            mix(RIBBON, INK, 0.18),
        );
    }
    let pleats: Vec<P> = (0..32)
        .map(|i| {
            polar(
                (0.0, 0.0),
                f64::from(i) * TAU / 32.0,
                if i % 2 == 0 { 1.02 } else { 0.86 },
            )
        })
        .collect();
    t.slab(&pleats, RIBBON);
    t.oval((0.0, 0.0), 0.6, 0.6, hex(0xf6ead0));
    t.oval((0.0, 0.0), 0.36, 0.36, GOLD).metal();
    fx.tool(t);
}

/// Where the rosette rolls to when it has come off: beside the horn, clear of all balls.
fn rolls_to(s: &Strike, c: P) -> (P, P) {
    let way = angle(s.me, c);
    let from = along(s.me, c, 0.5);
    let taken = balls(s, (-9.0, -9.0));
    let all = [
        (-1.0, 2.9),
        (1.0, 2.9),
        (0.8, -2.9),
        (-1.2, -2.9),
        (2.4, 3.2),
        (-2.6, -3.2),
    ];
    let room = |p: P| {
        let near = taken.iter().map(|&q| dist(p, q)).fold(9.0, f64::min);
        near.min(p.0).min(p.1).min(s.page.0 - p.0).min(s.page.1 - p.1)
    };
    let best = all
        .iter()
        .map(|&(x, y)| off(from, way, x, y))
        .fold((from, -9.0), |a, p| if room(p) > a.1 + 0.3 { (p, room(p)) } else { a });
    (from, best.0)
}

/// How far it falls: onto the ball it hits; and stopped by a note as far as it is long, short of whom it was meant for.
fn falls_far(s: &Strike, hits: bool, c: P) -> f64 {
    let far = dist(s.me, c);
    let aim = s.aim.map_or(HORN, |a| dist(s.me, a) - 2.8);
    if hits { far } else { far.max(aim.min(8.5)) }
}

fn timber(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, _) = shot.at(1.0);
    let hit = s.blows.first();
    let c = match (hit, shot.on) {
        (Some(b), On::Ball) => b.at,
        _ => touch,
    };
    let way = angle(s.me, c);
    let far = falls_far(s, hit.is_some(), c);
    let c = polar(s.me, way, far);
    let up_way = -PI / 2.0;
    // which way it goes over, so that it can lean the other way first
    let side = if sin(way - up_way) >= 0.0 { 1.0 } else { -1.0 };
    let sway = |b: f64| side * -0.2 * seg(b, -2.6, -1.2) * sin(PI * (b + 2.6) / 0.55);
    let rise = pop(s.on(-4.0, -3.45));
    let (ang, long) = if s.age < 0.0 {
        let u = s.on(FALLS, 0.0);
        let u = u * u * lerp(u, 1.0, 0.25);
        let lean = up_way + sway(s.b.min(FALLS));
        (turn(lean, way, u), far * lerp(STANDS * rise, 1.0, u))
    } else {
        // it lies; it hops once; it is hauled home by the foot
        let hop = 0.045 * bump(seg(s.age, 0.02, 0.3)) + 0.02 * ring(s.since(BLOWS), 6.0, 0.4).abs();
        (way - side * hop, far * (1.0 - ei(s.on(3.0, 3.8))))
    };
    let on = if s.age < 0.0 { pop(s.on(-2.75, -2.5)) } else { 0.0 };
    // (seen from above it is as wide as it is near)
    let k = lerp(1.12, 0.98, if s.age < 0.0 { s.on(FALLS, 0.0) } else { 1.0 }) * (1.0 - 0.7 * s.on(3.2, 3.8));
    let blown = 1.0 + 0.1 * bump(s.on(BLOWS - 0.4, BLOWS)) + 0.08 * ring(s.since(BLOWS), 5.0, 0.4);
    let foot = polar(s.me, ang, 0.2);
    horn(
        fx,
        up(foot, LOW),
        ang,
        (long - 0.2).max(0.0),
        k * blown,
        eo(s.on(-3.3, -3.05)),
        on,
    );
    fx.pose(
        s.who,
        Pose {
            squash: -0.25 * ring(s.since(-3.6), 3.0, 0.5) - 0.2 * ring(s.age, 4.0, 0.4),
            way: PI / 2.0,
            off: (0.18 * sway(s.b.min(FALLS)) * 5.0 * (1.0 - s.on(FALLS, 0.0)), 0.0),
            ..Pose::REST
        },
    );
    if s.age < 0.0 {
        // creak, creak
        for i in 0..3 {
            let u = seg(s.since(-2.33 + 0.55 * f64::from(i)), 0.0, 0.3);
            if u > 0.0 && u < 1.0 {
                let x = if i % 2 == 0 { -side } else { side };
                for j in 0..3 {
                    let a = PI / 2.0 - x * (PI / 2.0 + 0.35 * f64::from(j - 1));
                    let q = |r: f64| off(polar(s.me, up_way, 1.6), a, r + 0.6 * eo(u), 0.0);
                    fx.band(
                        MID + 2.0,
                        [(q(1.9), 0.12 * (1.0 - u) + 0.03), (q(2.6), 0.04)],
                        WHITE,
                        0.4,
                        true,
                        1.0,
                    );
                }
            }
        }
        if s.b > FALLS {
            let tip = polar(foot, ang, long);
            fx.streaks(
                up(tip, LOW + 0.2),
                ang - side * PI / 2.0,
                3.0 * s.on(FALLS, 0.0),
                2.4,
                SHEEN,
                0.5 * s.on(-0.6, 0.0),
            );
        }
        return;
    }
    // timber: dust all along it
    for i in 0..5u32 {
        let p = along(s.me, c, 0.2 + 0.17 * f64::from(i));
        for x in [-1.0, 1.0] {
            fx.dust(
                off(p, way, 0.0, 1.9 * x),
                1.7,
                s.now / 0.75,
                s.seed + 10 + u64::from(i) * 2 + (x > 0.0) as u64,
            );
        }
    }
    fx.ripple(c, 13.0 * eo(seg(s.now, 0.0, 0.9)), 1.2, 3.0, 0.5 * fade(s.now, 0.9));
    // the rosette has come off, and rolls away till it falls over
    let (from, to) = rolls_to(s, c);
    let roll = eo(s.on(0.0, 2.2));
    let falls = s.on(2.2, 3.4);
    let p = along(from, to, roll);
    let spin = if falls <= 0.0 {
        cos(9.0 * roll)
    } else {
        lerp(cos(9.0), 1.0, eo(falls))
    };
    let wob = 0.3 * sin(26.0 * falls * falls) * (1.0 - falls);
    rosette(
        fx,
        up((p.0, p.1 - 1.6 * bump(s.on(0.0, 0.6))), LOW + 0.3),
        0.25 * side * roll + wob,
        1.0,
        spin.abs().max(0.2),
    );
    // and then it blows, with you in it
    let blows = s.since(BLOWS);
    if blows > 0.0 && blows < 0.8 {
        fx.shock(c, 7.0 * eo(seg(blows, 0.0, 0.5)), seg(blows, 0.0, 0.55), LACQUER);
        fx.ripple(c, 11.0 * eo(seg(blows, 0.0, 0.8)), 0.9, 4.0, 0.35 * fade(blows, 0.8));
        for i in 0..5u64 {
            let a = -PI / 2.0 + 0.5 * (i as f64 - 2.0);
            let u = seg(blows, 0.0, 0.6);
            fx.puff(
                up(polar(c, a, 1.2 + 2.4 * eo(u)), MID + 0.5),
                0.7,
                SMOKE,
                u,
                s.seed + 30 + i,
            );
        }
    }
    if let Some(b) = hit.filter(|b| b.landed() && !b.popped) {
        let fly = s.on(BLOWS, BLOWS + 1.1);
        fx.pose(
            b.ball,
            Pose {
                lift: 0.9 * bump(seg(s.age, 0.0, 0.28)) + 4.4 * bump(fly),
                squash: -0.4 * ring(s.age, 3.0, 0.45) + 0.22 * bump(s.on(BLOWS - 0.4, BLOWS))
                    - 0.3 * ring(s.since(BLOWS + 1.1), 4.0, 0.4),
                way: PI / 2.0,
                roll: 720.0 * eio(fly),
                off: (0.05 * sin(s.t * 75.0) * bump(s.on(BLOWS - 0.5, BLOWS + 0.05)), 0.0),
                ..Pose::REST
            },
        );
    }
}

/// What it leaves: the rosette, lying where it fell over.
fn rosette_left(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let c = match (s.blows.first(), shot.on) {
        (Some(b), On::Ball) => b.at,
        _ => shot.at(1.0).0,
    };
    let k = s.on(3.6, 4.2);
    if k <= 0.0 {
        return;
    }
    let c = polar(s.me, angle(s.me, c), falls_far(s, !s.blows.is_empty(), c));
    let (_, at) = rolls_to(s, c);
    let mut pen = fx.paper();
    let red = mix(RIBBON, INK, 0.25);
    for x in [-1.0, 1.0] {
        let tail = [(0.1, 0.4), (0.6, 0.4), (0.88, 1.8), (0.6, 1.6), (0.3, 1.8)].map(|(a, b)| (at.0 + a * x, at.1 + b));
        pen.poly(&tail, mix(red, INK, 0.2), 0.8 * k);
    }
    let pleats: Vec<P> = (0..32)
        .map(|i| polar(at, f64::from(i) * TAU / 32.0, if i % 2 == 0 { 1.02 } else { 0.86 }))
        .collect();
    pen.poly(&pleats, red, 0.85 * k)
        .disc(at, 0.6, hex(0xc9b896), 0.85 * k)
        .disc(at, 0.36, hex(0xb08a38), 0.85 * k);
}

// ---- 164 YEARS

/// Half the plan, unfolded.
const SHEET: P = (4.9, 3.75);
/// When each part comes down on it: bow, body, tube, bell, neck; then the keys rain.
const PARTS: [f64; 5] = [0.7, 1.2, 1.7, 2.2, 2.7];
const KEYS: f64 = 3.0;
/// The first note it plays, and the breath for the second.
const TRIES: f64 = 3.4;
const BREATHES: f64 = 3.6;

/// Where the horn on the plan has its keys.
const PADS: [(f64, f64, f64); 8] = [
    (-2.75, 1.5, 0.34),
    (-2.8, 0.7, 0.36),
    (-2.85, -0.2, 0.4),
    (-2.7, -1.2, 0.42),
    (-1.5, -2.55, 0.42),
    (1.4, -2.5, 0.44),
    (2.85, -1.1, 0.4),
    (2.8, 0.0, 0.36),
];

/// The points round one half of the bow, from angle `a0` to `a1`, `r` to its middle, `w` to each side.
fn bend(c: P, rx: f64, ry: f64, a0: f64, a1: f64, w0: f64, w1: f64) -> Vec<P> {
    let q = |u: f64, k: f64| {
        let a = lerp(a0, a1, u);
        let w = lerp(w0, w1, u);
        (c.0 + (rx + k * w) * cos(a), c.1 + (ry + k * w) * sin(a))
    };
    let out = (0..=12).map(|i| q(f64::from(i) / 12.0, 1.0));
    out.chain((0..=12).rev().map(|i| q(f64::from(i) / 12.0, -1.0)))
        .collect()
}

/// The part `i` of the horn on the plan, as one shape round the ball in the middle of it (y up).
fn part(i: usize) -> Vec<P> {
    match i {
        0 => bend((0.0, -1.2), 2.8, 1.35, -PI, 0.0, 0.5, 0.68),
        1 => vec![(-3.3, -1.2), (-2.3, -1.2), (-2.42, 2.2), (-3.08, 2.2)],
        2 => vec![(2.12, -1.2), (3.48, -1.2), (3.6, 0.9), (2.0, 0.9)],
        3 => vec![(2.0, 0.9), (3.6, 0.9), (3.85, 1.9), (4.6, 2.9), (1.0, 2.9), (1.75, 1.9)],
        _ => {
            let line: Vec<P> = vec![(-2.75, 2.2), (-2.72, 2.95), (-2.1, 3.3), (-1.2, 3.15), (-0.45, 2.75)];
            let side = |k: f64| {
                line.iter().enumerate().map(move |(j, &(x, y))| {
                    let w = lerp(0.3, 0.17, j as f64 / 4.0) * k;
                    // (out: to the left of it, then over it)
                    let a = [PI, 2.6, 1.7, 1.35, 1.2][j];
                    (x + w * cos(a), y + w * sin(a))
                })
            };
            side(1.0)
                .chain(side(-1.0).collect::<Vec<_>>().into_iter().rev())
                .collect()
        }
    }
}

/// The plan's paper at `at`, open from (`lo`) to (`hi`) round it, with its drawing, `drawn` strong, where it is open;
/// `fresh` is how much of its pale back one sees.
#[allow(clippy::too_many_arguments)] // a sheet's own numbers
fn sheet(fx: &mut Fx, at: P3, roll: f64, lo: P, hi: P, fresh: f64, drawn: f64) {
    let mut t = Tool::new(Place::facing(at, roll));
    t.slab(
        &[(lo.0, lo.1), (hi.0, lo.1), (hi.0, hi.1), (lo.0, hi.1)],
        mix(PLAN, CHALK, 0.36 * fresh),
    )
    .flat();
    let place = t.place();
    fx.tool(t);
    if drawn <= 0.0 {
        return;
    }
    let h = at.2 + 0.002;
    let clip = |p: P| (p.0.clamp(lo.0 + 0.12, hi.0 - 0.12), p.1.clamp(lo.1 + 0.12, hi.1 - 0.12));
    let mut line = |pts: &[P], w: f64, a: f64| {
        let pts: Vec<(P, f64)> = pts.iter().map(|&p| (place.point(clip(p)), w)).collect();
        fx.band(h, pts, CHALK, 0.0, false, a * drawn);
    };
    // its folds, its frame, and the horn as it was drawn
    for x in [-1.63, 1.63] {
        line(&[(x, -9.0), (x, 9.0)], 0.05, 0.28);
    }
    for y in [-1.25, 1.25] {
        line(&[(-9.0, y), (9.0, y)], 0.05, 0.28);
    }
    let (x, y) = (SHEET.0 - 0.25, SHEET.1 - 0.25);
    line(&[(-x, -y), (x, -y), (x, y), (-x, y), (-x, -y)], 0.045, 0.9);
    for i in 0..5 {
        let mut round = part(i);
        round.push(round[0]);
        line(&round, 0.05, 1.0);
    }
    // how high it is to be
    line(&[(-4.1, -3.2), (-4.1, 3.2)], 0.04, 0.9);
    for y in [-3.2, 3.2] {
        line(&[(-4.35, y), (-3.85, y)], 0.04, 0.9);
    }
}

fn plan(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, _) = shot.at(1.0);
    let hit = s.blows.first();
    let c = match (hit, shot.on) {
        (Some(b), On::Ball) => b.at,
        _ => touch,
    };
    // folded up it slides over; a flap a half beat falls open, and with the last it is there
    let slides = eio(s.on(-3.2, -0.2));
    let from = polar(s.me, s.way, 2.6);
    let path = along(shot.at(slides).0, c, slides * slides);
    let at = along(from, path, eo(s.on(-3.2, -2.6)));
    // (slowly: so much blue at once would flash)
    let flap = |b0: f64| eio(s.on(b0, b0 + 0.48));
    let small = (1.63, 1.25);
    let grown = pop(s.on(-4.0, -3.6));
    let lo = (
        -lerp(small.0, SHEET.0, flap(-1.5)) * grown,
        -lerp(small.1, SHEET.1, flap(-0.55)) * grown,
    );
    let hi = (
        lerp(small.0, SHEET.0, flap(-2.0)) * grown,
        lerp(small.1, SHEET.1, flap(-1.0)) * grown,
    );
    let fresh = [-2.0, -1.5, -1.0, -0.55]
        .iter()
        .map(|&b| bump(s.on(b, b + 0.48)))
        .fold(0.0, f64::max);
    let gone = s.on(4.0, 4.5);
    let tilt = 0.12 * sin(4.0 * slides) * (1.0 - slides) + 0.7 * gone;
    let thud = PARTS.iter().map(|&b| fade(s.since(b), 0.22)).fold(0.0, f64::max);
    let lift = 0.25 * fresh + 0.8 * gone;
    let shake = 0.07 * thud * sin(s.t * 80.0);
    if grown > 0.05 {
        sheet(
            fx,
            up((at.0 + shake, at.1), 0.1 + lift),
            tilt,
            lo,
            hi,
            fresh,
            1.0 - seg(gone, 0.0, 0.25),
        );
    }
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, 0.5 * bump(s.on(-3.4, -2.9))),
            ..Pose::REST
        },
    );
    if s.age < 0.0 {
        return;
    }
    // four pins
    for (i, (x, y)) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .into_iter()
        .enumerate()
    {
        let p = (c.0 + x * (SHEET.0 - 0.45), c.1 + y * (SHEET.1 - 0.45));
        let since = s.now - 0.04 * i as f64;
        let k = eo(seg(since, 0.0, 0.08)) * (1.0 - gone);
        if k > 0.0 {
            let mut t = Tool::new(Place::facing(up(p, LOW + 3.0 * (1.0 - k)), 0.0));
            t.dot((0.0, 0.0), 0.3 * (1.0 - gone), GOLD).metal();
            fx.tool(t);
            fx.star(up(p, LOW + 0.2), 0.8, SHEEN, since - 0.08, s.seed + 20 + i as u64);
        }
    }
    // the parts, one by one, each on its place
    let hiccup = 0.1 * ring(s.since(TRIES), 3.0, 0.25);
    let breath = 1.0 + 0.1 * eo(s.on(BREATHES, 3.95)) + hiccup;
    for (i, b0) in PARTS.into_iter().enumerate() {
        let u = ei(s.on(b0 - 0.45, b0));
        if u <= 0.0 {
            continue;
        }
        // (at the end each flies its own way)
        let mid = [(0.0, -2.4), (-2.8, 0.5), (2.8, -0.1), (2.8, 2.0), (-1.6, 3.0)][i];
        let a = angle((0.0, 0.0), (mid.0, -mid.1));
        let p = polar(c, a, 8.0 * eo(gone));
        let h = LOW + 13.0 * (1.0 - u) + 4.0 * gone;
        let roll = 2.5 * gone * if i % 2 == 0 { 1.0 } else { -1.0 };
        let mut t = Tool::new(Place::facing(up((p.0 + shake, p.1), h), roll).scaled(breath, breath));
        t.slab(&part(i), if i == 4 { GOLD } else { LACQUER });
        match i {
            0 => {
                t.slab(&bend((0.0, -1.2), 2.62, 1.2, -PI + 0.25, -0.35, 0.05, 0.09), SHEEN)
                    .flat();
            }
            1 => {
                t.slab(&[(-3.02, -1.0), (-2.86, -1.0), (-2.86, 2.0), (-2.95, 2.0)], SHEEN)
                    .flat();
                t.bar(-3.4, 1.9, -2.3, 2.3, GOLD)
                    .metal()
                    .bar(-3.42, -1.35, -2.2, -1.0, GOLD)
                    .metal();
            }
            2 => {
                t.slab(&[(2.36, -1.0), (2.56, -1.0), (2.5, 0.8), (2.28, 0.8)], SHEEN)
                    .flat();
                t.bar(2.0, -1.35, 3.6, -1.0, GOLD)
                    .metal()
                    .bar(1.9, 0.7, 3.7, 1.05, GOLD)
                    .metal();
            }
            3 => {
                t.slab(
                    &[
                        (2.2, 1.15),
                        (2.45, 1.15),
                        (2.2, 1.95),
                        (1.65, 2.6),
                        (1.4, 2.6),
                        (1.95, 1.9),
                    ],
                    SHEEN,
                )
                .flat();
                t.oval((2.8, 2.95), 1.86, 0.52, GOLD)
                    .metal()
                    .oval((2.8, 2.98), 1.55, 0.34, INK);
            }
            _ => {
                t.metal().rod((-0.45, 2.75), (0.05, 2.35), 0.2, INK);
            }
        }
        fx.tool(t);
        let since = s.since(b0);
        fx.dust((c.0 + mid.0, c.1 - mid.1), 1.7, since / 0.45, s.seed + 60 + i as u64);
    }
    // the keys come down like rain: tick, tick, tick
    for (i, &(x, y, r)) in PADS.iter().enumerate() {
        let b0 = KEYS + 0.05 * i as f64;
        let u = ei(s.on(b0 - 0.3, b0));
        if u > 0.0 && gone < 1.0 {
            let a = angle((0.0, 0.0), (x, -y));
            let p = polar((c.0 + x * breath, c.1 - y * breath), a, 11.0 * eo(gone));
            let mut t = Tool::new(Place::facing(up(p, LOW + 0.2 + 10.0 * (1.0 - u)), 0.0));
            t.dot((0.0, 0.0), r * (1.0 - gone), GOLD).metal();
            t.dot((0.0, 0.0), 0.42 * r * (1.0 - gone), mix(GOLD, INK, 0.4)).flat();
            fx.tool(t);
        }
    }
    let bell = (c.0 + 2.8, c.1 - 3.0);
    // finished at last. Its first note: pff
    let tries = s.since(TRIES);
    if tries > 0.0 && s.b < 4.0 {
        let u = seg(tries, 0.0, 0.32);
        fx.puff(
            up((bell.0, bell.1 - 0.5 - 0.9 * eo(u)), MID + 1.0),
            0.95,
            SMOKE,
            u,
            s.seed + 70,
        );
        if u < 1.0 {
            // (and a drop of water)
            let q = (bell.0 - 1.9 * u, bell.1 + 0.2 - 2.2 * bump(0.8 * u) + 2.0 * u * u);
            let mut t = Tool::new(Place::facing(up(q, MID + 1.0), 0.0));
            t.dot((0.0, 0.0), 0.17, hex(0x8fd0f4));
            fx.tool(t);
        }
    }
    // it breathes in...
    let inhale = s.on(BREATHES, 3.95);
    if inhale > 0.0 && inhale < 1.0 {
        for i in 0..7u64 {
            let a = -PI / 2.0 + 0.36 * (i as f64 - 3.0);
            let u = (2.2 * inhale + rnd(s.seed, 80 + i)).fract();
            let q = |d: f64| polar(bell, a, 0.4 + 3.4 * (1.0 - u) + d);
            fx.band(MID + 0.8, [(q(0.0), 0.02), (q(0.8), 0.09)], SHEEN, 0.0, true, bump(u));
        }
    }
    // ...and there it is
    let note = s.since(4.0);
    if note >= 0.0 {
        fx.ripple(c, 16.0 * eo(seg(note, 0.0, 0.5)), 1.4, 3.0, 0.7);
        for i in 0..3u64 {
            let u = seg(note, 0.05 * i as f64, 0.3 + 0.05 * i as f64);
            fx.ring3(
                up(bell, MID + 1.0),
                1.5 + 7.0 * eo(u),
                0.35 * (1.0 - u),
                if i == 1 { GOLD } else { LACQUER },
                1.0 - u,
            );
        }
    }
    if let Some(b) = hit.filter(|b| s.b < 4.0 && b.landed() && !b.popped) {
        fx.pose(
            b.ball,
            Pose {
                lift: 1.2 * bump(seg(s.age, 0.0, 0.3)) + 0.55 * bump(seg(since_last(s), 0.0, 0.24)),
                squash: -0.3 * ring(s.age, 3.0, 0.4),
                way: PI / 2.0,
                off: (shake + 0.06 * sin(s.t * 80.0) * inhale, 0.0),
                ..Pose::REST
            },
        );
    }
}

/// Seconds since the last part came down.
fn since_last(s: &Strike) -> f64 {
    PARTS
        .iter()
        .map(|&b| s.since(b))
        .filter(|&t| t >= 0.0)
        .fold(9.0, f64::min)
}

/// What it leaves: the drawing, traced through onto the page in blue.
fn traced(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let c = match (s.blows.first(), shot.on) {
        (Some(b), On::Ball) => b.at,
        _ => shot.at(1.0).0,
    };
    let k = s.on(4.0, 4.4);
    if k <= 0.0 {
        return;
    }
    let mut pen = fx.paper();
    for i in 0..5 {
        let round: Vec<P> = part(i).iter().map(|&(x, y)| (c.0 + x, c.1 - y)).collect();
        for (p, q) in round.iter().zip(round.iter().cycle().skip(1)) {
            pen.line(*p, *q, 0.09, PLAN, 0.6 * k);
        }
    }
    for (x, y, r) in PADS {
        pen.ring((c.0 + x, c.1 - y), 0.8 * r, 0.07, PLAN, 0.6 * k);
    }
}
