//! The Alto Clarinet's furniture, each piece to be known at a glance: the yellow folding chair, the blue office chair on its five
//! wheels, the fat leather armchair, the long red sofa, the seat of a plane and the golden throne; and the stop sign.

use super::super::contra_alto_clarinet::Built;
use crate::fighters::prelude::*;

/// Its own green and orange.
pub const GREEN: V3 = [15.0, 138.0, 85.0];
pub const ORANGE: V3 = [255.0, 138.0, 31.0];
/// What the chairs are made of.
pub const YELLOW: V3 = [255.0, 196.0, 30.0];
pub const BLUE: V3 = [40.0, 112.0, 236.0];
pub const LEATHER: V3 = [142.0, 82.0, 42.0];
pub const SOFA_RED: V3 = [222.0, 40.0, 48.0];
pub const THRONE_GOLD: V3 = [246.0, 188.0, 54.0];
const IRON: V3 = [92.0, 102.0, 128.0];
const STEEL: V3 = [186.0, 196.0, 212.0];
/// The poles of the throne.
pub const POLE_WOOD: V3 = [186.0, 112.0, 58.0];
const LINEN: V3 = [246.0, 246.0, 250.0];

/// A piece of furniture somebody sits on: the part of it that is behind the ball and the part that is before it, whichever way
/// it looks. As with [`Built`], x is ahead, y to its right hand and h up.
pub struct Seat {
    far: Built,
    near: Built,
    at: P3,
}

impl Seat {
    fn new(at: P3, way: f64, size: f64, tip: (f64, (f64, f64))) -> Seat {
        let one = || Built::new(at, way, size).tipped(tip.0, tip.1);
        Seat {
            far: one(),
            near: one(),
            at,
        }
    }

    /// The part that what is at `p` belongs to.
    fn part(&mut self, p: P3) -> &mut Built {
        if self.far.spot(p).1 > self.at.1 + 6.0 {
            &mut self.near
        } else {
            &mut self.far
        }
    }

    /// Draws it round a ball whose middle is `high` over its foot.
    pub fn draw(self, fx: &mut Fx, high: f64) {
        let (x, y, h) = self.at;
        self.far.draw(fx, Some((x, y - 24.0, h + high - 24.0)));
        // (just before the ball: somebody who stands in the next row is still in front of it)
        self.near.draw(fx, Some((x, y + 11.0, h + high + 11.0)));
    }
}

/// How high the foot of a ball is that sits on the folding chair, the office chair, the armchair and the sofa.
pub const HIGH: [f64; 4] = [50.0, 76.0, 50.0, 50.0];

/// The folding chair, `shut` 0 to 1: two bent tubes that cross, a seat and a back of yellow tin.
pub fn folding(at: P3, way: f64, size: f64, shut: f64) -> Seat {
    let light = mix(YELLOW, WHITE, 0.35);
    let dark = mix(YELLOW, [150.0, 74.0, 0.0], 0.45);
    let mut c = Seat::new(at, way, size, (0.0, (0.0, 0.0)));
    let k = 1.0 - 0.86 * shut;
    let long = |h: f64| lerp(34.0 * k, -38.0 * k, h / 156.0);
    let a = 1.42 * shut;
    let (z, o) = (dmath::sin(a), dmath::cos(a));
    let hinge = (long(48.0) - 6.0, 46.0);
    for y in [-41.0, 41.0] {
        let part = c.part((0.0, y, 0.0));
        part.rod(&[(-42.0 * k, y, 3.0), (32.0 * k, y, 46.0)], 5.0, 5.0, dark)
            .rod_by(
                &[(long(3.0), y, 3.0), (long(156.0), y, 156.0)],
                (5.5, 5.5),
                YELLOW,
                true,
                6.0,
            );
    }
    c.far
        .rod(&[(long(18.0), -40.0, 18.0), (long(18.0), 40.0, 18.0)], 4.0, 4.0, dark);
    c.far
        .rod(&[(-30.0 * k, -40.0, 12.0), (-30.0 * k, 40.0, 12.0)], 4.0, 4.0, dark);
    // its back, with a slot in it
    let back = c.part((long(130.0), 0.0, 0.0));
    let slice = |h0: f64, h1: f64| {
        [
            (long(h0) + 5.0, h0),
            (long(h1) + 5.0, h1),
            (long(h1) - 5.0, h1),
            (long(h0) - 5.0, h0),
        ]
    };
    back.slab(&slice(98.0, 118.0), (-40.0, 40.0), light, 4.0)
        .slab(&slice(126.0, 158.0), (-42.0, 42.0), light, 5.0);
    // the seat: it claps up against the back
    let seat = [
        hinge,
        (hinge.0 + 70.0 * o, hinge.1 + 70.0 * z),
        (hinge.0 + 70.0 * o - 9.0 * z, hinge.1 + 70.0 * z + 9.0 * o),
        (hinge.0 - 9.0 * z, hinge.1 + 9.0 * o),
    ];
    let part = if shut > 0.4 { &mut c.near } else { &mut c.far };
    part.slab(&seat, (-39.0, 39.0), light, 2.0);
    c
}

