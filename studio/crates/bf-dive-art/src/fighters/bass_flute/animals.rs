//! The cat and the dog, drawn once from their right side and flipped: big heads, one dark line round every part, and what everybody
//! knows them by. The cat is a tabby: pointed ears, stripes all over, rings round its tail (one with a white tip is a fox's), whiskers; the dog is big and white, with one brown ear
//! that hangs down, a red collar and its tongue out.

use super::super::prelude::*;

const LINE: V3 = [58.0, 34.0, 52.0];
const ORANGE: V3 = [255.0, 146.0, 34.0];
const RUST: V3 = [190.0, 70.0, 12.0];
const CREAM: V3 = [255.0, 238.0, 210.0];
const PINK: V3 = [255.0, 128.0, 158.0];
const FUR: V3 = [250.0, 250.0, 255.0];
const FAR: V3 = [188.0, 192.0, 220.0];
const BROWN: V3 = [150.0, 84.0, 40.0];
const RED: V3 = [226.0, 30.0, 48.0];

type P2 = (f64, f64);

/// A page on which an animal stands: its feet at the page's middle, looking to the right (`dir` 1) or to the left (-1), and narrow
/// between them while it turns round.
struct Page {
    t: Tool,
    dir: f64,
}

impl Page {
    fn new(at: P3, dir: f64, roll: f64, size: f64) -> Page {
        let dir = if dir.abs() < 0.2 { 0.2 * dir.signum() } else { dir };
        Page {
            t: Tool::sized(Place::facing(at, roll), size),
            dir,
        }
    }

    fn on(&self, p: P2) -> P2 {
        (self.dir * p.0, p.1)
    }

    fn all(&self, pts: &[P2]) -> Vec<P2> {
        pts.iter().map(|&p| self.on(p)).collect()
    }

    /// A limb through `pts` with its own dark line.
    fn limb(&mut self, pts: &[P2], r0: f64, r1: f64, col: V3) {
        let pts = self.all(pts);
        self.t.taper(&pts, r0 + 2.4, r1 + 2.4, LINE).flat();
        self.t.taper(&pts, r0, r1, col);
    }

    /// The same without the line: it grows into what is under it.
    fn flesh(&mut self, pts: &[P2], r0: f64, r1: f64, col: V3) {
        let pts = self.all(pts);
        self.t.taper(&pts, r0, r1, col).flat();
    }

    /// A round part.
    fn blob(&mut self, c: P2, rx: f64, ry: f64, col: V3) {
        let c = self.on(c);
        self.t.oval(c, rx + 2.4, ry + 2.4, LINE).flat();
        self.t.oval(c, rx, ry, col);
    }

    /// A flat mark on it.
    fn mark(&mut self, c: P2, rx: f64, ry: f64, col: V3) {
        let c = self.on(c);
        self.t.oval(c, rx, ry, col).flat();
    }

    /// A pointed part with its own dark line.
    fn plate(&mut self, pts: &[P2], col: V3) {
        let pts = self.all(pts);
        let n = pts.len();
        for i in 0..n {
            self.t.rod(pts[i], pts[(i + 1) % n], 2.4, LINE).flat();
        }
        self.t.slab(&pts, col);
    }

    fn flat(&mut self, pts: &[P2], col: V3) {
        let pts = self.all(pts);
        self.t.slab(&pts, col).flat();
    }
}

/// From pose `a` to pose `z`, point by point.
fn between<const N: usize>(a: &[P2; N], z: &[P2; N], u: f64) -> [P2; N] {
    std::array::from_fn(|i| along(a[i], z[i], u))
}

fn plus(p: P2, by: P2) -> P2 {
    (p.0 + by.0, p.1 + by.1)
}

// ---- The cat

/// Where its parts are: hip, back, chest, head, near and far fore foot, near and far hind foot, and the tail's middle and tip.
pub type Cat = [P2; 10];

/// Falling: all four legs out.
pub const FALLS: Cat = [
    (-24.0, 26.0),
    (0.0, 34.0),
    (22.0, 30.0),
    (32.0, 56.0),
    (62.0, 12.0),
    (54.0, 34.0),
    (-60.0, 6.0),
    (-62.0, 28.0),
    (-46.0, 62.0),
    (-34.0, 98.0),
];
/// On a ball, its claws in it and its back up.
pub const CLINGS: Cat = [
    (-26.0, 34.0),
    (-4.0, 56.0),
    (18.0, 42.0),
    (32.0, 68.0),
    (36.0, -10.0),
    (14.0, -3.0),
    (-38.0, -12.0),
    (-16.0, -3.0),
    (-50.0, 68.0),
    (-34.0, 106.0),
];
/// Flying to the next head.
pub const LEAPS: Cat = [
    (-32.0, 26.0),
    (-4.0, 36.0),
    (24.0, 36.0),
    (46.0, 54.0),
    (76.0, 32.0),
    (66.0, 18.0),
    (-70.0, 8.0),
    (-58.0, -4.0),
    (-70.0, 46.0),
    (-104.0, 40.0),
];
/// Sitting there as if nothing had been.
pub const SITS: Cat = [
    (-12.0, 20.0),
    (-6.0, 34.0),
    (6.0, 42.0),
    (12.0, 70.0),
    (18.0, 5.0),
    (6.0, 5.0),
    (4.0, 6.0),
    (-6.0, 6.0),
    (-44.0, 10.0),
    (-54.0, 34.0),
];

