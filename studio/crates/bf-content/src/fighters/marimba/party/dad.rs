//! The Dad: he films from outside the two upper ropes, always a step too close. When he is hit he drops out of sight behind
//! the ring's edge, the camera stays up and goes on filming, and he rises again with one bandage more.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::scene::AP;

use super::act::{Poses, Scene};
use super::can::Paper;
use super::gear::hop;
use super::kit::{P2, W2, lerp, spring, ss};
use super::marks;
use super::sprites::{Inks, Lay, dad, inks, sprite};

/// Where he is, what is left of him, and whether he is out of sight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct DadPose {
    pub(super) at: W2,
    pub(super) state: i64,
    pub(super) gone: bool,
}

/// Seconds from the hit until he is out of sight, and from the moment he rises until he stands.
const FALLS: f64 = 0.36;
const RISES: f64 = 0.46;
/// Pixels he goes down.
const DOWN: f64 = 62.0;
/// How high his chin is over his feet (pixels).
const CHIN: f64 = 29.0;

#[derive(Clone, Copy, Debug)]
struct Fall {
    t: f64,
    /// His state before it, and after.
    was: i64,
    next: i64,
    rises: f64,
    /// Nobody hit him: he only ducks.
    ducks: bool,
}

/// The Dad of one fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Dad {
    falls: Vec<Fall>,
    /// When there is something worth jumping for.
    joys: Vec<f64>,
}

/// Draws only what is over the ring's edge, for whoever stands behind it: a line across the picture.
struct Behind<'a> {
    on: &'a mut dyn Paper,
    edge: Option<(P2, P2)>,
}

impl Paper for Behind<'_> {
    fn put(&mut self, x: i64, y: i64, col: V3, a: f64) {
        if let Some((p, q)) = self.edge {
            let u = (x as f64 + 0.5 - p.0) / (q.0 - p.0);
            if y as f64 + 0.5 > lerp(p.1, q.1, u) {
                return;
            }
        }
        self.on.put(x, y, col, a);
    }
}

/// How he is drawn at one moment.
struct Now {
    name: &'static str,
    state: i64,
    /// Pixels he is lower than he stands.
    low: f64,
    /// Pixels his camera, held up alone, is over the edge (0: it is not to be seen).
    camera: f64,
    /// He is behind the edge, not on it.
    behind: f64,
    th: f64,
    k: P2,
}

impl Dad {
    pub(super) fn read(&mut self, e: &Event) {
        match e.kind.as_str() {
            "mb_dad" => self.falls.push(Fall {
                t: e.t,
                was: 0,
                next: e.i(3),
                rises: e.f(7),
                ducks: false,
            }),
            "mb_burst" | "mbb_bonk" | "mbc_crack" => self.joys.push(e.t),
            _ => {}
        }
    }

    /// `away`: when everything is put away at the end of the video. He ducks then, and comes up as he was at its beginning.
    pub(super) fn finish(&mut self, poses: &Poses, away: f64) {
        for f in &mut self.falls {
            f.was = poses.at(f.t - 0.05).dad.state;
            f.rises = f.rises.max(f.t + FALLS + 0.1);
        }
        let last = poses.at(away).dad.state;
        if last != 0 {
            self.falls.retain(|f| f.t < away - 0.1);
            self.falls.push(Fall {
                t: away - 0.1,
                was: last,
                next: 0,
                rises: away + 0.75,
                ducks: true,
            });
        }
    }

