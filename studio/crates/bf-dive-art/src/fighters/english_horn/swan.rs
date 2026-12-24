//! The white swan of the English Horn: a round body low on the water, wings held up like two sails, a long neck in an S that
//! shoots out straight when she strikes, a black mask and an orange beak.

use crate::fighters::prelude::*;

pub const SWAN: V3 = [250.0, 250.0, 255.0];
pub const SHADE: V3 = [206.0, 218.0, 244.0];
pub const BEAK: V3 = [250.0, 128.0, 30.0];
pub const MASK: V3 = [26.0, 24.0, 40.0];

/// How she holds herself now.
#[derive(Clone, Copy)]
pub struct Swan {
    /// The middle of her body, on the water.
    pub at: (f64, f64),
    /// Which way she swims.
    pub way: f64,
    pub size: f64,
    /// How far she is under the water: 0 swims, about 100 is gone.
    pub deep: f64,
    /// How far her neck is stretched out towards `to`: 0 her S, 1 her beak is there; less than 0 she draws it back.
    pub out: f64,
    pub to: P3,
    /// How far her beak is open, 0 to 1.
    pub jaw: f64,
    /// How far her wings are up, 0 to 1.
    pub wings: f64,
    /// Where she looks.
    pub look: P3,
}

/// The way from her breast to the back of her head: ahead and up.
const NECK: [(f64, f64); 6] = [
    (17.0, 20.0),
    (33.0, 30.0),
    (35.0, 50.0),
    (24.0, 66.0),
    (22.0, 83.0),
    (32.0, 95.0),
];

/// Draws her. The water before her has to hide what is under it: [`super::before`].
pub fn swan(fx: &mut Fx, n: &Swan, b: f64) {
    if n.size < 0.05 || n.deep > 118.0 {
        return;
    }
    let mut c = Critter::new(up(n.at, -n.deep), n.way, n.size);
    // her body, her tail and her wings
    c.limb((-24.0, 0.0, 14.0), (14.0, 0.0, 12.0), 17.0, 20.0, SWAN).plate(
        &[
            (-34.0, -9.0, 20.0),
            (-60.0, -5.0, 36.0),
            (-60.0, 5.0, 36.0),
            (-34.0, 9.0, 20.0),
        ],
        SWAN,
    );
    wings(&mut c, n.wings);
    her_neck(&mut c, n, b);
    c.draw(fx);
}

/// Two sails over her back, with three feathers each.
fn wings(c: &mut Critter, k: f64) {
    const SAIL: [(f64, f64); 9] = [
        (12.0, 16.0),
        (14.0, 34.0),
        (0.0, 52.0),
        (-26.0, 62.0),
        (-22.0, 50.0),
        (-46.0, 50.0),
        (-36.0, 38.0),
        (-54.0, 32.0),
        (-30.0, 14.0),
    ];
    for side in [-1.0, 1.0] {
        let at = |(a, u): (f64, f64)| {
            let high = 14.0 + (u - 14.0) * lerp(0.42, 1.0, k);
            (a, side * (15.0 + 0.26 * (high - 14.0)), high)
        };
        let all: Vec<P3> = SAIL.iter().map(|&p| at(p)).collect();
        c.plate(&all, mix(SWAN, SHADE, 0.35)).nearer(3.0);
        let small = [(8.0, 18.0), (9.0, 32.0), (-6.0, 44.0), (-22.0, 40.0), (-24.0, 20.0)];
        let small: Vec<P3> = small
            .iter()
            .map(|&p| at(p))
            .map(|p| (p.0, p.1 + side * 1.5, p.2))
            .collect();
        c.plate(&small, SWAN).nearer(5.0);
    }
}

/// Her neck, and her head on it.
fn her_neck(c: &mut Critter, n: &Swan, b: f64) {
    // where she strikes, seen from herself
    let (co, si) = (dmath::cos(n.way), dmath::sin(n.way));
    let (x, y, h) = (n.to.0 - n.at.0, n.to.1 - n.at.1, n.to.2 + n.deep);
    let to = ((x * co + y * si) / n.size, (y * co - x * si) / n.size, h / n.size);
    let (out, back) = (n.out.max(0.0), (-n.out).max(0.0));
    let last = NECK.len() - 1;
    let from = (NECK[0].0, 0.0, NECK[0].1);
    let far = dmath::hypot(to.0 - from.0, to.1).max(1.0);
    // the tip of her beak is 30 before the back of her head
    let end = between(to, from, (30.0 / far).min(0.9));
    let pts: Vec<P3> = NECK
        .iter()
        .enumerate()
        .map(|(i, &(a, u))| {
            let k = i as f64 / last as f64;
            let rest = (a - back * 16.0 * k, 0.0, u - back * 10.0 * k);
            let straight = between(from, end, k);
            let straight = (straight.0, straight.1, straight.2 + 16.0 * bump(k));
            between(rest, straight, out)
        })
        .collect();
    c.bend(&pts, 10.5, lerp(7.6, 6.4, out), SWAN).nearer(2.0);
    let head = pts[last];
    let turn = out * dmath::atan2(to.1, to.0 - from.0);
    let nod = lerp(
        0.28 + 0.05 * wave(0.25 * b),
        dmath::atan2(from.2 - to.2, far) * 0.6,
        out,
    ) - 0.12 * n.jaw;
    c.from(head, turn, nod)
        .limb((-1.0, 0.0, 0.0), (8.0, 0.0, -1.0), 10.5, 9.0, SWAN)
        .nearer(8.0)
        .limb((14.0, 0.0, -1.5), (18.0, 0.0, -2.5), 7.0, 5.4, MASK)
        .nearer(8.5);
    let drop = 0.75 * n.jaw;
    c.limb((18.0, 0.0, -1.0), (35.0, 0.0, -5.0 + 5.0 * n.jaw), 5.8, 3.0, BEAK)
        .nearer(9.0);
    if n.jaw > 0.05 {
        c.limb(
            (16.0, 0.0, -5.0),
            (16.0 + 16.0 * dmath::cos(drop), 0.0, -6.0 - 18.0 * dmath::sin(drop)),
            4.4,
            2.6,
            mix(BEAK, INK, 0.25),
        )
        .nearer(8.7);
    }
    c.eyes((7.0, 7.6, 4.5), 5.4, n.look, b).from((0.0, 0.0, 0.0), 0.0, 0.0);
}

/// One of her feathers, about 30 long, that floats down.
pub fn feather(fx: &mut Fx, at: P3, roll: f64, size: f64) {
    if size < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, roll), size);
    t.slab(
        &[
            (-18.0, 0.0),
            (-6.0, 7.0),
            (10.0, 6.0),
            (18.0, 1.0),
            (8.0, -5.0),
            (-8.0, -5.0),
        ],
        SWAN,
    )
    .rod((-26.0, -1.0), (12.0, 0.5), 1.3, SHADE);
    fx.tool(t);
}
