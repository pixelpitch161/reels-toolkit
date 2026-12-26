//! GUITAR SMASH: every lamp goes out. In the dark, one chug and one step at a time, the guitar beside it grows until it is
//! longer than the ring is deep; the glasses come off, for once; and the ring is in two halves. The enemy hangs over the gap,
//! six strings of lightning pull it shut stitch by stitch, there is nothing for a beat, and the halves clap.

use bf_core::dmath::{self, PI};
use bf_core::thunder::smash;
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::Pic;
use bf_picture::sprite::{Face, Mesh};

use super::art::{FLAT, blast, bolt, crack, fern, plank, scorch, star, taper, zig};
use super::ink::{
    DARK, Dice, Fit, INK, Mask, NEON, P2, PALE, Pen, WHITE, lerp, lerp_p, mix, polar, smooth, spring, ss,
};
use super::man;
use super::scene::{Ball, Scene, U2, dot, mul};
use super::story::{Smash, does};

/// How far the far half goes up and the near half down when the ring is wide open (pixels).
const FAR: f64 = 42.0;
const NEAR: f64 = 26.0;
/// The board's own thickness, as it shows on the broken edge.
const PLANK: f64 = 15.0;
/// The void under a ring.
const VOID: V3 = [7.0, 7.0, 18.0];
const WOOD: [V3; 3] = [[232.0, 178.0, 104.0], [196.0, 136.0, 74.0], [140.0, 88.0, 56.0]];
/// What is left of the picture's light when the lamps are out.
const DARKNESS: V3 = [0.20, 0.21, 0.31];
/// The guitar's own light: three hard steps.
const POOLS: [V3; 3] = [[0.66, 1.02, 0.74], [0.44, 0.70, 0.54], [0.30, 0.44, 0.40]];
/// The colour of that light on something white.
const GLOW: V3 = [0.62, 1.30, 0.86];
/// On a nearly black floor, which gives none of it back, the light hangs in the air: this much in each of the three steps.
const HAZE: [V3; 3] = [[10.0, 50.0, 31.0], [7.0, 37.0, 23.0], [5.0, 28.0, 17.0]];
/// From its fist to the middle of the giant guitar's body, when it is as big as it gets.
const REACH: f64 = 150.0;

/// The ring's four corners on the picture: left, right, back, front.
struct Ring {
    l: P2,
    r: P2,
    back: P2,
    front: P2,
    /// Pixels a pixel of the drawings.
    k: f64,
}

impl Ring {
    fn of(s: &Scene<'_>) -> Ring {
        let at = |x: f64, y: f64| s.px([x, y], 0.0);
        let (l, r) = (at(-3.0, 3.0), at(3.0, -3.0));
        Ring {
            l,
            r,
            back: at(-3.0, -3.0),
            front: at(3.0, 3.0),
            k: (r.0 - l.0) / 305.0,
        }
    }

    /// The broken edge: its corners from left to right.
    fn jag(&self) -> Vec<P2> {
        let mut dice = Dice::new(4);
        let n = 24;
        (0..=n)
            .map(|i| {
                let q = lerp_p(self.l, self.r, i as f64 / n as f64);
                let y = if i < 2 || i > n - 2 {
                    0.0
                } else {
                    dice.from(-9.0, 9.0) * self.k
                };
                (q.0, q.1 + y)
            })
            .collect()
    }
}

/// The edge's height at `x`.
fn edge_at(jag: &[P2], x: f64) -> f64 {
    let i = jag.partition_point(|p| p.0 <= x).clamp(1, jag.len() - 1);
    let (a, b) = (jag[i - 1], jag[i]);
    lerp(a.1, b.1, ((x - a.0) / (b.0 - a.0).max(1e-6)).clamp(0.0, 1.0))
}

/// How far the ring is open at `s.t`.
pub(super) fn open(s: &Scene<'_>) -> f64 {
    match s.st.split(s.t) {
        Some((q, b)) if q.smash.is_some() => smash::open(b),
        _ => 0.0,
    }
}

/// How far the two halves are from where they belong (pixels): the far one up, the near one down.
pub(super) fn halves(s: &Scene<'_>) -> (f64, f64) {
    let (k, o) = (Ring::of(s).k, open(s));
    ((FAR * k * o).round(), (NEAR * k * o).round())
}

/// Whether the ring has been broken, and is whole again: it keeps the seam.
fn mended(s: &Scene<'_>) -> bool {
    s.st.smash.as_ref().is_some_and(|q| q.clap.is_some_and(|c| c.0 <= s.t))
}

