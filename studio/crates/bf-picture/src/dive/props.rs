//! What stands, lies and happens on the stage beside the fighters and their attacks ([`Extras::things`]): fires, glass,
//! wires, bumpers, a kettle drum, a nest of hornets; and the small moments of light that say something just happened.
//! What sits on a ball is in [`super::signs`]; both are drawn from here ([`draw`]).

use bf_core::dmath;

use super::air::P3;
use super::cue::{Extras, Kind, Place as Where, Thing};
use super::fighters::Fighters;
use super::fx::{Fx, MID, Place, Tool, WHITE, bump, eo, lerp, polar, seg, up};
use super::geo::Geo;
use super::lines;
use super::pen::{INK, mix};
use super::scene::Now;
use super::show::ShowNow;
use super::signs::{self, FIRE};
use crate::bold::px::rnd;
use crate::camera::V3;

/// Gold and brass, and polished steel.
const GOLD: V3 = [255.0, 214.0, 60.0];
const STEEL: V3 = [178.0, 186.0, 205.0];

/// A [`Thing`] as it is at one moment.
pub(super) struct Shown {
    /// The floor point under it.
    pub(super) foot: (f64, f64),
    /// How high over the boards it is: on a fighter, as high as that one is off its feet.
    pub(super) h: f64,
    /// Whether it is on a fighter.
    pub(super) on: bool,
    /// Where it leads to, if it leads anywhere: a cable, a bolt.
    pub(super) to: Option<P3>,
    /// Pixels a floor unit there.
    pub(super) px: f64,
    pub(super) col: V3,
    /// How strong it is, whether it is on its way out, and for how long it has been over (below 0: it isn't yet).
    pub(super) k: f64,
    pub(super) going: bool,
    pub(super) over: f64,
    pub(super) size: f64,
    pub(super) seed: u64,
    /// The time in seconds, and in beats; the picture's time, which waits while a hit holds; and how long a beat is.
    pub(super) t: f64,
    pub(super) b: f64,
    pub(super) tp: f64,
    pub(super) beat: f64,
}

impl Shown {
    /// 1 on the beat, falling until the next.
    pub(super) fn pulse(&self) -> f64 {
        dmath::exp(-(self.b - self.b.floor()) * 3.0)
    }
}

/// Draws all of `extras`' signs and things at this moment.
pub(super) fn draw(fx: &mut Fx, extras: &Extras, now: &Now, fighters: &Fighters, geo: &Geo) {
    for thing in &extras.things {
        if let Some(s) = shown(thing, now, fighters, geo) {
            one(fx, &thing.what, &s);
        }
    }
}

/// Draws `what` as it is now.
fn one(fx: &mut Fx, what: &Kind, s: &Shown) {
    match what {
        Kind::Fire => fire(fx, s),
        Kind::Shards => shards(fx, s),
        Kind::String => string(fx, s),
        Kind::Wire { upright } => wire(fx, s, *upright),
        Kind::Bar => bar(fx, s),
        Kind::Bumper { hit } => bumper(fx, s, hit.at(s.tp)),
        Kind::Kettle { boom } => kettle(fx, s, boom.map(|t| (t - s.tp) / s.beat)),
        Kind::Hive => hive(fx, s),
        Kind::Spout => spout(fx, s),
        Kind::Note => note(fx, s),
        Kind::Ring => fx.shock(s.foot, 150.0 * s.size, 1.0 - s.k, s.col),
        Kind::Glow => {
            fx.glow(up(s.foot, s.h + MID), 70.0 * s.size, s.col, 0.5 * s.k);
            fx.lit(up(s.foot, s.h + 90.0), s.col, 1.4 * s.k, 110.0 * s.size);
        }
        Kind::Pool => fx.pool(s.foot, 100.0 * s.size, s.col, s.k),
        Kind::Puff => fx.puff(up(s.foot, s.h + 20.0), 60.0 * s.size, s.col, 1.0 - s.k, s.seed),
        Kind::Sparks => {
            let (mid, way) = (up(s.foot, s.h + MID), -dmath::PI / 2.0);
            fx.embers(mid, way, (1.0 - s.k) * 0.7, 0.7, 26, 330.0 * s.size, s.col, s.seed);
        }
        Kind::Burst => burst(fx, s),
        Kind::Bolt { .. } => bolt(fx, s),
        sign => signs::draw(fx, sign, s),
    }
}

