//! TRUMPET's show ([`Show`]): THE ROYAL TREATMENT, as in Boxing. It is a herald with a white ostrich feather, and it
//! honours its enemy; every honour flattens it, and the enemy keeps them all to the end of the match ([`honours`]): the
//! grander it looks, the nearer it is to its end. The herald bows before it has looked whether it hit.
//!
//! - Ordinary, Red carpet (straight, plain hit, on the one and on 1.5), each time another honour, by count: (1) the
//!   carpet is a roll as heavy as a steamroller; it is kicked off, unrolls over the page and right over the enemy, and the
//!   rug is pulled from under it. (2) The enemy is christened like a ship: a champagne bottle, well shaken, bursts on it;
//!   the cork goes up to our noses and on 1.5 comes down on its head, and then it has the hiccups. (3) A medal whirled like
//!   a hammer: GONG; it hangs round the enemy's neck and is far too heavy: down it goes, and nearly gets up. Every time a
//!   glove pins a small medal on what is left, and that stays.
//! - LV2, KNIGHTY KNIGHT (freeze): on a tasselled cushion it is knighted with a sword as long as the lane: ting, one
//!   shoulder, ting, the other, and for the third the sword is too heavy: BONK. It sleeps in its new helmet until it has
//!   missed its turn, snoring a feather up and down.
//! - LV3, GUARD OF HONOR (3 shots, on 0, 0.5 and 2): guards that are all bearskin hat line the carpet. The pair at the
//!   enemy's end bats it down the way, the pair at the other end bats it back; it is home and breathes out, and there comes
//!   the big glove. All the hats jump (under each is a smaller one), and one comes down on the enemy.
//! - LOW, IF THE CROWN FITS (crash, on 0, 1, 1.5 and 3): the shadow of a crown looks for the enemy, and a crown four times
//!   too big comes down round it. Two giant gloves hammer it smaller, bonk, bonk, a rest, BONK: it fits.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    turn,
};
use bf_picture::page::strike::{
    Act, Col, Fx, HIGH, Hit, HitKind, INK, Kept, LOW, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, Wear, Worn,
    blob, colour, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(red_carpet).marks(nothing).hit(SOFT).cold().keeps(honours),
    lv2: Act::new(knighty_knight).marks(nothing).hit(BONK).cold().keeps(honours),
    lv3: Act::new(guard_of_honor)
        .marks(nothing)
        .hit(BATTED)
        .cold()
        .keeps(honours),
    low: Act::new(crown_fits).marks(dent).hit(CLANG).cold().keeps(honours),
    wears: Some(asleep),
};

/// A roll of carpet is soft: dust, and no sparks.
const SOFT: Hit = Hit {
    star: 0.55,
    light: 0.6,
    ..Hit::FULL
};
/// Flat steel on a glass head.
const BONK: Hit = Hit {
    star: 0.8,
    light: 0.7,
    dust: 0.4,
    ..Hit::FULL
};
/// The struck ball is on its way through the guards: its star is where it is, not on its mat.
const BATTED: Hit = Hit {
    light: 0.3,
    ..Hit::NONE
};
/// The crown is the star.
const CLANG: Hit = Hit {
    star: 0.0,
    light: 0.7,
    dust: 0.6,
    ..Hit::FULL
};

/// Crimson, gold, white with its lilac shade, steel, a bearskin: as in Boxing.
const RED: Col = hex(0xce182c);
const RED_LO: Col = hex(0x840a22);
const RED_HI: Col = hex(0xf04a54);
const GOLD: Col = hex(0xffce36);
const GOLD_HI: Col = hex(0xfff0a0);
const GOLD_LO: Col = hex(0xc87c1a);
const LINEN: Col = hex(0xfaf6ec);
const LILAC: Col = hex(0xc6bedf);
const SEAM: Col = hex(0x8c86ac);
const STEEL: Col = hex(0xc4d2e8);
const STEEL_HI: Col = hex(0xf6faff);
const STEEL_LO: Col = hex(0x7d8cb2);
const FUR: Col = hex(0x342c4e);
const SHEEN: Col = hex(0x70669c);
const COAT: Col = hex(0xe02238);
const SAPPHIRE: Col = hex(0x2868f0);
const DUSTY: Col = hex(0xe2d6ce);

/// Nothing stays on the page: what stays, stays on the enemy.
fn nothing(_: &mut Fx, _: &Strike) {}

// ---- the way to the enemy

/// The lane from the herald to the ball it honours: x along it, y toward the top of the screen.
struct Lane {
    me: P,
    /// Where the enemy stands, and how far off that is.
    c: P,
    long: f64,
    way: f64,
    /// Whether the top of the screen is to the left of the way (1) or to its right (-1).
    side: f64,
}

impl Lane {
    fn of(s: &Strike) -> Lane {
        let c = s.blows.first().map_or(s.to, |b| b.at);
        let way = if dist(s.me, c) > 0.1 { angle(s.me, c) } else { s.way };
        Lane {
            me: s.me,
            c,
            long: dist(s.me, c),
            way,
            side: if cos(way) >= 0.0 { 1.0 } else { -1.0 },
        }
    }

    /// The page point `x` along the lane from the herald and `y` above it.
    fn at(&self, x: f64, y: f64) -> P {
        off(self.me, self.way, x, -self.side * y)
    }

    /// The same, `x` counted from the enemy.
    fn by(&self, x: f64, y: f64) -> P {
        self.at(self.long + x, y)
    }
}

/// Whether the ball it honours pops of it: the first one struck, and nobody whom a splash hits.
fn bursts(s: &Strike) -> bool {
    (s.blows.first()).is_some_and(|first| s.blows.iter().any(|b| b.ball == first.ball && b.popped))
}

/// The beat on which the ball it honours goes, if this turn takes it.
fn goes(s: &Strike) -> Option<f64> {
    let first = s.blows.first()?;
    let b = s.blows.iter().find(|b| b.ball == first.ball && b.popped)?;
    Some(b.slot as f64 / 2.0)
}

// ---- the herald

/// The herald at its place: its feather, how it is bowed (0 to 1), how far it is pushed along its lane and pressed.
struct Herald {
    bow: f64,
    push: f64,
    press: f64,
}

/// Its feather on its ball, and the ball itself as `h` has it. The feather is there with its first beat and goes with the
/// turn.
fn herald(fx: &mut Fx, s: &Strike, l: &Lane, h: &Herald) {
    let d = s.dir();
    let out = pop(s.on(-4.0, -3.7));
    let at = off(s.me, l.way, h.push + 0.55 * h.bow, 0.0);
    let at = (at.0, at.1 + 0.25 * h.bow);
    fx.pose(
        s.who,
        Pose {
            off: (at.0 - s.me.0, at.1 - s.me.1),
            roll: 58.0 * d * h.bow,
            squash: -0.16 * h.press - 0.1 * h.bow,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    // (it swings after the ball it sits on)
    let swing = 0.1 * sin(3.4 * s.t) + 0.5 * h.press - 0.7 * h.push;
    feather(fx, up(at, MID + 0.6), d, 1.35 * h.bow, swing, out);
}

/// The ostrich feather on the ball at `at`, which looks to `d`: `nod` how far it has tipped forward with the ball, `swing`
/// how far its end swings after it, `k` its size.
fn feather(fx: &mut Fx, at: P3, d: f64, nod: f64, swing: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, nod * d).scaled(k * d, k));
    // its shaft, and how wide it is there: up from the clasp, back, and its heavy end droops
    const SHAFT: [(P, f64); 8] = [
        ((0.0, 1.0), 0.12),
        ((-0.06, 1.5), 0.42),
        ((-0.3, 1.98), 0.6),
        ((-0.76, 2.34), 0.68),
        ((-1.32, 2.42), 0.68),
        ((-1.8, 2.12), 0.62),
        ((-2.02, 1.62), 0.5),
        ((-1.94, 1.2), 0.3),
    ];
    let spine: Vec<(P, f64)> = (SHAFT.iter().enumerate())
        .map(|(i, &((x, y), w))| {
            let u = i as f64 / 7.0;
            ((x + 0.2 * swing * u, y + 0.6 * swing * u * u), w)
        })
        .collect();
    // down one side of it: its barbs are long and soft and lie back toward its end
    let edge = |side: f64, wide: f64| -> Vec<P> {
        (0..=21)
            .map(|i| {
                let v = f64::from(i) / 3.0;
                let j = (v as usize).min(6);
                let (p, q) = (spine[j], spine[j + 1]);
                let m = along(p.0, q.0, v - j as f64);
                let (long, back) = [(0.62, -0.04), (0.86, 0.06), (1.0, 0.2)][i as usize % 3];
                off(
                    m,
                    angle(p.0, q.0),
                    back * wide,
                    side * wide * long * lerp(p.1, q.1, v - j as f64),
                )
            })
            .collect()
    };
    let end = spine[7].0;
    let mut all = edge(1.0, 1.0);
    all.extend([
        (end.0 + 0.16, end.1 - 0.34),
        (end.0 - 0.04, end.1 - 0.42),
        (end.0 - 0.2, end.1 - 0.26),
    ]);
    all.extend(edge(-1.0, 1.0).into_iter().rev());
    t.slab(&all, LINEN);
    // the shade under its bow
    let mut low = edge(1.0, 0.88);
    low.extend(edge(1.0, 0.34).into_iter().rev());
    t.slab(&low, LILAC).flat();
    let shaft: Vec<P> = spine.iter().map(|&(p, _)| p).collect();
    t.taper(&shaft, 0.05, 0.03, SEAM).flat();
    // its clasp
    t.dot((0.0, 1.0), 0.3, GOLD);
    t.dot((0.0, 1.0), 0.17, RED).flat();
    fx.tool(t);
}

/// A white glove closed to a fist at `at`, `r` balls from its middle to its knuckles, which look toward `way`; behind it its
/// crimson cuff and, `rod` balls long, the gold rod of the valve it is on.
fn glove(fx: &mut Fx, at: P3, way: f64, r: f64, rod: f64) {
    if r < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way).scaled(r, r));
    if rod > 0.0 {
        t.rod((-1.5 - rod / r, 0.0), (-1.4, 0.0), 0.26, GOLD).metal();
    }
    glove_in(&mut t);
    fx.tool(t);
}

fn glove_in(t: &mut Tool) {
    t.bar(-1.72, -0.66, -0.86, 0.66, RED);
    t.bar(-1.72, -0.72, -1.48, 0.72, GOLD);
    t.slab(
        &[
            (-0.95, -0.72),
            (-0.6, -0.95),
            (0.55, -0.95),
            (0.92, -0.72),
            (1.02, -0.2),
            (1.02, 0.35),
            (0.9, 0.75),
            (0.55, 0.95),
            (-0.6, 0.95),
            (-0.95, 0.72),
        ],
        LINEN,
    );
    t.slab(
        &[
            (-0.9, -0.7),
            (-0.6, -0.92),
            (0.55, -0.92),
            (0.9, -0.7),
            (0.94, -0.42),
            (-0.92, -0.42),
        ],
        LILAC,
    )
    .flat();
    for y in [-0.42, 0.02, 0.46] {
        t.rod((0.3, y), (0.96, y), 0.055, SEAM).flat();
    }
    t.oval((-0.1, 0.66), 0.6, 0.36, LINEN);
}

// ---- the carpet

/// Half its width, and its roll's: how thick that is as it drops and as it lands on the enemy.
const HALF: f64 = 1.3;
const THICK: (f64, f64) = (1.45, 1.12);
/// How high it lies: over the mats, under the balls.
const FLOOR: f64 = 0.2;

/// The carpet rolled up: `r` thick, `half` to each side, its middle at `at`; it rolls toward `way` and has rolled `turn`
/// radians. One sees into its lower end, where its layers are.
fn roll(fx: &mut Fx, at: P3, way: f64, r: f64, half: f64, turn: f64) {
    if r < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way));
    t.bar(-r, -half, r, half, RED);
    t.bar(-r, -half, -0.5 * r, half, RED_LO).flat();
    t.bar(0.18 * r, -half, 0.52 * r, half, RED_HI).flat();
    // its gold edges, and the diamonds that go round with it
    for y in [-half + 0.24, half - 0.24] {
        t.bar(-r, y - 0.09, r, y + 0.09, GOLD).flat();
    }
    for i in 0..4 {
        let a = turn + TAU * f64::from(i) / 4.0;
        let near = cos(a);
        if near > 0.1 {
            let (x, w, h) = (r * sin(a), 0.3 * r * near, 0.42 * half);
            t.slab(&[(x - w, 0.0), (x, h), (x + w, 0.0), (x, -h)], GOLD).flat();
        }
    }
    // its lower end: white and crimson, layer in layer, turning
    let end = (0.0, -half);
    t.oval(end, r, 0.46 * r, LINEN);
    for (k, col) in [(0.8, RED), (0.6, LINEN), (0.42, RED), (0.22, LINEN)] {
        let c = (0.1 * r * k * cos(turn), -half - 0.05 * r * k * sin(turn));
        t.oval(c, k * r, 0.46 * k * r, col).flat();
    }
    fx.tool(t);
}

