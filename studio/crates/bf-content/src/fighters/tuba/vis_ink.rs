//! TUBA's visual treatments, second half (see `vis.rs`): what stands in the ring (hoops, arches of sound, the
//! pen's three builds, smoke) and the crisp marks over the graded picture, with the treatments' sparks and the
//! air's shimmer.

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

use super::bold::{mix, rope_point, screen_right};
use super::lab::recent;
use super::vis::{CONE_HALF, EMBER, FIRE, HOT, adiff};
use super::{BRASS, BRASS_HI, TubaLook, bayer, mouth_of, ring_pts, sub, unit};

/// Smoke, stone and iron.
const SMOKE: V3 = [226.0, 226.0, 240.0];
const STONE: [V3; 2] = [[98.0, 92.0, 134.0], [150.0, 142.0, 188.0]];
const IRON: V3 = [74.0, 66.0, 92.0];
const DARK: V3 = [14.0, 8.0, 26.0];

/// A ring-frame point with its height: `[x, z, y]`.
type P3 = [f64; 3];

fn world(q: P3) -> V3 {
    scene::to_world(q[0], q[1], q[2])
}

/// One painter item of the treatments.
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
    /// A length of the coil's tubing: from, to, colour.
    Tube(P3, P3, V3),
    /// One of the coil's bells: centre, the way it faces, radius.
    Mouth(P3, [f64; 2], f64),
    /// A bar of light: where, its height, colour, width.
    Beam(P3, f64, V3, u32),
    /// A ring of smoke: centre, the way it flies, radius, width.
    Smoke([f64; 2], [f64; 2], f64, u32),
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

/// A fat note: its head, a stem and a flag.
fn big_note(img: &mut Pic, c: (f64, f64), s: f64, col: V3, a: f64) {
    px::ink_disc(img, c, s, col, a);
    let top = (c.0 + s * 0.8, c.1 - s * 3.0);
    px::ink_line(img, (c.0 + s * 0.8, c.1), top, 2.0, col, a);
    px::ink_line(img, top, (top.0 + s * 1.3, top.1 + s), 2.0, col, a);
}

/// A star with a hot middle.
/// A lamp's beam from a ball toward `dir` (pixels).
fn lamp(img: &mut Pic, s: (f64, f64), dir: (f64, f64), rp: f64, a: f64) {
    let l = dmath::hypot(dir.0, dir.1).max(1e-6);
    let (ux, uy) = (dir.0 / l, dir.1 / l);
    let (nx, ny) = (-uy, ux);
    let near = (s.0 + ux * rp, s.1 + uy * rp);
    let reach = (l - rp).clamp(40.0, 95.0);
    let far = (s.0 + ux * (rp + reach), s.1 + uy * (rp + reach));
    let warm = [255.0, 240.0, 190.0];
    for (w, k) in [(28.0, 0.5), (15.0, 0.8)] {
        px::poly(
            img,
            &[
                (near.0 + nx * 6.0, near.1 + ny * 6.0),
                (near.0 - nx * 6.0, near.1 - ny * 6.0),
                (far.0 - nx * w, far.1 - ny * w),
                (far.0 + nx * w, far.1 + ny * w),
            ],
            warm,
            a * k,
        );
    }
    px::glint(img, near, 9.0, bold::WHITE, (a * 2.0).min(1.0));
}

fn hot_star(img: &mut Pic, c: (f64, f64), r: f64, n: usize, rot: f64, col: V3, a: f64) {
    px::star(img, c, r, r * 0.3, n, rot, col, a);
    px::star(img, c, r * 0.55, r * 0.2, n, rot + 0.3, HOT, a);
}

