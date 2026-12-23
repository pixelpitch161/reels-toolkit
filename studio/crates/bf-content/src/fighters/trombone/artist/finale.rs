//! The end of a fight. It won: four gold sides bang down round the ring, every stroke of the fight comes back in full
//! colour, a last sad face goes over all of them, and the loser, flat on the canvas, is its nose. It has a title. It is
//! sold. Then the artist paints a moustache on it. It lost: a small frame comes down round what is left of it, UNSOLD, and
//! its beret sails down last.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::config::W;
use bf_picture::img::Img;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};

use super::super::when::{FLIES, Touch, When};
use super::act::Scene;
use super::gear::{Beret, Brush};
use super::kit::{P2, W2, deep, dust_ring, lerp, lerp2, oval, pop, put, px, ss, text_w, word};
use super::masterpiece::{eye, mouth, seen, tear};
use super::mesh::{Kind, Mesh, Pose as Put, Sheet, Turn};
use super::paint::{Daub, Hand, INK, Paint};
use super::standard::{plate, splash, write_back};

const GOLD: [V3; 3] = [[255.0, 206.0, 58.0], [196.0, 128.0, 30.0], [255.0, 232.0, 128.0]];
const CREAM: V3 = [255.0, 250.0, 235.0];
const PINK: V3 = [255.0, 64.0, 150.0];
const WAH: [V3; 2] = [[236.0, 250.0, 255.0], [120.0, 214.0, 255.0]];
const REDS: [V3; 2] = [[255.0, 96.0, 84.0], [232.0, 30.0, 44.0]];
/// The frame lies between these (ring units from the middle).
const INNER: f64 = 2.6;
const OUTER: f64 = 3.02;
/// Seconds a side takes to fall.
const FALLS: f64 = 0.24;

/// Whether the Artist's end is on: which side won, and that there was a K.O.
fn over(p: &PictureCtx) -> bool {
    p.t_ko.is_finite()
}

/// The clock of the end.
fn when(p: &PictureCtx) -> When {
    When::new(&p.show.grid, p.t_ko, p.t_hs, p.t_solo)
}

fn bang(p: &PictureCtx, i: usize) -> f64 {
    when(p).bang(i)
}

fn sold(p: &PictureCtx) -> f64 {
    when(p).sold()
}

fn unsold(p: &PictureCtx) -> f64 {
    when(p).unsold()
}

fn touches(p: &PictureCtx) -> impl Iterator<Item = (Touch, f64, f64)> {
    when(p).touches()
}

/// When everything is put away.
pub(super) fn away(p: &PictureCtx) -> f64 {
    p.show.grid.t_reassemble
}

/// When every stroke of the fight comes back: one after another, in order, all of them there with the last side.
pub(super) fn come_back(p: &PictureCtx, order: &mut [Daub]) {
    let (a, b) = (p.t_hs + 0.25, bang(p, 3) - 0.2);
    let n = order.len().max(1) as f64;
    for (i, d) in order.iter_mut().enumerate() {
        d.back = Some(a + (b - a) * i as f64 / n);
    }
}

/// The last face: an eye, an eye, a tear, and the mouth, on the four sad notes.
pub(super) fn face(p: &PictureCtx, h: &mut Hand, blue: Paint) -> Vec<Daub> {
    let beat = p.show.grid.beat;
    let mut out: Vec<Daub> = Vec::new();
    out.extend(eye(h, seen(-1.5, -0.95), blue, bang(p, 0), 501));
    out.extend(eye(h, seen(1.5, -0.95), blue, bang(p, 1), 502));
    out.push(tear(h, seen(1.72, 0.2), bang(p, 2)));
    let t = bang(p, 3);
    let line: Vec<(W2, f64)> = (0..=40)
        .map(|i| {
            let u = f64::from(i) / 40.0;
            (mouth(-1.0, u), t + beat * u)
        })
        .collect();
    out.push(h.daub(blue, t, |h| h.stroke(&line, 0.31, 0.2, 503)));
    out
}

