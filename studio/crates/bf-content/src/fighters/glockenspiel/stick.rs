//! GLOCKENSPIEL's stick: its ball is the head of a mallet, and the blue and white striped stick is its tail. It trails behind
//! the ball a little late and swings past its place before it settles; at the cue it snaps to the far side of the shot;
//! while it waits its end taps the beat on the floor; struck, it whips round. Badly hurt, it has a kink.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::look::FrameCtx;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL as R;

use super::ricochet::Ricochet;
use super::scene::StickAt;
use super::steel::{
    BRASS, BRASS_LIGHT, P2, Pen, STRIPE_BLUE, STRIPE_WHITE, W2, add, cast, dot, mix, mul, norm, on_screen, perp, scale,
    ss, sub, to_ud, ud, unit, world,
};
use super::strike::WHIP;

/// Steps a second its swing is worked out at.
const RATE: f64 = 120.0;
/// Its spring (radians a second) and how damped it is.
const SPRING: f64 = 17.0;
const DAMP: f64 = 0.5;
/// From the ball's middle: where it comes out, where it ends.
const FROM: f64 = 0.52;
pub(super) const TO: f64 = 1.72;
/// Its width, and a stripe's, in pixels.
pub(super) const WIDE: f64 = 8.0;
const BAND: f64 = 5.5;
/// Its angle while it is held aside: to the left, a little toward the camera.
const ASIDE: f64 = 0.93 * PI;
/// Before a blow it is cocked: this far round to the side from its place behind the ball, and its end this
/// much higher where it points up the screen.
const COCK: f64 = 1.75;
const COCK_HIGH: f64 = 0.6;
/// The blow swings it through that place to this far on its other side.
const THROUGH: f64 = 0.75;
/// How far back in steps its smear reaches, and the least turn in that time that leaves one.
const SMEAR: usize = 5;
const FAST: f64 = 0.62;
/// Below this HP it has a kink.
const HURT: f64 = 25.0;

/// The stick through the whole fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Stick {
    /// Its fighter's side.
    k: usize,
    t0: f64,
    beat: f64,
    /// Its angle on the floor (0 to the right on the screen, a quarter turn is toward the camera), how high its end is and how
    /// far its stripes have wound, step by step.
    ang: Vec<f64>,
    end: Vec<f64>,
    wound: Vec<f64>,
    /// From when to when it is held out to the side after the K.O., for the rooster's house behind the ball.
    aside: Option<(f64, f64)>,
}

fn angle(w: W2) -> f64 {
    let q = to_ud(w);
    dmath::atan2(q[1], q[0])
}

fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}

/// Its colour `s` pixels from the ball (of `of`) and `n` across it, its stripes `wound` round.
pub(super) fn stripes(s: f64, n: f64, of: f64, wound: f64) -> V3 {
    if s < 5.0 {
        // a brass ferrule where it goes into the ball
        return if n < -0.2 { BRASS_LIGHT } else { BRASS };
    }
    if s > of - 3.5 {
        return scale(STRIPE_BLUE, 0.7);
    }
    let v = (s / (2.0 * BAND) + 0.24 * n - wound).rem_euclid(1.0);
    if v < 0.5 {
        STRIPE_BLUE
    } else {
        mix(STRIPE_WHITE, STRIPE_BLUE, 0.02)
    }
}

