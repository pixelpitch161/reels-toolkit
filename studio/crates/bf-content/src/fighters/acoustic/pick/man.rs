//! The man himself: a red pick on his head, white socks in sandals under him, and how he looks for the pick everywhere but there. Nobody says a
//! word in this form: he looks about, he shakes his head, and the pick gleams.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::Scene;
use super::kit::{Lay, P2, RING, W2, gleam, lerp_p, ppu, px, spring, sprite, ss, star};
use crate::fighters::acoustic::ending::FIRST_LOOK;

/// How far off the middle of his head it sits (pixels) and how crooked (radians).
pub(super) const OFF: f64 = 8.0;
pub(super) const TILT: f64 = 0.3;
/// How many of its rows are sunk into the ring.
const SUNK: f64 = 5.0;
/// Before the bell: the beat of the count-in he strums on, and how long the pick is in the air.
const TOSS_AT: f64 = 1.0;
const TOSS: f64 = 1.0;
/// The same when somebody knocks it off (beats).
const KNOCK: f64 = 1.0;
/// How high it goes (pixels) and how often it turns over.
pub(super) const HIGH: f64 = 60.0;

/// What the picture knows of him.
#[derive(Clone, Debug, Default)]
pub(super) struct Man {
    beat: f64,
    /// He strums and it flies; the bell.
    toss: f64,
    bell: f64,
    /// When the health rings come on.
    rings: f64,
    knocks: Vec<f64>,
    /// It has slid off his head: from when, until when (for good, unless the move was broken off just then).
    off: Vec<(f64, f64)>,
    /// When he has it in his hand.
    pub(super) found: Option<f64>,
}

impl Man {
    pub(super) fn read(&mut self, e: &Event) {
        match e.kind.as_str() {
            "ag_knock" => self.knocks.push(e.t),
            "agl_red" => self.off.push((e.t, f64::INFINITY)),
            "agl_oh" => self.found = self.found.or(Some(e.t)),
            "agl_end" if e.i(3) != 0 => self.found = self.found.or(Some(e.t)),
            "agl_end" => {
                if let Some(o) = self.off.last_mut() {
                    o.1 = o.1.min(e.t);
                }
            }
            _ => {}
        }
    }

    pub(super) fn finish(&mut self, p: &PictureCtx) {
        let g = &p.show.grid;
        self.beat = g.beat;
        self.toss = g.count[0].0 + TOSS_AT * g.beat;
        self.bell = g.t_fight;
        self.rings = g.t_fight + 0.85;
    }

    /// Whether the pick is on his head at `t` (or on its way there).
    pub(super) fn wears(&self, t: f64) -> bool {
        !self.off.iter().any(|o| (o.0..o.1).contains(&t))
    }

    /// Where it sits: on the ball whose middle is `c`, `r` its radius without the ring, `sy` how it is squashed.
    pub(super) fn seat(c: P2, r: f64, ring: f64, sx: f64, sy: f64) -> P2 {
        let h = sprite("pick_up").h as f64;
        (c.0 + OFF * sx, c.1 - r * sy - ring - 0.5 * h + SUNK - 0.6)
    }

    /// Which way he looks right after the bell, -1 (left) to 1: left, right, left. The part plucks a note for each, half a beat apart.
    pub(super) fn looks(&self, t: f64) -> f64 {
        let b = (t - self.bell) / self.beat - FIRST_LOOK;
        [(0.0, -1.0), (0.5, 2.0), (1.0, -2.0), (1.5, 1.0)]
            .into_iter()
            .map(|(at, by)| by * ss(at - 0.12, at + 0.12, b))
            .sum()
    }

    /// He has looked everywhere, and there it gleams (0 to 1).
    pub(super) fn gleams(&self, t: f64) -> Option<f64> {
        let u = ((t - self.bell) / self.beat - FIRST_LOOK - 1.4) / 0.8;
        (0.0..1.0).contains(&u).then_some(u)
    }

