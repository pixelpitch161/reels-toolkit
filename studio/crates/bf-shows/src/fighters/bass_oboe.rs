//! BASS OBOE's show ([`Show`]): its four attacks as Bar Fight's page draws them. Its great hour is Saturn, the Bringer of
//! Old Age, and time is all it throws.
//!
//! - Ordinary, Time flies (curve, plain hit): a midnight-blue clock hand goes twice round the enemy, a quarter of night
//!   behind it. Years have passed; and then comes the bill. Three endings: grey and stooped, it bends down for a peanut,
//!   and its back goes; for one summer it is a daisy, and it is plucked; it is the balloon a week after the party.
//! - LV2, PARKING (many shots): an old ball in a headscarf on a red mobility scooter crawls up, indicator on, and parks:
//!   on you. Not straight: back. Forward. Back. The indicator is still on as it drives off.
//! - LV3, SATURN RETURNS (big ring): night opens round the enemy, a gold ring settles on it: it is the planet, and proud of
//!   it. The ring flies off, mows down all who admired it, comes home too wide, and slides down like a pair of trousers.
//! - LOW, THE LAST GRAIN (every ball): they all sit in the top of an hourglass as big as the picture, and plop through its
//!   neck one by one. They dig themselves out: alive! And the whole glass is turned over.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, smooth,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, Kept, LOW, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, blob, hex,
    jagged, land, mix, up,
};

use super::parts::{CREAM, Eyes, STEEL, STEEL_LO};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(time_flies).hit(Hit::NONE).cold(),
    lv2: Act::new(parking).hit(BUMPED).cold().marks(tracks).keeps(souvenirs),
    lv3: Act::new(saturn_returns)
        .hit(RINGED)
        .cold()
        .marks(star_chart)
        .keeps(souvenirs),
    low: Act::new(last_grain).hit(Hit::NONE).cold().marks(spilt).keeps(souvenirs),
    wears: None,
};

/// How its hits look: the show moves the balls itself.
const YEARS: Hit = Hit {
    jolt: 0.0,
    star: 0.7,
    ..Hit::FULL
};
const BUMPED: Hit = Hit {
    jolt: 0.0,
    star: 0.0,
    light: 0.6,
    ..Hit::FULL
};
const RINGED: Hit = Hit {
    star: 0.8,
    jolt: 0.0,
    ..Hit::FULL
};
/// The first plop has a star round it; the others are struck where nobody looks, at their empty mats.
const SANDED: Hit = Hit {
    jolt: 0.0,
    dust: 0.0,
    light: 0.6,
    ..Hit::FULL
}
.in_col(hex(0xffc84a));

/// Midnight, its pale rim, and the gold of hands, rings and moons: its light, itself and its shade.
const NIGHT: Col = hex(0x141a44);
const NIGHT_HI: Col = hex(0x8fa6e0);
const GOLD: Col = hex(0xf2c14e);
const GOLD_HI: Col = hex(0xffe8a8);
const GOLD_LO: Col = hex(0xc0862a);
/// Old age: the grey of it, and its wrinkles.
const GREY: Col = hex(0xc8c8d4);
const WRINKLE: Col = hex(0x4e4a60);
/// The bar's peanut.
const NUT: Col = hex(0xffe2a8);
const NUT_LO: Col = hex(0xb98a4c);

// ---- a ball that acts

/// How a posed ball lies on the page: where its middle is, and a page on its glass whose unit circle is its rim (squashed as
/// it is, its own up along the angle it is squashed along).
fn on_glass(home: P, p: &Pose) -> Place {
    let long = (1.0 + p.squash).clamp(0.5, 1.6) * p.size;
    let wide = (1.0 - 0.55 * p.squash).clamp(0.6, 1.4) * p.size;
    let at = up((home.0 + p.off.0, home.1 + p.off.1), MID + 0.3 + p.lift);
    Place::facing(at, p.way).scaled(long, wide)
}

/// A line of ink through `pts` of the page `place`, `r` thick at its start and thinner to its end: a wrinkle, a crease.
fn crease(fx: &mut Fx, place: &Place, pts: &[P], r: f64, col: Col) {
    let n = (pts.len() - 1).max(1) as f64;
    let line: Vec<(P, f64)> = (pts.iter().enumerate())
        .map(|(i, &p)| (place.point(p), r * (1.0 - 0.5 * i as f64 / n)))
        .collect();
    fx.band(place.at.2, line, col, 0.0, false, 1.0);
}

/// Dust that rolls out round `at` from the moment its `age` is 0.
fn dust(fx: &mut Fx, at: P, r: f64, age: f64, seed: u64) {
    if (0.001..0.5).contains(&age) {
        fx.dust(at, r, age / 0.5, seed);
    }
}

/// Between two poses.
fn between(a: &Pose, b: &Pose, u: f64) -> Pose {
    Pose {
        off: along(a.off, b.off, u),
        lift: lerp(a.lift, b.lift, u),
        size: lerp(a.size, b.size, u),
        squash: lerp(a.squash, b.squash, u),
        way: a.way,
        roll: lerp(a.roll, b.roll, u),
        ..Pose::REST
    }
}

/// How long before its beat a thing counts as done, beats: less than a frame.
const SOON: f64 = 0.01;

/// Whom an attack is done to: the middle of its ball and which that is (none where the shot met nobody), and the beat from
/// which it is gone, burst or knocked away.
#[derive(Clone, Copy)]
struct Struck {
    at: P,
    ball: Option<usize>,
    gone: Option<f64>,
    /// The ball's own colour.
    glass: Col,
}

impl Struck {
    fn by(s: &Strike) -> Struck {
        let own = (s.blows.iter()).find(|b| b.slot == 0 && b.kind == HitKind::Own);
        let Some(b) = own else {
            let at = (s.shots.first()).map_or(s.to, |shot| shot.at(1.0).0);
            return Struck {
                at,
                ball: None,
                gone: Some(0.0),
                glass: STEEL,
            };
        };
        let gone = (s.blows.iter()).find(|o| o.ball == b.ball && o.popped);
        Struck {
            at: b.at,
            ball: Some(b.ball),
            gone: gone.map(|o| 0.5 * o.slot as f64),
            glass: b.glass,
        }
    }

    /// The ball, while it is there at the beat `b`.
    fn there(&self, b: f64) -> Option<usize> {
        self.ball.filter(|_| self.gone.is_none_or(|g| b + SOON < g))
    }
}

/// A peanut in its shell, its middle at `at`, `k` big and turned by `roll`; `old` 1 is grey and shrivelled.
fn peanut(fx: &mut Fx, at: P3, k: f64, roll: f64, old: f64) {
    if k < 0.05 {
        return;
    }
    let col = mix(NUT, hex(0x9a98a6), old);
    let line = mix(NUT_LO, WRINKLE, old);
    let thin = 1.0 - 0.32 * old;
    let half = [
        (-0.98, 0.0),
        (-0.86, 0.3),
        (-0.52, 0.46),
        (-0.16, 0.34),
        (0.06, 0.25),
        (0.3, 0.33),
        (0.6, 0.42),
        (0.88, 0.27),
        (0.98, 0.0),
    ];
    let mut shell: Vec<P> = smooth(&half, 3).iter().map(|p| (p.0, p.1 * thin)).collect();
    let under: Vec<P> = shell.iter().rev().map(|p| (p.0, -p.1)).collect();
    shell.extend(under);
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.slab(&shell, col);
    // its dimples, in rows
    for (x, y) in [
        (-0.7, 0.02),
        (-0.44, 0.02),
        (0.38, 0.0),
        (0.66, 0.0),
        (-0.56, -0.24),
        (0.52, -0.22),
        (-0.3, -0.2),
    ] {
        t.oval((x, y * thin), 0.09, 0.07 * thin, line).flat();
    }
    t.oval((-0.56, 0.27 * thin), 0.2, 0.07, mix(WHITE, col, 0.6 * old))
        .flat();
    fx.tool(t);
}

/// What age does to a face.
#[derive(Clone, Copy)]
struct OldFace {
    look: P,
    open: f64,
    wide: f64,
    /// How far the brows are up in pain (1), or hang (0).
    pain: f64,
}

/// Old age over the ball that lies at `skin`: the grey, its wrinkles; and the face of it, `r` big, round `face`.
fn aged(fx: &mut Fx, skin: Place, face: P3, r: f64, roll: f64, old: f64, f: OldFace) {
    let mut t = Tool::new(skin);
    t.oval((0.0, 0.0), 1.0, 1.0, GREY).flat().glass(0.74 * old);
    fx.tool(t);
    let page = Place::facing(face, roll).scaled(r, r);
    let w = 0.05 * r;
    // the folds of its brow, the bags under its eyes, the crow's feet beside them
    for (x, y, l) in [(0.0, 0.84, 0.42), (0.04, 1.0, 0.3)] {
        crease(
            fx,
            &page,
            &[(x - l, y - 0.06), (x, y + 0.03), (x + l, y - 0.06)],
            w,
            WRINKLE,
        );
    }
    for side in [-1.0, 1.0] {
        for line in [
            [(0.12 * side, -0.3), (0.38 * side, -0.42), (0.64 * side, -0.26)],
            [(0.74 * side, 0.12), (0.85 * side, 0.18), (0.96 * side, 0.26)],
            [(0.74 * side, 0.0), (0.86 * side, -0.02), (0.98 * side, -0.02)],
        ] {
            crease(fx, &page, &line, w, WRINKLE);
        }
    }
    let eyes = Eyes {
        open: f.open,
        wide: f.wide,
        ..Eyes::to(f.look, mix(GREY, WRINKLE, 0.25))
    };
    eyes.draw(fx, face, r, roll);
    // two bushy white brows, a tuft each
    let mut t = Tool::new(page);
    for side in [-1.0, 1.0] {
        let y = 0.52 + 0.14 * f.pain;
        let tuft = [
            (0.12, -0.02 + 0.2 * f.pain),
            (0.3, 0.2 + 0.1 * f.pain),
            (0.52, 0.18),
            (0.74, 0.12 - 0.08 * f.pain),
            (0.92, -0.12 - 0.14 * f.pain),
            (0.66, -0.06 - 0.06 * f.pain),
            (0.36, -0.06 + 0.06 * f.pain),
        ];
        t.slab(&tuft.map(|p| (side * p.0, y + p.1)), WHITE);
    }
    fx.tool(t);
}

// ---- Time flies: the hand of a clock, and what it does to one

/// How long the hand is from its hub to its point, and how far out its hub's ring lies: round a ball.
const LONG: f64 = 4.5;
const HUB: (f64, f64) = (1.4, 1.12);

/// The outline of a clock hand from its hub on, `g` fatter all round: a slender shaft with a spade for a point.
fn hand_line(long: f64, g: f64) -> Vec<P> {
    let k = long / LONG;
    let half = [
        (1.2, 0.17),
        (2.3, 0.13),
        (3.0, 0.12),
        (3.12, 0.3),
        (3.3, 0.5),
        (3.52, 0.52),
        (3.75, 0.38),
        (4.0, 0.19),
        (4.5, 0.02),
    ];
    let side = |s: f64| move |&(x, y): &P| (x * k + if x > 4.4 { 1.8 * g } else { 0.0 }, s * (y + g));
    let mut out: Vec<P> = half.iter().map(side(1.0)).collect();
    out.extend(half.iter().rev().map(side(-1.0)));
    out
}

/// A flat ring round the middle of its page, from `r0` to `r1`.
fn hoop(r0: f64, r1: f64) -> Vec<P> {
    let on = |r: f64| (0..=28).map(move |i| polar((0.0, 0.0), TAU * f64::from(i) / 28.0, r));
    on(r1).chain(on(r0).collect::<Vec<_>>().into_iter().rev()).collect()
}

