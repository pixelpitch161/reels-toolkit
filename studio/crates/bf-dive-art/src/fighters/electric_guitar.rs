//! Electric Guitar, never looks back: bolts of lightning that burn down like candles, a stomp box with somebody in it, jumper
//! cables and a neon sign, and a broken guitar that whines.

use bf_picture::dive::air::Band;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => wait_for_it(fx, s, p, b),
        Slot::Lv2 => box_falls(fx, s, p, b),
        Slot::Lv3 => tapping(fx, s, p, b),
        Slot::Low => guitar_smash(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "pedal" => pedal(fx, s, it, b),
        "flat" => flat_battery(fx, s, it, b),
        "glow" => neon_sign(fx, s, it, b),
        "wreck" => wreck(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => cool_or_zapped(p, b, who),
        Slot::Lv2 if who == p.who => jumps_on_it(s, p, b),
        Slot::Lv3 => tapped(p, b, who),
        Slot::Low => smashes(s, p, b, who),
        _ => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "pedal" => in_the_box(s, it, b, who),
        "flat" => starts_late(it, b, who),
        "wreck" => blown_up(it, b, who),
        _ => Body::SAME,
    }
}

/// Lightning, the box, the power in the cables, and the whine.
const YELLOW: V3 = [255.0, 222.0, 30.0];
const ORANGE: V3 = [255.0, 122.0, 20.0];
const POWER: V3 = [70.0, 235.0, 255.0];
const WHINE: V3 = [70.0, 255.0, 96.0];
const BLACK: V3 = [36.0, 32.0, 46.0];
const STEEL: V3 = [198.0, 204.0, 222.0];

// ---- what more than one of them has

/// Its sunglasses: they drop onto it for beat `on`, lean by `roll`, and are gone at `off`.
fn shades(fx: &mut Fx, s: &Scene, who: usize, b: f64, (on, off): (f64, f64), roll: f64) {
    let Some(((x, y, h), r)) = s.ball(who).filter(|_| b >= on - 0.6 && b < off) else {
        return;
    };
    let falls = 1.0 - ei(seg(b, on - 0.6, on));
    let size = 1.12 * (r / MID) * (1.0 - ei(seg(b, off - 0.25, off)));
    if size < 0.05 {
        return;
    }
    let at = (x, y + 34.0, h + 34.0 + 190.0 * falls + 12.0 * hop(b, on, on + 0.3));
    let mut t = Tool::sized(Place::facing(at, roll + 1.4 * falls), size);
    for side in [-1.0, 1.0] {
        let m = |x: f64, y: f64| (side * x, y);
        t.rod(m(28.0, 9.0), m(37.0, 5.0), 3.0, BLACK).slab(
            &[
                m(2.5, 10.0),
                m(33.0, 12.0),
                m(31.0, -4.0),
                m(24.0, -12.0),
                m(12.0, -11.0),
                m(5.0, -3.0),
            ],
            BLACK,
        );
    }
    t.rod((-5.0, 8.5), (5.0, 8.5), 3.2, BLACK);
    for x in [-24.0, 9.0] {
        t.slab(
            &[(x, 7.0), (x + 7.0, 7.5), (x + 11.0, -6.0), (x + 6.0, -6.0)],
            [214.0, 232.0, 255.0],
        )
        .flat();
    }
    fx.tool(t);
}

/// A glint of light with four points at `at`, `r` in radius.
fn glint(fx: &mut Fx, at: P3, r: f64, roll: f64) {
    if r < 2.0 {
        return;
    }
    let pts: Vec<(f64, f64)> = (0..8)
        .map(|i| {
            polar(
                (0.0, 0.0),
                f64::from(i) * dmath::TAU / 8.0,
                if i % 2 == 0 { r } else { 0.2 * r },
            )
        })
        .collect();
    let mut t = Tool::new(Place::facing(at, roll));
    t.slab(&pts, WHITE).hot();
    fx.tool(t);
    fx.glow(at, 1.3 * r, WHITE, 0.6);
}

/// The sign for lightning, 1 high, its tip at the page's middle.
const BOLT: [(f64, f64); 7] = [
    (-0.10, 0.0),
    (0.34, 0.60),
    (0.10, 0.60),
    (0.38, 1.0),
    (-0.08, 1.0),
    (-0.34, 0.42),
    (-0.08, 0.42),
];

/// It on the page of `t`, `high` when it is whole, burnt down to `left` of that (it gets short much sooner than thin).
fn lightning(t: &mut Tool, high: f64, left: f64, col: V3) {
    let wide = 1.2 * high * (0.45 + 0.55 * left);
    let big = BOLT.map(|(x, y)| (wide * x, high * left * y));
    let mid = (0.0, 0.52 * left * high);
    t.slab(&big, col)
        .slab(&big.map(|p| along(mid, p, 0.52)), [255.0, 252.0, 214.0])
        .hot();
}

/// A star with `n` ragged points at `at`, about `r` in radius.
fn ragged_star(fx: &mut Fx, at: P3, r: f64, n: u32, col: V3, seed: u32) {
    if r < 4.0 {
        return;
    }
    let pts: Vec<(f64, f64)> = (0..2 * n)
        .map(|i| {
            let d = dice(seed, u64::from(i));
            let out = if i % 2 == 0 { 0.72 + 0.28 * d } else { 0.40 + 0.08 * d };
            polar((0.0, 0.0), (f64::from(i) + 0.3 * d) * dmath::PI / f64::from(n), r * out)
        })
        .collect();
    let heart: Vec<(f64, f64)> = pts.iter().map(|&(x, y)| (0.58 * x, 0.58 * y)).collect();
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.slab(&pts, col).slab(&heart, [255.0, 254.0, 236.0]).hot();
    fx.tool(t);
}

/// A burning point at `at`: what a fuse has at its end.
fn burning(fx: &mut Fx, at: P3, r: f64, b: f64, col: V3) {
    let flick = 0.72 + 0.28 * wave(6.7 * b);
    let rays: Vec<(f64, f64)> = (0..12)
        .map(|i| {
            polar(
                (0.0, 0.0),
                f64::from(i) * dmath::TAU / 12.0,
                if i % 2 == 0 { r * flick } else { 0.38 * r },
            )
        })
        .collect();
    let mut t = Tool::new(Place::facing(behind(at, -4.0), 5.0 * b));
    t.slab(&rays, [255.0, 250.0, 220.0]).hot();
    fx.tool(t);
    fx.glow(at, 2.4 * r * flick, col, 0.8);
}

// ---- Wait for it

/// How long a bolt flies before it sticks.
const FLICKS: f64 = 0.4;

