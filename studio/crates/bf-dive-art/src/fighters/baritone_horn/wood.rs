//! The red wood of the bullring: the fence behind the cape (its shape is the one of the Boxing ring: three planks with air
//! between them, a white stripe on the middle one, brown posts), and the long plank that ends up on somebody's horns.

use crate::fighters::prelude::*;

/// Painted wood in the light, from the front and in the shade, the lines of its grain, and the white stripe.
const LIT: V3 = [242.0, 104.0, 84.0];
pub const RED: V3 = [212.0, 48.0, 42.0];
const SHADE: V3 = [126.0, 22.0, 34.0];
const GRAIN: V3 = [164.0, 32.0, 38.0];
pub const STRIPE: V3 = [250.0, 244.0, 232.0];
/// Bare wood where the paint is off, and in the shade; a hole in it; nails.
const BARE: V3 = [240.0, 194.0, 130.0];
const BARE_SHADE: V3 = [176.0, 122.0, 76.0];
const HOLE: V3 = [62.0, 14.0, 26.0];
const NAIL: V3 = [74.0, 62.0, 84.0];
/// A post: its top, its front and its side.
const POST: [V3; 3] = [[230.0, 178.0, 118.0], [178.0, 118.0, 72.0], [112.0, 68.0, 48.0]];

/// How much of a height one sees from up there.
const SEEN: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// Half as wide as the long plank is, and how thick.
const WIDE: f64 = 21.0;
const THICK: f64 = 13.0;

/// How far the teeth of a break stick out, from one side of the plank to the other.
const TEETH: [f64; 7] = [2.0, 13.0, -4.0, 9.0, -7.0, 11.0, -2.0];

/// The edge of the plank at `x` along it: straight where it is sawn, all teeth where it broke (that is near its middle).
fn edge(x: f64) -> Vec<(f64, f64)> {
    let broke = if x.abs() < 10.0 { x.signum() } else { 0.0 };
    let n = TEETH.len() - 1;
    (0..=n)
        .map(|i| (x + broke * TEETH[i], WIDE * (2.0 * i as f64 / n as f64 - 1.0)))
        .collect()
}

/// Everything between two edges.
fn between(a: &[(f64, f64)], b: &[(f64, f64)]) -> Vec<(f64, f64)> {
    a.iter().chain(b.iter().rev()).copied().collect()
}

/// A long red plank of old painted wood, lying level, its middle at `at`, pointing toward `ang`, from `x0` to `x1` along it.
/// The paint is off at its ends, and wherever it broke.
pub fn plank(fx: &mut Fx, at: P3, ang: f64, (x0, x1): (f64, f64)) {
    if x1 - x0 < 24.0 {
        return;
    }
    let ends = [(x0, 1.0), (x1, -1.0)];
    // where the paint begins
    let paint = |x: f64, into: f64| -> Vec<(f64, f64)> {
        let off: [f64; 7] = [15.0, 25.0, 13.0, 21.0, 12.0, 24.0, 16.0];
        edge(x)
            .into_iter()
            .zip(off)
            .map(|((a, w), o)| (a + into * o.min(0.45 * (x1 - x0)), w))
            .collect()
    };
    let whole = between(&edge(x0), &edge(x1));
    let mut under = Tool::new(Place::level((at.0, at.1 - 0.5, at.2 - THICK), ang));
    under.slab(&whole, SHADE);
    for (x, into) in ends {
        under.slab(&between(&edge(x), &paint(x, into)), BARE_SHADE).flat();
    }
    fx.tool(under);
    let mut t = Tool::new(Place::level(at, ang));
    t.slab(&whole, RED);
    // its grain, round two knots
    let mut line = |y: f64, a: f64, b: f64, by: f64, r: f64, col: V3| {
        let (a, b) = (a.max(x0 + 26.0), b.min(x1 - 26.0));
        if b - a > 14.0 {
            let pts = [(a, y), (lerp(a, b, 0.5), y + by), (b, y)];
            t.taper(&pts, r, r, col).flat();
        }
    };
    line(WIDE - 3.5, -140.0, 140.0, 0.0, 1.7, LIT);
    for (y, a, b, by) in [
        (9.0, -112.0, -8.0, 2.0),
        (11.0, 22.0, 116.0, -3.0),
        (-2.0, -66.0, 58.0, 3.0),
        (-3.0, 98.0, 124.0, 0.0),
        (-10.0, -118.0, -70.0, 2.0),
        (-13.0, -30.0, 104.0, -2.0),
    ] {
        line(y, a, b, by, 1.3, GRAIN);
    }
    for (x, y) in [(-84.0, -1.0), (78.0, 0.0)] {
        if (x0 + 34.0..x1 - 34.0).contains(&x) {
            t.oval((x, y), 9.0, 5.5, GRAIN).flat();
            t.oval((x, y), 4.6, 2.6, SHADE).flat();
        }
    }
    for (x, into) in ends {
        t.slab(&between(&edge(x), &paint(x, into)), BARE).flat();
        if x.abs() < 10.0 {
            continue;
        }
        for y in [-11.5, 11.5] {
            t.dot((x + 34.0 * into, y), 4.2, NAIL).flat();
            t.dot((x + 33.0 * into, y + 1.4), 1.5, STRIPE).flat();
        }
    }
    fx.tool(t);
}