/// Turns the show's lamps onto the spotlights of `extras` that are on at `tp`.
pub(super) fn aim_spots(show: &mut ShowNow, extras: &Extras, tp: f64, geo: &Geo) {
    for (i, spot) in extras.spots.iter().enumerate() {
        let k = spot.k.at(tp).min(1.0);
        if k > 0.0 {
            show.spot(i, geo.tc(spot.x.at(tp), spot.y.at(tp)), spot.col, k, spot.r);
        }
    }
}

/// Where the spotlights of `extras` fall on the boards at `tp`: a disc of light with a pale rim, and what stands in it lit.
pub(super) fn draw_spots(fx: &mut Fx, extras: &Extras, tp: f64, geo: &Geo) {
    for spot in &extras.spots {
        let (k, r) = (spot.k.at(tp).min(1.0), spot.r);
        if k <= 0.0 {
            continue;
        }
        let (to, pale) = (geo.tc(spot.x.at(tp), spot.y.at(tp)), mix(spot.col, WHITE, 0.4));
        fx.pool(to, 92.0 * r, spot.col, 0.95 * k);
        fx.pool(to, 74.0 * r, pale, 0.55 * k);
        fx.light().ring(to, 74.0 * r, 5.0, pale, 0.5 * k);
        fx.lit((to.0, to.1 + 26.0, 210.0), spot.col, 3.4 * k, 125.0 * r);
    }
}

/// `thing` as it is now, unless it isn't there: what is on a fighter goes when the crowd has that one.
fn shown(thing: &Thing, now: &Now, fighters: &Fighters, geo: &Geo) -> Option<Shown> {
    let tp = now.tp;
    let k = thing.k.at(tp);
    let over = tp - thing.k.over();
    let lingers = matches!(thing.what, Kind::Ice) && (0.0..signs::THAWS).contains(&over);
    if k <= 0.0 && !lingers {
        return None;
    }
    let ball = |f: usize| fighters.drawn3(f, tp).map(|b| b.0);
    let (foot, h) = match &thing.at {
        Where::On(f) => {
            let (x, y, h) = ball(*f)?;
            ((x, y), (h - MID).max(0.0))
        }
        Where::At(x, y) => (geo.tc(x.at(tp), y.at(tp)), 0.0),
    };
    let to = match &thing.what {
        Kind::Cable { to } => Some(ball(*to)?),
        Kind::Bolt { to } => Some(up(geo.tc(to.0, to.1), MID)),
        _ => None,
    };
    let px = now.view.px_per_unit(foot.0, foot.1, h + MID);
    Some(Shown {
        foot,
        h,
        on: matches!(thing.at, Where::On(_)),
        to,
        px,
        col: thing.col,
        k,
        going: thing.k.at(tp - 0.04) > k,
        over,
        size: thing.size.at(tp) * grown(&thing.what, px),
        seed: thing.seed,
        t: now.t,
        b: now.t / now.beat,
        tp,
        beat: now.beat,
    })
}

/// How much bigger `what` is drawn where a floor unit has only `px` pixels, so that it still reads on a big stage seen
/// whole. What floats over a head has more room than what sits on a ball or a square.
fn grown(what: &Kind, px: f64) -> f64 {
    use Kind::*;
    let floats = matches!(what, Stars | Up | Down | Mute | Satellite | Crown | Chord | Note);
    (0.42 / px).clamp(1.0, if floats { 1.8 } else { 1.25 })
}

/// Flames on a square.
fn fire(fx: &mut Fx, s: &Shown) {
    let k = s.k.min(1.0);
    for i in 0..4u64 {
        let a = dmath::TAU * (i as f64 / 4.0 + 0.2 * rnd(s.seed, i));
        let q = polar(s.foot, a, 23.0 * s.size);
        let h = (42.0 + 24.0 * rnd(s.seed, 9 + i)) * s.size * k;
        lines::fire(fx, (q.0, q.1, s.h), 32.0 * s.size, h, 0.0, FIRE, s.t, s.seed * 5 + i);
    }
    // the boards char under it
    fx.floor()
        .ellipse(s.foot, 36.0 * s.size, 30.0 * s.size, [22.0, 12.0, 16.0], 0.45 * k);
    fx.pool(s.foot, 66.0 * s.size, [255.0, 120.0, 30.0], 0.6 * k);
    fx.lit(up(s.foot, s.h + 60.0), [255.0, 130.0, 40.0], 0.6 * k, 90.0);
    fx.glow(up(s.foot, s.h + 30.0), 46.0 * s.size, [255.0, 120.0, 30.0], 0.2 * k);
}

