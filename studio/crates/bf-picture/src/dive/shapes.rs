//! A fighter's own power (the kit's `powers7`, `powers9` and `FX9`), by shape: which drawing each [`Motif`] takes and
//! how long before its strike it starts. The drawings are in [`super::lines`] (strikes along a line) and
//! [`super::rounds`] (strikes round a point), written with [`super::fx`]; what every push shows on top of them is in
//! [`super::push`]. A strike is read back from the record by [`super::powers`]; here it is only drawn.

use bf_core::dmath;
use bf_stagedive::kit::Shape;

use super::fx::{Fx, MID, Place, Tool, WHITE, ei, eo, polar, seg, up};
use super::pen::{INK, mix};
use super::powers::{Look, Motif, Play, Pop, Scene, Strike, hex};
use super::push::touch;
use super::{lines, rounds};

/// A sticky popping: a star where it sat, sparks, and the plunger (or the afterglow) thrown off tumbling.
pub(super) fn draw_pop(fx: &mut Fx, scene: &Scene, pop: &Pop, t: f64) {
    let age = if (t - pop.t).abs() < 1e-6 { 0.0 } else { t - pop.t };
    if !(0.0..0.6).contains(&age) {
        return;
    }
    let at = scene.at(pop.at);
    let way = pop.dir.map_or(dmath::PI / 2.0, |d| scene.ang(d));
    let look = pop.look.unwrap_or(Look {
        motif: Motif::Plunger,
        col: hex(0xe83a4a),
        hi: hex(0xc8a070),
    });
    let from = polar(at, way, -MID);
    let blow = touch(at, way);
    fx.star(blow, 54.0, look.col, age, 23);
    fx.flash(blow, look.col, 1.8, 95.0, age);
    fx.glow(blow, 46.0, look.col, 0.6 * (1.0 - seg(age, 0.0, 0.25)));
    fx.embers(blow, way, age, 0.5, 12, 300.0, mix(look.col, WHITE, 0.3), 23);
    fx.shock(at, 110.0, seg(age, 0.0, 0.34), look.col);
    fx.dust(at, 58.0, seg(age, 0.0, 0.5), 23);
    let u = seg(age, 0.0, 0.32);
    if u < 1.0 && look.motif == Motif::Plunger {
        // the air it lets go: a hard ring round them
        fx.ring3(
            up(at, MID),
            92.0 + 52.0 * eo(u),
            15.0 * (1.0 - u),
            mix(look.col, WHITE, 0.25),
            1.0 - u,
        );
    }
    if look.motif == Motif::Plunger {
        // (shreds of its rubber)
        fx.chips(blow, None, age, 0.6, 9, 330.0, look.col, 29);
    } else if u < 1.0 {
        // all the light it held, at once: rays out of them every way
        for i in 0..10 {
            let an = way + (f64::from(i) + 0.5) * dmath::TAU / 10.0;
            let long = if i % 2 == 0 { 74.0 } else { 44.0 };
            let from = 60.0 + 60.0 * eo(u);
            let page = Place::facing(up(at, MID), 0.0);
            let ray = |d: f64| page.point(polar((0.0, 0.0), an, d));
            fx.beam(
                ray(from),
                ray(from + long * (1.0 - 0.6 * u)),
                12.0 * (1.0 - u) + 1.0,
                if i % 2 == 0 { look.col } else { look.hi },
                1.0 - 0.6 * u,
            );
        }
        fx.pool(at, 130.0, look.col, 1.2 * (1.0 - u));
    }
    // what sat there flies off the way it came, up and over
    let p = up(
        polar(from, way, -170.0 * age),
        (MID + 150.0 * age - 420.0 * age * age).max(8.0),
    );
    let size = 1.0 - seg(age, 0.45, 0.6);
    if look.motif == Motif::Plunger {
        fx.tool(plunger(Place::along(p, way + age * 14.0), look, 1.3 * size, 0.0));
    } else {
        fx.shot(&[p], 11.0 * size, look.col);
    }
}

