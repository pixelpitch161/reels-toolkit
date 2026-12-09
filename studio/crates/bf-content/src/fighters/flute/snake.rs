//! FLUTE's rework, the looks: the snakes themselves. A snake here is a body with weight: loops of it lie round the
//! basket's mouth, the front rises in a curve and leans toward the enemy, it sways from the floor up, pulls its
//! head back and spreads its hood before a strike, goes out straight and thin, and comes back with a wobble. Off
//! its basket it lies on the floor along the path it took and lifts only its front.
//!
//! [`pose`] makes the body for one moment and [`draw`] paints it as one tapered tube with an outline, bands, a
//! hood, a head with a jaw, eyes and a tongue. [`Kind`] is what differs between the three snakes of the page.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::pil;
use bf_picture::raster::Frame;
use bf_picture::scene::to_world;

type W2 = [f64; 2];
type P2 = (f64, f64);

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
    /// How far it sways, over how many beats, and whether it snaps from side to side.
    pub sway: f64,
    pub sway_beats: f64,
    pub snap: bool,
    /// Loops of body round the basket's mouth.
    pub coils: f64,
    pub dorsal: V3,
    pub band: V3,
    /// A band every so much body, and how much of that is band.
    pub band_every: f64,
    pub band_frac: f64,
    pub belly: V3,
    pub mark: V3,
    pub eye: V3,
    /// The hood's edge, when it has one of its own.
    pub rim: Option<V3>,
    pub hi: V3,
    pub ink: V3,
}

const INK: V3 = [12.0, 8.0, 22.0];
const MOUTH: V3 = [226.0, 52.0, 84.0];
const FANG: V3 = [255.0, 252.0, 244.0];
const HOT: V3 = [255.0, 70.0, 80.0];

