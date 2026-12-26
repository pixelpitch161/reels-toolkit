//! DISTORTION: a stomp box as big as a wardrobe comes down on the enemy, one tread on its switch, and what was a ball is a
//! cube. The cube is tipped over, edge by edge, into the ropes. Whoever is not in the box saves himself all of it: then the
//! Electric looks underneath, and is a cube itself.

use bf_core::dmath;
use bf_core::thunder::{cube, ease};
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::scene::R_BALL as R;

use super::art::{floor_cracks, plank, star};
use super::ink::{Fit, INK, LIP, Mask, NEON, P2, PALE, Pen, WHITE, lerp, mix, pop, spring, sprite, ss};
use super::man;
use super::scene::{Ball, Scene, U2, add, dot, mix2};
use super::story::{Square, W2};
use super::wait::thud;

/// From the middle of the box's place on the floor down to its front edge (pixels).
const FRONT: f64 = 28.0;
/// Where the switch is, and the middle of the ball that stands on it, above that edge.
const SWITCH: f64 = 70.0;
const STANDS: f64 = 100.0;
/// How long the box falls (beats), and from how high.
const FALLS: f64 = 0.45;
const HIGH: f64 = 420.0;
/// The cube's edge as it is drawn, for one as the fight has it; a unit up, for one across.
const GROWN: f64 = 1.2;
const TALL: f64 = 0.80;
/// A face of the cube is so many pixels wide in its own picture.
const FACE: usize = 48;

type M3 = [[f64; 3]; 3];

fn times(a: &M3, b: &M3) -> M3 {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
}

fn turned(a: &M3, v: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| (0..3).map(|k| a[i][k] * v[k]).sum())
}

/// Tipped by `a` radians the way `w` (ring frame; up is the third).
fn tip(w: W2, a: f64) -> M3 {
    let (c, s) = (dmath::cos(a), dmath::sin(a));
    // about the level line across `w`: what stands up goes over towards `w`
    let n = [-w[1], w[0]];
    [
        [w[0] * w[0] * c + n[0] * n[0], w[0] * w[1] * c + n[0] * n[1], w[0] * s],
        [w[1] * w[0] * c + n[1] * n[0], w[1] * w[1] * c + n[1] * n[1], w[1] * s],
        [-w[0] * s, -w[1] * s, c],
    ]
}

const LEVEL: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// How a cube stands: its middle on the floor, its edge, how it is turned, how high it is off the floor (pixels).
struct Stands {
    p: W2,
    e: f64,
    turn: M3,
    up: f64,
}

