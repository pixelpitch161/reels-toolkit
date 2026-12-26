//! After the K.O. ([`bf_core::thunder::ends`] has the times).
//!
//! It won: the beaten enemy is a round black bomb with the last fold of the fuse on it. The Electric walks away from it, toward
//! us, a step a beat; both its lenses show what happens behind it. It does not look. A few beats later it thinks that nobody
//! sees it, and does; there is nothing any more; and then the last piece comes down on its head. It stays cool and nods along
//! with its own solo.
//!
//! It lost: its neck lies on the floor, and its glasses come down on the winner's nose. Far away there is a flash, and it is four
//! beats before anybody hears it.

use bf_core::dmath::{self, PI, TAU};
use bf_core::show::HITSTOP;
use bf_core::thunder::ends::{Lost, STEPS, Won};
use bf_picture::camera::V3;
use bf_picture::config::{H, W, ease};
use bf_picture::img::Img;
use bf_picture::look::Pic;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::art::{self, plank, star};
use super::ink::{Dice, Fit, INK, Mask, NEON, P2, PALE, Pen, WARM, WHITE, lerp, lerp_p, mix, spring, sprite, ss};
use super::man::{Glasses, Stance};
use super::scene::{Ball, D2, Scene, U2, add, dot, mix2, mul, was};
use super::story::{Bolt, Boom, W2};

/// Where it stands in the end (across, down the picture, ring units), and where the enemy goes up.
const STANDS: P2 = (0.62, 0.86);
const LIES: P2 = (0.98, -1.3);
/// Folds of fuse on the bomb.
const FOLDS: f64 = 3.0;
/// How many pieces the bomb leaves.
const PIECES: usize = 26;

/// The end of a fight, from the end of the K.O.'s freeze on.
#[derive(Clone, Copy, Debug)]
pub(super) enum End {
    Won(Walk),
    Lost(Lost),
}

/// Who walks from where to where, when it won.
#[derive(Clone, Copy, Debug)]
pub(super) struct Walk {
    pub(super) won: Won,
    /// The Electric's way and how high it begins; the enemy's.
    me: (W2, W2, f64),
    foe: (W2, W2, f64),
    hs: f64,
    till: f64,
    /// How black the enemy is already.
    soot: f64,
}

impl End {
    /// The end of `p`'s fight for fighter `k`, whatever the time.
    pub(super) fn plan(p: &PictureCtx, k: usize, from: [(W2, f64); 2], soot: f64) -> Option<End> {
        if !p.t_ko.is_finite() {
            return None;
        }
        let g = &p.show.grid;
        if p.win != k {
            return Some(End::Lost(Lost::of(p.t_hs, g.beat, g.t_reassemble)));
        }
        let ([a, b], [ah, bh]) = (from.map(|f| f.0), from.map(|f| f.1));
        // the enemy goes to the side it is on
        let side = if dot(b, U2) >= dot(a, U2) { 1.0 } else { -1.0 };
        let at = |q: P2, s: f64| add(mul(U2, s * q.0), mul(D2, q.1));
        Some(End::Won(Walk {
            won: Won::of(p.t_hs, g.beat, g.t_reassemble),
            me: (a, at(STANDS, -side), ah),
            foe: (b, at(LIES, side), bh),
            hs: p.t_hs,
            till: g.t_reassemble,
            soot,
        }))
    }

    /// Its thunder as one of the fight's own (on the effects' clock).
    pub(super) fn bolt(&self) -> Option<Bolt> {
        let End::Won(w) = self else { return None };
        let t = w.won.boom - HITSTOP;
        Some(Bolt {
            n: -3,
            t,
            wait: 0,
            long: true,
            lands: t,
            due: t,
            aim: None,
            plant: None,
            dud: None,
            boom: Some(Boom {
                t,
                at: w.foe.1,
                wait: 0,
                long: true,
                reach: 0.0,
                on_foe: true,
                on_me: false,
                late: false,
                post: false,
                seam: true,
                way: [0.0, 1.0],
            }),
            end: t,
        })
    }

