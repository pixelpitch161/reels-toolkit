//! The VS-card panel patterns of the fighters made from scratch (Nov 16, 2026), one function each, drawn the way
//! the older fighters' panels are (`bf_picture::title::patterns`): `base` is the panel's gradient over the whole
//! card, changed in place, and `SIDE` ([`layout::side`]) tells the two halves apart (above zero is the left
//! fighter's, the top left). Each look's `title_pattern` calls its own function here. Judged by eye, not ported.

use bf_core::dmath;
use bf_picture::bold::px;
use bf_picture::img::RgbF;
use bf_picture::title::layout;

/// Every pixel of `base` with its `(x, y)` and its distance from the divider (`SIDE`): `f` gives a multiplier
/// and a lift (added as `255 * lift`) for that pixel.
fn shade(base: &mut RgbF, f: impl Fn(f64, f64, f64) -> (f64, f64)) {
    let side = layout::side();
    for y in 0..base.h {
        for x in 0..base.w {
            let s = side.px(x, y)[0];
            let (mul, lift) = f(x as f64, y as f64, s);
            for v in base.px_mut(x, y).iter_mut() {
                *v = *v * mul + 255.0 * lift;
            }
        }
    }
}

/// The distance from the panel's own outer corner (the top left above the divider, the bottom right below it).
fn from_corner(x: f64, y: f64, s: f64, w: f64, h: f64) -> f64 {
    let (cx, cy) = if s > 0.0 { (0.0, 0.0) } else { (w, h) };
    dmath::hypot(x - cx, y - cy)
}

/// CORNET: rows of small wrapped coils (the cornet's tight loops of tubing), each ring lit on its inner edge.
pub fn cornet(base: &mut RgbF) {
    shade(base, |x, y, _| {
        let row = (y / 64.0).floor();
        let ox = if row as i64 % 2 == 0 { 0.0 } else { 32.0 };
        let (gx, gy) = (((x + ox) / 64.0).fract() - 0.5, (y / 64.0).fract() - 0.5);
        let r = dmath::hypot(gx * 1.3, gy) * 64.0;
        if r > 28.0 {
            return (0.94, 0.0);
        }
        let q = (r / 7.0).fract();
        if q < 0.25 {
            (1.0, 0.09)
        } else if q > 0.8 {
            (0.86, 0.0)
        } else {
            (1.0, 0.0)
        }
    });
}

/// MARIMBA: rosewood bars of stepped lengths side by side, with a resonator tube's round mouth under each.
pub fn marimba(base: &mut RgbF) {
    shade(base, |x, y, _| {
        let col = (x / 30.0).floor();
        let fx = (x / 30.0).fract();
        let len = 150.0 + 90.0 * (1.0 + dmath::sin(col * 0.7)) / 2.0;
        let fy = y % 300.0;
        let top = (300.0 - len) / 2.0;
        if fx < 0.14 {
            return (0.78, 0.0);
        }
        if fy > top && fy < top + len {
            // the bar: grain across it, a lit top edge and a mounting hole near each end
            let grain = 0.03 * dmath::sin(fy * 0.9 + col * 3.0);
            let edge = if fy - top < 5.0 { 0.08 } else { 0.0 };
            let hole = ((fx - 0.57) * 30.0).abs() < 2.5
                && ((fy - top - 18.0).abs() < 2.5 || (top + len - 18.0 - fy).abs() < 2.5);
            if hole { (0.6, 0.0) } else { (1.04 + grain, edge) }
        } else {
            let r = dmath::hypot(
                (fx - 0.57) * 30.0,
                fy - if fy < top { top / 2.0 } else { 300.0 - top / 2.0 },
            );
            if r < 9.0 {
                (0.66, 0.0)
            } else if r < 12.0 {
                (1.0, 0.07)
            } else {
                (0.88, 0.0)
            }
        }
    });
}

/// PICCOLO: bright, thin streaks of a high whistle leaning along the divider, with small tone holes in rows.
pub fn piccolo(base: &mut RgbF) {
    shade(base, |x, y, s| {
        let along = x * 0.77 + y * 0.64;
        let lane = (s / 26.0).fract();
        let streak = if lane < 0.08 { 0.07 } else { 0.0 };
        let (gx, gy) = ((along / 40.0).fract() - 0.5, lane - 0.55);
        let r = dmath::hypot(gx * 40.0, gy * 26.0);
        let hole = if r < 4.0 {
            (0.7, 0.0)
        } else if r < 6.5 {
            (1.0, 0.12)
        } else {
            (1.0, 0.0)
        };
        let glint = if ((along + s * 3.0) / 97.0).fract() < 0.015 {
            0.10
        } else {
            0.0
        };
        (hole.0, hole.1 + streak + glint)
    });
}

/// SOPRANO SAX: a straight body's rows of pearl-topped keys, slanting across the panel.
pub fn soprano_sax(base: &mut RgbF) {
    shade(base, |x, y, _| {
        let (u, v) = (x * 0.9 + y * 0.44, -x * 0.44 + y * 0.9);
        let lane = (v / 70.0).fract();
        let rod = if (lane - 0.5).abs() < 0.03 { 0.06 } else { 0.0 };
        let (gx, gy) = ((u / 46.0).fract() - 0.5, lane - 0.5);
        let r = dmath::hypot(gx * 46.0, gy * 70.0);
        if r < 6.0 {
            (1.0, 0.18)
        } else if r < 13.0 {
            (0.82, 0.0)
        } else if r < 15.0 {
            (1.0, 0.08)
        } else {
            (0.97, rod)
        }
    });
}

/// MELLOPHONE: the forward bell's flare, wide rings opening from the panel's outer corner.
pub fn mellophone(base: &mut RgbF) {
    let (w, h) = (base.w as f64, base.h as f64);
    shade(base, |x, y, s| {
        let r = from_corner(x, y, s, w, h);
        let q = (r.sqrt() / 2.2).fract();
        let fade = (1.0 - r / 900.0).max(0.25);
        if q < 0.12 {
            (1.0, 0.11 * fade)
        } else if q > 0.85 {
            (1.0 - 0.14 * fade, 0.0)
        } else {
            (1.0, 0.0)
        }
    });
}

/// TIMPANI: a hammered copper kettle, a honeycomb of dimples each lit at the top left and shaded at the bottom right.
pub fn timpani(base: &mut RgbF) {
    shade(base, |x, y, _| {
        let row = (y / 22.0).floor();
        let ox = if row as i64 % 2 == 0 { 0.0 } else { 13.0 };
        let (gx, gy) = (((x + ox) / 26.0).fract() - 0.5, (y / 22.0).fract() - 0.5);
        let r = dmath::hypot(gx * 26.0, gy * 22.0);
        if r > 10.0 {
            return (0.9, 0.0);
        }
        let light = -(gx + gy) * 1.4;
        (1.0 + 0.1 * light.min(0.0), 0.08 * light.max(0.0))
    });
}

/// CONTRABASSOON: thick plumbing pipes along the divider, shaded round, with a collar and bolts at each joint.
pub fn contrabassoon(base: &mut RgbF) {
    shade(base, |x, y, s| {
        let lane = (s.abs() / 52.0).fract();
        let along = x * 0.77 + y * 0.64;
        if lane > 0.62 {
            return (0.8, 0.0);
        }
        let t = lane / 0.62;
        let round = dmath::sin(t * dmath::PI);
        let joint = (along / 150.0).fract();
        if joint < 0.06 {
            let bolt = (t - 0.2).abs() < 0.08 || (t - 0.8).abs() < 0.08;
            return if bolt { (1.0, 0.16) } else { (0.9 + 0.12 * round, 0.05) };
        }
        let shine = if (t - 0.3).abs() < 0.05 { 0.07 } else { 0.0 };
        (0.86 + 0.16 * round, shine)
    });
}