fn wait_for_it(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    for (i, bolt) in p.all("bolt").enumerate() {
        let Some(&foe) = bolt.who.first() else { continue };
        let seed = p.sn * 5 + i as u32;
        let up_there = s.top(foe);
        let foot = s.foot(foe);
        if b < 0.0 {
            let stuck = b - bolt.b;
            if stuck < -FLICKS {
                continue;
            }
            let on = (up_there.0, up_there.1 + 8.0, up_there.2 - 14.0);
            let high = (headroom(s, on) - on.2 - 6.0).clamp(96.0, 152.0);
            if stuck < 0.0 {
                // over its shoulder, without a look
                let from = s.top(p.who);
                let u = seg(stuck, -FLICKS, 0.0);
                let fly = Throw::new(from, on, 60.0);
                let mut t = Tool::new(Place::facing(fly.at(u), 0.16 - 6.3 * (1.0 - u)));
                lightning(&mut t, lerp(60.0, high, u), 1.0, YELLOW);
                fx.tool(t);
                continue;
            }
            // it burns down like a candle
            let left = 1.0 - 0.52 * seg(b, bolt.b + 0.3, -0.05);
            let shakes = 0.55 * dmath::exp(-4.0 * stuck) * wave(1.6 * stuck);
            let place = Place::facing(on, 0.10 + shakes);
            let mut t = Tool::new(place);
            lightning(&mut t, high, left, YELLOW);
            fx.tool(t);
            let tip = place.point((0.18 * high * (0.45 + 0.55 * left), high * left));
            burning(fx, tip, 22.0 + 10.0 * seg(b, -1.0, 0.0), b + 0.3 * i as f64, YELLOW);
            fx.lit(tip, YELLOW, 0.9 + 0.5 * wave(3.3 * b), 110.0);
            for k in 0..3u32 {
                // sparks drip off it
                let u = (1.4 * b + f64::from(k) / 3.0).rem_euclid(1.0);
                let side = 34.0 * (dice(seed, u64::from(k)) - 0.5) * 2.0;
                let at = moved(tip, (side * u, 0.0, 16.0 * u - 74.0 * u * u));
                fx.glow(at, 12.0 * (1.0 - u), YELLOW, 0.8);
            }
            if let Some(u) = after(b, bolt.b, 0.5) {
                fx.ring3(up(foot, up_there.2 - 8.0), 22.0 + 34.0 * eo(u), 6.0, YELLOW, 1.0 - u);
            }
            continue;
        }
        zapped(fx, s, foe, b, if i == 0 { 1.0 } else { 0.85 }, seed);
    }
    // it only puts them straight
    let lean = -0.20 * seg(b, -0.7, -0.4) * (1.0 - spring(seg(b, 0.75, 1.15)));
    shades(fx, s, p.who, b, (-3.45, 2.9), lean);
    if let Some(u) = after(b, 1.0, 0.7) {
        let (x, y, h) = s.mid(p.who);
        glint(fx, (x + 34.0, y + 40.0, h + 48.0), 26.0 * bump(u), 0.9 * u);
    }
}

/// The bolt on `foe` goes off.
fn zapped(fx: &mut Fx, s: &Scene, foe: usize, b: f64, big: f64, seed: u32) {
    let (x, y, h) = s.mid(foe);
    let (foot, at) = ((x, y), (x, y - 6.0, h + 34.0));
    let age = b * s.beat;
    if let Some(u) = after(b, 0.0, 0.62) {
        let r = big * 138.0 * (0.8 + 0.2 * eo(4.0 * u)) * (1.0 - ei(u));
        ragged_star(fx, at, r, 11, YELLOW, seed + (9.0 * u) as u32);
    }
    // little bolts every way
    for i in 0..8u32 {
        let d = |k: u64| dice(seed, 20 * u64::from(i) + k);
        let Some(u) = after(b, 0.0, 0.8 + 0.5 * d(0)) else {
            continue;
        };
        let ang = (f64::from(i) + 0.6 * d(1)) * dmath::TAU / 8.0;
        let out = polar(foot, ang, big * (34.0 + (90.0 + 60.0 * d(2)) * eo(u)));
        let place = Place::facing(
            up(out, h + 10.0 + 120.0 * u * (1.0 - u) - 26.0 * u),
            ang + 1.5 + 5.0 * (d(3) - 0.5) * u,
        );
        let mut t = Tool::new(place);
        lightning(&mut t, 46.0 * (1.0 - 0.75 * ei(u)), 1.0, YELLOW);
        fx.tool(t);
    }
    fx.shock(foot, 165.0 * big, seg(age, 0.0, 0.4), YELLOW);
    fx.scorch(foot, 52.0, 0.8 * (1.0 - seg(b, 1.2, 2.4)), u64::from(seed));
    cloud(
        fx,
        up(foot, 34.0),
        78.0,
        9,
        [236.0, 226.0, 190.0],
        seg(b, 0.12, 1.5),
        seed,
    );
    fx.glow(at, 150.0 * big, YELLOW, 0.8 * (1.0 - seg(b, 0.05, 0.5)));
    fx.flash(at, YELLOW, 2.6, 240.0, age);
    fx.sparks(at, YELLOW, 22, age, seed.into());
}

/// It swings along; whoever it has passed is a flickering lamp for a moment, and black with soot after that.
fn cool_or_zapped(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        let walks = there(b, -3.7, -0.6, 0.4);
        return Body {
            roll: 11.0 * walks * wave(0.5 * b + 0.25) - 7.0 * hop(b, 0.7, 1.2),
            ..Body::SAME
        };
    }
    let Some(bolt) = p.all("bolt").find(|t| t.who.first() == Some(&who)) else {
        return Body::SAME;
    };
    let ouch = 0.16 * hop(b, bolt.b - 0.02, bolt.b + 0.3);
    if b < 0.0 {
        return Body {
            squash: (1.0 + ouch, 1.0 - ouch),
            ..Body::SAME
        };
    }
    if b < 0.7 {
        let tick = (b * 11.0).floor();
        let on = tick.rem_euclid(2.0) < 0.5;
        return Body {
            by: (if on { 6.0 } else { -6.0 }, 0.0, 10.0 * bump(b / 0.7)),
            tint: if on { [1.7, 1.6, 0.7] } else { [0.12, 0.10, 0.20] },
            glow: if on { 0.35 } else { 0.0 },
            squash: (1.0 + 0.08 * wave(5.0 * b), 1.0 - 0.08 * wave(5.0 * b)),
            ..Body::SAME
        };
    }
    let soot = 1.0 - seg(b, 1.6, 2.6);
    Body {
        tint: [1.0 - 0.72 * soot, 1.0 - 0.74 * soot, 1.0 - 0.68 * soot],
        ..Body::SAME
    }
}

// ---- DISTORTION

/// When the box slams down over the enemy, against the big beat: the rules' own.
const BOXED: f64 = -1.0;
/// How wide, how deep and how high the box is, half of the first two.
const BOX: (f64, f64, f64) = (54.0, 47.0, 26.0);
/// How long before its end it bursts.
const BURSTS: f64 = 0.42;

/// An orange stomp box with its foot's middle at `at`, leaning by `lean`, its lamp `lamp` bright (0 to 1), `size` of its size.
/// Somebody can sit in its button: the plate is behind a ball on it, and its front before that.
fn stomp_box(fx: &mut Fx, at: P3, lean: f64, lamp: f64, size: f64) {
    let (w, d, h) = BOX;
    let (c, n) = (dmath::cos(lean), dmath::sin(lean));
    let (right, high) = ((c, 0.0, -n), (n, 0.0, c));
    let top = moved(at, (high.0 * h * size, -d * size, high.2 * h * size));
    let mut plate = Tool::sized(
        Place {
            at: top,
            x: right,
            y: (0.0, -1.0, 0.0),
        },
        size,
    );
    let y = |v: f64| v - d;
    plate
        .slab(
            &[
                (-w, y(-d + 8.0)),
                (-w + 8.0, y(-d)),
                (w - 8.0, y(-d)),
                (w, y(-d + 8.0)),
                (w, y(d - 10.0)),
                (w - 10.0, y(d)),
                (-w + 10.0, y(d)),
                (-w, y(d - 10.0)),
            ],
            ORANGE,
        )
        // the big button's well
        .oval((0.0, y(-12.0)), 37.0, 33.0, STEEL)
        .metal()
        .oval((0.0, y(-12.0)), 31.0, 27.0, BLACK);
    for (x, turn) in [(-33.0, 0.7), (33.0, -0.5)] {
        plate
            .dot((x, y(31.0)), 10.0, BLACK)
            .rod((x, y(31.0)), (x + 8.0 * turn, y(31.0) + 7.0), 2.0, WHITE);
    }
    fx.tool(plate);
    let front = Place {
        at: moved(at, (0.0, d * size, 0.0)),
        x: right,
        y: high,
    };
    let mut face = Tool::sized(front, size);
    face.slab(&[(-w, 0.0), (-w, h), (w, h), (w, 0.0)], mix(ORANGE, INK, 0.22))
        .rod((-w + 9.0, 0.5 * h), (-20.0, 0.5 * h), 2.2, mix(ORANGE, INK, 0.55))
        .rod((20.0, 0.5 * h), (w - 9.0, 0.5 * h), 2.2, mix(ORANGE, INK, 0.55))
        .dot((0.0, 0.5 * h), 13.0, STEEL)
        .metal()
        .dot((0.0, 0.5 * h), 9.5, mix([96.0, 14.0, 22.0], [255.0, 48.0, 36.0], lamp));
    if lamp > 0.5 {
        face.dot((-1.5, 0.5 * h + 1.5), 5.0, [255.0, 232.0, 214.0]).hot();
    }
    fx.tool(face);
    if lamp > 0.05 {
        let bulb = front.point((0.0, 0.5 * h * size));
        fx.glow(behind(bulb, -6.0), 76.0 * lamp, [255.0, 30.0, 20.0], lamp);
        fx.lit(moved(bulb, (0.0, 40.0, 40.0)), [255.0, 50.0, 36.0], 1.8 * lamp, 130.0);
    }
}

