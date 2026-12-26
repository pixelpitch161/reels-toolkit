//! BASS OBOE's show ([`Show`]): its four attacks as Bar Fight's page draws them. Its great hour is Saturn, the Bringer of
//! Old Age, and time is all it throws.
//!
//! - Ordinary, Time flies (curve, plain hit): two midnight-blue clock hands and twelve gold ticks make a clock of the
//!   enemy, and it goes round twice, the night behind it. Years have passed; and then comes the bill. Three endings: grey
//!   and stooped, it bends down for a gold coin, and its back goes; for one summer it is a daisy, and it is plucked; it is
//!   the finest lantern of Halloween, and Halloween goes by.
//! - LV2, PARKING (many shots): an old ball in a headscarf on a red mobility scooter crawls up, indicator on, and parks:
//!   on you. Not straight: back. Forward. Back. The indicator is still on as it drives off.
//! - LV3, SATURN RETURNS (big ring): night opens round the enemy, a gold ring settles on it: it is the planet, and proud of
//!   it. A comet knocks the ring off; that flies out, mows down all who admired it, comes home too wide, and slides down like
//!   a pair of trousers.
//! - LOW, THE LAST GRAIN (every ball): they all sit in the top of an hourglass as big as the picture, and plop through its
//!   neck one by one. They dig themselves out: alive! And the whole glass is turned over.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, Kept, LOW, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, Wants, blob,
    hex, jagged, land, mix, up,
};

use super::parts::{CREAM, Eyes, STEEL, STEEL_LO};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(time_flies).hit(Hit::NONE).cold(),
    lv2: Act::new(parking).hit(BUMPED).cold().marks(tracks).keeps(souvenirs),
    lv3: Act::new(saturn_returns)
        .hit(Hit::NONE)
        .cold()
        .marks(star_chart)
        .keeps(souvenirs),
    low: Act::new(last_grain)
        .hit(Hit::NONE)
        .cold()
        .marks(spilt)
        .keeps(souvenirs)
        .camera(Wants::Foes(2.4), -3.0, -0.5),
    wears: None,
};

/// How its hits look: the show moves the balls itself.
const YEARS: Hit = Hit {
    jolt: 0.0,
    star: 0.0,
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
/// Its moons.
const MOON: Col = hex(0xd2d4de);
const MOON_LO: Col = hex(0x8b8fa4);
/// A comet's tail.
const ICE: Col = hex(0x9ff0ff);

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

/// What age does to a face.
#[derive(Clone, Copy)]
struct OldFace {
    look: P,
    open: f64,
    wide: f64,
    /// How far the brows are up in pain (1), or hang (0).
    pain: f64,
}

/// Old age over the ball that lies at `skin`, `old` of it: the grey; and the face of it ([`old_face`]).
fn aged(fx: &mut Fx, skin: Place, face: P3, r: f64, roll: f64, old: f64, f: OldFace) {
    let mut t = Tool::new(skin);
    t.oval((0.0, 0.0), 1.0, 1.0, GREY).flat().glass(0.74 * old);
    fx.tool(t);
    old_face(fx, face, r, roll, f);
}

/// An old face, `r` big, round `face`: wrinkles, bags, two tired eyes and two bushy brows.
fn old_face(fx: &mut Fx, face: P3, r: f64, roll: f64, f: OldFace) {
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
    brows(fx, page, f.pain);
}

/// Two bushy white brows, a tuft each, over the eyes of the face that `page` is: `pain` 1 is up in the middle.
fn brows(fx: &mut Fx, page: Place, pain: f64) {
    let mut t = Tool::new(page);
    for side in [-1.0, 1.0] {
        let y = 0.52 + 0.14 * pain;
        let tuft = [
            (0.12, -0.02 + 0.2 * pain),
            (0.3, 0.2 + 0.1 * pain),
            (0.52, 0.18),
            (0.74, 0.12 - 0.08 * pain),
            (0.92, -0.12 - 0.14 * pain),
            (0.66, -0.06 - 0.06 * pain),
            (0.36, -0.06 + 0.06 * pain),
        ];
        t.slab(&tuft.map(|p| (side * p.0, y + p.1)), WHITE);
    }
    fx.tool(t);
}

// ---- Time flies: the two hands of a clock, and what they do to one

/// How long the two hands are from the middle of the ball that is their hub, and how far out its twelve ticks stand.
const MINUTES: f64 = 3.25;
const HOURS: f64 = 2.3;
const TICKS: (f64, f64) = (3.4, 3.95);

/// The outline of a clock hand from its hub to its point at `long`, `wide` at its belly and `g` fatter all round.
fn hand_line(long: f64, wide: f64, g: f64) -> Vec<P> {
    let half = [
        (0.0, 0.42 * wide),
        (0.5 * long, 0.62 * wide),
        (0.72 * long, wide),
        (0.86 * long, 0.62 * wide),
        (long, 0.03),
    ];
    let side = |s: f64| move |&(x, y): &P| (x + if x + 0.01 > long { 2.2 * g } else { 0.0 }, s * (y + g));
    let mut out: Vec<P> = half.iter().map(side(1.0)).collect();
    out.extend(half.iter().rev().map(side(-1.0)));
    out
}

/// The two hands round the hub at `at`, `k` big: the long one points at `minute`, the short one at `hour`. (On their way
/// from ball to ball a knob of gold is their hub.)
fn hands(fx: &mut Fx, at: P3, hour: f64, minute: f64, k: f64, knob: bool) {
    if k < 0.05 {
        return;
    }
    for (way, long, wide, dh) in [(hour, HOURS, 0.42, 0.0), (minute, MINUTES, 0.27, 0.1)] {
        let mut t = Tool::new(Place::along((at.0, at.1, at.2 + dh), way).scaled(k, k));
        t.slab(&hand_line(long, wide, 0.13), GOLD)
            .slab(&hand_line(long, wide, 0.0), NIGHT)
            .flat();
        fx.tool(t);
    }
    if knob {
        let mut t = Tool::new(Place::facing((at.0, at.1, at.2 + 0.2), 0.0));
        t.dot((0.0, 0.0), 0.62 * k, GOLD).dot((0.0, 0.0), 0.3 * k, NIGHT).flat();
        fx.tool(t);
    }
}

/// The twelve ticks of the clock round `c`: each jumps up as the long hand passes it for the first time (`swept` is how far
/// that has gone round), and all of them are `k` big; every third one is a big one.
fn dial(fx: &mut Fx, c: P, swept: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::page(LOW));
    for i in 0..12 {
        let u = f64::from(i) / 12.0;
        let k = k * pop(seg(swept, u, u + 0.08));
        if k < 0.05 {
            continue;
        }
        let way = NOON + TAU * u;
        let big = if i % 3 == 0 { 1.0 } else { 0.0 };
        let mid = 0.5 * (TICKS.0 + TICKS.1);
        let long = (0.5 * (TICKS.1 - TICKS.0) + 0.1 * big) * k;
        let wide = (0.13 + 0.07 * big) * k;
        let line = [(-long, -wide), (long, -wide), (long, wide), (-long, wide)];
        t.slab(&line.map(|p| off(polar(c, way, mid), way, p.0, p.1)), GOLD);
    }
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

/// The night the long hand draws after it, painted on the page round `c`: dark behind the hand at `way`, thinner and thinner
/// towards its tail, a moon and three stars in it; `a` how much of it there is.
fn quarter(fx: &mut Fx, c: P, way: f64, a: f64) {
    if a <= 0.02 {
        return;
    }
    const PARTS: i32 = 7;
    let wide = 0.62 * PI;
    let r = 4.25;
    let mut pen = fx.light();
    for i in 0..PARTS {
        let (u0, u1) = (f64::from(i) / f64::from(PARTS), f64::from(i + 1) / f64::from(PARTS));
        let on = |u: f64| way - wide * u;
        let mut pts: Vec<P> = vec![c];
        pts.extend((0..=4).map(|j| polar(c, on(lerp(u0, u1, f64::from(j) / 4.0)), r)));
        pen.poly(&pts, NIGHT, a * (0.95 - 0.8 * u0 * u0));
    }
    // the moon, a sickle; and three stars
    let m = polar(c, way - 0.24 * PI, 2.55);
    let sickle: Vec<P> = (0..=12)
        .map(|i| polar(m, -PI / 2.0 + PI * f64::from(i) / 12.0, 0.62))
        .chain((0..=12).map(|i| {
            let p = polar((0.0, 0.0), PI / 2.0 - PI * f64::from(i) / 12.0, 0.62);
            (m.0 + 0.42 * p.0, m.1 + p.1)
        }))
        .collect();
    pen.poly(&sickle, GOLD_HI, a);
    for (u, d, k) in [(0.12, 1.8, 0.28), (0.36, 2.9, 0.32), (0.46, 1.9, 0.26)] {
        pen.poly(&four_points(polar(c, way - u * PI, d), k), CREAM, a);
    }
}

/// When the hands are round the enemy, and where noon is.
const ROUND: f64 = -2.0;
const NOON: f64 = -PI / 2.0;

/// How far the long hand has gone round the enemy at the beat `b`: a round a beat, each off with a jerk and home on the beat.
fn rounds(b: f64) -> f64 {
    let v = seg(b, ROUND, 0.0) * 2.0;
    let n = v.floor().min(1.0);
    n + eio(seg(v - n, 0.04, 0.98))
}

/// The way of the hands, the same for all three: the shooter is a clock, and goes tick, tock; they fly end over end to the
/// enemy, and it is the clock: twice round; and they are gone as soon as the years have passed.
fn the_clock(fx: &mut Fx, s: &Strike, v: &Struck) {
    let dir = s.dir();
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
    // (eight o'clock as they come, and an hour a round: ten, as every clock in a shop window)
    let eight = NOON + TAU * 8.0 / 12.0;
    if s.b < left {
        let step = |b: f64| pop(s.on(b, b + 0.22));
        let minute = NOON + TAU * (step(-3.5) + step(-3.0) - 2.0) / 12.0;
        let out = pop(s.on(-4.0, -3.7));
        hands(fx, up(s.me, LOW), eight, minute, 0.92 * out, false);
    } else if s.b < ROUND {
        let u = s.on(left, ROUND);
        let at = along(s.me, v.at, eio(u));
        let spin = dir * TAU * eio(u);
        hands(
            fx,
            up(at, lerp(LOW, MID + 0.8, bump(u).min(0.5) * 2.0) + 1.6 * bump(u)),
            eight + spin,
            NOON + spin,
            1.0,
            true,
        );
    } else {
        let gone = rounds(s.b);
        let minute = NOON + TAU * gone;
        // the night goes with the years
        let a = eo(s.on(ROUND, ROUND + 0.3)) * (1.0 - s.on(0.15, 0.5));
        quarter(fx, v.at, minute, a);
        let k = 1.0 - ei(s.on(0.22, 0.5));
        dial(fx, v.at, gone, k);
        let tock = 0.07 * ring(s.now, 7.0, 0.3);
        hands(fx, up(v.at, LOW), eight + TAU * gone / 12.0, minute + tock, k, false);
    }
}

fn time_flies(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    let v = Struck::by(s);
    match s.nth % 3 {
        0 => the_coin(fx, s, &v),
        1 => one_summer(fx, s, &v),
        _ => halloween(fx, s, &v),
    }
    the_clock(fx, s, &v);
    // (what strikes it is time: no star beside the ball)
    for b in &s.blows {
        land(fx, s, b, &YEARS);
    }
}

/// The blow of the bill: on two and a half.
const BILL: f64 = 2.5;

/// A gold coin with a star on it, its middle at `at`, `r` big and rolled by `roll`: `tall` 1 stands on its edge, face to us,
/// less lies down flat.
fn coin(fx: &mut Fx, at: P3, r: f64, roll: f64, tall: f64) {
    if r < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.0));
    let thick = 0.3 * r * (1.0 - tall) + 0.05 * r;
    let (rx, ry) = (r, r * tall);
    t.oval((0.0, -thick), rx, ry, GOLD_LO)
        .bar(-rx, -thick, rx, 0.0, GOLD_LO)
        .oval((0.0, 0.0), rx, ry, GOLD_HI)
        .flat()
        .oval((0.0, 0.0), 0.86 * rx, 0.86 * ry, GOLD_LO)
        .flat()
        .oval((0.0, 0.0), 0.76 * rx, 0.76 * ry, GOLD)
        .flat();
    let star: Vec<P> = (0..10)
        .map(|i| {
            let a = PI / 2.0 - roll + PI * f64::from(i) / 5.0;
            let d = if i % 2 == 0 { 0.6 } else { 0.27 };
            (d * rx * cos(a), d * ry * sin(a))
        })
        .collect();
    t.slab(&star, GOLD_HI).flat();
    fx.tool(t);
}