/// Where the winner stands to look at it: in the ring's corner on the side it is on.
fn post(p: &PictureCtx) -> W2 {
    let q = p.p_ko[p.win];
    let side = if q[0] - q[1] >= 0.0 { 1.0 } else { -1.0 };
    seen(3.0 * side, 0.15)
}

/// Where the loser lies.
const NOSE: W2 = [0.12, 0.12];

/// How flat the loser is, once it lies there.
fn flat(p: &PictureCtx, t: f64) -> f64 {
    let land = p.t_hs + FLIES;
    let end = away(p);
    ss(land, land + 0.07, t) * (1.0 - ss(end, end + 0.25, t))
}

/// Both in the tail, if the Artist won. `gl`: how far they have glided home.
pub(super) fn state(p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, gl: f64) {
    if !over(p) {
        return;
    }
    let end = away(p);
    if kk == p.win {
        // it goes to its corner, not to the middle; and gets out of the picture again
        let u = ss(p.t_hs + 0.1, p.t_hs + 1.1, t) * (1.0 - ss(end + 0.2, end + 1.2, t)) * (1.0 - gl);
        st.p = lerp2(st.p, post(p), u);
        let hop = (t - p.t_hs - 0.1).clamp(0.0, 1.0);
        st.lift = st.lift.max(0.5 * dmath::sin(PI * hop));
        return;
    }
    if t >= end + 0.9 {
        return;
    }
    // the loser: up and over, and flat on its back
    st.vis = true;
    st.shattered = false;
    // (its instrument lies still with it)
    let last = p.run.last();
    let th = p.run.f("TH", last, kk).unwrap_or(st.th);
    st.th = th + bf_core::py::wrap_pi(st.th - th) * ss(end + 0.2, end + 0.9, t);
    st.scale = 1.0;
    let u = ((t - p.t_hs) / FLIES).clamp(0.0, 1.0);
    let back = ss(end + 0.2, end + 0.9, t);
    let there = lerp2(p.p_ko[kk], NOSE, u);
    st.p = lerp2(there, st.p, back);
    let k = flat(p, t);
    st.lift = 2.6 * 4.0 * u * (1.0 - u) - 0.46 * k;
    st.air_bias = 0.6 * (1.0 - k);
    let age = t - p.t_hs - FLIES;
    let w = if age > 0.0 {
        0.12 * dmath::exp(-5.0 * age) * dmath::cos(TAU * 3.0 * age)
    } else {
        0.0
    };
    // (it pops up again with a jump)
    let hop = ((t - end) / 0.5).clamp(0.0, 1.0);
    st.lift += 0.7 * 4.0 * hop * (1.0 - hop);
    let stretch = 0.16 * dmath::sin(PI * u) * (1.0 - k);
    st.sx = Some(1.0 + (0.24 + w) * k - stretch);
    st.sy = Some(1.0 - (0.04 + w) * k + stretch);
}

/// How far the loser has turned over.
pub(super) fn turn(p: &PictureCtx, t: f64) -> f64 {
    let u = ((t - p.t_hs) / FLIES).clamp(0.0, 1.0);
    TAU * 2.0 * u
}