/// The hand, its hub round `at` and pointing at `way`, its shaft `long`; all of it `k` big.
fn hand(fx: &mut Fx, at: P3, way: f64, long: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    if long > 1.6 {
        t.slab(&hand_line(long, 0.12), GOLD);
    }
    t.slab(&hoop(HUB.1 - 0.06, HUB.0 + 0.1), GOLD);
    if long > 1.6 {
        t.slab(&hand_line(long, 0.0), NIGHT).flat();
        let eye = 2.62 * long / LONG;
        t.dot((eye, 0.0), 0.46 * k, GOLD)
            .dot((eye, 0.0), 0.34 * k, NIGHT)
            .flat()
            .dot((eye, 0.0), 0.15 * k, GOLD_HI)
            .flat();
    }
    t.slab(&hoop(HUB.1 + 0.04, HUB.0), NIGHT).flat();
    fx.tool(t);
}

/// A star with four points.
fn four_points(c: P, r: f64) -> Vec<P> {
    (0..8)
        .map(|i| {
            polar(
                c,
                f64::from(i) * PI / 4.0 - PI / 2.0,
                if i % 2 == 0 { r } else { 0.36 * r },
            )
        })
        .collect()
}

/// The quarter of night the hand draws after it, painted on the page round `c`: dark behind the hand at `way`, thinner
/// and thinner towards its tail, a moon and three stars in it. `turns` is the way it goes round, `a` how much of it there is.
fn quarter(fx: &mut Fx, c: P, way: f64, turns: f64, a: f64) {
    if a <= 0.02 {
        return;
    }
    const PARTS: i32 = 7;
    let wide = 0.6 * PI;
    let r = 4.55;
    let mut pen = fx.light();
    for i in 0..PARTS {
        let (u0, u1) = (f64::from(i) / f64::from(PARTS), f64::from(i + 1) / f64::from(PARTS));
        let on = |u: f64| way - turns * wide * u;
        let mut pts: Vec<P> = vec![c];
        pts.extend((0..=4).map(|j| polar(c, on(lerp(u0, u1, f64::from(j) / 4.0)), r)));
        pen.poly(&pts, NIGHT, a * (0.95 - 0.8 * u0 * u0));
    }
    // the moon, a sickle; and three stars
    let m = polar(c, way - turns * 0.26 * PI, 3.3);
    let sickle: Vec<P> = (0..=12)
        .map(|i| polar(m, -PI / 2.0 + PI * f64::from(i) / 12.0, 0.66))
        .chain((0..=12).map(|i| {
            let p = polar((0.0, 0.0), PI / 2.0 - PI * f64::from(i) / 12.0, 0.66);
            (m.0 + 0.42 * p.0, m.1 + p.1)
        }))
        .collect();
    pen.poly(&sickle, GOLD_HI, a);
    for (u, d, k) in [(0.13, 2.2, 0.3), (0.4, 3.9, 0.34), (0.46, 2.3, 0.26)] {
        pen.poly(&four_points(polar(c, way - turns * u * PI, d), k), CREAM, a);
    }
}

/// When the hand is round the enemy, and where it points there: up, as it does at the end of every round.
const ROUND: f64 = -2.0;
const NOON: f64 = -PI / 2.0;

/// How far the hand has gone round the enemy at the beat `b`: a round a beat, each off with a jerk and home on the beat.
fn rounds(b: f64) -> f64 {
    let v = seg(b, ROUND, 0.0) * 2.0;
    let n = v.floor().min(1.0);
    n + eio(seg(v - n, 0.04, 0.98))
}

/// The way of the hand, the same for all three: out of its shooter, two ticks; end over end to the enemy; twice round it;
/// and off with it as soon as the years have passed.
fn the_hand(fx: &mut Fx, s: &Strike, v: &Struck) {
    let turns = s.dir();
    let left = s.shots.first().map_or(-2.5, |shot| s.b - shot.gone / s.beat);
    // tick, tock: the shooter swings like a pendulum, and stops at each end
    let side = |b: f64| {
        if (b.floor() as i64).rem_euclid(2) == 0 {
            1.0
        } else {
            -1.0
        }
    };
    let swing = lerp(-side(s.b), side(s.b), pop(seg(s.b - s.b.floor(), 0.0, 0.3)));
    let calm = 1.0 - eio(s.on(-0.4, 0.4));
    let throws = fade(s.since(left), 0.3);
    fx.pose(
        s.who,
        Pose {
            roll: 13.0 * swing * calm,
            off: (0.12 * swing * calm, 0.0),
            size: 1.0 + 0.1 * throws,
            ..Pose::REST
        },
    );
    if s.b < left {
        let step = |n: f64, b: f64| n * pop(s.on(b, b + 0.22));
        let way = NOON + turns * (step(0.5, -3.5) + step(0.5, -3.0) - 1.4 * ei(s.on(left - 0.25, left)));
        let out = pop(s.on(-4.0, -3.7));
        hand(fx, up(s.me, MID + 0.6), way, LONG * 0.86 * out, 0.9 + 0.1 * out);
    } else if s.b < ROUND {
        let u = s.on(left, ROUND);
        let at = along(s.me, v.at, eio(u));
        let way = NOON - turns * TAU * 1.0 * (1.0 - u);
        hand(fx, up(at, MID + 0.8 + 2.4 * bump(u)), way, LONG, 1.0);
    } else {
        let way = NOON + turns * TAU * rounds(s.b);
        let goes = s.on(0.05, 0.7);
        // the night goes with the years: it runs out behind the hand
        let a = eo(s.on(ROUND, ROUND + 0.3)) * (1.0 - s.on(0.0, 0.5));
        quarter(fx, v.at, way, turns, a);
        if goes < 1.0 {
            // tock; and it is off, under whatever the years have made of the enemy
            let tock = 0.07 * ring(s.now, 7.0, 0.3);
            let at = (
                v.at.0 - turns * 9.0 * ei(goes) - turns * 1.5 * goes,
                v.at.1 + 1.6 * goes,
            );
            let h = if s.b > 0.0 { LOW + 0.4 } else { MID + 0.6 };
            hand(fx, up(at, h), way + tock - turns * 7.0 * goes * goes, LONG, 1.0);
        }
    }
}

fn time_flies(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    let v = Struck::by(s);
    match s.nth % 3 {
        0 => the_peanut(fx, s, &v),
        1 => one_summer(fx, s, &v),
        _ => after_the_party(fx, s, &v),
    }
    the_hand(fx, s, &v);
    // (the bill comes from inside: no star beside the ball it strikes)
    for b in &s.blows {
        let hit = if b.slot == 0 { YEARS } else { Hit { star: 0.0, ..YEARS } };
        land(fx, s, b, &hit);
    }
}

/// The blow of the bill: on two and a half.
const BILL: f64 = 2.5;

/// The first time: grey, wrinkled, stooped. A peanut lies there. It bends down for it; and there goes its back.
fn the_peanut(fx: &mut Fx, s: &Strike, v: &Struck) {
    let dir = s.dir();
    let c = v.at;
    let nut = (c.0 - 2.75 * dir, c.1 + 1.5);
    let young = eio(s.on(3.95, 4.4));
    if let Some(ball) = v.there(s.b).filter(|_| s.b > -0.02) {
        let bends = eio(s.on(1.4, 2.15));
        let crack = s.on(BILL - 0.02, BILL + 0.02);
        let since = s.since(BILL);
        // home again, three little steps of it
        let walk = s.on(3.25, 3.95);
        let steps = (walk * 3.0).min(2.999);
        let home = (steps.floor() + eo(seg(steps.fract(), 0.0, 0.6))) / 3.0;
        let stoop = lerp(0.22, 0.62, bends) + 0.16 * crack - 0.05 * fade(since, 0.3);
        // its long side runs from its hump down to its nose
        let long = if dir > 0.0 { PI - stoop } else { stoop };
        let reach = bends * (1.0 - home);
        let totter = 0.04 * sin(9.0 * s.t) * (1.0 - bends);
        let shock = 0.16 * fade(since, 0.5) * cos(60.0 * s.t);
        let mut p = Pose {
            off: (
                -dir * (0.12 + 0.5 * reach) + totter + shock,
                0.18 + 0.4 * reach - 0.12 * bump(seg(steps.fract(), 0.0, 0.6)) * f64::from(walk > 0.0 && walk < 1.0),
            ),
            squash: -0.17 - 0.13 * bends,
            size: 0.97,
            way: long + PI / 2.0,
            roll: -dir * (16.0 + 30.0 * bends),
            ..Pose::REST
        };
        p = between(&p, &Pose::REST, young);
        fx.pose(ball, p);
        if young < 0.6 {
            let skin = on_glass(c, &p);
            let head = polar((c.0 + p.off.0, c.1 + p.off.1), long, 0.34);
            let sees = angle(head, nut);
            let hurts = crack * (1.0 - s.on(3.0, 3.3));
            let f = OldFace {
                look: if s.b < 0.8 {
                    (0.0, 0.0)
                } else if crack > 0.5 && s.b < 3.2 {
                    (-0.2 * dir, 0.9)
                } else {
                    (cos(sees), -sin(sees))
                },
                open: if s.b < 0.8 { 0.5 } else { 0.6 + 0.4 * crack } * (1.0 - 0.45 * s.on(3.1, 3.3)),
                wide: 1.0 + 0.25 * hurts,
                pain: (0.3 + 0.7 * crack).max(0.25 * bends),
            };
            aged(
                fx,
                skin,
                up(head, MID + 0.4),
                0.8,
                -dir * (0.12 + 0.3 * bends),
                1.0 - young,
                f,
            );
            if crack > 0.0 && s.b < 3.3 {
                cracks_its_back(
                    fx,
                    polar((c.0 + p.off.0, c.1 + p.off.1), long + PI * (1.0 + 0.3 * dir), 0.95),
                    long,
                    since,
                );
            }
        }
        // the years come off it as dust
        for i in 0..6u64 {
            let a = TAU * (i as f64 + 0.4 * rnd(s.seed, i)) / 6.0;
            let u = seg(s.now, 0.0, 0.75);
            fx.puff(
                up(polar(c, a, 1.2 + 0.9 * eo(u)), MID + 0.2),
                0.62,
                hex(0xbdb8c6),
                u,
                s.seed + i,
            );
        }
    } else if s.b >= 0.0 && v.gone.is_some_and(|g| g < 0.2) {
        // all that is left of it is dust
        heap_of_dust(fx, (c.0, c.1 + 0.35), pop(s.on(0.35, 0.8)));
        for i in 0..5u64 {
            let u = s.on(0.3, 1.3);
            let a = -PI * (0.1 + 0.2 * i as f64);
            fx.puff(
                up(polar(c, a, 0.8 + 1.0 * eo(u)), MID),
                0.6,
                hex(0xbdb8c6),
                u,
                s.seed + i,
            );
        }
    }
    // the peanut comes rolling, and lies there; nobody gets it. (Where nobody is left it is its turn to get old.)
    let comes = eo(s.on(0.5, 1.0));
    if s.b > 0.5 {
        let old = v.gone.map_or(0.0, |g| eio(s.on(g + 1.4, g + 1.7)));
        let at = (nut.0 - dir * 3.2 * (1.0 - comes), nut.1 + 0.3 * (1.0 - comes));
        let shrinks = 1.0 - 0.18 * old + 0.12 * bump(old);
        let settles = 0.2 * ring(s.since(1.0), 3.0, 0.4);
        peanut(
            fx,
            up(at, LOW),
            0.95 * shrinks,
            -0.35 * dir - dir * 7.0 * (1.0 - comes) + settles,
            old,
        );
        if old > 0.0 && old < 1.0 {
            fx.puff(up(nut, MID), 0.8, hex(0xbdb8c6), old, s.seed + 9);
        }
    }
}