/// A star of light that flashes up on something shiny at `at`, `age` seconds ago.
fn glint(fx: &mut Fx, at: P3, r: f64, age: f64) {
    let k = bump(seg(age, 0.0, 0.32));
    if k > 0.05 {
        let mut t = Tool::new(Place::facing(at, 0.8 * age));
        t.slab(&four_points((0.0, 0.0), r * k), WHITE).flat();
        fx.tool(t);
    }
}

/// How big the coin is, and where it lies: before the one it tempts.
const COIN: f64 = 0.85;
const LIES: P = (-2.75, 1.3);
/// When it starts to bend down for it.
const BENDS: f64 = 1.9;
/// Slippers: their felt, and their fluffy lining.
const FELT: Col = hex(0xc2375e);
const FLUFF: Col = hex(0xfff0dc);

/// The first time: grey, wrinkled, stooped. A gold coin rolls up. It bends down for it; and there goes its back.
fn the_coin(fx: &mut Fx, s: &Strike, v: &Struck) {
    let dir = s.dir();
    let c = v.at;
    let ends = eio(s.on(3.95, 4.35));
    let early = v.gone.is_some_and(|g| g < 1.0);
    // (where nobody is left it comes a little nearer)
    let coin_at = (c.0 + (LIES.0 + 0.4 * f64::from(early)) * dir, c.1 + LIES.1);
    // the coin: up it rolls, lies down, and gets up again and goes (where nobody is left it waits a little, standing)
    let (goes, away) = if early { (1.5, 2.3) } else { (3.0, 4.0) };
    if s.b > 0.55 && s.b < away {
        let comes = eo(s.on(0.55, 1.0));
        let leaves = s.on(goes, away);
        let x = 5.2 * (1.0 - comes) + 9.0 * leaves * (0.4 + 0.6 * leaves);
        let lies = if early {
            0.0
        } else {
            let falls = pop(s.on(1.0, 1.2));
            falls * (1.0 - eo(s.on(goes - 0.2, goes)))
        };
        let tall = 1.0 - 0.5 * lies;
        let rocks = if early { 0.16 * sin(TAU * s.b) * comes } else { 0.0 };
        let at = (coin_at.0 - dir * x, coin_at.1 + COIN * (0.5 - tall) + 0.3);
        coin(fx, up(at, LOW + 0.2), COIN, -dir * x / COIN + rocks, tall);
        for b in [1.0, 1.5, 2.0] {
            let shine = (at.0 + 0.45 * COIN, at.1 - 0.6 * COIN * tall);
            glint(fx, up(shine, MID + 1.0), 0.6, s.since(b - 0.05));
        }
    }
    if let Some(ball) = v.there(s.b).filter(|_| s.b > -0.02) {
        let look_at = |head: P| {
            let a = angle(head, coin_at);
            (cos(a), -sin(a))
        };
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
        // it stands on two short legs from now on, in slippers
        let stands = pop(seg(s.now, 0.0, 0.18)) * (1.0 - seg(ends, 0.0, 0.5));
        let feet = (c.0 + 0.1 * dir, c.1 + 1.46);
        slippers(fx, feet, dir, stands);
        if s.b >= BENDS - SOON && ends < 0.5 {
            fx.pose(
                ball,
                Pose {
                    size: 0.02,
                    ..Pose::REST
                },
            );
            // down it goes, creak by creak
            let creaks = s.on(BENDS, 2.4) * 4.0;
            let bend = ((creaks.floor() + pop(seg(creaks.fract(), 0.0, 0.5))) / 4.0).min(1.0);
            let look = if s.b < 3.0 {
                (-0.7 * dir, -0.7)
            } else if s.b < 3.45 {
                // there it goes
                (-dir, 0.1)
            } else {
                (0.0, 0.0)
            };
            // (it cracks a hair early, so that it is seen on the beat itself)
            let since = s.since(BILL) + 0.05;
            let shakes = if since > 0.0 {
                0.14 * fade(since, 0.45) * cos(60.0 * s.t)
            } else {
                0.0
            };
            Hunched {
                at: (c.0 + 0.1 * dir + shakes, c.1 - 0.02 - 0.36 * stands),
                dir,
                k: 1.0 - 0.6 * ends,
                bend,
                since,
                look,
                blinks: bump(s.on(3.62, 3.78)),
                side: 1 - s.side,
                glass: v.glass,
            }
            .draw(fx);
            return;
        }
        let old = 1.0 - ends;
        let stoop = 0.2;
        // its long side runs from its hump down to its nose
        let long = if dir > 0.0 { PI - stoop } else { stoop };
        let totter = 0.05 * sin(9.0 * s.t) * old;
        let p = Pose {
            off: (-dir * 0.12 + totter, 0.1 - 0.44 * stands),
            squash: -0.15,
            size: 0.97,
            way: long + PI / 2.0,
            roll: -dir * 16.0,
            ..Pose::REST
        };
        let p = Pose {
            way: long + PI / 2.0,
            ..between(&p, &Pose::REST, seg(ends, 0.5, 1.0))
        };
        fx.pose(ball, p);
        if ends > 0.0 {
            return;
        }
        let head = polar((c.0 + p.off.0, c.1 + p.off.1), long, 0.34);
        let sees = s.b > 0.8 && !(1.5..1.88).contains(&s.b);
        let wakes = s.on(1.02, 1.12);
        let f = OldFace {
            look: if sees { look_at(head) } else { (0.0, 0.0) },
            open: lerp(0.5, 0.85, wakes) * (1.0 - bump(s.on(1.62, 1.8))),
            wide: 1.0 + 0.12 * wakes,
            pain: 0.3 + 0.35 * bump(s.on(1.0, 1.4)),
        };
        aged(fx, on_glass(c, &p), up(head, MID + 0.4), 0.8, -dir * 0.12, old, f);
    } else if s.b >= 0.0 && early {
        // for a third of a beat it is seen, as old as the hills; then it falls to dust. All that is left of it are two
        // eyebrows: they go up for the coin, and after it they hang
        let foot = (c.0, c.1 + 0.6);
        let falls = ei(s.on(0.34, 0.56));
        if s.b < 0.34 {
            let skin = up((c.0, c.1 - 0.2), MID + 0.6);
            slippers(fx, (c.0 + 0.1 * dir, c.1 + 1.42), dir, 1.0);
            fx.ghost(1 - s.side, skin, 0.98, 1.0);
            let f = OldFace {
                look: (0.0, 0.0),
                open: 0.72,
                wide: 1.05,
                pain: 0.4,
            };
            aged(fx, Place::facing(skin, 0.0), skin, 0.86, -0.1 * dir, 1.0, f);
        } else if falls < 1.0 {
            let mut t = Tool::new(Place::facing(
                up((c.0, lerp(c.1 - 0.2, foot.1 - 0.2, falls)), MID + 0.6),
                0.0,
            ));
            t.slab(
                &blob((0.0, 0.0), 1.0, 0.12, s.seed)
                    .iter()
                    .map(|p| (p.0 * (1.0 + 0.4 * falls), p.1 * (1.0 - 0.7 * falls)))
                    .collect::<Vec<P>>(),
                hex(0xb4b0c0),
            );
            fx.tool(t);
        }
        let k = pop(s.on(0.46, 0.75)) * (1.0 - ends);
        heap_of_dust(fx, foot, 1.2 * k);
        if s.b >= 0.56 {
            let lifts = 0.4 * bump(s.on(0.95, 1.5)) - 0.05;
            let page = Place::facing(up((foot.0 - 0.06 * dir, foot.1 + 0.2 - lifts), MID + 0.2), 0.0).scaled(k, k);
            brows(fx, page, 0.35 + 0.5 * s.on(1.5, 1.8));
        }
        for i in (0..5u64).filter(|_| s.b >= 0.34) {
            let u = s.on(0.34, 1.3);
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
}

/// `pts`, a closed outline that runs against the clock on a page whose `y` goes up, `g` fatter all round.
fn fat(pts: &[P], g: f64) -> Vec<P> {
    let n = pts.len();
    (0..n)
        .map(|i| {
            let (a, b, c) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let (d0, d1) = (angle(a, b), angle(b, c));
            let half = 0.5 * (d1 - d0);
            let way = turn(d0, d1, 0.5) - PI / 2.0;
            polar(b, way, g / cos(half).abs().max(0.6))
        })
        .collect()
}

/// Two short legs in slippers on the ground at `at`, their toes to what is before them; `k` of them has come out.
fn slippers(fx: &mut Fx, at: P, dir: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let page = Place::facing(up(at, LOW + 0.4), 0.0).scaled(dir * k, k);
    let mut t = Tool::new(page);
    // (the far one a little higher and farther on)
    for (x, y) in [(-0.78, 0.14), (0.62, 0.0)] {
        t.taper(
            &[(x - 0.02, y + 1.0), (x + 0.12, y + 0.7), (x + 0.1, y + 0.3)],
            0.24 * k,
            0.2 * k,
            mix(GREY, WHITE, 0.45),
        );
        let shoe = [
            (0.4, -0.06),
            (0.46, 0.2),
            (0.32, 0.36),
            (-0.1, 0.36),
            (-0.4, 0.4),
            (-0.68, 0.24),
            (-0.7, -0.06),
        ];
        let shoe: Vec<P> = smooth(&shoe, 3).iter().map(|p| (x + p.0, y + p.1)).collect();
        t.slab(&shoe, FELT)
            .taper(&[(x - 0.1, y + 0.4), (x + 0.36, y + 0.4)], 0.14 * k, 0.14 * k, FLUFF);
    }
    fx.tool(t);
}

/// An old ball that bends down: its head goes forward and down, and its back is one big round hump. Till its back goes.
struct Hunched {
    /// The middle of the ball it was.
    at: P,
    dir: f64,
    k: f64,
    /// How far down it has got.
    bend: f64,
    /// Seconds since its back went, below 0 before that.
    since: f64,
    look: P,
    blinks: f64,
    /// Whose instrument it has in it, and what glass.
    side: usize,
    glass: Col,
}

impl Hunched {
    fn draw(&self, fx: &mut Fx) {
        let (dir, k) = (self.dir, self.k);
        let page = Place::facing(up(self.at, MID + 0.2), 0.0).scaled(dir * k, k);
        // against the clock from its seat up its back, over the hump, down its neck and round its head to its belly:
        // as it stood, and as it stands bent double
        const LINE: [(P, P); 15] = [
            ((0.35, -0.98), (0.6, -0.86)),
            ((0.82, -0.72), (1.16, -0.62)),
            ((1.05, -0.15), (1.46, -0.02)),
            ((1.0, 0.45), (1.38, 0.68)),
            ((0.65, 0.88), (0.94, 1.2)),
            ((0.1, 1.05), (0.28, 1.42)),
            ((-0.35, 0.98), (-0.38, 1.22)),
            ((-0.7, 0.76), (-0.86, 0.74)),
            ((-0.96, 0.48), (-1.3, 0.56)),
            ((-1.13, 0.12), (-1.76, 0.2)),
            ((-1.12, -0.28), (-1.86, -0.34)),
            ((-0.92, -0.66), (-1.58, -0.84)),
            ((-0.6, -0.9), (-1.04, -1.0)),
            ((-0.3, -1.0), (-0.52, -0.8)),
            ((0.05, -1.03), (0.02, -0.8)),
        ];
        let mut line: Vec<P> = LINE.iter().map(|&(a, b)| along(a, b, self.bend)).collect();
        line.push(line[0]);
        let mut line = smooth(&line, 4);
        line.pop();
        let skin = mix(self.glass, GREY, 0.74);
        let mut t = Tool::new(page);
        t.slab(&fat(&line, 0.15), self.glass).slab(&line, skin);
        // the light on the glass of its back
        let shine = [(0.62, 0.98), (0.98, 0.72), (1.14, 0.34)].map(|p| along((0.72 * p.0, 0.8 * p.1), p, self.bend));
        t.taper(&shine, 0.05 * k, 0.1 * k, WHITE).flat();
        fx.tool(t);
        let belly = page.point(along((0.36, -0.1), (0.74, 0.12), self.bend));
        fx.instrument(self.side, up(belly, MID + 0.2), 0.74 * k, 0.0);
        // the zigzag, from the top of the hump down into it; it runs in as it cracks
        if self.since > 0.0 {
            let zigzag = [
                (0.18, 1.52),
                (-0.2, 1.16),
                (0.24, 1.02),
                (-0.24, 0.66),
                (0.16, 0.54),
                (-0.12, 0.2),
            ];
            let runs = eo(seg(self.since, 0.0, 0.07));
            let to: Vec<P> = zigzag.iter().map(|&p| along(zigzag[0], p, runs)).collect();
            for (g, col) in [(0.17, WHITE), (0.09, INK)] {
                crease(fx, &page, &to, g, col);
            }
        }
        let hurts = f64::from(self.since > 0.0) * (1.0 - seg(self.since, 0.5, 0.8));
        let face = page.point(along((-0.34, 0.08), (-1.08, -0.2), self.bend));
        old_face(
            fx,
            up(face, MID + 0.4),
            0.8 * k,
            -0.2 * dir * self.bend,
            OldFace {
                look: self.look,
                open: (0.76 + 0.24 * hurts) * (1.0 - self.blinks),
                wide: 1.05 + 0.25 * hurts,
                pain: 0.5 + 0.5 * hurts,
            },
        );
        // and a star of pain, on top of it all
        let k = pop(seg(self.since, 0.0, 0.07)) * (1.0 - seg(self.since, 0.4, 0.5));
        if k > 0.02 {
            let c = page.point((0.2, 1.98));
            let mut t = Tool::new(Place::page(MID + 1.2));
            t.slab(&jagged(c, 0.95 * k, 7, 0.45, 0.16, 0.3, 5), hex(0xffe14a))
                .flat();
            t.slab(&jagged(c, 0.55 * k, 7, 0.45, 0.16, 0.3, 5), WHITE).flat();
            fx.tool(t);
        }
    }
}

/// A little heap of dust, its foot at `at`.
fn heap_of_dust(fx: &mut Fx, at: P, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, LOW + 0.3), 0.0).scaled(k, k));
    let line = [
        (-0.6, -0.2),
        (-1.08, -0.1),
        (-1.1, 0.12),
        (-0.8, 0.36),
        (-0.56, 0.76),
        (-0.2, 1.1),
        (0.08, 1.16),
        (0.32, 0.98),
        (0.56, 0.6),
        (0.88, 0.36),
        (1.12, 0.1),
        (1.06, -0.12),
        (0.6, -0.22),
        (-0.6, -0.2),
    ];
    t.slab(&smooth(&line, 3), hex(0xa9a4b4));
    // the grains of it
    for i in 0..14u64 {
        let y = lerp(-0.05, 0.85, rnd(3, i));
        let x = (0.95 - 0.8 * y) * rnd2(5, i);
        t.oval((x, y), 0.07, 0.06, hex(0x7d788e)).flat();
    }
    for (x, y) in [(-1.45, -0.05), (1.4, 0.0), (1.62, -0.12)] {
        t.dot((x, y), 0.09 * k, hex(0x8c889c));
    }
    fx.tool(t);
}

