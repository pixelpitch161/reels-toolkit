//! BAGPIPES' show ([`Show`]): the four attacks of its kit as Bar Fight's page draws them: the Highland games on a sheet of
//! music, in the tartan and with the drones of its Boxing.
//!
//! - Ordinary, Bag inflate (area), from its Boxing: it blows up a tartan bag, breath by breath, and lets it go, and what
//!   comes of it is by turns: a golf bag, its drones the clubs, and who is meant stands on a tee: hole in one, and the turf
//!   lands on its neighbours; Nessie, who takes it up on her nose, and all that is left of her is one bad photograph;
//!   a cushion, that goes the wrong way first, round its own piper, and ends under whoever it was meant for.
//! - LV2, WAR CRY (big ring), new: a ram in a kilt scrapes the page, charges and butts; the kilt flies off it, opens into
//!   the wheel and knocks round whoever it reaches, and there stands the ram, shorn, and one sees what it wears under it.
//! - LV3, HIGHLAND FLING (2 shots), new: a stone rolls to the ball's feet: tock. Then the caber comes down across it, and
//!   that is a seesaw: a curling stone on the near end, and up goes who sits on the far one.
//! - LOW, BAG BURST (wave), its Boxing's name and end: the bag swells over half of the page, a thistle pricks it, and
//!   the whole tartan comes down over the enemies like a tablecloth, who is knocked out bursts through it, and it is
//!   pulled away again from under them.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2,
    seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Col, Fx, HIGH, Hit, INK, LOW, MID, On, P3, Place, Pose, SCRAP, Shot, Show, Strike, Tool, WHITE, blob, hex,
    jagged, mix, thud, up,
};

/// A stripe's piece: where it begins, on both its edges, and where it ends.
type Span = ((f64, f64), (f64, f64));

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(lets_go).hit(HIGHLAND),
    lv2: Act::new(war_cry).marks(rosette).hit(HIGHLAND),
    lv3: Act::new(caber).marks(dent).hit(HIGHLAND),
    low: Act::new(bag_burst).marks(dyed).hit(HIGHLAND),
    wears: None,
};

const HIGHLAND: Hit = Hit::FULL.in_col(hex(0x5fdc7a));
/// The tartan: its dark and its light green, its red and its gold.
const DARK: Col = hex(0x1a5c30);
const GREEN: Col = hex(0x2f8f48);
const LIGHT: Col = hex(0x58cc68);
const RED: Col = hex(0xd8342f);
const GOLD: Col = hex(0xf6cc48);
const IVORY: Col = hex(0xf2ead6);
const WOOD: Col = hex(0x2c2430);
const BREATH: Col = hex(0xf4f8f2);

/// Tartan over the tool `t` wherever `reach` says there is cloth: `reach(true, x)` gives the ends of the cloth up and down
/// at `x`, `reach(false, y)` those from left to right at `y`. `wide` is one repeat of it, counted from `org`; `holes` are
/// torn in it (each round its middle, so far).
#[allow(clippy::too_many_arguments)] // a cloth's own numbers
fn weave(
    t: &mut Tool,
    org: P,
    x: (f64, f64),
    y: (f64, f64),
    wide: f64,
    reach: &dyn Fn(bool, f64) -> Option<(f64, f64)>,
    holes: &[(P, f64)],
) {
    let mut stripe = |upright: bool, at: f64, w: f64, col: Col| {
        let (lo, hi) = if upright { x } else { y };
        let at = at + if upright { org.0 } else { org.1 };
        let (a, b) = (at - w / 2.0, at + w / 2.0);
        if a < lo || b > hi {
            return;
        }
        let (Some(p), Some(q)) = (reach(upright, a), reach(upright, b)) else {
            return;
        };
        let whole = [(p, q)];
        let torn: Vec<Span>;
        let parts: &[Span] = if holes.is_empty() {
            &whole
        } else {
            torn = apart((p.0.max(q.0), p.1.min(q.1)), (a, b), upright, holes)
                .into_iter()
                .map(|i| (i, i))
                .collect();
            &torn
        };
        for &(p, q) in parts {
            let pts = if upright {
                [(a, p.0), (b, q.0), (b, q.1), (a, p.1)]
            } else {
                [(p.0, a), (q.0, b), (q.1, b), (p.1, a)]
            };
            t.slab(&pts, col).flat();
        }
    };
    let lines = |lo: f64, hi: f64| {
        let first = (lo / wide).floor() as i32;
        let last = (hi / wide).ceil() as i32;
        first..=last
    };
    let (x, y) = ((x.0 - org.0, x.1 - org.0), (y.0 - org.1, y.1 - org.1));
    for i in lines(y.0, y.1) {
        stripe(false, wide * f64::from(i), 0.44 * wide, GREEN);
    }
    for i in lines(x.0, x.1) {
        stripe(true, wide * f64::from(i), 0.44 * wide, GREEN);
    }
    for i in lines(y.0, y.1) {
        stripe(false, wide * f64::from(i), 0.13 * wide, LIGHT);
        stripe(false, wide * (f64::from(i) + 0.5), 0.12 * wide, RED);
    }
    for i in lines(x.0, x.1) {
        stripe(true, wide * f64::from(i), 0.13 * wide, LIGHT);
        stripe(true, wide * (f64::from(i) + 0.5), 0.12 * wide, RED);
        stripe(true, wide * (f64::from(i) + 0.27), 0.06 * wide, GOLD);
    }
    for i in lines(y.0, y.1) {
        stripe(false, wide * (f64::from(i) + 0.27), 0.06 * wide, GOLD);
    }
}

/// What is left of a strip of cloth from `ends.0` to `ends.1`, as wide as from `side.0` to `side.1`, between the `holes`.
fn apart(ends: (f64, f64), side: (f64, f64), upright: bool, holes: &[(P, f64)]) -> Vec<(f64, f64)> {
    let mut left = vec![ends];
    for &(c, r) in holes {
        let (o, m) = if upright { (c.0, c.1) } else { (c.1, c.0) };
        let far = o.clamp(side.0, side.1) - o;
        let h = r * r - far * far;
        if h <= 0.0 {
            continue;
        }
        let h = h.sqrt();
        left = left
            .into_iter()
            .flat_map(|(a, b)| [(a, b.min(m - h)), (a.max(m + h), b)])
            .filter(|(a, b)| b - a > 0.04)
            .collect();
    }
    left
}

/// How a bag is just now: how full (its radius in balls), and how its drones wag.
#[derive(Clone, Copy)]
struct Bag {
    r: f64,
    wag: f64,
    /// It is strained: its seams show.
    tight: f64,
}

/// A drone from `from` to `to`: black wood, rings of ivory, and its bell.
fn drone(t: &mut Tool, from: P, to: P, k: f64) {
    let a = angle(from, to);
    let long = dist(from, to);
    let mut piece = |on: (f64, f64), r: (f64, f64), col: Col| {
        t.slab(
            &[
                off(from, a, on.0, -r.0),
                off(from, a, on.1, -r.1),
                off(from, a, on.1, r.1),
                off(from, a, on.0, r.0),
            ],
            col,
        )
        .flat();
    };
    piece((0.0, long), (0.17 * k, 0.12 * k), WOOD);
    piece((0.8 * long, long), (0.12 * k, 0.25 * k), WOOD);
    piece((0.05 * long, 0.92 * long), (0.03 * k, 0.03 * k), hex(0x6a5a72));
    for v in [0.4, 0.7] {
        piece((v * long, v * long + 0.12 * k), (0.21 * k, 0.21 * k), IVORY);
    }
    piece((long - 0.02 * k, long + 0.13 * k), (0.28 * k, 0.28 * k), IVORY);
}

/// The tartan bag with its three drones, its middle at `at`, its blowpipe behind it (it flies along `way`).
fn bag(fx: &mut Fx, at: P3, way: f64, b: Bag) {
    if b.r < 0.1 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way));
    let (rx, ry) = (1.12 * b.r, 0.96 * b.r);
    let k = (0.55 * b.r).clamp(0.55, 1.5);
    // the drones stand up out of it, behind its cloth, a gold cord from one to the next
    let mut cord = vec![];
    for (i, (a, long)) in [(2.0, 2.5), (1.57, 1.8), (1.14, 1.55)].into_iter().enumerate() {
        let a = a + b.wag * (0.35 + 0.12 * i as f64);
        let from = (0.8 * rx * cos(a), 0.8 * ry * sin(a));
        drone(&mut t, from, polar(from, a, long * k + 0.2 * b.r), k);
        cord.push(polar(from, a, 0.62 * (long * k + 0.2 * b.r)));
    }
    t.taper(&cord, 0.06 * k, 0.06 * k, GOLD);
    // the pipe it is blown by
    t.taper(
        &[(-0.9 * rx, 0.0), (-1.18 * rx - 0.5 * k, -0.1 * k)],
        0.2 * k,
        0.15 * k,
        WOOD,
    );
    t.taper(
        &[(-1.18 * rx - 0.42 * k, -0.08 * k), (-1.18 * rx - 0.62 * k, -0.12 * k)],
        0.2 * k,
        0.2 * k,
        IVORY,
    );
    let half = |x: f64| ((1.0 - (x / rx) * (x / rx)).max(0.0)).sqrt() * ry * (1.0 + 0.12 * x / rx);
    let shape: Vec<P> = (0..32)
        .map(|i| {
            let a = TAU * f64::from(i) / 32.0;
            let x = rx * cos(a);
            (
                x,
                half(x) * sin(a).signum() * if sin(a).abs() < 1e-9 { 0.0 } else { 1.0 },
            )
        })
        .collect();
    t.slab(&shape, DARK);
    let inner: Vec<P> = shape.iter().map(|p| (0.985 * p.0, 0.985 * p.1)).collect();
    t.slab(&inner, DARK).flat();
    let reach = |upright: bool, v: f64| -> Option<(f64, f64)> {
        if upright {
            let h = half(v) - 0.05;
            (h > 0.08).then_some((-h, h))
        } else {
            let u = 1.0 - (v / ry) * (v / ry);
            (u > 0.02).then(|| {
                let w = rx * u.sqrt() - 0.05;
                (-w, w)
            })
        }
    };
    // (the cloth stretches as it fills)
    weave(
        &mut t,
        (0.0, 0.0),
        (-0.97 * rx, 0.97 * rx),
        (-0.95 * ry, 0.95 * ry),
        (0.74 * b.r).max(0.7),
        &reach,
        &[],
    );
    fx.tool(t);
    // the light on it, and its seam
    let place = Place::along(at, way);
    let shine: Vec<(P, f64)> = (0..=8)
        .map(|i| {
            let a = 1.75 + 0.9 * f64::from(i) / 8.0;
            (
                place.point((0.74 * rx * cos(a), 0.74 * ry * sin(a))),
                0.09 * b.r * sin(PI * f64::from(i) / 8.0) + 0.01,
            )
        })
        .collect();
    fx.band(at.2 + 0.05, shine, WHITE, 0.0, false, 0.55);
    if b.tight > 0.0 {
        for i in 0..5 {
            let x = rx * (0.34 * f64::from(i) - 0.68);
            let h = half(x);
            let seam = vec![
                (place.point((x, h)), 0.02),
                (place.point((x + 0.05, 0.72 * h)), 0.09),
                (place.point((x, 0.45 * h)), 0.01),
            ];
            fx.band(at.2 + 0.05, seam, IVORY, 0.0, false, 0.9 * b.tight);
        }
    }
}

/// The bag with nothing in it any more: a limp rag round `at`, `k` big, its drones lying about; `blows` how much its
/// hem still flutters.
fn rag(fx: &mut Fx, at: P3, way: f64, k: f64, blows: f64, now: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    for (i, (a, long)) in [(2.5, 1.7), (1.75, 1.45), (0.9, 1.3)].into_iter().enumerate() {
        let a = a + blows * 0.5 * sin(24.0 * now + 2.0 * i as f64);
        let from = (0.8 * cos(a), 0.7 * sin(a));
        drone(&mut t, from, polar(from, a + 0.25, long), 0.8 * k);
    }
    let shape: Vec<P> = (0..30)
        .map(|i| {
            let a = TAU * f64::from(i) / 30.0;
            let r =
                1.0 + 0.13 * sin(3.0 * a + 0.6) + 0.09 * sin(5.0 * a + 2.0) + 0.12 * blows * sin(4.0 * a - 26.0 * now);
            (1.42 * r * cos(a), 1.12 * r * sin(a))
        })
        .collect();
    t.slab(&shape, DARK);
    let reach = |upright: bool, v: f64| -> Option<(f64, f64)> {
        // where a line at `v` goes in and out of it
        let mut ends: Option<(f64, f64)> = None;
        for i in 0..shape.len() {
            let (p, q) = (shape[i], shape[(i + 1) % shape.len()]);
            let (p, q) = if upright { (p, q) } else { ((p.1, p.0), (q.1, q.0)) };
            if (p.0 - v) * (q.0 - v) < 0.0 {
                let c = lerp(p.1, q.1, (v - p.0) / (q.0 - p.0));
                ends = Some(ends.map_or((c, c), |(a, b)| (a.min(c), b.max(c))));
            }
        }
        ends.map(|(a, b)| (a + 0.06, b - 0.06)).filter(|(a, b)| b - a > 0.1)
    };
    weave(&mut t, (0.1, 0.05), (-1.6, 1.6), (-1.3, 1.3), 0.95, &reach, &[]);
    // its folds
    for (p, q) in [
        ((-0.9, 0.35), (0.3, 0.1)),
        ((-0.2, -0.75), (0.75, -0.2)),
        ((0.5, 0.75), (0.95, 0.15)),
    ] {
        t.taper(&[p, q], 0.02, 0.09 * k, INK).flat().glass(0.35);
        t.taper(
            &[off(p, 0.0, 0.05, 0.12), off(q, 0.0, 0.05, 0.12)],
            0.02,
            0.07 * k,
            WHITE,
        )
        .flat()
        .glass(0.4);
    }
    fx.tool(t);
}

/// The middle of what a shot lands on: the ball it hits, or whatever stopped it on its way.
fn lands_by(s: &Strike, shot: &Shot) -> P {
    if let Some(b) = s.blows.iter().find(|b| (b.age - shot.age).abs() < 0.05 && !b.above) {
        return b.at;
    }
    let (touch, way) = shot.at(1.0);
    match shot.on {
        On::Ball | On::Dome => s.aim.unwrap_or(touch),
        On::Note | On::Page => polar(touch, way, 0.7),
    }
}

// ---- Bag inflate: blown up, held, and let go; three ways, by turns

/// When it lets go of the bag.
const GOES: f64 = -2.5;

fn lets_go(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    // (somebody has to stand there who can be carried, or teed up)
    let there = shot.on == On::Ball && s.blows.iter().any(|b| b.slot == 0 && !b.shielded);
    match s.nth % 3 {
        0 if there => tees_off(fx, s, shot),
        1 if there => surfaces(fx, s, shot),
        2 => wrong_way(fx, s, shot),
        _ => wet_slap(fx, s, shot),
    }
    // ---- the piper: a breath, two, three; and out with it
    let to = angle(s.me, shot.at(1.0).0);
    let puffs = breath_in(s, &[-4.0, -3.5, -3.0]);
    fx.pose(
        s.who,
        Pose {
            size: 1.0 + 0.14 * puffs + 0.08 * seg(s.b, -2.8, -2.5) * f64::from(s.b < GOES),
            off: polar((0.0, 0.0), to, -0.3 * bump(s.on(GOES, GOES + 0.5))),
            ..Pose::REST
        },
    );
}

