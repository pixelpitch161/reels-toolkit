//! PAPER BEATS ROCK: a stone fist against a hand cut out of lined paper. The paper wins, and the rock falls on it anyway.

use super::super::prelude::*;
use super::{MARBLE, MOSS, SHADE, SLATE, STONE, hewn};

const PAPER: V3 = [255.0, 252.0, 240.0];
const LINES: V3 = [96.0, 158.0, 236.0];
const MARGIN: V3 = [240.0, 84.0, 96.0];

/// Both show what they have; the winner is glad; the fist bends over to it, and then it falls.
const SHOWS: f64 = -1.5;
const WINS: f64 = -1.0;
const BENDS: f64 = -0.8;
const LOOKS: f64 = -0.56;
const FALLS: f64 = -0.12;
/// It goes up again, and is gone.
const LIFTS: f64 = 0.62;
const GONE: f64 = 1.0;

/// Between whom it is played.
struct Game {
    foe: usize,
    /// Where the enemy stands, and where the fist falls.
    at: (f64, f64),
    falls: (f64, f64),
    /// On which side of the enemy the fist is: -1 left, 1 right.
    side: f64,
    /// How high over the boards there is room to play.
    room: f64,
}

fn game(s: &Scene, p: &Played) -> Option<Game> {
    let told = p.told("fist")?;
    let foe = *told.who.first()?;
    let at = s.foot(foe);
    let (c, r) = (told.n.rem_euclid(100.0), (told.n / 100.0).floor());
    let corner = s.at(Sq::new(c as i8, r as i8));
    let mine = s.foot(p.who);
    let mut side = if mine.0 <= at.0 { -1.0 } else { 1.0 };
    // (it needs some room beside the enemy)
    if at.0 + side * 190.0 < s.geo.x0 - 30.0 || at.0 + side * 190.0 > s.geo.x1() + 30.0 {
        side = -side;
    }
    Some(Game {
        foe,
        at,
        falls: (corner.0 + 50.0, corner.1 + 50.0),
        side,
        room: headroom(s, up(at, 0.0)).clamp(170.0, 330.0),
    })
}

/// How high both are held as they count: down with every beat.
fn bobs(b: f64) -> f64 {
    let up = |a: f64, z: f64| hop(b, a, z);
    40.0 * (up(-3.5, -3.0) + up(-3.0, -2.5) + up(-2.5, -2.0)) + 26.0 * up(-2.0, SHOWS)
}

