//! PICCOLO's rework, round 2, take two, in the picture: specials of their own (`bf_sim::brain::piccolo::sp2`).
//! Same light as the rest: white light with the fighter's glow, ice for its highest notes, silver for its keys, clear
//! ice with white edges for glass.
//!
//! - `PT4` birdsong: six small birds of light, wings beating, circling the enemy and diving at it in turn.
//! - `PT5` the key ring: six silver keys spinning round it on arcs of light.
//! - `PT6` out of earshot: rings at its lip that fade as the note climbs past hearing, a faint shimmer crossing the
//!   ring, and the enemy's bearings spinning over its head.
//! - `PO4` the chandelier: a crown of crystal drops hanging over the enemy, a closing target under it, then the fall
//!   and a spray of crystal.
//! - `PO5` echo canon: a ring of sound for each note, and each rope sending it back as a ring of its own.
//! - `PO6` the glass statue: a frost ring, then the enemy inside a prism of glass until it breaks.
//! - `PG4` the glass floor: the floor under them glazes, cracks run out through it, and it bursts.
//! - `PG5` crystal spires: lines of tall glass spires springing up toward the enemy, then all bursting at once.
//! - `PG6` the shattered floor: three blows crack the floor like a pane of glass (straight spokes, rings between them,
//!   cracks stopping where they meet); light runs corner to corner through the cracks alone; then every shard pops up.

use super::lab2::{lip, ring_in, shard};
use super::*;

/// The engine's numbers (`bf_sim::brain::piccolo::sp2`).
const BIRD_R: f64 = 1.45;
const KEY_R: f64 = 1.15;
const KEY_SPIN: f64 = 1.6;
const KEYS: usize = 6;
const CHAND_R: f64 = 1.3;
const CHAND_Y: f64 = 2.3;
const ECHO_REACH: f64 = 6.0;
const SPIRE_H: f64 = 0.95;
const SHF_GLAZE: f64 = 1.5;
const SHF_SWEEP: f64 = 1.0;
const SHF_HOLD: f64 = 0.5;
const SHF_HOT: f64 = 0.35;
const SHF_BLOWS: [f64; 3] = [0.0, 0.2, 0.35];
/// The light running through the cracks: gold (no blue, so it reads gold on the violet floor), white only at its head.
const AMBER: V3 = [255.0, 196.0, 0.0];

/// PG6's timing from its `pgf_glass` event: the beat, the corner, when the light starts, when it breaks.
fn shf_of(e: &Event) -> (f64, W2, f64, f64) {
    let beat = e.f(3);
    let t1 = e.t + SHF_GLAZE * beat;
    (beat, [e.f(4), e.f(5)], t1, t1 + (SHF_SWEEP + SHF_HOLD) * beat)
}

/// How far (0-1) the light has to run, corner `c0` to the far corner, to reach `q`.
fn shf_s(c0: W2, q: W2) -> f64 {
    let span = 2.0 * len(c0);
    let d = [-c0[0] / len(c0), -c0[1] / len(c0)];
    (((q[0] - c0[0]) * d[0] + (q[1] - c0[1]) * d[1]) / span).clamp(0.0, 1.0)
}

/// A bird of light at `q`, height `y`, heading `u`; `flap` its wingbeat (radians), `fold` 1 when it dives.
fn bird(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, q: W2, y: f64, u: W2, flap: f64, fold: f64, col: V3, k: f64) {
    let n = perp(u);
    let span = 0.42 * (1.0 - 0.7 * fold);
    let lift = 0.2 * dmath::sin(flap) * (1.0 - fold);
    let back = add(q, u, -0.12 - 0.1 * fold);
    for s in [-1.0, 1.0] {
        let tip = add(back, n, s * span);
        let mid = add(lerp(q, tip, 0.5), u, 0.04);
        path_light(
            arr,
            depth,
            cam,
            &[(q, y), (mid, y + lift * 0.6), (tip, y + lift)],
            3.0,
            col,
            1.0 * k,
        );
    }
    wline(arr, depth, cam, q, add(q, u, -0.22), y, 2.2, WHITE, 0.8 * k);
    wglow(arr, depth, cam, q, y, 0.14, WHITE, 1.0 * k);
    wglow(arr, depth, cam, q, y, 0.4, col, 0.5 * k);
}

/// A tall spire of glass at `q`, `h` high.
fn spire(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, q: W2, h: f64, k: f64) {
    let w = 0.08;
    let l = [q[0] - w, q[1]];
    let r = [q[0] + w, q[1]];
    path_light(arr, depth, cam, &[(l, 0.02), (q, h), (r, 0.02)], 1.8, ICE, 0.9 * k);
    path_light(arr, depth, cam, &[(q, 0.05), (q, h * 0.92)], 1.2, WHITE, 0.6 * k);
    wglow(arr, depth, cam, q, h, 0.12, WHITE, 0.9 * k);
}

/// A prism of glass round `c`: six sides, from the floor to `h`.
fn prism(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, c: W2, r: f64, h: f64, rot: f64, k: f64) {
    let pts: Vec<W2> = (0..=6).map(|i| add(c, dirw(rot + TAU * i as f64 / 6.0), r)).collect();
    let low: Vec<(W2, f64)> = pts.iter().map(|&q| (q, 0.05)).collect();
    let high: Vec<(W2, f64)> = pts.iter().map(|&q| (q, h)).collect();
    path_light(arr, depth, cam, &low, 2.4, ICE, 0.8 * k);
    path_light(arr, depth, cam, &high, 2.6, mix(ICE, WHITE, 0.4), 1.0 * k);
    for q in pts.iter().take(6) {
        path_light(arr, depth, cam, &[(*q, 0.05), (*q, h)], 2.0, ICE, 0.75 * k);
    }
}

/// Frost glinting over a glass statue at `c`.
fn floor_fn_glass(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, c: W2, age: f64) {
    for j in 0..5 {
        let th = TAU * j as f64 / 5.0 + age * 1.3;
        let y = 0.3 + 0.9 * ((age * 0.7 + j as f64 * 0.2).rem_euclid(1.0));
        star(
            arr,
            depth,
            cam,
            add(c, dirw(th), CLEAR + 0.22),
            y,
            0.18,
            age * 4.0 + j as f64,
            WHITE,
            0.8,
        );
    }
    wglow(arr, depth, cam, c, 0.7, 0.9, ICE, 0.25);
}