/// The office chair: five wheels, a steel column, a seat, a high back and arms, all blue. `lean`: how far it tips forward.
pub fn office(at: P3, way: f64, size: f64, lean: f64) -> Seat {
    let light = mix(BLUE, WHITE, 0.28);
    let dark = mix(BLUE, INK, 0.35);
    let mut c = Seat::new(at, way, size, (lean, (30.0, 0.0)));
    // (one leg of the star to the front, two to the sides, two behind)
    for i in 0..5 {
        let a = dmath::TAU * f64::from(i) / 5.0;
        let (x, y) = (dmath::cos(a), dmath::sin(a));
        let part = c.part((40.0 * x, 40.0 * y, 0.0));
        part.rod(&[(0.0, 0.0, 26.0), (46.0 * x, 46.0 * y, 19.0)], 7.0, 5.5, STEEL)
            .rod_by(
                &[(50.0 * x, 50.0 * y, 10.0), (50.0 * x, 50.0 * y, 10.2)],
                (12.0, 12.0),
                IRON,
                false,
                6.0,
            )
            .rod_by(
                &[(50.0 * x, 50.0 * y, 10.0), (50.0 * x, 50.0 * y, 10.2)],
                (5.0, 5.0),
                STEEL,
                false,
                12.0,
            );
    }
    c.near
        .rod_by(&[(0.0, 0.0, 22.0), (0.0, 0.0, 62.0)], (8.0, 8.0), STEEL, true, 4.0);
    c.far.block((-36.0, -40.0, 62.0), (40.0, 40.0, 72.0), dark).block_by(
        (-36.0, -38.0, 72.0),
        (38.0, 38.0, 84.0),
        BLUE,
        4.0,
    );
    // the back leans a little and is as wide as the seat
    let back = c.part((-44.0, 0.0, 0.0));
    back.rod(&[(-28.0, 0.0, 66.0), (-46.0, 0.0, 100.0)], 6.0, 6.0, STEEL)
        .slab(
            &[(-38.0, 94.0), (-28.0, 94.0), (-38.0, 184.0), (-50.0, 184.0)],
            (-42.0, 42.0),
            BLUE,
            6.0,
        )
        .slab(
            &[(-29.0, 108.0), (-28.0, 108.0), (-35.0, 170.0), (-36.0, 170.0)],
            (-32.0, 32.0),
            light,
            12.0,
        );
    for y in [-48.0, 48.0] {
        let part = c.part((0.0, y, 0.0));
        part.rod(
            &[(-8.0, 0.85 * y, 66.0), (-8.0, y, 74.0), (-8.0, y, 104.0)],
            4.5,
            4.5,
            STEEL,
        )
        .block_by((-28.0, y - 7.0, 102.0), (22.0, y + 7.0, 111.0), dark, 8.0);
    }
    c
}

