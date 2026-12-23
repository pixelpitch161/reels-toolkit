//! Dust in the lamp's light: single bright pixels that rise slowly and sway, only where the pool is; a blow blows them
//! away from it.

use super::super::lamp::blow;
use super::super::lit::{World, hash2};
use super::{Cam, PAGE, SMALL};
use crate::config::{H, W, lerp};
use crate::img::Img;
use bf_core::dmath;

/// How many motes there are over the whole page.
const MOTES: usize = 90;
/// How far one rises before it is gone and starts again, and how far in a second.
const RISES: (f64, f64) = (90.0, 9.0);
/// How far it sways, and how fast.
const SWAYS: (f64, f64) = (14.0, 0.7);
/// How much of the pool there must be for one to show.
const LIT: f64 = 0.25;
const DUST: [f64; 3] = [255.0, 236.0, 190.0];
/// How far a full blow blows it away, how far round the blow that is felt, and how long the dust takes to come to rest
/// again (seconds).
const BLOWN: (f64, f64, f64) = (60.0, 160.0, 0.45);

/// Draws the dust in the light of the world `w` over the picture `arr`.
pub(in crate::page) fn motes(arr: &mut Img<f32>, w: &World) {
    let (cam, m) = (Cam::of(w.d.view), w.d.m());
    // the blows still felt: where each fell and how far it blows the dust
    let (far, wide, rest) = BLOWN;
    let felt: Vec<((f64, f64), f64)> = (m.turns.iter().flat_map(|turn| &turn.hits))
        .filter(|h| (0.0..5.0 * rest).contains(&(w.d.p - h.t)))
        .map(|h| {
            let (ball, age) = (&m.balls[h.ball], w.d.p - h.t);
            let push = far * blow(h) * (age / 0.1).min(1.0) * dmath::exp(-age / rest);
            ((ball.x * SMALL, ball.y * SMALL), push)
        })
        .collect();
    for i in 0..MOTES {
        let dice = |n: i64| hash2(i as i64, n, 0xD057);
        let (high, fast) = RISES;
        let up = (w.d.p * fast / high + dice(1)).rem_euclid(1.0);
        let x = PAGE.0 * dice(2) + SWAYS.0 * dmath::sin(SWAYS.1 * w.d.p + 6.0 * dice(3));
        let y = -20.0 + (PAGE.1 + 110.0) * dice(4) - high * up;
        let (x, y) = felt.iter().fold((x, y), |(x, y), &(at, push)| {
            let (dx, dy) = (x - at.0, y - at.1);
            let off = dmath::hypot(dx, dy).max(1.0);
            let k = push * dmath::exp(-off / wide) / off;
            (x + dx * k, y + dy * k)
        });
        let (sx, sy) = cam.at(x, y);
        if !(0.0..W as f64).contains(&sx) || !(0.0..H as f64).contains(&sy) {
            continue;
        }
        let shows = dmath::sin(dmath::PI * up) * (0.35 + 0.65 * dice(5));
        let k = shows * (w.lit_by_lamp(x / SMALL, y / SMALL) - LIT).max(0.0);
        for (o, c) in arr.px_mut(sx as usize, sy as usize).iter_mut().zip(DUST) {
            *o = lerp(f64::from(*o), c, k) as f32;
        }
    }
}
