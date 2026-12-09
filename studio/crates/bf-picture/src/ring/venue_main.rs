//! LAB (arena brainstorm round 2, 2026-12-09): Main Event try-outs (`BF_ARENA=AR1+ML1+MM1` and so on). Throwaway
//! code for the idea page; a picked try-out gets built properly.
#![allow(clippy::needless_range_loop)]

use bf_core::dmath;

use super::PictureCtx;
use super::venue::{h2, mix, sc, smooth, vnoise};
use super::venue_draw::{add_lines, add_poly, add_soft, put_disc};
use crate::camera::Cam;
use crate::config::{H, W};
use crate::img::Img;
use crate::scene::{CORNERS, POST_H, to_world};

type V3 = [f64; 3];

impl PictureCtx {
    /// The strongest moment the boards flash for (MB1): its fighter and strength 0 to 1.
    pub(super) fn main_flash(&self, t: f64) -> Option<(usize, f64)> {
        self.venue_moments(t, 0.4)
            .iter()
            .map(|m| (m.1, (m.2.min(1.0)) * (1.0 - (t - m.0) / 0.4)))
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The board text of the Main Event.
    pub(super) fn main_led_text(&self, t: f64) -> Vec<char> {
        let v = self.venue.as_ref().expect("a trial arena");
        let s = if v.m("MB1") && t >= self.t_ko {
            format!("  K.O.  *  {} WINS  *", self.names[self.win])
        } else {
            format!("  {}  VS  {}  *", self.names[0], self.names[1])
        };
        s.chars().collect()
    }

    /// Main Event try-outs drawn into the air before the bloom.
    pub(super) fn main_air(&self, img: &mut Img<f64>, cam: &Cam, t: f64) {
        let v = self.venue.as_ref().expect("a trial arena");
        let g = &self.show.grid;
        let ctr = cam.wp(&[to_world(0.0, 0.0, 0.0)])[0];
        if v.m("ML1") {
            // a lighting truss over the ring: four beams down onto the canvas, swinging on the bar, a hit pulls
            // them onto the hitter's colour
            let sw = 2.0 * dmath::PI * t / (2.0 * g.bar);
            let flash = self.main_flash(t);
            for b in 0..4 {
                let k = if b % 2 == 0 { 0 } else { 1 };
                let mut col = mix(self.col[k], [255.0, 250.0, 240.0], 0.45);
                if let Some((who, f)) = flash {
                    col = mix(col, mix(self.col[who], [255.0; 3], 0.3), f);
                }
                let src_x = 40.0 + 93.0 * b as f64;
                let ph = b as f64 * 1.3;
                let tx = ctr.0 + 70.0 * dmath::sin(sw + ph);
                let ty = ctr.1 + 46.0 * dmath::cos(sw * 0.7 + ph);
                let r = 34.0;
                let beam = [(src_x - 6.0, -20.0), (src_x + 6.0, -20.0), (tx + r, ty), (tx - r, ty)];
                let pulse = 0.85 + 0.15 * g.beat_pulse(t, 0.18, 0.1);
                add_poly(img, &beam, col, 0.11 * pulse, &|_, y| {
                    0.5 + 0.5 * (y / ty).clamp(0.0, 1.0)
                });
                // the pool on the canvas
                for py_ in (ty - r * 0.6).max(0.0) as usize..((ty + r * 0.6).min(H as f64 - 1.0)) as usize {
                    for px in (tx - r).max(0.0) as usize..((tx + r).min(W as f64 - 1.0)) as usize {
                        let d = dmath::pow((px as f64 - tx) / r, 2.0) + dmath::pow((py_ as f64 - ty) / (r * 0.6), 2.0);
                        if d < 1.0 {
                            let w = 0.45 * smooth(1.0, 0.5, d) * pulse;
                            let p = img.px_mut(px, py_);
                            for c in 0..3 {
                                p[c] += p[c] * w * col[c] / 255.0;
                            }
                        }
                    }
                }
            }
            // the truss itself, at the top edge
            let tr: Vec<(Vec<(f64, f64)>, u32)> = vec![
                (vec![(0.0, 3.0), (W as f64, 3.0)], 2),
                (vec![(0.0, 9.0), (W as f64, 9.0)], 1),
            ];
            add_lines(img, &tr, [70.0, 70.0, 80.0], 1.0);
            for b in 0..4 {
                add_soft(img, 40.0 + 93.0 * b as f64, 6.0, 10.0, [255.0, 250.0, 235.0], 0.9);
            }
        }
        if v.m("ML2") {
            // lasers from the far corners fanning over the crowd in the fighters' colours, faster in the final
            // stretch, a sweep on each ability
            let fin = self.arena_fx.fin(t);
            let sp = 0.35 + 0.5 * fin;
            for (k, (ox, oy)) in [(0usize, (-10.0, 150.0)), (1usize, (370.0, 150.0))] {
                let col = mix(self.col[k], [255.0; 3], 0.25);
                let dir = if k == 0 { 1.0 } else { -1.0 };
                let mut lines = Vec::new();
                for q in 0..6 {
                    let a = -0.55 + 0.22 * q as f64 + 0.35 * dmath::sin(2.0 * dmath::PI * sp * t + k as f64 * 2.0);
                    let len = 330.0;
                    let end = (ox + dir * len * dmath::cos(a), oy - len * dmath::sin(a) * 0.45 + 60.0);
                    lines.push((vec![(ox, oy), end], 1));
                }
                let on = 0.55 + 0.45 * g.beat_pulse(t, 0.2, 0.1);
                add_lines(img, &lines, col, 0.9 * on);
                add_soft(img, ox.clamp(0.0, 359.0), oy, 16.0, col, 0.8);
                // the same from the near side
                let mut low = Vec::new();
                for q in 0..5 {
                    let a = -0.4 + 0.2 * q as f64 + 0.3 * dmath::sin(2.0 * dmath::PI * sp * 0.8 * t + 1.0 + k as f64);
                    let ox2 = if k == 0 { -10.0 } else { 370.0 };
                    let end = (ox2 + dir * 330.0 * dmath::cos(a), 560.0 + 330.0 * dmath::sin(a) * 0.3);
                    low.push((vec![(ox2, 560.0), end], 1));
                }
                add_lines(img, &low, col, 0.8 * on);
            }
        }
        if v.m("ML3") {
            // the house dark: a tight cone of white straight down onto the ring
            let r = 150.0;
            for py_ in 0..H {
                for px in 0..W {
                    let d = (dmath::pow((px as f64 - ctr.0) / r, 2.0)
                        + dmath::pow((py_ as f64 - ctr.1) / (r * 0.75), 2.0))
                    .sqrt();
                    let lit = smooth(1.15, 0.7, d);
                    let mul = 1.0 - 0.5 * (1.0 - lit) + 0.12 * lit;
                    let p = img.px_mut(px, py_);
                    for c in 0..3 {
                        p[c] *= mul;
                    }
                }
            }
        }
        if v.m("MM1") {
            self.cold_sparks(img, cam, t);
        }
    }

    /// Cold-spark fountains from the four posts on every ability and the K.O. (MM1).
    fn cold_sparks(&self, img: &mut Img<f64>, cam: &Cam, t: f64) {
        let v = self.venue.as_ref().expect("a trial arena");
        let mut bursts: Vec<(f64, f64)> = vec![(self.t_ko, 2.6)];
        for e in &self.rec.events {
            if e.kind == "ability" {
                bursts.push((e.t, 1.2));
            }
        }
        for (bi, &(t0, dur)) in bursts.iter().enumerate() {
            let dt = t - t0;
            if !(0.0..dur + 0.8).contains(&dt) {
                continue;
            }
            for c in 0..4 {
                let s = cam.wp(&[v.post_top(c)])[0];
                let n = 130;
                for q in 0..n {
                    let born = h2(q, (bi * 4 + c) as i64) * dur;
                    let age = dt - born;
                    if !(0.0..0.8).contains(&age) {
                        continue;
                    }
                    let vx = (h2(q, 77 + c as i64) - 0.5) * 90.0;
                    let vy = -(240.0 + 140.0 * h2(q, 91));
                    let x = s.0 + vx * age;
                    let y = s.1 - 3.0 + vy * age + 420.0 * age * age;
                    let life = 1.0 - age / 0.8;
                    let col = mix([255.0, 214.0, 140.0], [255.0, 255.0, 250.0], life);
                    add_soft(img, x, y, 3.2, col, 1.3 * life);
                    if life > 0.6 {
                        put_disc(img, x, y, 0.9, [255.0, 255.0, 255.0], 1.0);
                    }
                }
                add_soft(
                    img,
                    s.0,
                    s.1 - 2.0,
                    26.0,
                    [255.0, 230.0, 170.0],
                    0.9 * smooth(dur + 0.4, 0.0, dt),
                );
            }
        }
    }

    /// Main Event try-outs drawn over everything but the HUD.
    pub(super) fn main_front(&self, img: &mut Img<f64>, cam: &Cam, t: f64) {
        let v = self.venue.as_ref().expect("a trial arena");
        if v.m("MM3") {
            // the K.O. blackout: the house snaps dark and one white spot finds the winner
            let dt = t - self.t_ko;
            if dt >= 0.0 {
                let k = smooth(0.0, 0.25, dt) * (1.0 - smooth(3.6, 4.6, dt));
                let p = self.p_ko[self.win];
                let s = cam.wp(&[to_world(p[0], p[1], 0.0)])[0];
                let r = 46.0;
                for py_ in 0..H {
                    for px in 0..W {
                        let d = (dmath::pow((px as f64 - s.0) / r, 2.0)
                            + dmath::pow((py_ as f64 - s.1) / (r * 0.8), 2.0))
                        .sqrt();
                        let lit = smooth(1.15, 0.8, d);
                        let mul = 1.0 - k * 0.78 * (1.0 - lit) + k * 0.25 * lit;
                        let px_ = img.px_mut(px, py_);
                        for c in 0..3 {
                            px_[c] *= mul;
                        }
                    }
                }
                // its beam from above
                let beam = [(s.0 - 8.0, -10.0), (s.0 + 8.0, -10.0), (s.0 + r, s.1), (s.0 - r, s.1)];
                add_poly(img, &beam, [255.0, 252.0, 240.0], 0.07 * k, &|_, _| 1.0);
            }
        }
        let wc = self.col[self.win];
        if v.m("MM2") {
            self.main_streamers(img, t, wc);
        } else {
            // gold confetti at the K.O. (AR1)
            self.main_confetti(
                img,
                t,
                &[[255.0, 210.0, 90.0], [255.0, 240.0, 200.0], [230.0, 180.0, 60.0]],
            );
        }
    }

    fn main_confetti(&self, img: &mut Img<f64>, t: f64, cols: &[V3]) {
        let dt = t - self.t_ko;
        if !(0.0..5.0).contains(&dt) {
            return;
        }
        for q in 0..220 {
            let (a, b, c) = (h2(q, 1), h2(q, 2), h2(q, 9));
            let x = a * 380.0 - 10.0 + 14.0 * dmath::sin(dt * 2.0 + c * 20.0);
            let y = -20.0 - b * 260.0 + dt * (90.0 + 60.0 * c);
            if !(0.0..H as f64).contains(&y) {
                continue;
            }
            let spin = dmath::sin(dt * 8.0 + c * 30.0);
            put_disc(
                img,
                x,
                y,
                1.0 + 1.2 * spin.abs(),
                sc(cols[q as usize % cols.len()], 0.6 + 0.4 * spin.abs()),
                0.95,
            );
        }
    }

    /// Confetti and long curling streamers in the winner's colour (MM2), fired from the four post tops' side of
    /// the frame.
    fn main_streamers(&self, img: &mut Img<f64>, t: f64, wc: V3) {
        let dt = t - self.t_ko;
        if !(0.0..5.0).contains(&dt) {
            return;
        }
        let lite = mix(wc, [255.0; 3], 0.45);
        self.main_confetti(img, t, &[wc, lite, [255.0, 255.0, 255.0]]);
        for q in 0..26i64 {
            let (a, b, c) = (h2(q, 31), h2(q, 32), h2(q, 33));
            let x0 = a * 360.0;
            let y0 = -40.0 - b * 200.0 + dt * (70.0 + 30.0 * c);
            let col = if q % 3 == 0 { lite } else { wc };
            let mut pts = Vec::new();
            for s in 0..14 {
                let u = s as f64 / 13.0;
                let y = y0 - u * 46.0;
                let x = x0 + 7.0 * dmath::sin(u * 7.0 + dt * 3.0 + c * 9.0);
                pts.push((x, y));
            }
            if pts.iter().all(|p| p.1 < 0.0 || p.1 >= H as f64) {
                continue;
            }
            let shade = 0.75 + 0.25 * vnoise(dt * 3.0, c * 10.0);
            super::venue_draw::blend(img, &[], &[(pts, 2)], sc(col, shade), 0.9);
        }
    }
}

/// Unused corner helper kept for the build.
#[allow(dead_code)]
fn _post(c: usize) -> [f64; 3] {
    let cc = CORNERS[c];
    let mut p = to_world(cc[0], cc[1], 0.0);
    p[1] += POST_H;
    p
}