/// Where a back goes: a crack from the hump at `at` down into the glass (its long side runs at `long`), and a star of pain
/// over it, `age` seconds old.
fn cracks_its_back(fx: &mut Fx, at: P, long: f64, age: f64) {
    let runs = eo(seg(age, 0.0, 0.06));
    let page = Place::along(up(at, MID + 0.5), angle((0.0, 0.0), (-cos(long), sin(long).abs())));
    let line = [(0.0, 0.1), (0.1, -0.28), (-0.16, -0.42), (0.08, -0.78), (-0.12, -0.95)];
    for (g, col) in [(0.1, WHITE), (0.05, INK)] {
        let to: Vec<P> = line.iter().map(|p| (p.0, p.1 * runs)).collect();
        crease(fx, &page, &to, g, col);
    }
    let k = pop(seg(age, 0.0, 0.1)) * (1.0 - seg(age, 0.32, 0.45));
    if k <= 0.02 {
        return;
    }
    let up_ = polar(at, NOON, 0.75);
    let mut t = Tool::new(Place::page(MID + 1.2));
    t.slab(&jagged(up_, 0.85 * k, 7, 0.45, 0.16, 0.3, 5), hex(0xffe14a))
        .flat();
    t.slab(&jagged(up_, 0.5 * k, 7, 0.45, 0.16, 0.3, 5), WHITE).flat();
    fx.tool(t);
}

/// A little heap of dust, its foot at `at`.
fn heap_of_dust(fx: &mut Fx, at: P, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, LOW + 0.3), 0.0).scaled(k, k));
    let line = [
        (-1.15, 0.0),
        (-0.8, 0.22),
        (-0.42, 0.62),
        (-0.05, 0.86),
        (0.36, 0.58),
        (0.78, 0.2),
        (1.15, 0.0),
    ];
    t.slab(&smooth(&line, 3), hex(0xb4b0c0));
    t.oval((-0.2, 0.42), 0.26, 0.12, hex(0xdedbe6)).flat();
    for (x, y) in [(-1.5, 0.05), (1.45, 0.1), (0.5, 0.2)] {
        t.dot((x, y), 0.1 * k, hex(0x8c889c));
    }
    fx.tool(t);
}

/// The daisy: its petals and their shade, its stalk and leaves.
const PETAL: Col = hex(0xffffff);
const PETAL_LO: Col = hex(0xc8d4f0);
const LEAF: Col = hex(0x2f9a4a);
const LEAF_LO: Col = hex(0x1c7a4a);
/// How many petals it has, how high its head stands over the mat, and the beat each petal goes on: the first two are
/// looked after; the last but one goes on two; and the last one with the bill.
const PETALS: usize = 8;
const STANDS: f64 = 1.25;
const PLUCKED: [f64; PETALS] = [BILL, 1.5, 1.0, 1.75, 1.5, 1.25, 1.75, 1.25];

/// A petal, its inner end at `root`, pointing at `way`, `k` big.
fn petal(fx: &mut Fx, root: P3, way: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let line = [
        (0.0, 0.0),
        (0.3, 0.26),
        (0.95, 0.45),
        (1.5, 0.42),
        (1.78, 0.2),
        (1.7, 0.0),
        (1.78, -0.2),
        (1.5, -0.42),
        (0.95, -0.45),
        (0.3, -0.26),
        (0.0, 0.0),
    ];
    let mut t = Tool::new(Place::along(root, way).scaled(k, k));
    t.slab(&smooth(&line, 3), PETAL).flat();
    t.taper(&[(0.55, 0.0), (1.4, 0.0)], 0.07 * k, 0.03 * k, PETAL_LO).flat();
    fx.tool(t);
}

/// A leaf that grows from `root` towards `way`.
fn leaf(fx: &mut Fx, root: P3, way: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let line = [
        (0.0, 0.0),
        (0.5, 0.42),
        (1.0, 0.36),
        (1.5, 0.0),
        (1.0, -0.3),
        (0.5, -0.3),
        (0.0, 0.0),
    ];
    let mut t = Tool::new(Place::along(root, way).scaled(k, k));
    t.slab(&smooth(&line, 3), LEAF)
        .taper(&[(0.15, 0.0), (1.2, 0.02)], 0.05 * k, 0.03 * k, LEAF_LO)
        .flat();
    fx.tool(t);
}

/// The second time: one summer. It is a daisy; and somebody plucks it.
fn one_summer(fx: &mut Fx, s: &Strike, v: &Struck) {
    let dir = s.dir();
    let c = v.at;
    if s.b < -0.02 {
        return;
    }
    let foot = (c.0, c.1 + 0.95);
    // up it shoots; at the end its bald stalk bows, further and further
    let grows = 0.3 + 0.7 * pop(s.on(0.02, 0.45));
    let bows = eio(s.on(2.85, 3.35));
    let ends = eio(s.on(3.9, 4.35));
    let sways = 0.07 * sin(PI * s.b) * (1.0 - bows);
    let high = STANDS * grows * (1.0 - ends);
    let tall = (c.0 + sways, c.1 - high);
    let low = (c.0 - 1.75 * dir, c.1 - 0.15);
    let bent = along(tall, low, bows);
    // (over the top, not through the stalk)
    let head = (bent.0, bent.1 - 0.7 * bump(bows));
    let knee = (
        c.0 + 0.25 * dir * bows,
        c.1 - lerp(0.6 * high, 3.3, bows) * (1.0 - ends),
    );
    let stalk = curve(foot, knee, (head.0, head.1 + 0.2), 14);
    let w = 0.2 * (1.0 - ends);
    let line: Vec<(P, f64)> = stalk.iter().map(|&p| (p, w)).collect();
    fx.pipe(LOW, &line, LEAF_LO, 0.0);
    let (at, _) = along_path(&stalk, 0.3);
    let leaves = pop(s.on(0.15, 0.6)) * (1.0 - ends);
    let droop = 0.75 * bows;
    leaf(fx, up(at, LOW + 0.1), -0.5 + droop, 0.95 * leaves);
    leaf(fx, up(at, LOW + 0.1), PI + 0.5 - droop, 0.95 * leaves);
    // the petals: open with a plop, and off, one after the other
    let opens = pop(s.on(0.5, 0.72));
    for (i, &off_) in PLUCKED.iter().enumerate() {
        let way = NOON + TAU * i as f64 / PETALS as f64;
        // (all but the last one are drawn as fallen things from then on)
        let u = s.on(off_, off_ + 0.62 + 0.1 * rnd(s.seed, i as u64));
        if opens <= 0.0 {
            continue;
        }
        let root = polar(head, way, 0.72);
        if u <= 0.0 {
            // the last one trembles as it is held
            let holds = if i == 0 {
                s.on(1.95, 2.2) * (1.0 - s.on(BILL - 0.1, BILL))
            } else {
                0.0
            };
            petal(fx, up(root, 1.2), way + 0.06 * holds * sin(40.0 * s.t), opens);
            continue;
        }
        // down it sways, and lies there till the end
        let gone = ei(s.on(3.85, 4.2));
        let lies = (
            c.0 + 3.1 * cos(way) + 0.5 * rnd2(s.seed, 20 + i as u64),
            c.1 + 1.5 + 0.75 * sin(way) + 0.25 * rnd2(s.seed, 30 + i as u64),
        );
        let g = u * (0.35 + 0.65 * u);
        let p = along(polar(root, way, 0.5), lies, g);
        let rocks = (1.0 - u) * 0.7 * sin(2.0 * TAU * u);
        let turn_ = way + 1.6 * rnd2(s.seed, 40 + i as u64) * u;
        petal(
            fx,
            up((p.0 + rocks, p.1), lerp(MID + 2.0, 0.2, u)),
            turn_ + 0.6 * rocks,
            (1.0 - gone) * 0.95,
        );
    }
    if let Some(ball) = v.there(s.b) {
        let sat = Pose {
            off: (head.0 - c.0, head.1 - c.1),
            lift: 0.0,
            roll: -dir * 125.0 * bows + 6.0 * sin(PI * s.b) * (1.0 - bows),
            size: 0.97 + 0.12 * bump(s.on(0.45, 0.8)),
            squash: 0.16 * bump(s.on(0.0, 0.3)),
            way: PI / 2.0,
            ..Pose::REST
        };
        fx.pose(ball, between(&sat, &Pose::REST, ends));
        if ends < 0.3 {
            // proud; it looks after the first ones; it squints up at the last one; it looks at us
            let look = if s.b < 0.95 {
                (0.0, 0.1)
            } else if s.b < 1.45 {
                (0.8, 0.4 - 1.2 * s.on(1.0, 1.4))
            } else if s.b < 1.95 {
                (-0.8, 0.2 - 1.0 * s.on(1.5, 1.9))
            } else if s.b < BILL + 0.2 {
                (0.0, 1.0)
            } else {
                (0.0, -0.1)
            };
            let eyes = Eyes {
                open: if s.b < 0.95 { 0.55 } else { 1.0 },
                wide: 1.0 + 0.25 * s.on(1.0, 1.1) * (1.0 - bows),
                ..Eyes::to(look, mix(v.glass, INK, 0.35))
            };
            let tilt = -dir * 0.9 * bows;
            eyes.draw(fx, up(head, MID + 0.4), 1.0, tilt);
        }
    }
    let age = s.since(0.0);
    fx.chips(up(foot, 1.0), Some(NOON), age, 0.6, 9, 5.0, LEAF, s.seed + 50);
    dust(fx, foot, 1.4, age, s.seed + 51);
}

/// The balloon's ribbon, its light and the party's colours.
const RIBBON: Col = hex(0xff5aa8);
const PARTY: [Col; 4] = [hex(0xff4fa3), hex(0x38c6ff), hex(0xffe14a), hex(0x4fd68a)];