impl Stick {
    /// Works its swing out from the fight; `special` says what a special does with it.
    pub fn read(p: &PictureCtx, k: usize, r: &Ricochet, special: impl Fn(f64) -> Option<StickAt>) -> Stick {
        let g = &p.show.grid;
        let mut s = Stick {
            k,
            t0: g.t_fight,
            beat: g.beat,
            ..Stick::default()
        };
        let hits: Vec<f64> = (p.rec.events.iter())
            .filter(|e| e.kind == "hit" && e.i(3) == k as i64)
            .map(|e| e.t)
            .collect();
        let n = ((p.t_ko - g.t_fight).max(0.0) * RATE) as usize + 1;
        let (mut a, mut v, mut h, mut w) = (-PI / 2.0, 0.0, 0.4, 0.0);
        let mut next = 0;
        // the side it is cocked to, and the blow it is in: how it stood when that began
        let (mut side, mut swing): (f64, Option<(f64, f64)>) = (1.0, None);
        for i in 0..n {
            let t = g.t_fight + i as f64 / RATE;
            if let Some(b) = r.strike.blow(t) {
                // a mallet's blow: it whips round behind the ball, faster and faster, into the contact
                let back = angle(mul(b.way, -1.0));
                let (from, high) = *swing.get_or_insert((wrap(a - back), h));
                let u = 1.0 - (b.t - t) / WHIP;
                let on = back + from + (-side * THROUGH - from) * dmath::pow(u, 1.7);
                v = 0.8 * wrap(on - a) * RATE;
                a = wrap(on);
                h = high + (0.25 - high) * u * u;
                w += (0.5 + 0.35 * v.abs()) / RATE;
                s.ang.push(a);
                s.end.push(h);
                s.wound.push(w);
                continue;
            }
            let landed = swing.take().is_some();
            let q = p.sim_i(t);
            let (me, foe) = (p.run.p(q, k), p.run.p(q, 1 - k));
            // tapping the beat with its end while it waits
            let beat = (t / g.beat).rem_euclid(1.0);
            let tap = 0.4 * (1.0 - ss(0.0, 0.22, (1.0 - beat).min(beat * 1.6)));
            let mut to_h = 0.42 - tap;
            let mut stiff = 1.0;
            let to = if let Some(StickAt::Points(way, high) | StickAt::Lent(way, high)) = special(t) {
                to_h = high;
                way
            } else if let Some(way) = r.cue(t) {
                to_h = 0.5;
                stiff = 1.5;
                mul(way, -1.0)
            } else if let Some(l) = r.leg(t) {
                to_h = 0.5;
                let back = unit(sub(l.from, l.to));
                match l.what {
                    // on the way to the enemy it stays behind to one side, raised for the blow
                    1 => {
                        if t - l.t0 < 1.5 / RATE {
                            side = if wrap(a - angle(back)) < 0.0 { -1.0 } else { 1.0 };
                        }
                        stiff = 1.3;
                        let on = angle(back) + side * COCK;
                        // (pointing at the camera it would only look shorter)
                        to_h = 0.5 + COCK_HIGH * (-dmath::sin(on)).max(0.0);
                        ud(dmath::cos(on), dmath::sin(on))
                    }
                    // sprung back it still points away from them
                    2 => unit(sub(me, foe)),
                    _ => back,
                }
            } else {
                unit(sub(me, foe))
            };
            if hits.get(next).is_some_and(|&th| th <= t) {
                next += 1;
                if !landed {
                    v += 15.0;
                }
            }
            let k = SPRING * stiff;
            v += (wrap(angle(to) - a) * k * k - 2.0 * DAMP * k * v) / RATE;
            a = wrap(a + v / RATE);
            h += (to_h - h) * (22.0 / RATE).min(1.0);
            w += (0.5 + 0.35 * v.abs()) / RATE;
            s.ang.push(a);
            s.end.push(h);
            s.wound.push(w);
        }
        s
    }

    /// Holds it out to the side from when to when (the video's time).
    pub fn make_way(&mut self, stay: Option<(f64, f64)>) {
        self.aside = stay.map(|(a, b)| (a - PictureCtx::HITSTOP, b - PictureCtx::HITSTOP));
    }

    /// Its way over the floor, how high its end is, and how far its stripes have wound at `t`.
    fn at(&self, t: f64) -> (W2, f64, f64) {
        let x = (t - self.t0) * RATE;
        if x < 0.0 || self.ang.is_empty() {
            // before the bell it counts in: held up behind the ball, tipping on each beat
            let b = (t / self.beat).rem_euclid(1.0);
            let nod = 1.0 - ss(0.0, 0.5, b.min(1.0 - b));
            let a = -PI / 2.0 + 0.32 * dmath::sin(PI * t / self.beat);
            return (ud(dmath::cos(a), dmath::sin(a)), 0.5 - 0.35 * nod, 0.6 * t);
        }
        let i = (x as usize).min(self.ang.len() - 1);
        // after the K.O. it swings up behind it and beats time again
        let past = (t - (self.t0 + self.ang.len() as f64 / RATE)).max(0.0);
        let up = self.ang[i] + wrap(-PI / 2.0 - self.ang[i]) * ss(0.2, 0.8, past);
        // held out to the left while the rooster's house stands behind the ball
        let a = up
            + self.aside.map_or(0.0, |(from, to)| {
                wrap(ASIDE - up) * (ss(from - 0.45, from - 0.1, t) - ss(to - 0.1, to + 0.35, t))
            });
        let sway = 0.3 * dmath::sin(PI * t / self.beat) * ss(0.4, 1.0, past);
        (
            ud(dmath::cos(a + sway), dmath::sin(a + sway)),
            self.end[i],
            self.wound[i] + 0.6 * past,
        )
    }

