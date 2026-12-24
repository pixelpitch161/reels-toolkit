//! Whom the shooter means, dotted on the page while it aims, as the fight bill dots who meets whom: cream dots in ink that
//! run from the shooter's mat to the ring round its target over the aim's first two beats, march on a dot a beat, and are
//! taken up from the shooter's end over the last beat, when the shot comes. They lie on the paper, under the mats and
//! everybody, and shine as the mats do, out of the lamp's pool too.

use super::Draw;
use super::balls::drawn_r;
use super::strike::geom::len;
use super::strike::{INK, WHITE, mix};
use crate::config::{H, W, ease, lerp};
use crate::img::Rgb8;
use bf_barfight::page::BALL_R;

/// How far off the shooter's middle the dots start and how far off the target's they end, balls.
const ENDS: (f64, f64) = (2.0, 2.7);
/// How far apart they are, how big, and how wide the ink round them is (balls).
const DOT: (f64, f64, f64) = (0.62, 0.115, 0.07);
/// How many beats the row takes to reach the target, and from which beat to which it is taken up again.
const RUNS: f64 = 2.0;
const TAKEN: (f64, f64) = (2.9, 3.8);

/// Dots the way of the turn now on the paper's colours before light `paper` (a screen pixel each) in the frame `d`, which
/// the video has at its time `now`, and marks the pixels the dots take in `covers`; not for the turns `unringed`, whose
/// shows mark their targets themselves.
pub(super) fn dots(paper: &mut Rgb8, covers: &mut [bool], d: &Draw, now: f64, unringed: &[usize]) {
    let m = d.m();
    let Some((k, turn)) = (m.turns.iter().enumerate()).find(|(_, turn)| turn.t_aim <= now && now < turn.t_one) else {
        return;
    };
    let (Some(ball), Some(aim)) = (turn.ball, turn.aim.as_ref()) else {
        return;
    };
    if unringed.contains(&k) || aim.ball == ball {
        return;
    }
    let from = d.pic.scene.lives.place(ball, now);
    let (dx, dy) = (aim.x - from.0, aim.y - from.1);
    let far = len(dx, dy) / BALL_R;
    let (start, end) = (ENDS.0, far - ENDS.1);
    if end - start < 2.0 * DOT.0 {
        return;
    }
    let beat = (now - turn.t_aim) / (d.bar() / 4.0);
    let head = lerp(start, end, ease(beat / RUNS));
    let tail = lerp(start, end, ease((beat - TAKEN.0) / (TAKEN.1 - TAKEN.0)));
    let (apart, r, ink) = DOT;
    let rp = drawn_r(d.z());
    let col = mix(d.pic.art.colors[turn.side.index()].map(f64::from), WHITE, 0.72);
    let mut at = start + apart * beat.fract();
    while at < head {
        // (each grows in at the head of the row and shrinks away at its tail)
        let k = ((head - at) / 0.5)
            .min((at - tail) / 0.3)
            .min((end + 0.25 - at) / 0.3)
            .clamp(0.0, 1.0);
        if k > 0.15 {
            let c = d.at(from.0 + dx * at / far, from.1 + dy * at / far);
            let (r, ink) = ((r * rp).max(1.9) * k, (ink * rp).max(1.0));
            let out = r + ink;
            let (xa, ya) = ((c.0 - out).floor().max(0.0), (c.1 - out).floor().max(0.0));
            let (xb, yb) = ((c.0 + out).ceil().min(W as f64), (c.1 + out).ceil().min(H as f64));
            if xb > xa && yb > ya {
                for y in ya as usize..yb as usize {
                    for x in xa as usize..xb as usize {
                        let off = len(x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
                        if off < out {
                            covers[y * W + x] = true;
                            let c = if off < r { col } else { INK };
                            for (o, c) in paper.px_mut(x, y).iter_mut().zip(c) {
                                *o = c.round().clamp(0.0, 255.0) as u8;
                            }
                        }
                    }
                }
            }
        }
        at += apart;
    }
}