/// The daisy: its petals and their shade, its stalk and leaves.
const PETAL: Col = hex(0xffffff);
const PETAL_LO: Col = hex(0xc8d4f0);
const LEAF: Col = hex(0x2f9a4a);
const LEAF_LO: Col = hex(0x1c7a4a);
/// How many petals it has, how high its head stands over the mat, and the beat each petal goes on: the first two are
/// looked after; from two on the last one stands alone, and it goes with the bill.
const PETALS: usize = 8;
const STANDS: f64 = 1.25;
const PLUCKED: [f64; PETALS] = [BILL, 1.5, 1.0, 1.25, 1.5, 1.4, 1.15, 1.35];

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
    // (with nobody on it there is less to wait for)
    let early = v.gone.is_some_and(|g| g < 1.0);
    let last = if early { 1.5 } else { BILL };
    let bows = eio(s.on(last + 0.4, last + 0.88));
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
        let off_ = match (i, early) {
            (0, _) => last,
            (_, true) => 0.5 * off_ + 0.45,
            _ => off_,
        };
        let u = s.on(off_, off_ + 0.5 + 0.1 * rnd(s.seed, i as u64));
        if opens <= 0.0 {
            continue;
        }
        let root = polar(head, way, 0.72);
        if u <= 0.0 {
            // the last one trembles as it is held
            let holds = if i == 0 {
                s.on(last - 0.5, last - 0.3) * (1.0 - s.on(last - 0.1, last))
            } else {
                0.0
            };
            petal(fx, up(root, 1.2), way + 0.06 * holds * sin(40.0 * s.t), opens);
            continue;
        }
        // down it sways, and lies there, smaller; every other one is not to be seen for long
        let gone = if i % 2 == 1 {
            ei(s.on(off_ + 0.6, off_ + 0.95))
        } else {
            ei(s.on(3.85, 4.2))
        };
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
            (1.0 - gone) * lerp(0.95, 0.66, u),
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
            } else if s.b < 1.88 {
                (-0.8, 0.2 - 1.0 * s.on(1.5, 1.85))
            } else if s.b < BILL + 0.2 {
                (0.0, 1.0)
            } else {
                (0.0, -0.1)
            };
            let eyes = Eyes {
                open: if s.b < 0.95 { 0.55 } else { 1.0 },
                wide: 1.0 + (0.15 * s.on(1.0, 1.1) + 0.25 * s.on(1.88, 2.0)) * (1.0 - bows),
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

/// The pumpkin: its shell, light, itself and its shade, the line round what is cut out of it; its stalk; where it goes bad;
/// and the light in it.
const PUMPKIN_HI: Col = hex(0xff9a2e);
const PUMPKIN: Col = hex(0xf47a16);
const PUMPKIN_LO: Col = hex(0xcf5310);
const CUT: Col = hex(0x7a2608);
const STALK: Col = hex(0x4f8f34);
const MOULD: Col = hex(0x8fa03a);
const FLAME: Col = hex(0xfff08a);
/// How big the candle in it is.
const CANDLE: f64 = 1.15;
/// How far its middle is over its foot.
const SHELL: f64 = 1.25;

/// A jack-o'-lantern and what time does to it: 0 is fresh, 1 is all of it.
#[derive(Clone, Copy)]
struct Lantern {
    /// Its foot on the page, and which side goes bad first.
    foot: P,
    side: f64,
    k: f64,
    /// The corners of its grin go down; one side sinks in; it sags like a bag; it is a flat heap.
    sulks: f64,
    dent: f64,
    bag: f64,
    flop: f64,
    /// How bright the candle in it is, and the glass of the one it was: the rim, and the light round it.
    lit: f64,
    glass: Col,
}

impl Lantern {
    fn page(&self, h: f64) -> Place {
        Place::facing(up(self.foot, h), 0.0).scaled(self.k, self.k)
    }

    /// Where the point `p` of the fresh shell (its foot is 0, its top 2.5) has sagged to.
    fn sags(&self, p: P) -> P {
        let high = (p.1 / (2.0 * SHELL)).clamp(0.0, 1.2);
        let mut x = p.0;
        // (the bad side: in, where it is thickest)
        if x * self.side > 0.0 {
            x *= 1.0 - 0.42 * self.dent * bump(seg(high, 0.1, 1.0));
        }
        let wide = 1.0 + self.bag * lerp(0.3, -0.2, high) + self.flop * lerp(0.35, 0.3, high);
        let low = 1.0 - 0.34 * self.bag - 0.36 * self.flop;
        (
            x * wide + 0.14 * self.side * self.bag * high,
            p.1 * low - 0.26 * self.dent * self.side * p.0.max(-1.2).min(1.2) * high * 0.5,
        )
    }

    fn all(&self, pts: &[P]) -> Vec<P> {
        pts.iter().map(|&p| self.sags(p)).collect()
    }

    /// One of its ribs from the front, `half` as wide: an egg with a dip at the top.
    fn rib(&self, half: f64, g: f64) -> Vec<P> {
        let line: Vec<P> = (0..32)
            .map(|i| TAU * f64::from(i) / 32.0)
            .map(|a| {
                let (x, y) = (cos(a), sin(a));
                let dip = 0.2 * bump(seg(x, -0.6, 0.6)) * f64::from(y > 0.0) * f64::from(half > 1.2);
                ((half + g) * x, SHELL + (SHELL + g) * y - dip)
            })
            .collect();
        self.all(&line)
    }

    /// Where its top is, on its page.
    fn top(&self) -> P {
        if self.flop >= 1.0 {
            return (0.0, 0.86);
        }
        self.sags((0.0, 2.0 * SHELL - 0.16))
    }

    fn draw(&self, fx: &mut Fx) {
        if self.k < 0.05 {
            return;
        }
        if self.flop >= 1.0 {
            self.heap(fx);
            return;
        }
        let h = MID + 0.3;
        let mut t = Tool::new(self.page(h));
        t.slab(&self.rib(1.72, 0.2), self.glass)
            .slab(&self.rib(1.72, 0.0), PUMPKIN_LO)
            .slab(&self.rib(1.18, 0.0), PUMPKIN)
            .flat()
            .slab(&self.rib(0.5, 0.0), PUMPKIN_HI)
            .flat();
        // light on its shoulder
        let shine: Vec<P> = [(-1.32, 1.7), (-1.05, 2.05), (-0.72, 2.2)].to_vec();
        t.taper(
            &self.all(&shine),
            0.05 * self.k,
            0.09 * self.k,
            mix(PUMPKIN_HI, WHITE, 0.55),
        )
        .flat();
        fx.tool(t);
        let page = self.page(h);
        for half in [0.5, 1.18] {
            for side in [-1.0, 1.0] {
                let line: Vec<P> = (0..=10)
                    .map(|i| -PI / 2.0 + PI * f64::from(i) / 10.0)
                    .map(|a| (side * half * cos(a), SHELL + SHELL * sin(a) * 0.98))
                    .collect();
                crease(fx, &page, &self.all(&line), 0.05 * self.k, CUT);
            }
        }
        if self.dent > 0.03 {
            // where it goes bad
            let c = (1.22 * self.side, 0.98);
            let d = 0.5 * self.dent;
            let mut t = Tool::new(page);
            t.slab(&self.all(&blob(c, d, 0.25, 4)), MOULD)
                .flat()
                .slab(
                    &self.all(&blob((c.0 + 0.05, c.1 - 0.03), 0.5 * d, 0.3, 7)),
                    hex(0x566428),
                )
                .flat();
            fx.tool(t);
        }
        self.face(fx, &page);
    }

    /// All that is left of it when it has flopped: a pumpkin as flat as a cake, its ribs splayed out, its face pressed shut.
    /// (`flop` over 1 is how far it still wobbles.)
    fn heap(&self, fx: &mut Fx) {
        let wobble = self.flop - 1.0;
        let page = self.page(MID + 0.3).scaled(1.0 + 0.4 * wobble, 1.0 - wobble);
        // from its foot at `x` up the seam between two ribs
        let seam = |x: f64| curve((x, 0.04), (1.08 * x, 0.72), (0.24 * x, 0.92), 8);
        // the ribs from one seam to another, against the clock: each bulges at its foot
        let ribs = |xs: &[f64], g: f64| -> Vec<P> {
            let mut line: Vec<P> = Vec::new();
            for w in xs.windows(2) {
                line.extend(
                    (0..5)
                        .map(|i| f64::from(i) / 5.0)
                        .map(|u| (lerp(w[0], w[1], u), 0.04 - 0.2 * bump(u))),
                );
            }
            line.extend(seam(xs[xs.len() - 1]));
            line.extend(seam(xs[0]).into_iter().rev());
            line.pop();
            if g > 0.0 { fat(&line, g) } else { line }
        };
        const EDGES: [f64; 6] = [-2.05, -1.3, -0.46, 0.46, 1.3, 2.05];
        let mut t = Tool::new(page);
        t.slab(&ribs(&EDGES, 0.18), self.glass)
            .slab(&ribs(&EDGES, 0.0), PUMPKIN_LO)
            .slab(&ribs(&EDGES[1..5], 0.0), PUMPKIN)
            .flat()
            .slab(&ribs(&EDGES[2..4], 0.0), PUMPKIN_HI)
            .flat();
        t.slab(&blob((1.72 * self.side, 0.3), 0.22, 0.25, 4), MOULD).flat();
        for side in [-1.0, 1.0] {
            let eye = [(1.22, 0.36), (0.56, 0.5), (0.74, 0.68)];
            t.slab(&eye.map(|p| (side * p.0, p.1)), CUT).flat();
        }
        let grin: Vec<P> = (0..=10)
            .chain((1..10).rev().map(|i| i + 100))
            .map(|i| (i % 100, if i > 100 { 0.09 } else { -0.03 }))
            .map(|(i, high)| {
                let u = f64::from(i) / 5.0 - 1.0;
                let tooth = if i % 2 == 0 { 0.05 } else { -0.05 };
                (1.25 * u, 0.12 + 0.12 * (1.0 - u * u) + high + tooth)
            })
            .collect();
        t.slab(&grin, CUT).flat();
        fx.tool(t);
        for x in &EDGES[1..5] {
            crease(fx, &page, &seam(*x), 0.05 * self.k, CUT);
        }
    }

    /// Its face, cut out of it: two triangles, and a zigzag for a grin. In a heap only slits of it are left.
    fn face(&self, fx: &mut Fx, page: &Place) {
        let slides = 0.3 * self.bag;
        let eye = |side: f64| -> Vec<P> {
            let y = 1.42 - slides * if side == self.side { 1.5 } else { 0.6 };
            let droop = 0.16 * (self.sulks + self.bag) * side;
            // (against the clock, both of them)
            let tri = [(-0.42, 0.0), (0.42, 0.0), (0.1 * side, 0.72)];
            tri.map(|p| (0.72 * side + p.0, y + p.1 - droop * p.0 * 1.2)).to_vec()
        };
        // the grin: how high its middle line is, and how far its two zigzag lips are apart there
        const N: i32 = 10;
        let mid = |u: f64| {
            let grins = 1.02 - 0.52 * (1.0 - u * u);
            let sulks = 0.34 + 0.44 * (1.0 - u * u);
            lerp(grins, sulks, self.sulks) - 0.2 * self.bag
        };
        let lip = |i: i32, side: f64| -> P {
            let u = f64::from(i) / f64::from(N) * 2.0 - 1.0;
            let apart = lerp(0.34, 0.2, self.sulks) * (1.0 - u * u * u * u);
            let tooth = if i % 2 == 0 { 0.1 } else { -0.1 } * (1.0 - u.abs().min(1.0)).min(0.3) * 3.3;
            (1.22 * u, mid(u) + side * apart + tooth)
        };
        let mut mouth: Vec<P> = (0..=N).map(|i| lip(i, -1.0)).collect();
        mouth.extend((1..N).rev().map(|i| lip(i, 1.0)));
        let light = mix(hex(0x5a2408), FLAME, self.lit);
        for shape in [eye(-1.0), eye(1.0), mouth] {
            let mut t = Tool::new(*page);
            t.slab(&self.all(&fat(&shape, 0.14)), CUT)
                .flat()
                .slab(&self.all(&fat(&shape, 0.06)), mix(CUT, self.glass, self.lit))
                .flat()
                .slab(&self.all(&shape), light)
                .flat();
            fx.tool(t);
        }
    }

    /// The light that comes out of it, on the page and in the air.
    fn shines(&self, fx: &mut Fx, t: f64) {
        let k = self.lit * (0.86 + 0.07 * sin(t * 17.0) + 0.07 * sin(t * 26.0 + 1.0));
        let c = (self.foot.0, self.foot.1 - SHELL * self.k);
        fx.pool(c, 3.4, self.glass, 0.7 * k);
        fx.lit(up(c, MID + 2.0), mix(self.glass, FLAME, 0.5), 0.45 * k, 3.4);
    }
}

/// The lid with its stalk, the middle of its cut edge at `at`, tilted by `roll` and `k` big.
fn lid(fx: &mut Fx, at: P3, roll: f64, k: f64, glass: Col) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let cap = [
        (-0.92, 0.1),
        (-0.62, -0.14),
        (-0.32, 0.04),
        (0.0, -0.18),
        (0.32, 0.04),
        (0.62, -0.14),
        (0.92, 0.1),
        (0.7, 0.34),
        (0.3, 0.44),
        (-0.3, 0.44),
        (-0.7, 0.34),
    ];
    t.slab(&fat(&cap, 0.12), glass)
        .slab(&cap, PUMPKIN)
        .slab(
            &[(-0.3, -0.02), (0.0, -0.18), (0.3, -0.02), (0.18, 0.44), (-0.18, 0.44)],
            PUMPKIN_HI,
        )
        .flat()
        .slab(
            &[
                (-0.3, 0.36),
                (0.3, 0.36),
                (0.2, 0.72),
                (0.42, 1.08),
                (0.14, 1.22),
                (-0.12, 0.8),
            ],
            STALK,
        )
        .slab(
            &[(-0.3, 0.36), (-0.06, 0.36), (0.06, 0.8), (-0.12, 0.8)],
            mix(STALK, WHITE, 0.3),
        )
        .flat();
    fx.tool(t);
}