/// A wave that is anything but round: a jagged ring at height `at.2` round `at`, `r` in radius.
fn jagged_ring(fx: &mut Fx, at: P3, r: f64, w: f64, col: V3, a: f64) {
    const N: u32 = 36;
    if a <= 0.0 {
        return;
    }
    let pts: Vec<(P3, f64)> = (0..=N)
        .map(|i| {
            let out = if i % 2 == 0 { r } else { 0.80 * r - 4.0 };
            let ang = f64::from(i % N) * dmath::TAU / f64::from(N);
            (up(polar((at.0, at.1), ang, out), at.2), 0.5 * w)
        })
        .collect();
    fx.band(
        Band {
            pts: pts.into(),
            col,
            core: 0.0,
            ink: true,
            a,
        },
        3,
    );
}

fn box_falls(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(q) = p.told("pedal").and_then(|t| t.sq.first()).map(|&q| s.at(q)) else {
        return;
    };
    if !(-3.7..BOXED).contains(&b) {
        return;
    }
    // it hangs over it, a notch lower on every beat, and slams down
    let top = (headroom(s, up(q, 0.0)) - 70.0).clamp(130.0, 210.0);
    let notch = top - 0.36 * (top - 100.0) * spring(seg(b, -2.05, -1.6));
    let h = (notch + 260.0 * (1.0 - eo(seg(b, -3.7, -3.0)))) * (1.0 - ei(seg(b, BOXED - 0.26, BOXED)));
    let sways = there(b, -3.4, BOXED - 0.1, 0.3);
    stomp_box(fx, up(q, h), 0.13 * sways * wave(0.5 * b), 0.0, 1.0);
    let near = 1.0 - h / 480.0;
    fx.floor().rrect(
        q.0 - BOX.0 * near,
        q.1 - BOX.1 * near,
        2.0 * BOX.0 * near,
        2.0 * BOX.1 * near,
        10.0,
        [8.0, 4.0, 16.0],
        0.35,
    );
}

/// It jumps on the box, on the big beat and once more, and back.
fn jumps_on_it(s: &Scene, p: &Played, b: f64) -> Body {
    let Some(q) = p.told("pedal").and_then(|t| t.sq.first()).map(|&q| s.at(q)) else {
        return Body::SAME;
    };
    const UP: f64 = -0.62;
    const DOWN: f64 = 1.08;
    let me = s.at(p.at);
    let on = seg(b, UP, 0.0) * (1.0 - seg(b, 0.55, DOWN));
    let stands = BOX.2 + 16.0;
    let lift = stands * on + 150.0 * hop(b, UP, 0.0) + 62.0 * hop(b, 0.03, 0.5) + 70.0 * hop(b, 0.55, DOWN);
    let ducks = 0.24 * hop(b, UP - 0.5, UP + 0.02);
    let lands = 0.30 * hop(b, -0.01, 0.2) + 0.26 * hop(b, 0.49, 0.62) + 0.18 * hop(b, DOWN, DOWN + 0.25);
    let long = 0.16 * hop(b, UP, -0.05);
    Body {
        by: ((q.0 - me.0) * on, (q.1 - me.1 + 4.0) * on, lift),
        squash: (1.0 + 0.8 * (ducks + lands) - long, 1.0 - ducks - lands + long),
        ring: 1.0 - on,
        ..Body::SAME
    }
}

/// When the box bursts: a little before its end, but never before a stomp that is its end, because it was the last one for
/// whoever is in it.
fn bursts(it: &Stay) -> f64 {
    stomps(it).map(|(t, _)| t).fold(it.goes - BURSTS, f64::max)
}

/// Every stomp on the pedal, when: and how hard.
fn stomps(it: &Stay) -> impl Iterator<Item = (f64, f64)> + '_ {
    it.did.iter().filter_map(|t| match t.name.as_str() {
        "on" => Some((t.b, 1.0)),
        "off" => Some((t.b, 0.8)),
        "step" => Some((t.b, 0.95)),
        _ => None,
    })
}

fn pedal(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(q) = it.came.sq.first().map(|&q| s.at(q)) else {
        return;
    };
    let (age, seed) = (b * s.beat, it.id * 13);
    fx.dust(q, 84.0, seg(b, 0.0, 0.8), seed.into());
    fx.shock(q, 128.0, seg(age, 0.0, 0.34), ORANGE);
    fx.flash(up(q, 60.0), ORANGE, 1.7, 120.0, age);
    let bursts = bursts(it);
    for (i, (t, hard)) in stomps(it).enumerate() {
        let (now, seed) = (b - t, seed + 7 * i as u32);
        if now < 0.0 {
            continue;
        }
        let at = up(q, BOX.2 + 8.0);
        for (late, col) in [(0.0, ORANGE), (0.16, [255.0, 54.0, 40.0])] {
            if let Some(u) = after(now, late, 0.6) {
                jagged_ring(
                    fx,
                    at,
                    hard * (66.0 + 92.0 * eo(u)),
                    17.0 * (1.0 - 0.6 * u),
                    col,
                    1.0 - u * u * u * u,
                );
            }
        }
        for side in 0..4u32 {
            // sparks out of all four sides
            let way = f64::from(side) * dmath::PI / 2.0;
            let from = up(polar(q, way, 52.0), 16.0);
            fx.embers(from, way, now * s.beat, 0.6, 8, 380.0, GOLD, u64::from(seed + side));
        }
        fx.shock(q, 150.0 * hard, seg(now * s.beat, 0.0, 0.34), [255.0, 70.0, 40.0]);
        fx.flash(at, [255.0, 80.0, 40.0], 2.2 * hard, 170.0, now * s.beat);
        cloud(fx, up((q.0, q.1 - 30.0), 30.0), 54.0, 5, SOOT, seg(now, 0.1, 1.0), seed);
    }
    if b < bursts {
        // the hole it is sunk into, the box, and its lamp: on, off
        fx.floor()
            .rrect(q.0 - 60.0, q.1 - 52.0, 120.0, 104.0, 12.0, [10.0, 6.0, 18.0], 0.75);
        let lamp = stomps(it).map(|(t, _)| t).filter(|&t| b >= t).last().map_or(0.0, |t| {
            let off = it.all("off").any(|o| o.b == t);
            if off {
                0.0
            } else {
                1.0 - seg(b, t + 0.55, t + 0.75) * f64::from(u8::from(it.all("step").any(|o| o.b == t)))
            }
        });
        let press: f64 = stomps(it).map(|(t, _)| hop(b, t - 0.03, t + 0.24)).fold(0.0, f64::max);
        let lands = 5.0 * hop(b, 0.0, 0.22);
        stomp_box(fx, up(q, -4.0 - 7.0 * press + lands), 0.0, lamp, 1.0);
        return;
    }
    // it bursts, and its plates fly off
    let Some(u) = after(b, bursts, 1.3) else { return };
    for (i, col) in [ORANGE, mix(ORANGE, INK, 0.25), STEEL, ORANGE, BLACK]
        .into_iter()
        .enumerate()
    {
        let d = |k: u64| dice(seed, 90 + 10 * i as u64 + k);
        let way = (i as f64 + 0.7 * d(0)) * dmath::TAU / 5.0;
        let out = polar(q, way, 30.0 + 120.0 * u * (0.6 + 0.5 * d(1)));
        let h = 26.0 + 330.0 * u * (0.7 + 0.4 * d(2)) - 400.0 * u * u;
        if h < 0.0 {
            continue;
        }
        let mut t = Tool::sized(
            Place::facing(up(out, h), 9.0 * u * (d(3) - 0.5) * 2.0),
            1.0 - 0.6 * ei(u),
        );
        t.slab(&[(-22.0, -13.0), (-20.0, 14.0), (18.0, 16.0), (23.0, -11.0)], col);
        fx.tool(t);
    }
    cloud(fx, up(q, 24.0), 70.0, 9, SMOKE, seg(b, bursts, bursts + 1.0), seed + 3);
    fx.ring3(up(q, 30.0), 40.0 + 60.0 * eo(u), 9.0, WHITE, 1.0 - 2.0 * u);
}

