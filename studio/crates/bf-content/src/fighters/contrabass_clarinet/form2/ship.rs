//! What was on the other end of the rope: the bow of an ocean liner, seen from ahead. One flat picture, whatever its size: navy
//! steel left and right of a clear stem, a white rim, red below, a bridge full of lit windows, and two anchors that sit there
//! like eyes. Its lights are the ones the fog showed all fight (`fog.rs`).

use bf_core::dmath as dm;

use super::INK;
use super::canvas::{Canvas, P2, Rgb, mix};
use super::fog::{self, Puff, cloud, lash};
use super::water::FOAM;

const GREEN: [Rgb; 2] = [[16, 96, 60], [80, 255, 140]];
const RED: [Rgb; 2] = [[120, 20, 30], [255, 72, 60]];
const STEEL: [Rgb; 3] = [[92, 104, 124], [170, 184, 198], [240, 246, 250]];
const HOLE: Rgb = [6, 8, 16];

/// Its drawing's own measures (scale 1): half its deck, the side lights on the bridge's ends, the white ones on the mast, the
/// two holes of the anchors; all up from the stem's foot.
const HALF: f64 = 152.0;
const WINGS: P2 = (134.0, 284.0);
const MAST: [f64; 2] = [377.0, 476.0];
const EYES: P2 = (47.0, 126.0);

/// The scale at which it is 230 pixels wide, and the one at which its lights are those of the fog's last step.
pub(super) const FULL: f64 = 0.757;
pub(super) const FAR: f64 = 23.0 / WINGS.0;

/// Where it is when all one saw of it was the lights: the stem's foot and the scale.
pub(super) fn far(post: P2) -> (P2, f64) {
    ((post.0, post.1 - fog::SIDE_UP + WINGS.1 * FAR), FAR)
}

/// One of its eyes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Eye {
    /// The anchor in its hole, turned by so much (radians) while it rattles.
    Anchor(f64),
    /// The empty hole.
    Hole,
    /// The flap over the hole, 0 open to 1 shut: it has winked.
    Shut(f64),
}

/// The ship at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bow {
    /// The eyes on our left and our right.
    pub left: Eye,
    pub right: Eye,
    /// Its windows and lamps are on.
    pub lit: bool,
    /// The water before it (0 to 1), and seconds, for its movement.
    pub foam: f64,
    pub t: f64,
}

impl Default for Bow {
    fn default() -> Bow {
        Bow {
            left: Eye::Anchor(0.0),
            right: Eye::Anchor(0.0),
            lit: true,
            foam: 0.0,
            t: 0.0,
        }
    }
}

/// Where the middle of an eye is (`side` -1 our left, +1 our right) of a ship with its stem's foot at (`cx`, `by`), scale `k`.
pub(super) fn eye_at(cx: f64, by: f64, k: f64, side: f64) -> P2 {
    (cx + side * EYES.0 * k, by - EYES.1 * k)
}

/// The waterline and the deck's edge at `t` (0 the stem, 1 the side): how far out, how far up.
fn water_at(t: f64) -> P2 {
    (112.0 * dm::pow(t, 0.75), 52.0 * dm::pow(t, 1.5))
}

fn deck_at(t: f64) -> P2 {
    (HALF * dm::pow(t, 0.62), 176.0 + 34.0 * dm::pow(t, 1.3))
}

/// A point of the hull's side: `t` along it, `v` from the waterline (0) to the deck (1). It flares outward.
fn plate(t: f64, v: f64) -> P2 {
    let (w, d) = (water_at(t), deck_at(t));
    let out = 0.75 * dm::pow(v, 1.5) + 0.25 * v;
    (w.0 + (d.0 - w.0) * out, w.1 + (d.1 - w.1) * v)
}

/// The floor or picture the hull covers: its outline, for a shadow or to know what it hides.
pub(super) fn outline(cx: f64, by: f64, k: f64) -> Vec<P2> {
    let side = |s: f64| -> Vec<P2> {
        let mut p: Vec<P2> = (0..=10).map(|i| water_at(f64::from(i) / 10.0)).collect();
        p.push(deck_at(1.0));
        p.iter().map(|q| (cx + s * q.0 * k, by - q.1 * k)).collect()
    };
    let mut p = side(1.0);
    p.extend(side(-1.0).into_iter().rev());
    p
}