pub fn cat_pose(a: &Cat, z: &Cat, u: f64) -> Cat {
    between(a, z, u)
}

/// A cat 100 long with its feet at `at`; `fluff` is how thick the brush is (1: scared), `lids` how far its eyes are shut.
#[allow(clippy::too_many_arguments)]
pub fn cat(fx: &mut Fx, at: P3, dir: f64, roll: f64, size: f64, pose: &Cat, fluff: f64, lids: f64) {
    if size < 0.05 {
        return;
    }
    let [hip, back, chest, head, fore, far_fore, hind, far_hind, tail, tip] = *pose;
    let mut c = Page::new(at, dir, roll, size);
    // the far legs
    c.limb(&[chest, far_fore], 8.0, 6.0, RUST);
    c.limb(&[hip, far_hind], 9.0, 6.0, RUST);
    // the tail, a brush
    let root = plus(hip, (-12.0, 4.0));
    let mut hairs = Vec::new();
    let line = [root, along(root, tail, 0.55), tail, along(tail, tip, 0.55), tip];
    for (i, w) in line.windows(2).enumerate() {
        let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
        let l = (dx * dx + dy * dy).sqrt().max(1.0);
        let wide = (7.0 + 6.0 * fluff) * [0.7, 1.0, 1.15, 1.0][i];
        let m = along(w[0], w[1], 0.5);
        hairs.push((m, (-dy / l * wide, dx / l * wide), (dx / l * 9.0, dy / l * 9.0)));
    }
    let mut brush = vec![root];
    for (m, out, on) in &hairs {
        brush.push(plus(*m, (0.7 * out.0 - on.0, 0.7 * out.1 - on.1)));
        brush.push(plus(*m, (out.0 + 0.2 * on.0, out.1 + 0.2 * on.1)));
    }
    brush.push(plus(tip, (0.0, 4.0)));
    for (m, out, on) in hairs.iter().rev() {
        brush.push(plus(*m, (-out.0 + 0.2 * on.0, -out.1 + 0.2 * on.1)));
        brush.push(plus(*m, (-0.7 * out.0 - on.0, -0.7 * out.1 - on.1)));
    }
    c.plate(&brush, ORANGE);
    for (m, out, on) in &hairs[1..] {
        let at = |x: f64, y: f64| plus(*m, (x * out.0 + y * on.0, x * out.1 + y * on.1));
        c.flat(&[at(0.96, -0.1), at(0.96, 0.5), at(-0.96, 0.5), at(-0.96, -0.1)], RUST);
    }
    c.flesh(&[along(tail, tip, 0.86), tip], 5.0 + 3.0 * fluff, 3.5, RUST);
    // body, its near legs, and what is light of it
    c.limb(&[hip, back, chest], 17.0, 14.0, ORANGE);
    c.limb(&[hip, hind], 10.0, 6.5, ORANGE);
    c.limb(&[chest, fore], 9.0, 6.5, ORANGE);
    c.flesh(&[hip, back, chest], 16.0, 13.0, ORANGE);
    for u in [0.15, 0.5, 0.85] {
        let p = if u < 0.5 {
            along(hip, back, 2.0 * u)
        } else {
            along(back, chest, 2.0 * u - 1.0)
        };
        c.flesh(&[plus(p, (0.0, 14.0)), plus(p, (-3.0, -4.0))], 4.6, 1.8, RUST);
    }
    // (rings round its legs)
    for (from, foot) in [(hip, hind), (chest, fore)] {
        let (m, l) = (
            along(from, foot, 0.62),
            dmath::hypot(foot.0 - from.0, foot.1 - from.1).max(1.0),
        );
        let out = ((from.1 - foot.1) / l * 6.6, (foot.0 - from.0) / l * 6.6);
        c.flesh(&[plus(m, out), plus(m, (-out.0, -out.1))], 2.2, 2.2, RUST);
    }
    c.blob(plus(hind, (3.0, 1.0)), 8.0, 5.5, CREAM);
    c.blob(plus(fore, (3.0, 1.0)), 8.0, 5.5, CREAM);
    // the head, always toward whoever looks: two ears, two eyes, whiskers
    let h = |x: f64, y: f64| plus(head, (x, y));
    for side in [-1.0, 1.0] {
        let ear = [h(side * 27.0, 8.0), h(side * 25.0, 37.0), h(side * 6.0, 20.0)];
        c.plate(&ear, ORANGE);
        c.flat(
            &[h(side * 22.0, 13.0), h(side * 22.5, 29.0), h(side * 11.0, 19.0)],
            PINK,
        );
    }
    c.blob(head, 29.0, 22.5, ORANGE);
    for x in [-9.0, 0.0, 9.0] {
        c.flesh(&[h(x, 21.0), h(0.7 * x, 11.0)], 3.2, 1.4, RUST);
    }
    for side in [-1.0, 1.0] {
        for y in [1.0, -7.0] {
            c.flesh(&[h(side * 27.0, y + 1.0), h(side * 20.0, y)], 2.4, 1.2, RUST);
        }
        c.mark(h(side * 5.5, -10.0), 7.5, 6.5, CREAM);
    }
    for side in [-1.0, 1.0] {
        let eye = h(side * 12.0, 2.0);
        if lids > 0.7 {
            c.flesh(
                &[plus(eye, (-6.0, 0.0)), plus(eye, (0.0, 3.0)), plus(eye, (6.0, 0.0))],
                1.8,
                1.8,
                LINE,
            );
        } else {
            c.mark(eye, 8.0, 9.5, LINE);
            c.mark(eye, 6.4, 7.9, [216.0, 255.0, 120.0]);
            c.mark(plus(eye, (1.0, 0.0)), 2.6, 6.2, INK);
        }
        for (y, z) in [(-7.0, -4.0), (-11.0, -14.0)] {
            c.flesh(&[h(side * 13.0, y), h(side * 41.0, z)], 1.5, 1.1, WHITE);
        }
    }
    c.flat(&[h(-4.5, -4.0), h(4.5, -4.0), h(0.0, -9.5)], [226.0, 70.0, 104.0]);
    fx.tool(c.t);
}