/// How full the bag is while it is blown up: `each` a breath.
fn filled(s: &Strike, each: f64) -> f64 {
    let breath = |b0: f64| pop(s.on(b0, b0 + 0.3));
    0.45 + each * (breath(-4.0) + breath(-3.5) + breath(-3.0))
}

/// Where nobody is, or somebody under a dome: off like a balloon, loops and all, and SLAP, like a wet cloth.
fn wet_slap(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let (touch, way) = shot.at(1.0);
    let to = angle(s.me, touch);
    let ball = lands_by(s, shot);
    let full = filled(s, 0.42);
    // twice round on its way, toward the middle of the page, smaller at the end
    let round = if touch.1 < 0.5 * s.page.1 { 1.0 } else { -1.0 };
    let flies = |u: f64| -> (P, f64) {
        let (p, way) = shot.at(u);
        let (a, wide) = (TAU * 2.0 * u, 1.25 * bump(u).max(0.0).sqrt() * (1.0 - 0.45 * u));
        (
            off(p, way, wide * sin(a) - 0.9 * (1.0 - u), round * wide * (1.0 - cos(a))),
            way + round * a,
        )
    };
    if s.b < 0.0 {
        let u = s.on(GOES, 0.0);
        let r = lerp(full, 0.8, eio(u));
        let (at, turned) = if s.b < GOES {
            (off(s.me, to, 1.35 + 0.95 * full, 0.0), to)
        } else {
            // as a balloon flies: loops and all
            let start = off(s.me, to, 1.35 + 0.95 * full, 0.0);
            let (p, heads) = flies(u);
            (along(start, p, eo(seg(u, 0.0, 0.2))), heads)
        };
        let strained = seg(s.b, -3.2, -2.8) * (1.0 - s.on(GOES, GOES + 0.2));
        let tremble = strained * 0.05 * sin(80.0 * s.now);
        let b = Bag {
            r: r * (1.0 + tremble),
            wag: 0.5 * sin(if s.b < GOES { 3.0 * s.now } else { 21.0 * s.now }) + if s.b < GOES { 0.0 } else { 0.4 },
            tight: strained,
        };
        // what it loses on its way: fat round puffs, the last ones small
        for i in 0..11u64 {
            let v = i as f64 / 11.0;
            let age = s.since(lerp(GOES, 0.0, v));
            if age > 0.0 {
                let q = polar(flies(v).0, flies(v).1, -0.7);
                fx.puff(up(q, 1.1), 1.05 - 0.55 * v, BREATH, seg(age, 0.0, 0.75), s.seed + i);
            }
        }
        bag(fx, up(at, HIGH - 1.0), turned, b);
    } else {
        // slap: like a wet cloth, and all it has left comes out at once
        let age = s.since(0.0);
        let slides = eio(s.on(1.35, 2.0));
        let side = if ball.1 < 0.5 * s.page.1 { 1.0 } else { -1.0 };
        let p = along(polar(ball, way, -0.45), off(ball, way, -1.6, 2.0 * side), slides);
        let last = bump(s.on(0.95, 1.25)) + bump(s.on(2.45, 2.75));
        let k = (0.92 + 0.35 * bump(seg(age, 0.0, 0.16)) + 0.14 * last) * (1.0 - ei(s.on(3.1, 3.4)));
        rag(
            fx,
            up(p, lerp(MID + 0.4, LOW, slides)),
            way + 0.5 + 0.9 * slides * side,
            k,
            fade(age, 0.45) + 0.8 * last,
            s.now,
        );
        gust(fx, s, ball, age);
        for b0 in [0.95, 2.45] {
            // pf.
            whiff(
                fx,
                up(polar(p, way + PI, 1.6), 1.2),
                0.6,
                BREATH,
                s.since(b0),
                s.seed + 60,
            );
        }
    }
    // ---- who is hit is blown up a little too big himself
    if let Some(b) = s.blows.iter().find(|b| b.landed() && !b.popped && !b.shielded) {
        fx.pose(
            b.ball,
            Pose {
                size: 1.0 + 0.2 * bump(seg(b.age, 0.1, 0.5)),
                ..Pose::REST
            },
        );
    }
}

/// The third way: it gets away the wrong way, twice round its own piper; and then the enemy sits down on it.
fn wrong_way(fx: &mut Fx, s: &Strike, shot: &Shot) {
    const LEAVES: f64 = -1.0;
    let (touch, way) = shot.at(1.0);
    let to = angle(s.me, touch);
    let ball = lands_by(s, shot);
    let full = filled(s, 0.42);
    let round = if touch.1 < s.me.1 { 1.0 } else { -1.0 };
    let starts = 1.35 + 0.95 * full;
    let from = polar(s.me, to - round * PI / 2.0, 2.35);
    let last = angle(from, ball);
    let flies = |b: f64| -> (P, f64) {
        if b < LEAVES {
            let u = seg(b, GOES, LEAVES);
            let a = to + round * TAU * 1.75 * lerp(u, u * u, 0.5);
            (
                polar(s.me, a, lerp(starts, 2.35, eo(u))),
                a + round * PI / 2.0 * seg(u, 0.0, 0.12),
            )
        } else {
            let u = seg(b, LEAVES, 0.0);
            let end = polar(ball, last, -2.5);
            let p = along(from, end, lerp(u, u * u, 0.6));
            (off(p, last, 0.0, 0.5 * round * sin(TAU * 1.5 * u) * (1.0 - u)), last)
        }
    };
    let green_air = mix(BREATH, LIGHT, 0.3);
    if s.b < 0.0 {
        let u = s.on(GOES, 0.0);
        let strained = seg(s.b, -3.2, -2.8) * (1.0 - s.on(GOES, GOES + 0.2));
        for i in 0..14u64 {
            let b0 = lerp(GOES, 0.0, i as f64 / 14.0);
            let age = s.since(b0);
            if age > 0.0 {
                let (q, a) = flies(b0);
                fx.puff(
                    up(polar(q, a, -1.2), 1.1),
                    0.95 - 0.03 * i as f64,
                    BREATH,
                    seg(age, 0.0, 0.7),
                    s.seed + i,
                );
            }
        }
        let (at, turned) = flies(s.b);
        let b = Bag {
            r: lerp(full, 1.4, eio(u)) * (1.0 + strained * 0.05 * sin(80.0 * s.now)),
            wag: 0.5 * sin(if s.b < GOES { 3.0 * s.now } else { 21.0 * s.now }) + if s.b < GOES { 0.0 } else { 0.4 },
            tight: strained,
        };
        bag(fx, up(at, HIGH - 1.0), turned, b);
    } else {
        // under him it goes; up he goes; and down on it: at SITS
        const SITS: f64 = 0.95;
        let jet = room_beside(s, ball, PI / 2.0);
        let slides = eo(s.on(0.0, 0.4));
        let at = along(polar(ball, last, -2.5), ball, slides);
        let turned = turn(last, jet + PI, eio(s.on(0.1, 0.7)));
        let sat = s.b - SITS;
        let shakes = seg(sat, 0.0, 0.1) * (1.0 - s.on(SITS + 0.8, SITS + 1.15));
        let left = eio(s.on(SITS + 0.1, SITS + 1.15));
        let r = lerp(1.4 + 0.2 * slides + 0.5 * pop(s.on(SITS, SITS + 0.12)), 1.1, left)
            + 0.08 * shakes * sin(66.0 * s.now);
        if left < 0.97 {
            bag(
                fx,
                up(at, LOW),
                turned,
                Bag {
                    r,
                    wag: 0.25 * sin(5.0 * s.now) + 0.7 * shakes * sin(40.0 * s.now),
                    tight: 1.0 - s.on(SITS, SITS + 0.5),
                },
            );
        } else {
            let k = (1.3 + 0.16 * bump(s.on(2.75, 3.0))) * (1.0 - ei(s.on(3.2, 3.5)));
            rag(fx, up(at, LOW), turned, k, 0.5 * bump(s.on(2.7, 3.1)), s.now);
        }
        // pffffrrrt
        let pipe = polar(ball, jet, 1.2 * r + 0.7);
        for i in 0..11u64 {
            let b0 = SITS + 0.1 * i as f64;
            let u = seg(s.since(b0), 0.0, 0.6);
            if u > 0.0 && u < 1.0 {
                let a = jet + 0.22 * rnd2(s.seed, 30 + i);
                let far = (4.4 - 0.2 * i as f64) * eo(u);
                fx.puff(
                    up(polar(pipe, a, far), MID + 0.2),
                    0.62 + 0.75 * u - 0.03 * i as f64,
                    green_air,
                    u,
                    s.seed + 20 + i,
                );
            }
        }
        whiff(
            fx,
            up(polar(pipe, jet, 0.7), 1.2),
            0.6,
            green_air,
            s.since(2.75),
            s.seed + 61,
        );
        fx.blast(up(pipe, MID + 0.4), jet, 3.6, 0.45, WHITE, s.on(SITS, SITS + 0.9), 3);
        fx.ripple(
            ball,
            1.0 + 9.0 * s.since(SITS).max(0.0),
            1.0,
            2.0,
            0.32 * fade(s.since(SITS), 0.5),
        );
        thud(fx, ball, 1.9, s.since(SITS), s.seed + 7);
        for b in s.blows.iter().filter(|b| b.landed() && !b.popped && !b.shielded) {
            if b.slot == 0 {
                // he is tossed, sits down, and is shaken by it
                let flies = seg(s.b, 0.05, SITS);
                fx.pose(
                    b.ball,
                    Pose {
                        lift: 4.6 * bump(flies) + 0.6 * f64::from(s.b >= SITS) * (1.0 - left),
                        roll: 360.0 * eio(flies) + 7.0 * shakes * sin(47.0 * s.now),
                        off: (0.07 * shakes * sin(66.0 * s.now), 0.05 * shakes * sin(53.0 * s.now)),
                        squash: -0.2 * fade(s.since(SITS), 0.2),
                        way: PI / 2.0,
                        ..Pose::REST
                    },
                );
            } else {
                // the others lean away from it
                let leans = eio(s.on(1.3, 1.6)) * (1.0 - eio(s.on(2.5, 2.9)));
                fx.pose(
                    b.ball,
                    Pose {
                        off: polar((0.0, 0.0), angle(ball, b.at), 0.7 * leans),
                        roll: 12.0 * leans * if b.at.0 > ball.0 { 1.0 } else { -1.0 },
                        ..Pose::REST
                    },
                );
            }
        }
    }
    let u = s.on(GOES, LEAVES);
    let dizzy = s.on(LEAVES, LEAVES + 0.2) * (1.0 - s.on(0.4, 1.0));
    fx.pose(
        s.who,
        Pose {
            roll: round * 630.0 * lerp(u, u * u, 0.5) * f64::from(s.b < LEAVES)
                - round * 90.0 * (1.0 - eo(s.on(LEAVES, LEAVES + 0.4))) * f64::from(s.b >= LEAVES),
            off: (0.14 * dizzy * sin(9.0 * s.now), 0.14 * dizzy * cos(9.0 * s.now)),
            ..Pose::REST
        },
    );
    let _ = way;
}

/// The colours of the loch, of who lives in it, and of the green.
const LOCH: Col = hex(0x79c4ea);
const LOCH_HI: Col = hex(0xe4f6ff);
const SKIN: Col = hex(0x8fdc7c);
const SKIN_HI: Col = hex(0xdcf6b8);
const SKIN_LO: Col = hex(0x4c9f58);
const LAWN: Col = hex(0x86d84e);
const LAWN_HI: Col = hex(0xb6ee7a);
const EARTH: Col = hex(0x8a5433);

/// A tartan hump on the tool `t`: the middle of its foot, how wide it is (half) and how high.
fn arch(t: &mut Tool, at: P, rx: f64, ry: f64) {
    if rx < 0.2 || ry < 0.2 {
        return;
    }
    let pts: Vec<P> = (0..=16)
        .map(|i| {
            let a = PI * f64::from(i) / 16.0;
            (at.0 + rx * cos(a), at.1 + ry * sin(a))
        })
        .collect();
    t.slab(&pts, DARK);
    let reach = |upright: bool, v: f64| -> Option<(f64, f64)> {
        let u = if upright { (v - at.0) / rx } else { (v - at.1) / ry };
        let far = (1.0 - u * u).max(0.0).sqrt();
        if upright {
            (ry * far > 0.16).then_some((at.1, at.1 + ry * far - 0.06))
        } else {
            (u >= 0.0 && rx * far > 0.16).then_some((at.0 - rx * far + 0.06, at.0 + rx * far - 0.06))
        }
    };
    weave(
        t,
        at,
        (at.0 - 0.96 * rx, at.0 + 0.96 * rx),
        (at.1, at.1 + 0.95 * ry),
        0.95,
        &reach,
        &[],
    );
}

/// The foam where something stands out of the water: from `x0` to `x1` on the tool `t`.
fn foam(t: &mut Tool, x0: f64, x1: f64, k: f64, now: f64) {
    let pts: Vec<P> = (0..=10)
        .map(|i| {
            let x = lerp(x0, x1, f64::from(i) / 10.0);
            (x, 0.09 * sin(4.0 * x + 7.0 * now))
        })
        .collect();
    t.taper(&pts, 0.15 * k, 0.15 * k, LOCH_HI);
}

