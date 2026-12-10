//! ALTO SAX's first special (its level 2 slot, today OCTAVE KEY), try-out AN15, Constellation: Aedan's pick from
//! the neon sign variations (AS29). Stars come out on the canvas one at a time round the outline of a giant
//! saxophone drawn round them, and each one stings whatever is near it as it lights. Then lines join the stars, a
//! light running round the outline (it burns them if it runs over them), and the joined lines are a fence: touching
//! one burns and throws them back in. Last, the bell end lets go a shooting star that streaks round and lands on
//! them. The Alto meanwhile drifts slowly round the edge of the ring.
//!
//! It runs when the fight's `lab` rule names `AN15` (or a themed `AN15C` constellation, `AN15P` planetarium,
//! `AN15F` fireflies, `AN15G` gold leaf) beside the standard attack's code; the theme is the picture's only.
//!
//! Events: `an_sky` (the shape and its timetable), `an_star` (a star lights), `an_draw` (the joining light ran over
//! them), `an_fence` (they touched a line), `an_shot` (the shooting star leaves the bell), `an_land` (it lands).

use super::{fv, iv, seg_near};
use crate::brain::clamp;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

/// Damage, in points of 100.
const DMG_STAR: f64 = 1.2;
const DMG_DRAW: f64 = 3.0;
const DMG_FENCE: f64 = 0.8;
const DMG_SHOT: f64 = 14.0;
/// A star's sting reaches this far past their edge; the shooting star's landing this far.
const STAR_R: f64 = 0.75;
const SHOT_R: f64 = 1.0;
/// The giant sax's size, and how far a line's touch reaches.
const SIZE: f64 = 0.9;
const LINE_HW: f64 = 0.12;
/// In beats from the start: the first star, the gap between stars, the joining light's run, the shooting star's
/// launch and flight, the end.
const STAR0: f64 = 0.5;
const STAR_GAP: f64 = 0.25;
const LINES: f64 = 1.5;
const SHOT_AT: f64 = 7.25;
const FLIGHT: f64 = 1.25;
const END: f64 = 9.5;

/// The giant saxophone: its middle line from the mouthpiece to the bell (centred on 0, 0), and the tube's
/// half-width at each point (the sketch's numbers).
const MID: [V2; 10] = [
    [-2.3, -2.05],
    [-1.4, -2.25],
    [-0.7, -1.65],
    [-0.4, -0.35],
    [-0.2, 0.85],
    [0.2, 1.85],
    [1.1, 2.25],
    [1.9, 1.75],
    [2.2, 0.85],
    [2.3, -0.15],
];
const WID: [f64; 10] = [0.15, 0.2, 0.35, 0.55, 0.7, 0.8, 0.8, 0.75, 0.8, 1.1];
/// Where they should stand in it: in the body, above the bend.
const SEAT: V2 = [-0.2, 1.35];

#[derive(Clone, Debug, Default)]
pub struct Sky {
    pub on: bool,
    t0: f64,
    /// The stars round the outline, in the order they light.
    stars: Vec<V2>,
    lit: usize,
    drawn_hit: bool,
    bell: V2,
    bd: V2,
    shot: Option<(V2, V2, V2)>,
    landed: bool,
    k16: i64,
}

/// This fight's theme for the constellation, if its `lab` rule names it.
pub fn theme(f: &Fight) -> Option<i64> {
    f.rules.lab.iter().find_map(|c| match c.as_str() {
        "AN15" | "AN15C" => Some(0),
        "AN15P" => Some(1),
        "AN15F" => Some(2),
        "AN15G" => Some(3),
        _ => None,
    })
}

/// Whether the try-out takes this special.
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    super::on(f, k) && matches!(kind, AbilityKind::Octave) && theme(f).is_some()
}