/// One face of a cube: the ball made square. Its health ring, with what is lost of it, ink, glass with a shine, the
/// instrument.
fn face(s: &Scene<'_>, kk: usize) -> Img<f32> {
    let n = FACE;
    let col = s.p.col[kk];
    let hp = (s.p.hp_at(kk, s.t) / 100.0).clamp(0.0, 1.0);
    let glass = mix(col, WHITE, 0.72).map(|v| v * 0.95);
    let mut out: Img<f32> = Img::new(n, n, 3);
    let last = n - 1;
    for y in 0..n {
        for x in 0..n {
            let rim = x.min(y).min(last - x).min(last - y);
            let c = if rim < 1 {
                INK
            } else if rim < 7 {
                // round the square from the middle of its top, as the ring goes round the ball
                let (u, v) = (x as f64 + 0.5 - n as f64 / 2.0, y as f64 + 0.5 - n as f64 / 2.0);
                let h = n as f64 / 2.0;
                let along = if v.abs() >= u.abs() && v < 0.0 {
                    if u >= 0.0 { u / h } else { 8.0 + u / h }
                } else if u.abs() >= v.abs() && u > 0.0 {
                    2.0 + v / h
                } else if v.abs() >= u.abs() {
                    4.0 - u / h
                } else {
                    6.0 - v / h
                } / 8.0;
                if along <= hp { col } else { col.map(|v| v * 0.3) }
            } else if rim < 9 {
                INK
            } else {
                let d = x + y;
                let shine = rim >= 11 && ((26..32).contains(&d) || (35..37).contains(&d));
                if shine {
                    WHITE
                } else if x > last - 13 || y > last - 13 {
                    glass.map(|v| v * 0.86)
                } else {
                    glass
                }
            };
            out.px_mut(x, y).copy_from_slice(&c.map(|v| v as f32));
        }
    }
    let r = 17.0;
    let ins = s.p.sprite(kk, r, 0.0, 0.0);
    let (ox, oy) = ((n as i64 - ins.w as i64) / 2, (n as i64 - ins.h as i64) / 2);
    let on = |x: i64, y: i64| {
        let (u, v) = (x - ox, y - oy);
        (u >= 0 && v >= 0 && u < ins.w as i64 && v < ins.h as i64)
            .then(|| ins.px(u as usize, v as usize))
            .filter(|q| q[3] > 127)
    };
    for y in 9..n as i64 - 9 {
        for x in 9..n as i64 - 9 {
            if let Some(q) = on(x, y) {
                out.px_mut(x as usize, y as usize).copy_from_slice(&[
                    f32::from(q[0]),
                    f32::from(q[1]),
                    f32::from(q[2]),
                ]);
            } else if [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|d| on(x + d.0, y + d.1).is_some())
            {
                out.px_mut(x as usize, y as usize)
                    .copy_from_slice(&INK.map(|v| v as f32));
            }
        }
    }
    out
}