// ------------------------------------------------------------------ the balls

pub(super) fn me(s: &Scene<'_>, mut ball: Ball) -> Ball {
    let Some((_, b)) = s.st.split(s.t) else { return ball };
    // it stands on the far half
    let k = Ring::of(s).k;
    ball.off.1 += FAR * k * open(s);
    if smash::guitar(b) > 0.0 {
        ball.near = ball.near.max(6.0);
    }
    ball
}

pub(super) fn foe(s: &Scene<'_>, mut ball: Ball) -> Ball {
    let Some((q, b)) = s.st.split(s.t) else { return ball };
    let what = s.st.pose(s.t).does;
    if what == does::OVER {
        // it hangs in the middle of the gap, and then a little lower; every string shakes it
        ball.off.1 += 8.0 * open(s) - 12.0 * ss(smash::DROPS, smash::DROPS + 0.3, b) * open(s);
        if let Some(t) = q.strings.iter().rev().find(|t| **t <= s.t) {
            let side = if q.strings.len() % 2 == 0 { 1.0 } else { -1.0 };
            ball.off.0 += 5.0 * side * spring(s.t - t, 6.0, 9.0);
        }
        if b < smash::DROPS && b > smash::LOOKS {
            // it looks down; it kicks
            ball.off.0 += 2.0 * dmath::sin(s.t * 40.0).signum();
        }
        ball.near = ball.near.max(0.4);
    } else if what == does::IN_IT {
        ball.sy = 0.55;
        ball.sx = 1.28;
        ball.off.1 -= 6.0;
    }
    ball
}

// ------------------------------------------------------------------ the ring in two

/// Tears what the picture has of the ring: the far half up, the near half down, and between them nothing.
pub(super) fn tear(s: &Scene<'_>, arr: &mut Img<f32>) {
    let o = open(s);
    let ring = Ring::of(s);
    let jag = ring.jag();
    if o <= 0.0 {
        if mended(s) {
            seam(s, &mut Pen::on(arr, s.p.dark_floor() > 0.5), &jag, &ring);
        }
        return;
    }
    let (up, down) = {
        let (a, b) = halves(s);
        (a as i64, b as i64)
    };
    let k = ring.k;
    // the slab: ropes and all above it, its skirt below it
    let far = Mask::poly(&[
        (ring.l.0 - 15.0 * k, ring.l.1 + 2.0),
        (ring.l.0 - 15.0 * k, ring.l.1 - 34.0 * k),
        (ring.back.0 - 12.0 * k, ring.back.1 - 46.0 * k),
        (ring.back.0 + 12.0 * k, ring.back.1 - 46.0 * k),
        (ring.r.0 + 15.0 * k, ring.r.1 - 34.0 * k),
        (ring.r.0 + 15.0 * k, ring.r.1 + 2.0),
    ])
    .or(&Mask::polys(&[jag_strip(&jag, -12.0, 12.0)], 0.3))
    .only(|x, y| (y as f64) < edge_at(&jag, x as f64 + 0.5));
    let near = Mask::poly(&[
        (ring.l.0 - 15.0 * k, ring.l.1 - 2.0),
        (ring.r.0 + 15.0 * k, ring.r.1 - 2.0),
        (ring.r.0 + 15.0 * k, ring.r.1 + 18.0 * k),
        (ring.front.0 + 14.0 * k, ring.front.1 + 44.0 * k),
        (ring.front.0 - 14.0 * k, ring.front.1 + 44.0 * k),
        (ring.l.0 - 15.0 * k, ring.l.1 + 18.0 * k),
    ])
    .or(&Mask::polys(&[jag_strip(&jag, -12.0, 12.0)], 0.3))
    .only(|x, y| (y as f64) >= edge_at(&jag, x as f64 + 0.5));
    let was = arr.data.clone();
    let mut pen = Pen::on(arr, false);
    pen.put(&far.or(&near), VOID);
    for (m, d) in [(&far, -up), (&near, down)] {
        m.each(|x, y| {
            if x >= 0 && y >= 0 && x < W as i64 && y < H as i64 {
                let i = 3 * (y as usize * W + x as usize);
                pen.dot(x, y + d, [was[i], was[i + 1], was[i + 2]].map(f64::from), 1.0);
            }
        });
    }
    // the broken board: its thickness under the far half's edge, a bright splinter along both
    let (up, down) = (up as f64, down as f64);
    let line = |d: f64| -> Vec<P2> { jag.iter().map(|q| (q.0, q.1 + d)).collect() };
    let thick = PLANK * k * o.min(1.0);
    let face = Mask::polys(&[jag_strip(&jag, -up, -up + thick)], 0.4);
    pen.ink(&face, 2);
    pen.put(&face, WOOD[1]);
    pen.put(&face.only(|x, _| (x * 7 + (x / 5) * 3).rem_euclid(11) < 3), WOOD[2]);
    pen.put(&Mask::line(&line(-up), 2.2), WOOD[0]);
    let l = Mask::line(&line(down), 2.2);
    pen.ink(&l, 1);
    pen.put(&l, WOOD[0]);
    // three ropes at each end hold the halves together
    for end in [ring.l, ring.r] {
        for x in [-6.0, 0.0, 6.0] {
            let m = Mask::line(
                &[
                    (end.0 + x, end.1 - up - 6.0),
                    (
                        end.0 + x + 1.5 * dmath::sin(s.t * 60.0 + x) * (o - 0.9).max(0.0) * 6.0,
                        end.1 + 0.5 * (down - up) - 12.0,
                    ),
                    (end.0 + x, end.1 + down - 20.0),
                ],
                1.6,
            );
            pen.ink(&m, 1);
            pen.put(&m, [226.0, 232.0, 246.0]);
        }
    }
}