/// CONTRABASSOON, the plumber (its second form): a wall of plumbing. Fat pipes in quarter bends that lead nowhere, a flange at every joint, drops at some of
/// them, and here and there a rubber duck.
pub fn contrabassoon_plumber(base: &mut RgbF) {
    const CELL: f64 = 66.0;
    /// Half as thick as a pipe, as a flange.
    const PIPE: f64 = 14.0;
    const FLANGE: f64 = 19.0;
    /// A duck at `(u, v)` from its middle, looking left.
    fn duck(u: f64, v: f64) -> Option<(f64, f64)> {
        let oval = |x: f64, y: f64, rx: f64, ry: f64| dmath::hypot((u - x) / rx, (v - y) / ry);
        let (body, head) = (oval(3.0, 8.0, 20.0, 13.0), oval(-9.0, -10.0, 11.0, 10.5));
        let tail = (12.0..27.0).contains(&u) && v > 10.0 - (u - 10.0) * 0.95 && v < 8.0;
        let bill = oval(-21.0, -8.0, 7.5, 3.4);
        if oval(-12.0, -12.5, 2.2, 2.6) < 1.0 {
            return Some((0.3, 0.0));
        }
        if bill < 1.0 {
            return Some((1.0, 0.3));
        }
        let wing = oval(7.0, 7.0, 10.0, 6.0);
        if body < 1.0 || head < 1.0 || tail {
            return Some(if (0.78..1.0).contains(&wing) {
                (1.0, 0.28)
            } else {
                (1.0, 0.46)
            });
        }
        // its outline
        let near = oval(3.0, 8.0, 22.6, 15.6) < 1.0
            || oval(-9.0, -10.0, 13.6, 13.1) < 1.0
            || oval(-21.0, -8.0, 10.0, 6.0) < 1.0;
        near.then_some((0.35, 0.0))
    }
    let hash = |a: f64, b: f64| {
        let v = dmath::sin(a * 127.1 + b * 311.7) * 43758.5453;
        v - v.floor()
    };
    shade(base, |x, y, _| {
        let (cx, cy) = ((x / CELL).floor(), (y / CELL).floor());
        let (u, v) = (x - cx * CELL, y - cy * CELL);
        // a duck sits in the middle of some cells
        if hash(cx + 3.0, cy) > 0.86
            && let Some(c) = duck(u - CELL / 2.0, v - CELL / 2.0)
        {
            return c;
        }
        // two quarter bends, round two opposite corners
        let turned = hash(cx, cy) > 0.5;
        let corners = if turned {
            [(0.0, 0.0), (CELL, CELL)]
        } else {
            [(CELL, 0.0), (0.0, CELL)]
        };
        let mut best = (f64::INFINITY, 0.0, 0.0);
        for (a, b) in corners {
            let r = dmath::hypot(u - a, v - b);
            let d = r - CELL / 2.0;
            if d.abs() < best.0 {
                // which side of the pipe looks to the upper left
                let lit = -((u - a) + (v - b)) / r.max(1.0) * d / PIPE;
                best = (d.abs(), lit, (u - a).abs().min((v - b).abs()));
            }
        }
        let (d, lit, joint) = best;
        if joint < 4.5 && d < FLANGE {
            return if d > FLANGE - 2.0 || joint > 3.4 {
                (0.5, 0.0)
            } else {
                (1.0, 0.24 + 0.1 * lit)
            };
        }
        if d < PIPE {
            return if d > PIPE - 2.0 {
                (0.42, 0.0)
            } else {
                (1.0 - 0.22 * (-lit).max(0.0), 0.05 + 0.2 * lit.max(0.0))
            };
        }
        // a drop under some joints
        let (du, dv) = (u - CELL / 2.0, v - 24.0 - 14.0 * hash(cx, cy + 9.0));
        if hash(cx + 7.0, cy) > 0.6 && dmath::hypot(du, dv.max(0.0) + 0.45 * dv.min(0.0)) < 4.6 + 0.25 * dv.min(0.0) {
            return (1.0, 0.36);
        }
        (0.62, 0.0)
    });
}

/// FLUGELHORN, the moth: rows of lampshades that hang on their cords with the light falling out of them, and in every light a
/// moth on its way up.
pub fn flugelhorn_moth(base: &mut RgbF) {
    const W: f64 = 92.0;
    const H: f64 = 118.0;
    /// Where its light begins.
    const LOW: f64 = 45.0;
    /// Whether `(u, v)` is on a moth round the origin: half its outline, the other half is the same.
    fn moth(u: f64, v: f64) -> bool {
        const HALF: [(f64, f64); 9] = [
            (0.0, -6.0),
            (4.0, -4.0),
            (15.0, -10.0),
            (12.0, 0.0),
            (7.0, 3.0),
            (8.5, 9.0),
            (5.5, 16.0),
            (3.0, 7.0),
            (0.0, 6.0),
        ];
        let u = u.abs();
        let mut inside = false;
        for (i, a) in HALF.iter().enumerate() {
            let b = HALF[(i + 1) % HALF.len()];
            if (a.1 <= v) != (b.1 <= v) && u < a.0 + (b.0 - a.0) * (v - a.1) / (b.1 - a.1) {
                inside = !inside;
            }
        }
        inside
    }
    shade(base, |x, y, _| {
        let line = (y / H).floor();
        let shift = if line as i64 % 2 == 0 { 0.0 } else { W / 2.0 };
        let cell = ((x + shift) / W).floor();
        let (u, v) = (((x + shift) / W - cell - 0.5) * W, (y / H - line) * H);
        if v < 22.0 {
            return if u.abs() < 1.2 { (0.45, 0.0) } else { (0.78, 0.0) };
        }
        let half = 9.0 + (v - 22.0) * 0.6;
        if v < LOW {
            // the shade, with its hem
            let d = u.abs() - half;
            if d < 0.0 {
                let rim = v < 24.5 || v > LOW - 3.0;
                let fold = (u / half * 3.5).rem_euclid(1.0) < 0.14;
                return if rim {
                    (1.0, 0.36)
                } else if fold {
                    (0.4, 0.0)
                } else {
                    (0.56, 0.0)
                };
            }
            return (if d < 2.0 { 0.45 } else { 0.78 }, 0.0);
        }
        // its light, in two steps, and the moth in it
        let far = v - LOW;
        let d = u.abs() - (23.0 + 0.36 * far);
        if d > 0.0 {
            return (0.78, 0.0);
        }
        let to = if (cell + line) as i64 % 2 == 0 { 7.0 } else { -7.0 };
        let (mu, mv) = (u - to, v - LOW - 34.0);
        let (mu, mv) = (0.94 * mu + 0.02 * to * mv, 0.94 * mv - 0.02 * to * mu);
        if moth(mu, mv) {
            return (0.4, 0.0);
        }
        (1.0, if far < 26.0 { 0.17 } else { 0.08 })
    });
}

/// SNARE DRUM: the snare wires stretched across the panel under a row of tension lugs along the divider.
pub fn snare_drum(base: &mut RgbF) {
    shade(base, |x, y, s| {
        let along = x * 0.77 + y * 0.64;
        if s.abs() > 12.0 && s.abs() < 40.0 {
            // the lugs: short bars with a lit edge, one every 60 px
            let f = (along / 60.0).fract();
            if f < 0.3 {
                let lit = if s.abs() < 16.0 { 0.12 } else { 0.03 };
                return (0.9, lit);
            }
        }
        let wire = (s / 7.0).fract();
        let crimp = 0.5 + 0.5 * dmath::sin(along / 9.0);
        if wire < 0.18 {
            (1.0, 0.05 + 0.04 * crimp)
        } else {
            (0.96, 0.0)
        }
    });
}

/// OCTOBASS: tall wood grain (long wavy vertical streaks of the body's spruce and maple), crossed every 150 px by a
/// row of brass lever bars, each a short horizontal bar with a lit top edge and a dark pivot dot at its end.
pub fn octobass(base: &mut RgbF) {
    shade(base, |x, y, _| {
        let band = y % 150.0;
        if (40.0..58.0).contains(&band) {
            // the levers: one bar every 46 px across, a gap between
            let fx = x % 46.0;
            if fx < 34.0 {
                let lit = if band < 43.0 { 0.16 } else { 0.06 };
                let pivot = dmath::hypot(fx - 30.0, band - 49.0) < 4.0;
                return if pivot { (0.55, 0.0) } else { (1.0, lit) };
            }
        }
        // the grain: wavy streaks that run down the panel
        let wave = x + 9.0 * dmath::sin(y / 70.0 + x / 40.0);
        let g = (wave / 11.0).fract();
        if g < 0.12 {
            (0.86, 0.0)
        } else if g < 0.2 {
            (1.0, 0.035)
        } else {
            (0.97, 0.0)
        }
    });
}

/// BASS GUITAR: four heavy strings running across the panel on the diagonal, over fret bars that close up toward the
/// top, with a dot inlay between some of them.
pub fn bass_guitar(base: &mut RgbF) {
    shade(base, |x, y, s| {
        // four strings, thick and lit along their top edge
        let string = (s.abs() / 22.0).floor();
        let across = (s.abs() / 22.0).fract();
        if s.abs() < 88.0 && across < 0.14 {
            let lit = if across < 0.05 { 0.14 } else { 0.06 };
            return (1.0, lit + 0.01 * string);
        }
        // fret bars across the strings' run, closer together further up
        let along = x * 0.77 + y * 0.64;
        let gap = 90.0 - 0.04 * y.max(0.0);
        let f = (along / gap.max(36.0)).fract();
        if f < 0.06 {
            return (0.88, 0.04);
        }
        // a dot inlay in the middle of every third space
        let space = (along / gap.max(36.0)).floor() as i64;
        if space % 3 == 0 && s.abs() < 110.0 && s.abs() > 92.0 && (f - 0.5).abs() < 0.08 {
            return (1.0, 0.1);
        }
        (0.96, 0.0)
    });
}

/// OPHICLEIDE: rows of its big flat key cups on their long levers, over the fine weave of its case's cloth.
pub fn ophicleide(base: &mut RgbF) {
    shade(base, |x, y, _| {
        // every other row is set half a step across, as the keys alternate down the two tubes
        let row = (y / 132.0).floor() as i64;
        let cx = (x + if row % 2 == 0 { 0.0 } else { 78.0 }) % 156.0;
        let cy = y % 132.0;
        let d = dmath::hypot(cx - 48.0, cy - 60.0);
        if d < 30.0 {
            // the cup: a lit rim, a flat face lit from the top left, a dark rivet where the lever is fixed
            return if d > 25.0 {
                (1.0, 0.17)
            } else if d < 5.0 {
                (0.7, 0.0)
            } else {
                (1.0, 0.07 + 0.03 * ((108.0 - cx - cy) / 60.0).clamp(-1.0, 1.0))
            };
        }
        // its lever: a bar from the cup to a pivot post
        if (56.0..64.0).contains(&cy) && (78.0..140.0).contains(&cx) {
            let post = dmath::hypot(cx - 134.0, cy - 60.0) < 6.0;
            return if post {
                (0.6, 0.0)
            } else {
                (1.0, if cy < 59.0 { 0.13 } else { 0.05 })
            };
        }
        // the cloth: a fine diagonal weave
        if ((x + y) / 7.0).fract() < 0.18 || (x - y).rem_euclid(21.0) < 1.3 {
            (0.9, 0.0)
        } else {
            (0.97, 0.0)
        }
    });
}

