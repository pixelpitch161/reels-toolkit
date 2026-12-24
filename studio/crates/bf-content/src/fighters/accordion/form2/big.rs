//! THE BIG SQUEEZE: the video is the bellows. Two boards as tall as the phone come in over its edges and shut it,
//! with the fight in it; it is the clasp; click, and it bursts open.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::config::{H, W};
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::look::DrawnBall;
use bf_picture::ui::{HudPart, HudSide, NameFace};

use super::super::when::big as when;
use super::fold::Fold;
use super::kit::{P2, lerp, rnd, ss};
use super::pose::Scene;
use super::px::{CHROME, INK, Layer, RIDGE, STRAP, WHITE, dimmed};

/// How far the boards are from the middle: off the picture, just in it, and at each end of the squeezes.
const OFF: f64 = 206.0;
const IN: f64 = 170.0;
const HALVES: [f64; 4] = [110.0, 152.0, 80.0, 112.0];
const SHUT: f64 = 31.0;

/// The squeeze of a fight, if there is one.
#[derive(Clone, Copy, Debug)]
struct One {
    t0: f64,
    /// When it burst open.
    burst: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Big {
    all: Vec<One>,
    beat: f64,
}

impl Big {
    pub(super) fn read(&mut self, e: &Event) {
        match e.kind.as_str() {
            "accd_start" => {
                self.all.push(One {
                    t0: e.f(3),
                    burst: None,
                });
                self.beat = e.f(4);
            }
            "accd_burst" => {
                if let Some(o) = self.all.last_mut() {
                    o.burst = Some(e.t);
                }
            }
            _ => {}
        }
    }

    fn last(&self, t: f64) -> Option<(One, f64)> {
        let o = *self.all.iter().rev().find(|o| o.t0 <= t)?;
        Some((o, (t - o.t0) / self.beat.max(0.1)))
    }

    /// Whether it is shut, with itself as the clasp.
    pub(super) fn shut(&self, t: f64) -> bool {
        self.last(t)
            .is_some_and(|(_, b)| (when::SHUT + 0.3..when::BURST).contains(&b))
    }

    /// The video's folds at `t`, if it is squeezed.
    fn fold(&self, t: f64) -> Option<(Fold, f64)> {
        let (o, b) = self.last(t)?;
        if b < when::HANDS || b > when::BURST + 1.2 || (b >= when::BURST && o.burst.is_none()) {
            return None;
        }
        let push = |a: f64, z: f64, from: f64, long: f64| lerp(a, z, ss(from, from + long, b));
        let mut h = push(OFF, IN, when::HANDS, 0.55);
        h = push(h, HALVES[0], when::SQUEEZES[0], 0.65);
        h = push(h, HALVES[1], when::OPENS[0], 0.6);
        h = push(h, HALVES[2], when::SQUEEZES[1], 0.65);
        h = push(h, HALVES[3], when::OPENS[1], 0.55);
        let u = ((b - when::SHUT) / 0.45).clamp(0.0, 1.0);
        h = lerp(h, SHUT, u * u);
        let mut mid = 0.5 * W as f64;
        if b > when::ROCKS[0] - 0.1 && b < when::CLICK {
            // left, right
            let fade = ss(when::CLICK, when::CLICK - 0.3, b);
            mid += 17.0 * dmath::sin(PI * (b - when::ROCKS[0] + 0.1) / 0.55) * fade;
        }
        if b > when::CLICK && b < when::BURST {
            // it can't hold it any more
            let u = (b - when::CLICK) / (when::BURST - when::CLICK);
            h += 5.0 * u * u + (0.5 + 1.5 * u) * dmath::sin(TAU * 13.0 * t);
        }
        if b >= when::BURST {
            let u = ((b - when::BURST) / 0.6).clamp(0.0, 1.0);
            h = lerp(SHUT + 5.0, OFF, 1.0 - (1.0 - u) * (1.0 - u));
            if u >= 1.0 {
                return None;
            }
        }
        Some((Fold::new(h, mid), b))
    }

