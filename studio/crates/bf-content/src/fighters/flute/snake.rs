//! FLUTE's second form: the snakes themselves. A snake here is a body with weight: loops of it lie round the
//! basket's mouth, the front rises in a curve and leans toward the enemy, it sways from the floor up, pulls its
//! head back and spreads its hood before a strike, goes out straight and thin, and comes back with a wobble. Off
//! its basket it lies on the floor along the path it took and lifts only its front.
//!
//! [`pose`] makes the body for one moment; `form2_crystal.rs` paints it, cut into crystal facets. [`Kind`] is what
//! differs between a cobra and the king (`form2.rs`).

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::scene::to_world;

type W2 = [f64; 2];

/// What one kind of snake is like.
#[derive(Clone, Copy, Debug)]
pub(super) struct Kind {
    /// Half the body's width at its thickest, in ring units, for a snake of size 1.
    pub thick: f64,
    /// How high it holds its head.
    pub tall: f64,
    /// Half the open hood's width, and how open it is at rest (0 to 1).
    pub hood: f64,
    pub hood_idle: f64,
    /// How far it sways, and over how many beats.
    pub sway: f64,
    pub sway_beats: f64,
    /// Loops of body round the basket's mouth.
    pub coils: f64,
    pub dorsal: V3,
    pub band: V3,
    /// How much of the body is band.
    pub band_frac: f64,
    pub eye: V3,
    /// The hood's edge, when it has one of its own.
    pub rim: Option<V3>,
}

/// The charmed cobra: a slim hooded snake in the Flute's steel blue with dark bands and mint eyes.
pub(super) fn cobra() -> Kind {
    Kind {
        thick: 0.082,
        tall: 1.16,
        hood: 0.31,
        hood_idle: 0.6,
        sway: 0.2,
        sway_beats: 2.0,
        coils: 1.0,
        dorsal: [186.0, 198.0, 224.0],
        band: [66.0, 72.0, 118.0],
        band_frac: 0.38,
        eye: [120.0, 255.0, 220.0],
        rim: None,
    }
}

/// What a snake is doing at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct In<'a> {
    /// Where it is: its basket, or itself on the open floor.
    pub at: W2,
    /// The height its body leaves from, and the basket mouth's radius (0 on the open floor).
    pub y0: f64,
    pub rim: f64,
    /// The way it faces.
    pub aim: f64,
    pub t: f64,
    pub beat: f64,
    pub seed: f64,
    /// How far it has come up, 0 to 1.
    pub rise: f64,
    /// How far it has reared for a strike, 0 to 1.
    pub rear: f64,
    /// A strike: how far out it is (0 to 1), whether it is on its way out, and where it ends (x, z, height).
    pub out: f64,
    pub going: bool,
    pub tgt: [f64; 3],
    /// Seconds since its last strike was over.
    pub since: f64,
    pub size: f64,
    /// The floor it crossed to get here, nearest first.
    pub trail: &'a [W2],
    /// How fast it is going over the floor, 0 to 1.
    pub moving: f64,
}

