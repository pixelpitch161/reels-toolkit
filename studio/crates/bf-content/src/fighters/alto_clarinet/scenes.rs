//! What ALTO CLARINET does when the fight is over. It won: a chair with 1ST on its back drops into the middle, it hops up
//! and sits down at last, with every seat it fought with round it, and a brass plate says SEAT TAKEN. It lost: its LAST
//! CHAIR is left standing where it burst, all alone, and folds up and falls on its face: CHAIR REMOVED.

use bf_core::dmath;
use bf_picture::camera::V3;
use bf_picture::ring::PictureCtx;

use super::lab::{Hold, Mark, Stage, UP, W2, arc, part, pop, ring_of, seed, ss, world};
use super::mesh::{Pose, Turn, add, mul};
use super::seats::{self, Folding, SEAT_H, Sofa};

/// Seconds after the hit-stop: the throne has slid in under it; it jumps, it sits; the other seats land.
const LANDS: f64 = 1.62;
const HOPS: f64 = 1.32;
const SITS: f64 = 2.0;
const REST: [f64; 3] = [2.45, 2.75, 3.10];
/// How big the throne is and where it stands (world).
const THRONE: f64 = 1.5;
const AT: V3 = [0.0, 0.0, 0.05];
/// The other seats: office chair, recliner, sofa: where, which way they face (degrees), how big.
const ROUND: [(V3, f64, f64); 3] = [
    ([-1.85, 0.0, -0.55], 24.0, 1.12),
    ([1.90, 0.0, -0.55], -24.0, 1.08),
    ([0.0, 0.0, -2.05], 0.0, 0.98),
];

/// Seconds since the fight stopped, and how far everything is on its way out before the picture goes round again (0 to
/// 1); `None` outside the scene.
fn clock(p: &PictureCtx, t: f64) -> Option<(f64, f64)> {
    let g = &p.show.grid;
    (t >= p.t_hs && t < g.t_glide - 0.15).then(|| (t - p.t_hs, part(g.t_glide - 0.55, g.t_glide - 0.2, t)))
}

/// Where the loser's chair stands: on the side where it burst, and far enough out that it falls beside the winner in the
/// middle and not on it.
fn left(p: &PictureCtx) -> W2 {
    let c = world(p.p_ko[p.lose], 0.0);
    let side = if c[0] > 0.0 { 1.0 } else { -1.0 };
    ring_of([2.15 * side, 0.0, c[2].clamp(-1.5, -0.7)])
}

