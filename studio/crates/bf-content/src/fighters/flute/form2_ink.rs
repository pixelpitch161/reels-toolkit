//! FLUTE's second form, the crisp marks on the finished picture: the strike whose shadow goes first and its fang
//! marks, the tumbling lob of a thrown basket, the bodyguard coiled on the Flute like a turban, the blowpipe's
//! snake darts, the dance's ribbons and the emperor's entrance. See `form2.rs`.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::px;
use bf_picture::look::{DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;

use super::form2::{
    BACK, CHARM, CRACK, GOLD, P2, RED, SHADOW, W2, basket_px, fl, floor_line, lerp, on_ball, recent, ribbon, spark,
    unit2, world_arc, worm,
};
use super::snake::{self, Kind};
use super::{FluteLook, WICKER, WICKER_DK, WICKER_HI};

impl FluteLook {
    /// This form's marks on the finished picture.
    pub(super) fn form2_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if !self.form2 {
            return;
        }
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let beat = self.beat;
        let i = p.sim_i(t);
        let me_w = p.run.p(i, k);
        let foe_w = p.run.p(i, 1 - k);
        let me = drawn.iter().find(|d| d.k == k).copied();
        let foe = drawn.iter().find(|d| d.k != k).copied();
        let col = p.col[k];
        let seed = |e: &Event| (e.t * 1000.0) as u64;

        // ---- under every other mark: the breath before the darts, and where each dart ended
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                "dart_hit" if age < 0.28 => {
                    let c = bold::at(cam, e.f(4), e.f(5), 0.5);
                    spark(img, c, 6.0, age, 0.2, bold::WHITE);
                    px::chips(img, c, age, 0.28, 3, 16.0, seed(e) + e.i(3) as u64, bold::GOLD);
                }
                "dart_out" if age < 0.3 => {
                    let c = bold::at(cam, e.f(4), e.f(5), 0.4);
                    px::chips(img, c, age, 0.3, 2, 12.0, seed(e) + e.i(3) as u64, bold::pale(col));
                }
                "blowpipe" if age < e.f(3) => {
                    // it breathes in: air runs to the mouthpiece
                    if let Some(d) = me {
                        let u = age / e.f(3).max(1e-6);
                        for j in 0..7 {
                            let a = f64::from(j) * TAU / 7.0 + 0.4;
                            let (r0, r1) = (d.rp * (3.0 - 1.6 * u), d.rp * (2.2 - 1.1 * u));
                            let (ca, sa) = (dmath::cos(a), dmath::sin(a));
                            px::line(
                                img,
                                (d.s.0 + ca * r0, d.s.1 + sa * r0),
                                (d.s.0 + ca * r1, d.s.1 + sa * r1),
                                2.0,
                                bold::WHITE,
                                0.3 + 0.6 * u,
                            );
                        }
                    }
                }
                _ => {}
            }
        }

        if super::fv::on() {
            self.fv_ink(p, img, f, drawn);
        }

        let kind = snake::cobra();
        // the darts are pale so they show in flight; the bodyguard is a cobra like the others, in their colours
        let dart_kind = Kind {
            dorsal: [236.0, 242.0, 255.0],
            band: [70.0, 76.0, 126.0],
            eye: RED,
            ..kind
        };
        let heads: Vec<(i64, P2)> = self
            .cobs(p, f)
            .iter()
            .map(|c| (c.bid, cam.wp(&[self.snake_at(p, f, c).1.head])[0]))
            .collect();
        let head_of = |bid: i64| heads.iter().find(|h| h.0 == bid).map(|h| h.1);

        // ---- the dance: what is on
        let dance = self.dance_on(p, t);
        let mut gather = beat;
        let mut dance_strike: Option<f64> = None;
        if let Some((t0, _)) = dance {
            for e in recent(p, k, t, 4.0) {
                match e.kind.as_str() {
                    "dance" if (e.t - t0).abs() < 1e-6 => gather = e.f(3),
                    "dance_strike" if e.t >= t0 => dance_strike = Some(e.t),
                    _ => {}
                }
            }
        }

        let ended: Vec<i64> = recent(p, k, t, 3.0)
            .filter(|e| matches!(e.kind.as_str(), "dart_hit" | "dart_out"))
            .map(|e| e.i(3))
            .collect();
        let live = |id: i64| !ended.contains(&id);
        let mut locked: Vec<(i64, f64)> = Vec::new();

        let fv = super::fv::on();
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                // the try-out looks draw these their own way
                "fx_aim" | "fx_bite" | "fx_toss" if fv => {}
                // ================= the strike: the shadow lies down the lane (floor); here its red edges and head
                "fx_aim" => {
                    locked.push((e.i(3), e.t));
                    let secs = e.f(8);
                    if age >= secs + 0.16 {
                        continue;
                    }
                    let u = (age / secs.max(1e-6)).min(1.0);
                    let (a, aim, len, half) = ([e.f(4), e.f(5)], e.f(6), e.f(7), e.f(9).max(0.16));
                    let (c, s) = (dmath::cos(aim), dmath::sin(aim));
                    let at =
                        |along: f64, side: f64| fl(cam, [a[0] + c * along - s * side, a[1] + s * along + c * side]);
                    let up = |along: f64, side: f64| {
                        bold::at(cam, a[0] + c * along - s * side, a[1] + s * along + c * side, 0.5)
                    };
                    let hit = age >= secs;
                    let fade = 1.0 - ((age - secs) / 0.16).clamp(0.0, 1.0);
                    let grow = (age / (secs * 0.45).max(1e-6)).min(1.0);
                    for side in [-half, half] {
                        floor_line(
                            img,
                            drawn,
                            &[at(0.3, side), at(0.3 + (len - 0.45) * grow, side)],
                            1.6,
                            RED,
                            (0.45 + 0.55 * u) * fade,
                            true,
                        );
                    }
                    let tip = [
                        at(len + 0.12, 0.0),
                        at(len - 0.2, half + 0.24),
                        at(len - 0.62, 0.0),
                        at(len - 0.2, -half - 0.24),
                    ];
                    if grow >= 1.0 && !on_ball(drawn, tip[0]) && !on_ball(drawn, tip[2]) {
                        px::poly(img, &tip, SHADOW, 0.8 * fade);
                        for sd in [-0.09, 0.09] {
                            px::disc(img, at(len - 0.16, sd), 1.5, RED, fade);
                        }
                    }
                    if hit {
                        px::line(img, up(0.2, 0.0), up(len, 0.0), 5.0 * fade, bold::WHITE, 0.9);
                    }
                }
                "fx_bite" if age < 0.6 => {
                    let c = bold::at(cam, e.f(5), e.f(6), 0.5);
                    if e.i(4) == 1 {
                        spark(img, c, 9.0, age, 0.2, bold::WHITE);
                        px::chips(img, c, age, 0.32, 8, 22.0, seed(e), RED);
                        if let Some(d) = foe {
                            // two fang marks stay on it, and run
                            let al = (1.0 - age / 0.6).min(1.0);
                            for sd in [-1.0, 1.0] {
                                let m = (d.s.0 + sd * 4.0, d.s.1 - d.rp * 0.2);
                                px::line(img, m, (m.0, m.1 + 9.0 * (age / 0.6)), 1.6, RED, al);
                                px::ink_disc(img, m, 2.4, RED, al);
                            }
                        }
                    } else {
                        px::chips(
                            img,
                            fl(cam, [e.f(5), e.f(6)]),
                            age,
                            0.3,
                            5,
                            12.0,
                            seed(e),
                            bold::pale(col),
                        );
                    }
                }
                // ================= thrown baskets: a high tumbling lob, with its after-images
                "fx_toss" => {
                    let secs = e.f(7).max(1e-6);
                    let s = age / secs;
                    let (from, to) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                    let rp_at = |q: W2, y: f64| 0.42 * bold::px_per_unit(cam, q[0], q[1], y);
                    let after = age - secs;
                    let pos = |s: f64| {
                        let q = lerp(from, to, s);
                        (q, 0.3 + 3.1 * 4.0 * s * (1.0 - s))
                    };
                    if (0.0..1.0).contains(&s) {
                        let mut prev: Option<P2> = None;
                        for j in 0..=14 {
                            let sj = s * f64::from(j) / 14.0;
                            let (q, y) = pos(sj);
                            let c = bold::at(cam, q[0], q[1], y);
                            if let Some(a) = prev
                                && j % 2 == 0
                            {
                                px::line(img, a, c, 1.6, WICKER_DK, 0.55);
                            }
                            prev = Some(c);
                        }
                        for j in (0..4).rev() {
                            let sj = s - 0.045 * f64::from(j);
                            if sj < 0.0 {
                                continue;
                            }
                            let (q, y) = pos(sj);
                            let c = bold::at(cam, q[0], q[1], y);
                            basket_px(
                                img,
                                c,
                                rp_at(q, y),
                                (age - 0.045 * secs * f64::from(j)) * 12.0,
                                if j == 0 { 1.0 } else { 0.42 - 0.1 * f64::from(j) },
                            );
                        }
                        // a turning ring tightens on the landing place
                        let r = 0.42 * (1.7 - 0.7 * s);
                        let ring = world_arc(cam, to, r, -t * 5.0, -t * 5.0 + TAU * 0.82, 22);
                        floor_line(img, drawn, &ring, 2.0, WICKER_DK, 0.4 + 0.6 * s, true);
                    } else if after < 0.36 {
                        // and a ring of dust spreads where it lands
                        let uu = after / 0.36;
                        let ring = world_arc(cam, to, 0.42 + 1.1 * bold::ease_out(uu), 0.0, TAU, 30);
                        floor_line(img, drawn, &ring, 2.6 * (1.0 - uu) + 0.6, WICKER_HI, 1.0 - uu, true);
                        px::chips(img, fl(cam, to), after, 0.34, 10, 20.0, seed(e), WICKER);
                    }
                }
                // ================= the blowpipe: every dart is a little snake, mouth open
                "dart" if live(e.i(3)) => {
                    let (sp, ux, uz) = (e.f(8), e.f(6), e.f(7));
                    let q = [e.f(4) + ux * sp * age, e.f(5) + uz * sp * age];
                    let back = |d: f64| bold::at(cam, q[0] - ux * d, q[1] - uz * d, 0.55);
                    let (a, b) = (back(0.0), back((age * sp).min(0.85)));
                    let (nx, ny) = unit2(a, b);
                    let pts: Vec<P2> = (0..9)
                        .map(|j| {
                            let sj = f64::from(j) / 8.0;
                            let wv = 3.2 * dmath::sin(f64::from(j) * 1.1 - age * 46.0) * (sj * 3.0).min(1.0);
                            (a.0 + (b.0 - a.0) * sj - ny * wv, a.1 + (b.1 - a.1) * sj + nx * wv)
                        })
                        .collect();
                    worm(img, &pts, 5.0, &dart_kind, true, true);
                    if age < 0.08 {
                        let mouth = bold::at(cam, e.f(4), e.f(5), 0.55);
                        px::ring(img, mouth, 3.0 + 70.0 * age, 2.0, bold::WHITE, 0.8);
                    }
                }
                "dart_hit" if age < 0.26 => {
                    let c = bold::at(cam, e.f(4), e.f(5), 0.55);
                    spark(img, c, 7.0, age, 0.2, CHARM);
                    px::chips(img, c, age, 0.26, 4, 14.0, seed(e) + e.i(3) as u64, kind.dorsal);
                }
                "dart_out" if age < 0.26 => {
                    let c = bold::at(cam, e.f(4), e.f(5), 0.4);
                    px::chips(img, c, age, 0.26, 3, 11.0, seed(e) + e.i(3) as u64, kind.dorsal);
                }
                // ================= the bodyguard's strike lands
                "guard" if age < 0.3 && e.i(4) == 1 => {
                    let far = bold::at(
                        cam,
                        me_w[0] + dmath::cos(e.f(3)) * 1.5,
                        me_w[1] + dmath::sin(e.f(3)) * 1.5,
                        0.6,
                    );
                    spark(img, far, 11.0, age - 0.05, 0.2, bold::WHITE);
                    px::chips(img, far, age - 0.05, 0.25, 6, 16.0, seed(e), CHARM);
                }
                // ================= the king, the emperor
                "king" if age < e.f(4) => {
                    let (x, z) = (e.f(5), e.f(6));
                    let base = bold::at(cam, x, z, 0.5);
                    let head = head_of(e.i(3)).unwrap_or(base);
                    // it comes up in a burst of gold
                    if age < 0.5 {
                        let uu = age / 0.5;
                        for j in 0..12 {
                            let a = f64::from(j) * TAU / 12.0 + 0.2;
                            let (r0, r1) = (14.0 + 50.0 * uu, 26.0 + 74.0 * bold::ease_out(uu));
                            px::ink_line(
                                img,
                                (base.0 + dmath::cos(a) * r0, base.1 + dmath::sin(a) * r0 * 0.8),
                                (base.0 + dmath::cos(a) * r1, base.1 + dmath::sin(a) * r1 * 0.8),
                                2.4 * (1.0 - uu) + 0.6,
                                GOLD,
                                1.0 - uu,
                            );
                        }
                        px::chips(img, base, age, 0.5, 14, 40.0, seed(e), GOLD);
                    }
                    // the floor is split round it for as long as it stands
                    let (grow, al) = ((age / 0.25).min(1.0), ((e.f(4) - age) * 3.0).min(1.0));
                    for j in 0..8u64 {
                        let a = j as f64 * TAU / 8.0 + 0.3 * px::rnd(j, 51);
                        let reach = (0.8 + 0.7 * px::rnd(j, 52)) * grow;
                        let mut pts = Vec::new();
                        for q in 0..=4u64 {
                            let sq = 0.38 + (reach - 0.38).max(0.0) * q as f64 / 4.0;
                            let aa = a + 0.22 * (px::rnd(j * 7 + q, 53) - 0.5);
                            pts.push(fl(cam, [x + dmath::cos(aa) * sq, z + dmath::sin(aa) * sq]));
                        }
                        floor_line(img, drawn, &pts, 2.2, CRACK, 0.9 * al, false);
                        floor_line(img, drawn, &pts[..2], 3.4, CRACK, 0.9 * al, false);
                    }
                    let tw = 0.5 + 0.5 * dmath::sin(t * 5.0);
                    px::glint(img, (head.0, head.1 - 13.0), 2.5 + 2.5 * tw, bold::WHITE, 0.9);
                }
                _ => {}
            }
        }
        // the king's own bite
        for e in recent(p, k, t, 0.45) {
            if e.kind == "hit"
                && bold::how(e) == "king"
                && let Some(d) = foe
            {
                let age = t - e.t;
                px::ink_ring(
                    img,
                    d.s,
                    d.rp * (1.0 + 4.0 * bold::ease_out(age / 0.45)),
                    3.5 * (1.0 - age / 0.45) + 0.5,
                    GOLD,
                    1.0 - age / 0.45,
                );
                px::chips(img, d.s, age, 0.45, 14, d.rp * 2.6, seed(e), GOLD);
            }
        }

        // ---- a cobra that has reared but not locked yet: the head of its shadow creeps ahead of it
        for e in recent(p, k, t, 2.0) {
            if fv || e.kind != "fx_rear" || t >= e.t + e.f(4) || locked.iter().any(|l| l.0 == e.i(3) && l.1 >= e.t) {
                continue;
            }
            let bid = e.i(3);
            if head_of(bid).is_none() || foe.is_none() {
                continue;
            }
            let Some(from) = self.cobra_spot(p, f.i, bid) else {
                continue;
            };
            let u = (t - e.t) / e.f(4).max(1e-6);
            let gap = [foe_w[0] - from[0], foe_w[1] - from[1]];
            let far = dmath::hypot(gap[0], gap[1]).max(1e-6);
            let (c, s) = (gap[0] / far, gap[1] / far);
            let len = 0.95 * u * far;
            let at = |along: f64, side: f64| fl(cam, [from[0] + c * along - s * side, from[1] + s * along + c * side]);
            let tip = [at(len + 0.3, 0.0), at(len, 0.4), at(len - 0.4, 0.0), at(len, -0.4)];
            if !on_ball(drawn, tip[0]) && !on_ball(drawn, tip[2]) {
                px::poly(img, &tip, SHADOW, 0.78);
                for sd in [-0.1, 0.1] {
                    px::disc(img, at(len + 0.05, sd), 1.5, RED, 0.5 + 0.5 * u);
                }
            }
        }

        // ---- the dance: every snake holds a ribbon tied round the enemy; they pull them tight to strike
        if let Some((t0, total)) = dance
            && let Some(d) = foe
        {
            let u = ((t - t0) / gather.max(1e-6)).min(1.0);
            let shut = dance_strike.map_or(0.0, |ts| ((t - ts) / (0.5 * beat)).min(1.0));
            let k_in = ((t - t0) / 0.3).min(1.0) * ((t0 + total - t) / 0.2).clamp(0.0, 1.0);
            let cc = if shut > 0.0 { RED } else { GOLD };
            let tight = 1.0 - shut;
            for h in &heads {
                let knot = {
                    let o = unit2(d.s, h.1);
                    (d.s.0 + o.0 * d.rp * 1.15, d.s.1 + o.1 * d.rp * 0.6 + d.rp * 0.1)
                };
                let rib = ribbon(h.1, knot, 16.0 * tight * u, 3.5 * tight, t * 6.0 + h.0 as f64);
                px::polyline(img, &rib, 4.0, bold::INK, 0.85 * k_in);
                px::polyline(img, &rib, 2.0, cc, k_in);
            }
            let sq = 1.3 - 0.25 * shut;
            let band: Vec<P2> = (0..=16)
                .map(|j| {
                    let a = PI * f64::from(j) / 16.0;
                    (
                        d.s.0 - dmath::cos(a) * d.rp * sq,
                        d.s.1 + d.rp * 0.1 + dmath::sin(a) * d.rp * 0.42,
                    )
                })
                .collect();
            px::polyline(img, &band, 5.0, bold::INK, 0.9 * k_in * u);
            px::polyline(img, &band, 2.8, cc, k_in * u);
        }

        // ---- the bodyguard: coiled on top of the Flute like a turban, its head up out of the middle
        if let Some(d) = me {
            let strike = recent(p, k, t, 0.24)
                .filter(|e| e.kind == "guard")
                .last()
                .map(|e| (t - e.t, e.f(3)));
            let tell = recent(p, k, t, 0.3)
                .filter(|e| e.kind == "fx_guard_tell")
                .last()
                .map(|e| ((t - e.t) / e.f(3).max(1e-6)).min(1.0))
                .filter(|_| strike.is_none());
            let (cx, cy, rp) = (d.s.0, d.s.1, d.rp);
            let w = (rp * 0.25).max(4.4);
            let up = tell.unwrap_or(0.0);
            let bob = dmath::sin(t * 3.2) * rp * 0.06;
            let far = strike.map(|(age, aim)| {
                let out = if age < 0.07 {
                    age / 0.07
                } else {
                    (1.0 - (age - 0.07) / 0.17).max(0.0)
                };
                (
                    bold::at(
                        cam,
                        me_w[0] + dmath::cos(aim) * 1.5,
                        me_w[1] + dmath::sin(aim) * 1.5,
                        0.6,
                    ),
                    out,
                )
            });
            for j in 0..3 {
                let off = -rp * (0.56 + 0.27 * f64::from(j));
                let hw = rp * (0.86 - 0.2 * f64::from(j));
                let arc: Vec<P2> = (0..=10)
                    .map(|q| {
                        let a = PI * f64::from(q) / 10.0;
                        (cx - hw * dmath::cos(a), cy + off + rp * 0.15 * dmath::sin(a))
                    })
                    .collect();
                worm(img, &arc, w * 1.1, &kind, false, false);
            }
            // its neck from the coils to its head, which sways at rest or is on its way out to strike
            let root = (cx, cy - rp * 1.3);
            let rest = (
                cx + dmath::sin(t * 2.1) * rp * 0.24 * (1.0 - up),
                cy - rp * (1.85 + 0.4 * up) + bob,
            );
            let head = far.map_or(rest, |(q, out)| {
                (rest.0 + (q.0 - rest.0) * out, rest.1 + (q.1 - rest.1) * out)
            });
            let (nx, ny) = unit2(head, root);
            let neck: Vec<P2> = (0..=5)
                .map(|j| {
                    let s = f64::from(j) / 5.0;
                    let wv = rp * 0.12 * dmath::sin(s * PI * 2.0 + t * 5.0) * 4.0 * s * (1.0 - s);
                    (
                        head.0 + (root.0 - head.0) * s - ny * wv,
                        head.1 + (root.1 - head.1) * s + nx * wv,
                    )
                })
                .collect();
            worm(img, &neck, w, &kind, true, far.is_some() || up > 0.3);
            if let Some(uu) = tell {
                // it has seen something: a ring tightens on its head
                px::ink_ring(img, head, 4.0 + 9.0 * (1.0 - uu), 1.6, RED, 0.5 + 0.5 * uu);
            }
        }
    }
}