/// The carpet as it lies on the lane `l` from `x0` to `x1` (counted from the herald), `half` to each side, pulled `slid`
/// along; `wave` how high it is thrown up as it is pulled.
fn strip(fx: &mut Fx, l: &Lane, (x0, x1): (f64, f64), half: f64, slid: f64, wave: f64, t: f64) {
    if x1 - x0 < 0.1 {
        return;
    }
    let n = ((x1 - x0) / 0.35).ceil().max(2.0) as u32;
    let xs: Vec<f64> = (0..=n).map(|i| lerp(x0, x1, f64::from(i) / f64::from(n))).collect();
    let sway = |x: f64| wave * 0.34 * sin(1.9 * x + 30.0 * t);
    let cut = |a: f64, b: f64| -> Vec<P> {
        (xs.iter().map(|&x| l.at(x, a + sway(x))))
            .chain(xs.iter().rev().map(|&x| l.at(x, b + sway(x))))
            .collect()
    };
    let mut c = Tool::new(Place::page(FLOOR));
    // its fringes
    for (x, on) in [(x0, -1.0), (x1, 1.0)] {
        for i in 0..7 {
            let y = half * (f64::from(i) - 3.0) / 3.4 + sway(x);
            let w = 0.1 * half;
            c.slab(
                &[
                    l.at(x, y - w),
                    l.at(x + 0.3 * on, y - w),
                    l.at(x + 0.3 * on, y + w),
                    l.at(x, y + w),
                ],
                LINEN,
            );
        }
    }
    c.slab(&cut(half, -half), RED);
    for y in [half - 0.24, -half + 0.24] {
        c.slab(&cut(y + 0.09, y - 0.09), GOLD).flat();
    }
    // its diamonds are fast to it
    let every = 1.7;
    let first = ((x0 - slid) / every).ceil() as i32;
    for i in first..=((x1 - slid) / every).floor() as i32 {
        let x = f64::from(i) * every + slid;
        if x < x0 + 0.35 || x > x1 - 0.35 {
            continue;
        }
        let h = 0.42 * half;
        c.slab(
            &[
                l.at(x - 0.36, sway(x)),
                l.at(x, h + sway(x)),
                l.at(x + 0.36, sway(x)),
                l.at(x, -h + sway(x)),
            ],
            GOLD,
        )
        .flat();
    }
    // the folds that run through it as it is pulled
    if wave > 0.05 {
        let mut x = x0 + (30.0 * t / 1.9).rem_euclid(3.3);
        while x < x1 - 0.5 {
            for (a, b, col) in [(0.0, 0.42, RED_HI), (0.42, 0.95, RED_LO)] {
                let (p, q) = (x + a, (x + b).min(x1));
                let y = |x: f64, y: f64| l.at(x, y * half + sway(x));
                c.slab(
                    &[y(p, 1.0), y(q, 1.0), y(q, -1.0), y(p, -1.0)],
                    mix(RED, col, wave.min(1.0)),
                )
                .flat();
            }
            x += 3.3;
        }
    }
    fx.tool(c);
}

// ---- Red carpet

/// Where the roll drops, balls before the herald; when the rug is pulled and when the enemy comes down again, and when
/// the medal is on it, beats.
const DROPS: f64 = 3.0;
const YANK: f64 = 1.0;
const LANDS: f64 = 1.5;
const PINS: f64 = 2.5;

/// Each time another honour, by count: the carpet, a bottle to christen the enemy with, a medal far too heavy for it.
fn red_carpet(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let l = Lane::of(s);
    match s.nth % 3 {
        0 => rolled_out(fx, s, &l),
        1 => christened(fx, s, &l),
        _ => weighed_down(fx, s, &l),
    }
    pins(fx, s, &l);
}

/// It bows to the roll, and kicks it.
fn rolled_out(fx: &mut Fx, s: &Strike, l: &Lane) {
    let kicks = fade(s.since(-2.0), 0.3);
    let bow = eio(s.on(-3.3, -2.95)) * (1.0 - eio(s.on(-2.5, -2.15)));
    herald(
        fx,
        s,
        l,
        &Herald {
            bow,
            push: 0.35 * kicks,
            press: 0.8 * fade(s.since(-4.0), 0.25),
        },
    );
    if (-2.35..-1.2).contains(&s.b) {
        let out = pop(s.on(-2.12, -1.98)) * (1.0 - eio(s.on(-1.75, -1.35)));
        let x = lerp(0.6, DROPS - 1.9, out);
        glove(fx, up(l.at(x, -0.1), MID + 0.4), l.way, 0.72 * out.min(1.0), x);
        fx.star(up(l.at(DROPS - 1.2, 0.0), MID + 0.5), 0.9, GOLD, s.since(-2.0), s.seed);
    }
    pulled(fx, s, l);
}

/// How the roll comes: where it is (balls from the herald), how thick, how far it has rolled; before the kick it drops and
/// lies there.
fn comes(fx: &mut Fx, s: &Strike, l: &Lane, thick: (f64, f64), half: f64) {
    let u = s.on(-2.0, 0.0);
    let far = l.long - 1.0 - thick.1;
    let x = lerp(DROPS, far, 0.3 * u + 0.7 * u * u);
    let r = lerp(thick.0, thick.1, u);
    let falls = ei(s.on(-4.35, -4.0));
    let lands = s.since(-4.0);
    let squash = 0.16 * ring(lands, 5.0, 0.3);
    if u > 0.0 {
        strip(fx, l, (1.5, x), half, 0.0, 0.0, 0.0);
        // it raises dust to both sides, and the page shakes under it
        for i in 0..4u64 {
            let own = (3.0 * s.since(-2.0) + i as f64 / 4.0).fract();
            let y = (half + 0.5 + 0.7 * own) * if i % 2 == 0 { 1.0 } else { -1.0 };
            fx.puff(
                up(l.at(x - 0.4 - 1.4 * own, y), 0.4),
                0.5 * half,
                DUSTY,
                own,
                s.seed + i,
            );
        }
        fx.streaks(up(l.at(x - r, 0.0), 1.4), l.way, 2.6, 0.9 * half, WHITE, 0.7 * u);
    } else {
        fx.dust(l.at(DROPS, 0.0), 2.0 * half, seg(lands, 0.0, 0.5), s.seed);
    }
    let h = 1.0 + 6.0 * (1.0 - falls);
    roll(
        fx,
        up(l.at(x, 0.0), h),
        l.way,
        r * (1.0 - squash),
        half * (1.0 + squash),
        (x - DROPS) / r,
    );
}

/// The enemy as flat as a pancake lying on its back, `k` of it.
fn pancake(k: f64) -> Pose {
    Pose {
        squash: -0.5 * k,
        size: 1.0 + 0.22 * k,
        way: PI / 2.0,
        ..Pose::REST
    }
}

/// The roll goes right over the enemy; the rug goes from under it.
fn pulled(fx: &mut Fx, s: &Strike, l: &Lane) {
    if s.age <= 0.0 {
        comes(fx, s, l, THICK, HALF);
        return;
    }
    // over it, and it runs out behind
    let over = s.on(0.0, 0.42);
    let x = lerp(l.long - 1.0 - THICK.1, l.long + 2.6, over);
    let r = THICK.1 * (1.0 - 0.75 * over);
    let gone = s.on(YANK, YANK + 0.75);
    let slid = -(l.long + 6.0) * ei(gone);
    let end = (l.long + 2.6).min(x);
    if gone < 1.0 {
        strip(
            fx,
            l,
            (1.5 + slid.max(-0.1), end + slid),
            HALF,
            slid,
            bump(gone.min(0.7) / 1.4 + 0.15) * s.on(YANK - 0.05, YANK + 0.1),
            s.t,
        );
    }
    if over < 1.0 {
        let high = 1.0 + 2.2 * bump(seg(x, l.long - 2.2, l.long + 2.0));
        roll(
            fx,
            up(l.at(x, 0.0), high.max(MID)),
            l.way,
            r,
            HALF,
            (x - DROPS) / r.max(0.4),
        );
    }
    let Some(b) = s.blows.first().filter(|b| !b.popped) else {
        return;
    };
    // flat; then up in the air as the rug goes, over and over, and down on its behind
    let flat = eo(s.on(0.05, 0.3)) * (1.0 - s.on(YANK, YANK + 0.1));
    let air = s.on(YANK, LANDS);
    let mut pose = pancake(flat);
    pose.off = polar((0.0, 0.0), l.way + PI, 0.9 * bump(air));
    pose.lift = 3.2 * bump(air);
    pose.roll = -360.0 * s.dir() * eio(air);
    fx.pose(b.ball, pose);
}

// ---- the bottle

const GLASS: Col = hex(0x37a851);
const GLASS_HI: Col = hex(0xb4f5a8);
const GLASS_LO: Col = hex(0x166b35);
const FIZZ: Col = hex(0xffeca4);
const CORK: Col = hex(0xe0ac6a);

/// A star of five points round `c`, one of them up.
fn five(c: P, r: f64) -> Vec<P> {
    (0..10)
        .map(|i| {
            let r = if i % 2 == 0 { r } else { 0.42 * r };
            polar(c, PI / 2.0 + TAU * f64::from(i) / 10.0, r)
        })
        .collect()
}

/// A champagne bottle nearly four balls long, its middle at `place`, its neck ahead; without its bottom half if it is
/// `broken`, and without its cork unless it is `corked`.
fn bottle(fx: &mut Fx, place: Place, k: f64, corked: bool, broken: bool) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(place.scaled(k, k));
    let neck = [(0.34, 0.66), (0.72, 0.52), (1.02, 0.28), (1.75, 0.25)];
    let mut body: Vec<P> = neck.to_vec();
    body.extend(neck.iter().rev().map(|&(x, y)| (x, -y)));
    if broken {
        body.extend([(-0.1, -0.3), (0.3, -0.12), (-0.16, 0.16), (0.24, 0.36)]);
    } else {
        body.extend([(-1.66, -0.66), (-1.8, -0.5), (-1.8, 0.5), (-1.66, 0.66)]);
    }
    if corked {
        t.bar(1.6, -0.21, 2.02, 0.21, CORK);
        t.oval((2.08, 0.0), 0.2, 0.36, CORK);
    }
    t.slab(&body, GLASS);
    t.slab(
        &[
            (0.8, -0.44),
            (1.78, -0.29),
            (1.78, 0.29),
            (0.8, 0.44),
            (1.0, 0.14),
            (0.86, 0.0),
            (1.0, -0.14),
        ],
        GOLD,
    );
    t.slab(&[(1.0, 0.12), (1.74, 0.1), (1.74, 0.22), (0.92, 0.3)], GOLD_HI)
        .flat();
    if !broken {
        t.slab(
            &[(-1.62, -0.6), (0.3, -0.6), (0.62, -0.46), (0.3, -0.42), (-1.62, -0.42)],
            GLASS_LO,
        )
        .flat();
        t.slab(
            &[(-1.62, 0.28), (0.36, 0.28), (0.66, 0.24), (0.36, 0.5), (-1.62, 0.5)],
            GLASS_HI,
        )
        .flat();
        t.bar(-1.4, -0.66, -0.12, 0.66, LINEN);
        t.slab(&five((-0.76, 0.0), 0.5), RED).flat();
    }
    fx.tool(t);
}

/// Its cork, turned by `turn`.
fn cork(fx: &mut Fx, at: P3, turn: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, turn).scaled(k, k));
    t.slab(&[(-0.3, -0.62), (0.3, -0.62), (0.24, 0.05), (-0.24, 0.05)], CORK);
    t.oval((0.0, 0.16), 0.46, 0.3, CORK);
    t.bar(-0.26, -0.12, 0.26, 0.02, GOLD).flat();
    fx.tool(t);
}

/// Froth on a head as big as `r`: a beard under it and a tuft on top, `k` of it still there.
fn beard(fx: &mut Fx, c: P, r: f64, roll: f64, k: f64, seed: u64) {
    if k < 0.06 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(c, MID + 0.4), roll).scaled(r, r));
    const TUFTS: [(f64, f64, f64); 11] = [
        (-2.95, 1.0, 0.26),
        (-2.6, 1.05, 0.36),
        (-2.2, 1.08, 0.44),
        (-1.8, 1.12, 0.5),
        (-1.4, 1.12, 0.5),
        (-0.98, 1.08, 0.44),
        (-0.56, 1.05, 0.36),
        (-0.2, 1.0, 0.26),
        (1.2, 1.08, 0.34),
        (1.62, 1.16, 0.44),
        (2.02, 1.06, 0.32),
    ];
    for (i, &(a, d, r)) in TUFTS.iter().enumerate() {
        let r = r * k * (0.92 + 0.16 * rnd(seed, i as u64));
        t.dot(polar((0.0, 0.0), a, d), r, WHITE);
    }
    for &(a, d, r) in &TUFTS[2..6] {
        t.dot(polar((0.05, -0.05), a, d + 0.12), 0.45 * r * k, FIZZ).flat();
    }
    fx.tool(t);
}

