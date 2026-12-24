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
//! - LOW, 164 YEARS (trap): its plan of 1846 falls open beside the enemy, and nothing happens for 164 years: sun and moon
//!   chase each other, the horn gets a part, the enemy gets a white beard down to the paper. Finished at last! Its first
//!   note: dust. A spider has a look. The second note takes the beard clean off, and it suits a neighbour. (Boxing's plan.)

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, INK, LOW, MID, On, P3, Place, Pose, SILVER, SMOKE, Show, Strike, Tool, WHITE, Wants, Wear,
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
    low: Act::new(plan).marks(traced).hit(PFF),
    wears: Some(worn),
};

/// It is a cloud of dust that hits: that is the star.
const PFF: Hit = Hit {
    star: 0.0,
    light: 0.7,
    dust: 0.0,
    ..Hit::FULL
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

/// What its attacks leave on a ball.
fn worn(fx: &mut Fx, w: &Worn) {
    match w.what {
        Wear::Left if w.level.is_some() => waits(fx, w),
        Wear::Left => bursts(fx, w),
        _ => {}
    }
}

/// What goes off on the ball it left something on, and throws it up in the air: the lacquer's shell in black splinters.
fn bursts(fx: &mut Fx, w: &Worn) {
    let built = false;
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

/// Where the horn is built: its plan's middle from the enemy's ball, toward the middle of the page; and half the plan.
const SITE: f64 = 4.2;
const SHEET: P = (2.35, 3.5);
/// When its parts come down, beats: bow, body, bell, neck; then its keys, and at last its mouthpiece.
const PARTS: [f64; 4] = [-3.0, -2.0, -1.5, -1.0];
const KEYS: f64 = -0.85;
const CLICK: f64 = -0.5;
/// From when to when the years pass, and how many of their days one sees.
const YEARS: (f64, f64) = (-2.9, -0.45);
const DAYS: f64 = 6.0;
/// When it breathes in for its second note.
const BREATHES: f64 = 3.1;
/// How long the beard is that has grown in 164 years: down to the paper, and on.
const BEARD: f64 = 3.1;
/// Its hair and the shade in it; the sun and the moon.
const HAIR: Col = hex(0xfbf8f0);
const GREY: Col = hex(0xb4b7cc);
const SUN: Col = hex(0xffc62e);
const MOON: Col = hex(0xe6ecff);

/// Which side of the page's middle the ball at `c` stands on (1 the right one): the horn is built on the other side of it.
fn half(c: P, page: P) -> f64 {
    if c.0 > page.0 / 2.0 { 1.0 } else { -1.0 }
}

/// How far the ball's beard is blown aside at the beat `b`, radians, to where the horn's bell looks: thrown up by the first
/// note, which is only dust; and drawn to the bell as that breathes in for the second.
fn blown(b: f64, t: f64) -> f64 {
    let pff = 1.35 * eo(seg(b, -0.14, 0.0));
    let back = if b < 0.25 {
        1.0
    } else {
        cos(4.6 * (b - 0.25)) * fade(b - 0.25, 2.0)
    };
    let sucked = ei(seg(b, BREATHES, 3.95));
    pff * back - 1.25 * sucked + 0.05 * sin(t * 2.3) + 0.09 * sin(t * 50.0) * sucked
}

/// The white beard of the ball at `c`, `long` balls down from its chin, its hair blown `sway` radians aside (to the right),
/// the moustache and the brows `k` big. Drawn at the height `h`.
fn beard(fx: &mut Fx, c: P, h: f64, long: f64, sway: f64, t: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    const N: usize = 10;
    let mut spine = vec![((c.0, c.1 + 0.42), PI / 2.0 - 0.45 * sway)];
    for i in 1..=N {
        let v = i as f64 / N as f64;
        let a = PI / 2.0 - sway * (0.45 + 0.65 * v) - 0.13 * v * sin(3.1 * t - 4.5 * v);
        let last = spine[i - 1].0;
        spine.push((polar(last, a, long / N as f64), a));
    }
    let wide = |v: f64| 0.93 * (1.0 - 0.72 * v * v) * lerp(1.0, 0.86, v);
    let side = |x: f64| {
        let spine = &spine;
        move |i: usize| off(spine[i].0, spine[i].1, 0.0, x * wide(i as f64 / N as f64))
    };
    let (tip, a) = spine[N];
    let w = wide(1.0);
    let mut round: Vec<P> = [(-1.03, -0.16), (-0.7, 0.24), (0.0, 0.5), (0.7, 0.24), (1.03, -0.16)]
        .map(|(x, y)| (c.0 + x, c.1 + y))
        .to_vec();
    round.extend((0..=N).map(side(-1.0)));
    round.extend(
        [(0.34, -0.62), (0.02, -0.3), (0.5, 0.02), (0.02, 0.32), (0.3, 0.66)].map(|(x, y)| {
            let long = (0.4 * long).min(1.0);
            off(tip, a, x * long, y * w)
        }),
    );
    round.extend((0..=N).rev().map(side(1.0)));
    let mut hair = Tool::new(Place::page(h));
    hair.slab(&round, HAIR);
    for x in [-0.62, -0.22, 0.2, 0.6] {
        let line: Vec<P> = (1..N).map(side(x)).collect();
        hair.taper(&line, 0.05, 0.03, GREY).flat();
    }
    fx.tool(hair);
    let mut face = Tool::new(Place::page(h + 0.05));
    for x in [-1.0, 1.0] {
        let q = |pts: &[P]| -> Vec<P> {
            pts.iter()
                .map(|&(a, b)| (c.0 + x * a * k, c.1 + 0.3 + (b - 0.3) * k))
                .collect()
        };
        // (the wind that takes the beard takes the moustache too)
        let up = -0.35 * x * sway.clamp(-1.0, 1.0);
        face.slab(
            &q(&[
                (0.0, 0.2),
                (0.36, 0.1),
                (0.76, 0.22 + 0.4 * up),
                (1.18, 0.62 + up),
                (0.74, 0.56 + 0.4 * up),
                (0.3, 0.56),
                (0.0, 0.46),
            ]),
            HAIR,
        );
        face.slab(
            &q(&[
                (0.14, -0.5),
                (0.3, -0.76),
                (0.66, -0.82),
                (1.0, -0.56),
                (0.66, -0.56),
                (0.36, -0.46),
            ]),
            HAIR,
        );
    }
    fx.tool(face);
}

/// The points round one half of the bow, from angle `a0` to `a1`, `rx` and `ry` to its middle, `w0` to `w1` to each side.
fn bend(c: P, (rx, ry): P, a0: f64, a1: f64, w0: f64, w1: f64) -> Vec<P> {
    let q = |u: f64, k: f64| {
        let a = lerp(a0, a1, u);
        let w = lerp(w0, w1, u);
        (c.0 + (rx + k * w) * cos(a), c.1 + (ry + k * w) * sin(a))
    };
    let out = (0..=12).map(|i| q(f64::from(i) / 12.0, 1.0));
    out.chain((0..=12).rev().map(|i| q(f64::from(i) / 12.0, -1.0)))
        .collect()
}

/// The part `i` of the horn as it is drawn on its plan (x to the enemy, y up), its bell's mouth at the height `lip`: bow,
/// body, bell, neck.
fn part(i: usize, lip: f64) -> Vec<P> {
    match i {
        0 => bend((-0.15, -1.75), (0.85, 0.95), -PI, 0.0, 0.36, 0.5),
        1 => vec![(-1.36, -1.75), (-0.64, -1.75), (-0.76, 2.1), (-1.24, 2.1)],
        2 => vec![
            (0.2, -1.75),
            (1.2, -1.75),
            (1.24, lip - 0.95),
            (1.42, lip - 0.72),
            (1.72, lip - 0.92),
            (2.02, lip - 1.42),
            (2.02, lip + 1.42),
            (1.66, lip + 0.86),
            (1.1, lip + 0.62),
            (0.5, lip + 0.42),
            (0.14, lip - 0.25),
        ],
        _ => vec![
            (-1.22, 2.1),
            (-1.24, 2.62),
            (-1.42, 2.8),
            (-1.86, 2.78),
            (-1.8, 3.08),
            (-1.24, 3.14),
            (-0.88, 2.82),
            (-0.78, 2.1),
        ],
    }
}

/// The horn's gold pads on its plan, and how big they are.
const PADS: [(f64, f64, f64); 7] = [
    (-1.0, 1.5, 0.26),
    (-1.0, 0.85, 0.28),
    (-1.0, 0.15, 0.3),
    (-1.0, -0.6, 0.32),
    (-1.02, -1.35, 0.32),
    (-0.15, -2.72, 0.36),
    (0.7, -1.25, 0.34),
];

/// Where the horn is built for the ball at `c`: beside it, toward the page's middle, clear of the other balls.
fn site(s: &Strike, c: P) -> P {
    let x = c.0 - half(c, s.page) * SITE;
    let others = balls(s, c);
    let room = |y: f64| {
        let near = |&q: &P| ((q.0 - x).abs() - SHEET.0).max((q.1 - y).abs() - SHEET.1);
        others.iter().map(near).fold(9.0, f64::min)
    };
    let mut best = (c.1 - 0.1, -9.0);
    for by in [-0.1, 1.0, -1.1] {
        let y = (c.1 + by).clamp(SHEET.1 + 0.2, (s.page.1 - SHEET.1 - 0.2).max(SHEET.1 + 0.2));
        if room(y).min(1.4) > best.1 + 0.05 {
            best = (y, room(y).min(1.4));
        }
    }
    (x, best.0)
}

/// The plan's paper on the page at `at`, unrolled as far as `open` from its top edge down, with the drawing on it; the horn
/// looks the way `d`.
fn sheet(fx: &mut Fx, at: P3, d: f64, open: f64, lip: f64) {
    let y1 = SHEET.1 - 2.0 * SHEET.1 * open;
    let mut t = Tool::new(Place::facing(at, 0.02 * d).scaled(d, 1.0));
    t.bar(-SHEET.0, y1, SHEET.0, SHEET.1, PLAN).flat();
    let place = t.place();
    fx.tool(t);
    let h = at.2 + 0.002;
    let mut line = |pts: &[P], w: f64, a: f64| {
        let pts: Vec<(P, f64)> = pts.iter().map(|&(x, y)| (place.point((x, y.max(y1))), w)).collect();
        fx.band(h, pts, CHALK, 0.0, false, a);
    };
    for x in [-1.2, 0.0, 1.2] {
        line(&[(x, -SHEET.1 + 0.2), (x, SHEET.1 - 0.2)], 0.035, 0.22);
    }
    for y in [-2.4, -1.2, 0.0, 1.2, 2.4] {
        if y > y1 {
            line(&[(-SHEET.0 + 0.2, y), (SHEET.0 - 0.2, y)], 0.035, 0.22);
        }
    }
    for i in 0..4 {
        let mut round = part(i, lip);
        round.push(round[0]);
        line(&round, 0.055, 1.0);
    }
    if open < 0.98 {
        // (the rest of it is still a roll)
        let mut roll = Tool::new(Place::facing(up((at.0, at.1), at.2 + 0.4), 0.02 * d));
        roll.rod(
            (-SHEET.0 - 0.1, y1),
            (SHEET.0 + 0.1, y1),
            lerp(0.42, 0.16, open),
            mix(PLAN, CHALK, 0.35),
        );
        fx.tool(roll);
    }
}

/// The horn of 1846 as far as it is built at the beat `s.b`, on its plan at `at`: `breath` how big it is blown up.
fn oldest(fx: &mut Fx, s: &Strike, at: P, d: f64, lip: f64, breath: f64) {
    let stand = |h: f64| Place::facing(up(at, h), 0.02 * d).scaled(d * breath, breath);
    let falls = |b0: f64| ei(s.on(b0 - 0.38, b0));
    let high = |u: f64| LOW + 12.0 * (1.0 - u);
    for (i, b0) in PARTS.into_iter().enumerate() {
        let u = falls(b0);
        if u <= 0.0 {
            continue;
        }
        let mut t = Tool::new(stand(high(u)));
        t.slab(&part(i, lip), if i == 3 { GOLD } else { LACQUER });
        match i {
            0 => {
                t.slab(&bend((-0.15, -1.75), (0.98, 1.1), -PI + 0.35, -0.5, 0.05, 0.08), SHEEN)
                    .flat();
            }
            1 => {
                t.slab(&[(-1.24, -1.5), (-1.1, -1.5), (-1.1, 1.9), (-1.17, 1.9)], SHEEN)
                    .flat();
                t.bar(-1.46, -1.95, -0.54, -1.62, GOLD).metal();
                t.bar(-1.34, 1.9, -0.66, 2.2, GOLD).metal();
            }
            2 => {
                t.slab(
                    &[(0.36, -1.5), (0.52, -1.5), (0.5, lip - 0.4), (0.34, lip - 0.4)],
                    SHEEN,
                )
                .flat();
                t.bar(0.08, -1.95, 1.32, -1.62, GOLD).metal();
                // its mouth: a gold rim round the dark
                t.oval((2.02, lip), 0.5, 1.5, GOLD).metal();
                t.oval((2.08, lip), 0.32, 1.2, mix(LACQUER, INK, 0.5)).flat();
            }
            _ => {
                t.metal();
            }
        }
        fx.tool(t);
        let mid = [(-0.1, -2.6), (-1.0, 0.0), (1.0, lip - 0.6), (-1.2, 2.6)][i];
        fx.dust(
            (at.0 + d * mid.0, at.1 - mid.1),
            1.5,
            s.since(b0) / 0.42,
            s.seed + 60 + i as u64,
        );
    }
    // the keys come down like rain
    for (i, &(x, y, r)) in PADS.iter().enumerate() {
        let u = falls(KEYS + 0.04 * i as f64);
        if u > 0.0 {
            let mut t = Tool::new(stand(high(u) + 0.1));
            t.dot((x, y), r, GOLD).metal();
            t.dot((x, y), 0.42 * r, mix(GOLD, INK, 0.4)).flat();
            fx.tool(t);
        }
    }
    let u = falls(CLICK);
    if u > 0.0 {
        let mut t = Tool::new(stand(high(u)));
        t.taper(&[(-1.72, 2.94), (-2.1, 2.9), (-2.5, 2.66)], 0.25, 0.13, SILVER)
            .metal();
        fx.tool(t);
        fx.star(
            up((at.0 - 2.1 * d, at.1 - 2.9), MID + 1.0),
            1.2,
            SHEEN,
            s.since(CLICK),
            s.seed + 77,
        );
    }
}

/// The sun (`day`) or the moon on its way over `c`, `u` from one side of the sky to the other, a streak of light
/// behind it as long as `fast`.
fn in_the_sky(fx: &mut Fx, c: P, u: f64, day: bool, fast: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let at = |u: f64| {
        let a = PI * (1.0 + u);
        (c.0 + 4.9 * cos(a), c.1 + 0.9 + 4.7 * sin(a))
    };
    let col = if day { SUN } else { MOON };
    if fast > 0.05 {
        let tail: Vec<(P, f64)> = (0..=10)
            .map(|i| f64::from(i) / 10.0)
            .map(|v| (at((u - fast * (1.0 - v)).max(0.0)), 0.3 * v * k))
            .collect();
        fx.band(MID + 4.0, tail, col, 0.0, false, 0.5);
    }
    // it comes up and goes down small
    let k = k * eo(seg(bump(u), 0.0, 0.5));
    let mut t = Tool::new(Place::facing(up(at(u), MID + 4.2), if day { 2.0 * u } else { -0.4 }).scaled(k, k));
    if day {
        let rays: Vec<P> = (0..20)
            .map(|i| {
                polar(
                    (0.0, 0.0),
                    f64::from(i) * TAU / 20.0,
                    if i % 2 == 0 { 1.05 } else { 0.66 },
                )
            })
            .collect();
        t.slab(&rays, SUN).flat();
        t.oval((0.0, 0.0), 0.6, 0.6, hex(0xffe98c)).flat();
    } else {
        let out = (0..=12).map(|i| polar((0.0, 0.0), lerp(1.0, TAU - 1.0, f64::from(i) / 12.0), 0.86));
        let back = (0..=12).map(|i| polar((0.42, 0.0), lerp(TAU - 1.45, 1.45, f64::from(i) / 12.0), 0.7));
        t.slab(&out.chain(back).collect::<Vec<_>>(), MOON).flat();
    }
    fx.tool(t);
}

fn plan(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let hit = s.blows.first();
    let c = hit.map_or(s.aim.unwrap_or(shot.at(1.0).0), |b| b.at);
    let d = half(c, s.page);
    let at = site(s, c);
    let lip = (at.1 - c.1 + 0.3).clamp(-0.7, 1.7);
    fx.no_ring();
    fx.no_launch();
    // it throws the plan over, rolled up; that falls open beside the enemy
    let thrown = s.on(-4.0, -3.45);
    if s.b < -3.45 {
        let to = (at.0, at.1 - SHEET.1);
        let p = along(s.me, to, eio(thrown));
        let mut t = Tool::new(Place::facing(
            up(p, MID + 0.5 + 3.5 * bump(thrown)),
            7.0 * (1.0 - eo(thrown)) * s.dir(),
        ));
        t.rod(
            (-SHEET.0 - 0.1, 0.0),
            (SHEET.0 + 0.1, 0.0),
            0.42,
            mix(PLAN, CHALK, 0.35),
        );
        t.bar(-0.2, -0.44, 0.2, 0.44, RIBBON);
        fx.tool(t);
    }
    let gone = s.on(4.0, 4.5);
    let open = eio(s.on(-3.45, -3.02));
    let kick = 1.1 * eo(gone);
    let place = (at.0 - d * kick, at.1);
    if open > 0.0 {
        fx.dust((at.0, at.1 - SHEET.1), 1.6, s.since(-3.45) / 0.4, s.seed + 50);
        sheet(fx, up(at, 0.1), d, open, lip);
    }
    let breathes = s.on(BREATHES, 3.95);
    let pff = bump(s.on(-0.4, 0.3));
    let honk = 0.16 * bump(s.on(3.98, 4.4));
    let breath = 1.0 + 0.09 * ei(breathes) * (1.0 - gone) + 0.05 * pff + honk;
    let shiver = 0.05 * sin(s.t * 70.0) * (breathes + pff) * (1.0 - gone);
    oldest(fx, s, (place.0 + shiver, place.1), d, lip, breath);
    // the shooter's part is done: it looks at its watch, as it were
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, 0.6 * bump(s.on(-4.0, -3.6))),
            squash: 0.2 * ring(s.since(-3.6), 3.0, 0.4),
            way: s.way,
            ..Pose::REST
        },
    );
    // the years: sun and moon chase each other over it, faster and faster
    let u = seg(s.b, YEARS.0, YEARS.1);
    let days = DAYS * u * u;
    if u > 0.0 && s.b < 0.0 {
        let phase = days.fract();
        let fast = (0.9 * u * u).min(0.8);
        let k = 1.0 - s.on(-0.45, -0.3);
        in_the_sky(fx, (c.0 - 1.7 * d, c.1), (2.0 * phase).fract(), phase < 0.5, fast, k);
        let night = 0.5 - 0.5 * sin(TAU * days);
        let calm = lerp(1.0, 0.35, seg(u, 0.35, 0.8));
        let dark = lerp(0.5, night, calm);
        fx.dim(0.42 * dark * seg(u, 0.0, 0.12) * k);
        fx.lit(
            up(c, 4.0),
            mix(SUN, hex(0x6f8cff), dark),
            0.42 * k * seg(u, 0.0, 0.12),
            6.5,
        );
    }
    let old = seg(days, 0.55, DAYS);
    let bell = (c.0 - d * (SITE - 2.15), at.1 - lip);
    if s.age < 0.0 {
        if old > 0.0 {
            let grown = eo(seg(old, 0.0, 0.25));
            beard(
                fx,
                c,
                MID + 0.3,
                0.25 + (BEARD - 0.25) * old,
                d * blown(s.b, s.t),
                s.t,
                grown,
            );
        }
        if let Some(b) = hit {
            let startled = fade(s.since(-3.0), 0.35);
            fx.pose(
                b.ball,
                Pose {
                    lift: 0.6 * bump(seg(s.since(-3.0), 0.0, 0.3)),
                    // (it turns round to it; and gets old, and small)
                    roll: -14.0 * d * s.on(-3.0, -2.7) * (1.0 - s.on(-2.4, -2.0)),
                    squash: 0.1 * startled - 0.07 * old,
                    way: PI / 2.0,
                    off: (0.035 * sin(s.t * 34.0) * old, 0.05 * old),
                    ..Pose::REST
                },
            );
        }
    }
    // its first note after 164 years: pff
    let puffs = s.b.min(0.0) * s.beat + s.age.max(0.0) + 0.35 * (s.now.max(0.0) - s.age.max(0.0));
    pff_of(fx, bell, (c.0 - d * 1.35, c.1 + 0.05), d, puffs, s.seed);
    if s.age < 0.0 {
        return;
    }
    let held = s.given.iter().any(|g| g.age >= 0.0);
    if !held {
        left_behind(fx, s, c, d);
    }
    if held && s.b < 3.4 {
        spider(fx, s, (c.0 + d * 1.95, c.1 - 0.35), c);
    }
    // it breathes in...
    if breathes > 0.0 && breathes < 1.0 {
        for i in 0..7u64 {
            let a = if d > 0.0 { 0.0 } else { PI } + 0.3 * (i as f64 - 3.0);
            let u = (2.4 * breathes + rnd(s.seed, 80 + i)).fract();
            let q = |x: f64| polar(bell, a, 0.3 + 3.0 * (1.0 - u) + x);
            fx.band(MID + 0.8, [(q(0.0), 0.03), (q(0.9), 0.1)], WHITE, 0.0, true, bump(u));
        }
    }
    // ...and there it is
    let note = s.since(4.0);
    if note >= 0.0 {
        fx.ripple(c, 16.0 * eo(seg(note, 0.0, 0.5)), 1.4, 3.0, 0.6);
    }
}

