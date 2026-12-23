//! GLOCKENSPIEL's mallet: a blue and white striped stick with a round brass head, held in its ball. It trails behind the ball
//! a little late and swings past its place before it settles; at the cue it snaps to the far side of the shot; it whips
//! round into every bar ([`Blow`]) and springs back off it; on the way to the enemy it is cocked over the shoulder, comes
//! round onto their ball and sweeps on as they fly. While it waits its head taps the beat on the floor. Badly hurt, the
//! stick has a kink.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::bold::px::Surface;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::FrameCtx;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL as R;

use super::ricochet::Ricochet;
use super::scene::StickAt;
use super::steel::{
    BRASS, BRASS_DARK, BRASS_LIGHT, INK, P2, Pen, STRIPE_BLUE, STRIPE_WHITE, W2, WHITE, add, cast, dot, mix, mul, norm,
    on_screen, perp, scale, ss, sub, to_ud, ud, unit, world,
};

/// Steps a second its swing is worked out at.
const RATE: f64 = 120.0;
/// Its spring (radians a second) and how damped it is.
const SPRING: f64 = 17.0;
const DAMP: f64 = 0.5;
/// From the ball's middle: where it comes out, where the middle of its head is.
const FROM: f64 = 0.52;
pub(super) const TO: f64 = 1.72;
/// Its width, and a stripe's, in pixels.
pub(super) const WIDE: f64 = 8.0;
const BAND: f64 = 5.5;
/// Its head's radius, in pixels and on the floor.
pub(super) const HEAD: f64 = 9.0;
const HEAD_R: f64 = 0.17;
/// Its angle while it is held aside: to the left, a little toward the camera.
const ASIDE: f64 = 0.93 * PI;
/// Seconds it takes to whip round into a blow, and how long its head stays where it landed.
const WHIP: f64 = 0.12;
const STAYS: f64 = 0.055;
pub(super) const STAYS_ON_FOE: f64 = 0.08;
/// Before the blow on the enemy it is cocked: this far round from the way to them, and its head this high.
const COCK: f64 = 2.45;
const COCK_HIGH: f64 = 0.95;
/// How far from the ball's middle its head lands (it comes down out of the air, so it looks shorter then), how high it is
/// there and how much higher on the way: on a bar, on the enemy.
const ON_BAR: (f64, f64, f64) = (1.28, 0.24, 0.35);
const ON_FOE: (f64, f64, f64) = (1.5, 0.5, 0.6);
/// How fast it springs back off a bar, and sweeps on past the enemy (radians a second).
const BACK_OFF: f64 = 11.0;
const SWEEP: f64 = 15.0;
/// How far back in steps its smear reaches, and the least turn in that time that leaves one.
const SMEAR: usize = 5;
const FAST: f64 = 0.62;
/// Below this HP it has a kink.
const HURT: f64 = 25.0;

/// A blow of the mallet: when its head lands, where it points then (over the floor), how far out and how high the head is, and
/// the bar it strikes (its place in the list; `None`: the enemy).
#[derive(Clone, Copy, Debug)]
pub(super) struct Blow {
    pub t: f64,
    ang: f64,
    out: (f64, f64, f64),
    pub bar: Option<usize>,
}

impl Blow {
    /// On bar `bar`, from the ball at `at`, the way `m` into the bar; the ball came along `came`, so the mallet trails there
    /// and takes the shorter way round.
    pub fn on_bar(t: f64, m: W2, came: W2, bar: usize) -> Blow {
        let (to, back) = (angle(m), angle(mul(came, -1.0)));
        // (the bar's middle line lies one unit from the ball)
        let off = dmath::acos(1.0 / ON_BAR.0);
        let ang = [to - off, to + off]
            .into_iter()
            .min_by(|a, b| wrap(a - back).abs().total_cmp(&wrap(b - back).abs()))
            .unwrap_or(to);
        Blow {
            t,
            ang,
            out: ON_BAR,
            bar: Some(bar),
        }
    }

    /// On the enemy at `foe` from the ball at `me`: on the shoulder of their ball that is higher up the screen, so that it
    /// hides neither the instrument nor the HP.
    pub fn on_foe(t: f64, me: W2, foe: W2) -> Blow {
        let gap = sub(foe, me);
        let (d, far, near) = (norm(gap).max(1e-6), ON_FOE.0, R + 0.8 * HEAD_R);
        let off = dmath::acos(((far * far + d * d - near * near) / (2.0 * far * d)).clamp(0.0, 1.0));
        let to = angle(gap);
        let ang = [to - off, to + off]
            .into_iter()
            .min_by(|a, b| dmath::sin(*a).total_cmp(&dmath::sin(*b)))
            .unwrap_or(to);
        Blow {
            t,
            ang,
            out: ON_FOE,
            bar: None,
        }
    }

    /// Where its head is, from the ball.
    pub fn head(&self) -> W2 {
        mul(ud(dmath::cos(self.ang), dmath::sin(self.ang)), self.out.0)
    }