// ---- The dog

/// Where its parts are: hip, chest, head, near and far fore foot, near and far hind foot, tail's tip, ear's tip and tongue's tip (the
/// last two from its head).
pub type Dog = [P2; 10];

/// Its legs stretched out, over the boards.
pub const STRETCHED: Dog = [
    (-46.0, 56.0),
    (36.0, 62.0),
    (76.0, 96.0),
    (108.0, 20.0),
    (88.0, 10.0),
    (-108.0, 22.0),
    (-92.0, 10.0),
    (-108.0, 88.0),
    (-52.0, 6.0),
    (20.0, -44.0),
];
/// Its legs under it.
pub const GATHERED: Dog = [
    (-34.0, 64.0),
    (34.0, 58.0),
    (76.0, 88.0),
    (4.0, 8.0),
    (24.0, 0.0),
    (12.0, 0.0),
    (-10.0, 6.0),
    (-92.0, 104.0),
    (-34.0, -28.0),
    (32.0, -50.0),
];
/// It wants to stop.
pub const SKIDS: Dog = [
    (-52.0, 40.0),
    (28.0, 66.0),
    (62.0, 104.0),
    (86.0, 2.0),
    (68.0, 4.0),
    (-14.0, 0.0),
    (-34.0, 2.0),
    (-104.0, 74.0),
    (-6.0, -44.0),
    (48.0, -34.0),
];
/// It has seen a cat.
pub const STANDS: Dog = [
    (-46.0, 62.0),
    (34.0, 66.0),
    (66.0, 112.0),
    (40.0, 0.0),
    (24.0, 3.0),
    (-48.0, 0.0),
    (-62.0, 3.0),
    (-86.0, 118.0),
    (-28.0, -38.0),
    (42.0, -50.0),
];
/// Falling out of the clouds.
pub const DROPS: Dog = [
    (-44.0, 50.0),
    (36.0, 54.0),
    (72.0, 96.0),
    (92.0, 22.0),
    (78.0, 4.0),
    (-92.0, 22.0),
    (-78.0, 4.0),
    (-80.0, 118.0),
    (-34.0, 40.0),
    (46.0, -44.0),
];
/// Sitting under the umbrella.
pub const RESTS: Dog = [
    (-32.0, 28.0),
    (14.0, 66.0),
    (40.0, 112.0),
    (32.0, 0.0),
    (18.0, 3.0),
    (2.0, 2.0),
    (-12.0, 4.0),
    (-86.0, 22.0),
    (-30.0, -36.0),
    (42.0, -50.0),
];