/// Broken glass lying about, winking.
fn shards(fx: &mut Fx, s: &Shown) {
    let k = s.k.min(1.0);
    for i in 0..9u64 {
        // (spread over the square, one in each ninth of it)
        let cell = ((i % 3) as f64 - 1.0, (i / 3) as f64 - 1.0);
        let off = |j: u64| 17.0 * (rnd(s.seed, j + i) - 0.5);
        let q = (s.foot.0 + 27.0 * cell.0 + off(0), s.foot.1 + 26.0 * cell.1 + off(30));
        let r = (9.0 + 10.0 * rnd(s.seed, 60 + i)) * k * s.size;
        let a = dmath::TAU * rnd(s.seed, 90 + i);
        // each leans on its long edge
        let mut one = Tool::new(Place::level(up(q, 3.0 + 4.0 * rnd(s.seed, 120 + i)), a));
        let pale = rnd(s.seed, 150 + i);
        one.slab(
            &[
                (1.15 * r, 0.0),
                (0.1 * r, 0.42 * r),
                (-0.75 * r, 0.3 * r),
                (-0.35 * r, -0.5 * r),
            ],
            mix(s.col, WHITE, 0.10 + 0.4 * pale),
        )
        .slab(
            &[(1.15 * r, 0.0), (-0.1 * r, 0.05 * r), (-0.35 * r, -0.5 * r)],
            mix(s.col, WHITE, 0.75),
        )
        .flat();
        fx.tool(one);
        let wink = bump(seg((s.b / 4.0 + rnd(s.seed, 200 + i)).rem_euclid(1.0), 0.0, 0.14));
        fx.glow(up(q, 9.0), 17.0, WHITE, 0.8 * wink * k);
    }
    fx.pool(s.foot, 56.0 * s.size, s.col, 0.35 * k);
}

/// One string of a fence, from the boards up, still trembling, a knob at each end.
fn string(fx: &mut Fx, s: &Shown) {
    let k = s.k.min(1.0);
    let h = 122.0 * s.size * k;
    let sway = 4.0 * dmath::sin(s.b * dmath::PI * 5.0 + s.seed as f64);
    let at = |u: f64| (s.foot.0 + sway * bump(u), s.foot.1, h * u);
    let line: Vec<_> = (0..=8).map(|i| (at(f64::from(i) / 8.0), 3.2)).collect();
    fx.pipe(&line, s.col, 0.28);
    for (h, r) in [(3.0, 12.0), (h, 8.0)] {
        let mut knob = Tool::new(Place::level(up(s.foot, h), 0.0));
        knob.dot((0.0, 0.0), r * s.size, mix(s.col, INK, 0.30)).metal();
        fx.tool(knob);
    }
    fx.glow(up(s.foot, 0.55 * h), 40.0, s.col, 0.20 * k);
    fx.pool(s.foot, 46.0, s.col, 0.7 * k);
}