/// The third time: it is a balloon, the shiniest there ever was; and then it is the week after the party.
fn after_the_party(fx: &mut Fx, s: &Strike, v: &Struck) {
    let dir = s.dir();
    let c = v.at;
    if s.b < -0.02 {
        return;
    }
    let ends = eio(s.on(3.9, 4.35));
    // how full it is, and where it floats: it sinks with each sigh
    let sigh = |b: f64| eio(s.on(b, b + 0.3));
    let blown = pop(s.on(0.0, 0.35));
    let (w1, w2, w3) = (sigh(1.0), sigh(1.5), sigh(2.0));
    let flat = eo(s.on(BILL, BILL + 0.35));
    let bob = 0.1 * sin(PI * s.b) * (1.0 - w3);
    let high = 0.5 + 1.9 * blown - 0.8 * w1 - 0.8 * w2 - 1.2 * w3 + bob;
    let drag = -dir * (0.35 * w1 + 0.4 * w2 + 1.1 * eio(s.on(2.0, 2.4)));
    let at = (c.0 + drag, c.1 - high + 0.55 * flat);
    let size = (0.95 + 0.42 * blown - 0.14 * w1 - 0.14 * w2 - 0.12 * w3) * (1.0 - 0.42 * flat);
    let gone = v.there(s.b).is_none();
    let tilt = -dir * (0.25 * w1 + 0.35 * w2 + 0.5 * w3);
    if let Some(ball) = v.there(s.b) {
        let p = Pose {
            off: (at.0 - c.0, at.1 - c.1),
            size,
            squash: 0.16 * blown * (1.0 - w1) - 0.1 * w2 - 0.2 * w3 - 0.12 * flat,
            way: PI / 2.0 + tilt,
            roll: tilt.to_degrees() + 5.0 * sin(PI * s.b) * (1.0 - w3),
            ..Pose::REST
        };
        let p = between(&p, &Pose::REST, ends);
        // its knot, under the glass
        let knot = polar(at, PI / 2.0 + tilt, 1.02 * size * (1.0 + 0.7 * p.squash));
        if ends < 0.2 {
            let mut t = Tool::new(Place::facing(up(knot, LOW + 0.5), tilt));
            t.slab(&[(0.0, 0.25), (0.34, -0.3), (-0.34, -0.3)], v.glass);
            fx.tool(t);
        }
        fx.pose(ball, p);
        let skin = on_glass(c, &p);
        let mut t = Tool::new(Place {
            at: skin.at,
            ..Place::facing(skin.at, tilt).scaled(size, size * (1.0 + p.squash))
        });
        // its shine goes; its wrinkles come
        let shine = 1.0 - w1;
        if shine > 0.05 {
            t.oval((-0.42, 0.45), 0.3 * shine, 0.2 * shine, WHITE)
                .flat()
                .dot((-0.62, 0.08), 0.11 * shine * size, WHITE)
                .flat();
        }
        let page = t.place();
        fx.tool(t);
        for (k, line) in [
            (w1, [(-0.1, -0.95), (-0.26, -0.6), (-0.3, -0.3)]),
            (w1, [(0.1, -0.95), (0.3, -0.62), (0.36, -0.34)]),
            (w2, [(-0.95, 0.05), (-0.68, 0.16), (-0.5, 0.4)]),
            (w2, [(0.95, 0.12), (0.7, 0.2), (0.52, 0.46)]),
            (w2, [(0.0, -0.95), (0.04, -0.7), (0.0, -0.5)]),
            (w3, [(-0.42, 0.9), (-0.2, 0.62), (0.02, 0.72)]),
            (w3, [(0.4, 0.92), (0.3, 0.7), (0.12, 0.5)]),
            (w3, [(-0.92, -0.3), (-0.7, -0.25), (-0.5, -0.08)]),
        ] {
            if k > 0.1 && ends < 0.2 {
                let line = line.map(|p| (p.0, p.1 * lerp(0.6, 1.0, k)));
                crease(fx, &page, &line, 0.07 * k, mix(v.glass, INK, 0.6));
            }
        }
    }
    // its ribbon: up from the mat to the knot, in curls; then along the page; then it looks for whoever it was tied to
    let k = 1.0 - ends;
    let knot = if gone { None } else { Some((at.0, at.1 + 0.95 * size)) };
    let early = v.gone.is_some_and(|g| g < 1.0);
    let looks = if early {
        // (nobody here, nobody there, nobody here)
        eio(s.on(1.35, 1.6)) - eio(s.on(2.35, 2.6))
    } else {
        eio(s.on(3.35, 3.6))
    };
    let rises = if early {
        eio(s.on(0.6, 1.0))
    } else {
        eio(s.on(2.85, 3.1))
    };
    let root = (c.0 + 0.2 * dir, c.1 + 0.8);
    let lying = |u: f64| -> P {
        let to = knot.unwrap_or((c.0 - 1.4 * dir, c.1 + 1.0));
        let p = along(root, to, u);
        let curl = 0.3 * bump(u) * sin(2.2 * TAU * u + 0.6 * sin(PI * s.b));
        (p.0 + curl, p.1 + 0.5 * w3 * bump(u))
    };
    let standing = |u: f64| -> P {
        // like a snake that is charmed: its head bends to one side, then to the other
        let side = lerp(1.0, -1.0, looks) * -dir;
        let y = 2.7 * sin(PI * 0.62 * u) / sin(PI * 0.5);
        let x = side * 1.0 * u * u * u + 0.34 * sin(2.0 * TAU * u + 0.5 * sin(PI * s.b)) * (1.0 - u);
        (root.0 + x, root.1 - y)
    };
    let pts: Vec<(P, f64)> = (0..=30)
        .map(|i| f64::from(i) / 30.0)
        .map(|u| (along(lying(u), standing(u), rises), 0.115 * k))
        .collect();
    fx.pipe(lerp(LOW, MID + 0.8, rises), &pts, RIBBON, 0.0);
    // the party: as long as it lasts
    let age = s.since(0.0);
    for (i, col) in PARTY.iter().enumerate() {
        fx.scraps(
            up((c.0, c.1 - 2.0), MID + 1.5),
            age,
            1.1,
            6,
            7.5,
            *col,
            s.seed + 60 + i as u64,
        );
    }
    let pfff = s.since(BILL);
    if !gone {
        for i in 0..4u64 {
            let u = seg(pfff, 0.05 * i as f64, 0.35 + 0.05 * i as f64);
            if u <= 0.0 {
                continue;
            }
            let p = (at.0 + dir * (0.8 + 1.4 * eo(u)), at.1 - 0.2 * i as f64);
            fx.puff(up(p, MID), 0.4, hex(0xf4ecf6), u, s.seed + 70 + i);
        }
    }
}

// ---- PARKING: an old ball in a headscarf, a red mobility scooter, and a place that is just big enough

/// The scooter's paint and its shade, its black, its lamp; the headscarf and its dots; and what is for dinner.
const RED: Col = hex(0xe03040);
const RED_LO: Col = hex(0x9c1c34);
const BLACK: Col = hex(0x2a2634);
const AMBER: Col = hex(0xffb01e);
const SCARF_DOT: Col = hex(0x1f4fd8);
const LEEK: Col = hex(0x3fa84e);
/// How far its wheels stand from its middle, and how big they are.
const WHEELS: f64 = 1.5;
const WHEEL: f64 = 0.78;

/// How far the scooter's middle is past the middle of whom it parks on, in balls ahead: it crawls up; its front wheel is on
/// you on the one, and it stands with its back wheel on you; and so on: back, forward, back. Each wheel is there on the beat.
fn parked(b: f64, far: f64) -> f64 {
    let keys = [
        (-4.0, -far),
        (-0.55, -WHEELS - 1.25),
        (0.0, -WHEELS),
        (0.5, WHEELS),
        (0.72, WHEELS),
        (1.0, -WHEELS),
        (1.6, -WHEELS),
        (2.0, WHEELS),
        (2.6, WHEELS),
        (3.0, -WHEELS),
    ];
    let mut at = keys[keys.len() - 1].1;
    for (i, w) in keys.windows(2).enumerate() {
        if b < w[1].0 {
            let u = seg(b, w[0].0, w[1].0);
            // (it crawls, at its one speed; and it runs on to the blow)
            let g = match i {
                0 => u,
                1 | 4 | 6 | 8 => u * (0.4 + 0.6 * u),
                _ => eio(u),
            };
            at = lerp(w[0].1, w[1].1, g);
            break;
        }
    }
    at
}

/// Whether the indicator is lit at the beat `b`: tick on the beat, tock an eighth later.
fn ticks(b: f64) -> bool {
    // (a hair early, so that it is lit on the beat itself)
    let b = b + SOON;
    b - b.floor() < 0.5
}

/// The scooter from its side, standing on the point `at` of the page (the ground between its wheels), driving to the right
/// or, with `dir` -1, to the left (between them it turns); `roll` is how it tilts, `lit` its indicator.
struct Scooter {
    at: P3,
    dir: f64,
    roll: f64,
    k: f64,
    /// How far its wheels have turned.
    rolls: f64,
    lit: bool,
    /// Where its driver looks, how far its eyes are open, and which side that is.
    look: P,
    open: f64,
    side: usize,
    /// How far the ends of the scarf blow.
    blows: f64,
}

impl Scooter {
    fn draw(&self, fx: &mut Fx) {
        if self.k < 0.05 {
            return;
        }
        let k = self.k;
        let page = Place::facing(self.at, self.roll).scaled(self.dir * k, k);
        // the back rest, the seat on its post and the round tail behind it
        let mut t = Tool::new(page);
        t.slab(
            &[(-2.25, 2.35), (-1.8, 2.3), (-1.72, 3.7), (-1.95, 3.9), (-2.25, 3.75)],
            CREAM,
        )
        .slab(
            &smooth(
                &[
                    (-2.45, 0.95),
                    (-2.5, 1.5),
                    (-2.1, 2.02),
                    (-1.2, 2.1),
                    (-0.62, 1.7),
                    (-0.45, 0.95),
                ],
                4,
            ),
            RED,
        )
        .slab(&[(-2.5, 0.7), (1.0, 0.7), (1.3, 1.02), (-2.5, 1.05)], RED_LO)
        .slab(
            &[(-2.2, 2.1), (-0.45, 2.1), (-0.3, 2.3), (-0.45, 2.52), (-2.2, 2.5)],
            CREAM,
        );
        fx.tool(t);
        // the driver: a ball of its own side, a little grey, in a headscarf
        let head = page.point((-1.2, 3.35));
        let r = 0.98 * k;
        let h = self.at.2;
        fx.ghost(self.side, up(head, h), r, 1.0);
        let mut t = Tool::new(Place::facing(up(head, h), self.roll).scaled(self.dir * k, k));
        t.oval((0.0, 0.0), 0.98, 0.98, hex(0xb9bfe0)).flat().glass(0.88);
        fx.tool(t);
        self.scarf(fx, head, h);
        let eyes = Eyes {
            open: self.open,
            ..Eyes::to(self.look, hex(0x6a78c8))
        };
        let face = up(off(head, self.roll, 0.2 * self.dir * k, 0.0), h);
        eyes.draw(fx, face, 0.84 * k, self.roll);
        // bags under her eyes, and a mouth that has seen a lot of parking places
        let page_ = Place::facing(face, self.roll).scaled(k, k);
        for x in [-1.0, 1.0] {
            let bag = [(0.12 * x, -0.27), (0.32 * x, -0.36), (0.54 * x, -0.24)];
            crease(fx, &page_, &bag, 0.05 * k, WRINKLE);
        }
        crease(
            fx,
            &page_,
            &[(-0.2, -0.58), (0.0, -0.53), (0.22, -0.6)],
            0.06 * k,
            WRINKLE,
        );
        // the wheels, the front end with its handle bar, and the basket with the leek
        let mut t = Tool::new(page);
        t.taper(&[(2.05, 2.5), (2.5, 3.6)], 0.17 * k, 0.12 * k, CREAM)
            .slab(
                &[
                    (2.35, 3.3),
                    (2.2, 4.3),
                    (2.5, 4.1),
                    (2.72, 4.45),
                    (2.72, 3.95),
                    (3.05, 3.95),
                    (2.6, 3.3),
                ],
                LEEK,
            )
            .taper(&[(1.55, 1.0), (1.12, 2.9)], 0.24 * k, 0.17 * k, RED)
            .taper(&[(1.2, 2.86), (0.42, 3.02)], 0.13 * k, 0.17 * k, BLACK)
            .slab(
                &smooth(
                    &[
                        (0.72, 1.0),
                        (0.85, 1.55),
                        (1.5, 1.82),
                        (2.2, 1.5),
                        (2.4, 0.9),
                        (2.1, 0.8),
                    ],
                    4,
                ),
                RED,
            )
            .slab(&[(1.5, 2.95), (2.95, 2.95), (2.7, 1.85), (1.68, 1.85)], WHITE);
        fx.tool(t);
        for (p, q) in [
            ((1.9, 2.9), (1.98, 1.9)),
            ((2.3, 2.9), (2.26, 1.9)),
            ((1.6, 2.42), (2.8, 2.42)),
        ] {
            crease(fx, &page, &[p, along(p, q, 0.5), q], 0.05 * k, STEEL_LO);
        }
        for x in [-WHEELS, WHEELS] {
            let c = page.point((x, WHEEL));
            let mut t = Tool::new(Place::facing(up(c, h), self.roll + self.rolls));
            t.dot((0.0, 0.0), WHEEL * k, BLACK).dot((0.0, 0.0), 0.44 * k, STEEL);
            for i in 0..3 {
                let a = PI * f64::from(i) / 3.0;
                t.taper(
                    &[polar((0.0, 0.0), a, 0.36 * k), polar((0.0, 0.0), a + PI, 0.36 * k)],
                    0.05 * k,
                    0.05 * k,
                    STEEL_LO,
                )
                .flat();
            }
            t.dot((0.0, 0.0), 0.12 * k, BLACK).flat();
            fx.tool(t);
        }
        // the indicator: as big as her patience
        let lamp = page.point((-1.72, 1.55));
        let mut t = Tool::new(Place::facing(up(lamp, h), 0.0));
        t.dot((0.0, 0.0), 0.4 * k, if self.lit { AMBER } else { hex(0x8a5418) });
        if self.lit {
            t.flat().dot((0.0, 0.0), 0.22 * k, hex(0xfff3b0)).flat();
        }
        fx.tool(t);
        if self.lit {
            for i in 0..5 {
                let a = PI + (f64::from(i) - 2.0) * 0.55;
                let a = if self.dir < 0.0 { PI - a } else { a };
                fx.pipe(
                    h,
                    &[
                        (polar(lamp, a, 0.62 * k), 0.08 * k),
                        (polar(lamp, a, 0.95 * k), 0.05 * k),
                    ],
                    AMBER,
                    0.0,
                );
            }
            fx.glow(up(lamp, h), 1.5, AMBER, 0.5);
        }
    }

