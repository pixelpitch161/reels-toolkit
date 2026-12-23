//! YOUR TURN: for once the bandana comes off. It flies round the enemy's head, the mallet lands in the enemy's hand, and the
//! Marimba stamps about in all innocence. The enemy hits a corner post, whose stick springs back into its face; then it
//! swings at the noise, and the mallet goes all the way round and finds the back of its own head. That BONK is the frame
//! everything here is for: it stands still for a moment, and the bandana pops off a pair of dizzy eyes.
//!
//! A bandana that misses is on a corner post, and the Marimba gives the post the mallet with a little bow.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::img::Img;
use bf_picture::look::DrawnBall;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::POST_H;

use super::act::{Act, Ball, Foe, Holder, Pose, Poses, Scene, Thing, YOUR_TURN};
use super::blows::{self, Blow, Hits, back_of_head};
use super::can::{Can, On, PLAIN, Paper, Seen, Shade, step};
use super::gear::{self, DOWN, DRAWN, Held, corner, hop};
use super::kit::{P2, W2, arc, dist, lerp, lerp_p, lerp2, pop, spring, ss};
use super::marks;
use super::props::{Bandana, Mallet, spike};
use super::sprites::{Lay, sprite};
use super::standard::{Flights, last};

/// Seconds the picture holds the BONK before anything moves on.
const HOLD: f64 = 0.1;
/// Seconds the enemy's dizzy eyes are to be seen after it.
const DIZZY: f64 = 1.15;

/// One of its jokes: everything in it with the time at which it happens.
#[derive(Clone, Copy, Debug)]
struct Joke {
    t0: f64,
    ends: f64,
    /// The bandana is thrown: when, when it is there, where to.
    throw: Option<(f64, f64, W2)>,
    /// It wraps the enemy (`None`) or a post.
    wrap: Option<(f64, Option<i64>)>,
    /// The mallet is given away, and is there.
    give: Option<(f64, f64)>,
    /// The enemy whacks the post, and the stick its face.
    post: Option<(f64, i64)>,
    face: Option<f64>,
    /// Its swing at the Marimba: when it lands, when it comes back from behind, which way round.
    swing: Option<(f64, f64, f64)>,
    lean: W2,
    bonk: Option<(f64, W2)>,
    /// The post is bent from then on, and lets go; the mallet is at the enemy.
    bend: Option<(f64, i64, f64)>,
    hits: Option<f64>,
    /// Bandana and mallet fly home: when they leave and are there; when the mallet is at the Dad's.
    home: Option<(f64, f64, Option<f64>)>,
}

/// The first special of one fight, as often as it comes.
#[derive(Clone, Debug, Default)]
pub(super) struct YourTurn {
    jokes: Vec<Joke>,
    /// The stamps: when, where, whether it is the great one.
    taps: Vec<(f64, W2, bool)>,
    hits: Hits,
    flights: Flights,
    beat: f64,
    k: usize,
}

/// `age` seconds after something, how far a body still is from its rest: out within `rise`, back within `fall`.
fn bump(age: f64, rise: f64, fall: f64) -> f64 {
    ss(-rise, 0.0, age) * (1.0 - ss(0.0, fall, age))
}

impl YourTurn {
    fn joke(&self, t: f64) -> Option<&Joke> {
        last(&self.jokes, t, |j| j.t0).filter(|j| t < j.ends)
    }

    /// The stamps next to `t`: seconds since the last, and until the next.
    fn tap(&self, t: f64, great: bool) -> (f64, f64) {
        let mut near = (9.0, 9.0);
        for x in self.taps.iter().filter(|x| x.2 == great) {
            if x.0 <= t + 1e-9 {
                near.0 = t - x.0;
            } else {
                near.1 = x.0 - t;
                break;
            }
        }
        near
    }

    // ------------------------------------------------------------ the bodies