/// A live wire lying over the square, sparking, a peg at each end.
fn wire(fx: &mut Fx, s: &Shown, upright: bool) {
    let k = s.k.min(1.0);
    let half = 44.0;
    let at = |u: f64, off: f64, h: f64| {
        let along = -half + 2.0 * half * u;
        if upright {
            (s.foot.0 + off, s.foot.1 + along, h)
        } else {
            (s.foot.0 + along, s.foot.1 + off, h)
        }
    };
    let wave = |u: f64| 7.0 * dmath::sin(dmath::TAU * u + s.seed as f64) * bump(u);
    let cable: Vec<_> = (0..=8)
        .map(|i| {
            let u = f64::from(i) / 8.0;
            (at(u, wave(u), 6.0), 3.4 * k)
        })
        .collect();
    fx.pipe(&cable, [58.0, 60.0, 92.0], 0.0);
    for u in [0.0, 1.0] {
        let mut peg = Tool::new(Place::level(at(u, 0.0, 12.0), 0.0));
        peg.dot((0.0, 0.0), 7.5 * k * s.size, mix(STEEL, INK, 0.2)).metal();
        fx.tool(peg);
    }
    // the arc over it stands off it, now to this side and now to that; it jumps six times a beat
    let flick = (6.0 * s.b).floor() as u64 + 7 * s.seed;
    let arc: Vec<P3> = (0..=5)
        .map(|i| {
            let u = f64::from(i) / 5.0;
            let side = if (u64::from(i as u32) + flick).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            let off = side * bump(u) * (7.0 + 7.0 * rnd(flick, 10 + i as u64));
            at(u, wave(u) + off, 14.0 + 10.0 * bump(u))
        })
        .collect();
    fx.bolt(&arc, 5.5, s.col, k, flick);
    fx.pool(s.foot, 54.0, s.col, (0.4 + 0.3 * rnd(flick, 1)) * k);
}

/// A wooden bar of a marimba over its square.
fn bar(fx: &mut Fx, s: &Shown) {
    let k = s.k.min(1.0);
    let (w, h) = (43.0 * k, 26.0 * s.size * k);
    let mut bar = Tool::new(Place::level(up(s.foot, 8.0), 0.0));
    // its front edge, its top, the light on it, and the two holes its cords go through
    bar.slab(
        &[(-w, -h - 8.0), (w, -h - 8.0), (w, -h), (-w, -h)],
        mix(s.col, INK, 0.5),
    )
    .slab(&[(-w, -h), (w, -h), (w, h), (-w, h)], s.col)
    .slab(
        &[(-w, 0.40 * h), (w, 0.40 * h), (w, 0.80 * h), (-w, 0.80 * h)],
        mix(s.col, WHITE, 0.38),
    )
    .flat();
    for x in [-0.76, 0.76] {
        bar.dot((x * w, -0.25 * h), 4.6, [64.0, 36.0, 38.0]).flat();
    }
    fx.tool(bar);
    fx.pool(s.foot, 56.0, s.col, (0.35 + 0.35 * s.pulse()) * k);
}

/// A pinball bumper: a post with a lit cap, which jumps when somebody is thrown into it (`hit` 1).
fn bumper(fx: &mut Fx, s: &Shown, hit: f64) {
    let u = s.k.min(1.0);
    let (r, h) = (31.0 * s.size * (1.0 + 0.2 * hit), 40.0 * u);
    fx.pipe(
        &[(up(s.foot, 0.0), 0.72 * r), (up(s.foot, h), 0.72 * r)],
        mix(s.col, INK, 0.40),
        0.18,
    );
    let mut cap = Tool::new(Place::level(up(s.foot, h + 4.0), 0.0));
    cap.oval((0.0, 0.0), r, r, s.col)
        .oval((0.0, 0.0), 0.68 * r, 0.68 * r, WHITE)
        .oval(
            (0.0, 0.0),
            0.40 * r,
            0.40 * r,
            mix(s.col, WHITE, (0.35 * s.pulse()).max(hit)),
        )
        .hot();
    fx.tool(cap);
    fx.glow(
        up(s.foot, h + 10.0),
        44.0 * s.size,
        s.col,
        (0.25 + 0.3 * s.pulse() + 0.5 * hit) * u,
    );
    fx.pool(s.foot, 58.0 * s.size, s.col, 0.6 * u);
    fx.lit(up(s.foot, h + 50.0), s.col, 1.2 * hit * u, 90.0);
}

