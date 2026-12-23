//! After the K.O. It won: for a beat there is nothing at all, then the sea is only what it is on a good evening, a low swell a
//! bar, and it stands on its board and lets itself be lifted; the crab has come over the rope and rides on the nose. It lost:
//! the ball is in pieces, the board stands there by itself for a beat, breaks across, and the crab takes the half with the
//! nose, and is gone with the last small swell of the day.

use bf_core::dmath::{self, PI};
use bf_core::grid::Grid;
use bf_core::surfing::{Kind, Wave};
use bf_picture::camera::Cam;
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::crab::{self, Mood};
use super::ink::{Fit, P2, PINK, PLUM, Pen, W2, lerp, pop, ppu, px, ss, star};
use super::rider::{self, Deck, SEAT, Stance};
use super::scene::{Ball, Scene, UP, add, from_screen, mul, sub};
use super::water;

/// Its shatter parts and how many of each.
pub(crate) const PARTS: [(&str, usize); 2] = [("foot", 2), ("string", 4)];

/// How high the evening's swell is, how high the last one that takes the crab home (pixels).
const SWELL: f64 = 30.0;
const RIPPLE: f64 = 13.0;

/// When the crests of the evening's swell pass under it, from `solo` until everybody is wanted at the start again.
pub(crate) fn swells(g: &Grid, solo: f64) -> Vec<f64> {
    let bars = ((g.t_glide - solo) / g.bar + 0.01).floor().max(0.0) as usize;
    (0..bars).map(|n| solo + n as f64 * g.bar + 2.0 * g.beat).collect()
}

/// When the board breaks after a K.O. whose freeze ends at `t_hs`; when its halves lie; when the crab gets on; when it is over
/// the rope.
pub(crate) fn breaks(g: &Grid, t_hs: f64) -> [f64; 4] {
    [1.5, 2.1, 4.6, 6.8].map(|b| t_hs + b * g.beat)
}

/// The end of a fight, from the end of the K.O.'s freeze on.
#[derive(Clone, Copy)]
pub(super) struct End<'a> {
    p: &'a PictureCtx,
    k: usize,
    /// The picture's own clock.
    t: f64,
}

impl<'a> End<'a> {
    pub(super) fn of(p: &'a PictureCtx, k: usize, t: f64) -> Option<End<'a>> {
        (p.t_ko.is_finite() && t >= p.t_hs).then_some(End { p, k, t })
    }

    pub(super) fn won(&self) -> bool {
        self.p.win == self.k
    }

    fn g(&self) -> &'a Grid {
        &self.p.show.grid
    }

    /// 0 until both glide home, 1 when they are there: then the video begins again.
    fn home(&self) -> f64 {
        ss(self.g().t_glide, self.g().t_rev, self.t)
    }

    /// 0 at the K.O., 1 when everybody has come down from it.
    fn settled(&self) -> f64 {
        ss(self.p.t_hs, self.p.t_hs + 0.4, self.t)
    }

    /// The swells of the evening.
    fn waves(&self) -> impl Iterator<Item = Wave> {
        let (beat, ko) = (self.g().beat, self.p.p_ko[self.k]);
        let t = self.t;
        let all = if self.won() {
            swells(self.g(), self.p.show.t_solo)
        } else {
            Vec::new()
        };
        all.into_iter()
            .map(move |ta| Wave {
                kind: Kind::Nose,
                side: 1,
                ta,
                beat,
                aim: ko,
                calm: Some(SWELL),
                ..Wave::default()
            })
            .filter(move |w| t > w.from() && t < w.until())
    }

    /// How the water moves whoever floats at `q`: forward on a crest and back behind it, and up.
    fn floats(&self, q: W2) -> (W2, f64) {
        let k = 1.0 - self.home();
        self.waves().fold(([0.0, 0.0], 0.0), |(d, h), w| {
            let far = w.split(q).0 - w.crest(self.t);
            let push = 0.42 * dmath::exp(-(far / 1.1) * (far / 1.1))
                - 0.12 * dmath::exp(-((far + 1.9) / 0.9) * ((far + 1.9) / 0.9));
            (add(d, mul(w.at(1.0, 0.0), k * push)), h.max(k * w.over(self.t, q)))
        })
    }