    /// Folds the finished picture. `spots` are the pixels of whoever is folded in it and his number (they are not
    /// squeezed with the rest).
    pub(super) fn over(&self, s: &Scene<'_>, img: &mut Img<u8>, drawn: &[DrawnBall], foe: Option<(Layer, P2)>) {
        let t = s.f.t.min(s.p.t_ko);
        self.creases(t, img);
        let Some((fold, b)) = self.fold(t) else {
            return;
        };
        let src = img.data.clone();
        // the notes: a chord a squeeze, on both boards
        let chord = |from: f64, i: i64, n: u64| -> f64 {
            let on = ss(from, from + 0.06, b) * (1.0 - ss(from + 0.7, from + 0.86, b));
            if on > 0.0 && (0..3).any(|k| 9 + (rnd(n, k) * 6.0) as i64 == i) {
                on
            } else {
                0.0
            }
        };
        fold.lay(img, |side, i| {
            let i = if side == 0 { i / 3 } else { i };
            when::SQUEEZES
                .iter()
                .chain(&when::OPENS)
                .chain([&when::SHUT])
                .enumerate()
                .map(|(j, x)| chord(*x, i, 40 + j as u64 + 9 * side as u64))
                .fold(0.0, f64::max)
        });
        if (when::SHUT + 0.2..when::BURST).contains(&b) {
            self.strap(s, img, &fold, b);
        }
        if self.shut(t) {
            // he is on end between the boards, and looks out of the clasp above and below
            let c = s.me_px();
            let on = ss(when::SHUT + 0.3, when::SHUT + 0.42, b);
            super::foe::squashed(s, (c.0 + fold.mid - 0.5 * W as f64, c.1), b).lay(img, on);
        }
        // the two of them are as they were: they are not of paper
        let c = img.c;
        let mut back = |x: i64, y: i64, dx: i64| {
            let to = x + dx;
            if x < 0 || y < 0 || to < 0 || x >= W as i64 || to >= W as i64 || y >= H as i64 {
                return;
            }
            let (i, j) = ((y as usize * W + x as usize) * c, (y as usize * W + to as usize) * c);
            img.data[j..j + 3].copy_from_slice(&src[i..i + 3]);
        };
        if let Some((l, num)) = foe.filter(|_| !self.shut(t)) {
            let mid = l.middle();
            let dx = (fold.x(mid) - mid).round() as i64;
            for i in l.spots() {
                back((i % W) as i64, (i / W) as i64, dx);
            }
            for y in -5..=5 {
                for x in -12..=12 {
                    back(num.0.round() as i64 + x, num.1.round() as i64 + y, dx);
                }
            }
        }
        for d in drawn {
            let r = 1.28 * d.rp;
            let dx = (fold.x(d.s.0) - d.s.0).round() as i64;
            let n = r.ceil() as i64;
            for y in -n..=n {
                for x in -n..=n {
                    if dmath::hypot(x as f64, y as f64) <= r {
                        back(d.s.0.round() as i64 + x, d.s.1.round() as i64 + y, dx);
                    }
                }
            }
        }
        if b >= when::CLICK {
            self.click(s, img, b);
        }
    }