/// A kettle drum on its feet: a copper bowl under a skin. It trembles, louder and louder, for the last `left` beats
/// before it booms.
fn kettle(fx: &mut Fx, s: &Shown, left: Option<f64>) {
    let u = eo(s.k.min(1.0)) * s.size;
    let near = left.map_or(0.0, |b| if b < 0.0 { 0.0 } else { 1.0 - seg(b, 0.0, 2.0) });
    let shake = 2.2 * near * dmath::sin(25.0 * s.b);
    let at = (s.foot.0 + shake, s.foot.1 + 6.0, 34.0 * u);
    let q = |x: f64, y: f64| (x * u, y * u);
    let mut drum = Tool::new(Place::facing(at, 0.0));
    // three feet under it
    for (x, y) in [(-24.0, -36.0), (0.0, -42.0), (24.0, -36.0)] {
        drum.rod(q(0.55 * x, -18.0), q(x, y), 2.6 * u, mix(STEEL, INK, 0.35))
            .dot(q(x, y), 4.2 * u, [44.0, 40.0, 56.0]);
    }
    // the bowl, its lit side and its dark one
    let bowl = |w: f64, deep: f64, from: f64, to: f64| -> Vec<(f64, f64)> {
        let point = |i: u32| {
            let a = dmath::PI * lerp(from, to, f64::from(i) / 12.0);
            q(-w * dmath::cos(a), 12.0 - deep * dmath::sin(a))
        };
        (0..=12).map(point).collect()
    };
    let mut dark = bowl(36.0, 44.0, 0.52, 1.0);
    dark.extend(bowl(20.0, 40.0, 0.52, 1.0).into_iter().rev());
    let mut lit = bowl(29.0, 36.0, 0.08, 0.34);
    lit.extend(bowl(22.0, 30.0, 0.08, 0.34).into_iter().rev());
    drum.slab(&bowl(36.0, 44.0, 0.0, 1.0), s.col)
        .slab(&dark, mix(s.col, [70.0, 20.0, 30.0], 0.55))
        .flat()
        .slab(&lit, mix(s.col, WHITE, 0.6))
        .flat();
    // the hoop, its screws and the skin
    drum.oval(q(0.0, 13.0), 39.0 * u, 26.5 * u, mix(s.col, INK, 0.38));
    for i in 0..6 {
        let a = dmath::PI * (1.0 + f64::from(i) / 5.0);
        let p = q(37.0 * dmath::cos(a), 13.0 + 25.0 * dmath::sin(a));
        drum.dot(p, 3.4 * u, mix(STEEL, WHITE, 0.3));
    }
    let skin = mix([236.0, 221.0, 196.0], WHITE, 0.8 * near * s.pulse());
    drum.oval(q(0.0, 14.0), 34.5 * u, 22.5 * u, skin)
        .oval(q(-7.0, 19.0), 18.0 * u, 9.0 * u, mix(skin, WHITE, 0.45))
        .flat();
    fx.tool(drum);
    fx.floor()
        .ellipse((s.foot.0, s.foot.1 + 14.0), 36.0 * u, 26.0 * u, INK, 0.4);
    fx.pool(
        s.foot,
        64.0 * s.size,
        s.col,
        0.35 * s.k.min(1.0) + 0.7 * near * s.pulse(),
    );
    if near > 0.0 {
        fx.glow(up(s.foot, 56.0), 52.0 * s.size, s.col, 0.5 * near * s.pulse());
        fx.light()
            .ring(s.foot, 52.0 + 10.0 * near, 3.0, s.col, 0.7 * near * s.pulse());
    }
}

/// A hornets' nest, the hornets going round it.
fn hive(fx: &mut Fx, s: &Shown) {
    let u = s.k.min(1.0) * s.size;
    let mut nest = Tool::new(Place::facing(up(s.foot, 32.0 * u), 0.06 * dmath::sin(6.0 * s.b)));
    for (i, w) in [17.0, 25.0, 29.0, 26.0, 18.0, 9.0].into_iter().enumerate() {
        let c = if i % 2 == 0 { s.col } else { mix(s.col, INK, 0.28) };
        nest.oval((0.0, (-24.0 + 12.5 * i as f64) * u), w * u, 9.5 * u, c);
    }
    nest.dot((0.0, -9.0 * u), 7.0 * u, [40.0, 26.0, 22.0]);
    fx.tool(nest);
    for i in 0..6u64 {
        let a = dmath::TAU * (0.45 * s.b + i as f64 / 6.0) + rnd(s.seed, i);
        let q = (
            s.foot.0 + 56.0 * s.size * dmath::cos(a),
            s.foot.1 + 34.0 * s.size * dmath::sin(a),
            48.0 + 18.0 * dmath::sin(3.0 * a + i as f64),
        );
        // (its head goes first)
        let way = if dmath::sin(a) > 0.0 { -1.0 } else { 1.0 };
        let mut one = Tool::new(Place::facing(q, 0.0));
        one.slab(
            &[
                (-1.0 * way * u, 2.0 * u),
                (-7.0 * way * u, 9.0 * u),
                (3.0 * way * u, 8.0 * u),
            ],
            [226.0, 240.0, 250.0],
        )
        .oval((0.0, 0.0), 7.4 * u, 4.8 * u, GOLD)
        .slab(
            &[
                (-3.4 * u, -4.4 * u),
                (-0.6 * u, -4.8 * u),
                (-0.6 * u, 4.8 * u),
                (-3.4 * u, 4.4 * u),
            ],
            [40.0, 26.0, 22.0],
        )
        .flat()
        .dot((5.6 * way * u, 0.4 * u), 2.8 * u, [40.0, 26.0, 22.0])
        .flat();
        fx.tool(one);
    }
    fx.pool(s.foot, 118.0 * s.size, s.col, 0.35 * s.k.min(1.0));
}

