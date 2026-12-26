//! The bandana by itself: thrown, on the enemy, on a corner post, on its way home. And the post, which bends under it.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::img::Img;
use bf_picture::scene::POST_H;

use super::super::act::{Eyes, Holder, Scene};
use super::super::blows::back_of_head;
use super::super::can::{Can, PLAIN, Paper, Shade, step};
use super::super::gear::corner;
use super::super::kit::{P2, arc, dist, lerp, lerp_p, pop, spring, ss};
use super::super::props::Bandana;
use super::{HOLD, Joke, YourTurn};

impl YourTurn {
    /// Where the bandana is when nobody wears it: its middle, how far it is turned, how big.
    pub(super) fn cloth(&self, s: &Scene<'_>, j: &Joke) -> Option<(P2, f64, f64)> {
        let t = s.t;
        let over = |kk: usize, up: f64| {
            let (c, r) = s.ball(kk);
            (c.0, c.1 - r * up)
        };
        let (t1, lands, to) = j.throw?;
        if t < t1 {
            // over its head, once round like a lasso
            let u = ss(j.t0 + 0.06, t1, t);
            if s.pose.eyes == Eyes::Blind {
                return None;
            }
            let c = over(s.k, lerp(0.7, 1.9, pop((u / 0.4).min(1.0))));
            let a = TAU * (1.3 * u + 0.5);
            return Some((
                (c.0 + 13.0 * dmath::cos(a), c.1 + 5.0 * dmath::sin(a)),
                0.5 * dmath::sin(a),
                1.0,
            ));
        }
        if t < lands && j.wrap.is_none_or(|w| t < w.0) {
            // (the last bit of the way is to whom it really wraps)
            let u = ((t - t1) / (lands - t1)).clamp(0.0, 1.0);
            let me = s.px(s.was(s.k, t1), 1.7);
            let mark = match j.wrap {
                Some((_, Some(i))) => s.px(corner(i), 0.8 * POST_H),
                Some((_, None)) => {
                    let c = s.ball(1 - s.k).0;
                    lerp_p(s.px(to, 0.9), (c.0, c.1 - 11.0), ss(0.3, 0.9, u))
                }
                None => s.px(to, 0.9),
            };
            return Some((arc(me, mark, 16.0, u), 2.5 * TAU * u, 1.0));
        }
        let wearer = match j.wrap? {
            (_, Some(i)) => {
                let top = s.px(corner(i), 0.8 * POST_H);
                (top, j.home?.0)
            }
            (_, None) => {
                let t2 = j.bonk?.0 + 0.7 * HOLD;
                if t < t2 {
                    return None;
                }
                let up = back_of_head(s, t2, 26.0);
                let u = t - t2;
                // it pops off as high as it can
                let high = 52.0 * (1.0 - (1.0 - (u / 0.3).min(1.0)) * (1.0 - (u / 0.3).min(1.0)));
                ((up.0, up.1 - high), t2)
            }
        };
        let (from, off) = wearer;
        let (leaves, there, _) = j.home?;
        if t < off || t >= there {
            return None;
        }
        let u = ss(leaves, there, t);
        let c = over(s.k, 0.5);
        Some((arc(from, c, 20.0, u), 1.6 * TAU * (t - off), 1.0))
    }

    /// The bandana on a post.
    pub(super) fn on_post(&self, s: &Scene<'_>, j: &Joke) -> Option<Bandana> {
        let (t1, i) = (j.wrap?.0, j.wrap?.1?);
        let gone = j.home.map_or(j.ends, |h| h.0);
        if !(t1..gone).contains(&s.t) {
            return None;
        }
        let age = s.t - t1;
        let round = 1.0 - ss(0.0, 0.5, age);
        let me = s.px(s.me, 0.0);
        let at = self.post_top(s, j, i, 0.8);
        let face = dmath::atan2(me.1 - at.1, me.0 - at.0) + 3.0 * TAU * round * round;
        let b = Bandana::on(at, face);
        Some(Bandana {
            at,
            w: 25.0 * pop((age / 0.16).min(1.0)),
            h: 11.0,
            tail: 24.0,
            wave: 9.0 * s.t,
            ..b
        })
    }

    // ------------------------------------------------------------ the post that bends

    /// How far post `i` is bent at `t` (1: as far as it goes; under 0 the other way), and which way on the picture (pixels).
    pub(super) fn bent(&self, s: &Scene<'_>, j: &Joke) -> Option<(i64, f64, P2)> {
        let (t1, i, lets) = j.bend?;
        let age = s.t - lets;
        if s.t < t1 || age > 1.2 {
            return None;
        }
        let k = if age < 0.0 {
            let u = ((s.t - t1) / (lets - t1)).clamp(0.0, 1.0);
            // it creaks: further, and further, and it trembles at the end
            0.86 * ss(0.0, 0.62, u) + 0.14 * ss(0.62, 0.85, u) + 0.03 * ss(0.5, 1.0, u) * dmath::sin(TAU * 13.0 * s.t)
        } else {
            1.25 * spring(age + 0.055, 4.4, 4.2)
        };
        let c = corner(i);
        let foe = s.was(1 - s.k, lets);
        let (a, b) = (s.px(foe, 0.0), s.px(c, 0.0));
        let l = dist(a, b).max(1.0);
        let mut way = (25.0 * (b.0 - a.0) / l, 25.0 * (b.1 - a.1) / l + 5.0);
        if way.0.abs() < 19.0 {
            // (straight up or straight down nobody would see it; over the top post the little star is in the way)
            way.0 = if i == 0 || way.0 >= 0.0 { 19.0 } else { -19.0 };
        } else if i % 2 == 1 {
            // (those at the sides stand at the picture's edge)
            way = (13.0 * way.0.signum(), 13.0);
        }
        Some((i, k, way))
    }