    /// The strap over the shut bellows; its ball is the button of it.
    fn strap(&self, s: &Scene<'_>, img: &mut Img<u8>, fold: &Fold, b: f64) {
        let y = s.me_px().1;
        let on = ss(when::SHUT + 0.2, when::SHUT + 0.42, b);
        let open = ss(when::CLICK, when::CLICK + 0.25, b);
        let mut l = Layer::new();
        for side in [-1.0, 1.0] {
            let end = fold.mid + side * (fold.half + 33.0);
            // it comes over from both sides, and springs back when it is open
            let from = fold.mid + side * lerp(fold.half + 20.0, 0.0, on);
            let from = lerp(from, fold.mid + side * (fold.half + 12.0), open);
            let tip = -16.0 * open;
            let q = |x: f64, up: f64, dy: f64| (x, y + dy + up);
            l.fill(
                &[
                    q(from, tip, -11.0),
                    q(end, 0.0, -11.0),
                    q(end, 0.0, 11.0),
                    q(from, tip, 11.0),
                ],
                STRAP,
            );
            l.line(q(from, tip, -8.5), q(end, 0.0, -8.5), 2.0, dimmed(STRAP, 1.6));
            l.line(q(from, tip, 7.5), q(end, 0.0, 7.5), 1.0, [236.0, 190.0, 130.0]);
            l.oval((end - side * 8.0, y), 4.4, 4.4, CHROME);
            l.oval((end - side * 8.0, y), 1.6, 1.6, INK);
        }
        l.outline(INK);
        l.shade(img, 3, 7, 0.4);
        l.lay(img, 1.0);
    }

    /// Click; and the bang.
    fn click(&self, s: &Scene<'_>, img: &mut Img<u8>, b: f64) {
        let c = s.me_px();
        let mut l = Layer::new();
        let u = (b - when::CLICK) / 0.5;
        if (0.0..1.0).contains(&u) {
            super::hug::burst(&mut l, c, 24.0, 0.6, u, 8, WHITE, 0.4);
        }
        let u = (b - when::BURST) / 0.8;
        if (0.0..1.0).contains(&u) {
            super::hug::burst(&mut l, c, 34.0 + 90.0 * u, 2.4, u, 16, WHITE, 0.2);
            super::hug::burst(&mut l, c, 20.0 + 60.0 * u, 2.0, u, 12, RIDGE, 0.5);
        }
        l.outline(INK);
        l.lay(img, 1.0);
    }

    /// Paper that has been folded once: for a while the creases are still to be seen.
    fn creases(&self, t: f64, img: &mut Img<u8>) {
        let Some((One { burst: Some(at), .. }, _)) = self.last(t) else {
            return;
        };
        let a = 0.34 * (1.0 - ss(1.0, 6.0, t - at));
        if t < at || a < 0.01 {
            return;
        }
        let c = img.c;
        for i in 1..16 {
            let x = (i as f64 * W as f64 / 16.0).round() as usize;
            for y in 0..H {
                for (dx, k) in [(0, 1.0 - a), (1, 1.0 + 0.6 * a)] {
                    let j = (y * W + x + dx) * c;
                    for v in &mut img.data[j..j + 3] {
                        *v = (f64::from(*v) * k).min(255.0) as u8;
                    }
                }
            }
        }
    }

    /// Since the squeeze its enemy's name has pleats, beside his health bar.
    pub(super) fn hud(&self, img: &mut Img<u8>, part: HudPart, at: &HudSide<'_>, t: f64) -> bool {
        let Some((One { burst: Some(burst), .. }, _)) = self.last(t) else {
            return false;
        };
        if part != HudPart::Name || t < burst {
            return false;
        }
        // it was as thin as a thumb, and springs back until its letters touch; every letter is a pleat of its own, one
        // up, one down, one in the light, one in the shade
        let age = t - burst;
        let open = 1.0 - 0.7 * dmath::exp(-age / 0.2) * dmath::cos(TAU * 3.0 * age).abs();
        if at.face != NameFace::Small {
            pleats(img, at, open);
            return true;
        }
        let m = font::text_mask(&at.f.name, 1);
        let wide = ((m.w as f64 * open).round() as i64).max(8);
        let x0 = if at.side == 0 {
            i64::from(at.bar.0)
        } else {
            i64::from(at.bar.1) - wide + 1
        };
        let col = at.col.map(f64::from);
        let adv = font::ADV as usize;
        for pass in 0..2 {
            for x in 0..wide {
                let sx = (((x as f64 + 0.5) / wide as f64 * m.w as f64) as usize).min(m.w - 1);
                let lit = (sx / adv).is_multiple_of(2);
                for y in 0..m.h {
                    if m.data[y * m.w + sx] == 0 {
                        continue;
                    }
                    let (px, py) = (x0 + x, i64::from(at.y) + y as i64 - i64::from(lit));
                    if pass == 0 {
                        for (ox, oy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1)] {
                            dab(img, px + ox, py + oy, font::OUTLINE.map(f64::from));
                        }
                    } else {
                        dab(img, px, py, if lit { col } else { dimmed(col, 0.66) });
                    }
                }
            }
        }
        true
    }
}