/// The two holes something has made in the plank, `far` from its middle: dark, and the wood round them stands out in splinters.
pub fn holes(fx: &mut Fx, at: P3, ang: f64, far: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::level(at, ang));
    for side in [-1.0, 1.0] {
        let round = |r: [f64; 2], n: usize| -> Vec<(f64, f64)> {
            (0..n)
                .map(|i| {
                    let a = dmath::TAU * i as f64 / n as f64;
                    let r = k * r[i % 2];
                    (side * far + 1.35 * r * dmath::cos(a), r * dmath::sin(a))
                })
                .collect()
        };
        t.slab(&round([20.0, 11.0], 14), BARE).flat();
        t.slab(&round([10.5, 10.5], 12), HOLE).flat();
    }
    fx.tool(t);
}

/// Half as long as the fence is, and how high its posts are.
const LONG: f64 = 60.0;
const HIGH: f64 = 92.0;
/// How high the middle of each plank is, and half of how broad it is.
const RAILS: [f64; 3] = [17.0, 45.0, 73.0];
const BROAD: f64 = 8.0;
/// Where its posts are along it, half of how broad they are, and where the planks end behind them.
const POSTS: f64 = 0.90;
const STOUT: f64 = 0.10;

/// What has happened to the fence.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    Not,
    /// Its middle plank is in two, so far along it (-1 to 1).
    Broken(f64),
    /// The tips of two horns come through its middle plank, so far (0 to 1).
    Gored(f64),
}

/// The fence as it stands: which way it goes over the floor from its left end to its right one, how far it is up, how much it
/// shakes, and the beat.
struct Fence {
    x: f64,
    y: f64,
    k: f64,
    shakes: f64,
    b: f64,
}

/// One end of a plank: where it is along the fence, how far it hangs up or down there, and whether it broke there.
#[derive(Clone, Copy)]
struct End(f64, f64, bool);

impl Fence {
    /// The point so far along it, so high, and so far out on our side.
    fn p(&self, u: f64, v: f64, out: f64) -> (f64, f64) {
        let shake = 4.0 * self.shakes * wave(5.0 * self.b + 0.3 * u) * (v / HIGH).max(0.0);
        (
            LONG * u * self.x - out * self.y + shake,
            self.k * v - SEEN * (LONG * u * self.y + out * self.x + 44.0),
        )
    }

    /// A beam from `u.0` to `u.1` along it, `v.0` to `v.1` high and `o.0` to `o.1` out: its top, the end one sees, its front.
    fn beam(&self, t: &mut Tool, u: (f64, f64), v: (f64, f64), o: (f64, f64), cols: [V3; 3]) {
        let p = |u: f64, v: f64, o: f64| self.p(u, v, o);
        t.slab(
            &[p(u.0, v.1, o.0), p(u.1, v.1, o.0), p(u.1, v.1, o.1), p(u.0, v.1, o.1)],
            cols[0],
        );
        let e = if self.y > 0.0 { u.1 } else { u.0 };
        t.slab(
            &[p(e, v.0, o.0), p(e, v.1, o.0), p(e, v.1, o.1), p(e, v.0, o.1)],
            cols[2],
        );
        t.slab(
            &[p(u.0, v.0, o.1), p(u.1, v.0, o.1), p(u.1, v.1, o.1), p(u.0, v.1, o.1)],
            cols[1],
        );
    }

    /// Plank `i`, or a piece of it.
    fn plank(&self, t: &mut Tool, i: usize, from: End, to: End) {
        let q = |u: f64, w: f64, out: f64| {
            let hangs = lerp(from.1, to.1, (u - from.0) / (to.0 - from.0));
            self.p(u, RAILS[i] + hangs + w * BROAD, out)
        };
        t.slab(
            &[
                q(from.0, 1.0, 4.0),
                q(to.0, 1.0, 4.0),
                q(to.0, 1.0, 10.0),
                q(from.0, 1.0, 10.0),
            ],
            LIT,
        );
        // its front, all teeth where it broke
        let line = |end: End, out: f64, off: [f64; 5]| -> Vec<(f64, f64)> {
            let off = if end.2 { off } else { [0.0; 5] };
            (0..5)
                .map(|j| q(end.0 + out * off[j], 0.5 * j as f64 - 1.0, 10.0))
                .collect()
        };
        let teeth = [0.0, 0.16, -0.05, 0.13, 0.0];
        t.slab(&between(&line(from, -1.0, teeth), &line(to, 1.0, teeth)), RED);
        if i != 1 {
            return;
        }
        let w = 0.36;
        t.slab(
            &[
                q(from.0, -w, 10.0),
                q(to.0, -w, 10.0),
                q(to.0, w, 10.0),
                q(from.0, w, 10.0),
            ],
            STRIPE,
        )
        .flat();
        for (end, out) in [(from, -1.0), (to, 1.0)] {
            if end.2 {
                let bare = line(end, -out, [0.05, 0.13, 0.06, 0.12, 0.05]);
                t.slab(&between(&bare, &line(end, out, teeth)), BARE).flat();
            }
        }
    }

