//! The ship that the two lights in the fog belong to, seen from before its bow, as in its boxing match: navy steel to the left
//! and to the right of a clear stem, a white rim, red below, two gold anchors, and a bridge full of lit windows. As long as the
//! fog is round it, all one sees of it is a dark shape.

use super::{BOTTOM, CREAM};
use crate::fighters::prelude::*;

/// How high its bow is over the boards, half its width, and how far its sides run back from the bow.
pub const BOW: f64 = 126.0;
const BEAM: f64 = 150.0;
const RAKE: f64 = 74.0;
/// How far behind its bow the cabins begin.
const CABINS: f64 = 56.0;

/// What the fog leaves of its colours.
const GLOOM: V3 = [58.0, 66.0, 110.0];
const BLACK: V3 = [36.0, 38.0, 54.0];
const DECK: V3 = [150.0, 96.0, 60.0];
const PANE: V3 = [255.0, 220.0, 116.0];
const LAMP: V3 = [255.0, 224.0, 70.0];
const STEEL: V3 = [150.0, 172.0, 204.0];

/// How it is seen.
#[derive(Clone, Copy)]
pub struct Seen {
    /// Its size: 1 when it is there.
    pub size: f64,
    /// How clear of the fog it is: up to 0.3 a dark shape, 1 all its colours.
    pub clear: f64,
    /// How much each of its two lights glows.
    pub on: [f64; 2],
    /// How far its deck runs back from the bow.
    pub long: f64,
    /// How far it leans over.
    pub roll: f64,
}

/// A point of its hull on the page: `t` from the stem (0) back along one side (1), `v` from the water (0) up to the rim of its
/// deck (1). It flares outward. (What is farther back is as much higher on this page.)
fn plate(side: f64, t: f64, v: f64) -> (f64, f64) {
    let (water, deck) = (112.0 * dmath::pow(t, 0.75), BEAM * dmath::pow(t, 0.66));
    let out = 0.25 * v + 0.75 * dmath::pow(v, 1.5);
    let back = dmath::pow(t, 1.4);
    (
        side * lerp(water, deck, out),
        lerp(20.0 + 62.0 * back, BOW + RAKE * back, v),
    )
}

/// The line along one side at `v`, from `a` to `z`.
fn line(side: f64, (a, z): (f64, f64), v: f64) -> impl DoubleEndedIterator<Item = (f64, f64)> {
    (0..=5).map(move |i| plate(side, lerp(a, z, f64::from(i) / 5.0), v))
}

/// The ship with its bow over `at`.
pub fn ship(fx: &mut Fx, at: P3, seen: Seen) {
    if seen.size < 0.05 {
        return;
    }
    let near = seen.clear > 0.3;
    let c = |col: V3| mix(GLOOM, col, seen.clear);
    let place = Place::facing(at, seen.roll);
    let mut t = Tool::sized(place, seen.size);
    if near {
        // the deck and its planks
        let mut deck: Vec<(f64, f64)> = line(-1.0, (0.0, 1.0), 1.0).collect();
        deck.extend([(-BEAM, BOW + seen.long), (BEAM, BOW + seen.long)]);
        deck.extend(line(1.0, (0.0, 1.0), 1.0).rev());
        t.slab(&deck, c(DECK));
        for x in [-100.0, -72.0, -44.0, -16.0, 16.0, 44.0, 72.0, 100.0f64] {
            t.rod((x, BOW + 20.0), (x, BOW + CABINS), 1.5, [112.0, 72.0, 48.0])
                .flat();
        }
        cabins(&mut t, &c);
        hull(&mut t, &c);
        for side in [-1.0, 1.0] {
            railing(&mut t, side);
            anchor(&mut t, side);
        }
        // the ring its rope is made fast to
        t.dot((0.0, BOW - 3.0), 9.0, STEEL).dot((0.0, BOW - 3.0), 4.6, BLACK);
    } else {
        dark_shape(&mut t);
    }
    // its two lights: on its deck, or all one sees through the fog
    let mut l = Tool::sized(Place::facing(behind(at, -120.0), seen.roll), seen.size);
    for (x, on) in [(-42.0, seen.on[0]), (42.0, seen.on[1])] {
        let lamp = (x, BOW + 20.0);
        if near {
            t.dot(lamp, 19.0, BLACK).dot(lamp, 5.0 + 10.0 * on, LAMP);
        } else if on > 0.05 {
            l.dot(lamp, 24.0 * on, LAMP).flat();
            l.dot(lamp, 13.0 * on, WHITE).flat();
        }
        let (x, y, h) = place.point((seen.size * lamp.0, seen.size * lamp.1));
        let (r, k) = if near { (48.0, 0.28) } else { (78.0 * seen.size, 0.55) };
        fx.glow((x, y + 6.0, h), r * on, LAMP, k * on);
    }
    fx.tool(t);
    fx.tool(l);
}