/// Whoever is in the box is its button; whoever stands on it stands a little higher.
fn in_the_box(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let (Some(&on), Some(q)) = (it.came.who.first(), it.came.sq.first().map(|&q| s.at(q))) else {
        return Body::SAME;
    };
    let foot = s.foot(who);
    if who != on {
        let far = dist(foot, q);
        let stands = b > 0.0 && b < it.goes && who != it.by && far < 66.0;
        return if stands {
            Body::up((BOX.2 + 6.0) * (1.0 - far / 66.0).sqrt())
        } else {
            Body::SAME
        };
    }
    let bursts = bursts(it);
    let k = eo(seg(b, 0.0, 0.1)) * (1.0 - spring(seg(b, bursts, it.goes + 0.1)));
    if b > it.goes + 0.2 {
        return Body::SAME;
    }
    let press: f64 = stomps(it).map(|(t, _)| hop(b, t - 0.03, t + 0.24)).fold(0.0, f64::max);
    let leaps = hop(b, bursts, it.goes + 0.15);
    // (the floor may have taken the box along)
    let rides = if b < bursts { 1.0 } else { 0.0 };
    Body {
        by: (
            (q.0 - foot.0) * rides,
            (q.1 - foot.1) * rides + 10.0 * k,
            (18.0 - 10.0 * press) * k + 84.0 * leaps,
        ),
        scale: lerp(1.0, 0.66, k),
        squash: (
            1.0 + (0.16 + 0.10 * press) * k,
            1.0 - (0.26 + 0.34 * press) * k + 0.16 * leaps,
        ),
        ring: 1.0 - k.clamp(0.0, 1.0),
        ..Body::SAME
    }
}

// ---- TAPPING

/// When the red clip and the black one bite.
const BITES: [f64; 2] = [-2.0, -1.5];
/// When they let go, and when they are back.
const LETS_GO: (f64, f64) = (0.75, 1.35);

/// The way of cable `i` from the Electric at `from` to the enemy's ball at `to`: over the floor, and up at its side.
fn cable(from: (f64, f64), to: P3, i: usize, b: f64, v: f64) -> P3 {
    let side = if i == 0 { -1.0 } else { 1.0 };
    let foot = (to.0 + 74.0 * side, to.1 + 14.0);
    let long = dist(from, foot).max(1.0);
    let across = angle(from, foot) + dmath::PI / 2.0;
    // (they lie apart from each other)
    let apart = if dmath::cos(across) >= 0.0 { side } else { -side };
    let bend = bump(v) * (30.0 * apart + 15.0 * wave(long / 190.0 * v - 0.12 * b));
    let p = polar(along(from, foot, v), across, bend);
    let rises = seg(v, 0.80, 1.0);
    let (x, y) = along(p, (to.0 + 52.0 * side, to.1 + 10.0), rises * rises);
    (
        x,
        y,
        8.0 + 14.0 * bump(3.0 * v).max(0.0) * (1.0 - seg(v, 0.0, 0.33)) + (to.2 + 4.0 - 8.0) * rises,
    )
}

fn tapping(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("cables") else { return };
    let &[from, to] = t.sq.as_slice() else { return };
    // (it walks on while they creep)
    let from = if b < 0.0 { s.foot(p.who) } else { s.at(from) };
    let to = up(s.at(to), MID);
    let (seed, age) = (p.sn * 3, b * s.beat);
    for (i, col) in [[232.0, 36.0, 44.0], BLACK].into_iter().enumerate() {
        let start = -3.75 + 0.35 * i as f64;
        let out = seg(b, start, BITES[i] - 0.12) * (1.0 - ei(seg(b, LETS_GO.0, LETS_GO.1)));
        if out <= 0.02 {
            continue;
        }
        let spot = |v: f64| cable(from, to, i, b, v);
        const N: usize = 24;
        let pts: Vec<(P3, f64)> = (0..=N).map(|k| (spot(out * k as f64 / N as f64), 7.0)).collect();
        fx.pipe(&pts, col, 0.22);
        // its light runs down in fat lumps
        for k in 0..3u32 {
            let sets_off = -1.3 + 0.4 * f64::from(k) + 0.12 * i as f64;
            if let Some(u) = after(b, sets_off, 0.62).filter(|_| b < 0.1) {
                let at = spot(1.0 - 0.94 * u);
                let r = 17.0 + 5.0 * bump(u);
                let mut lump = Tool::new(Place::facing(behind(at, -6.0), 0.0));
                lump.dot((0.0, 0.0), r, POWER)
                    .dot((-0.2 * r, 0.25 * r), 0.55 * r, WHITE)
                    .hot();
                fx.tool(lump);
                fx.glow(at, 3.0 * r, POWER, 0.8);
                fx.lit(up((at.0, at.1), 40.0), POWER, 0.9, 80.0);
            }
        }
        // the clip at its end
        let (head, before) = (spot(out), spot((out - 0.05).max(0.0)));
        let bit = b >= BITES[i] - 0.12 && b < LETS_GO.0;
        let way = if bit {
            (to.0 - head.0, 0.0, 0.0)
        } else {
            (head.0 - before.0, head.1 - before.1, head.2 - before.2 + 0.01)
        };
        let open = if bit {
            1.0 - ei(seg(b, BITES[i] - 0.12, BITES[i]))
        } else {
            0.75 + 0.25 * wave(1.5 * b)
        };
        clip(fx, head, way, open, col);
        let since = b - BITES[i];
        if let Some(u) = after(since, 0.0, 0.5) {
            fx.star(head, 34.0, GOLD, since * s.beat, u64::from(seed + i as u32));
            fx.ring3(head, 14.0 + 36.0 * eo(u), 6.0, WHITE, 1.0 - u);
        }
        fx.sparks(head, GOLD, 12, since * s.beat, u64::from(seed + i as u32));
    }
    if b < 0.0 {
        return;
    }
    // ZACK: the last of it, all at once
    if b < 0.38 {
        let k = 1.0 - seg(b, 0.18, 0.38);
        for i in 0..2 {
            let pts: Vec<P3> = (0..=5)
                .map(|n| {
                    let (x, y, h) = cable(from, to, i, b, 1.0 - f64::from(n) / 5.0);
                    (x, y, h + 16.0)
                })
                .collect();
            fx.bolt(&pts, 17.0 * k, POWER, k, (age * 24.0) as u64 + 9 * i as u64);
        }
    }
    let on = (to.0, to.1 + 10.0, to.2 + 20.0);
    fx.blow((on.0, on.1, on.2 + 30.0), None, POWER, 1.35, age, seed.into());
    let me = s.mid(p.who);
    fx.flash(me, POWER, 2.2, 150.0, age);
    fx.shock((me.0, me.1), 120.0, seg(age, 0.0, 0.4), POWER);
}