/// A waterspout: rings that widen on their way up, swaying, and the water it throws about.
fn spout(fx: &mut Fx, s: &Shown) {
    let u = s.k.min(1.0);
    for i in 0..8 {
        let f = f64::from(i) / 7.0;
        let sway = 10.0 * dmath::sin(3.0 * s.b + 3.0 * f) * f;
        let r = (12.0 + 36.0 * f) * s.size * u;
        let from = 9.0 * s.b + 5.0 * f;
        let at = (s.foot.0 + sway, s.foot.1, 8.0 + 118.0 * f * u);
        let col = mix(
            s.col,
            if i % 2 == 0 { WHITE } else { [24.0, 70.0, 190.0] },
            if i % 2 == 0 { 0.35 } else { 0.30 },
        );
        // (the lowest rings are thin, or they'd run into a lump)
        fx.arc3(at, r, from, from + 5.2, 7.0 + 8.0 * f.sqrt(), col, 0.95 * u);
    }
    fx.pool(s.foot, 74.0 * s.size, s.col, 1.0 * u);
    for i in 0..3 {
        let w = (0.35 * s.b + f64::from(i) / 3.0).rem_euclid(1.0);
        fx.light().ring(
            s.foot,
            16.0 + 46.0 * w,
            3.0,
            mix(s.col, WHITE, 0.4),
            0.55 * (1.0 - w) * u,
        );
    }
    // (its drops are first seen on their way out, clear of the rings)
    let spray = 0.12 + 0.75 * (0.7 * s.b).rem_euclid(0.4);
    fx.splash(
        up(s.foot, 8.0),
        spray,
        0.45,
        9,
        215.0,
        mix(s.col, WHITE, 0.4),
        (0.7 * s.b / 0.4) as u64,
    );
}

/// A note dancing on the beat: over a square, or over a fighter's head.
fn note(fx: &mut Fx, s: &Shown) {
    let bob = 5.0 * dmath::sin(dmath::PI * (s.b + 2.0 * rnd(s.seed, 1))).abs();
    let tilt = 0.16 * dmath::sin(dmath::PI * s.b + 6.0 * rnd(s.seed, 2));
    let at = up(s.foot, s.h + if s.on { 112.0 } else { 34.0 } + bob);
    if !s.on {
        fx.pool(s.foot, 46.0 * s.size, s.col, 0.75 * s.k);
    }
    fx.glow(at, 52.0 * s.size, s.col, 0.26 * s.k);
    fx.note(at, 46.0 * s.size * s.k.min(1.0), mix(s.col, WHITE, 0.25), tilt);
}

/// A small bang.
fn burst(fx: &mut Fx, s: &Shown) {
    let age = (1.0 - s.k) * 0.6;
    let mid = up(s.foot, s.h + MID);
    fx.star(mid, 90.0 * s.size, s.col, age, s.seed);
    fx.sparks(mid, s.col, 26, age, s.seed);
    fx.flash(up(s.foot, s.h + 80.0), s.col, 2.4, 190.0 * s.size, age);
    fx.shock(s.foot, 190.0 * s.size, 1.0 - s.k, s.col);
}

