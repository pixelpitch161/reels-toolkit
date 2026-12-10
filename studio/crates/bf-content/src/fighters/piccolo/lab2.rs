//! PICCOLO's rework, round 2, in the picture: the nine specials of `bf_sim::brain::piccolo::sp`, built on the bank
//! shot. Same light as round 1: needles of white light with the fighter's glow, ice for its highest notes, silver
//! glints, tight fast rings; glass is clear ice with white edges and glints.
//!
//! - TRILL: `PT1` the two lines it trills between, one warm and one ice, crossing on the enemy; `PT2` a seam of light
//!   left by the stitch, rope to rope, that pulls tight and snaps; `PT3` the loop drawn round the ropes and a ring of
//!   beads racing round it.
//! - OVER THE BAND: `PO1` notes lofted high over the ring, a shadow and a closing target under each, a spike of light
//!   where it drops; `PO2` tight rings drawn in at its lip, then a ring of sound across the whole ring, the enemy's head
//!   ringing; `PO3` rays round the piccolo and a Y of light wherever a note splits.
//! - GLASS SHATTER: `PG1` the ropes frost and crack from the piccolo round the ring, then burst into shards; `PG2` an
//!   ice aim, a crystal needle and a star of cracks where it shatters; `PG3` four panes of glass round the enemy that
//!   ring with each note and burst.

use super::*;

/// The engine's numbers (`bf_sim::brain::piccolo::sp`).
const TOP_SPEED: f64 = 10.0;
const TOP_REACH: f64 = 7.0;
const LOB_R: f64 = 1.0;
const PANE_H: f64 = 0.95;

/// The rope sides of the box, in the engine's order (0 +x, 1 +y, 2 -x, 3 -y): the pane's two ends.
fn pane_ends(c: W2, half: f64, s: usize) -> (W2, W2) {
    let h = half;
    match s {
        0 => ([c[0] + h, c[1] - h], [c[0] + h, c[1] + h]),
        1 => ([c[0] + h, c[1] + h], [c[0] - h, c[1] + h]),
        2 => ([c[0] - h, c[1] + h], [c[0] - h, c[1] - h]),
        _ => ([c[0] - h, c[1] - h], [c[0] + h, c[1] - h]),
    }
}

/// A point `s` round the ropes (`8 A` the whole way), counter-clockwise from (-A, -A).
fn round_pt(s: f64) -> W2 {
    let s = s.rem_euclid(8.0 * A);
    let l = 2.0 * A;
    if s < l {
        [s - A, -A]
    } else if s < 2.0 * l {
        [A, s - l - A]
    } else if s < 3.0 * l {
        [A - (s - 2.0 * l), A]
    } else {
        [-A, A - (s - 3.0 * l)]
    }
}

/// How far round the ropes the rope point nearest `q` is.
fn round_of(q: W2) -> f64 {
    let (x, z) = (q[0].clamp(-A, A), q[1].clamp(-A, A));
    if q[0].abs() >= q[1].abs() {
        if q[0] > 0.0 { 2.0 * A + z + A } else { 6.0 * A + (A - z) }
    } else if q[1] > 0.0 {
        4.0 * A + (A - x)
    } else {
        x + A
    }
}

/// The path from `p` along `u`, folded at the ropes, `legs` legs long.
fn folded(p: W2, u: W2, legs: usize) -> Vec<W2> {
    let mut pts = vec![p];
    let (mut p, mut u) = (p, u);
    for _ in 0..legs {
        let s = to_wall(p, u);
        p = add(p, u, s);
        for i in 0..2 {
            if p[i].abs() >= A - 1e-9 {
                u[i] = -u[i];
            }
        }
        pts.push(p);
    }
    pts
}

/// A ring of light round `c` clipped to the ring.
pub(super) fn ring_in(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, c: W2, y: f64, r: f64, w: f64, col: V3, k: f64) {
    let n = ((r * 40.0).ceil() as usize).clamp(16, 240);
    let mut run: Vec<(W2, f64)> = Vec::new();
    for i in 0..=n {
        let q = add(c, dirw(TAU * i as f64 / n as f64), r);
        if q[0].abs() <= A && q[1].abs() <= A {
            run.push((q, y));
        } else if run.len() > 1 {
            path_light(arr, depth, cam, &run, w, col, k);
            run.clear();
        } else {
            run.clear();
        }
    }
    if run.len() > 1 {
        path_light(arr, depth, cam, &run, w, col, k);
    }
}

/// A shard of glass: a small spinning triangle, edges of ice, a white glint in it.
pub(super) fn shard(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, q: W2, y: f64, size: f64, rot: f64, k: f64) {
    let pts: Vec<(W2, f64)> = (0..4)
        .map(|i| {
            let a = rot + TAU * i as f64 / 3.0;
            let s = if i % 3 == 0 { size } else { size * 0.6 };
            (add(q, dirw(a), s), y + 0.25 * size * dmath::sin(rot * 1.7 + i as f64))
        })
        .collect();
    path_light(arr, depth, cam, &pts, 1.6, ICE, 0.9 * k);
    wglow(arr, depth, cam, q, y, size * 0.6, WHITE, 0.8 * k);
}

/// The lip of the piccolo: where its notes leave, from its last pose.
pub(super) fn lip(p: &PictureCtx, k: usize, t: f64, me: W2) -> (W2, W2) {
    let th = last(p, k, "pc_pose", t, 0.1).map_or(0.0, |e| e.f(3));
    let u = dirw(th);
    (add(me, u, CLEAR), u)
}

