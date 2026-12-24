//! Synth, the glitch: The stage is only a screen to it: it programs the squares, cuts pieces out of the picture and breaks it.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => sequencer(fx, s, p, b),
        _ => {}
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "pad" => pad(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => goes_off(s, p, b, who),
        _ => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "pad" => on_a_pad(s, it, b, who),
        _ => Body::SAME,
    }
}

/// The colours of its screen.
const CYAN: V3 = [36.0, 222.0, 255.0];
const PINK: V3 = [255.0, 66.0, 190.0];
/// The case of a drum machine.
const CASE: V3 = [40.0, 36.0, 62.0];

// ---- Step sequencer

/// How high a pad lies when nothing happens, and how high it jumps.
const LIES: f64 = 9.0;
const JUMPS: f64 = 62.0;

/// Where the bar of light is, and how many columns it does in a beat (below 0: to the left).
fn the_bar(s: &Scene, p: &Played, b: f64) -> Option<(f64, f64)> {
    let bar = p.told("bar")?;
    let speed = 1.0 / bar.n;
    Some((s.at(*bar.sq.first()?).0 + 100.0 * speed * b, speed))
}

/// The floor is a drum machine: its pads glow faintly, and the bar of light runs over them column by column.
fn sequencer(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (geo, seed) = (s.geo, u64::from(p.sn));
    let (side, deep) = (geo.side(), geo.depth());
    let on = there(b, -3.4, 0.9, 0.5);
    let Some((x, speed)) = the_bar(s, p, b) else { return };
    // the grid of all its pads, and those of the columns the bar has just passed
    for (c, r) in geo.squares().filter(|_| on > 0.0) {
        let mid = 100.0 * (f64::from(c) + 0.5);
        let since = (x - mid) / (100.0 * speed);
        let lit = if since > -0.5 / speed.abs() && b > -2.0 {
            dmath::exp(-2.6 * (since + 0.5 / speed.abs()).max(0.0))
        } else {
            0.0
        };
        let wave_in = seg(on, 0.0, 1.0);
        let (px, py) = (100.0 * f64::from(c), 100.0 * f64::from(r));
        let col = mix(CYAN, WHITE, lit);
        fx.light()
            .rrect(px + 9.0, py + 9.0, 82.0, 82.0, 14.0, col, 0.1 * wave_in + 0.42 * lit);
    }
    // the bar itself: a tube between two carriages that run along the edges
    let there = seg(x, -40.0, 0.0) * (1.0 - seg(x, side, side + 40.0)) * seg(b, -2.0, -1.9);
    if there > 0.0 {
        fx.light().rrect(x - 13.0, 0.0, 26.0, deep, 4.0, WHITE, 0.75 * there);
        let rows = geo.rows as u32;
        for r in 0..rows {
            let y = 100.0 * f64::from(r);
            let pts = [((x, y - 2.0, 15.0), 7.5), ((x, y + 102.0, 15.0), 7.5)];
            fx.pipe(&pts, mix(CYAN, WHITE, 0.8), 1.0);
            fx.glow((x, y + 50.0, 16.0), 74.0, WHITE, 0.5 * there);
        }
        for y in [-9.0, deep + 9.0] {
            let mut t = Tool::new(Place::facing((x, y, 18.0), 0.0));
            t.slab(&[(-19.0, -15.0), (19.0, -15.0), (19.0, 15.0), (-19.0, 15.0)], CASE)
                .dot((0.0, 0.0), 8.0, WHITE)
                .hot();
            fx.tool(t);
        }
    }
    // BANG: squares of light run out from under the enemy
    let foe = p.told("pad").and_then(|t| Some((*t.sq.first()?, *t.who.first()?)));
    if let Some((q, foe)) = foe {
        let mid = s.at(q);
        for far in 1..=3_i32 {
            let Some(u) = after(b, 0.11 * f64::from(far), 0.42) else {
                continue;
            };
            let ring = geo
                .squares()
                .filter(|&(c, r)| (c - i32::from(q.c)).abs().max((r - i32::from(q.r)).abs()) == far);
            for (c, r) in ring {
                let k = (1.0 - u) * (1.0 - 0.25 * f64::from(far));
                fx.light().rrect(
                    100.0 * f64::from(c) + 9.0,
                    100.0 * f64::from(r) + 9.0,
                    82.0,
                    82.0,
                    14.0,
                    CYAN,
                    k,
                );
            }
        }
        if p.blows.iter().any(|h| h.who == foe) {
            let at = up(mid, 40.0);
            fx.blow(at, None, CYAN, 1.5, b * s.beat, seed);
            fx.sparks(at, CYAN, 14, b * s.beat, seed + 1);
        }
    }
    for (i, hit) in p.blows.iter().enumerate() {
        if foe.is_some_and(|f| f.1 == hit.who && hit.b.abs() < 0.02) {
            continue;
        }
        let (x, y) = s.foot(hit.who);
        fx.blow(
            (x, y, 34.0),
            None,
            PINK,
            0.95,
            (b - hit.b) * s.beat,
            seed + 5 + i as u64,
        );
    }
}

