//! Cimbasso, the falling scenery: a house front with one open window, a pane of glass nobody sees, four doors with nothing behind
//! them, and a red curtain.

mod doors;
mod glass;
mod house;
mod velvet;

use super::prelude::*;

pub static ART: Art = Art {
    play,
    stay: glass::stays,
    body,
    held: glass::held,
};

/// Its own two colours: limelight, and the raw planks of everything painted.
const LIME: V3 = [198.0, 244.0, 50.0];
const PLANK: V3 = [217.0, 160.0, 102.0];

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => house::house_down(fx, s, p, b),
        Slot::Lv2 => glass::slides_in(fx, s, p, b),
        Slot::Lv3 => doors::wrong_door(fx, s, p, b),
        Slot::Low => velvet::intermission(fx, s, p, b),
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => house::body(s, p, b, who),
        Slot::Lv2 => glass::body(s, p, b, who),
        Slot::Lv3 => doors::body(s, p, b, who),
        Slot::Low => velvet::body(s, p, b, who),
    }
}