/// BARITONE HORN: a march card. Five-line staves run across the panel; on every stave three round valve caps stand
/// in a triangle (its three notes), each with a lit pearl in the middle, joined by thin bars.
pub fn baritone_horn(base: &mut RgbF) {
    shade(base, |x, y, _| {
        let band = y % 170.0;
        // the three caps of this stave's chord, every 210 px across (every other stave shifted half-way)
        let row = (y / 170.0).floor() as i64;
        let fx = (x + if row % 2 == 0 { 0.0 } else { 105.0 }) % 210.0;
        let caps = [(60.0, 100.0), (105.0, 44.0), (150.0, 100.0)];
        for (cx, cy) in caps {
            let d = dmath::hypot(fx - cx, band - cy);
            if d < 5.0 {
                return (1.0, 0.2);
            }
            if d < 13.0 {
                return (1.0, 0.085);
            }
            if d < 15.5 {
                return (0.8, 0.0);
            }
        }
        // the bars that join them
        for (a, b) in [(caps[0], caps[1]), (caps[1], caps[2]), (caps[2], caps[0])] {
            let (vx, vy) = (b.0 - a.0, b.1 - a.1);
            let u = (((fx - a.0) * vx + (band - a.1) * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0);
            if dmath::hypot(fx - a.0 - u * vx, band - a.1 - u * vy) < 1.6 {
                return (1.0, 0.06);
            }
        }
        // the stave: five lines 14 px apart
        if (30.0..=90.0).contains(&band) && ((band - 30.0) % 14.0) < 2.0 {
            return (0.84, 0.0);
        }
        (0.97, 0.0)
    });
}

/// BARITONE HORN in its second form: the cape. Wine cloth hangs over the panel in tiers of soft folds, each tier with a
/// scalloped gold hem and a row of studs above it, and on every tier falls the shadow of a pair of horns.
pub fn baritone_cape(base: &mut RgbF) {
    const TIER: f64 = 330.0;
    const FOLD: f64 = 118.0;
    const GOLD: [f64; 3] = [246.0, 190.0, 66.0];
    for y in 0..base.h {
        for x in 0..base.w {
            let (fx, fy) = (x as f64, y as f64);
            // the folds: they lean, and sway a little on their way down
            let row = |fy: f64| (fy / TIER).floor();
            let fold = |fy: f64| {
                let lean = fx + 0.16 * fy + 9.0 * dmath::sin(fy / 71.0) + 47.0 * row(fy);
                (lean / FOLD).rem_euclid(1.0)
            };
            // how far below its tier's hem a point is: the hem hangs in scallops, lowest where a fold is fullest
            let u0 = fold(fy);
            let hem = TIER - 40.0 + 15.0 * dmath::sin(dmath::PI * u0);
            let down = fy - row(fy) * TIER;
            let (u, under) = if down < hem {
                (u0, 0.0)
            } else {
                (fold(fy + TIER), down - hem)
            };
            // round and lit from the left, with a sharp crease where two folds meet
            let mut mul = 0.80 + 0.30 * dmath::sin(dmath::PI * u) - 0.16 * u;
            let mut lift = if (0.20..0.27).contains(&u) { 0.05 } else { 0.0 };
            if u < 0.03 {
                mul *= 0.72;
            }
            // the shadow under the hem above
            if under > 0.0 {
                mul *= 0.52 + 0.48 * (under / 46.0).min(1.0);
                lift = 0.0;
            }
            let above = hem - down;
            // the horns' shadow in the middle of the tier: a crescent on a small head with two ears
            let (hx, hy) = (
                (fx + 150.0 * row(fy)).rem_euclid(300.0) - 150.0,
                down - (TIER - 40.0) * 0.55,
            );
            let horn = dmath::hypot(hx, hy + 30.0) < 58.0 && dmath::hypot(hx, hy + 47.0) > 53.0 && hy > -62.0;
            let head = dmath::hypot(hx / 19.0, (hy - 38.0) / 24.0) < 1.0;
            let ears = dmath::hypot((hx.abs() - 29.0) / 14.0, (hy - 32.0 + 0.3 * (hx.abs() - 29.0)) / 6.0) < 1.0;
            if above > 30.0 && (horn || head || ears) {
                mul *= 0.66;
                lift = 0.0;
            }
            let px = base.px_mut(x, y);
            for v in px.iter_mut() {
                *v = *v * mul + 255.0 * lift;
            }
            // the gold hem, lit along its upper edge, and the studs
            let stud = dmath::hypot((u0 * 6.0).fract() * FOLD / 6.0 - FOLD / 12.0, above - 27.0) < 3.4;
            if (0.0..15.0).contains(&above) || stud {
                let k = 0.62 + 0.42 * dmath::sin(dmath::PI * u0) + if above > 11.5 && !stud { 0.22 } else { 0.0 };
                for (v, g) in px.iter_mut().zip(GOLD) {
                    *v = (g * k * 0.86).min(255.0);
                }
            }
        }
    }
}

/// ENGLISH HORN: the black river of Tuonela. Slow ripples run across the panel in long bands, each with a lit crest,
/// and white swans glide along them, one to a band (staggered), each a small body with its neck curved up.
pub fn english_horn(base: &mut RgbF) {
    shade(base, |x, y, _| {
        let band = y.rem_euclid(120.0);
        let row = (y / 120.0).floor();
        // a swan to a band, every 260 px across, staggered row by row
        let sx = (x + row * 130.0).rem_euclid(260.0) - 130.0;
        let sy = band - 70.0;
        // the body: a long oval on the water
        let (bx, by) = (sx / 26.0, sy / 10.0);
        if bx * bx + by * by < 1.0 {
            return (1.0, 0.2);
        }
        // the neck: a curve up from the front of the body, and the head
        let nx = sx - 18.0 - 6.0 * dmath::sin((sy + 10.0) / 30.0 * dmath::PI);
        if (-40.0..-6.0).contains(&sy) && nx.abs() < 3.2 {
            return (1.0, 0.18);
        }
        if dmath::hypot(sx - 22.0, sy + 42.0) < 6.0 {
            return (1.0, 0.18);
        }
        // its reflection under it, darker
        let (rx, ry) = (sx / 24.0, (sy - 14.0) / 6.0);
        if rx * rx + ry * ry < 1.0 {
            return (0.7, 0.0);
        }
        // the ripples: a wavy crest across each band
        let crest = 96.0 + 6.0 * dmath::sin(x / 46.0 + row * 1.7);
        let d = (band - crest).abs();
        if d < 1.6 {
            return (1.0, 0.05);
        }
        if d < 5.0 {
            return (0.86, 0.0);
        }
        (0.95 - 0.07 * (band / 120.0), 0.0)
    });
}

/// BASS SAX: rows of its big key pads seen from above, each a lit brass rim round a shaded leather cup with a
/// bright resonator dot in its middle, the rows staggered like the pads down the horn's body.
pub fn bass_sax(base: &mut RgbF) {
    shade(base, |x, y, _| {
        let row = (y / 64.0).floor();
        let fx = (x + if row.rem_euclid(2.0) < 1.0 { 0.0 } else { 37.0 }).rem_euclid(74.0) - 37.0;
        let fy = y.rem_euclid(64.0) - 32.0;
        let d = dmath::hypot(fx, fy);
        if d < 5.0 {
            // the resonator
            (1.0, 0.16)
        } else if d < 20.0 {
            // the leather cup, darker toward its lower right
            (if fx + fy > 6.0 { 0.8 } else { 0.88 }, 0.0)
        } else if d < 25.0 {
            // the rim, lit on its upper left
            (1.0, if fx + fy < 0.0 { 0.14 } else { 0.05 })
        } else if d < 27.0 {
            (0.7, 0.0)
        } else {
            (0.97, 0.0)
        }
    });
}

/// SUB-CONTRABASS SAX: a sheet of its black lacquer (ZC15, Aedan's pick of 2026-12-14). Deep black, lifted toward
/// its outer corner, with the hard-edged reflection of a window across it. The bold card's own sweep of light runs
/// across it as a sheen; its key cups and drips at the divider are [`sub_contrabass_sax_deco`].
pub fn sub_contrabass_sax(base: &mut RgbF) {
    const DEEP: [f64; 3] = [14.0, 12.0, 20.0];
    const LIFT: [f64; 3] = [58.0, 52.0, 74.0];
    let (w, h) = (base.w as f64, base.h as f64);
    let side = layout::side();
    for y in 0..base.h {
        for x in 0..base.w {
            let s = side.px(x, y)[0];
            let (xf, yf) = (x as f64 + 0.5, y as f64 + 0.5);
            let (dx, dy) = if s > 0.0 { (xf, yf) } else { (w - xf, h - yf) };
            // the lacquer, lifted toward the corner
            let d = dmath::hypot(dx - 70.0, dy - 60.0);
            let g = (1.0 - d / 330.0).max(0.0);
            let g = g * g;
            let mut c = [0, 1, 2].map(|i| DEEP[i] + (LIFT[i] - DEEP[i]) * g);
            // the window's reflection: a wide pane with a hard bright edge and a thin one, fading down the panel
            let q = dx + 0.6 * dy;
            let fade = (1.0 - dy / 380.0).clamp(0.0, 1.0);
            let lift = if (150.0..152.5).contains(&q) {
                70.0
            } else if (152.5..180.0).contains(&q) {
                34.0
            } else if (194.0..201.0).contains(&q) {
                26.0
            } else {
                0.0
            };
            for v in &mut c {
                *v += lift * fade;
            }
            base.px_mut(x, y).copy_from_slice(&c);
        }
    }
}

/// SUB-CONTRABASS SAX on the bold VS card, fixed to the divider (ZC15): a row of gold key cups just inside its
/// panel, and drips of its black lacquer hanging off the divider, each with a pale rim and a bead at its end (on
/// the enemy's gold when its panel is the top left one). `side`: its panel (0 the top left).
pub fn sub_contrabass_sax_deco(side: usize) -> (RgbF, bf_picture::img::Img<f64>) {
    use bf_picture::img::Img;
    const LAC: [f64; 3] = [16.0, 13.0, 22.0];
    const SHEEN: [f64; 3] = [180.0, 172.0, 214.0];
    const WHITE: [f64; 3] = [255.0, 252.0, 244.0];
    const GOLD: [f64; 3] = [236.0, 190.0, 84.0];
    const GOLD_D: [f64; 3] = [126.0, 90.0, 32.0];
    const INK: [f64; 3] = [22.0, 14.0, 30.0];
    let (wn, hn) = (bf_picture::config::W, bf_picture::config::H);
    let mut pic: RgbF = Img::new(wn, hn, 3);
    let mut alpha: Img<f64> = Img::new(wn, hn, 1);
    let sd = layout::side();
    let dd = layout::dd();
    let mine = if side == 0 { 1.0 } else { -1.0 };
    let div_y = |x: f64| layout::DA[1] + (layout::DB[1] - layout::DA[1]) * x / wn as f64;
    let drips: Vec<(f64, f64)> = (0..7)
        .map(|i| {
            let fi = f64::from(i);
            (
                40.0 + 48.0 * fi + 6.0 * dmath::sin(fi * 2.3),
                12.0 + 26.0 * (0.5 + 0.5 * dmath::sin(fi * 1.7 + 0.6)),
            )
        })
        .collect();
    for y in 0..hn {
        for x in 0..wn {
            let s = sd.px(x, y)[0] * mine;
            let (xf, yf) = (x as f64 + 0.5, y as f64 + 0.5);
            let mut c: Option<[f64; 3]> = None;
            // the key cups, on a line 12 px inside its panel, one every 40 px along the divider
            let along = (xf - layout::DA[0]) * dd[0] + (yf - layout::DA[1]) * dd[1];
            let ca = (along - 20.0).rem_euclid(40.0) - 20.0;
            let r = dmath::hypot(ca, s - 12.0);
            if r < 5.8 {
                c = Some(if r >= 4.7 {
                    INK
                } else if r >= 2.9 {
                    GOLD
                } else if dmath::hypot(ca + 1.0, s - 13.0) < 1.0 {
                    [255.0, 244.0, 200.0]
                } else {
                    GOLD_D
                });
            }
            // the drips: down off the divider, thinning to a bead
            let dy0 = div_y(xf);
            for &(dxp, len) in &drips {
                let off = xf - dxp;
                let down = yf - dy0;
                let bead = len;
                let rb = dmath::hypot(off, down - bead);
                let half = 2.4 - 0.9 * (down / len).clamp(0.0, 1.0);
                if rb < 3.8 {
                    c = Some(if dmath::hypot(off + 1.3, down - bead + 1.3) < 1.1 {
                        WHITE
                    } else {
                        LAC
                    });
                } else if (-1.0..bead).contains(&down) && off.abs() < half {
                    c = Some(if off < -half + 1.0 { SHEEN } else { LAC });
                } else if rb < 5.0 || ((-1.0..bead).contains(&down) && off.abs() < half + 1.0) {
                    c = Some(SHEEN);
                }
            }
            if let Some(c) = c {
                pic.px_mut(x, y).copy_from_slice(&c);
                alpha.px_mut(x, y)[0] = 1.0;
            }
        }
    }
    (pic, alpha)
}

/// SOPRILLO SAX: the rings it runs. Rows of small closed loops, each a thin bright line with a shadow inside it,
/// and on every loop a speck with a short tail behind it, caught at a different place on its lap, so the whole
/// panel is small things running rings.
pub fn soprillo_sax(base: &mut RgbF) {
    const CELL: f64 = 92.0;
    const R: f64 = 30.0;
    shade(base, |x, y, _| {
        let row = (y / CELL).floor();
        let ox = if row as i64 % 2 == 0 { 0.0 } else { CELL / 2.0 };
        let col = ((x + ox) / CELL).floor();
        let (gx, gy) = (
            (((x + ox) / CELL).fract() - 0.5) * CELL,
            ((y / CELL).fract() - 0.5) * CELL,
        );
        let r = dmath::hypot(gx, gy);
        // where its speck is on this loop, and how far behind it this pixel is along the lap
        let at = col * 2.4 + row * 1.7;
        let behind = (at - dmath::atan2(gy, gx)).rem_euclid(dmath::TAU);
        let (sx, sy) = (R * dmath::cos(at), R * dmath::sin(at));
        let speck = dmath::hypot(gx - sx, gy - sy);
        if speck < 6.5 {
            return (1.0, 0.3);
        }
        if speck < 9.0 {
            return (0.82, 0.0);
        }
        let off = (r - R).abs();
        if off < 4.5 && behind < 1.5 {
            // the tail: widest and brightest at the speck
            let k = 1.0 - behind / 1.5;
            if off < 1.2 + 3.3 * k {
                return (1.0, 0.08 + 0.16 * k);
            }
        }
        if off < 1.6 {
            (1.0, 0.1)
        } else if r < R && r > R - 7.0 {
            (0.86, 0.0)
        } else if r < R {
            (0.95, 0.0)
        } else {
            (1.0, 0.0)
        }
    });
}

/// SOPRILLO SAX on the bold card (QC17): picture `i` of `n` of its rings as live wires. Each loop is a canary wire
/// with a dark edge; a white bolt runs round it one way, jumping a little every picture, and a white speck zips
/// round it the other way, both once round in the `n` pictures, so the pictures loop.
pub fn soprillo_sax_live(base: &mut RgbF, i: usize, n: usize) {
    const CELL: f64 = 92.0;
    const R: f64 = 30.0;
    const ARC: f64 = 1.6;
    const STEP: f64 = 0.2;
    let turn = dmath::TAU * i as f64 / n.max(1) as f64;
    shade(base, |x, y, _| {
        let row = (y / CELL).floor();
        let ox = if row as i64 % 2 == 0 { 0.0 } else { CELL / 2.0 };
        let col = ((x + ox) / CELL).floor();
        let (gx, gy) = (
            (((x + ox) / CELL).fract() - 0.5) * CELL,
            ((y / CELL).fract() - 0.5) * CELL,
        );
        let r = dmath::hypot(gx, gy);
        let at = col * 2.4 + row * 1.7;
        let seed = ((col + 50.0) * 131.0 + (row + 50.0) * 7.0) as u64;
        // the speck, round the other way from the bolt
        let sa = at - turn;
        let speck = dmath::hypot(gx - R * dmath::cos(sa), gy - R * dmath::sin(sa));
        if speck < 4.0 {
            return (1.0, 0.6);
        }
        if speck < 6.5 {
            return (0.3, 0.0);
        }
        // the bolt: an arc that jumps off the wire in steps, pinned at its ends
        let laps = 1.0 + (seed % 2) as f64;
        let a0 = at + dmath::PI + turn * laps;
        let rel = (dmath::atan2(gy, gx) - a0).rem_euclid(dmath::TAU);
        if rel < ARC && (r - R).abs() < 7.0 {
            let j = (rel / STEP).floor();
            let fr = rel / STEP - j;
            let jag = |j: f64| {
                if j <= 0.0 || j >= (ARC / STEP).floor() {
                    0.0
                } else {
                    (px::rnd(seed + i as u64 * 977, j as u64) - 0.5) * 8.0
                }
            };
            let rb = R + jag(j) + (jag(j + 1.0) - jag(j)) * fr;
            let d = (r - rb).abs();
            if d < 1.3 {
                return (1.0, 0.55);
            }
            if d < 2.8 {
                return (0.3, 0.0);
            }
        }
        let off = (r - R).abs();
        if off < 1.8 {
            (1.0, 0.16)
        } else if off < 3.8 {
            (0.35, 0.0)
        } else if r < R && r > R - 8.0 {
            (0.86, 0.0)
        } else if r < R {
            (0.95, 0.0)
        } else {
            (1.0, 0.0)
        }
    });
}

/// BASS TRUMPET: the sword motif's blades. Rows of short swords, each a lit blade with a dark guard and grip, every
/// other one turned the other way (the blade that bounces off and spins back), each trailing a short arc of its
/// spin and a few embers off its point.
pub fn bass_trumpet(base: &mut RgbF) {
    const CELL: f64 = 88.0;
    shade(base, |x, y, _| {
        let row = (y / CELL).floor();
        let ox = if row as i64 % 2 == 0 { 0.0 } else { CELL / 2.0 };
        let col = ((x + ox) / CELL).floor();
        let (gx, gy) = (
            (((x + ox) / CELL).fract() - 0.5) * CELL,
            ((y / CELL).fract() - 0.5) * CELL,
        );
        // each sword's way: up to the right, or (every other one) up to the left
        let flip = (col as i64 + row as i64).rem_euclid(2) == 1;
        let a: f64 = if flip { -2.45 } else { -0.69 };
        let (c, sn) = (dmath::cos(a), dmath::sin(a));
        let (u, v) = (gx * c + gy * sn, -gx * sn + gy * c);
        // the blade, tapering to its point at u = 30, its upper edge lit
        if (-8.0..30.0).contains(&u) {
            let half = 4.2 * (1.0 - ((u - 18.0) / 12.0).max(0.0));
            if v.abs() < half {
                return if v < -half * 0.2 { (1.0, 0.26) } else { (1.0, 0.13) };
            }
        }
        // the guard, the grip and the pommel
        if (-12.0..-8.0).contains(&u) && v.abs() < 11.0 {
            return (0.74, 0.0);
        }
        if (-24.0..-12.0).contains(&u) && v.abs() < 2.4 {
            return (0.8, 0.0);
        }
        if dmath::hypot(u + 26.5, v) < 3.6 {
            return (1.0, 0.16);
        }
        // embers off the point
        for (eu, ev, r) in [(36.0, -5.0, 2.2), (41.0, 3.0, 1.6), (34.5, 7.0, 1.3)] {
            if dmath::hypot(u - eu, v - ev) < r {
                return (1.0, 0.22);
            }
        }
        // the spin's arc behind the blade
        let r = dmath::hypot(gx, gy);
        let behind = (dmath::atan2(v, u)).rem_euclid(dmath::TAU);
        if (33.0..35.5).contains(&r) && behind > 0.4 && behind < 1.9 {
            return (1.0, 0.06 * (1.9 - behind));
        }
        (1.0, 0.0)
    });
}

/// VOICE: rows of small stage mics, each a ball of lit mesh on a dark band and a tapering handle, every other one
/// leaning the other way, each singing three arcs of sound out of the top of its grille.
pub fn voice(base: &mut RgbF) {
    const CELL: f64 = 84.0;
    shade(base, |x, y, _| {
        let row = (y / CELL).floor();
        let ox = if row as i64 % 2 == 0 { 0.0 } else { CELL / 2.0 };
        let col = ((x + ox) / CELL).floor();
        let (gx, gy) = (
            (((x + ox) / CELL).fract() - 0.5) * CELL,
            ((y / CELL).fract() - 0.5) * CELL + 6.0,
        );
        // the mic's way up, leaning right (or, every other one, left)
        let flip = (col as i64 + row as i64).rem_euclid(2) == 1;
        let a: f64 = if flip { -0.42 } else { 0.42 };
        let (sa, ca) = (dmath::sin(a), dmath::cos(a));
        let (u, v) = (gx * sa - gy * ca, gx * ca + gy * sa);
        // the grille: a ball of mesh, its rim lit
        let (hu, hv) = (u - 12.0, v);
        let r = dmath::hypot(hu, hv);
        if r < 10.0 {
            if r > 8.4 {
                return (1.0, 0.26);
            }
            let mesh = ((gx + gy) / 3.6).rem_euclid(1.0) < 0.3 || ((gx - gy) / 3.6).rem_euclid(1.0) < 0.3;
            return if mesh { (1.0, 0.2) } else { (1.0, 0.09) };
        }
        // the band under the grille, the handle tapering down to its end, a shine along one side
        if (-1.0..2.5).contains(&u) && v.abs() < 7.0 {
            return (0.76, 0.0);
        }
        if (-27.0..-1.0).contains(&u) {
            let half = 2.6 + 3.6 * (u + 27.0) / 26.0;
            if v.abs() < half {
                return if (0.25 * half..0.55 * half).contains(&v) {
                    (1.0, 0.07)
                } else {
                    (0.84, 0.0)
                };
            }
        }
        // three arcs of sound out of the top of the grille
        let off = dmath::atan2(hv, hu).abs();
        if off < 0.6 {
            for (i, ar) in [15.0, 19.5, 24.0].iter().enumerate() {
                if (r - ar).abs() < 0.9 {
                    return (1.0, 0.15 - 0.035 * i as f64);
                }
            }
        }
        (1.0, 0.0)
    });
}

/// BASS RECORDER: a ribbon of tape running from reel to reel down the panel, the reels turning the light, a red lamp by every
/// other one.
pub fn bass_recorder(base: &mut RgbF) {
    const CELL: f64 = 92.0;
    shade(base, |x, y, _| {
        let row = (y / CELL).floor();
        let (gx, gy) = (
            (x / CELL).fract() * CELL - CELL / 2.0,
            (y / CELL).fract() * CELL - CELL / 2.0,
        );
        let r = dmath::hypot(gx, gy);
        let a = dmath::atan2(gy, gx) + 0.7 * row + 1.3 * (x / CELL).floor();
        if r < 27.0 {
            if r > 24.5 {
                return (1.0, 0.24);
            }
            if r < 5.0 {
                return if r < 2.4 { (0.6, 0.0) } else { (1.0, 0.3) };
            }
            let window = (a / std::f64::consts::TAU * 3.0).rem_euclid(1.0);
            if (9.0..21.0).contains(&r) && (0.16..0.84).contains(&window) {
                let ring = ((r / 2.4).floor() as i64) % 2 == 0;
                return if ring { (0.58, 0.0) } else { (0.68, 0.0) };
            }
            return (1.0, 0.12);
        }
        // the tape: from the bottom of one reel over to the top of the next, a light edge on it
        let u = (x / CELL).fract();
        let ty = 27.0 * dmath::cos(std::f64::consts::PI * u);
        let d = gy - ty;
        if d.abs() < 4.5 {
            return if d < -3.0 { (1.0, 0.3) } else { (0.66, 0.0) };
        }
        (1.0, 0.0)
    });
}

/// CONTRA-ALTO CLARINET: rows of paperclips, every other one the other way up, their wire lit along one side; one in
/// each few is linked into the next.
pub fn contra_alto_clarinet(base: &mut RgbF) {
    const CELL: f64 = 96.0;
    /// The distance from `(u, v)` to a paperclip's wire, 62 long and 28 wide, its bite at the left.
    fn wire(u: f64, v: f64) -> f64 {
        // runs along it, from where to where, and the bends that join them
        let run = |y: f64, a: f64, b: f64| dmath::hypot((u - u.clamp(a, b)).abs(), v - y);
        let bend = |cx: f64, cy: f64, r: f64, right: bool| {
            if (u > cx) == right {
                (dmath::hypot(u - cx, v - cy) - r).abs()
            } else {
                f64::MAX
            }
        };
        [
            run(13.0, -18.0, 14.0),
            bend(-18.0, 0.0, 13.0, false),
            run(-13.0, -18.0, 20.5),
            bend(20.5, -2.5, 10.5, true),
            run(8.0, -13.0, 20.5),
            bend(-13.0, 0.5, 7.5, false),
            run(-7.0, -13.0, 12.0),
        ]
        .into_iter()
        .fold(f64::MAX, f64::min)
    }
    shade(base, |x, y, _| {
        let row = (y / CELL).floor();
        let ox = if row as i64 % 2 == 0 { 0.0 } else { CELL / 2.0 };
        let col = ((x + ox) / CELL).floor();
        let (gx, gy) = (
            (((x + ox) / CELL).fract() - 0.5) * CELL,
            ((y / CELL).fract() - 0.5) * CELL,
        );
        let flip = (col as i64 + row as i64).rem_euclid(2) == 1;
        let a: f64 = if flip { 0.7 } else { -0.7 };
        let (sa, ca) = (dmath::sin(a), dmath::cos(a));
        let clip = |gx: f64, gy: f64| {
            let (u, v) = (gx * ca + gy * sa, -gx * sa + gy * ca);
            wire(u, if flip { -v } else { v })
        };
        let d = clip(gx, gy);
        if d < 2.6 {
            // lit from above: the wire's upper side catches the light
            return if clip(gx - 1.2, gy - 1.6) < clip(gx + 1.2, gy + 1.6) {
                (0.82, 0.0)
            } else {
                (1.0, 0.24)
            };
        }
        // its shadow on the paper, and the paper's rules
        if clip(gx - 3.0, gy - 5.0) < 2.8 {
            return (0.84, 0.0);
        }
        if (y / 24.0).fract() < 0.07 {
            (0.95, 0.0)
        } else {
            (1.0, 0.0)
        }
    });
}

/// CIMBASSO: a street of painted house fronts, row over row, each with its gable and its small windows, and in every other one
/// the big window lit, with a ball standing in it.
pub fn cimbasso(base: &mut RgbF) {
    const W: f64 = 78.0;
    const H: f64 = 104.0;
    shade(base, |x, y, _| {
        let row = (y / H).floor();
        let ox = if row as i64 % 2 == 0 { 0.0 } else { W / 2.0 };
        let col = ((x + ox) / W).floor();
        let kind = (col as i64 * 2 + row as i64 * 3).rem_euclid(3);
        // from the middle of the house, up from its foot
        let (a, v) = ((((x + ox) / W).fract() - 0.5) * W, H - (y / H).fract() * H - 6.0);
        let (half, wall) = (32.0, [58.0, 66.0, 52.0][kind as usize]);
        if v < 0.0 {
            return (0.8, 0.0);
        }
        let roof = match kind {
            // a gable, a stepped gable, a saloon's false front
            0 => wall + 30.0 - a.abs() * 0.82,
            1 => wall + 28.0 - (a.abs() / 8.0).floor() * 7.0,
            _ => wall + if a.abs() < 17.0 { 26.0 } else { 17.0 },
        };
        let over = if v > wall { half + 3.0 } else { half };
        if a.abs() > over || v > roof {
            return (0.8, 0.0);
        }
        if a.abs() > over - 2.0 || v > roof - 2.6 || (v - wall).abs() < 1.3 {
            return (1.0, 0.24);
        }
        if v > wall {
            // tiles
            let r = (v / 6.0).floor();
            let t = (a / 9.0 + if r as i64 % 2 == 0 { 0.0 } else { 0.5 }).rem_euclid(1.0);
            return if (v / 6.0).fract() < 0.2 || t < 0.12 {
                (0.8, 0.0)
            } else {
                (1.0, 0.05)
            };
        }
        // the big window, with a ball in it in every other house
        let (wa, wv) = (a, v - 31.0);
        if wa.abs() < 17.0 && wv.abs() < 17.0 {
            if wa.abs() > 14.6 || wv.abs() > 14.6 {
                return (1.0, 0.34);
            }
            if (col as i64 + row as i64).rem_euclid(2) == 0 {
                let r = dmath::hypot(wa, wv + 4.0);
                if r < 9.6 {
                    let glint = dmath::hypot(wa + 3.4, wv + 0.6) < 2.2;
                    return if r > 8.0 || glint { (1.0, 0.4) } else { (1.0, 0.24) };
                }
                return (1.0, 0.15);
            }
            return if wa.abs() < 1.1 || wv.abs() < 1.1 {
                (1.0, 0.24)
            } else {
                (0.7, 0.0)
            };
        }
        // boards
        if (v / 7.0).fract() < 0.14 {
            (0.88, 0.0)
        } else {
            (1.0, 0.02)
        }
    });
}

/// BASS FLUTE: rain slanting down the whole panel, and one big umbrella seen from above keeping a round patch of it
/// dry: eight panels in turn light and dark, scalloped between their ribs, a small bright cap in the middle.
pub fn bass_flute(base: &mut RgbF) {
    const R: f64 = 150.0;
    const DRY: f64 = 196.0;
    let (w, h) = (base.w as f64, base.h as f64);
    shade(base, |x, y, s| {
        // the umbrella stands out from its own corner, clear of the ball
        let (cx, cy) = if s > 0.0 {
            (0.2 * w, 0.115 * h)
        } else {
            (0.8 * w, 0.885 * h)
        };
        let (dx, dy) = (x - cx, y - cy);
        let r = dmath::hypot(dx, dy);
        let a = dmath::atan2(dy, dx) + 0.2;
        let seg = std::f64::consts::FRAC_PI_4;
        let i = (a / seg).floor();
        let q = a / seg - i;
        // the rim: tips on the ribs, scalloped in between them
        let rim = R * (1.0 - 0.34 * q * (1.0 - q) * 1.6);
        if r < 7.0 {
            return (1.0, 0.42);
        }
        if r < rim {
            let rib = q.min(1.0 - q) * seg * r;
            if rib < 1.6 || rim - r < 3.0 {
                return (0.42, 0.0);
            }
            let lit = if (i as i64).rem_euclid(2) == 0 { 0.34 } else { 0.0 };
            // each panel falls away from its middle, so the cloth has a fold
            let fold = 0.05 * (1.0 - (2.0 * q - 1.0).abs()) * (r / R);
            return (1.0, lit + fold);
        }
        if r < DRY {
            return if DRY - r < 3.0 { (1.0, 0.16) } else { (1.0, 0.03) };
        }
        // the rain: short strokes on slanting lanes, each lane falling out of step with its neighbours
        let (u, v) = (x + 0.36 * y, y);
        let lane = (u / 17.0).floor();
        let along = (v + 53.0 * (lane * 0.618).rem_euclid(1.0) * 3.0) / 74.0;
        let fx = (u / 17.0).fract();
        if fx < 0.13 && along.rem_euclid(1.0) < 0.42 {
            (1.0, 0.17)
        } else {
            (0.86, 0.0)
        }
    });
}

/// BASS TROMBONE: a graveyard, rows of gravestones, all of them standing, and the Stone Guest over them.
pub fn bass_trombone(base: &mut RgbF) {
    bass_trombone_falling(base, 0, 24);
}

/// BASS TROMBONE on the bold card: picture `i` of `n` of its graveyard. The stones of every row go over like
/// dominoes, one after another across the panel, and get up again the same way, so the pictures loop; the Stone Guest opens
/// its eyes once a round.
pub fn bass_trombone_falling(base: &mut RgbF, i: usize, n: usize) {
    const PITCH: f64 = 45.0;
    const ROW: f64 = 80.0;
    const HW: f64 = 16.0;
    const TALL: f64 = 44.0;
    // how far over a fallen stone lies on the next (radians), and how much of the loop one takes to get there
    const OVER: f64 = 1.02;
    const TIP: f64 = 0.15;
    let turn = i as f64 / n.max(1) as f64;
    let lean = |row: f64, col: f64| {
        let u = (turn - 0.075 * col - 0.37 * row).rem_euclid(1.0);
        let k = if u < TIP {
            (u / TIP) * (u / TIP)
        } else if u < 0.5 {
            1.0
        } else {
            let v = 1.0 - ((u - 0.5) / TIP).min(1.0);
            v * v * v
        };
        OVER * k
    };
    // who stands over them: a pointed hood with nothing in it but the dark, and two eyes that open once a round
    let lit = |a: f64, b: f64| {
        let v = ((turn - a) / (b - a)).clamp(0.0, 1.0);
        v * v * (3.0 - 2.0 * v)
    };
    let open = lit(0.3, 0.4) * (1.0 - lit(0.86, 0.94));
    let hood = |x: f64, y: f64, half: f64, tall: f64| {
        // how far inside a pointed arch with its foot at 0, `y` up, a point is
        let u = ((y / tall - 0.3) / 0.7).clamp(0.0, 1.0);
        let w = half * dmath::cos(0.5 * std::f64::consts::PI * u * u * (1.5 - 0.5 * u));
        (w - x.abs()).min(0.6 * (tall - y))
    };
    shade(base, |x, y, s| {
        let (mx, my) = if s > 0.0 { (300.0, 92.0) } else { (62.0, 640.0) };
        let (hx, hy) = (x - mx, my - y);
        let d = hood(hx, hy, 45.0, 88.0);
        if d >= 0.0 && hy >= 0.0 {
            let face = hood(hx, hy - 6.0, 30.0, 62.0);
            if face >= 0.0 && hy >= 6.0 {
                let slit = |side: f64| {
                    let (ex, ey) = (side * hx - 11.5, hy - 31.0 - 0.42 * (side * hx - 11.5));
                    let u = ex / 8.5;
                    u.abs() < 1.0 && ey.abs() < 4.2 * open * (1.0 - u * u).sqrt()
                };
                return if slit(1.0) || slit(-1.0) {
                    (1.0, 0.75)
                } else {
                    (0.16, 0.0)
                };
            }
            let line = d < 2.4 || (face > -2.0 && hy >= 4.0);
            let folds = 0.05 * dmath::sin(0.32 * hx + 0.03 * hy);
            return if line {
                (0.3, 0.0)
            } else {
                (0.9, 0.17 + folds + if hx < 0.0 { 0.06 } else { 0.0 })
            };
        }
        let row = (y / ROW).floor();
        let shift = if row as i64 % 2 == 0 { 0.0 } else { PITCH / 2.0 };
        let ground = (row + 1.0) * ROW - 14.0;
        let up = ground - y;
        let here = ((x + shift) / PITCH).floor();
        if up >= 0.0 {
            // the stones that can reach here, the one that lies on top first
            for col in [here - 1.0, here] {
                let a = lean(row, col);
                let (sa, ca) = (dmath::sin(a), dmath::cos(a));
                // it turns on its right foot
                let foot = (col + 0.5) * PITCH - shift + HW;
                let (dx, dy) = (x - foot, up);
                let (u, v) = (dx * ca - dy * sa + HW, dx * sa + dy * ca);
                let head = TALL - HW;
                let edge = if v < 0.0 {
                    -1.0
                } else if v < head {
                    (HW - u.abs()).min(v + 3.0)
                } else {
                    HW - dmath::hypot(u, v - head)
                };
                if edge < 0.0 {
                    continue;
                }
                if edge < 1.6 {
                    return (0.42, 0.0);
                }
                if edge < 3.4 {
                    return if u < 0.0 || v > head { (1.0, 0.3) } else { (0.86, 0.02) };
                }
                // the line cut round its face, and what is written on it
                if (5.0..6.2).contains(&edge) {
                    return (0.86, 0.0);
                }
                let line = [(27.0, 6.0), (21.0, 8.0), (15.0, 5.0)];
                if line.iter().any(|&(at, long)| (v - at).abs() < 1.1 && u.abs() < long) {
                    return (0.62, 0.0);
                }
                return (1.0, 0.13 + 0.05 * (v / TALL));
            }
        } else if up > -2.0 {
            return (0.7, 0.0);
        }
        (if up < -2.0 { 0.9 } else { 0.96 }, 0.0)
    });
}

/// SARRUSOPHONE: a dinosaur trackway. The rock lies in slow layers, and rows of three-toed prints walk over it, left
/// foot and right foot, sunk into the stone with the light on their far edge; between them the odd bone sticks out.
pub fn sarrusophone(base: &mut RgbF) {
    /// How far `q` is outside a stroke from `a` (as thick as `ra`) to `b` (`rb`); negative inside.
    fn stroke(q: (f64, f64), a: (f64, f64), b: (f64, f64), ra: f64, rb: f64) -> f64 {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let u = (((q.0 - a.0) * dx + (q.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        dmath::hypot(q.0 - a.0 - dx * u, q.1 - a.1 - dy * u) - (ra + (rb - ra) * u)
    }
    /// How far `q` is outside a print that points along +x.
    fn print(q: (f64, f64)) -> f64 {
        let heel = stroke(q, (-15.0, 0.0), (-3.0, 0.0), 7.0, 8.5);
        let toes = [(26.0, 0.0), (17.0, 18.0), (17.0, -18.0)]
            .into_iter()
            .map(|to| stroke(q, (-1.0, to.1 * 0.22), to, 7.0, 2.2));
        toes.fold(heel, f64::min)
    }
    const STEP: f64 = 70.0;
    const ROW: f64 = 116.0;
    // the way they walk: up to the right
    let (c, sn) = (dmath::cos(-0.42), dmath::sin(-0.42));
    shade(base, |x, y, _| {
        let (u, v) = (x * c + y * sn, -x * sn + y * c);
        let row = (v / ROW).floor();
        let along = u + 37.0 * row;
        let step = (along / STEP).floor();
        let side = if step as i64 % 2 == 0 { -15.0 } else { 15.0 };
        let q = (
            (along / STEP - step - 0.5) * STEP,
            (v / ROW - row - 0.5) * ROW + 10.0 - side,
        );
        let d = print(q);
        if d < 0.0 {
            return if d > -1.8 { (0.52, 0.0) } else { (0.66, 0.0) };
        }
        // the light catches the lower right lip of the hollow
        if print((q.0 - 1.9, q.1 - 1.9)) < 0.0 {
            return (1.0, 0.30);
        }
        // a bone in the rock between two rows, every third step
        if (step as i64 + 2 * row as i64).rem_euclid(3) == 0 {
            let w = (q.0 + 0.5 * (q.1 + side), (v / ROW - row) * ROW - 6.0);
            let (a, b) = ((-9.0, 2.0), (9.0, -2.0));
            let knob = |e: (f64, f64), s: f64| dmath::hypot(w.0 - e.0, w.1 - e.1 - s * 2.6) - 3.2;
            let bone = stroke(w, a, b, 2.1, 2.1)
                .min(knob(a, 1.0))
                .min(knob(a, -1.0))
                .min(knob(b, 1.0))
                .min(knob(b, -1.0));
            if bone < 0.0 {
                return if w.1 < 0.6 { (1.0, 0.34) } else { (1.0, 0.18) };
            }
            if bone < 1.2 {
                return (0.8, 0.0);
            }
        }
        // the layers of the rock
        let wave = 7.0 * dmath::sin(x / 61.0) + 3.0 * dmath::sin(x / 23.0 + 1.3);
        let layer = ((y + wave) / 34.0).rem_euclid(3.0);
        let edge = layer.fract() * 34.0;
        if edge < 1.4 {
            return (0.9, 0.0);
        }
        (1.0 - 0.035 * layer.floor(), 0.0)
    });
}

/// TENOR SAX's second form, THE GOOSE: the round signs of a park, a slice of bread crossed out, row over row, and over all of
/// them, straight across, the webbed prints of somebody who cannot read.
pub fn goose(base: &mut RgbF) {
    const W: f64 = 176.0;
    const H: f64 = 158.0;
    const R: f64 = 50.0;
    const STEP: f64 = 58.0;
    const ROW: f64 = 158.0;
    /// How far `(u, v)` is outside a slice of bread round the origin (below zero: in it).
    fn slice(u: f64, v: f64) -> f64 {
        let crumb = (u.abs() - 15.0).max((v - 4.0).abs() - 17.0);
        let top = dmath::hypot((u.abs() - 9.0) / 1.15, v + 13.0) - 11.0;
        crumb.min(top)
    }
    /// How far `(u, v)` is outside a print whose heel is at the origin, its toes along u.
    fn print(u: f64, v: f64) -> f64 {
        let (r, a) = (dmath::hypot(u, v), dmath::atan2(v, u));
        // three toes with a web between them, each bay a little hollow
        const SPREAD: f64 = 0.62;
        let toe = |i: f64| {
            let (s, c) = (dmath::sin(i * SPREAD), dmath::cos(i * SPREAD));
            let (along, off) = (u * c + v * s, (v * c - u * s).abs());
            let over = (along - 31.0).max(0.0).max(-along);
            dmath::hypot(over, off) - 3.1
        };
        let toes = toe(-1.0).min(toe(0.0)).min(toe(1.0));
        let bay = (a.abs() - SPREAD / 2.0).abs() / (SPREAD / 2.0);
        let web = if a.abs() < SPREAD {
            r - (21.0 + 7.0 * bay * bay)
        } else {
            f64::MAX
        };
        toes.min(web)
    }
    let (s, c) = (dmath::sin(-0.36), dmath::cos(-0.36));
    shade(base, |x, y, _| {
        // the prints, over everything
        let (along, v) = (x * c + y * s, y * c - x * s);
        let row = (v / ROW).floor();
        let along = along + 23.0 * row;
        let step = (along / STEP).floor();
        let side = if step as i64 % 2 == 0 { 13.0 } else { -13.0 };
        let (u, w) = ((along / STEP - step) * STEP - 12.0, (v / ROW - row - 0.5) * ROW - side);
        // it toes in, as geese do
        let turn = -0.012 * side;
        let d = print(u + turn * w, w - turn * u);
        if d < 0.0 {
            return if d > -1.5 { (0.36, 0.0) } else { (0.46, 0.0) };
        }
        if d < 1.6 && u + w > 8.0 {
            return (1.0, 0.24);
        }
        // the signs
        let line = (y / H).floor();
        let shift = if line as i64 % 2 == 0 { 0.0 } else { W / 2.0 };
        let (gx, gy) = ((((x + shift) / W).fract() - 0.5) * W, ((y / H).fract() - 0.5) * H);
        let r = dmath::hypot(gx, gy);
        if r < R {
            if r > R - 8.5 {
                return (1.0, if gx + gy < 0.0 { 0.25 } else { 0.19 });
            }
            if (gx - gy).abs() < 5.9 {
                return (1.0, 0.23);
            }
            let b = slice(gx, gy);
            if b < 0.0 {
                return if b > -3.4 { (1.0, 0.07) } else { (1.0, 0.15) };
            }
            return (0.72, 0.0);
        }
        // its shadow on the wall
        if dmath::hypot(gx - 4.0, gy - 5.0) < R {
            return (0.76, 0.0);
        }
        (1.0, 0.0)
    });
}

/// BASS OBOE: rows of small clocks whose two hands are the instrument taken apart: the long one the body with its keys
/// and its bulb bell, the short one the crook, curled over at its end like a question mark, with the reed in it. From clock to clock
/// the hands close: ten past ten, five past eleven, twelve.
pub fn bass_oboe(base: &mut RgbF) {
    const CELL: f64 = 92.0;
    const RIM: f64 = 37.7;
    shade(base, |x, y, _| {
        let row = (y / CELL).floor();
        let ox = if row as i64 % 2 == 0 { 0.0 } else { CELL / 2.0 };
        let col = ((x + ox) / CELL).floor();
        let (gx, gy) = (
            (((x + ox) / CELL).fract() - 0.5) * CELL,
            ((y / CELL).fract() - 0.5) * CELL,
        );
        let r = dmath::hypot(gx, gy);
        // how far the hands stand off twelve
        let half = [0.98, 0.50, 0.0][(col as i64 + row as i64).rem_euclid(3) as usize];
        // what of the hands is at a point: how much it is lit
        let hands = |gx: f64, gy: f64| -> Option<f64> {
            let (sa, ca) = (dmath::sin(half), dmath::cos(half));
            // the long hand on the right, out along it and across it (below zero on the side the light is on)
            let (u, v) = (gx * sa - gy * ca, gx * ca + gy * sa);
            // the body, the bulb, the lip
            let wide = if u < 21.0 {
                1.5 + u * 0.045
            } else {
                let k = (u - 26.5) / 6.2;
                (1.0 - k * k).max(0.0).sqrt() * 5.6
            };
            if (30.6..33.0).contains(&u) && v.abs() < 3.2 {
                return Some(0.42);
            }
            if (0.0..30.6).contains(&u) && v.abs() < wide.max(2.4 * f64::from(u8::from(u > 5.0))) {
                // its keys, three and three
                let key = (u - 7.0) / 4.0;
                if u < 20.0 && v.abs() < 1.0 && key.fract() < 0.5 && key > 0.0 {
                    return Some(0.46);
                }
                return Some(if v < -0.2 { 0.27 } else { 0.17 });
            }
            // the short hand on the left, across it away from the long one
            let (u, w) = (-gx * sa - gy * ca, -(gx * ca - gy * sa));
            let stem = (0.0..15.0).contains(&u) && w.abs() < 1.3;
            // the curl, over the top and down again to the reed
            let (cu, cw) = (u - 15.0, w - 5.4);
            let curl = cu >= 0.0 && (dmath::hypot(cu, cw) - 5.4).abs() < 1.3;
            let reed = (10.0..15.0).contains(&u) && (w - 10.8).abs() < 1.3;
            (stem || curl || reed).then_some(if reed && u < 12.5 { 0.20 } else { 0.34 })
        };
        if r < 3.6 {
            return (1.0, if gx + gy < 0.0 { 0.42 } else { 0.28 });
        }
        if let Some(lift) = hands(gx, gy) {
            return (1.0, lift);
        }
        // the hands' shadow on the dial
        if r < RIM - 3.0 && hands(gx - 1.6, gy - 2.2).is_some() {
            return (0.62, 0.0);
        }
        // the rim, lit from the upper left, and its shadow on the wall
        if (RIM - 2.4..RIM).contains(&r) {
            return (1.0, 0.13 - 0.05 * (gx + gy) / RIM);
        }
        if r >= RIM {
            let fall = dmath::hypot(gx - 2.0, gy - 2.6);
            return if fall < RIM { (0.72, 0.0) } else { (1.0, 0.0) };
        }
        // the twelve hours inside it: a bar at every third, a dot at the others
        let hour = (dmath::atan2(gx, -gy) / (dmath::PI / 6.0)).round();
        let (sa, ca) = (dmath::sin(hour * dmath::PI / 6.0), dmath::cos(hour * dmath::PI / 6.0));
        let (out, off) = (gx * sa - gy * ca, (gx * ca + gy * sa).abs());
        let mark = if (hour as i64).rem_euclid(3) == 0 {
            off < 1.3 && (27.5..RIM - 4.2).contains(&out)
        } else {
            dmath::hypot(out - 31.6, off) < 1.25
        };
        if mark {
            return (1.0, 0.17);
        }
        (0.88, 0.0)
    });
}

/// The shade of a nightcap at `(u, v)` from the middle of its brim, `w` half as wide as the head it sits on: a cream
/// brim, a striped cone that falls over to the right and a bobble on its tip.
fn nightcap(u: f64, v: f64, w: f64) -> Option<(f64, f64)> {
    if !(-1.3 * w..2.6 * w).contains(&u) || !(-2.4 * w..1.5 * w).contains(&v) {
        return None;
    }
    let tip = (2.05 * w, -0.15 * w);
    let bobble = dmath::hypot(u - tip.0, v - tip.1);
    if bobble < 0.42 * w {
        return Some(if bobble < 0.3 * w { (1.0, 0.42) } else { (1.0, 0.3) });
    }
    // the brim
    if v.abs() < 0.24 * w && u.abs() < 1.14 * w {
        return Some(if v < 0.06 * w { (1.0, 0.42) } else { (1.0, 0.28) });
    }
    if v > 0.0 && u < w {
        return None;
    }
    // the cone: round slices along a bend, each smaller than the last
    let mut hit = None;
    for i in 0..=22 {
        let t = f64::from(i) / 22.0;
        let q = 1.0 - t;
        let c = (
            2.0 * q * t * 0.35 * w + t * t * tip.0,
            2.0 * q * t * -2.6 * w + t * t * tip.1,
        );
        if dmath::hypot(u - c.0, v - c.1) < w * (0.14 + 0.86 * dmath::pow(q, 0.9)) {
            hit = Some(t);
        }
    }
    hit.map(|t| {
        if ((t * 6.0).floor() as i64) % 2 == 0 {
            (1.0, 0.2)
        } else {
            (0.62, 0.0)
        }
    })
}

/// Whether `(u, v)` is on a letter Z of side `s` with its middle at the origin, its strokes `t` thick.
fn zed(u: f64, v: f64, s: f64, t: f64) -> bool {
    let h = s / 2.0;
    if u.abs() > h || v.abs() > h {
        return false;
    }
    v < -h + t || v > h - t || (u + v).abs() < t * 0.8
}

/// VIBRAPHONE: counting sheep. Row over row of its bars on their cords, and over every row the sheep jump, fast asleep in
/// their nightcaps: balls of its mallets' yarn, one rising, one at the top, one coming down.
pub fn vibraphone(base: &mut RgbF) {
    const W: f64 = 138.0;
    const H: f64 = 122.0;
    /// A sheep at `(u, v)` from the middle of its fleece.
    fn sheep(u: f64, v: f64) -> Option<(f64, f64)> {
        if let Some(c) = nightcap(u - 28.0, v + 15.0, 8.5) {
            return Some(c);
        }
        // the face, its eye shut
        let (hu, hv) = ((u - 29.0) / 9.5, (v + 4.0) / 11.5);
        if hu * hu + hv * hv < 1.0 {
            let lid = v > -6.0 && (2.2..4.2).contains(&dmath::hypot(u - 32.0, v + 6.0));
            return Some(if lid { (1.0, 0.34) } else { (0.46, 0.0) });
        }
        // the fleece: a wound ball of yarn with a woolly edge
        let r = dmath::hypot(u / 1.2, v);
        let puff = 19.0 + 4.6 * dmath::cos(4.5 * dmath::atan2(v, u / 1.2)).abs();
        if r < puff {
            if r > puff - 2.4 {
                return Some((1.0, 0.44));
            }
            let wind = if u + v * 0.6 > 0.0 { u * 0.8 - v } else { u + v * 0.8 };
            return Some(if (wind / 6.0).rem_euclid(1.0) < 0.22 {
                (1.0, 0.15)
            } else {
                (1.0, 0.29)
            });
        }
        // the legs, thrown out before and behind
        let down = v - 18.0;
        let leg = |foot: f64, lean: f64| (u - foot - lean * down).abs() < 2.3;
        let legs =
            (0.0..15.0).contains(&down) && (leg(-16.0, -0.7) || leg(-7.0, -0.6) || leg(8.0, 0.6) || leg(16.0, 0.7));
        legs.then_some((0.46, 0.0))
    }
    shade(base, |x, y, _| {
        let row = (y / H).floor();
        let xs = x + 52.0 + 60.0 * row;
        let (cell, a) = ((xs / W).floor(), (xs / W).fract() * W);
        let v = (y / H).fract() * H;
        // rising, at the top, coming down
        let phase = (cell as i64 + row as i64).rem_euclid(3) as usize;
        let (drop, lean): (f64, f64) = [(5.0, -0.3), (0.0, -0.04), (5.0, 0.26)][phase];
        let (su, sv) = (a - 58.0, v - 42.0 - drop);
        let (sl, cl) = (dmath::sin(lean), dmath::cos(lean));
        if let Some(c) = sheep(su * cl + sv * sl, sv * cl - su * sl) {
            return c;
        }
        // z z z, over its nose wherever that is
        for (i, size) in [7.0, 9.5, 12.0].into_iter().enumerate() {
            let i = i as f64;
            if zed(
                a - 112.0 - 24.0 * sl.max(0.0) - 5.0 * i,
                v - 38.0 - drop - 24.0 * sl + 13.0 * i,
                size,
                2.2,
            ) {
                return (1.0, 0.32);
            }
        }
        // the bars it jumps, lowest under the jump, on their cord
        const BAR: f64 = W / 6.0;
        let (b, k) = ((a / BAR).fract() * BAR - BAR / 2.0, (a / BAR).floor());
        let top = 72.0 + 12.0 * (1.0 - ((k - 2.5) / 2.5).abs());
        if b.abs() < 9.5 && (top..117.0).contains(&v) {
            if dmath::hypot(b, v - 101.0) < 2.2 {
                return (0.56, 0.0);
            }
            if b < -7.6 || v < top + 1.9 {
                return (1.0, 0.36);
            }
            if b > 7.6 || v > 115.0 {
                return (0.8, 0.0);
            }
            // a sheen aslant over the metal
            let sheen = (v + b * 0.8 + 9.0 * k).rem_euclid(48.0);
            return if sheen < 8.0 { (1.0, 0.26) } else { (1.0, 0.13) };
        }
        if (v - 101.0).abs() < 1.4 {
            return (1.0, 0.22);
        }
        (0.8, 0.0)
    });
}

/// TARGET DUMMY (a developer fighter): rows of small bullseyes, each ring alternately lit and shaded.
pub fn target_dummy(base: &mut RgbF) {
    shade(base, |x, y, _| {
        let row = (y / 72.0).floor();
        let ox = if row as i64 % 2 == 0 { 0.0 } else { 36.0 };
        let (gx, gy) = (((x + ox) / 72.0).fract() - 0.5, (y / 72.0).fract() - 0.5);
        let r = dmath::hypot(gx, gy) * 72.0;
        if r > 30.0 {
            return (0.94, 0.0);
        }
        if ((r / 7.5).floor() as i64) % 2 == 0 {
            (1.0, 0.07)
        } else {
            (0.9, 0.0)
        }
    });
}

/// ALTO CLARINET: rows of band chairs seen from the front, one place in every row empty: only the dust where a chair
/// stood.
pub fn alto_clarinet(base: &mut RgbF) {
    const CELL: f64 = 66.0;
    const TALL: f64 = 78.0;
    shade(base, |x, y, _| {
        let row = (y / TALL).floor();
        let ox = if row as i64 % 2 == 0 { 0.0 } else { CELL / 2.0 };
        let col = ((x + ox) / CELL).floor();
        let gx = (((x + ox) / CELL).fract() - 0.5) * CELL;
        let gy = (y / TALL).fract() * TALL;
        // the riser they stand on
        if gy > TALL - 7.0 {
            return if gy < TALL - 5.0 { (1.0, 0.10) } else { (0.80, 0.0) };
        }
        let gone = (col as i64 * 2 + row as i64 * 3).rem_euclid(5) == 0;
        let ax = gx.abs();
        if gone {
            // four marks where its feet were
            return if gy > TALL - 11.0 && ((ax - 17.0).abs() < 3.0 || (ax - 9.0).abs() < 2.0) {
                (0.72, 0.0)
            } else {
                (1.0, 0.0)
            };
        }
        // the frame: two uprights bent over at the top
        let top = 12.0;
        let bend = 7.0;
        let frame = if gy >= top + bend {
            (ax - 17.0).abs() < 1.7 && gy < TALL - 8.0
        } else {
            let (dx, dy) = ((ax - (17.0 - bend)).max(0.0), top + bend - gy);
            (dmath::hypot(dx, dy) - bend).abs() < 1.7
        };
        if frame {
            return if gx < 0.0 { (1.0, 0.30) } else { (1.0, 0.16) };
        }
        // the back, with its hand hole and its stripe; the seat, seen from a little above; the legs' bar
        if ax < 15.0 && (18.0..34.0).contains(&gy) {
            if ax < 5.0 && (21.0..24.0).contains(&gy) {
                return (0.62, 0.0);
            }
            return if (30.0..31.5).contains(&gy) {
                (1.0, 0.26)
            } else {
                (1.0, 0.11)
            };
        }
        if ax < 17.0 + (gy - 44.0) * 0.2 && (44.0..52.0).contains(&gy) {
            return if gy > 49.5 { (0.70, 0.0) } else { (1.0, 0.15) };
        }
        if ax < 16.0 && (61.0..63.0).contains(&gy) {
            return (1.0, 0.16);
        }
        (1.0, 0.0)
    });
}
