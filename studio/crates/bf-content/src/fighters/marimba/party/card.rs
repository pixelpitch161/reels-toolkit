//! The VS card. Its half is the skin of a piñata: rows of crepe paper with a cut fringe. Its ball is blindfolded, looks into
//! its own corner and lifts the mallet high, with the little star hanging right behind its back. On the last slam it whacks
//! its own half with all its might, and even that grows a paper cone. When the card breaks it throws the mallet up (it comes
//! down again on the countdown's last number) and turns round to the enemy.
//!
//! On the left its ball is there from the first slam, and the swing is seen. On the right it comes in with the last slam
//! itself, so there the mallet arrives first and the ball after it.

use bf_core::dmath::{self, PI};
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::{Img, RgbF};
use bf_picture::title::Sticker;
use bf_picture::title::layout::{self, Layout};

use super::can::{Can, Paper, step, tones, tri};
use super::gear::{DRAWN, grip};
use super::kit::{P2, lerp, lerp_p, mix, pop, rnd, spring, ss};
use super::marks::{impact, rays};
use super::pot;
use super::props::{Bandana, Cone, Mallet, PAPERS, crescent};
use super::sprites::{Lay, ink, sprite};

/// One pixel of these pictures is this many of the card's.
const PIXEL: usize = 2;
const FPS: f64 = 30.0;
/// Seconds: the first picture before the last slam and the last one after it, and when the card breaks. (The slams are a
/// beat apart, and the card breaks a tenth of a second after the beat that follows the last one.)
const BEAT: f64 = 60.0 / 140.0;
const FROM: f64 = 2.0 * BEAT + 0.05;
const BREAK: f64 = BEAT + 0.10;
const LAST: f64 = 2.0 * BEAT + 0.05;
/// When it hops back before it swings, and when the cone pops out of its panel: both are heard.
const HOP: f64 = -BEAT / 3.0;
const CONE: f64 = 0.06;
/// Seconds a ball of the card flies in.
const FLY: f64 = 0.18;
/// The head's radius.
const HEAD: f64 = 20.0;
/// Half a picture's size in its own pixels, while the card is whole and while it breaks.
const HALF: f64 = 90.0;
const WIDE: f64 = 150.0;

/// Its half of the card: rows of crepe paper along the divider, every one with its fringe over the next; every fourth is of
/// another colour.
pub(in super::super) fn panel(base: &mut RgbF) {
    let (side, dd) = (layout::side(), layout::dd());
    const ROW: f64 = 30.0;
    const TOOTH: f64 = 15.0;
    let party = [b'p', b'y', b'o', b'g'].map(ink);
    for y in 0..H {
        for x in 0..W {
            let away = side.px(x, y)[0].abs();
            let along = x as f64 * dd[0] + y as f64 * dd[1];
            // the rows lie over each other towards the divider, like tiles; the lowest edge of each is a zigzag
            let edge = |n: f64| n * ROW + 8.0 * tri(along / TOOTH + 0.5 * n.rem_euclid(2.0));
            let n = (away / ROW).floor();
            let n = if away < edge(n) { n - 1.0 } else { n };
            let deep = away - edge(n);
            let px = base.px_mut(x, y);
            let own: V3 = [px[0], px[1], px[2]];
            let i = n.max(0.0) as usize;
            let mut c = if i % 4 == 2 {
                mix(own, party[(i / 4) % party.len()], 0.62)
            } else {
                own.map(|v| v * [1.0, 0.88, 1.08, 0.94][i % 4])
            };
            // a light rim, slits in the fringe, and the shadow of the row that lies over it
            let to_next = edge(n + 1.0) - away;
            if deep < 2.0 {
                c = mix(c, [255.0; 3], 0.30);
            } else if deep < 13.0 && ((along / 5.0).fract() - 0.5).abs() < 0.11 {
                c = c.map(|v| 0.80 * v);
            } else if to_next < 5.0 {
                c = c.map(|v| 0.66 * v);
            }
            px.copy_from_slice(&c);
        }
    }
}

/// A clear picture: what lies on it is whole, everything else is not there.
struct Glass(Img<u8>);

impl Paper for Glass {
    fn put(&mut self, x: i64, y: i64, col: V3, a: f64) {
        if a < 0.5 || x < 0 || y < 0 || x >= self.0.w as i64 || y >= self.0.h as i64 {
            return;
        }
        let px = self.0.px_mut(x as usize, y as usize);
        for (d, &c) in px.iter_mut().zip(&col) {
            *d = c as u8;
        }
        px[3] = 255;
    }
}