/// It shakes the bottle, on every half beat harder, and christens the enemy with it as one does a ship. The cork has gone
/// up to our noses, and on 1.5 it comes down on its head. After that much of it the enemy has the hiccups.
fn christened(fx: &mut Fx, s: &Strike, l: &Lane) {
    let d = s.dir();
    // up and down with it in the glove; a harder one each time
    let shakes = s.on(-4.0, -3.7) * (1.0 - s.on(-2.25, -2.0));
    let hard = lerp(0.35, 0.95, s.on(-4.0, -2.2));
    let shake = hard * shakes * sin(TAU * (s.b + 4.0) * 2.0);
    herald(
        fx,
        s,
        l,
        &Herald {
            bow: 0.0,
            push: 0.45 * fade(s.since(-2.0), 0.3) - 0.5 * eio(s.on(-2.4, -2.05)) * (1.0 - s.on(-2.0, -1.9)),
            press: 0.6 * shake.max(0.0),
        },
    );
    let c = l.c;
    let domed = s.blows.first().is_some_and(|b| b.shielded);
    let gap = if domed { 2.0 } else { 1.0 };
    let crash = l.by(-gap - 0.55, 0.0);
    let back = eio(s.on(-2.45, -2.1)) * (1.0 - s.on(-2.05, -1.95));
    let hand = l.at(2.7 - 1.5 * back, -0.9 + shake + 0.6 * back);
    if s.b < -2.0 {
        // (it has it by its foot, clear of its own ball)
        let k = pop(s.on(-4.0, -3.72));
        let tilt = PI / 2.0 + d * (0.14 * shake - 0.12 + 0.75 * back);
        let place = Place::along(up(off(hand, -tilt, 1.7, 0.0), MID + 1.4), -tilt);
        bottle(fx, place, k, true, false);
        // it will not stay in there much longer
        if hard > 0.5 {
            fx.splash(
                up(place.point((2.1, 0.0)), MID + 2.0),
                Some(-tilt),
                s.since((2.0 * s.b).floor() / 2.0),
                0.4,
                5,
                5.0 * hard,
                WHITE,
                s.seed,
            );
        }
        glove(
            fx,
            up(hand, MID + 1.6),
            l.way,
            0.62 * k.min(1.0),
            dist(s.me, hand) - 1.6,
        );
        return;
    }
    if s.age <= 0.0 {
        // end over end, and there it bursts
        let u = s.on(-2.0, 0.0);
        let from = off(hand, -PI / 2.0, 1.7, 0.0);
        let p = along(from, crash, 0.35 * u + 0.65 * u * u);
        let turn = -PI / 2.0 - d * TAU * (1.0 - u);
        fx.streaks(up(p, 1.4), l.way, 3.0, 1.1, WHITE, 0.8 * u);
        bottle(
            fx,
            Place::along(up(p, MID + 1.2 + 2.0 * bump(u)), turn),
            1.0,
            true,
            false,
        );
        return;
    }
    // champagne, three balls round, and it runs off again
    let u = seg(s.age, 0.0, 0.5);
    fx.crown(up(c, LOW), 3.2, u, FIZZ, s.seed);
    fx.crown(up(c, LOW + 0.1), 2.3, seg(s.age, 0.04, 0.62), WHITE, s.seed + 5);
    fx.splash(up(crash, MID + 0.5), None, s.age, 0.9, 12, 8.5, WHITE, s.seed);
    fx.chips(up(crash, MID), Some(l.way + PI), s.age, 1.1, 9, 6.5, GLASS, s.seed + 2);
    // it stands about them in a golden puddle
    let wet = eo(seg(s.age, 0.05, 0.4)) * (1.0 - eio(s.on(2.2, 3.5)));
    if wet > 0.02 {
        fx.paper().poly(&blob(c, 2.6 * wet, 0.5, s.seed), GOLD_LO, 0.8).poly(
            &blob(c, 2.6 * wet - 0.1, 0.5, s.seed),
            FIZZ,
            0.9,
        );
    }
    for i in 0..4u64 {
        // (froth that stays a while where it fell)
        let a = PI / 4.0 + TAU * (i as f64 + 0.4 * rnd(s.seed, i)) / 4.0;
        let k = eo(seg(s.age, 0.1, 0.3)) * (1.0 - ei(s.on(1.2 + 0.2 * i as f64, 2.0 + 0.2 * i as f64)));
        if k > 0.05 {
            let p = polar(c, a, 2.3 + 0.5 * rnd(s.seed, i + 9));
            let mut t = Tool::new(Place::facing(up(p, 0.5), 0.0).scaled(0.8 * k, 0.8 * k));
            for (q, r) in [((-0.42, -0.08), 0.34), ((0.4, -0.1), 0.36), ((0.0, 0.14), 0.46)] {
                t.dot(q, r, WHITE);
            }
            fx.tool(t);
        }
    }
    // the neck of it flies back and lies there
    let fly = seg(s.age, 0.0, 0.6);
    let lies = off(crash, l.way + PI, 2.4 * eo(fly), 0.0);
    let lies = (lies.0, lies.1 + 1.7 * fly);
    bottle(
        fx,
        Place::along(up(lies, 0.6 + 3.2 * bump(fly)), -PI / 2.0 - d * 5.2 * eo(fly)),
        1.0 - ei(s.on(3.0, 3.5)),
        false,
        true,
    );
    // the cork: up to our noses, and down on the one-and-a-half
    let up_there = s.on(0.0, LANDS);
    let alive = goes(s).is_none_or(|on| s.b < on);
    let top = if domed || !alive { c } else { (c.0, c.1 - 0.7) };
    let after = s.since(LANDS);
    if after < 0.0 {
        let p = along(crash, top, up_there);
        cork(
            fx,
            up(
                (p.0 - 2.1 * d * bump(up_there), p.1 - 0.5 * bump(up_there)),
                MID + 1.0 + 10.0 * bump(up_there),
            ),
            9.0 * up_there,
            1.25,
        );
    } else {
        let v = seg(after, 0.0, 0.5);
        let to = (c.0 - 2.4 * d, c.1 + 1.9);
        let p = along(top, to, v);
        cork(
            fx,
            up((p.0, p.1 - 1.5 * bump(v)), if v < 1.0 { MID + 1.0 } else { 0.6 }),
            -d * 7.0 * eo(v),
            1.25 * (1.0 - ei(s.on(3.0, 3.5))),
        );
    }
    let Some(b) = s.blows.first().filter(|_| alive && !domed) else {
        return;
    };
    // tipsy: it sways, and hiccups on the beats
    let sways = s.on(0.5, 1.2) * (1.0 - s.on(3.0, 3.6));
    let mut hic = 0.0;
    for beat in [2.0, 3.0] {
        let own = s.since(beat);
        hic += bump(seg(own, 0.0, 0.2));
        for i in 0..3u64 {
            let v = seg(own, 0.05 * i as f64, 0.7 + 0.1 * i as f64);
            if own > 0.0 && v < 1.0 {
                let p = (
                    c.0 + d * (0.7 + 0.5 * i as f64 * v) + 0.2 * sin(9.0 * v + i as f64),
                    c.1 - 0.9 - 2.4 * eo(v),
                );
                fx.ring3(up(p, MID + 1.0), 0.2 + 0.09 * i as f64, 0.09, WHITE, 1.0 - ei(v));
            }
        }
    }
    let pose = Pose {
        off: (0.28 * sways * sin(TAU * s.b / 2.0), -0.35 * hic),
        lift: 0.8 * hic,
        roll: 17.0 * sways * sin(TAU * s.b / 2.0),
        squash: 0.16 * hic - 0.26 * fade(s.since(LANDS), 0.25),
        way: PI / 2.0,
        ..Pose::REST
    };
    fx.pose(b.ball, pose);
    let k = eo(seg(s.age, 0.05, 0.25)) * (1.0 - ei(s.on(2.1, 3.3)));
    beard(
        fx,
        (c.0 + pose.off.0, c.1 + pose.off.1),
        1.0 + 0.09 * pose.lift,
        pose.roll.to_radians(),
        k,
        s.seed,
    );
}

// ---- the medal that is too heavy

/// How big round it is.
const GRAND: f64 = 1.4;

/// The medal itself: `at` its middle, turned by `turn`, seen `thin` from its edge on (1: from the front).
fn grand(fx: &mut Fx, at: P3, turn: f64, k: f64, thin: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, turn).scaled(k * thin.clamp(0.16, 1.0), k));
    let o = (0.0, 0.0);
    // its wavy rim, a ring in the shade, the field, a star on that
    let rim: Vec<P> = (0..48)
        .map(|i| {
            let a = TAU * f64::from(i) / 48.0;
            polar(o, a, GRAND * (1.0 + 0.045 * cos(12.0 * a)))
        })
        .collect();
    t.slab(&rim, GOLD);
    t.dot(o, 0.8 * GRAND, GOLD_LO).flat();
    t.dot(o, 0.72 * GRAND, GOLD).flat();
    t.slab(&five((0.05, -0.06), 0.62 * GRAND), GOLD_LO).flat();
    t.slab(&five((0.0, 0.0), 0.6 * GRAND), GOLD_HI).flat();
    fx.tool(t);
}

/// Its ribbon along `pts`, crimson with a white stripe.
fn sash(fx: &mut Fx, h: f64, pts: &[P], w: f64) {
    if pts.len() < 2 || w < 0.03 {
        return;
    }
    let mut t = Tool::new(Place::page(h));
    t.taper(pts, w, w, RED);
    t.taper(pts, 0.4 * w, 0.4 * w, LINEN).flat();
    fx.tool(t);
}