/// The armchair, `boing` 0 to 1: its cushion jumps up on a spring. `lean`: how far it tips forward (less than 0: back).
pub fn armchair(at: P3, way: f64, size: f64, lean: f64, boing: f64) -> Seat {
    let light = mix(LEATHER, [255.0, 206.0, 150.0], 0.4);
    let dark = mix(LEATHER, INK, 0.4);
    let mut c = Seat::new(at, way, size, (lean, (-44.0, 0.0)));
    for (x, y) in [(-44.0, -52.0), (40.0, -52.0), (-44.0, 52.0), (40.0, 52.0)] {
        c.part((x, y, 0.0))
            .rod(&[(x, y, 2.0), (x, y, 12.0)], 6.0, 7.0, [214.0, 160.0, 96.0]);
    }
    c.far.block((-40.0, -40.0, 10.0), (42.0, 40.0, 40.0), LEATHER);
    // the cushion, on its spring
    let h = 40.0 + 66.0 * boing;
    if boing > 0.04 {
        let turns: Vec<P3> = (0..=8)
            .map(|i| {
                let side = if i % 2 == 0 { -15.0 } else { 15.0 };
                (0.0, side, lerp(38.0, h, f64::from(i) / 8.0))
            })
            .collect();
        c.near.rod_by(&turns, (4.4, 4.4), STEEL, true, 30.0);
    }
    let cushion = if boing > 0.04 { &mut c.near } else { &mut c.far };
    cushion
        .block_by((-32.0, -36.0, h), (44.0, 36.0, h + 14.0), light, 40.0)
        .rod_by(
            &[(44.0, -34.0, h + 7.0), (44.0, 34.0, h + 7.0)],
            (7.5, 7.5),
            light,
            false,
            44.0,
        );
    // a thick back with buttons, and a roll on top of it
    let back = c.part((-50.0, 0.0, 0.0));
    back.block((-62.0, -44.0, 12.0), (-38.0, 44.0, 122.0), LEATHER).rod_by(
        &[(-50.0, -42.0, 124.0), (-50.0, 42.0, 124.0)],
        (19.0, 19.0),
        light,
        false,
        8.0,
    );
    for (y, h) in [(-24.0, 104.0), (0.0, 104.0), (24.0, 104.0), (-12.0, 84.0), (12.0, 84.0)] {
        let p = (-37.0, y, h);
        // (not to be seen from behind)
        if back.spot((0.0, 0.0, 0.0)).1 >= back.spot((-50.0, 0.0, 0.0)).1 - 2.0 {
            back.rod_by(&[p, p], (4.0, 4.0), dark, false, 14.0);
        }
    }
    // the arms, as round as barrels
    for y in [-54.0, 54.0] {
        let part = c.part((0.0, y, 0.0));
        part.block((-42.0, y - 13.0, 8.0), (44.0, y + 13.0, 54.0), LEATHER)
            .rod_by(&[(-42.0, y, 60.0), (44.0, y, 60.0)], (18.0, 18.0), light, false, 6.0)
            .rod_by(&[(50.0, y, 60.0), (50.0, y, 60.0)], (13.0, 13.0), LEATHER, false, 16.0)
            .rod_by(&[(54.0, y, 60.0), (54.0, y, 60.0)], (4.0, 4.0), dark, false, 22.0);
    }
    c
}