/// The second way: it dives under the page, and what comes up there with the enemy on its nose is known from one bad
/// photograph.
fn surfaces(fx: &mut Fx, s: &Strike, shot: &Shot) {
    const DIVES: f64 = -2.0;
    const SINKS: f64 = 2.05;
    let c = lands_by(s, shot);
    let to = angle(s.me, c);
    let full = filled(s, 0.42);
    let home = (c.0 - 2.1, c.1 + 2.75);
    let start = off(s.me, to, 1.35 + 0.95 * full, 0.0);
    let dips = off(s.me, to, 3.6, 0.0);
    let ball = s.blows.iter().find(|b| b.slot == 0);
    let eaten = ball.is_none_or(|b| b.popped);
    if s.b < DIVES {
        // head over heels into the page
        let u = s.on(GOES, DIVES);
        let strained = seg(s.b, -3.2, -2.8) * (1.0 - s.on(GOES, GOES + 0.2));
        let p = along(start, dips, u);
        let b = Bag {
            r: full * (1.0 + 0.05 * strained * sin(80.0 * s.now)) * (1.0 - 0.45 * ei(u)),
            wag: 0.5 * sin(3.0 * s.now),
            tight: strained,
        };
        bag(fx, up((p.0, p.1 - 2.2 * bump(u)), HIGH - 1.0), to + PI * 0.9 * ei(u), b);
        return;
    }
    // ---- under way: a hump and its three drones, like funnels, along a line of foam
    let u = s.on(DIVES, -0.12);
    let mid = (0.5 * (dips.0 + home.0), dips.1.max(home.1) + 0.8);
    let swims = |u: f64| {
        let u = u * (0.45 + 0.55 * u);
        along(along(dips, mid, u), along(mid, home, u), u)
    };
    let p = swims(u);
    let up_ = s.b < 0.0;
    let rises = pop(s.on(-0.14, 0.12));
    let sinks = eio(s.on(SINKS, SINKS + 0.45));
    let out = 1.0 - sinks;
    fx.crown(up(dips, MID), 2.4, seg(s.since(DIVES), 0.0, 0.5), LOCH, s.seed + 1);
    for i in 0..9u64 {
        let b0 = lerp(DIVES, -0.12, i as f64 / 9.0);
        let age = s.since(b0);
        if (0.0..0.9).contains(&age) {
            let q = swims(i as f64 / 9.0);
            fx.paper()
                .ring(q, 0.6 + 1.6 * eo(age / 0.9), 0.13, LOCH, 0.85 * (1.0 - age / 0.9));
        }
    }
    // the loch
    let wet = pop(s.on(DIVES, DIVES + 0.3)) * (1.0 - ei(s.on(2.7, 3.3)));
    if wet > 0.03 {
        let mut t = Tool::new(Place::facing(up(p, LOW - 0.1), 0.0));
        let wide = lerp(2.3, 4.4, rises) * wet;
        let shore: Vec<P> = (0..32)
            .map(|i| {
                let a = TAU * f64::from(i) / 32.0;
                let r = wide * (1.0 + 0.07 * sin(3.0 * a + 1.0) + 0.05 * sin(5.0 * a + 2.0 * s.t));
                (r * cos(a), 0.36 * r * sin(a))
            })
            .collect();
        t.slab(&shore, LOCH);
        // small waves, as a child draws them
        for i in 0..7u64 {
            let (x, y) = (
                0.72 * rnd2(s.seed, 50 + i) + 0.05 * sin(3.0 * s.t + i as f64),
                0.24 * rnd2(s.seed, 60 + i) - 0.04,
            );
            let w = 0.12 * wide;
            t.taper(
                &smooth(
                    &[
                        (x * wide - w, y * wide + 0.08),
                        (x * wide - 0.5 * w, y * wide - 0.06),
                        (x * wide, y * wide + 0.08),
                        (x * wide + 0.5 * w, y * wide - 0.06),
                        (x * wide + w, y * wide + 0.08),
                    ],
                    2,
                ),
                0.055,
                0.055,
                LOCH_HI,
            )
            .flat();
        }
        fx.tool(t);
    }
    let bob = 0.1 * sin(5.0 * s.t);
    if out > 0.03 {
        let mut t = Tool::new(Place::facing(up(p, MID + 0.1), 0.0));
        // the drones stand on her back, and toot
        let back = -lerp(0.0, 1.5, rises);
        let tall = (1.15 + bob) * pop(s.on(DIVES + 0.1, DIVES + 0.4)) * out;
        for (i, (x, long)) in [(-0.5, 1.7), (0.0, 1.35), (0.48, 1.1)].into_iter().enumerate() {
            let lean = 0.12 * sin(6.0 * s.t + i as f64);
            drone(
                &mut t,
                (back + x, 0.7 * tall),
                (back + 1.25 * x + lean, 0.7 * tall + long * out),
                0.75,
            );
        }
        if rises > 0.0 {
            arch(&mut t, (back - 2.3, 0.0), 0.95 * rises, (0.8 - bob) * rises * out);
        }
        arch(&mut t, (back, 0.0), 1.3, tall);
        foam(&mut t, back - 1.6, back + 1.6, 1.0, s.t);
        fx.tool(t);
        for (i, b0) in [-1.5, -1.0, -0.5, 0.0, 1.0].into_iter().enumerate() {
            whiff(
                fx,
                up((p.0 + back - 0.5, p.1 - 2.6 - 1.2 * s.since(b0)), MID + 0.3),
                0.6,
                BREATH,
                s.since(b0),
                s.seed + 10 + i as u64,
            );
        }
    }
    if up_ && rises <= 0.0 {
        return;
    }
    // ---- and there she is
    let tossed = s.on(0.95, 1.4);
    let sways = eio(s.on(0.35, 0.7)) * (1.0 - s.on(SINKS - 0.1, SINKS));
    let raised = pop(s.on(0.04, 0.4));
    let held: P = (
        -1.25 * raised + 0.22 * sways * sin(TAU * s.b),
        -1.15 * raised - 0.1 * sways * cos(TAU * s.b),
    );
    // (from her water: right and up)
    let nose = (
        c.0 + held.0 - home.0,
        home.1 - c.1 - held.1 - 0.98 - 0.35 * bump(s.on(0.85, 1.05)),
    );
    let nose = (nose.0 - 0.5 * sinks, nose.1 - 4.4 * sinks - 2.2 * (1.0 - rises));
    let mut t = Tool::new(Place::facing(up(home, MID + 0.35), 0.0));
    if sinks < 0.95 {
        let head = |x: f64, y: f64| (nose.0 + x, nose.1 + y);
        let nape = head(-1.45, -0.5);
        let tall = nape.1.max(0.3);
        let neck = smooth(
            &[
                (0.1, -0.3),
                (lerp(0.5, -0.62, raised), 0.3 * tall),
                (nape.0 - 0.62 * raised, 0.74 * tall),
                nape,
            ],
            3,
        );
        let cut: Vec<P> = neck.into_iter().map(|p| (p.0, p.1.max(-0.1))).collect();
        t.taper(&cut, 0.72, 0.46, SKIN);
        let belly: Vec<P> = cut.iter().map(|p| (p.0 + 0.27, p.1)).collect();
        t.taper(&belly, 0.24, 0.12, SKIN_HI).flat();
        for u in [0.25, 0.45, 0.65, 0.85] {
            let q = along_path(&cut, u).0;
            t.dot((q.0 - 0.3, q.1), 0.13, SKIN_LO).flat();
        }
        let chews = if eaten && s.b > 0.1 {
            bump((3.0 * s.b).fract()) * (1.0 - s.on(1.7, 1.8))
        } else {
            0.0
        };
        let cheek = if eaten {
            0.35 * pop(s.on(0.05, 0.2)) * (1.0 - s.on(1.6, 1.8))
        } else {
            0.0
        };
        t.slab(
            &smooth(
                &[
                    head(0.0, 0.0),
                    head(0.5, -0.16),
                    head(0.52, -0.55 - 0.1 * chews),
                    head(0.05, -0.86 - 0.22 * chews),
                    head(-0.8, -1.0 - cheek - 0.1 * chews),
                    head(-1.7, -0.92),
                    head(-1.95, -0.3),
                    head(-1.62, 0.28),
                    head(-1.0, 0.36),
                    head(-0.5, 0.02),
                    head(0.0, 0.0),
                ],
                2,
            ),
            SKIN,
        );
        t.dot(head(0.24, -0.24), 0.07, INK).flat();
        t.dot(head(-0.85, -0.55), 0.2 + 0.4 * cheek, hex(0xffa8a0)).flat();
        t.taper(
            &smooth(&[head(0.42, -0.5), head(0.0, -0.62), head(-0.5, -0.5)], 2),
            0.05,
            0.07,
            INK,
        )
        .flat();
        // the eye: on what she carries; when it is over, on us
        let looks = if s.b > SINKS - 0.35 { (0.0, -0.05) } else { (0.1, 0.1) };
        t.dot(head(-0.98, 0.1), 0.36, WHITE)
            .dot(head(-0.98 + looks.0, 0.1 + looks.1), 0.19, INK)
            .flat()
            .dot(head(-0.94 + looks.0, 0.17 + looks.1), 0.07, WHITE)
            .flat();
        // her bonnet
        t.oval(head(-1.6, 0.36), 0.56, 0.17, RED)
            .oval(head(-1.66, 0.6), 0.86, 0.3, hex(0x3466b4))
            .dot(head(-1.66, 0.9), 0.2, RED);
        foam(&mut t, -0.95, 1.15, 1.0, s.t);
    }
    // what one sees last of her
    let tail = bump(s.on(SINKS + 0.3, SINKS + 0.95));
    if tail > 0.05 {
        let y = 1.7 * tail;
        let wave = 0.35 * sin(TAU * 2.0 * s.b);
        t.taper(&[(-0.2, -0.1), (0.0, 0.6 * y), (wave, y)], 0.34, 0.16, SKIN);
        t.slab(
            &smooth(
                &[
                    (wave, y - 0.05),
                    (wave - 0.85, y + 0.65),
                    (wave - 0.2, y + 0.42),
                    (wave + 0.75, y + 0.75),
                    (wave, y - 0.05),
                ],
                2,
            ),
            SKIN,
        );
        foam(&mut t, -0.7, 0.6, 1.0, s.t);
    }
    fx.tool(t);
    // ---- the water she threw up, and the wave that goes round to the others
    // (behind her: she is what one is to see)
    fx.crown(
        up((home.0 + 0.1, home.1 - 0.3), LOW + 0.2),
        3.6,
        0.1 + 0.9 * seg(s.age, 0.0, 0.5),
        LOCH,
        s.seed + 2,
    );
    fx.splash(
        up(home, MID + 0.7),
        Some(-PI / 2.0),
        s.now,
        0.8,
        14,
        9.0,
        LOCH_HI,
        s.seed + 3,
    );
    if s.b > SINKS + 0.2 {
        fx.crown(
            up(home, MID + 0.5),
            2.2,
            seg(s.since(SINKS + 0.2), 0.0, 0.4),
            LOCH,
            s.seed + 4,
        );
    }
    let wave = s.on(0.0, 1.35);
    if wave > 0.0 && wave < 1.0 {
        let r = 1.2 + 1.35 * (s.reach.max(3.0) - 0.4) * wave;
        fx.ripple(c, r, 1.6, 2.0, 0.55 * (1.0 - wave));
        for (d, w) in [(0.0, 0.3), (-0.75, 0.2), (-1.35, 0.12)] {
            fx.paper().ring(
                c,
                (r + d).max(0.2),
                w,
                if d < 0.0 { LOCH } else { LOCH_HI },
                0.9 * (1.0 - wave * wave),
            );
        }
    }
    // ---- the enemy on her nose: up, over once, and back into place
    if let Some(b) = ball.filter(|b| !b.popped) {
        let drops = s.on(SINKS, SINKS + 0.4);
        let left = 1.0 - ei(drops);
        fx.pose(
            b.ball,
            Pose {
                off: (
                    held.0 * left,
                    held.1 * left - 1.0 * bump(tossed) - 0.35 * bump(s.on(SINKS + 0.4, SINKS + 0.65)),
                ),
                lift: 0.8 * raised * left + 1.6 * bump(tossed),
                roll: 360.0 * eio(tossed) + 13.0 * sways * sin(TAU * s.b + 0.7),
                squash: -0.18 * fade(s.since(SINKS + 0.4), 0.16) - 0.12 * fade(s.since(1.4), 0.14),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
    for b in s
        .blows
        .iter()
        .filter(|b| b.slot > 0 && b.landed() && !b.popped && !b.shielded)
    {
        let u = seg(b.age, 0.0, 0.5);
        fx.pose(
            b.ball,
            Pose {
                off: (0.0, -0.5 * bump(u)),
                roll: 15.0 * sin(TAU * u) * (1.0 - u),
                ..Pose::REST
            },
        );
    }
    if eaten {
        // (she has eaten it: and there it comes up again, as a bubble)
        whiff(
            fx,
            up(
                (home.0 + nose.0 + 0.9, home.1 - nose.1 - 0.6 * s.since(1.75)),
                MID + 0.6,
            ),
            0.7,
            LOCH_HI,
            s.since(1.75),
            s.seed + 31,
        );
    }
    snapshot(fx, s, (c.0 - 2.5, c.1 + 1.5), SINKS + 0.4, !eaten);
}

/// The photograph: everybody knows it. It comes down at `at` from beat `b0` on; `with` the enemy on her nose.
fn snapshot(fx: &mut Fx, s: &Strike, at: P, b0: f64, with: bool) {
    let falls = s.on(b0, b0 + 0.35);
    let k = (1.0 - ei(s.on(3.3, 3.6))) * f64::from(falls > 0.0);
    if k < 0.05 {
        return;
    }
    let sway = (1.0 - falls) * 0.9 * sin(9.0 * s.t);
    let size = 1.35 * k * lerp(1.7, 1.0, eo(falls));
    let mut t = Tool::new(
        Place::facing(
            up((at.0 + sway, at.1 - 4.0 * (1.0 - eo(falls))), MID + 0.9),
            -0.16 + 0.4 * sway,
        )
        .scaled(size, size),
    );
    t.slab(&[(-1.6, -1.35), (1.6, -1.35), (1.6, 1.35), (-1.6, 1.35)], WHITE);
    let grey = |v: f64| mix(hex(0x55525c), hex(0xd8d4d2), v);
    t.slab(&[(-1.36, -1.1), (1.36, -1.1), (1.36, 1.12), (-1.36, 1.12)], grey(0.72))
        .flat();
    for (y, v) in [(-0.95, 0.35), (-0.7, 0.55), (-0.48, 0.42), (-0.28, 0.62)] {
        t.slab(
            &[(-1.36, y - 0.09), (1.36, y - 0.12), (1.36, y + 0.09), (-1.36, y + 0.12)],
            grey(v),
        )
        .flat();
    }
    let black = hex(0x26222c);
    t.taper(
        &smooth(
            &[(-0.2, -0.62), (-0.34, -0.1), (-0.3, 0.3), (0.0, 0.52), (0.2, 0.44)],
            3,
        ),
        0.25,
        0.13,
        black,
    )
    .flat()
    .taper(&[(0.1, 0.48), (0.56, 0.34)], 0.18, 0.08, black)
    .flat()
    .slab(
        &smooth(
            &[
                (-0.85, -0.62),
                (-0.55, -0.34),
                (-0.2, -0.3),
                (0.12, -0.45),
                (0.35, -0.62),
                (-0.85, -0.62),
            ],
            2,
        ),
        black,
    )
    .flat()
    .oval((-1.05, -0.56), 0.2, 0.1, black)
    .flat();
    if with {
        t.dot((0.42, 0.74), 0.26, black).flat();
    }
    fx.tool(t);
}

// (the first way: golf)

/// Where the ball stands on its tee, over its place, and how long the club is.
const TEE: f64 = 0.6;
const SHAFT: f64 = 4.3;

/// A club, its grip at `grip`, pointing along `way`; one of the bag's drones, with a head on it.
fn club(fx: &mut Fx, grip: P3, way: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(grip, way).scaled(k, k));
    t.taper(&[(-0.3, 0.0), (SHAFT, 0.0)], 0.13, 0.15, WOOD);
    t.taper(&[(-0.4, 0.0), (0.9, 0.0)], 0.22, 0.18, RED);
    for x in [1.5, 2.6] {
        t.bar(x, -0.25, x + 0.2, 0.25, IVORY);
    }
    // the head: light, its face to where it hits
    t.slab(
        &smooth(
            &[
                (SHAFT - 0.55, -0.2),
                (SHAFT - 0.35, -0.75),
                (SHAFT + 0.2, -0.95),
                (SHAFT + 0.75, -0.6),
                (SHAFT + 0.8, 0.3),
                (SHAFT + 0.62, 0.62),
                (SHAFT - 0.35, 0.62),
                (SHAFT - 0.55, -0.2),
            ],
            2,
        ),
        hex(0xfff6df),
    );
    t.slab(
        &[
            (SHAFT - 0.4, 0.4),
            (SHAFT + 0.66, 0.4),
            (SHAFT + 0.62, 0.66),
            (SHAFT - 0.35, 0.66),
        ],
        GOLD,
    );
    fx.tool(t);
}

/// The bag stood on its end: a golf bag, and its drones are the clubs. The middle of its foot at `at`; `out`: one is out.
fn caddie(fx: &mut Fx, at: P, k: f64, tilt: f64, out: bool) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, MID), tilt).scaled(k, k));
    t.taper(&[(0.3, 1.9), (1.25, 0.0)], 0.1, 0.1, WOOD);
    for (i, (x, y, tip)) in [(-0.45, 4.3, -0.8), (0.0, 4.7, 0.0), (0.42, 4.15, 0.75)]
        .into_iter()
        .enumerate()
    {
        if i == 1 && out {
            continue;
        }
        drone(&mut t, (x, 2.4), (tip, y), 0.7);
        t.oval((tip + 0.2, y + 0.12), 0.46, 0.3, hex(0xfff6df));
    }
    let wide = |y: f64| lerp(0.72, 0.9, y / 2.8);
    t.slab(&[(-0.72, 0.0), (0.72, 0.0), (0.9, 2.8), (-0.9, 2.8)], DARK);
    let reach = |upright: bool, v: f64| -> Option<(f64, f64)> {
        if upright {
            (v.abs() < 0.68).then_some((0.05, 2.7))
        } else {
            Some((0.05 - wide(v), wide(v) - 0.05))
        }
    };
    weave(&mut t, (0.0, 0.4), (-0.7, 0.7), (0.02, 2.75), 0.95, &reach, &[]);
    t.bar(-0.98, 2.65, 0.98, 3.0, IVORY).bar(-0.8, -0.1, 0.8, 0.22, IVORY);
    fx.tool(t);
}

