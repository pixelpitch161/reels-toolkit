//! The bowler hat. It sits on the ball, over its ring; it hops when the umbrella pops and turns a somersault when its
//! wearer is hit hard; when its wearer is blown away it stays behind and floats down like a leaf; and when its wearer
//! is knocked out it comes down on what is left (`wreck.rs`).

use bf_core::dmath::{self, PI, TAU};

use super::kit::{P2, ease, lerp, see};
use super::scene::{Scene, arch};
use super::track::Mode;
use super::{flight, hold, storm, wreck};
use bf_picture::scene::to_world;

/// A blow this hard sends it up (the engine's damage, 100 to a fighter), for this long.
const HARD: f64 = 5.0;
const TUMBLES: f64 = 0.7;

/// Where its brim's middle is, how it is turned, and whether it is on the ball (what is before the ball then hides
/// it), and how many times its size.
pub(super) fn at(s: &Scene) -> Option<(P2, f64, bool, f64)> {
    let b = s.mine();
    let g = &s.p.show.grid;
    if s.me.shattered {
        // it comes down on the floor where its wearer was
        let age = s.t - s.p.t_ko;
        if age < 0.0 || s.t >= g.t_glide - 0.12 {
            return None;
        }
        let q = s.p.p_ko[s.k];
        let from = see(s.cam, to_world(q[0], q[1], 0.6)).0;
        let to = wreck::top(s);
        let up = 40.0 * dmath::sin(PI / 2.0 * (age / 0.35).min(1.0));
        let down = ((age - 0.35) / 2.6).clamp(0.0, 1.0);
        let sway = (1.0 - down) * dmath::sin(age * 3.1);
        let on = ease(down);
        // (and at the very end it goes back where it belongs)
        let back = ease((s.t - g.t_reassemble) / (g.t_glide - 0.12 - g.t_reassemble));
        let x = lerp(lerp(from.0, to.0, on) + 24.0 * sway, from.0, back);
        let y = lerp(lerp(from.1 - 24.0 - up, to.1, down * down), from.1 - 24.0, back);
        return Some(((x, y), 0.4 * sway + 0.16 * on * (1.0 - back), false, 1.0));
    }
    if !s.me.vis && !matches!(s.tr.mode(s.t).1, Mode::Flight(_)) {
        return None;
    }
    let top = hold::crown(s, &b);
    let mut sits = (top.0, top.1 + 4.0);
    let mut turn = 0.05 * dmath::sin(s.t / s.beat() * PI);
    if s.t >= s.p.t_ko {
        // it won: the hat goes up, head over heels, and is lifted to the house
        let within = |q: f64, w: (f64, f64)| (w.0..w.1).contains(&q).then(|| (q - w.0) / (w.1 - w.0));
        let q = hold::turn(s.p, s.t).unwrap_or(0.0);
        if let Some(u) = within(q, hold::LIFTS) {
            let k = ease(u / 0.14) * (1.0 - ease((u - 0.8) / 0.14));
            return Some(((sits.0 + 21.0 * k, sits.1 - 17.0 * k), 0.42 * k, true, 1.0));
        }
        if let Some(u) = within(q, hold::TOSSES) {
            return Some(((sits.0, sits.1 - 44.0 * arch(u)), TAU * u, true, 1.0));
        }
        return Some((sits, turn, true, 1.0));
    }
    match s.tr.mode(s.t).1 {
        Mode::Flight(i) => {
            if let Some((q, a, k)) = flight::hat(s, &s.tr.flights[i], sits) {
                return Some((q, a, false, k));
            }
        }
        Mode::Storm(i) => {
            let (dx, dy, a) = storm::hat(s, &s.tr.storms[i]);
            sits = (sits.0 + dx, sits.1 + dy);
            turn += a;
        }
        _ => {}
    }
    if let Some(&(t0, hurt)) = s.tr.blows.iter().rev().find(|q| q.0 <= s.t)
        && hurt >= HARD
        && s.t - t0 < TUMBLES
    {
        let u = (s.t - t0) / TUMBLES;
        return Some(((sits.0, sits.1 - 46.0 * arch(u)), lerp(0.0, TAU, u), true, 1.0));
    }
    if let Some(q) = s.tr.pops.iter().rev().find(|q| q.t <= s.t) {
        sits.1 -= if q.big { 13.0 } else { 8.0 } * arch((s.t - q.t) / 0.24);
    }
    Some((sits, turn, true, 1.0))
}
