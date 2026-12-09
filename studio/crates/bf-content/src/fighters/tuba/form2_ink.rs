//! The reworked TUBA in the bold picture, second half (see `form2.rs`): what stands in the ring (the shout's
//! arches, the meteor's hoops, the boom's rings, the portcullis) and the crisp marks over the graded picture, with
//! its sparks, its flares and the air's shimmer.

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::px::{self, Surface};
use bf_picture::camera::{Cam, V3};
use bf_picture::fx::Emit;
use bf_picture::look::{DrawnBall, FrameCtx, Fx, Payload, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::effects::up;
use bf_picture::scene::{self, R_BALL as R};

use super::bold::{mix, screen_right};
use super::form2::{CONE_HALF, HOT, adiff, recent};
use super::{BRASS, BRASS_HI, TubaLook, ring_pts, sub, unit};

/// Smoke, stone and iron.
const STONE: [V3; 2] = [[98.0, 92.0, 134.0], [150.0, 142.0, 188.0]];
const IRON: V3 = [74.0, 66.0, 92.0];

/// A ring-frame point with its height: `[x, z, y]`.
type P3 = [f64; 3];

fn world(q: P3) -> V3 {
    scene::to_world(q[0], q[1], q[2])
}

/// One painter item of the reworked tuba.
pub(super) enum VItem {
    /// An upright hoop: centre, the way it faces, radius, colour, width.
    Hoop(P3, [f64; 2], f64, V3, u32),
    /// A flat hoop round a point, at its height: centre, radius, colour, width.
    Flat(P3, f64, V3, u32),
    /// An arch of sound standing on the floor: its foot's middle, the way it travels, radius, colour, width.
    Arch([f64; 2], [f64; 2], f64, V3, u32),
    /// A bar of the portcullis: where, the level direction across the screen, how high off the floor, its height,
    /// colour, and whether a chain holds it.
    Bar([f64; 2], [f64; 2], f64, f64, V3, bool),
}

/// A white (or any colour of) flash over the whole picture.
fn flash(img: &mut Pic, col: V3, a: f64) {
    if a <= 0.0 {
        return;
    }
    let (w, h) = Surface::size(img);
    for y in 0..h {
        for x in 0..w {
            Surface::add(img, x as i32, y as i32, col, a);
        }
    }
}

/// A small tumbling tile.
fn tile(img: &mut Pic, c: (f64, f64), s: f64, rot: f64, col: V3, a: f64) {
    let pts: Vec<(f64, f64)> = (0..4)
        .map(|i| {
            let an = rot + f64::from(i) * dmath::PI / 2.0;
            (
                c.0 + dmath::cos(an) * s,
                c.1 + dmath::sin(an) * s * (0.45 + 0.4 * dmath::cos(rot * 0.7).abs()),
            )
        })
        .collect();
    px::ink_poly(img, &pts, col, a);
}

/// A star with a hot middle.
fn hot_star(img: &mut Pic, c: (f64, f64), r: f64, n: usize, rot: f64, col: V3, a: f64) {
    px::star(img, c, r, r * 0.3, n, rot, col, a);
    px::star(img, c, r * 0.55, r * 0.2, n, rot + 0.3, HOT, a);
}

impl TubaLook {
    /// What the reworked tuba stands in the ring.
    pub(super) fn form2_items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut out: Vec<(f64, Payload)> = Vec::new();
        if !f.in_fight || f.t >= p.t_ko {
            return out;
        }
        let k = self.k;
        let t = f.t;
        let col = p.col[k];
        let depth = |x: f64, z: f64| f.cam.depth(&[scene::to_world(x, z, 0.3)])[0];
        let mut push = |x: f64, z: f64, item: VItem| out.push((depth(x, z), Box::new(item) as Payload));
        // the gust
        for (_, e) in recent(p, k, t, 1.0) {
            if e.kind != "fx_arc" || e.i(10) != 0 {
                continue;
            }
            let at = [e.f(3), e.f(4)];
            let d = unit(e.f(5));
            let (r0, r1) = (e.f(7), e.f(8));
            let age = t - e.t;
            // the shout: arches of sound stand up off the floor and march out
            for j in 0..4 {
                let w = age / 0.5 - 0.13 * f64::from(j);
                if (0.0..1.0).contains(&w) {
                    let far = r0 + (r1 - r0) * bold::ease_out(w);
                    let c = [at[0] + d[0] * far, at[1] + d[1] * far];
                    let width = if w < 0.5 { 4 } else { 3 };
                    push(
                        c[0],
                        c[1],
                        VItem::Arch(c, d, 0.45 + 0.95 * w, mix(BRASS_HI, BRASS, w), width),
                    );
                }
            }
        }
        // the meteor's rampage leaves hoops of broken air behind it
        for ch in self.charges(p, t, 1.0) {
            for j in 0..5 {
                let tj = ch.e.t + 0.03 + 0.06 * f64::from(j);
                if tj > t.min(ch.t_end) {
                    break;
                }
                let w = (t - tj) / 0.42;
                if w < 1.0 {
                    let at = p.run.p(p.sim_i(tj), k);
                    let width = if w < 0.6 { 4 } else { 1 };
                    push(
                        at[0],
                        at[1],
                        VItem::Hoop(
                            [at[0], at[1], R],
                            ch.dir,
                            0.6 + 0.9 * bold::ease_out(w),
                            mix(HOT, bold::GOLD, w),
                            width,
                        ),
                    );
                }
            }
        }
        // the boom's low note comes down from the tuba as rings
        if let Some((e, _)) = self.flopping(p, t) {
            let st = &f.fs[k];
            if st.lift > 0.4 {
                for j in 0..4 {
                    let ph = (t * 2.4 + f64::from(j) / 4.0).rem_euclid(1.0);
                    let y = (st.lift * (1.0 - ph)).max(0.06);
                    let r = 0.45 + (e.f(8) - 0.45) * ph;
                    push(
                        st.p[0],
                        st.p[1],
                        VItem::Flat([st.p[0], st.p[1], y], r, bold::pale(col), if ph > 0.6 { 3 } else { 1 }),
                    );
                }
            }
        }
        // the pen
        if let Some((e, end)) = self.pen_at(p, t) {
            let (cx, cz, rad, half) = (e.f(3), e.f(4), e.f(5), e.f(7));
            let age = t - e.t;
            let me = f.fs[k].p;
            let gap = dmath::atan2(me[1] - cz, me[0] - cx);
            let fresh = self.oom_at(t).is_some_and(|o| o.t0 >= e.t - 1e-6);
            let open = self.inhaling(t).filter(|_| fresh).map_or(0.0, |(_, kk)| kk);
            let right = screen_right(f.cam, cx, cz);
            let clang = bold::since(p, k, &["clang"], t, 0.4).filter(|(_, q)| q.t > e.t + 0.05);
            let clang_a = clang.map(|(ago, q)| (ago, dmath::atan2(q.f(4) - cz, q.f(3) - cx)));
            let gone = end.map_or(0.0, |d| (d / 0.3).clamp(0.0, 1.0));
            // a portcullis: spiked bars drop in on chains, bounce and bite
            let n = 18;
            for j in 0..n {
                let a = gap + dmath::TAU * (f64::from(j) + 0.5) / f64::from(n);
                let door = if adiff(a, gap).abs() < half { open } else { 0.0 };
                let fall = bold::ease_in(((age - 0.008 * f64::from(j)) / 0.2).clamp(0.0, 1.0));
                let land = age - 0.2 - 0.008 * f64::from(j);
                let bounce = if (0.0..0.14).contains(&land) {
                    0.1 * dmath::sin(dmath::PI * land / 0.14)
                } else {
                    0.0
                };
                let y0 = 3.4 * (1.0 - fall) + bounce + 1.05 * door + 3.6 * bold::ease_in(gone);
                // a bump runs round the bars as a flash
                let ring = clang_a.map_or(0.0, |(ago, ca)| {
                    let front = ago * 14.0;
                    let off = adiff(a, ca).abs();
                    (1.0 - (off - front).abs() / 0.5).max(0.0) * (1.0 - ago / 0.4)
                });
                let at = [cx + dmath::cos(a) * rad, cz + dmath::sin(a) * rad];
                let c_ = mix(mix(BRASS, IRON, 0.72), bold::WHITE, ring);
                push(at[0], at[1], VItem::Bar(at, right, y0, 1.7, c_, j % 2 == 0));
            }
        }
        out
    }

    /// Draws one of the reworked tuba's painter items; `false` when the payload is not one.
    pub(super) fn form2_draw(&self, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) -> bool {
        let cam = f.cam;
        let Some(item) = payload.downcast_ref::<VItem>() else {
            return false;
        };
        match *item {
            VItem::Hoop(c, d, r, col, w) => {
                let mut ring = ring_pts(world(c), scene::to_world(d[0], d[1], 0.0), r, 22);
                ring.push(ring[0]);
                if w >= 3 {
                    bold::thick_line(fr, cam, &ring, col, w);
                } else {
                    fr.line(cam, &ring, col, 2);
                }
            }
            VItem::Flat(c, r, col, w) => {
                let ring: Vec<V3> = (0..=24)
                    .map(|i| {
                        let a = dmath::TAU * f64::from(i) / 24.0;
                        scene::to_world(c[0] + dmath::cos(a) * r, c[1] + dmath::sin(a) * r, c[2])
                    })
                    .collect();
                if w >= 3 {
                    bold::thick_line(fr, cam, &ring, col, w);
                } else {
                    fr.line(cam, &ring, col, 2);
                }
            }
            VItem::Arch(c, d, r, col, w) => {
                let n = [-d[1], d[0]];
                let arch = |rr: f64| -> Vec<V3> {
                    (0..=14)
                        .map(|i| {
                            let a = dmath::PI * f64::from(i) / 14.0;
                            let s = dmath::cos(a) * rr;
                            scene::to_world(c[0] + n[0] * s, c[1] + n[1] * s, 0.04 + dmath::sin(a) * rr * 1.15)
                        })
                        .collect()
                };
                bold::thick_line(fr, cam, &arch(r), col, w);
                fr.line(cam, &arch(r * 0.78), bold::pale(col), 1);
            }
            VItem::Bar(c, right, y0, h, col, chain) => {
                let hw = 0.19;
                let at = |s: f64, v: f64| {
                    scene::to_world(c[0] + right[0] * hw * s, c[1] + right[1] * hw * s, y0 + 0.02 + h * v)
                };
                if chain {
                    // the chain it hangs on, link by link
                    for i in 0..9 {
                        let (ya, yb) = (y0 + h + 0.3 * f64::from(i), y0 + h + 0.3 * f64::from(i) + 0.2);
                        let (a, b) = (scene::to_world(c[0], c[1], ya), scene::to_world(c[0], c[1], yb));
                        fr.line(cam, &[a, b], [150.0, 146.0, 164.0], 2);
                    }
                }
                bold::outlined_poly(
                    fr,
                    cam,
                    &[at(-1.0, 0.28), at(0.0, 0.0), at(1.0, 0.28), at(1.0, 1.0), at(-1.0, 1.0)],
                    col,
                );
                for v in [0.42, 0.82] {
                    fr.line(cam, &[at(-1.0, v), at(1.0, v)], bold::deep(col), 2);
                    bold::matte_blob(fr, cam, at(0.0, v), 0.045, BRASS_HI);
                }
                fr.line(cam, &[at(-0.55, 0.3), at(-0.55, 0.95)], bold::pale(col), 1);
            }
        }
        true
    }

    /// The reworked tuba's crisp marks over the graded picture.
    pub(super) fn form2_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let k = self.k;
        let o = 1 - k;
        let (cam, t) = (f.cam, f.t);
        let st = &f.fs[k];
        let col = p.col[k];
        let pale = bold::pale(col);
        let beat = p.show.grid.beat;
        let me = drawn.iter().find(|d| d.k == k);
        let foe = drawn.iter().find(|d| d.k == o);
        let at = |x: f64, z: f64, y: f64| bold::at(cam, x, z, y);
        // ---- the belly flop lands, and every clang of brass
        for (_, e) in recent(p, k, t, 2.0 * beat + 0.5) {
            let age = t - e.t;
            match e.kind.as_str() {
                "flop" => {
                    let c = at(e.f(3), e.f(4), 0.1);
                    if age < 0.55 {
                        px::chips(img, c, age, 0.55, 22, 110.0, (e.t * 977.0) as u64, pale);
                        let u = age / 0.55;
                        if u < 0.35 {
                            let v = u / 0.35;
                            let out = bold::ease_out(v);
                            px::star(
                                img,
                                c,
                                1.6 * (14.0 + 34.0 * out),
                                1.6 * (5.0 + 10.0 * out),
                                8,
                                0.2,
                                bold::WHITE,
                                1.0 - v,
                            );
                        }
                    }
                    if let (true, Some(d)) = (age < 2.0 * beat, me) {
                        // winded: three little stars go round its head until it has its breath back
                        let fade = (1.0 - age / (2.0 * beat)).clamp(0.0, 1.0).sqrt();
                        for j in 0..3 {
                            let a = t * 6.0 + dmath::TAU * f64::from(j) / 3.0;
                            let c = (
                                d.s.0 + dmath::cos(a) * d.rp * 0.9,
                                d.s.1 - d.rp * 1.25 + dmath::sin(a) * d.rp * 0.25,
                            );
                            px::star(img, c, 7.0, 3.0, 5, a, bold::GOLD, fade);
                        }
                    }
                }
                "clang" if age < 0.25 => {
                    let u = age / 0.25;
                    let c = at(e.f(3), e.f(4), R);
                    let out = bold::ease_out(u);
                    px::star(
                        img,
                        c,
                        10.0 + 26.0 * out,
                        4.0 + 8.0 * out,
                        6,
                        u * 0.5,
                        bold::GOLD,
                        1.0 - u,
                    );
                    px::ring(img, c, 12.0 + 40.0 * out, 2.5 * (1.0 - u) + 0.5, bold::WHITE, 1.0 - u);
                }
                _ => {}
            }
        }
        // ---- the heavyweight shrugs a hit off: a clank on its rim
        if let (Some((age, _)), Some(d), Some(fo)) = (bold::since(p, k, &["shrug"], t, 0.2), me, foe) {
            let u = age / 0.2;
            let a0 = dmath::atan2(fo.s.1 - d.s.1, fo.s.0 - d.s.0);
            px::ink_arc(img, d.s, d.rp + 3.0, 3.0, a0 - 0.55, a0 + 0.55, bold::GOLD, 1.0 - u);
            px::ink_arc(
                img,
                d.s,
                d.rp + 7.0 + 9.0 * u,
                2.0,
                a0 - 0.4,
                a0 + 0.4,
                bold::WHITE,
                1.0 - u,
            );
            let rim = (d.s.0 + dmath::cos(a0) * d.rp, d.s.1 + dmath::sin(a0) * d.rp);
            px::chips(img, rim, age, 0.2, 5, 20.0, (t * 31.0) as u64, bold::GOLD);
        }
        // ---- the swallow
        self.ink_swallow(p, img, f, me, foe);
        // ---- the gust
        if let Some((age, e)) = bold::since(p, k, &["gust"], t, 0.95) {
            let (_, _, m) = self.bold_mouth(p, e.t);
            let ms = at(m[0], m[1], R);
            if age < 0.24 {
                let u = age / 0.24;
                let e_ = bold::ease_out(u);
                hot_star(img, ms, 14.0 + 38.0 * e_, 8, 0.2, bold::GOLD, 1.0 - u);
            }
            if let (Some((ago, _)), Some(d)) = (bold::since(p, k, &["hit:gust"], t, 0.25), foe) {
                let u = ago / 0.25;
                px::ink_ring(
                    img,
                    d.s,
                    d.rp + 4.0 + 22.0 * bold::ease_out(u),
                    3.0 * (1.0 - u) + 0.6,
                    bold::WHITE,
                    1.0 - u,
                );
            }
        }
        // ---- the rampage
        self.ink_rampage(p, img, f, me);
        // ---- the pen
        if let Some((e, end)) = self.pen_at(p, t)
            && end.is_none()
        {
            let (cx, cz, rad) = (e.f(3), e.f(4), e.f(5));
            let age = t - e.t;
            // dust jumps where the bars land
            let land = age - 0.2;
            if (0.0..0.4).contains(&land) {
                for j in 0..7u64 {
                    let a = dmath::TAU * j as f64 / 7.0 + 0.3;
                    let c = at(cx + dmath::cos(a) * rad, cz + dmath::sin(a) * rad, 0.05);
                    px::chips(img, c, land, 0.4, 5, 22.0, 71 + j, [206.0, 198.0, 190.0]);
                }
            }
        }
        // ---- the belly flop
        if let Some((e, _)) = self.flopping(p, t) {
            let locked = t > e.t + e.f(3) - 0.5 * beat;
            let s0 = at(st.p[0], st.p[1], 0.05);
            let rpx = bold::px_per_unit(cam, st.p[0], st.p[1], 0.0) * e.f(8);
            if locked {
                px::ink_ring(img, s0, rpx * 0.5, 2.0, pale, 0.5 + 0.5 * dmath::sin(t * 40.0).abs());
            }
        }
        if let Some((age, e)) = bold::since(p, k, &["flop"], t, 1.4) {
            let c0 = at(e.f(3), e.f(4), 0.1);
            let seed = (e.t * 977.0) as u64;
            for lag in [0.0, 0.12, 0.24] {
                let w = age / 0.6 - lag;
                if (0.0..1.0).contains(&w) {
                    px::ink_ring(
                        img,
                        c0,
                        16.0 + 150.0 * bold::ease_out(w),
                        4.0 * (1.0 - w) + 0.6,
                        pale,
                        1.0 - w,
                    );
                }
            }
            // dust shaken out of the roof
            let (w_, h_) = Surface::size(img);
            let u = age / 1.4;
            for j in 0..40u64 {
                let x = px::rnd(seed, j) * w_ as f64;
                let y = (px::rnd(seed, j + 50) * h_ as f64 * 0.8 + age * (150.0 + 110.0 * px::rnd(seed, j + 90)))
                    % h_ as f64;
                px::line(img, (x, y), (x, y + 5.0), 1.0, [214.0, 210.0, 232.0], 0.7 * (1.0 - u));
            }
        }
    }

    /// The swallow's crisp marks.
    fn ink_swallow(
        &self,
        p: &PictureCtx,
        img: &mut Pic,
        f: &FrameCtx<'_>,
        me: Option<&DrawnBall>,
        foe: Option<&DrawnBall>,
    ) {
        let k = self.k;
        let o = 1 - k;
        let (cam, t) = (f.cam, f.t);
        let st = &f.fs[k];
        let pale = bold::pale(p.col[k]);
        let at = |x: f64, z: f64, y: f64| bold::at(cam, x, z, y);
        if let Some((reach, kk)) = self.inhaling(t)
            && st.vis
        {
            self.ink_cone(img, f, reach, kk);
        }
        // while it carries the enemy
        if let (Some(_), Some(d)) = (self.ride(t, 0.0), me) {
            // fit to burst: the strain shows round it
            for j in 0..10 {
                let a = dmath::TAU * f64::from(j) / 10.0 + 0.2 * dmath::sin(t * 31.0);
                let (r0, r1) = (d.rp + 4.0, d.rp + 8.0 + 4.0 * dmath::sin(t * 40.0 + f64::from(j)).abs());
                px::ink_line(
                    img,
                    (d.s.0 + dmath::cos(a) * r0, d.s.1 + dmath::sin(a) * r0),
                    (d.s.0 + dmath::cos(a) * r1, d.s.1 + dmath::sin(a) * r1),
                    2.0,
                    bold::WHITE,
                    0.9,
                );
            }
        }
        // the spit: the enemy flies as a cannonball and meets the rope
        if let Some((_, q)) = bold::since(p, k, &["pah"], t, 1.9).filter(|(_, q)| q.i(3) == 1) {
            let (t_hit, end) = self.cannon_of(p, q.t);
            let se = at(end[0], end[1], R);
            let since = t - t_hit;
            let seed = (q.t * 977.0) as u64;
            // in flight
            if let (true, Some(d)) = (since < 0.0, foe) {
                let prev = p.run.p(p.sim_i((t - 0.05).max(q.t)), o);
                let ps = at(prev[0], prev[1], R);
                let (dx, dy) = (d.s.0 - ps.0, d.s.1 - ps.1);
                let len = dmath::hypot(dx, dy).max(1e-6);
                let (ux, uy) = (dx / len, dy / len);
                // the air it was fired through still turns behind it
                let pts: Vec<(f64, f64)> = (0..=14)
                    .map(|i| {
                        let w = f64::from(i) / 14.0;
                        let s = dmath::sin(w * 11.0 - t * 40.0) * (4.0 + 12.0 * w);
                        (
                            d.s.0 - ux * (d.rp + 64.0 * w) - uy * s,
                            d.s.1 - uy * (d.rp + 64.0 * w) + ux * s,
                        )
                    })
                    .collect();
                px::ink_polyline(img, &pts, 2.0, bold::WHITE, 0.9);
                px::ink_ring(img, d.s, d.rp + 5.0, 2.0, bold::WHITE, 0.8);
            }
            if (0.0..0.28).contains(&since) {
                let u = since / 0.28;
                px::star(
                    img,
                    se,
                    20.0 + 62.0 * bold::ease_out(u),
                    7.0 + 14.0 * bold::ease_out(u),
                    12,
                    0.1,
                    bold::WHITE,
                    1.0 - u,
                );
            }
            px::chips(img, se, since, 0.55, 26, 96.0, seed, pale);
            px::chips(img, se, since, 0.4, 14, 60.0, seed + 5, bold::WHITE);
        }
    }

    /// The breath kept inside its cone: what flies down it, over the picture.
    fn ink_cone(&self, img: &mut Pic, f: &FrameCtx<'_>, reach: f64, kk: f64) {
        let (cam, t) = (f.cam, f.t);
        let st = &f.fs[self.k];
        let far = R * 2.0 + reach;
        let at = |x: f64, z: f64, y: f64| bold::at(cam, x, z, y);
        // a point of the cone: `u` from the bell (0) to its far end (1), `w` across it (-1 to 1), at height `y`
        let pt = |u: f64, w: f64, y: f64| {
            let d = R + u * (far - R);
            let a = st.th + w * CONE_HALF;
            at(st.p[0] + dmath::cos(a) * d, st.p[1] + dmath::sin(a) * d, y)
        };
        // streaks leave the far end slowly and are going flat out at the bell
        for j in 0..18u64 {
            let ph = (t * 1.5 + px::rnd(j, 3)).rem_euclid(1.0);
            let w = ((j % 9) as f64 + 0.5) / 9.0 * 2.0 - 1.0;
            let (u0, u1) = (1.0 - ph * ph, 1.0 - (ph - 0.1).max(0.0) * (ph - 0.1).max(0.0));
            let y = |u: f64| 0.06 + R * 0.9 * (1.0 - u) * (1.0 - u);
            let alpha = kk * (ph * 6.0).min(1.0);
            px::ink_line(
                img,
                pt(u0, w * 0.96, y(u0)),
                pt(u1, w * 0.96, y(u1)),
                2.0,
                bold::WHITE,
                alpha,
            );
        }
        for j in 0..10u64 {
            let ph = (t * 1.2 + px::rnd(j, 41)).rem_euclid(1.0);
            let u = 1.0 - ph * ph;
            let c = pt(
                u,
                (px::rnd(j, 43) * 2.0 - 1.0) * 0.85,
                R * (0.3 + px::rnd(j, 47)) * (0.4 + 0.6 * u),
            );
            tile(
                img,
                c,
                2.0 + 2.5 * px::rnd(j, 13),
                t * 14.0 + j as f64,
                [bold::WHITE, STONE[1]][(j % 2) as usize],
                kk * (ph * 5.0).min(1.0),
            );
        }
    }

    /// The rampage's crisp marks.
    fn ink_rampage(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, me: Option<&DrawnBall>) {
        let k = self.k;
        let (cam, t) = (f.cam, f.t);
        let at = |x: f64, z: f64, y: f64| bold::at(cam, x, z, y);
        if let (Some(u), Some(d)) = (self.winding(p, t), me) {
            // light falls into it
            for j in 0..12u64 {
                let ph = (t * 2.8 + px::rnd(j, 3)).rem_euclid(1.0);
                let a = dmath::TAU * px::rnd(j, 9);
                let rr = d.rp + 44.0 * (1.0 - ph);
                px::glint(
                    img,
                    (d.s.0 + dmath::cos(a) * rr, d.s.1 + dmath::sin(a) * rr * 0.8),
                    3.0 + 3.0 * ph,
                    bold::GOLD,
                    u * ph,
                );
            }
            px::ink_ring(img, d.s, d.rp + 3.0, 2.5, HOT, u);
        }
        for ch in self.charges(p, t, 1.3) {
            let live = t < ch.t_end;
            let since = (t - ch.t_end).max(0.0);
            let hit_at = ch.hit.filter(|_| !live).map(|h| at(h.f(5), h.f(6), R));
            // a ribbon of gold behind it
            if since < 0.25 {
                let fade = 1.0 - since / 0.25;
                let t_now = t.min(ch.t_end);
                let pts: Vec<(f64, f64)> = (0..=14)
                    .map(|j| {
                        let q = p.run.p(p.sim_i((t_now - 0.03 * f64::from(j)).max(ch.e.t)), k);
                        at(q[0], q[1], R)
                    })
                    .collect();
                for (j, w) in pts.windows(2).enumerate() {
                    let thin = 1.0 - j as f64 / 14.0;
                    px::ink_line(img, w[0], w[1], 3.0 + 13.0 * thin, bold::GOLD, fade);
                }
                for (j, w) in pts.windows(2).enumerate().take(9) {
                    let thin = 1.0 - j as f64 / 9.0;
                    px::line(img, w[0], w[1], 1.0 + 6.0 * thin, HOT, fade);
                }
            }
            if let Some(c) = hit_at
                && since < 0.4
            {
                flash(img, HOT, 0.65 * (1.0 - since / 0.1));
                let u = since / 0.4;
                px::star(
                    img,
                    c,
                    30.0 + 84.0 * bold::ease_out(u),
                    8.0 + 14.0 * bold::ease_out(u),
                    8,
                    0.0,
                    HOT,
                    1.0 - u,
                );
                for (rr, w) in [(12.0, 3.0), (22.0, 2.0)] {
                    px::ink_ring(
                        img,
                        c,
                        rr + 60.0 * bold::ease_out(u),
                        w * (1.0 - u) + 0.5,
                        bold::GOLD,
                        1.0 - u,
                    );
                }
            }
        }
    }

    /// The reworked tuba's sparks, puffs and flares.
    pub(super) fn form2_fx(&self, p: &PictureCtx, fx: &mut Fx) {
        let k = self.k;
        let origin = up(0.0, 0.0, 0.0);
        let rise = sub(up(0.0, 0.0, 1.0), origin);
        let events: Vec<&Event> = p
            .rec
            .events
            .iter()
            .filter(|e| e.who() == Some(k) && e.t <= p.t_ko)
            .collect();
        for e in events {
            match (e.kind.as_str(), super::how(e)) {
                ("hit", "cannon") => {
                    let puffs = Emit {
                        n: Some(26),
                        dir: rise,
                        ..Emit::default()
                    };
                    fx.pa.emit(e.t, up(e.f(5), e.f(6), R), "puffs", &puffs);
                }
                ("fx_arc", _) => fx
                    .fl
                    .add(e.t, up(e.f(3), e.f(4), R), bold::GOLD, 2.6, 1.0, 0.03, 0.3, 0.0),
                ("hit", "ram") => {
                    let pos = up(e.f(5), e.f(6), R);
                    let sparks = Emit {
                        n: Some(18),
                        dir: rise,
                        col: Some(vec![bold::GOLD, HOT]),
                        ..Emit::default()
                    };
                    fx.pa.emit(e.t, pos, "streaks", &sparks);
                    fx.fl.add(e.t, pos, bold::GOLD, 2.4, 1.1, 0.03, 0.35, 0.0);
                }
                ("flop", _) => {
                    let pos = up(e.f(3), e.f(4), 0.3);
                    let puffs = Emit {
                        n: Some(22),
                        dir: rise,
                        ..Emit::default()
                    };
                    fx.pa.emit(e.t, pos, "puffs", &puffs);
                    fx.fl.add(e.t, pos, bold::pale(p.col[k]), 3.4, 1.4, 0.03, 0.5, 0.0);
                }
                _ => {}
            }
        }
    }

    /// The air bends round the biggest moments: the boom, a ram, and the breath at the bell.
    pub(super) fn form2_shimmer(&self, p: &PictureCtx, img: &mut Pic, cam: &Cam, t: f64) {
        let k = self.k;
        if t >= p.t_ko {
            return;
        }
        if let Some((age, e)) = bold::since(p, k, &["flop"], t, 0.9) {
            let c = scene::to_world(e.f(3), e.f(4), 0.05);
            img.shimmer_world(cam, c, 0.3 + 5.0 * age, 0.5, 3.5, t, 1.0 - age / 0.9, 0.0);
        }
        if let Some((age, e)) = bold::since(p, k, &["hit:ram"], t, 0.4) {
            let c = scene::to_world(e.f(5), e.f(6), R);
            img.shimmer_world(cam, c, 0.3 + 5.0 * age, 0.4, 3.0, t, 1.0 - age / 0.4, 0.0);
        }
        if let Some((_, kk)) = self.inhaling(t) {
            let (_, _, m) = self.bold_mouth(p, t);
            let c = scene::to_world(m[0], m[1], R);
            img.shimmer_world(cam, c, 0.9 + 0.4 * dmath::sin(t * 9.0), 0.5, 2.0 * kk, t, kk, 0.0);
        }
    }

    /// The crowd's flashbulbs go off for the shout.
    pub(super) fn form2_flash_hit(&self, e: &Event) -> Option<bool> {
        (super::how(e) == "gust").then_some(true)
    }
}