/// A crocodile clip that points along `way`, `open` (0 to 1), its grips in `col`.
fn clip(fx: &mut Fx, at: P3, way: P3, open: f64, col: V3) {
    let mut t = Tool::sized(Place::axis(at, way), 1.15);
    for side in [-1.0, 1.0] {
        let m = |x: f64, y: f64| (x, side * y);
        let gape = 17.0 * open;
        t.taper(&[m(-34.0, 9.0 + 0.6 * gape), m(-6.0, 5.0)], 7.5, 6.5, col)
            .slab(
                &[
                    m(-8.0, 1.0),
                    m(-6.0, 12.0),
                    m(16.0, 13.0 + 0.7 * gape),
                    m(30.0, 4.0 + gape),
                    m(25.0, 0.5 + gape),
                    m(20.0, 5.0 + 0.8 * gape),
                    m(15.0, 0.5 + 0.7 * gape),
                    m(10.0, 5.0 + 0.5 * gape),
                    m(5.0, 0.5 + 0.4 * gape),
                ],
                STEEL,
            )
            .metal();
    }
    t.dot((-6.0, 0.0), 6.5, STEEL).metal();
    fx.tool(t);
}

/// The enemy flickers as its light runs off; the Electric swells with it.
fn tapped(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        let gets = 0.16 * hop(b, -0.02, 0.6);
        return Body {
            squash: (1.0 + gets, 1.0 + gets),
            glow: 0.32 * hop(b, -0.1, 0.8),
            ..Body::SAME
        };
    }
    if Some(who) != p.foe() || b >= 0.0 {
        return Body::SAME;
    }
    let nip = 0.14 * BITES.iter().map(|&t| hop(b, t - 0.02, t + 0.25)).fold(0.0, f64::max);
    // (down on every lump, and never quite up again)
    let low = seg(b, -1.3, 0.0);
    let flick = 0.5 + 0.5 * wave(4.0 * b);
    let light = 1.0 - low * (0.45 + 0.35 * flick);
    Body {
        by: (3.0 * low * wave(6.0 * b), 0.0, 0.0),
        squash: (1.0 - nip, 1.0 + nip),
        tint: [light; 3],
        ..Body::SAME
    }
}

/// When it tries for the first time, after its battery went flat (it never does if nothing says so).
fn first_try(it: &Stay) -> f64 {
    it.all("tries").next().map_or(1.0e3, |t| t.b)
}

/// It is dark, coughs twice, and only then starts, dim; after its turn it is itself again.
fn starts_late(it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    let first = first_try(it);
    let cough = |t: f64| {
        let u = b - t;
        if (0.0..0.85).contains(&u) {
            dmath::exp(-3.2 * u) * wave(6.0 * u)
        } else {
            0.0
        }
    };
    let coughs = cough(first) + cough(first + 1.0);
    let flares = 0.45 * (hop(b, first, first + 0.4) + hop(b, first + 1.0, first + 1.4));
    let starts = eo(seg(b, first + 1.95, first + 2.15));
    let back = seg(b, it.goes + 0.1, it.goes + 0.8);
    let light = lerp(0.20 + flares, 0.62, starts);
    let light = lerp(light, 1.0, back);
    let cold = 1.0 - back;
    Body {
        by: (7.0 * coughs, 0.0, 0.0),
        roll: 15.0 * coughs,
        squash: (1.0 + 0.16 * coughs, 1.0 - 0.16 * coughs - 0.05 * cold * (1.0 - starts)),
        tint: [light, light, light + 0.10 * cold],
        ..Body::SAME
    }
}

fn flat_battery(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first().filter(|&&f| s.there(f)) else {
        return;
    };
    let (first, seed) = (first_try(it), it.id * 9);
    let (x, y, h) = s.top(foe);
    for (i, t) in [first, first + 1.0].into_iter().enumerate() {
        // two coughs of black smoke
        for k in 0..5u32 {
            let d = |n: u64| dice(seed + i as u32, 10 * u64::from(k) + n);
            let u = seg(b, t + 0.05 * f64::from(k), t + 0.9 + 0.3 * d(0));
            fx.puff(
                (
                    x + 60.0 * (d(1) - 0.4) * eo(u),
                    y + 4.0,
                    h + 4.0 + (50.0 + 40.0 * d(2)) * eo(u),
                ),
                25.0 + 9.0 * d(3),
                [72.0, 64.0, 82.0],
                u,
                u64::from(seed + k),
            );
        }
        fx.sparks(
            (x, y + 8.0, h - 20.0),
            GOLD,
            9,
            (b - t) * s.beat,
            u64::from(seed) + i as u64,
        );
    }
    // what is wrong with it: a battery with nothing left, and then a little
    let on = there(b, 0.55, it.goes + 0.5, 0.25);
    if on <= 0.0 {
        return;
    }
    let started = b >= first + 2.0;
    let blinks = started || (2.0 * b).rem_euclid(1.0) < 0.6;
    let jolt = hop(b, first, first + 0.2) + hop(b, first + 1.0, first + 1.2) + hop(b, first + 2.0, first + 2.3);
    let mut t = Tool::sized(
        Place::facing((x, y + 6.0, h + 60.0 + 9.0 * jolt), 0.0),
        spring(on) * (1.0 + 0.15 * jolt),
    );
    t.rod((30.0, -5.0), (30.0, 5.0), 5.0, [236.0, 236.0, 246.0])
        .slab(
            &[(-30.0, -17.0), (-30.0, 17.0), (29.0, 17.0), (29.0, -17.0)],
            [236.0, 236.0, 246.0],
        )
        .slab(&[(-24.0, -11.0), (-24.0, 11.0), (23.0, 11.0), (23.0, -11.0)], BLACK)
        .flat();
    let bar = |t: &mut Tool, i: f64, col: V3| {
        let x = -21.0 + 15.0 * i;
        t.slab(&[(x, -8.5), (x, 8.5), (x + 11.0, 8.5), (x + 11.0, -8.5)], col)
            .flat();
    };
    if started {
        bar(&mut t, 0.0, [255.0, 206.0, 60.0]);
        bar(&mut t, 1.0, [255.0, 206.0, 60.0]);
    } else if blinks {
        bar(&mut t, 0.0, [255.0, 52.0, 52.0]);
    }
    fx.tool(t);
}