    /// Her headscarf round the ball at `head`: white with blue dots, tied under her chin.
    fn scarf(&self, fx: &mut Fx, head: P, h: f64) {
        let k = self.k;
        let page = Place::facing(up(head, h), self.roll).scaled(self.dir * k, k);
        // over her crown, behind her cheek and under her chin, with a peak over her brow; the hole is for her face
        const N: i32 = 26;
        let round = |i: i32| PI / 4.0 + TAU * f64::from(i) / f64::from(N);
        let outer = |a: f64| (1.2 * cos(a) - 0.08, 1.2 * sin(a) + 0.06);
        let inner = |a: f64| {
            (
                0.76 * cos(a) + 0.2,
                0.8 * sin(a) - 0.06 + 0.1 * bump(seg(sin(a), 0.4, 1.0)),
            )
        };
        let mut line: Vec<P> = (0..=N).map(round).map(outer).collect();
        line.extend((0..=N).rev().map(round).map(inner));
        let mut t = Tool::new(page);
        // the two ends of the knot
        let w = 0.3 * self.blows;
        t.slab(
            &[(0.4, -0.95), (0.06, -1.72 + w), (0.5, -1.62 + w), (0.66, -1.0)],
            WHITE,
        )
        .slab(
            &[(0.5, -0.95), (0.72, -1.66 + w), (1.1, -1.42 + w), (0.72, -0.9)],
            WHITE,
        )
        .slab(&line, WHITE);
        for p in [
            (-0.98, 0.12),
            (-0.78, 0.66),
            (-0.34, 1.0),
            (0.3, 1.06),
            (-0.92, -0.42),
            (-0.5, -0.82),
            (0.88, 0.72),
        ] {
            t.dot(p, 0.14 * k, SCARF_DOT).flat();
        }
        t.dot((0.52, -0.93), 0.2 * k, WHITE);
        fx.tool(t);
    }
}

/// How high the ground is under a wheel `d` balls from the middle of whom it is on, and how flat that one is (0 round, 1
/// a coin): the flatter, the oftener it has been driven over (`times`).
fn under_wheel(d: f64, times: f64) -> (f64, f64) {
    let press = eio(1.0 - (d.abs() / 1.15).min(1.0));
    let high = if times < 0.5 {
        1.0
    } else {
        lerp(0.95, 0.38, seg(times, 1.0, 4.0))
    };
    (press * high, press)
}

fn parking(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    fx.no_ring();
    let dir = s.dir();
    let v = Struck::by(s);
    let c = v.at;
    let ground = c.1 + 0.95;
    let far = (dist(s.me, c) + 1.0).min(13.0);
    let start = angle(c, s.me);
    let gone = v.gone.filter(|&g| s.b + SOON >= g);
    // where it is: on its way to you; on you, back and forth; and home again, turned round
    let mut x = parked(s.b, far);
    if let Some(g) = gone {
        // nobody there any more: it stands in the middle of the bay, dead straight
        x = lerp(parked(g, far), 0.0, eio(s.on(g, g + 0.7)));
    }
    let turns = eio(s.on(3.3, 3.62));
    let off_ = ei(s.on(3.45, 4.35));
    let come = s.on(-4.0, -0.55);
    let slope = sin(start) * far * (1.0 - come);
    let line = if s.b < -0.55 { x } else { x - 10.0 * off_ };
    let at = (c.0 + dir * line, ground + slope);
    // (what a dome takes does not press anybody: it stands on top of the whole ball then)
    let own = s
        .blows
        .iter()
        .filter(|b| Some(b.ball) == v.ball && b.kind == HitKind::Own && !b.shielded);
    let times = own.filter(|b| b.landed()).count() as f64;
    let alive = v.there(s.b);
    // the wheels climb over whoever is under them
    let lift = |w: f64| {
        if alive.is_some() && off_ < 0.02 {
            under_wheel(line + w, times).0
        } else {
            0.0
        }
    };
    let (rear, front) = (lift(-WHEELS), lift(WHEELS));
    let putt = 0.035 * sin(s.t * 34.0);
    let roll = -dir * (front - rear) / (2.0 * WHEELS);
    if let Some(ball) = alive {
        let (_, p0) = under_wheel(line - WHEELS, times);
        let (_, p1) = under_wheel(line + WHEELS, times);
        let press = p0.max(p1) * (1.0 - s.on(3.45, 3.6));
        flattened(fx, s, ball, c, press, times, line);
    }
    let lit = match gone {
        // (a nod, and the indicator goes out)
        Some(g) if s.b >= g + 1.5 => false,
        _ => ticks(s.b),
    };
    let k = eo(s.on(-4.0, -3.75)) * (1.0 - s.on(4.1, 4.45));
    let sees = if gone.is_some() {
        (0.0, -0.6)
    } else if s.b < -0.3 {
        (0.7 * dir, 0.0)
    } else if (0.55..1.1).contains(&s.b) || (2.5..3.1).contains(&s.b) {
        // over her shoulder: does it fit?
        (-dir, -0.5)
    } else {
        (0.8 * dir, -0.5)
    };
    Scooter {
        at: up((at.0, at.1 - 0.5 * (rear + front) + putt), MID + 0.7),
        dir: dir * cos(PI * turns),
        roll,
        k,
        rolls: line / WHEEL,
        lit,
        look: sees,
        open: if gone.is_some_and(|g| s.b > g + 1.5) { 0.0 } else { 0.62 },
        side: s.side,
        blows: 0.5 + 0.5 * sin(s.t * 9.0),
    }
    .draw(fx);
}

/// Whoever is under it, `press`ed by a wheel for the so manyth time (`times`), its eyes out at the side that is still free;
/// `line` is where the scooter is. Before that it cannot keep its eyes open for boredom.
fn flattened(fx: &mut Fx, s: &Strike, ball: usize, c: P, press: f64, times: f64, line: f64) {
    let dir = s.dir();
    let deep = seg(times, 1.0, 4.0);
    // (what has been driven over does not get quite round again, till the scooter has gone)
    let back = pop(s.on(3.95, 4.3));
    let hard = press.max(0.55 + 0.45 * deep) * f64::from(times > 0.5) * (1.0 - back);
    let flat = hard * lerp(0.42, 0.72, deep);
    let yawns = bump(s.on(-3.6, -2.4)).max(bump(s.on(-2.1, -0.9)));
    let p = Pose {
        off: (0.0, 0.95 * flat - 0.1 * yawns),
        squash: -flat + 0.14 * yawns,
        way: PI / 2.0,
        size: 1.0 - 0.1 * hard,
        ..Pose::REST
    };
    fx.pose(ball, p);
    let page = on_glass(c, &p);
    let at = (c.0, c.1 + p.off.1);
    let lid = mix(s.blows.first().map_or(GOLD, |b| b.glass), INK, 0.3);
    if times < 0.5 {
        // how long does she take?
        let wakes = s.on(-0.55, -0.35);
        let eyes = Eyes {
            open: lerp(0.45 * (1.0 - yawns), 1.0, wakes),
            wide: 1.0 + 0.3 * wakes,
            ..Eyes::to((-dir, 0.35 * wakes), lid)
        };
        eyes.draw(fx, up((at.0, at.1 - 0.2 - 0.1 * yawns), MID + 0.3), 0.95, 0.0);
        if yawns > 0.08 {
            let mut t = Tool::new(Place::facing(up((at.0, at.1 + 0.42), MID + 0.3), 0.0));
            t.oval((0.0, 0.0), 0.2 + 0.14 * yawns, 0.4 * yawns, hex(0x6b1a34))
                .flat();
            fx.tool(t);
        }
        return;
    }
    tread(fx, &page, 1.0 - back);
    // which end sticks out: the one away from the wheel's side
    let end = if line < 0.0 { dir } else { -dir };
    if back < 0.3 {
        let wide = 1.35 - 0.1 * deep;
        let eyes = Eyes {
            wide,
            ..Eyes::to((-0.4 * end, 1.0), lid)
        };
        eyes.draw(fx, up((at.0 + 0.92 * end, at.1 - 0.42), MID + 0.3), 0.8, 0.12 * end);
    }
}

/// The print of a tyre across the glass that `page` lies on (pressed along the page's right), `a` of it: chevrons, one after
/// the other, the way the wheel went.
fn tread(fx: &mut Fx, page: &Place, a: f64) {
    if a < 0.1 {
        return;
    }
    for i in 0..5 {
        let y = -0.8 + 0.36 * f64::from(i);
        let high = 0.34 - 0.05 * (y + 0.1).abs();
        let line = [(-high, y), (0.0, y + 0.22), (high, y)];
        crease(fx, page, &line, 0.075 * a, hex(0x3c2a30));
    }
}

// ---- SATURN RETURNS

/// How far out the night round the planet goes; its ring's size as it sits (half across, half down) and how it is tilted;
/// and how fat the ring is, a share of it.
const SKY: f64 = 4.5;
const SITS: (f64, f64, f64) = (3.0, 0.95, -0.34);
const FAT: f64 = 0.36;

/// A flat ring round `at`, tilted, `rx` by `ry`: all of it under the balls, and once more over them but for where it passes
/// behind the planet at `c`: there it ends at the planet's own rim, so nobody sees that it is cut.
fn whole_ring(fx: &mut Fx, at: P, tilt: f64, rx: f64, ry: f64, c: P) {
    const N: usize = 56;
    if rx < 0.2 {
        return;
    }
    // (far out it is a thin line: as fat as at home it would be the whole picture, a flash)
    let fat = FAT.min(lerp(1.35, 0.55, seg(rx, 4.0, 10.0)) / rx);
    // its stripes from the outside in, each a share of the way in, and the gap between them
    let stripes = [
        (0.0, 1.0, GOLD_LO),
        (0.13, 0.56, GOLD),
        (0.56, 0.68, INK),
        (0.68, 1.0, GOLD_HI),
    ];
    let on = |k: f64, a: f64| (k * rx * cos(a), k * ry * sin(a));
    let ring_ = |fx: &mut Fx, h: f64, round: &[f64]| {
        let mut t = Tool::new(Place::facing(up(at, h), tilt));
        for (u0, u1, col) in stripes {
            let mut line: Vec<P> = round.iter().map(|&a| on(1.0 - fat * u0, a)).collect();
            line.extend(round.iter().rev().map(|&a| on(1.0 - fat * u1, a)));
            t.slab(&line, col).flat();
        }
        fx.tool(t);
    };
    // (it starts at its foot, before the planet, and ends there)
    let all: Vec<f64> = (0..=N).map(|i| -PI / 2.0 + TAU * i as f64 / N as f64).collect();
    ring_(fx, LOW + 0.2, &all);
    let page = Place::facing(up(at, MID), tilt);
    let hides = |a: f64| sin(a) > 0.0 && dist(page.point(on(1.0 - 0.5 * fat, a)), c) < 1.3;
    let right: Vec<f64> = all.iter().copied().take_while(|&a| !hides(a)).collect();
    if right.len() == all.len() {
        ring_(fx, MID, &all);
        return;
    }
    let left: Vec<f64> = all.iter().rev().copied().take_while(|&a| !hides(a)).collect();
    // one piece from behind its left shoulder round its foot to behind its right one
    let round: Vec<f64> = left
        .iter()
        .rev()
        .map(|a| a - TAU)
        .chain(right.into_iter().skip(1))
        .collect();
    ring_(fx, MID, &round);
}

