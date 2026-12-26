//! Bass Trombone, the stone guest: everything it brings is of white marble, and it bows before it does it.

mod fist;
mod guest;
mod march;
mod wreath;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

/// Its own two colours, the shade between them, and black: black never lies on the night floor without a pale rim.
const MARBLE: V3 = [242.0, 239.0, 232.0];
const SHADE: V3 = [190.0, 192.0, 204.0];
const SLATE: V3 = [86.0, 97.0, 111.0];
const BLACK: V3 = [34.0, 30.0, 48.0];

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => wreath::condolences(fx, s, p, b),
        Slot::Lv2 => fist::paper_beats_rock(fx, s, p, b),
        Slot::Lv3 => march::funeral_march(fx, s, p, b),
        Slot::Low => guest::slab(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "wreath" => wreath::lies(fx, s, it, b),
        "coffin" => march::waits(fx, s, it, b),
        "guest" => guest::stands(fx, s, it, b),
        _ => {}
    }
}

/// It bows to the one it is about to bury.
fn bow(s: &Scene, p: &Played, b: f64) -> Body {
    let Some(foe) = p.foe() else { return Body::SAME };
    let side = if s.foot(foe).0 >= s.foot(p.who).0 { 1.0 } else { -1.0 };
    let k = eo(seg(b, -3.9, -3.55)) * (1.0 - seg(b, -3.2, -2.9));
    Body {
        roll: 30.0 * side * k,
        squash: (1.0 + 0.05 * k, 1.0 - 0.08 * k),
        ..Body::SAME
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        return bow(s, p, b);
    }
    match p.slot {
        Slot::Ability => wreath::body(s, p, b, who),
        Slot::Lv2 => fist::body(s, p, b, who),
        Slot::Lv3 => march::body(s, p, b, who),
        Slot::Low => guest::body(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "wreath" => wreath::held(s, it, b, who),
        "coffin" => march::held(s, it, b, who),
        "guest" => guest::held(s, it, b, who),
        _ => Body::SAME,
    }
}