/// It whirls the medal round its own head as a hammer thrower does and lets go. GONG; the ribbon is round the enemy's neck,
/// and for a moment it is proud. Then it goes down with it, on 1.5; it gets up again, nearly. The ribbon slips off, and the
/// medal rolls away on its edge.
fn weighed_down(fx: &mut Fx, s: &Strike, l: &Lane) {
    let d = s.dir();
    let c = l.c;
    let domed = s.blows.first().is_some_and(|b| b.shielded);
    let goes = goes(s);
    let gap = if domed { 1.95 } else { 1.0 };
    // round and round, once a beat and then faster, and off it goes at a right angle to its string
    let u = s.on(-4.0, -2.0);
    let a = l.way - d * PI / 2.0 - d * TAU * 3.0 * (1.0 - 0.45 * u - 0.55 * u * u);
    let whirl = |a: f64| polar(s.me, a, 2.75);
    herald(
        fx,
        s,
        l,
        &Herald {
            bow: 0.0,
            push: 0.3 * fade(s.since(-2.0), 0.3) + 0.22 * u * (1.0 - s.on(-2.0, -1.8)) * cos(a - l.way + PI),
            press: 0.5 * fade(s.since(-4.0), 0.25),
        },
    );
    if s.b < -2.0 {
        let k = pop(s.on(-4.0, -3.7));
        let m = whirl(a);
        let h = MID + 2.0;
        if u > 0.12 {
            fx.blade(
                up(s.me, h - 0.2),
                2.75,
                a - d * (0.5 + 1.1 * u),
                a - d * 0.35,
                0.7,
                GOLD_HI,
                0.8 * u,
            );
        }
        sash(fx, h, &[polar(s.me, a, 1.1), m], 0.3 * k);
        grand(fx, up(m, h + 0.1), a - PI / 2.0, k, 1.0);
        glove(fx, up(polar(s.me, a, 0.95), h + 0.2), a, 0.46 * k.min(1.0), 0.0);
        return;
    }
    // where it strikes, and where it hangs then
    let hits = l.by(-gap - 0.96 * GRAND, 0.0);
    if s.age <= 0.0 {
        let v = s.on(-2.0, 0.0);
        let m = along(whirl(l.way - d * PI / 2.0), hits, 0.4 * v + 0.6 * v * v);
        let tail: Vec<P> = (0..=8)
            .map(|i| {
                let x = f64::from(i) / 8.0;
                off(m, l.way + PI, 3.4 * x, 0.45 * x * sin(7.0 * x - 24.0 * s.t))
            })
            .collect();
        fx.streaks(up(m, 1.4), l.way, 3.4, 1.3, WHITE, 0.8 * v);
        sash(fx, MID + 1.0, &tail, 0.32);
        grand(fx, up(m, MID + 1.2 + 1.6 * bump(v)), 0.0, 1.0, 1.0);
        return;
    }
    let gong = ring(s.age, 7.0, 0.7);
    for (i, r) in [(0, 0.35), (1, 0.75)] {
        let v = seg(s.age, 0.06 * f64::from(i), 0.55);
        if v > 0.0 && v < 1.0 {
            for side in [-0.6, PI - 0.6] {
                fx.arc3(
                    up(hits, MID + 1.2),
                    GRAND + r + 0.9 * v,
                    side,
                    side + 1.2,
                    0.11,
                    GOLD_HI,
                    1.0 - v,
                );
            }
        }
    }
    if domed || goes.is_some_and(|on| on < 0.5) {
        // nobody there to wear it: it spins on the spot like a coin, slower and slower, and lies down
        let v = s.on(0.0, 2.2);
        let m = along(hits, if domed { l.by(-3.4, -1.6) } else { c }, eo(s.on(0.0, 0.6)));
        let thin = lerp(cos(TAU * 5.0 * eo(v)).abs(), 1.0, ei(s.on(1.6, 2.2)));
        let gone = 1.0 - ei(s.on(3.0, 3.5));
        if s.b > 2.15 && s.b < 2.9 {
            fx.dust(m, 2.4, s.on(2.15, 2.9), s.seed + 1);
        }
        grand(
            fx,
            up(m, 0.6 + 1.8 * (1.0 - v)),
            0.1 * ring(s.since(2.2), 3.0, 0.4),
            gone,
            thin,
        );
        return;
    }
    // it swings down under its chin; the weight tells; down; nearly up again; and down
    let hangs = eio(s.on(0.0, 0.45));
    let sinks = ei(s.on(0.7, LANDS)) * (1.0 - 0.45 * bump(s.on(1.65, 2.1)));
    let free = s.on(2.15, 2.4);
    let a = turn(l.way + PI, PI / 2.0, hangs);
    let tremble = 0.05 * sin(60.0 * s.t) * bump(s.on(1.65, 2.1)).max(bump(s.on(0.5, 1.5)));
    let head = (c.0 + tremble, c.1 + 0.95 * sinks * (1.0 - eo(free)));
    let far = 0.72 * GRAND + 1.0;
    let low = polar(c, a, far + 0.75 * s.on(0.7, LANDS));
    let low = (low.0, low.1 + 0.12 * gong);
    let down = s.since(LANDS);
    fx.cracks(low, 2.5, 9, seg(down, 0.0, 0.12), 0.8 * (1.0 - s.on(2.6, 3.4)), s.seed);
    for (from, r) in [(LANDS, 2.9), (2.1, 1.8)] {
        let u = seg(s.since(from), 0.0, 0.6);
        if u > 0.0 && u < 1.0 {
            fx.dust(low, r, u, s.seed + 1);
        }
    }
    if goes.is_some_and(|on| s.b >= on) {
        // that was too much for its glass: the medal rocks to and fro where it fell, and lies there
        let rocks = 0.5 * ring(down, 5.0, 0.9).abs();
        sash(
            fx,
            0.5,
            &[(low.0 - 1.5, low.1 - 2.2), (low.0 - 0.3, low.1 - 1.7), low],
            0.26 * (1.0 - s.on(3.0, 3.4)),
        );
        grand(fx, up(low, 0.6), 0.2 * rocks, 1.0 - ei(s.on(3.0, 3.5)), 1.0 - rocks);
        return;
    }
    if s.b < 2.15 {
        // the ribbon from both its cheeks to the ring of it
        let eye = polar(low, a + PI, 0.95 * GRAND);
        for side in [-1.0, 1.0] {
            let cheek = off(head, a + PI, 0.35, 1.0 * side);
            sash(fx, MID + 0.5, &[cheek, eye], 0.26 * hangs.max(0.4));
        }
        grand(fx, up(low, MID + 0.6), a - PI / 2.0 + 0.05 * gong, 1.0, 1.0);
    } else {
        // up on its edge, away in a bend, and it falls over
        let v = s.on(2.15, 3.0);
        let p = (low.0 - 1.1 * d * bump(0.8 * v), low.1 + 3.4 * v);
        let thin = lerp(1.0, 0.24, eio(seg(v, 0.0, 0.25)) * (1.0 - eio(seg(v, 0.8, 1.0))));
        grand(fx, up(p, 0.7), -d * 0.5 * bump(v), 1.0 - ei(s.on(3.1, 3.5)), thin);
    }
    let Some(b) = s.blows.first() else { return };
    let flat = sinks * (1.0 - free);
    fx.pose(
        b.ball,
        Pose {
            off: (head.0 - c.0, head.1 - c.1 - 0.5 * bump(free)),
            lift: 0.8 * bump(free),
            roll: 10.0 * d * flat,
            squash: -0.3 * flat + 0.12 * s.on(0.2, 0.6) * (1.0 - s.on(0.7, 1.0)),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

/// And the medal: a glove comes over, pins it on, and pats it.
fn pins(fx: &mut Fx, s: &Strike, l: &Lane) {
    if bursts(s) || !s.blows.iter().any(|b| !b.shielded && b.kind == HitKind::Own) {
        return;
    }
    let out = eio(s.on(1.85, 2.4)) * (1.0 - eio(s.on(3.05, 3.7)));
    if out < 0.02 {
        return;
    }
    let pat = 0.22 * bump(s.on(2.62, 2.8)) + 0.22 * bump(s.on(2.84, 3.02));
    let at = l.by(lerp(-7.5, -1.75, out) - pat, lerp(-0.6, -0.95, out));
    if s.b < PINS {
        // it still has it in its hand
        let m = off(at, l.way, 0.95, 0.0);
        medal(fx, up((m.0, m.1 + 0.2), MID + 0.5), 0.0, 1.0);
    }
    glove(fx, up(at, MID + 0.7), l.way, 0.66, 8.0);
    glint(fx, (l.c.0 + 0.2, l.c.1 + 1.3), 1.5, s.since(PINS));
}

// ---- KNIGHTY KNIGHT

/// Half as wide as the sword's blade is; how far before the herald its guard is held; how far past the enemy it reaches.
const BLADE: f64 = 0.55;
const HILT: f64 = 3.1;
const PAST: f64 = 1.7;
/// How far to each side of the ball it is bent once it has hit it.
const DENTED: f64 = 1.7;
/// How high the blade goes for the third tap, radians, and how fast its weight takes it down again, beats.
const RAISED: f64 = 1.05;
const TOPPLES: f64 = 0.42;

/// The sword: its guard at `at`, its blade toward `way`, `long` balls of it; over a ball `over` along it the blade is
/// bent up by `dent`, and it swings to and fro by `wobble` toward its tip.
struct Sword {
    at: P3,
    way: f64,
    long: f64,
    over: f64,
    dent: f64,
    wobble: f64,
    k: f64,
}

impl Sword {
    fn draw(&self, fx: &mut Fx) {
        if self.k < 0.05 {
            return;
        }
        let mut t = Tool::new(Place::along(self.at, self.way).scaled(self.k, self.k));
        // the line its ridge runs on, bent up over the ball, and its edges on both sides of that
        const N: i32 = 26;
        let ridge = |x: f64| {
            let u = x / self.long;
            self.dent * bulge(1.0 - (x - self.over).abs() / DENTED) + self.wobble * u * u
        };
        let edge = |k: f64, i: i32| {
            let x = self.long * f64::from(i) / f64::from(N);
            (x, ridge(x) + k * BLADE * (1.0 - seg(x, self.long - 1.5, self.long)))
        };
        let half = |a: f64, b: f64| -> Vec<P> {
            (0..=N)
                .map(|i| edge(a, i))
                .chain((0..=N).rev().map(|i| edge(b, i)))
                .collect()
        };
        // one side of its ridge in the light, the other in the shade
        t.slab(&half(1.0, -1.0), STEEL);
        t.slab(&half(0.82, 0.08), STEEL_HI).flat();
        t.slab(&half(-0.62, -1.0), STEEL_LO).flat();
        // the grip, bound in crimson and gold, a pommel at its end, the guard with a sapphire in it
        t.rod((-2.2, 0.0), (-0.2, 0.0), 0.25, RED);
        for x in [-0.55, -1.25, -1.95] {
            t.rod((x - 0.06, 0.0), (x + 0.06, 0.0), 0.29, GOLD).flat();
        }
        t.dot((-2.45, 0.0), 0.4, GOLD);
        t.bar(-0.3, -1.35, 0.08, 1.35, GOLD).metal();
        for y in [-1.42, 1.42] {
            t.dot((-0.11, y), 0.27, GOLD);
        }
        t.dot((-0.11, 0.0), 0.28, SAPPHIRE);
        // both its gloves
        for x in [-0.92, -1.72] {
            t.oval((x, 0.0), 0.44, 0.6, LINEN);
            for y in [-0.2, 0.14] {
                t.rod((x - 0.2, y), (x + 0.3, y), 0.045, SEAM).flat();
            }
        }
        fx.tool(t);
    }
}

/// How far a blade bent round a ball is up, 0 to 1, at `u`: 0 where the dent begins, 1 over the ball's middle.
fn bulge(u: f64) -> f64 {
    let v = 1.0 - u.max(0.0);
    (1.0 - v * v).max(0.0).sqrt() * eio(u)
}

fn knighty_knight(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let l = Lane::of(s);
    let struck = s.blows.first();
    let kept = s.given.iter().any(|g| g.what == Wear::Frozen);
    // the cushion comes sliding under the enemy, which hops up on it
    let hop = bump(s.on(-4.0, -3.45));
    if s.age < 0.0 || !kept {
        let there = eo(s.on(-4.1, -3.7)) * (1.0 - ei(s.on(1.0, 1.8)));
        let at = along(l.by(-7.0, 0.0), l.c, there);
        let sat = eo(s.on(-3.45, -3.3));
        cushion(fx, at, 1.0, 1.0 - 0.35 * sat + 0.2 * ring(s.since(-3.45), 3.0, 0.4));
    }
    // ting, one shoulder; over its head; ting, the other; then up it goes, and is too heavy
    let reach = (l.long - HILT).max(1.5);
    let tap = angle((0.0, 0.0), (reach, 1.0 + BLADE));
    let hit = angle((0.0, 0.0), (reach, 0.5 + BLADE));
    let mut a = lerp(0.75, tap, ei(s.on(-3.5, -3.0)));
    a = lerp(a, -tap, eio(s.on(-2.65, -2.0)));
    a = lerp(a, RAISED, eio(s.on(-1.75, -0.8)));
    let shakes = s.on(-1.5, -0.9) * (1.0 - s.on(-0.5, -0.4));
    a += 0.05 * shakes * sin(TAU * 1.7 * s.b) + 0.012 * shakes * sin(60.0 * s.t);
    a = lerp(a, hit, ei(s.on(-TOPPLES, 0.0)));
    a += 0.09 * eo(s.on(0.35, 0.7));
    let high = 3.2 * bump(s.on(-2.65, -2.0)) + 5.0 * eio(s.on(-1.75, -0.9)) * (1.0 - ei(s.on(-TOPPLES, 0.0)));
    // it is dragged home over the page
    let home = ei(s.on(0.75, 1.7));
    let sunk = 0.85 * pop(s.on(-3.9, -3.5));
    Sword {
        at: up(l.at(HILT - (l.long + 4.0) * home, 0.0), MID + 0.5 + high),
        way: l.way - l.side * a,
        long: reach + PAST,
        over: reach,
        dent: if s.age >= 0.0 { 0.62 } else { 0.0 },
        wobble: 0.8 * ring(s.now, 6.5, 0.75),
        k: sunk / 0.85,
    }
    .draw(fx);
    for (b, y) in [(-3.0, 1.1), (-2.0, -1.1)] {
        let age = s.since(b);
        fx.star(up(l.by(0.15, y), MID + 0.6), 0.75, STEEL_HI, age, s.seed);
        glint(fx, l.by(0.35, 1.5 * y), 1.5, age);
    }
    // it staggers under the sword, and as that falls it bows
    let bow = eio(s.on(-0.35, 0.05)) * (1.0 - eio(s.on(1.5, 2.0)));
    herald(
        fx,
        s,
        &l,
        &Herald {
            bow,
            push: 0.42 * shakes * sin(TAU * 1.7 * s.b + 0.8),
            press: 0.9 * shakes + 0.4 * fade(s.since(-3.0), 0.2) + 0.4 * fade(s.since(-2.0), 0.2),
        },
    );
    let Some(b) = struck.filter(|b| !(b.popped && b.landed())) else {
        plucked(fx, s, l.c);
        return;
    };
    // it ducks away from each tap, looks up at what comes, and is driven into the cushion; then it pops up again
    let ducks = fade(s.since(-3.0), 0.3) - fade(s.since(-2.0), 0.3);
    let fears = s.on(-0.9, -0.5) * (1.0 - s.on(-0.05, 0.0));
    let down = if s.age >= 0.0 { 1.0 - s.on(0.55, 0.68) } else { 0.0 };
    let mut pose = pancake(0.9 * down);
    pose.off = (0.05 * fears * sin(70.0 * s.t), 0.22 * ducks + 0.42 * down);
    pose.lift = 0.9 * hop + 1.5 * bump(s.on(0.62, 1.05));
    pose.squash += 0.2 * ring(s.since(1.05), 4.0, 0.5) - 0.14 * fears;
    fx.pose(b.ball, pose);
    plucked(fx, s, l.c);
}

/// The kneeling cushion under a ball at `c`: `k` its size, `puff` how full it is.
fn cushion(fx: &mut Fx, c: P, k: f64, puff: f64) {
    if k < 0.05 {
        return;
    }
    let at = (c.0, c.1 + 0.5);
    let mut t = Tool::new(Place::facing(up(at, FLOOR + 0.1), 0.0).scaled(k, k));
    let (wide, tall) = (2.0 + 0.22 * (1.0 - puff), 1.0 + 0.55 * puff);
    let edge = |r: f64| -> Vec<P> {
        // a square with soft sides and pointed corners
        (0..32)
            .map(|i| {
                let a = TAU * f64::from(i) / 32.0;
                let (x, y) = (cos(a), sin(a));
                let square = 1.0 / x.abs().max(y.abs()).sqrt();
                let tip = (2.0 * x * y) * (2.0 * x * y);
                let q = r * 0.9 * (square + 0.12 * tip * tip * tip);
                (wide * q * x, tall * q * y)
            })
            .collect()
    };
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let p = (0.93 * wide * x, 0.93 * tall * y);
        t.taper(&[p, (p.0 + 0.42 * x, p.1 - 0.42)], 0.1, 0.24, GOLD);
        t.dot(p, 0.2, GOLD);
    }
    t.slab(&edge(1.0), GOLD);
    t.slab(&edge(0.9), RED);
    t.oval((-0.35 * wide, 0.5 * tall), 0.4 * wide, 0.16 * tall, RED_HI)
        .flat();
    let mut low = edge(0.9);
    low.retain(|p| p.1 < -0.3 * tall);
    t.slab(&low, RED_LO).flat();
    fx.tool(t);
}

/// A white down feather, its middle at `at`, lying at the angle `a`, `k` balls long.
fn down(fx: &mut Fx, at: P3, a: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, a).scaled(k, k));
    t.slab(
        &[
            (-0.5, 0.02),
            (-0.26, 0.17),
            (0.08, 0.24),
            (0.38, 0.17),
            (0.56, 0.03),
            (0.36, -0.12),
            (0.04, -0.17),
            (-0.28, -0.12),
        ],
        LINEN,
    );
    t.slab(&[(-0.4, -0.04), (0.04, -0.15), (0.34, -0.1), (0.5, 0.0)], LILAC)
        .flat();
    t.taper(&[(-0.68, 0.0), (0.3, 0.03)], 0.03, 0.02, LILAC).flat();
    fx.tool(t);
}