    /// The camera's jolts, `(t, px)`.
    pub(super) fn jolts(&self, beat: f64) -> Vec<(f64, f64)> {
        match self {
            End::Won(w) => {
                let mut out = vec![(w.won.boom, 4.4)];
                out.extend(w.won.looks.map(|l| (l[2], 0.8)));
                out
            }
            End::Lost(l) => (0..6)
                .map(|i| (l.roll + 0.25 * beat * f64::from(i), 0.55 - 0.07 * f64::from(i)))
                .collect(),
        }
    }
}

impl Walk {
    /// How far through its walk it is at `t`: a step a beat, each with a stop.
    fn along(&self, t: f64, beat: f64) -> (f64, f64, f64) {
        let b = (t - self.won.walks) / beat;
        let i = b.floor().clamp(0.0, STEPS as f64 - 1.0);
        let u = ((b - i) / 0.62).clamp(0.0, 1.0);
        let e = u * u * (3.0 - 2.0 * u);
        ((i + e) / STEPS as f64, u, if i as i64 % 2 == 0 { 1.0 } else { -1.0 })
    }

    /// Where the Electric is at `t`.
    pub(super) fn at(&self, t: f64, beat: f64) -> W2 {
        mix2(self.me.0, self.me.1, self.along(t, beat).0)
    }

    /// How deep it nods to the beat (0 to 1), from when its glasses have gleamed until its enemy is put together again.
    fn nod(&self, t: f64, beat: f64) -> f64 {
        let Some([_, _, c]) = self.won.looks else { return 0.0 };
        let b = (t - c) / beat - 3.0;
        if b < 0.0 || t >= self.till + 0.3 {
            return 0.0;
        }
        let u = b.fract();
        ss(0.0, 0.14, u) * (1.0 - ss(0.22, 0.8, u))
    }

    /// How its ball is drawn, and where.
    pub(super) fn me(&self, t: f64, beat: f64) -> (W2, Ball) {
        let u = self.along(t, beat).1;
        let mut b = Ball::up(self.me.2 * (1.0 - ss(self.hs, self.hs + 0.35, t)));
        b.off.1 += 8.0 * u * (1.0 - u);
        if let Some(l) = self.won.looks {
            b.off.1 -= 1.5 * spring(t - l[2], 6.0, 8.0) * f64::from(u8::from(t >= l[2]));
        }
        b.off.1 -= 2.0 * self.nod(t, beat);
        (self.at(t, beat), b)
    }

    /// The bomb: it rolls back up the ring, and shakes when it is about to go; nothing from its thunder on.
    pub(super) fn foe(&self, t: f64, beat: f64) -> Option<(W2, Ball)> {
        if t >= self.won.boom + 0.17 {
            return None;
        }
        let u = ss(self.hs, self.won.walks + 1.2 * beat, t);
        let u = 1.0 - (1.0 - u) * (1.0 - u);
        let mut b = Ball::up(self.foe.2 * (1.0 - ss(self.hs, self.hs + 0.3, t)) + 0.5 * dmath::sin(PI * u));
        let left = (self.won.boom - t) / beat;
        if left < 1.0 {
            b.off.0 = 1.6 * dmath::sin(t * 78.0).signum();
            let swell = 1.0 + 0.10 * (1.0 - left);
            (b.sx, b.sy) = (swell, swell);
        }
        Some((mix2(self.foe.0, self.foe.1, u), b))
    }

    /// How black the bomb is.
    pub(super) fn soot(&self, t: f64, beat: f64) -> f64 {
        lerp(self.soot, 1.0, ss(self.hs - 0.02, self.won.walks + 0.8 * beat, t))
    }
}