    /// How it stands there.
    pub(super) fn stance(&self, s: &Scene<'_>) -> Stance {
        let was = Scene {
            end: None,
            t: self.p.t_ko,
            ..*s
        };
        let was = Stance {
            left: 1.0,
            toes: 0.0,
            ..rider::stance(&was, self.p.t_ko)
        };
        let lift = self.floats(self.p.p_ko[self.k]).1 / SWELL;
        let beat = dmath::sin(PI * self.t / self.g().beat).abs();
        let easy = Stance {
            nose: 24.0,
            pitch: 7.0 * lift,
            roll: 6.0 * lift,
            legs: 8.0 + 2.0 * beat - 3.0 * lift,
            lean: 0.07 * dmath::sin(PI * self.t / self.g().beat),
            ..Stance::STAND
        };
        let now = Stance::between(&was, &easy, self.settled());
        let ready = rider::paddles(s, self.g().t_fight);
        Stance::between(&now, &ready, self.home())
    }

    /// The winner's ball, if it is the Ukulele; `was` is how it was drawn at the K.O.
    pub(super) fn me(&self, s: &Scene<'_>, was: &Ball) -> Ball {
        let st = self.stance(s);
        let (d, high) = self.floats(self.p.p_ko[self.k]);
        let (x, y) = super::scene::on_screen(d);
        let stands = (SEAT + st.legs + high) / UP - R;
        let u = self.settled();
        Ball {
            off: (super::scene::ACROSS * x, -0.86 * super::scene::ACROSS * y),
            turn: st.lean,
            ..Ball::up(lerp(was.lift, stands, u).max(0.0))
        }
    }

    // ---------------------------------------------------------------- what is drawn for it

    pub(super) fn water(&self, s: &Scene<'_>, pen: &mut Pen<'_>) {
        for w in self.waves() {
            water::wave(pen, s.cam, &w, self.t, (self.t * 30.0).floor() as i64);
        }
        if let Some(w) = self.last_one() {
            water::wave(pen, s.cam, &w, self.t, (self.t * 30.0).floor() as i64);
        }
    }

    /// Its hand, behind the ball.
    pub(super) fn hand(&self, s: &Scene<'_>, pen: &mut Pen<'_>) {
        let g = self.g();
        let (a, b) = (g.t_reassemble - g.bar, g.t_reassemble + 0.5 * g.bar);
        if !self.won() || !(a..b).contains(&self.t) || self.p.show.t_solo > a + 0.1 {
            return;
        }
        let k = pop(((self.t - a) / (0.6 * g.beat)).min(1.0)) * (1.0 - ss(b - 0.4 * g.beat, b, self.t));
        let (c, z) = (s.me_px(), s.size(s.me));
        // (it wags, twice a beat, for a bar)
        let wag = 0.3 * dmath::sin(2.0 * PI * (self.t - a) / g.beat) * (1.0 - ss(a + g.bar, a + 1.2 * g.bar, self.t));
        let at = (c.0 + z * (10.0 + 17.0 * k), c.1 - z * (4.0 + 30.0 * k));
        rider::shaka(pen, at, z * (0.5 + 0.62 * k), 0.35 + wag);
    }

    /// The crab, wherever it is on the canvas; `apron` when it is outside the ropes.
    pub(super) fn crab(&self, s: &Scene<'_>, pen: &mut Pen<'_>, apron: bool) {
        if self.won() {
            self.guest(s, pen, apron)
        } else {
            self.heir(s, pen, apron)
        }
    }

