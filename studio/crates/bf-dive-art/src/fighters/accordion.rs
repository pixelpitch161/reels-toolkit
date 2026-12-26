//! Accordion, the folder: Nothing stays flat: it folds the floor, the enemy, and in the end the whole stage.

use super::prelude::*;

mod bellows;
mod dolls;
mod fold;
mod page;

pub static ART: Art = Art { play, stay, body, held };

/// Its colours: magenta bellows, dark pleats with pale edges, cream keys and chrome corners.
const MAGENTA: V3 = [232.0, 44.0, 146.0];
const DEEP: V3 = [146.0, 20.0, 98.0];
const PLEAT: V3 = [46.0, 16.0, 44.0];
const PALE: V3 = [255.0, 226.0, 246.0];
const CREAM: V3 = [250.0, 242.0, 222.0];
const CHROME: V3 = [206.0, 216.0, 232.0];

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => fold::short_cut(fx, s, p, b),
        Slot::Lv2 => dolls::cut_out(fx, s, p, b),
        Slot::Lv3 => bellows::bites(fx, s, p, b),
        Slot::Low => page::turns(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "dolls" => dolls::hold_hands(fx, s, it, b),
        "bellows" => bellows::stretches(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who && p.slot != Slot::Low {
        return breathes(b, if p.slot == Slot::Ability { -1.0 } else { -2.0 });
    }
    match p.slot {
        Slot::Ability => fold::rides_in(s, p, b, who),
        Slot::Lv2 => dolls::folded(p, b, who),
        Slot::Lv3 => Body::SAME,
        Slot::Low => page::slammed(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "dolls" => dolls::feels_it(it, b, who),
        "bellows" => bellows::pulled(s, it, b, who),
        _ => Body::SAME,
    }
}

/// It breathes in from beat `from` on, wide and full, and out with the hit.
fn breathes(b: f64, from: f64) -> Body {
    let k = eo(seg(b, from, -0.15)) * (1.0 - eo(seg(b, -0.05, 0.15)));
    let out = hop(b, 0.0, 0.7);
    Body {
        squash: (1.0 + 0.2 * k - 0.14 * out, 1.0 - 0.06 * k + 0.08 * out),
        ..Body::SAME
    }
}