/// The point at height `h` on a lob's arc, `s` of the way.
fn lob_at(a: W2, b: W2, s: f64) -> (W2, f64) {
    (lerp(a, b, s), 0.45 + 2.0 * 4.0 * s * (1.0 - s) - 0.25 * s)
}

/// Where lob `n` thrown by event `e` is falling now: the last spot it was aimed at.
fn lob_to(p: &PictureCtx, k: usize, e: &Event, t: f64) -> W2 {
    recent(p, k, t, (t - e.t).max(0.0) + 1e-6)
        .filter(|a| a.kind == "po_lob_aim" && a.t >= e.t && a.i(3) == e.i(8))
        .last()
        .map_or([e.f(5), e.f(6)], |a| [a.f(4), a.f(5)])
}

impl PiccoloLook {
    /// Drawing one round-2 shot in flight (kinds 3 to 8).
    pub(super) fn sp_track(&self, tr: &Track, t: f64, arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, col: V3) {
        match tr.kind {
            // PT1: a needle in one of the trill's two colours
            3 => {
                let c = if tr.h == 0 { mix(col, WHITE, 0.25) } else { ICE };
                let tail = tr.trail(t, 0.08, 8);
                let pts: Vec<(W2, f64)> = tail.iter().map(|&q| (q, 0.42)).collect();
                path_light(arr, depth, cam, &pts, 8.0, c, 0.28);
                path_light(arr, depth, cam, &pts, 3.0, mix(c, WHITE, 0.5), 0.8);
                wglow(arr, depth, cam, tail[0], 0.42, 0.2, WHITE, 1.0);
            }
            // PT2: the stitch's head (its seam is drawn by `pt_pull`'s owner below)
            4 => {
                let tail = tr.trail(t, 0.06, 6);
                let pts: Vec<(W2, f64)> = tail.iter().map(|&q| (q, 0.42)).collect();
                path_light(arr, depth, cam, &pts, 7.0, col, 0.35);
                path_light(arr, depth, cam, &pts, 2.4, WHITE, 1.3);
                wglow(arr, depth, cam, tail[0], 0.42, 0.24, WHITE, 1.1);
            }
            // PT3: a bead racing round the loop with a long tail
            5 => {
                let c = if tr.h == 0 { mix(col, WHITE, 0.35) } else { ICE };
                let tail = tr.trail(t, 0.22, 14);
                let pts: Vec<(W2, f64)> = tail.iter().map(|&q| (q, 0.4)).collect();
                path_light(arr, depth, cam, &pts, 6.0, c, 0.3);
                path_light(arr, depth, cam, &pts, 2.0, mix(c, WHITE, 0.6), 0.8);
                wglow(arr, depth, cam, tail[0], 0.4, 0.16, WHITE, 1.1);
            }
            // PO3: a splitting note, thinner and icier each time it splits
            6 => {
                let g = tr.h as f64;
                let c = mix(mix(col, WHITE, 0.3), ICE, (g / 3.0).min(1.0));
                let tail = tr.trail(t, 0.1 - 0.015 * g, 8);
                let pts: Vec<(W2, f64)> = tail.iter().map(|&q| (q, 0.42)).collect();
                path_light(arr, depth, cam, &pts, 9.0 / (1.0 + 0.5 * g), c, 0.25);
                path_light(arr, depth, cam, &pts, 3.5 / (1.0 + 0.4 * g), WHITE, 1.0);
                wglow(arr, depth, cam, tail[0], 0.42, 0.22 - 0.03 * g, WHITE, 1.0);
                // where it split: a Y of light, the two halves leaving
                if let Some(leg) = tr.legs.get(1) {
                    let age = t - leg.0;
                    if (0.0..0.25).contains(&age) {
                        let u = unit(leg.2);
                        let a = 1.0 - age / 0.25;
                        for s in [-0.44, 0.0] {
                            let v = dirw(dmath::atan2(u[1], u[0]) + s);
                            wline(
                                arr,
                                depth,
                                cam,
                                leg.1,
                                add(leg.1, v, 0.5 * a + 0.1),
                                0.42,
                                2.0,
                                ICE,
                                0.9 * a,
                            );
                        }
                    }
                }
            }
            // PG2: a crystal needle: a long thin diamond of ice, glinting
            7 => {
                let tail = tr.trail(t, 0.12, 10);
                let q = tail[0];
                let u = unit(tr.legs.iter().rev().find(|l| l.0 <= t).map_or([1.0, 0.0], |l| l.2));
                let n = perp(u);
                let nose = add(q, u, 0.22);
                let back = add(q, u, -0.45);
                let w = add(q, n, 0.07);
                let e = add(q, n, -0.07);
                let dia = [(nose, 0.42), (w, 0.42), (back, 0.42), (e, 0.42), (nose, 0.42)];
                path_light(arr, depth, cam, &dia, 2.0, ICE, 1.0);
                wline(arr, depth, cam, back, nose, 0.42, 1.4, WHITE, 1.2);
                let pts: Vec<(W2, f64)> = tail.iter().map(|&q| (q, 0.42)).collect();
                path_light(arr, depth, cam, &pts, 8.0, ICE, 0.22);
                for i in 0..3 {
                    let s = (t * 9.0 + i as f64 * 0.33).rem_euclid(1.0);
                    let g = add(q, u, -0.45 - 0.9 * s);
                    star(
                        arr,
                        depth,
                        cam,
                        g,
                        0.42,
                        0.12 * (1.0 - s),
                        t * 7.0 + i as f64,
                        ICE,
                        0.8 * (1.0 - s),
                    );
                }
            }
            // PG1/PG2: a shard of glass, spinning
            8 => {
                let q = tr.at(t);
                let tail = tr.trail(t, 0.05, 3);
                let pts: Vec<(W2, f64)> = tail.iter().map(|&q| (q, 0.4)).collect();
                path_light(arr, depth, cam, &pts, 2.0, ICE, 0.4);
                shard(arr, depth, cam, q, 0.4, 0.13, t * 14.0 + tr.id as f64, 1.0);
            }
            _ => {}
        }
    }