/// How the winner stands.
pub(super) fn stance(s: &Scene<'_>, w: &Walk, out: &mut Stance) {
    let (t, beat) = (s.real(), s.beat);
    let (_, u, side) = w.along(t, beat);
    let e = u * u * (3.0 - 2.0 * u);
    let walks = f64::from(u8::from(t < w.won.walks + STEPS as f64 * beat));
    let away = if dot(w.foe.1, U2) >= 0.0 { 1.0 } else { -1.0 };
    let rest = 0.23 * -away;
    out.yaw *= 1.0 - ss(w.hs, w.hs + 0.6 * beat, t);
    out.neck = lerp(out.neck, rest, ss(w.hs, w.hs + 0.6 * beat, t)) - 0.13 * side * (2.0 * e - 1.0) * walks;
    out.tilt = 0.06 * side * (2.0 * e - 1.0) * walks;
    out.has_neck = true;
    out.eyes = false;
    out.soot = 0.0;
    out.glasses = Glasses::On(0.0);
    out.lit = 0.0;
    out.glint = false;
    let age = t - w.won.boom;
    if age >= 0.0 {
        out.lit = f64::from(u8::from(age < 0.26));
        out.neck += 0.2 * -away * spring(age, 2.4, 4.0) * f64::from(u8::from(age < 1.6));
    }
    let Some([a, b, c]) = w.won.looks else { return };
    if (a..b + 0.3).contains(&t) {
        // over its shoulder, and back as if nothing had been
        let u = ss(a, a + 0.22, t) * (1.0 - ss(b, b + 0.16, t));
        out.yaw = away * 2.3 * u;
        out.neck = lerp(out.neck, -rest, u);
    }
    if t >= c {
        let age = t - c;
        let home = 1.0 - ss(w.till, w.till + 0.6, t);
        out.tilt = (-0.34 * away + 0.10 * spring(age, 4.0, 6.0)) * home;
        out.glasses = Glasses::On(4.0 * home);
        out.neck += 0.22 * away * spring(age, 3.0, 4.5) - 0.13 * away * w.nod(t, beat);
        out.tilt -= 0.07 * away * w.nod(t, beat);
        out.glint = (0.75..1.1).contains(&age);
    }
}

/// How the loser's things lie.
pub(super) fn lost(s: &Scene<'_>, l: &Lost, out: &mut Stance) {
    let t = s.real();
    let g = &s.p.show.grid;
    out.has_neck = t >= g.t_glide - 0.1;
    out.eyes = false;
    out.soot = 0.0;
    out.lit = 0.0;
    out.neck = 0.23 * if s.k == 0 { -1.0 } else { 1.0 };
    out.yaw = 0.0;
    out.tilt = 0.0;
    out.glint = false;
    if out.has_neck {
        out.glasses = Glasses::On(0.0);
        return;
    }
    let was = s.px(was(s.p, s.k, s.p.t_ko), R + 0.4);
    let top = -40.0;
    let there = s.f.is_some_and(|f| f.fs[1 - s.k].vis);
    let nose = {
        let c = s.foe_px();
        (c.0, c.1 - 8.0 * s.size(s.foe))
    };
    // (whoever is not to be seen cannot wear them)
    let floor = add(was_on(s), mul(U2, 0.5));
    let to = if there { nose } else { s.px(floor, 0.12) };
    out.glasses = if t < l.gone {
        let u = (t - l.up) / (l.gone - l.up);
        Glasses::Flying((was.0 + 14.0 * u, lerp(was.1, top, u * (1.6 - 0.6 * u))), 9.0 * u)
    } else if t < l.back {
        Glasses::Gone
    } else if t < l.lands {
        let u = (t - l.back) / (l.lands - l.back);
        Glasses::Flying((to.0 + 26.0 * (1.0 - u), lerp(top, to.1, u * u)), 3.0 * PI * (u - 1.0))
    } else if t >= g.t_reassemble {
        // home again
        let u = ease((t - g.t_reassemble) / (g.t_glide - 0.1 - g.t_reassemble));
        let from = if there { nose } else { to };
        let p = lerp_p(from, (was.0, was.1), u);
        Glasses::Flying((p.0, p.1 - 60.0 * dmath::sin(PI * u)), TAU * u)
    } else if there {
        Glasses::Worn
    } else {
        Glasses::Lying(floor)
    };
}