/// The bow with its stem's foot at (`cx`, `by`), scale `k` ([`FULL`] is the biggest). Behind the balls it goes on one canvas;
/// who is flat on its stem is drawn over it.
pub(super) fn bow(cv: &mut Canvas, cx: f64, by: f64, k: f64, o: &Bow) {
    let mut own = Canvas::new(cv.x0, cv.y0, cv.w, cv.h);
    let f = |p: P2| (cx + p.0 * k, by - p.1 * k);
    upper(&mut own, cx, by, k, o.lit);
    // the foredeck
    let steps = |s: f64| {
        (0..=12)
            .map(move |i| deck_at(f64::from(i) / 12.0))
            .map(move |p| (s * p.0, p.1))
    };
    let mut deck: Vec<P2> = steps(1.0).map(f).collect();
    deck.extend(steps(-1.0).collect::<Vec<_>>().into_iter().rev().map(f));
    own.poly(&deck, [146, 92, 56]);
    hull(&mut own, &f);
    // the stem: a clear edge from top to foot
    let w = (2.6 * k).max(0.8);
    let (foot, top) = (f((0.0, 1.0)), f((0.0, 178.0)));
    own.poly(
        &[
            (foot.0 - w, foot.1),
            (foot.0 + 0.8 * w, foot.1),
            (top.0 + w, top.1),
            (top.0 - 1.3 * w, top.1),
        ],
        [156, 184, 212],
    );
    ports(&mut own, &f, k, o.lit);
    own.outline(INK);
    cv.stamp(&own);
    if o.lit {
        for (s, col) in [(-1.0, GREEN), (1.0, RED)] {
            let c = f((s * WINGS.0, WINGS.1));
            let r = (11.0 * k).clamp(3.6, 9.0);
            cv.disc(c, r, col[0]);
            cv.disc(c, 0.62 * r, col[1]);
            cv.disc((c.0 - 0.12 * r, c.1 - 0.12 * r), 0.26 * r, [255, 255, 250]);
        }
        for h in MAST {
            let c = f((0.0, h));
            let r = (9.0 * k).clamp(3.4, 6.5);
            cv.disc(c, r, [150, 160, 156]);
            cv.disc(c, 0.64 * r, [255, 250, 220]);
        }
    }
    for (s, e) in [(-1.0, o.left), (1.0, o.right)] {
        eye(cv, eye_at(cx, by, k, s), k, e, s);
    }
    if o.foam > 0.02 {
        skirt(cv, cx, by, k, o);
    }
}

/// What stands on the deck: the funnel, the mast, two decks of cabins, the bridge from side to side.
fn upper(cv: &mut Canvas, cx: f64, by: f64, k: f64, lit: bool) {
    let mut bar = |x0: f64, x1: f64, y0: f64, y1: f64, col: Rgb| {
        let (l, r) = ((cx + x0 * k).round(), (cx + x1 * k).round());
        let (t, b) = ((by - y1 * k).round(), (by - y0 * k).round());
        cv.poly(
            &[
                (l, t),
                (r.max(l + 1.0), t),
                (r.max(l + 1.0), b.max(t + 1.0)),
                (l, b.max(t + 1.0)),
            ],
            col,
        );
    };
    bar(-22.0, 22.0, 296.0, 362.0, [158, 28, 40]);
    bar(-22.0, -10.0, 296.0, 344.0, [206, 52, 58]);
    bar(-22.0, 22.0, 344.0, 362.0, [22, 24, 38]);
    // the mast before it
    let w = (2.0 / k).max(4.0) * 0.5;
    bar(-w, w, 296.0, MAST[1], [196, 208, 220]);
    bar(-30.0, 30.0, MAST[0] - 12.0, MAST[0] - 8.0, [150, 166, 184]);
    bar(-112.0, 112.0, 196.0, 264.0, [150, 172, 190]);
    bar(40.0, 112.0, 196.0, 264.0, [128, 150, 172]);
    bar(-112.0, 112.0, 256.0, 264.0, [92, 112, 136]);
    bar(-WINGS.0, WINGS.0, 262.0, 298.0, [190, 206, 218]);
    bar(60.0, WINGS.0, 262.0, 298.0, [166, 184, 202]);
    bar(-WINGS.0, WINGS.0, 291.0, 298.0, [250, 252, 252]);
    bar(-WINGS.0, WINGS.0, 262.0, 265.5, [92, 112, 136]);
    // windows of whole pixels, evenly spaced
    let mut row = |y0: f64, high: f64, half: f64, wide: f64, gap: f64, hue: &dyn Fn(i32) -> Rgb| {
        let (w, h) = ((wide * k).round().max(1.0), (high * k).round().max(1.0));
        let step = w + (gap * k).round().max(1.0);
        let n = ((2.0 * half * k + step - w) / step).floor().max(1.0);
        let x0 = (cx - 0.5 * (n * step - (step - w))).round();
        let y = (by - (y0 + high) * k).round();
        for i in 0..n as i32 {
            let x = x0 + step * f64::from(i);
            for a in 0..w as i32 {
                for b in 0..h as i32 {
                    cv.put(x as i32 + a, y as i32 + b, hue(i));
                }
            }
        }
    };
    let dark = [66, 86, 108];
    let on = move |c: Rgb, yes: bool| if lit && yes { c } else { dark };
    row(270.0, 15.0, 118.0, 14.0, 5.5, &|_| on([255, 228, 134], true));
    row(236.0, 11.0, 100.0, 11.0, 9.0, &|_| on([255, 208, 104], true));
    row(214.0, 11.0, 100.0, 11.0, 9.0, &|i| on([255, 208, 104], i % 3 != 1));
}

