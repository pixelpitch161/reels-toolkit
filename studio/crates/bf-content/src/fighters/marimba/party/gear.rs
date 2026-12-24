//! What a ball wears and holds at the party: the mallet in somebody's hand (or in the air, or stuck in the canvas), the
//! crescent behind its head, the bandana over a pair of eyes, and the eyes when it is off.
//!
//! A ball has no hands. The stick begins inside its health ring, over the glass, so that nobody asks who holds it.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::scene::{CORNERS, POST_H, R_BALL as R};

use super::act::{Eyes, Holder, Scene};
use super::can::{Can, Mask, PLAIN, Paper, step};
use super::kit::{P2, W2, deep, dist, lerp, lerp_p, ppu, ss};
use super::props::{Bandana, Mallet};
use super::sprites::{Lay, sprite};

/// A ball's radius on the picture where the props have their drawn size.
pub(super) const DRAWN: f64 = 22.0;
/// The head's radius in ring units, by its size.
const HEAD: [f64; 3] = [0.46, 0.51, 0.57];
/// The shortest a stick is ever seen (pixels).
const SHORT: f64 = 46.0;
/// Seconds of its way that the crescent shows.
const TRAIL: f64 = 0.13;

/// The corner posts in the order of the events: top, right, near, left.
pub(super) fn corner(i: i64) -> W2 {
    CORNERS[[3, 1, 2, 0][i.rem_euclid(4) as usize]]
}

/// The mallet, held or flying.
#[derive(Clone, Copy, Debug)]
pub(super) struct Held {
    pub(super) m: Mallet,
    /// How deep it lies, as the painter sorts.
    pub(super) z: f64,
    /// How far its head is in the canvas (0 to 1).
    pub(super) stuck: f64,
    /// Its size (it comes and goes with its ball).
    pub(super) k: f64,
}

/// The head's radius on the picture there.
pub(super) fn head_r(s: &Scene<'_>, q: W2, h: f64) -> f64 {
    HEAD[s.pose.size.clamp(0, 2) as usize] * ppu(s.cam(), q, h)
}

/// The end of the stick in the hand of a ball with its middle at `c` and `r` pixels big, whose mallet's head is at `head`.
pub(super) fn grip(c: P2, r: f64, head: P2) -> P2 {
    let d = dist(c, head);
    let u = if d > 1.0 {
        ((head.0 - c.0) / d, (head.1 - c.1) / d)
    } else {
        (0.0, -1.0)
    };
    // (when the head is near, it reaches right across its own glass)
    let out = (0.9 * r).min(d - SHORT);
    (c.0 + u.0 * out, c.1 + u.1 * out)
}

impl Held {
    /// The mallet as the fight has it.
    pub(super) fn new(s: &Scene<'_>) -> Held {
        let q = &s.pose;
        let (at, h) = (q.head, q.head_z);
        let head = s.px(at, h);
        let r = head_r(s, at, h);
        let mut z = deep(s.cam(), at, h);
        // it lies over whom it touches
        let foe = s.foe;
        if dmath::hypot(at[0] - foe[0], at[1] - foe[1]) < 1.25 {
            z = z.min(s.depth(1 - s.k) - 0.06);
        }
        let by = |kk: usize, z: f64| {
            let (c, r) = s.ball(kk);
            let own = s.depth(kk);
            // before its ball or behind it, never in it
            let z = if z > own { z.max(own + 0.03) } else { z.min(own - 0.05) };
            (grip(c, r, head), z)
        };
        let (hand, z) = match q.holder {
            Holder::Marimba | Holder::Stuck => by(s.k, z),
            Holder::Enemy => by(1 - s.k, z),
            Holder::Nobody => (step(head, 11.0 * s.t, -54.0), z),
            Holder::Grandma => ((head.0 + 26.0, head.1 + 48.0), z),
            Holder::Post => {
                let c = [0, 1, 2, 3]
                    .map(corner)
                    .into_iter()
                    .min_by(|a, b| {
                        let d = |p: &W2| dmath::hypot(p[0] - at[0], p[1] - at[1]);
                        d(a).total_cmp(&d(b))
                    })
                    .unwrap_or(at);
                (s.px(c, 0.8 * POST_H), z)
            }
        };
        Held {
            m: Mallet::new(hand, head, r),
            z,
            stuck: if q.holder == Holder::Stuck { 1.0 } else { 0.0 },
            k: 1.0,
        }
    }