/// A candle, its foot at `at`, `k` big; `burns` how high its flame is, `out` seconds since that went out: a thread of smoke.
fn candle(fx: &mut Fx, at: P3, k: f64, burns: f64, out: f64, t: f64) {
    if k < 0.05 {
        return;
    }
    let mut c = Tool::new(Place::facing(at, 0.0).scaled(k, k));
    c.slab(
        &[
            (-0.24, 0.0),
            (0.24, 0.0),
            (0.24, 0.8),
            (0.1, 0.72),
            (-0.06, 0.84),
            (-0.24, 0.76),
        ],
        CREAM,
    )
    .slab(&[(-0.24, 0.3), (-0.12, 0.34), (-0.1, 0.8), (-0.24, 0.76)], WHITE)
    .flat()
    .taper(&[(0.0, 0.8), (0.02, 1.0)], 0.04 * k, 0.04 * k, INK);
    if burns > 0.05 {
        let sways = 0.07 * sin(t * 13.0);
        for (r, col) in [(1.0, hex(0xff8a1e)), (0.62, FLAME)] {
            let line = [
                (0.0, 0.86),
                (0.2 * r, 1.0),
                (0.22 * r, 1.0 + 0.28 * r * burns),
                (sways, 1.0 + 0.95 * r * burns),
                (-0.22 * r, 1.0 + 0.28 * r * burns),
                (-0.2 * r, 1.0),
                (0.0, 0.86),
            ];
            c.slab(&smooth(&line, 3), col).flat();
        }
    }
    fx.tool(c);
    let tip = (at.0, at.1 - 1.05 * k);
    if burns > 0.05 {
        fx.lit(up((tip.0, tip.1 - 0.3), at.2 + 1.0), FLAME, 0.4 * burns, 2.4);
        fx.glow(up((tip.0, tip.1 - 0.3), at.2), 0.9, FLAME, 0.4 * burns);
    }
    smoke(fx, up(tip, at.2 + 0.1), out);
}