impl TubaLook {
    /// What the treatments stand in the ring.
    pub(super) fn vis_items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut out: Vec<(f64, Payload)> = Vec::new();
        if !f.in_fight || f.t >= p.t_ko {
            return out;
        }
        let k = self.k;
        let v = self.vis;
        let t = f.t;
        let col = p.col[k];
        let depth = |x: f64, z: f64| f.cam.depth(&[scene::to_world(x, z, 0.3)])[0];
        let mut push = |x: f64, z: f64, item: VItem| out.push((depth(x, z), Box::new(item) as Payload));
        // the big band's spit: three brass hoops pop out of the bell, one after another
        if v.a == 3 {
            for q in &self.pahs {
                let age = t - q.t;
                if q.caught == 0 || !(0.0..0.55).contains(&age) {
                    continue;
                }
                let (bp, _, m) = self.bold_mouth(p, q.t);
                let d = unit(q.angle);
                let end = rope_point(bp, q.angle);
                let room = (dmath::hypot(end[0] - m[0], end[1] - m[1]) + 0.5).max(0.4);
                for j in 0..3 {
                    let w = age / 0.4 - 0.14 * f64::from(j);
                    if (0.0..1.0).contains(&w) {
                        let far = (0.15 + 1.5 * bold::ease_out(w)).min(room);
                        let c = [m[0] + d[0] * far, m[1] + d[1] * far];
                        let width = if w < 0.6 { 4 } else { 3 };
                        push(
                            c[0],
                            c[1],
                            VItem::Hoop([c[0], c[1], R], d, 0.4 + 0.55 * w, mix(BRASS_HI, BRASS, w), width),
                        );
                    }
                }
            }
        }
        // the gust
        if v.g >= 2 {
            for (_, e) in recent(p, k, t, 1.0) {
                if e.kind != "fx_arc" || e.i(10) != 0 {
                    continue;
                }
                let at = [e.f(3), e.f(4)];
                let d = unit(e.f(5));
                let (r0, r1) = (e.f(7), e.f(8));
                let age = t - e.t;
                if v.g == 2 {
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
                } else {
                    // the cannon: a fat smoke ring rolls out, a smaller one after it
                    for (lag, size, width) in [(0.0, 1.0, 8), (0.16, 0.6, 5)] {
                        let w = (age - lag) / 0.75;
                        if (0.0..1.0).contains(&w) {
                            let far = 0.3 + 3.1 * bold::ease_out(w);
                            let c = [at[0] + d[0] * far, at[1] + d[1] * far];
                            let width = if w > 0.7 { 3 } else { width };
                            push(c[0], c[1], VItem::Smoke(c, d, size * (0.35 + 0.7 * w), width));
                        }
                    }
                }
            }
        }
        // the meteor's rampage leaves hoops of broken air behind it
        if v.o == 3 {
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
        }
        // the boom's low note comes down from the tuba as rings
        if v.u == 3
            && let Some((e, _)) = self.flopping(p, t)
        {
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
        if v.b != 0
            && let Some((e, end)) = self.lab_pen(p, t)
        {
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
            match v.b {
                1 => {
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
                2 => {
                    // a coil of the tuba's own tubing winds up round the enemy, three bells on its rim
                    let (turns, segs) = (2.6, 46);
                    let grow = bold::ease_out(age / 0.4);
                    let wob = clang.map_or(0.0, |(ago, _)| (1.0 - ago / 0.4) * 0.07);
                    let pt = |s: f64| -> (P3, f64) {
                        let a = gap + dmath::PI + s * dmath::TAU * turns;
                        let mut y = 0.14 + 1.02 * s;
                        if adiff(a, gap).abs() < half {
                            // the door: the coils part like lips
                            y += if y < 0.65 { 0.07 - y } else { 1.6 - y } * open;
                        }
                        let rr = rad + wob * dmath::sin(t * 70.0 + s * 31.0);
                        ([cx + dmath::cos(a) * rr, cz + dmath::sin(a) * rr, y], a)
                    };
                    for i in 0..segs {
                        let (s0, s1) = (f64::from(i) / f64::from(segs), f64::from(i + 1) / f64::from(segs));
                        if s1 > grow || s0 < gone {
                            continue;
                        }
                        let ((a, ang), (b, _)) = (pt(s0), pt(s1));
                        let shade = 0.5 + 0.5 * dmath::cos(ang - 2.2);
                        push(a[0], a[1], VItem::Tube(a, b, mix(BRASS, BRASS_HI, shade * 0.8)));
                    }
                    if age > 0.4 && gone <= 0.0 {
                        let pop = bold::ease_out((age - 0.4) / 0.15);
                        for j in 0..3 {
                            let a = gap + dmath::PI + dmath::TAU * f64::from(j) / 3.0;
                            if adiff(a, gap).abs() < half && open > 0.3 {
                                continue;
                            }
                            let at = [cx + dmath::cos(a) * rad, cz + dmath::sin(a) * rad];
                            let flare = clang.map_or(0.0, |(ago, _)| (1.0 - ago / 0.3).max(0.0));
                            push(
                                at[0],
                                at[1],
                                VItem::Mouth(
                                    [at[0], at[1], 1.36],
                                    [-dmath::cos(a), -dmath::sin(a)],
                                    pop * (0.24 + 0.1 * flare),
                                ),
                            );
                        }
                    }
                }
                _ => {
                    // a cell of light: thin bright bars, a glint that runs round them, a hoop on top
                    let n = 22;
                    let sweep = t * 5.0;
                    let mut tops: Vec<Option<P3>> = Vec::new();
                    for j in 0..n {
                        let a = gap + dmath::TAU * (f64::from(j) + 0.5) / f64::from(n);
                        let door = if adiff(a, gap).abs() < half { open } else { 0.0 };
                        let rise = bold::ease_out((age - 0.006 * f64::from(j)) / 0.14);
                        let h = 1.3 * rise * (1.0 - door) * (1.0 - gone);
                        let at = [cx + dmath::cos(a) * rad, cz + dmath::sin(a) * rad];
                        if h < 0.05 {
                            tops.push(None);
                            continue;
                        }
                        let lit = (1.0 - adiff(a, sweep).abs() / 0.35).max(0.0);
                        let hit = clang_a.map_or(
                            0.0,
                            |(ago, ca)| {
                                if adiff(a, ca).abs() < 0.5 { 1.0 - ago / 0.4 } else { 0.0 }
                            },
                        );
                        let c_ = mix(mix(bold::GOLD, HOT, lit), bold::WHITE, hit);
                        let width = if hit > 0.3 {
                            4
                        } else if lit > 0.3 {
                            3
                        } else {
                            2
                        };
                        push(at[0], at[1], VItem::Beam([at[0], at[1], 0.02], h, c_, width));
                        tops.push(Some([at[0], at[1], h]));
                    }
                    for j in 0..tops.len() {
                        if let (Some(a), Some(b)) = (tops[j], tops[(j + 1) % tops.len()]) {
                            push(a[0], a[1], VItem::Tube(a, b, HOT));
                        }
                    }
                }
            }
        }
        out
    }

    /// Draws one of the treatments' painter items; `false` when the payload is not one.
    pub(super) fn vis_draw(&self, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) -> bool {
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
            VItem::Tube(a, b, col) => {
                bold::thick_line(fr, cam, &[world(a), world(b)], col, 5);
            }
            VItem::Mouth(c, d, r) => {
                if r > 0.03 {
                    let axis = scene::to_world(d[0], d[1], 0.0);
                    let centre = world(c);
                    fr.poly(cam, &ring_pts(centre, axis, r * 0.86, 16), DARK, true);
                    let mut lip = ring_pts(centre, axis, r, 16);
                    lip.push(lip[0]);
                    bold::thick_line(fr, cam, &lip, BRASS_HI, 3);
                }
            }
            VItem::Beam(c, h, col, w) => {
                let (a, b) = (world(c), scene::to_world(c[0], c[1], c[2] + h));
                fr.line(cam, &[a, b], col, w);
                if w >= 3 {
                    fr.line(cam, &[a, b], bold::WHITE, 1);
                }
            }
            VItem::Smoke(c, d, r, w) => {
                let y = (r + 0.1).max(R);
                let axis = scene::to_world(d[0], d[1], 0.0);
                let wob = 1.0 + 0.06 * dmath::sin(f.t * 19.0);
                let mut ring = ring_pts(scene::to_world(c[0], c[1], y), axis, r * wob, 24);
                ring.push(ring[0]);
                bold::thick_line(fr, cam, &ring, SMOKE, w);
                let back = scene::to_world(c[0] - d[0] * 0.2, c[1] - d[1] * 0.2, y);
                let mut inner = ring_pts(back, axis, r * 0.7 / wob, 18);
                inner.push(inner[0]);
                fr.line(cam, &inner, [176.0, 176.0, 196.0], 2);
            }
        }
        true
    }