/// All one sees of it in the fog: a few flat dark tones, the hull with its rim, cabins in steps, a mast and a funnel.
fn dark_shape(t: &mut Tool) {
    let mut block = |x: f64, y0: f64, y1: f64, col: V3| {
        t.slab(&[(-x, y0), (-x, y1), (x, y1), (x, y0)], col).flat();
    };
    const TOP: f64 = BOW + 172.0;
    block(29.0, TOP - 16.0, TOP + 66.0, [58.0, 64.0, 110.0]);
    block(29.0, TOP + 34.0, TOP + 50.0, [112.0, 120.0, 164.0]);
    block(76.0, TOP - 52.0, TOP, [92.0, 102.0, 150.0]);
    block(66.0, TOP - 34.0, TOP - 16.0, [40.0, 46.0, 84.0]);
    block(112.0, BOW + 20.0, TOP - 50.0, [72.0, 82.0, 128.0]);
    t.rod((0.0, TOP), (0.0, TOP + 104.0), 4.0, [58.0, 64.0, 110.0])
        .flat()
        .rod((-26.0, TOP + 80.0), (26.0, TOP + 80.0), 3.4, [58.0, 64.0, 110.0])
        .flat();
    for (side, col) in [(-1.0, [58.0, 68.0, 116.0]), (1.0, [36.0, 42.0, 80.0])] {
        let mut half: Vec<(f64, f64)> = line(side, (0.0, 1.0), 0.0).collect();
        half.extend(line(side, (0.0, 1.0), 1.0).rev());
        t.slab(&half, col).flat();
        let rim: Vec<(f64, f64)> = line(side, (0.0, 1.0), 1.0).collect();
        t.taper(&rim, 6.0, 5.0, [128.0, 138.0, 182.0]).flat();
    }
}

/// What stands on its deck: the cabins, over them the bridge from side to side, all with their windows lit, and the funnel.
fn cabins(t: &mut Tool, c: &impl Fn(V3) -> V3) {
    const WALL: V3 = [196.0, 206.0, 228.0];
    const FOOT: f64 = BOW + CABINS;
    let mut wall = |x0: f64, y0: f64, x1: f64, y1: f64, col: V3| {
        let (y0, y1) = (FOOT + y0, FOOT + y1);
        t.slab(&[(-x0, y0), (-x1, y1), (x1, y1), (x0, y0)], c(col));
    };
    // the roof, seen from above, and the funnel on it
    wall(146.0, 82.0, 134.0, 150.0, [182.0, 192.0, 216.0]);
    wall(34.0, 104.0, 39.0, 200.0, BOTTOM);
    wall(36.0, 142.0, 37.0, 160.0, WHITE);
    wall(37.8, 176.0, 39.0, 200.0, BLACK);
    wall(118.0, 0.0, 118.0, 46.0, WALL);
    wall(118.0, 34.0, 118.0, 46.0, [128.0, 138.0, 172.0]);
    wall(138.0, 42.0, 146.0, 80.0, [240.0, 244.0, 252.0]);
    wall(150.0, 78.0, 150.0, 87.0, WHITE);
    wall(130.0, 50.0, 134.0, 71.0, BLACK);
    for i in 0..8 {
        let x = 32.0 * (f64::from(i) - 3.5);
        let (y0, y1) = (FOOT + 53.0, FOOT + 68.0);
        t.slab(&[(x - 13.0, y0), (x - 13.0, y1), (x + 13.0, y1), (x + 13.0, y0)], PANE)
            .flat();
    }
    for i in 0..7 {
        let at = (32.0 * (f64::from(i) - 3.0), FOOT + 18.0);
        t.dot(at, 11.0, [92.0, 104.0, 144.0]).dot(at, 7.6, PANE).flat();
    }
    // green at one end of the bridge, red at the other
    t.dot((-146.0, FOOT + 60.0), 8.0, [60.0, 226.0, 120.0])
        .dot((146.0, FOOT + 60.0), 8.0, [250.0, 70.0, 60.0]);
}