/// The Cornet's plunger, its cup toward its place's right, its rubber pressed flat by `flat` (0 to 1).
pub(super) fn plunger(place: Place, look: Look, size: f64, flat: f64) -> Tool {
    let mut tool = Tool::new(place);
    let q = |x: f64, y: f64| (x * size, y * size);
    // (pressed on, the cup is shorter and its lip wider)
    let (deep, wide) = (1.0 - 0.45 * flat, 1.0 + 0.28 * flat);
    let x = |x: f64| 8.0 + (x - 8.0) * deep;
    tool.rod(q(-62.0, 0.0), q(x(-14.0), 0.0), 4.6 * size, look.hi)
        .dot(q(-62.0, 0.0), 5.6 * size, mix(look.hi, WHITE, 0.25))
        .slab(
            &[
                q(x(-20.0), -8.0),
                q(x(-13.0), -16.0),
                q(x(-3.0), -21.0),
                q(8.0, -26.0 * wide),
                q(8.0, 26.0 * wide),
                q(x(-3.0), 21.0),
                q(x(-13.0), 16.0),
                q(x(-20.0), 8.0),
            ],
            look.col,
        )
        .rod(q(x(-8.0), 13.0), q(x(2.0), 17.0), 2.4 * size, mix(look.col, WHITE, 0.7))
        .oval(q(8.0, 0.0), 5.5 * size, 26.0 * wide * size, mix(look.col, INK, 0.35));
    tool
}

/// How long before its strike a motif's drawing starts (what flies to the target, winds up or swells).
pub(super) fn lead(motif: Motif) -> f64 {
    use Motif::*;
    match motif {
        Lightning | Pads => 0.06,
        Hum | Rests => 0.1,
        Lever | Piercing => 0.12,
        BowBlade | Flame | Lance => 0.14,
        Rake => 0.15,
        Pipes => 0.16,
        Endpin | Foghorn | Paradiddle | Steamroller | Walking => 0.2,
        Bell => 0.25,
        Embrace => 0.28,
        Blasts | Cables | Hammer | Keys | Pick | Plunger | Swan | Twelfth | Wings => 0.3,
        Bellows | Serpent | UBend => 0.32,
        Strings => 0.34,
        Drill | Hornets | WreckingBall => 0.35,
        Tiptoe | Triad => 0.36,
        Afterglow | Bag | TuningA => 0.4,
        Kettles => 0.42,
        Echo | LiveWire | Record => 0.45,
        Cobra | Drumheads | Surf => 0.5,
        Mallets => 0.55,
        BeachBall | Shell => 0.62,
    }
}

/// How long a strike's tool takes to go once the play's next one winds up, seconds.
pub(super) const GOING: f64 = 0.12;

/// One strike of a fighter's own power in its own look, its lead-in ([`lead`]) starting no earlier than the mover
/// came onto the square it strikes from ([`Strike::tool_age`]).
pub(super) fn draw_strike(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, t: f64) {
    let Some(look) = p.look else {
        return;
    };
    let age = s.tool_age(t, lead(look.motif));
    if !(-0.9..1.3).contains(&age) {
        return;
    }
    // (two strikes' tools never stand in one another: this one's shrinks away as the next one's comes; light and dust
    // live on)
    let next = s.next_winds_up(lead(look.motif));
    fx.solid = 1.0 - ei(seg(t, next, next + GOING));
    match look.motif.shape() {
        Shape::Shove => lines::shove(fx, scene, p, s, look, age, t),
        Shape::Stomp => rounds::stomp(fx, scene, p, s, look, age, t),
        Shape::Pierce => lines::pierce(fx, scene, p, s, look, age, t),
        Shape::Lob => rounds::lob(fx, scene, p, s, look, age),
        Shape::Fan => lines::fan(fx, scene, p, s, look, age, t),
        Shape::Chain => lines::chain(fx, scene, s, look, age, t),
        Shape::Hook => lines::hook(fx, scene, p, s, look, age, t),
        Shape::Throw => rounds::embrace(fx, scene, p, s, look, age),
        Shape::Swap => rounds::swap(fx, scene, p, s, look, age, t),
        Shape::Spin => rounds::spin(fx, scene, s, look, age, t),
        Shape::Crack => rounds::crack(fx, scene, s, look, age),
        Shape::Wall => rounds::wall(fx, scene, s, look, age, t),
        Shape::Slick => lines::surf(fx, scene, p, s, look, age),
        Shape::Sticky => rounds::sticky(fx, scene, s, look, age, t),
    }
    fx.solid = 1.0;
}