/// The long sofa, seen from the front. Its two cushions stand `open` to swallow somebody, who is behind its front then (`eats`);
/// `fat`: how much it bulges.
pub fn sofa(at: P3, size: f64, open: f64, eats: bool, fat: f64) -> Seat {
    let light = mix(SOFA_RED, WHITE, 0.26);
    let dark = mix(SOFA_RED, INK, 0.36);
    let one = || Built::new(at, 0.5 * dmath::PI, size).pressed((1.0, 1.0 + 0.1 * fat, 1.0 + 0.16 * fat));
    let mut c = Seat {
        far: one(),
        near: one(),
        at,
    };
    for y in [-98.0, 98.0] {
        for x in [-40.0, 40.0] {
            c.part((x, y, 0.0))
                .rod(&[(x, y, 1.0), (x, y, 14.0)], 5.0, 7.0, [222.0, 170.0, 104.0]);
        }
    }
    // the back: a long roll and two pillows
    c.far
        .block((-54.0, -104.0, 12.0), (-32.0, 104.0, 112.0), SOFA_RED)
        .rod_by(
            &[(-44.0, -98.0, 114.0), (-44.0, 98.0, 114.0)],
            (16.0, 16.0),
            SOFA_RED,
            false,
            6.0,
        )
        .block_by((-32.0, -88.0, 52.0), (-20.0, -4.0, 106.0), light, 10.0)
        .block_by((-32.0, 4.0, 52.0), (-20.0, 88.0, 106.0), light, 10.0);
    let front = if eats { &mut c.near } else { &mut c.far };
    front.block((-20.0, -90.0, 10.0), (44.0, 90.0, 38.0), dark);
    let gap = 3.0 + 26.0 * open;
    for side in [-1.0, 1.0] {
        let (a, z) = (side * gap, side * 90.0);
        let h = 38.0 + 16.0 * open;
        front
            .block_by((-20.0, a.min(z), h), (48.0, a.max(z), h + 20.0), light, 8.0)
            .rod_by(
                &[(49.0, a + 8.0 * side, h + 10.0), (49.0, z - 8.0 * side, h + 10.0)],
                (10.0, 10.0),
                light,
                false,
                14.0,
            );
    }
    for y in [-108.0, 108.0] {
        c.near
            .block((-50.0, y - 13.0, 10.0), (48.0, y + 13.0, 66.0), SOFA_RED)
            .rod_by(&[(-46.0, y, 72.0), (46.0, y, 72.0)], (18.0, 18.0), SOFA_RED, false, 6.0)
            .rod_by(&[(52.0, y, 72.0), (52.0, y, 72.0)], (14.0, 14.0), light, false, 16.0)
            .rod_by(&[(57.0, y, 72.0), (57.0, y, 72.0)], (5.0, 5.0), dark, false, 24.0);
    }
    c
}

/// How high the foot of a ball is in the plane, and on the throne.
pub const IN_PLANE: f64 = 40.0;
pub const ON_THRONE: f64 = 78.0;

/// A seat in the plane that looks to the left (`way` PI) or right (0), its back leaning `lean` further than usual: blue, with
/// a white cloth where the head is.
pub fn plane_seat(at: P3, way: f64, size: f64, lean: f64) -> Seat {
    const CLOTH: V3 = [44.0, 92.0, 204.0];
    let light = mix(CLOTH, WHITE, 0.3);
    let mut c = Seat::new(at, way, size, (0.0, (0.0, 0.0)));
    c.far
        .block((-18.0, -26.0, 0.0), (18.0, 26.0, 26.0), IRON)
        .block_by((-26.0, -36.0, 24.0), (38.0, 36.0, 36.0), CLOTH, 2.0)
        .block_by((-24.0, -34.0, 36.0), (40.0, 34.0, 46.0), light, 6.0);
    let a = 0.16 + lean;
    let (z, o) = (dmath::sin(a), dmath::cos(a));
    // (a point of its back: so far up along it, and so far in front of it)
    let on = |up: f64, out: f64| (-26.0 - up * z + out * o, 36.0 + up * o + out * z);
    c.far
        .slab(
            &[on(0.0, 0.0), on(118.0, 0.0), on(112.0, -18.0), on(0.0, -16.0)],
            (-36.0, 36.0),
            CLOTH,
            4.0,
        )
        .slab(
            &[on(8.0, 6.0), on(80.0, 6.0), on(80.0, 0.0), on(8.0, 0.0)],
            (-30.0, 30.0),
            light,
            6.0,
        )
        .slab(
            &[on(82.0, 8.0), on(118.0, 8.0), on(122.0, -6.0), on(82.0, 0.0)],
            (-32.0, 32.0),
            LINEN,
            10.0,
        );
    // (its arm on our side)
    let y = if dmath::cos(way) < 0.0 { -41.0 } else { 41.0 };
    c.near
        .rod_by(&[(-14.0, y, 40.0), (-14.0, y, 64.0)], (5.0, 5.0), STEEL, true, 0.0)
        .rod_by(&[(-28.0, y, 66.0), (28.0, y, 66.0)], (7.0, 7.0), light, false, 4.0);
    c
}