    fn own(&self, j: &Joke, t: f64, me: W2, q: Ball) -> Ball {
        let beat = self.beat.max(0.1);
        let mut b = q;
        let mut press = 0.024 * dmath::cos(TAU * t / beat);
        if let Some((t1, _, _)) = j.throw {
            // it winds up, and throws with its whole body
            press += 0.2 * ss(t1 - 0.2, t1 - 0.03, t) * (1.0 - ss(t1 - 0.03, t1 + 0.03, t));
            press -= 0.2 * spring(t - t1, 3.5, 8.0);
            b.turn += 0.3 * bump(t - t1, 0.05, 0.3) - 0.2 * bump(t - t1 + 0.08, 0.14, 0.06);
        }
        if let Some((t1, there)) = j.give {
            press += 0.16 * bump(t - t1 + 0.02, 0.14, 0.06) - 0.17 * spring(t - t1, 3.0, 8.0);
            if matches!(j.wrap, Some((_, Some(_)))) {
                // here you are: a little bow to the post
                let bow = ss(there - 0.05, there + 0.14, t) * (1.0 - ss(there + 0.42, there + 0.6, t));
                press += 0.2 * bow;
                b.turn += 0.3 * bow * if self.to_the_right(j, me) { 1.0 } else { -1.0 };
            }
        }
        // da-DUM: down a little, up, down
        let ((small, _), (great, soon)) = (self.tap(t, false), self.tap(t, true));
        press += 0.13 * spring(small, 6.0, 12.0) + 0.3 * spring(great, 4.5, 8.0);
        press += 0.12 * bump(soon - 0.78 * beat, 0.05, 0.08);
        press -= 0.5 * q.lift.min(0.5) * if great < 0.1 || soon < 0.05 { 0.0 } else { 1.0 };
        let n = self.taps.iter().filter(|x| x.0 <= t + 0.36 * beat).count() / 2;
        let rock = ss(0.0, 0.1, great) * (1.0 - ss(0.3, 0.5, great)) + hop(1.0 - soon / (0.36 * beat));
        b.turn += 0.13 * rock * if n % 2 == 0 { 1.0 } else { -1.0 };
        if let Some((lands, _, _)) = j.swing {
            // just a step aside, as if it had seen something interesting there
            let k = pop(((t - lands + 0.16) / 0.16).clamp(0.0, 1.0)) * (1.0 - ss(lands + 0.3, lands + 0.55, t));
            if k > 0.001 {
                b.at = Some([me[0] + 0.98 * k * j.lean[0], me[1] + 0.98 * k * j.lean[1]]);
                b.turn += 0.42 * k * super::standard::right(j.lean);
                press -= 0.1 * k;
            }
        }
        if let Some((t1, _)) = j.bonk {
            // it winces, and then it hops for joy
            let age = t - t1;
            press += 0.22 * bump(age, 0.04, 0.24);
            for i in 0..2 {
                b.lift += 0.42 * hop((age - 0.26 - 0.24 * f64::from(i)) / 0.24);
                press += 0.16 * spring(age - 0.5 - 0.24 * f64::from(i), 5.0, 14.0);
            }
        }
        if let Some((t1, _, lets)) = j.bend {
            // it watches the post bend back, and ducks
            press += 0.08 * ss(t1, lets, t) * (1.0 - ss(lets, lets + 0.02, t));
            press += 0.42 * ss(lets - 0.1, lets, t) * (1.0 - ss(lets + 0.12, lets + 0.3, t));
        }
        if let Some((_, there, _)) = j.home {
            press += 0.24 * spring(t - there, 4.5, 8.0);
        }
        b.press(press)
    }

    /// Whether what the bandana wraps is to the right of `me`.
    fn to_the_right(&self, j: &Joke, me: W2) -> bool {
        let to = match j.wrap {
            Some((_, Some(i))) => corner(i),
            _ => return true,
        };
        (to[0] - me[0]) - (to[1] - me[1]) >= 0.0
    }