/// The fist: `at` is the middle of its hand, and it points along `way` (radians, 0 to the right, a quarter further straight
/// down). `flip` says on which side its thumb lies. It has been broken off an old statue: no sleeve, a rough end, cracks, moss.
fn fist(fx: &mut Fx, at: P3, sorted: f64, way: f64, flip: f64, size: f64) {
    let (sn, cs) = (dmath::sin(way), dmath::cos(way));
    let mut t = Tool::new(Place::facing((at.0, sorted, 0.0), 0.0));
    // (`u` is along the arm, `v` across it; up the screen is both up and away, and it stands upright)
    let place = Place::facing(at, 0.0);
    let on = |&(u, v): &(f64, f64)| {
        let (u, v) = (u * size, v * size * flip);
        place.point((u * cs + v * sn, v * cs - u * sn))
    };
    let block = |t: &mut Tool, pts: &[(f64, f64)], bevel: f64, col: V3| {
        hewn(t, &pts.iter().map(on).collect::<Vec<_>>(), bevel * size, col);
    };
    let cut = |t: &mut Tool, pts: &[(f64, f64)], col: V3| {
        t.side(&pts.iter().map(on).collect::<Vec<_>>(), col).flat();
    };
    // the arm, and where it has broken off
    cut(
        &mut t,
        &[
            (-176.0, 45.0),
            (-196.0, 30.0),
            (-184.0, 14.0),
            (-206.0, -4.0),
            (-190.0, -20.0),
            (-198.0, -40.0),
            (-150.0, -46.0),
            (-150.0, 46.0),
        ],
        SLATE,
    );
    cut(
        &mut t,
        &[
            (-168.0, 38.0),
            (-184.0, 27.0),
            (-172.0, 13.0),
            (-192.0, -5.0),
            (-178.0, -19.0),
            (-186.0, -36.0),
            (-150.0, -40.0),
            (-150.0, 40.0),
        ],
        SHADE,
    );
    block(
        &mut t,
        &[
            (-162.0, 45.0),
            (-168.0, 0.0),
            (-160.0, -46.0),
            (-54.0, -56.0),
            (-54.0, 56.0),
        ],
        11.0,
        STONE,
    );
    // the back of the hand
    block(
        &mut t,
        &[
            (-66.0, 60.0),
            (-38.0, 92.0),
            (34.0, 100.0),
            (34.0, -100.0),
            (-38.0, -92.0),
            (-66.0, -60.0),
        ],
        12.0,
        STONE,
    );
    // four fingers rolled in: blocks with a deep gap between them
    cut(
        &mut t,
        &[(2.0, 100.0), (76.0, 94.0), (80.0, -94.0), (2.0, -100.0)],
        SLATE,
    );
    for (i, long) in [88.0, 100.0, 98.0, 84.0].into_iter().enumerate() {
        let v = 74.0 - 49.4 * i as f64;
        let (a, z) = (v - 21.5, v + 21.5);
        block(
            &mut t,
            &[
                (6.0, a),
                (6.0, z),
                (long - 15.0, z),
                (long, z - 13.0),
                (long, a + 13.0),
                (long - 15.0, a),
            ],
            8.0,
            STONE,
        );
    }
    // (it is old stone: cracked, a knuckle is chipped, and moss grows on it)
    for crack in [
        [(-134.0, 46.0), (-122.0, 18.0), (-128.0, 16.0), (-141.0, 45.0)],
        [(-124.0, 20.0), (-106.0, 4.0), (-109.0, 0.0), (-128.0, 16.0)],
        [(-108.0, 4.0), (-114.0, -20.0), (-117.0, -18.0), (-111.0, 4.0)],
        [(-46.0, 84.0), (-26.0, 58.0), (-32.0, 55.0), (-52.0, 80.0)],
        [(-28.0, 60.0), (-34.0, 34.0), (-39.0, 35.0), (-33.0, 58.0)],
        [(-35.0, 38.0), (-14.0, 20.0), (-16.0, 16.0), (-38.0, 34.0)],
    ] {
        cut(&mut t, &crack, SLATE);
    }
    cut(
        &mut t,
        &[(100.0, 40.0), (100.0, 22.0), (84.0, 30.0), (88.0, 45.0)],
        SHADE,
    );
    for (u, v, r) in [
        (-92.0, -44.0, 13.0),
        (-76.0, -50.0, 11.0),
        (-106.0, -47.0, 9.0),
        (-50.0, 78.0, 10.0),
    ] {
        t.side(
            &(0..8)
                .map(|i| on(&polar((u, v), f64::from(i) * dmath::TAU / 8.0, r)))
                .collect::<Vec<_>>(),
            MOSS,
        );
    }
    // the thumb across them, in two joints
    cut(
        &mut t,
        &[
            (-52.0, -56.0),
            (-24.0, -96.0),
            (28.0, -80.0),
            (70.0, -24.0),
            (70.0, 16.0),
            (44.0, 28.0),
            (14.0, 6.0),
            (-8.0, -26.0),
        ],
        SLATE,
    );
    block(
        &mut t,
        &[
            (-44.0, -58.0),
            (-20.0, -88.0),
            (22.0, -74.0),
            (44.0, -44.0),
            (6.0, -20.0),
            (-6.0, -30.0),
        ],
        10.0,
        STONE,
    );
    block(
        &mut t,
        &[
            (44.0, -46.0),
            (63.0, -20.0),
            (63.0, 10.0),
            (44.0, 20.0),
            (20.0, 4.0),
            (6.0, -21.0),
        ],
        10.0,
        mix(STONE, MARBLE, 0.35),
    );
    fx.tool(t);
}