fn was_on(s: &Scene<'_>) -> W2 {
    was(s.p, s.k, s.p.t_ko)
}

/// Its glasses on the winner's nose.
pub(super) fn worn(s: &Scene<'_>, l: &Lost, pen: &mut Pen<'_>) {
    let age = s.real() - l.lands;
    let (c, k) = (s.foe_px(), s.size(s.foe) * s.f.map_or(1.0, |f| f.fs[1 - s.k].scale));
    let down = 3.0 * spring(age, 4.0, 7.0);
    let glint = (0.35..0.75).contains(&age);
    super::man::glasses(pen, c, 0.0, 0.05 * spring(age, 3.0, 5.0), down, glint, k);
}

// ------------------------------------------------------------------ what is drawn of a won fight

/// The last of the fuse on the bomb.
pub(super) fn fuse(s: &Scene<'_>, w: &Walk, pen: &mut Pen<'_>) {
    let t = s.real();
    let left = (w.won.boom - t) / s.beat;
    if left <= 0.0 || t < w.hs {
        return;
    }
    let all = ((w.won.boom - w.won.walks) / s.beat).min(FOLDS + 1.0);
    let n = left.ceil().min(all);
    let folds = (n - 1.0 + (1.0 - ss(0.0, 0.34, n - left))).min(FOLDS) * ss(w.hs, w.hs + 0.12, t);
    let foot = super::man::top_of(s);
    let end = art::fuse(pen, (foot.0, foot.1 + 3.0), folds, 17.0, 0.0);
    art::spark(pen, end, 8.0 + 3.0 * ss(1.0, 0.0, left), s.tick());
}

/// What both lenses show: the fuse behind it, and then all of it.
pub(super) fn mirrored(s: &Scene<'_>, w: &Walk, pen: &mut Pen<'_>, st: &Stance) {
    let t = s.real();
    let Glasses::On(down) = st.glasses else { return };
    if st.yaw.abs() > 0.3 || t < w.won.walks {
        return;
    }
    let (c, k) = (s.me_px(), s.size(s.me));
    let age = t - w.won.boom;
    for d in [-1.0, 1.0] {
        let q = (c.0 + 12.5 * d * k, c.1 + (down - 7.5) * k);
        if age < 0.0 {
            // a bomb, two pixels wide, and its spark
            pen.put(&Mask::ell((q.0, q.1 + 1.5), 2.4, 2.4), [72.0, 78.0, 116.0]);
            let on = s.tick().is_multiple_of(2);
            pen.put(&Mask::ell((q.0, q.1 - 3.0), 1.4, 1.4), if on { WARM } else { WHITE });
        } else if age < 0.55 {
            let r = if age < 0.07 {
                4.5
            } else {
                7.5 * (1.0 - ss(0.3, 0.55, age))
            };
            if r > 1.0 {
                let lens = Mask::of(q.0 - 9.5, q.1 - 5.5, q.0 + 9.5, q.1 + 6.0, |_, _| true);
                let p: Vec<P2> = (0..14)
                    .map(|i| {
                        let a = TAU * f64::from(i) / 14.0;
                        let r = if i % 2 == 0 { 1.35 * r } else { 0.62 * r };
                        (q.0 + r * dmath::cos(a), q.1 + 0.8 * r * dmath::sin(a))
                    })
                    .collect();
                let m = Mask::poly(&p).and(&lens);
                pen.put(&m, NEON);
                pen.put(&Mask::ell(q, 0.62 * r, 0.5 * r).and(&lens), WHITE);
            }
        }
    }
}

/// One piece of the bomb: where it is at `t`, how high, how turned, and how big it is.
struct Piece {
    at: W2,
    z: f64,
    th: f64,
    size: f64,
}

