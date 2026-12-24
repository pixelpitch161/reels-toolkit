//! The tow rope and the anchor chain. The rope is twisted from a cream and an orange strand, so one sees it run: its stripes
//! belong to the rope and are counted from the tug's stern.

use bf_core::dmath::{self as dm, TAU};

use super::INK;
use super::canvas::{Canvas, P2, Rgb, mix};

const CREAM: Rgb = [255, 238, 196];
const ORANGE: Rgb = [232, 146, 56];
const STEEL: [Rgb; 3] = [[92, 104, 124], [170, 184, 198], [240, 246, 250]];
/// How long one stripe is, in pixels.
const STRIPE: f64 = 5.0;
/// How thick the tow rope is when it hangs loose.
pub(super) const THICK: f64 = 4.0;

/// The points of the line `pts`, half a pixel apart: place, direction, how far along.
fn walk(pts: &[P2]) -> Vec<(P2, P2, f64)> {
    let mut out = vec![];
    let mut done = 0.0;
    for w in pts.windows(2) {
        let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
        let l = dm::hypot(dx, dy);
        if l < 1e-6 {
            continue;
        }
        let n = (2.0 * l).ceil().max(1.0) as usize;
        for i in 0..n {
            let u = i as f64 / n as f64;
            out.push(((w[0].0 + dx * u, w[0].1 + dy * u), (dx / l, dy / l), done + l * u));
        }
        done += l;
    }
    out
}

/// A rope along `pts`, `w` pixels thick, with its ink line.
pub(super) fn rope(cv: &mut Canvas, pts: &[P2], w: f64) {
    swollen(cv, pts, |_| w);
}

/// A rope as thick as `w` says at so many pixels along it.
fn swollen(cv: &mut Canvas, pts: &[P2], w: impl Fn(f64) -> f64) {
    let line = walk(pts);
    let mut own = Canvas::new(cv.x0, cv.y0, cv.w, cv.h);
    for (p, d, along) in &line {
        let r = 0.5 * w(*along);
        let n = (4.0 * r).ceil() as i32;
        for i in -n..=n {
            let off = r * f64::from(i) / f64::from(n);
            // the strands run slantwise round it; its upper edge has the light
            let strand = ((along + 0.9 * off) / STRIPE).floor() as i64;
            let base = if strand.rem_euclid(2) == 0 { CREAM } else { ORANGE };
            let up = off * d.0;
            let col = if up > 0.45 * r && r > 1.2 {
                mix(base, [96, 48, 26], 0.38)
            } else {
                base
            };
            own.put((p.0 - d.1 * off).floor() as i32, (p.1 + d.0 * off).floor() as i32, col);
        }
    }
    own.outline([40, 22, 14]);
    cv.stamp(&own);
}

/// A line from `a` to `b` that hangs `sag` pixels in its middle.
pub(super) fn hang(a: P2, b: P2, sag: f64) -> Vec<P2> {
    const N: usize = 28;
    (0..=N)
        .map(|i| {
            let t = i as f64 / N as f64;
            (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t + 4.0 * sag * t * (1.0 - t))
        })
        .collect()
}

/// The tow rope from the tug's `stern` over the `post`'s top and up into the fog. `sag`: how deep it hangs, in pixels; `taut` 0
/// to 1: 1 it is dead straight, thin, and quivers (`t`, seconds); `bulge` 0 to 1: a thick place on its way from the stern to
/// the post.
pub(super) fn tow(cv: &mut Canvas, stern: P2, post: P2, sag: f64, taut: f64, bulge: Option<f64>, t: f64) {
    let taut = taut.clamp(0.0, 1.0);
    let mut line = hang(stern, post, sag * (1.0 - taut));
    let long = dm::hypot(post.0 - stern.0, post.1 - stern.1).max(1.0);
    let square = (-(post.1 - stern.1) / long, (post.0 - stern.0) / long);
    let n = line.len() as f64 - 1.0;
    for (i, p) in line.iter_mut().enumerate() {
        let u = i as f64 / n;
        let q = 1.5 * taut * dm::sin(TAU * 1.5 * u) * dm::sin(TAU * 11.0 * t);
        *p = (p.0 + square.0 * q, p.1 + square.1 * q);
    }
    // from the post's top it goes up into the fog
    line.push((post.0 - 0.02 * (post.0 - stern.0), post.1 - 4.0));
    line.push((post.0, post.1 - 24.0));
    let w = THICK - 0.9 * taut;
    swollen(cv, &line, |along| {
        let hump = bulge.map_or(0.0, |b| {
            let d = (along - b * long) / 9.0;
            5.5 * dm::exp(-d * d)
        });
        w + hump
    });
}