    /// The seam a stitch leaves: everything it has flown, until its pull.
    fn seam<'a>(&self, p: &'a PictureCtx, tr: &Track, t: f64) -> Option<(Vec<W2>, f64, Option<&'a Event>)> {
        let pull = p
            .rec
            .events
            .iter()
            .find(|e| e.kind == "pt_pull" && e.who() == Some(self.k) && e.t >= tr.t1 - 1e-6);
        let t_end = pull.map_or(tr.t1 + 0.5, |e| e.t);
        if t < tr.t0 || t > t_end + 0.45 {
            return None;
        }
        let tt = t.min(tr.t1);
        let mut pts = vec![tr.legs[0].1];
        for leg in tr.legs.iter().skip(1) {
            if leg.0 <= tt {
                pts.push(leg.1);
            }
        }
        pts.push(tr.at(tt));
        Some((pts, t_end, pull))
    }

    pub(super) fn sp_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko + 0.4));
        let cam = f.cam;
        let col = p.col[k];
        let me = f.fs[k].p;
        let foe = f.fs[1 - k].p;
        let warm = mix(col, WHITE, 0.3);
        // ---- PT2: the seams
        for tr in self.tracks.iter().filter(|tr| tr.kind == 4) {
            let Some((pts, t_end, pull)) = self.seam(p, tr, t) else {
                continue;
            };
            if t < t_end {
                // the thread of light, brighter where it is newest; a glint at each stitch on the rope
                let n = pts.len();
                for (i, w) in pts.windows(2).enumerate() {
                    let new = (i + 1) as f64 / n as f64;
                    wline(arr, depth, cam, w[0], w[1], 0.42, 3.5, col, 0.2 + 0.2 * new);
                    wline(
                        arr,
                        depth,
                        cam,
                        w[0],
                        w[1],
                        0.42,
                        1.2,
                        mix(col, WHITE, 0.6),
                        0.45 + 0.4 * new,
                    );
                }
                for (i, q) in pts.iter().enumerate().skip(1).take(n.saturating_sub(2)) {
                    let tw = 0.6 + 0.4 * dmath::sin(t * 18.0 + i as f64 * 1.7);
                    star(arr, depth, cam, *q, 0.42, 0.18, 0.8, ICE, 0.7 * tw);
                }
            } else if let Some(e) = pull {
                // the pull: the zigzag draws in to one straight line, flashes and snaps
                let (a, b) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                let age = t - t_end;
                let s = ss(0.0, 0.14, age);
                let line: Vec<(W2, f64)> = pts
                    .iter()
                    .map(|&q| {
                        let d = sub(b, a);
                        let l2 = (d[0] * d[0] + d[1] * d[1]).max(1e-9);
                        let w = ((sub(q, a)[0] * d[0] + sub(q, a)[1] * d[1]) / l2).clamp(0.0, 1.0);
                        (lerp(q, lerp(a, b, w), s), 0.42)
                    })
                    .collect();
                let fade = 1.0 - ss(0.14, 0.45, age);
                path_light(arr, depth, cam, &line, 6.0, col, 0.4 * fade);
                path_light(arr, depth, cam, &line, 2.0, WHITE, 1.3 * fade);
                if age > 0.14 && age < 0.45 {
                    let seed = seed_of(e, 3);
                    for j in 0..6 {
                        let q = lerp(a, b, (j as f64 + 0.5) / 6.0);
                        sparks(arr, depth, cam, q, 0.42, age - 0.14, 0.3, 4, 3.0, seed + j, ICE, None);
                    }
                }
                if e.i(7) == 1 && (0.12..0.4).contains(&age) {
                    let a2 = (age - 0.12) / 0.28;
                    star(arr, depth, cam, foe, 0.6, 1.0 * (1.0 - a2), 0.3, WHITE, 1.0);
                    wring(arr, depth, cam, foe, 0.3, CLEAR + 0.6 * a2, 1.6, warm, 0.8 * (1.0 - a2));
                }
            }
        }
        // ---- the moves
        let pt_lines = last(p, k, "pt_lines", t, 0.06);
        for e in recent(p, k, t, 3.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                // PT1: the trill ripples at its lip, warm and ice in turn
                "pt_trill" => {
                    let dur = e.f(3);
                    if age < dur {
                        let (lp, _) = lip(p, k, t, me);
                        for i in 0..3 {
                            let ph = (age * 9.0 + i as f64 / 3.0).rem_euclid(1.0);
                            let c = if ((age * 9.0) as i64 + i) % 2 == 0 { warm } else { ICE };
                            wring(arr, depth, cam, lp, 0.42, 0.1 + 0.35 * ph, 1.4, c, 0.8 * (1.0 - ph));
                        }
                        if let Some(l) = pt_lines {
                            let src = [l.f(3), l.f(4)];
                            let lines = [
                                ([l.f(5), l.f(6)], [l.f(7), l.f(8)]),
                                ([l.f(9), l.f(10)], [l.f(11), l.f(12)]),
                            ];
                            let next = l.i(13);
                            for (j, (bo, tg)) in lines.iter().enumerate() {
                                let c = if j == 0 { warm } else { ICE };
                                let hot = if j as i64 == next { 0.55 } else { 0.22 };
                                let a = add(src, unit(sub(*bo, src)), CLEAR);
                                wline(arr, depth, cam, a, *bo, 0.42, 1.4, c, hot);
                                wline(arr, depth, cam, *bo, *tg, 0.42, 1.4, c, hot);
                                star(arr, depth, cam, *bo, 0.42, 0.22, 0.0, c, hot + 0.2);
                            }
                            // where the two lines cross: an X glint over the enemy
                            let tg = lines[0].1;
                            star(arr, depth, cam, tg, 0.5, 0.4, PI / 4.0 + age * 2.0, WHITE, 0.55);
                        }
                    }
                }
                // PT2: the breath before the stitch: a glint at its lip, the first leg traced faint
                "pt_wind" => {
                    let dur = e.f(3);
                    if age < dur {
                        let g = age / dur;
                        let (lp, u) = lip(p, k, t, me);
                        star(
                            arr,
                            depth,
                            cam,
                            lp,
                            0.45,
                            0.2 + 0.3 * g,
                            age * 12.0,
                            WHITE,
                            0.5 + 0.7 * g,
                        );
                        let reach = to_wall(lp, u);
                        wline(arr, depth, cam, lp, add(lp, u, reach * g), 0.42, 1.0, warm, 0.4 * g);
                    }
                }
                // PT3: the loop round the ropes, shown as it is fed and while its notes run
                "pt_loop" => {
                    let dur = e.f(7);
                    let life = dur + 1.8;
                    if age < life {
                        let c0 = [e.f(3), e.f(4)];
                        let u = [e.f(5), e.f(6)];
                        let pts = folded(c0, u, 5);
                        let fade = ss(0.0, 0.15, age) * (1.0 - ss(life - 0.5, life, age));
                        let pl: Vec<(W2, f64)> = pts.iter().map(|&q| (q, 0.38)).collect();
                        path_light(arr, depth, cam, &pl, 1.2, warm, 0.25 * fade);
                        for q in pts.iter().skip(1) {
                            wglow(arr, depth, cam, *q, 0.42, 0.22, ICE, 0.5 * fade);
                        }
                        if age < dur {
                            let (lp, _) = lip(p, k, t, me);
                            let ph = (age / (dur / 8.0)).rem_euclid(1.0);
                            wring(arr, depth, cam, lp, 0.42, 0.08 + 0.3 * ph, 1.4, ICE, 0.9 * (1.0 - ph));
                        }
                    }
                }
                // PO1: a lofted note: up over the ring and straight down
                "po_lob" => {
                    let (a, dur) = ([e.f(3), e.f(4)], e.f(7));
                    let b = lob_to(p, k, e, t);
                    if age < dur {
                        let s = age / dur;
                        let pts: Vec<(W2, f64)> = (0..10)
                            .map(|i| {
                                let si = (s - 0.012 * i as f64).max(0.0);
                                lob_at(a, b, si)
                            })
                            .collect();
                        path_light(arr, depth, cam, &pts, 12.0, warm, 0.35);
                        path_light(arr, depth, cam, &pts, 3.5, WHITE, 1.3);
                        let (q, y) = lob_at(a, b, s);
                        wglow(arr, depth, cam, q, y, 0.4, warm, 0.7);
                        wglow(arr, depth, cam, q, y, 0.22, WHITE, 1.2);
                        let ph = (age * 30.0).rem_euclid(1.0);
                        wring(arr, depth, cam, q, y, 0.1 + 0.15 * ph, 1.0, ICE, 0.5 * (1.0 - ph));
                        // the last stretch: it falls as a spike of light
                        if s > 0.75 {
                            let g = (s - 0.75) / 0.25;
                            path_light(arr, depth, cam, &[(b, y), (b, 0.05)], 1.4, ICE, 0.35 * g);
                        }
                    }
                }
                "po_land" => {
                    if age < 0.45 {
                        let q = [e.f(3), e.f(4)];
                        let a = age / 0.45;
                        if age < 0.12 {
                            path_light(
                                arr,
                                depth,
                                cam,
                                &[(q, 2.6), (q, 0.05)],
                                5.0,
                                WHITE,
                                1.3 * (1.0 - age / 0.12),
                            );
                        }
                        wring(arr, depth, cam, q, 0.08, 0.2 + 1.2 * a, 2.0, warm, 0.9 * (1.0 - a));
                        wring(arr, depth, cam, q, 0.08, 0.1 + 0.8 * a, 1.2, WHITE, 0.8 * (1.0 - a));
                        sparks(arr, depth, cam, q, 0.1, age, 0.45, 12, 4.5, seed_of(e, 5), ICE, None);
                        if e.i(5) == 1 {
                            star(arr, depth, cam, q, 0.7, 1.1 * (1.0 - a), 0.0, WHITE, 1.1);
                        }
                    }
                }
                // PO2: the top note: rings drawn tight at its lip, then one ring of sound across the ring
                "po_top" => {
                    let (c, wind) = ([e.f(3), e.f(4)], e.f(5));
                    if age < wind {
                        let g = age / wind;
                        let (lp, _) = lip(p, k, t, me);
                        for i in 0..4 {
                            let ph = (age * (6.0 + 14.0 * g) + i as f64 / 4.0).rem_euclid(1.0);
                            wring(arr, depth, cam, lp, 0.42, 0.55 * (1.0 - ph) + 0.05, 1.2, ICE, 0.9 * ph);
                        }
                        wglow(arr, depth, cam, lp, 0.42, 0.2 + 0.3 * g, WHITE, 0.6 + 0.6 * g);
                    } else {
                        let front = (age - wind) * TOP_SPEED;
                        if front < TOP_REACH {
                            let fade = 1.0 - ss(TOP_REACH - 2.0, TOP_REACH, front);
                            for (i, back) in [0.0, 0.14, 0.28, 0.5].iter().enumerate() {
                                let r = front - back;
                                if r > CLEAR {
                                    let rc = if i == 0 { WHITE } else { ICE };
                                    let w = if i == 0 { 4.0 } else { 2.0 };
                                    ring_in(arr, depth, cam, c, 0.4, r, w, rc, (1.0 - 0.22 * i as f64) * fade);
                                }
                            }
                        }
                    }
                }
                // its ears ring: small rings round the dazed enemy's head
                "po_daze" => {
                    if age < 0.7 {
                        let a = age / 0.7;
                        let q = foe;
                        for i in 0..3 {
                            let th = age * 9.0 + TAU * i as f64 / 3.0;
                            let o = add(q, dirw(th), 0.45);
                            wring(arr, depth, cam, o, 1.0, 0.08, 1.2, ICE, 0.9 * (1.0 - a));
                            wglow(arr, depth, cam, o, 1.0, 0.08, WHITE, 0.8 * (1.0 - a));
                        }
                        for i in 0..3 {
                            let ph = (age * 12.0 + i as f64 / 3.0).rem_euclid(1.0);
                            wring(
                                arr,
                                depth,
                                cam,
                                q,
                                0.3,
                                CLEAR + 0.4 * ph,
                                1.2,
                                ICE,
                                0.6 * (1.0 - ph) * (1.0 - a),
                            );
                        }
                    }
                }
                // the snap shot after the daze: its whole line flashes at once
                "pc_aim" if e.i(9) == 2 && age < 0.2 => {
                    let (src, bo, tg) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)], [e.f(7), e.f(8)]);
                    let a0 = add(src, unit(sub(bo, src)), CLEAR);
                    let g = 1.0 - age / 0.2;
                    wline(arr, depth, cam, a0, bo, 0.42, 4.0, warm, 0.5 * g);
                    wline(arr, depth, cam, bo, tg, 0.42, 4.0, warm, 0.5 * g);
                    wline(arr, depth, cam, a0, bo, 0.42, 1.4, WHITE, 1.2 * g);
                    wline(arr, depth, cam, bo, tg, 0.42, 1.4, WHITE, 1.2 * g);
                }
                // PO3: fine rays turning round it while its notes split
                "po_split" => {
                    let dur = e.f(3);
                    if age < dur {
                        let fade = ss(0.0, 0.2, age) * (1.0 - ss(dur - 0.3, dur, age));
                        for i in 0..6 {
                            let th = age * 1.6 + TAU * i as f64 / 6.0;
                            let u = dirw(th);
                            let tw = 0.6 + 0.4 * dmath::sin(age * 11.0 + i as f64);
                            wline(
                                arr,
                                depth,
                                cam,
                                add(me, u, CLEAR),
                                add(me, u, CLEAR + 0.35 * tw),
                                0.45,
                                1.2,
                                ICE,
                                0.7 * fade,
                            );
                        }
                    }
                }
                // PG1: the ropes frost and crack, then burst
                "pg_frost" => {
                    let dur = e.f(3);
                    if age < dur + 0.3 {
                        let g = (age / dur).min(1.0);
                        let s0 = round_of(me);
                        let reach = 4.0 * A * ss(0.0, 0.85, g);
                        let seed = seed_of(e, 11);
                        let n = 160;
                        let burst = age >= dur;
                        let bk = if burst { 1.0 - (age - dur) / 0.3 } else { 1.0 };
                        for side in [-1.0, 1.0] {
                            for y in ROPE_Y {
                                let mut run: Vec<(W2, f64)> = Vec::new();
                                for i in 0..=n {
                                    let d = reach * i as f64 / n as f64;
                                    let q = round_pt(s0 + side * d);
                                    let jag = 0.05 * (rnd(seed, (i as u64) * 3 + (y * 10.0) as u64) - 0.5);
                                    run.push((q, y + jag));
                                }
                                let c = if burst { WHITE } else { ICE };
                                path_light(
                                    arr,
                                    depth,
                                    cam,
                                    &run,
                                    if burst { 3.0 } else { 1.6 },
                                    c,
                                    (0.4 + 0.5 * g) * bk,
                                );
                            }
                            // glints racing ahead of the frost
                            for j in 0..5 {
                                let q = round_pt(s0 + side * (reach - 0.2 * j as f64));
                                let y = ROPE_Y[j % 3];
                                star(arr, depth, cam, q, y, 0.16, age * 8.0 + j as f64, WHITE, 0.6 * bk);
                            }
                        }
                        // the held top note at its lip
                        if !burst {
                            let (lp, _) = lip(p, k, t, me);
                            let ph = (age * 22.0).rem_euclid(1.0);
                            wring(arr, depth, cam, lp, 0.42, 0.06 + 0.2 * ph, 1.0, ICE, 0.9 * (1.0 - ph));
                            wglow(arr, depth, cam, lp, 0.42, 0.25 + 0.2 * g, WHITE, 0.7);
                        }
                    }
                }
                // PG2: the glass aim: an ice path, glinting facets on it
                "pg_ready" => {
                    let (lock, fire) = (e.f(3), e.f(4));
                    if age < fire {
                        if let Some(am) = last(p, k, "pc_aim", t, 0.2) {
                            let src = [am.f(3), am.f(4)];
                            let bo = [am.f(5), am.f(6)];
                            let tg = [am.f(7), am.f(8)];
                            let locked = age >= lock;
                            let a0 = add(src, unit(sub(bo, src)), CLEAR);
                            let kk = if locked { 0.7 } else { 0.25 };
                            wline(arr, depth, cam, a0, bo, 0.42, 1.4, ICE, kk);
                            wline(arr, depth, cam, bo, tg, 0.42, 1.4, ICE, kk);
                            for j in 0..6 {
                                let s = (j as f64 / 6.0 + age * 0.8).rem_euclid(1.0);
                                let q = if s < 0.5 {
                                    lerp(a0, bo, s * 2.0)
                                } else {
                                    lerp(bo, tg, s * 2.0 - 1.0)
                                };
                                star(arr, depth, cam, q, 0.42, 0.12, age * 5.0 + j as f64, WHITE, kk);
                            }
                            star(arr, depth, cam, a0, 0.45, 0.25 + 0.15 * age / fire, age * 3.0, ICE, 0.9);
                            if locked {
                                let s = ((age - lock) / (fire - lock)).clamp(0.0, 1.0);
                                wring(arr, depth, cam, tg, 0.42, 0.9 - 0.5 * s, 1.6, ICE, 0.6 + 0.4 * s);
                            }
                        }
                    }
                }
                // the glass shatters inside them: cracks shoot out the far side
                "pg_shatter" => {
                    if age < 0.4 {
                        let q = [e.f(3), e.f(4)];
                        let u = [e.f(5), e.f(6)];
                        let a = age / 0.4;
                        let th = dmath::atan2(u[1], u[0]);
                        let seed = seed_of(e, 17);
                        for j in 0..9 {
                            let ang = th + (rnd(seed, j) - 0.5) * 2.2;
                            let l = CLEAR + (0.6 + 0.8 * rnd(seed, j + 40)) * ss(0.0, 0.1, age);
                            let a0 = add(q, dirw(ang), CLEAR * 0.7);
                            let a1 = add(q, dirw(ang + 0.15 * (rnd(seed, j + 80) - 0.5)), l);
                            wline(arr, depth, cam, a0, a1, 0.5, 1.6, ICE, 1.0 * (1.0 - a));
                        }
                        star(arr, depth, cam, add(q, u, CLEAR), 0.5, 1.0 * (1.0 - a), th, WHITE, 1.2);
                    }
                }
                // PG3: the glass box
                "pg_box" => {
                    let (c, half, dur) = ([e.f(3), e.f(4)], e.f(5), e.f(6));
                    if age < dur {
                        let up = ss(0.0, 0.12, age);
                        for s in 0..4 {
                            let (a, b) = pane_ends(c, half, s);
                            // how brightly this pane rings: the note that tuned it, then a glow that stays
                            let mut ring = 0.0;
                            let mut tuned = false;
                            for pe in recent(p, k, t, dur + 0.1).filter(|pe| pe.kind == "pg_pane" && pe.t >= e.t) {
                                if pe.i(4) as usize == s {
                                    tuned = true;
                                    ring = (1.0 - (t - pe.t) / 0.35).max(0.0);
                                }
                            }
                            let base = if tuned { 0.55 } else { 0.3 };
                            let h = PANE_H * up;
                            let edge = mix(ICE, WHITE, ring);
                            let kk = (base + 0.8 * ring) * up;
                            let quad = [(a, 0.03), (b, 0.03), (b, h), (a, h), (a, 0.03)];
                            path_light(arr, depth, cam, &quad, 1.6, edge, kk);
                            // the glass itself: faint upright lines, and a sheen sliding across
                            for i in 1..6 {
                                let q = lerp(a, b, i as f64 / 6.0);
                                path_light(arr, depth, cam, &[(q, 0.05), (q, h)], 1.0, ICE, 0.08 * up + 0.2 * ring);
                            }
                            let sh = (age * 0.9 + s as f64 * 0.25).rem_euclid(1.3);
                            if sh < 1.0 {
                                let q0 = lerp(a, b, sh);
                                let q1 = lerp(a, b, (sh + 0.15).min(1.0));
                                path_light(arr, depth, cam, &[(q0, 0.05), (q1, h)], 2.4, WHITE, 0.35 * up);
                            }
                        }
                    }
                }
                // a knock on the glass: a ripple and a glint where it struck
                "pg_knock" => {
                    if age < 0.3 {
                        let q = [e.f(4), e.f(5)];
                        let s = e.i(3) as usize;
                        let (ax, sg) = (s % 2, if s < 2 { 1.0 } else { -1.0 });
                        let mut at = q;
                        at[ax] += sg * R_BALL;
                        let a = age / 0.3;
                        star(arr, depth, cam, at, 0.5, 0.35 * (1.0 - a), 0.0, WHITE, 1.0);
                        wglow(arr, depth, cam, at, 0.5, 0.3 + 0.3 * a, ICE, 0.7 * (1.0 - a));
                    }
                }
                // the top note shatters the box: every pane bursts
                "pg_break" => {
                    if age < 0.6 {
                        let (c, half) = ([e.f(3), e.f(4)], e.f(5));
                        let a = age / 0.6;
                        let seed = seed_of(e, 23);
                        for s in 0..4 {
                            let (pa, pb) = pane_ends(c, half, s);
                            let out = unit(sub(lerp(pa, pb, 0.5), c));
                            for j in 0..9 {
                                let n = s as u64 * 20 + j;
                                let w = rnd(seed, n);
                                let h0 = PANE_H * rnd(seed, n + 7);
                                let q0 = lerp(pa, pb, w);
                                let v = 1.0 + 2.5 * rnd(seed, n + 13);
                                let q = add(q0, out, v * age);
                                let y = (h0 + 1.2 * age - 4.0 * age * age).max(0.03);
                                shard(
                                    arr,
                                    depth,
                                    cam,
                                    q,
                                    y,
                                    0.1 + 0.06 * rnd(seed, n + 3),
                                    age * 12.0 + n as f64,
                                    1.0 - a,
                                );
                            }
                        }
                        if age < 0.1 {
                            let g = 1.0 - age / 0.1;
                            for s in 0..4 {
                                let (pa, pb) = pane_ends(c, half, s);
                                path_light(
                                    arr,
                                    depth,
                                    cam,
                                    &[(pa, 0.03), (pb, 0.03), (pb, PANE_H), (pa, PANE_H), (pa, 0.03)],
                                    4.0,
                                    WHITE,
                                    1.4 * g,
                                );
                            }
                        }
                        if e.i(6) == 1 {
                            star(arr, depth, cam, c, 0.7, 1.4 * (1.0 - a), 0.4, WHITE, 1.2);
                            wring(arr, depth, cam, c, 0.3, CLEAR + 1.0 * a, 2.0, ICE, 0.9 * (1.0 - a));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    pub(super) fn sp_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let (k, t) = (self.k, c.t.min(p.t_ko + 0.4));
        let col = p.col[k];
        let tint = col.map(|v| v / 255.0 * 1.3 + 0.35);
        let white = [1.6, 1.58, 1.55];
        let ice = ICE.map(|v| v / 255.0 * 1.5);
        // PT2: the seam scored into the floor
        for tr in self.tracks.iter().filter(|tr| tr.kind == 4) {
            if let Some((pts, t_end, _)) = self.seam(p, tr, t) {
                if t < t_end {
                    for w in pts.windows(2) {
                        floor::lane(ic, c, w[0], w[1], 0.07, tint, 0.4);
                    }
                }
            }
        }
        for e in recent(p, k, t, 3.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "pt_trill" if age < e.f(3) => {
                    if let Some(l) = last(p, k, "pt_lines", t, 0.06) {
                        let src = [l.f(3), l.f(4)];
                        for (j, (bo, tg)) in [
                            ([l.f(5), l.f(6)], [l.f(7), l.f(8)]),
                            ([l.f(9), l.f(10)], [l.f(11), l.f(12)]),
                        ]
                        .iter()
                        .enumerate()
                        {
                            let tn = if j == 0 { tint } else { ice };
                            let a = add(src, unit(sub(*bo, src)), CLEAR);
                            let ph = age * 10.0;
                            floor::dashes(ic, c, a, *bo, 0.08, 0.26, ph, tn, 0.45);
                            floor::dashes(ic, c, *bo, *tg, 0.08, 0.26, ph - len(sub(*bo, a)) / 0.26, tn, 0.45);
                        }
                    }
                }
                "pt_loop" => {
                    let life = e.f(7) + 1.8;
                    if age < life {
                        let pts = folded([e.f(3), e.f(4)], [e.f(5), e.f(6)], 4);
                        let fade = 1.0 - ss(life - 0.5, life, age);
                        for w in pts.windows(2) {
                            floor::lane(ic, c, w[0], w[1], 0.1, tint, 0.3 * fade);
                        }
                    }
                }
                "po_lob" => {
                    let (a, dur) = ([e.f(3), e.f(4)], e.f(7));
                    let b = lob_to(p, k, e, t);
                    if age < dur {
                        let s = age / dur;
                        let (q, y) = lob_at(a, b, s);
                        floor::shade(ic, c, q[0], q[1], 0.25 + 0.1 * y, 0.35);
                        floor::target(ic, c, b[0], b[1], LOB_R, s, tint);
                    }
                }
                "po_land" if age < 0.4 => {
                    let q = [e.f(3), e.f(4)];
                    floor::disc(ic, c, q[0], q[1], 0.5 + age, white, 0.7 * (1.0 - age / 0.4));
                }
                "po_top" => {
                    let (cc, wind) = ([e.f(3), e.f(4)], e.f(5));
                    let front = (age - wind) * TOP_SPEED;
                    if front > 0.0 && front < TOP_REACH {
                        floor::ring(ic, c, cc[0], cc[1], front, 0.12, white, 0.6 * (1.0 - front / TOP_REACH));
                    }
                }
                "pg_frost" => {
                    let dur = e.f(3);
                    if age < dur + 0.4 {
                        let g = ss(0.0, dur, age);
                        let flash = if age > dur { 1.0 - (age - dur) / 0.4 } else { 0.0 };
                        floor_fn(ic, c, ice, &|q| {
                            let d = A - q[0].abs().max(q[1].abs());
                            (1.0 - d / 0.4).max(0.0) * (0.3 * g + 0.45 * flash)
                        });
                    }
                }
                "pg_ready" => {
                    let fire = e.f(4);
                    if age < fire {
                        if let Some(am) = last(p, k, "pc_aim", t, 0.2) {
                            let src = [am.f(3), am.f(4)];
                            let bo = [am.f(5), am.f(6)];
                            let tg = [am.f(7), am.f(8)];
                            let a = add(src, unit(sub(bo, src)), CLEAR);
                            floor::lane(ic, c, a, bo, 0.09, ice, 0.5);
                            floor::lane(ic, c, bo, tg, 0.09, ice, 0.5);
                            floor::target(ic, c, tg[0], tg[1], 0.45, (age / fire).min(1.0), ice);
                        }
                    }
                }
                "pg_box" => {
                    let (cc, half, dur) = ([e.f(3), e.f(4)], e.f(5), e.f(6));
                    if age < dur {
                        for s in 0..4 {
                            let (a, b) = pane_ends(cc, half, s);
                            floor::lane(ic, c, a, b, 0.06, ice, 0.7);
                        }
                        floor::disc(ic, c, cc[0], cc[1], half, ice, 0.12);
                    }
                }
                "pg_break" if age < 0.4 => {
                    let q = [e.f(3), e.f(4)];
                    floor::disc(ic, c, q[0], q[1], e.f(5) + age, white, 0.8 * (1.0 - age / 0.4));
                }
                _ => {}
            }
        }
        let _ = white;
    }

    pub(super) fn sp_light(&self, p: &PictureCtx, l: &mut Lights, t: f64) {
        let k = self.k;
        let col = p.col[k].map(|v| v / 255.0);
        let lamp = |l: &mut Lights, q: W2, y: f64, s: f64, r: f64| {
            let s = 0.4 * s;
            l.point(
                scene::to_world(q[0], q[1], y),
                [col[0] * s + 0.4 * s, col[1] * s + 0.45 * s, col[2] * s + 0.55 * s],
                r * 0.8,
            );
        };
        for e in recent(p, k, t, 3.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "po_lob" if age < e.f(7) => {
                    let (q, y) = lob_at([e.f(3), e.f(4)], lob_to(p, k, e, t), age / e.f(7));
                    lamp(l, q, y, 1.2, 1.4);
                }
                "po_land" | "pg_break" if age < 0.25 => lamp(l, [e.f(3), e.f(4)], 0.6, 2.4 * (1.0 - age / 0.25), 1.8),
                "pg_frost" => {
                    let dur = e.f(3);
                    if age > dur && age < dur + 0.3 {
                        let g = 1.0 - (age - dur) / 0.3;
                        for q in [[A, 0.0], [-A, 0.0], [0.0, A], [0.0, -A]] {
                            lamp(l, q, 0.8, 2.0 * g, 2.0);
                        }
                    }
                }
                "po_top" => {
                    let front = (age - e.f(5)) * TOP_SPEED;
                    if front > 0.0 && front < 3.0 {
                        lamp(l, [e.f(3), e.f(4)], 0.6, 1.4 * (1.0 - front / 3.0), 2.5);
                    }
                }
                _ => {}
            }
        }
    }

    pub(super) fn sp_glows(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let col = p.col[k];
        let scr = |q: W2, y: f64| f.cam.wp(&[scene::to_world(q[0].clamp(-A, A), q[1].clamp(-A, A), y)])[0];
        for e in recent(p, k, t, 3.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "po_lob" if age < e.f(7) => {
                    let (q, y) = lob_at([e.f(3), e.f(4)], lob_to(p, k, e, t), age / e.f(7));
                    let s = scr(q, y);
                    fr.glow(s.0, s.1, 22.0, mix(col, WHITE, 0.6), 0.6);
                }
                "po_land" | "pg_break" | "pg_shatter" if age < 0.25 => {
                    let s = scr([e.f(3), e.f(4)], 0.5);
                    fr.glow(s.0, s.1, 44.0, mix(ICE, WHITE, 0.5), 0.9 * (1.0 - age / 0.25));
                }
                "po_daze" if age < 0.3 => {
                    let s = scr([e.f(3), e.f(4)], 0.8);
                    fr.glow(s.0, s.1, 30.0, ICE, 0.7 * (1.0 - age / 0.3));
                }
                "pg_frost" => {
                    let dur = e.f(3);
                    if age > dur && age < dur + 0.25 {
                        let g = 1.0 - (age - dur) / 0.25;
                        for i in 0..16 {
                            let q = round_pt(8.0 * A * i as f64 / 16.0);
                            let s = scr(q, ROPE_Y[1]);
                            fr.glow(s.0, s.1, 26.0, ICE, 0.6 * g);
                        }
                    }
                }
                "pt_pull" => {
                    let age2 = age - 0.14;
                    if (0.0..0.2).contains(&age2) {
                        let (a, b) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                        for j in 0..5 {
                            let s = scr(lerp(a, b, (j as f64 + 0.5) / 5.0), 0.42);
                            fr.glow(s.0, s.1, 20.0, mix(col, WHITE, 0.6), 0.6 * (1.0 - age2 / 0.2));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    pub(super) fn sp_rope_events(&self, p: &PictureCtx) -> Vec<RopeEv> {
        let mut out = Vec::new();
        for e in p.rec.events.iter().filter(|e| e.who() == Some(self.k)) {
            match e.kind.as_str() {
                // the top note's ring sets each rope ringing as it reaches it
                "po_top" => {
                    let (c, wind) = ([e.f(3), e.f(4)], e.f(5));
                    for (s, q) in [(1usize, [A, c[1]]), (3, [-A, c[1]]), (0, [c[0], A]), (2, [c[0], -A])] {
                        let d = len(sub(q, c));
                        out.push(RopeEv {
                            t: e.t + wind + d / TOP_SPEED,
                            side: s,
                            x: q[0],
                            z: q[1],
                            spd: 2.6,
                        });
                    }
                }
                // the ropes burst
                "pg_frost" => {
                    let t = e.t + e.f(3);
                    for i in 0..8 {
                        let q = round_pt(8.0 * A * (i as f64 + 0.5) / 8.0);
                        out.push(RopeEv {
                            t,
                            side: side_at(q),
                            x: q[0],
                            z: q[1],
                            spd: 4.5,
                        });
                    }
                }
                _ => {}
            }
        }
        out
    }
}