/// What the blow knocks out of the cushion: white feathers, that sail down.
fn plucked(fx: &mut Fx, s: &Strike, c: P) {
    if s.age < 0.0 {
        return;
    }
    for i in 0..8u64 {
        let a = TAU * (i as f64 + 0.7 * rnd(s.seed, i)) / 8.0;
        let u = seg(s.age, 0.0, 0.9 + 0.5 * rnd(s.seed, 20 + i));
        let sinks = s.age * (0.5 + 0.4 * rnd(s.seed, 40 + i));
        let p = polar(c, a, 1.3 + (1.5 + 1.3 * rnd(s.seed, 30 + i)) * eo(1.6 * u));
        let sway = sin(4.0 * s.age + i as f64);
        let h = MID + 0.4 + 2.6 * bump(0.5 * eo(1.5 * u) + 0.5 * u);
        down(
            fx,
            up((p.0 + 0.3 * sway, p.1 + 0.5 * sinks), h),
            0.7 * sway + a,
            1.05 * (1.0 - ei(seg(s.age, 1.0, 1.7))),
        );
    }
}

/// How long the snorer takes for one breath, beats: up on the one, down on the other.
const BREATH: f64 = 2.0;

/// What it wears while it sleeps: the cushion under it, and over its visor the feather that its snoring blows up and
/// draws down again.
fn asleep(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Frozen {
        return;
    }
    let ends = w.ended.map_or(0.0, |t| ei(seg(t, 0.0, 0.45)));
    let breath = 0.5 - 0.5 * cos(TAU * w.b / BREATH);
    let hit = fade(w.age, 0.35);
    cushion(
        fx,
        (w.at.0, w.at.1 + 6.0 * ends),
        1.0 - 0.8 * ends,
        0.62 + 0.08 * breath - 0.35 * hit,
    );
    let there = pop(seg(w.b, 1.6, 2.0)) * (1.0 - ends);
    if there > 0.05 {
        // blown up fast, and down it rocks
        let y = 2.35 + 1.15 * eo(breath);
        let x = 0.35 + 0.42 * sin(TAU * w.b / BREATH + 0.6);
        down(
            fx,
            up((w.at.0 + x, w.at.1 - y), MID + 1.4),
            0.55 * sin(TAU * w.b / BREATH - 0.4),
            1.3 * there,
        );
    }
}

// ---- GUARD OF HONOR

/// Where the pairs of guards stand, balls from the enemy's place along the lane, and when each stamps in, beats.
const PAIRS: [(f64, f64); 3] = [(1.15, -3.5), (-1.3, -3.0), (-3.75, -2.5)];
/// When the pair at the enemy's end bats it, and when the pair at the other end bats it back; where the ball is then.
const BATS: [f64; 2] = [0.0, 0.5];
const TURNS: f64 = -2.5;
/// When it is home again and thinks that that was it; when the big glove hits; when the hat sits on it; when somebody bats
/// too late.
const PHEW: f64 = 1.45;
const TAAA: f64 = 2.0;
const HATTED: f64 = 3.1;
const LATE: f64 = 3.3;
/// How far from the middle of the carpet a guard's boots are: the far row and the near one, whose hats end below it.
const FAR: f64 = 1.3;
const NEAR: f64 = -4.55;

/// Where a guard's bearskin is.
#[derive(Clone, Copy)]
enum Hat {
    On,
    /// In the air: how far from its place to the right and up, and how far it is turned (radians).
    Flies(f64, f64, f64),
    /// On somebody else's head.
    Gone,
}

/// How a guard stands: how big it is, how far it has hopped off the page and leapt up the screen, leaned (radians) and is
/// squashed, its hat, and the angle of its trumpet on the screen, up from the right.
struct Guard {
    k: f64,
    hop: f64,
    up: f64,
    lean: f64,
    squash: f64,
    hat: Hat,
    bat: f64,
}

/// A guard with its boots at `at`, looking to `d`: all bearskin, and what is under it is coat. In its white gloves it holds
/// a herald's trumpet, longer than itself.
fn guard(fx: &mut Fx, at: P, h: f64, d: f64, g: &Guard) {
    if g.k < 0.05 {
        return;
    }
    let at = (at.0, at.1 - g.up);
    let place =
        Place::facing((at.0, at.1, h + g.hop), g.lean).scaled(g.k * d * (1.0 + 0.3 * g.squash), g.k * (1.0 - g.squash));
    let mut t = Tool::new(place);
    for x in [-0.27, 0.27] {
        t.bar(x - 0.2, 0.34, x + 0.2, 0.85, SEAM);
        t.oval((x + 0.09, 0.17), 0.32, 0.19, FUR);
    }
    // the coat, its white belts, a brass buckle
    t.slab(
        &[
            (-0.62, 0.62),
            (0.62, 0.62),
            (0.56, 1.3),
            (0.5, 1.72),
            (-0.5, 1.72),
            (-0.56, 1.3),
        ],
        COAT,
    );
    t.slab(
        &[(-0.62, 0.62), (-0.24, 0.62), (-0.2, 1.72), (-0.5, 1.72), (-0.56, 1.3)],
        RED_LO,
    )
    .flat();
    t.slab(
        &[(-0.5, 1.72), (-0.22, 1.72), (0.56, 0.94), (0.58, 0.72), (0.5, 0.72)],
        LINEN,
    )
    .flat();
    t.bar(-0.6, 0.66, 0.6, 0.86, LINEN).flat();
    t.bar(-0.14, 0.62, 0.14, 0.9, GOLD).flat();
    // what is under a bearskin: a smaller one
    match g.hat {
        Hat::On => bearskin(&mut t, (0.0, 1.5), 1.0),
        _ => bearskin(&mut t, (0.0, 1.62), 0.46),
    }
    fx.tool(t);
    if let Hat::Flies(x, y, turn) = g.hat {
        let q = place.point((0.0, 1.5));
        let mut t = Tool::new(Place::facing((q.0 + x, q.1 - y, h + g.hop + 0.4), turn).scaled(g.k * d, g.k));
        bearskin(&mut t, (0.0, 0.0), 1.0);
        fx.tool(t);
    }
    // the trumpet, both gloves on it
    let hand = place.point((0.55, 1.14));
    let mut t = Tool::new(Place::along((hand.0, hand.1, h + g.hop + 0.5), -g.bat).scaled(g.k, g.k));
    t.rod((-0.7, 0.0), (1.5, 0.0), 0.12, GOLD).metal();
    t.dot((-0.75, 0.0), 0.2, GOLD);
    t.bell(1.25, 2.1, 0.13, 0.52, 0.3, GOLD);
    for x in [-0.32, 0.16] {
        t.dot((x, 0.0), 0.27, LINEN);
    }
    fx.tool(t);
}

/// A bearskin hat, its lower rim at `at`: fur to over the ears, a sheen, a chain of brass, no face.
fn bearskin(t: &mut Tool, at: P, k: f64) {
    let p = |x: f64, y: f64| (at.0 + k * x, at.1 + k * y);
    let edge: Vec<P> = (0..26)
        .map(|i| {
            let a = TAU * f64::from(i) / 26.0;
            // (tufts stick out all round, and it is flatter below)
            let tuft = if i % 2 == 0 { 1.05 } else { 0.95 };
            let y = sin(a);
            p(
                0.72 * tuft * cos(a),
                0.78 + tuft * if y < 0.0 { 0.78 } else { 0.86 } * y,
            )
        })
        .collect();
    t.slab(&edge, FUR);
    t.slab(
        &[
            p(-0.36, 0.72),
            p(-0.44, 1.12),
            p(-0.26, 1.42),
            p(-0.1, 1.5),
            p(-0.2, 1.1),
            p(-0.2, 0.7),
        ],
        SHEEN,
    )
    .flat();
    t.taper(
        &[p(-0.6, 0.42), p(-0.3, 0.2), p(0.12, 0.14), p(0.45, 0.24), p(0.63, 0.46)],
        0.075 * k,
        0.075 * k,
        GOLD,
    )
    .flat();
    // the plume at its side
    t.taper(&[p(0.6, 0.5), p(0.76, 0.86), p(0.74, 1.16)], 0.07 * k, 0.15 * k, RED_HI);
}