/// The two sides of steel, plate by plate, from the stem outward: the light falls on our left one.
fn hull(cv: &mut Canvas, f: &impl Fn(P2) -> P2) {
    const N: usize = 11;
    // where one colour ends and the next begins, from the waterline up
    const BELTS: [f64; 7] = [0.0, 0.13, 0.165, 0.45, 0.72, 0.93, 1.0];
    for (side, near, off) in [(-1.0, [74, 97, 134], [22, 31, 50]), (1.0, [38, 49, 77], [14, 19, 32])] {
        for b in 0..BELTS.len() - 1 {
            for i in 0..N {
                let steel = mix(near, off, dm::pow(i as f64 / (N as f64 - 1.0), 0.8));
                let lift = |k: f64| steel.map(|v| (f64::from(v) * k).min(255.0) as u8);
                let col = match (b, side < 0.0) {
                    (0, true) => [198, 44, 46],
                    (0, false) => [130, 24, 38],
                    (1, true) => [242, 234, 208],
                    (1, false) => [172, 162, 152],
                    (3, _) => lift(1.10),
                    (4, _) => lift(1.23),
                    (5, true) => [246, 251, 252],
                    (5, false) => [170, 186, 202],
                    _ => steel,
                };
                let (a, z) = (i as f64 / N as f64, (i as f64 + 1.0) / N as f64);
                let p = |t: f64, v: f64| {
                    let q = plate(t, v);
                    f((side * q.0, q.1))
                };
                cv.poly(
                    &[p(a, BELTS[b]), p(z, BELTS[b]), p(z, BELTS[b + 1]), p(a, BELTS[b + 1])],
                    col,
                );
            }
        }
    }
}

/// The round windows under the rim.
fn ports(cv: &mut Canvas, f: &impl Fn(P2) -> P2, k: f64, lit: bool) {
    let r = 2.5 * k;
    if r < 0.55 {
        return;
    }
    for side in [-1.0, 1.0] {
        for i in 0..6 {
            let q = plate(0.44 + 0.092 * f64::from(i), 0.82);
            let c = f((side * q.0, q.1));
            if r > 1.2 {
                cv.disc(c, r + 1.0, INK);
            }
            cv.disc(c, r.max(0.9), if lit { [255, 220, 120] } else { [60, 74, 96] });
        }
    }
}