fn jag_strip(jag: &[P2], a: f64, b: f64) -> Vec<P2> {
    jag.iter()
        .map(|q| (q.0, q.1 + a))
        .chain(jag.iter().rev().map(|q| (q.0, q.1 + b)))
        .collect()
}

/// It is whole again, but for a scar, and six burnt stitches.
fn seam(s: &Scene<'_>, pen: &mut Pen<'_>, jag: &[P2], ring: &Ring) {
    let Some((t, over)) = s.st.smash.as_ref().and_then(|q| q.clap) else {
        return;
    };
    let hot = 1.0 - ss(0.0, 2.6, s.t - t);
    let line = Mask::line(&jag[1..jag.len() - 1], 4.4 * ring.k);
    if pen.edge {
        pen.put(&line.grow(1), [20.0, 104.0, 76.0]);
        pen.put(&line, [4.0, 4.0, 12.0]);
    } else {
        pen.mul(&line.grow(1), [0.62, 0.58, 0.68]);
        pen.mul(&line, [0.30, 0.26, 0.40]);
    }
    if hot > 0.0 {
        pen.glaze(&Mask::line(&jag[1..jag.len() - 1], 2.0), mix(NEON, PALE, hot), hot);
    }
    for (i, x) in places(s, ring, over).into_iter().enumerate() {
        let y = edge_at(jag, x);
        let m = Mask::line(&[(x - 2.5, y - 8.0), (x + 2.5, y + 8.0)], 2.4 + 0.25 * i as f64);
        if pen.edge {
            pen.put(&m.grow(1), [20.0, 104.0, 76.0]);
            pen.put(&m, INK);
        } else {
            pen.mul(&m, [0.36, 0.32, 0.46]);
        }
    }
}

/// Where the six strings go through the edge, from left to right, evenly over what the enemy leaves free.
fn places(s: &Scene<'_>, ring: &Ring, over: [f64; 2]) -> [f64; 6] {
    let c = s.px(mul(U2, dot(over, U2)), 0.0).0;
    let (a, z) = (ring.l.0 + 24.0 * ring.k, ring.r.0 - 24.0 * ring.k);
    let (c0, c1) = ((c - 40.0 * ring.k).max(a), (c + 40.0 * ring.k).min(z));
    let free = (c0 - a) + (z - c1);
    [0, 1, 2, 3, 4, 5].map(|i| {
        let u = free * (i as f64 + 0.5) / 6.0;
        if u < c0 - a { a + u } else { u - (c0 - a) + c1 }
    })
}

/// How wide string `i` is at its widest (pixels).
fn gauge(i: usize) -> f64 {
    [5.0, 6.0, 8.0, 11.0, 15.0, 18.0][i.min(5)]
}