/// The ball on its half of the card.
#[derive(Clone, Copy)]
struct Place {
    /// It is the left one.
    left: bool,
    /// The ball's middle on the picture, and its radius.
    c: P2,
    r: f64,
    /// How far from its place on the card it still is.
    off: P2,
    /// Seconds after the last slam.
    t: f64,
}

/// Where the mallet hits its half, where the star hangs (its middle, and what it hangs from), and which way the cone grows.
/// All of it from the ball's place on the card.
struct Spots {
    hit: P2,
    star: P2,
    cone: f64,
}

impl Place {
    fn spots(&self) -> Spots {
        if self.left {
            Spots {
                hit: (-13.0, 62.0),
                star: (51.0, -8.0),
                cone: -1.05,
            }
        } else {
            Spots {
                hit: (18.0, -62.0),
                star: (-49.0, 2.0),
                cone: -1.30,
            }
        }
    }

    /// A place on the card, on the picture that goes with the ball.
    fn on_card(&self, p: P2) -> P2 {
        (self.c.0 - self.off.0 + p.0, self.c.1 - self.off.1 + p.1)
    }

    /// The mallet's head.
    fn head(&self) -> P2 {
        let t = self.t;
        let deg = |a: f64| a / 180.0 * PI;
        let hit = self.spots().hit;
        // it has bounced off its own half and rests there, on the side it looks to
        let (rest, back) = if self.left {
            (step(self.c, deg(158.0), 44.0), 0.36)
        } else {
            (step(self.c, deg(27.0), 45.0), 0.42)
        };
        if t >= 0.0 {
            let u = (t - 0.14) / (back - 0.14);
            let from = self.on_card(hit);
            // (a little round, not straight through its own glass)
            let u = if u <= 0.0 { 0.0 } else { pop(u.min(1.0)) };
            let p = lerp_p(from, rest, u);
            let way = if self.left { -1.0 } else { 1.0 };
            return (p.0 + way * 14.0 * dmath::sin(PI * u.clamp(0.0, 1.0)), p.1);
        }
        let to = dmath::atan2(hit.1, hit.0) - 2.0 * PI;
        let far = dmath::hypot(hit.0, hit.1);
        let (a, d) = if t < HOP {
            // up over its head, a little further, and back for more
            let u = ss(-0.66, -0.34, t);
            let more = ss(-0.34, HOP, t);
            (
                lerp(deg(-50.0), deg(-104.0), u) + deg(34.0) * more,
                lerp(40.0, 50.0, u) + 4.0 * more,
            )
        } else {
            let u = 1.0 - t / HOP;
            (lerp(deg(-70.0), to, u * u), lerp(54.0, far, u))
        };
        step(self.c, a, d)
    }

    /// The crack in its half, the cone that grows out of it, and scraps of its paper.
    fn hurt(&self, on: &mut Glass) {
        let (t, s) = (self.t, self.spots());
        let at = self.on_card(s.hit);
        let long = pop((t / 0.12).min(1.0));
        let mut paper = Can::round(at, 34.0, 34.0);
        for i in 0..8u64 {
            let a = PI / 4.0 * (i as f64 + 0.6 * rnd(311, i));
            let far = (17.0 + 12.0 * rnd(312, i)) * long;
            let bend = step(at, a + 0.35 * (rnd(313, i) - 0.5), 0.55 * far);
            let end = step(at, a, far);
            for (p, q, w) in [(at, bend, 3.0), (bend, end, 1.6)] {
                let m = paper.cap(p, q, w);
                paper.fill(&m, b'K');
            }
        }
        let m = paper.ell(at, 9.0, 8.0);
        paper.fill(&m, b'K');
        paper.lay(on);
        if t > CONE {
            let u = ((t - CONE) / 0.24).min(1.0);
            let cone = Cone {
                foot: 0.0,
                sway: 9.0 * spring(t - CONE, 3.2, 5.0),
                ..Cone::new(at, s.cone, b'p')
            }
            .sized(pop(u).max(0.05));
            let mut paper = Can::over(&[at, cone.tip()], 20.0);
            cone.draw(&mut paper);
            paper.outline();
            paper.lay(on);
        }
    }