fn guard_of_honor(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let l = Lane::of(s);
    let d = s.dir();
    let b = s.blows.first();
    let burst = bursts(s);
    // batted down the carpet, batted back, home; there it takes a breath, and is hit by the big glove
    let bats = eo(s.on(BATS[0], BATS[1]));
    let back = eo(s.on(BATS[1], PHEW));
    let out = eo(s.on(TAAA, TAAA + 0.35)) * (1.0 - eio(s.on(TAAA + 0.4, 2.95)));
    let x = TURNS * bats - TURNS * back + 1.9 * out;
    let hit = s.since(TAAA);
    // the carpet runs out to it, and in again in the end
    let rolled = (l.long + 2.4) * eo(s.on(-4.3, -3.2));
    let away = ei(s.on(3.7, 4.4));
    if rolled > 1.6 && away < 1.0 {
        strip(fx, &l, (1.4 + (rolled - 1.6) * away, rolled), 1.05, 0.0, 0.0, 0.0);
        if s.b < -3.2 {
            roll(
                fx,
                up(l.at(rolled, 0.0), LOW),
                l.way,
                lerp(0.85, 0.2, s.on(-4.2, -3.2)),
                1.05,
                1.6 * rolled,
            );
        }
    }
    for near in [false, true] {
        if near {
            the_glove(fx, s, &l);
        }
        for (i, &(px, stamps)) in PAIRS.iter().enumerate() {
            let own = 2 * i + usize::from(near);
            let boots = l.by(px, if near { NEAR } else { FAR });
            // (whose place is somebody else's mat stays at home; not the one whose hat the enemy gets)
            if own == 0 || !stands_on_somebody(s, l.c, boots) {
                one_guard(fx, s, &l, (own, boots, stamps), x, burst);
            }
        }
    }
    // it bows before the enemy has got up again
    let punch = ei(s.on(TAAA - 0.24, TAAA)) * (1.0 - eio(s.on(TAAA + 0.35, TAAA + 0.8)));
    let bow = eio(s.on(2.75, 3.1)) * (1.0 - eio(s.on(3.8, 4.2)));
    herald(
        fx,
        s,
        &l,
        &Herald {
            bow,
            push: 0.5 * punch - 0.45 * s.on(1.1, TAAA - 0.24) * (1.0 - punch),
            press: 0.5 * fade(s.since(-3.5), 0.2) + 0.7 * fade(hit, 0.3),
        },
    );
    let Some(b) = b else { return };
    // (a ball that is gone is not struck again)
    let lives = |when: f64| {
        !s.blows
            .iter()
            .any(|o| o.ball == b.ball && o.popped && o.slot as f64 / 2.0 < when)
    };
    let touch = |x: f64| up(l.by(x, 0.0), HIGH - 1.0);
    let blows = [
        (BATS[0], 0.0, l.way + PI, 1.45, 0.85, WHITE),
        (BATS[1], TURNS, l.way, TURNS - 1.45, 0.85, WHITE),
        (TAAA, 0.0, l.way, -1.3, 1.6, GOLD),
    ];
    for (i, (when, x, way, star, r, col)) in blows.into_iter().enumerate().filter(|(_, b)| lives(b.0)) {
        let seed = s.seed + i as u64;
        fx.star(touch(star), r, colour(s, b, Some(col)), s.since(when), seed);
        fx.chips(
            up(l.by(x, 0.0), MID + 0.3),
            Some(way),
            s.since(when),
            0.7,
            7,
            8.0,
            b.glass,
            seed,
        );
    }
    if lives(TAAA) {
        fx.flash(touch(-1.0), GOLD_HI, 0.5, 4.0, hit);
    }
    fx.dust(l.by(1.9, 0.0), 2.0, seg(s.since(TAAA + 0.35), 0.0, 0.5), s.seed + 5);
    if b.popped || (burst && s.b >= TAAA) {
        return;
    }
    let hurt = |b: f64, k: f64| k * ring(s.since(b), 2.5, 0.35);
    // (a deep breath, and out)
    let phew = bump(s.on(PHEW - 0.1, PHEW + 0.2)) - bump(s.on(PHEW + 0.2, TAAA - 0.05));
    let dizzy = s.on(2.4, 2.8) * (1.0 - s.on(3.9, 4.4));
    let p = l.by(x, 0.0);
    fx.pose(
        b.ball,
        Pose {
            off: (p.0 - l.c.0, p.1 - l.c.1),
            lift: 0.5 * bump(s.on(BATS[0], BATS[1]))
                + 0.6 * bump(s.on(BATS[1], 1.1))
                + 1.3 * bump(s.on(TAAA, TAAA + 0.4)),
            size: 1.0 + 0.1 * phew,
            roll: d * (360.0 * (back - bats) + 360.0 * out + 9.0 * dizzy * sin(5.0 * s.t)),
            squash: -hurt(BATS[0], 0.36) - hurt(BATS[1], 0.36) - hurt(TAAA, 0.5) - 0.14 * fade(s.since(HATTED), 0.25),
            way: if s.b > 2.6 { PI / 2.0 } else { l.way },
            ..Pose::REST
        },
    );
}

/// Whether a guard with its boots at `boots` would hide a ball that has nothing to do with it (the enemy is at `c`).
fn stands_on_somebody(s: &Strike, c: P, boots: P) -> bool {
    (s.foes.iter().chain(&s.mates))
        .map(|o| o.at)
        .filter(|&o| dist(o, c) > 0.5)
        .any(|o| (o.0 - boots.0).abs() < 1.5 && (-3.2..0.9).contains(&(o.1 - boots.1)))
}

/// The glove at the other end of the way: it comes in, draws back while the enemy takes its breath, and TAAA, down the
/// whole of the carpet between the guards.
fn the_glove(fx: &mut Fx, s: &Strike, l: &Lane) {
    let there = eo(s.on(0.8, 1.25)) * (1.0 - ei(s.on(2.45, 2.95)));
    if there < 0.02 {
        return;
    }
    let r = 1.35;
    let waits = 0.1 * sin(34.0 * s.t) * s.on(1.3, 1.6) * (1.0 - s.on(TAAA - 0.3, TAAA - 0.24));
    let pulls = 0.9 * eio(s.on(1.35, TAAA - 0.24));
    let punch = ei(s.on(TAAA - 0.24, TAAA));
    let x = lerp(-4.5 - pulls + waits, 0.35 - 1.0 - 1.02 * r, punch) + 0.5 * eo(s.on(TAAA, TAAA + 0.12));
    let x = x - (l.long - 3.0) * (1.0 - there);
    let at = l.by(x, 0.0);
    glove(fx, up(at, MID + 0.4), l.way, r, (l.long + x).max(1.0));
    let runs = punch * (1.0 - s.on(TAAA, TAAA + 0.2));
    if runs > 0.05 {
        for y in [-1.15, 1.15] {
            fx.streaks(up(l.by(x - 2.6, y), MID + 0.3), l.way, 4.0, 0.7, WHITE, 0.8 * runs);
        }
    }
}

/// The guard number `own` (two to a pair, from the enemy's end, the far one first), its boots at `boots`, which stamps in
/// at `stamps`, through the whole turn; the ball is at `x` along the lane.
fn one_guard(fx: &mut Fx, s: &Strike, l: &Lane, (own, boots, stamps): (usize, P, f64), x: f64, burst: bool) {
    let d = s.dir();
    let (pair, near) = (own / 2, own % 2 == 1);
    let hops_in = s.on(stamps - 0.35, stamps);
    let leaves = 3.6 + 0.08 * own as f64;
    let goes = ei(s.on(leaves, leaves + 0.5));
    if hops_in <= 0.0 || goes >= 1.0 {
        return;
    }
    // stamped in; trumpets up, and hold. Then a bat goes back, and comes down on its beat: (back, hit, through), the
    // angles as seen from the enemy's end, all the way round from above
    let upright = PI / 2.0;
    let mut bat = lerp(0.55, upright, eio(s.on(-2.3, -2.0)));
    let swing = |bat: f64, b: f64, (back, hit, through): (f64, f64, f64)| {
        let goes = lerp(bat, back, eio(s.on(b - 0.45, b - 0.16)));
        let comes = lerp(lerp(goes, hit, ei(s.on(b - 0.16, b))), through, eo(s.on(b, b + 0.25)));
        lerp(comes, upright, eio(s.on(b + 0.5, b + 0.9)))
    };
    let arc = match (pair, near) {
        (0, false) => (0.7, -2.0, -2.8),
        (0, true) => (0.1, 1.95, 2.6),
        (2, false) => (PI - 0.7, PI + 1.45, PI + 2.4),
        (2, true) => (PI - 0.1, 1.68, 0.8),
        _ => (0.2, 1.8, 2.6),
    };
    // one of the middle pair, that had nothing to do, wakes up too late, and turns once round itself
    let sleeper = own == 3;
    let beat = match pair {
        0 => Some(BATS[0]),
        2 => Some(BATS[1]),
        _ => sleeper.then_some(LATE),
    };
    let mut leaps = 0.0;
    if let Some(b) = beat {
        bat = swing(bat, b, arc);
        if near {
            leaps = 1.0 * bump(s.on(b - 0.2, b + 0.35));
        }
    }
    let spin = if sleeper { s.on(LATE, LATE + 0.4) } else { 0.0 };
    // the wind of the glove takes the hats, and they come down again; all but one
    let hit = s.since(TAAA);
    let flies = s.on(TAAA - 0.04 * pair as f64, 2.7 + 0.07 * own as f64);
    let hat = if hit <= 0.0 {
        Hat::On
    } else if own == 0 && !burst {
        // over to the enemy's head
        let u = s.on(TAAA, HATTED);
        let (from, to) = ((boots.0, boots.1 - 1.5), (l.c.0, l.c.1 - 0.5));
        let p = along(from, to, eio(u));
        if u < 1.0 {
            Hat::Flies(p.0 - from.0, from.1 - p.1 + 3.6 * bump(u), d * TAU * eio(u))
        } else {
            Hat::Gone
        }
    } else if flies < 1.0 {
        let high = if near { 1.0 } else { 1.7 } + 0.5 * rnd(s.seed, 60 + own as u64);
        Hat::Flies(
            0.4 * d * bump(flies),
            high * bump(flies),
            0.9 * rnd2(s.seed, 70 + own as u64) * bump(flies),
        )
    } else {
        Hat::On
    };
    let lands = s.since(stamps);
    fx.dust(boots, 1.3, seg(lands, 0.0, 0.4), s.seed + own as u64);
    let away = (boots.0, boots.1 + if near { 4.5 } else { -4.5 } * goes);
    // they look after the ball, and the wind blows them over
    let looks = 0.1
        * ((l.long + x - dist(l.me, boots)) / 2.0).clamp(-1.0, 1.0)
        * s.on(0.0, 0.2)
        * (1.0 - s.on(TAAA, TAAA + 0.1));
    guard(
        fx,
        away,
        if near { MID + 1.2 } else { 1.2 },
        d,
        &Guard {
            k: pop(hops_in).min(1.1) * (1.0 - 0.3 * goes),
            hop: 1.6 * bump(hops_in % 1.0) + 1.2 * bump((2.0 * goes).fract()) + 0.5 * fade(hit, 0.25),
            up: leaps,
            lean: d * (looks + 0.24 * fade(hit, 0.4) - TAU * eio(spin)) + 0.14 * sin(9.0 * goes),
            squash: 0.16 * ring(lands, 3.0, 0.3) + 0.2 * fade(s.since(LATE + 0.4), 0.25) * f64::from(u8::from(sleeper)),
            hat,
            bat: if d > 0.0 { bat } else { PI - bat },
        },
    );
}

// ---- IF THE CROWN FITS

/// Half as wide as the crown is when it comes down, and after each stroke of the hammers; when those come, beats.
const WIDTHS: [f64; 4] = [4.4, 3.2, 2.15, 1.05];
const HAMMERS: [f64; 3] = [1.0, 1.5, 3.0];
/// When its shadow starts to look for the enemy, when it has found it, and when the crown lets go, beats.
const LOOKS: f64 = -2.75;
const FINDS: f64 = -0.9;
const DROPS_IN: f64 = 0.34;

/// The crown, seen a little from above: its lower rim an ellipse round `at`, `w` balls to each side, `tall` as high, tilted
/// by `tilt`. It is drawn in two halves, so that a ball can stand in it.
struct Crown {
    at: P,
    h: f64,
    w: f64,
    tall: f64,
    tilt: f64,
}

impl Crown {
    /// How flat its rim's ellipse is.
    const FLAT: f64 = 0.5;

    /// The rim at the angle `a` (0 to its right, a quarter turn on toward the one who looks), `up` balls up its wall; the
    /// wall leans outward.
    fn rim(&self, a: f64, up: f64) -> P {
        let r = self.w * (1.0 + 0.1 * up / self.tall.max(0.1));
        (r * cos(a), up - Self::FLAT * r * sin(a))
    }

    fn wall(&self, a0: f64, a1: f64, y0: f64, y1: f64) -> Vec<P> {
        const N: i32 = 18;
        let at = |i: i32| lerp(a0, a1, f64::from(i) / f64::from(N));
        (0..=N)
            .map(|i| self.rim(at(i), y0))
            .chain((0..=N).rev().map(|i| self.rim(at(i), y1)))
            .collect()
    }

    /// One of its points: between the angles `a0` and `a1`, with its pearl.
    fn point(&self, t: &mut Tool, a: f64, half: f64, col: Col) {
        let foot = 0.98 * self.tall;
        let tip = self.rim(a, 1.85 * self.tall);
        t.slab(
            &[
                self.rim(a - half, foot),
                tip,
                self.rim(a + half, foot),
                self.rim(a, 0.8 * foot),
            ],
            col,
        );
        t.dot(
            tip,
            0.17 * self.tall.min(1.6) + 0.05 * self.w.min(2.0),
            if col == GOLD { LINEN } else { LILAC },
        );
    }

    /// Its far half: one looks at the inside, lined with crimson.
    fn far(&self, fx: &mut Fx) {
        let mut t = Tool::new(Place::facing(up(self.at, self.h), self.tilt));
        for i in 0..4 {
            let a = PI + PI * (f64::from(i) + 0.5) / 4.0;
            self.point(&mut t, a, PI / 8.4, GOLD_LO);
        }
        t.slab(&self.wall(PI, TAU, 0.0, self.tall), RED_LO);
        t.slab(&self.wall(PI, TAU, 0.78 * self.tall, self.tall), GOLD_LO).flat();
        fx.tool(t);
    }

    /// Its near half: gold, with jewels, and ermine along its foot.
    fn near(&self, fx: &mut Fx, h: f64) {
        let mut t = Tool::new(Place::facing(up(self.at, h), self.tilt));
        for i in 0..4 {
            let a = PI * (f64::from(i) + 0.5) / 4.0;
            self.point(&mut t, a, PI / 8.4, GOLD);
        }
        t.slab(&self.wall(0.0, PI, 0.0, self.tall), GOLD).metal();
        t.slab(&self.wall(0.0, PI, 0.86 * self.tall, 0.98 * self.tall), GOLD_HI)
            .flat();
        // (a jewel under every point, ruby and sapphire)
        for i in 0..4 {
            let a = PI * (f64::from(i) + 0.5) / 4.0;
            let c = self.rim(a, 0.6 * self.tall);
            let r = 0.21 * self.tall.min(1.5);
            let thin = 0.35 + 0.65 * sin(a);
            t.oval(c, 1.25 * r * thin, 1.25 * r, GOLD_LO).flat();
            t.oval(c, r * thin, r, if i % 2 == 0 { RED } else { SAPPHIRE }).flat();
            t.dot((c.0 - 0.3 * r, c.1 + 0.35 * r), 0.24 * r, WHITE).flat();
        }
        t.slab(&self.wall(-0.04, PI + 0.04, -0.12 * self.tall, 0.3 * self.tall), LINEN);
        for i in 0..11 {
            let a = PI * (f64::from(i) + 0.5) / 11.0;
            let c = self.rim(a, 0.09 * self.tall);
            t.oval(c, 0.05 * self.tall * (0.4 + 0.6 * sin(a)), 0.1 * self.tall, FUR)
                .flat();
        }
        fx.tool(t);
    }
}