/// The brush of whoever has won: it points at the picture; it paints the moustache.
pub(super) fn brush(s: &Scene<'_>, q: Brush, blue: V3) -> Brush {
    let (p, t) = (s.p, s.f.t);
    let me = s.f.fs[s.k].p;
    let to = [NOSE[0] - me[0], NOSE[1] - me[1]];
    let far = dmath::hypot(to[0], to[1]);
    let aim = dmath::atan2(to[1], to[0]);
    // the one it is at, or was
    let (what, a, z) =
        touches(p)
            .take_while(|q| q.1 - 0.4 <= t)
            .last()
            .unwrap_or((Touch::Moustache, f64::MAX, f64::MAX));
    let on = ss(a - 0.35, a, t) * (1.0 - ss(z, z + 0.3, t));
    // at rest it is held up beside the picture, and beats the four notes
    let beats: f64 = (0..4)
        .map(|i| t - bang(p, i))
        .filter(|u| *u >= 0.0)
        .map(|u| dmath::exp(-7.0 * u))
        .sum();
    // (out to its side: nothing of the picture is behind it, and it is not behind the beret)
    let side = if me[0] - me[1] >= 0.0 { 1.0 } else { -1.0 };
    let up = seen(0.6 * side, -0.8);
    let up = dmath::atan2(up[1], up[0]);
    let rest = up + bf_core::py::wrap_pi(aim - up) * (0.1 + 0.3 * beats.min(1.0));
    let u = ss(p.t_hs, p.t_hs + 0.9, t);
    let want = rest + bf_core::py::wrap_pi(aim - rest) * on;
    let th = q.th + bf_core::py::wrap_pi(want - q.th) * u;
    // up and down as it draws, one side and then the other
    let v = ((t - a) / (z - a)).clamp(0.0, 1.0);
    let side = if v < 0.5 { -1.0 } else { 1.0 };
    let w = side * 0.16 * dmath::sin(PI * (2.0 * v).fract()) * on;
    let tip = lerp(1.62 + 0.05 * dmath::sin(PI * t / s.beat), far - 0.12, on);
    Brush {
        th: th + w,
        tip,
        butt: 1.15,
        dip: lerp(-0.2, (q.h - 0.3) / tip.max(0.8), on),
        head: lerp(1.05, 0.92, on),
        // (a pink nose, a golden monocle; the rest is black)
        col: match what {
            _ if t < p.t_hs + 0.3 => q.col,
            _ if t < a - 0.35 => blue,
            Touch::Nose => PINK,
            Touch::Monocle => GOLD[0],
            _ => [44.0, 30.0, 66.0],
        },
        ..q
    }
}

/// One side of a frame round `c`: from corner `i` to the next, `drop` units above the floor.
fn side(c: W2, inner: f64, outer: f64, i: usize, drop: f64) -> Mesh {
    let mut m = Mesh::new();
    let corner = |r: f64, i: usize| -> W2 {
        let (x, y) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][i % 4];
        [c[0] + r * x, c[1] + r * y]
    };
    let w = |q: W2, h: f64| to_world(q[0], q[1], h + drop);
    // across it, from the outside in: how far, how high, which gold
    let wide = outer - inner;
    let rows = [
        (outer, 0.0, GOLD[1]),
        (outer, 0.2, GOLD[0]),
        (outer - 0.34 * wide, 0.24, GOLD[1]),
        (outer - 0.46 * wide, 0.16, GOLD[2]),
        (outer - 0.84 * wide, 0.12, GOLD[1]),
        (inner, 0.05, GOLD[1]),
        (inner, 0.0, GOLD[1]),
    ];
    for r in rows.windows(2) {
        let (a, b) = (r[0], r[1]);
        m.face(
            &[
                w(corner(a.0, i), a.1),
                w(corner(a.0, i + 1), a.1),
                w(corner(b.0, i + 1), b.1),
                w(corner(b.0, i), b.1),
            ],
            a.2,
            Kind::Gloss,
            true,
        );
    }
    m
}

/// How high side `i` still is at `t`, if it is there.
fn height(t: f64, lands: f64, end: f64) -> Option<f64> {
    if t < lands - FALLS || t > end + 0.45 {
        return None;
    }
    if t >= end {
        let u = (t - end) / 0.45;
        return Some(11.0 * u * u);
    }
    let u = ((t - lands + FALLS) / FALLS).min(1.0);
    let age = t - lands;
    let hop = if age > 0.0 {
        0.16 * dmath::exp(-10.0 * age) * dmath::sin(22.0 * age).abs()
    } else {
        0.0
    };
    Some(8.0 * (1.0 - u * u) + hop)
}

/// Where the small frame of an unsold work lies: round what is left of it, but never round the winner, who comes to
/// the middle of the ring.
fn small(p: &PictureCtx, k: usize) -> W2 {
    const MOST: f64 = 1.7;
    let mut at = p.p_ko[k].map(|v| v.clamp(-MOST, MOST));
    let far = usize::from(at[1].abs() > at[0].abs());
    at[far] = if at[far] < 0.0 { -MOST } else { MOST };
    at
}