/// The horn's first note, `age` seconds after it reached the ball: nothing but dust, a cloud of it out of the bell at `from`
/// that strikes the ball's rim at `to`, and falls to pieces there.
fn pff_of(fx: &mut Fx, from: P, to: P, d: f64, age: f64, seed: u64) {
    const DUSTY: Col = hex(0xf0e6cf);
    let go = seg(age, -0.14, 0.0);
    if go <= 0.0 || age > 1.0 {
        return;
    }
    let whole = 1.0 - ei(seg(age, 0.1, 0.42));
    let grown = lerp(0.35, 1.0, eo(go)) * (1.0 + 0.12 * eo(seg(age, 0.0, 0.3)));
    let p = along(from, to, eio(go) - 0.12 * eo(seg(age, 0.0, 0.4)));
    if whole > 0.05 {
        let mut t = Tool::new(Place::facing(up(p, MID + 0.9), 0.0).scaled(d * grown * whole, grown * whole));
        for (i, (x, y, r)) in [
            (-1.55, 0.05, 0.36),
            (-0.95, -0.2, 0.55),
            (-0.35, 0.62, 0.62),
            (-0.1, -0.78, 0.74),
            (0.5, 1.02, 0.6),
            (0.62, -0.98, 0.42),
            (0.12, 0.12, 0.95),
        ]
        .into_iter()
        .enumerate()
        {
            let r = r * (1.0 + 0.06 * sin(23.0 * age + i as f64));
            t.oval((x, y), r, r, if i % 3 == 1 { mix(DUSTY, SMOKE, 0.3) } else { DUSTY });
        }
        fx.tool(t);
    }
    for i in 0..6u64 {
        let a = if d > 0.0 { 0.0 } else { PI } + 0.62 * (i as f64 - 2.5);
        let u = seg(age, 0.04, 0.9);
        fx.puff(
            up(polar(to, a, 0.7 + 1.9 * eo(u)), MID + 0.7),
            0.62,
            DUSTY,
            u,
            seed + 70 + i,
        );
    }
}