    /// It comes to stand on the winner's board.
    fn guest(&self, s: &Scene<'_>, pen: &mut Pen<'_>, apron: bool) {
        let g = self.g();
        let beat = g.beat;
        let from = self.p.t_hs + 0.7 * beat;
        let home = s.px(crab::HOME, 0.0);
        let hop = |a: P2, b: P2, u: f64, h: f64| (lerp(a.0, b.0, u), lerp(a.1, b.1, u) - h * 4.0 * u * (1.0 - u));
        let st = self.stance(s);
        let c = s.me_px();
        let z = s.size(s.me);
        let nose = rider::deck_under(c, &st, z).p(0.78, 0.0);
        // over the rope, across the canvas, up onto the nose; and home again with everybody
        let inside = s.px([2.5, 0.5], 0.0);
        let on = from + 3.0 * beat;
        let off = g.t_glide - 0.4 * beat;
        let run = |a: P2, b: P2, u: f64| {
            (
                lerp(a.0, b.0, u),
                lerp(a.1, b.1, u) - 3.0 * dmath::sin(6.0 * PI * u).abs(),
            )
        };
        let (at, mood, left, out) = if self.t < from {
            (home, Mood::Looks, true, true)
        } else if self.t < from + 0.7 * beat {
            (
                hop(home, inside, (self.t - from) / (0.7 * beat), 34.0),
                Mood::Runs,
                true,
                false,
            )
        } else if self.t < on - 0.5 * beat {
            let u = (self.t - from - 0.7 * beat) / (1.8 * beat);
            (
                run(inside, (nose.0 + 22.0, nose.1 + 12.0), u),
                Mood::Runs,
                inside.0 > nose.0,
                false,
            )
        } else if self.t < on {
            let u = (self.t - on + 0.5 * beat) / (0.5 * beat);
            (
                hop((nose.0 + 22.0, nose.1 + 12.0), nose, u, 18.0),
                Mood::Looks,
                true,
                false,
            )
        } else if self.t < off {
            // (and it jumps a little with every crest)
            let up = self
                .waves()
                .map(|w| w.b(self.t))
                .filter(|b| (0.0..1.0).contains(b))
                .map(|b| 9.0 * 4.0 * b * (1.0 - b));
            ((nose.0, nose.1 - up.fold(0.0, f64::max)), Mood::Idle, false, false)
        } else {
            let u = ((self.t - off) / (g.t_rev - off)).clamp(0.0, 1.0);
            let from = (nose.0, nose.1 + 8.0 * u);
            (run(from, home, u), Mood::Runs, home.0 < nose.0, u > 0.9)
        };
        if out == apron {
            crab::crab(pen, at, mood, left, crab::SIZE, self.t);
        }
    }

    // ---------------------------------------------------------------- it lost

    /// The last swell of the day, that carries the crab out: over the ring from the upper right.
    fn last_one(&self) -> Option<Wave> {
        let [.., on, _] = breaks(self.g(), self.p.t_hs);
        let w = Wave {
            kind: Kind::Nose,
            side: 1,
            ta: on,
            beat: self.g().beat,
            aim: self.p.p_ko[self.k],
            calm: Some(RIPPLE),
            ..Wave::default()
        };
        (!self.won() && self.t > w.from() && self.t < w.until()).then_some(w)
    }