/// A crown just as big as a head, from the front, its foot at `at`, `k` balls to each side, turned by `turn`.
fn little_crown(fx: &mut Fx, at: P3, k: f64, turn: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, turn).scaled(k, k));
    t.slab(
        &[
            (-0.92, 0.1),
            (-1.12, 1.0),
            (-0.56, 0.62),
            (0.0, 1.28),
            (0.56, 0.62),
            (1.12, 1.0),
            (0.92, 0.1),
        ],
        GOLD,
    )
    .metal();
    for p in [(-1.12, 1.04), (0.0, 1.34), (1.12, 1.04)] {
        t.dot(p, 0.17, LINEN);
    }
    t.slab(&[(-0.96, -0.12), (0.96, -0.12), (0.98, 0.24), (-0.98, 0.24)], LINEN);
    for i in 0..5 {
        t.oval((0.38 * (f64::from(i) - 2.0), 0.05), 0.05, 0.1, FUR).flat();
    }
    t.dot((0.0, 0.52), 0.17, RED).flat();
    for x in [-0.52, 0.52] {
        t.dot((x, 0.44), 0.12, SAPPHIRE).flat();
    }
    fx.tool(t);
}

/// The herald's long trumpet at its mouth, a banner on it, blown up at `blow` (0 to 1).
fn long_trumpet(fx: &mut Fx, s: &Strike, k: f64, blow: f64) {
    if k < 0.05 {
        return;
    }
    let d = s.dir();
    let a = 0.34 + 0.05 * blow;
    let mouth = (s.me.0 + 0.8 * d, s.me.1 + 0.1);
    let way = if d > 0.0 { -a } else { PI + a };
    let mut t = Tool::new(Place::along(up(mouth, MID + 0.9), way).scaled(k * (1.0 + 0.05 * blow), k));
    // its cloth hangs down and flaps with every blast
    let flap = |x: f64| 0.12 * sin(9.0 * s.t + 3.0 * x) * (0.4 + blow);
    let cloth = |x0: f64, x1: f64, y0: f64, y1: f64| -> Vec<P> {
        vec![(x0, y0), (x1, y0), (x1 - 0.1 + flap(x1), y1), (x0 - 0.1 + flap(x0), y1)]
    };
    t.slab(&cloth(0.7, 2.5, -0.05, -1.75), RED);
    t.slab(&cloth(1.35, 1.85, -0.05, -1.75), LINEN).flat();
    t.slab(&cloth(0.7, 2.5, -1.5, -1.75), GOLD).flat();
    t.rod((0.0, 0.0), (3.3, 0.0), 0.14, GOLD).metal();
    t.dot((0.0, 0.0), 0.2, GOLD);
    t.bell(3.0, 4.1, 0.15, 0.78, 0.3, GOLD);
    fx.tool(t);
}

fn crown_fits(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let l = Lane::of(s);
    let struck = s.blows.first();
    // (whom it misses or bursts, it still gets its crown made to measure)
    let nobody = struck.is_none() || bursts(s);
    let d = s.dir();
    // a fanfare; it takes the trumpet down, and looks up
    let blows = [-4.0, -3.5, -3.0].map(|b| fade(s.since(b), if b > -3.1 { 0.5 } else { 0.22 }));
    let blow = blows[0].max(blows[1]).max(blows[2]);
    long_trumpet(fx, s, pop(s.on(-4.45, -4.1)) * (1.0 - ei(s.on(-2.4, -2.1))), blow);
    for (i, b) in [-4.0, -3.5, -3.0].into_iter().enumerate() {
        let a = if d > 0.0 { -0.34 } else { PI + 0.34 };
        let bell = off((s.me.0 + 0.8 * d, s.me.1 + 0.1), a, 4.4, 0.0);
        fx.blast(
            up(bell, MID + 1.0),
            a,
            if i == 2 { 3.4 } else { 2.3 },
            0.5,
            GOLD,
            seg(s.since(b), 0.0, 0.35),
            5,
        );
    }
    let bow = eio(s.on(-0.3, 0.1)) * (1.0 - eio(s.on(0.45, 0.8))) + eio(s.on(3.25, 3.55)) * (1.0 - eio(s.on(4.1, 4.4)));
    let strokes = HAMMERS.map(|b| fade(s.since(b), 0.25));
    herald(
        fx,
        s,
        &l,
        &Herald {
            bow,
            push: 0.24 * sin(TAU * 3.0 * s.on(-2.5, -2.0)),
            press: 0.5 * blow + 0.5 * bump(s.on(-2.6, -1.9)) + 0.8 * strokes[0].max(strokes[1]).max(strokes[2]),
        },
    );
    // it gets dark, for something is over them; its shadow looks here, looks there, and there it is
    let night = eio(s.on(LOOKS - 0.4, LOOKS + 0.2)) * (1.0 - eio(s.on(0.0, 0.8)));
    if night > 0.01 {
        fx.dim(0.42 * night);
    }
    let falls = ei(s.on(-DROPS_IN, 0.0));
    let w = WIDTHS[0];
    if s.b > LOOKS && s.age < 0.0 {
        // (over the herald itself first; it shakes its head; past the enemy, and back)
        let to = |x: f64, a: f64, b: f64| x * eio(s.on(a, b));
        let x = to(l.long + 2.4, -2.05, -1.45) - to(2.4, -1.25, FINDS);
        let c = l.at(x, 0.0);
        let k = lerp(0.7, 1.0, falls) * pop(s.on(LOOKS, LOOKS + 0.25));
        shadow(fx, c, w * k, lerp(0.66, 0.85, falls));
    }
    // CLANG; and at every stroke it is a size smaller, till it sits
    let i = HAMMERS.iter().filter(|&&h| s.b >= h).count();
    let since = if i == 0 { s.now } else { s.since(HAMMERS[i - 1]) };
    let fits = i == 3;
    let from = if i == 0 { WIDTHS[0] } else { WIDTHS[i - 1] };
    let squeeze = eo(seg(since, 0.0, 0.09));
    let w = lerp(from, WIDTHS[i], if i == 0 { 1.0 } else { squeeze });
    let tall = lerp(1.5, 1.05, seg(WIDTHS[0] - w, 0.0, 3.0));
    let shake = 0.05 * ring(since, 3.0, 0.5);
    let tilt = d
        * (0.1 * ring(since, 2.5, 0.7) * if i == 2 { -1.0 } else { 1.0 }
            + 0.09 * f64::from(u8::from(i == 1)) * squeeze
            - 0.06 * f64::from(u8::from(i == 2)) * squeeze);
    let c = Crown {
        at: (l.c.0, l.c.1 + 0.55 - 15.5 * (1.0 - falls)),
        h: LOW + 0.2 + 5.0 * (1.0 - falls),
        w: w * (1.0 + shake),
        tall: tall * (1.0 - 2.0 * shake),
        tilt,
    };
    let falling = s.b > -DROPS_IN && s.age < 0.0;
    let round = s.age >= 0.0 && !(fits && since > 0.05);
    if falling || round {
        c.far(fx);
        c.near(fx, if falling { HIGH } else { MID + 0.6 });
    }
    if s.age >= 0.0 {
        fx.shock(l.c, 7.5, seg(s.age, 0.0, 0.5), GOLD_HI);
        fx.ripple(
            l.c,
            lerp(2.0, 9.0, seg(s.age, 0.0, 0.5)),
            1.6,
            2.0,
            0.22 * fade(s.age, 0.5),
        );
        for j in 0..10u64 {
            let a = TAU * (j as f64 + rnd(s.seed, j)) / 10.0;
            let u = seg(s.age, 0.0, 0.7);
            fx.puff(
                up(
                    (
                        l.c.0 + (4.6 + 1.4 * eo(u)) * cos(a),
                        l.c.1 + 0.6 + (2.5 + 0.9 * eo(u)) * sin(a),
                    ),
                    0.5,
                ),
                0.9,
                DUSTY,
                u,
                s.seed + j,
            );
        }
    }
    hammers(fx, s, &l);
    if fits {
        let u = seg(since, 0.0, 0.9);
        fx.flash(up((l.c.0, l.c.1 - 1.0), HIGH), GOLD_HI, 0.6, 5.0, since);
        fx.star(up((l.c.0, l.c.1 - 0.6), MID - 0.1), 3.6, GOLD, since, s.seed + 3);
        for (n, col) in [GOLD, RED_HI, LINEN, SAPPHIRE].into_iter().enumerate() {
            fx.scraps(
                up((l.c.0, l.c.1 - 1.4), HIGH),
                since,
                1.1,
                7,
                9.0,
                col,
                s.seed + n as u64,
            );
        }
        glint(fx, (l.c.0 + 0.7, l.c.1 - 1.9), 1.9 * (1.0 - 0.2 * u), since - 0.18);
        if nobody && since > 0.1 {
            walks_off(fx, s, &l, since);
        }
    }
    let Some(b) = struck.filter(|b| !(b.popped && b.landed())) else {
        return;
    };
    // it looks after the shadow; the shock throws it up; it peeps over the rim, and goes under with every stroke
    let afraid = s.on(LOOKS + 0.4, FINDS) * (1.0 - s.on(-0.05, 0.0));
    let hop = bump(seg(s.age, 0.0, 0.42)) * f64::from(u8::from(s.age >= 0.0));
    let mut pose = pancake(0.0);
    pose.off = (0.05 * afraid * sin(55.0 * s.t), 0.0);
    pose.lift = 1.5 * hop;
    pose.squash = -0.1 * afraid - 0.3 * strokes[0].max(strokes[1]) - 0.45 * strokes[2]
        + 0.2 * ring(s.since(0.95), 3.0, 0.3) * f64::from(u8::from(i == 0));
    pose.size = 1.0 + 0.1 * strokes[2];
    fx.pose(b.ball, pose);
}

/// The crown's shadow on the page: a crown as everybody draws it, `w` balls to each side of `c`; the nearer it is, the
/// sharper (`a`).
fn shadow(fx: &mut Fx, c: P, w: f64, a: f64) {
    const CROWN: [P; 11] = [
        (-0.86, 0.46),
        (-1.08, -0.34),
        (-0.8, -0.1),
        (-0.62, -0.52),
        (-0.3, -0.06),
        (0.0, -0.62),
        (0.3, -0.06),
        (0.62, -0.52),
        (0.8, -0.1),
        (1.08, -0.34),
        (0.86, 0.46),
    ];
    let at = |(x, y): P, k: f64| (c.0 + w * k * x, c.1 + w * k * (y + 0.02));
    let shape = |k: f64| -> Vec<P> { CROWN.iter().map(|&p| at(p, k)).collect() };
    let mut pen = fx.stain();
    pen.poly(&shape(1.0), INK, a);
    for i in [1usize, 3, 5, 7, 9] {
        pen.disc(at((CROWN[i].0, CROWN[i].1 - 0.05), 1.0), 0.09 * w, INK, a);
    }
}

/// `away`, where a giant glove hangs between its strokes, or as far beside that as it takes to leave a ball in sight that
/// is struck too: by the splash, or by what flies on of the crowned one.
fn out_of_the_way(s: &Strike, l: &Lane, away: P) -> P {
    // half a glove and a ball
    const CLEAR: P = (3.5, 3.6);
    let crowned = s.blows.first().map(|b| b.ball);
    let mut x = away.0;
    for b in s.blows.iter().filter(|b| Some(b.ball) != crowned) {
        let p = (b.at.0 - l.c.0, b.at.1 - l.c.1);
        if (away.1 - p.1).abs() < CLEAR.1 && (x - p.0).abs() < CLEAR.0 {
            x = p.0 + CLEAR.0 * away.0.signum();
        }
    }
    (x, away.1)
}