/// The paper hand on its wrist at `at`: closed at `open` 0, flat with its fingers spread at 1.
fn hand(fx: &mut Fx, at: P3, sorted: f64, lean: f64, open: f64, size: f64) {
    let place = Place::facing(at, lean);
    let mut t = Tool::new(Place::facing((at.0, sorted, 0.0), 0.0));
    let slab = |t: &mut Tool, pts: &[(f64, f64)], col: V3, flat: bool| {
        let pts: Vec<P3> = pts.iter().map(|&(u, v)| place.point((u * size, v * size))).collect();
        let part = t.side(&pts, col);
        if flat {
            part.flat();
        }
    };
    slab(
        &mut t,
        &[(-19.0, 0.0), (-21.0, 30.0), (21.0, 30.0), (19.0, 0.0)],
        PAPER,
        false,
    );
    // the fingers, one after the other from the little one, and the thumb: where each begins, how it leans, how long it is
    let fingers = [
        (-29.0, 78.0, -0.3, 44.0, 9.0),
        (-10.0, 84.0, -0.1, 58.0, 9.5),
        (10.0, 85.0, 0.07, 61.0, 9.5),
        (28.0, 80.0, 0.25, 52.0, 9.0),
        (34.0, 42.0, 0.95, 46.0, 10.0),
    ];
    for (x, y, way, long, r) in fingers {
        let long = long * lerp(0.24, 1.0, open);
        let way = way * open;
        let (sn, cs) = (dmath::sin(way), dmath::cos(way));
        let on = |u: f64, v: f64| (x + u * cs + v * sn, y + v * cs - u * sn);
        let tip = (0..=6).map(|i| {
            let (u, v) = polar((0.0, long - r), f64::from(i) * dmath::PI / 6.0, r);
            on(u, v)
        });
        let mut pts = vec![on(-r, -16.0), on(r, -16.0)];
        pts.extend(tip);
        slab(&mut t, &pts, PAPER, false);
        for k in 1..4 {
            let v = 13.0 * f64::from(k) + 3.0;
            if v < long - 7.0 {
                slab(
                    &mut t,
                    &[on(-r, v), on(r, v), on(r, v + 3.0), on(-r, v + 3.0)],
                    LINES,
                    true,
                );
            }
        }
    }
    slab(
        &mut t,
        &[
            (-38.0, 34.0),
            (-39.0, 84.0),
            (-26.0, 91.0),
            (26.0, 91.0),
            (39.0, 84.0),
            (38.0, 34.0),
            (24.0, 20.0),
            (-24.0, 20.0),
        ],
        PAPER,
        false,
    );
    for i in 0..5 {
        let v = 30.0 + 13.0 * f64::from(i);
        slab(
            &mut t,
            &[(-37.0, v), (37.0, v), (37.0, v + 3.0), (-37.0, v + 3.0)],
            LINES,
            true,
        );
    }
    slab(
        &mut t,
        &[(-24.0, 2.0), (-20.5, 2.0), (-20.5, 90.0), (-24.0, 90.0)],
        MARGIN,
        true,
    );
    fx.tool(t);
}