/// The strings, from edge to edge; each pulls when it comes.
pub(super) fn strings(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some((q, b)) = s.st.split(s.t) else { return };
    let Some((_, _, over)) = q.smash else { return };
    let o = open(s);
    if o <= 0.0 || b >= smash::CLAP {
        return;
    }
    let ring = Ring::of(s);
    let jag = ring.jag();
    for (i, x) in places(s, &ring, over).into_iter().enumerate() {
        let Some(&t) = q.strings.get(i).filter(|t| **t <= s.t) else {
            continue;
        };
        let age = s.t - t;
        let y = edge_at(&jag, x);
        let (y0, y1) = (y - FAR * ring.k * o - 4.0, y + NEAR * ring.k * o + 5.0);
        let x2 = x + if i % 2 == 0 { 7.0 } else { -6.0 };
        for (j, at) in [(x, y0), (x2, y1)].into_iter().enumerate() {
            let f = fern(3 + 2 * i as u64 + j as u64, (17.0 + 1.4 * i as f64) * ring.k, 6, 6.0);
            scorch(
                pen,
                at,
                &f,
                super::art::Heat::after(1.5 * age / s.beat),
                ss(0.0, 0.1, age),
            );
        }
        // it comes down from the far edge, and swings
        let down = ss(-0.02, 0.09, age);
        let y1 = lerp(y0, y1, down);
        let h = y1 - y0;
        let f = if i % 2 == 0 { -1.0 } else { 1.0 };
        let swing = 5.0 * spring(age, 9.0 - i as f64, 6.0);
        let g = (gauge(i) * (1.0 + 0.6 * (1.0 - ss(0.0, 0.16, age))) * ring.k).min(0.30 * h.abs() + 1.5);
        bolt(
            pen,
            &[
                (x, y0),
                (x + f * (5.0 + i as f64) + swing, y0 + 0.36 * h),
                (x - f * (3.0 + 0.7 * i as f64) + swing, y0 + 0.60 * h),
                (x2, y1),
            ],
            &[0.5 * g, 1.15 * g, g, 0.42 * g],
            &[],
            i % 2,
        );
    }
}

// ------------------------------------------------------------------ the sky

/// What comes out of the sky: into its headstock with every string, and before that and before the clap only the black crack
/// that threatens with it.
pub(super) fn sky(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some((q, b)) = s.st.split(s.t) else { return };
    if q.smash.is_none() || !(smash::LOOKS..smash::CLAP).contains(&b) {
        return;
    }
    let top = |x: f64| (x, -30.0);
    if b < smash::STRINGS || b >= smash::HUSH {
        // it hangs over the gap, two folds nearer with every half beat
        let c = s.foe_px();
        let from = if b < smash::STRINGS { smash::LOOKS } else { smash::HUSH };
        let long = (0.34 + 0.22 * ((b - from) / 0.5).floor()).min(1.0);
        let line = zig((c.0, c.1 - 34.0), top(c.0 + 34.0), 6, 32.0, 21, 1.0);
        let wide = taper(line.len(), 5.0, 40.0);
        let (mut p, mut w) = (line, wide);
        p.reverse();
        w.reverse();
        let (p, w) = super::art::part(&p, &w, long);
        let rim = pen.rim.replace(NEON);
        crack(pen, &p, &w);
        pen.rim = rim;
        return;
    }
    let Some((i, t)) = q.strings.iter().enumerate().rev().find(|(_, t)| **t <= s.t) else {
        return;
    };
    let age = s.t - t;
    let st = man::stance(s);
    let tip = man::tip(s, &st);
    let side = if i % 2 == 0 { 1.0 } else { -1.0 };
    let line = zig(tip, top(tip.0 + side * 30.0), 5, 26.0, 60 + i as u64, side);
    if age < 0.13 {
        bolt(pen, &line, &taper(line.len(), 8.0, 20.0 + 5.0 * i as f64), &[], i % 2);
        star(pen, tip, 15.0 - 40.0 * age, 7, i as u64, 0.42, NEON, WHITE);
    }
}

// ------------------------------------------------------------------ the guitar

/// Its outline, the horns up (the neck goes up from here), one side after the other.
const BODY: [P2; 24] = [
    (9.0, -30.0),
    (16.0, -40.0),
    (27.0, -50.0),
    (36.0, -49.0),
    (37.0, -39.0),
    (32.0, -26.0),
    (31.0, -12.0),
    (36.0, 2.0),
    (42.0, 16.0),
    (40.0, 33.0),
    (27.0, 45.0),
    (4.0, 48.0),
    (-20.0, 46.0),
    (-37.0, 36.0),
    (-43.0, 18.0),
    (-38.0, 2.0),
    (-32.0, -12.0),
    (-33.0, -26.0),
    (-41.0, -42.0),
    (-44.0, -56.0),
    (-36.0, -62.0),
    (-25.0, -54.0),
    (-15.0, -42.0),
    (-9.0, -30.0),
];

/// How it is held: the fist, which way the body is from there (radians, 0 up), how big.
struct Held {
    fist: P2,
    ang: f64,
    k: f64,
}