    /// Its ends over the floor and its kink, with the ball at `st`.
    fn line(&self, st: &BallState, t: f64) -> ([(W2, f64); 2], f64) {
        let (way, high, wound) = self.at(t);
        let y = 0.92 * R + st.lift;
        (
            [
                (add(st.p, mul(way, FROM * st.scale)), y),
                (add(st.p, mul(way, TO * st.scale)), y + high - 0.42),
            ],
            wound,
        )
    }

    /// Whether it reaches over the ball at `foe`: then it passes behind that one, clear of its instrument.
    pub fn over(&self, st: &BallState, foe: W2, t: f64) -> bool {
        let ([(a, _), (b, _)], _) = self.line(st, t);
        let (to, from) = (sub(b, a), sub(foe, a));
        let u = (dot(from, to) / dot(to, to).max(1e-9)).clamp(0.0, 1.0);
        norm(sub(from, mul(to, u))) < 1.3 * R
    }

    /// Its shadow.
    pub fn shadow(&self, st: &BallState, spot: V3, t: f64) -> Vec<(f64, f64)> {
        let ([(a, ya), (b, yb)], _) = self.line(st, t);
        let n = mul(perp(unit(sub(b, a))), 0.09);
        let q = [
            world(add(a, n), ya),
            world(add(b, n), yb),
            world(sub(b, n), yb),
            world(sub(a, n), ya),
        ];
        cast(&q, spot)
    }

    /// Where it swept in the last moment when it is whipped round: its stripes smeared into arcs, thinning out backward.
    fn smear(&self, f: &FrameCtx<'_>, pen: &mut Pen<'_>, st: &BallState, t: f64) {
        const CUTS: usize = 7;
        let x = (t - self.t0) * RATE;
        if x < SMEAR as f64 || x as usize >= self.ang.len() {
            return;
        }
        let i = x as usize;
        let turns: Vec<f64> = (i - SMEAR..i).map(|j| wrap(self.ang[j + 1] - self.ang[j])).collect();
        let all: f64 = turns.iter().sum();
        if all.abs() < FAST {
            return;
        }
        let y = 0.92 * R + st.lift + self.end[i] - 0.42;
        let at = |u: f64, r: f64| -> P2 {
            let a = self.ang[i] - all * (1.0 - u);
            on_screen(f.cam, add(st.p, mul(ud(dmath::cos(a), dmath::sin(a)), r * st.scale)), y)
        };
        for j in 0..CUTS {
            let (u0, u1) = (j as f64 / CUTS as f64, (j + 1) as f64 / CUTS as f64);
            for b in 0..4_u8 {
                let (r0, r1) = (0.82 + 0.225 * f64::from(b), 0.82 + 0.225 * f64::from(b + 1));
                let col = if b % 2 == 0 { STRIPE_WHITE } else { STRIPE_BLUE };
                pen.poly_by(&[at(u0, r0), at(u1, r0), at(u1, r1), at(u0, r1)], |x, y| {
                    let d = bf_picture::config::BAYER[y as usize % 4][x as usize % 4];
                    (col, if d < 0.15 + 0.85 * u1 { 0.9 } else { 0.0 })
                });
            }
        }
    }

    /// Draws it, right behind the ball `z` deep.
    pub fn draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, st: &BallState, z: f64, t: f64) {
        let ([(a, ya), (b, yb)], wound) = self.line(st, t);
        if norm(sub(a, b)) < 0.05 {
            return;
        }
        let (pa, pb) = (on_screen(f.cam, a, ya), on_screen(f.cam, b, yb));
        let mut pts: Vec<P2> = vec![pa, pb];
        if p.hp_at(self.k, f.t) < HURT && f.in_fight {
            // cracked: the last part of it hangs askew
            let m = (pa.0 + (pb.0 - pa.0) * 0.58, pa.1 + (pb.1 - pa.1) * 0.58);
            let (dx, dy) = (pb.0 - m.0, pb.1 - m.1);
            let (c, s) = (dmath::cos(0.42), dmath::sin(0.42));
            pts = vec![pa, m, (m.0 + c * dx - s * dy, m.1 + s * dx + c * dy)];
        }
        let mut pen = Pen { fr, clip: None, z };
        self.smear(f, &mut pen, st, t);
        let w = WIDE * st.scale;
        pen.pole_by(&pts, w, w * 0.92, true, |s, n, of| stripes(s, n, of, wound));
    }
}