/// Where its label hangs, from the frame's middle: under it, unless the winner stands there.
fn hangs(p: &PictureCtx, k: usize) -> P2 {
    let cam = p.camera(unsold(p) + 1.0);
    let (c, won) = (px(&cam, small(p, k), 0.0), px(&cam, [0.0; 2], R));
    let ways = [
        (0.0, 62.0),
        (0.0, -62.0),
        (84.0, 34.0),
        (-84.0, 34.0),
        (84.0, -34.0),
        (-84.0, -34.0),
    ];
    let free = |d: &P2| {
        let q = (c.0 + d.0, c.1 + d.1);
        ((q.0 - won.0).abs() > 82.0 || (q.1 - won.1).abs() > 52.0)
            && (54.0..W as f64 - 54.0).contains(&q.0)
            && (176.0..424.0).contains(&q.1)
    };
    ways.into_iter().find(free).unwrap_or(ways[0])
}

/// On the floor: the frame, dust, drops, the edge of the loser.
pub(super) fn floor(s: &Scene<'_>, fr: &mut Frame) {
    let (p, t) = (s.p, s.f.t);
    if !over(p) || t < p.t_hs {
        return;
    }
    let end = away(p);
    let mut arr = fr.array();
    if s.k == p.win {
        for i in 0..4 {
            let t1 = bang(p, i);
            for u in [-0.62, 0.0, 0.62] {
                let q = side_middle(i, u);
                dust_ring(&mut arr, s.cam(), q, t - t1, 0.45, 7, 0.7, 60 + i as u64);
            }
        }
        dust_ring(&mut arr, s.cam(), NOSE, t - p.t_hs - FLIES, 0.5, 12, 1.2, 59);
    } else {
        dust_ring(&mut arr, s.cam(), small(p, s.k), t - unsold(p), 0.45, 10, 1.4, 58);
    }
    write_back(&arr, fr);
    let mut sheet = Sheet::new();
    let still = Put::new([0.0; 3], Turn::about([0.0, 1.0, 0.0], 0.0), 1.0);
    // (the far sides first; each stands before what is behind it by its own depth)
    for i in [0, 3, 1, 2] {
        let (c, inn, out, lands) = if s.k == p.win {
            ([0.0; 2], INNER, OUTER, bang(p, order(i)))
        } else {
            (small(p, s.k), 1.0, 1.28, unsold(p))
        };
        if let Some(h) = height(t, lands, end) {
            sheet.draw(s.cam(), &side(c, inn, out, i, h), &still, 1, None);
        }
    }
    sheet.lay(fr);
}

/// Which note side `i` comes down on: the two far ones first.
fn order(i: usize) -> usize {
    [0, 1, 3, 2][i]
}

/// A place on the side that comes down on note `n`, `u` of the way from its middle (-1 to 1).
fn side_middle(n: usize, u: f64) -> W2 {
    let i = [0, 1, 3, 2][n];
    let r = 0.5 * (INNER + OUTER);
    [[u * r, -r], [r, u * r], [u * r, r], [-r, u * r]][i]
}

/// The loser's edge: it is as thick as a pancake.
pub(super) fn pancake(s: &Scene<'_>, fr: &mut Frame) {
    let (p, t) = (s.p, s.f.t);
    let k = flat(p, t);
    if k <= 0.3 || s.k != p.win {
        return;
    }
    let st = &s.f.fs[p.lose];
    let c = px(s.cam(), st.p, R + st.lift);
    let r = s.ball_r(st.p);
    let (rx, ry) = (r * st.sx.unwrap_or(1.0), r * st.sy.unwrap_or(1.0));
    let col = p.col[p.lose];
    let mut arr = fr.array();
    for (g, col) in [(1.5, INK), (0.0, col.map(|v| 0.55 * v))] {
        for i in 0..7 {
            oval(&mut arr, (c.0, c.1 + f64::from(i)), rx + g, ry + g, col, 1.0);
        }
    }
    write_back(&arr, fr);
}