/// The guitar as it is at `b`.
fn held(s: &Scene<'_>, q: &Smash, b: f64) -> Option<Held> {
    let k = smash::guitar(b);
    if k <= 0.0 || b > smash::SMASH + 0.32 {
        return None;
    }
    let fist = s.me_px();
    let ring = Ring::of(s);
    let mid = lerp_p(ring.l, ring.r, 0.5);
    let side = if fist.0 >= mid.0 { 1.0 } else { -1.0 };
    let rest = -0.56 * side;
    let to = q.smash.map_or(mid, |x| s.px(x.2, 0.3));
    let mut down = dmath::atan2(to.0 - fist.0, fist.1 - to.1);
    if down * rest < 0.0 {
        down -= 2.0 * PI * down.signum();
    }
    let wound = rest + 1.25 * side;
    // every chug shakes it; it goes back; it comes down
    let n = b.floor().clamp(1.0, 4.0);
    let shaken = 0.10 * side * spring((b - n) * s.beat, 5.0, 8.0) * f64::from(u8::from(b < 5.0));
    let back = ss(smash::TURNED - 0.1, smash::BACK + 0.2, b);
    let mut ang = lerp(rest + shaken, wound, back);
    let from = smash::SMASH - 0.32;
    if b > from {
        let u = ((b - from) / 0.32).clamp(0.0, 1.0);
        ang = lerp(wound, down, u * u);
    }
    Some(Held { fist, ang, k })
}

/// The colours of its paint: light, itself, shade; and of its stripes, if it has any; and the headstock's.
#[derive(Clone, Copy, Debug)]
pub(super) struct Paint {
    pub(super) body: [V3; 3],
    pub(super) stripe: Option<V3>,
    pub(super) head: [V3; 3],
}

impl Default for Paint {
    fn default() -> Paint {
        Paint {
            body: [PALE, NEON, DARK],
            stripe: None,
            head: [PALE, NEON, DARK],
        }
    }
}