    /// Draws it.
    pub(super) fn draw(&self, on: &mut dyn Paper) {
        if self.k < 0.05 {
            return;
        }
        let mut m = self.m;
        if self.k < 0.99 {
            m.head = lerp_p(m.hand, m.head, self.k);
            m.r *= self.k;
            m.stick *= self.k.sqrt();
        }
        let mut s = m.paper();
        if self.stuck <= 0.02 {
            m.draw(&mut s);
            s.outline();
            s.lay(on);
            return;
        }
        // the hole it has made, and what of the head is above it
        let (rx, ry) = (1.28 * m.r, 0.56 * m.r);
        let c = (m.head.0, m.head.1 + 0.45 * m.r);
        let hole = s.ell(c, rx, ry);
        let mut pit = s.clone();
        pit.part(&pit.ell(c, rx + 2.0, ry + 1.6), b'C', PLAIN);
        pit.fill(&hole, b'K');
        pit.outline();
        pit.lay(on);
        m.draw(&mut s);
        s.outline();
        let below: Mask = s.mask(|x, y| {
            let u = (x - c.0) / rx;
            y > c.1
                + if u.abs() < 1.0 {
                    ry * (1.0 - u * u).sqrt()
                } else {
                    -ry * 0.4
                }
        });
        s.fill(&below, b'.');
        s.lay(on);
        // the torn canvas stands up in front of it
        let mut rags = m.paper();
        for i in 0..5 {
            let a = PI * (0.12 + 0.19 * f64::from(i));
            let p = (c.0 + rx * dmath::cos(a), c.1 + ry * dmath::sin(a));
            let tip = (p.0 + 2.5 * dmath::cos(a), p.1 - 4.5 - 1.5 * f64::from(i % 2));
            let flap = rags.poly(&[(p.0 - 4.0, p.1 + 1.0), tip, (p.0 + 4.0, p.1 + 1.0)]);
            rags.part(&flap, b'c', PLAIN);
        }
        rags.outline();
        rags.lay(on);
    }
}

/// The crescent behind the mallet's head: the way it has come in the last moment, as thin as a line where it begins. Two
/// solid tones, white outside and light turquoise inside. Nothing when it is slow.
pub(super) fn crescent(s: &Scene<'_>, head: P2, r: f64) -> Option<Can> {
    let past = |t: f64| {
        let q = s.poses.at(t);
        (q.holder != Holder::Stuck).then(|| s.px(q.head, q.head_z))
    };
    const N: usize = 14;
    let now = past(s.t)?;
    let mut way: Vec<P2> = Vec::with_capacity(N + 1);
    for i in 0..=N {
        let t = s.t - TRAIL * (1.0 - i as f64 / N as f64);
        // (the fight has a place every thirtieth of a second: between them the way is round, not in corners)
        let (a, b, c) = (past(t - 0.02)?, past(t)?, past((t + 0.02).min(s.t))?);
        let p = (0.25 * (a.0 + c.0) + 0.5 * b.0, 0.25 * (a.1 + c.1) + 0.5 * b.1);
        // (whoever holds it may hold it a little elsewhere)
        way.push((p.0 + head.0 - now.0, p.1 + head.1 - now.1));
    }
    way[N] = head;
    ribbon(&way, r)
}