/// The green round the ball at `c`, `k` of its size; and, where `front`, only what lies before the hole in it. `cup` is
/// how far that is open, `flag` how high its flag stands (1 at the top of its pole).
#[allow(clippy::too_many_arguments)] // a green's own numbers
fn green(fx: &mut Fx, s: &Strike, c: P, k: f64, cup: f64, flag: f64, sways: f64, front: bool) {
    if k < 0.05 {
        return;
    }
    let h = if front { MID + 0.2 } else { LOW - 0.1 };
    let mut t = Tool::new(Place::facing(up((c.0, c.1 + 0.95), h), 0.0).scaled(k, k));
    let (rx, ry) = (3.7, 1.35);
    let (hx, hy) = (1.3 * cup, 0.5 * cup);
    let arc = |rx: f64, ry: f64, y: f64, a0: f64, a1: f64| -> Vec<P> {
        (0..=14)
            .map(|i| {
                let a = lerp(a0, a1, f64::from(i) / 14.0);
                (rx * cos(a), y + ry * sin(a))
            })
            .collect()
    };
    if front {
        if cup > 0.1 {
            let mut lip = arc(hx, hy, 0.0, PI, TAU);
            lip.extend(arc(1.15 * hx, 0.92 * ry, 0.0, TAU, PI));
            t.slab(&lip, LAWN).flat();
            t.taper(&arc(hx, hy, 0.0, PI, TAU), 0.07, 0.07, INK).flat();
            fx.tool(t);
        }
        return;
    }
    // the turf's edge, the turf, two stripes the mower left
    t.oval((0.0, -0.38), rx, ry, EARTH)
        .oval((0.0, 0.0), rx, ry, LAWN)
        .oval((0.0, 0.12), 0.72 * rx, 0.66 * ry, LAWN_HI)
        .flat()
        .oval((0.0, 0.08), 0.42 * rx, 0.4 * ry, LAWN)
        .flat();
    for i in 0..9 {
        let a = PI + PI * (f64::from(i) + 0.5) / 9.0;
        let (x, y) = (0.97 * rx * cos(a), 0.97 * ry * sin(a));
        let w = 0.07 * sin(3.0 * s.t + x);
        t.slab(&[(x - 0.16, y - 0.05), (x + w, y + 0.42), (x + 0.16, y - 0.05)], LAWN);
    }
    if cup > 0.05 {
        t.oval((0.0, 0.0), hx, hy, hex(0x2b1a20));
    } else {
        // the tee
        t.slab(
            &[
                (-0.09, -0.05),
                (0.09, -0.05),
                (0.12, 0.3),
                (0.42, TEE),
                (-0.42, TEE),
                (-0.12, 0.3),
            ],
            IVORY,
        );
    }
    if flag > 0.0 {
        let (x, top) = (-1.05 * hx, 3.9 * pop(cup.min(1.0)));
        t.taper(&[(x, 0.1), (x + 0.3 * sways, top)], 0.09, 0.08, IVORY);
        let (fx_, fy) = (x + 0.3 * sways * flag, top * flag);
        let wave = 0.14 * sin(7.0 * s.t);
        t.slab(
            &[
                (fx_, fy),
                (fx_ - 0.9, fy - 0.2 + wave),
                (fx_ - 1.9, fy - 0.62 - wave),
                (fx_ - 0.9, fy - 1.0 + wave),
                (fx_, fy - 1.25),
            ],
            RED,
        );
        t.slab(
            &[
                (fx_, fy - 0.45),
                (fx_ - 1.2, fy - 0.5 + wave),
                (fx_ - 1.2, fy - 0.72 + wave),
                (fx_, fy - 0.8),
            ],
            GOLD,
        )
        .flat();
    }
    fx.tool(t);
}

/// The first way: the bag lands on its end, and is a golf bag; and who is meant stands on a tee.
fn tees_off(fx: &mut Fx, s: &Strike, shot: &Shot) {
    const STANDS: f64 = -1.5;
    const DROPS: f64 = 1.35;
    const SPAT: f64 = 2.3;
    let c = lands_by(s, shot);
    let to = angle(s.me, c);
    let full = filled(s, 0.42);
    let start = off(s.me, to, 1.35 + 0.95 * full, 0.0);
    let stand = (c.0 - 4.2, c.1 + 1.5);
    if s.b < STANDS {
        let u = s.on(GOES, STANDS);
        let strained = seg(s.b, -3.2, -2.8) * (1.0 - s.on(GOES, GOES + 0.2));
        let p = along(start, (stand.0, stand.1 - 1.4), u);
        let b = Bag {
            r: full * (1.0 + 0.05 * strained * sin(80.0 * s.now)) * (1.0 - 0.35 * u),
            wag: 0.5 * sin(3.0 * s.now),
            tight: strained,
        };
        bag(fx, up((p.0, p.1 - 2.6 * bump(u)), HIGH - 1.0), to + TAU * eio(u), b);
        return;
    }
    let ball = s.blows.iter().find(|b| b.slot == 0);
    let gone = ball.is_none_or(|b| b.popped);
    let leaves = ei(s.on(2.85, 3.3));
    // ---- the green, and what grows on it
    let k = pop(s.on(STANDS, STANDS + 0.3)) * (1.0 - leaves);
    let cup = pop(s.on(0.4, 0.7)) * (1.0 - eio(s.on(2.6, 2.85)));
    // (nobody comes down: it is flown at half-mast)
    let flag = if gone {
        lerp(1.0, 0.55, eio(s.on(1.2, 1.7)))
    } else {
        1.0
    };
    let rattle = ring(s.since(DROPS), 5.0, 0.6) + 0.5 * ring(s.since(SPAT), 4.0, 0.4);
    let shown = if s.b > 0.4 { flag } else { 0.0 };
    green(fx, s, c, k, cup, shown, rattle, false);
    if s.on(DROPS - 0.1, DROPS + 0.2) % 1.0 > 0.0 || s.on(SPAT, SPAT + 0.25) % 1.0 > 0.0 {
        green(fx, s, c, k, cup, shown, rattle, true);
    }
    // ---- the bag: down with a thump, and the club hops out of it
    let lands = s.since(STANDS);
    fx.dust((stand.0, stand.1), 1.8, seg(lands, 0.0, 0.5), s.seed + 1);
    let playing = s.b > -1.3 && s.b < 1.0;
    caddie(
        fx,
        (stand.0 - 4.0 * leaves, stand.1),
        1.0 - 0.3 * leaves,
        0.16 * ring(lands, 2.5, 0.5) - 0.1 * ring(s.since(1.0), 3.0, 0.4),
        playing,
    );
    if playing {
        let hands: P = (c.0 - 1.62, c.1 - TEE + 0.25 - SHAFT);
        let inside: P = (stand.0, stand.1 - 4.6);
        // address, two small waggles, back, and through
        let (comes, goes) = (eio(s.on(-1.3, -1.0)), eio(s.on(0.45, 1.0)));
        let waggle = 0.2 * bump(s.on(-1.0, -0.8)) + 0.2 * bump(s.on(-0.8, -0.6));
        let back = 1.5 * eio(s.on(-0.6, -0.22)) * (1.0 - ei(s.on(-0.2, 0.0)));
        let through = 2.0 * eo(seg(s.age, 0.0, 0.2)) * f64::from(s.b >= 0.0);
        let a = PI / 2.0 + waggle + back - through;
        let u = comes * (1.0 - goes);
        let grip = along(inside, hands, u);
        let grip = (grip.0, grip.1 - 1.2 * bump(u) * f64::from(u < 1.0));
        // (in the bag it stands on its grip)
        let a = lerp(-PI / 2.0 + if goes > 0.0 { 0.0 } else { TAU }, a, u);
        club(fx, up(grip, MID + 0.9), a, 1.0);
        if s.b > -0.22 && s.b < 0.1 {
            fx.arc3(
                up(hands, MID + 0.8),
                SHAFT + 0.2,
                PI / 2.0 + back.min(1.4) + 0.12,
                PI / 2.0 + 1.5,
                0.3,
                WHITE,
                0.7,
            );
        }
    }
    // ---- turf: a clod for each of the others, there on the one after
    let clod = |fx: &mut Fx, from: P, to: P, u: f64, i: u64| {
        if u <= 0.0 || u >= 1.0 {
            return;
        }
        let p = along(from, to, u);
        let mut t = Tool::new(Place::facing(
            up((p.0, p.1 - 1.8 * bump(u)), MID + 0.6 + 2.0 * bump(u)),
            TAU * 1.5 * u + i as f64,
        ));
        t.slab(
            &[(-0.62, 0.05), (-0.5, -0.38), (-0.05, -0.55), (0.42, -0.4), (0.62, 0.05)],
            EARTH,
        )
        .slab(
            &[
                (-0.66, 0.0),
                (-0.6, 0.4),
                (-0.35, 0.2),
                (-0.12, 0.5),
                (0.1, 0.22),
                (0.36, 0.48),
                (0.66, 0.0),
            ],
            LAWN,
        );
        fx.tool(t);
    };
    let foot = (c.0 - 0.4, c.1 + 0.8);
    let flies = s.on(0.0, 1.0);
    let mut some = 0;
    for b in s.blows.iter().filter(|b| b.slot > 0) {
        clod(fx, foot, b.at, flies, some);
        some += 1;
        if b.landed() {
            fx.chips(up(b.at, MID), None, b.age, 0.5, 7, 6.0, EARTH, s.seed + 40 + some);
        }
    }
    if some == 0 {
        clod(fx, foot, (c.0 - 1.9, c.1 + 3.6), flies, 0);
    }
    fx.chips(
        up(foot, MID + 0.3),
        Some(-PI / 3.0),
        s.age,
        0.6,
        9,
        9.0,
        LAWN,
        s.seed + 5,
    );
    // ---- and the ball: up it goes, down it comes, and in
    let Some(b) = ball.filter(|b| !b.popped) else {
        whiff(fx, up((c.0, c.1 - 0.2), MID), 0.7, BREATH, s.since(0.15), s.seed + 6);
        return;
    };
    let u = s.on(0.0, DROPS);
    let pose = if s.b < 0.0 {
        Pose {
            off: (0.0, -TEE * pop(s.on(STANDS + 0.2, STANDS + 0.45))),
            roll: 4.0 * sin(40.0 * s.t) * s.on(-0.6, -0.2),
            ..Pose::REST
        }
    } else if s.b < DROPS {
        Pose {
            off: (-1.5 * s.dir() * bump(u), -TEE * (1.0 - u) - 3.0 * bump(u)),
            lift: 5.0 * bump(u),
            roll: 900.0 * u,
            size: 1.0 + 0.15 * bump(u),
            ..Pose::REST
        }
    } else if s.b < SPAT {
        let v = s.on(DROPS, DROPS + 0.16);
        Pose {
            off: (0.0, 1.5 * v),
            size: (1.0 - 0.5 * v) * f64::from(v < 1.0) + 0.01,
            roll: 900.0,
            ..Pose::REST
        }
    } else {
        let v = s.on(SPAT, SPAT + 0.45);
        Pose {
            off: (0.0, 1.2 * (1.0 - eo(v)) - 1.9 * bump(v)),
            size: lerp(0.5, 1.0, eo(seg(v, 0.0, 0.4))),
            roll: 360.0 * eo(v),
            squash: -0.2 * fade(s.since(SPAT + 0.45), 0.18),
            way: PI / 2.0,
            ..Pose::REST
        }
    };
    fx.pose(b.ball, pose);
    if s.b >= 0.0 && s.b < DROPS {
        fx.streaks(
            up((c.0 - 1.5 * s.dir() * bump(u), c.1 - 3.0 * bump(u)), MID),
            if u < 0.5 { -PI / 2.0 } else { PI / 2.0 },
            2.4 * (1.0 - bump(u)),
            0.5,
            WHITE,
            0.8,
        );
    }
    fx.scraps(
        up((c.0, c.1 + 0.4), MID + 0.5),
        s.since(DROPS + 0.1),
        0.9,
        12,
        7.0,
        GOLD,
        s.seed + 8,
    );
}

/// How deep it breathes in just before each of these beats, and blows out on them.
fn breath_in(s: &Strike, beats: &[f64]) -> f64 {
    beats
        .iter()
        .map(|&b| bump(s.on(b - 0.25, b + 0.05)) - 0.8 * bump(s.on(b + 0.02, b + 0.35)))
        .sum()
}

/// A small cloud at `at`, `since` seconds old: nothing before that.
fn whiff(fx: &mut Fx, at: P3, r: f64, col: Col, since: f64, seed: u64) {
    if since > 0.0 {
        fx.puff(at, r, col, seg(since, 0.0, 0.5), seed);
    }
}

/// The last of its wind: a round gust of fat puffs out to where it hits.
fn gust(fx: &mut Fx, s: &Strike, at: P, age: f64) {
    let u = seg(age, 0.02, 0.62);
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    let n = 9;
    for i in 0..n {
        let a = TAU * (f64::from(i) + 0.3 * rnd(s.seed, 90 + i as u64)) / f64::from(n);
        let far = lerp(0.9, s.reach.max(2.2) + 0.3, eo(u));
        fx.puff(
            up(polar(at, a, far), 0.65),
            1.0,
            BREATH,
            0.15 + 0.85 * u,
            s.seed + 90 + i as u64,
        );
    }
    fx.ripple(at, 1.0 + 4.0 * eo(u), 1.0, 1.5, 0.3 * (1.0 - u));
}

// ---- WAR CRY: a ram in a kilt, and what it wears under it