/// The night round the planet at `c`: `open` of it, a pale edge, and a dozen stars.
fn sky(fx: &mut Fx, c: P, open: f64, seed: u64) {
    if open < 0.03 {
        return;
    }
    let r = SKY * open;
    let mut pen = fx.light();
    pen.disc(c, r + 0.12, NIGHT_HI, 1.0).disc(c, r, NIGHT, 1.0);
    for i in 0..13u64 {
        let a = TAU * (i as f64 * 0.382 + 0.06 * rnd2(seed, i));
        let d = 1.7 + 2.5 * rnd(seed, 20 + i);
        let k = [0.2, 0.36, 0.24, 0.3][i as usize % 4];
        if d * open + k < r {
            pen.poly(&four_points(polar(c, a, d * open), k * open), CREAM, 1.0);
        }
    }
}

/// Its two moons, `k` big: peanuts, round and round; `out` how far. They pass behind it and before it.
fn moons(fx: &mut Fx, s: &Strike, c: P, tilt: f64, k: f64) {
    for i in 0..2 {
        let a = 1.15 * PI * 0.5 * (s.b + 4.0) + PI * f64::from(i);
        let p = off(c, tilt, 3.75 * cos(a), 1.55 * sin(a));
        let h = if sin(a) > 0.0 { MID + 1.2 } else { LOW - 0.1 };
        peanut(fx, up(p, h), 0.62 * k, a + 0.8, 0.0);
    }
}

fn saturn_returns(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let dir = s.dir();
    let v = Struck::by(s);
    let c = v.at;
    let gone = v.gone.filter(|&g| s.b + SOON >= g);
    // Holst's own tick and tock: the shooter sways, and breathes the night out
    let sway = sin(PI * s.b) * (1.0 - s.on(-1.0, 0.0));
    let breath = fade(s.since(-4.0), 0.5);
    fx.pose(
        s.who,
        Pose {
            roll: 9.0 * sway,
            size: 1.0 + 0.16 * bump(s.on(-4.0, -3.4)) + 0.05 * breath,
            ..Pose::REST
        },
    );
    if s.b < -3.0 {
        // the seed of the night: a drop of it, with a star in it
        let u = s.on(-3.9, -3.0);
        let p = along(s.me, c, eio(u));
        let mut t = Tool::new(Place::facing(up(p, MID + 1.0 + 3.0 * bump(u)), 3.0 * u));
        let r = 0.85 * pop(s.on(-3.95, -3.6));
        t.dot((0.0, 0.0), r + 0.1, NIGHT_HI)
            .flat()
            .dot((0.0, 0.0), r, NIGHT)
            .flat();
        t.slab(&four_points((0.0, 0.0), 0.62 * r), CREAM).flat();
        fx.tool(t);
    }
    let open = pop(s.on(-3.0, -2.6)) * (1.0 - eio(s.on(3.75, 4.3)));
    sky(fx, c, open, s.seed);
    let tilt = SITS.2 * dir;
    moons(fx, s, c, tilt, pop(s.on(-2.7, -2.3)) * (1.0 - ei(s.on(3.8, 4.2))));
    the_ring(fx, s, c, tilt, gone);
    planet(fx, s, &v, tilt);
    // whoever is near admires it; till it has them
    for f in s.foes.iter().filter(|f| Some(f.ball) != v.ball && !f.domed) {
        let hit = s
            .blows
            .iter()
            .find(|b| b.ball == f.ball && b.kind != HitKind::Own || b.ball == f.ball);
        if let Some(b) = hit.filter(|b| b.landed()) {
            if !b.popped {
                let age = b.age;
                let way = angle(c, f.at);
                fx.pose(
                    f.ball,
                    Pose {
                        off: polar((0.0, 0.0), way, 0.7 * bump(seg(age, 0.0, 0.5))),
                        roll: 360.0 * dir * eo(seg(age, 0.0, 0.7)),
                        squash: -0.3 * fade(age, 0.25),
                        way,
                        ..Pose::REST
                    },
                );
            }
        } else if s.b < 0.5 && s.b > -2.0 {
            let a = angle(f.at, c);
            Eyes {
                wide: 1.15 * pop(s.on(-2.0, -1.8)),
                ..Eyes::to((cos(a), -sin(a)), INK)
            }
            .draw(fx, up(f.at, MID + 0.3), 0.95, 0.0);
        }
    }
}

/// The ring's way: down on the planet, flat out over the page, home again, and down.
fn the_ring(fx: &mut Fx, s: &Strike, c: P, tilt: f64, gone: Option<f64>) {
    let dir = s.dir();
    let (rx, ry, _) = SITS;
    if s.b < 0.0 {
        // out of the dark it comes down and settles, and hums there
        let left = s.shots.first().map_or(-2.5, |shot| s.b - shot.gone / s.beat).min(-2.3);
        let u = s.on(left, -2.0);
        if u <= 0.0 {
            return;
        }
        let g = eio(u);
        let at = along((s.me.0, s.me.1), c, g);
        let k = lerp(0.35, 1.0, g) * (1.0 + 0.5 * bump(u));
        let spin = dir * TAU * (1.0 - g);
        let settles = 0.14 * ring(s.since(-2.0), 3.0, 0.7);
        whole_ring(
            fx,
            (at.0, at.1 - 1.5 * bump(g)),
            tilt + spin + settles,
            rx * k,
            ry * k,
            c,
        );
        return;
    }
    let far = s.reach.max(4.0) + 0.6;
    let back = if gone.is_some() { (0.95, 1.25) } else { (1.45, 2.0) };
    if s.b < back.0 {
        // it lets go: wider and flatter, and out of the picture
        let u = s.on(0.0, 0.5);
        let r = lerp(rx, far, ei(u).max(0.6 * u)) + 9.0 * s.on(0.5, 0.95);
        if r > far + 7.5 {
            return;
        }
        let y = lerp(ry / rx, 0.94, eo(u));
        let whirl = 1.0 - u;
        whole_ring(fx, c, tilt * whirl, r, r * y, c);
    } else {
        // home, and too wide by now
        let u = eo(s.on(back.0, back.1));
        let hangs = ring(s.since(back.1), 2.2, 0.8);
        let (falls, lies) = if gone.is_some() {
            (ei(s.on(1.6, 1.8)), 1.8)
        } else {
            (ei(s.on(2.85, 3.1)), 3.1)
        };
        let clonk = ring(s.since(lies), 5.0, 0.5);
        let r = lerp(far + 8.0, 3.6, u);
        let y = lerp(0.94, 0.36, u);
        let lean = lerp(0.42 * dir + 0.12 * hangs, 0.0, falls) * u + 0.09 * clonk;
        let at = (c.0 + 0.25 * dir * u * (1.0 - falls), c.1 + 0.3 * u + 1.0 * falls);
        let leaves = 1.0 - s.on(3.95, 4.3);
        whole_ring(fx, at, lean, r * leaves, r * y * (1.0 + 0.1 * clonk) * leaves, c);
        if gone.is_none() || s.b > lies {
            dust(fx, at, 2.6, s.since(lies), s.seed + 90);
        }
    }
}