/// The cube's six faces: the way each looks, and the way its picture's top edge and left edge run.
const FACES: [([f64; 3], [f64; 3], [f64; 3]); 6] = [
    ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ([0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
    ([1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]),
    ([-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]),
    ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
    ([0.0, -1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
];

/// The cube. Gives the pixel of the middle of its top, and of its foot nearest to us.
fn solid(s: &Scene<'_>, pen: &mut Pen<'_>, q: &Stands, tex: &Img<f32>) -> (P2, P2) {
    let h = q.e * GROWN / 2.0;
    let k = super::ink::ppu(s.cam, q.p, 0.0);
    // (standing on the floor however it is turned)
    let low = (0..8)
        .map(|i| {
            let v = [0, 1, 2].map(|c| if i >> c & 1 == 1 { h } else { -h });
            turned(&q.turn, v)[2]
        })
        .fold(f64::MAX, f64::min);
    let at = |v: [f64; 3]| -> P2 {
        let v = turned(&q.turn, v);
        let f = s.px(add(q.p, [v[0], v[1]]), 0.0);
        (f.0, f.1 - (v[2] - low) * k * TALL - q.up)
    };
    let sides: Vec<([P2; 4], f64, [f64; 3])> = FACES
        .iter()
        .map(|(n, u, v)| {
            let c = |a: f64, b: f64| -> P2 { at(std::array::from_fn(|i| h * (n[i] + a * u[i] + b * v[i]))) };
            let four = [c(-1.0, -1.0), c(1.0, -1.0), c(1.0, 1.0), c(-1.0, 1.0)];
            let (a, b, d) = (four[0], four[1], four[3]);
            let area = (b.0 - a.0) * (d.1 - a.1) - (b.1 - a.1) * (d.0 - a.0);
            (four, area, turned(&q.turn, *n))
        })
        .filter(|f| f.1 > 1.0)
        .collect();
    let all: Vec<Vec<P2>> = sides.iter().map(|f| f.0.to_vec()).collect();
    pen.ink(&Mask::polys(&all, 0.4), 2);
    for (f, area, n) in &sides {
        let across = dot([n[0], n[1]], U2);
        let light = (0.68 + 0.38 * n[2].max(0.0) - 0.17 * across).clamp(0.5, 1.08);
        let (a, b, d) = (f[0], f[1], f[3]);
        let (ux, uy, vx, vy) = (b.0 - a.0, b.1 - a.1, d.0 - a.0, d.1 - a.1);
        Mask::poly(f).each(|x, y| {
            let (dx, dy) = (x as f64 + 0.5 - a.0, y as f64 + 0.5 - a.1);
            let u = (dx * vy - dy * vx) / area;
            let v = (dy * ux - dx * uy) / area;
            let i = |w: f64| ((w * FACE as f64) as i64).clamp(0, FACE as i64 - 1) as usize;
            let c = tex.px(i(u), i(v));
            pen.dot(x, y, std::array::from_fn(|i| (f64::from(c[i]) * light).min(255.0)), 1.0);
        });
    }
    let top = s.px(q.p, 0.0);
    (
        (top.0, top.1 - q.e * GROWN * k * TALL - q.up),
        (top.0, top.1 + q.e * GROWN * 0.707 * k * 0.86 - q.up),
    )
}

/// Its shadow.
fn shade(s: &Scene<'_>, pen: &mut Pen<'_>, p: W2, e: f64, k: f64) {
    let h = e * GROWN * 0.56;
    let four: Vec<P2> = [[-h, -h], [h, -h], [h, h], [-h, h]]
        .iter()
        .map(|d| {
            let q = s.px(add(p, *d), 0.0);
            (q.0 + 5.0, q.1 + 4.0)
        })
        .collect();
    pen.mul(&Mask::poly(&four), [k, k * 0.94, k * 1.08]);
}

/// How the enemy's cube stands `b` beats into the move.
fn foe_stands(q: &Square, b: f64) -> Option<Stands> {
    let plan = q.plan?;
    let at = plan.at(b);
    let mut turn = LEVEL;
    for i in 1..=at.edges {
        turn = times(
            &tip(
                if i == 1 { plan.first } else { plan.shove },
                std::f64::consts::FRAC_PI_2,
            ),
            &turn,
        );
    }
    if at.tilt.abs() > 1e-6 {
        turn = times(&tip(at.way, at.tilt), &turn);
    }
    Some(Stands {
        p: at.p,
        e: plan.edge,
        turn,
        up: 0.0,
    })
}

/// How the Electric's own cube stands.
fn my_stands(s: &Scene<'_>, q: &Square, b: f64) -> Stands {
    let way: W2 = if q.c[0] > 0.0 { [-1.0, 0.0] } else { [1.0, 0.0] };
    let mut turn = LEVEL;
    for at in cube::WHUMPS {
        let v = ((b - at + cube::FALL) / cube::FALL).clamp(0.0, 1.0);
        turn = times(&tip(way, std::f64::consts::FRAC_PI_2 * v * v), &turn);
    }
    Stands {
        p: s.me,
        e: 1.2,
        turn,
        up: 0.0,
    }
}

/// Whether the Electric is a cube.
pub(super) fn i_am_square(s: &Scene<'_>) -> bool {
    s.st.square(s.t)
        .is_some_and(|(q, b)| q.itself.is_some_and(|t| t <= s.t) && b < cube::ROUND)
}

/// The Electric's own ball in it: up on the box; gone while it is a cube.
pub(super) fn me(s: &Scene<'_>, mut ball: Ball) -> Ball {
    if i_am_square(s) {
        return Ball::gone();
    }
    let Some((q, b)) = s.st.square(s.t) else { return ball };
    if !q.clank.is_some_and(|c| c.1) {
        return ball;
    }
    let on = if b < cube::ON {
        ease((b - cube::HOP) / (cube::ON - cube::HOP), 0.0, 0.8)
    } else if b < cube::OFF {
        1.0
    } else {
        let hop = ((b - cube::OFF) / 0.75).clamp(0.0, 1.0);
        1.0 - hop * hop
    };
    // (what the fight calls the top of the box is a third of how tall it is drawn)
    ball.off.1 += (STANDS - FRONT - R * 18.0 - 24.0) * on;
    if (cube::CLICK..cube::CLICK + 0.3).contains(&b) {
        ball.off.1 -= 4.0;
    }
    ball.near = ball.near.max(1.6 * on);
    ball
}

/// Whether the box hides a fighter: it is under it, or behind it.
pub(super) fn covers(s: &Scene<'_>, kk: usize) -> bool {
    let Some((q, b)) = s.st.square(s.t) else { return false };
    let Some(at) = box_at(s, q, b) else { return false };
    let c = if kk == s.k { s.me_px() } else { s.foe_px() };
    let p = if kk == s.k { s.me } else { s.foe };
    let inside = (c.0 - at.foot.0).abs() < 42.0 && (at.foot.1 - 92.0..at.foot.1 - 6.0).contains(&c.1);
    inside && s.deep(p, R) > s.deep(q.c, R) - 0.12 && !(kk == s.k && q.clank.is_some_and(|c| c.1) && b > cube::HOP)
}

/// How deep the box stands.
pub(super) fn deep(s: &Scene<'_>) -> Option<f64> {
    let (q, _) = s.st.square(s.t)?;
    Some(s.deep(q.c, R) - 0.12)
}

/// How deep the cube stands: the enemy's, or its own.
pub(super) fn cube_deep(s: &Scene<'_>) -> Option<f64> {
    let (q, b) = s.st.square(s.t)?;
    let p = if i_am_square(s) { s.me } else { foe_stands(q, b)?.p };
    Some(s.deep(p, R))
}

// ------------------------------------------------------------------ on the floor

/// Its shadow running after the enemy, the marks it leaves.
pub(super) fn floor(s: &Scene<'_>, pen: &mut Pen<'_>) {
    for q in s.st.squares.iter().filter(|q| q.t0 <= s.t) {
        let b = s.st.b(s.t, q.t0);
        // the dents of its edges
        for (i, (t, p, _)) in q.edges.iter().enumerate() {
            let age = s.st.b(s.t, *t);
            if (0.0..14.0).contains(&age) {
                let k = lerp(0.68, 1.0, ss(9.0, 14.0, age));
                dent(s, pen, *p, q.plan.map_or(1.2, |p| p.edge), k);
                if age < 0.5 {
                    thud(pen, s.px(*p, 0.0), age * s.beat, 1.0, i as u64 + 3);
                }
            }
        }
        if let Some((t, _)) = q.clank {
            let age = s.st.b(s.t, t);
            if (0.0..12.0).contains(&age) {
                pen.a = 1.0 - ss(8.0, 12.0, age);
                floor_cracks(pen, s.px(q.c, 0.0), 52.0, 40 + q.t0 as u64);
                pen.a = 1.0;
            }
        }
        if s.t >= q.end || b >= cube::CLANK {
            continue;
        }
        // before it is there: its place, square, after the enemy until it locks
        let u = ss(0.0, cube::CLANK, b);
        let at = if b < cube::LOCK {
            mix2(s.foe, q.c, ss(0.0, cube::LOCK, b))
        } else {
            q.c
        };
        let c = s.px(at, 0.0);
        let (w, h) = (lerp(66.0, 46.0, u), lerp(42.0, 29.0, u));
        let k = lerp(0.8, 0.42, u);
        let place = Mask::poly(&[
            (c.0 - w, c.1 - h),
            (c.0 + w, c.1 - h),
            (c.0 + w, c.1 + h),
            (c.0 - w, c.1 + h),
        ]);
        if pen.edge {
            // no shadow can be seen on a nearly black floor: the place is lit there
            pen.glaze(&place, LIP, lerp(0.38, 0.62, u));
        } else {
            pen.mul(&place, [k, k * 0.94, k * 1.05]);
        }
        let locked = b >= cube::LOCK;
        let long = if locked { 16.0 } else { 11.0 };
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let o = (c.0 + x * w, c.1 + y * h);
            let m = Mask::line(&[(o.0 - x * long, o.1), o, (o.0, o.1 - y * long)], 3.0);
            pen.ink(&m, 1);
            pen.put(&m, if locked { PALE } else { NEON });
        }
    }
}

/// A square dent in the canvas.
fn dent(s: &Scene<'_>, pen: &mut Pen<'_>, p: W2, e: f64, k: f64) {
    let h = e * GROWN / 2.0;
    let four: Vec<P2> = [[-h, -h], [h, -h], [h, h], [-h, h]]
        .iter()
        .map(|d| s.px(add(p, *d), 0.0))
        .collect();
    let m = Mask::poly(&four);
    if pen.edge {
        // a nearly black floor has no light left to take away: a lit lip round it, as round the cracks
        pen.glaze(&m.grow(1).minus(&m), LIP, (1.0 - k) / 0.32);
    }
    pen.mul(&m, [k, k * 0.95, (k * 1.05).min(1.0)]);
    let e = lerp(0.62, 1.0, (k - 0.68) / 0.32);
    pen.mul(&m.rim(0, 3), [e, e * 0.95, (e * 1.05).min(1.0)]);
}

// ------------------------------------------------------------------ the box

/// Where its front edge is on the picture, how far it is tipped and round which corner, and whether it is on.
struct Stood {
    foot: P2,
    tilt: f64,
    on: bool,
}

fn box_at(s: &Scene<'_>, q: &Square, b: f64) -> Option<Stood> {
    let c = s.px(q.c, 0.0);
    let foot = (c.0, c.1 + FRONT);
    let caught = q.clank.is_some_and(|c| c.1);
    let mut out = Stood {
        foot,
        tilt: 0.0,
        on: false,
    };
    if b < cube::CLANK {
        let u = ((b - cube::CLANK + FALLS) / FALLS).clamp(0.0, 1.0);
        out.foot.1 -= HIGH * (1.0 - u * u);
        return (u > 0.0).then_some(out);
    }
    // it bounces a little where it lands
    let hit = |t: f64| 5.0 * spring((b - t) * s.beat, 5.0, 9.0).abs() * f64::from(u8::from(b >= t));
    out.foot.1 -= hit(cube::CLANK);
    if caught {
        out.on = b >= cube::CLICK;
        if b >= cube::UP {
            let u = (b - cube::UP) / (cube::BARE - cube::UP);
            out.foot.1 -= HIGH * u * u;
        }
        return (b < cube::BARE).then_some(out);
    }
    if q.under.is_none() {
        return Some(out);
    }
    // one side of it goes up; it is under it; it comes down
    let up = ss(cube::TILTS - 0.35, cube::TILTS + 0.15, b);
    let falls = ((b - cube::ITSELF + 0.22) / 0.22).clamp(0.0, 1.0);
    out.tilt = 0.40 * up * (1.0 - falls * falls);
    if b >= cube::ITSELF {
        out.on = true;
        out.foot.1 -= hit(cube::ITSELF);
    }
    let off = cube::SQUARE - 0.42;
    if b >= off {
        let u = (b - off) / 0.42;
        out.foot.1 -= HIGH * u * u;
    }
    (b < cube::SQUARE).then_some(out)
}

/// The box.
pub(super) fn wardrobe(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some((q, b)) = s.st.square(s.t) else { return };
    let Some(at) = box_at(s, q, b) else { return };
    let side = if s.me_px().0 < at.foot.0 { 1.0 } else { -1.0 };
    let hinge = (at.foot.0 + side * 44.0, at.foot.1);
    let fit = Fit::at(hinge).turned(at.tilt * side);
    if at.tilt > 0.01 {
        // what is under it: nothing yet
        let near = fit.p((-side * 88.0, 0.0));
        let m = Mask::poly(&[
            hinge,
            near,
            (near.0, near.1 - 26.0 * (1.0 - at.tilt)),
            (at.foot.0 - side * 40.0, at.foot.1),
            (at.foot.0 - side * 44.0, at.foot.1 + 1.0),
        ]);
        pen.put(&m, [22.0, 20.0, 36.0]);
    } else if b < cube::CLANK || at.foot.1 < s.px(q.c, 0.0).1 {
        // falling, or going back up: the air it leaves
        for (x, l) in [(-38.0, 70.0), (-12.0, 110.0), (16.0, 90.0), (40.0, 60.0)] {
            let y = at.foot.1 + if b < cube::CLANK { -96.0 } else { 6.0 };
            let l = if b < cube::CLANK { -l } else { l * 0.6 };
            pen.glaze(
                &Mask::line(&[(at.foot.0 + x, y), (at.foot.0 + x, y + l)], 2.0),
                PALE,
                0.5,
            );
        }
    }
    let down = q.clank.is_some_and(|c| c.1) && (cube::CLICK..cube::CLICK + 0.45).contains(&b)
        || q.itself.is_some_and(|t| s.t >= t);
    let art = sprite(if at.on { "box_on" } else { "box_off" });
    art.draw_with(
        pen,
        &fit,
        (art.w as f64 / 2.0 + side * 44.0, art.h as f64 - 2.0),
        |_, _, c| Some(c),
    );
    let art = sprite(if down { "button_down" } else { "button_up" });
    let sw = Fit {
        o: fit.p((-side * 44.0, -SWITCH + 4.0)),
        ..fit
    };
    art.draw_with(pen, &sw, (art.w as f64 / 2.0, art.h as f64 - 6.0), |_, _, c| Some(c));
}

/// Something changes its shape in there: hard brackets on both sides, twice.
fn jolt(pen: &mut Pen<'_>, foot: P2, age: f64) {
    if !(0.0..0.5).contains(&age) {
        return;
    }
    let out = 10.0 * pop((age / 0.18).min(1.0));
    for side in [-1.0, 1.0] {
        for (k, col) in [(0.0, PALE), (1.0, NEON)] {
            if age > 0.28 + 0.12 * k {
                continue;
            }
            let x = foot.0 + side * (48.0 + out + k * 9.0);
            let m = Mask::line(
                &[
                    (x, foot.1 - 62.0 + k * 6.0),
                    (x + side * 5.0, foot.1 - 62.0 + k * 6.0),
                    (x + side * 5.0, foot.1 - 20.0 - k * 6.0),
                    (x, foot.1 - 20.0 - k * 6.0),
                ],
                2.6,
            );
            pen.ink(&m, 1);
            pen.put(&m, col);
        }
    }
}

// ------------------------------------------------------------------ the cube

/// The cube: the enemy, or the Electric itself with its glasses on.
pub(super) fn dice(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some((q, b)) = s.st.square(s.t) else { return };
    if i_am_square(s) {
        if b < cube::SQUARE - 0.42 {
            return;
        }
        let at = my_stands(s, q, b);
        shade(s, pen, at.p, at.e, 0.55);
        let me = man::stance(s);
        let k = s.size(s.me);
        let c = s.px(at.p, 0.0);
        // (it keeps its head: neck and glasses stay as they are while the rest goes over)
        man::neck(pen, (c.0, c.1 - 24.0), &me, k);
        let (_, foot) = solid(s, pen, &at, &face(s, s.k));
        man::glasses(pen, (c.0, c.1 - 14.0), 0.0, me.tilt, 0.0, false, k);
        number(s, pen, s.k, foot);
        return;
    }
    let Some(at) = foe_stands(q, b).filter(|_| b >= cube::UP - 0.1) else {
        return;
    };
    shade(s, pen, at.p, at.e, 0.55);
    let (_, foot) = solid(s, pen, &at, &face(s, 1 - s.k));
    number(s, pen, 1 - s.k, foot);
}

/// What it has left, where a ball has it.
fn number(s: &Scene<'_>, pen: &mut Pen<'_>, kk: usize, foot: P2) {
    let n = (s.p.hp_at(kk, s.t) * 10.0).ceil().max(0.0) as i64;
    let m = Mask::text(&n.to_string(), (foot.0, foot.1 - 7.0));
    pen.put(&m.boxed_in(3, 2), [18.0, 18.0, 30.0]);
    pen.put(&m, WHITE);
}

// ------------------------------------------------------------------ over it all

/// Dust, brackets, corners flying off.
pub(super) fn over(s: &Scene<'_>, pen: &mut Pen<'_>) {
    for q in s.st.squares.iter().filter(|q| q.t0 <= s.t) {
        let b = s.st.b(s.t, q.t0);
        if b > cube::END + 2.0 {
            continue;
        }
        let foot = {
            let c = s.px(q.c, 0.0);
            (c.0, c.1 + FRONT)
        };
        let live = s.t < q.end;
        if let Some((t, caught)) = q.clank {
            dust(pen, foot, s.t - t, q.t0 as u64);
            if caught && live {
                jolt(pen, foot, s.t - q.t0 - cube::CLICK * s.beat);
            }
        }
        if let Some(t) = q.itself {
            dust(pen, foot, s.t - t, q.t0 as u64 + 1);
            jolt(pen, foot, s.t - t);
        }
        for (t, p) in &q.whumps {
            let c = s.px(*p, 0.0);
            dust(pen, (c.0, c.1 + 18.0), s.t - t, 5);
        }
        let round = q.pop.map(|p| (p.0, p.1, 1 - s.k)).or(q.round.map(|r| (r.0, r.1, s.k)));
        if let Some((t, p, kk)) = round {
            corners(s, pen, s.px(p, R), s.t - t, kk);
        }
    }
}

/// Canvas dust, pushed out sideways.
fn dust(pen: &mut Pen<'_>, foot: P2, age: f64, seed: u64) {
    if !(0.0..0.4).contains(&age) {
        return;
    }
    let u = age / 0.4;
    let mut d = super::ink::Dice::new(seed ^ 0x51);
    for i in 0..8 {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let y = foot.1 - d.from(0.0, 34.0);
        let x = foot.0 + side * (48.0 + (1.0 - (1.0 - u) * (1.0 - u)) * d.from(14.0, 34.0));
        let r = d.from(4.0, 8.0) * (1.0 - u);
        if r < 1.0 {
            continue;
        }
        let m = Mask::ell((x, y - 8.0 * u), r, r * 0.75);
        pen.ink(&m, 1);
        pen.put(&m, [226.0, 220.0, 240.0]);
        pen.put(&m.rim(-1, -1), [172.0, 162.0, 204.0]);
    }
}

/// It is round again: the corners it no longer needs fly off.
fn corners(s: &Scene<'_>, pen: &mut Pen<'_>, c: P2, age: f64, kk: usize) {
    if !(0.0..0.6).contains(&age) {
        return;
    }
    let col: V3 = s.p.col[kk];
    if age < 0.1 {
        star(
            pen,
            c,
            58.0 * (0.7 + 3.0 * age),
            8,
            77,
            0.55,
            mix(col, WHITE, 0.3),
            WHITE,
        );
    }
    let u = age / 0.6;
    for (i, (x, y)) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() {
        let far = 30.0 + 74.0 * (1.0 - (1.0 - u) * (1.0 - u));
        let o = (c.0 + x * far, c.1 + y * far * 0.7 - 26.0 * u + 60.0 * u * u);
        let fit = Fit::at(o)
            .turned(x * y * 7.0 * age + std::f64::consts::FRAC_PI_2 * i as f64)
            .scaled(1.0 - 0.6 * u * u);
        let m = Mask::polys(
            &[fit.all(&[
                (-11.0, -11.0),
                (9.0, -11.0),
                (9.0, -4.0),
                (-4.0, -4.0),
                (-4.0, 9.0),
                (-11.0, 9.0),
            ])],
            0.45,
        );
        pen.ink(&m, 2);
        pen.put(&m, col);
        pen.put(&m.rim(1, 1), mix(col, WHITE, 0.55));
    }
    // and one plank of what did it
    if u < 0.8 {
        plank(pen, (c.0, c.1 - 34.0 - 50.0 * u + 70.0 * u * u), 5.0 * u, 15.0, 7.0, 1);
    }
}
