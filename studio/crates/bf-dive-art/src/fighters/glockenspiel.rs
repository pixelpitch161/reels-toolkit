//! Glockenspiel, one tiny tap: ting. A pause. Then something far, far too big arrives: a cuckoo, a hotel, a tower, and the glass that
//! all of it stood in.

mod bell;
mod cuckoo;
mod globe;
mod tower;

use super::prelude::*;

/// Its own colours.
const SKY: V3 = [69.0, 184.0, 255.0];
const YELLOW: V3 = [255.0, 224.0, 46.0];
const GOLD_DARK: V3 = [206.0, 138.0, 22.0];
const GOLDEN: V3 = [255.0, 200.0, 54.0];
/// The line round the parts of what it sends.
const LINE: V3 = [52.0, 30.0, 40.0];

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => cuckoo::cuckoo(fx, s, p, b),
        Slot::Lv2 => bell::room_service(fx, s, p, b),
        Slot::Lv3 => tower::ring_the_bell(fx, s, p, b),
        Slot::Low => globe::snow_globe(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "bell" => bell::stay(fx, s, it, b),
        "snow" => globe::snow(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => cuckoo::body(s, p, b, who),
        Slot::Lv2 => bell::body(s, p, b, who),
        Slot::Lv3 => tower::body(s, p, b, who),
        Slot::Low => globe::body(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "bell" => bell::held(s, it, b, who),
        "snow" => globe::held(it, b, who),
        _ => Body::SAME,
    }
}

/// The tiny golden mallet: its head's middle at `at`, its stick away from it at angle `ang` on the screen (0 right, half a circle
/// left, clockwise), 90 long at size 1.
fn mallet(fx: &mut Fx, at: P3, ang: f64, size: f64) {
    if size < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, 0.0), size);
    let end = polar((0.0, 0.0), -ang, 90.0);
    t.rod((0.0, 0.0), end, 4.4, LINE).flat();
    t.rod((0.0, 0.0), end, 2.8, [236.0, 184.0, 118.0]);
    t.dot((0.0, 0.0), 14.0, GOLDEN).metal();
    fx.tool(t);
}

/// Ting: a small bright ring of steel and a star, `u` beats after it.
fn tinkles(fx: &mut Fx, at: P3, u: f64) {
    if let Some(k) = after(u, 0.0, 0.6) {
        fx.ring3(at, 14.0 + 60.0 * eo(k), 6.0 * (1.0 - k) + 1.0, SKY, 0.9 * (1.0 - k));
        fx.glow(at, 40.0, WHITE, 0.6 * (1.0 - k));
        for i in 0..3 {
            let way = -dmath::PI / 2.0 + 0.8 * (f64::from(i) - 1.0);
            let (x, z) = polar((0.0, 0.0), way, 26.0 + 46.0 * eo(k));
            little_star(
                fx,
                (at.0 + x, at.1 + 4.0, at.2 - z),
                12.0 * (1.0 - k),
                way,
                [220.0, 244.0, 255.0],
            );
        }
    }
}