/// A point of the shape (mirrored when `flip`, scaled by `sc`) in the ring, stood upright on the screen: the camera
/// looks from the near side, so screen right is the ring's (1, -1) diagonal and screen down its (1, 1) diagonal. The
/// sketch's y runs down the sax, so the mouthpiece and the bell end up on top and the bend at the bottom.
fn upright(p: V2, flip: bool, sc: f64) -> V2 {
    let x = if flip { -p[0] } else { p[0] } * SIZE * sc;
    let y = p[1] * SIZE * sc;
    let h = std::f64::consts::FRAC_1_SQRT_2;
    [(x + y) * h, (y - x) * h]
}

/// The shape, stood upright (mirrored when `flip`, scaled by `sc`) and moved by `c`: its middle line and both sides.
fn shape(c: V2, flip: bool, sc: f64) -> ([V2; 10], [V2; 10], [V2; 10]) {
    let mid: [V2; 10] = std::array::from_fn(|i| geom::add(upright(MID[i], flip, sc), c));
    let nrm = |i: usize| {
        let (q, r) = (mid[(i + 1).min(9)], mid[i.saturating_sub(1)]);
        let d = geom::sub(q, r);
        let n = geom::norm(d).max(1e-9);
        [-d[1] / n, d[0] / n]
    };
    let w = SIZE * sc;
    let l: [V2; 10] = std::array::from_fn(|i| geom::add(mid[i], geom::scale(nrm(i), WID[i] * w)));
    let r: [V2; 10] = std::array::from_fn(|i| geom::sub(mid[i], geom::scale(nrm(i), WID[i] * w)));
    (mid, l, r)
}

fn inside(poly: &[V2], p: V2) -> bool {
    let mut c = false;
    let n = poly.len();
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (poly[i], poly[j]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}

/// The outline as a closed loop: one side from the mouthpiece to the bell, back up the other.
fn loop_of(l: &[V2; 10], r: &[V2; 10]) -> Vec<V2> {
    let mut v: Vec<V2> = l.to_vec();
    v.extend(r.iter().rev());
    v.push(l[0]);
    v
}

/// Where the joining light is, `s` (0 to 1) of the way round the loop.
fn along(pts: &[V2], s: f64) -> V2 {
    let lens: Vec<f64> = pts.windows(2).map(|w| geom::norm(geom::sub(w[1], w[0]))).collect();
    let mut want = lens.iter().sum::<f64>() * clamp(s, 0.0, 1.0);
    for (i, &l) in lens.iter().enumerate() {
        if want <= l {
            let q = if l > 1e-9 { want / l } else { 0.0 };
            return geom::add(pts[i], geom::scale(geom::sub(pts[i + 1], pts[i]), q));
        }
        want -= l;
    }
    pts[pts.len() - 1]
}

/// The special fires: lays the constellation out round them. False when this try-out does not take it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let mut lab = std::mem::take(&mut f.brain.alto[k]);
    if lab.sky.on {
        f.brain.alto[k] = lab;
        return true;
    }
    let o = 1 - k;
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let foe = f.balls[o].p;
    let me = f.balls[k].p;
    let edge = a - 0.15;
    // the way round that keeps the whole shape in the ring with them in its body, and the Alto outside it
    let mut best: Option<(f64, V2, bool, f64)> = None;
    for flip in [false, true] {
        // full size if it fits round them, smaller near a corner
        for (n, sc) in [1.0, 0.85, 0.72].into_iter().enumerate() {
            let st = upright(SEAT, flip, sc);
            let mut c = geom::sub(foe, st);
            let (_, l, r) = shape(c, flip, sc);
            for ax in 0..2 {
                let lo = l.iter().chain(r.iter()).map(|p| p[ax]).fold(f64::MAX, f64::min);
                let hi = l.iter().chain(r.iter()).map(|p| p[ax]).fold(f64::MIN, f64::max);
                if hi - lo > 2.0 * edge {
                    c[ax] -= (lo + hi) / 2.0;
                } else if hi > edge {
                    c[ax] -= hi - edge;
                } else if lo < -edge {
                    c[ax] += -edge - lo;
                }
            }
            let (_, l, r) = shape(c, flip, sc);
            let poly = loop_of(&l, &r);
            let moved = geom::norm(geom::sub(geom::add(c, st), foe));
            let cost = moved
                + 0.4 * n as f64
                + if inside(&poly, me) { 3.0 } else { 0.0 }
                + if inside(&poly, foe) { 0.0 } else { 2.0 };
            if best.is_none_or(|b| cost < b.0) {
                best = Some((cost, c, flip, sc));
            }
        }
    }
    let Some((_, c, flip, sc)) = best else {
        f.brain.alto[k] = lab;
        return true;
    };
    let (mid, l, r) = shape(c, flip, sc);
    let mut stars: Vec<V2> = l.to_vec();
    stars.extend(r.iter().rev());
    let bell = mid[9];
    let bd = {
        let d = geom::sub(mid[9], mid[8]);
        geom::scale(d, 1.0 / geom::norm(d).max(1e-9))
    };
    let theme = theme(f).unwrap_or(0);
    let mut data = vec![
        iv(theme),
        fv(c[0]),
        fv(c[1]),
        iv(stars.len() as i64),
        fv(t + STAR0 * beat),
        fv(STAR_GAP * beat),
        fv(t + (STAR0 + STAR_GAP * stars.len() as f64) * beat),
        fv(LINES * beat),
        fv(t + SHOT_AT * beat),
        fv(FLIGHT * beat),
        fv(t + END * beat),
        fv(bell[0]),
        fv(bell[1]),
        fv(bd[0]),
        fv(bd[1]),
    ];
    for s in &stars {
        data.extend([fv(s[0]), fv(s[1])]);
    }
    for m in &mid {
        data.extend([fv(m[0]), fv(m[1])]);
    }
    f.ev("an_sky", k as i64, data);
    lab.sky = Sky {
        on: true,
        t0: t,
        stars,
        lit: 0,
        drawn_hit: false,
        bell,
        bd,
        shot: None,
        landed: false,
        k16: -1,
    };
    f.brain.alto[k] = lab;
    true
}