pub fn stage(p: &PictureCtx, k: usize, t: f64, out: &mut Stage) {
    let Some((s, gone)) = clock(p, t) else { return };
    let size = |k: f64| k * (1.0 - gone * gone * (2.4 * gone - 1.4)).max(0.0);
    if p.win == k {
        let drop = |at: f64| {
            let u = part(at - 0.32, at, s);
            (12.0 * (1.0 - u * u), s >= at - 0.32)
        };
        let dust = |out: &mut Stage, at: V3, since: f64, n: u64| {
            if (0.0..0.4).contains(&since) {
                out.marks.push(Mark::Dust {
                    at,
                    u: since / 0.4,
                    r: 40.0,
                    seed: seed(p.t_hs) + n,
                });
            }
        };
        if s >= LANDS - 0.36 {
            // in from the back, on its heels, and it stops under it
            let u = part(LANDS - 0.36, LANDS, s);
            let far = 4.4 * (1.0 - u * (2.0 - u));
            let mut m = seats::folding(Folding {
                dents: 1,
                ..Folding::default()
            });
            let (c, up, nz) = seats::back_of(0.0);
            seats::letters(
                &mut m,
                "1ST",
                add(c, add(mul(nz, 0.075), mul(up, 0.045))),
                [1.0, 0.0, 0.0],
                up,
                0.041,
                seats::CREAM,
            );
            let give = 0.05 * arc(part(SITS, SITS + 0.25, s));
            out.put(
                m,
                Pose::new(
                    add(AT, [0.0, -give, -far]),
                    Turn::about([1.0, 0.0, 0.0], -13.0 * arc(part(LANDS - 0.36, LANDS + 0.12, s))),
                    size(THRONE),
                ),
                2,
            );
            dust(out, AT, s - LANDS, 1);
        }
        for (i, (at, deg, big)) in ROUND.into_iter().enumerate() {
            let (y, on) = drop(REST[i]);
            if !on {
                continue;
            }
            // they nod to the beat
            let b = (t - p.t_hs) / p.show.grid.beat;
            let nod = 0.05 * arc(((b + 0.5 * i as f64) * 0.5).rem_euclid(1.0));
            let m = match i {
                0 => seats::office(20.0 * dmath::sin(b * 0.8), 0.0),
                1 => seats::recliner(0.35 + 0.25 * dmath::sin(b * 0.7), 0.6),
                _ => seats::sofa(Sofa::default()),
            };
            out.put(
                m,
                Pose::new(add(at, [0.0, y + nod, 0.0]), Turn::about(UP, deg), size(big)),
                2,
            );
            dust(out, at, s - REST[i], 2 + i as u64);
        }
        return;
    }
    // ---- the last chair, all alone
    let q = left(p);
    let come = pop(part(0.05, 0.3, s));
    let shut = ss(1.05, 1.25, s);
    let wobble = 9.0 * dmath::sin(s * 17.0) * dmath::exp(-2.2 * (s - 0.3).max(0.0)) * f64::from(u8::from(s < 1.05));
    // it folds, stands there for a moment, and goes over
    let fall = part(1.45, 1.85, s);
    let over = 88.0 * fall * fall * fall - 6.0 * arc(part(1.85, 2.0, s));
    let turn = Turn::about([1.0, 0.0, 0.0], over)
        .after(Turn::about([0.0, 0.0, 1.0], wobble))
        .after(Turn::about(UP, 18.0));
    let m = seats::folding(Folding {
        shut,
        dents: 3,
        ..Folding::default()
    });
    out.put(m, Pose::new(world(q, 0.0), turn, size(1.15 * come)), 2);
    let since = s - 1.85;
    if (0.0..0.4).contains(&since) {
        let c = world(q, 0.0);
        for i in 0..3 {
            out.marks.push(Mark::Dust {
                at: add(c, [0.0, 0.0, 0.5 + 0.9 * f64::from(i)]),
                u: since / 0.4,
                r: 32.0,
                seed: seed(p.t_hs) + u64::from(i as u32),
            });
        }
    }
}

/// How the winner sits.
pub fn hold(p: &PictureCtx, k: usize, t: f64) -> Option<Hold> {
    let (s, gone) = clock(p, t)?;
    if p.win != k || s < HOPS {
        return None;
    }
    let seat = Pose::new(AT, Turn::about(UP, 0.0), THRONE).of([0.0, SEAT_H[0], 0.36]);
    let u = part(HOPS, SITS, s);
    let land = arc(part(SITS, SITS + 0.25, s));
    let b = (t - p.t_hs) / p.show.grid.beat;
    let swell = 0.03 * dmath::sin(b * dmath::PI) * part(SITS + 0.3, SITS + 0.6, s);
    let mut h = Hold::up((seat[1] * ss(0.0, 0.8, u) + 1.5 * arc(u)) * (1.0 - gone))
        .shaped(1.0 + 0.16 * land + swell, 1.0 - 0.18 * land + swell);
    let to = ring_of([seat[0], 0.0, seat[2]]);
    let on = ss(0.0, 0.8, u) * (1.0 - gone);
    h.pull = Some((to, on));
    Some(h)
}

/// The brass plate under the scene: its text, where (screen), how far it has flipped into view.
pub fn plate(p: &PictureCtx, k: usize, t: f64) -> Option<(&'static str, (f64, f64), f64)> {
    let (s, gone) = clock(p, t)?;
    let (what, at, from) = if p.win == k {
        ("SEAT TAKEN", (180.0, 372.0), SITS + 0.15)
    } else {
        let c = world(left(p), 0.0);
        (
            "CHAIR REMOVED",
            (180.0 + 44.8 * c[0], 288.0 + 38.0 * c[2] + 118.0),
            1.95,
        )
    };
    let u = part(from, from + 0.12, s) * (1.0 - gone);
    // the loser's is only there for a moment: the picture is the winner's
    let u = if p.win == k {
        u
    } else {
        u * (1.0 - part(from + 2.6, from + 2.75, s))
    };
    (u > 0.0).then_some((what, at, u))
}