const WOOL: Col = hex(0xfaf4e4);
const CURL: Col = hex(0xe4d8bc);
const HORN: Col = hex(0xf0c478);
const RIDGE: Col = hex(0x95642c);
const FACE: Col = hex(0xf2dab2);
const PINK: Col = hex(0xffa39c);
const HOOF: Col = hex(0x2a2230);

/// How the ram is just now.
#[derive(Clone, Copy)]
struct Ram {
    /// The way it looks, and how big it is.
    way: f64,
    k: f64,
    /// How far ahead each of its fore feet is, and both its hind ones: -1 to 1.
    fore: [f64; 2],
    hind: f64,
    /// Its head down, horns first (1), or up (0); and turned round toward its own tail, by this much.
    butts: f64,
    looks: f64,
    /// Pressed together along its way.
    squash: f64,
    kilt: bool,
    wags: f64,
    now: f64,
}

/// How far the middle of what it butts is before its own middle.
const BUTTS: f64 = 2.95;

impl Ram {
    fn place(&self, at: P3) -> Place {
        Place::along(at, self.way).scaled(self.k * (1.0 - self.squash), self.k * (1.0 + 0.45 * self.squash))
    }

    /// A point of its head, from its neck on.
    fn head(&self, x: f64, y: f64) -> P {
        off((0.8 + 0.3 * self.butts, 0.0), self.looks, x, y)
    }
}

/// The ram from right above: a cloud of wool on four white socks, two great curled horns, a kilt; or what is under it.
fn ram(fx: &mut Fx, at: P3, r: Ram) {
    let k = r.k;
    if k < 0.05 {
        return;
    }
    let place = r.place(at);
    let mut t = Tool::new(place);
    for (i, y) in [-1.0, 1.0].into_iter().enumerate() {
        let f = 0.5 + 0.5 * r.fore[i];
        let h = 0.5 + 0.5 * r.hind;
        for (hip, foot) in [
            ((0.7, 0.5 * y), (lerp(0.2, 1.7, f), lerp(1.34, 1.16, f) * y)),
            ((-1.2, 0.5 * y), (lerp(-2.6, -0.8, h), 1.4 * y)),
        ] {
            let a = angle(hip, foot);
            t.taper(&[hip, foot], 0.25 * k, 0.2 * k, IVORY);
            t.taper(&[polar(foot, a, -0.3), polar(foot, a, -0.2)], 0.25 * k, 0.25 * k, RED)
                .flat();
            t.taper(&[foot, polar(foot, a, 0.24)], 0.23 * k, 0.19 * k, HOOF);
        }
    }
    let cloud: Vec<P> = (0..84)
        .map(|i| {
            let a = TAU * f64::from(i) / 84.0;
            let b = 0.96 + 0.13 * sin(6.0 * a + 0.4).abs();
            (-0.35 + 1.6 * b * cos(a), 1.06 * b * sin(a))
        })
        .collect();
    t.slab(&cloud, WOOL);
    for (i, c) in [(0.68, 0.46), (0.62, -0.52), (0.2, 0.02), (-0.14, 0.62), (-0.2, -0.6)]
        .into_iter()
        .enumerate()
    {
        let turned = 1.3 * f64::from(i as u32);
        let curl: Vec<P> = (0..=8)
            .map(|j| polar(c, turned + 0.55 * f64::from(j), 0.2 - 0.014 * f64::from(j)))
            .collect();
        t.taper(&curl, 0.05 * k, 0.035 * k, CURL).flat();
    }
    if r.kilt {
        // round its hips, belted, wide at the hem
        let flare = |x: f64| lerp(1.02, 1.56, seg(-0.7 - x, 0.0, 1.6));
        let hem = |y: f64| -2.28 + 0.08 * sin(7.0 * y + 15.0 * r.now);
        let mut skirt: Vec<P> = vec![(-0.7, -1.02), (-0.7, 1.02)];
        skirt.extend((0..=12).map(|i| {
            let y = lerp(1.56, -1.56, f64::from(i) / 12.0);
            (hem(y), y)
        }));
        t.slab(&skirt, DARK);
        let reach = |upright: bool, v: f64| -> Option<(f64, f64)> {
            if upright {
                let w = flare(v) - 0.05;
                Some((-w, w))
            } else {
                let x = if v.abs() < 1.0 {
                    -0.75
                } else {
                    -0.75 - 1.6 * (v.abs() - 1.0) / 0.54
                };
                (x > -2.2).then(|| (hem(v) + 0.05, x))
            }
        };
        weave(&mut t, (-1.5, 0.0), (-2.2, -0.75), (-1.5, 1.5), 0.92, &reach, &[]);
        for i in 0..6 {
            let y = 1.02 * (f64::from(i) / 2.5 - 1.0) * 0.86;
            t.taper(&[(-0.9, 0.9 * y), (-2.22, 1.5 * y)], 0.015 * k, 0.045 * k, INK)
                .flat()
                .glass(0.5);
        }
        t.bar(-0.92, -1.06, -0.62, 1.06, hex(0x38261e));
        t.bar(-0.96, -0.24, -0.58, 0.24, GOLD).flat();
        t.bar(-0.86, -0.13, -0.68, 0.13, hex(0x38261e)).flat();
    } else {
        // nothing. they have shorn it there: two pink cheeks and a tail
        t.oval((-1.3, 0.0), 0.62, 1.04, hex(0xffd3c6)).flat();
        for y in [-1.0, 1.0] {
            t.oval((-1.5, 0.52 * y), 0.7, 0.6, PINK);
            t.oval((-1.42, 0.62 * y), 0.3, 0.2, hex(0xffcfc8)).flat();
        }
        t.taper(&[(-2.16, 0.0), (-1.2, 0.0)], 0.07 * k, 0.04 * k, hex(0xa83c46))
            .flat();
        let w = 0.4 * r.wags;
        t.taper(
            &[(-0.85, 0.0), (-1.1, 0.3 * w), (-1.36, 0.8 * w)],
            0.2 * k,
            0.24 * k,
            WOOL,
        );
    }
    fx.tool(t);
    // ---- its head: the horns first, then the face
    let mut t = Tool::new(Place {
        at: (at.0, at.1, at.2 + 0.1),
        ..place
    });
    let ahead = 0.34 * r.butts;
    for y in [-1.0, 1.0] {
        let spiral = |v: f64, d: f64| {
            let a = -1.25 - 7.0 * v;
            let far = lerp(0.76, 0.16, v) + d;
            r.head(0.02 + ahead + far * cos(a), (0.93 + far * sin(a)) * y)
        };
        let wide = |v: f64| lerp(0.32, 0.09, v);
        t.dot(r.head(0.02 + ahead, 0.93 * y), 0.5 * k, hex(0x4e2f18)).flat();
        let horn: Vec<P> = (0..=26).map(|j| spiral(f64::from(j) / 26.0, 0.0)).collect();
        t.taper(&horn, 0.32 * k, 0.09 * k, HORN);
        for j in 1..12 {
            let v = f64::from(j) / 12.5;
            let w = 0.86 * wide(v);
            t.taper(&[spiral(v, -w), spiral(v, w)], 0.035 * k, 0.045 * k, RIDGE)
                .flat();
        }
    }
    let nose = lerp(1.12, 0.6, r.butts);
    t.taper(&[r.head(0.18, 0.0), r.head(nose, 0.0)], 0.5 * k, 0.34 * k, FACE);
    if r.butts < 0.6 {
        t.oval(r.head(nose + 0.1, 0.0), 0.25, 0.27, hex(0xffeedd)).flat();
        for y in [-1.0, 1.0] {
            t.dot(r.head(nose + 0.22, 0.12 * y), 0.055 * k, HOOF).flat();
        }
    }
    let scared = seg(r.looks.abs(), 0.2, 1.2);
    let eye = lerp(0.62, 0.5, r.butts);
    for y in [-1.0, 1.0] {
        let big = 0.17 + 0.07 * scared;
        t.dot(r.head(eye, 0.28 * y), big * k, WHITE).flat();
        t.dot(r.head(eye + 0.05, 0.27 * y), 0.085 * k, INK).flat();
        if scared < 0.5 {
            t.taper(
                &[r.head(eye + 0.22, 0.1 * y), r.head(eye - 0.06, 0.46 * y)],
                0.07 * k,
                0.05 * k,
                HOOF,
            )
            .flat();
        }
    }
    fx.tool(t);
}

/// Which way from `c` there is most room for the ram: near the way `from` that it came, and clear of the others.
fn room_beside(s: &Strike, c: P, from: f64) -> f64 {
    let mut best = (f64::MIN, from);
    for i in 0..24 {
        let a = TAU * f64::from(i) / 24.0;
        let (p, tail) = (polar(c, a, 3.6), polar(c, a, 5.2));
        if !(1.0..s.page.0 - 1.0).contains(&tail.0) || !(1.0..s.page.1 - 1.0).contains(&tail.1) {
            continue;
        }
        let room = (s.foes.iter().chain(&s.mates))
            .filter(|b| dist(b.at, c) > 0.5)
            .map(|b| dist(b.at, p).min(dist(b.at, tail)))
            .fold(4.0, f64::min);
        let score = room + 0.7 * cos(a - from);
        if score > best.0 {
            best = (score, a);
        }
    }
    best.1
}

/// Its bonnet: blue, a chequered band, a red pompom and two ribbons.
fn bonnet(fx: &mut Fx, at: P3, way: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    for y in [-1.0, 1.0] {
        t.slab(&[(-0.4, 0.1 * y), (-1.0, 0.34 * y), (-0.92, 0.08 * y)], HOOF)
            .flat();
    }
    t.oval((0.0, 0.0), 0.5, 0.56, RED);
    for i in 0..9 {
        let a = TAU * f64::from(i) / 9.0;
        t.dot((0.44 * cos(a), 0.5 * sin(a)), 0.065 * k, WHITE).flat();
    }
    t.oval((0.0, 0.0), 0.39, 0.45, hex(0x3466b4));
    t.dot((0.0, 0.0), 0.18 * k, RED);
    fx.tool(t);
}

fn war_cry(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let dir = s.dir();
    let c = if shot.on == On::Ball {
        lands_by(s, shot)
    } else {
        shot.at(1.0).0
    };
    const BIG: f64 = 1.06;
    const GOES: f64 = -2.5;
    let wide = s.reach.max(2.6) + 0.35;
    let (touch, way) = shot.at(1.0);
    let first_way = angle(s.me, shot.at(0.3).0);
    let first = off(s.me, first_way, 3.0, 0.0);
    // where its middle is as it butts
    let butts = polar(touch, way, 1.0 - BUTTS * BIG);
    let side = if c.1 < 0.5 * s.page.1 { 1.0 } else { -1.0 };
    let mut r = Ram {
        way: first_way,
        k: BIG,
        fore: [0.0; 2],
        hind: 0.0,
        butts: 0.0,
        looks: 0.0,
        squash: 0.0,
        kilt: true,
        wags: sin(13.0 * s.now),
        now: s.now,
    };
    // the furrows its hooves have torn
    let heals = 1.0 - s.on(3.0, 3.8);
    for (y, b0) in [(-1.0, -3.5), (1.0, -3.0)] {
        let u = eo(s.on(b0, b0 + 0.22));
        if u > 0.0 && heals > 0.0 {
            let a = off(first, first_way, 1.75, 1.2 * y);
            let b = off(first, first_way, 1.75 - 1.9 * u, 1.36 * y);
            fx.paper()
                .stroke(&[a, b], 0.3, 0.62, hex(0x6b4a2e), 0.55 * heals)
                .stroke(&[a, b], 0.14, 0.42, SCRAP, 0.95 * heals);
            fx.scraps(
                up(b, 0.6),
                s.since(b0 + 0.05),
                0.8,
                7,
                7.0,
                SCRAP,
                s.seed + 40 + b0.abs() as u64,
            );
        }
    }
    let at;
    if s.b < GOES {
        // out it comes, and scrapes the page: left, right; steam; its head goes down
        let out = pop(s.on(-4.0, -3.65));
        r.k = BIG * out;
        let scrape = |b0: f64| 1.0 - 2.0 * eio(s.on(b0, b0 + 0.22)) + s.on(b0 + 0.25, b0 + 0.42);
        r.fore = [scrape(-3.5), scrape(-3.0)];
        r.butts = eio(s.on(-2.95, -2.6));
        let back = bump(s.on(-3.5, -3.1)) + bump(s.on(-3.0, -2.6));
        at = up(
            along(
                s.me,
                off(first, first_way, -0.22 * back - 0.35 * ei(s.on(-2.8, GOES)), 0.0),
                eo(s.on(-4.0, -3.7)),
            ),
            MID + 0.3,
        );
        r.way = first_way + 0.1 * sin(TAU * (s.b + 3.5)) * s.on(-3.6, -3.4);
        fx.puff(up(first, 1.0), 1.7, BREATH, seg(s.since(-4.0), 0.0, 0.4), s.seed + 1);
        for (i, b0) in [-3.3, -2.8].into_iter().enumerate() {
            let u = seg(s.since(b0), 0.0, 0.45);
            if u > 0.0 && u < 1.0 {
                for y in [-1.0, 1.0] {
                    let nose = off(first, first_way, 2.3, 0.2 * y);
                    let p = polar(nose, first_way + 0.75 * y, 0.3 + 1.2 * eo(u));
                    fx.puff(up(p, MID + 0.6), 0.55, BREATH, u, s.seed + 3 + i as u64);
                }
            }
        }
    } else if s.b < 0.0 {
        // horns first, four bounds along its way, faster and faster
        let u = s.on(GOES, 0.0);
        let f = lerp(u, u * u, 0.5);
        let bound = 4.0 * f;
        let v = bound - bound.floor();
        let (p, a) = shot.at(f);
        let p = polar(p, a, 1.0 - BUTTS * BIG);
        let joins = eo(seg(f, 0.0, 0.3));
        r.way = turn(first_way, a, joins);
        r.butts = 1.0;
        let out = cos(TAU * v);
        r.fore = [-out, -out];
        r.hind = out;
        at = up(along(first, p, joins), MID + 0.3 + 1.1 * bump(v));
        fx.streaks(up((at.0, at.1), 1.4), r.way, 4.2, 1.5, WHITE, 0.8 * s.on(GOES, -1.6));
        for j in 0..4u64 {
            let q = shot.at(j as f64 / 4.0 + 0.02);
            // (when it was there: f = u/2 + u²/2)
            let f0 = j as f64 / 4.0;
            let u0 = 0.5 * ((1.0 + 8.0 * f0).sqrt() - 1.0);
            thud(
                fx,
                polar(q.0, q.1, -3.2),
                1.0,
                s.since(lerp(GOES, 0.0, u0)),
                s.seed + 5 + j,
            );
        }
    } else {
        // BONK. its kilt does not stop
        let age = s.since(0.0);
        let still = s.age <= 0.0;
        r.kilt = still;
        r.butts = 1.0 - eio(s.on(0.35, 0.7));
        r.squash = 0.26 * fade(age, 0.22) + 0.06 * ring(age, 5.0, 0.5);
        r.fore = [0.1, 0.1];
        let bounced = eo(s.on(0.02, 0.5));
        // a draught. it looks round. oh
        let looks = eio(s.on(1.0, 1.25)) * (1.0 - eio(s.on(1.75, 1.95)));
        r.looks = 2.35 * looks * side * dir;
        let jumps = bump(s.on(1.4, 1.75));
        r.hind = -0.8 * jumps;
        r.fore = [0.1 + 0.9 * jumps; 2];
        // and off, its bonnet where it is needed
        let turns = eio(s.on(1.95, 2.35));
        let runs = s.on(2.2, 3.5);
        let trot = sin(TAU * 7.0 * runs);
        // (the wheel carries it round to where nobody stands: one sees all of it)
        let round = turn(way + PI, room_beside(s, c, way + PI), eio(s.on(0.05, 0.7)));
        let stands = polar(c, round, BUTTS * BIG + 0.8 * bounced);
        let home = angle(stands, s.me);
        r.way = turn(round + PI, home, turns);
        if runs > 0.0 {
            r.fore = [trot, -trot];
            r.hind = 0.6 * trot;
        }
        let p = polar(stands, r.way, 10.0 * runs * runs + 1.5 * runs);
        r.k = BIG * (1.0 - s.on(3.4, 3.6));
        at = up(p, MID + 0.3 + 1.8 * jumps + 0.25 * trot.abs());
        // ---- the kilt: off its hips, over the enemy, open
        let open = eio(seg(age, 0.0, 0.26));
        let shuts = eio(s.on(1.7, 2.3));
        let gone = 1.0 - ei(s.on(3.65, 3.95));
        let spun = {
            let w = 1.0 - seg(s.b, 0.0, 2.3);
            TAU * 2.4 * (1.0 - w * w * w)
        };
        let fast = 1.0 - seg(s.b, 0.0, 2.3);
        let steps = bump(s.on(2.45, 2.85)) + bump(s.on(2.95, 3.35));
        let hips = polar(butts, way, -1.1 * BIG);
        if !still {
            let radius = lerp(lerp(1.45, wide, open), 1.6 + 0.4 * steps, shuts) * gone;
            let swing = 0.5 * sin(TAU * (s.b - 2.4)) * s.on(2.3, 2.5);
            kilt(
                fx,
                up(along(hips, c, eo(seg(age, 0.0, 0.14))), LOW - 0.2),
                radius,
                way + dir * spun + swing,
                dir * 0.9 * fast * fast,
                s.now,
            );
        }
        if shuts < 0.4 {
            // the wind of its hem
            for i in 0..3 {
                let a = dir * spun + TAU * f64::from(i) / 3.0;
                let slow = 1.0 - seg(s.b, 1.0, 1.7);
                fx.arc3(
                    up(c, 0.9),
                    wide + 0.2,
                    a,
                    a + 1.2 * slow,
                    0.16,
                    WHITE,
                    0.8 * slow * open,
                );
            }
        }
        for (i, b) in s
            .blows
            .iter()
            .filter(|b| b.landed() && !b.popped && !b.shielded)
            .enumerate()
        {
            // whoever the hem takes is whipped round like a top; and the one in the middle has a kilt now, and dances in it
            let his = if (b.at.0 - c.0).abs() + (b.at.1 - c.1).abs() < 0.1 && b.slot == 0 {
                steps
            } else {
                0.0
            };
            fx.pose(
                b.ball,
                Pose {
                    roll: dir * (720.0 + 90.0 * i as f64) * eo(s.on(0.02, 2.3))
                        + 24.0 * his * if s.b < 2.9 { 1.0 } else { -1.0 },
                    lift: 1.6 * his,
                    ..Pose::REST
                },
            );
        }
        if s.b > 1.35 {
            fx.puff(
                up(polar(stands, round, 1.9), 1.0),
                0.9,
                BREATH,
                seg(s.since(1.4), 0.0, 0.5),
                s.seed + 13,
            );
        }
    }
    ram(fx, at, r);
    // its bonnet: on its head; and then it is needed elsewhere
    let place = r.place(at);
    let on_head = place.point(r.head(-0.12, 0.0));
    let on_rump = place.point((-1.5, 0.0));
    let hops = bump(s.on(0.02, 0.7));
    let u = s.on(1.8, 2.15);
    let p = along(on_head, on_rump, eio(u));
    bonnet(
        fx,
        up(p, at.2 + 0.3 + 2.2 * hops + 3.0 * bump(u)),
        r.way + r.looks * (1.0 - u) + 5.0 * hops * f64::from(s.b < 0.7) + TAU * eio(u),
        r.k * lerp(1.0, 1.5, u),
    );
    // ---- the piper: he fills himself, and there is the cry
    let puffs = breath_in(s, &[-4.0, -3.5, -3.0]);
    let blows = fade(s.since(GOES), 0.4);
    streak_cry(fx, polar(s.me, first_way, 0.6), first_way, s.since(GOES), s.seed);
    fx.pose(
        s.who,
        Pose {
            size: 1.0 + 0.12 * puffs,
            squash: -0.16 * blows,
            way: first_way,
            ..Pose::REST
        },
    );
}