/// The giant gloves on their gold rods, that come from above: left, right, and both.
fn hammers(fx: &mut Fx, s: &Strike, l: &Lane) {
    let d = s.dir();
    for (j, side) in [-d, d].into_iter().enumerate() {
        // each hangs over its side and comes down on its own beat; the last stroke comes from both sides at once
        // (they come and go one after the other: so much white in one frame would be a flash)
        let late = 0.2 * j as f64;
        let hangs = eio(s.on(0.28 + late, 0.85 + late)) * (1.0 - eio(s.on(3.45 + late, 4.2 + late)));
        if hangs < 0.02 {
            continue;
        }
        let stroke = |b: f64| ei(s.on(b - 0.2, b)) * (1.0 - eio(s.on(b + 0.1, b + 0.6)));
        let down = stroke(HAMMERS[j]).max(stroke(HAMMERS[2]));
        let over = eio(s.on(HAMMERS[j] + 0.1, HAMMERS[j] + 0.6));
        let w = WIDTHS[j + 1];
        let hit = along((side * (w + 0.95), -1.5), (side * 2.35, -1.5), over);
        let away = along(
            out_of_the_way(s, l, (side * (w + 2.7), -5.4)),
            out_of_the_way(s, l, (side * 4.6, -4.4)),
            over,
        );
        let quiver = 0.08 * sin(40.0 * s.t) * s.on(2.2, 2.75) * (1.0 - s.on(2.8, 2.85));
        let p = along(away, hit, down);
        let at = (l.c.0 + p.0 + quiver, l.c.1 + p.1 - 7.5 * (1.0 - hangs));
        let to = angle(away, hit);
        let way = lerp(PI / 2.0, to, 0.75);
        glove(fx, up(at, HIGH + 0.2), way, 1.35, 12.0);
        if down > 0.1 && down < 0.98 {
            let back = off(at, way, -2.4, 0.0);
            fx.streaks(up(back, HIGH), way, 2.6, 1.5, WHITE, 0.6 * down);
        }
    }
    for (j, b) in HAMMERS.into_iter().enumerate().take(2) {
        let side = if j == 0 { -d } else { d };
        let w = WIDTHS[j + 1];
        fx.star(
            up((l.c.0 + side * (w + 0.1), l.c.1 - 0.2), HIGH + 0.4),
            1.0,
            WHITE,
            s.since(b),
            s.seed + j as u64,
        );
        fx.chips(
            up((l.c.0 + side * w, l.c.1), HIGH),
            None,
            s.since(b),
            0.6,
            6,
            8.0,
            GOLD,
            s.seed + 9 + j as u64,
        );
    }
}

/// There is no head left for it: the crown puts out two little boots, looks round, and walks off.
fn walks_off(fx: &mut Fx, s: &Strike, l: &Lane, since: f64) {
    let goes = seg(since, 0.35, 1.1);
    let d = s.dir();
    let at = (l.c.0 + d * 4.0 * goes, l.c.1 + 0.2 - 0.25 * bump((5.0 * goes).fract()));
    let step = sin(TAU * 2.5 * goes);
    let mut t = Tool::new(Place::facing(up(at, MID + 0.4), 0.0));
    for (x, up_) in [(-0.35, step), (0.35, -step)] {
        t.rod((x, 0.1), (x, -0.42 + 0.16 * up_), 0.1, SEAM);
        t.oval((x + 0.12 * d, -0.5 + 0.16 * up_), 0.27, 0.16, FUR);
    }
    fx.tool(t);
    little_crown(fx, up(at, MID + 0.5), 0.9 * pop(seg(since, 0.0, 0.15)), 0.12 * step);
}

/// What the crown's rim leaves in the page.
fn dent(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.iter().find(|b| b.landed()) else {
        return;
    };
    let c = (b.at.0, b.at.1 + 0.55);
    let (w, n) = (WIDTHS[0], 28);
    let rim = |r: f64| -> Vec<P> {
        (0..=n)
            .map(|i| {
                let a = TAU * f64::from(i) / f64::from(n);
                (c.0 + w * r * cos(a), c.1 + 0.5 * w * r * sin(a))
            })
            .collect()
    };
    fx.stain().stroke(&rim(1.0), 0.3, 0.3, INK, 0.3);
    fx.light().stroke(&rim(1.05), 0.08, 0.08, WHITE, 0.3);
}

// ---- the honours

/// How high on a head a hat sits, balls from its middle; and when the helmet is on, beats after the sword.
const HEAD: f64 = 0.62;
const HELMETED: f64 = 0.34;

/// A glint at `at`, `r` balls long, `age` seconds old.
fn glint(fx: &mut Fx, at: P, r: f64, age: f64) {
    let u = seg(age, 0.0, 0.45);
    if age < 0.0 || u >= 1.0 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, HIGH), 0.5 * u - 0.2));
    for (c, k, turn) in [((0.0, 0.0), 1.0, 0.0), ((0.6 * r, 0.55 * r), 0.45, 0.2)] {
        let long = r * k * bump(0.1 + 0.9 * u);
        let pts: Vec<P> = (0..8)
            .map(|i| {
                polar(
                    c,
                    turn + TAU * f64::from(i) / 8.0,
                    if i % 2 == 0 { long } else { 0.17 * long },
                )
            })
            .collect();
        t.slab(&pts, WHITE).flat();
    }
    fx.tool(t);
}

/// A medal on its ribbon, which hangs from `at` turned by `swing`.
fn medal(fx: &mut Fx, at: P3, swing: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, swing).scaled(k, k));
    t.slab(&[(-0.34, 0.16), (0.34, 0.16), (0.2, -0.42), (-0.2, -0.42)], RED);
    t.slab(&[(-0.1, 0.16), (0.1, 0.16), (0.08, -0.42), (-0.08, -0.42)], LINEN)
        .flat();
    t.dot((0.0, -0.72), 0.42, GOLD);
    t.dot((0.0, -0.72), 0.27, GOLD_LO).flat();
    t.dot((-0.04, -0.68), 0.19, GOLD_HI).flat();
    fx.tool(t);
}

/// A knight's helmet on a head as big as `r`, its rim across the middle of that; `shut` how far its visor is down.
fn helmet(fx: &mut Fx, at: P3, turn: f64, r: f64, shut: f64) {
    let mut t = Tool::new(Place::facing(at, turn).scaled(r, r));
    let dome = |r: f64, a0: f64, a1: f64| -> Vec<P> {
        (0..=20)
            .map(|i| {
                let a = lerp(a0, a1, f64::from(i) / 20.0);
                (r * cos(a), 0.05 + 1.02 * r * sin(a))
            })
            .collect()
    };
    // its plume first: red, from the top of it back and down
    t.taper(
        &[(0.1, 1.1), (0.02, 1.62), (-0.4, 1.86), (-0.86, 1.72), (-1.14, 1.34)],
        0.2,
        0.34,
        RED_HI,
    );
    t.taper(
        &[(0.1, 1.2), (-0.06, 1.56), (-0.42, 1.72), (-0.8, 1.58)],
        0.06,
        0.05,
        RED_LO,
    )
    .flat();
    t.slab(&dome(1.16, 0.0, PI), STEEL);
    t.slab(&dome(1.02, 0.62 * PI, 0.92 * PI), STEEL_HI).flat();
    t.slab(&dome(1.1, 0.02 * PI, 0.2 * PI), STEEL_LO).flat();
    t.bar(-0.1, 0.4, 0.1, 1.2, GOLD).flat();
    // the visor on its two pins: up over the brow, or down over the whole face
    let y = lerp(0.52, -0.26, shut);
    let h = lerp(0.3, 0.46, shut);
    let w = lerp(1.06, 1.2, shut);
    t.slab(
        &[
            (-w, y + h),
            (w, y + h),
            (w + 0.04, y),
            (0.74 * w, y - h),
            (0.0, y - 1.3 * h),
            (-0.74 * w, y - h),
            (-w - 0.04, y),
        ],
        STEEL,
    );
    t.slab(
        &[
            (-0.94 * w, y + 0.86 * h),
            (0.94 * w, y + 0.86 * h),
            (0.94 * w, y + 0.5 * h),
            (-0.94 * w, y + 0.5 * h),
        ],
        STEEL_HI,
    )
    .flat();
    // its ridge, and to both sides of it a slit, as an eye is that sleeps
    t.slab(
        &[
            (-0.09, y + h),
            (0.09, y + h),
            (0.05, y - 1.24 * h),
            (-0.05, y - 1.24 * h),
        ],
        STEEL_LO,
    )
    .flat();
    if shut > 0.3 {
        for x in [-0.55, 0.55] {
            t.taper(
                &[
                    (x - 0.32, y + 0.1),
                    (x - 0.14, y - 0.07),
                    (x + 0.14, y - 0.07),
                    (x + 0.32, y + 0.1),
                ],
                0.075,
                0.075,
                FUR,
            )
            .flat();
        }
    }
    for x in [-1.13, 1.13] {
        t.dot((x, 0.12), 0.17, GOLD);
    }
    fx.tool(t);
}

/// What a ball has of the herald's honours: medals along its lower rim, and on its head whatever hats it was given, one on
/// the other, to the end of the match. When it pops, they lie round its mat.
fn honours(fx: &mut Fx, k: &Kept) {
    let beats = |age: f64| age / k.beat;
    let r = k.size * (1.0 + 0.09 * k.lift);
    let c = k.at;
    let gone = k.gone.unwrap_or(-1.0);
    // (what would come to it when it was gone already does not come)
    let had = |on: f64| on >= gone.max(0.0);
    let medals = (k.had.iter()).filter(|(level, age)| level.is_none() && had(age - PINS * k.beat));
    const PLACES: [f64; 5] = [0.0, 0.62, -0.62, 1.2, -1.2];
    for (i, (_, age)) in medals.enumerate().take(PLACES.len()) {
        let a = PI / 2.0 - PLACES[i] + k.roll;
        let at = polar(c, a, 0.82 * r);
        let sways = 0.12 * sin(TAU * k.t / (2.0 * k.beat) + i as f64);
        let swing = 0.35 * ring(age - PINS * k.beat, 2.0, 1.0) + sways - 0.5 * PLACES[i];
        if gone < 0.0 {
            medal(fx, up(at, MID + 0.4), swing, 0.86 * r);
        } else {
            let (p, turn) = thrown(at, (c.0 + 0.9 * PLACES[i], c.1 + 1.5), 1.4, gone, i as u64 + 1);
            medal(fx, up(p, LOW), swing + turn, 0.8);
        }
    }
    // the hats in the order they came, each once
    let mut hats: Vec<(Level, f64)> = Vec::new();
    for &(level, age) in &k.had {
        let Some(level) = level else { continue };
        let from = match level {
            Level::Lv2 => HELMETED,
            Level::Lv3 => HATTED,
            Level::Low => HAMMERS[2] + 0.06,
        };
        let on = age - from * k.beat;
        if had(on) && !hats.iter().any(|h| h.0 == level) {
            hats.push((level, on));
        }
    }
    hats.sort_by(|a, b| b.1.total_cmp(&a.1));
    let up_ = k.roll - PI / 2.0;
    let flat = 1.0 + k.squash * sin(k.way) * sin(k.way);
    let mut high = 0.0;
    for (i, &(level, on)) in hats.iter().enumerate() {
        // the higher, the further it sways
        let lands = ring(on, 3.0, 0.45);
        let sway = 0.035 * i as f64 * sin(TAU * k.t / (4.0 * k.beat) + 0.8 * i as f64);
        let at = off(c, up_, r * flat * (HEAD + high), r * 1.6 * sway * high);
        let turn = k.roll + sway;
        let (at, turn, h) = if gone < 0.0 {
            (at, turn, MID + 0.2 + 0.05 * i as f64)
        } else {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let (p, turn) = thrown(
                at,
                (c.0 + 1.7 * side, c.1 + 0.6 + 0.5 * i as f64),
                3.0,
                gone,
                9 + i as u64,
            );
            (p, turn, LOW)
        };
        match level {
            Level::Lv2 => {
                let shut = eio(seg(beats(on + HELMETED * k.beat), 1.35, 1.5)) * (1.0 - eio(seg(beats(on), 8.4, 8.8)));
                let place = off(c, up_, r * flat * high, 0.0);
                let p = if gone < 0.0 { place } else { at };
                helmet(fx, up(p, h), turn, r * (1.0 + 0.1 * lands), shut);
                high += 0.72;
            }
            Level::Lv3 => {
                let mut t = Tool::new(
                    Place::facing(up(at, h), turn)
                        .scaled(1.12 * r * (1.0 - 0.2 * lands), 1.12 * r * (1.0 + 0.2 * lands)),
                );
                bearskin(&mut t, (0.0, -0.24), 1.0);
                fx.tool(t);
                high += 1.36;
            }
            Level::Low => {
                little_crown(fx, up(at, h), 0.92 * r * (1.0 + 0.12 * lands), turn);
                high += 0.78;
            }
        }
    }
}

/// Where a thing is that flew off `from` when its ball popped, `gone` seconds ago, and lies at `to` in the end, and how far
/// it is turned.
fn thrown(from: P, to: P, high: f64, gone: f64, n: u64) -> (P, f64) {
    let u = seg(gone, 0.0, 0.55);
    let p = along(from, to, u);
    let turn = rnd2(n, 3) * (0.5 + 5.0 * (1.0 - u) * u);
    ((p.0, p.1 - high * bump(u) - 0.3 * bump(seg(gone, 0.55, 0.75))), turn)
}