/// A crescent along `way`, `r` the radius of what has come along it.
pub(super) fn ribbon(way: &[P2], r: f64) -> Option<Can> {
    let n = way.len();
    let long: f64 = way.windows(2).map(|w| dist(w[0], w[1])).sum();
    if n < 3 || !long.is_finite() || long < 2.1 * r {
        return None;
    }
    let strong = ss(2.1 * r, 3.4 * r, long);
    // its outer side is the one it bends away from
    let bend: f64 = way
        .windows(3)
        .map(|w| (w[1].0 - w[0].0) * (w[2].1 - w[1].1) - (w[1].1 - w[0].1) * (w[2].0 - w[1].0))
        .sum();
    let (a, b) = (way[0], way[n - 1]);
    let out = if bend.abs() > 0.02 * long * long {
        -bend.signum()
    } else if b.0 >= a.0 {
        // (a straight one is white on top)
        -1.0
    } else {
        1.0
    };
    let edge = |i: usize, k: f64| {
        let (p, q) = (way[i.saturating_sub(1)], way[(i + 1).min(n - 1)]);
        let l = dist(p, q).max(1e-6);
        let nrm = (-(q.1 - p.1) / l * out, (q.0 - p.0) / l * out);
        let u = i as f64 / (n - 1) as f64;
        let w = 0.95 * r * strong * u * dmath::pow(u.max(1e-6), 0.25);
        (way[i].0 + nrm.0 * w * k, way[i].1 + nrm.1 * w * k)
    };
    let side = |k: f64| (0..n).map(|i| edge(i, k)).collect::<Vec<_>>();
    let mut s = Can::over(way, 1.4 * r + 4.0);
    // (piece by piece: a way that crosses itself has no holes)
    for (ka, kb, col) in [(1.0, 0.1, b'W'), (0.1, -0.85, b'u')] {
        let (a, b) = (side(ka), side(kb));
        for i in 0..n - 1 {
            let m = s.poly(&[a[i], a[i + 1], b[i + 1], b[i]]);
            s.fill(&m, col);
        }
    }
    s.outline();
    Some(s)
}

/// The bandana round ball `kk`, whose wearer looks to `face` (on the picture), if it is to be seen; `up`: as a headband.
pub(super) fn bandana(s: &Scene<'_>, kk: usize, face: f64, up: bool) -> Bandana {
    let (c, r) = s.ball(kk);
    let (sx, sy) = s.press(kk);
    let k = r / DRAWN;
    let v = s.speed(kk);
    let fast = |v: f64| (v / 260.0).clamp(-1.0, 1.0);
    let pace = dmath::hypot(v.0, v.1);
    let b = Bandana::on(c, face);
    let b = if up { b.up() } else { b };
    Bandana {
        at: (c.0, c.1 + (b.at.1 - c.1) * k * sy),
        w: b.w * k * sx,
        h: b.h * k * sy.max(0.6),
        tail: b.tail * k,
        v: (fast(v.0), fast(v.1)),
        // (the tails breathe with the beat, and flutter when it runs)
        wave: s.t * (PI / s.beat + 14.0 * (pace / 300.0).min(1.0).round()),
        tilt: 0.04 * dmath::sin(TAU * s.t / (2.0 * s.beat)),
        ..b
    }
}

/// The eyes of a ball that looks to `face`, `name` as in `sprites.txt` without `eyes_`: they stand on it.
pub(super) fn eyes(s: &Scene<'_>, kk: usize, face: f64, name: Option<&str>, on: &mut dyn Paper) {
    let (c, r) = s.ball(kk);
    let (_, sy) = s.press(kk);
    let away = dmath::cos(face);
    let name = name.unwrap_or(if away.abs() > 0.45 { "side" } else { "ahead" });
    // (a blink every few seconds, never while they are wide open)
    let blinks = (s.t / 2.9).fract() * 2.9 < 0.13 && !matches!(name, "wide" | "dizzy");
    let name = if blinks { "shut" } else { name };
    let at = (
        c.0 + 5.0 * away * r / DRAWN,
        c.1 - 25.0 * r / DRAWN * sy + if s.pose.eyes == Eyes::Headband { 2.0 } else { 0.0 },
    );
    sprite(&format!("eyes_{name}")).draw(
        on,
        at,
        &Lay {
            left: away < 0.0 && name == "side",
            k: (lerp(1.0, s.press(kk).0, 0.6), lerp(1.0, sy, 0.6)),
            ..Lay::default()
        },
    );
}

/// How high somebody who hops is, `u` of the hop (0 to 1).
pub(super) fn hop(u: f64) -> f64 {
    if (0.0..1.0).contains(&u) {
        4.0 * u * (1.0 - u)
    } else {
        0.0
    }
}

/// A ball on the floor.
pub(super) const DOWN: f64 = R;