    fn enemy(&self, j: &Joke, t: f64, foe: W2, pose: &Pose, q: Ball) -> Ball {
        let beat = self.beat.max(0.1);
        let mut b = q;
        let (turn, flat) = self.flights.at(t);
        let mut press = self.hits.dent(t) + flat;
        b.turn += turn;
        match (pose.foe, j.wrap) {
            (Foe::Spun, Some((t1, None))) => {
                // round and round, slower and slower
                let u = ((t - t1) / (2.2 * beat)).clamp(0.0, 1.0);
                let left = 1.0 - u;
                b.turn += 0.32 * dmath::sin(TAU * 5.0 * u * (2.0 - u)) * left.sqrt();
                press += 0.09 * dmath::cos(TAU * 5.0 * u * (2.0 - u)) * left;
                b.lift += 0.16 * hop((t - t1) / 0.22);
            }
            (Foe::Staggers, _) => {
                // two steps a beat, its knees anywhere
                let u = 2.0 * t / beat;
                b.lift += 0.11 * hop(u.fract());
                b.turn += 0.26 * dmath::sin(PI * u);
                press += 0.07 * dmath::cos(TAU * u);
            }
            _ => {}
        }
        for lands in [j.post.map(|x| x.0), j.swing.map(|x| x.0)].into_iter().flatten() {
            // it crouches under the mallet, and throws itself into the blow
            let age = t - lands;
            if !(-1.0..0.6).contains(&age) {
                continue;
            }
            let w = ss(-0.75, -0.16, age);
            let falls = ss(-0.1, 0.0, age);
            let after = ss(0.0, 0.35, age);
            press += lerp(0.2 * w, -0.2, falls) * (1.0 - after);
            b.turn += 0.04 * w * (1.0 - falls) * dmath::sin(TAU * 11.0 * t);
            b.lift += 0.2 * hop(0.5 * falls + 0.5 * after);
        }
        if let Some((lands, back, way)) = j.swing.filter(|x| t < x.1) {
            // the mallet takes it along
            let u = ((t - lands) / (back - lands)).clamp(0.0, 1.0);
            b.turn += way * 0.5 * dmath::sin(PI * u);
            press -= 0.12 * hop(u);
        }
        if let Some(t1) = j.face {
            let k = spring(t - t1, 2.4, 5.0);
            b.turn -= 0.42 * k;
        }
        if let Some((t1, at)) = j.bonk {
            // the picture stands still on the BONK; then the enemy is where the fight has it
            let age = t - t1;
            if (0.0..0.3).contains(&age) {
                let k = ss(HOLD, 0.3, age);
                b.at = Some(lerp2(at, foe, k));
                b.lift *= k;
                b.turn *= k;
            }
        }
        b.press(press)
    }

    // ------------------------------------------------------------ the bandana by itself