/// The slack rope on the floor: from the `stern` once round `mid` (half its width `r`) and on to the post's foot side. `u` 0 it
/// lies loose, 1 it has snapped straight and tight round what stands in its middle. Everything of it lies on the floor: draw it
/// before the balls.
pub(super) fn lay_loop(cv: &mut Canvas, stern: P2, mid: P2, r: f64, post: P2, u: f64) {
    let u = u.clamp(0.0, 1.0);
    let k = u * u * (3.0 - 2.0 * u);
    let (rx, ry) = (r + (11.0 - r) * k, (r + (11.0 - r) * k) * 0.80);
    // the rope runs up to the loop and off it along its edge, so there is no kink
    let leg = |p: P2| {
        let (x, y) = ((p.0 - mid.0) / rx, (p.1 - mid.1) / ry);
        let far = dm::hypot(x, y).max(1.02);
        (dm::atan2(y, x), dm::acos(1.0 / far))
    };
    let ((sa, sb), (pa, pb)) = (leg(stern), leg(post));
    let from = sa + sb;
    let mut turn = pa - pb - from;
    while turn < 0.62 * TAU {
        turn += TAU;
    }
    while turn > 1.62 * TAU {
        turn -= TAU;
    }
    const N: usize = 60;
    let mut line = vec![stern];
    let loose = 1.0 - k;
    for i in 0..=N {
        let v = i as f64 / N as f64;
        let a = from + turn * v;
        // loose: a wobble in it, and its end lies outside its beginning
        let q = 1.0 + loose * dm::sin(0.5 * TAU * v) * 0.10 * dm::sin(3.0 * a + 0.6) + loose * 0.14 * v;
        line.push((mid.0 + rx * q * dm::cos(a), mid.1 + ry * q * dm::sin(a)));
    }
    line.push(post);
    rope(cv, &round_off(&line, 1), THICK - 0.8 * k);
}

/// Cuts the corners of a line, `n` times.
fn round_off(p: &[P2], n: usize) -> Vec<P2> {
    let mut p = p.to_vec();
    for _ in 0..n {
        let mut q = vec![p[0]];
        for w in p.windows(2) {
            for k in [0.25, 0.75] {
                q.push((w[0].0 + (w[1].0 - w[0].0) * k, w[0].1 + (w[1].1 - w[0].1) * k));
            }
        }
        q.push(p[p.len() - 1]);
        p = q;
    }
    p
}

/// A chain from `a` to `b`, `w` pixels wide. Its links are counted from `b` (the anchor), so they fall with it.
pub(super) fn chain(cv: &mut Canvas, a: P2, b: P2, w: f64) {
    let (dx, dy) = (a.0 - b.0, a.1 - b.1);
    let long = dm::hypot(dx, dy);
    if long < 1.0 {
        return;
    }
    let (dx, dy) = (dx / long, dy / long);
    let step = 0.98 * w;
    let mut own = Canvas::new(cv.x0, cv.y0, cv.w, cv.h);
    let n = (long / step).ceil() as i32;
    for flat in [false, true] {
        for i in 0..=n {
            if (i % 2 == 0) != flat {
                continue;
            }
            let l = (f64::from(i) * step).min(long);
            let c = (b.0 + dx * l, b.1 + dy * l);
            let (h, r) = (0.78 * w, 0.5 * w);
            let end = |k: f64| (c.0 + dx * k, c.1 + dy * k);
            if flat {
                // seen from its flat side: a ring
                let mut link = Canvas::round(c, w as i32 + 4, w as i32 + 4);
                link.rod(end(-h + r), end(h - r), r, r, STEEL[1]);
                link.rod(
                    (end(-h + r).0 - 1.0, end(-h + r).1 - 1.0),
                    (end(h - r).0 - 1.0, end(h - r).1 - 1.0),
                    0.62 * r,
                    0.62 * r,
                    STEEL[2],
                );
                link.rod(end(-h + r), end(h - r), 0.42 * r, 0.42 * r, INK);
                link.outline(INK);
                own.stamp(&link);
            } else {
                own.rod(end(-h), end(h), 0.24 * w, 0.24 * w, STEEL[0]);
                own.rod(end(-0.8 * h), end(0.8 * h), 0.12 * w, 0.12 * w, STEEL[1]);
            }
        }
    }
    own.outline(INK);
    cv.stamp(&own);
}