fn piece(s: &Scene<'_>, w: &Walk, i: usize) -> Piece {
    let mut dice = Dice::new(900 + i as u64);
    let t = s.real();
    let age = (t - w.won.boom).max(0.0);
    let a = TAU * (i as f64 + dice.from(0.0, 0.9)) / PIECES as f64;
    let far = dice.from(0.7, 2.3);
    let (up, spin, th0) = (dice.from(2.6, 5.2), dice.from(-9.0, 9.0), dice.from(0.0, TAU));
    let size = dice.from(5.0, 9.5);
    const G: f64 = 9.0;
    // (it is in the air for as long as it was thrown, hops once and lies)
    let air = (up + (up * up + 2.0 * G * R).sqrt()) / G;
    let hop = 0.3 * air;
    let (z, u) = if age < air {
        (R + up * age - 0.5 * G * age * age, 0.86 * age / air)
    } else if age < air + hop {
        let v = (age - air) / hop;
        (0.34 * up / G * 4.0 * v * (1.0 - v) * 0.6, 0.86 + 0.14 * v)
    } else {
        (0.0, 1.0)
    };
    let c = w.foe.1;
    let to = add(c, [far * dmath::cos(a), far * dmath::sin(a)]).map(|v| v.clamp(-2.75, 2.75));
    let mut at = mix2(c, to, u);
    let mut z = z.max(0.0);
    let mut th = th0 + spin * age.min(air + hop);
    let mut size = size;
    // and back it goes, where the next fight finds it
    let g = &s.p.show.grid;
    let home = ease((t - g.t_reassemble) / (g.t_glide - 0.1 - g.t_reassemble));
    if home > 0.0 {
        at = mix2(at, s.p.p_ko[s.p.lose], home);
        z += 0.9 * dmath::sin(PI * home) + R * home;
        th += 6.0 * home;
        size *= 1.0 - 0.5 * home;
    }
    Piece { at, z, th, size }
}

/// The bomb's pieces: `up` those in the air, otherwise those on the floor.
pub(super) fn pieces(s: &Scene<'_>, w: &Walk, pen: &mut Pen<'_>, up: bool) {
    let t = s.real();
    if t < w.won.boom || t >= s.p.show.grid.t_glide - 0.1 {
        return;
    }
    let col = s.p.col[s.p.lose];
    for i in 0..PIECES {
        let q = piece(s, w, i);
        if (q.z > 0.35) != up {
            continue;
        }
        let c = s.px(q.at, q.z);
        let f = Fit::at(c).turned(q.th).scaled(q.size);
        let m = Mask::poly(&f.all(&[(1.0, 0.0), (-0.55, 0.75), (-0.5, -0.65)]));
        pen.ink(&m, 1);
        let black = i % 3 == 0;
        let light = if black {
            [34.0, 30.0, 48.0]
        } else {
            mix(col, WHITE, 0.45)
        };
        pen.put(&m, light);
        pen.put(
            &m.rim(-1, -1),
            if black { [70.0, 62.0, 92.0] } else { mix(col, INK, 0.25) },
        );
    }
}

/// The loser's own parts among them, drawn by its own look.
pub(super) fn parts(s: &Scene<'_>, w: &Walk, arr: &mut Img<f32>, up: bool) {
    let t = s.real();
    if t < w.won.boom || t >= s.p.show.grid.t_glide - 0.1 {
        return;
    }
    let Some(look) = s.p.looks.get(s.p.lose) else { return };
    for (i, kind) in look.shards().iter().enumerate() {
        let q = piece(s, w, 100 + i);
        if (q.z > 0.35) == up {
            look.draw_shard(
                s.p,
                arr,
                s.cam,
                kind,
                [q.at[0], q.z.max(0.02), q.at[1]],
                q.th,
                0.018 * q.size,
                0.4,
            );
        }
    }
}

