//! The Main Event's own touches (round 2 picks MB1, MM1, MM2; MR1, MK1 and MK2 are in `venue_draw`): the boards'
//! text and flashes, cold sparks from the posts, and the winner's confetti and streamers.
#![allow(clippy::needless_range_loop)]

use bf_core::dmath;

use super::PictureCtx;
use super::venue::{h2, mix, sc, smooth, vnoise};
use super::venue_draw::{add_soft, put_disc};
use crate::camera::Cam;
use crate::config::H;
use crate::img::Img;

type V3 = [f64; 3];

impl PictureCtx {
    /// The strongest moment the boards flash for (MB1): its fighter and strength 0 to 1.
    pub(super) fn main_flash(&self, t: f64) -> Option<(usize, f64)> {
        self.venue_moments(t, 0.4)
            .iter()
            .map(|m| (m.1, (m.2.min(1.0)) * (1.0 - (t - m.0) / 0.4)))
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The Main Event boards' text (MB1): the two names as the video shows them (the HORN is the FRENCH HORN), then
    /// the winner after the K.O. Never the app's name.
    pub(super) fn main_led_text(&self, t: f64) -> Vec<char> {
        let name = |k: usize| crate::names::drawn(&self.names[k]);
        let s = if t >= self.t_ko {
            format!("  K.O.  *  {} WINS  *", name(self.win))
        } else {
            format!("  {}  VS  {}  *", name(0), name(1))
        };
        s.chars().collect()
    }

    /// Cold-spark fountains from the four posts on every ability and the K.O. (MM1).
    pub(super) fn cold_sparks(&self, img: &mut Img<f64>, cam: &Cam, t: f64) {
        let v = self.venue.as_ref().expect("an arena");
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

    /// The Main Event's front layer (MM2): the K.O. confetti and streamers in the winner's colour.
    pub(super) fn main_front(&self, img: &mut Img<f64>, t: f64) {
        self.main_streamers(img, t, self.col[self.win]);
    }

    fn main_confetti(&self, img: &mut Img<f64>, t: f64, cols: &[V3]) {
        let dt = t - self.t_ko;
        // (a winner with its own confetti) the arena's paper is left out
        if !(0.0..5.0).contains(&dt) || self.looks.get(self.win).is_some_and(|l| l.own_confetti()) {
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