/// How deep the pancake lies.
pub(super) fn pancake_depth(s: &Scene<'_>) -> f64 {
    let st = &s.f.fs[s.p.lose];
    deep(s.cam(), st.p, R + st.lift) + 0.08
}

/// A moustache with its middle at `c`, `r` pixels from there to a tip, painted as far as `u` (0 to 1: the left half, then
/// the right one).
pub(super) fn moustache(arr: &mut Img<f32>, c: P2, r: f64, u: f64) {
    if u <= 0.0 {
        return;
    }
    // half of it: places and how thick it is there
    const HALF: [(f64, f64, f64); 9] = [
        (0.03, 0.02, 0.15),
        (0.2, 0.07, 0.21),
        (0.38, 0.11, 0.2),
        (0.56, 0.08, 0.15),
        (0.72, -0.02, 0.105),
        (0.86, -0.17, 0.075),
        (0.9, -0.34, 0.06),
        (0.79, -0.43, 0.052),
        (0.7, -0.35, 0.045),
    ];
    for (g, col) in [(1.6, CREAM), (0.0, [20.0, 12.0, 30.0])] {
        for (i, m) in [-1.0, 1.0].into_iter().enumerate() {
            let v = (2.0 * u - i as f64).clamp(0.0, 1.0) * (HALF.len() - 1) as f64;
            let n = (v * 8.0) as usize;
            for j in 0..=n {
                let q = j as f64 / 8.0;
                if v <= 0.0 {
                    break;
                }
                let a = HALF[(q as usize).min(HALF.len() - 1)];
                let b = HALF[(q as usize + 1).min(HALF.len() - 1)];
                let w = q.fract();
                let (x, y, k) = (lerp(a.0, b.0, w), lerp(a.1, b.1, w), lerp(a.2, b.2, w));
                oval(arr, (c.0 + m * x * r, c.1 + y * r), k * r + g, k * r + g, col, 1.0);
            }
        }
    }
}

/// A museum's label: lines of text in a box.
fn label(arr: &mut Img<f32>, lines: &[&str], c: P2, k: f64) {
    if k <= 0.05 {
        return;
    }
    let w = lines.iter().map(|l| text_w(l, 2)).max().unwrap_or(0) as f64 + 18.0;
    let h = 20.0 * lines.len() as f64 + 8.0;
    let (hw, hh) = (0.5 * w * k, 0.5 * h * k);
    for (g, col) in [(4.0, INK), (3.0, GOLD[0]), (1.0, INK), (0.0, CREAM)] {
        for y in (c.1 - hh - g).round() as i64..(c.1 + hh + g).round() as i64 {
            for x in (c.0 - hw - g).round() as i64..(c.0 + hw + g).round() as i64 {
                put(arr, x, y, col, 1.0);
            }
        }
    }
    if k < 0.9 {
        return;
    }
    for (i, l) in lines.iter().enumerate() {
        let x0 = (c.0 - 0.5 * text_w(l, 2) as f64).round() as i64;
        let y0 = (c.1 - hh + 7.0 + 20.0 * i as f64).round() as i64;
        for (j, ch) in l.chars().enumerate() {
            let Some(g) = super::kit::letter(ch) else { continue };
            for (gy, row) in g.iter().enumerate() {
                for (gx, _) in row.iter().enumerate().filter(|(_, on)| **on) {
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        put(
                            arr,
                            x0 + (j as i64 * 6 + gx as i64) * 2 + dx,
                            y0 + gy as i64 * 2 + dy,
                            INK,
                            1.0,
                        );
                    }
                }
            }
        }
    }
}