/// The planet itself: proud; a top; and then without.
fn planet(fx: &mut Fx, s: &Strike, v: &Struck, tilt: f64) {
    let Some(ball) = v.there(s.b) else { return };
    let dir = s.dir();
    let c = v.at;
    let is_one = eio(s.on(-2.6, -2.0)) * (1.0 - eio(s.on(3.9, 4.3)));
    let proud = pop(s.on(-2.0, -1.6)) * (1.0 - s.on(0.0, 0.1));
    let spins = s.on(0.0, 1.4);
    let whirl = 360.0 * 3.0 * eo(spins);
    let dizzy = 0.1 * bump(s.on(0.9, 1.5)) * sin(TAU * 2.0 * s.b);
    fx.pose(
        ball,
        Pose {
            size: 1.0 + 0.14 * is_one,
            roll: tilt.to_degrees() * 0.6 * is_one + dir * whirl,
            off: (dizzy, -0.12 * proud),
            squash: -0.2 * fade(s.since(0.0), 0.3),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    if s.b < -2.0 || (0.02..1.25).contains(&s.b) || s.b > 4.0 {
        return;
    }
    let sees = if s.b < -0.02 {
        // (it does not have to look at anybody)
        (0.55 * dir, 0.55)
    } else if s.b < 1.6 {
        (0.0, -0.2)
    } else if s.b < 2.0 {
        (0.0, -1.0)
    } else if s.b < 2.9 {
        (0.7 * dir, -0.7)
    } else {
        (0.0, -1.0)
    };
    Eyes {
        open: if s.b < -0.02 { 0.55 } else { 1.0 },
        wide: if s.b < 1.5 { 1.0 } else { 1.18 },
        ..Eyes::to(sees, mix(v.glass, INK, 0.35))
    }
    .draw(
        fx,
        up((c.0 + dizzy, c.1 - 0.12 * proud - 0.12), MID + 0.35),
        1.1,
        0.5 * tilt * is_one,
    );
}

// ---- THE LAST GRAIN: an hourglass, and everybody in it

/// Its wood, its glass, its sand with the light on it and its shade.
const WOOD: Col = hex(0x9a5230);
const WOOD_HI: Col = hex(0xd9935a);
const PANE: Col = hex(0xd4f8ff);
const SAND: Col = hex(0xf0c468);
const SAND_HI: Col = hex(0xfff0c0);
const SAND_LO: Col = hex(0xc08a3c);
/// How far its two floors lie from its neck, and half as wide as it is there and at the neck.
const FLOOR: f64 = 4.15;

/// Half of how wide the glass is inside, `y` above or below the neck.
fn bulb(y: f64) -> f64 {
    const LINE: [(f64, f64); 9] = [
        (0.0, 0.72),
        (0.3, 0.8),
        (0.7, 1.2),
        (1.2, 2.05),
        (1.8, 2.85),
        (2.4, 3.3),
        (3.1, 3.5),
        (3.7, 3.4),
        (4.15, 3.2),
    ];
    let y = y.abs();
    (LINE.windows(2).find(|w| y <= w[1].0)).map_or(3.2, |w| lerp(w[0].1, w[1].1, seg(y, w[0].0, w[1].0)))
}

/// The outline of what fills the glass from the height `y0` to `y1`, `g` fatter all round.
fn filling(y0: f64, y1: f64, g: f64) -> Vec<P> {
    const N: i32 = 18;
    let at = |i: i32| lerp(y0, y1, f64::from(i) / f64::from(N));
    let right = (0..=N).map(|i| (bulb(at(i)) + g, at(i)));
    right.chain((0..=N).rev().map(|i| (-bulb(at(i)) - g, at(i)))).collect()
}

/// How the sand lies in the glass: how high it stands over the neck in the upper half, how it is hollowed there; and how high
/// the heap on the lower floor is.
#[derive(Clone, Copy)]
struct Sand {
    level: f64,
    heap: f64,
    /// How much of it hangs on the ceiling still, just after the glass was turned.
    hangs: f64,
    /// How thick the stream through the neck is.
    runs: f64,
    /// How deep it is hollowed in its middle over the neck, round the one who is stuck there.
    hollow: f64,
}

impl Sand {
    /// How high the heap is at `x`.
    fn top(&self, x: f64) -> f64 {
        let u = (x.abs() / 3.3).min(1.0);
        -FLOOR + self.heap * (0.22 + 0.78 * (1.0 - u) * (1.0 - 0.15 * u))
    }

    /// The outline of the heap.
    fn mound(&self) -> Vec<P> {
        const N: i32 = 16;
        let mut line: Vec<P> = (0..=N)
            .map(|i| -3.3 + 6.6 * f64::from(i) / f64::from(N))
            .map(|x| {
                let y = self.top(x);
                (x.clamp(-bulb(y) + 0.04, bulb(y) - 0.04), y)
            })
            .collect();
        line.push((3.16, -FLOOR));
        line.push((-3.16, -FLOOR));
        line
    }

    /// The outline of the sand over the neck, its top a hollow slope.
    fn funnel(&self) -> Vec<P> {
        let mut line = filling(0.0, self.level, -0.03);
        // (the two ends of its top are neighbours in the line: the hollow comes between them, from the right to the left)
        let half = bulb(self.level);
        let dip = |u: f64| {
            (
                half * u,
                self.level - self.hollow * (1.0 - u.abs()) * (1.0 + 0.5 * u.abs()),
            )
        };
        let at = line.len() / 2;
        line.splice(at..at, [0.75, 0.5, 0.25, 0.0, -0.25, -0.5, -0.75].map(dip));
        line
    }

    /// Draws what is behind the balls, or what is before them.
    fn draw(&self, fx: &mut Fx, page: Place, front: bool) {
        let mut t = Tool::new(page);
        let sink = if front { 0.55 } else { 0.0 };
        if self.level > 0.25 {
            let level = (self.level - sink).max(0.2);
            let mine = Sand {
                level,
                hollow: self.hollow.min(level - 0.15),
                ..*self
            };
            t.slab(&mine.funnel(), if front { SAND } else { SAND_LO }).flat();
        }
        if self.heap > 0.05 {
            t.slab(&self.mound(), if front { SAND } else { SAND_LO }).flat();
            if front {
                // light on the slope that looks to the lamp
                let lit: Vec<P> = (1..=8)
                    .map(|i| -2.9 + 2.75 * f64::from(i) / 8.0)
                    .map(|x| (x, self.top(x) - 0.16))
                    .collect();
                t.taper(&lit, 0.05, 0.1, SAND_HI).flat();
            }
        }
        if self.hangs > 0.05 && front {
            t.slab(
                &smooth(
                    &[
                        (-3.1, FLOOR),
                        (-2.2, FLOOR - 1.0 * self.hangs),
                        (-0.6, FLOOR - 2.0 * self.hangs),
                        (0.9, FLOOR - 1.7 * self.hangs),
                        (2.4, FLOOR - 0.9 * self.hangs),
                        (3.1, FLOOR),
                    ],
                    3,
                ),
                SAND,
            )
            .flat();
        }
        if self.runs > 0.05 && !front {
            let foot = self.top(0.0) + 0.1;
            let (w0, w1) = (0.3 * self.runs, 0.2 * self.runs);
            t.slab(&[(-w0, 0.1), (w0, 0.1), (w1, foot), (-w1, foot)], SAND).flat();
        }
        fx.tool(t);
    }
}

/// One of those in the glass: its ball, where it stands else, the beat of its plop, and the beat from which it is gone.
#[derive(Clone, Copy)]
struct Grain {
    ball: usize,
    home: P,
    glass: Col,
    plop: f64,
    gone: Option<f64>,
}

/// Where each of them sits before (as the glass comes; when it has slid; the first one is the cork) and lies after, in the
/// order they go.
const SITS_IN: [[P; 3]; 4] = [
    [(-0.5, 2.75), (0.15, 1.85), (0.0, 0.98)],
    [(-2.05, 3.1), (-1.6, 2.35), (-1.35, 1.95)],
    [(1.75, 3.0), (1.75, 2.45), (1.4, 2.1)],
    [(0.55, 3.5), (0.1, 3.3), (0.1, 2.85)],
];
const LIES_IN: [P; 4] = [(-0.25, -3.5), (1.85, -3.75), (-2.0, -3.75), (0.7, -3.1)];

/// How high the heap is when it has all run down, and how high over the neck one sits on it that far to the side.
const HEAPED: f64 = 2.3;
fn heaped(x: f64) -> f64 {
    let all = Sand {
        level: 0.0,
        heap: HEAPED,
        hangs: 0.0,
        runs: 0.0,
        hollow: 0.0,
    };
    all.top(x) + 0.42
}

/// When it is turned over, and how long that takes.
const TURNED: (f64, f64) = (2.92, 3.22);

fn last_grain(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    // who is in there: everybody without a dome, in the order they are struck
    let mut all: Vec<Grain> = (s.foes.iter())
        .filter(|f| !f.domed)
        .map(|f| {
            let own: Option<&Blow> = (s.blows.iter()).find(|b| b.ball == f.ball && b.kind == HitKind::Own);
            Grain {
                ball: f.ball,
                home: f.at,
                glass: own.map_or(STEEL, |b| b.glass),
                plop: own.map_or(9.0, |b| 0.5 * b.slot as f64),
                gone: (s.blows.iter())
                    .find(|b| b.ball == f.ball && b.popped)
                    .map(|b| 0.5 * b.slot as f64),
            }
        })
        .collect();
    all.sort_by(|a, b| a.plop.total_cmp(&b.plop));
    all.truncate(SITS_IN.len());
    for (i, g) in all.iter_mut().enumerate() {
        // (one that nothing strikes goes down with the others all the same)
        g.plop = g.plop.min(0.5 * i as f64);
    }
    let neck = all.first().map_or(s.to, |g| g.home);
    let left = all.iter().filter(|g| g.gone.is_none_or(|b| s.b + SOON < b)).count();
    let nobody = left == 0;
    let last = all.last().map_or(0.0, |g| g.plop);
    // it stands up; it shakes with each of them; it is turned; and it is gone
    let up_ = pop(s.on(-4.0, -3.6)) * (1.0 - ei(s.on(3.95, 4.35)));
    if up_ < 0.04 {
        return;
    }
    let turned = if nobody {
        0.0
    } else {
        PI * eio(s.on(TURNED.0, TURNED.1))
    };
    let over = turned > 0.5 * PI;
    let shakes: f64 = all.iter().map(|g| 0.05 * ring(s.since(g.plop), 7.0, 0.3)).sum();
    let settles = 0.06 * ring(s.since(TURNED.1), 4.0, 0.5);
    let tilt = turned + shakes + settles;
    let page = |h: f64| Place::facing(up(neck, h), tilt).scaled(up_, up_);
    // the sand: it sinks as they slide; it stops at the cork; it runs; and all of it is down there, over them
    let slid = 0.5 * eio(s.on(-3.2, -2.6)) + 0.5 * eio(s.on(-2.4, -2.0));
    let runs = eio(s.on(0.1, last + 1.1));
    let sand = if nobody {
        let had = all.iter().filter_map(|g| g.gone).fold(0.0, f64::max);
        Sand {
            level: 2.0 - 0.9 * eio(seg(had, 0.1, last + 1.1)),
            heap: 0.15 + (HEAPED - 0.15) * eio(seg(had, 0.1, last + 1.1)),
            hangs: 0.0,
            runs: 0.0,
            hollow: 0.5,
        }
    } else if over {
        // (it comes loose from what is the ceiling now)
        let falls = eio(s.on(TURNED.1 - 0.08, TURNED.1 + 0.25));
        Sand {
            level: 2.3 * falls,
            heap: 0.25 * s.on(3.5, 4.0),
            hangs: 1.0 - falls,
            runs: s.on(TURNED.1 + 0.2, TURNED.1 + 0.4),
            hollow: 0.5,
        }
    } else {
        Sand {
            level: lerp(3.1 - 0.75 * slid, 0.0, runs),
            heap: 0.15 + (HEAPED - 0.15) * runs,
            hangs: 0.0,
            runs: s.on(0.02, 0.15) * (1.0 - s.on(last + 0.55, last + 0.8)),
            hollow: lerp(0.5, 1.4, eio(s.on(-2.4, -2.0))),
        }
    };
    // (once it is turned, what was its foot is its head: its own page is upright again)
    let own = |h: f64| {
        let p = page(h);
        if over { p.scaled(-1.0, -1.0) } else { p }
    };
    // behind them: the glass, the dark in it, and the sand's far side
    let mut t = Tool::new(page(LOW));
    t.slab(&filling(-FLOOR - 0.2, FLOOR + 0.2, 0.3), PANE)
        .slab(&filling(-FLOOR - 0.2, FLOOR + 0.2, 0.0), NIGHT)
        .flat();
    fx.tool(t);
    sand.draw(fx, own(LOW + 0.1), false);
    // they
    for (i, g) in all.iter().enumerate() {
        fx.no_mat(g.ball);
        if g.gone.is_none_or(|b| s.b + SOON < b) {
            in_the_glass(fx, s, g, i, &own(MID), neck, up_, turned);
        }
    }
    // before them: the sand's near side, the splinter and the grain, the light on the glass, the wood
    sand.draw(fx, own(MID), true);
    if nobody {
        stuck(fx, s, &all, &page(MID), &sand);
    } else {
        the_grain(fx, s, &page(MID), all.first());
    }
    let shine = own(MID);
    for (x, y0, y1) in [(-3.0, 2.1, 3.7), (-3.0, -3.7, -2.1)] {
        let line = [(x + 0.55, y0), (x + 0.1, 0.5 * (y0 + y1)), (x + 0.22, y1)];
        crease(fx, &shine, &line, 0.13, WHITE);
    }
    let mut t = Tool::new(page(MID));
    for x in [-4.05, 4.05] {
        t.taper(&[(x, -FLOOR), (x, FLOOR)], 0.2 * up_, 0.2 * up_, WOOD);
        for y in [-3.6, 0.0, 3.6] {
            t.oval((x, y), 0.32, 0.22, WOOD_HI);
        }
    }
    for y in [-1.0, 1.0] {
        t.bar(-4.65, y * FLOOR, 4.65, y * (FLOOR + 0.75), WOOD).bar(
            -4.65,
            y * (FLOOR + 0.44),
            4.65,
            y * (FLOOR + 0.75),
            if y > 0.0 { WOOD_HI } else { WOOD },
        );
    }
    fx.tool(t);
    for x in [-4.6, 4.6] {
        for (b, seed) in [(-3.75, 0), (TURNED.1, 9)] {
            dust(
                fx,
                (neck.0 + x, neck.1 + 4.8),
                1.1,
                s.since(b),
                s.seed + seed + if x > 0.0 { 1 } else { 0 },
            );
        }
    }
    if let Some(b) = s.blows.iter().find(|b| b.slot == 0 && b.kind == HitKind::Own) {
        land(fx, s, b, &SANDED);
    }
    // plop: a burst of sand under the neck, each time
    for (i, g) in all.iter().enumerate() {
        let age = s.since(g.plop);
        if (0.0..0.7).contains(&age) {
            let at = page(MID).point((0.0, -0.9));
            fx.splash(
                up(at, MID + 0.5),
                Some(PI / 2.0),
                age,
                0.55,
                12,
                7.0,
                SAND,
                s.seed + 100 + i as u64,
            );
            let u = seg(s.now - g.plop * s.beat, 0.0, 0.3);
            for x in [-1.0, 1.0] {
                fx.arc3(
                    up(neck, MID + 0.6),
                    lerp(1.2, 2.2, u),
                    PI / 2.0 + 1.57 * x - 0.4,
                    PI / 2.0 + 1.57 * x + 0.4,
                    0.13 * (1.0 - u),
                    WHITE,
                    1.0 - u,
                );
            }
        }
    }
}

/// One of them, the `i`th, on its way through the glass whose upright page is `page`.
#[allow(clippy::too_many_arguments)] // all of them the glass's own
fn in_the_glass(fx: &mut Fx, s: &Strike, g: &Grain, i: usize, page: &Place, neck: P, up_: f64, turned: f64) {
    let [comes, slid, waits] = SITS_IN[i];
    let lies = LIES_IN[i];
    let v = s.b - g.plop;
    let over = turned > 0.5 * PI;
    let wriggle = 0.05 * sin(s.t * 26.0 + i as f64);
    let mut squash = 0.0;
    // where it is, on the glass's own page
    let at: P = if over {
        // from what is the ceiling now, and down again already
        let u = ei(s.on(TURNED.1, TURNED.1 + 0.3));
        let was = (-lies.0, -heaped(lies.0));
        let slides = eio(s.on(TURNED.1 + 0.35, 4.3));
        along(along(was, slid, u), waits, slides)
    } else if v < 0.0 {
        let a = along(comes, slid, eio(s.on(-3.2, -2.75)));
        let b = along(a, waits, eio(s.on(-2.45, -2.0)));
        // its turn: into the neck, and it gets longer and thinner there
        let in_ = if i == 0 {
            eio(s.on(-2.3, -2.0))
        } else {
            eio(seg(v, -0.42, -0.04))
        };
        squash = (if i == 0 { 0.12 } else { 0.42 }) * in_ + 0.1 * fade(s.since(-1.0), 0.3) * f64::from(i == 0);
        along(b, (0.0, 0.45), if i == 0 { 0.0 } else { in_ })
    } else {
        // plop: it hangs there like a drop as the picture stands still; it falls; it lies under it all
        let falls = ei(seg(v, 0.02, 0.4)).max(0.0);
        squash = 0.5 * (1.0 - seg(v, 0.05, 0.3)) - 0.25 * fade(v - 0.4, 0.3) * f64::from(v > 0.4);
        let p = along((0.0, -0.72), lies, falls);
        // it digs itself out, and it hops
        let digs = pop(s.on(1.7 + 0.12 * i as f64, 2.0 + 0.12 * i as f64));
        let hops = 0.6 * (bump(s.on(2.5, 2.7)) + 0.8 * bump(s.on(2.7, 2.9)));
        let free = (lies.0, heaped(lies.0));
        let p = along(p, free, digs);
        (p.0, p.1 + hops)
    };
    let to = page.point(at);
    // in from its mat as the glass comes, and back as it goes
    let away = eio(s.on(-4.0, -3.55)) * (1.0 - eio(s.on(3.9, 4.35)));
    let p = along(g.home, to, away);
    let arc = 1.6 * bump(away) * f64::from(away < 1.0);
    let size = lerp(1.0, 0.92, away);
    let tumbles = if s.b > TURNED.0 {
        360.0 * eio(s.on(TURNED.0, TURNED.1 + 0.2))
    } else {
        0.0
    };
    let pose = Pose {
        off: (
            p.0 - g.home.0 + wriggle * f64::from(v < 0.0 && s.b > -2.0 && i == 0),
            p.1 - g.home.1 - arc,
        ),
        size,
        squash: squash * away,
        way: PI / 2.0,
        roll: tumbles + 14.0 * sin(3.0 * at.0 + 2.0 * at.1) * away,
        ..Pose::REST
    };
    fx.pose(g.ball, pose);
    let buried = v > 0.45 && s.b < 1.7 + 0.12 * i as f64;
    if away < 0.8 || buried || up_ < 0.9 {
        return;
    }
    let first = i == 0;
    let look = if over {
        // at each other
        (if at.0 > 0.0 { -1.0 } else { 1.0 }, -0.3)
    } else if v < 0.0 && first {
        // at us; at what falls on it; at us
        if (-1.55..-0.75).contains(&s.b) {
            (0.0, 1.0)
        } else {
            (0.0, 0.0)
        }
    } else if v < 0.0 {
        let a = angle(page.point(at), neck);
        (cos(a), -sin(a))
    } else if s.b < 2.0 {
        (0.0, 1.0)
    } else {
        (0.0, 0.2)
    };
    let scared = f64::from(v < 0.0 && s.b > -2.0 || over || (0.0..0.45).contains(&v));
    let eyes = Eyes {
        open: if s.b > 2.45 && s.b < TURNED.0 { 0.3 } else { 1.0 },
        wide: 1.0 + 0.28 * scared,
        ..Eyes::to(look, mix(g.glass, INK, 0.35))
    };
    let lens = if squash > 0.2 { 0.86 } else { 1.0 };
    eyes.draw(
        fx,
        up((p.0 + pose.off.0 + g.home.0 - p.0, p.1 - 0.12 - arc), MID),
        size * lens,
        0.0,
    );
}

/// The one white grain: out of nowhere, down, and on the cork's head on the beat before the one; there it lies.
fn the_grain(fx: &mut Fx, s: &Strike, page: &Place, first: Option<&Grain>) {
    if first.is_none() || !(-1.6..0.05).contains(&s.b) {
        return;
    }
    let u = s.on(-1.6, -1.0);
    let hop = 0.45 * bump(s.on(-1.0, -0.75));
    // (and it goes down after it)
    let after = 1.75 * s.on(-0.06, -0.01);
    let at = (0.12, lerp(FLOOR - 0.2, 2.2, ei(u).max(0.3 * u)) + hop - after);
    let mut t = Tool::new(*page);
    t.dot(at, 0.24, WHITE).flat();
    fx.tool(t);
}

/// Nobody left: a splinter sticks in the neck where the cork was; and past it, plip, the last grain.
fn stuck(fx: &mut Fx, s: &Strike, all: &[Grain], page: &Place, sand: &Sand) {
    let since = s.b - all.iter().filter_map(|g| g.gone).fold(0.0, f64::max);
    let comes = pop(seg(since, 0.35, 0.65));
    if comes > 0.05 {
        let glass = all.last().map_or(WHITE, |g| g.glass);
        let jumps = 0.12 * fade((since - 1.3) * s.beat, 0.25);
        let mut t = Tool::new(*page);
        let line = [(-0.72, 0.95), (0.2, 1.3), (0.78, 0.62), (0.22, -0.95)];
        let line = line.map(|p| (p.0 * comes, p.1 * comes + jumps));
        t.slab(&line, mix(glass, WHITE, 0.35))
            .slab(&[line[0], line[1], (0.1 * comes, 0.2 + jumps)], WHITE)
            .flat();
        fx.tool(t);
    }
    // (it lies on the sand; it rolls, it drops through; it is the only one down there)
    let lands = sand.top(0.0) + 0.2;
    let (u, v) = (seg(since, 1.05, 1.3), seg(since, 1.3, 1.5));
    if since > 0.9 {
        let at = if v > 0.0 {
            (0.5, lerp(0.2, lands, v * v) + 0.5 * bump(seg(since, 1.5, 1.75)))
        } else {
            (lerp(1.6, 0.6, u), lerp(sand.level + 0.2, 0.5, u * u))
        };
        let mut t = Tool::new(*page);
        t.dot(at, 0.26, WHITE).flat();
        fx.tool(t);
    }
}

// ---- what stays

/// What the balls keep: the print of a tyre across the glass; a moon that has not noticed; and a little sand on the head.
fn souvenirs(fx: &mut Fx, w: &Kept) {
    if w.gone.is_some() || w.size < 0.3 {
        return;
    }
    for &(level, age) in &w.had {
        let b = age / w.beat;
        // (till then the acts draw it themselves)
        if b < 4.3 {
            continue;
        }
        let k = seg(b, 4.3, 4.6);
        let h = MID + 0.3 + w.lift;
        match level {
            Some(Level::Lv2) => {
                // (over one eyebrow: lower down it would be a mouth)
                let page = Place::facing(up(w.at, h), w.roll + 0.75).scaled(w.size, w.size);
                for x in [-0.26, 0.0, 0.26] {
                    let y = 0.76 - 0.4 * x * x;
                    let line = [(x - 0.08, y + 0.15), (x + 0.06, y), (x - 0.08, y - 0.15)];
                    crease(fx, &page, &line, 0.065 * k * w.size, INK);
                }
            }
            Some(Level::Lv3) => {
                let a = 0.35 * PI * w.t / w.beat + (w.seed % 7) as f64;
                let p = off(w.at, -0.3, 1.5 * cos(a), 0.6 * sin(a));
                let h = if sin(a) > 0.0 { h } else { LOW };
                peanut(fx, up(p, h), 0.4 * k, a + 0.8, 0.0);
            }
            Some(Level::Low) => {
                let page = Place::facing(up(w.at, h), w.roll).scaled(w.size * k, w.size * k);
                let cap = [
                    (-0.72, 0.62),
                    (-0.3, 1.02),
                    (0.05, 1.3),
                    (0.4, 1.0),
                    (0.74, 0.6),
                    (0.3, 0.72),
                    (-0.3, 0.74),
                ];
                let mut t = Tool::new(page);
                t.slab(&cap, SAND).dot((0.05, 1.36), 0.13 * w.size, WHITE).flat();
                fx.tool(t);
            }
            None => {}
        }
    }
}

/// PARKING leaves its track on the page: there, and back, and there.
fn tracks(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first().filter(|m| m.age >= 0.0) else {
        return;
    };
    let c = Struck::by(s).at;
    let b = m.age / s.beat;
    let to = lerp(0.5, 4.4, seg(b, 0.0, 0.6));
    let mut pen = fx.paper();
    let mut x = -4.6;
    while x < to {
        let p = |dx: f64, dy: f64| (c.0 + s.dir() * (x + dx), c.1 + 1.5 + dy);
        pen.stroke(
            &[p(0.0, -0.2), p(0.2, 0.0), p(0.0, 0.2)],
            0.11,
            0.11,
            hex(0x3c2a30),
            0.45,
        );
        x += 0.4;
    }
}

/// SATURN RETURNS leaves itself on the page, as in an old book of the sky: the planet, its ring and some stars.
fn star_chart(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first().filter(|m| m.age >= 0.0) else {
        return;
    };
    let a = 0.75 * seg(m.age / s.beat, 3.6, 4.4);
    if a <= 0.0 {
        return;
    }
    let c = m.at;
    let tilt = SITS.2 * s.dir();
    let mut pen = fx.paper();
    let ellipse = |rx: f64, ry: f64| -> Vec<P> {
        (0..=36)
            .map(|i| TAU * f64::from(i) / 36.0)
            .map(|v| off(c, tilt, rx * cos(v), ry * sin(v)))
            .collect()
    };
    for (k, w, col) in [(3.6, 0.3, GOLD_LO), (3.05, 0.12, NIGHT)] {
        pen.stroke(&ellipse(k, 0.36 * k), w, w, col, a);
    }
    for i in 0..9u64 {
        let v = TAU * (i as f64 * 0.382 + 0.05 * rnd2(s.seed, i));
        let d = 2.2 + 2.2 * rnd(s.seed, 20 + i);
        pen.poly(&four_points(polar(c, v, d), 0.34), NIGHT, a);
    }
}

/// THE LAST GRAIN leaves a little heap of sand, and on it the last grain.
fn spilt(fx: &mut Fx, s: &Strike) {
    let neck = s.blows.iter().find(|b| b.kind == HitKind::Own).map(|b| b.at);
    let (Some(c), Some(m)) = (neck, s.marks.first()) else {
        return;
    };
    let a = seg(m.age / s.beat, 3.8, 4.4);
    if a <= 0.0 {
        return;
    }
    let at = (c.0 + 0.3, c.1 + 1.9);
    let seed = s.seed + 700;
    let mut pen = fx.paper();
    pen.poly(&blob(at, 1.72, 0.22, seed), hex(0x7a4a24), 0.8 * a)
        .poly(&blob(at, 1.6, 0.22, seed), SAND_LO, a)
        .poly(&blob((at.0 - 0.08, at.1 - 0.1), 1.25, 0.24, seed), SAND, a)
        .poly(&blob((at.0 - 0.16, at.1 - 0.2), 0.62, 0.24, seed), SAND_HI, a);
    for i in 0..14u64 {
        let v = TAU * rnd(seed, i);
        pen.disc(polar(at, v, 1.9 + 1.3 * rnd(seed, 30 + i)), 0.09, SAND, a);
    }
    pen.disc((at.0 - 0.16, at.1 - 0.2), 0.3, INK, a)
        .disc((at.0 - 0.16, at.1 - 0.2), 0.21, WHITE, a);
}