/// The neon sign behind the Electric's back: a bolt in a frame, lit with somebody else's power, until its next hit.
fn neon_sign(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let out = b - it.goes;
    let spent = it.all("spent").next();
    if !s.there(it.by) || out > 1.2 {
        return;
    }
    // it comes along behind it, a little late
    let late = s.mid_at(it.by, (s.t - 0.05).max(it.from));
    let grows = spring(seg(b, 0.02, 0.55));
    let falls = seg(out, 0.1, 0.8);
    let at = (
        late.0,
        late.1 - 12.0,
        late.2 + 100.0 + 3.0 * wave(0.5 * b) - 150.0 * falls * falls,
    );
    if falls >= 1.0 {
        return;
    }
    // (it flickers on, as they do, and dies when its power is gone)
    let lit = if out >= 0.0 {
        0.0
    } else if b < 0.9 {
        if [0.12, 0.2, 0.38, 0.44, 0.62].iter().filter(|&&t| b > t).count() % 2 == 1 {
            1.0
        } else {
            0.1
        }
    } else {
        0.88 + 0.12 * wave(b)
    };
    let place = Place::facing(at, 0.9 * falls);
    let grows = 0.8 * grows;
    let mut board = Tool::sized(place, grows);
    board
        .rod((-24.0, -40.0), (-20.0, -74.0), 2.6, STEEL)
        .rod((24.0, -40.0), (20.0, -74.0), 2.6, STEEL)
        .slab(
            &[
                (-46.0, -40.0),
                (-46.0, 46.0),
                (-38.0, 54.0),
                (38.0, 54.0),
                (46.0, 46.0),
                (46.0, -40.0),
            ],
            [46.0, 34.0, 78.0],
        );
    fx.tool(board);
    let off = [88.0, 84.0, 116.0];
    let tube = |fx: &mut Fx, pts: &[(f64, f64)], w: f64, col: V3| {
        let pts: Vec<(P3, f64)> = (pts.iter())
            .map(|&(x, y)| (behind(place.point((grows * x, grows * y)), -14.0), grows * w / 2.0))
            .collect();
        fx.band(
            Band {
                pts: pts.into(),
                col: mix(off, col, lit),
                core: 0.45 * lit,
                ink: true,
                a: 1.0,
            },
            4,
        );
    };
    let frame = [
        (-37.0, -34.0),
        (-37.0, 40.0),
        (-32.0, 45.0),
        (32.0, 45.0),
        (37.0, 40.0),
        (37.0, -34.0),
    ];
    tube(fx, &frame, 6.0, [255.0, 70.0, 180.0]);
    let bolt: Vec<(f64, f64)> = (0..=BOLT.len())
        .map(|i| BOLT[i % BOLT.len()])
        .map(|(x, y)| (68.0 * x, 70.0 * y - 32.0))
        .collect();
    tube(fx, &bolt, 9.0, POWER);
    if lit > 0.3 {
        fx.glow(at, 78.0, POWER, 0.5 * lit);
        fx.lit(moved(at, (0.0, 40.0, 20.0)), POWER, 1.0 * lit, 120.0);
    }
    // all of it goes into one hit
    if let Some((t, &foe)) = spent.and_then(|t| Some((t, t.who.first()?))) {
        let now = b - t.b;
        if let Some(u) = after(now, 0.0, 0.4) {
            let (x, y, h) = s.mid(foe);
            let k = 1.0 - ei(u);
            let mid = between(at, (x, y, h), 0.5);
            fx.bolt(
                &[at, moved(mid, (0.0, 0.0, 46.0)), (x, y, h + 30.0)],
                20.0 * k,
                POWER,
                k,
                (now * s.beat * 24.0) as u64,
            );
            ragged_star(fx, (x, y, h + 44.0), 96.0 * k, 9, POWER, it.id + (u * 6.0) as u32);
        }
        fx.sparks(at, POWER, 18, now * s.beat, it.id.into());
    }
}

// ---- GUITAR SMASH

const CHERRY: V3 = [222.0, 30.0, 48.0];
const MAPLE: V3 = [236.0, 190.0, 120.0];

/// The outline of its body, the neck's end at (92, 0), and of the white plate on it.
const CORPUS: [(f64, f64); 17] = [
    (92.0, 9.0),
    (80.0, 25.0),
    (88.0, 37.0),
    (107.0, 33.0),
    (121.0, 26.0),
    (136.0, 35.0),
    (156.0, 37.0),
    (171.0, 22.0),
    (174.0, 0.0),
    (170.0, -23.0),
    (154.0, -38.0),
    (134.0, -36.0),
    (121.0, -26.0),
    (106.0, -32.0),
    (91.0, -33.0),
    (85.0, -21.0),
    (94.0, -9.0),
];
const PLATE: [(f64, f64); 7] = [
    (97.0, 5.0),
    (102.0, -23.0),
    (121.0, -18.0),
    (138.0, -26.0),
    (150.0, -14.0),
    (142.0, 6.0),
    (112.0, 9.0),
];

/// The body of an electric guitar on a page whose x runs from its head to its foot, moved back by `x`.
fn corpus(t: &mut Tool, x: f64) {
    let on = |pts: &[(f64, f64)]| pts.iter().map(|p| (p.0 - x, p.1)).collect::<Vec<_>>();
    t.slab(&on(&CORPUS), CHERRY).slab(&on(&PLATE), [250.0, 246.0, 238.0]);
    for at in [112.0, 127.0] {
        t.rod((at - x, -9.0), (at - x, 7.0), 3.6, BLACK);
    }
    t.rod((151.0 - x, -10.0), (151.0 - x, 9.0), 4.0, STEEL).metal();
}

/// Its neck from `x0` to `x1` on the same page, with its head if it starts at 0.
fn neck(t: &mut Tool, x: f64, x0: f64, x1: f64) {
    t.rod((x0 - x, 0.0), (x1 - x, 0.0), 6.5, MAPLE);
    for i in 0..((x1 - x0) / 17.0) as u32 {
        let at = x0 + 12.0 + 17.0 * f64::from(i) - x;
        t.rod((at, -5.0), (at, 5.0), 1.3, [120.0, 84.0, 60.0]);
    }
    if x0 <= 0.0 {
        t.slab(
            &[
                (8.0 - x, 8.0),
                (-14.0 - x, 15.0),
                (-26.0 - x, 9.0),
                (-22.0 - x, -7.0),
                (8.0 - x, -7.0),
            ],
            CHERRY,
        );
        for i in 0..3 {
            t.dot((2.0 - 10.0 * f64::from(i) - x, 13.0 + 1.5 * f64::from(i)), 3.4, STEEL);
        }
    }
}

/// How the Electric gets at the enemy with it: the way over the floor, how far that is, and how far it has to jump.
fn reach(s: &Scene, p: &Played) -> Option<(f64, f64, f64)> {
    let t = p.told("smash")?;
    let &[from, to] = t.sq.as_slice() else { return None };
    let (from, to) = (s.at(from), s.at(to));
    let far = dist(from, to);
    Some((angle(from, to), far, (far - 128.0).max(0.0)))
}

fn guitar_smash(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((way, _, _)) = reach(s, p) else { return };
    let foe = p.told("smash").and_then(|t| t.who.first().copied()).unwrap_or(p.who);
    let age = b * s.beat;
    if (-3.7..0.0).contains(&b) {
        // up over its head, wait for it, a bit further back, and down
        let lifts = spring(seg(b, -3.2, -2.3));
        let turn =
            lerp(0.35, 1.72, lifts) + 0.07 * wave(0.5 * b) * there(b, -2.3, -1.0, 0.3) + 0.62 * eo(seg(b, -1.0, -0.4))
                - 2.44 * ei(seg(b, -0.34, 0.0));
        let (x, y, h) = s.mid(p.who);
        let hands = (x, y + 14.0, h + 30.0);
        let dir = (
            dmath::cos(turn) * dmath::cos(way),
            dmath::cos(turn) * dmath::sin(way),
            dmath::sin(turn),
        );
        let place = Place::axis(hands, dir);
        let size = eo(seg(b, -3.7, -3.2));
        let mut t = Tool::sized(place, size);
        neck(&mut t, 14.0, 0.0, 96.0);
        corpus(&mut t, 14.0);
        for y in [-2.2, 2.2] {
            t.rod((-10.0, y), (134.0, y), 0.9, [250.0, 250.0, 255.0]);
        }
        fx.tool(t);
        if b > -0.34 {
            // a red sweep behind it
            let pts: Vec<P3> = (0..=8)
                .map(|i| {
                    let back = turn + 0.17 * f64::from(8 - i) * seg(b, -0.34, 0.0);
                    let r = 128.0;
                    (
                        hands.0 + r * dmath::cos(back) * dmath::cos(way),
                        hands.1 + r * dmath::cos(back) * dmath::sin(way),
                        hands.2 + r * dmath::sin(back),
                    )
                })
                .collect();
            fx.trail(&pts, 76.0, CHERRY, 0.75);
        }
        if let Some(u) = after(b, -2.35, 0.6) {
            glint(fx, place.point((148.0, 10.0)), 30.0 * bump(u), u);
        }
    }
    if b < 0.0 {
        return;
    }
    let (x, y, h) = s.mid(foe);
    let at = (x, y, h + 46.0);
    let seed = u64::from(p.sn) * 3;
    fx.blow(at, None, CHERRY, 1.6, age, seed);
    if let Some(u) = after(b, 0.0, 0.5) {
        let r = 150.0 * (0.8 + 0.2 * eo(4.0 * u)) * (1.0 - ei(u));
        ragged_star(
            fx,
            moved(at, (0.0, -20.0, 10.0)),
            r,
            10,
            CHERRY,
            p.sn + (9.0 * u) as u32,
        );
    }
    fx.chips(at, None, age, 1.0, 9, 380.0, CHERRY, seed);
    fx.chips(at, None, age, 1.0, 8, 340.0, MAPLE, seed + 1);
    fx.shock((x, y), 170.0, seg(age, 0.0, 0.42), CHERRY);
    // six strings let go
    for i in 0..6u32 {
        let d = |k: u64| dice(p.sn, 30 + 10 * u64::from(i) + k);
        let Some(u) = after(b, 0.0, 0.7 + 0.4 * d(0)) else {
            continue;
        };
        let ang = (f64::from(i) + 0.8 * d(1)) * dmath::TAU / 6.0;
        let long = 40.0 + 70.0 * eo(2.0 * u);
        let pts: Vec<(P3, f64)> = (0..=9)
            .map(|k| {
                let v = f64::from(k) / 9.0;
                let curl = 16.0 * v * wave(1.3 * v + 1.5 * u);
                let out = polar(polar((x, y), ang, 26.0 + long * v), ang + 1.57, curl);
                (up(out, h + 34.0 + 60.0 * v * (1.0 - u) - 40.0 * u), 2.6 * (1.0 - u))
            })
            .collect();
        fx.pipe(&pts, [240.0, 244.0, 255.0], 0.4);
    }
}