/// A burst of spinning glass from `c`, `age` old, `n` pieces, flung `speed` out.
fn burst(
    arr: &mut Img<f32>,
    depth: &Img<f32>,
    cam: &Cam,
    c: W2,
    y: f64,
    r0: f64,
    age: f64,
    life: f64,
    n: u64,
    speed: f64,
    seed: u64,
) {
    if !(0.0..life).contains(&age) {
        return;
    }
    let a = age / life;
    for j in 0..n {
        let th = rnd(seed, j) * TAU;
        let v = speed * (0.5 + rnd(seed, j + 50));
        let q = add(c, dirw(th), r0 + v * age);
        let yy = (y + (1.0 + 2.0 * rnd(seed, j + 90)) * age - 4.5 * age * age).max(0.03);
        shard(
            arr,
            depth,
            cam,
            q,
            yy,
            0.07 + 0.06 * rnd(seed, j + 7),
            age * 13.0 + j as f64,
            1.0 - a,
        );
    }
}

impl PiccoloLook {
    pub(super) fn sb_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko + 0.4));
        let cam = f.cam;
        let col = p.col[k];
        let me = f.fs[k].p;
        let foe = f.fs[1 - k].p;
        let warm = mix(col, WHITE, 0.3);
        let silver = mix(SILVER, WHITE, 0.2);
        for e in recent(p, k, t, 6.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                // ---- PT4 birdsong
                "pb_flock" => {
                    let (dur, n) = (e.f(3), e.i(4));
                    let gone = recent(p, k, t, age + 1e-6)
                        .find(|g| g.kind == "pb_gone" && g.t >= e.t)
                        .map(|g| g.t);
                    let end = gone.unwrap_or(e.t + dur + 0.6);
                    if t > end + 0.5 {
                        continue;
                    }
                    let from = [e.f(5), e.f(6)];
                    for i in 0..n {
                        let th = TAU * i as f64 / n as f64 + age * 2.2;
                        let orbit = add(foe, dirw(th), BIRD_R);
                        let c = if i % 2 == 0 { warm } else { ICE };
                        let flap = t * 26.0 + i as f64 * 1.3;
                        // released from the piccolo, they fan out to the enemy
                        let rel = ss(0.0, 0.35, age - 0.04 * i as f64);
                        let mut q = lerp(from, orbit, rel);
                        let mut u = dirw(th + PI / 2.0);
                        let mut y = 0.75 + 0.08 * dmath::sin(t * 5.0 + i as f64);
                        let mut fold = 0.0;
                        // a dive, and the climb back to its place
                        if let Some(d) = recent(p, k, t, 0.6)
                            .filter(|d| d.kind == "pb_dive" && d.i(3) == i)
                            .last()
                        {
                            let (a0, a1, dt_) = ([d.f(4), d.f(5)], [d.f(6), d.f(7)], d.f(8));
                            let s = (t - d.t) / dt_;
                            if s < 1.0 {
                                q = lerp(a0, a1, s);
                                u = unit(sub(a1, a0));
                                y = 0.75 - 0.35 * s;
                                fold = 1.0;
                                wline(arr, depth, cam, a0, q, 0.6, 1.4, c, 0.35);
                            } else if s < 2.5 {
                                let b = (s - 1.0) / 1.5;
                                q = lerp(a1, orbit, ss(0.0, 1.0, b));
                                u = unit(sub(orbit, a1));
                                y = 0.4 + 0.35 * b;
                            }
                        }
                        if t > end {
                            // off they go, up and away
                            let g = (t - end) / 0.5;
                            q = add(q, dirw(th), 1.5 * g);
                            y += 1.5 * g;
                            bird(arr, depth, cam, q, y, dirw(th), flap, 0.0, c, 1.0 - g);
                        } else {
                            bird(arr, depth, cam, q, y, u, flap, fold, c, 1.0);
                        }
                    }
                }
                "pb_peck" if age < 0.3 && e.i(6) == 1 => {
                    let q = [e.f(4), e.f(5)];
                    let a = age / 0.3;
                    star(arr, depth, cam, q, 0.6, 0.6 * (1.0 - a), 0.5, WHITE, 1.0);
                    sparks(arr, depth, cam, q, 0.6, age, 0.3, 6, 2.5, seed_of(e, 3), warm, None);
                }
                // ---- PT5 the key ring
                "pk_ring" => {
                    let dur = e.f(3);
                    let back = recent(p, k, t, age + 1e-6)
                        .find(|g| g.kind == "pk_back" && g.t >= e.t)
                        .map(|g| g.t);
                    let end = back.unwrap_or(e.t + dur);
                    if t > end + 0.2 {
                        continue;
                    }
                    let out = ss(0.0, 0.2, age) * (1.0 - ss(end, end + 0.2, t));
                    for i in 0..KEYS {
                        let th0 = TAU * i as f64 / KEYS as f64;
                        let at = |tt: f64| th0 + (tt - e.t) * KEY_SPIN * TAU;
                        let q = add(me, dirw(at(t)), KEY_R * out);
                        // the arc it sweeps, fading behind
                        let arc: Vec<(W2, f64)> = (0..8)
                            .map(|j| (add(me, dirw(at(t - 0.012 * j as f64)), KEY_R * out), 0.5))
                            .collect();
                        path_light(arr, depth, cam, &arc, 5.0, silver, 0.25 * out);
                        path_light(arr, depth, cam, &arc, 1.6, WHITE, 0.6 * out);
                        // the key: a cup and its lever
                        let tang = dirw(at(t) + PI / 2.0);
                        wring(arr, depth, cam, q, 0.5, 0.09, 2.0, silver, 1.0 * out);
                        wline(arr, depth, cam, q, add(q, tang, -0.2), 0.5, 2.0, silver, 0.9 * out);
                        wglow(arr, depth, cam, q, 0.5, 0.08, WHITE, 1.0 * out);
                    }
                }
                "pk_cut" if age < 0.25 => {
                    let q = [e.f(4), e.f(5)];
                    let a = age / 0.25;
                    star(arr, depth, cam, q, 0.5, 0.5 * (1.0 - a), 0.8, WHITE, 1.1);
                    sparks(arr, depth, cam, q, 0.5, age, 0.25, 7, 3.5, seed_of(e, 9), silver, None);
                }
                // ---- PT6 out of earshot
                "pe_note" => {
                    let (c, wind, speed) = ([e.f(3), e.f(4)], e.f(5), e.f(6));
                    if age < wind {
                        // rings at its lip, tighter and fainter: the note leaving hearing behind
                        let g = age / wind;
                        let (lp, _) = lip(p, k, t, me);
                        for i in 0..4 {
                            let ph = (age * (8.0 + 20.0 * g) + i as f64 / 4.0).rem_euclid(1.0);
                            wring(
                                arr,
                                depth,
                                cam,
                                lp,
                                0.42,
                                0.4 * (1.0 - ph) + 0.04,
                                1.0,
                                ICE,
                                0.9 * ph * (1.0 - g),
                            );
                        }
                    } else {
                        let r = (age - wind) * speed;
                        if r < 9.0 {
                            // a shimmer you can barely see: a broken, wavering ring
                            let n = 60;
                            for j in 0..n {
                                if j % 3 == 2 {
                                    continue;
                                }
                                let a0 = TAU * j as f64 / n as f64;
                                let a1 = TAU * (j + 1) as f64 / n as f64;
                                let w = |a: f64| r + 0.06 * dmath::sin(a * 9.0 + age * 30.0);
                                let q0 = add(c, dirw(a0), w(a0));
                                let q1 = add(c, dirw(a1), w(a1));
                                if q0[0].abs().max(q0[1].abs()) < A && q1[0].abs().max(q1[1].abs()) < A {
                                    wline(arr, depth, cam, q0, q1, 0.45, 1.4, ICE, 0.32 * (1.0 - r / 9.0));
                                }
                            }
                        }
                    }
                }
                "pe_lost" => {
                    let dur = e.f(5);
                    if age < dur {
                        let fade = ss(0.0, 0.15, age) * (1.0 - ss(dur - 0.3, dur, age));
                        // its bearings spinning over its head: a broken ring turning, and a needle that cannot settle
                        for s in 0..3 {
                            let a0 = age * (5.0 + s as f64) + s as f64 * 2.1;
                            let pts: Vec<(W2, f64)> = (0..10)
                                .map(|j| {
                                    (
                                        add(foe, dirw(a0 + 0.17 * j as f64), 0.5 + 0.08 * s as f64),
                                        1.0 + 0.05 * s as f64,
                                    )
                                })
                                .collect();
                            path_light(arr, depth, cam, &pts, 1.8, ICE, 0.75 * fade);
                        }
                        let wob = dmath::sin(age * 9.0) * 1.4 + age * 3.0;
                        wline(
                            arr,
                            depth,
                            cam,
                            add(foe, dirw(wob), -0.3),
                            add(foe, dirw(wob), 0.3),
                            1.05,
                            2.0,
                            WHITE,
                            0.8 * fade,
                        );
                    }
                }
                // ---- PO4 the chandelier
                "pch_hang" => {
                    let dur = e.f(5);
                    let fall = recent(p, k, t, age + 1e-6).find(|g| g.kind == "pch_fall" && g.t >= e.t);
                    let t_fall = fall.map_or(e.t + dur, |g| g.t);
                    if t > t_fall + 0.12 {
                        continue;
                    }
                    let at = recent(p, k, t, age + 1e-6)
                        .filter(|g| g.kind == "pch_at" && g.t >= e.t)
                        .last()
                        .map_or([e.f(3), e.f(4)], |g| [g.f(3), g.f(4)]);
                    let g = (age / dur).min(1.0);
                    let drop_ = if t > t_fall { (t - t_fall) / 0.12 } else { 0.0 };
                    let low = ss(0.0, 0.25, age);
                    let y = CHAND_Y + (1.0 - low) * 1.5 - (CHAND_Y - 0.25) * drop_ * drop_;
                    let sw = 0.12 * dmath::sin(t * 3.0);
                    let c = add(at, [1.0, 0.0], sw);
                    // the chain up out of sight, the crown, and the drops
                    path_light(arr, depth, cam, &[(at, y + 2.5), (c, y + 0.4)], 1.2, silver, 0.6);
                    wring(arr, depth, cam, c, y + 0.4, 0.25, 2.0, silver, 0.9);
                    wring(arr, depth, cam, c, y, 0.55, 2.0, mix(ICE, WHITE, g), 0.8 + 0.4 * g);
                    for i in 0..10 {
                        let th = TAU * i as f64 / 10.0 + 0.3 * t;
                        let top = add(c, dirw(th), 0.55);
                        let hang = 0.25 + 0.1 * (i % 2) as f64;
                        path_light(arr, depth, cam, &[(top, y), (top, y - hang)], 1.6, ICE, 0.9);
                        let tw = 0.5 + 0.5 * dmath::sin(t * 11.0 + i as f64 * 2.3);
                        wglow(
                            arr,
                            depth,
                            cam,
                            top,
                            y - hang,
                            0.07,
                            WHITE,
                            (0.5 + 0.6 * g) * (0.5 + 0.5 * tw),
                        );
                        if (i + (t * 6.0) as usize).is_multiple_of(5) {
                            star(arr, depth, cam, top, y - hang, 0.15 + 0.15 * g, t * 4.0, WHITE, 0.7);
                        }
                    }
                    path_light(
                        arr,
                        depth,
                        cam,
                        &[(c, y + 0.4), (c, y - 0.45)],
                        2.0,
                        mix(ICE, WHITE, 0.5),
                        0.9,
                    );
                    wglow(arr, depth, cam, c, y - 0.45, 0.12 + 0.12 * g, WHITE, 0.8 + 0.4 * g);
                }
                "pch_fall" => {
                    let c = [e.f(3), e.f(4)];
                    let a2 = age - 0.12;
                    if (0.0..0.7).contains(&a2) {
                        burst(arr, depth, cam, c, 0.3, 0.2, a2, 0.7, 36, 2.4, seed_of(e, 13));
                        let a = a2 / 0.7;
                        wring(
                            arr,
                            depth,
                            cam,
                            c,
                            0.06,
                            0.3 + CHAND_R * a * 1.3,
                            2.4,
                            ICE,
                            0.9 * (1.0 - a),
                        );
                        if a2 < 0.1 {
                            wglow(arr, depth, cam, c, 0.4, 1.2, WHITE, 1.2 * (1.0 - a2 / 0.1));
                        }
                        if e.i(5) == 1 {
                            star(arr, depth, cam, c, 0.7, 1.2 * (1.0 - a), 0.3, WHITE, 1.1);
                        }
                    }
                }
                // ---- PO5 echo canon
                "pec_canon" => {
                    let dur = e.f(3) * e.i(4) as f64;
                    if age < dur {
                        let (lp, _) = lip(p, k, t, me);
                        let ph = (age / e.f(3)).rem_euclid(1.0);
                        wring(arr, depth, cam, lp, 0.42, 0.1 + 0.4 * ph, 1.4, warm, 0.8 * (1.0 - ph));
                    }
                }
                "pec_note" => {
                    let (c, speed) = ([e.f(4), e.f(5)], e.f(6));
                    let r = age * speed;
                    if r < ECHO_REACH + 2.0 {
                        let fade = 1.0 - ss(ECHO_REACH - 1.0, ECHO_REACH + 2.0, r);
                        let srcs = [
                            c,
                            [2.0 * A - c[0], c[1]],
                            [c[0], 2.0 * A - c[1]],
                            [-2.0 * A - c[0], c[1]],
                            [c[0], -2.0 * A - c[1]],
                        ];
                        for (j, s) in srcs.iter().enumerate() {
                            if r < 0.3 {
                                continue;
                            }
                            let (cc, w, kk) = if j == 0 { (warm, 3.0, 0.9) } else { (ICE, 2.0, 0.65) };
                            ring_in(arr, depth, cam, *s, 0.42, r, w, cc, kk * fade);
                            ring_in(
                                arr,
                                depth,
                                cam,
                                *s,
                                0.42,
                                (r - 0.18).max(0.05),
                                1.0,
                                WHITE,
                                0.4 * kk * fade,
                            );
                        }
                    }
                }
                "pec_hit" if age < 0.2 => {
                    let q = [e.f(4), e.f(5)];
                    star(
                        arr,
                        depth,
                        cam,
                        q,
                        0.6,
                        0.4 * (1.0 - age / 0.2),
                        0.0,
                        if e.i(3) == 0 { WHITE } else { ICE },
                        0.9,
                    );
                }
                // ---- PO6 the glass statue
                "pst_note" => {
                    let (c, wind, speed) = ([e.f(3), e.f(4)], e.f(5), e.f(6));
                    if age < wind {
                        let g = age / wind;
                        let (lp, _) = lip(p, k, t, me);
                        for j in 0..6 {
                            let th = TAU * j as f64 / 6.0 + age * 3.0;
                            let q = add(lp, dirw(th), 0.6 * (1.0 - g) + 0.05);
                            star(arr, depth, cam, q, 0.45, 0.12, th, ICE, 0.5 + 0.5 * g);
                        }
                        wglow(arr, depth, cam, lp, 0.45, 0.15 + 0.25 * g, WHITE, 0.6 + 0.6 * g);
                    } else {
                        let r = (age - wind) * speed;
                        if r < 9.0 {
                            let seed = seed_of(e, 21);
                            let n = 72;
                            let pts: Vec<(W2, f64)> = (0..=n)
                                .map(|j| {
                                    let a = TAU * j as f64 / n as f64;
                                    (add(c, dirw(a), r + 0.08 * (rnd(seed, (j % n) as u64) - 0.5)), 0.3)
                                })
                                .filter(|(q, _)| q[0].abs() < A && q[1].abs() < A)
                                .collect();
                            if pts.len() > 1 {
                                for w in pts.windows(2) {
                                    if len(sub(w[0].0, w[1].0)) < 0.6 {
                                        wline(arr, depth, cam, w[0].0, w[1].0, 0.3, 2.0, ICE, 0.7 * (1.0 - r / 9.0));
                                    }
                                }
                            }
                        }
                    }
                }
                "pst_glass" => {
                    let dur = e.f(5);
                    let brk = recent(p, k, t, age + 1e-6)
                        .find(|g| g.kind == "pst_break" && g.t >= e.t)
                        .map(|g| g.t);
                    let end = brk.unwrap_or(e.t + dur);
                    if t < end {
                        let c = [e.f(3), e.f(4)];
                        let up = ss(0.0, 0.15, age);
                        prism(arr, depth, cam, c, CLEAR + 0.22, 1.4 * up, 0.3, 1.3);
                        floor_fn_glass(arr, depth, cam, c, age);
                        let sh = (age * 1.2).rem_euclid(1.0);
                        let q = add(c, dirw(0.3 + TAU * sh), CLEAR + 0.08);
                        path_light(arr, depth, cam, &[(q, 0.1), (q, 1.0 * up)], 3.0, WHITE, 0.5);
                        star(
                            arr,
                            depth,
                            cam,
                            add(c, dirw(age * 2.0), CLEAR),
                            1.0,
                            0.25,
                            age * 3.0,
                            WHITE,
                            0.8,
                        );
                    }
                }
                "pst_break" => {
                    if age < 0.6 {
                        let c = [e.f(3), e.f(4)];
                        let big = if e.i(5) == 1 { 1.0 } else { 0.6 };
                        burst(
                            arr,
                            depth,
                            cam,
                            c,
                            0.5,
                            CLEAR,
                            age,
                            0.6,
                            (28.0 * big) as u64,
                            2.6 * big,
                            seed_of(e, 31),
                        );
                        if age < 0.1 {
                            prism(
                                arr,
                                depth,
                                cam,
                                c,
                                CLEAR + 0.08 + age,
                                1.1,
                                0.3,
                                1.5 * (1.0 - age / 0.1),
                            );
                        }
                        if e.i(5) == 1 {
                            star(arr, depth, cam, c, 0.7, 1.3 * (1.0 - age / 0.6), 0.2, WHITE, 1.2);
                        }
                    }
                }
                // ---- PG4 the glass floor: the cracks, in the air just over it
                "pfl_glass" => {
                    let (c, dur, r0, r1) = ([e.f(3), e.f(4)], e.f(5), e.f(6), e.f(7));
                    let brk = recent(p, k, t, age + 1e-6)
                        .find(|g| g.kind == "pfl_break" && g.t >= e.t)
                        .map(|g| g.t);
                    let end = brk.unwrap_or(e.t + dur);
                    if t < end {
                        let g = (age / dur).min(1.0);
                        let rr = r0 + (r1 - r0) * g;
                        let seed = seed_of(e, 41);
                        // cracks running out from the middle, more and longer as the note climbs
                        let n = 9;
                        for j in 0..n {
                            let th = TAU * j as f64 / n as f64 + rnd(seed, j) * 0.5;
                            let reach = rr * ss(0.0, 1.0, g * 1.4 - 0.15 * rnd(seed, j + 20));
                            let mut pts: Vec<(W2, f64)> = vec![(c, 0.03)];
                            for s in 1..=6 {
                                let d = reach * s as f64 / 6.0;
                                let jag = 0.18 * (rnd(seed, j * 10 + s) - 0.5);
                                pts.push((add(c, dirw(th + jag), d), 0.03));
                            }
                            path_light(arr, depth, cam, &pts, 1.6, WHITE, 0.55 + 0.4 * g);
                        }
                        // rings of crack between them
                        for ri in 1..=3 {
                            let rad = rr * ri as f64 / 3.5;
                            if g * 3.0 > ri as f64 - 0.5 {
                                let pts: Vec<(W2, f64)> = (0..=36)
                                    .map(|j| {
                                        (
                                            add(
                                                c,
                                                dirw(TAU * j as f64 / 36.0),
                                                rad + 0.06 * (rnd(seed, 100 + ri * 40 + (j % 36)) - 0.5),
                                            ),
                                            0.03,
                                        )
                                    })
                                    .collect();
                                path_light(arr, depth, cam, &pts, 1.2, ICE, 0.45);
                            }
                        }
                        wring(arr, depth, cam, c, 0.04, rr, 2.2, ICE, 0.7 + 0.3 * g);
                        // the held note at its lip
                        let (lp, _) = lip(p, k, t, me);
                        let ph = (age * (10.0 + 16.0 * g)).rem_euclid(1.0);
                        wring(arr, depth, cam, lp, 0.42, 0.06 + 0.25 * ph, 1.0, ICE, 0.9 * (1.0 - ph));
                    }
                }
                "pfl_break" => {
                    if age < 0.7 {
                        let (c, rr) = ([e.f(3), e.f(4)], e.f(5));
                        let seed = seed_of(e, 43);
                        for j in 0..5 {
                            let q = add(c, dirw(rnd(seed, j) * TAU), rr * 0.6 * rnd(seed, j + 9));
                            burst(arr, depth, cam, q, 0.05, 0.0, age, 0.7, 10, 1.2, seed + j * 7);
                        }
                        if age < 0.1 {
                            wglow(arr, depth, cam, c, 0.2, rr, WHITE, 1.0 * (1.0 - age / 0.1));
                        }
                        if e.i(6) == 1 {
                            star(arr, depth, cam, c, 0.6, 1.2 * (1.0 - age / 0.7), 0.0, WHITE, 1.1);
                        }
                    }
                }
                // ---- PG5 crystal spires
                "psp_spire" => {
                    let q = [e.f(4), e.f(5)];
                    let sh = recent(p, k, t, age + 1e-6)
                        .find(|g| g.kind == "psp_shatter" && g.t >= e.t)
                        .map(|g| g.t);
                    if let Some(ts) = sh {
                        let a2 = t - ts;
                        if a2 < 0.5 {
                            burst(arr, depth, cam, q, 0.4, 0.0, a2, 0.5, 4, 1.4, seed_of(e, 51));
                        }
                    } else if age < 5.0 {
                        let h = SPIRE_H * ss(0.0, 0.08, age) * (0.8 + 0.2 * rnd(seed_of(e, 3), 1));
                        spire(arr, depth, cam, q, h, 1.0);
                        if age < 0.12 {
                            sparks(arr, depth, cam, q, 0.05, age, 0.12, 3, 2.0, seed_of(e, 5), ICE, None);
                        }
                    }
                }
                "psp_hit" if age < 0.35 => {
                    let q = [e.f(3), e.f(4)];
                    let a = age / 0.35;
                    star(arr, depth, cam, q, 0.8, 1.0 * (1.0 - a), 0.0, WHITE, 1.1);
                    wring(arr, depth, cam, q, 0.1, CLEAR + 0.6 * a, 2.0, ICE, 0.8 * (1.0 - a));
                }
                // ---- PG6 the shattered floor: a crack, growing, then lit, then gone with the floor
                "pgf_glass" => {
                    // where each blow landed: a white crush in the glass
                    let (_, _, _, tb) = shf_of(e);
                    if t < tb + 0.12 {
                        for g in recent(p, k, t, age + 1e-6).filter(|g| g.kind == "pgf_blow" && g.t >= e.t) {
                            let q = [g.f(4), g.f(5)];
                            let seed = seed_of(g, 90);
                            for c in 0..16u64 {
                                let th = TAU * (c as f64 + 0.5 * rnd(seed, c)) / 16.0;
                                let l = 0.15 + 0.22 * rnd(seed, c + 20);
                                path_light(
                                    arr,
                                    depth,
                                    cam,
                                    &[(q, 0.03), (add(q, dirw(th), l), 0.03)],
                                    1.1,
                                    WHITE,
                                    0.75,
                                );
                            }
                            wglow(arr, depth, cam, q, 0.04, 0.16, WHITE, 0.9);
                        }
                    }
                }
                // a blow on the glass: a flash, two shock rings, glass spat up out of it
                "pgf_blow" if age < 0.6 => {
                    let q = [e.f(4), e.f(5)];
                    let a = age / 0.6;
                    let seed = seed_of(e, 92);
                    if age < 0.3 {
                        let a3 = age / 0.3;
                        star(arr, depth, cam, q, 0.2, 1.7 * (1.0 - a3), 0.4, WHITE, 1.5);
                        wglow(arr, depth, cam, q, 0.2, 0.9, WHITE, 1.0 * (1.0 - a3));
                    }
                    wring(
                        arr,
                        depth,
                        cam,
                        q,
                        0.04,
                        0.2 + 2.4 * ss(0.0, 0.35, age),
                        3.0,
                        WHITE,
                        1.0 * (1.0 - a),
                    );
                    wring(
                        arr,
                        depth,
                        cam,
                        q,
                        0.04,
                        0.1 + 1.4 * ss(0.05, 0.45, age),
                        2.0,
                        ICE,
                        0.8 * (1.0 - a),
                    );
                    burst(arr, depth, cam, q, 0.05, 0.05, age, 0.6, 18, 2.2, seed);
                    sparks(arr, depth, cam, q, 0.08, age, 0.35, 16, 3.2, seed + 3, WHITE, None);
                }
                // ---- PG6 the shattered floor: a crack racing through the glass, then the light racing along it
                "pgf_path" => {
                    let Some(g) =
                        recent(p, k, t, age + 1e-6).find(|g| g.kind == "pgf_glass" && (g.t - e.t).abs() < 1e-6)
                    else {
                        continue;
                    };
                    let (beat, c0, t1, tb) = shf_of(g);
                    if t >= tb + 0.15 {
                        continue;
                    }
                    let run = g.f(7);
                    let (d0, n) = (e.f(4), e.i(5).max(2) as usize);
                    let pts: Vec<W2> = (0..n).map(|j| [e.f(6 + 2 * j), e.f(7 + 2 * j)]).collect();
                    let reach = (age / (SHF_GLAZE * beat) - d0) * run;
                    if reach <= 0.0 {
                        continue;
                    }
                    let sweep = SHF_SWEEP * beat;
                    let fr = if t >= t1 { (t - t1) / sweep } else { -1.0 };
                    let hold = ((t - (t1 + sweep)) / (SHF_HOLD * beat)).clamp(0.0, 1.0);
                    let pulse = 0.5 + 0.5 * dmath::sin(age * 48.0 + e.i(3) as f64);
                    let flare = if t >= tb { 1.0 - (t - tb) / 0.15 } else { 0.0 };
                    let pseed = seed_of(e, 95);
                    let mut done = 0.0;
                    for j in 0..n - 1 {
                        let (pa, pb) = (pts[j], pts[j + 1]);
                        let l = len(sub(pb, pa)).max(1e-6);
                        if done >= reach {
                            break;
                        }
                        let fe = ((reach - done) / l).min(1.0);
                        let pe = lerp(pa, pb, fe);
                        let nr = perp([(pb[0] - pa[0]) / l, (pb[1] - pa[1]) / l]);
                        // the crack: a white hairline with a faint ice edge beside it, the glass bending the light
                        path_light(
                            arr,
                            depth,
                            cam,
                            &[(pa, 0.03), (pe, 0.03)],
                            1.1 + 3.0 * flare,
                            WHITE,
                            0.5 + 1.0 * flare,
                        );
                        path_light(
                            arr,
                            depth,
                            cam,
                            &[(add(pa, nr, 0.03), 0.03), (add(pe, nr, 0.03), 0.03)],
                            1.0,
                            ICE,
                            0.3,
                        );
                        if fe < 1.0 {
                            // the tip of a crack still racing: a white-hot streak and spitting sparks
                            let back = lerp(pa, pb, (fe - 0.35 / l).max(0.0));
                            path_light(arr, depth, cam, &[(back, 0.04), (pe, 0.04)], 2.6, WHITE, 1.1);
                            wglow(arr, depth, cam, pe, 0.05, 0.18, WHITE, 1.0);
                            let fl = (age * 9.0).fract();
                            sparks(
                                arr,
                                depth,
                                cam,
                                pe,
                                0.05,
                                fl * 0.14,
                                0.14,
                                3,
                                1.8,
                                pseed + (age * 9.0) as u64,
                                WHITE,
                                None,
                            );
                        }
                        if fr >= 0.0 && fe >= 1.0 {
                            // the light, only inside the crack: lit where the front has passed, burning just behind it
                            let (sa, sb) = (shf_s(c0, pa), shf_s(c0, pb));
                            for piece in 0..4 {
                                let (u0, u1) = (piece as f64 / 4.0, (piece + 1) as f64 / 4.0);
                                let (s0, s1) = (sa + (sb - sa) * u0, sa + (sb - sa) * u1);
                                if s0.min(s1) > fr {
                                    continue;
                                }
                                let (mut v0, mut v1) = (u0, u1);
                                let cut = s0.max(s1) > fr;
                                if cut {
                                    let uc = u0 + (fr - s0) / (s1 - s0) * (u1 - u0);
                                    if s0 < s1 {
                                        v1 = uc;
                                    } else {
                                        v0 = uc;
                                    }
                                }
                                let (qa, qb) = (lerp(pa, pb, v0), lerp(pa, pb, v1));
                                let since = (fr - shf_s(c0, lerp(qa, qb, 0.5))) * sweep;
                                let h = (1.0 - since / (SHF_HOT * beat)).clamp(0.0, 1.0);
                                let kk = 1.0 + 1.2 * h + hold * (0.7 + 0.8 * pulse) + 1.0 * flare;
                                let cl = mix(AMBER, WHITE, flare.min(1.0));
                                path_light(
                                    arr,
                                    depth,
                                    cam,
                                    &[(qa, 0.04), (qb, 0.04)],
                                    2.2 + 3.5 * h + 2.0 * hold + 3.0 * flare,
                                    cl,
                                    kk,
                                );
                                if h > 0.4 && len(sub(qb, qa)) > 0.1 {
                                    wglow(arr, depth, cam, lerp(qa, qb, 0.5), 0.05, 0.2, AMBER, 0.35 * h);
                                }
                                if cut && fr < 1.0 {
                                    // the head of the light racing along the crack
                                    let hd = if s0 < s1 { qb } else { qa };
                                    wglow(arr, depth, cam, hd, 0.06, 0.2, WHITE, 1.0);
                                    star(arr, depth, cam, hd, 0.08, 0.22, age * 9.0 + j as f64, WHITE, 1.0);
                                    let fl = (age * 11.0 + j as f64 * 0.3).fract();
                                    sparks(
                                        arr,
                                        depth,
                                        cam,
                                        hd,
                                        0.06,
                                        fl * 0.12,
                                        0.12,
                                        2,
                                        1.6,
                                        pseed + j as u64 * 13 + (age * 11.0) as u64,
                                        AMBER,
                                        None,
                                    );
                                }
                            }
                            // as it is about to go, light spits up out of the cracks
                            let tick = (age * 14.0) as u64;
                            if hold > 0.0 && rnd(pseed, tick * 31 + j as u64) < 0.08 + 0.3 * hold {
                                let fl = (age * 14.0).fract();
                                sparks(
                                    arr,
                                    depth,
                                    cam,
                                    lerp(pa, pb, rnd(pseed, tick + 7 + j as u64)),
                                    0.05,
                                    fl * 0.07,
                                    0.07 + 0.2,
                                    3,
                                    2.6,
                                    pseed + tick + j as u64,
                                    mix(AMBER, WHITE, 0.4),
                                    None,
                                );
                            }
                        }
                        done += l;
                    }
                }
                "pgf_zap" if age < 0.3 => {
                    let (q, c) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                    let a = age / 0.3;
                    wline(
                        arr,
                        depth,
                        cam,
                        c,
                        q,
                        0.25,
                        4.0,
                        mix(AMBER, WHITE, 0.4),
                        1.4 * (1.0 - a),
                    );
                    star(arr, depth, cam, q, 0.5, 0.9 * (1.0 - a), age * 6.0, WHITE, 1.2);
                    sparks(arr, depth, cam, q, 0.2, age, 0.3, 10, 2.6, seed_of(e, 77), AMBER, None);
                }
                "pgf_break" if age < 1.5 => {
                    let seed = seed_of(e, 81);
                    // the floor's own pieces: shards from along the cracks, and between them
                    let glass = recent(p, k, t, age + 6.0)
                        .filter(|g| g.kind == "pgf_glass" && g.t <= e.t)
                        .last();
                    let mut segs: Vec<(W2, W2)> = Vec::new();
                    if let Some(g) = glass {
                        for pe in
                            recent(p, k, t, age + 6.0).filter(|x| x.kind == "pgf_path" && (x.t - g.t).abs() < 1e-6)
                        {
                            let n = pe.i(5).max(2) as usize;
                            for j in 0..n - 1 {
                                segs.push(([pe.f(6 + 2 * j), pe.f(7 + 2 * j)], [pe.f(8 + 2 * j), pe.f(9 + 2 * j)]));
                            }
                        }
                    }
                    // every shard of the floor pops up high, spins catching the light, and falls back
                    for j in 0..240u64 {
                        let q0 = if !segs.is_empty() && j % 3 != 0 {
                            let (a0, a1) = segs[(rnd(seed, j) * segs.len() as f64) as usize % segs.len()];
                            add(
                                lerp(a0, a1, rnd(seed, j + 300)),
                                dirw(rnd(seed, j + 330) * TAU),
                                0.12 * rnd(seed, j + 360),
                            )
                        } else {
                            [
                                (rnd(seed, j) * 2.0 - 1.0) * (A - 0.2),
                                (rnd(seed, j + 300) * 2.0 - 1.0) * (A - 0.2),
                            ]
                        };
                        let ag = age - 0.06 * rnd(seed, j + 600);
                        if ag < 0.0 {
                            continue;
                        }
                        let vy = 3.5 + 3.8 * rnd(seed, j + 900);
                        let y = (0.03 + vy * ag - 4.5 * ag * ag).max(0.03);
                        let q = add(
                            q0,
                            dirw(rnd(seed, j + 1200) * TAU),
                            (0.3 + 0.5 * rnd(seed, j + 1250)) * ag,
                        );
                        let spin = ag * (8.0 + 12.0 * rnd(seed, j + 1800)) + j as f64;
                        let glint = 0.6 + 0.4 * dmath::sin(spin * 2.0).abs();
                        let fade = (1.0 - (ag / 1.4).min(1.0)) * glint;
                        shard(arr, depth, cam, q, y, 0.12 + 0.18 * rnd(seed, j + 1500), spin, fade);
                        if j % 7 == 0 && dmath::sin(spin * 2.0).abs() > 0.92 {
                            star(arr, depth, cam, q, y, 0.18, spin, WHITE, 0.9 * fade);
                        }
                    }
                    // a shock ring tearing out across the floor
                    let a = (age / 0.5).min(1.0);
                    if age < 0.5 {
                        wring(
                            arr,
                            depth,
                            cam,
                            [e.f(3), e.f(4)],
                            0.05,
                            0.3 + 4.2 * ss(0.0, 1.0, a),
                            4.0,
                            WHITE,
                            1.2 * (1.0 - a),
                        );
                    }
                    if e.i(5) == 1 {
                        let q = [e.f(3), e.f(4)];
                        star(
                            arr,
                            depth,
                            cam,
                            q,
                            0.7,
                            1.8 * (1.0 - (age / 1.1).min(1.0)),
                            0.0,
                            WHITE,
                            1.3,
                        );
                        burst(arr, depth, cam, q, 0.1, CLEAR, age, 0.8, 26, 2.8, seed + 5);
                        // stunned: shards circling over its head
                        for j in 0..5 {
                            let th = age * 7.0 + TAU * j as f64 / 5.0;
                            shard(
                                arr,
                                depth,
                                cam,
                                add(q, dirw(th), CLEAR * 0.6),
                                1.15,
                                0.09,
                                age * 9.0,
                                (1.0 - age / 1.5).max(0.0),
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }

    pub(super) fn sb_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let (k, t) = (self.k, c.t.min(p.t_ko + 0.4));
        let col = p.col[k];
        let tint = col.map(|v| v / 255.0 * 1.3 + 0.35);
        let ice = ICE.map(|v| v / 255.0 * 1.5);
        let white = [1.6, 1.58, 1.55];
        for e in recent(p, k, t, 6.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "pch_hang" => {
                    let dur = e.f(5);
                    if age < dur {
                        let at = recent(p, k, t, age + 1e-6)
                            .filter(|g| g.kind == "pch_at" && g.t >= e.t)
                            .last()
                            .map_or([e.f(3), e.f(4)], |g| [g.f(3), g.f(4)]);
                        floor::target(ic, c, at[0], at[1], CHAND_R, (age / dur).min(1.0), ice);
                        floor::disc(ic, c, at[0], at[1], 0.6, ice, 0.2);
                    }
                }
                "pec_note" => {
                    let (cc, speed) = ([e.f(4), e.f(5)], e.f(6));
                    let r = age * speed;
                    if r > 0.3 && r < ECHO_REACH {
                        floor::ring(ic, c, cc[0], cc[1], r, 0.1, tint, 0.45 * (1.0 - r / ECHO_REACH));
                    }
                }
                "pfl_glass" => {
                    let (cc, dur, r0, r1) = ([e.f(3), e.f(4)], e.f(5), e.f(6), e.f(7));
                    if age < dur {
                        let g = age / dur;
                        let rr = r0 + (r1 - r0) * g;
                        // the floor glazed: a cold sheen, a bright streak sliding over it
                        let sh = (age * 0.8).rem_euclid(1.0) * 2.0 * rr - rr;
                        floor_fn(ic, c, ice, &|q| {
                            let d = len(sub(q, cc));
                            if d > rr {
                                return 0.0;
                            }
                            let streak = (1.0 - ((q[0] - cc[0]) + (q[1] - cc[1]) - sh).abs() / 0.25).max(0.0);
                            0.25 + 0.15 * g + 0.6 * streak
                        });
                    }
                }
                "pfl_break" if age < 0.6 => {
                    let (cc, rr) = ([e.f(3), e.f(4)], e.f(5));
                    if age < 0.12 {
                        floor::disc(ic, c, cc[0], cc[1], rr, white, 1.0 - age / 0.12);
                    } else {
                        floor::shade(ic, c, cc[0], cc[1], rr * 0.8, 0.6 * (1.0 - age / 0.6));
                    }
                }
                "psp_spire" => {
                    let sh = recent(p, k, t, age + 1e-6).any(|g| g.kind == "psp_shatter" && g.t >= e.t);
                    if !sh && age < 5.0 {
                        floor::disc(ic, c, e.f(4), e.f(5), 0.22, ice, 0.4);
                    }
                }
                "pst_glass" if age < e.f(5) => {
                    floor::ring(ic, c, e.f(3), e.f(4), CLEAR + 0.1, 0.06, ice, 0.6);
                }
                "pgf_glass" => {
                    let (beat, _, _, tb) = shf_of(e);
                    if t < tb {
                        // still glass: a faint cold glaze, and the floor frosted white round each blow
                        let gl = (age / (SHF_GLAZE * beat) * 3.0).min(1.0);
                        floor_fn(ic, c, ice, &|_| 0.1 * gl);
                        for (bi, f0) in SHF_BLOWS.iter().enumerate() {
                            if age >= f0 * SHF_GLAZE * beat {
                                floor::disc(ic, c, e.f(9 + 2 * bi), e.f(10 + 2 * bi), 0.4, ice, 0.55);
                            }
                        }
                    }
                }
                "pgf_break" if age < 1.2 => {
                    // a white blink as it goes, then the floor torn away under the shards
                    if age < 0.06 {
                        floor_fn(ic, c, white, &|_| 0.6 * (1.0 - age / 0.06));
                    } else {
                        floor_fn(ic, c, [-0.5, -0.5, -0.45], &|_| 0.6 * (1.0 - age / 1.2));
                    }
                }
                _ => {}
            }
        }
    }

    pub(super) fn sb_light(&self, p: &PictureCtx, l: &mut Lights, t: f64) {
        let k = self.k;
        for e in recent(p, k, t, 3.0) {
            let age = t - e.t;
            let lamp = |l: &mut Lights, q: W2, y: f64, s: f64, r: f64| {
                l.point(scene::to_world(q[0], q[1], y), [0.36 * s, 0.4 * s, 0.46 * s], r * 0.8);
            };
            match e.kind.as_str() {
                "pch_at" if age < 0.05 => lamp(l, [e.f(3), e.f(4)], CHAND_Y, 1.4, 2.4),
                "pch_fall" | "pfl_break" | "pst_break" if (0.0..0.3).contains(&(age - 0.05)) => {
                    lamp(l, [e.f(3), e.f(4)], 0.6, 2.4 * (1.0 - age / 0.35), 2.0)
                }
                "psp_hit" if age < 0.25 => lamp(l, [e.f(3), e.f(4)], 0.8, 2.0 * (1.0 - age / 0.25), 1.6),
                "pgf_break" if age < 0.4 => lamp(l, [e.f(3), e.f(4)], 1.2, 3.5 * (1.0 - age / 0.4), 5.0),
                "pgf_blow" if age < 0.25 => lamp(l, [e.f(4), e.f(5)], 0.6, 2.6 * (1.0 - age / 0.25), 2.6),
                "pgf_glass" => {
                    // the light racing through the floor lights the fighters gold as it passes them
                    let (beat, c0, t1, tb) = shf_of(e);
                    if t >= t1 && t < tb {
                        let sweep = SHF_SWEEP * beat;
                        let fr = ((t - t1) / sweep).min(1.0);
                        let hold = ((t - t1 - sweep) / (SHF_HOLD * beat)).clamp(0.0, 1.0);
                        let d = [-c0[0] / len(c0), -c0[1] / len(c0)];
                        let at = add(c0, d, fr * 2.0 * len(c0));
                        let side = perp(d);
                        for o in [-1.6, 0.0, 1.6] {
                            let q = add(at, side, o);
                            if q[0].abs() < A && q[1].abs() < A {
                                l.point(
                                    scene::to_world(q[0], q[1], 0.3),
                                    [0.55 * (1.0 + hold), 0.38 * (1.0 + hold), 0.08],
                                    2.2,
                                );
                            }
                        }
                    }
                }
                "pgf_zap" if age < 0.15 => lamp(l, [e.f(3), e.f(4)], 0.4, 1.4 * (1.0 - age / 0.15), 1.4),
                _ => {}
            }
        }
    }

    pub(super) fn sb_glows(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let scr = |q: W2, y: f64| f.cam.wp(&[scene::to_world(q[0].clamp(-A, A), q[1].clamp(-A, A), y)])[0];
        for e in recent(p, k, t, 3.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "pch_fall" | "pfl_break" | "pst_break" if (0.0..0.3).contains(&(age - 0.08)) => {
                    let s = scr([e.f(3), e.f(4)], 0.5);
                    fr.glow(s.0, s.1, 50.0, mix(ICE, WHITE, 0.5), 0.9 * (1.0 - age / 0.4));
                }
                "pgf_break" if age < 0.4 => {
                    let s = scr([0.0, 0.0], 0.3);
                    fr.glow(s.0, s.1, 220.0, mix(ICE, WHITE, 0.6), 0.6 * (1.0 - age / 0.4));
                    let s = scr([e.f(3), e.f(4)], 0.5);
                    fr.glow(s.0, s.1, 80.0, WHITE, 1.0 * (1.0 - age / 0.4));
                }
                "pgf_blow" if age < 0.3 => {
                    let s = scr([e.f(4), e.f(5)], 0.2);
                    fr.glow(s.0, s.1, 60.0, WHITE, 0.7 * (1.0 - age / 0.3));
                }
                "pgf_zap" if age < 0.15 => {
                    let s = scr([e.f(3), e.f(4)], 0.4);
                    fr.glow(s.0, s.1, 24.0, WHITE, 0.55 * (1.0 - age / 0.15));
                }
                "pch_at" if age < 0.05 => {
                    let s = scr([e.f(3), e.f(4)], CHAND_Y);
                    fr.glow(s.0, s.1, 30.0, ICE, 0.45);
                }
                "pk_cut" | "pb_peck" | "psp_hit" if age < 0.2 => {
                    let i = if e.kind == "psp_hit" { 3 } else { 4 };
                    let s = scr([e.f(i), e.f(i + 1)], 0.6);
                    fr.glow(s.0, s.1, 26.0, WHITE, 0.6 * (1.0 - age / 0.2));
                }
                _ => {}
            }
        }
    }

    pub(super) fn sb_rope_events(&self, p: &PictureCtx) -> Vec<RopeEv> {
        let mut out = Vec::new();
        for e in p.rec.events.iter().filter(|e| e.who() == Some(self.k)) {
            if e.kind == "pgf_blow" || e.kind == "pgf_break" {
                // a blow, and the floor going, shake all four ropes
                let big = e.kind == "pgf_break";
                let q = if big { [e.f(3), e.f(4)] } else { [e.f(4), e.f(5)] };
                for (sd, at) in [(1usize, [A, q[1]]), (3, [-A, q[1]]), (0, [q[0], A]), (2, [q[0], -A])] {
                    out.push(RopeEv {
                        t: e.t + len(sub(at, q)) / 12.0,
                        side: sd,
                        x: at[0],
                        z: at[1],
                        spd: if big { 3.4 } else { 1.6 },
                    });
                }
            }
            if e.kind == "pec_note" {
                let (c, speed) = ([e.f(4), e.f(5)], e.f(6));
                for (s, q) in [(1usize, [A, c[1]]), (3, [-A, c[1]]), (0, [c[0], A]), (2, [c[0], -A])] {
                    out.push(RopeEv {
                        t: e.t + len(sub(q, c)) / speed,
                        side: s,
                        x: q[0],
                        z: q[1],
                        spd: 2.2,
                    });
                }
            }
        }
        out
    }
}