/// The kilt spread out flat, `r` round `c` and turned by `turned`: a tartan of rings and pleats; its hem lags behind by
/// `lag` as it spins.
fn kilt(fx: &mut Fx, c: P3, r: f64, turned: f64, lag: f64, now: f64) {
    if r < 0.3 {
        return;
    }
    let mut t = Tool::new(Place::facing(c, 0.0));
    let wide = r > 2.0;
    let hem: Vec<P> = (0..72)
        .map(|i| {
            let a = TAU * f64::from(i) / 72.0;
            polar((0.0, 0.0), a + turned, r * (1.0 + 0.028 * sin(12.0 * a + 9.0 * now)))
        })
        .collect();
    t.slab(&hem, DARK);
    let inner: Vec<P> = hem.iter().map(|p| (0.98 * p.0, 0.98 * p.1)).collect();
    t.slab(&inner, DARK).flat();
    // the weft: rings, from the hem in
    let mut ringed = |k: f64, w: f64, col: Col, then: Col| {
        t.oval((0.0, 0.0), k * r, k * r, col).flat();
        t.oval((0.0, 0.0), (k - w) * r, (k - w) * r, then).flat();
    };
    ringed(0.95, 0.03, GOLD, DARK);
    ringed(0.86, 0.2, GREEN, DARK);
    if wide {
        ringed(0.775, 0.03, LIGHT, GREEN);
        ringed(0.66, 0.02, DARK, DARK);
    }
    ringed(0.6, 0.05, RED, DARK);
    ringed(0.49, 0.18, GREEN, DARK);
    if wide {
        ringed(0.415, 0.025, LIGHT, GREEN);
        ringed(0.31, 0.02, DARK, DARK);
    }
    // the warp: its pleats, swept back by the wind of it
    let n = if wide { 14 } else { 8 };
    let edge = |a: f64, k: f64| polar((0.0, 0.0), turned + a - lag * k * k, k * r);
    let mut pleat = |a: f64, w: f64, col: Col, glass: f64| {
        let ks = [0.12, 0.35, 0.6, 0.8, 0.965];
        let mut pts: Vec<P> = ks.iter().map(|&k| edge(a - w, k)).collect();
        pts.extend(ks.iter().rev().map(|&k| edge(a + w, k)));
        t.slab(&pts, col).flat().glass(glass);
    };
    let step = TAU / f64::from(n);
    for i in 0..n {
        let a = step * f64::from(i);
        pleat(a, 0.24 * step, INK, 0.3);
        pleat(a + 0.5 * step, 0.17 * step, LIGHT, 0.22);
        pleat(a + 0.25 * step, 0.035 * step, INK, 0.55);
        pleat(a, 0.05 * step, RED, 1.0);
        pleat(a + 0.5 * step, 0.03 * step, GOLD, 1.0);
    }
    fx.tool(t);
}

/// The cry: three thick lines out of his mouth.
fn streak_cry(fx: &mut Fx, at: P, way: f64, age: f64, seed: u64) {
    if !(0.0..0.3).contains(&age) {
        return;
    }
    let u = age / 0.3;
    for i in -1..=1 {
        let a = way + 0.55 * f64::from(i) + 0.08 * rnd2(seed, (i + 3) as u64);
        let p = polar(at, a, 0.7 + 1.1 * eo(u));
        fx.band(
            HIGH,
            vec![
                (p, 0.04),
                (polar(p, a, 0.4), 0.13 * (1.0 - u)),
                (polar(p, a, 0.95), 0.02),
            ],
            WHITE,
            0.0,
            true,
            1.0,
        );
    }
}

/// What his kilt leaves: a rosette of pleats pressed into the paper, a breath of its colours in it.
fn rosette(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let age = s.since(0.0);
    if age < 0.0 {
        return;
    }
    let c = if shot.on == On::Ball {
        lands_by(s, shot)
    } else {
        shot.at(1.0).0
    };
    let r = (s.reach.max(2.6) + 0.2) * eo(seg(age, 0.0, 0.3));
    let mut pen = fx.stain();
    pen.ring(c, 0.78 * r, 0.3, RED, 0.3).ring(c, 0.9 * r, 0.12, GOLD, 0.4);
    let mut pen = fx.paper();
    for i in 0..28 {
        let a = TAU * f64::from(i) / 28.0 + 0.1;
        pen.stroke(
            &[polar(c, a, 0.4 * r), polar(c, a + 0.05, r)],
            0.03,
            0.12,
            hex(0x2c6b3c),
            0.42,
        );
        pen.stroke(
            &[polar(c, a + 0.05, 0.4 * r), polar(c, a + 0.1, r)],
            0.02,
            0.07,
            WHITE,
            0.5,
        );
    }
    pen.ring(c, r, 0.08, hex(0x2c6b3c), 0.45);
}

// ---- HIGHLAND FLING: the caber, two stones, and a seesaw

/// How long the birch trunk is, and how thick (half).
const TRUNK: (f64, f64) = (6.6, 0.54);
/// How far from its middle one sits on it, how far on the other side the stone falls (nearer, or the frame would cut it in
/// two), and how far it leans, one end down, the other up.
const SEAT: f64 = 2.7;
const LOAD: f64 = 1.8;
const LEANS: f64 = 0.27;
const BIRCH: Col = hex(0xf6efe2);
const BARK: Col = hex(0x3a2f33);
const CUT: Col = hex(0xf0b878);
/// The stone it lies on, and the one that falls: dark, and blue, for the trunk is white.
const SLATE: Col = hex(0x656b86);
const SLATE_HI: Col = hex(0x9aa2c0);
const GRANITE: Col = hex(0xa9b9da);
const GRANITE_HI: Col = hex(0xdbe6f8);
const GRANITE_LO: Col = hex(0x6f7fa6);

/// The birch trunk seen from above, whole, its middle at `at`, pointing at `way`; its near end is nearer to the eye by
/// `tips` (its far end where that is below 0), and `turned` is how far it has rolled.
fn trunk(fx: &mut Fx, at: P3, way: f64, tips: f64, turned: f64) {
    let (long, r) = TRUNK;
    let half = 0.5 * long;
    let mut t = Tool::new(Place::along(at, way));
    let wide = |x: f64| r * (1.0 - 0.3 * tips * x / half);
    let n = 10;
    let edge = |up: f64| {
        (0..=n).map(move |i| {
            let x = lerp(-half, half, f64::from(i) / f64::from(n));
            (x, up * wide(x))
        })
    };
    let mut pts: Vec<P> = edge(1.0).collect();
    pts.extend(edge(-1.0).collect::<Vec<_>>().into_iter().rev());
    t.slab(&pts, BIRCH);
    // round: its lower side in the shade
    let strip = |y0: f64, y1: f64| {
        [
            (-half, y0 * wide(-half)),
            (half, y0 * wide(half)),
            (half, y1 * wide(half)),
            (-half, y1 * wide(-half)),
        ]
    };
    t.slab(&strip(-0.98, -0.5), hex(0xc9bfb6)).flat();
    t.slab(&strip(0.42, 0.72), WHITE).flat();
    // birch: short dark bars across it, no two alike, that go round with it as it rolls
    for i in 0..17u64 {
        let x = lerp(-0.93, 0.93, (i as f64 + 0.5 * rnd(7, i)) / 17.0) * half;
        let y = (2.0 * rnd(9, i) + turned).rem_euclid(2.0) - 1.0;
        let tall = 0.22 + 0.3 * rnd(11, i);
        let (y0, y1) = ((y - tall).max(-0.92) * wide(x), (y + tall).min(0.92) * wide(x));
        if y1 - y0 > 0.08 {
            let w = 0.07 + 0.09 * rnd(13, i);
            t.slab(
                &[
                    (x - w, y0),
                    (x + 0.6 * w, y0 + 0.02),
                    (x + w, y1),
                    (x - 0.5 * w, y1 - 0.02),
                ],
                BARK,
            )
            .flat();
        }
    }
    // both cut ends, fresh and orange, with a ring
    for e in [-1.0, 1.0] {
        let x = e * half;
        let w = wide(x);
        t.oval((x, 0.0), 0.2, w, CUT);
        t.oval((x + 0.03 * e, 0.0), 0.11, 0.6 * w, hex(0xd08c4c)).flat();
        t.oval((x + 0.03 * e, 0.0), 0.06, 0.32 * w, CUT).flat();
    }
    fx.tool(t);
}

/// The stone it lies on: slate, speckled, moss on one side, `r` big and rolled by `turned`.
fn stone(fx: &mut Fx, at: P3, r: f64, turned: f64) {
    if r < 0.08 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, turned));
    let lump: Vec<P> = (0..22u64)
        .map(|i| {
            let a = TAU * i as f64 / 22.0;
            polar((0.0, 0.0), a, r * (1.0 + 0.07 * rnd2(21, i / 2)))
        })
        .collect();
    t.slab(&lump, SLATE);
    t.oval((-0.28 * r, 0.34 * r), 0.42 * r, 0.3 * r, SLATE_HI).flat();
    let moss: Vec<P> = (0..9)
        .map(|i| polar((0.0, 0.0), 3.6 + 0.2 * f64::from(i), 0.98 * r))
        .chain((0..9).rev().map(|i| {
            let k = if i % 2 == 0 { 0.62 } else { 0.76 };
            polar((0.0, 0.0), 3.6 + 0.2 * f64::from(i), k * r)
        }))
        .collect();
    t.slab(&moss, LIGHT).flat();
    for i in 0..6u64 {
        let p = polar((0.0, 0.0), 0.9 + 1.05 * i as f64, (0.35 + 0.4 * rnd(33, i)) * r);
        t.dot(p, 0.055 * r, hex(0x42465c)).flat();
    }
    fx.tool(t);
}

/// The stone that falls: a curling stone, its red handle on top; the middle of its foot at `at`.
fn curling(fx: &mut Fx, at: P3, k: f64, turned: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, turned).scaled(1.2 * k, 1.2 * k));
    t.taper(
        &[(-0.35, 1.2), (-0.3, 1.75), (0.45, 1.85), (0.85, 1.7)],
        0.2 * k,
        0.17 * k,
        RED,
    );
    t.slab(
        &smooth(
            &[
                (0.0, 0.0),
                (0.95, 0.04),
                (1.42, 0.38),
                (1.42, 0.88),
                (0.95, 1.24),
                (0.0, 1.3),
                (-0.95, 1.24),
                (-1.42, 0.88),
                (-1.42, 0.38),
                (-0.95, 0.04),
                (0.0, 0.0),
            ],
            2,
        ),
        GRANITE,
    );
    t.slab(&[(-1.42, 0.46), (1.42, 0.46), (1.42, 0.8), (-1.42, 0.8)], GRANITE_LO)
        .flat()
        .oval((-0.62, 1.0), 0.5, 0.12, GRANITE_HI)
        .flat()
        .oval((-0.1, 1.27), 0.72, 0.14, RED);
    fx.tool(t);
}