/// Lightning from its place to another.
fn bolt(fx: &mut Fx, s: &Shown) {
    let Some(to) = s.to else { return };
    let from = up(s.foot, s.h + MID);
    let k = s.k.min(1.0);
    fx.bolt(
        &[from, to],
        9.0 * s.size * (0.35 + 0.65 * k),
        s.col,
        k,
        (s.t * 24.0) as u64 + s.seed,
    );
    fx.glow(to, 44.0 * s.size, s.col, 0.45 * k);
    fx.pool((to.0, to.1), 60.0 * s.size, s.col, 0.6 * k);
}

#[cfg(test)]
mod tests {
    use super::super::air::{Form, What};
    use super::super::cue::{CellStyle, Keys};
    use super::super::fx::Struck;
    use super::super::geo::on_screen;
    use super::super::sheet::Sheet;
    use super::super::{cue::Cell, squares};
    use super::*;
    use crate::boxlook::View;
    use bf_dive::stage::{LARGEST, Sq, StageMap};

    /// Everything that sits on a ball, those that float over its head first.
    fn on_a_ball() -> Vec<Kind> {
        use Kind::*;
        let to = 1;
        vec![
            Stars,
            Up,
            Down,
            Mute,
            Satellite,
            Crown,
            Chord,
            Note,
            Burn,
            Poison,
            Ice,
            Clamp,
            Hobble,
            Shield,
            Sweat,
            Hat,
            Cable { to },
            Fog,
            Arch,
            Plunger,
            Coil,
        ]
    }

    /// Everything that stands and lies on the floor, and the moments.
    fn on_the_floor() -> Vec<Kind> {
        use Kind::*;
        vec![
            Fire,
            Shards,
            String,
            Wire { upright: false },
            Wire { upright: true },
            Bar,
            Bumper { hit: Keys::one(1.0) },
            Kettle { boom: Some(8.0) },
            Hive,
            Spout,
            Note,
            Ring,
            Glow,
            Pool,
            Puff,
            Sparks,
            Burst,
            Bolt { to: (3.0, 1.0) },
        ]
    }

    /// The full stage of `w` squares by `h`.
    fn full((w, h): (u8, u8)) -> Geo {
        Geo::of(&StageMap::parse(&vec!["#".repeat(w.into()); h.into()]).unwrap())
    }

    /// The whole of `geo`, as the line-up shows it.
    fn whole(geo: &Geo) -> View {
        let (x, y, _) = geo.whole();
        geo.view((x, y, 1.0), (0.0, 0.0))
    }

    /// The smallest and the largest stages there are.
    fn stages() -> [Geo; 4] {
        [(5, 5), (7, 7), LARGEST[0], LARGEST[1]].map(full)
    }

    /// Something on square (1, 1) of `geo`, all there, at beat `b` of a song with half a second a beat.
    fn there(geo: &Geo, view: &View, what: &Kind, on: bool, b: f64) -> Shown {
        let foot = geo.tc(1.0, 1.0);
        let px = view.px_per_unit(foot.0, foot.1, MID);
        Shown {
            foot,
            h: 0.0,
            on,
            to: Some(up(geo.tc(3.0, 1.0), MID)),
            px,
            col: [90.0, 220.0, 255.0],
            k: 0.9,
            going: false,
            over: -9.0,
            size: grown(what, px),
            seed: 3,
            t: 0.5 * b,
            b,
            tp: 0.5 * b,
            beat: 0.5,
        }
    }

    /// What `what` draws off the boards `bare` of `geo`, and whether it leaves something on them.
    fn drawn((geo, bare): (&Geo, &Sheet), what: &Kind, s: &Shown) -> (Struck, bool) {
        let mut sheet = bare.clone();
        let mut fx = Fx::new(&mut sheet, geo, Vec::new());
        one(&mut fx, what, s);
        let struck = fx.done();
        let painted = sheet != *bare;
        (struck, painted)
    }