/// The pleated name in the big letters an arena may have it in, `open` of its width.
fn pleats(img: &mut Img<u8>, at: &HudSide<'_>, open: f64) {
    let near = |x: i32| (f64::from(x) * open).round() as i32;
    let mut x = 0;
    let left = if at.side == 0 {
        at.bar.0
    } else {
        at.bar.1 - near(at.face.width(&at.f.name))
    };
    for (i, ch) in at.f.name.chars().enumerate() {
        let lit = i % 2 == 0;
        let shade = |c: [u8; 3]| {
            if lit {
                c
            } else {
                dimmed(c.map(f64::from), 0.66).map(|v| v as u8)
            }
        };
        let to = (left + near(x), at.y - i32::from(lit));
        at.face.letter(img, ch, to, shade(at.col), shade(at.foot));
        x += at.face.step(ch);
    }
}

fn dab(img: &mut Img<u8>, x: i64, y: i64, c: [f64; 3]) {
    if x < 0 || y < 0 || x >= W as i64 || y >= H as i64 {
        return;
    }
    let i = (y as usize * W + x as usize) * img.c;
    for (n, v) in c.iter().enumerate() {
        img.data[i + n] = v.clamp(0.0, 255.0) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_core::event::Value;

    fn event(t: f64, kind: &str, rest: &[f64]) -> Event {
        let mut fields = vec![Value::Int(0)];
        fields.extend(rest.iter().map(|x| Value::Float(*x)));
        Event {
            t,
            kind: kind.to_string(),
            fields,
        }
    }

    /// Two squeezes, shut, and open for good at the burst: never a jump of the boards on the way there.
    #[test]
    fn the_video_is_squeezed_twice_and_shut_and_bursts_open() {
        const BEAT: f64 = 0.4;
        let mut big = Big::default();
        big.read(&event(10.0, "accd_start", &[10.0, BEAT]));
        let half = |big: &Big, b: f64| big.fold(10.0 + BEAT * b).map(|f| f.0.half);
        let at = |b: f64| half(&big, b).unwrap();
        assert!(half(&big, when::HANDS - 0.1).is_none());
        let [a, b, c, d] = [when::SQUEEZES[0], when::OPENS[0], when::SQUEEZES[1], when::OPENS[1]].map(|x| at(x + 0.9));
        assert!(a < b && c < a && c < d && d < b, "{a} {b} {c} {d}");
        assert!((at(when::ROCKS[0]) - SHUT).abs() < 1e-9 && big.shut(10.0 + BEAT * when::ROCKS[0]));
        let mut x = when::HANDS + 0.01;
        while x + 0.04 < when::BURST {
            assert!((at(x + 0.04) - at(x)).abs() < 16.0, "a jump at beat {x}");
            x += 0.04;
        }
        // broken off, it is simply gone; burst, it flies open
        assert!(half(&big, when::BURST + 0.1).is_none());
        big.read(&event(10.0 + BEAT * when::BURST, "accd_burst", &[0.0, 0.0]));
        assert!(half(&big, when::BURST + 0.1).unwrap() > SHUT + 5.0);
        assert!(half(&big, when::BURST + 0.65).is_none() && !big.shut(10.0 + BEAT * (when::BURST + 0.1)));
    }
}