/// A thread of smoke from `at`, `age` seconds after the light went out there: up it goes, and curls, and thins.
fn smoke(fx: &mut Fx, at: P3, age: f64) {
    if age <= 0.0 {
        return;
    }
    let long = 2.1 * eo(seg(age, 0.0, 0.55));
    let thin = 1.0 - seg(age, 0.55, 0.85);
    let line: Vec<(P, f64)> = (0..=14)
        .map(|i| f64::from(i) / 14.0)
        .map(|u| {
            let y = long * u;
            let x = 0.26 * u * sin(3.4 * y - 5.0 * age);
            ((at.0 + x, at.1 - y), lerp(0.07, 0.13, u) * thin)
        })
        .collect();
    if thin > 0.1 {
        fx.pipe(at.2, &line, hex(0xe6e2ee), 0.0);
    }
}

/// The third time: Halloween has come, and it is the finest lantern in the street; and Halloween goes by.
fn halloween(fx: &mut Fx, s: &Strike, v: &Struck) {
    let dir = s.dir();
    let c = v.at;
    let ends = eio(s.on(3.92, 4.35));
    let early = v.gone.is_some_and(|g| g < 1.0);
    // (the lamp goes down for it, and comes up again as it goes bad)
    fx.dim(0.42 * eio(s.on(-2.0, -0.2)) * (1.0 - 0.6 * eio(s.on(1.5, 3.0))) * (1.0 - eio(s.on(3.2, 4.2))));
    if s.b < -SOON {
        return;
    }
    let foot = (c.0, c.1 + 1.12);
    if early {
        nobody_home(fx, s, v, foot, ends);
        return;
    }
    let flop = ei(s.on(BILL - 0.14, BILL - SOON));
    let peeps = pop(s.on(2.95, 3.2)) * (1.0 - ends);
    let me = Lantern {
        foot,
        side: -dir,
        k: (1.0 + 0.08 * bump(seg(s.now, 0.0, 0.3))) * (1.0 - ends),
        sulks: eio(s.on(0.85, 1.05)),
        dent: eio(s.on(1.35, 1.6)),
        bag: eio(s.on(1.85, 2.1)),
        flop: flop + 0.3 * f64::from(flop >= 1.0) * fade(s.since(BILL), 0.4),
        lit: (1.0 - 0.3 * s.on(0.8, 1.6) - 0.3 * s.on(1.8, 2.1)) * (1.0 - s.on(BILL - 0.05, BILL + 0.1)),
        glass: v.glass,
    };
    me.shines(fx, s.t);
    let there = v.there(s.b);
    if let Some(ball) = there {
        // what is left of the ball: later on, its head
        let size = lerp(0.02, 0.86, seg(peeps, 0.0, 0.3)).max(ends);
        let rise = lerp(0.75, 0.02, peeps) * (1.0 - ends);
        fx.pose(
            ball,
            Pose {
                off: (0.0, rise),
                size: if peeps > 0.0 || ends > 0.0 { size } else { 0.02 },
                ..Pose::REST
            },
        );
    }
    if s.b >= BILL - SOON {
        // the candle that was in it: it hops as the shell comes down round it, and burns on, for nobody has told it
        let hops = 0.4 * bump(seg(s.since(BILL), 0.0, 0.2));
        let puffed = s.since(3.44);
        candle(
            fx,
            up((c.0 + 1.55 * dir, foot.1 - 0.45 - hops), MID + 0.25),
            CANDLE * (1.0 - ends),
            f64::from(puffed < 0.0),
            puffed,
            s.t,
        );
    }
    me.draw(fx);
    let top = me.page(MID).point(me.top());
    let slips = -me.side * 0.1 * me.dent + me.side * 0.22 * me.bag * (1.0 - flop);
    let bounce = 0.7 * bump(seg(s.since(BILL), 0.0, 0.22));
    let head = (c.0, c.1 + lerp(0.75, 0.02, peeps));
    let hat = if there.is_some() && peeps > 0.0 {
        along(top, (head.0 + 0.08 * dir, head.1 - 0.62), seg(peeps, 0.0, 0.5))
    } else {
        // (with nobody under it, it only hops)
        (top.0, top.1 - 0.5 * bump(s.on(2.95, 3.3)))
    };
    let k = 1.0 - ends;
    lid(
        fx,
        up((hat.0 + slips, hat.1 - bounce + 0.12), MID + 0.6),
        1.1 * slips + 0.16 * dir * peeps + 0.14 * ring(s.since(BILL + 0.2), 4.0, 0.4),
        k,
        v.glass,
    );
    if peeps > 0.6 && there.is_some() && ends < 0.2 {
        let look = if s.b < 3.3 { (0.0, 0.0) } else { (dir, 0.25) };
        Eyes {
            open: 1.0 - bump(s.on(3.24, 3.34)),
            wide: 1.12,
            ..Eyes::to(look, mix(v.glass, INK, 0.35))
        }
        .draw(fx, up((head.0, head.1 - 0.02), MID + 0.35), 0.86, 0.0);
    }
    let flat = s.since(BILL);
    dust(fx, foot, 2.2, flat, s.seed + 61);
    fly(fx, s, (c.0 + 1.0 * me.side, c.1 - 0.2 + 0.6 * me.bag));
}