    fn stays(&self) -> f64 {
        if self.bar.is_some() { STAYS } else { STAYS_ON_FOE }
    }
}

/// The stick through the whole fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Stick {
    /// Its fighter's side.
    k: usize,
    t0: f64,
    beat: f64,
    /// Its angle on the floor (0 to the right on the screen, a quarter turn is toward the camera), how high its head is, how
    /// far out, and how far its stripes have wound, step by step.
    ang: Vec<f64>,
    end: Vec<f64>,
    out: Vec<f64>,
    wound: Vec<f64>,
    blows: Vec<Blow>,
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
        s.blows.clone_from(&r.blows);
        let n = ((p.t_ko - g.t_fight).max(0.0) * RATE) as usize + 1;
        let (mut a, mut v, mut h, mut far, mut w) = (-PI / 2.0, 0.0, 0.4, TO, 0.0);
        let mut next = 0;
        // the blow it is in: which, how it stood when that began, and when
        let mut swing: Option<(usize, [f64; 3], f64)> = None;
        for i in 0..n {
            let t = g.t_fight + i as f64 / RATE;
            // the first blow that is not over yet
            let j = s.blows.partition_point(|b| b.t + b.stays() <= t);
            if let Some(b) = s.blows.get(j).copied().filter(|b| t > b.t - WHIP) {
                let (_, [a0, h0, far0], from) = *(swing.get_or_insert((j, [a, h, far], t)));
                let u = ((t - from) / (b.t - from).max(1.0 / RATE)).min(1.0);
                // faster and faster, up and over, and there it stays a moment
                let on = a0 + wrap(b.ang - a0) * dmath::pow(u, 1.8);
                v = wrap(on - a) * RATE;
                a = wrap(on);
                h = h0 + (b.out.1 - h0) * u + b.out.2 * dmath::sin(PI * u);
                far = far0 + (b.out.0 - far0) * u;
                w += (0.5 + 0.35 * v.abs()) / RATE;
                s.push(a, h, far, w);
                if t + 1.0 / RATE >= b.t + b.stays() {
                    // then it springs back off the steel, or sweeps on after the enemy
                    let way = wrap(b.ang - a0).signum();
                    v = way * if b.bar.is_some() { -BACK_OFF } else { SWEEP };
                    swing = None;
                }
                continue;
            }
            swing = None;
            let q = p.sim_i(t);
            let (me, foe) = (p.run.p(q, k), p.run.p(q, 1 - k));
            // tapping the beat with its head while it waits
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
                match l.what {
                    // on the way to the enemy it is cocked over the shoulder it will come round
                    1 => {
                        let on = angle(sub(l.to, l.from));
                        let side = (s.blows.get(j))
                            .filter(|b| b.bar.is_none() && b.t < l.t1 + 0.5 * g.beat)
                            .map_or(-dmath::cos(on), |b| wrap(b.ang - on));
                        stiff = 1.6;
                        to_h = COCK_HIGH;
                        let on = on + COCK * if side < 0.0 { -1.0 } else { 1.0 };
                        ud(dmath::cos(on), dmath::sin(on))
                    }
                    // sprung back it still points away from them
                    2 => unit(sub(me, foe)),
                    _ => unit(sub(l.from, l.to)),
                }
            } else {
                unit(sub(me, foe))
            };
            if hits.get(next).is_some_and(|&th| th <= t) {
                next += 1;
                v += 15.0;
            }
            let k = SPRING * stiff;
            v += (wrap(angle(to) - a) * k * k - 2.0 * DAMP * k * v) / RATE;
            a = wrap(a + v / RATE);
            h += (to_h - h) * (22.0 / RATE).min(1.0);
            far += (TO - far) * (18.0 / RATE).min(1.0);
            w += (0.5 + 0.35 * v.abs()) / RATE;
            s.push(a, h, far, w);
        }
        s
    }

    fn push(&mut self, a: f64, h: f64, out: f64, w: f64) {
        self.ang.push(a);
        self.end.push(h);
        self.out.push(out);
        self.wound.push(w);
    }

    /// The blow whose head is about to land, or landed a moment ago: then it is in front of what it strikes.
    pub fn landing(&self, t: f64) -> Option<&Blow> {
        self.blows.iter().rev().find(|b| t > b.t - 0.045 && t < b.t + 0.14)
    }

    /// Holds it out to the side from when to when (the video's time).
    pub fn make_way(&mut self, stay: Option<(f64, f64)>) {
        self.aside = stay.map(|(a, b)| (a - PictureCtx::HITSTOP, b - PictureCtx::HITSTOP));
    }

    /// Its way over the floor, how high its head is, how far out, and how far its stripes have wound at `t`.
    fn at(&self, t: f64) -> (W2, f64, f64, f64) {
        let x = (t - self.t0) * RATE;
        if x < 0.0 || self.ang.is_empty() {
            // before the bell it counts in: held up behind the ball, tipping on each beat
            let b = (t / self.beat).rem_euclid(1.0);
            let nod = 1.0 - ss(0.0, 0.5, b.min(1.0 - b));
            let a = -PI / 2.0 + 0.32 * dmath::sin(PI * t / self.beat);
            return (ud(dmath::cos(a), dmath::sin(a)), 0.5 - 0.35 * nod, TO, 0.6 * t);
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
            self.out[i] + (TO - self.out[i]) * ss(0.2, 0.8, past),
            self.wound[i] + 0.6 * past,
        )
    }

    /// Its ends over the floor and its kink, with the ball at `st`.
    fn line(&self, st: &BallState, t: f64) -> ([(W2, f64); 2], f64) {
        let (way, high, out, wound) = self.at(t);
        let y = 0.92 * R + st.lift;
        (
            [
                (add(st.p, mul(way, FROM * st.scale)), y),
                (add(st.p, mul(way, out * st.scale)), y + high - 0.42),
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

    /// Its shadow, the stick's and the head's.
    pub fn shadow(&self, st: &BallState, spot: V3, t: f64) -> [Vec<(f64, f64)>; 2] {
        let ([(a, ya), (b, yb)], _) = self.line(st, t);
        let n = mul(perp(unit(sub(b, a))), 0.09);
        let q = [
            world(add(a, n), ya),
            world(add(b, n), yb),
            world(sub(b, n), yb),
            world(sub(a, n), ya),
        ];
        let round: [V3; 10] = std::array::from_fn(|i| {
            let a = TAU * i as f64 / 10.0;
            world(add(b, [HEAD_R * dmath::cos(a), HEAD_R * dmath::sin(a)]), yb)
        });
        [cast(&q, spot), cast(&round, spot)]
    }

    /// The middle of its head on the screen, and its radius there.
    fn head_at(&self, cam: &Cam, st: &BallState, t: f64) -> (P2, f64) {
        let ([_, (b, y)], _) = self.line(st, t);
        (on_screen(cam, b, y), HEAD * st.scale)
    }

    /// Its head once more, over the star of the blow it has just struck.
    pub fn head_over<S: Surface + ?Sized>(&self, s: &mut S, cam: &Cam, st: &BallState, t: f64) {
        if self.landing(t).is_some_and(|b| t >= b.t) {
            let (c, r) = self.head_at(cam, st, t);
            head(c, r, |x, y, col| s.mix(x as i32, y as i32, col, 1.0));
        }
    }

    /// Where it swept in the last moment when it is whipped round: its stripes smeared into arcs, thinning out backward.
    fn smear(&self, f: &FrameCtx<'_>, pen: &mut Pen<'_>, st: &BallState, t: f64) {
        const CUTS: usize = 9;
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
        let (y, out) = (0.92 * R + st.lift + self.end[i] - 0.42, self.out[i]);
        let at = |u: f64, r: f64| -> P2 {
            let a = self.ang[i] - all * (1.0 - u);
            on_screen(f.cam, add(st.p, mul(ud(dmath::cos(a), dmath::sin(a)), r * st.scale)), y)
        };
        for j in 0..CUTS {
            let (u0, u1) = (j as f64 / CUTS as f64, (j + 1) as f64 / CUTS as f64);
            let wide = (out - HEAD_R - 0.82) / 3.0;
            for b in 0..4_u8 {
                // the stick's stripes, and outside them its head's brass
                let (r0, r1) = if b == 3 {
                    (out - HEAD_R, out + HEAD_R)
                } else {
                    (0.82 + wide * f64::from(b), 0.82 + wide * f64::from(b + 1))
                };
                let col = [STRIPE_WHITE, STRIPE_BLUE, STRIPE_WHITE, BRASS][usize::from(b)];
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
        pen.pole_by(&pts, w, w * 0.8, true, |s, n, of| stripes(s, n, of, wound));
        let end = pts[pts.len() - 1];
        head(end, HEAD * st.scale, |x, y, col| pen.dot(x, y, col, 1.0));
    }
}

/// The mallet's head: a brass ball of radius `r` at `c`, lit from the upper left, with a dark edge.
pub(super) fn head(c: P2, r: f64, mut dot: impl FnMut(i64, i64, V3)) {
    let reach = r + 1.4;
    for y in (c.1 - reach).floor() as i64..=(c.1 + reach).ceil() as i64 {
        for x in (c.0 - reach).floor() as i64..=(c.0 + reach).ceil() as i64 {
            let (dx, dy) = ((x as f64 + 0.5 - c.0) / r, (y as f64 + 0.5 - c.1) / r);
            let d = dmath::hypot(dx, dy);
            if d > reach / r {
                continue;
            }
            let shade = 0.55 * dx + 0.8 * dy;
            dot(
                x,
                y,
                if d > 1.0 {
                    INK
                } else if dmath::hypot(dx + 0.34, dy + 0.42) < 0.27 {
                    WHITE
                } else if shade < -0.28 {
                    BRASS_LIGHT
                } else if shade < 0.42 {
                    BRASS
                } else {
                    // a little light comes back up off the floor
                    mix(BRASS_DARK, BRASS, if d > 0.82 { 0.45 } else { 0.0 })
                },
            );
        }
    }
}