/// Whoever is over one that goes off is thrown up.
fn goes_off(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let mut body = Body::SAME;
    if who == p.who
        && let Some(on) = p.told("pad").map(|t| t.b)
    {
        // it taps it on
        let k = hop(b, on - 0.35, on + 0.1);
        body = Body {
            squash: (1.0 + 0.14 * k, 1.0 - 0.2 * k),
            ..Body::SAME
        };
    }
    for hit in p.blows.iter().filter(|h| h.who == who) {
        let main = hit.b.abs() < 0.02;
        let most = (headroom(s, up(s.foot(who), 0.0)) - 2.0 * MID - 20.0).max(20.0);
        let (high, long): (f64, f64) = if main { (62.0, 1.0) } else { (22.0, 0.6) };
        body = body.and(Body {
            roll: if main { 14.0 * hop(b, hit.b, hit.b + long) } else { 0.0 },
            ..Body::up(high.min(most) * hop(b, hit.b, hit.b + long))
        });
    }
    body
}

/// How high the pad is, `b` beats after it was switched on.
fn high(it: &Stay, b: f64) -> f64 {
    let mut h = LIES * spring(seg(b, 0.0, 0.5)) * (1.0 - ei(seg(b, it.goes, it.goes + 0.4)));
    for jump in it.all("jumps") {
        h += JUMPS * hop(b, jump.b, jump.b + 0.55) - 5.0 * hop(b, jump.b - 0.18, jump.b);
    }
    h
}

/// The pad on the square of `it`, as it is now. The first turn it is cyan, then pink.
fn the_pad(s: &Scene, it: &Stay, b: f64) -> Option<Plate> {
    let q = *it.came.sq.first()?;
    let (x, y) = s.at(q);
    let round = |a: f64, z: f64| -> Vec<(f64, f64)> {
        let corners = [(-z, -a), (z, -a), (a, -z), (a, z), (z, a), (-z, a), (-a, z), (-a, -z)];
        corners.iter().map(|p| (x + p.0, y + p.1)).collect()
    };
    let first = it.all("jumps").next().map_or(2.0, |t| t.b);
    let col = mix(CYAN, PINK, seg(b, first + 1.0, first + 1.8));
    let flash = it
        .all("jumps")
        .map(|t| hop(b, t.b - 0.02, t.b + 0.7))
        .fold(0.0, f64::max);
    let pulse = 0.5 + 0.5 * wave(0.5 * b + 0.25);
    let on = (1.0 - hop(b, 0.0, 0.12)) * (1.0 - seg(b, it.goes, it.goes + 0.3));
    let glow = on * (0.3 + 0.14 * pulse + 0.7 * flash);
    let h = high(it, b);
    // (rubber, with a brighter middle where the lamp is)
    let bright = mix(col, WHITE, 0.2 + 0.5 * flash);
    Some(
        Plate::cut(s, &round(47.0, 36.0))
            .thick(14.0)
            .sides(mix(CASE, col, 0.4))
            .painted(mix(col, WHITE, 0.3 * flash), 1.0)
            .glowing(mix(col, WHITE, 0.25 * flash), glow)
            .paint(
                &round(36.0, 26.0),
                bright.map(|v| 0.5 * v),
                bright.map(|v| v * (0.16 + 0.6 * glow).min(1.0)),
            )
            .up(h),
    )
}

fn pad(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if b > it.goes + 0.4 {
        return;
    }
    let (Some(mut pad), Some(&q)) = (the_pad(s, it, b), it.came.sq.first()) else {
        return;
    };
    let at = s.at(q);
    if let Some(v) = s.nearest(at, 46.0, |_| false).filter(|_| high(it, b) < 30.0) {
        // (its ring lies on the pad)
        let (at, col) = (s.foot(v), s.ring(v));
        for i in 0..20 {
            let a = |k: i32| f64::from(k) * dmath::TAU / 20.0;
            let quad = [
                polar(at, a(i), 36.0),
                polar(at, a(i + 1), 36.0),
                polar(at, a(i + 1), 43.0),
                polar(at, a(i), 43.0),
            ];
            pad = pad.paint(&quad, col.map(|v| 0.4 * v), col.map(|v| 0.75 * v));
        }
    }
    pad.draw(fx);
    let first = it.all("jumps").next().map_or(2.0, |t| t.b);
    let col = if b < first + 1.4 { CYAN } else { PINK };
    // it lights up like a button that is tapped
    if let Some(u) = after(b, 0.0, 0.7) {
        let r = 46.0 + 40.0 * eo(u);
        fx.light()
            .rrect(at.0 - r, at.1 - r, 2.0 * r, 2.0 * r, 20.0, CYAN, 0.5 * (1.0 - u));
        fx.glow(up(at, 20.0), 100.0, CYAN, 0.8 * (1.0 - u));
    }
    for jump in it.all("jumps") {
        let age = (b - jump.b) * s.beat;
        fx.star(up(at, 16.0), 34.0, mix(col, WHITE, 0.4), age, it.id.into());
        fx.flash(up(at, 30.0), col, 1.0, 130.0, age);
    }
}

/// Whoever stands on one is a little higher, and goes up with it.
fn on_a_pad(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(&q) = it.came.sq.first() else {
        return Body::SAME;
    };
    let on = 1.0 - seg(dist(s.foot(who), s.at(q)), 34.0, 52.0);
    if on <= 0.0 || b > it.goes + 0.4 {
        return Body::SAME;
    }
    Body {
        ring: 1.0 - on,
        ..Body::up(high(it, b).max(0.0) * on)
    }
}