    /// The part of the screen everything solid of `struck` covers: its left, top, right and lowest edge.
    fn covers(struck: &Struck, view: &View) -> [f64; 4] {
        let mut all = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        let mut add = |p: P3, r: f64| {
            let ((x, y), r) = on_screen(view, p, r);
            all = [
                all[0].min(x - r),
                all[1].min(y - r),
                all[2].max(x + r),
                all[3].max(y + r),
            ];
        };
        for a in &struck.air {
            match &a.what {
                What::Body(parts) => {
                    for part in parts {
                        match &part.form {
                            Form::Poly(pts) => pts.iter().for_each(|&p| add(p, 0.0)),
                            Form::Rod(pts, r0, r1) => pts.iter().for_each(|&p| add(p, r0.max(*r1))),
                            Form::Dot(p, r) => add(*p, *r),
                        }
                    }
                }
                What::Band(band, i0, i1) | What::Pipe(band, i0, i1) => {
                    band.pts[*i0..=*i1].iter().for_each(|&(p, r)| add(p, r));
                }
                What::Panes(panes) => panes.edge.iter().for_each(|&p| add(p, 0.0)),
                _ => {}
            }
        }
        all
    }

    #[test]
    fn every_sign_and_thing_shows_on_every_size_of_stage() {
        let mut tiny = Vec::new();
        for geo in stages() {
            let (view, bare) = (whole(&geo), Sheet::boards(&geo));
            let all =
                (on_a_ball().into_iter().map(|w| (true, w))).chain(on_the_floor().into_iter().map(|w| (false, w)));
            for (on, what) in all {
                let (struck, floor) = drawn((&geo, &bare), &what, &there(&geo, &view, &what, on, 5.3));
                let lights = !struck.air.is_empty() || !struck.glows.is_empty() || !struck.sprays.is_empty();
                assert!(floor || lights, "{what:?}");
                // what is a drawing and not a light is big enough to be seen in the smallest picture
                let [x0, y0, x1, y1] = covers(&struck, &view);
                if x1 > x0 && (x1 - x0).max(y1 - y0) < 10.0 {
                    let size = (x1 - x0, y1 - y0);
                    tiny.push(format!("{what:?} is {size:.1?} px on {} x {}", geo.cols, geo.rows));
                }
            }
        }
        assert!(tiny.is_empty(), "{tiny:#?}");
    }

    #[test]
    fn what_floats_over_a_head_keeps_off_its_health_bar() {
        let mut in_it = Vec::new();
        for geo in stages() {
            let (view, bare) = (whole(&geo), Sheet::black(&geo));
            for what in on_a_ball().iter().take(7) {
                let low = |i: u32| {
                    let s = there(&geo, &view, what, true, 0.7 * f64::from(i) + 0.1);
                    let ((_, y), r) = on_screen(&view, up(s.foot, MID), Geo::BALL_R);
                    // the bar: 5 px high, 4 px over the ball
                    covers(&drawn((&geo, &bare), what, &s).0, &view)[3] - (y - r - 9.0)
                };
                let most = (0..12).map(low).fold(f64::NEG_INFINITY, f64::max);
                if most > 0.0 {
                    in_it.push(format!("{what:?} by {most:.1} px on {} x {}", geo.cols, geo.rows));
                }
            }
        }
        assert!(in_it.is_empty(), "{in_it:#?}");
    }

    #[test]
    fn a_block_of_ice_bursts_when_it_is_over() {
        let geo = full((6, 6));
        let (view, bare) = (whole(&geo), Sheet::black(&geo));
        let ice = |k: f64, over: f64| {
            let s = Shown {
                k,
                over,
                ..there(&geo, &view, &Kind::Ice, true, 5.0)
            };
            drawn((&geo, &bare), &Kind::Ice, &s).0.air.len()
        };
        assert!(ice(1.0, -1.0) > 3, "the block");
        assert!(ice(0.0, 0.1) > 8, "its splinters");
        assert_eq!(ice(0.0, signs::THAWS), 0);
    }

    #[test]
    fn every_way_a_square_is_lit_shows() {
        let geo = full((6, 6));
        let bare = Sheet::boards(&geo);
        for style in [CellStyle::Lit, CellStyle::Warn, CellStyle::Edge, CellStyle::Dark] {
            let cell = Cell {
                sq: Sq { c: 2, r: 3 },
                col: [255.0, 214.0, 60.0],
                k: Keys::one(1.0),
                style,
            };
            let lit = |k: f64| {
                let mut sheet = bare.clone();
                squares::draw(&mut sheet, &geo, &cell, k, 0.5);
                sheet
            };
            assert!(lit(0.0) == bare, "{style:?}");
            assert!(lit(1.0) != bare, "{style:?}");
        }
    }
}