pub fn dog_pose(a: &Dog, z: &Dog, u: f64) -> Dog {
    between(a, z, u)
}

/// A dog 180 long with its feet at `at`.
pub fn dog(fx: &mut Fx, at: P3, dir: f64, roll: f64, size: f64, pose: &Dog) {
    if size < 0.05 {
        return;
    }
    let [hip, chest, head, fore, far_fore, hind, far_hind, tip, ear, tongue] = *pose;
    let mut d = Page::new(at, dir, roll, 0.86 * size);
    let knee = |a: P2, z: P2, out: f64| plus(along(a, z, 0.55), (out, 0.0));
    // the far legs, the tail
    let (shoulder, thigh) = (plus(chest, (4.0, -12.0)), plus(hip, (-4.0, -8.0)));
    d.limb(
        &[plus(shoulder, (8.0, 0.0)), knee(shoulder, far_fore, 6.0), far_fore],
        12.0,
        8.5,
        FAR,
    );
    d.limb(
        &[plus(thigh, (8.0, 0.0)), knee(thigh, far_hind, -7.0), far_hind],
        14.0,
        8.5,
        FAR,
    );
    let root = plus(hip, (-22.0, 10.0));
    d.limb(&[root, plus(along(root, tip, 0.6), (-8.0, -4.0)), tip], 9.0, 5.0, FUR);
    // its body, with a brown patch
    d.limb(
        &[hip, plus(along(hip, chest, 0.5), (0.0, -3.0)), chest],
        28.0,
        34.0,
        FUR,
    );
    let spot = plus(along(hip, chest, 0.2), (0.0, 12.0));
    d.mark(spot, 21.0, 13.0, BROWN);
    // the near legs
    d.limb(&[thigh, knee(thigh, hind, -8.0), hind], 17.0, 9.5, FUR);
    d.limb(&[shoulder, knee(shoulder, fore, 6.0), fore], 15.0, 9.5, FUR);
    d.flesh(&[hip, chest], 22.0, 27.0, FUR);
    d.mark(spot, 21.0, 13.0, BROWN);
    d.blob(plus(hind, (6.0, 1.0)), 14.0, 8.5, FUR);
    d.blob(plus(fore, (6.0, 1.0)), 14.0, 8.5, FUR);
    // its neck and the collar
    let nape = plus(chest, (6.0, 12.0));
    d.limb(&[nape, head], 25.0, 22.0, FUR);
    d.flesh(&[plus(chest, (0.0, 4.0)), nape], 25.0, 23.0, FUR);
    let (m, out) = (along(nape, head, 0.42), (head.0 - nape.0, head.1 - nape.1));
    let l = (out.0 * out.0 + out.1 * out.1).sqrt().max(1.0);
    let (ox, oy) = (out.1 / l * 24.0, -out.0 / l * 24.0);
    d.limb(&[(m.0 - ox, m.1 - oy), (m.0 + ox, m.1 + oy)], 5.5, 5.5, RED);
    d.blob(
        (m.0 + 0.8 * ox + 3.0, m.1 + 0.8 * oy - 7.0),
        6.0,
        6.0,
        [255.0, 210.0, 60.0],
    );
    // the head: the jaw with its tongue, the long nose, one brown ear, one eye
    let h = |x: f64, y: f64| plus(head, (x, y));
    d.limb(&[h(12.0, -16.0), h(38.0, -23.0)], 10.0, 7.0, FUR);
    d.limb(
        &[
            h(28.0, -18.0),
            h(tongue.0 * 0.6 + 14.0, 0.5 * tongue.1 - 10.0),
            h(tongue.0, tongue.1),
        ],
        7.0,
        9.0,
        PINK,
    );
    d.blob(h(0.0, 0.0), 30.0, 28.0, FUR);
    d.limb(&[h(20.0, -4.0), h(48.0, -8.0)], 17.0, 12.0, FUR);
    d.mark(h(6.0, 0.0), 23.0, 22.0, FUR);
    d.blob(h(60.0, -2.0), 9.0, 7.5, [48.0, 34.0, 52.0]);
    d.mark(h(61.0, 1.0), 3.0, 2.0, WHITE);
    d.mark(h(15.0, 8.0), 5.6, 7.6, INK);
    d.mark(h(16.6, 10.6), 2.0, 2.6, WHITE);
    let hangs = plus(along((-8.0, 18.0), ear, 0.55), (-5.0, 6.0));
    d.limb(&[h(-8.0, 18.0), h(hangs.0, hangs.1), h(ear.0, ear.1)], 9.0, 14.0, BROWN);
    fx.tool(d.t);
}