    fn scraps(&self, on: &mut Glass) {
        let at = self.on_card(self.spots().hit);
        let t = self.t;
        for i in 0..16u64 {
            let life = 0.34 + 0.22 * rnd(321, i);
            if t >= life {
                continue;
            }
            let a = 2.0 * PI * (i as f64 + rnd(322, i)) / 16.0;
            let v = 90.0 + 130.0 * rnd(323, i);
            let go = (1.0 - dmath::exp(-5.0 * t)) / 5.0;
            let p = (
                at.0 + dmath::cos(a) * v * go,
                at.1 + dmath::sin(a) * v * go - 26.0 * t + 210.0 * t * t,
            );
            // a scrap turns over and over: now its light side, now its edge
            let turn = dmath::sin(20.0 * t + 6.0 * rnd(324, i));
            let (l, d) = tones(PAPERS[i as usize % PAPERS.len()]);
            let mut s = Can::round(p, 6.0, 6.0);
            let m = s.rect(
                (p.0 - 2.4, p.1 - 0.6 - 1.8 * turn.abs()),
                (p.0 + 2.4, p.1 + 0.6 + 1.8 * turn.abs()),
            );
            s.fill(&m, if turn > 0.0 { l } else { d });
            s.outline();
            s.lay(on);
        }
    }

    /// The little star: it hangs right behind it from the word above, and all that ever reaches it is the draught.
    fn star(&self, on: &mut Glass) {
        let t = self.t;
        let from = if self.left { -0.62 } else { 0.10 };
        let u = (t - from) / 0.26;
        if u <= 0.0 {
            return;
        }
        let mut at = self.on_card(self.spots().star);
        let mut k = pop(u.min(1.0));
        let gone = (t - BREAK).max(0.0);
        // (the card is broken: it is pulled up to where it hangs for the rest of the fight)
        let up = ss(0.0, 0.15, gone);
        if up >= 1.0 {
            return;
        }
        at.1 -= 60.0 * up;
        k *= 1.0 - 0.3 * up;
        let long = 28.0;
        let th = 0.10 * dmath::sin(PI * t / BEAT) + if t > 0.0 { 0.42 * spring(t, 1.9, 2.6) } else { 0.0 };
        let nail = (at.0, at.1 - long);
        let mid = (nail.0 + long * dmath::sin(th), nail.1 + long * dmath::cos(th));
        let top = (
            nail.0 + (long - 24.0) * dmath::sin(th),
            nail.1 + (long - 24.0) * dmath::cos(th),
        );
        let mut s = Can::over(&[top, mid], 5.0);
        pot::rope(&mut s, top, mid, 2.0, 0.0);
        s.outline();
        s.lay(on);
        sprite("little_star").draw(
            on,
            mid,
            &Lay {
                th: -(th / 0.08).round() * 0.08,
                k: (k, k),
                ..Lay::default()
            },
        );
    }

    fn bandana(&self) -> Bandana {
        let t = self.t;
        let (away, foe) = if self.left { (0.80 * PI, 0.0) } else { (0.20 * PI, PI) };
        // it turns round to the enemy while it falls into the ring
        let ring = ss(BREAK + 0.02, LAST - 0.08, t);
        let face = lerp(away, foe, ring);
        let k = self.r / DRAWN;
        let b = Bandana::on(self.c, face);
        let way = if self.left { 1.0 } else { -1.0 };
        let fast = (dmath::hypot(self.off.0, self.off.1) / 60.0).min(1.0);
        let jolt = if t > 0.0 { 0.16 * spring(t, 3.0, 5.0) } else { 0.0 };
        Bandana {
            at: (self.c.0, self.c.1 - lerp(13.0, 11.0, ring) * k),
            // (narrower than in the ring until it falls into it: here one also sees what it is)
            w: b.w * k * lerp(0.86, 1.0, ring),
            h: b.h * k * lerp(0.80, 1.0, ring),
            tail: 0.86 * b.tail * k,
            v: (0.8 * way * fast, 0.8 * fast),
            wave: PI * t / BEAT + 10.0 * fast,
            tilt: way * (jolt - 0.10 * ss(-0.60, HOP, t) * (1.0 - ss(HOP, 0.0, t))),
            ..b
        }
    }

