//! FLUTE's second form, the crisp marks on the finished picture: the bodyguard coiled on the Flute like a turban,
//! the blowpipe's snake darts, the dance's ribbons and the emperor's entrance, all in crystal (`form2_crystal.rs`,
//! which also draws the strike's marks and the thrown basket). See `form2.rs`.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::px;
use bf_picture::look::{DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;

use super::FluteLook;
use super::crystal;
use super::form2::{BACK, CRACK, GOLD, P2, fl, floor_line, recent, ribbon, unit2};
use super::snake;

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
                    if age < 0.07 {
                        crystal::flash(img, c, 6.0, 1.0);
                    }
                    let cols = [bold::WHITE, bold::GOLD];
                    crystal::shards(img, c, age, 0.28, 4, 16.0, seed(e) + e.i(3) as u64, &cols, 2.5);
                }
                "dart_out" if age < 0.3 => {
                    let c = bold::at(cam, e.f(4), e.f(5), 0.4);
                    let cols = [bold::pale(col)];
                    crystal::shards(img, c, age, 0.3, 3, 11.0, seed(e) + e.i(3) as u64, &cols, 2.0);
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

        self.crystal_ink(p, img, f, drawn);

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

        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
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
                    crystal::dart(img, &pts, 5.0);
                    if age < 0.06 {
                        crystal::flash(img, bold::at(cam, e.f(4), e.f(5), 0.55), 5.0, 1.0);
                    }
                }
                // ================= the bodyguard's strike lands
                "guard" if age < 0.3 && e.i(4) == 1 => {
                    let far = bold::at(
                        cam,
                        me_w[0] + dmath::cos(e.f(3)) * 1.5,
                        me_w[1] + dmath::sin(e.f(3)) * 1.5,
                        0.6,
                    );
                    if (0.05..0.12).contains(&age) {
                        crystal::flash(img, far, 8.0, 1.0);
                    }
                    let cols = [bold::WHITE, [150.0, 170.0, 226.0]];
                    crystal::shards(img, far, age - 0.05, 0.25, 6, 18.0, seed(e), &cols, 3.5);
                }
                // ================= the king, the emperor
                "king" if age < e.f(4) => {
                    let (x, z) = (e.f(5), e.f(6));
                    let base = bold::at(cam, x, z, 0.5);
                    let head = head_of(e.i(3)).unwrap_or(base);
                    // it comes up in a burst of gold crystal
                    if age < 0.1 {
                        crystal::flash(img, base, 16.0, 1.0);
                    }
                    let cols = [GOLD, bold::WHITE, [196.0, 120.0, 30.0]];
                    crystal::shards(img, base, age, 0.55, 14, 70.0, seed(e), &cols, 6.0);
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
        // ---- the dance: every snake holds a ribbon tied round the enemy; they pull them tight to strike
        if let Some((t0, total)) = dance
            && let Some(d) = foe
        {
            let u = ((t - t0) / gather.max(1e-6)).min(1.0);
            let shut = dance_strike.map_or(0.0, |ts| ((t - ts) / (0.5 * beat)).min(1.0));
            let k_in = ((t - t0) / 0.3).min(1.0) * ((t0 + total - t) / 0.2).clamp(0.0, 1.0);
            let tight = 1.0 - shut;
            for h in &heads {
                let knot = {
                    let o = unit2(d.s, h.1);
                    (d.s.0 + o.0 * d.rp * 1.15, d.s.1 + o.1 * d.rp * 0.6 + d.rp * 0.1)
                };
                let rib = ribbon(h.1, knot, 16.0 * tight * u, 3.5 * tight, t * 6.0 + h.0 as f64);
                crystal::ribbon(img, &rib, 2.2, t * 5.0 + h.0 as f64, shut > 0.0, k_in);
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
            crystal::ribbon(img, &band, 3.0, t * 3.0, shut > 0.0, k_in * u);
        }

        // ---- the bodyguard: a crystal cobra coiled on top of the Flute like a turban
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
            let tb = crystal::Turban {
                up: tell.unwrap_or(0.0),
                strike: strike.map(|(age, aim)| {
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
                }),
                duck: self.flinch_k(t),
                win: 0.0,
            };
            crystal::turban(img, &d, t, beat, &snake::cobra(), &tb);
        }
    }
}
