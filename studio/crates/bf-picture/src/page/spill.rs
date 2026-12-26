//! The drink a blow knocks out of a glass (the better version, r02 3.4 to 3.6): drops that fly in the way the ball was
//! driven and the stain they leave, which stays on the paper to the end of the match, paler once it has dried, so the page
//! tells who was hit where. A popped glass spills all it held, in tongues all round its mat.
//!
//! Which drops a blow throws and where they come down is one sum ([`drops`]) for both who draws them in the air
//! ([`super::strike`]'s shared hit) and who draws the spots they make ([`Spills`]), so every drop lands on its spot.

use bf_barfight::Match;
use bf_barfight::page::BALL_R;
use bf_core::dmath;

use super::Draw;
use super::balls::{Lives, Slid, Took, drawn_r};
use super::glass::{drink, grain};
use super::strike::geom::{TAU, eo, rnd};
use super::strike::{Size, mix};
use crate::config::{H, W, ss};
use crate::img::Rgb8;

/// A drop knocked out of a glass. Lengths are in balls (1 is the radius a ball is drawn with).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Drop {
    /// Which way it flies from the ball's middle and how far from it it comes down.
    pub way: f64,
    pub far: f64,
    /// How long it flies, seconds, and how high it goes.
    pub flies: f64,
    pub high: f64,
    /// How big it is.
    pub r: f64,
}

/// How much a blow spills by its size: how many drops, how far the farthest go at the most, how big the pool beside
/// the mat is.
const DROPS: [u64; 3] = [5, 12, 20];
const FAR: [f64; 3] = [3.35, 4.05, 4.85];
const POOL: [f64; 3] = [0.34, 0.62, 0.95];
/// How many drops a popped glass throws, and the last one of the match.
const BURST: (u64, u64) = (16, 24);
/// How many tongues the drink of a popped glass runs out in.
const TONGUES: u64 = 11;
/// Drops smaller than this leave no spot, balls: a page of specks would bury the notes.
const DRY: f64 = 0.08;
/// A stain dries: from when to when after its blow, in bars, and how much of it is left then. (Fresh, it tells who was hit
/// where; all of them as fresh to the end, nobody would find the balls among them.)
const DRIES: ((f64, f64), f64) = ((1.5, 6.0), 0.42);
/// The farthest from its ball a drop comes down, balls: a stain farther off would be taken for another ball's.
const NEAR: f64 = 4.6;

/// The drops the blow `b` throws: mostly the way it drove the ball, all round where it came from above.
pub(crate) fn drops(b: &Took) -> Vec<Drop> {
    if b.shielded || (b.from - b.to <= 0.0 && !b.popped) {
        return Vec::new();
    }
    let r = |i: u64, k: u64| rnd(b.seed, 1000 + 16 * i + k);
    if b.bursts() {
        let n = if b.last { BURST.1 } else { BURST.0 };
        return (0..n)
            .map(|i| Drop {
                way: r(i, 0) * TAU,
                far: 1.8 + r(i, 1) * if b.last { 3.4 } else { 2.4 },
                flies: 0.16 + 0.26 * r(i, 2),
                high: 0.46 + r(i, 3),
                r: 0.058 + 0.146 * r(i, 4) * r(i, 4),
            })
            .collect();
    }
    let size = b.size as usize;
    let n = DROPS[size] + if b.above { 4 } else { 0 };
    let small = if b.size == Size::Small { 0.85 } else { 1.15 };
    (0..n)
        .map(|i| {
            // (three even chances added up fall mostly in the middle, as thrown things do)
            let mid = (r(i, 0) + r(i, 5) + r(i, 6)) / 1.5 - 1.0;
            let far = if b.above {
                1.7 + r(i, 1) * 0.42 * (FAR[size] - 2.0) / 0.62
            } else {
                1.55 + r(i, 1) * (FAR[size] - 1.55)
            }
            .min(NEAR);
            Drop {
                way: if b.above {
                    (i as f64 + 0.4 * (r(i, 0) - 0.5)) * TAU / n as f64
                } else {
                    b.way + 1.25 * mid
                },
                far,
                flies: 0.13 + 0.20 * r(i, 2) * (0.6 + far / 5.0),
                high: 0.27 + 0.62 * r(i, 3),
                r: ((0.058 + 0.123 * r(i, 4) * r(i, 4)) * small).max(0.054),
            }
        })
        .collect()
}

/// A round spot of a stain: it runs from `from` to `to` (page points) while it grows to `r` page units, from the
/// video's time `t` on, in `grows` seconds (at once for 0).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Blot {
    from: (f64, f64),
    to: (f64, f64),
    r: f64,
    t: f64,
    grows: f64,
}

/// Every stain of a match, the spots of each side's drink.
pub(crate) struct Spills([Vec<Blot>; 2]);

