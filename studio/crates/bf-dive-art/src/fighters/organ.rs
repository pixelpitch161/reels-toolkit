//! Organ, the haunted cathedral: It hardly moves; its ghosts do the work, and two eyes in the dark show you where they are hiding.

mod ghost;
mod pipes;

use super::prelude::*;
use ghost::{Flight, LEAVES, SLIME};
use pipes::{Peeps, SILVER, front, haunted};

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => haunted_pipes(fx, s, p, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => flown_through(s, p, b, who),
        _ => Body::SAME,
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "pipe" => the_pipe(fx, s, it, b),
        _ => {}
    }
}

fn held(_: &Scene, _: &Stay, _: f64, _: usize) -> Body {
    Body::SAME
}

/// What turns pale.
const CHALK: V3 = [242.0, 246.0, 250.0];

/// `u` (0 to 1) begun and ended softly.
fn soft(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Pale with fright, and shivering, `k` (0 to 1) of it.
fn pale(s: &Scene, who: usize, k: f64, b: f64) -> Body {
    Body {
        tint: dyed(s.color(who), CHALK, 0.8 * k),
        glow: 0.28 * k,
        by: (4.6 * k * wave(8.0 * b), 0.0, 0.0),
        ..Body::SAME
    }
}

// ---- Haunted pipes

/// When the new pipe comes up.
const RISES: f64 = -1.4;

/// How much of a pipe that came up `b` beats ago is out: it shoots up too far and falls back.
fn out(b: f64) -> f64 {
    spring(seg(b, 0.0, 0.7))
}

fn flown_through(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(f) = Flight::of(s, p) else { return Body::SAME };
    let Some(i) = f.through.iter().position(|&v| v == who) else {
        return Body::SAME;
    };
    let b = b - f.meets(s, i);
    let k = seg(b, 0.0, 0.06) * (1.0 - seg(b, 1.1, 1.7));
    let blown = 0.12 * hop(b, 0.0, 0.35);
    Body {
        squash: (1.0 - blown, 1.0 + blown),
        ..pale(s, who, k, b)
    }
}

fn haunted_pipes(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(f) = Flight::of(s, p) else { return };
    let seed = p.sn * 53;
    // the Organ plays its chord
    let k = seg(b, -3.9, -3.0) * (1.0 - seg(b, 0.9, 1.5));
    front(fx, s.foot(p.who), k, there(b, -0.7, 0.5, 0.2), b);
    if b < 0.0 {
        haunted(
            fx,
            f.to,
            out(b - RISES),
            0.0,
            Peeps {
                open: -1.0,
                at: (0.0, 0.0),
            },
        );
    }
    if let Some(u) = after(b, RISES, 0.9) {
        fx.dust(f.to, 84.0, u, seed.into());
        fx.chips(
            up(f.to, 8.0),
            None,
            (b - RISES) * s.beat,
            0.6,
            7,
            300.0,
            CRUMB,
            seed.into(),
        );
    }
    f.draw(fx, b);
    for (i, &v) in f.through.iter().enumerate() {
        let b = b - f.meets(s, i);
        let (mid, seed) = (s.mid(v), seed + 7 * i as u32);
        if b >= 0.0 {
            let size = if i == 0 { 1.2 } else { 0.9 };
            fx.blow(
                up(s.foot(v), MID + 8.0),
                None,
                mix(SLIME, WHITE, 0.45),
                size,
                b * s.beat,
                seed.into(),
            );
        }
        if let Some(u) = after(b, 0.0, 1.0) {
            cloud(fx, mid, 74.0, 6, mix(SLIME, WHITE, 0.7), u, seed);
        }
    }
    // a hollow plop, and mist out of its top
    if let Some(u) = after(b, 0.46, 0.8) {
        let top = up(f.to, pipes::HIGH * std::f64::consts::SQRT_2);
        cloud(fx, top, 52.0, 5, mix(SLIME, WHITE, 0.6), u, seed + 3);
        fx.ring3(top, 30.0 + 46.0 * eo(u), 12.0 * (1.0 - u), SLIME, 1.0 - u);
    }
}

/// The pipe that stays, two eyes in its mouth.
fn the_pipe(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&q) = it.came.sq.first() else { return };
    let at = s.at(q);
    let leaves = it.all("leaves").next().map(|t| t.b + LEAVES);
    let gone = leaves.unwrap_or(it.goes);
    // (it wobbles as the ghost dives in, ducks while it waits, so that it hides nobody, and comes up again to let it out)
    let ducks = soft(seg(b, 1.0, 1.5)) * (1.0 - spring(seg(b, gone - 0.55, gone)));
    let k = (1.0 - 0.32 * ducks) * (1.0 - ei(seg(b, it.goes + 0.1, it.goes + 0.6)));
    let lean = 0.1 * wave(1.6 * (b - 0.45)) * there(b, 0.45, 1.6, 0.05).min(1.0 - seg(b, 0.5, 1.6));
    let swells = leaves.map_or(0.0, |t| 0.08 * hop(b, t - 0.3, t + 0.15));
    let blinks = |t: f64| hop(b, t - 0.09, t + 0.09);
    let some = (0..4_u32).map(|i| blinks(1.6 + 2.6 * f64::from(i) + 0.8 * dice(it.id, i.into())));
    let shut = some.chain(leaves.iter().flat_map(|t| [blinks(t - 1.1), blinks(t - 0.75)]));
    let open = seg(b, 0.75, 0.95) * (1.0 - shut.fold(0.0, f64::max));
    // (it looks at whoever is nearest)
    let next = s.nearest(at, 900.0, |v| v == it.by).map_or(at, |v| s.foot(v));
    let looks = |d: f64| (d / 90.0).clamp(-1.0, 1.0);
    let peeps = Peeps {
        open: if b < 0.7 || b >= gone { -1.0 } else { open.max(0.17) },
        at: (looks(next.0 - at.0), looks(at.1 - next.1)),
    };
    haunted(fx, at, k * (1.0 + swells), lean, peeps);
    if let Some(u) = after(b, it.goes + 0.1, 0.9) {
        fx.dust(at, 80.0, u, u64::from(it.id) + 5);
        fx.chips(up(at, 8.0), None, u * 0.9 * s.beat, 0.6, 5, 240.0, SILVER, it.id.into());
    }
}
