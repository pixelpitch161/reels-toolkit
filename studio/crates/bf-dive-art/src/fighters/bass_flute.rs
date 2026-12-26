//! Bass Flute, the gentleman with the umbrella: somebody becomes a tent, somebody a fishbowl, a taxi goes through a puddle, and it
//! rains a cat and a dog.

mod animals;
mod cloud;
mod pets;
mod taxi;
mod umbrella;

use super::prelude::*;

/// Its own colours.
const COBALT: V3 = [47.0, 98.0, 255.0];
const CRIMSON: V3 = [181.0, 18.0, 58.0];

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => umbrella::pop_up(fx, s, p, b),
        Slot::Lv2 => cloud::sails(fx, s, p, b),
        Slot::Lv3 => taxi::taxi(fx, s, p, b),
        _ => pets::cats_and_dogs(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "cloud" => cloud::stay(fx, s, it, b),
        "wet" => taxi::wet(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => umbrella::body(s, p, b, who),
        Slot::Lv3 => taxi::body(s, p, b, who),
        Slot::Low => pets::body(s, p, b, who),
        _ => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "cloud" => cloud::held(s, it, b, who),
        _ => Body::SAME,
    }
}