    fn now(&self, s: &Scene<'_>) -> Now {
        let q = s.pose.dad;
        let own = self.falls.iter().any(|f| f.ducks && s.t > f.rises);
        let beat = (s.t / s.beat).floor() as i64;
        let film = if beat % 2 == 0 { "film_a" } else { "film_b" };
        // (he rises on his toes with every beat)
        let u = (s.t / s.beat).fract();
        let mut now = Now {
            name: film,
            state: if own { 0 } else { q.state },
            low: if u < 0.25 { -1.0 } else { 0.0 },
            camera: 0.0,
            behind: 0.0,
            th: 0.0,
            k: (1.0, 1.0),
        };
        let i = self.falls.partition_point(|f| f.t <= s.t + 1e-9);
        if let Some(f) = i.checked_sub(1).map(|i| self.falls[i])
            && s.t < f.rises + RISES
        {
            let age = s.t - f.t;
            if age < FALLS && f.ducks {
                now.state = f.was;
                let v = age / FALLS;
                now.low = -4.0 * hop(v / 0.35) + DOWN * ss(0.35, 1.0, v);
                now.behind = ss(0.0, 0.35, v);
                return now;
            }
            if age < FALLS {
                // thrown up a little, then down like a stone
                now.name = "hit";
                now.state = f.was;
                let v = ((age - 0.07) / (FALLS - 0.07)).max(0.0);
                now.low = lerp(-9.0 * ss(0.0, 0.05, age), DOWN, v * v);
                now.behind = ss(0.0, 0.1, age);
                now.th = -0.28 * v;
                now.k = (1.0, 1.0 + 0.15 * v);
                return now;
            }
            now.behind = 1.0;
            now.state = f.next;
            let left = s.t - f.rises;
            if left < 0.0 {
                now.low = DOWN;
                // the camera comes up, and looks about for the fight
                now.camera = 27.0 * ss(FALLS, FALLS + 0.16, age) + 3.0 * spring(age - FALLS - 0.16, 2.5, 5.0);
                return now;
            }
            // he comes up three pixels too far, settles, and hops back onto the edge
            let v = left / RISES;
            let up = ss(0.0, 0.42, v);
            now.low = lerp(DOWN, -4.0, up) + 4.0 * ss(0.42, 0.6, v) - 6.0 * hop((v - 0.62) / 0.38);
            now.camera = 27.0 * (1.0 - ss(0.0, 0.18, v));
            now.behind = 1.0 - ss(0.64, 0.9, v);
            now.k = (1.0 - 0.1 * dmath::sin(PI * up), 1.0 + 0.12 * dmath::sin(PI * up));
            return now;
        }
        if q.gone && s.f.t < s.p.t_hs {
            now.low = DOWN;
            now.camera = 27.0;
            now.behind = 1.0;
            return now;
        }
        let i = self.joys.partition_point(|t| *t <= s.t + 1e-9);
        if let Some(t) = i.checked_sub(1).map(|i| self.joys[i]) {
            now.low -= 8.0 * hop((s.t - t - 0.08) / 0.3) + 5.0 * hop((s.t - t - 0.38) / 0.24);
        }
        now
    }

    /// Draws him on the picture before the upper ropes are on it, and then (`head`) his head and his camera once more: he
    /// leans over the top one.
    pub(super) fn draw(&self, s: &Scene<'_>, head: bool, on: &mut dyn Paper) {
        let at = s.pose.dad.at;
        if at == [0.0, 0.0] {
            return;
        }
        let now = self.now(s);
        if head && now.behind > 0.5 {
            return;
        }
        // the ring's edge on his side, and himself beyond it
        let left_side = at[0] < at[1];
        let out = |v: f64| lerp(v, -(AP + 0.12), now.behind);
        let (q, ends) = if left_side {
            ([out(at[0]), at[1]], ([-AP, -AP], [-AP, AP]))
        } else {
            ([at[0], out(at[1])], ([-AP, -AP], [AP, -AP]))
        };
        let edge = (now.behind > 0.05).then(|| (s.px(ends.0, 0.0), s.px(ends.1, 0.0)));
        let feet = s.px(q, 0.0);
        let look = s.px(s.foe, 0.6).0 < feet.0;
        if now.behind < 0.05 && !head {
            marks::shade(on, s.cam(), q, 0.34, 0.4);
        }
        // the red light of his camera is on every other half beat
        let mut dark: Inks = *inks();
        if (2.0 * s.t / s.beat).rem_euclid(2.0) > 1.0 {
            dark[usize::from(b'r')] = dark[usize::from(b'R')];
        }
        let mut sleeve = dark;
        if now.state == 5 {
            // (the arm that holds the camera up is wound round too)
            for (a, b) in [(b'o', b'c'), (b'O', b'C'), (b'j', b'c')] {
                sleeve[usize::from(a)] = dark[usize::from(b)];
            }
        }
        let mut on = Behind { on, edge };
        let lay = Lay {
            left: look,
            th: if look { -now.th } else { now.th },
            k: now.k,
            inks: Some(&dark),
            floor: if head {
                (feet.1 + now.low - CHIN).round() as i64
            } else {
                i64::MAX
            },
            ..Lay::default()
        };
        if now.low < DOWN - 1.0 {
            dad(now.state, now.name).draw(&mut on, (feet.0, feet.1 + now.low), &lay);
        }
        if now.camera > 1.0 {
            // (it turns from one side to the other: where is everybody?)
            let turn = ((s.t / s.beat).floor() as i64).rem_euclid(2) == 0;
            sprite("dad_camera_up").draw(
                &mut on,
                (feet.0, feet.1 + 33.0 - now.camera),
                &Lay {
                    left: turn != look,
                    th: 0.0,
                    k: (1.0, 1.0),
                    inks: Some(&sleeve),
                    ..lay
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use bf_core::event::Value::{Float as F, Int as I};

    use super::super::act::tests::{event, pose};
    use super::*;

    #[test]
    fn he_has_the_state_he_had_until_he_is_down() {
        let mut poses = Poses::default();
        poses.read(&pose(1.0, [0.0, 0.0, 1.0], 0, 0));
        let mut d = Dad::default();
        d.read(&event(1.0, "mb_dad", &[I(3), F(-3.4), F(0.0), I(0), F(1.1)]));
        d.finish(&poses, 60.0);
        assert_eq!((d.falls[0].was, d.falls[0].next), (2, 3));
        assert!(d.falls[0].rises > d.falls[0].t + FALLS);
    }
}