    /// What is left of it, where it was; `z` as large as a ball there.
    pub(super) fn left(&self, s: &Scene<'_>, pen: &mut Pen<'_>, apron: bool) {
        let g = self.g();
        if self.won() || self.t > g.t_glide + 0.2 {
            return;
        }
        let ko = self.p.p_ko[self.k];
        let z = R * ppu(s.cam, ko, R) / super::scene::BALL;
        let foot = s.px(ko, 0.0);
        let [crack, lie, on, _] = breaks(g, self.p.t_hs);
        let back = ss(g.t_glide - 0.1, g.t_glide + 0.15, self.t);
        let z = z * (1.0 - back);
        if z < 0.05 {
            return;
        }
        let standing = Stance {
            nose: -90.0,
            ..Stance::STAND
        };
        if self.t < crack {
            if apron {
                return;
            }
            // it stands there by itself, and sways, and sways more
            let u = ss(self.p.t_hs, crack, self.t);
            let nose = -90.0 + (2.0 + 5.0 * u) * dmath::sin(9.0 * (self.t - self.p.t_hs));
            let a = nose.to_radians();
            let c = (foot.0 + 36.0 * z * dmath::cos(a), foot.1 + 36.0 * z * dmath::sin(a));
            pen.shadow(foot, 12.0 * z, 5.0 * z, 0.3);
            rider::board(pen, &Deck::at(c, &Stance { nose, ..standing }, z), &standing, z);
            return;
        }
        let u = ss(crack, lie, self.t);
        let up = 20.0 * 4.0 * u * (1.0 - u);
        if !apron {
            // the half with the tail falls to the left, and stays
            let nose = -90.0 + 68.0 * u;
            let c = (
                foot.0 - 6.0 * u * z,
                foot.1 - 36.0 * z * (1.0 - u) + 8.0 * u * z - 0.3 * up,
            );
            pen.shadow(
                (c.0 - 20.0 * u * z, c.1 + 8.0 * z),
                20.0 * z * u + 8.0,
                5.0 * z,
                0.25 * u,
            );
            rider::half(pen, &Deck::at(c, &Stance { nose, ..standing }, z), false, z);
        }
        let (at, tilt, out) = self.drifts(s, on);
        if out == apron {
            // the half with the nose falls to the right, and does not
            let nose = lerp(-90.0, 200.0 - 180.0, u) + tilt;
            let c = (lerp(foot.0, at.0, u), lerp(foot.1 - 36.0 * z, at.1, u) - up);
            let d = Deck::at(c, &Stance { nose, ..standing }, z);
            pen.shadow(
                (c.0 + 20.0 * u * z, c.1 + 8.0 * z),
                20.0 * z * u + 8.0,
                5.0 * z,
                0.25 * u,
            );
            rider::half(pen, &d, true, z);
            if self.t >= on {
                let m = d.p(0.45, 0.0);
                crab::crab(
                    pen,
                    (m.0, m.1 + 1.0),
                    Mood::Idle,
                    true,
                    crab::SIZE * (1.0 - back),
                    self.t,
                );
            }
        }
        let age = self.t - crack;
        if !apron && age < 0.12 {
            star(
                pen,
                (foot.0, foot.1 - 36.0 * z),
                10.0,
                24.0 + 80.0 * age,
                8,
                0.3,
                [255.0, 222.0, 150.0],
                0.55,
            );
        }
    }

    /// Where the half with the nose lies, then floats: over the canvas to the lower left, under the rope, onto the apron.
    /// Its place on the picture, how it rocks (degrees), whether it is outside the ropes.
    fn drifts(&self, s: &Scene<'_>, on: f64) -> (P2, f64, bool) {
        let ko = self.p.p_ko[self.k];
        let lies = add(ko, from_screen(0.25, 0.12));
        let to = [lies[0].clamp(-2.4, 2.4), 3.5];
        // (it goes with the crest, and stays where that leaves it)
        let [.., out] = breaks(self.g(), self.p.t_hs);
        let u = ((self.t - on - 0.1 * self.g().beat) / (out - on)).clamp(0.0, 1.0);
        let crest = self.last_one().map_or(to[1], |w| w.crest(self.t) + 0.1);
        let q1 = if self.t < on {
            lies[1]
        } else {
            crest.clamp(lies[1], to[1])
        };
        let q = [lerp(lies[0], to[0], u), q1];
        let high = self.last_one().map_or(0.0, |w| w.over(self.t, q));
        let c = s.px(q, 0.0);
        let rock = if u > 0.0 { 5.0 * dmath::sin(5.0 * self.t) } else { 0.0 };
        ((c.0, c.1 - high - 3.0 * dmath::sin(PI * u)), rock, q[1] > 3.02)
    }