/// The spider that has lived there all the time: it lets itself down beside the ball to `at`, looks at the ball at `c`, and
/// is up again as soon as the horn draws breath.
fn spider(fx: &mut Fx, s: &Strike, at: P, c: P) {
    let down = eo(s.on(1.2, 1.9)) - 0.05 * ring(s.since(1.9), 2.5, 0.6);
    let flees = ei(s.on(BREATHES, 3.35));
    let y = at.1 - 9.0 * (1.0 - down + flees) - 0.35 * bump(s.on(BREATHES - 0.15, BREATHES + 0.05));
    if down <= 0.0 || flees >= 1.0 {
        return;
    }
    let p = (at.0 + 0.1 * sin(s.t * 3.0), y);
    fx.band(
        MID + 1.0,
        [((at.0, at.1 - 12.0), 0.035), (p, 0.035)],
        HAIR,
        0.0,
        false,
        0.9,
    );
    let mut t = Tool::new(Place::facing(up(p, MID + 1.1), 0.12 * sin(s.t * 3.0)));
    let runs = 0.12 * sin(s.t * 40.0) * (1.0 - s.on(1.75, 1.95) + s.on(BREATHES - 0.1, BREATHES));
    for x in [-1.0, 1.0] {
        for (i, (a, b)) in [(0.62, 0.75), (0.86, 0.3), (0.86, -0.2), (0.6, -0.72)]
            .into_iter()
            .enumerate()
        {
            let w = if i % 2 == 0 { runs } else { -runs };
            t.taper(
                &[
                    (0.2 * x, 0.25 * b),
                    (0.62 * a * x + 0.1 * x, 0.55 * b + 0.22),
                    (a * x, b - 0.15 + w),
                ],
                0.075,
                0.05,
                hex(0x3a2f44),
            );
        }
    }
    t.dot((0.0, 0.1), 0.46, hex(0x4a3b58));
    let to = angle(p, c);
    for x in [-0.2, 0.2] {
        t.dot((x, -0.12), 0.19, WHITE).flat();
        t.dot((x + 0.07 * cos(to), -0.12 - 0.07 * sin(to)), 0.1, INK).flat();
    }
    fx.tool(t);
}