/// The last plank, on its way down to its head and off it again.
pub(super) fn late(s: &Scene<'_>, w: &Walk, pen: &mut Pen<'_>) {
    let Some([_, _, hit]) = w.won.looks else { return };
    let age = s.real() - hit;
    if !(-0.5..0.9).contains(&age) {
        return;
    }
    let away = if dot(w.foe.1, U2) >= 0.0 { 1.0 } else { -1.0 };
    let c = s.me_px();
    let head = (c.0 + 6.0 * away, c.1 - 21.0);
    if age < 0.0 {
        let u = 1.0 + age / 0.5;
        plank(
            pen,
            (head.0 + 30.0 * away * (1.0 - u), lerp(-30.0, head.1, u * u)),
            5.0 * u,
            26.0,
            15.0,
            0,
        );
    } else {
        let k = 1.0 - ss(0.6, 0.9, age);
        let q = (head.0 + 70.0 * away * age, head.1 - 120.0 * age + 330.0 * age * age);
        plank(pen, q, 5.0 + 9.0 * age, 26.0 * k, 15.0 * k, 0);
        if age < 0.13 {
            star(pen, head, 13.0, 7, 5, 0.42, PALE, WHITE);
        }
    }
}

// ------------------------------------------------------------------ what is drawn of a lost one

/// The parts it falls into.
pub(super) fn shards() -> Vec<String> {
    [("axe", 1), ("wood", 6), ("pickup", 2), ("string", 4)]
        .iter()
        .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
        .collect()
}

/// One of them, its middle at `c`, `size` as the ring has it (0.1 to 0.22).
pub(super) fn shard(pen: &mut Pen<'_>, paint: &super::split::Paint, kind: &str, c: P2, th: f64, size: f64, curl: f64) {
    let k = size / 0.16;
    match kind {
        "axe" => {
            let spr = sprite("headstock");
            let f = Fit::at(c).turned(th).scaled(if k < 0.6 { k / 0.6 } else { 1.0 });
            spr.draw_with(pen, &f, (15.5, 42.0), |_, _, c| Some(paint.dyed(c)));
        }
        "pickup" => {
            let f = Fit::at(c).turned(th);
            let m = Mask::poly(&f.all(&[(-7.0, -3.0), (7.0, -3.0), (7.0, 3.0), (-7.0, 3.0)]));
            pen.ink(&m, 1);
            pen.put(&m, [34.0, 38.0, 54.0]);
            for i in 0..3 {
                pen.put(
                    &Mask::ell(f.p((-4.0 + 4.0 * f64::from(i), 0.0)), 1.1, 1.1),
                    [214.0, 222.0, 240.0],
                );
            }
        }
        "string" => {
            let f = Fit::at(c).turned(th);
            let p: Vec<P2> = (0..7)
                .map(|j| f.p((3.4 * f64::from(j - 3), 4.0 * curl * dmath::sin(1.3 * f64::from(j)))))
                .collect();
            let m = Mask::line(&p, 1.2);
            pen.ink(&m, 1);
            pen.put(&m, [226.0, 232.0, 246.0]);
        }
        _ => {
            let f = Fit::at(c).turned(th).scaled(9.0 * k);
            let m = Mask::poly(&f.all(&[(1.0, 0.1), (0.1, 0.8), (-0.9, 0.35), (-0.6, -0.7), (0.4, -0.75)]));
            pen.ink(&m, 1);
            pen.put(&m, paint.body[1]);
            pen.put(&m.rim(1, 1), paint.body[0]);
            pen.put(&m.rim(-2, -2), paint.body[2]);
        }
    }
}

/// The far flash: twice, and without a sound.
pub(super) fn far_flash(s: &Scene<'_>, l: &Lost, img: &mut Pic) {
    let age = s.real() - l.flash;
    let k = match age {
        a if (0.0..0.07).contains(&a) => 0.42,
        a if (0.14..0.26).contains(&a) => 0.30,
        _ => return,
    };
    let sky: V3 = PALE;
    for i in 0..W * H {
        let px = img.at(i);
        img.set(i, std::array::from_fn(|c| px[c] * (1.0 + 1.1 * k) + sky[c] * 0.16 * k));
    }
}