/// A little round window with the sky in it.
pub fn window(fx: &mut Fx, at: P3, size: f64) {
    if size < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, 0.0), size);
    t.oval((0.0, 0.0), 24.0, 29.0, [226.0, 230.0, 240.0])
        .oval((0.0, 0.0), 17.0, 22.0, [104.0, 196.0, 255.0])
        .flat()
        .oval((-5.0, -8.0), 9.0, 5.0, WHITE)
        .flat()
        .oval((4.0, -5.0), 8.0, 5.0, WHITE)
        .flat()
        .taper(&[(6.0, 12.0), (10.0, 6.0)], 2.0, 2.0, WHITE)
        .flat();
    fx.tool(t);
}

/// The golden throne on its two poles, its front to us, on floor point and height `at`: the back like a crown, green velvet, an
/// orange stone. `tilt`: how far it leans over to the right.
/// `poles`: whether it still has them.
pub fn throne(at: P3, size: f64, tilt: f64, poles: bool) -> Seat {
    let light = mix(THRONE_GOLD, WHITE, 0.45);
    let dark = mix(THRONE_GOLD, [120.0, 56.0, 0.0], 0.5);
    let velvet = mix(GREEN, WHITE, 0.14);
    // (its x is right on the screen, and its y toward the viewer)
    let mut c = Seat::new(at, 0.0, size, (tilt, (0.0, 0.0)));
    let crown = [
        (-60.0, 50.0),
        (60.0, 50.0),
        (74.0, 206.0),
        (40.0, 178.0),
        (22.0, 212.0),
        (0.0, 236.0),
        (-22.0, 212.0),
        (-40.0, 178.0),
        (-74.0, 206.0),
    ];
    c.far
        .slab(&crown, (-38.0, -26.0), THRONE_GOLD, 0.0)
        .slab(
            &[
                (-46.0, 60.0),
                (46.0, 60.0),
                (52.0, 158.0),
                (24.0, 164.0),
                (0.0, 192.0),
                (-24.0, 164.0),
                (-52.0, 158.0),
            ],
            (-26.0, -24.0),
            velvet,
            6.0,
        )
        .rod_by(
            &[(0.0, -24.0, 208.0), (0.0, -24.0, 208.0)],
            (11.0, 11.0),
            ORANGE,
            false,
            24.0,
        )
        .rod_by(
            &[(-3.0, -20.0, 212.0), (-3.0, -20.0, 212.0)],
            (3.4, 3.4),
            WHITE,
            false,
            30.0,
        );
    for x in [-74.0, 74.0] {
        c.far
            .rod_by(&[(x, -32.0, 208.0), (x, -32.0, 208.0)], (12.0, 12.0), light, true, 12.0);
    }
    c.far.rod_by(
        &[(0.0, -32.0, 240.0), (0.0, -32.0, 240.0)],
        (12.0, 12.0),
        light,
        true,
        12.0,
    );
    // the seat with its cushion, on a wide step
    c.far
        .block((-84.0, -40.0, 14.0), (84.0, 40.0, 34.0), dark)
        .block_by((-70.0, -34.0, 34.0), (70.0, 36.0, 60.0), THRONE_GOLD, 4.0)
        .block_by((-54.0, -24.0, 60.0), (54.0, 32.0, 76.0), velvet, 8.0);
    for x in [-46.0, 0.0, 46.0] {
        c.far
            .rod_by(&[(x, 38.0, 46.0), (x, 38.0, 46.0)], (7.0, 7.0), ORANGE, false, 30.0);
    }
    for x in [-66.0, 66.0] {
        c.near
            .block((x - 9.0, -26.0, 58.0), (x + 9.0, 32.0, 92.0), THRONE_GOLD)
            .rod_by(&[(x, -26.0, 98.0), (x, 34.0, 98.0)], (11.0, 11.0), light, true, 6.0)
            .rod_by(&[(x, 38.0, 98.0), (x, 38.0, 98.0)], (14.0, 14.0), light, true, 16.0);
    }
    if !poles {
        return c;
    }
    for (y, part) in [(-30.0, &mut c.far), (44.0, &mut c.near)] {
        part.rod_by(&[(-164.0, y, 8.0), (164.0, y, 8.0)], (8.0, 8.0), POLE_WOOD, false, 10.0);
        for x in [-168.0, 168.0] {
            part.rod_by(&[(x, y, 8.0), (x, y, 8.0)], (11.0, 11.0), light, true, 14.0);
        }
    }
    c
}