/// The constellation's step. Returns where the Alto should look while it runs (the newest star, the joining light,
/// the shooting star), or None when nothing is running.
pub fn step(f: &mut Fight, k: usize, sky: &mut Sky) -> Option<V2> {
    if !sky.on {
        return None;
    }
    let o = 1 - k;
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let foe = f.balls[o].p;
    let ro = radius(f, o);
    let held = f.balls[o].held;
    let u = (t - sky.t0) / beat;
    let k16 = (t / (beat / 4.0)).floor() as i64;
    let tick = k16 != sky.k16;
    sky.k16 = k16;
    let n = sky.stars.len();
    let cen = sky
        .stars
        .iter()
        .fold([0.0, 0.0], |s, p| geom::add(s, geom::scale(*p, 1.0 / n as f64)));
    let mut look = None;
    // ---- the stars come out, each stinging what is near it
    while sky.lit < n && u >= STAR0 + STAR_GAP * sky.lit as f64 {
        let i = sky.lit;
        let s = sky.stars[i];
        sky.lit += 1;
        let near = geom::norm(geom::sub(foe, s)) < STAR_R + ro;
        let mut hit = false;
        if near && !held && f.damage(k, o, DMG_STAR, "star", foe, 0) {
            hit = true;
            let d = geom::sub(cen, foe);
            let nd = geom::norm(d).max(1e-9);
            f.knock(o, geom::scale(d, 1.0 / nd), 1.6);
        }
        f.ev(
            "an_star",
            k as i64,
            vec![iv(i as i64), fv(s[0]), fv(s[1]), iv(i64::from(hit))],
        );
        look = Some(s);
    }
    let mut pts = sky.stars.clone();
    pts.push(sky.stars[0]);
    let l0 = STAR0 + STAR_GAP * n as f64;
    // ---- the joining light runs round the outline
    if u >= l0 && u < l0 + LINES {
        let head = along(&pts, (u - l0) / LINES);
        look = Some(head);
        if !sky.drawn_hit && !held && geom::norm(geom::sub(foe, head)) < ro + 0.3 {
            sky.drawn_hit = true;
            if f.damage(k, o, DMG_DRAW, "draw", foe, 0) {
                let d = geom::sub(cen, foe);
                let nd = geom::norm(d).max(1e-9);
                f.knock(o, geom::scale(d, 1.0 / nd), 1.8);
            }
            f.ev("an_draw", k as i64, vec![fv(foe[0]), fv(foe[1])]);
        }
    }
    // ---- the drawn lines are a fence until the shooting star lands
    if u >= l0 && !sky.landed && !held {
        let drawn = if u >= l0 + LINES { 1.0 } else { (u - l0) / LINES };
        let total: f64 = pts.windows(2).map(|w| geom::norm(geom::sub(w[1], w[0]))).sum();
        let mut left = total * drawn;
        let mut burned = false;
        for w in pts.windows(2) {
            if left <= 0.0 {
                break;
            }
            let l = geom::norm(geom::sub(w[1], w[0]));
            let end = if left >= l {
                w[1]
            } else {
                geom::add(w[0], geom::scale(geom::sub(w[1], w[0]), left / l))
            };
            left -= l;
            let (d, near) = seg_near(foe, w[0], end);
            if d < ro + LINE_HW {
                let nv = geom::sub(foe, near);
                let nn = geom::norm(nv).max(1e-9);
                let nrm = geom::scale(nv, 1.0 / nn);
                let b = &mut f.balls[o];
                let vn = geom::dot(b.v, nrm);
                if vn < 0.0 {
                    b.v = geom::sub(b.v, geom::scale(nrm, 2.0 * vn));
                }
                if tick && !burned {
                    burned = true;
                    if f.damage(k, o, DMG_FENCE, "fence", near, 0) {
                        f.knock(o, nrm, 1.6);
                    }
                    f.ev("an_fence", k as i64, vec![fv(near[0]), fv(near[1])]);
                }
            }
        }
    }
    // ---- the shooting star: out of the bell, round in a curve, onto where they are heading
    if sky.shot.is_none() && u >= SHOT_AT {
        let lim = a - 0.2;
        let ctrl = geom::add(sky.bell, geom::scale(sky.bd, 2.2));
        let ctrl = [clamp(ctrl[0], -lim, lim), clamp(ctrl[1], -lim, lim)];
        let fv_ = f.balls[o].v;
        let lead = geom::add(foe, geom::scale(fv_, 0.5 * FLIGHT * beat));
        let tgt = [clamp(lead[0], -lim, lim), clamp(lead[1], -lim, lim)];
        sky.shot = Some((sky.bell, ctrl, tgt));
        f.ev(
            "an_shot",
            k as i64,
            vec![
                fv(sky.bell[0]),
                fv(sky.bell[1]),
                fv(ctrl[0]),
                fv(ctrl[1]),
                fv(tgt[0]),
                fv(tgt[1]),
                fv(FLIGHT * beat),
            ],
        );
    }
    if let Some((p0, p1, p2)) = sky.shot {
        let s = clamp((u - SHOT_AT) / FLIGHT, 0.0, 1.0);
        let q = |a: V2, b: V2| geom::add(a, geom::scale(geom::sub(b, a), s));
        look = Some(q(q(p0, p1), q(p1, p2)));
        if !sky.landed && s >= 1.0 {
            sky.landed = true;
            let hit = !held && geom::norm(geom::sub(foe, p2)) < SHOT_R + ro;
            if hit && f.damage(k, o, DMG_SHOT, "comet", foe, 0) {
                let d = geom::sub(foe, p2);
                let nd = geom::norm(d);
                let away = if nd > 1e-6 { geom::scale(d, 1.0 / nd) } else { sky.bd };
                f.knock(o, away, 2.6);
                let b = &mut f.balls[o];
                b.stun = b.stun.max(0.75 * beat);
            }
            f.ev("an_land", k as i64, vec![fv(p2[0]), fv(p2[1]), iv(i64::from(hit))]);
        }
    }
    if u >= END {
        sky.on = false;
    }
    look
}