/// The seesaw as it stands before the enemy, seen from its side: its near end is on the side of its player.
struct Seesaw {
    /// 1 where its far end, the enemy's, is on the right; -1 on the left.
    side: f64,
    /// What it lies on, its middle, and where on the page its near end comes down.
    stone: P,
    mid: P,
    near: P,
}

impl Seesaw {
    /// How the trunk lies as its near end is up by `tips` (1 all the way, -1 down on the page); its lit side stays up.
    fn way(&self, tips: f64) -> f64 {
        self.side * LEANS * tips
    }

    /// On top of the trunk, `x` from its middle toward the far end.
    fn top(&self, x: f64, tips: f64) -> P {
        let a = LEANS * tips;
        (
            self.mid.0 + self.side * (x * cos(a) + TRUNK.1 * sin(a)),
            self.mid.1 + x * sin(a) - TRUNK.1 * cos(a),
        )
    }
}

fn seesaw(s: &Strike, shot: &Shot) -> (Seesaw, P) {
    let ball = lands_by(s, shot);
    let side = s.dir();
    // (its far end is under the ball)
    let mid = (ball.0 - SEAT * side, ball.1 + 0.95 + TRUNK.1 - SEAT * sin(LEANS));
    (
        Seesaw {
            side,
            stone: (mid.0, mid.1 + TRUNK.1 + 0.85),
            mid,
            near: (mid.0 - LOAD * side, mid.1 + SEAT * sin(LEANS) + 0.5),
        },
        ball,
    )
}

