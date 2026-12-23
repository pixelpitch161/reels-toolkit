//! Everything that is painted on the floor in one fight, stroke by stroke, from its recording: the strokes the enemy flew,
//! the bristles' own arcs where they missed, the drops that show where they will come down, the sad faces. And the finished
//! picture, if the Trombone wins: all of it once more, in order, and one last face over it.

use bf_core::dmath::TAU;
use bf_core::event::Event;
use bf_picture::ring::PictureCtx;

use super::act::was;
use super::finale;
use super::kit::{W2, dirv, dist, rnd};
use super::paint::{Daub, Floor, Hand, Paint, Palette, SHRINKS};

/// Half a stroke's width; the full brush's; the mouth's.
const MOUTH: f64 = 0.31;
/// Beats a stroke stays wet.
const WET: f64 = 4.0;
/// How many strokes lie there at a time.
const STAY: usize = 12;
/// The light in an eye, a tear.
const PALE: [f64; 3] = [214.0, 246.0, 255.0];
const PUPIL: [f64; 3] = [26.0, 16.0, 44.0];

/// The place `x` to the right and `y` toward the camera of the ring's middle, on the ring frame.
pub(super) fn seen(x: f64, y: f64) -> W2 {
    let s = std::f64::consts::FRAC_1_SQRT_2;
    [s * (x + y), s * (y - x)]
}

fn plain(col: [f64; 3]) -> Paint {
    Paint {
        name: "",
        wet: col,
        dry: col,
    }
}

/// An eye at `c`: its blob, its black, its light, painted at `t`.
pub(super) fn eye(h: &mut Hand, c: W2, blue: Paint, t: f64, seed: u64) -> [Daub; 3] {
    let off = |x: f64, y: f64| {
        let d = seen(x, y);
        [c[0] + d[0], c[1] + d[1]]
    };
    let ball = h.daub(blue, t, |h| {
        h.blob(c, 0.68, t, 0.09, 0.09, seed);
        h.specks(c, 0.72, 9, t, seed + 5);
    });
    // it looks down, at whoever is the nose
    let mut black = h.daub(plain(PUPIL), t + 0.02, |h| {
        h.blob(off(0.0, 0.14), 0.31, t + 0.02, 0.05, 0.04, seed + 1)
    });
    let mut light = h.daub(plain(PALE), t + 0.06, |h| {
        h.blob(off(-0.2, -0.26), 0.16, t + 0.06, 0.02, 0.0, seed + 2)
    });
    black.plain = true;
    light.plain = true;
    [ball, black, light]
}

/// A tear at `c`.
pub(super) fn tear(h: &mut Hand, c: W2, t: f64) -> Daub {
    let pts: Vec<W2> = [
        (0.0, -0.5),
        (0.13, -0.18),
        (0.25, 0.08),
        (0.25, 0.26),
        (0.14, 0.4),
        (0.0, 0.44),
        (-0.14, 0.4),
        (-0.25, 0.26),
        (-0.25, 0.08),
        (-0.13, -0.18),
    ]
    .iter()
    .map(|&(x, y)| {
        let d = seen(x, y);
        [c[0] + d[0], c[1] + d[1]]
    })
    .collect();
    h.daub(plain(PALE), t, |h| h.shape(&pts, t))
}

/// Where a drooping mouth is, from its corner on side `m` (`u` 0) to the other (1). (The engine's own: `face::mouth`.)
pub(super) fn mouth(m: f64, u: f64) -> W2 {
    const CORNER: (f64, f64) = (1.5, 1.85);
    const LIP: f64 = 1.38;
    let x = m * CORNER.0 * (1.0 - 2.0 * u);
    let w = x / CORNER.0;
    seen(x, LIP + (CORNER.1 - LIP) * w * w)
}

/// The colour's paint number of event field `i`.
fn paint_of(pal: &Palette, e: &Event, i: usize) -> Paint {
    pal.at(e.i(i))
}

/// A stroke's way from the recording: where fighter `o` was from `t0` to `t1`, and `end` at last.
fn flown(p: &PictureCtx, o: usize, t0: f64, t1: f64, end: Option<W2>) -> Vec<(W2, f64)> {
    let fps = p.rec_fps();
    let n = ((t1 - t0) * fps).ceil().max(1.0) as usize;
    let mut way: Vec<(W2, f64)> = Vec::with_capacity(n + 2);
    for i in 0..=n {
        let t = (t0 + i as f64 / fps).min(t1);
        let q = was(p, o, t);
        if way.last().is_none_or(|w| dist((w.0[0], w.0[1]), (q[0], q[1])) > 0.02) {
            way.push((q, t));
        }
    }
    if let Some(q) = end {
        way.push((q, t1));
    }
    way
}