/// The velvet of the small cushion, and the feathers of the duster.
pub const CRIMSON: V3 = [214.0, 28.0, 78.0];
pub const FEATHERS: V3 = [255.0, 104.0, 178.0];

/// A small cushion with four tassels and a button: `size` 1 is as wide as half a ball.
pub fn cushion(fx: &mut Fx, at: P3, lean: f64, size: f64, col: V3) {
    if size < 0.05 {
        return;
    }
    let (light, dark) = (mix(col, WHITE, 0.42), mix(col, [30.0, 0.0, 40.0], 0.4));
    let gold = if col == CRIMSON { THRONE_GOLD } else { light };
    let mut t = Tool::sized(Place::facing(at, lean), size);
    for (x, y) in [(-33.0, 14.0), (33.0, 14.0), (-33.0, -13.0), (33.0, -13.0)] {
        t.dot((x, y), 4.6, gold);
    }
    // (its corners stick out, as they do where something soft is sewn up)
    t.slab(
        &[
            (-31.0, -12.0),
            (-15.0, -18.0),
            (15.0, -18.0),
            (31.0, -12.0),
            (25.0, 0.0),
            (31.0, 13.0),
            (15.0, 20.0),
            (-15.0, 20.0),
            (-31.0, 13.0),
            (-25.0, 0.0),
        ],
        col,
    )
    // (its lower half lies in the shade, and the button pulls it in)
    .slab(
        &[(-28.0, -10.5), (-14.0, -16.0), (14.0, -16.0), (28.0, -10.5), (14.0, -9.0), (-14.0, -9.0)],
        dark,
    )
    .flat()
    .taper(&[(-18.0, 13.0), (12.0, 14.0)], 3.4, 2.4, light)
    .flat()
    .oval((0.0, 1.5), 7.5, 5.5, dark)
    .flat()
    .dot((0.0, 2.0), 4.0, gold)
    .flat();
    fx.tool(t);
}

/// The stop sign: a red octagon with a white rim and nothing on it, on a pole at floor point `at`; `lean` on the screen.
pub fn stop_sign(fx: &mut Fx, at: (f64, f64), size: f64, lean: f64) {
    if size < 0.05 {
        return;
    }
    let eight = |r: f64| -> Vec<(f64, f64)> {
        (0..8)
            .map(|i| {
                let a = dmath::TAU * (f64::from(i) + 0.5) / 8.0;
                (r * dmath::cos(a), 146.0 + r * dmath::sin(a))
            })
            .collect()
    };
    let mut t = Tool::sized(Place::facing(up(at, 0.0), lean), size);
    t.oval((0.0, 2.0), 17.0, 7.0, IRON)
        .rod((0.0, 2.0), (0.0, 112.0), 5.5, STEEL)
        .metal()
        .slab(&eight(46.0), LINEN)
        .slab(&eight(38.0), SOFA_RED)
        .flat()
        .taper(&[(-25.0, 156.0), (-14.0, 172.0)], 3.4, 3.4, [255.0, 160.0, 150.0])
        .flat();
    fx.tool(t);
}