/// A snake, posed.
#[derive(Clone, Debug)]
pub(super) struct Snake {
    /// The body, tail to head, and half its width at each point.
    pub pts: Vec<V3>,
    pub hw: Vec<f64>,
    /// Where the neck begins.
    pub neck: usize,
    pub head: V3,
    /// The tip of its nose.
    pub tip: V3,
    /// Half the hood's width now, in ring units.
    pub hood: f64,
    /// How open its mouth is, 0 to 1.
    pub jaw: f64,
    pub tongue: bool,
    /// It faces along this, in the ring's frame.
    pub face: W2,
    pub size: f64,
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a).max(1e-9)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn mix3(a: [f64; 3], b: [f64; 3], k: f64) -> [f64; 3] {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

/// The snake's body for one moment.
pub(super) fn pose(k: &Kind, i: &In<'_>) -> Snake {
    let s = i.size;
    let d = [dmath::cos(i.aim), dmath::sin(i.aim)];
    let sd = [-d[1], d[0]];
    let e = i.rise.clamp(0.0, 1.0);
    let floor = i.rim <= 0.0;
    // points as (x, z, height), tail to head
    let mut b: Vec<[f64; 3]> = Vec::new();
    if floor {
        // lying along the way it came, weaving; what the path cannot hold is wound up at its end
        let len = 1.25 * s;
        let step = 0.06 * s;
        let mut path: Vec<W2> = vec![i.at];
        path.extend_from_slice(i.trail);
        let mut cum = vec![0.0];
        for j in 1..path.len() {
            cum.push(cum[j - 1] + dmath::hypot(path[j][0] - path[j - 1][0], path[j][1] - path[j - 1][1]));
        }
        let path_len = cum[cum.len() - 1];
        let mut lay: Vec<[f64; 3]> = Vec::new();
        let mut dir = [-d[0], -d[1]];
        let mut seg = 0usize;
        for q in 1..=(len / step) as usize {
            let a = q as f64 * step;
            if a <= path_len {
                while seg + 2 < path.len() && cum[seg + 1] < a {
                    seg += 1;
                }
                let (p0, p1) = (path[seg], path[seg + 1]);
                let l = (cum[seg + 1] - cum[seg]).max(1e-9);
                let u = ((a - cum[seg]) / l).clamp(0.0, 1.0);
                if l > 1e-6 {
                    dir = [(p1[0] - p0[0]) / l, (p1[1] - p0[1]) / l];
                }
                let wave = 0.075
                    * s
                    * (0.3 + 0.7 * i.moving)
                    * dmath::sin(7.0 * a / s - 11.0 * i.t)
                    * (a / (0.3 * s)).min(1.0);
                lay.push([
                    p0[0] + (p1[0] - p0[0]) * u - dir[1] * wave,
                    p0[1] + (p1[1] - p0[1]) * u + dir[0] * wave,
                    0.035,
                ]);
            } else {
                // the path ran out: the rest of it is wound up in a coil
                let end = path[path.len() - 1];
                let rc = 0.19 * s;
                let c = [end[0] - dir[1] * rc, end[1] + dir[0] * rc];
                let th = (a - path_len) / rc;
                let r = rc * (1.0 - 0.1 * th / TAU).max(0.45);
                let a0 = dmath::atan2(end[1] - c[1], end[0] - c[0]);
                lay.push([c[0] + r * dmath::cos(a0 + th), c[1] + r * dmath::sin(a0 + th), 0.035]);
            }
        }
        lay.reverse();
        b.extend(lay);
    } else {
        // loops of body round the basket's mouth, the outer one hanging over the rim
        let turns = k.coils;
        let n = (13.0 * turns) as usize;
        let spin = i.seed * 1.3 + 0.2 * dmath::sin(i.t * 0.9 + i.seed) - 1.6 * i.out;
        let shown = (e * 2.5).min(1.0);
        for j in 0..n {
            let v = j as f64 / n as f64;
            let ang = spin + v * TAU * turns;
            let outer = if turns > 1.5 { 1.0 - smooth(0.38, 0.6, v) } else { 0.0 };
            let r = i.rim * (0.80 + 0.36 * outer) * (1.0 - 0.85 * smooth(0.78, 1.0, v)) * shown;
            let y = i.y0 + 0.015 - 0.13 * s * outer - (1.0 - shown) * 0.12;
            b.push([i.at[0] + r * dmath::cos(ang), i.at[1] + r * dmath::sin(ang), y]);
        }
    }
    let low = b.len();
    // the part that stands: an S that leans to the enemy, sways from the bottom up, and is pulled back to strike
    let up = if floor {
        (1.0 - i.moving) * (0.5 + 0.5 * i.rear)
    } else {
        1.0
    };
    let droop = 0.9 * dmath::exp(-1.7 * i.since.max(0.0));
    let h = k.tall * s * e * (1.0 + 0.16 * i.rear) * (if floor { 0.16 + 0.6 * up } else { 1.0 }) * (1.0 - 0.24 * droop);
    let back = (0.11 + 0.2 * i.rear) * s * e;
    let lean = (0.22 - 0.52 * i.rear + 0.1 * droop) * s * e;
    // FC5: every cobra sways in step, to the beat (its head at the end of each sway as the beat lands)
    let ph = TAU * i.t / (k.sway_beats * i.beat).max(1e-6) + 0.5 * PI + 1.4;
    let bk = smooth(0.0, 1.0, i.out);
    let start = [i.at[0], i.at[1], i.y0];
    let n = 16;
    let riser = |u: f64| -> [f64; 3] {
        let sw = dmath::sin(ph - 1.4 * u);
        let cork = (1.0 - e) * 0.13 * s * (u * 3.0).min(1.0);
        let lat = k.sway * s * e * dmath::pow(u, 1.3) * sw * (1.0 - 0.75 * i.rear) * (0.35 + 0.65 * up)
            + 0.02 * s * i.rear * dmath::sin(i.t * 46.0 + i.seed) * u
            + 0.15 * s * dmath::exp(-4.5 * i.since.max(0.0)) * dmath::sin(21.0 * i.since - 3.0 * u) * u
            + cork * dmath::sin(9.0 * u - 13.0 * e);
        let fw = -back * dmath::sin(PI * u) + lean * u * u + cork * dmath::cos(9.0 * u - 13.0 * e);
        [
            start[0] + d[0] * fw + sd[0] * lat,
            start[1] + d[1] * fw + sd[1] * lat,
            start[2] + h * dmath::pow(u, 0.9),
        ]
    };
    let lunge = |u: f64, kk: f64| -> [f64; 3] {
        let q = mix3(start, i.tgt, u);
        let whip = 0.05 * s * dmath::sin(TAU * u - i.t * 50.0) * (1.0 - kk) * u;
        [
            q[0] + sd[0] * whip,
            q[1] + sd[1] * whip,
            q[2] + 0.2 * s * dmath::sin(PI * u) * (1.0 - kk),
        ]
    };
    let at_u = |u: f64, kk: f64| mix3(riser(u), lunge(u, kk), kk);
    for j in 1..=n {
        b.push(at_u(f64::from(j) / f64::from(n), bk));
    }
    let m = b.len();
    let head = b[m - 1];
    // the way the head points: level and at the enemy, along the body when it strikes
    let prev = b[m - 2];
    let along = [head[0] - prev[0], head[1] - prev[1], head[2] - prev[2]];
    let al = (along[0] * along[0] + along[1] * along[1] + along[2] * along[2])
        .sqrt()
        .max(1e-9);
    let level = [d[0], d[1], -0.12];
    let f3 = mix3(level, [along[0] / al, along[1] / al, along[2] / al], bk);
    let fl = (f3[0] * f3[0] + f3[1] * f3[1] + f3[2] * f3[2]).sqrt().max(1e-9);
    let hl = 0.21 * s * (0.5 + 0.5 * e);
    let tip = [
        head[0] + f3[0] / fl * hl,
        head[1] + f3[1] / fl * hl,
        head[2] + f3[2] / fl * hl,
    ];
    let hw: Vec<f64> = (0..m)
        .map(|j| {
            let v = j as f64 / (m - 1) as f64;
            k.thick
                * s
                * (0.3 + 0.7 * smooth(0.0, 0.22, v))
                * (1.0 - 0.28 * smooth(0.9, 1.0, v))
                * (1.0 - 0.3 * bk)
                * (0.55 + 0.45 * e)
        })
        .collect();
    let jaw = if i.out > 0.0 {
        if i.going {
            (i.out * 3.0).min(1.0)
        } else {
            (i.out * 1.5).min(1.0)
        }
    } else {
        smooth(0.7, 1.0, i.rear)
    };
    Snake {
        pts: b.iter().map(|q| to_world(q[0], q[1], q[2])).collect(),
        hw,
        neck: low + (0.66 * f64::from(n)) as usize,
        head: to_world(head[0], head[1], head[2]),
        tip: to_world(tip[0], tip[1], tip[2]),
        hood: k.hood
            * s
            * e
            * (k.hood_idle + (1.0 - k.hood_idle) * i.rear.max(if floor { 0.0 } else { 0.25 * droop }))
            * (1.0 - 0.75 * bk),
        jaw,
        tongue: jaw < 0.1 && e > 0.8 && (i.t * 0.9 + i.seed * 0.37).rem_euclid(1.0) < 0.17,
        face: d,
        size: s * (0.5 + 0.5 * e),
    }
}