fn smashes(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some((way, _, leaps)) = reach(s, p) else {
        return Body::SAME;
    };
    if who == p.who {
        let on = ei(seg(b, -0.5, 0.0)) * (1.0 - eo(seg(b, 0.7, 1.25)));
        let (dx, dy) = polar((0.0, 0.0), way, leaps * on);
        let lean = if dmath::cos(way) >= 0.0 { 1.0 } else { -1.0 };
        let back = seg(b, -1.0, -0.4) * (1.0 - seg(b, -0.3, -0.05));
        let forth = seg(b, -0.2, 0.0) * (1.0 - seg(b, 0.35, 0.9));
        let high = 46.0 * hop(b, -0.5, 0.0) + if leaps > 0.0 { 30.0 * hop(b, 0.7, 1.25) } else { 0.0 };
        return Body {
            by: (dx, dy, high),
            roll: lean * (22.0 * forth - 16.0 * back),
            ..Body::SAME
        };
    }
    if p.told("smash").and_then(|t| t.who.first()) != Some(&who) {
        return Body::SAME;
    }
    // hammered flat, and it pops up again
    let flat = if b < 0.0 { 0.0 } else { 1.0 - spring(seg(b, 0.45, 1.2)) };
    Body {
        squash: (1.0 + 0.42 * flat, 1.0 - 0.56 * flat),
        ..Body::SAME
    }
}

/// How far the ring reaches at beat `b`, in squares from the middle of the wreck's one: it jumps out on every turn.
fn ring_at(it: &Stay, b: f64) -> f64 {
    it.all("grows")
        .take_while(|t| t.b <= b)
        .fold(0.0, |r, t| lerp(r, t.n, spring(seg(b, t.b, t.b + 0.55))))
}

fn wreck(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&sq) = it.came.sq.first() else { return };
    let (q, seed) = (s.at(sq), it.id * 17);
    let blows = it.all("blows").next();
    let out = b - it.goes;
    let far = ring_at(it, b);
    // how near the end is: all of it shakes more and more
    let ends = blows.map_or(0.0, |t| seg(b, t.b - 1.0, t.b));
    let shakes = (0.2 + 0.22 * far + 0.5 * ends).min(1.0);
    if out < 0.0 {
        let on = eo(seg(b, 0.15, 0.6));
        whining_ring(fx, s, sq, far, on, shakes, b, seed);
        broken_guitar(fx, s, q, b, shakes, seed);
    }
    // on goes the show
    if let Some(t) = blows {
        shades(fx, s, it.by, b, (t.b - 1.0, t.b + 2.0), 0.0);
        if let Some(u) = after(b, t.b + 0.75, 0.7) {
            let (x, y, h) = s.mid(it.by);
            glint(fx, (x + 34.0, y + 40.0, h + 48.0), 26.0 * bump(u), 0.9 * u);
        }
        if b >= t.b {
            goes_up(fx, s, sq, t.n as i32, b - t.b, seed);
        }
    } else if out >= 0.0 {
        // (nobody plays it any more)
        cloud(fx, up(q, 14.0), 60.0, 8, SMOKE, seg(out, 0.0, 1.2), seed);
    }
}

/// Every square of the stage in the ring round `sq`, and how far from it.
fn in_the_ring(s: &Scene, sq: Sq, r: i32) -> impl Iterator<Item = (Sq, i32)> {
    let (c, w) = (i32::from(sq.c), i32::from(sq.r));
    let geo = *s.geo;
    let all = (-r..=r).flat_map(move |y| (-r..=r).map(move |x| (x, y)));
    all.filter(move |&(x, y)| geo.on(c + x, w + y))
        .map(move |(x, y)| (Sq::new((c + x) as i8, (w + y) as i8), x.abs().max(y.abs())))
}

/// The ring round the wreck on `sq`, `far` squares wide on every side: a wave that never stops, and boards that shake.
#[allow(clippy::too_many_arguments)]
fn whining_ring(fx: &mut Fx, s: &Scene, sq: Sq, far: f64, on: f64, shakes: f64, b: f64, seed: u32) {
    if on <= 0.0 {
        return;
    }
    let q = s.at(sq);
    let tick = (b * 14.0).floor() as i64 as u32;
    let pulse = 1.0 - 0.45 * b.rem_euclid(1.0);
    let hot = mix(WHINE, WHITE, 0.35 * seg(shakes, 0.6, 1.0));
    for (i, (t, _)) in in_the_ring(s, sq, (far + 0.35).floor() as i32).enumerate() {
        let d = |k: u64| dice(seed + tick, 10 * i as u64 + k) - 0.5;
        let (x, y) = s.at(t);
        let (dx, dy) = (11.0 * shakes * d(1), 11.0 * shakes * d(2));
        let half = 43.0;
        fx.floor().rrect(
            x - half + dx,
            y - half + dy,
            2.0 * half,
            2.0 * half,
            6.0,
            WHINE,
            (0.16 + 0.24 * shakes) * on * pulse,
        );
        fx.light().rrect(
            x - half + dx,
            y - half + dy,
            2.0 * half,
            2.0 * half,
            6.0,
            WHINE,
            0.10 * on * pulse,
        );
    }
    // its edge: the wave itself
    let half = 100.0 * (far + 0.5) - 5.0;
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let n = (12.0 * (2.0 * far + 1.0)).round().max(8.0) as u32;
    let mut pts = Vec::with_capacity(4 * n as usize + 1);
    for (i, &(cx, cy)) in corners.iter().enumerate() {
        let (nx, ny) = corners[(i + 1) % 4];
        for k in 0..n {
            let v = f64::from(k) / f64::from(n);
            let (x, y) = (lerp(cx, nx, v), lerp(cy, ny, v));
            let high = (4.0 + 9.0 * shakes) * if k % 2 == 0 { 1.0 } else { -1.0 };
            let high = high * (0.6 + 0.8 * dice(seed + tick, u64::from(k + 100 * i as u32)));
            let (ox, oy) = if i % 2 == 0 { (0.0, high) } else { (high, 0.0) };
            pts.push((q.0 + half * x + ox, q.1 + half * y + oy));
        }
    }
    if let Some(&first) = pts.first() {
        pts.push(first);
    }
    for w in pts.windows(2) {
        fx.floor().line(w[0], w[1], 14.0, INK, 0.45 * on);
    }
    for w in pts.windows(2) {
        fx.floor().line(w[0], w[1], 8.0, hot, 0.95 * on);
        fx.light().line(w[0], w[1], 8.0, hot, 0.45 * on * pulse);
    }
}