    /// The treatments' crisp marks over the graded picture.
    pub(super) fn vis_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let k = self.k;
        let o = 1 - k;
        let v = self.vis;
        let (cam, t) = (f.cam, f.t);
        let st = &f.fs[k];
        let col = p.col[k];
        let pale = bold::pale(col);
        let beat = p.show.grid.beat;
        let me = drawn.iter().find(|d| d.k == k);
        let foe = drawn.iter().find(|d| d.k == o);
        let at = |x: f64, z: f64, y: f64| bold::at(cam, x, z, y);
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
        if v.a != 0 {
            self.ink_swallow(p, img, f, me, foe);
        }
        // ---- the gust
        if v.g != 0
            && let Some((age, e)) = bold::since(p, k, &["gust"], t, 0.95)
        {
            let th = e.f(3);
            let (bp, _, m) = self.bold_mouth(p, e.t);
            let _ = bp;
            let seed = (e.t * 977.0) as u64;
            let ms = at(m[0], m[1], R);
            match v.g {
                1 => {
                    if age < 0.45 {
                        let u = age / 0.45;
                        for j in 0..18u64 {
                            let a = th + (px::rnd(j, seed) - 0.5) * 1.35;
                            let d0 = 0.3 + 3.0 * bold::ease_out(u) * (0.5 + 0.5 * px::rnd(j, 5));
                            let y = R * (0.3 + 1.3 * px::rnd(j, 11));
                            let q = |d: f64| at(m[0] + dmath::cos(a) * d, m[1] + dmath::sin(a) * d, y);
                            px::ink_line(img, q(d0), q(d0 + 0.85), 2.0, bold::WHITE, 1.0 - u);
                        }
                    }
                    // the floor's tiles peel up and tumble downwind
                    let u = age / 0.95;
                    for j in 0..14u64 {
                        let a = th + (px::rnd(j, seed + 3) - 0.5) * 1.3;
                        let far = 0.5 + 3.6 * bold::ease_out(u) * (0.45 + 0.55 * px::rnd(j, 17));
                        let y = 0.1 + 1.5 * dmath::sin(dmath::PI * u.min(1.0)) * (0.3 + 0.7 * px::rnd(j, 9));
                        let c = at(m[0] + dmath::cos(a) * far, m[1] + dmath::sin(a) * far, y);
                        tile(
                            img,
                            c,
                            3.0 + 2.5 * px::rnd(j, 23),
                            age * 13.0 + j as f64,
                            STONE[(j % 2) as usize],
                            ((1.0 - u) * 3.0).min(1.0),
                        );
                    }
                }
                2 => {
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
                _ => {
                    flash(img, HOT, 0.45 * (1.0 - age / 0.08));
                    if age < 0.16 {
                        let u = age / 0.16;
                        let e_ = bold::ease_out(u);
                        px::star(img, ms, 22.0 + 52.0 * e_, 6.0 + 10.0 * e_, 10, 0.1, FIRE, 1.0 - u);
                        px::star(img, ms, 14.0 + 34.0 * e_, 4.0 + 8.0 * e_, 10, 0.4, HOT, 1.0 - u);
                    }
                    // the smoke that hangs at the bell, and a few embers
                    let u = age / 0.95;
                    for j in 0..9u64 {
                        let a = th + (px::rnd(j, seed) - 0.5) * 2.2;
                        let far = 0.25 + 0.9 * u * (0.4 + 0.6 * px::rnd(j, 5));
                        let c = at(
                            m[0] + dmath::cos(a) * far,
                            m[1] + dmath::sin(a) * far,
                            R * (0.8 + 1.4 * u * px::rnd(j, 7)),
                        );
                        px::disc(img, c, 4.0 + 9.0 * u, SMOKE, 0.55 * (1.0 - u));
                    }
                    px::chips(img, ms, age, 0.5, 14, 70.0, seed, FIRE);
                }
            }
        }
        // ---- the rampage
        if v.o != 0 {
            self.ink_rampage(p, img, f, me, foe);
        }
        // ---- the pen
        if v.b != 0
            && let Some((e, end)) = self.lab_pen(p, t)
            && end.is_none()
        {
            let (cx, cz, rad) = (e.f(3), e.f(4), e.f(5));
            let age = t - e.t;
            match v.b {
                1 => {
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
                2 => {
                    // a bump rings out of the three bells as notes
                    if let Some((ago, q)) = bold::since(p, k, &["clang"], t, 0.5).filter(|(_, q)| q.t > e.t + 0.05) {
                        let u = ago / 0.5;
                        let c = at(q.f(3), q.f(4), 1.4 + 0.7 * u);
                        big_note(img, (c.0 - 7.0, c.1), 3.5, bold::GOLD, 1.0 - u);
                        big_note(img, (c.0 + 8.0, c.1 + 6.0), 3.0, pale, 1.0 - u);
                    }
                }
                _ => {
                    // the bars twinkle
                    let tick = (t * 9.0) as u64;
                    for j in 0..4u64 {
                        let a = dmath::TAU * px::rnd(tick, j);
                        let c = at(
                            cx + dmath::cos(a) * rad,
                            cz + dmath::sin(a) * rad,
                            0.3 + 1.0 * px::rnd(tick, j + 9),
                        );
                        px::glint(img, c, 5.0, HOT, 0.9);
                    }
                    if let Some((ago, q)) = bold::since(p, k, &["clang"], t, 0.3).filter(|(_, q)| q.t > e.t + 0.05) {
                        let u = ago / 0.3;
                        let c = at(q.f(3), q.f(4), R);
                        hot_star(img, c, 12.0 + 30.0 * bold::ease_out(u), 10, u, bold::GOLD, 1.0 - u);
                        for (rr, w) in [(10.0, 2.5), (18.0, 1.5)] {
                            px::ink_ring(img, c, rr + 34.0 * bold::ease_out(u), w, HOT, 1.0 - u);
                        }
                    }
                }
            }
        }
        // ---- the belly flop
        if v.u != 0 {
            if let (Some((e, u)), Some(d)) = (self.flopping(p, t), me) {
                let locked = t > e.t + e.f(3) - 0.5 * beat;
                let s0 = at(st.p[0], st.p[1], 0.05);
                let rpx = bold::px_per_unit(cam, st.p[0], st.p[1], 0.0) * e.f(8);
                match v.u {
                    1 => {
                        if locked {
                            px::brackets(img, s0, rpx * 0.8, 3.0, EMBER, 1.0);
                        } else {
                            px::brackets(
                                img,
                                s0,
                                rpx * (0.95 + 0.12 * dmath::sin(t * 11.0)),
                                2.0,
                                bold::GOLD,
                                1.0,
                            );
                        }
                        if u > 0.86 {
                            // it comes down burning
                            for j in 0..9u64 {
                                let x = d.s.0 + (j as f64 - 4.0) * d.rp * 0.24;
                                let len = 24.0 + 46.0 * px::rnd(j, (t * 30.0) as u64);
                                let c_ = if j % 2 == 0 { FIRE } else { HOT };
                                px::ink_line(img, (x, d.s.1 - d.rp * 0.5), (x, d.s.1 - d.rp - len), 2.0, c_, 1.0);
                            }
                            px::ink_ring(img, d.s, d.rp + 3.0, 3.0, FIRE, 1.0);
                        }
                    }
                    2 => {
                        // the spotlight's beam, from the roof to the spot
                        let a = (u * 6.0).min(1.0);
                        let top = [(s0.0 - 16.0, 0.0), (s0.0 + 16.0, 0.0)];
                        let cone = [top[0], top[1], (s0.0 + rpx * 1.15, s0.1), (s0.0 - rpx * 1.15, s0.1)];
                        px::poly(img, &cone, [255.0, 250.0, 220.0], 0.11 * a);
                        px::line(img, cone[0], cone[3], 1.0, [255.0, 250.0, 220.0], 0.35 * a);
                        px::line(img, cone[1], cone[2], 1.0, [255.0, 250.0, 220.0], 0.35 * a);
                    }
                    _ => {
                        if locked {
                            px::ink_ring(img, s0, rpx * 0.5, 2.0, pale, 0.5 + 0.5 * dmath::sin(t * 40.0).abs());
                        }
                    }
                }
            }
            if let Some((age, e)) = bold::since(p, k, &["flop"], t, 1.4) {
                let c0 = at(e.f(3), e.f(4), 0.1);
                let seed = (e.t * 977.0) as u64;
                match v.u {
                    1 => {
                        flash(img, HOT, 0.8 * (1.0 - age / 0.12));
                        if age < 0.32 {
                            let u = age / 0.32;
                            hot_star(img, c0, 30.0 + 90.0 * bold::ease_out(u), 12, 0.15, FIRE, 1.0 - u);
                        }
                        px::chips(img, c0, age, 0.65, 30, 120.0, seed, FIRE);
                        // chunks of the floor go up and come down
                        if age < 1.15 {
                            for j in 0..16u64 {
                                let a = dmath::PI * (0.12 + 0.76 * px::rnd(seed, j));
                                let sp = 90.0 + 130.0 * px::rnd(seed, j + 20);
                                let c = (
                                    c0.0 + dmath::cos(a) * sp * age,
                                    c0.1 - dmath::sin(a) * sp * age + 270.0 * age * age,
                                );
                                let fade = ((1.15 - age) / 0.25).min(1.0);
                                tile(
                                    img,
                                    c,
                                    3.0 + 3.5 * px::rnd(seed, j + 40),
                                    age * 12.0 + j as f64,
                                    STONE[(j % 2) as usize],
                                    fade,
                                );
                            }
                        }
                    }
                    2 => {
                        if age < 0.75 {
                            let u = age / 0.75;
                            for j in 0..7u64 {
                                let a = dmath::TAU * j as f64 / 7.0 + 0.4;
                                let far = 26.0 + 74.0 * bold::ease_out(u);
                                let c = (
                                    c0.0 + dmath::cos(a) * far,
                                    c0.1 + dmath::sin(a) * far * 0.6 - 26.0 * dmath::sin(dmath::PI * u),
                                );
                                px::ink_star(img, c, 9.0, 4.0, 5, a + age * 7.0, bold::GOLD, 1.0 - u);
                            }
                            for lag in [0.0, 0.2] {
                                let w = u - lag;
                                if w > 0.0 {
                                    px::ink_ring(
                                        img,
                                        c0,
                                        14.0 + 80.0 * bold::ease_out(w),
                                        3.0 * (1.0 - w) + 0.6,
                                        bold::WHITE,
                                        1.0 - w,
                                    );
                                }
                            }
                        }
                    }
                    _ => {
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
                            let y = (px::rnd(seed, j + 50) * h_ as f64 * 0.8
                                + age * (150.0 + 110.0 * px::rnd(seed, j + 90)))
                                % h_ as f64;
                            px::line(img, (x, y), (x, y + 5.0), 1.0, [214.0, 210.0, 232.0], 0.7 * (1.0 - u));
                        }
                    }
                }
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
        let v = self.vis;
        let (cam, t) = (f.cam, f.t);
        let st = &f.fs[k];
        let pale = bold::pale(p.col[k]);
        let g = &p.show.grid;
        let at = |x: f64, z: f64, y: f64| bold::at(cam, x, z, y);
        if let Some((reach, kk)) = self.inhaling(t)
            && st.vis
        {
            let m = mouth_of(st.p, st.th);
            let ms = at(m[0], m[1], R);
            match v.a {
                1 if v.cone != 0 => self.ink_cone(img, f, reach, kk),
                1 => {
                    // everything loose in the ring spirals into the bell
                    for j in 0..18u64 {
                        let ph = (t * 1.7 + px::rnd(j, 3)).rem_euclid(1.0);
                        let d = 0.25 + (R + reach) * (1.0 - ph);
                        let a = st.th + (px::rnd(j, 7) - 0.5) * 1.3 + 1.7 * (1.0 - ph) * (1.0 - ph);
                        let y = R * (0.25 + 1.3 * px::rnd(j, 11)) * (1.0 - 0.5 * ph);
                        let c = at(m[0] + dmath::cos(a) * d, m[1] + dmath::sin(a) * d, y);
                        let alpha = kk * (ph * 5.0).min(1.0);
                        let c_ = [bold::WHITE, pale, STONE[1]][(j % 3) as usize];
                        tile(img, c, 2.0 + 2.5 * px::rnd(j, 13), t * 14.0 + j as f64, c_, alpha);
                    }
                    for j in 0..7u64 {
                        let ph0 = (t * 2.0 + px::rnd(j, 29)).rem_euclid(1.0);
                        let pts: Vec<(f64, f64)> = (0..5)
                            .map(|i| {
                                let ph = (ph0 - 0.05 * f64::from(i)).max(0.0);
                                let d = 0.25 + (R + reach) * (1.0 - ph);
                                let a = st.th + (px::rnd(j, 31) - 0.5) * 1.3 + 1.7 * (1.0 - ph) * (1.0 - ph);
                                at(
                                    m[0] + dmath::cos(a) * d,
                                    m[1] + dmath::sin(a) * d,
                                    R * (0.4 + px::rnd(j, 37)),
                                )
                            })
                            .collect();
                        px::ink_polyline(img, &pts, 1.6, bold::WHITE, kk * (ph0 * 6.0).min(1.0));
                    }
                }
                2 => {
                    // the hall is dark but for the two of them, and the enemy's colour runs out of it into the bell
                    let mid = foe.map_or(ms, |d| ((d.s.0 + ms.0) / 2.0, (d.s.1 + ms.1) / 2.0));
                    px::dim_outside(img, mid, 120.0, 70.0, 1.0 - 0.5 * kk, &|x, y| bayer(x, y));
                    if let Some(d) = foe.filter(|_| f.fs[o].vis) {
                        let rel = [f.fs[o].p[0] - st.p[0], f.fs[o].p[1] - st.p[1]];
                        let far = dmath::hypot(rel[0], rel[1]);
                        if far < reach + 2.4 * R && adiff(dmath::atan2(rel[1], rel[0]), st.th).abs() < 0.8 {
                            let (dx, dy) = (ms.0 - d.s.0, ms.1 - d.s.1);
                            let len = dmath::hypot(dx, dy).max(1e-6);
                            let n = (-dy / len, dx / len);
                            for j in 0..4u64 {
                                let pts: Vec<(f64, f64)> = (0..=10)
                                    .map(|i| {
                                        let u = f64::from(i) / 10.0;
                                        let wave = dmath::sin(u * 7.0 - t * 16.0 + j as f64 * 1.7)
                                            * 7.0
                                            * dmath::sin(dmath::PI * u);
                                        let lane = (j as f64 - 1.5) * 4.0 * (1.0 - u);
                                        (
                                            d.s.0 + dx * u + n.0 * (wave + lane),
                                            d.s.1 + dy * u + n.1 * (wave + lane),
                                        )
                                    })
                                    .collect();
                                let c_ = if j % 2 == 0 { bold::pale(p.col[o]) } else { bold::WHITE };
                                px::ink_polyline(img, &pts, 2.0, c_, kk);
                            }
                        }
                    }
                }
                _ => {
                    // notes ride the stave into the bell
                    for j in 0..11u64 {
                        let line = (j % 5) as f64 - 2.0;
                        let a = st.th + 0.15 * line;
                        let ph = (t * 1.3 + px::rnd(j, 5)).rem_euclid(1.0);
                        let d = R * 1.1 + (R + reach) * (1.0 - ph);
                        let c = at(
                            st.p[0] + dmath::cos(a) * d,
                            st.p[1] + dmath::sin(a) * d,
                            0.3 + 0.08 * dmath::sin(t * 12.0 + j as f64),
                        );
                        let alpha = kk * (ph * 6.0).min(1.0) * ((1.0 - ph) * 8.0).min(1.0);
                        big_note(img, c, 3.6, if j % 2 == 0 { bold::GOLD } else { pale }, alpha);
                    }
                }
            }
        }
        // while it carries the enemy
        if let (Some((h, q)), Some(d)) = (self.ride(t, 0.0), me) {
            let ph = ((t - g.t_fight) / g.beat * 2.0).rem_euclid(1.0);
            match v.a {
                1 => {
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
                2 => {
                    px::ink_ring(img, d.s, d.rp + 3.0, 2.5, HOT, 0.6 + 0.4 * dmath::sin(t * 30.0).abs());
                    let end = rope_point(st.p, q.angle);
                    let u = ((t - h.t_gulp) / (h.t_spit - h.t_gulp).max(1e-6)).clamp(0.0, 1.0);
                    px::brackets(img, at(end[0], end[1], R), 22.0 - 8.0 * u, 2.0, EMBER, 1.0);
                }
                _ => {
                    px::ink_ring(
                        img,
                        d.s,
                        d.rp + 4.0 + 14.0 * ph,
                        3.0 * (1.0 - ph) + 0.6,
                        bold::GOLD,
                        1.0 - ph,
                    );
                    big_note(
                        img,
                        (d.s.0 + d.rp * 0.7, d.s.1 - d.rp - 6.0 - 16.0 * ph),
                        3.5,
                        bold::GOLD,
                        1.0 - ph,
                    );
                }
            }
        }
        // the spit: the enemy flies as a cannonball and meets the rope
        if let Some((age, q)) = bold::since(p, k, &["pah"], t, 1.9).filter(|(_, q)| q.i(3) == 1) {
            let (_, _, m) = self.bold_mouth(p, q.t);
            let (t_hit, end) = self.cannon_of(p, q.t);
            let (ms, se) = (at(m[0], m[1], R), at(end[0], end[1], R));
            let since = t - t_hit;
            let seed = (q.t * 977.0) as u64;
            // in flight
            if let (true, Some(d)) = (since < 0.0, foe) {
                let prev = p.run.p(p.sim_i((t - 0.05).max(q.t)), o);
                let ps = at(prev[0], prev[1], R);
                let (dx, dy) = (d.s.0 - ps.0, d.s.1 - ps.1);
                let len = dmath::hypot(dx, dy).max(1e-6);
                let (ux, uy) = (dx / len, dy / len);
                match v.a {
                    1 => {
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
                    2 => {
                        // a comet
                        for j in 0..7u64 {
                            let off = (j as f64 - 3.0) / 3.0;
                            let side = off * d.rp * 0.8;
                            let l = (58.0 - 38.0 * off.abs()) * (0.7 + 0.3 * px::rnd(j, (t * 30.0) as u64));
                            let p0 = (d.s.0 - ux * d.rp * 0.6 - uy * side, d.s.1 - uy * d.rp * 0.6 + ux * side);
                            let c_ = if j % 2 == 0 { FIRE } else { HOT };
                            px::ink_line(img, p0, (p0.0 - ux * l, p0.1 - uy * l), 2.0, c_, 1.0);
                        }
                        px::ink_ring(img, d.s, d.rp + 3.0, 3.0, FIRE, 1.0);
                    }
                    _ => {
                        // it trails the notes it was swallowed with
                        for j in 1..=5 {
                            let tp = t - 0.05 * f64::from(j);
                            if tp > q.t {
                                let w = p.run.p(p.sim_i(tp), o);
                                let c = at(w[0], w[1], R * (1.3 + 0.25 * f64::from(j)));
                                big_note(
                                    img,
                                    c,
                                    3.2,
                                    if j % 2 == 0 { bold::GOLD } else { pale },
                                    1.0 - 0.17 * f64::from(j),
                                );
                            }
                        }
                    }
                }
            }
            match v.a {
                1 => {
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
                2 => {
                    flash(img, HOT, 0.5 * (1.0 - age / 0.1));
                    if age < 0.14 {
                        hot_star(
                            img,
                            ms,
                            14.0 + 30.0 * bold::ease_out(age / 0.14),
                            8,
                            0.1,
                            FIRE,
                            1.0 - age / 0.14,
                        );
                    }
                    if (0.0..0.3).contains(&since) {
                        let u = since / 0.3;
                        hot_star(img, se, 28.0 + 74.0 * bold::ease_out(u), 8, 0.3, FIRE, 1.0 - u);
                        flash(img, FIRE, 0.3 * (1.0 - since / 0.08));
                    }
                    px::chips(img, se, since, 0.7, 24, 100.0, seed, FIRE);
                }
                _ => {
                    if (0.0..0.25).contains(&since) {
                        let u = since / 0.25;
                        hot_star(img, se, 18.0 + 46.0 * bold::ease_out(u), 8, 0.0, bold::GOLD, 1.0 - u);
                    }
                    // and they burst out of it as confetti
                    if (0.0..0.9).contains(&since) {
                        for j in 0..16u64 {
                            let a = dmath::PI * (0.1 + 0.8 * px::rnd(seed, j));
                            let sp = 70.0 + 110.0 * px::rnd(seed, j + 20);
                            let c = (
                                se.0 + dmath::cos(a) * sp * since,
                                se.1 - dmath::sin(a) * sp * since + 200.0 * since * since,
                            );
                            let c_ = [bold::GOLD, pale, bold::WHITE][(j % 3) as usize];
                            big_note(img, c, 3.2, c_, ((0.9 - since) / 0.3).clamp(0.0, 1.0));
                        }
                    }
                }
            }
        }
    }

    /// The breath kept inside its cone: what flies down it, over the picture.
    fn ink_cone(&self, img: &mut Pic, f: &FrameCtx<'_>, reach: f64, kk: f64) {
        let (cam, t) = (f.cam, f.t);
        let st = &f.fs[self.k];
        let far = R * 2.0 + reach;
        let at = |x: f64, z: f64, y: f64| bold::at(cam, x, z, y);
        let (dx, dz) = (dmath::cos(st.th), dmath::sin(st.th));
        // a point of the cone: `u` from the bell (0) to its far end (1), `w` across it (-1 to 1), at height `y`
        let pt = |u: f64, w: f64, y: f64| {
            let d = R + u * (far - R);
            let a = st.th + w * CONE_HALF;
            at(st.p[0] + dmath::cos(a) * d, st.p[1] + dmath::sin(a) * d, y)
        };
        match self.vis.cone {
            1 => {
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
            2 => {
                // three ropes of air wind round the cone and tighten into the bell
                let (nx, nz) = (-dz, dx);
                for q in 0..3 {
                    let pts: Vec<(f64, f64)> = (0..=28)
                        .map(|i| {
                            let s = f64::from(i) / 28.0;
                            let d = R + s * (far - R);
                            let rad = (dmath::tan(CONE_HALF) * d * 0.8).min(0.8);
                            let ph = s * 6.5 + t * 11.0 + f64::from(q) * dmath::TAU / 3.0;
                            let side = dmath::cos(ph) * rad;
                            let y = (R + dmath::sin(ph) * rad * 0.7).max(0.04);
                            at(st.p[0] + dx * d + nx * side, st.p[1] + dz * d + nz * side, y)
                        })
                        .collect();
                    px::ink_polyline(
                        img,
                        &pts,
                        2.2,
                        if q == 0 { bold::WHITE } else { [176.0, 232.0, 255.0] },
                        kk,
                    );
                }
            }
            _ => {
                // gold sparks ride the chevrons in
                for j in 0..14u64 {
                    let ph = (t * 1.3 + px::rnd(j, 3)).rem_euclid(1.0);
                    let u = 1.0 - ph * ph;
                    let c = pt(u, (px::rnd(j, 7) * 2.0 - 1.0) * 0.8, 0.1 + R * 0.8 * (1.0 - u));
                    px::glint(img, c, 3.0 + 3.0 * ph, bold::GOLD, kk * (ph * 5.0).min(1.0));
                }
            }
        }
    }

    /// The rampage's crisp marks.
    fn ink_rampage(
        &self,
        p: &PictureCtx,
        img: &mut Pic,
        f: &FrameCtx<'_>,
        me: Option<&DrawnBall>,
        foe: Option<&DrawnBall>,
    ) {
        let k = self.k;
        let v = self.vis;
        let (cam, t) = (f.cam, f.t);
        let pale = bold::pale(p.col[k]);
        let at = |x: f64, z: f64, y: f64| bold::at(cam, x, z, y);
        if let (Some(u), Some(d)) = (self.winding(p, t), me) {
            match v.o {
                1 => {
                    // steam from both sides
                    for s in [-1.0, 1.0] {
                        for i in 0..4 {
                            let ph = (t * 2.6 + f64::from(i) / 4.0).rem_euclid(1.0);
                            let c = (d.s.0 + s * (d.rp + 4.0 + 30.0 * ph), d.s.1 + d.rp * 0.3 - 34.0 * ph);
                            let r = (4.0 + 9.0 * ph) * (1.0 - ph * ph * ph) * (0.6 + 0.4 * u);
                            if r > 1.5 {
                                px::ink_disc(img, c, r, bold::WHITE, 1.0);
                            }
                        }
                    }
                    // its lamp comes on
                    if let Some(fo) = foe {
                        lamp(img, d.s, (fo.s.0 - d.s.0, fo.s.1 - d.s.1), d.rp, 0.15 + 0.3 * u);
                    }
                }
                2 => {
                    // it paws the floor, and its rim goes from gold to white
                    if let Some(fo) = foe {
                        let (dx, dy) = (d.s.0 - fo.s.0, d.s.1 - fo.s.1);
                        let len = dmath::hypot(dx, dy).max(1e-6);
                        for i in 0..5 {
                            let ph = (t * 4.2 + f64::from(i) / 5.0).rem_euclid(1.0);
                            let c = (
                                d.s.0 + dx / len * (d.rp + 32.0 * ph),
                                d.s.1 + dy / len * (d.rp + 32.0 * ph) * 0.6 + d.rp * 0.75
                                    - 9.0 * dmath::sin(dmath::PI * ph),
                            );
                            px::ink_disc(
                                img,
                                c,
                                4.0 + 7.0 * ph,
                                [206.0, 196.0, 178.0],
                                (0.4 + 0.6 * u) * (1.0 - ph),
                            );
                        }
                    }
                    px::ink_ring(
                        img,
                        d.s,
                        d.rp + 2.0,
                        2.0 + 2.5 * u,
                        mix(bold::GOLD, HOT, u),
                        0.4 + 0.6 * u,
                    );
                }
                _ => {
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
            }
        }
        for ch in self.charges(p, t, 1.3) {
            let live = t < ch.t_end;
            let since = (t - ch.t_end).max(0.0);
            let seed = (ch.e.t * 977.0) as u64;
            let now = if live { f.fs[k].p } else { p.run.p(p.sim_i(ch.t_end), k) };
            let hit_at = ch.hit.filter(|_| !live).map(|h| at(h.f(5), h.f(6), R));
            match v.o {
                1 => {
                    if let (true, Some(d)) = (live, me) {
                        // the cars behind the engine
                        for j in 1..=6 {
                            let tp = t - 0.028 * f64::from(j);
                            if tp >= ch.e.t {
                                let q = p.run.p(p.sim_i(tp), k);
                                let a = 0.9 - 0.12 * f64::from(j);
                                let c = at(q[0], q[1], R);
                                px::disc(img, c, d.rp * 0.9, bold::deep(p.col[k]), a * 0.7);
                                px::ink_ring(img, c, d.rp * 0.9, 3.0, bold::GOLD, a);
                                // and the smoke it leaves
                                if j % 2 == 0 {
                                    let up = d.rp + 6.0 + 5.0 * f64::from(j);
                                    px::ink_disc(img, (c.0, c.1 - up), 4.0 + 1.5 * f64::from(j), bold::WHITE, 1.0);
                                }
                            }
                        }
                        let ahead = at(now[0] + ch.dir[0] * 0.5, now[1] + ch.dir[1] * 0.5, R);
                        let a0 = dmath::atan2(ahead.1 - d.s.1, ahead.0 - d.s.0);
                        px::ink_arc(img, d.s, d.rp + 6.0, 3.0, a0 - 0.9, a0 + 0.9, bold::WHITE, 1.0);
                        px::ink_arc(img, d.s, d.rp + 12.0, 2.0, a0 - 0.6, a0 + 0.6, bold::WHITE, 0.7);
                        px::speed_lines(
                            img,
                            d.s,
                            d.rp,
                            (ahead.0 - d.s.0, ahead.1 - d.s.1),
                            36.0,
                            9,
                            bold::WHITE,
                            0.9,
                        );
                        lamp(img, d.s, ((ahead.0 - d.s.0) * 9.0, (ahead.1 - d.s.1) * 9.0), d.rp, 0.45);
                        let wheel = (d.s.0, d.s.1 + d.rp * 0.85);
                        px::chips(
                            img,
                            wheel,
                            (t * 30.0).fract() / 30.0 + 0.02,
                            0.09,
                            6,
                            20.0,
                            (t * 30.0) as u64,
                            bold::GOLD,
                        );
                    }
                    if let Some(c) = hit_at
                        && since < 0.4
                    {
                        let u = since / 0.4;
                        px::star(
                            img,
                            c,
                            16.0 + 46.0 * bold::ease_out(u),
                            6.0 + 10.0 * bold::ease_out(u),
                            8,
                            0.2,
                            bold::WHITE,
                            1.0 - u,
                        );
                        px::chips(img, c, since, 0.4, 22, 84.0, seed, pale);
                    }
                }
                2 => {
                    if let (true, Some(d)) = (live, me) {
                        // it burns as it comes
                        px::ink_ring(img, d.s, d.rp + 3.0, 4.0, FIRE, 1.0);
                        px::ink_ring(img, d.s, d.rp + 8.0, 2.0, EMBER, 0.8);
                        px::chips(
                            img,
                            d.s,
                            (t * 30.0).fract() / 30.0 + 0.03,
                            0.12,
                            10,
                            34.0,
                            (t * 30.0) as u64,
                            FIRE,
                        );
                    }
                    // flames stand along its track
                    if since < 0.8 {
                        let span = dmath::hypot(now[0] - ch.from[0], now[1] - ch.from[1]);
                        let n = (span / 0.2) as u64;
                        let t_now = t.min(ch.t_end);
                        for i in 0..n {
                            let w = i as f64 / n.max(1) as f64;
                            let passed = ch.e.t + w * (t_now - ch.e.t);
                            let fa = (t - passed) / 0.7;
                            if fa >= 1.0 {
                                continue;
                            }
                            let s = at(
                                ch.from[0] + (now[0] - ch.from[0]) * w,
                                ch.from[1] + (now[1] - ch.from[1]) * w,
                                0.03,
                            );
                            let hgt = (20.0 + 16.0 * px::rnd(i, (t * 15.0) as u64)) * (1.0 - fa);
                            let lean = 4.0 * dmath::sin(t * 22.0 + i as f64);
                            px::ink_poly(
                                img,
                                &[(s.0 - 7.0, s.1), (s.0 + 7.0, s.1), (s.0 + lean, s.1 - hgt)],
                                if i % 3 == 0 { EMBER } else { FIRE },
                                1.0,
                            );
                            px::poly(
                                img,
                                &[(s.0 - 3.5, s.1), (s.0 + 3.5, s.1), (s.0 + lean * 0.6, s.1 - hgt * 0.55)],
                                HOT,
                                1.0,
                            );
                        }
                    }
                    if let Some(c) = hit_at
                        && since < 0.45
                    {
                        let u = since / 0.45;
                        hot_star(img, c, 22.0 + 56.0 * bold::ease_out(u), 10, 0.2, FIRE, 1.0 - u);
                        px::ink_ring(
                            img,
                            c,
                            14.0 + 60.0 * bold::ease_out(u),
                            3.0 * (1.0 - u) + 0.6,
                            EMBER,
                            1.0 - u,
                        );
                        px::chips(img, c, since, 0.45, 26, 100.0, seed, FIRE);
                    }
                }
                _ => {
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
        }
    }

    /// The treatments' sparks, puffs and flares.
    pub(super) fn vis_fx(&self, p: &PictureCtx, fx: &mut Fx) {
        let k = self.k;
        let v = self.vis;
        let origin = up(0.0, 0.0, 0.0);
        let dir3 = |d: [f64; 2]| sub(up(d[0], d[1], 0.0), origin);
        let rise = sub(up(0.0, 0.0, 1.0), origin);
        let events: Vec<&Event> = p
            .rec
            .events
            .iter()
            .filter(|e| e.who() == Some(k) && e.t <= p.t_ko)
            .collect();
        for e in events {
            match (e.kind.as_str(), super::how(e)) {
                ("hit", "cannon") if v.a != 0 => {
                    let pos = up(e.f(5), e.f(6), R);
                    match v.a {
                        1 => {
                            let puffs = Emit {
                                n: Some(26),
                                dir: rise,
                                ..Emit::default()
                            };
                            fx.pa.emit(e.t, pos, "puffs", &puffs);
                        }
                        2 => {
                            let sparks = Emit {
                                n: Some(22),
                                dir: rise,
                                col: Some(vec![FIRE, HOT]),
                                ..Emit::default()
                            };
                            fx.pa.emit(e.t, pos, "streaks", &sparks);
                            fx.fl.add(e.t, pos, FIRE, 2.6, 1.2, 0.03, 0.5, 0.0);
                        }
                        _ => fx.fl.add(e.t, pos, bold::GOLD, 2.4, 1.0, 0.03, 0.35, 0.0),
                    }
                }
                ("fx_arc", _) if v.g != 0 && e.i(10) == 0 => {
                    let d = unit(e.f(5));
                    let pos = up(e.f(3), e.f(4), R);
                    match v.g {
                        1 => {
                            let puffs = Emit {
                                n: Some(16),
                                dir: dir3(d),
                                ..Emit::default()
                            };
                            fx.pa.emit(e.t, pos, "puffs", &puffs);
                        }
                        2 => fx.fl.add(e.t, pos, bold::GOLD, 2.6, 1.0, 0.03, 0.3, 0.0),
                        _ => {
                            let puffs = Emit {
                                n: Some(26),
                                dir: dir3(d),
                                ..Emit::default()
                            };
                            fx.pa.emit(e.t, pos, "puffs", &puffs);
                            let sparks = Emit {
                                n: Some(14),
                                dir: dir3(d),
                                col: Some(vec![FIRE, HOT]),
                                ..Emit::default()
                            };
                            fx.pa.emit(e.t, pos, "streaks", &sparks);
                            fx.fl.add(e.t, pos, HOT, 3.0, 1.5, 0.02, 0.3, 0.0);
                        }
                    }
                }
                ("hit", "ram") if v.o != 0 => {
                    let pos = up(e.f(5), e.f(6), R);
                    let cols = match v.o {
                        1 => vec![bold::WHITE, bold::pale(p.col[k])],
                        2 => vec![FIRE, EMBER],
                        _ => vec![bold::GOLD, HOT],
                    };
                    let sparks = Emit {
                        n: Some(18),
                        dir: rise,
                        col: Some(cols.clone()),
                        ..Emit::default()
                    };
                    fx.pa.emit(e.t, pos, "streaks", &sparks);
                    fx.fl.add(e.t, pos, cols[0], 2.4, 1.1, 0.03, 0.35, 0.0);
                }
                ("flop", _) if v.u != 0 => {
                    let pos = up(e.f(3), e.f(4), 0.3);
                    let (c_, n) = match v.u {
                        1 => (FIRE, 34),
                        2 => ([255.0, 244.0, 200.0], 12),
                        _ => (bold::pale(p.col[k]), 22),
                    };
                    let puffs = Emit {
                        n: Some(n),
                        dir: rise,
                        ..Emit::default()
                    };
                    fx.pa.emit(e.t, pos, "puffs", &puffs);
                    fx.fl.add(e.t, pos, c_, 3.4, 1.4, 0.03, 0.5, 0.0);
                }
                ("fx_pen", _) if v.b == 3 => {
                    fx.fl
                        .add(e.t, up(e.f(3), e.f(4), 0.6), bold::GOLD, 2.6, 0.9, 0.1, 0.4, 0.3);
                }
                _ => {}
            }
        }
    }

    /// The air bends round the biggest moments.
    pub(super) fn vis_shimmer(&self, p: &PictureCtx, img: &mut Pic, cam: &Cam, t: f64) {
        let k = self.k;
        let v = self.vis;
        if t >= p.t_ko {
            return;
        }
        if matches!(v.u, 1 | 3)
            && let Some((age, e)) = bold::since(p, k, &["flop"], t, 0.9)
        {
            let c = scene::to_world(e.f(3), e.f(4), 0.05);
            img.shimmer_world(cam, c, 0.3 + 5.0 * age, 0.5, 3.5, t, 1.0 - age / 0.9, 0.0);
        }
        if matches!(v.g, 1 | 3)
            && let Some((age, e)) = bold::since(p, k, &["fx_arc"], t, 0.4)
            && e.i(10) == 0
        {
            let c = scene::to_world(e.f(3), e.f(4), R);
            img.shimmer_world(cam, c, 0.3 + 6.0 * age, 0.4, 3.0, t, 1.0 - age / 0.4, 0.0);
        }
        if v.o == 3
            && let Some((age, e)) = bold::since(p, k, &["hit:ram"], t, 0.4)
        {
            let c = scene::to_world(e.f(5), e.f(6), R);
            img.shimmer_world(cam, c, 0.3 + 5.0 * age, 0.4, 3.0, t, 1.0 - age / 0.4, 0.0);
        }
        if v.a == 1
            && let Some((_, kk)) = self.inhaling(t)
        {
            let (_, _, m) = self.bold_mouth(p, t);
            let c = scene::to_world(m[0], m[1], R);
            img.shimmer_world(cam, c, 0.9 + 0.4 * dmath::sin(t * 9.0), 0.5, 2.0 * kk, t, kk, 0.0);
        }
    }

    /// The crowd's flashbulbs go off for the shout and the big top's landing.
    pub(super) fn vis_flash_hit(&self, e: &Event) -> Option<bool> {
        match super::how(e) {
            "gust" if self.vis.g == 2 => Some(true),
            "flop" if self.vis.u == 2 => Some(true),
            _ => None,
        }
    }
}