/// What a stroke is made from.
struct Stroke {
    t0: f64,
    t1: f64,
    paint: Paint,
    wide: f64,
    end: Option<W2>,
}

/// All of it.
pub(super) fn build(p: &PictureCtx, k: usize, beat: f64) -> Floor {
    let o = 1 - k;
    let pal = Palette::new(p, k);
    let mut h = Hand::new();
    let mine = || p.rec.events.iter().filter(|e| e.who() == Some(k));

    // the strokes, each with its end if it came to one
    let mut strokes: Vec<(i64, Stroke)> = Vec::new();
    for e in mine() {
        match e.kind.as_str() {
            "tb_stroke" => strokes.push((
                e.i(3),
                Stroke {
                    t0: e.f(6),
                    t1: e.f(7),
                    paint: paint_of(&pal, e, 4),
                    wide: e.f(5),
                    end: None,
                },
            )),
            "tb_dry" => {
                if let Some((_, s)) = strokes.iter_mut().find(|(n, _)| *n == e.i(3)) {
                    s.t1 = e.t;
                    s.end = Some([e.f(4), e.f(5)]);
                }
            }
            _ => {}
        }
    }

    // (which of them count as strokes of the picture, and the rest that is only there for a while)
    let mut all: Vec<(Daub, bool)> = Vec::new();
    for (n, s) in &strokes {
        let seed = 7000 + 97 * *n as u64;
        let t1 = s.t1.min(p.t_ko);
        let way = flown(p, o, s.t0, t1, s.end.filter(|_| s.t1 <= p.t_ko));
        let from = way.first().map_or([0.0; 2], |w| w.0);
        let mut d = h.daub(s.paint, s.t0, |h| {
            let r = if s.wide > 0.5 { 0.72 } else { 0.5 };
            h.blob(from, r, s.t0, 0.08, 0.2, seed);
            h.specks(from, r, 7, s.t0, seed + 9);
            h.stroke(&way, s.wide, 1.0, seed + 3);
        });
        d.dry = t1 + WET * beat;
        all.push((d, true));
    }
    for e in mine().filter(|e| e.kind == "tb_wet") {
        // the bristles hit the floor: an arc of it
        let (c, r, a0, a1) = ([e.f(4), e.f(5)], e.f(6), e.f(7), e.f(8));
        let until = e.f(10);
        let seed = 9000 + 53 * e.i(3) as u64;
        let n = 40;
        let way: Vec<(W2, f64)> = (0..=n)
            .map(|i| {
                let u = f64::from(i) / f64::from(n);
                let d = dirv(a0 + (a1 - a0) * u);
                ([c[0] + d[0] * r, c[1] + d[1] * r], e.t - 0.05 + 0.13 * u)
            })
            .collect();
        let mut d = h.daub(paint_of(&pal, e, 9), e.t - 0.05, |h| {
            h.stroke(&way, 0.34, 0.8, seed);
            let q = dirv(0.5 * (a0 + a1));
            h.specks([c[0] + q[0] * r, c[1] + q[1] * r], 0.6, 8, e.t, seed + 1);
        });
        d.dry = until;
        all.push((d, true));
    }

    // the faces
    let starts: Vec<f64> = mine().filter(|e| e.kind == "tba_start").map(|e| e.f(3)).collect();
    let mut faces: Vec<Vec<Daub>> = Vec::new();
    for (n, &t0) in starts.iter().enumerate() {
        let next = starts.get(n + 1).copied().unwrap_or(f64::MAX);
        let gone = if next < f64::MAX { next + 1.6 * beat } else { f64::MAX };
        let blue = pal.at(3);
        let mut face: Vec<Daub> = Vec::new();
        for e in mine().filter(|e| e.t >= t0 && e.t < next) {
            let seed = 11_000 + 401 * n as u64;
            match e.kind.as_str() {
                "tba_mark" if e.i(3) < 2 => {
                    face.extend(eye(&mut h, [e.f(4), e.f(5)], blue, e.t, seed + e.i(3) as u64 * 17));
                }
                "tba_mark" => {
                    face.push(tear(&mut h, [e.f(4), e.f(5)], e.t));
                    if n > 0 {
                        // (it has been sad before)
                        let (x, y) = ((e.f(4) - e.f(5)) * 0.5, (e.f(4) + e.f(5)) * 0.5);
                        face.push(tear(&mut h, [y - x, y + x], e.t + 0.1));
                    }
                }
                _ => {}
            }
        }
        let line: Vec<(W2, f64)> = mine()
            .filter(|e| e.kind == "tba_line" && e.t >= t0 && e.t < next)
            .map(|e| ([e.f(3), e.f(4)], e.t))
            .collect();
        if line.len() > 2 {
            let t = line[0].1;
            face.push(h.daub(blue, t, |h| {
                h.blob(line[0].0, 0.36, t, 0.05, 0.1, 13_000 + n as u64);
                h.stroke(&line, MOUTH, 0.35, 13_100 + n as u64);
            }));
        }
        for d in &mut face {
            d.gone = gone;
            // (a face stays fresh a little longer than a stroke)
            d.dry = t0 + 14.0 * beat;
        }
        // whatever lies where the face will be makes room for it
        let mut under = std::collections::HashSet::new();
        for d in &face {
            under.extend(d.cover());
        }
        for (d, _) in all.iter_mut().filter(|(d, _)| d.t0 < t0) {
            let (mut n, mut hit) = (0usize, 0usize);
            for i in d.cover() {
                n += 1;
                hit += usize::from(under.contains(&i));
            }
            if hit * 9 > n {
                d.gone = d.gone.min(t0 + 1.8 * beat);
            }
        }
        faces.push(face);
    }
    // (a stroke across an eye of an old one, and all of it goes: half a face is only a mess)
    for (face, &t0) in faces.iter_mut().zip(&starts) {
        let eyes: Vec<std::collections::HashSet<_>> =
            face.iter().step_by(3).take(2).map(|d| d.cover().collect()).collect();
        let over = all
            .iter()
            .filter(|(d, s)| *s && d.t0 > t0 + 8.5 * beat)
            .filter(|(d, _)| {
                eyes.iter()
                    .any(|e| 4 * d.cover().filter(|i| e.contains(i)).count() > e.len())
            })
            .map(|(d, _)| d.t0)
            .fold(f64::MAX, f64::min);
        for d in face {
            d.gone = d.gone.min(over + 0.8 * beat);
        }
    }
    let faces: Vec<Daub> = faces.into_iter().flatten().collect();

    all.sort_by(|a, b| a.0.t0.total_cmp(&b.0.t0));
    let born: Vec<f64> = all.iter().filter(|(_, s)| *s).map(|(d, _)| d.t0).collect();
    for (i, (d, _)) in all.iter_mut().filter(|(_, s)| *s).enumerate() {
        if let Some(t) = born.get(i + STAY) {
            d.gone = d.gone.min(t + SHRINKS);
        }
    }

    // drops, where the bristles will come down
    for e in mine().filter(|e| e.kind == "tb_wind") {
        let (t0, side, a0, a1, r, t1) = (e.f(3), e.f(4), e.f(5), e.f(6), e.f(7), e.f(8));
        let me = was(p, k, 0.5 * (t0 + t1));
        let seed = 15_000 + 71 * e.i(10) as u64;
        let sweep = (side * (a1 - a0)).rem_euclid(TAU);
        let mut d = h.daub(paint_of(&pal, e, 9), t0, |h| {
            for i in 0..9 {
                let u = (f64::from(i) + 0.5 * rnd(seed, i as u64)) / 9.0;
                let a = dirv(a0 + side * sweep * u);
                let q = [me[0] + a[0] * r, me[1] + a[1] * r];
                let t = t0 + (t1 - t0) * (0.25 + 0.6 * u);
                h.blob(q, 0.06 + 0.05 * rnd(seed, 20 + i as u64), t, 0.02, 0.0, seed + i as u64);
            }
        });
        d.dry = t1 + 0.4 * beat;
        d.gone = t1 + 2.0 * beat;
        all.push((d, false));
    }
    all.sort_by(|a, b| a.0.t0.total_cmp(&b.0.t0));

    // the painter's order: every daub over the older ones; the finished picture's own face on top of all
    let mut daubs: Vec<Daub> = all.iter().filter(|(_, s)| !*s).map(|(d, _)| d.clone()).collect();
    let mut order: Vec<Daub> = all.into_iter().filter(|(_, s)| *s).map(|(d, _)| d).collect();
    if k == p.win && p.t_ko.is_finite() {
        finale::come_back(p, &mut order);
        order.extend(faces);
        order.sort_by(|a, b| a.t0.total_cmp(&b.t0));
        order.extend(finale::face(p, &mut h, pal.at(3)));
    } else {
        order.extend(faces);
        order.sort_by(|a, b| a.t0.total_cmp(&b.t0));
    }
    daubs.extend(order);
    let washed = if p.t_ko.is_finite() { finale::away(p) } else { f64::MAX };
    Floor {
        daubs,
        palette: pal,
        washed,
    }
}