/// How large a face is (twice its area).
fn area(p: &[V3]) -> f64 {
    let cross = |a: V3, b: V3| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let to = |q: V3| -> V3 { std::array::from_fn(|i| q[i] - p[0][i]) };
    p.windows(2)
        .skip(1)
        .map(|ab| {
            let c = cross(to(ab[0]), to(ab[1]));
            (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt()
        })
        .sum()
}

/// The two paints that cover the most of the model's front between two heights, and how much each.
fn paints(m: &Mesh, from: f64, to: f64) -> [(f64, V3); 2] {
    // by hue, in twelfths of the circle
    let mut all = [(0.0, [0.0; 3]); 12];
    let front = |f: &&Face| f.n[2] > 0.5 && f.p.iter().all(|q| (from..to).contains(&q[1]));
    for f in m.faces.iter().filter(front) {
        let c = f.rgb;
        let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
        if hi - lo < 50.0 || hi < 110.0 {
            continue;
        }
        let h = if hi == c[0] {
            (c[1] - c[2]) / (hi - lo)
        } else if hi == c[1] {
            2.0 + (c[2] - c[0]) / (hi - lo)
        } else {
            4.0 + (c[0] - c[1]) / (hi - lo)
        };
        let i = ((h.rem_euclid(6.0) * 2.0) as usize).min(11);
        all[i].0 += area(&f.p);
        if hi > all[i].1.iter().fold(0.0, |a: f64, b| a.max(*b)) {
            all[i].1 = c;
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    [all[0], all[1]]
}

/// A paint's light and its shade.
fn ramp(c: V3) -> [V3; 3] {
    if c[1] > c[0] + 30.0 && c[1] > c[2] {
        [PALE, NEON, DARK]
    } else {
        [mix(c, WHITE, 0.66), c, c.map(|v| v * 0.64)]
    }
}

impl Paint {
    /// What the model wears.
    pub(super) fn of(m: &Mesh) -> Paint {
        let [(size, c), (next, stripe)] = paints(m, f64::MIN, 0.02);
        if size <= 0.0 {
            return Paint::default();
        }
        let [(top, head), _] = paints(m, 0.58, f64::MAX);
        Paint {
            body: ramp(c),
            stripe: (next > 0.08 * size).then_some(stripe),
            head: ramp(if top > 0.0 { head } else { c }),
        }
    }

    /// One of the headstock's own greens in this paint.
    pub(super) fn dyed(&self, c: V3) -> V3 {
        if c == NEON {
            self.head[1]
        } else if c == DARK {
            self.head[2]
        } else {
            c
        }
    }
}

/// The body, the middle of it at the fit's origin, the neck going up from it.
pub(super) fn body(pen: &mut Pen<'_>, f: &Fit, paint: &Paint) {
    let out = Mask::poly(&f.all(&smooth(&BODY, 6)));
    pen.ink(&out, 3);
    let thick = (6.0 * f.k).max(1.0) as i64;
    pen.put(&out, paint.body[1]);
    if let Some(c) = paint.stripe {
        for x in [-13.0, 13.0] {
            let m =
                Mask::poly(&f.all(&[(x - 3.5, -40.0), (x + 3.5, -40.0), (x + 3.5, 50.0), (x - 3.5, 50.0)])).and(&out);
            pen.put(&m, c);
        }
    }
    pen.put(&out.rim(-thick, -thick + 1), paint.body[2]);
    pen.put(&out.rim(3, 3), paint.body[0]);
    // two black pickups, one knob, the arm
    for (y, h) in [(-14.0, 4.5), (17.0, 9.5)] {
        let m = Mask::poly(&f.all(&[(-13.0, y - h), (13.0, y - h), (13.0, y + h), (-13.0, y + h)]));
        pen.ink(&m, 1);
        pen.put(&m, [30.0, 34.0, 48.0]);
        pen.put(&m.rim(0, 2), [82.0, 88.0, 116.0]);
        for i in 0..6 {
            let q = f.p((-9.5 + 3.8 * f64::from(i), y - 0.4 * h));
            pen.put(&Mask::ell(q, 1.2 * f.k, 1.2 * f.k), [214.0, 222.0, 240.0]);
        }
    }
    let q = f.p((27.0, 26.0));
    pen.put(&Mask::ell(q, 5.6 * f.k, 5.6 * f.k), INK);
    pen.put(&Mask::ell(q, 4.0 * f.k, 4.0 * f.k), [66.0, 70.0, 92.0]);
    let arm = Mask::line(
        &f.all(&[(11.0, 24.0), (18.0, 32.0), (26.0, 29.0), (32.0, 2.0)]),
        3.0 * f.k.max(0.4),
    );
    pen.ink(&arm, 1);
    pen.put(&arm, [236.0, 242.0, 250.0]);
}

/// The neck and the headstock: from the body's edge (y `long` below the nut) up to the nut at the fit's origin.
pub(super) fn long_neck(pen: &mut Pen<'_>, f: &Fit, long: f64, paint: &Paint, head: bool) {
    let nk = Mask::poly(&f.all(&[(-6.5, 0.0), (6.5, 0.0), (8.5, long), (-8.5, long)]));
    if head {
        let hd = Mask::poly(&f.all(&smooth(
            &[
                (-6.0, 2.0),
                (6.0, 2.0),
                (10.0, -6.0),
                (9.0, -24.0),
                (12.0, -36.0),
                (9.0, -44.0),
                (0.0, -46.0),
                (-8.0, -40.0),
                (-8.0, -12.0),
            ],
            5,
        )));
        let mut pegs = Mask::default();
        for i in 0..6 {
            let q = f.p((-13.5, -6.0 - 6.4 * f64::from(i)));
            pegs = pegs.or(&Mask::ell(q, 3.4 * f.k, 3.0 * f.k));
        }
        pen.ink(&pegs, 2);
        pen.ink(&hd, 3);
        pen.put(&pegs, [236.0, 242.0, 250.0]);
        pen.put(&hd, paint.head[1]);
        pen.put(&hd.rim(-3, -3), paint.head[2]);
        pen.put(&hd.rim(1, 1), paint.head[0]);
    }
    pen.ink(&nk, 3);
    pen.put(&nk, [84.0, 48.0, 48.0]);
    pen.put(&nk.rim(2, 0), [126.0, 82.0, 70.0]);
    pen.put(&nk.rim(-3, 0), [52.0, 28.0, 38.0]);
    let mut y = 8.0;
    let mut n = 0;
    while y < long - 2.0 {
        let fret = Mask::line(&[f.p((-9.0, y)), f.p((9.0, y))], 1.3).and(&nk);
        pen.put(&fret, [206.0, 204.0, 216.0]);
        if matches!(n, 2 | 4 | 6 | 8 | 11) {
            pen.put(&Mask::ell(f.p((0.0, y + 4.6)), 2.2 * f.k, 2.2 * f.k), NEON);
        }
        y += 9.6;
        n += 1;
    }
    for x in [-5.0, -3.0, -1.0, 1.0, 3.0, 5.0] {
        let m = Mask::line(&[f.p((0.95 * x, -1.0)), f.p((1.1 * x, long))], 1.0).and(&nk);
        pen.glaze(&m, PALE, 0.8);
    }
}

/// The giant guitar in its fist; and its swing.
pub(super) fn guitar(s: &Scene<'_>, pen: &mut Pen<'_>, paint: &Paint) {
    let Some((q, b)) = s.st.split(s.t) else { return };
    let Some(h) = held(s, q, b) else { return };
    // the air it leaves behind it on its way down: one sickle, thin at its tail
    let from = (b - 0.17).max(smash::SMASH - 0.32);
    if b > smash::SMASH - 0.3 && b < smash::SMASH + 0.12 {
        const N: usize = 14;
        let along: Vec<(f64, P2, P2)> = (0..=N)
            .filter_map(|i| {
                let v = i as f64 / N as f64;
                let th = held(s, q, lerp(from, b, v))?.ang - PI / 2.0;
                let far = |r: f64| polar(h.fist, r * h.k, th, 1.0);
                Some((v, far(REACH + 54.0), far(REACH + 54.0 - 88.0 * v)))
            })
            .collect();
        let whole = |a: f64| -> Mask {
            let on: Vec<&(f64, P2, P2)> = along.iter().filter(|x| x.0 >= a).collect();
            let p: Vec<P2> = on.iter().map(|x| x.1).chain(on.iter().rev().map(|x| x.2)).collect();
            if p.len() < 3 { Mask::default() } else { Mask::poly(&p) }
        };
        pen.glaze(&whole(0.0), NEON, 0.55);
        pen.glaze(&whole(0.45), PALE, 0.5);
    }
    let edge = pen.edge;
    pen.edge = true;
    let f = Fit::at(h.fist).turned(h.ang).scaled(h.k);
    // (held near the nut: the headstock is below the fist, the body at the far end hangs the other way up)
    let down = f.turned(PI);
    let nut = Fit {
        o: f.p((0.0, 26.0)),
        ..down
    };
    long_neck(pen, &nut, REACH + 26.0 - 30.0, paint, true);
    body(
        pen,
        &Fit {
            o: f.p((0.0, -REACH)),
            ..down
        }
        .scaled(1.1),
        paint,
    );
    pen.edge = edge;
}

/// It breaks where it hits: the burst, the body going down into the gap, the neck up and away, planks.
pub(super) fn broken(s: &Scene<'_>, pen: &mut Pen<'_>, paint: &Paint) {
    let Some((q, b)) = s.st.split(s.t) else { return };
    let Some((t, _, over)) = q.smash else { return };
    let age = s.t - t;
    if !(0.0..0.75).contains(&age) {
        return;
    }
    let c = s.px(over, 0.3);
    if age < 0.14 {
        blast(
            pen,
            c,
            if age < 0.05 { 84.0 } else { 104.0 },
            31 + u64::from(age >= 0.05),
        );
    }
    if b > smash::SMASH + 0.32 {
        let u = age - 0.32 * s.beat;
        let edge = pen.edge;
        pen.edge = true;
        let side = if s.me_px().0 >= c.0 { -1.0 } else { 1.0 };
        let small = 1.0 - ss(0.1, 0.6, u);
        if small > 0.05 {
            body(
                pen,
                &Fit::at((c.0 + side * (24.0 + 40.0 * u), c.1 + 16.0 - 60.0 * u + 260.0 * u * u))
                    .turned(PI + side * 3.5 * u)
                    .scaled(1.1 * small),
                paint,
            );
        }
        let fly = 1.0 - ss(0.25, 0.6, u);
        if fly > 0.05 {
            long_neck(
                pen,
                &Fit::at((c.0 - side * (10.0 + 190.0 * u), c.1 - 50.0 - 330.0 * u + 520.0 * u * u))
                    .turned(PI + side * (1.2 - 9.0 * u))
                    .scaled(fly),
                100.0,
                paint,
                true,
            );
        }
        pen.edge = edge;
    }
    let mut dice = Dice::new(88);
    for i in 0..12 {
        let a = PI * 2.0 * (i as f64 + dice.from(0.1, 0.9)) / 12.0;
        let v = dice.from(170.0, 300.0);
        let (spin, l, w) = (dice.from(-9.0, 9.0), dice.from(12.0, 20.0), dice.from(5.0, 9.0));
        let far = 40.0 + v * age / (1.0 + 2.0 * age);
        let p = polar(c, far, a, FLAT);
        let k = 1.0 - ss(0.45, 0.75, age);
        let o = (p.0, p.1 + 150.0 * age * age);
        if i % 3 == 0 {
            plank(pen, o, a + spin * age, l * k, w * k, i);
        } else if l * k > 2.0 {
            let f = Fit::at(o).turned(a + spin * age).scaled(k);
            let m = Mask::poly(&f.all(&[
                (-l / 2.0, -w / 2.0),
                (l / 2.0, -w / 4.0),
                (l / 2.6, w / 2.0),
                (-l / 2.0, w / 3.0),
            ]));
            pen.ink(&m, 1);
            pen.put(&m, WOOD[i % 3]);
        }
    }
}

// ------------------------------------------------------------------ the dark

/// Which of the four lamps lights this pixel: the posts in the order they come back.
fn post_of(mid: P2, x: f64, y: f64) -> usize {
    let (dx, dy) = (x - mid.0, (y - mid.1) * 1.1);
    if dx.abs() > dy.abs() {
        if dx < 0.0 { 0 } else { 2 }
    } else if dy < 0.0 {
        1
    } else {
        3
    }
}

/// Every lamp out, and three hard rings of light from what it holds. `lit`: the pixels that are their own light. `edge`: the
/// floor is nearly black.
pub(super) fn dark(s: &Scene<'_>, img: &mut Pic, lit: &[bool], edge: bool) {
    let Some((q, b)) = s.st.split(s.t) else { return };
    if b >= smash::LAMPS[3] + 0.2 {
        return;
    }
    let ring = Ring::of(s);
    let mid = lerp_p(ring.l, ring.r, 0.5);
    let lamps: [f64; 4] = std::array::from_fn(|i| smash::lit(b, i));
    // where the light is, and how far it goes
    let (c, r) = if let Some((t, _, over)) = q.smash {
        let c = s.px(over, 0.0);
        let hit = |t: f64, k: f64| k * dmath::exp(-(s.t - t).max(0.0) / 0.14) * f64::from(u8::from(s.t >= t));
        let mut r = 84.0 + hit(t, 170.0);
        for (i, t) in q.strings.iter().enumerate() {
            r += hit(*t, 24.0 + 7.0 * i as f64) + 6.0 * f64::from(u8::from(s.t >= *t));
        }
        if b >= smash::HUSH {
            r = 62.0;
        }
        if let Some((t, _)) = q.clap {
            r = 90.0 + hit(t, 260.0);
        }
        (c, r)
    } else if let Some(h) = held(s, q, b) {
        let body = polar(h.fist, 0.62 * REACH * h.k, h.ang - PI / 2.0, 1.0);
        ((body.0, body.1 + 34.0 * h.k), 34.0 + 50.0 * h.k)
    } else {
        (s.px(s.me, 0.0), 34.0 * ss(0.0, 0.4, b))
    };
    let steps = [r, 1.45 * r, 1.88 * r];
    // the gap: nothing hangs in it
    let gap = {
        let (jag, (up, down)) = (ring.jag(), halves(s));
        let thick = PLANK * ring.k * open(s).min(1.0);
        let torn = open(s) > 0.0;
        move |x: f64, y: f64| {
            let e = edge_at(&jag, x);
            torn && y > e - up + thick && y < e + down
        }
    };
    for y in 0..H {
        for x in 0..W {
            let i = y * W + x;
            if lit[i] {
                continue;
            }
            let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
            let lamp = lamps[post_of(mid, fx, fy)];
            if lamp >= 0.999 {
                continue;
            }
            let out = (1.0 - lamp) / 0.8;
            let mut k: V3 = DARKNESS.map(|d| 1.0 - (1.0 - d) * out);
            let d = dmath::hypot(fx - c.0, (fy - c.1) / FLAT);
            // (a checkerboard a pixel wide between two steps)
            let near = |r: f64| d < r || d < r + 2.5 && (x + y) % 2 == 0;
            let step = steps.iter().position(|&r| near(r));
            let pool = step.is_some();
            let mut haze = [0.0; 3];
            if let Some(j) = step {
                if edge && !gap(fx, fy) {
                    haze = HAZE[j].map(|h| h * out.min(1.0));
                }
                for (k, p) in k.iter_mut().zip(POOLS[j]) {
                    *k = k.max(p);
                }
            }
            let px = img.at(i);
            // (its light is green, whatever it falls on)
            let grey = 0.30 * px[0] + 0.55 * px[1] + 0.15 * px[2];
            let g = if pool { 0.42 * out.min(1.0) } else { 0.0 };
            img.set(
                i,
                std::array::from_fn(|j| lerp(px[j], grey * GLOW[j], g) * k[j] + haze[j]),
            );
        }
    }
}