/// The two sides of its bow, plate by plate: navy steel, red under a cream line. The light falls on our left one.
fn hull(t: &mut Tool, c: &impl Fn(V3) -> V3) {
    for (side, steel, dark, dull) in [
        (-1.0, [92.0, 118.0, 166.0], [34.0, 46.0, 80.0], 0.0),
        (1.0, [54.0, 68.0, 110.0], [24.0, 32.0, 56.0], 0.3),
    ] {
        let belt = |along: (f64, f64), low: f64, high: f64| -> Vec<(f64, f64)> {
            line(side, along, low).chain(line(side, along, high).rev()).collect()
        };
        let dim = |col: V3| c(mix(col, [44.0, 24.0, 60.0], dull));
        for (i, p) in [0.0, 0.14, 0.36, 0.66, 1.0].windows(2).enumerate() {
            t.slab(&belt((p[0], p[1]), 0.2, 1.0), c(mix(steel, dark, i as f64 / 3.0)));
        }
        t.slab(&belt((0.0, 1.0), 0.0, 0.2), dim(BOTTOM))
            .slab(&belt((0.0, 1.0), 0.17, 0.23), dim(CREAM));
        let rim: Vec<(f64, f64)> = line(side, (0.0, 1.0), 1.0).collect();
        t.taper(&rim, 6.6, 5.6, dim(WHITE));
    }
    t.rod(plate(1.0, 0.0, 0.0), plate(1.0, 0.0, 1.0), 3.8, c(STEEL));
}

/// The railing along one side of its deck.
fn railing(t: &mut Tool, side: f64) {
    let over = |(x, y): (f64, f64)| (x, y + 17.0);
    for i in 0..5 {
        let post = plate(side, 0.34 + 0.16 * f64::from(i), 1.0);
        t.rod(post, over(post), 1.7, WHITE).flat();
    }
    let rail: Vec<(f64, f64)> = line(side, (0.34, 0.98), 1.0).map(over).collect();
    t.taper(&rail, 1.9, 1.9, WHITE).flat();
}

/// A gold anchor in its hole on one side.
fn anchor(t: &mut Tool, side: f64) {
    let hole = plate(side, 0.44, 0.76);
    t.dot(hole, 14.0, STEEL).dot(hole, 10.0, BLACK);
    let a = |x: f64, y: f64| (hole.0 + side * x, hole.1 + y);
    t.rod(a(0.0, 0.0), a(0.0, -46.0), 5.2, GOLD)
        .rod(a(-13.0, -13.0), a(13.0, -13.0), 4.6, GOLD)
        .taper(
            &[
                a(-23.0, -30.0),
                a(-15.0, -46.0),
                a(0.0, -52.0),
                a(15.0, -46.0),
                a(23.0, -30.0),
            ],
            5.4,
            5.4,
            GOLD,
        );
}

/// The water piled up along its foot, which runs back along its sides; `k` of it is there.
pub fn surf(fx: &mut Fx, at: P3, k: f64, b: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing((at.0, at.1 + 3.0, at.2), 0.0), k);
    let puffs = || {
        (0..14).map(|i| {
            let (side, i) = (if i % 2 == 0 { -1.0 } else { 1.0 }, f64::from(i / 2));
            let (t, a) = (i / 6.0, 0.43 * i + 0.2 * side);
            let (x, y) = plate(side, t, 0.0);
            let r = (18.0 + 3.0 * wave(0.7 * a)) * (1.18 - 0.40 * t);
            (x + 8.0 * side, y - 5.0 + 3.5 * wave(b - a), r)
        })
    };
    for (size, up, col) in [
        (1.0, 0.0, [64.0, 142.0, 186.0]),
        (0.90, 3.0, [172.0, 226.0, 244.0]),
        (0.60, 7.0, WHITE),
    ] {
        for (x, y, r) in puffs() {
            t.dot((x, y + up), size * r, col).flat();
        }
    }
    fx.tool(t);
}
