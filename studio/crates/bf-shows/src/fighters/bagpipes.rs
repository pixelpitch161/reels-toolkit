//! BAGPIPES' show ([`Show`]): the four attacks of its kit as Bar Fight's page draws them: the Highland games on a sheet of
//! music, in the tartan and with the drones of its Boxing.
//!
//! - Ordinary, Bag inflate (area), from its Boxing: it blows up a tartan bag, breath by breath, and lets it go: off it
//!   tears like a balloon, its drones flailing, slaps on the ball like a wet cloth and lets out all it has left.
//! - LV2, WAR CRY (big ring), new: a Highlander, seen from right above, comes over in three leaps and spins on the ball,
//!   and his kilt opens into a wheel that knocks round whoever it reaches.
//! - LV3, HIGHLAND FLING (2 shots), new: it tosses the caber: a tree trunk turns over in the air, lands on its end before
//!   the ball, stands, sways, and on two it falls.
//! - LOW, BAG BURST (wave), its Boxing's name and end: the bag swells over half of the page, a thistle pricks it, and
//!   the whole tartan comes down over the enemies like a tablecloth, and is pulled away again from under them.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    turn,
};
use bf_picture::page::strike::{
    Act, Col, Fx, HIGH, Hit, INK, LOW, MID, On, P3, Place, Pose, Shot, Show, Strike, Tool, WHITE, hex, jagged, mix,
    thud, up,
};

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
/// How much of the bag and its cloth goes to ink in the dark room of its LOW: painted cloth takes no shade of its own, and
/// half a page of it was as bright as by day.
const DUSK: f64 = 0.34;