pub fn paper_beats_rock(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(g) = game(s, p) else { return };
    let seed = p.sn * 13 + 5;
    let (x, y) = g.at;
    let comes = 1.0 - eo(seg(b, -3.95, -3.45));
    let size = ((g.room - 60.0) / 230.0).clamp(0.72, 1.0);
    if b < 0.0 {
        // the paper hand over the enemy, its own
        let glad = there(b, WINS, LOOKS, 0.12);
        let (tx, ty, th) = s.top(g.foe);
        let lean = -0.16 * g.side + 0.34 * glad * wave(2.6 * (b - WINS));
        let k = seg(b, -3.7, -3.4);
        if k > 0.0 {
            let open = spring(seg(b, SHOWS - 0.1, SHOWS + 0.25));
            hand(
                fx,
                (tx - 8.0 * g.side, ty + 8.0, th + 12.0 + bobs(b)),
                y + 8.0,
                lean,
                open,
                0.95 * k * size,
            );
        }
        // the fist beside it: first at the same height, then over it, and it looks
        let u = seg(b, BENDS, LOOKS);
        let u = u * u * (3.0 - 2.0 * u);
        let from = (x + g.side * (168.0 + 260.0 * comes), y + 10.0, 128.0 * size + bobs(b));
        let over = (x + g.side * 116.0, y + 10.0, g.room - 74.0 * size);
        let mut at = between(from, over, u);
        // (out it goes as both show)
        at.0 -= 26.0 * g.side * hop(b, SHOWS - 0.08, SHOWS + 0.3);
        let fall = seg(b, FALLS, 0.0);
        let down = (g.falls.0, g.falls.1 + 40.0, 84.0);
        at = between(at, down, fall * fall);
        let level = if g.side < 0.0 { 0.0 } else { dmath::PI };
        let droops = 0.22 * there(b, WINS, 0.0, 0.2);
        let way = level - g.side * (droops + 0.85 * u);
        let way = lerp(way, dmath::PI / 2.0, ei(fall));
        fist(fx, at, y + 70.0, way, -g.side, size);
        if let Some(u) = after(b, WINS, 0.9) {
            confetti(fx, (tx, ty, th + 90.0 * size), u, seed);
        }
        return;
    }
    let age = b * s.beat;
    let (cx, cy) = g.falls;
    // the fist stands on them, and then goes up again
    let lift = ei(seg(b, LIFTS, GONE));
    let shakes = 3.0 * wave(9.0 * b) * (1.0 - seg(b, 0.0, 0.3));
    if b < GONE {
        let at = (cx + shakes, cy + 40.0, 84.0 + 620.0 * lift);
        fist(fx, at, cy + 112.0, dmath::PI / 2.0, -g.side, 1.0);
        fingers_stick_out(fx, &g, b, seed);
    }
    fx.shock((cx, cy), 260.0, seg(age, 0.0, 0.5), MARBLE);
    fx.flash((cx, cy, 60.0), MARBLE, 2.2, 320.0, age);
    cracks(fx, (cx, cy), 1.0 - seg(b, 1.0, 1.8), seg(b, 0.0, 0.08), seed);
    for i in 0..14u32 {
        let way = f64::from(i) * dmath::TAU / 14.0;
        let u = seg(b, 0.0, 0.7 + 0.3 * dice(seed, i.into()));
        let (px, py) = polar((cx, cy), way, 90.0 + 90.0 * eo(u));
        fx.puff((px, py, 12.0 + 16.0 * u), 44.0, SMOKE, u, u64::from(seed + i));
    }
    if let Some(u) = after(b, LIFTS, 0.6) {
        fx.dust((cx, cy), 110.0, u, seed.into());
    }
}

/// Only four paper fingers stick out from under the fist, and a corner of the paper waves.
fn fingers_stick_out(fx: &mut Fx, g: &Game, b: f64, seed: u32) {
    let (cx, y) = (g.falls.0, g.falls.1 + 104.0);
    let x = cx + (g.at.0 - cx).signum() * 30.0;
    // (as the fist goes up, the crumpled paper drops)
    let k = 1.0 - ei(seg(b, LIFTS, GONE - 0.1));
    if k < 0.4 {
        return;
    }
    let mut t = Tool::new(Place::facing((x, y + 12.0, 0.0), 0.0));
    let place = Place::facing((x, y, 4.0), 0.0);
    for i in 0..4 {
        let from = -37.0 + 24.0 * f64::from(i);
        // the last one waves
        let waves = if i == 3 {
            0.45 * wave(2.5 * b) * there(b, 0.2, LIFTS, 0.1)
        } else {
            0.0
        };
        let way = 0.24 * (f64::from(i) - 1.5) + 0.2 * (dice(seed, 60 + i as u64) - 0.5) + waves;
        let long = [36.0, 46.0, 44.0, 40.0][i as usize] * k;
        // (they bend toward us over the boards)
        let (sn, cs) = (dmath::sin(way), dmath::cos(way));
        let on = |u: f64, v: f64| place.point((from + u * cs + v * sn, -(v * cs) + u * sn + 14.0));
        let r = 10.0;
        let mut pts = vec![on(-r, 0.0), on(r, 0.0)];
        pts.extend((0..=6).map(|j| {
            let (u, v) = polar((0.0, long - r), f64::from(j) * dmath::PI / 6.0, r);
            on(u, v)
        }));
        t.side(&pts, PAPER);
        for v in [10.0, 23.0] {
            if v < long - 8.0 {
                t.side(&[on(-r, v), on(r, v), on(r, v + 3.0), on(-r, v + 3.0)], LINES)
                    .flat();
            }
        }
    }
    fx.tool(t);
}