    /// Whether the mallet has only just left the post.
    pub(super) fn leaves(&self, s: &Scene<'_>, j: &Joke) -> bool {
        j.bend.is_some_and(|b| (b.2 - 0.02..b.2 + 0.17).contains(&s.t)) && s.pose.holder == Holder::Nobody
    }

    /// A place on post `i`, `h` of its height, where it is bent to.
    pub(super) fn post_top(&self, s: &Scene<'_>, j: &Joke, i: i64, h: f64) -> P2 {
        let p = s.px(corner(i), h * POST_H);
        match self.bent(s, j) {
            Some((n, k, way)) if n == i => {
                let k = k * bend(h);
                (p.0 + way.0 * k, p.1 + way.1 * k)
            }
            _ => p,
        }
    }

    /// Bends what is on the picture round the post, whatever this arena's posts look like. The ropes go with it.
    pub(super) fn bend_post(&self, s: &Scene<'_>, j: &Joke, arr: &mut Img<f32>) {
        let Some((i, k, way)) = self.bent(s, j).filter(|b| b.1.abs() > 0.01) else {
            return;
        };
        let (foot, top) = (s.px(corner(i), 0.0), s.px(corner(i), POST_H));
        let tall = (foot.1 - top.1).max(1.0);
        let (x0, x1) = (
            (top.0 - 74.0).max(0.0) as usize,
            (top.0 + 74.0).clamp(0.0, arr.w as f64) as usize,
        );
        let (y0, y1) = (
            (top.1 - 62.0).max(0.0) as usize,
            foot.1.clamp(0.0, arr.h as f64) as usize,
        );
        let was = arr.clone();
        for y in y0..y1 {
            for x in x0..x1 {
                // (where has what is seen here come from? two rounds are enough)
                let mut p = (x as f64 + 0.5, y as f64 + 0.5);
                for _ in 0..2 {
                    let h = ((foot.1 - p.1) / tall).clamp(0.0, 1.35);
                    let near = 1.0 - ss(9.0, 46.0, (p.0 - top.0).abs());
                    let lid = 1.0 - ss(1.2, 1.9, (foot.1 - p.1) / tall);
                    let d = k * bend(h) * near * lid;
                    p = (x as f64 + 0.5 - way.0 * d, y as f64 + 0.5 - way.1 * d);
                }
                let (u, v) = (p.0.floor().max(0.0) as usize, p.1.floor().max(0.0) as usize);
                if (u, v) == (x, y) || u >= arr.w || v >= arr.h {
                    continue;
                }
                for c in 0..arr.c {
                    arr.data[(y * arr.w + x) * arr.c + c] = was.data[(v * arr.w + u) * arr.c + c];
                }
            }
        }
    }
}

/// How far a post gives at `h` of its height, against its top.
fn bend(h: f64) -> f64 {
    h * h.max(0.0).sqrt()
}

/// The bandana in the air: a cloth `k` times its size, its middle at `c`, turned by `th`.
pub(super) fn draw_cloth(on: &mut dyn Paper, c: P2, th: f64, k: f64, wave: f64) {
    if k < 0.1 {
        return;
    }
    let mut s = Can::round(c, 40.0 * k, 40.0 * k);
    let at = |u: f64, v: f64| {
        // `u` along it (-1 to 1), `v` across it
        let ripple = 5.0 * k * dmath::sin(wave + 2.6 * u) * (0.4 + 0.6 * u.abs());
        let p = step(c, th, 29.0 * k * u);
        step(p, th + PI / 2.0, v * k + ripple)
    };
    let half = |u: f64| 6.5 - 2.6 * u.abs();
    let us: Vec<f64> = (0..=12).map(|i| f64::from(i) / 6.0 - 1.0).collect();
    let mut rim: Vec<P2> = us.iter().map(|&u| at(u, -half(u))).collect();
    rim.push(at(0.8, 0.0));
    rim.extend(us.iter().rev().map(|&u| at(u, half(u))));
    rim.push(at(-0.8, 0.0));
    let m = s.poly(&rim);
    s.part(
        &m,
        b'r',
        Shade {
            tone: Some(b'R'),
            ..PLAIN
        },
    );
    for i in 0..7 {
        for v in [-3.0, 3.0] {
            let p = at(f64::from(i) / 4.0 - 0.75, v);
            if let Some(i) = s.place(p.0.floor() as i64, p.1.floor() as i64)
                && m[i]
            {
                s.set(i, b'c');
            }
        }
    }
    s.outline();
    s.lay(on);
}