/// What is left of the guitar at `q`, still plugged in: it jumps with every beat of its whine.
fn broken_guitar(fx: &mut Fx, s: &Scene, q: (f64, f64), b: f64, shakes: f64, seed: u32) {
    let falls = 90.0 * (1.0 - ei(seg(b, 0.0, 0.3))) + 20.0 * hop(b, 0.3, 0.6);
    let tick = (b * 14.0).floor() as i64 as u32;
    let d = |k: u64| dice(seed + tick, 700 + k) - 0.5;
    let hops = 13.0 * shakes * hop(b.rem_euclid(1.0), 0.0, 0.4);
    let at = (
        q.0 + 10.0 + 7.0 * shakes * d(0),
        q.1 + 34.0 + 5.0 * shakes * d(1),
        8.0 + falls + hops,
    );
    let ang = -0.42 + 0.10 * shakes * d(2);
    // the cable: out over the nearer side of the stage
    let side = if q.0 < 0.5 * (s.geo.tc(0.0, 0.0).0 - 50.0 + s.geo.x1()) {
        -1.0
    } else {
        1.0
    };
    let edge = if side < 0.0 {
        s.geo.tc(0.0, 0.0).0 - 56.0
    } else {
        s.geo.x1() + 6.0
    };
    let jack = polar((at.0, at.1), ang, 46.0);
    let pts: Vec<(P3, f64)> = (0..=18)
        .map(|i| {
            let v = f64::from(i) / 18.0;
            let x = lerp(jack.0, edge, v);
            let y = jack.1 + 16.0 * bump(2.0 * v).max(0.0) * (1.0 - v) + 13.0 * wave(1.2 * v) * bump(v);
            (up((x, y), 5.0 + (at.2 - 5.0) * (1.0 - seg(v, 0.0, 0.2))), 5.0)
        })
        .collect();
    fx.pipe(&pts, BLACK, 0.25);
    let mut body = Tool::new(Place::level(at, ang));
    // (the neck has broken off and hangs on by its strings)
    corpus(&mut body, 128.0);
    fx.tool(body);
    let bend = 0.85;
    let stump = polar((at.0, at.1), ang + dmath::PI, 40.0);
    let mut stick = Tool::new(Place::level(
        up(polar(stump, ang + dmath::PI + bend, 46.0), at.2 + 4.0),
        ang + bend,
    ));
    neck(&mut stick, 44.0, 0.0, 78.0);
    stick.slab(
        &[(30.0, 7.0), (45.0, 4.0), (37.0, 0.0), (46.0, -5.0), (30.0, -7.0)],
        [255.0, 226.0, 170.0],
    );
    fx.tool(stick);
    for i in 0..3u32 {
        // the strings curl up out of the break
        let lean = (f64::from(i) - 1.0) * 16.0;
        let wags = 5.0 * wave(2.0 * b + f64::from(i) / 3.0) * (0.4 + shakes);
        let from = up(stump, at.2 + 6.0);
        let pts: Vec<(P3, f64)> = (0..=7)
            .map(|k| {
                let v = f64::from(k) / 7.0;
                let round = 15.0 * v;
                (
                    (
                        from.0 + lean * v + round * wave(0.9 * v) + wags * v,
                        from.1,
                        from.2 + 48.0 * v - 9.0 * v * v,
                    ),
                    2.2,
                )
            })
            .collect();
        fx.pipe(&pts, [240.0, 244.0, 255.0], 0.4);
    }
    // it glows, and it whines: a wave on every beat
    let pulse = 1.0 - b.rem_euclid(1.0);
    fx.glow(at, 74.0, WHINE, (0.35 + 0.5 * shakes) * pulse);
    fx.lit(up((at.0, at.1), 50.0), WHINE, (0.7 + 1.2 * shakes) * pulse, 110.0);
    if let Some(u) = after(b.rem_euclid(1.0), 0.0, 0.7).filter(|_| b > 0.6) {
        fx.ring3(
            up((at.0, at.1), at.2 + 8.0),
            30.0 + (40.0 + 50.0 * shakes) * eo(u),
            7.0,
            WHINE,
            1.0 - u,
        );
    }
    fx.sparks(
        at,
        WHINE,
        8,
        b.rem_euclid(1.0) * s.beat,
        u64::from(seed) + b.max(0.0) as u64,
    );
}

/// The whole ring of `r` squares goes up, from the middle out.
fn goes_up(fx: &mut Fx, s: &Scene, sq: Sq, r: i32, b: f64, seed: u32) {
    let (q, age) = (s.at(sq), b * s.beat);
    for (i, (t, d)) in in_the_ring(s, sq, r).enumerate() {
        let k = |n: u64| dice(seed, 400 + 10 * i as u64 + n);
        let Some(u) = after(b, 0.11 * f64::from(d), 0.85 + 0.25 * k(0)) else {
            continue;
        };
        let (x, y) = s.at(t);
        let high = (150.0 + 60.0 * k(1))
            * if u < 0.12 {
                0.7 + 2.5 * u
            } else {
                1.0 - ei((u - 0.12) / 0.88)
            };
        let w = 45.0 * (1.0 - 0.5 * u);
        let flame = |w: f64, h: f64| {
            [
                (-w, 0.0),
                (-0.72 * w, (0.42 + 0.2 * k(2)) * h),
                (-0.38 * w, 0.30 * h),
                (-0.06 * w, h),
                (0.26 * w, 0.36 * h),
                (0.66 * w, (0.5 + 0.2 * k(3)) * h),
                (w, 0.0),
            ]
        };
        let mut f = Tool::new(Place::facing(up((x, y + 20.0), 0.0), 0.12 * (k(4) - 0.5)));
        f.slab(&flame(w, high), WHINE)
            .flat()
            .slab(&flame(0.55 * w, 0.62 * high), [232.0, 255.0, 214.0])
            .flat();
        fx.tool(f);
        fx.square(t, WHINE, 1.0 - u);
    }
    let wide = 100.0 * (f64::from(r) + 0.5);
    let at = up(q, 40.0);
    if let Some(u) = after(b, 0.0, 0.6) {
        ragged_star(
            fx,
            at,
            150.0 * (0.85 + 0.15 * eo(4.0 * u)) * (1.0 - ei(u)),
            12,
            WHINE,
            seed + (8.0 * u) as u32,
        );
    }
    fx.shock(q, 1.25 * wide, seg(age, 0.0, 0.55), WHINE);
    fx.shock(q, 0.8 * wide, seg(age, 0.12, 0.6), WHITE);
    fx.flash(at, WHINE, 3.0, 1.2 * wide, age);
    fx.glow(at, 190.0, WHINE, 0.9 * (1.0 - seg(b, 0.05, 0.6)));
    fx.chips(at, None, age, 1.2, 12, 520.0, CHERRY, seed.into());
    fx.chips(at, None, age, 1.2, 6, 460.0, MAPLE, u64::from(seed) + 1);
    fx.scorch(q, 74.0, 0.9 * (1.0 - seg(b, 1.0, 2.0)), seed.into());
    cloud(
        fx,
        up(q, 30.0),
        120.0,
        13,
        [196.0, 236.0, 200.0],
        seg(b, 0.2, 1.9),
        seed,
    );
}

/// Whoever is in the ring when it goes up goes up too.
fn blown_up(it: &Stay, b: f64, who: usize) -> Body {
    let Some(t) = it.all("blows").next() else {
        // (or stands on boards that shake)
        return Body::SAME;
    };
    if !t.who.contains(&who) {
        return Body::SAME;
    }
    let u = seg(b, t.b + 0.1, t.b + 1.15);
    if u <= 0.0 || b > t.b + 1.9 {
        return Body::SAME;
    }
    let lands = 0.3 * hop(b, t.b + 1.14, t.b + 1.45);
    Body {
        by: (0.0, 0.0, 135.0 * bump(u)),
        roll: 720.0 * u,
        squash: (1.0 + 0.8 * lands, 1.0 - lands),
        tint: [0.62, 1.0, 0.66].map(|v| lerp(v, 1.0, seg(b, t.b + 1.0, t.b + 1.8))),
        ..Body::SAME
    }
}