fn caber(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (w, ball) = seesaw(s, shot);
    let to = angle(s.me, ball);
    let two = s.shots.get(1).map_or(1.0, |x| s.b - x.age / s.beat);
    const TOSS: f64 = -2.5;
    // when whoever sits on it comes down again (or, where nobody does any more, that end of it alone)
    let bare = s
        .blows
        .iter()
        .any(|b| b.popped && b.slot <= 2 && dist(b.at, ball) < 0.5);
    let down = two + if bare { 1.0 } else { 1.5 };
    // ---- the first stone: kicked off, it trundles over and stops before the enemy. was that all?
    let kicked = -3.5;
    let lies = -1.25;
    let rolls = s.on(kicked, lies);
    let gone = 1.0 - ei(s.on(3.3, 3.6));
    let from = off(s.me, to, 1.95, 0.0);
    let at = along(from, w.stone, 1.0 - (1.0 - rolls) * (1.0 - rolls));
    let out = pop(s.on(-4.0, -3.7));
    let hit = fade(s.since(0.0), 0.2) + fade(s.since(two), 0.2);
    stone(
        fx,
        up((at.0 + 0.05 * hit * sin(70.0 * s.now), at.1), LOW - 0.25),
        1.12 * out * gone,
        5.2 * (1.0 - (1.0 - rolls) * (1.0 - rolls)) * s.dir(),
    );
    if rolls > 0.0 && rolls < 0.9 {
        fx.dust(polar(at, to, -1.0), 0.8, (s.t * 3.0).fract(), s.seed + 1);
    }
    // ---- the trunk
    let gone = 1.0 - s.on(3.4, 3.7);
    if s.b < TOSS {
        // across its own head: it staggers under it, left, right
        let up_ = pop(s.on(-4.0, -3.65));
        let tips = 0.42 * sin(TAU * 0.5 * (s.b + 3.5)) * seg(s.b, -3.7, -3.4);
        let heave = eio(s.on(-2.85, TOSS));
        let a = to + PI / 2.0 + 0.2 * tips - 0.9 * heave;
        let p = off(s.me, to, -0.25 * heave, 1.1 * tips);
        let mut place = up(p, MID + 0.6);
        place.2 += 5.0 * (1.0 - up_);
        if up_ > 0.05 {
            trunk(fx, place, a, tips, 0.0);
        }
    } else if s.b < 0.0 {
        // round and round like a blade, high over the page, and it comes down lengthwise
        let u = s.on(TOSS, 0.0);
        let f = lerp(u, u * u, 0.35);
        let p = along(off(s.me, to, -0.25, 0.0), w.mid, f);
        let a0 = to + PI / 2.0 - 0.9;
        let a = a0 + (w.way(1.0) + TAU * 1.5 - a0) * lerp(u, eo(u), 0.4);
        // (in the end it goes in under the ball)
        let h = if u > 0.9 { LOW } else { MID + 0.6 + 4.4 * bump(u) };
        trunk(fx, up(p, h), a, 0.0, 3.0 * u);
        fx.streaks(up(p, MID + 0.4), to, 3.0, 2.6, WHITE, 0.5 * bump(u));
    } else {
        // it lies across the stone: its far end under the enemy, its near one up in the air; then that one goes down
        let shivers = 0.1 * ring(s.since(0.0), 5.0, 0.5);
        let falls = f64::from(s.b >= two);
        let back = pop(s.on(down, down + 0.2));
        let tips = if s.b < two {
            1.0 + shivers
        } else if bare {
            // creak, creak: nobody
            -cos(TAU * s.on(two, two + 2.0))
        } else {
            lerp(-1.0 + 0.14 * ring(s.since(two), 6.0, 0.4), 1.0, back)
        };
        // (it rolls off when all is done)
        let off_ = ei(s.on(down + 0.45, down + 1.35));
        let p = (w.mid.0 - 1.5 * w.side * off_, w.mid.1 + 7.0 * off_);
        if gone > 0.0 {
            trunk(fx, up(p, LOW), w.way(tips * (1.0 - off_)), 0.0, 6.0 * off_);
        }
        thud(fx, w.stone, 2.4, s.since(0.0), s.seed + 2);
        fx.ripple(w.stone, 9.0 * s.since(0.0), 1.2, 2.0, 0.3 * fade(s.since(0.0), 0.4));
        // ---- the second stone falls on its near end
        let shade = s.on(0.25, two);
        if shade > 0.0 && falls < 1.0 {
            fx.paper()
                .ring(w.near, lerp(2.4, 1.6, shade), 0.14, INK, 0.75 * shade)
                .disc(w.near, 1.3 * shade, INK, 0.35 * shade);
        }
        let drops = s.on(two - 0.42, two);
        if drops > 0.0 {
            // (and is thrown home by it, when the enemy comes down)
            let flung = if bare { 0.0 } else { s.on(down, down + 0.9) };
            let p = w.top(-LOAD, tips);
            let p = (
                p.0 - w.side * 9.0 * flung,
                p.1 - 8.5 * (1.0 - ei(drops)) - 4.0 * bump(flung) + 3.0 * flung,
            );
            let k = 1.0 - s.on(3.0, 3.3);
            let lies = if drops < 1.0 {
                0.12 * w.side
            } else {
                LEANS * tips * w.side
            };
            if flung < 1.0 {
                curling(fx, up(p, MID + 0.6), k, lies - 7.0 * flung * w.side);
            }
        }
        thud(fx, w.near, 3.0, s.since(two), s.seed + 3);
        fx.star(up(w.near, LOW - 0.1), 3.0, WHITE, s.since(two), s.seed + 4);
        fx.chips(up(w.near, MID), None, s.since(two), 0.7, 9, 8.0, BIRCH, s.seed + 31);
        thud(fx, ball, 1.9, s.since(down), s.seed + 5);
    }
    // ---- he looks at the first stone: tock. that was all?
    if let Some(b) = s.blows.iter().find(|b| b.slot == 0 && s.b < 0.0) {
        let tock = fade(s.since(lies), 0.3);
        let looks = bump(s.on(lies + 0.25, -0.4));
        fx.pose(
            b.ball,
            Pose {
                off: polar((0.0, 0.0), to, 0.2 * tock - 0.3 * looks),
                roll: -16.0 * looks * s.dir(),
                ..Pose::REST
            },
        );
    }
    // ---- the enemy sits on its far end; up he goes; and down
    if let Some(b) = s.blows.iter().find(|b| b.landed() && b.slot == 0) {
        let on = s.blows.iter().all(|x| x.ball != b.ball || !(x.popped && x.landed())) && !b.shielded;
        if on {
            let flies = seg(s.b, two, down);
            // he looks about: that way, this way
            let looks = bump(s.on(0.35, 0.65)) - bump(s.on(0.65, two));
            let lands = fade(s.since(down), 0.22);
            fx.pose(
                b.ball,
                Pose {
                    // (up past what the blow took, which stands at his upper right)
                    off: (-1.4 * s.dir() * bump(flies), -3.3 * bump(flies)),
                    lift: 6.0 * bump(flies) + 0.35 * f64::from(s.b < two),
                    roll: 14.0 * looks + 720.0 * flies * f64::from(flies < 1.0) * s.dir(),
                    squash: -0.3 * lands,
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
            if flies > 0.0 && flies < 0.45 {
                for i in 0..8 {
                    let a = TAU * f64::from(i) / 8.0 + 0.2;
                    fx.streaks(
                        up(polar(ball, a, 1.9), MID + 0.2),
                        a + PI,
                        1.3,
                        0.2,
                        WHITE,
                        0.9 * (1.0 - flies / 0.45),
                    );
                }
            }
        }
    }
    let strain = s.on(-4.0, -3.7) * (1.0 - s.on(TOSS, TOSS + 0.2));
    let tips = sin(TAU * 0.5 * (s.b + 3.5)) * seg(s.b, -3.7, -3.4) * f64::from(s.b < TOSS);
    let kick = bump(s.on(kicked - 0.1, kicked + 0.25));
    fx.pose(
        s.who,
        Pose {
            off: {
                let p = polar((0.0, 0.0), to + PI / 2.0, 0.3 * tips);
                let q = polar((0.0, 0.0), to, 0.3 * kick - 0.2 * bump(s.on(TOSS, TOSS + 0.4)));
                (p.0 + q.0, p.1 + q.1)
            },
            squash: -0.16 * strain + 0.18 * bump(s.on(TOSS, TOSS + 0.4)),
            way: to,
            roll: 14.0 * tips,
            ..Pose::REST
        },
    );
}

/// What it leaves: the dent of the trunk with its stone's round one across it, and the hollow where the second stone fell.
fn dent(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (w, _) = seesaw(s, shot);
    let ink = hex(0x6b4426);
    let two = s.shots.get(1).is_some_and(|x| x.age >= 0.0);
    let mut pen = fx.paper();
    let r = TRUNK.1;
    for y in [-1.0, 1.0] {
        pen.stroke(
            &[
                off(w.mid, w.way(1.0), -0.5 * TRUNK.0, r * y),
                off(w.mid, w.way(1.0), 0.5 * TRUNK.0, r * y),
            ],
            0.09,
            0.09,
            ink,
            0.5,
        );
    }
    for i in 0..8u64 {
        let x = lerp(-0.45, 0.45, i as f64 / 7.0) * TRUNK.0;
        let y = 0.5 * r * rnd2(s.seed, 40 + i);
        pen.line(
            off(w.mid, w.way(1.0), x, y - 0.18),
            off(w.mid, w.way(1.0), x, y + 0.18),
            0.09,
            ink,
            0.45,
        );
    }
    pen.ring(w.stone, 1.0, 0.09, ink, 0.6);
    if two {
        let near = blob(w.near, 1.45, 0.12, s.seed + 9);
        pen.poly(&near, ink, 0.3);
        fx.cracks(w.near, 2.3, 7, 1.0, 0.7, s.seed + 10);
    }
}

// ---- BAG BURST: too much of a good thing

/// How big the bag gets.
const FULL: f64 = 4.0;

/// Where the bag bursts: just before the one it is meant for. And where the cloth ends, on the far side of the enemies,
/// and begins: at the bag, or before the first of them.
fn half(s: &Strike) -> (P, f64, f64) {
    const WIDE: f64 = 25.7;
    let dir = s.dir();
    let touch = s.shots.first().map_or(s.to, |x| x.at(1.0).0);
    let x = (touch.0 - (FULL + 0.4) * dir).clamp(FULL, WIDE - FULL);
    let y = along(touch, (0.0, 0.5 * s.page.1), 0.5).1;
    let first = s
        .foes
        .iter()
        .map(|b| b.at.0 * dir)
        .fold(f64::INFINITY, f64::min)
        .min(x * dir + 1.6)
        - 1.6;
    ((x, y), first * dir, if dir > 0.0 { WIDE + 0.6 } else { -0.6 })
}

/// When the cloth is pulled away again.
const PULLED: (f64, f64) = (1.75, 2.6);

fn bag_burst(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    let (c, mid, far) = half(s);
    if s.b < 0.0 {
        // a breath on every beat, each bigger than the last
        let breath = |b0: f64| pop(s.on(b0, b0 + 0.35));
        let r = 0.5 + 0.75 * breath(-4.0) + 0.95 * breath(-3.0) + 1.05 * breath(-2.0) + 1.0 * breath(-1.0);
        let tight = eio(s.on(-2.2, -0.9));
        let shakes = 0.02 * tight * sin(85.0 * s.now);
        let from = off(s.me, angle(s.me, c), 1.9, 0.0);
        let at = along(from, c, eio(s.on(-3.6, -1.7)));
        bag(
            fx,
            up(
                (at.0 + shakes * r, at.1 + 0.12 * r * sin(2.6 * s.now) * (1.0 - tight)),
                HIGH - 0.5,
            ),
            if dir > 0.0 { 0.0 } else { PI } + 0.08 * sin(2.0 * s.now),
            Bag {
                r: r * (1.0 + shakes),
                wag: 0.45 * sin(4.0 * s.now),
                tight,
            },
        );
        for i in 0..3u64 {
            // the page is sucked at, or blown at, all round it
            fx.dust(
                polar(at, TAU * i as f64 / 3.0 + 0.6, r + 0.8),
                0.7,
                s.on(-0.9 + 0.1 * i as f64, -0.2),
                s.seed + i,
            );
        }
        thistle(
            fx,
            (c.0 + 0.3 * dir, c.1),
            FULL - 0.05,
            eio(s.on(-1.6, -0.75)) * 0.8 + 0.2 * ei(s.on(-0.25, 0.0)),
        );
    } else {
        let age = s.since(0.0);
        // (the bag's own cloth opens out: it covers at once what the bag did)
        let front = lerp(c.0 + 0.6 * FULL * dir, far, eio(s.on(-0.05, 0.9)));
        let near = lerp(mid, far, ei(s.on(PULLED.0, PULLED.1)));
        if s.b < PULLED.1 {
            cloth(fx, s, near, front);
        }
        burst(fx, c, age, s.seed);
        thistle(fx, (c.0 + 0.3 * dir, c.1), FULL - 0.05, 1.0 - eo(s.on(0.05, 0.6)));
        fx.ripple(c, 20.0 * age, 1.8, 2.0, 0.4 * fade(age, 0.45));
        for b in s.blows.iter().filter(|b| b.landed() && !b.popped && !b.shielded) {
            // whisked away from under them: they rock, and stand
            let there = lerp(
                PULLED.0,
                PULLED.1,
                seg((b.at.0 - mid).abs() / (far - mid).abs(), 0.0, 1.0).sqrt(),
            );
            let rocks = ring(s.since(there), 3.2, 0.5) * f64::from(s.b > there);
            fx.pose(
                b.ball,
                Pose {
                    roll: 26.0 * dir * rocks,
                    off: (0.16 * dir * rocks, 0.0),
                    ..Pose::REST
                },
            );
        }
    }
    let puffs = breath_in(s, &[-4.0, -3.0, -2.0, -1.0]);
    fx.pose(
        s.who,
        Pose {
            size: 1.0 + 0.16 * puffs,
            off: (-0.5 * dir * bump(s.on(0.0, 0.7)), 0.0),
            roll: -20.0 * dir * bump(s.on(0.0, 0.7)),
            ..Pose::REST
        },
    );
}

/// The bang: rags of tartan, a white star of torn seams, and the three drones off over the page.
fn burst(fx: &mut Fx, c: P, age: f64, seed: u64) {
    let u = seg(age, 0.0, 0.32);
    let big = lerp(0.36, 0.5, seg(u, 0.0, 0.5)) * (1.0 - ei(seg(u, 0.5, 1.0)));
    if u < 1.0 && big > 0.05 {
        // (it grows and shrinks away evenly: the picture must not jump to white, nor from white to green)
        let mut t = Tool::new(Place::page(HIGH));
        t.slab(&jagged(c, 5.0 * big, 13, 0.62, 0.3, 0.2, seed), mix(WHITE, LIGHT, 0.3))
            .flat();
        t.slab(&jagged(c, 4.0 * big, 13, 0.6, 0.3, 0.2, seed), WHITE).flat();
        fx.tool(t);
    }
    fx.scraps(up(c, HIGH), age, 1.1, 16, 13.0, GREEN, seed);
    fx.scraps(up(c, HIGH), age, 1.0, 10, 15.0, RED, seed + 1);
    fx.scraps(up(c, HIGH), age, 1.0, 6, 11.0, GOLD, seed + 2);
    for i in 0..3u64 {
        let v = seg(age, 0.0, 1.15);
        if v >= 1.0 {
            break;
        }
        let way = -PI / 2.0 + 1.9 * (i as f64 - 1.0) + 0.3;
        let p = polar(c, way, 1.0 + 7.5 * eo(v));
        let mut t = Tool::new(Place::along(
            up(p, 1.0 + 3.5 * bump(v)),
            way + (9.0 + 2.0 * i as f64) * v,
        ));
        let k = 1.0 - ei(seg(v, 0.85, 1.0));
        drone(&mut t, (-1.25 * k, 0.0), (1.25 * k, 0.0), 1.15 * k);
        fx.tool(t);
    }
}

/// A thistle on its long stem that leans in from over the page's upper edge until its spines are at the bag (`near` 1).
fn thistle(fx: &mut Fx, c: P, r: f64, near: f64) {
    if near <= 0.02 {
        return;
    }
    let way = PI / 2.0 + 0.25;
    let touch = polar(c, way + PI, r);
    let head = polar(touch, way + PI, 0.75 + 7.5 * (1.0 - near));
    let h = HIGH + 0.5;
    let stem: Vec<(P, f64)> = (0..=8)
        .map(|i| {
            let u = f64::from(i) / 8.0;
            (off(head, way + PI, 0.4 + 9.0 * u, 0.7 * sin(PI * u)), 0.17)
        })
        .collect();
    fx.band(h - 0.1, stem, hex(0x4f8f45), 0.0, true, 1.0);
    let mut t = Tool::new(Place::along(up(head, h), way));
    // leaves with points
    for y in [-1.0, 1.0] {
        t.slab(
            &[
                (-1.9, 0.1 * y),
                (-1.7, 0.95 * y),
                (-1.35, 0.7 * y),
                (-1.05, 1.25 * y),
                (-0.8, 0.6 * y),
                (-0.95, 0.1 * y),
            ],
            hex(0x5fa552),
        );
    }
    // the purple tuft, then its green cup with spines
    let tuft: Vec<P> = (0..=14)
        .map(|i| {
            let a = -1.15 + 2.3 * f64::from(i) / 14.0;
            let far = if i % 2 == 0 { 1.12 } else { 0.86 };
            (far * cos(a) - 0.12, far * sin(a) * 0.95)
        })
        .chain([(-0.3, 0.35), (-0.3, -0.35)])
        .collect();
    t.slab(&tuft, hex(0xa24fd0));
    t.oval((-0.35, 0.0), 0.52, 0.56, hex(0x3f7f3c));
    for i in 0..5 {
        let a = -1.1 + 0.55 * f64::from(i);
        let p = (-0.3 + 0.45 * cos(a), 0.5 * sin(a));
        t.slab(
            &[
                (p.0 - 0.1, p.1 - 0.08),
                (p.0 + 0.32 * cos(a), p.1 + 0.3 * sin(a)),
                (p.0 - 0.02, p.1 + 0.1),
            ],
            hex(0xbfe8a0),
        )
        .flat();
    }
    fx.tool(t);
}

/// The tartan over the enemies' side, from `near` to `front`, a bump in it wherever a ball stands under it.
fn cloth(fx: &mut Fx, s: &Strike, near: f64, front: f64) {
    let (x0, x1) = (near.min(front), near.max(front));
    if x1 - x0 < 0.15 {
        return;
    }
    let (y0, y1) = (-0.35, s.page.1 + 0.35);
    let mut t = Tool::new(Place::page(MID + 0.3));
    // both its running edges wave
    let wave = |x: f64, y: f64| {
        let edge = if (x - front).abs() < 0.01 { 0.35 } else { 0.22 };
        x + edge * sin(1.3 * y + 7.0 * s.now)
    };
    let n = 14;
    let mut sheet: Vec<P> = (0..=n)
        .map(|i| {
            let y = lerp(y0, y1, f64::from(i) / f64::from(n));
            (wave(x0, y), y)
        })
        .collect();
    sheet.extend((0..=n).rev().map(|i| {
        let y = lerp(y0, y1, f64::from(i) / f64::from(n));
        (wave(x1, y), y)
    }));
    // whoever is gone has gone through it
    let holes: Vec<(P, f64)> = (s.blows.iter())
        .filter(|b| b.popped && b.age > 0.0)
        .map(|b| (b.at, 2.15 * pop(seg(b.age, 0.0, 0.16))))
        .collect();
    if holes.is_empty() {
        t.slab(&sheet, DARK).flat();
    } else {
        // (in strips where it is torn, whole beside that)
        let from = holes.iter().map(|(c, r)| c.0 - r).fold(f64::INFINITY, f64::min);
        let to = holes.iter().map(|(c, r)| c.0 + r).fold(f64::NEG_INFINITY, f64::max);
        let (from, to) = (from.clamp(x0, x1), to.clamp(x0, x1));
        let mut side = |a: f64, b: f64, waves: (bool, bool)| {
            if b - a < 0.05 {
                return;
            }
            let ys = |i: i32| lerp(y0, y1, f64::from(i) / f64::from(n));
            let at = |x: f64, y: f64, waved: bool| if waved { wave(x, y) } else { x };
            let mut pts: Vec<P> = (0..=n).map(|i| (at(a, ys(i), waves.0), ys(i))).collect();
            pts.extend((0..=n).rev().map(|i| (at(b, ys(i), waves.1), ys(i))));
            t.slab(&pts, DARK).flat();
        };
        side(x0, from + 0.01, (true, false));
        side(to - 0.01, x1, (false, true));
        let strips = ((to - from) / 0.2).ceil().max(1.0) as u32;
        for i in 0..strips {
            let a = lerp(from, to, f64::from(i) / f64::from(strips));
            let b = lerp(from, to, f64::from(i + 1) / f64::from(strips));
            let mid = 0.5 * (a + b);
            for (p, q) in apart((y0, y1), (mid, mid), true, &holes) {
                t.slab(&[(a, p), (b + 0.01, p), (b + 0.01, q), (a, q)], DARK).flat();
            }
        }
    }
    let reach = |upright: bool, v: f64| -> Option<(f64, f64)> {
        if upright {
            Some((y0 + 0.05, y1 - 0.05))
        } else {
            Some((wave(x0, v) + 0.05, wave(x1, v) - 0.05))
        }
    };
    const CHECK: f64 = 2.3;
    weave(
        &mut t,
        (0.0, 0.0),
        (x0 + 0.4, x1 - 0.4),
        (y0 + 0.1, y1 - 0.1),
        CHECK,
        &reach,
        &holes,
    );
    // who is under it
    let mut humps = vec![];
    for b in &s.foes {
        if b.at.0 < x0 + 0.6 || b.at.0 > x1 - 0.6 {
            continue;
        }
        let struck = s
            .blows
            .iter()
            .filter(|x| x.ball == b.ball)
            .map(|x| x.age)
            .fold(f64::NEG_INFINITY, f64::max);
        if s.blows.iter().any(|x| x.ball == b.ball && x.popped && x.age > 0.0) {
            continue;
        }
        let jump = bump(seg(struck, 0.0, 0.3));
        let wriggles = 0.12 * sin(13.0 * s.now + 2.0 * b.ball as f64);
        let r = 1.22 + 0.34 * jump;
        let c = (b.at.0 + wriggles, b.at.1 - 0.35 * jump);
        // the cloth stands up over them: its checks are nearer to the eye there
        t.oval(c, r, r, DARK).flat();
        let round = |upright: bool, v: f64| -> Option<(f64, f64)> {
            let (o, along) = if upright { (c.0, c.1) } else { (c.1, c.0) };
            let h = r * r - (v - o) * (v - o);
            (h > 0.02).then(|| (along - h.sqrt(), along + h.sqrt()))
        };
        let near = 1.16;
        weave(
            &mut t,
            (c.0 * (1.0 - near), c.1 * (1.0 - near)),
            (c.0 - r, c.0 + r),
            (c.1 - r, c.1 + r),
            CHECK * near,
            &round,
            &[],
        );
        humps.push((c, r));
    }
    fx.tool(t);
    for (c, r) in humps {
        hump(fx, c, r);
    }
    for (i, &(c, r)) in holes.iter().enumerate() {
        if c.0 - r > x0 && c.0 + r < x1 {
            torn(fx, c, r, s.seed + 80 + i as u64);
        }
    }
    // folds run over it as it goes
    for i in 0..4 {
        let v = 0.2 + 0.2 * f64::from(i) + 0.05 * sin(3.0 * s.now + f64::from(i));
        let x = lerp(x0, x1, v);
        let fold: Vec<(P, f64)> = (0..=10)
            .map(|j| {
                let y = lerp(y0 + 0.3, y1 - 0.3, f64::from(j) / 10.0);
                ((x + 0.35 * sin(0.8 * y + 5.0 * s.now + f64::from(i)), y), 0.16)
            })
            .collect();
        fx.band(MID + 0.32, fold, if i % 2 == 0 { WHITE } else { INK }, 0.0, false, 0.16);
    }
    // its hem runs over the page first, rolled
    if s.b < 1.0 || s.b > PULLED.0 {
        let x = if s.b < 1.0 { front } else { near };
        let roll: Vec<(P, f64)> = (0..=n)
            .map(|i| {
                let y = lerp(y0, y1, f64::from(i) / f64::from(n));
                ((wave(x, y), y), 0.3)
            })
            .collect();
        fx.band(MID + 0.4, roll, GREEN, 0.25, true, 1.0);
    }
}

/// The rags round a hole `r` big in the cloth: burst from below, they stand out all round, their pale lining up.
fn torn(fx: &mut Fx, c: P, r: f64, seed: u64) {
    let mut t = Tool::new(Place::page(MID + 0.36));
    let n = 9;
    for i in 0..n {
        let wide = TAU / f64::from(n);
        let a = wide * (f64::from(i) + 0.25 * rnd2(seed, i as u64));
        let far = r * (1.42 + 0.3 * rnd(seed, 20 + i as u64));
        let bend = 0.2 * rnd2(seed, 40 + i as u64);
        let (p, q) = (polar(c, a - 0.52 * wide, 0.97 * r), polar(c, a + 0.52 * wide, 0.97 * r));
        let tip = polar(c, a + bend, far);
        t.slab(
            &[p, polar(c, a - 0.2 * wide + 0.5 * bend, 0.6 * (r + far)), tip, q],
            hex(0xe8f0cc),
        );
        t.slab(
            &[p, along(p, tip, 0.62), along(q, tip, 0.35), q],
            mix(hex(0xe8f0cc), GREEN, 0.45),
        )
        .flat();
    }
    fx.tool(t);
}

/// The light and the shade of a bump `r` round `c` in the cloth, and the folds that run down from it.
fn hump(fx: &mut Fx, c: P, r: f64) {
    let h = MID + 0.31;
    let mut arc = |k: f64, from: f64, to: f64, w: f64, col: Col, a: f64| {
        let pts: Vec<(P, f64)> = (0..=12)
            .map(|i| {
                let u = f64::from(i) / 12.0;
                (
                    polar(c, lerp(from, to, u), k * r),
                    w * r * sin(PI * u).max(0.0).sqrt() + 0.01,
                )
            })
            .collect();
        fx.band(h, pts, col, 0.0, false, a);
    };
    // (its shade falls to the right and down; the light comes from the left above)
    arc(1.16, -0.75, 2.3, 0.2, INK, 0.34);
    arc(0.86, -0.7, 2.25, 0.15, INK, 0.24);
    arc(0.66, -0.5, 2.05, 0.1, INK, 0.12);
    arc(0.98, 2.75, 5.1, 0.05, WHITE, 0.55);
    arc(0.66, 3.0, 4.85, 0.17, WHITE, 0.3);
    arc(0.6, 3.4, 4.45, 0.09, WHITE, 0.55);
    for i in 0..7 {
        let a = TAU * (f64::from(i) + 0.35) / 7.0;
        for (da, col, k) in [(0.0, INK, 0.26), (0.13, WHITE, 0.26)] {
            let fold = vec![
                (polar(c, a + da, 1.04 * r), 0.1),
                (polar(c, a + da + 0.08, 1.4 * r), 0.07),
                (polar(c, a + da + 0.1, 1.95 * r), 0.01),
            ];
            fx.band(h, fold, col, 0.0, false, k);
        }
    }
}

/// The dye came off: their side of the page has a breath of tartan in it.
fn dyed(fx: &mut Fx, s: &Strike) {
    if s.b < PULLED.0 {
        return;
    }
    let (_, mid, far) = half(s);
    let near = lerp(mid, far, ei(s.on(PULLED.0, PULLED.1)));
    let (x0, x1) = (mid.min(near).max(0.0), mid.max(near).min(25.7));
    let (y0, y1) = (0.0, s.page.1);
    let wide = 2.3;
    let mut pen = fx.stain();
    let mut line = |p: P, q: P, w: f64, col: Col, a: f64| {
        pen.line(p, q, w, col, a);
    };
    for i in 0..13 {
        let x = wide * f64::from(i);
        for (dx, w, col, a) in [
            (0.0, 0.44 * wide, GREEN, 0.13),
            (0.5 * wide, 0.26, RED, 0.2),
            (0.27 * wide, 0.14, GOLD, 0.25),
        ] {
            let v = x + dx;
            if v > x0 + 0.1 && v < x1 - 0.1 {
                line((v, y0), (v, y1), w, col, a);
            }
            if v > y0 + 0.1 && v < y1 - 0.1 && x1 - x0 > 0.3 {
                line((x0, v), (x1, v), w, col, a);
            }
        }
    }
}