/// The hole of an anchor and what is in it; `side` -1 our left.
fn eye(cv: &mut Canvas, c: P2, k: f64, e: Eye, side: f64) {
    let r = 13.0 * k;
    if r < 2.0 {
        cv.disc(c, 1.3, if matches!(e, Eye::Anchor(_)) { STEEL[1] } else { HOLE });
        return;
    }
    let mut own = Canvas::round(c, (3.0 * r) as i32 + 6, (4.0 * r) as i32 + 6);
    let rim = if side < 0.0 { [120, 148, 184] } else { [84, 106, 142] };
    if e == Eye::Shut(1.0) {
        // shut: smooth steel with one curved line
        lash(cv, (c.0, c.1 - 0.05 * r), 1.35 * r, [206, 222, 238]);
        return;
    }
    own.ellipse(c, r + (2.0 * k).max(1.0), r + (2.0 * k).max(1.0), rim);
    own.ellipse(c, r, r, HOLE);
    if let Eye::Shut(u) = e {
        // the flap comes down over it
        let u = u.clamp(0.0, 1.0);
        let flap = if side < 0.0 { [62, 82, 116] } else { [46, 60, 90] };
        let edge = c.1 - r + 2.0 * r * u;
        own.fill(&[(c.0 - r, c.1 - r), (c.0 + r, c.1 + r)], 0.0, |x, y| {
            let (dx, dy) = (x - c.0, y - c.1);
            (dx * dx + dy * dy <= r * r && y <= edge).then_some(if y > edge - 1.5 { rim } else { flap })
        });
    }
    own.outline(INK);
    cv.stamp(&own);
    if let Eye::Anchor(a) = e {
        anchor(cv, (c.0, c.1 + 17.0 * k), 1.14 * k, a);
    }
}

/// An anchor whose shank's middle is at `at`, turned by `rot`: 45 pixels wide and high at scale 1.
pub(super) fn anchor(cv: &mut Canvas, at: P2, s: f64, rot: f64) {
    let (c, n) = (dm::cos(rot), dm::sin(rot));
    let f = |x: f64, y: f64| (at.0 + s * (x * c - y * n), at.1 + s * (x * n + y * c));
    let reach = (34.0 * s) as i32 + 3;
    let mut own = Canvas::round(at, reach, reach);
    let arc = |r: f64, y: f64, ry: f64| -> Vec<P2> {
        (0..=14)
            .map(|i| {
                let t = -1.35 + 2.7 * f64::from(i) / 14.0;
                f(r * dm::sin(t), y + ry * dm::cos(t))
            })
            .collect()
    };
    // the ring it hangs on
    let ring = f(0.0, -20.0);
    own.disc(ring, 5.6 * s, STEEL[1]);
    own.disc(ring, 2.5 * s, HOLE);
    let mut arms = arc(18.5, 2.0, 17.5);
    arms.extend(arc(12.0, 1.0, 10.5).into_iter().rev());
    own.poly(&arms, STEEL[1]);
    // its under side is dark
    let mut low = arc(18.5, 2.0, 17.5);
    low.extend(arc(16.6, 1.6, 14.8).into_iter().rev());
    own.poly(&low, STEEL[0]);
    for k in [-1.0, 1.0] {
        own.poly(
            &[f(23.0 * k, 8.0), f(15.5 * k, -6.0), f(9.5 * k, 9.5)],
            if k < 0.0 { STEEL[2] } else { STEEL[1] },
        );
    }
    own.poly(&[f(-3.0, -16.0), f(3.0, -16.0), f(3.0, 17.0), f(-3.0, 17.0)], STEEL[1]);
    own.poly(
        &[f(-3.0, -16.0), f(-0.6, -16.0), f(-0.6, 16.0), f(-3.0, 16.0)],
        STEEL[2],
    );
    own.poly(
        &[f(-10.0, -13.5), f(10.0, -13.5), f(10.0, -9.0), f(-10.0, -9.0)],
        STEEL[1],
    );
    own.poly(
        &[f(-10.0, -13.5), f(10.0, -13.5), f(10.0, -11.6), f(-10.0, -11.6)],
        STEEL[2],
    );
    own.outline(INK);
    cv.stamp(&own);
}

/// The water piled along its foot.
fn skirt(cv: &mut Canvas, cx: f64, by: f64, k: f64, o: &Bow) {
    let g = o.foam.clamp(0.0, 1.0);
    let mut puffs: Vec<Puff> = vec![];
    for i in 0..15 {
        let t = f64::from(i) / 14.0;
        let p = water_at(t);
        for side in [-1.0, 1.0] {
            let a = 2.7 * f64::from(i) + 1.3 * side;
            // it runs back along the hull
            let bob = dm::sin(9.0 * o.t - a);
            let r = (15.5 + 3.0 * dm::sin(1.9 * a)) * (1.15 - 0.42 * t) * (0.45 + 0.55 * g);
            puffs.push((
                (
                    (cx + side * (p.0 + 7.0 * g) * k).round(),
                    (by - (p.1 - 4.0 - 3.0 * bob) * k).round(),
                ),
                r * k,
            ));
        }
    }
    cloud(cv, &puffs, FOAM, [3.0 * k, 7.0 * k], INK);
}
