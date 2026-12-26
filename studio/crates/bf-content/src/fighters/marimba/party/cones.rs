//! The paper cones: the enemy grows one with every whack, like a lump in a cartoon, and with five of them it is the famous
//! star. They fly off when it bursts. A corner post that has been whacked keeps its own.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_core::py::wrap_pi;
use bf_picture::scene::POST_H;

use super::act::Scene;
use super::can::{Can, Paper};
use super::gear::{DRAWN, corner};
use super::kit::{P2, W2, lerp, rnd, spring, ss};
use super::props::{Cone, PAPERS};

/// Where the first four grow (degrees on the picture), so that the enemy's top stays free for its eyes and its bandana;
/// and where all of them stand when the fifth comes on top.
const GROW: [f64; 5] = [28.0, 152.0, 90.0, -140.0, -90.0];
const STAR: [f64; 5] = [-18.0, 126.0, 54.0, -162.0, -90.0];
/// Seconds the others take to make room for the fifth.
const ROOM: f64 = 0.22;
/// Seconds cones that have come off are in the air.
const OFF: f64 = 0.95;

/// How long a cone is that came `age` seconds ago: it shoots out too far, comes back too far, and is there.
pub(super) fn grown(age: f64) -> f64 {
    const AT: [(f64, f64); 6] = [
        (0.0, 0.2),
        (0.034, 0.5),
        (0.11, 1.42),
        (0.19, 0.84),
        (0.27, 1.08),
        (0.35, 1.0),
    ];
    if age < 0.0 {
        return 0.0;
    }
    for w in AT.windows(2) {
        if age < w[1].0 {
            return lerp(w[0].1, w[1].1, ss(w[0].0, w[1].0, age));
        }
    }
    1.0
}

/// The tassel comes when the cone is out.
fn tassel(age: f64) -> f64 {
    ss(0.08, 0.2, age)
}

/// All of them off at once.
#[derive(Clone, Copy, Debug)]
struct Off {
    t: f64,
    n: usize,
}

/// The cones of one fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Cones {
    /// When the enemy got one, and how many it had then.
    born: Vec<(f64, usize)>,
    offs: Vec<Off>,
    /// The posts' own: when, which corner.
    posts: Vec<(f64, i64)>,
    /// When a post was hit.
    boings: Vec<(f64, i64)>,
}

impl Cones {
    pub(super) fn read(&mut self, e: &Event) {
        match e.kind.as_str() {
            "mb_cone" if e.i(6) == 1 => self.posts.push((e.t, e.i(7))),
            "mb_cone" => self.born.push((e.t, e.i(3).clamp(1, 5) as usize)),
            "mb_boing" => self.boings.push((e.t, e.i(3))),
            "mb_burst" => self.offs.push(Off { t: e.t, n: 5 }),
            "mbb_bonk" => self.offs.push(Off {
                t: e.t,
                n: e.i(5).clamp(0, 5) as usize,
            }),
            _ => {}
        }
    }

    /// How long ago the enemy got its cone number `i` (from 0).
    fn age(&self, i: usize, t: f64) -> f64 {
        let n = self.born.partition_point(|b| b.0 <= t + 1e-9);
        self.born[..n]
            .iter()
            .rev()
            .find(|b| b.1 == i + 1)
            .map_or(9.0, |b| t - b.0)
    }

    /// The enemy's, behind its ball, which has turned by `turn`.
    pub(super) fn draw(&self, s: &Scene<'_>, turn: f64, on: &mut dyn Paper) {
        let n = s.pose.cones;
        let kk = 1 - s.k;
        if n == 0 || !s.seen(kk) {
            return;
        }
        let (c, r) = s.ball(kk);
        let k = r / DRAWN;
        let v = s.speed(kk);
        let room = if n == 5 {
            // (they make room a little before the fifth is out, and shake when it is)
            ss(0.0, ROOM, self.age(4, s.t))
        } else {
            0.0
        };
        let shock = spring(self.age(n - 1, s.t), 5.0, 7.0);
        // (they stand on the health ring, and on the glass when that has gone)
        let foot = lerp(26.0, 20.5, ss(s.p.t_hs, s.p.t_hs + 0.16, s.f.t));
        let mut paper = Can::round(c, 76.0 * k * s.press(kk).0.max(1.0), 76.0 * k * s.press(kk).1.max(1.0));
        for i in 0..n {
            let age = self.age(i, s.t);
            let (a, b) = (GROW[i] / 180.0 * PI, STAR[i] / 180.0 * PI);
            let own = if i + 1 == n {
                0.0
            } else {
                0.16 * shock * if i % 2 == 0 { 1.0 } else { -1.0 }
            };
            let th = a + wrap_pi(b - a) * room + turn + own;
            // the tassel hangs behind the way the ball goes
            let sway = ((v.0 * dmath::sin(th) - v.1 * dmath::cos(th)) * 0.02).clamp(-6.0, 6.0) + 5.0 * own;
            let cone = Cone {
                foot: foot * k,
                long: 27.0 * k,
                half: 11.0 * k,
                k: s.press(kk),
                tassel: tassel(age),
                sway,
                ..Cone::new(c, th, PAPERS[i])
            };
            cone.sized(grown(age)).draw(&mut paper);
        }
        paper.outline();
        paper.lay(on);
    }

    /// Whether some that have come off are still in the air.
    pub(super) fn any_loose(&self, t: f64) -> bool {
        self.offs.iter().any(|o| (0.0..OFF).contains(&(t - o.t)))
    }