    fn draw(&self, on: &mut Glass) {
        let t = self.t;
        let gone = (t - BREAK).max(0.0);
        let hit = self.on_card(self.spots().hit);
        if t >= 0.0 && gone <= 0.0 {
            self.hurt(on);
        }
        // the tails of the bandana are behind the ball: what of them would lie on it is wiped away again
        let b = self.bandana();
        let mut s = b.paper();
        b.behind(&mut s);
        s.outline();
        s.lay(on);
        for y in 0..on.0.h {
            for x in 0..on.0.w {
                if dmath::hypot(x as f64 + 0.5 - self.c.0, y as f64 + 0.5 - self.c.1) < self.r + 0.5 {
                    on.0.px_mut(x, y)[3] = 0;
                }
            }
        }
        self.star(on);
        let mut s = b.paper();
        b.front(&mut s);
        s.outline();
        s.lay(on);
        // the swing
        let mut head = self.head();
        let mut hand = grip(self.c, self.r, head);
        if gone > 0.0 {
            // thrown up, end over end
            let mid = lerp_p(hand, head, 0.6);
            let k = 1.0 - 0.45 * ss(0.0, 0.3, gone);
            let (a, d) = (
                dmath::atan2(head.1 - mid.1, head.0 - mid.0) + 15.0 * gone,
                dmath::hypot(head.0 - mid.0, head.1 - mid.1),
            );
            let e = dmath::hypot(hand.0 - mid.0, hand.1 - mid.1);
            let mid = (mid.0, mid.1 - 620.0 * gone);
            head = step(mid, a, d * k);
            hand = step(mid, a + PI, e * k);
        }
        let (a0, a1) = if self.left {
            (-1.22, dmath::atan2(hit.1 - self.c.1, hit.0 - self.c.0) - 2.0 * PI)
        } else {
            (0.9, -1.29)
        };
        if self.left && t > HOP && t < 0.10 {
            let now = dmath::atan2(head.1 - self.c.1, head.0 - self.c.0);
            let now = if now > a0 { now - 2.0 * PI } else { now };
            let tail = lerp(a0, a1, ss(HOP + 0.05, 0.12, t));
            if now < tail - 0.1 {
                let r = dmath::hypot(head.0 - self.c.0, head.1 - self.c.1) + 0.7 * HEAD;
                let mut s = Can::round(self.c, r + 2.0, r + 2.0);
                crescent(&mut s, self.c, r, tail, now, 1.3 * HEAD, 1.0);
                s.outline();
                s.lay(on);
            }
        } else if !self.left && t < 0.10 {
            // (it has swung in from outside the card)
            let c = self.on_card((0.0, 0.0));
            let r = dmath::hypot(hit.0 - c.0, hit.1 - c.1) + 0.7 * HEAD;
            let mut s = Can::round(c, r + 2.0, r + 2.0);
            crescent(&mut s, c, r, lerp(a0, a1, ss(0.02, 0.12, t)), a1, 1.3 * HEAD, 1.0);
            s.outline();
            s.lay(on);
        }
        let small = 1.0 - 0.45 * ss(0.0, 0.3, gone);
        let mut m = Mallet::new(hand, head, HEAD * small);
        if (0.0..0.14).contains(&t) {
            m.flat = 1.0 + 0.24 * (1.0 - ss(0.04, 0.14, t));
        }
        let mut s = m.paper();
        m.draw(&mut s);
        s.outline();
        s.lay(on);
        if t >= 0.0 && gone <= 0.0 {
            rays(on, hit, 22.0, 52.0, 9, t / 0.24, 331);
            impact(on, hit, 34.0, t, 17);
            self.scraps(on);
        }
    }
}

/// How far from its place the ball of a side still is `u` seconds after its name has slammed in, as the bold card flies it.
/// (Its slow bob is left out: 3 pixels.)
fn off(left: bool, ball: (f64, f64), u: f64) -> P2 {
    if u < FLY {
        let k = 1.0 - (u / FLY).max(0.0) * (u / FLY).max(0.0);
        return if left {
            (-164.0 * k, -332.0 * k)
        } else {
            ((W as f64 + 80.0 - ball.0) * k, -88.0 * k)
        };
    }
    let v = u - FLY;
    (0.0, -dmath::sin(15.0 * v).abs() * 18.0 * dmath::exp(-v / 0.14))
}

/// The pictures on its own ball.
pub(in super::super) fn sticker(side: usize, card: &Layout) -> Sticker {
    let ball = card.balls[side];
    let left = side == 0;
    let px = PIXEL as f64;
    let from = if left { -FROM } else { 0.0 };
    let n = ((LAST - from) * FPS).ceil() as usize;
    let pics = (0..n)
        .map(|i| {
            // (the middle of the time it is seen)
            let t = from + (i as f64 + 0.5) / FPS;
            let half = if t < BREAK - 0.05 { HALF } else { WIDE };
            let o = off(left, (ball.cx, ball.cy), if left { t + 2.0 * BEAT } else { t });
            let mut on = Glass(Img::new(2 * half as usize, 2 * half as usize, 4));
            Place {
                left,
                c: (half, half),
                r: ball.r / px,
                off: (o.0 / px, o.1 / px),
                t,
            }
            .draw(&mut on);
            let small = on.0;
            let mut out = Img::<u8>::new(small.w * PIXEL, small.h * PIXEL, 4);
            for y in 0..out.h {
                for x in 0..out.w {
                    let c = small.px(x / PIXEL, y / PIXEL);
                    out.px_mut(x, y).copy_from_slice(c);
                }
            }
            out
        })
        .collect();
    Sticker {
        ball: side,
        from,
        fps: FPS,
        pics,
    }
}