    /// The crab on its way to what is left; once it is on it, [`Self::left`] draws it.
    fn heir(&self, s: &Scene<'_>, pen: &mut Pen<'_>, apron: bool) {
        let g = self.g();
        let beat = g.beat;
        let [crack, _, on, _] = breaks(g, self.p.t_hs);
        let home = s.px(crab::HOME, 0.0);
        if self.t >= g.t_glide {
            // round the front post, back to where it lives
            let u = ((self.t - g.t_glide) / (g.t_rev - g.t_glide)).clamp(0.0, 1.0);
            let from = [self.p.p_ko[self.k][0].clamp(-2.4, 2.4), 3.5];
            let post = [3.55, 3.55];
            let q = if u < 0.5 {
                add(from, mul(sub(post, from), 2.0 * u))
            } else {
                add(post, mul(sub(crab::HOME, post), 2.0 * u - 1.0))
            };
            if apron {
                let c = s.px(q, 0.0);
                let c = (c.0, c.1 - 3.0 * dmath::sin(8.0 * PI * u).abs());
                crab::crab(
                    pen,
                    c,
                    if u < 1.0 { Mood::Runs } else { Mood::Idle },
                    false,
                    crab::SIZE,
                    self.t,
                );
            }
            return;
        }
        if self.t >= on {
            return;
        }
        let from = crack + 0.5 * beat;
        let hop = |a: P2, b: P2, u: f64, h: f64| (lerp(a.0, b.0, u), lerp(a.1, b.1, u) - h * 4.0 * u * (1.0 - u));
        let inside = s.px([2.5, 0.5], 0.0);
        let (lies, ..) = self.drifts(s, on);
        let goal = (lies.0 + 18.0, lies.1 + 2.0);
        let (at, mood, out) = if self.t < from {
            (home, Mood::Looks, true)
        } else if self.t < from + 0.6 * beat {
            (
                hop(home, inside, (self.t - from) / (0.6 * beat), 34.0),
                Mood::Runs,
                false,
            )
        } else {
            let u = ((self.t - from - 0.6 * beat) / (on - from - 0.6 * beat)).clamp(0.0, 1.0);
            let c = (
                lerp(inside.0, goal.0, u),
                lerp(inside.1, goal.1, u) - 3.0 * dmath::sin(7.0 * PI * u).abs(),
            );
            (c, Mood::Runs, false)
        };
        if out == apron {
            crab::crab(pen, at, mood, at.0 > goal.0 || out, crab::SIZE, self.t);
        }
    }

    /// How near what is left of it is painted: like a ball that lay there.
    pub(super) fn deep(&self, s: &Scene<'_>) -> f64 {
        s.deep(self.p.p_ko[self.k], 0.2)
    }
}

// ------------------------------------------------------------------ what is left of it

/// One of its shatter parts, flying or lying; `false` if it is none of this form's.
pub(crate) fn part(arr: &mut Img<f32>, cam: &Cam, kind: &str, pos: [f64; 3], rot: f64) -> bool {
    if kind != "foot" {
        return false;
    }
    let q: W2 = [pos[0], pos[2]];
    let k = R * ppu(cam, q, pos[1]) / super::scene::BALL;
    let c = px(cam, q, pos[1] + 0.05);
    let mut pen = Pen::on(arr);
    if pos[1] > 0.06 {
        pen.shadow(px(cam, q, 0.0), 9.0 * k, 4.0 * k, 0.28);
    }
    let f = Fit::at(c).scaled(k).turned(rot);
    // a foot with its ankle
    let m = f
        .line(&[(-7.0, -10.0), (-6.0, 0.0)], 7.0)
        .or(&f.ell((1.0, 3.0), 11.0, 5.0, 0.0));
    pen.obj(&m, PINK, Some(PLUM), (0, -2), 1);
    for i in 0..4 {
        pen.obj(
            &f.ell((4.0 + 2.6 * f64::from(i), 5.0 - 0.9 * f64::from(i)), 2.0, 2.4, 0.0),
            PINK,
            None,
            (0, 0),
            1,
        );
    }
    true
}