/// Over everything in the ring.
pub(super) fn draw(s: &Scene<'_>, arr: &mut Img<f32>, blue: V3) {
    let (p, t) = (s.p, s.f.t);
    if !over(p) || t < p.t_hs {
        return;
    }
    let end = away(p);
    let stays = 1.0 - ss(end - 0.12, end, t);
    if stays <= 0.0 {
        return;
    }
    let mid = 0.5 * W as f64;
    if s.k != p.win {
        lost(s, arr, stays);
        return;
    }
    // the four sad notes
    for (i, at) in [seen(-1.5, -0.95), seen(1.5, -0.95), seen(1.72, 0.2)]
        .into_iter()
        .enumerate()
    {
        let age = t - bang(p, i);
        if age < 0.0 {
            continue;
        }
        let col = if i == 2 { [214.0, 246.0, 255.0] } else { blue };
        splash(
            arr,
            s,
            at,
            0.2,
            at,
            age,
            col,
            if i == 2 { 7 } else { 13 },
            900 + 31 * i as u64,
        );
        let life = 0.95 * s.beat;
        if age < life {
            let c = px(s.cam(), at, 0.0);
            let k = pop(age / 0.12) * (1.0 - ss(life - 0.08, life, age));
            word(arr, "WAH", (c.0, c.1 + 44.0 + 9.0 * age / life), 2, k, WAH, 1.0);
        }
    }
    let (t3, titled) = (bang(p, 3), when(p).titled());
    if t >= t3 && t < titled && !when(p).quick {
        for (i, ch) in "WAAAAH".chars().enumerate() {
            let when = i as f64 / 6.0 * s.beat;
            let age = t - t3 - when;
            if age < 0.0 {
                continue;
            }
            let c = px(s.cam(), mouth(-1.0, (i as f64 + 0.5) / 6.0), 0.0);
            let y = c.1 + 34.0 + 2.5 * dmath::sin(TAU * 5.5 * t + 0.9 * i as f64);
            let k = pop(age / 0.1) * (1.0 - ss(titled - 0.12, titled, t));
            word(arr, &ch.to_string(), (c.0, y), 3, k, WAH, 1.0);
        }
    }
    // the moustache
    let st = &s.f.fs[p.lose];
    let me = s.me_px();
    let says = |arr: &mut Img<f32>, what: &str, from: f64, long: f64| {
        let age = t - from;
        if (0.0..long).contains(&age) {
            let k = pop(age / 0.14) * (1.0 - ss(long - 0.1, long, age));
            plate(arr, what, (me.0, me.1 + 51.0), k, Some(me));
        }
    };
    let c = px(s.cam(), st.p, R + st.lift);
    for (i, (what, a, b)) in touches(p).enumerate() {
        if t >= a {
            touch(arr, what, c, (t - a) / (b - a));
        }
        if i == 0 {
            if !when(p).quick {
                says(arr, "VOILA.", b + 0.05, 0.85);
            }
        } else {
            // a look at it first, and what it wants
            says(arr, "HMM.", a - 0.95, 0.85);
            says(
                arr,
                if what == Touch::Nose { "MORE PINK." } else { "VOILA." },
                a + 0.05,
                1.3,
            );
        }
    }
    // its title
    let name = bf_picture::names::drawn(&p.names[p.lose]).to_uppercase();
    let c = (mid, 408.0);
    if t >= titled {
        let k = pop((t - titled) / 0.16) * stays;
        label(arr, &["STILL LIFE WITH", &name], c, k);
        let half = 0.5 * (text_w("STILL LIFE WITH", 2).max(text_w(&name, 2)) as f64 + 18.0);
        let age = t - sold(p);
        if age >= 0.0 {
            // stamped on it: it comes at the picture big, and stays
            let k = if age < 0.09 { 1.9 - 0.9 * age / 0.09 } else { 1.0 };
            let at = ((c.0 + half - 12.0).min(W as f64 - 42.0), c.1 - 38.0);
            word(arr, "SOLD", at, 3, k * stays, REDS, 1.0);
        }
    }
}