/// Tartan over the tool `t` wherever `reach` says there is cloth: `reach(true, x)` gives the ends of the cloth up and down
/// at `x`, `reach(false, y)` those from left to right at `y`. `wide` is one repeat of it, counted from `org`.
fn weave(
    t: &mut Tool,
    org: P,
    x: (f64, f64),
    y: (f64, f64),
    wide: f64,
    reach: &dyn Fn(bool, f64) -> Option<(f64, f64)>,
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
        let pts = if upright {
            [(a, p.0), (b, q.0), (b, q.1), (a, p.1)]
        } else {
            [(p.0, a), (q.0, b), (q.1, b), (p.1, a)]
        };
        t.slab(&pts, col).flat();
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

/// How a bag is just now: how full (its radius in balls), and how its drones wag.
#[derive(Clone, Copy)]
struct Bag {
    r: f64,
    wag: f64,
    /// It is strained: its seams show.
    tight: f64,
    /// How much of its colours goes to ink.
    dusk: f64,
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
    );
    t.tint(INK, b.dusk);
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
    weave(&mut t, (0.1, 0.05), (-1.6, 1.6), (-1.3, 1.3), 0.95, &reach);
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

// ---- Bag inflate: blown up, held, and let go

fn lets_go(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let to = angle(s.me, touch);
    let ball = lands_by(s, shot);
    // one breath, two, three
    let breath = |b0: f64| pop(s.on(b0, b0 + 0.3));
    let full = 0.45 + 0.4 * breath(-4.0) + 0.42 * breath(-3.5) + 0.45 * breath(-3.0);
    const GOES: f64 = -2.5;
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
            dusk: 0.0,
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
            fx.puff(
                up(polar(p, way + PI, 1.6), 1.2),
                0.6,
                BREATH,
                seg(s.since(b0), 0.0, 0.5),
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

/// How deep it breathes in just before each of these beats, and blows out on them.
fn breath_in(s: &Strike, beats: &[f64]) -> f64 {
    beats
        .iter()
        .map(|&b| bump(s.on(b - 0.25, b + 0.05)) - 0.8 * bump(s.on(b + 0.02, b + 0.35)))
        .sum()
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

// ---- WAR CRY: a Highlander from right above, and his kilt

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

/// His legs under it: white socks with a red flash and black shoes, `out` how far they stick out from under the hem,
/// left and right.
fn legs(fx: &mut Fx, c: P3, turned: f64, r: f64, out: (f64, f64)) {
    let mut t = Tool::new(Place::along(c, turned));
    for (y, out) in [(-1.0, out.0), (1.0, out.1)] {
        if out < 0.05 {
            continue;
        }
        let a = 0.62 * y;
        let foot = polar((0.0, 0.0), a, r - 0.35 + 0.95 * out);
        t.taper(&[polar((0.0, 0.0), a, 0.3), foot], 0.24, 0.2, IVORY);
        t.taper(&[polar(foot, a, -0.34), polar(foot, a, -0.2)], 0.24, 0.24, RED);
        t.taper(&[polar(foot, a, -0.02), polar(foot, a + 0.25 * y, 0.5)], 0.25, 0.2, INK);
    }
    fx.tool(t);
}

/// The Highlander over his kilt: his shoulders across `turned`, both arms up, and his bonnet; `k` big.
fn highlander(fx: &mut Fx, at: P3, turned: f64, k: f64, arms: f64, nod: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, turned).scaled(k, k));
    let skin = hex(0xf0bd94);
    let shirt = hex(0xf6f2e8);
    // his arms: out from the shoulders, then up over his head as they dance it
    for y in [-1.0, 1.0] {
        let shoulder = (0.0, 0.62 * y);
        let elbow = (0.25 + 0.5 * arms, (1.05 + 0.12 * arms) * y);
        let hand = (lerp(0.75, 0.62, arms), lerp(0.95, 0.42, arms) * y);
        t.taper(&[shoulder, elbow], 0.24 * k, 0.19 * k, shirt);
        t.taper(&[elbow, hand], 0.18 * k, 0.14 * k, skin);
        t.dot(hand, 0.17 * k, skin);
    }
    // his back, a sash of tartan over it
    t.oval((-0.05, 0.0), 0.42, 0.78, hex(0x2d3348));
    t.slab(&[(-0.4, 0.3), (-0.3, 0.55), (0.32, -0.32), (0.22, -0.56)], RED)
        .flat();
    t.slab(&[(-0.36, 0.38), (-0.33, 0.47), (0.29, -0.4), (0.26, -0.48)], GOLD)
        .flat();
    // his red beard sticks out in front, his bonnet has a red pompom and two ribbons
    t.oval((0.42 + 0.3 * nod, 0.0), 0.26, 0.22, hex(0xd9702a));
    let head = (0.08 + 0.3 * nod, 0.0);
    t.slab(
        &[
            (head.0 - 0.35, 0.05),
            (head.0 - 0.85, 0.22),
            (head.0 - 0.8, 0.02),
            (head.0 - 0.35, -0.08),
        ],
        INK,
    )
    .flat();
    t.oval(head, 0.46, 0.46, hex(0x24427a));
    t.oval(head, 0.33, 0.33, hex(0x315a9e)).flat();
    t.dot((head.0, head.1), 0.17 * k, RED);
    fx.tool(t);
}

fn war_cry(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let dir = s.dir();
    let to = angle(s.me, s.to);
    let c = if shot.on == On::Ball {
        lands_by(s, shot)
    } else {
        shot.at(1.0).0
    };
    let wide = s.reach.max(2.6) + 0.35;
    let first = off(s.me, to, 1.9, 0.0);
    const BIG: f64 = 1.22;
    // how he is turned while he spins, and how fast
    let spun = |b: f64| TAU * 2.4 * (1.0 - (1.0 - seg(b, 0.0, 2.3)).powi(3));
    if s.b < -2.5 {
        // out of the ball he comes, and stamps: left, right
        let out = pop(s.on(-4.0, -3.7));
        let p = along(s.me, first, eo(s.on(-4.0, -3.7)));
        let left = bump(s.on(-3.55, -3.2));
        let right = bump(s.on(-3.05, -2.7));
        for (i, b0) in [-3.25, -2.75].into_iter().enumerate() {
            let side = if i == 0 { -1.0 } else { 1.0 };
            thud(fx, off(p, to, 1.0, 0.8 * side), 0.8, s.since(b0), s.seed + i as u64);
        }
        let sway = 0.32 * (right - left);
        let h = MID + 0.2 + 0.7 * (left + right);
        let r = 1.35 * out + 0.25 * (left + right);
        legs(fx, up(p, h - 0.1), to + sway, r, (0.35 + left, 0.35 + right));
        kilt(fx, up(p, h), r, to + sway, 0.0, s.now);
        highlander(fx, up(p, h + 0.6), to + sway, BIG * out, eo(s.on(-3.6, -3.4)), 0.0);
        streak_cry(fx, off(p, to, 0.9, 0.0), to, s.since(-2.85), s.seed);
    } else if s.b < 0.0 {
        // three leaps, a leg out on each
        let f = s.on(-2.5, 0.0);
        let i = (3.0 * f).floor().min(2.0);
        let u = 3.0 * f - i;
        let (p, _) = shot.at(f);
        let p = along(first, p, eo(seg(f, 0.0, 0.3)));
        let high = bump(u) * (1.5 + 0.6 * i);
        for j in 1..3 {
            let v = f64::from(j) / 3.0;
            thud(
                fx,
                shot.at(v).0,
                0.9,
                s.since(lerp(-2.5, 0.0, v)),
                s.seed + 5 + j as u64,
            );
        }
        let turned = to + TAU * eio(u) * f64::from(i > 0.0) * dir;
        let r = 1.35 + 0.85 * bump(u);
        let kick = 0.4 + 0.8 * bump(u);
        legs(
            fx,
            up(p, MID + 0.1 + high),
            turned,
            r,
            if i == 1.0 { (0.3, kick) } else { (kick, 0.3) },
        );
        kilt(
            fx,
            up(p, MID + 0.2 + high),
            r,
            turned,
            0.5 * dir * bump(u) * f64::from(i > 0.0),
            s.now,
        );
        highlander(fx, up(p, MID + 0.8 + high), turned, BIG, 1.0, 0.0);
    } else {
        let open = pop(seg(s.since(0.0), 0.0, 0.16)).min(1.12);
        let shuts = eio(s.on(1.7, 2.3));
        let leaves = eio(s.on(2.25, 2.6));
        let side = if c.1 < 0.5 * s.page.1 { 1.0 } else { -1.0 };
        let beside = off(c, 0.0, -2.4 * dir, 1.3 * side);
        let p = along(c, beside, leaves);
        let turned = to + dir * spun(s.b);
        let gone = 1.0 - ei(s.on(3.65, 3.95));
        let r = lerp(lerp(1.6, wide, open), 1.35, shuts) * gone;
        // the wheel turns under the balls, he on the one he landed on
        let hop = bump(leaves);
        let fast = 1.0 - seg(s.b, 0.0, 2.3);
        let low = shuts < 0.5;
        if !low {
            let bows = bump(s.on(2.85, 3.5));
            legs(
                fx,
                up(p, MID + 0.1 + hop),
                to,
                r,
                (0.35 * gone, (0.35 + 0.5 * bows) * gone),
            );
        }
        kilt(
            fx,
            up(p, if low { LOW - 0.2 } else { MID + 0.2 + hop }),
            r,
            turned,
            dir * 0.9 * fast * fast,
            s.now,
        );
        if shuts < 0.4 {
            // the wind of its hem
            for i in 0..3 {
                let a = turned + TAU * f64::from(i) / 3.0;
                let still = seg(s.b, 1.0, 1.7);
                fx.arc3(
                    up(p, 0.9),
                    wide + 0.2,
                    a,
                    a + 1.2 * (1.0 - still),
                    0.16,
                    WHITE,
                    0.8 * (1.0 - still),
                );
            }
        }
        // and he bows
        let bow = bump(s.on(2.85, 3.5));
        let k = gone * BIG;
        let faces = if s.b > 2.2 {
            turn(turned, PI / 2.0, eio(s.on(2.2, 2.6)))
        } else {
            turned
        };
        highlander(fx, up(p, MID + 0.8 + hop), faces, k, 1.0 - 0.9 * bow, bow);
        streak_cry(fx, c, to, s.since(0.0), s.seed + 1);
        for (i, b) in s
            .blows
            .iter()
            .filter(|b| b.landed() && !b.popped && !b.shielded)
            .enumerate()
        {
            // whoever the hem takes is whipped round like a top
            fx.pose(
                b.ball,
                Pose {
                    roll: dir * (720.0 + 90.0 * i as f64) * eo(s.on(0.02, 2.3)),
                    ..Pose::REST
                },
            );
        }
        if s.b > 3.6 {
            fx.puff(up(beside, MID), 1.2, BREATH, seg(s.since(3.75), 0.0, 0.4), s.seed + 13);
        }
    }
    let hop = bump(s.on(-4.0, -3.7));
    fx.pose(
        s.who,
        Pose {
            squash: -0.16 * hop,
            way: to,
            off: polar((0.0, 0.0), to, -0.25 * hop),
            ..Pose::REST
        },
    );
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

// ---- HIGHLAND FLING: the caber

/// How long the trunk is and how thick, half.
const TRUNK: (f64, f64) = (5.6, 0.56);
const BARK: Col = hex(0x8a5a34);
const CUT: Col = hex(0xecc98e);

/// The trunk seen from above: its foot at `foot`, leaning toward `way`, `tall` of it upright (0 it lies, 1 it stands).
fn trunk(fx: &mut Fx, foot: P, h: f64, way: f64, tall: f64, near_end_up: bool) {
    let (long, r) = TRUNK;
    let lies = long * (1.0 - tall * tall).max(0.0).sqrt();
    let place = Place::along(up(foot, h), way);
    let mut t = Tool::new(place);
    // what stands up comes toward the eye: that end is bigger
    let big = 1.0 + 0.35 * tall;
    let (r0, r1) = if near_end_up { (r, r * big) } else { (r * big, r) };
    if lies > 0.25 {
        let arc = |x: f64, r: f64, side: f64| {
            (0..=6).map(move |i| {
                let a = side * (PI / 2.0 - PI * f64::from(i) / 6.0);
                (x + side * r * (0.12 + 0.88 * tall) * cos(a) * 1.0, r * sin(a))
            })
        };
        let mut pts: Vec<P> = arc(lies, r1, 1.0).collect();
        pts.extend(arc(0.0, r0, -1.0));
        t.slab(&pts, BARK);
        // its round side: lit above, dark below, and the bark's cracks
        for (y0, y1, col) in [
            (-0.93, 0.93, BARK),
            (-0.72, -0.3, mix(BARK, CUT, 0.32)),
            (-0.6, -0.45, mix(BARK, CUT, 0.6)),
            (0.45, 0.93, mix(BARK, INK, 0.3)),
        ] {
            t.slab(&[(0.0, r0 * y0), (lies, r1 * y0), (lies, r1 * y1), (0.0, r0 * y1)], col)
                .flat();
        }
        for (i, y) in [-0.8, -0.12, 0.2, 0.7].into_iter().enumerate() {
            let from = 0.12 * lies + 0.1 * i as f64;
            t.slab(
                &[
                    (from, r0 * y - 0.03),
                    (0.93 * lies, r1 * y - 0.03),
                    (0.93 * lies, r1 * y + 0.03),
                    (from, r0 * y + 0.03),
                ],
                hex(0x5f3b20),
            )
            .flat();
        }
        // a branch that was sawn off
        t.oval((0.42 * lies, 0.4 * r), 0.2 * (lies / long).max(0.3), 0.16, CUT);
    }
    // the end one sees: rings
    let (x, rr) = if near_end_up { (lies, r1) } else { (0.0, r0) };
    let thin = (0.12 + 0.88 * tall).min(1.0);
    t.oval((x, 0.0), rr * thin * 1.04, rr * 1.04, BARK);
    t.oval((x, 0.0), 0.84 * rr * thin, 0.84 * rr, CUT).flat();
    for k in [0.6, 0.34] {
        t.oval((x, 0.0), k * rr * thin, k * rr, hex(0xc08a4c)).flat();
        t.oval((x, 0.0), (k - 0.12) * rr * thin, (k - 0.12) * rr, CUT).flat();
    }
    fx.tool(t);
}

fn caber(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let to = angle(s.me, touch);
    let ball = lands_by(s, shot);
    let first = off(s.me, to, 1.75, 0.0);
    let stands = polar(touch, way, -0.62);
    let two = s.shots.get(1).map_or(1.0, |x| s.b - x.age / s.beat);
    if s.b < -2.5 {
        // up on its end before him; it sways, and he under it
        let up_ = eo(s.on(-4.0, -3.6));
        let sway = 0.35 * sin(TAU * 0.5 * (s.b + 3.6)) * seg(s.b, -3.6, -3.3);
        let lean = eio(s.on(-2.9, -2.5));
        let tall = lerp(0.2, 0.995, up_) - 0.12 * sway.abs() - 0.3 * lean;
        trunk(
            fx,
            first,
            MID + 0.5,
            to + PI * f64::from(sway < 0.0) * (1.0 - lean),
            tall,
            true,
        );
        thud(fx, first, 1.1, s.since(-3.6), s.seed);
    } else if s.b < 0.0 {
        // over and over; the higher, the bigger
        let f = s.on(-2.5, 0.0);
        let p = along(first, stands, f);
        let a = lerp(0.95, 0.5 * PI + TAU * 1.0, eio(f) * 0.35 + 0.65 * f);
        let tall = sin(a).abs();
        let lies = TRUNK.0 * cos(a).abs();
        let turned = if cos(a) >= 0.0 { to } else { to + PI };
        let mid = polar(p, turned, -0.5 * lies * bump(f).min(1.0));
        let h = MID + 0.6 + 3.2 * bump(f);
        trunk(fx, mid, h, turned, tall.min(0.997), sin(a) >= 0.0);
    } else if s.b < two {
        // it stands. it sways. oh no
        let u = s.b / two;
        let sway = 0.1 * ring(s.since(0.0), 4.0, 0.7);
        let falls = ei(seg(u, 0.42, 1.0));
        let a = (PI / 2.0 - 0.06 - sway.abs()) * (1.0 - falls);
        let back = sway < 0.0 && falls <= 0.0;
        trunk(
            fx,
            stands,
            MID + 0.3,
            if back { way + PI } else { way },
            sin(a).min(0.997),
            true,
        );
        thud(fx, stands, 1.5, s.since(0.0), s.seed + 1);
        fx.ripple(stands, 9.0 * s.since(0.0), 1.2, 2.0, 0.3 * fade(s.since(0.0), 0.4));
    } else {
        // timber. and it rolls off him, and out of the picture
        let hop = 0.5 * bump(s.on(two, two + 0.3));
        let rolls = ei(s.on(two + 0.7, two + 2.4));
        let side = if ball.1 < 0.5 * s.page.1 { 1.0 } else { -1.0 };
        let p = off(stands, way, 0.0, 9.0 * rolls * side);
        let gone = 1.0 - s.on(two + 2.1, two + 2.5);
        if gone > 0.0 {
            trunk(fx, p, MID + 0.15 + hop, way, 0.0, true);
        }
        for i in 0..5u64 {
            let q = polar(stands, way, 0.5 + 1.2 * i as f64);
            fx.dust(q, 0.9, seg(s.since(two), 0.0, 0.6), s.seed + 20 + i);
        }
        fx.chips(up(ball, MID), None, s.since(two), 0.7, 10, 7.0, BARK, s.seed + 31);
        fx.ridge(
            &[off(stands, way, 0.0, -1.1), off(stands, way, TRUNK.0, -1.1)],
            0.5,
            0.6 * fade(s.since(two), 0.35),
        );
    }
    // ---- him: knocked down; then flat as a pancake, and blop, round again
    if let Some(b) = s
        .blows
        .iter()
        .rev()
        .find(|b| b.landed())
        .filter(|b| !b.popped && !b.shielded)
    {
        let flat = if s.b >= two {
            1.0 - pop(s.on(two + 1.5, two + 1.75))
        } else {
            0.0
        };
        fx.pose(
            b.ball,
            Pose {
                squash: -0.34 * flat - 0.12 * fade(s.since(0.0), 0.2) * f64::from(s.b < two),
                way: way + PI / 2.0,
                ..Pose::REST
            },
        );
    }
    let strain = s.on(-4.0, -3.7) * (1.0 - s.on(-2.5, -2.3));
    fx.pose(
        s.who,
        Pose {
            off: (0.05 * strain * sin(40.0 * s.now), 0.0),
            squash: -0.14 * strain + 0.16 * bump(s.on(-2.5, -2.1)),
            way: to,
            roll: 10.0 * strain * sin(TAU * 0.5 * (s.b + 3.6)),
            ..Pose::REST
        },
    );
}

/// What the trunk leaves: the print of its cut end, and the dent it fell into.
fn dent(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let c = polar(touch, way, -0.62);
    let ink = hex(0x6b4426);
    let mut pen = fx.paper();
    if s.shots.get(1).is_some_and(|x| x.age >= 0.0) {
        let r = TRUNK.1;
        for y in [-1.0, 1.0] {
            pen.stroke(
                &[
                    off(c, way, 0.5, r * y),
                    off(c, way, 0.5 * TRUNK.0, 1.04 * r * y),
                    off(c, way, TRUNK.0, r * y),
                ],
                0.09,
                0.09,
                ink,
                0.55,
            );
        }
        for i in 0..9u64 {
            let x = 0.7 + 0.55 * i as f64;
            let y = 0.8 * r * rnd2(s.seed, 40 + i);
            pen.line(
                off(c, way, x, y),
                off(c, way, x + 0.4 + 0.3 * rnd(s.seed, 50 + i), y),
                0.07,
                ink,
                0.45,
            );
        }
    }
    for (r, a) in [(0.62, 0.75), (0.42, 0.6), (0.22, 0.6)] {
        pen.ring(c, r, 0.08, ink, a);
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
                dusk: DUSK,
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
        // (the bag's own cloth opens out: it covers at once what the bag did, on both sides of it, or the lit page behind
        // the bag would be back in one frame)
        let front = lerp(c.0 + FULL * dir, far, eio(s.on(-0.05, 0.9)));
        let behind = lerp(c.0 - 0.8 * FULL * dir, mid, eio(s.on(0.05, 0.9)));
        let near = lerp(behind, far, ei(s.on(PULLED.0, PULLED.1)));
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
    let big = lerp(0.45, 1.0, eo(seg(u, 0.0, 0.3))) * (1.0 - ei(seg(u, 0.35, 1.0)));
    if u < 1.0 && big > 0.05 {
        // (it shrinks away: the picture must not jump from white to green)
        let mut t = Tool::new(Place::page(HIGH));
        // (and no bigger than a hit's own star: the cloth under it is dark, and the picture must not flash)
        t.slab(&jagged(c, 2.9 * big, 13, 0.62, 0.3, 0.2, seed), mix(WHITE, LIGHT, 0.3))
            .flat();
        t.slab(&jagged(c, 2.2 * big, 13, 0.6, 0.3, 0.2, seed), WHITE).flat();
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
    t.slab(&sheet, DARK).flat();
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
        if s.blows.iter().any(|x| x.ball == b.ball && x.popped && x.age > 0.1) {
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
        );
        humps.push((c, r));
    }
    t.tint(INK, DUSK);
    fx.tool(t);
    for (c, r) in humps {
        hump(fx, c, r);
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
        fx.band(MID + 0.4, roll, mix(GREEN, INK, DUSK), 0.25, true, 1.0);
    }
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