    /// The pick on his head; `shines`: how far its gleam is.
    pub(super) fn pick(&self, s: &Scene<'_>, arr: &mut Img<f32>, preen: f64, shines: Option<f64>) {
        let t = s.f.t;
        if !self.wears(s.t) {
            return;
        }
        let st = &s.f.fs[s.k];
        if !st.vis || t < self.toss - 0.6 * self.beat {
            return;
        }
        let r = R * ppu(s.cam(), s.me, R) * st.scale;
        let ring = RING * ss(self.rings - 0.12, self.rings, t);
        let (sx, sy) = (st.sx.unwrap_or(1.0), st.sy.unwrap_or(1.0));
        let c = s.me_px();
        let seat = Man::seat(c, r, ring, sx, sy);
        let sp = sprite("pick_up");
        // it is in the air: thrown up before the bell, or knocked off
        let up = [(self.toss, TOSS)]
            .into_iter()
            .chain(self.knocks.iter().map(|&k| (k, KNOCK)))
            .find(|&(a, len)| t >= a - 1e-9 && t < a + len * self.beat);
        if let Some((a, len)) = up {
            let u = ((t - a) / (len * self.beat)).clamp(0.0, 1.0);
            let from = if a == self.toss {
                (c.0 + 0.55 * r, c.1 + 0.35 * r)
            } else {
                seat
            };
            let q = lerp_p(from, seat, u);
            let y = q.1 - HIGH * 4.0 * u * (1.0 - u);
            let k = 1.0 + 0.25 * dmath::sin(PI * u);
            sp.draw(
                arr,
                (q.0 + 10.0 * dmath::sin(PI * u), y),
                &Lay {
                    k: (k, k),
                    th: 2.0 * TAU * u + TILT * u,
                    ..Lay::default()
                },
            );
            return;
        }
        if t < self.toss {
            // in his hand: he strums
            let u = ((t - self.toss) / (0.6 * self.beat) + 1.0).clamp(0.0, 1.0);
            sp.draw(
                arr,
                (c.0 + 0.55 * r, c.1 + 0.35 * r - 10.0 * dmath::sin(PI * u)),
                &Lay {
                    k: (0.9, 0.9),
                    th: PI + 0.4,
                    a: ss(0.0, 0.2, u),
                    ..Lay::default()
                },
            );
            return;
        }
        // it lags behind his head a little, and rocks when it has just landed
        let was = s.p.run.p(s.p.sim_i(t - 0.07), s.k);
        let old = px(s.cam(), was, R + s.me_z);
        let lag = ((c.0 - old.0) * 0.035).clamp(-0.3, 0.3);
        let last = self
            .knocks
            .iter()
            .rfind(|k| t >= **k)
            .map_or(self.toss + TOSS * self.beat, |k| k + KNOCK * self.beat);
        let rock = 0.35 * spring(t - last, 5.0, 6.0);
        let straight = 1.0 - preen;
        sp.draw(
            arr,
            (seat.0 - OFF * sx * preen, seat.1 + 0.6 * dmath::sin(9.0 * lag)),
            &Lay {
                th: TILT * straight - lag + rock,
                ..Lay::default()
            },
        );
        let age = t - last;
        if (0.0..0.22).contains(&age) {
            star(
                arr,
                (seat.0, seat.1 + 8.0),
                14.0,
                26.0,
                5,
                age / 0.22,
                5,
                [255.0, 240.0, 200.0],
            );
        }
        if let Some(u) = shines {
            gleam(arr, (seat.0 + 5.0, seat.1 - 5.0), 22.0, u);
        }
    }

    /// Socks and sandals.
    pub(super) fn feet(s: &Scene<'_>, arr: &mut Img<f32>) {
        let st = &s.f.fs[s.k];
        let t = s.f.t;
        let k = (s.size(s.me) * st.scale).clamp(0.8, 1.15);
        let c = px(s.cam(), s.me, 0.0);
        let ball = s.me_px();
        let r = R * ppu(s.cam(), s.me, R) * st.scale;
        // how fast he goes, and which way
        let was = s.p.run.p(s.p.sim_i(t - 0.1), s.k);
        let v: W2 = [(s.me[0] - was[0]) / 0.1, (s.me[1] - was[1]) / 0.1];
        let fast = if s.f.in_fight {
            dmath::hypot(v[0], v[1]).min(4.0)
        } else {
            0.0
        };
        let left = if fast > 0.25 {
            v[0] - v[1] < 0.0
        } else {
            s.faces() < 0.0
        };
        let up = (s.me_z * ppu(s.cam(), s.me, 0.0)).max(0.0);
        // in the air they dangle under the ball
        let foot = ball.1 + r * st.sy.unwrap_or(1.0) + 9.0 * k;
        let ph = TAU * t * (1.2 + 0.9 * fast).min(4.0);
        for (i, side) in [(0, -1.0), (1, 1.0)] {
            let a = ph + PI * f64::from(i);
            let step = (fast / 1.5).min(1.0);
            let lift = (dmath::sin(a)).max(0.0) * 4.0 * step;
            let run = dmath::cos(a) * 4.0 * step;
            let q = (
                c.0 + side * 9.0 * k + run,
                foot - lift
                    + if up > 2.0 {
                        2.0 * dmath::sin(9.0 * t + side)
                    } else {
                        0.0
                    },
            );
            sprite(if i == 0 { "sandal_a" } else { "sandal_b" }).draw(
                arr,
                q,
                &Lay {
                    k: (k, k),
                    left,
                    ..Lay::default()
                },
            );
        }
    }

    /// Where his playing hand is.
    pub(super) fn hand(s: &Scene<'_>) -> P2 {
        let c = s.me_px();
        let r = s.ball_r(s.me);
        (c.0 + s.faces() * 0.66 * r, c.1 + 0.42 * r)
    }

    /// Once he has found it he holds it at the strings, and it flicks with every stroke.
    pub(super) fn holds(&self, s: &Scene<'_>, arr: &mut Img<f32>, strokes: f64) {
        if self.found.is_none_or(|f| s.t < f + self.beat) || !s.f.fs[s.k].vis {
            return;
        }
        let side = s.faces();
        let q = Man::hand(s);
        let q = (q.0, q.1 + 7.0 * strokes);
        sprite("pick_up").draw(
            arr,
            q,
            &Lay {
                k: (0.8, 0.8),
                th: PI - side * 0.35 + 0.5 * strokes,
                ..Lay::default()
            },
        );
    }
}