/// The page's snakes: 1 the charmed cobra, 2 the heavyweight, 3 quicksilver.
pub(super) fn kind(n: i64) -> Kind {
    match n {
        2 => Kind {
            thick: 0.118,
            tall: 0.98,
            hood: 0.36,
            hood_idle: 0.7,
            sway: 0.06,
            sway_beats: 4.0,
            snap: false,
            coils: 2.0,
            dorsal: [124.0, 134.0, 170.0],
            band: [50.0, 52.0, 92.0],
            band_every: 0.30,
            band_frac: 0.42,
            belly: [236.0, 232.0, 214.0],
            mark: [44.0, 38.0, 70.0],
            eye: [255.0, 214.0, 96.0],
            rim: None,
            hi: [214.0, 222.0, 240.0],
            ink: INK,
        },
        3 => Kind {
            thick: 0.064,
            tall: 1.34,
            hood: 0.27,
            hood_idle: 0.45,
            sway: 0.2,
            sway_beats: 2.0,
            snap: true,
            coils: 1.0,
            dorsal: [226.0, 234.0, 250.0],
            band: [255.0, 204.0, 72.0],
            band_every: 0.34,
            band_frac: 0.16,
            belly: [255.0, 255.0, 255.0],
            mark: [255.0, 204.0, 72.0],
            eye: [255.0, 90.0, 90.0],
            rim: Some([255.0, 204.0, 72.0]),
            hi: [255.0, 255.0, 255.0],
            ink: INK,
        },
        _ => Kind {
            thick: 0.082,
            tall: 1.16,
            hood: 0.31,
            hood_idle: 0.6,
            sway: 0.17,
            sway_beats: 2.0,
            snap: false,
            coils: 1.0,
            dorsal: [186.0, 198.0, 224.0],
            band: [66.0, 72.0, 118.0],
            band_every: 0.21,
            band_frac: 0.38,
            belly: [244.0, 240.0, 226.0],
            mark: [40.0, 34.0, 62.0],
            eye: [120.0, 255.0, 220.0],
            rim: None,
            hi: [250.0, 252.0, 255.0],
            ink: INK,
        },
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
    /// Where its head just was, when it is striking.
    pub smear: Vec<V3>,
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
    let ph = TAU * i.t / (k.sway_beats * i.beat).max(1e-6) + i.seed * 1.7;
    let bk = smooth(0.0, 1.0, i.out);
    let start = [i.at[0], i.at[1], i.y0];
    let n = 16;
    let riser = |u: f64| -> [f64; 3] {
        let sw = if k.snap {
            (dmath::sin(ph) * 5.0).clamp(-1.0, 1.0)
        } else {
            dmath::sin(ph - 1.4 * u)
        };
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
    let mut smear = Vec::new();
    if i.going && i.out > 0.05 {
        for back_k in [0.55, 0.3] {
            let q = at_u(1.0, smooth(0.0, 1.0, (i.out - back_k).max(0.0)));
            smear.push(to_world(q[0], q[1], q[2]));
        }
    }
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
        smear,
        face: d,
        size: s * (0.5 + 0.5 * e),
    }
}

fn quad(a: P2, c: P2, wa: f64, wc: f64) -> [P2; 4] {
    let (dx, dy) = (c.0 - a.0, c.1 - a.1);
    let l = dmath::hypot(dx, dy).max(1e-6);
    let (nx, ny) = (-dy / l, dx / l);
    [
        (a.0 + nx * wa, a.1 + ny * wa),
        (c.0 + nx * wc, c.1 + ny * wc),
        (c.0 - nx * wc, c.1 - ny * wc),
        (a.0 - nx * wa, a.1 - ny * wa),
    ]
}

fn stroke(fr: &mut Frame, a: P2, c: P2, w: f64, col: V3, z: f64) {
    fr.screen_poly(&quad(a, c, w, w), col, Some(z));
}

/// Paints a posed snake. `glow` (0 to 1) lights it up; `hot` reddens its eyes.
pub(super) fn draw(fr: &mut Frame, cam: &Cam, k: &Kind, s: &Snake, glow: f64, hot: bool) {
    let n = s.pts.len();
    if n < 4 || s.size < 0.12 {
        return;
    }
    let sp = cam.wp(&s.pts);
    let dz = cam.depth(&s.pts);
    if dz.iter().any(|z| *z < cam.near) {
        return;
    }
    let ppu: Vec<f64> = dz.iter().map(|z| cam.f / z.max(1e-3)).collect();
    let hw: Vec<f64> = (0..n).map(|j| (s.hw[j] * ppu[j]).max(1.1)).collect();
    let lit = |c: V3| -> V3 { c.map(|v| (v * (1.0 + 0.28 * glow) + 26.0 * glow).min(255.0)) };
    // how much body lies behind each point, for the bands
    let mut run = vec![0.0; n];
    for j in 1..n {
        let (a, c) = (s.pts[j - 1], s.pts[j]);
        let d = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        run[j] = run[j - 1] + (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    }
    let total = run[n - 1].max(1e-6);
    let zseg = |j: usize| (dz[j] + dz[(j + 1).min(n - 1)]) / 2.0;
    let seg_col = |j: usize| -> V3 {
        let from_head = (total - (run[j] + run[j + 1]) / 2.0) / (k.band_every * s.size.max(0.3));
        let base = if from_head.rem_euclid(1.0) < k.band_frac {
            k.band
        } else {
            k.dorsal
        };
        // darker low down, where less light gets
        let v = j as f64 / n as f64;
        lit(base.map(|c| c * (0.8 + 0.2 * v)))
    };
    // a streak where the head just was
    let hs = sp[n - 1];
    if !s.smear.is_empty() {
        let g = cam.wp(&s.smear);
        let w = hw[n - 1] * 0.7;
        let far = g[0];
        let (dx, dy) = (hs.0 - far.0, hs.1 - far.1);
        let l = dmath::hypot(dx, dy);
        if l > 3.0 {
            let (nx, ny) = (-dy / l, dx / l);
            fr.screen_poly(
                &[far, (hs.0 + nx * w, hs.1 + ny * w), (hs.0 - nx * w, hs.1 - ny * w)],
                k.hi,
                Some(zseg(n - 2)),
            );
        }
    }
    let ink = |fr: &mut Frame, j: usize| {
        fr.screen_poly(
            &quad(sp[j], sp[j + 1], hw[j] + 1.5, hw[j + 1] + 1.5),
            k.ink,
            Some(zseg(j)),
        );
        fr.disc(sp[j + 1], hw[j + 1] + 1.5, k.ink, 8, 0.4, Some(zseg(j)));
    };
    let fill = |fr: &mut Frame, j: usize, col: V3, part: f64| {
        fr.screen_poly(
            &quad(sp[j], sp[j + 1], hw[j] * part, hw[j + 1] * part),
            col,
            Some(zseg(j)),
        );
        fr.disc(sp[j + 1], hw[j + 1] * part, col, 8, 0.4, Some(zseg(j)));
    };
    let shine = |fr: &mut Frame, j: usize| {
        if hw[j] < 2.3 {
            return;
        }
        let q = quad(sp[j], sp[j + 1], hw[j] * 0.45, hw[j + 1] * 0.45);
        // the side of the body the light is on: up and to the left
        let (a, c) = if q[0].0 * 0.5 + q[0].1 < q[3].0 * 0.5 + q[3].1 {
            (q[0], q[1])
        } else {
            (q[3], q[2])
        };
        stroke(fr, a, c, 0.55, lit(k.hi), zseg(j));
    };
    let nseg = n - 1;
    let neck = s.neck.clamp(2, nseg - 1);
    fr.disc(sp[0], hw[0] + 1.5, k.ink, 8, 0.4, Some(zseg(0)));
    for j in 0..neck + 2 {
        if j < neck {
            ink(fr, j);
        }
        if j >= 2 {
            let q = j - 2;
            fill(fr, q, seg_col(q), 1.0);
            if k.rim.is_some() {
                shine(fr, q);
            }
        }
    }
    // the hood: the body spreads wide below the head
    let to_eye = [cam.pos[0] - s.head[0], cam.pos[1] - s.head[1], cam.pos[2] - s.head[2]];
    let fw = {
        let a = to_world(s.face[0], s.face[1], 0.0);
        let o = to_world(0.0, 0.0, 0.0);
        [a[0] - o[0], a[1] - o[1], a[2] - o[2]]
    };
    let front = fw[0] * to_eye[0] + fw[1] * to_eye[1] + fw[2] * to_eye[2] > 0.0;
    let span = (n - 1 - neck) as f64;
    let normal = |j: usize| -> P2 {
        let (a, c) = (sp[j.saturating_sub(1)], sp[(j + 1).min(n - 1)]);
        let l = dmath::hypot(c.0 - a.0, c.1 - a.1).max(1e-6);
        (-(c.1 - a.1) / l, (c.0 - a.0) / l)
    };
    let hood_px = |j: usize| -> f64 {
        let vn = (j - neck) as f64 / span.max(1.0);
        s.hood * ppu[j] * dmath::pow(dmath::sin(PI * dmath::pow(vn, 1.5)).max(0.0), 0.6)
    };
    let hood_poly = |extra: f64, inset: f64| -> Vec<P2> {
        let mut left = Vec::new();
        let mut right = Vec::new();
        for j in neck..n {
            let nn = normal(j);
            let w = ((hw[j] + hood_px(j)) * inset + extra).max(0.5);
            left.push((sp[j].0 + nn.0 * w, sp[j].1 + nn.1 * w));
            right.push((sp[j].0 - nn.0 * w, sp[j].1 - nn.1 * w));
        }
        right.reverse();
        left.extend(right);
        left
    };
    let zh = zseg(neck.min(n - 2));
    let wide = s.hood * ppu[n - 1] > 1.6;
    if wide {
        fr.screen_poly(&hood_poly(1.6, 1.0), k.ink, Some(zh));
        match k.rim {
            Some(rim) => {
                fr.screen_poly(&hood_poly(0.0, 1.0), lit(rim), Some(zh));
                fr.screen_poly(
                    &hood_poly(-1.2, 1.0),
                    lit(if front { k.belly } else { k.dorsal }),
                    Some(zh),
                );
            }
            None => fr.screen_poly(
                &hood_poly(0.0, 1.0),
                lit(if front { k.belly.map(|c| c * 0.86) } else { k.dorsal }),
                Some(zh),
            ),
        }
        if front {
            // its pale front, ribbed, runs up the middle of the hood
            for j in neck..nseg {
                fill(fr, j, lit(k.belly), 0.9);
            }
        } else {
            // its back: the two eyes of the mark
            let j = (neck as f64 + span * 0.55) as usize;
            let nn = normal(j.min(n - 1));
            let off = hood_px(j.min(n - 1)) * 0.52 + 0.5;
            let r = (hood_px(j.min(n - 1)) * 0.3).max(1.0);
            for sg in [-1.0, 1.0] {
                fr.disc(
                    (sp[j].0 + nn.0 * off * sg, sp[j].1 + nn.1 * off * sg),
                    r,
                    k.mark,
                    8,
                    0.0,
                    Some(zh),
                );
            }
            for j in neck..nseg {
                fill(fr, j, seg_col(j), 0.7);
            }
        }
    } else {
        for j in neck..nseg {
            ink(fr, j);
        }
        for j in neck..nseg {
            fill(fr, j, seg_col(j), 1.0);
        }
    }
    // the head: a wedge with a jaw that drops open
    let tip = cam.wp(&[s.tip])[0];
    let (mut hx, mut hy) = (tip.0 - hs.0, tip.1 - hs.1);
    let hl = dmath::hypot(hx, hy);
    if hl < 1.0 {
        (hx, hy) = (0.0, 1.0);
    } else {
        (hx, hy) = (hx / hl, hy / hl);
    }
    let p1 = ppu[n - 1];
    let l = (0.27 * s.size * p1).max(5.0);
    let w = (0.125 * s.size * p1).max(2.6);
    // across the head, on the side that is lower on the screen
    let (mut cx, mut cy) = (-hy, hx);
    if cy < 0.0 {
        (cx, cy) = (-cx, -cy);
    }
    let z = zseg(n - 2) - 0.01;
    let place = |a: f64, c: f64, turn: f64| -> P2 {
        // a point `a` head-lengths along and `c` half-widths across, turned about the hinge toward the low side
        let (ca, sa) = (dmath::cos(turn), dmath::sin(turn));
        let (x, y) = (a * l, c * w);
        let (xr, yr) = (x * ca - y * sa, x * sa + y * ca);
        (hs.0 + hx * xr + cx * yr, hs.1 + hy * xr + cy * yr)
    };
    let grown = |pts: &[P2], by: f64| -> Vec<P2> {
        let m = pts.len() as f64;
        let c = pts.iter().fold((0.0, 0.0), |s, q| (s.0 + q.0 / m, s.1 + q.1 / m));
        pts.iter()
            .map(|q| {
                let d = dmath::hypot(q.0 - c.0, q.1 - c.1).max(1e-6);
                (q.0 + (q.0 - c.0) / d * by, q.1 + (q.1 - c.1) / d * by)
            })
            .collect()
    };
    let open = s.jaw * 0.62;
    let skull_col = lit(k.dorsal);
    if s.jaw > 0.08 {
        let lower: Vec<P2> = [(-0.1, 0.1), (0.3, 0.75), (0.92, 0.3), (0.92, -0.1), (0.2, -0.3)]
            .iter()
            .map(|q| place(q.0, q.1, open))
            .collect();
        fr.screen_poly(&grown(&lower, 1.2), k.ink, Some(z));
        fr.screen_poly(
            &[place(0.0, 0.0, 0.0), place(0.95, 0.0, -0.1), place(0.9, 0.1, open)],
            MOUTH,
            Some(z),
        );
        fr.screen_poly(&lower, lit(k.belly), Some(z));
        fr.screen_poly(
            &[
                place(0.05, 0.0, 0.0),
                place(0.9, -0.15, -0.05),
                place(0.85, 0.0, open * 0.9),
            ],
            MOUTH,
            Some(z),
        );
    }
    let lift = -open * 0.35;
    let skull: Vec<P2> = [
        (-0.2, 0.7),
        (0.2, 1.05),
        (0.62, 0.8),
        (1.0, 0.28),
        (1.0, -0.28),
        (0.62, -0.8),
        (0.2, -1.05),
        (-0.2, -0.7),
    ]
    .iter()
    .map(|q| place(q.0, q.1, lift))
    .collect();
    fr.screen_poly(&grown(&skull, 1.25), k.ink, Some(z));
    fr.screen_poly(&skull, skull_col, Some(z));
    if w > 2.8 && k.rim.is_none() {
        fr.screen_poly(
            &[
                place(-0.2, 0.45, lift),
                place(0.3, 0.3, lift),
                place(0.3, -0.3, lift),
                place(-0.2, -0.45, lift),
            ],
            lit(k.band),
            Some(z),
        );
    }
    if s.jaw > 0.3 {
        for c in [0.55, -0.05] {
            let a = place(0.86, c, lift);
            stroke(
                fr,
                a,
                (a.0 + cx * l * 0.3 * s.jaw, a.1 + cy * l * 0.3 * s.jaw),
                0.6,
                FANG,
                z,
            );
        }
    }
    let eye = if hot || glow > 0.3 { HOT } else { k.eye };
    for c in [0.62, -0.62] {
        let q = place(0.42, c, lift);
        if w > 2.8 {
            fr.disc(q, 1.7, k.ink, 6, 0.0, Some(z));
            fr.disc(q, 1.0, eye, 6, 0.0, Some(z));
        } else if q.0 >= 0.0 && q.1 >= 0.0 {
            pil::point(
                &mut fr.pil,
                &[(q.0.floor(), q.1.floor())],
                &[eye[0] as u8, eye[1] as u8, eye[2] as u8],
            );
        }
    }
    if s.tongue {
        let a = place(1.0, 0.0, 0.0);
        let m = (a.0 + hx * l * 0.45, a.1 + hy * l * 0.45);
        stroke(fr, a, m, 0.5, MOUTH, z);
        for sg in [-1.0, 1.0] {
            stroke(
                fr,
                m,
                (
                    m.0 + hx * l * 0.25 + cx * w * 0.6 * sg,
                    m.1 + hy * l * 0.25 + cy * w * 0.6 * sg,
                ),
                0.5,
                MOUTH,
                z,
            );
        }
    }
}