/// One of the things it paints on the loser, whose middle is at `c`, as far as `u`.
fn touch(arr: &mut Img<f32>, what: Touch, c: P2, u: f64) {
    const BLACK: V3 = [20.0, 12.0, 30.0];
    let u = u.clamp(0.0, 1.0);
    match what {
        Touch::Moustache => moustache(arr, (c.0, c.1 + 5.0), 25.0, u),
        Touch::Nose => {
            let r = 7.5 * pop(u);
            for (g, col) in [(1.6, INK), (0.0, PINK)] {
                oval(arr, (c.0, c.1 - 2.0), r + g, r + g, col, 1.0);
            }
            oval(
                arr,
                (c.0 - 0.36 * r, c.1 - 2.0 - 0.4 * r),
                0.26 * r,
                0.2 * r,
                CREAM,
                1.0,
            );
        }
        Touch::Monocle => {
            let (q, r) = ((c.0 + 13.0, c.1 - 11.0), 8.5);
            let n = 64;
            for (w, col) in [(2.6, INK), (1.2, GOLD[0])] {
                for i in 0..=(u * f64::from(n)) as i32 {
                    let a = TAU * f64::from(i) / f64::from(n);
                    oval(arr, (q.0 + r * dmath::cos(a), q.1 + r * dmath::sin(a)), w, w, col, 1.0);
                }
                // its chain
                for i in 0..(9.0 * (2.0 * u - 1.0).max(0.0)) as i32 {
                    let i = f64::from(i);
                    let at = (q.0 + r + 0.5 * i * (1.0 - 0.06 * i), q.1 + 4.0 + 3.2 * i);
                    oval(arr, at, 0.55 * w + 0.3, 0.55 * w + 0.3, col, 1.0);
                }
            }
        }
        Touch::Brows => {
            for (g, col) in [(1.4, CREAM), (0.0, BLACK)] {
                for (i, m) in [-1.0, 1.0].into_iter().enumerate() {
                    let v = (2.0 * u - i as f64).clamp(0.0, 1.0);
                    for j in 0..=(16.0 * v) as i32 {
                        let q = f64::from(j) / 16.0;
                        let r = 2.6 - 1.2 * q + g;
                        oval(arr, (c.0 + m * (5.0 + 16.0 * q), c.1 - 17.0 - 7.0 * q), r, r, col, 1.0);
                    }
                }
            }
        }
        Touch::Goatee => {
            for (g, col) in [(1.4, CREAM), (0.0, BLACK)] {
                for j in 0..=(18.0 * u) as i32 {
                    let q = f64::from(j) / 18.0;
                    let r = 4.6 * (1.0 - q) + 0.7 + g;
                    oval(
                        arr,
                        (c.0 + 1.5 * dmath::sin(5.0 * q), c.1 + 15.0 + 14.0 * q),
                        r,
                        r,
                        col,
                        1.0,
                    );
                }
            }
        }
    }
}

/// It lost.
fn lost(s: &Scene<'_>, arr: &mut Img<f32>, stays: f64) {
    let (p, t) = (s.p, s.f.t);
    let at = small(p, s.k);
    let c = px(s.cam(), at, 0.0);
    for i in 0..3 {
        let age = t - bang(p, i);
        let life = 0.9 * s.beat;
        if (0.0..life).contains(&age) {
            let k = pop(age / 0.12) * (1.0 - ss(life - 0.08, life, age));
            let x = c.0 + 22.0 * (i as f64 - 1.0);
            word(
                arr,
                "WAH",
                (x, c.1 - 20.0 + 14.0 * i as f64 + 12.0 * age / life),
                2,
                0.9 * k,
                WAH,
                1.0,
            );
        }
    }
    let from = unsold(p) + 0.45;
    if t >= from {
        let d = hangs(p, s.k);
        label(arr, &["UNSOLD"], (c.0 + d.0, c.1 + d.1), pop((t - from) / 0.16) * stays);
    }
    // the beret comes down like a leaf
    let (a, b) = (p.t_hs + 0.2, unsold(p) + 1.0);
    let u = ((t - a) / (b - a)).clamp(0.0, 1.0);
    if t >= a {
        let sway = dmath::sin(TAU * 1.6 * u) * (1.0 - u);
        Beret {
            at: (c.0 + 34.0 * sway, lerp(c.1 - 170.0, c.1 + 4.0, u) - 6.0 * sway.abs()),
            th: 0.4 * dmath::cos(TAU * 1.6 * u) * (1.0 - u),
            k: stays,
            flat: 1.0,
            side: 1.0,
        }
        .draw(arr);
    }
}
