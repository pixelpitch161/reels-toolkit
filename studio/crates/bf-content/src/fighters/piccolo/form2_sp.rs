//! The PICCOLO's second form in the picture, its three specials (`bf_sim::brain::piccolo::specials`). Same light as
//! the bank shot: white light with the fighter's glow, ice for its highest notes, clear ice with white edges for glass.
//!
//! - TRILL, birdsong: six small birds of light, wings beating, circling the enemy and diving at it in turn.
//! - OVER THE BAND, the echo canon: a ring of sound for each note, and each rope sending it back as a ring of its own.
//! - GLASS SHATTER, the shattered floor: three blows crack the floor like a pane of glass (straight spokes, rings
//!   between them, cracks stopping where they meet, until no open spot is left), each blow with a flash, shock rings
//!   and a shake; white-hot tips race along the cracks; gold light runs corner to corner through the cracks alone;
//!   the glass shudders and spits light; then the whole floor breaks and its shards pop up.

use super::*;

/// The engine's numbers (`bf_sim::brain::piccolo::specials`).
const BIRD_R: f64 = 1.45;
const ECHO_REACH: f64 = 6.0;
const SHF_GLAZE: f64 = 1.5;
const SHF_SWEEP: f64 = 1.0;
const SHF_HOLD: f64 = 0.5;
const SHF_HOT: f64 = 0.35;
const SHF_BLOWS: [f64; 3] = [0.0, 0.2, 0.35];
/// The light running through the cracks: gold (no blue, so it reads gold on the violet floor), white only at its head.
const AMBER: V3 = [255.0, 196.0, 0.0];

/// A ring of light round `c` clipped to the ring.
fn ring_in(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, c: W2, y: f64, r: f64, w: f64, col: V3, k: f64) {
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
fn shard(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, q: W2, y: f64, size: f64, rot: f64, k: f64) {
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
fn lip(p: &PictureCtx, k: usize, t: f64, me: W2) -> (W2, W2) {
    let th = last(p, k, "pc_pose", t, 0.1).map_or(0.0, |e| e.f(3));
    let u = dirw(th);
    (add(me, u, CLEAR), u)
}

/// The shattered floor's timing from its `pgf_glass` event: the beat, the corner, when the light starts, when it
/// breaks.
fn shf_of(e: &Event) -> (f64, W2, f64, f64) {
    let beat = e.f(3);
    let t1 = e.t + SHF_GLAZE * beat;
    (beat, [e.f(4), e.f(5)], t1, t1 + (SHF_SWEEP + SHF_HOLD) * beat)
}

/// Smoothstep on 0-1.
fn smooth01(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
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
    pub(super) fn sp_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let (k, t) = (self.k, f.t.min(p.t_ko + 0.4));
        let cam = f.cam;
        let col = p.col[k];
        let me = f.fs[k].p;
        let foe = f.fs[1 - k].p;
        let warm = mix(col, WHITE, 0.3);
        for e in recent(p, k, t, 6.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                // ---- TRILL, birdsong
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
                // ---- OVER THE BAND, the echo canon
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
                // ---- GLASS SHATTER, the shattered floor: a crack, growing, then lit, then gone with the floor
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
                // ---- GLASS SHATTER, the shattered floor: a crack racing through the glass, then the light racing
                // along it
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

    pub(super) fn sp_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let (k, t) = (self.k, c.t.min(p.t_ko + 0.4));
        let col = p.col[k];
        let tint = col.map(|v| v / 255.0 * 1.3 + 0.35);
        let ice = ICE.map(|v| v / 255.0 * 1.5);
        let white = [1.6, 1.58, 1.55];
        for e in recent(p, k, t, 6.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "pec_note" => {
                    let (cc, speed) = ([e.f(4), e.f(5)], e.f(6));
                    let r = age * speed;
                    if r > 0.3 && r < ECHO_REACH {
                        floor::ring(ic, c, cc[0], cc[1], r, 0.1, tint, 0.45 * (1.0 - r / ECHO_REACH));
                    }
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

    /// GLASS SHATTER in a venue: the ring floor itself turns to glass (the violet glass of the original canvas,
    /// which the cracks' gold and the ice glaze were made for) as the glaze comes on, stays glass until the break
    /// and goes back to the venue's floor while the torn-away floor is dark. The original arena's canvas is that
    /// glass already, so it is never touched there.
    pub(super) fn sp_albedo(&self, p: &PictureCtx, alb: &mut [V3], c: &CanvasCtx<'_>) {
        if p.venue.is_none() {
            return;
        }
        let (k, t) = (self.k, c.t.min(p.t_ko + 0.4));
        let mut g: f64 = 0.0;
        for e in recent(p, k, t, 6.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "pgf_glass" => {
                    let (beat, _, _, tb) = shf_of(e);
                    if t < tb {
                        g = g.max((age / (SHF_GLAZE * beat) * 3.0).min(1.0));
                    }
                }
                "pgf_break" if age < 1.2 => g = g.max(1.0 - smooth01(age / 1.2)),
                _ => {}
            }
        }
        if g <= 0.0 {
            return;
        }
        for (j, a) in alb.iter_mut().enumerate() {
            let m = c.sxp[j].abs().max(c.szp[j].abs());
            // the ring floor, out to the ropes, in pixel steps of a quarter
            let w = (((A + 0.06 - m) / 0.12).clamp(0.0, 1.0) * 4.0).round() / 4.0 * g;
            if w > 0.0 {
                let glass = scene::canvas_albedo(c.sxp[j], c.szp[j]);
                for ch in 0..3 {
                    a[ch] += (glass[ch] - a[ch]) * w;
                }
            }
        }
    }

    pub(super) fn sp_light(&self, p: &PictureCtx, l: &mut Lights, t: f64) {
        let k = self.k;
        for e in recent(p, k, t, 3.0) {
            let age = t - e.t;
            let lamp = |l: &mut Lights, q: W2, y: f64, s: f64, r: f64| {
                l.point(scene::to_world(q[0], q[1], y), [0.36 * s, 0.4 * s, 0.46 * s], r * 0.8);
            };
            match e.kind.as_str() {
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

    pub(super) fn sp_glows(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let scr = |q: W2, y: f64| f.cam.wp(&[scene::to_world(q[0].clamp(-A, A), q[1].clamp(-A, A), y)])[0];
        for e in recent(p, k, t, 3.0) {
            let age = t - e.t;
            match e.kind.as_str() {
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
                "pb_peck" if age < 0.2 => {
                    let i = 4;
                    let s = scr([e.f(i), e.f(i + 1)], 0.6);
                    fr.glow(s.0, s.1, 26.0, WHITE, 0.6 * (1.0 - age / 0.2));
                }
                _ => {}
            }
        }
    }

    pub(super) fn sp_rope_events(&self, p: &PictureCtx) -> Vec<RopeEv> {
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