/// A little fly, that has found something at `c`: round it, and round, and off as it flops.
fn fly(fx: &mut Fx, s: &Strike, c: P) {
    let comes = eo(s.on(1.3, 1.6));
    let goes = ei(s.on(BILL, 3.1));
    if comes <= 0.0 || goes >= 1.0 {
        return;
    }
    let v = TAU * 0.75 * s.b;
    let round = (0.95 * cos(v), 0.55 * sin(2.0 * v));
    let from = (3.0 * (1.0 - comes) + 4.0 * goes) * -s.dir();
    let at = (
        c.0 + round.0 + from,
        c.1 - 0.75 + round.1 - 3.0 * (1.0 - comes) - 5.0 * goes,
    );
    let flaps = 0.5 + 0.5 * sin(s.t * 80.0);
    let mut t = Tool::new(Place::facing(up(at, MID + 1.6), 0.3 * cos(v)));
    for side in [-1.0, 1.0] {
        let wing = [
            (0.0, 0.05),
            (0.42 * side, 0.2 + 0.25 * flaps),
            (0.3 * side, 0.02 + 0.1 * flaps),
        ];
        t.slab(&wing, hex(0xe8f4ff));
    }
    t.oval((0.0, 0.0), 0.15, 0.2, hex(0x3a3350));
    fx.tool(t);
}

/// Halloween with nobody at home: the shell flies to pieces, the candle stands there, down comes the lid, over it; and it
/// goes out.
fn nobody_home(fx: &mut Fx, s: &Strike, v: &Struck, foot: P, ends: f64) {
    let k = 1.0 - ends;
    let whole = s.age <= 0.0;
    if whole {
        let me = Lantern {
            foot,
            side: -s.dir(),
            k: 1.0 + 0.1 * seg(s.now, 0.0, 0.12),
            sulks: 0.0,
            dent: 0.0,
            bag: 0.0,
            flop: 0.0,
            lit: 1.0,
            glass: v.glass,
        };
        me.shines(fx, s.t);
        me.draw(fx);
        let top = me.page(MID).point(me.top());
        lid(fx, up((top.0, top.1 + 0.12), MID + 0.6), 0.0, 1.0, v.glass);
        return;
    }
    // pieces of the shell, each a slice with its rind; they lie there
    for i in 0..6u64 {
        let a = TAU * (i as f64 + 0.3 * rnd2(s.seed, 80 + i)) / 6.0 + 0.4;
        let u = seg(s.age, 0.0, 0.5 + 0.15 * rnd(s.seed, 90 + i));
        let at = polar((foot.0, foot.1 - 0.9), a, 0.8 + 2.1 * eo(u));
        let turn_ = a + 5.0 * rnd2(s.seed, 100 + i) * eo(u);
        let mut t = Tool::new(Place::facing(up(at, lerp(0.3, 0.3 + 3.0, bump(u))), turn_).scaled(0.9 * k, 0.9 * k));
        let slice = [(-0.75, 0.1), (-0.2, -0.32), (0.4, -0.3), (0.78, 0.12), (0.1, 0.34)];
        t.slab(&slice, PUMPKIN)
            .slab(&[(-0.75, 0.1), (0.1, 0.34), (0.78, 0.12), (0.1, 0.12)], PUMPKIN_HI)
            .flat();
        fx.tool(t);
    }
    // the lid: thrown up, it turns over twice, and sits down on the candle, for a hat; and on one and a half it is too heavy
    let u = s.on(0.05, 0.95);
    let sat = s.since(0.95);
    let puffed = s.since(1.5);
    let squat = ei(s.on(1.4, 1.5));
    let rest = lerp(foot.1 - 1.72, foot.1 - 0.22, squat);
    let at = (
        foot.0 + 0.5 * sin(PI * u),
        lerp(foot.1 - 2.4 - 1.5 * bump(eo(u)), rest, ei(u)) - 0.16 * bump(seg(sat, 0.0, 0.2)),
    );
    if puffed < 0.0 {
        fx.pool(foot, 2.6, FLAME, 0.8);
        let burns = lerp(1.0, 0.6, ei(s.on(0.8, 0.95)));
        candle(fx, up(foot, MID), CANDLE, burns, 0.0, s.t);
    }
    lid(
        fx,
        up(at, MID + 0.5),
        2.0 * TAU * eo(u) + 0.2 * ring(sat, 3.0, 0.5) + 0.2 * ring(puffed, 4.0, 0.4),
        1.25 * k,
        v.glass,
    );
    dust(fx, foot, 1.7, puffed, s.seed + 62);
    for x in [-1.0, 1.0] {
        smoke(fx, up((foot.0 + 1.0 * x, foot.1 - 0.15), MID + 0.6), puffed - 0.03 * x);
    }
}

// ---- PARKING: an old ball in a headscarf, a red mobility scooter, and a place that is just big enough

/// The scooter's paint and its shade, its black, its lamp; the headscarf and its dots; and what is for dinner.
const RED: Col = hex(0xe03040);
const RED_LO: Col = hex(0x9c1c34);
const BLACK: Col = hex(0x2a2634);
const ORANGE: Col = hex(0xff8a12);
const SCARF_DOT: Col = hex(0x1f4fd8);
const LEEK: Col = hex(0x3fa84e);
/// How far its wheels stand from its middle and how big they are, on its own page; how big it is; and how far they stand
/// apart then.
const AXLE: f64 = 1.5;
const WHEEL: f64 = 0.78;
const SMALL: f64 = 0.74;
const WHEELS: f64 = AXLE * SMALL;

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
        for x in [-AXLE, AXLE] {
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
        // the indicator: a small lamp, and three short rays as it is lit
        let lamp = page.point((-2.32, 1.5));
        let mut t = Tool::new(Place::facing(up(lamp, h), 0.0));
        t.dot((0.0, 0.0), 0.3 * k, if self.lit { ORANGE } else { hex(0x8a4a18) });
        if self.lit {
            t.flat().dot((0.0, 0.0), 0.14 * k, hex(0xffe08a)).flat();
        }
        fx.tool(t);
        if self.lit {
            for i in [-1.0, 0.0, 1.0] {
                let a = PI + 0.7 * i;
                let a = if self.dir < 0.0 { PI - a } else { a };
                let ray = [
                    (polar(lamp, a, 0.52 * k), 0.085 * k),
                    (polar(lamp, a, 0.92 * k), 0.085 * k),
                ];
                fx.pipe(h, &ray, ORANGE, 0.0);
            }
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
    // (round she goes on the spot, and off you by three and a half)
    let turns = eio(s.on(3.12, 3.36));
    let drives = s.on(3.16, 4.3);
    let off_ = drives * (0.55 + 0.45 * drives);
    let come = s.on(-4.0, -0.55);
    // (a little below you, so that all of her is in the picture; and up on to you as on to a kerb)
    let climbs = s.on(-0.95, -0.03);
    let deep = 3.1_f64.min(s.page.1 - 0.3 - ground).max(0.0);
    let below = deep * eio(s.on(-3.6, -2.4)) * (1.0 - eio(climbs));
    let slope = (sin(start) * far * (1.0 - come)).max(below);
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
    let roll = -dir * ((front - rear) / (2.0 * WHEELS) + 0.24 * bump(climbs) * f64::from(below > 0.0));
    if let Some(ball) = alive {
        let (_, p0) = under_wheel(line - WHEELS, times);
        let (_, p1) = under_wheel(line + WHEELS, times);
        let press = p0.max(p1) * (1.0 - s.on(3.2, 3.4));
        flattened(fx, s, ball, c, press, times, line);
    }
    let lit = match gone {
        // (a nod, and the indicator goes out)
        Some(g) if s.b >= g + 1.5 => false,
        _ => ticks(s.b),
    };
    let k = SMALL * eo(s.on(-4.0, -3.75)) * (1.0 - s.on(4.1, 4.45));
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
        rolls: line / (WHEEL * SMALL),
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

/// The night round the planet at `c`: `open` of it, a pale edge, and a dozen stars; on every beat another four of them
/// flare up.
fn sky(fx: &mut Fx, s: &Strike, c: P, open: f64) {
    if open < 0.03 {
        return;
    }
    let r = SKY * open;
    let mut pen = fx.light();
    pen.disc(c, r + 0.12, NIGHT_HI, 1.0).disc(c, r, NIGHT, 1.0);
    for i in 0..13u64 {
        let a = TAU * (i as f64 * 0.382 + 0.06 * rnd2(s.seed, i));
        let d = 1.7 + 2.5 * rnd(s.seed, 20 + i);
        let mine = (s.b + SOON).floor() as i64 + i as i64;
        let flares = f64::from(mine.rem_euclid(3) == 0) * fade(s.since(s.b.floor()), 0.8 * s.beat);
        let k = [0.2, 0.34, 0.24, 0.3][i as usize % 4] * (1.0 + 0.75 * flares);
        if d * open + k < r {
            pen.poly(&four_points(polar(c, a, d * open), k * open), CREAM, 1.0);
        }
    }
}

/// A small grey moon, `r` big round `at`, with its craters; the `i`th has them elsewhere.
fn moon(fx: &mut Fx, at: P3, r: f64, i: i32) {
    if r < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 2.2 * f64::from(i)).scaled(r, r));
    t.oval((0.0, 0.0), 1.0, 1.0, MOON);
    for (x, y, d) in [(-0.34, 0.3, 0.32), (0.42, -0.06, 0.24), (-0.16, -0.5, 0.2)] {
        t.oval((x, y), d, 0.9 * d, MOON_LO).flat();
    }
    fx.tool(t);
}