    /// Where the bandana is when nobody wears it: its middle, how far it is turned, how big.
    fn cloth(&self, s: &Scene<'_>, j: &Joke) -> Option<(P2, f64, f64)> {
        let t = s.t;
        let over = |kk: usize, up: f64| {
            let (c, r) = s.ball(kk);
            (c.0, c.1 - r * up)
        };
        let (t1, lands, to) = j.throw?;
        if t < t1 {
            // over its head, once round like a lasso
            let u = ss(j.t0 + 0.06, t1, t);
            if s.pose.eyes == super::act::Eyes::Blind {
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
    fn on_post(&self, s: &Scene<'_>, j: &Joke) -> Option<Bandana> {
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
    fn bent(&self, s: &Scene<'_>, j: &Joke) -> Option<(i64, f64, P2)> {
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
    fn leaves(&self, s: &Scene<'_>, j: &Joke) -> bool {
        j.bend.is_some_and(|b| (b.2 - 0.02..b.2 + 0.17).contains(&s.t)) && s.pose.holder == Holder::Nobody
    }

    /// A place on post `i`, `h` of its height, where it is bent to.
    fn post_top(&self, s: &Scene<'_>, j: &Joke, i: i64, h: f64) -> P2 {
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
    fn bend_post(&self, s: &Scene<'_>, j: &Joke, arr: &mut Img<f32>) {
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

    // ------------------------------------------------------------ what is in the air and on the floor

    fn marks(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let cam = s.cam();
        for (n, &(t1, at, great)) in self.taps.iter().enumerate() {
            let age = s.t - t1;
            if !(0.0..0.75).contains(&age) {
                continue;
            }
            // the noise runs out over the floor
            let (far, n_rings, w) = if great { (2.3, 2, 3.4) } else { (0.95, 1, 2.0) };
            for i in 0..n_rings {
                let u = (age - 0.1 * f64::from(i)) / if great { 0.5 } else { 0.26 };
                if (0.0..1.0).contains(&u) {
                    let r = 0.55 + (far - 0.55) * (1.0 - (1.0 - u) * (1.0 - u));
                    marks::dashes(on, cam, at, r, 1, 1.0, w * (1.0 - u), 0.0, b'W');
                }
            }
            let (puffs, reach) = if great { (10, 1.05) } else { (4, 0.6) };
            marks::dust(
                on,
                cam,
                at,
                age,
                if great { 0.5 } else { 0.3 },
                puffs,
                reach,
                300 + n as u64,
            );
        }
        self.hits.floor(s, on);
    }

    /// Whether the enemy sees stars.
    fn stars(&self, s: &Scene<'_>, j: &Joke) -> f64 {
        let until = |t1: Option<f64>, d: f64| {
            t1.map_or(0.0, |t1| {
                let age = s.t - t1;
                pop((age / 0.15).clamp(0.0, 1.0)) * (1.0 - ss(d - 0.15, d, age))
            })
        };
        if j.bonk.is_some_and(|b| s.t >= b.0) {
            return until(j.bonk.map(|b| b.0 + 0.2), DIZZY - 0.2);
        }
        let blind = s.pose.foe.blind() && s.pose.foe != Foe::Swings;
        let wrap = match j.wrap {
            Some((t1, None)) if blind => pop(((s.t - t1) / 0.2).clamp(0.0, 1.0)),
            _ => 0.0,
        };
        wrap.max(until(j.face, 0.9))
    }
}

/// How far a post gives at `h` of its height, against its top.
fn bend(h: f64) -> f64 {
    h * h.max(0.0).sqrt()
}

/// The bandana in the air: a cloth `k` times its size, its middle at `c`, turned by `th`.
fn draw_cloth(on: &mut dyn Paper, c: P2, th: f64, k: f64, wave: f64) {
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

/// Three little stars that go round over the head of a ball at `c`, `r` pixels big.
pub(super) fn dizzy(on: &mut dyn Paper, c: P2, r: f64, k: f64, t: f64) {
    if k < 0.1 {
        return;
    }
    let mut all: Vec<(f64, P2)> = (0..3)
        .map(|i| {
            let a = TAU * (1.15 * t + f64::from(i) / 3.0);
            let p = (c.0 + 1.0 * r * dmath::cos(a), c.1 - 1.55 * r + 0.3 * r * dmath::sin(a));
            (dmath::sin(a), p)
        })
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (near, p) in all {
        let big = (6.4 + 1.4 * near) * k;
        let mut s = Can::round(p, big + 3.0, big + 3.0);
        spike(&mut s, p, big, b'y', 5, 0.5, -PI / 2.0);
        spike(&mut s, (p.0 - 0.5, p.1 - 0.5), 0.45 * big, b'W', 5, 0.5, -PI / 2.0);
        s.outline();
        s.lay(on);
    }
}

/// What it draws in the ring, by number.
const POSTS: u32 = 0;
const STARS: u32 = 1;
const EYES: u32 = 2;
const HEADS: u32 = 3;
const PAPER: u32 = 4;
const CLOTH: u32 = 5;
const TWANGS: u32 = 6;

impl Act for YourTurn {
    fn read(&mut self, e: &Event) {
        if e.kind == "mba_start" {
            self.jokes.push(Joke {
                t0: e.t,
                ends: f64::MAX,
                throw: None,
                wrap: None,
                give: None,
                post: None,
                face: None,
                swing: None,
                lean: [0.0; 2],
                bonk: None,
                bend: None,
                hits: None,
                home: None,
            });
            return;
        }
        let Some(j) = self.jokes.last_mut() else { return };
        let blow = |what: i64, at: W2, way: W2| Blow { t: e.t, at, what, way };
        match e.kind.as_str() {
            "mba_throw" => j.throw = Some((e.t, e.f(5), [e.f(6), e.f(7)])),
            "mba_wrap" => {
                let on_foe = e.i(5) == 1;
                j.wrap = Some((e.t, (!on_foe).then(|| e.i(6))));
                if on_foe {
                    self.hits.whack(blow(blows::WRAP, [e.f(3), e.f(4)], [0.0, 1.0]));
                }
            }
            "mba_give" => j.give = Some((e.t, e.f(7))),
            "mba_tap" => self.taps.push((e.t, [e.f(4), e.f(5)], true)),
            "mba_post" => {
                j.post = Some((e.t, e.i(5)));
                let c = corner(e.i(5));
                self.hits.whack(blow(blows::POST, [e.f(3), e.f(4)], [-c[0], -c[1]]));
                self.hits.boings(e.t, e.i(5));
            }
            "mba_face" => {
                j.face = Some(e.t);
                self.hits.whack(blow(blows::OWN_FACE, [e.f(3), e.f(4)], [0.0, 1.0]));
            }
            "mba_lean" => j.lean = [e.f(3), e.f(4)],
            "mba_swing" => j.swing = Some((e.t, e.f(4), e.f(6))),
            "mba_bonk" => {
                let at = [e.f(3), e.f(4)];
                j.bonk = Some((e.t, at));
                self.hits.whack(blow(blows::OWN_HEAD, at, [0.0, 1.0]));
            }
            "mba_bend" => j.bend = Some((e.t, e.i(3), e.f(4))),
            "mba_spring" => {
                j.hits = Some(e.f(5));
                if let Some((_, i, _)) = j.bend {
                    self.hits.boings(e.t, i);
                }
            }
            "mba_home" => j.home = Some((e.t, e.f(5), (e.i(6) == 1).then(|| e.f(7)))),
            "mba_end" => j.ends = e.t,
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize, poses: &Poses) {
        (self.beat, self.k) = (p.show.grid.beat, k);
        // (a little stamp comes a third of a beat before each great one)
        let small: Vec<_> = self.taps.iter().map(|x| (x.0 - 0.36 * self.beat, x.1, false)).collect();
        self.taps.extend(small);
        self.taps.sort_by(|a, b| a.0.total_cmp(&b.0));
        for i in 0..self.jokes.len() {
            let next = self.jokes.get(i + 1).map_or(f64::MAX, |n| n.t0);
            let j = &mut self.jokes[i];
            j.ends = j.ends.min(next);
            if let Some(t) = j.hits.filter(|t| *t < j.ends.min(p.t_ko + 0.01)) {
                // the post's own blow
                let at = super::act::was(p, 1 - k, t);
                let from = j.bend.map_or([0.0; 2], |b| corner(b.1));
                self.hits.whack(Blow {
                    t,
                    at,
                    what: blows::POSTS,
                    way: [at[0] - from[0], at[1] - from[1]],
                });
            }
        }
        self.hits.finish();
        self.flights = Flights::of(p, k, poses);
    }

    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose, q: Ball) -> Option<Ball> {
        let j = self.joke(t).filter(|_| pose.mode == YOUR_TURN)?;
        let k = if own { self.k } else { 1 - self.k };
        let at = super::act::was(p, k, t);
        Some(if own {
            self.own(j, t, at, q)
        } else {
            self.enemy(j, t, at, pose, q)
        })
    }

    fn mallet(&self, s: &Scene<'_>, q: Held) -> Option<Option<Held>> {
        let j = self.joke(s.t).filter(|_| s.pose.mode == YOUR_TURN)?;
        if s.pose.holder == Holder::Post || self.leaves(s, j) {
            // (it is drawn when the post is bent)
            return Some(None);
        }
        let mut q = q;
        q.m.flat = 1.0 + self.hits.flat(s.t);
        let d = (q.m.head.0 - q.m.hand.0, q.m.head.1 - q.m.hand.1);
        let long = dmath::hypot(d.0, d.1).max(1.0);
        if let Some((t1, _)) = j.post
            && let Some(t2) = j.face
            && (t1..t2 + 0.3).contains(&s.t)
        {
            // the stick bends like a fishing rod round the post, trembles, and springs back
            let age = s.t - t1;
            q.m.bow = if s.t < t2 {
                (13.0 * ss(0.0, 0.06, age) + 5.0 * dmath::sin(TAU * 12.0 * age)) * (1.0 - ss(t2 - 0.05, t2, s.t))
            } else {
                -9.0 * spring(s.t - t2, 5.0, 11.0)
            };
        }
        if let Some((lands, back, way)) = j.swing.filter(|x| (x.0..x.1).contains(&s.t)) {
            // it goes so fast that the stick cannot follow
            let u = (s.t - lands) / (back - lands);
            q.m.bow = -way * 0.2 * long * hop(u);
        }
        if let Some((t1, _)) = j.bonk
            && s.t >= t1
        {
            // on the back of its own head, for as long as the picture stands still
            let age = s.t - t1;
            let at = back_of_head(s, t1, 17.0);
            let k = ss(HOLD, HOLD + 0.16, age);
            let (c, _) = (s.px(s.was(1 - s.k, t1), DOWN), 0.0);
            let out = dmath::atan2(at.1 - c.1, at.0 - c.0);
            let hand = step(at, out + 0.75, 52.0);
            if k < 1.0 {
                q.m.head = lerp_p(at, q.m.head, k);
                q.m.hand = lerp_p(hand, q.m.hand, k);
                q.z = q.z.min(s.depth(1 - s.k) - 0.06);
            }
            q.m.flat += 0.16 * (1.0 - k);
        }
        Some(Some(q))
    }

    fn takes(&self, s: &Scene<'_>, what: Thing) -> bool {
        // (while it is in the air by itself nobody wears it)
        what == Thing::Bandana
            && s.pose.mode == YOUR_TURN
            && s.pose.foe.blind()
            && self.joke(s.t).is_some_and(|j| j.wrap.is_none_or(|w| s.t < w.0))
    }

    fn eyes(&self, s: &Scene<'_>) -> Option<&'static str> {
        let j = self.joke(s.t).filter(|_| s.pose.mode == YOUR_TURN)?;
        let t = s.t;
        let near = |t1: Option<f64>, a: f64, b: f64| t1.is_some_and(|t1| (t1 - a..t1 + b).contains(&t));
        // the moments at which it cannot help looking
        if near(j.bonk.map(|x| x.0), 0.0, 0.2) || near(j.hits, 0.0, 0.2) {
            return Some("shut");
        }
        if t < j.t0 + 0.2
            || near(j.post.map(|x| x.0), 0.12, 0.2)
            || near(j.face, 0.0, 0.25)
            || near(j.swing.map(|x| x.0), 0.35, 0.3)
            || near(j.bend.map(|x| x.2), 0.3, 0.1)
        {
            return Some("wide");
        }
        if j.home.is_some_and(|h| t > h.0) || j.bonk.is_some_and(|b| t > b.0) {
            return None;
        }
        if let Some((_, Some(_))) = j.wrap {
            // politely
            return near(j.give.map(|x| x.1), 0.1, 0.5).then_some("shut");
        }
        // it? It has not done anything
        (self.tap(t, true).0 < 0.9 || self.tap(t, true).1 < 0.5).then_some("up")
    }

    fn face(&self, s: &Scene<'_>, kk: usize) -> Option<f64> {
        let j = self.joke(s.t).filter(|_| s.pose.foe == Foe::Spun && kk != s.k)?;
        let (t1, _) = j.wrap.filter(|w| w.1.is_none())?;
        // the enemy is spun round, and the knot with it
        let u = ((s.t - t1) / (1.5 * s.beat)).clamp(0.0, 1.0);
        let left = (1.0 - u) * (1.0 - u);
        let to = (s.me[0] - s.foe[0], s.me[1] - s.foe[1]);
        Some(s.facing(dmath::atan2(to.1, to.0)) + 3.0 * TAU * left)
    }

    fn floor(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        self.marks(s, on);
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let foe = s.depth(1 - s.k);
        let mut out = Vec::new();
        if self.hits.star(s.t) {
            out.push((self.hits.star_depth(s), STARS));
        }
        if self.hits.paper(s.t) {
            out.push((f64::MIN, PAPER));
        }
        if self.hits.boing(s.t) {
            out.push((self.hits.star_depth(s) + 0.001, POSTS));
            out.push((f64::MIN, TWANGS));
        }
        let Some(j) = self.joke(s.t) else { return out };
        if let Some((t1, _)) = j.bonk
            && (0.0..DIZZY).contains(&(s.t - t1))
        {
            out.push((foe - 0.02, EYES));
        }
        if self.stars(s, j) > 0.05 && s.seen(1 - s.k) {
            out.push((foe - 0.025, HEADS));
        }
        if self.cloth(s, j).is_some() {
            out.push((s.depth(s.k).min(foe) - 0.09, CLOTH));
        }
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, fr: &mut Frame) {
        let foe = s.depth(1 - s.k);
        let mut on = On { fr, z: f64::MIN };
        match layer {
            STARS => {
                on.z = self.hits.star_depth(s);
                self.hits.draw_stars(s, &mut on);
            }
            PAPER => self.hits.draw_paper(s, &mut on),
            POSTS => {
                on.z = self.hits.star_depth(s) + 0.001;
                self.hits.draw_boings(s, &mut on);
            }
            TWANGS => self.hits.draw_twangs(s, &mut on),
            EYES => {
                on.z = foe - 0.02;
                self.draw_eyes(s, &mut on);
            }
            HEADS => {
                on.z = foe - 0.025;
                self.draw_dizzy(s, &mut on);
            }
            CLOTH => {
                on.z = s.depth(s.k).min(foe) - 0.09;
                self.draw_cloth(s, &mut on);
            }
            _ => {}
        }
    }

    fn front(&self, s: &Scene<'_>, on: &mut Seen<'_>) {
        let foe = s.depth(1 - s.k);
        on.z = foe - 0.02;
        self.draw_eyes(s, on);
        on.z = foe - 0.025;
        self.draw_dizzy(s, on);
        on.z = self.hits.star_depth(s);
        self.hits.draw_stars(s, on);
        on.z = s.depth(s.k).min(foe) - 0.09;
        self.draw_cloth(s, on);
    }

    fn after(&self, s: &Scene<'_>, arr: &mut Img<f32>, _drawn: &[DrawnBall]) {
        let Some(j) = self.joke(s.t).filter(|_| s.f.t < s.p.t_hs) else {
            return;
        };
        self.bend_post(s, j, arr);
        if let Some(b) = self.on_post(s, j) {
            let mut paper = b.paper();
            b.behind(&mut paper);
            b.front(&mut paper);
            paper.outline();
            paper.lay(arr);
        }
        if self.leaves(s, j) {
            let q = Held::new(s);
            if let Some(c) = gear::crescent(s, q.m.head, q.m.r) {
                c.lay(arr);
            }
            q.draw(arr);
        }
        if s.pose.holder == Holder::Post
            && let Some((_, i, _)) = j.bend.or_else(|| Some((0.0, j.wrap?.1?, 0.0)))
        {
            // the post has the mallet: it stands on it like a feather on a hat, and bends back with it
            let hand = self.post_top(s, j, i, 0.86);
            let foot = s.px(corner(i), 0.0);
            let (_, k, way) = self.bent(s, j).unwrap_or((i, 0.0, (0.0, 0.0)));
            let aside = [40.0, -30.0, 0.0, 30.0][i.rem_euclid(4) as usize];
            let up = dmath::atan2(
                -(46.0 - 0.7 * f64::abs(aside)) + 0.9 * k * way.1.max(0.0),
                aside + 1.7 * k * way.0,
            );
            let head = step(hand, up, 50.0);
            let r = gear::head_r(s, corner(i), 2.5);
            let mut m = Mallet::new(hand, head, r);
            m.bow = 5.0 * k * (hand.0 - foot.0).signum();
            let mut paper = m.paper();
            m.draw(&mut paper);
            paper.outline();
            paper.lay(arr);
        }
    }

    fn lasts(&self) -> f64 {
        3.0
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "mba_wrap" => Some(0.7),
            "mba_tap" => Some(0.7),
            "mba_post" => Some(2.2),
            "mba_face" => Some(1.6),
            "mba_bonk" => Some(4.0),
            "mba_spring" => Some(1.2),
            "hit" if e.s(7) == "post_spring" => Some(3.4),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        (e.kind == "mba_bonk").then_some(0.7)
    }

    fn give(&self, side: usize, y: f64, t: f64, u: f64) -> f64 {
        self.hits.give(side, y, t, u)
    }
}

impl YourTurn {
    fn draw_cloth(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        if let Some((c, th, k)) = self.joke(s.t).and_then(|j| self.cloth(s, j)) {
            draw_cloth(on, c, th, k, 16.0 * s.t);
        }
    }

    fn draw_dizzy(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let Some(j) = self.joke(s.t).filter(|_| s.seen(1 - s.k)) else {
            return;
        };
        let (c, r) = s.ball(1 - s.k);
        dizzy(on, c, r, self.stars(s, j), s.t);
    }

    /// The eyes that were under the bandana: they jump out of its head at the BONK, and then they turn.
    fn draw_eyes(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let Some((t1, _)) = self.joke(s.t).and_then(|j| j.bonk).filter(|_| s.seen(1 - s.k)) else {
            return;
        };
        let age = s.t - t1;
        if !(0.0..DIZZY).contains(&age) {
            return;
        }
        let (c, r) = s.ball(1 - s.k);
        let (sx, sy) = s.press(1 - s.k);
        let out = 1.0 - ss(HOLD, 0.32, age);
        let k = (1.0 + 0.55 * out) * (1.0 - ss(DIZZY - 0.14, DIZZY, age));
        if k < 0.1 {
            return;
        }
        let me = s.ball(s.k).0;
        let l = dist(me, c).max(1.0);
        // (toward the Marimba: that is where its face is)
        let to = ((me.0 - c.0) / l, (me.1 - c.1) / l);
        let at = (
            c.0 + to.0 * (6.0 + 9.0 * out),
            c.1 + 0.1 * r * sy + to.1 * (2.0 + 9.0 * out) - 2.0 * r / DRAWN,
        );
        let name = if out > 0.5 { "eyes_wide" } else { "eyes_dizzy" };
        sprite(name).draw(
            on,
            at,
            &Lay {
                k: (k * lerp(1.0, sx, 0.3), k * lerp(1.0, sy, 0.3)),
                ..Lay::default()
            },
        );
    }
}