impl Spills {
    /// The stains of the match `m`, whose balls live as `lives` says.
    pub(crate) fn new(m: &Match, lives: &Lives) -> Spills {
        let mut out = [Vec::new(), Vec::new()];
        for (ball, b) in m.balls.iter().enumerate() {
            let out = &mut out[b.side.index()];
            for took in lives.took(ball) {
                blots(took.at, took, out);
            }
            for (i, slid) in lives.slides(ball).iter().enumerate() {
                streak(slid, m.seed ^ (ball as u64 * 389 + i as u64 * 53 + 11), out);
            }
        }
        for side in &mut out {
            side.sort_by(|a, b| a.t.total_cmp(&b.t));
        }
        Spills(out)
    }

    /// Stains the paper's colours `paper` (a screen pixel each) with what is spilt on the page of the frame `d` by the
    /// video's time `now`: the drink takes the paper's light as water does, so the staves show through, and dries
    /// darker along its edge.
    pub(crate) fn soak(&self, paper: &mut Rgb8, d: &Draw, now: f64) {
        for (side, blots) in self.0.iter().enumerate() {
            let mut deep: Option<Vec<f32>> = None;
            // (and how fresh the freshest spot is that lies there)
            let mut fresh = Vec::new();
            // (as many page units as the floor draws a ball bigger than the zoom does)
            let grown = drawn_r(d.z()) / BALL_R;
            let mut seen = (W, H, 0, 0);
            for b in blots.iter().take_while(|b| b.t <= now) {
                let k = if b.grows > 0.0 { eo((now - b.t) / b.grows) } else { 1.0 };
                let at = (b.from.0 + (b.to.0 - b.from.0) * k, b.from.1 + (b.to.1 - b.from.1) * k);
                let ((cx, cy), r) = (d.at(at.0, at.1), b.r * k * grown);
                let (xa, ya) = ((cx - r).floor().max(0.0), (cy - r).floor().max(0.0));
                let (xb, yb) = ((cx + r).ceil().min(W as f64), (cy + r).ceil().min(H as f64));
                if !(xb > xa && yb > ya) || r < 0.3 {
                    continue;
                }
                let deep = deep.get_or_insert_with(|| {
                    fresh = vec![0.0_f32; W * H];
                    vec![0.0; W * H]
                });
                let ((from, to), left) = DRIES;
                let now_wet = (1.0 - (1.0 - left) * ss(from, to, (now - b.t) / d.bar())) as f32;
                for y in ya as usize..yb as usize {
                    for x in xa as usize..xb as usize {
                        let (dx, dy) = (x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
                        let into = (r - (dx * dx + dy * dy).sqrt()) as f32;
                        let o = &mut deep[y * W + x];
                        *o = o.max(into);
                        if into > 0.0 {
                            let o = &mut fresh[y * W + x];
                            *o = o.max(now_wet);
                        }
                    }
                }
                seen = (
                    seen.0.min(xa as usize),
                    seen.1.min(ya as usize),
                    seen.2.max(xb as usize),
                    seen.3.max(yb as usize),
                );
            }
            let Some(deep) = deep else { continue };
            // (what soaks in is the drink's own colour; the paper under it is lit as ever)
            let col = mix(
                drink(d.pic.art.colors[side].map(f64::from)),
                d.pic.art.colors[side].map(f64::from),
                0.7,
            )
            .map(|c| c * 0.95 / 255.0);
            for y in seen.1..seen.3 {
                for x in seen.0..seen.2 {
                    let into = deep[y * W + x];
                    if into <= 0.0 {
                        continue;
                    }
                    let k = 0.86 * f64::from(fresh[y * W + x]) * if grain(x, y) > 0.5 { 1.0 } else { 0.90 };
                    let edge = into < 1.0;
                    for (o, c) in paper.px_mut(x, y).iter_mut().zip(col) {
                        let through =
                            (1.0 - k + k * (0.9 * c + 0.10)) * if edge { 1.0 - k * (0.64 - 0.41 * c) } else { 1.0 };
                        *o = (f64::from(*o) * through).round() as u8;
                    }
                }
            }
        }
    }
}

/// The wet streak behind a ball that slides to where it was knocked: how far apart its spots lie, how big the first ones
/// are, how far beside its way they lie at the most (balls), from which share of its way on it breaks up into drops, and
/// how many of those are left out.
const STREAK: (f64, f64, f64, f64, f64) = (0.30, 0.50, 0.17, 0.40, 0.45);

/// The streak of what was left in the glass that burst under the ball sliding the way `slid`, with the chance `seed`: broad
/// where it starts, a few drops at its end; added to `out`.
fn streak(slid: &Slid, seed: u64, out: &mut Vec<Blot>) {
    let (step, wide, aside, breaks, gaps) = STREAK;
    let (dx, dy) = (slid.to.0 - slid.from.0, slid.to.1 - slid.from.1);
    let far = (dx * dx + dy * dy).sqrt();
    let n = (far / (step * BALL_R)) as u64;
    for i in 1..n {
        let r = |k: u64| rnd(seed, 8 * i + k);
        let k = i as f64 / n as f64;
        if k > breaks && r(0) < gaps {
            continue;
        }
        let (x, y) = slid.at(k);
        let off = (2.0 * r(1) - 1.0) * aside * BALL_R / far;
        let at = (x - off * dy, y + off * dx);
        out.push(Blot {
            from: at,
            to: at,
            r: (wide * (1.0 - k) * (0.75 + 0.5 * r(2))).max(0.07) * BALL_R,
            t: slid.when(k),
            grows: 0.08,
        });
    }
}

/// The spots the blow `b` leaves round the ball at the page point `at`, added to `out`.
fn blots(at: (f64, f64), b: &Took, out: &mut Vec<Blot>) {
    if b.shielded || (b.from - b.to <= 0.0 && !b.popped) {
        return;
    }
    let r = |k: u64| rnd(b.seed, 500 + k);
    let free = b.t + b.held;
    let to = |way: f64, far: f64| {
        (
            at.0 + far * BALL_R * dmath::cos(way),
            at.1 + far * BALL_R * dmath::sin(way),
        )
    };
    let mut push = |from: (f64, f64), to: (f64, f64), r: f64, t: f64, grows: f64| {
        out.push(Blot {
            from,
            to,
            r: r * BALL_R,
            t,
            grows,
        });
    };
    // a splat `r` balls round about `mid`, drawn out along `way`: a middle, lobes round it and a few loose spots
    let mut splat = |mid: (f64, f64), size: f64, way: f64, long: f64, from: (f64, f64), grows: f64, n: u64| {
        let place = |a: f64, d: f64| {
            let (x, y) = (dmath::cos(a) * d * long, dmath::sin(a) * d / long.sqrt());
            (
                mid.0 + (x * dmath::cos(way) - y * dmath::sin(way)) * BALL_R,
                mid.1 + (x * dmath::sin(way) + y * dmath::cos(way)) * BALL_R,
            )
        };
        push(from, mid, 0.78 * size, free, grows);
        for i in 0..7 {
            let (a, d) = (r(n + 3 * i) * TAU, size * (0.45 + 0.35 * r(n + 3 * i + 1)));
            push(from, place(a, d), size * (0.22 + 0.26 * r(n + 3 * i + 2)), free, grows);
        }
        for i in 0..3 {
            let (a, d) = (1.4 * r(n + 21 + 3 * i) - 0.7, size * (1.15 + 0.55 * r(n + 22 + 3 * i)));
            push(
                from,
                place(a, d),
                (size * (0.07 + 0.10 * r(n + 23 + 3 * i))).max(0.04),
                free,
                grows,
            );
        }
    };
    if b.bursts() {
        let big = if b.last { 1.25 } else { 1.0 };
        splat(at, 1.35, b.way, 1.0, at, 0.20, 0);
        for i in 0..TONGUES {
            let a = (i as f64 + 0.4 * (r(40 + i) - 0.5)) * TAU / TONGUES as f64;
            let ahead = if !b.above && dmath::cos(a - b.way) > 0.3 {
                0.7
            } else {
                0.0
            };
            let long = (1.35 + r(60 + i) + ahead) * big;
            let wide = 0.20 + 0.16 * r(80 + i);
            // from the mat's foot to the drop at its tip, thinner and thinner
            for j in 1..=7 {
                let u = f64::from(j) / 7.0;
                push(at, to(a, long * u), 0.62 * (1.0 - u) + 0.32 * wide * u, free, 0.20);
            }
            push(at, to(a, long), 0.58 * wide, free, 0.20);
        }
    } else {
        let pool = POOL[b.size as usize];
        if b.above {
            for i in 0..7 {
                let a = (i as f64 + 0.6 * (r(40 + i) - 0.5)) * TAU / 7.0;
                let far = 1.42 + 0.35 * r(60 + i);
                let size = (0.26 + 0.20 * r(80 + i)) * (0.6 + 0.6 * pool);
                splat(to(a, far), size, a, 1.4, to(a, 1.0), 0.22, 100 + 40 * i);
            }
        } else {
            let a = b.way + 0.30 * (r(40) - 0.5);
            splat(to(a, 1.45 + 0.35 * pool), pool, b.way, 1.35, to(a, 1.0), 0.26, 0);
        }
    }
    // (the smallest are dry as they come down)
    for drop in drops(b).into_iter().filter(|d| d.r > DRY) {
        push(
            to(drop.way, drop.far),
            to(drop.way, drop.far),
            1.5 * drop.r,
            free + drop.flies,
            0.0,
        );
        // (a splash of its own beside it, for the big ones)
        if drop.r > 0.11 {
            let a = drop.way + 0.8 * (drop.high - 0.6);
            push(
                to(a, drop.far + 0.22),
                to(a, drop.far + 0.22),
                0.6 * drop.r,
                free + drop.flies,
                0.0,
            );
        }
    }
}