/// What is left where the ball is gone, or a dome has taken the note: the beard, which hangs in the air a moment, and lies
/// down on the bare mat; and somebody who has been looking for a place like that.
fn left_behind(fx: &mut Fx, s: &Strike, c: P, d: f64) {
    let falls = ei(s.on(0.45, 0.8));
    let away = 1.0 - s.on(3.4, 3.9);
    let sway = d * blown(s.b.min(0.6), s.t) * (1.0 - falls);
    beard(
        fx,
        (c.0, c.1 + 0.25 * falls),
        lerp(MID + 1.2, LOW, falls),
        lerp(BEARD, 1.5, falls) * away,
        sway,
        s.t * (1.0 - falls),
        away,
    );
    fx.dust(c, 1.4, s.since(0.8) / 0.4, s.seed + 5);
    if s.b < 3.4 {
        spider(fx, s, (c.0, c.1 - 0.35), (c.0, c.1 + 2.0));
    }
}

/// The beard of who has waited 164 years, as long as the horn's second note is still to come; and that note, which takes it
/// off in one piece, and carries it over to a neighbour.
fn waits(fx: &mut Fx, w: &Worn) {
    let d = half(w.at, w.page);
    let Some(gone) = w.ended else {
        beard(fx, w.at, MID + 0.3, BEARD, d * blown(w.b.min(3.95), w.t), w.t, 1.0);
        fx.pose(
            w.ball,
            Pose {
                // it sighs; it is drawn to the bell
                squash: -0.07 - 0.06 * bump(seg(w.b, 1.9, 2.5)),
                way: PI / 2.0,
                off: (
                    -0.35 * d * ei(seg(w.b, BREATHES, 3.95)) + 0.05 * sin(w.t * 60.0) * seg(w.b, 3.2, 3.6),
                    0.05,
                ),
                ..Pose::REST
            },
        );
        return;
    };
    let from = (w.at.0 - d * 2.1, w.at.1);
    let way = angle(from, w.at);
    for i in 0..4 {
        let u = seg(gone, 0.05 * f64::from(i), 0.42 + 0.05 * f64::from(i));
        if u > 0.0 && u < 1.0 {
            let col = if i % 2 == 0 { hex(0xffe9b0) } else { GOLD };
            fx.arc3(
                up(from, MID + 1.0),
                1.0 + 6.5 * eo(u),
                way - 0.75,
                way + 0.75,
                0.6 * (1.0 - 0.6 * u),
                col,
                (2.0 * (1.0 - u)).min(1.0),
            );
        }
    }
    // the beard sails over to whoever stands next, and suits it
    let near = w.balls.iter().copied().filter(|&p| dist(p, w.at) > 0.5);
    let to = near.fold(None, |best: Option<P>, p| match best {
        Some(q) if dist(q, w.at) <= dist(p, w.at) => Some(q),
        _ => Some(p),
    });
    let to = to.unwrap_or((w.at.0 + 4.0 * d, w.at.1 - 1.5));
    let u = seg(gone, 0.0, 0.7);
    let p = along(w.at, to, eio(u));
    let k = 1.0 - seg(gone, 1.08, 1.2);
    beard(
        fx,
        (p.0, p.1 - 1.4 * bump(u)),
        MID + 0.3 + 3.0 * bump(u),
        lerp(BEARD, 2.2, u) * k,
        d * 1.3 * (1.0 - u) + 0.8 * d * ring(gone - 0.7, 2.0, 0.5),
        w.t,
        k,
    );
    let fly = seg(gone, 0.0, 0.75);
    fx.pose(
        w.ball,
        Pose {
            lift: 2.4 * bump(fly),
            roll: 360.0 * eio(fly) * d,
            squash: -0.3 * ring(gone - 0.75, 4.0, 0.4),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

/// What it leaves: the drawing, traced through onto the page in blue.
fn traced(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let c = (s.blows.first()).map_or(s.aim.unwrap_or(shot.at(1.0).0), |b| b.at);
    let k = s.on(4.0, 4.4);
    if k <= 0.0 {
        return;
    }
    let (d, at) = (half(c, s.page), site(s, c));
    let lip = (at.1 - c.1 + 0.3).clamp(-0.7, 1.7);
    let q = |(x, y): P| (at.0 + d * x, at.1 - y);
    let mut pen = fx.paper();
    for i in 0..4 {
        let round: Vec<P> = part(i, lip).into_iter().map(q).collect();
        for (p, q) in round.iter().zip(round.iter().cycle().skip(1)) {
            pen.line(*p, *q, 0.09, PLAN, 0.6 * k);
        }
    }
    for (x, y, r) in PADS {
        pen.ring(q((x, y)), 0.8 * r, 0.07, PLAN, 0.6 * k);
    }
}