    /// The post at `u`: a foot across the way, a cap, and the nails.
    fn post(&self, t: &mut Tool, u: f64) {
        self.beam(
            t,
            (u - 0.08, u + 0.08),
            (0.0, 7.0),
            (-26.0, 32.0),
            [POST[1], POST[2], POST[2]],
        );
        self.beam(t, (u - STOUT, u + STOUT), (5.0, HIGH), (2.0, 15.0), POST);
        let cap = 1.45 * STOUT;
        self.beam(t, (u - cap, u + cap), (HIGH, HIGH + 6.0), (-1.0, 18.0), POST);
        for v in RAILS {
            t.dot(self.p(u, v, 15.4), 2.4, NAIL).flat();
        }
    }

    /// The tip of a horn that comes `out` (0 to 1) through the middle plank, on its left (-1) or its right (1).
    fn tip(&self, t: &mut Tool, side: f64, out: f64) {
        let (u, v) = (0.36 * side, RAILS[1]);
        let round = |r: [f64; 2]| -> Vec<(f64, f64)> {
            (0..12)
                .map(|i| {
                    let a = dmath::TAU * i as f64 / 12.0;
                    let r = r[i % 2];
                    self.p(u + 1.4 * r * dmath::cos(a) / LONG, v + r * dmath::sin(a), 10.4)
                })
                .collect()
        };
        t.slab(&round([13.0, 7.0]), BARE).flat();
        t.slab(&round([6.8, 6.8]), HOLE).flat();
        if out > 0.05 {
            let line = [
                self.p(u, v, 10.4),
                self.p(u + 0.05 * side, v + 7.0 * out, 10.4 + 16.0 * out),
                self.p(u + 0.04 * side, v + 17.0 * out, 10.4 + 27.0 * out),
            ];
            t.taper(&line, 6.4, 1.6, super::BONE);
            t.taper(&line[1..], 3.8, 1.6, super::TIP).flat();
        }
    }
}

/// A piece of fence round floor point `at`, across the way `ang` somebody runs, `k` (0 to 1) of it up. It is hit on beat 0.
pub fn fence(fx: &mut Fx, at: (f64, f64), ang: f64, k: f64, hit: Hit, b: f64) {
    // it goes across, but is never seen from its edge; whoever runs along the picture runs at the side of it that we see
    let (x, y) = (-dmath::sin(ang), dmath::cos(ang));
    let y = if x < -1e-6 { -y } else { y }.clamp(-0.44, 0.44);
    let f = Fence {
        x: (1.0 - y * y).sqrt(),
        y,
        k,
        shakes: if matches!(hit, Hit::Not) {
            0.0
        } else {
            1.0 - seg(b, 0.0, 0.9)
        },
        b,
    };
    // whoever runs along the picture stands before the far half of it, and who holds the cape behind the near half (its page
    // hangs high, so that it is before the balls beside it)
    let place = Place::facing((at.0, at.1 + 4.0, 44.0), 0.0);
    let two = dmath::sin(ang).abs() < 0.4;
    let mut far = Tool::new(place.moved(behind(place.at, 17.0)));
    let mut near = Tool::new(place);
    let far_end = if y > 0.0 { -1.0 } else { 1.0 };
    for i in 0..RAILS.len() {
        let ends = (End(-POSTS, 0.0, false), End(POSTS, 0.0, false));
        let pieces = match hit {
            Hit::Broken(at) if i == 1 => vec![
                (ends.0, End(at - 0.11, 9.0, true)),
                (End(at + 0.11, -8.0, true), ends.1),
            ],
            _ if two => vec![(ends.0, End(0.0, 0.0, false)), (End(0.0, 0.0, false), ends.1)],
            _ => vec![ends],
        };
        for (from, to) in pieces {
            let is_far = two && far_end * (from.0 + to.0) > 0.0;
            f.plank(if is_far { &mut far } else { &mut near }, i, from, to);
        }
    }
    for u in [-POSTS, POSTS] {
        let is_far = two && far_end * u > 0.0;
        f.post(if is_far { &mut far } else { &mut near }, u);
    }
    if let Hit::Gored(out) = hit {
        for side in [-1.0, 1.0] {
            f.tip(&mut near, side, out);
        }
    }
    if two {
        fx.tool(far);
    }
    fx.tool(near);
}