/// The boards are cracked under it, `k` strong, `u` of the way out.
fn cracks(fx: &mut Fx, at: (f64, f64), k: f64, u: f64, seed: u32) {
    if k <= 0.0 {
        return;
    }
    let mut pen = fx.floor();
    for i in 0..9u32 {
        let d = |n: u64| dice(seed, 100 + 5 * u64::from(i) + n);
        let way = (f64::from(i) + 0.6 * d(0)) * dmath::TAU / 9.0;
        let mid = polar(at, way, 95.0 * u);
        let bend = polar(mid, way + 0.7 * (d(1) - 0.5), 34.0 * u);
        let end = polar(bend, way + 1.2 * (d(2) - 0.5), (26.0 + 30.0 * d(3)) * u);
        for (p, q, w) in [(at, mid, 7.0), (mid, bend, 5.0), (bend, end, 3.0)] {
            pen.line(p, q, w, [30.0, 20.0, 46.0], 0.8 * k);
        }
    }
}

/// A little of it for the winner: bits of the same paper.
fn confetti(fx: &mut Fx, at: P3, u: f64, seed: u32) {
    for i in 0..12u32 {
        let d = |n: u64| dice(seed, 200 + 6 * u64::from(i) + n);
        let out = 130.0 * (d(0) - 0.5) * eo(u);
        let h = at.2 + (70.0 + 60.0 * d(1)) * u - (170.0 + 60.0 * d(2)) * u * u;
        let mut t = Tool::new(Place::facing(
            (at.0 + 1.3 * out, at.1 + 10.0, h.max(4.0)),
            5.0 * (d(3) - 0.5) * (1.0 + 3.0 * u),
        ));
        let col = [LINES, MARGIN, PAPER, GOLD][i as usize % 4];
        let (w, l) = (5.5, 8.0 * (0.3 + 0.7 * wave(2.0 * u + d(4)).abs()));
        t.slab(&[(-w, -l), (-w, l), (w, l), (w, -l)], col);
        fx.tool(t);
    }
}

pub fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(g) = game(s, p) else { return Body::SAME };
    if who == g.foe && b < 0.0 {
        // it counts along, and jumps for joy
        let glad = hop(b, WINS, WINS + 0.24) + hop(b, WINS + 0.24, LOOKS + 0.04);
        return Body {
            by: (0.0, 0.0, 0.25 * bobs(b) + 46.0 * glad),
            roll: 14.0 * there(b, WINS, LOOKS, 0.1) * wave(2.0 * (b - WINS)),
            ..Body::SAME
        };
    }
    let struck = p.blows.iter().any(|h| h.who == who);
    if !struck || !(0.0..GONE).contains(&b) {
        return Body::SAME;
    }
    // flat under the fist, and round again when that has gone
    let round = spring(seg(b, LIFTS + 0.06, GONE));
    Body {
        squash: (lerp(1.36, 1.0, round), lerp(0.24, 1.0, round)),
        ring: round,
        bar: if b < LIFTS { 0.0 } else { 1.0 },
        ..Body::SAME
    }
}