/// Its two moons, `k` big, round and round: they pass behind it and before it.
fn moons(fx: &mut Fx, s: &Strike, c: P, tilt: f64, k: f64) {
    for i in 0..2 {
        let a = 1.15 * PI * 0.5 * (s.b + 4.0) + PI * f64::from(i);
        let p = off(c, tilt, 3.75 * cos(a), 1.55 * sin(a));
        let h = if sin(a) > 0.0 { MID + 1.2 } else { LOW - 0.1 };
        moon(fx, up(p, h), 0.44 * k, i);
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
    sky(fx, s, c, open);
    let tilt = SITS.2 * dir;
    moons(fx, s, c, tilt, pop(s.on(-2.7, -2.3)) * (1.0 - ei(s.on(3.8, 4.2))));
    the_ring(fx, s, c, tilt, gone);
    comet(fx, s, c, tilt);
    for b in &s.blows {
        // (the star of the first is where the comet comes from)
        let way = if b.slot == 0 && b.kind == HitKind::Own {
            angle(s.me, c)
        } else {
            b.way
        };
        land(fx, s, &Blow { way, ..*b }, &RINGED);
    }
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

/// What knocks the ring off: a comet out of the shooter, its tail of ice behind it; it hits the ring where that is nearest,
/// and is in pieces.
fn comet(fx: &mut Fx, s: &Strike, c: P, tilt: f64) {
    let (rx, ry, _) = SITS;
    let from = angle(c, s.me);
    // (where the way to the shooter crosses the ring, but never on the planet itself)
    let (x, y) = (cos(from - tilt) / rx, sin(from - tilt) / ry);
    let to = polar(c, from, (1.0 / (x * x + y * y).sqrt()).max(1.3) + 0.3);
    if s.now >= 0.0 {
        fx.star(up(to, MID + 1.2), 1.1, ICE, s.now, s.seed + 94);
    }
    if s.age > 0.0 {
        fx.chips(up(to, MID + 1.0), Some(from), s.age, 0.6, 9, 6.0, ICE, s.seed + 95);
    }
    let left = -1.5;
    if s.b < left || s.age > 0.0 {
        return;
    }
    let u = s.on(left, 0.0);
    let at = along(s.me, to, u * (0.6 + 0.4 * u));
    let k = pop(seg(u, 0.0, 0.12));
    let way = from + PI;
    // its tail waves; the tip of each strand is somewhere behind it
    let mut t = Tool::new(Place::along(up(at, MID + 1.4), way).scaled(k, k));
    let w = |i: f64| 0.16 * sin(s.t * 21.0 + 2.0 * i);
    t.slab(
        &[
            (0.2, 0.44),
            (-0.9, 0.5 + 0.4 * w(0.0)),
            (-2.0, 0.66 + w(0.0)),
            (-1.35, 0.24),
            (-2.9, 0.06 + w(1.0)),
            (-1.4, -0.2),
            (-2.1, -0.6 + w(2.0)),
            (-0.9, -0.48 + 0.4 * w(2.0)),
            (0.2, -0.44),
        ],
        ICE,
    )
    .slab(
        &[
            (0.1, 0.26),
            (-1.0, 0.2),
            (-1.9, 0.05 + 0.6 * w(1.0)),
            (-1.0, -0.18),
            (0.1, -0.26),
        ],
        WHITE,
    )
    .flat()
    .oval((0.1, 0.0), 0.5, 0.5, ICE)
    .oval((0.16, 0.0), 0.38, 0.38, WHITE)
    .flat();
    fx.tool(t);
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
    let back = (0.78, 1.25);
    if s.b < back.0 {
        // it lets go: wider and flatter, and out of the picture
        let u = s.on(0.0, 0.5);
        let r = lerp(rx, far, ei(u).max(0.6 * u)) + 9.0 * s.on(0.5, 0.78);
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
            // (it slips a little, and hangs on; and down it goes)
            (0.22 * eo(s.on(2.5, 2.62)) + 0.78 * ei(s.on(2.76, 3.0)), 3.0)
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

/// The planet itself: proud; a top; proud again; and then without.
fn planet(fx: &mut Fx, s: &Strike, v: &Struck, tilt: f64) {
    let Some(ball) = v.there(s.b) else {
        // all it had on hangs there a while longer, and follows the ring
        if s.b > 0.3 && v.ball.is_some() {
            let falls = ei(s.on(1.85, 2.15));
            let at = (v.at.0 + 0.1 * sin(PI * s.b), v.at.1 + 1.3 * falls);
            let k = 1.14 * pop(s.on(0.3, 0.5)) * (1.0 - s.on(3.8, 4.1));
            let page = Place::facing(up(at, MID + 0.3), 0.1 * sin(PI * s.b)).scaled(k, k * (1.0 - 0.45 * falls));
            shorts(fx, page, 1.0);
        }
        return;
    };
    let dir = s.dir();
    let c = v.at;
    let is_one = eio(s.on(-2.6, -2.0)) * (1.0 - eio(s.on(3.9, 4.3)));
    let proud = pop(s.on(-2.0, -1.6)) * (1.0 - s.on(0.0, 0.1));
    let spins = s.on(0.0, 1.0);
    let whirl = 360.0 * 3.0 * eo(spins);
    let dizzy = 0.1 * bump(s.on(0.8, 1.2)) * sin(TAU * 2.0 * s.b);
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
    if s.b < -2.0 || (0.02..0.85).contains(&s.b) || s.b > 4.0 {
        return;
    }
    // proud; where is it? There it comes; proud again; it slips; it looks down at it; and at us
    if s.b > 2.8 {
        let k = 1.0 + 0.14 * is_one;
        let page = Place::facing(up((c.0, c.1), MID + 0.3), 0.0).scaled(k, k);
        shorts(fx, page, seg(s.b, 2.8, 3.0) * (1.0 - s.on(3.95, 4.15)));
    }
    let (sees, open, wide) = if s.b < -0.02 {
        // (it does not have to look at anybody)
        ((0.55 * dir, 0.55), 0.55, 1.0)
    } else if s.b < 1.12 {
        ((0.0, -1.0), 1.0, 1.2)
    } else if s.b < 1.5 {
        ((0.6 * dir, -0.6), 1.0, 1.1)
    } else if s.b < 2.5 {
        ((0.55 * dir, 0.55), 0.55, 1.0)
    } else if s.b < 3.4 {
        ((0.0, -1.0), 1.0, 1.25)
    } else {
        ((0.0, 0.0), 1.0 - bump(s.on(3.62, 3.78)), 1.25)
    };
    Eyes {
        open,
        wide,
        ..Eyes::to(sees, mix(v.glass, INK, 0.35))
    }
    .draw(
        fx,
        up((c.0 + dizzy, c.1 - 0.12 * proud - 0.12), MID + 0.35),
        1.1,
        0.5 * tilt * is_one,
    );
}

/// What a planet has on under its ring: white shorts with pink hearts, on the ball whose page `page` is; `shown` of them, from
/// the belt down.
fn shorts(fx: &mut Fx, page: Place, shown: f64) {
    if shown < 0.05 {
        return;
    }
    const BELT: f64 = -0.24;
    let down = |p: P| (p.0, BELT + (p.1 - BELT) * shown);
    let rim = |a: f64| (1.03 * cos(a), 1.03 * sin(a));
    let mut line: Vec<P> = vec![(0.0, -0.66), (0.1, -0.98)];
    line.extend((0..=6).map(|i| rim(lerp(-1.32, -0.235, f64::from(i) / 6.0))));
    let other: Vec<P> = line.iter().skip(1).rev().map(|p| (-p.0, p.1)).collect();
    line.extend(other);
    let line: Vec<P> = line.into_iter().map(down).collect();
    let mut t = Tool::new(page);
    t.slab(&line, WHITE);
    let heart = [
        (0.0, -0.16),
        (0.16, 0.02),
        (0.13, 0.12),
        (0.05, 0.13),
        (0.0, 0.07),
        (-0.05, 0.13),
        (-0.13, 0.12),
        (-0.16, 0.02),
    ];
    for c in [
        (-0.62, -0.5),
        (-0.2, -0.5),
        (0.24, -0.5),
        (0.66, -0.48),
        (-0.4, -0.8),
        (0.42, -0.8),
    ] {
        t.slab(&heart.map(|p| down((c.0 + p.0, c.1 + p.1))), hex(0xff4f8a))
            .flat();
    }
    t.slab(
        &[
            down((-1.0, BELT - 0.06)),
            down((1.0, BELT - 0.06)),
            (0.98, BELT + 0.06),
            (-0.98, BELT + 0.06),
        ],
        hex(0xff4f8a),
    )
    .flat();
    fx.tool(t);
}

// ---- THE LAST GRAIN: an hourglass, and everybody in it

/// Its wood, its glass, its sand with the light on it and its shade.
const WOOD: Col = hex(0x9a5230);
const WOOD_HI: Col = hex(0xd9935a);
const PANE: Col = hex(0xd4f8ff);
const SAND: Col = hex(0xf0c468);
const SAND_HI: Col = hex(0xfff0c0);
const SAND_LO: Col = hex(0xc08a3c);
/// How far its two floors lie from its neck, on its own page; and how big that is: the whole of it is in the picture.
const FLOOR: f64 = 4.15;
const GLASS: f64 = 0.86;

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
    /// Whether it goes on at another place of the page from then on, on its mat.
    knocked: bool,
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

/// How high the heap is when it has all run down, and how high over the heap one sits that has dug itself out.
const HEAPED: f64 = 2.3;
const ON_TOP: f64 = 0.55;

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
                knocked: s.blows.iter().any(|b| b.ball == f.ball && b.knocked),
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
    let page = |h: f64| Place::facing(up(neck, h), tilt).scaled(up_ * GLASS, up_ * GLASS);
    // the sand: it sinks as they slide; it stops at the cork; it runs; and all of it is down there, over them
    let slid = 0.5 * eio(s.on(-3.2, -2.6)) + 0.5 * eio(s.on(-2.4, -2.0));
    let runs = eio(s.on(0.1, last + 1.1));
    let level = |runs: f64| lerp(3.1 - 0.75 * slid, 0.0, runs);
    let heap = |runs: f64| 0.15 + (HEAPED - 0.15) * runs;
    // (since the last of them went, where all of them did)
    let since = s.b - all.iter().filter_map(|g| g.gone).fold(0.0, f64::max);
    let sand = if nobody {
        // what was left of them trickles down like all the rest
        let had = eio(seg(s.b - since, 0.1, last + 1.1));
        let trickles = eio(seg(since, 0.15, 1.15));
        Sand {
            level: level(had) * (1.0 - trickles),
            heap: lerp(heap(had), ALL_OF_IT, trickles),
            hangs: 0.0,
            runs: seg(since, 0.1, 0.25) * (1.0 - seg(since, 1.1, 1.25)),
            hollow: 1.4,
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
            level: level(runs),
            heap: heap(runs),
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
        let there = g.gone.is_none_or(|b| s.b + SOON < b);
        if there || !g.knocked {
            fx.no_mat(g.ball);
        }
        if there {
            in_the_glass(fx, s, g, i, &own(MID), &sand, neck, up_, turned);
        }
    }
    // before them: the sand's near side, the grain, the light on the glass, the wood
    // (with none of them left to lie in it, all of it lies low: so the shadows on it are short)
    let near = if nobody { LOW + 0.2 } else { MID };
    sand.draw(fx, own(near), true);
    if nobody {
        // all that is left is sand, and what no neck could stop; and one last grain
        buried(fx, 1 - s.side, since, &page(near), &sand);
        very_last(fx, since, &page(MID), &sand);
    } else {
        the_grain(fx, s, &page(MID));
    }
    let shine = own(MID);
    for (x, y0, y1) in [(-3.0, 2.1, 3.7), (-3.0, -3.7, -2.1)] {
        let line = [(x + 0.55, y0), (x + 0.1, 0.5 * (y0 + y1)), (x + 0.22, y1)];
        crease(fx, &shine, &line, 0.13, WHITE);
    }
    let mut t = Tool::new(page(MID));
    for x in [-4.05, 4.05] {
        t.taper(&[(x, -FLOOR), (x, FLOOR)], 0.2 * up_ * GLASS, 0.2 * up_ * GLASS, WOOD);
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
                (neck.0 + GLASS * x, neck.1 + GLASS * 4.8),
                1.1,
                s.since(b),
                s.seed + seed + if x > 0.0 { 1 } else { 0 },
            );
        }
    }
    if let Some(b) = s.blows.iter().find(|b| b.slot == 0 && b.kind == HitKind::Own) {
        // (its star is round the one it strikes, who hangs under the neck by then)
        let at = page(MID).point((0.0, -0.72));
        land(fx, s, &Blow { at, rim: at, ..*b }, &SANDED);
    }
    // plop: grains spray out under the neck, each time
    for (i, g) in all.iter().enumerate() {
        let age = s.since(g.plop);
        if (0.0..0.7).contains(&age) {
            let mut t = Tool::new(page(MID));
            for j in 0..10u64 {
                let side = rnd2(s.seed + i as u64, j);
                let u = age / 0.55;
                let y = -0.9 - 1.2 * rnd(s.seed, 40 + j) * u - 3.2 * u * u;
                if u < 1.0 && y > sand.top(0.0) {
                    t.dot((1.9 * side * u, y), 0.11 * up_, SAND).flat();
                }
            }
            fx.tool(t);
            let u = seg(s.now - g.plop * s.beat, 0.0, 0.3);
            for x in [-1.0, 1.0] {
                fx.arc3(
                    up(neck, MID + 0.6),
                    GLASS * lerp(1.2, 2.2, u),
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
fn in_the_glass(
    fx: &mut Fx,
    s: &Strike,
    g: &Grain,
    i: usize,
    page: &Place,
    sand: &Sand,
    neck: P,
    up_: f64,
    turned: f64,
) {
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
        let was = (-lies.0, FLOOR - HEAPED - ON_TOP);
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
        // two eyes come out of the heap; it digs itself out; and it hops
        let late = 0.12 * i as f64;
        let peeps = pop(seg(v, 0.6, 0.85));
        let digs = pop(s.on(1.75 + late, 2.0 + late)) * seg(v, 0.85, 0.9);
        let hops = 0.6 * (bump(s.on(2.5, 2.7)) + 0.8 * bump(s.on(2.7, 2.9)));
        let top = sand.top(lies.0);
        let p = along(p, (lies.0, top + 0.12), peeps);
        let p = along(p, (lies.0, top + ON_TOP), digs);
        (p.0, p.1 + hops)
    };
    let to = page.point(at);
    // in from its mat as the glass comes, and back as it goes
    let away = eio(s.on(-4.0, -3.55)) * (1.0 - eio(s.on(3.9, 4.35)));
    let p = along(g.home, to, away);
    let arc = 1.6 * bump(away) * f64::from(away < 1.0);
    let size = lerp(1.0, 0.94 * GLASS, away);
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
    let buried = (0.42..0.6).contains(&v);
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
    } else if s.b < 1.95 {
        // is it over? Left; right
        (
            if (2.0 * (s.b + SOON)).floor() % 2.0 == 0.0 {
                -1.0
            } else {
                1.0
            },
            0.1,
        )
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

/// The one white grain: out of nowhere, down, and tock, on the cork's head on the beat before the one; off that it hops into
/// the sand beside.
fn the_grain(fx: &mut Fx, s: &Strike, page: &Place) {
    if !(-1.6..0.3).contains(&s.b) {
        return;
    }
    let u = s.on(-1.6, -1.0);
    let v = s.on(-1.0, -0.65);
    // (and it goes with the sand)
    let sinks = s.on(0.05, 0.3);
    let at = (
        0.1 + 1.55 * v - 0.6 * sinks,
        lerp(FLOOR - 0.2, 2.2, ei(u).max(0.3 * u)) + 0.6 * bump(v) - 0.72 * v * v - 0.8 * sinks,
    );
    let mut t = Tool::new(*page);
    t.dot(at, 0.24 * (1.0 - sinks), WHITE).flat();
    fx.tool(t);
}

/// How high the heap is with all of them in it too; where on it the instrument sticks, from its top; and how far askew.
const ALL_OF_IT: f64 = 3.4;
const STICKS: P = (0.1, -0.5);
const ASKEW: f64 = 0.8;
/// When the last grain of all falls on it, beats after the last of them went.
const PLIP: f64 = 1.5;

/// Nobody left, `since` beats ago: what they were runs down as sand; and their instrument, side `side`'s, drops into the heap
/// and sticks out of it, askew.
fn buried(fx: &mut Fx, side: usize, since: f64, page: &Place, sand: &Sand) {
    let u = seg(since, 0.45, 0.85);
    if u <= 0.0 {
        return;
    }
    let rests = (STICKS.0, sand.top(0.0) + STICKS.1);
    let at = along((0.0, -0.4), rests, ei(u));
    let nods = 0.16 * ring(since - 0.85, 2.5, 0.35) * f64::from(since > 0.85)
        + 0.12 * ring(since - PLIP, 3.0, 0.4) * f64::from(since > PLIP);
    let r = 2.0 * GLASS * seg(since, 0.45, 0.6);
    fx.instrument(side, up(page.point(at), 0.0), r, ASKEW + 2.2 * (1.0 - u) + nods);
    // the sand it is stuck in, before its lower half
    let covers = eio(seg(since, 0.7, 1.0));
    if covers > 0.05 {
        let drift = [
            (-1.6, -1.6, 0.1),
            (-0.9, -1.46, 0.42),
            (0.0, -1.5, 0.42),
            (0.9, -1.46, 0.42),
            (1.6, -1.6, 0.1),
        ]
        .map(|(x, y, w)| (page.point((x, sand.top(0.0) + y)), w * covers));
        fx.band(page.at.2, drift.to_vec(), SAND, 0.0, false, 1.0);
    }
}

/// And one last grain comes after it: plip, on its upper end, and off that into the sand.
fn very_last(fx: &mut Fx, since: f64, page: &Place, sand: &Sand) {
    let top = sand.top(0.0) + STICKS.1;
    let (falls, hops) = (seg(since, 1.1, PLIP), seg(since, PLIP, PLIP + 0.45));
    if falls <= 0.0 || hops >= 1.0 {
        return;
    }
    let x = 0.0;
    let head = top + 1.05;
    let at = if hops <= 0.0 {
        (x, lerp(2.4, head, falls * falls))
    } else {
        let to = 1.5;
        (
            lerp(x, to, hops),
            lerp(head, sand.top(to), hops * hops) + 1.1 * bump(hops),
        )
    };
    let mut t = Tool::new(*page);
    t.dot(at, 0.19, SAND).flat();
    fx.tool(t);
    // plip
    let k = bump(seg(since, PLIP - 0.02, PLIP + 0.3));
    if k > 0.1 {
        let c = page.point((x, head));
        for a in [-2.4, -1.57, -0.74] {
            let ray = [(polar(c, a, 0.35), 0.06), (polar(c, a, 0.35 + 0.4 * k), 0.06)];
            fx.pipe(page.at.2, &ray, WHITE, 0.0);
        }
    }
}

// ---- what stays

/// What the balls keep: the print of a tyre across the glass; a moon that has not noticed; and a little sand on one shoulder.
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
                moon(fx, up(p, h), 0.3 * k, 0);
            }
            Some(Level::Low) => {
                let page = Place::facing(up(w.at, h), w.roll).scaled(w.size * k, w.size * k);
                // (a drift of it, as it blew over one shoulder)
                let drift = [
                    (0.2, 0.98),
                    (0.44, 0.86),
                    (0.7, 0.72),
                    (0.95, 0.34),
                    (0.76, 0.5),
                    (0.5, 0.62),
                    (0.3, 0.8),
                ];
                let mut t = Tool::new(page);
                t.slab(&drift, SAND).flat();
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