    /// Those that have come off, tumbling away from where the enemy was.
    pub(super) fn flying(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        for o in self.offs.iter().filter(|o| (0.0..OFF).contains(&(s.t - o.t))) {
            let age = s.t - o.t;
            let c = s.px(s.was(1 - s.k, o.t), super::gear::DOWN + s.poses.at(o.t).foe_z);
            for i in 0..o.n {
                let sd = 91 + i as u64;
                let a = STAR[i] / 180.0 * PI;
                let v = 170.0 + 70.0 * rnd(sd, 1);
                let go = (1.0 - dmath::exp(-2.2 * age)) / 2.2;
                let p = (
                    c.0 + dmath::cos(a) * (24.0 + v * go),
                    c.1 + dmath::sin(a) * (24.0 + v * go) - 60.0 * go + 330.0 * age * age * 0.5,
                );
                let spin = a + age * (7.0 + 5.0 * rnd(sd, 2)) * if dmath::cos(a) >= 0.0 { 1.0 } else { -1.0 };
                let k = 1.0 - ss(0.72 * OFF, OFF, age);
                loose(on, p, spin, PAPERS[i], k);
            }
        }
    }

    /// The posts that have one, each as deep as its post.
    pub(super) fn post_layers(&self, t: f64) -> Vec<(W2, u32)> {
        (0..self.posts.len())
            .filter(|&i| self.posts[i].0 <= t)
            .map(|i| (corner(self.posts[i].1), i as u32))
            .collect()
    }

    /// Cone `i` of the posts.
    pub(super) fn draw_post(&self, s: &Scene<'_>, i: u32, on: &mut dyn Paper) {
        let Some(&(t0, which)) = self.posts.get(i as usize) else {
            return;
        };
        let age = s.t - t0;
        // (a second one on the same post stands beside the first)
        let before = self.posts[..i as usize].iter().filter(|p| p.1 == which).count();
        let base = [-146.0, -40.0, -30.0, -140.0][which.rem_euclid(4) as usize];
        let side = [0.0, 34.0, -34.0][before.min(2)];
        let hit = self
            .boings
            .iter()
            .rev()
            .find(|b| b.0 <= s.t && b.1 == which)
            .map_or(9.0, |b| s.t - b.0);
        let th = (base + side) / 180.0 * PI + 0.7 * spring(hit, 4.0, 3.2);
        let at = s.px(corner(which), 0.93 * POST_H);
        // (a video begins again where it ends: they are gone by then)
        let left = away(s);
        if left < 0.05 {
            return;
        }
        let cone = Cone {
            foot: 3.0,
            long: 20.0,
            half: 8.0,
            tassel: tassel(age) * left,
            sway: 6.0 * spring(hit, 4.0, 3.2),
            ..Cone::new(at, th, PAPERS[(i as usize) % 5])
        }
        .sized(grown(age) * left);
        let mut paper = Can::round(at, 42.0, 42.0);
        cone.draw(&mut paper);
        paper.outline();
        paper.lay(on);
    }
}

/// How much is left of what the fight has left behind, at the end of the video (1 until everything is put away).
pub(super) fn away(s: &Scene<'_>) -> f64 {
    let t = s.p.show.grid.t_reassemble;
    1.0 - ss(t - 0.3, t, s.f.t)
}

/// A cone that stands on nothing, its middle at `p`.
pub(super) fn loose(on: &mut dyn Paper, p: P2, th: f64, col: u8, k: f64) {
    if k < 0.08 {
        return;
    }
    let long = 27.0 * k;
    let foot = (p.0 - dmath::cos(th) * long / 2.0, p.1 - dmath::sin(th) * long / 2.0);
    let mut paper = Can::round(p, 34.0, 34.0);
    Cone {
        foot: 0.0,
        long,
        half: 11.0 * k,
        tassel: k,
        ..Cone::new(foot, th, col)
    }
    .draw(&mut paper);
    paper.outline();
    paper.lay(on);
}

#[cfg(test)]
mod tests {
    use bf_core::event::Value::{Float as F, Int as I};

    use super::super::act::tests::event;
    use super::*;

    #[test]
    fn a_cone_overshoots_and_settles() {
        assert!(grown(-0.1) == 0.0 && grown(0.0) < 0.3);
        assert!(grown(0.11) > 1.35 && grown(0.19) < 0.9 && grown(2.0) == 1.0);
    }

    #[test]
    fn cones_come_and_go_with_their_events() {
        let mut c = Cones::default();
        c.read(&event(1.0, "mb_cone", &[I(1), F(0.0), F(0.0), I(0), I(0)]));
        c.read(&event(2.0, "mb_cone", &[I(2), F(0.0), F(0.0), I(0), I(0)]));
        c.read(&event(3.0, "mb_cone", &[I(1), F(0.0), F(0.0), I(1), I(3)]));
        c.read(&event(4.0, "mb_burst", &[F(0.0), F(0.0), I(1), I(1)]));
        c.read(&event(5.0, "mb_cone", &[I(1), F(0.0), F(0.0), I(0), I(0)]));
        assert!((c.age(0, 2.5) - 1.5).abs() < 1e-9 && (c.age(0, 5.5) - 0.5).abs() < 1e-9);
        assert_eq!(c.post_layers(2.9).len(), 0);
        assert_eq!(c.post_layers(3.1)[0].0, corner(3));
        assert_eq!(c.offs.len(), 1);
    }
}
