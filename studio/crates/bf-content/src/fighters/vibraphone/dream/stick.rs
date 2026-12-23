//! What the Vibraphone does in its dream: it shakes the yarn head off its mallet, the bare stick goes pop onto the enemy,
//! and with that it plays, its whole body behind every blow, in the crook of a moon. In the morning the stick is as short
//! as ever, and bare; the head lies where it rolled, until it is needed again.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::config::W;
use bf_picture::img::Img;

use super::super::act::{Pose, Scene};
use super::super::draw::{
    BLUSH, CANE, CREAM, INK, P2, PETROL, RING, W2, arc, cap, dist, lerp, lerp_p, lerp2, line, mix, oval, polar, pop,
    put, px, rnd, round, shadow, spring, ss, star, tufts, word, yarn, zed,
};
use super::super::hands::{HEAD, Hands, Hat, Mallet, STICK, foot_at};
use super::run::{CAP, HOME, LOOSE, POP, Run, SHAKEN};

/// The yarn head it loses: a good deal bigger than one it only carries, so that everybody sees it go.
const BIG: f64 = 12.0;
/// How long the stick is in the dream, from its butt to its tip, and how thick.
const LONG: f64 = 158.0;
const WIDE: f64 = 6.4;
/// Where the yarn head comes to lie, in the right corner, clear of the bars and of everybody's way.
const LIES: W2 = [2.52, -2.6];
/// Beats until it does.
const ROLLS: f64 = 2.6;
/// The moon: its light side, its middle, its shade.
const MOON: [V3; 3] = [[252.0, 240.0, 206.0], [228.0, 210.0, 176.0], [168.0, 146.0, 160.0]];

impl Run {
    /// Whether the stick is on the enemy: from the pop until the last blow (or until it is broken off).
    pub(super) fn holds(&self, t: f64) -> bool {
        self.pop.is_some_and(|p| t >= p) && t < self.lets_go()
    }

    /// When the enemy comes off the stick.
    pub(super) fn lets_go(&self) -> f64 {
        self.fly.map_or(self.wake, |f| f.2)
    }

    /// The stick grows out of its hands before the pop, and is a mallet's stick again after the last blow: how far it is
    /// that, from 0 to 1.
    fn grown(&self, t: f64) -> f64 {
        if !self.beheaded() {
            return 0.0;
        }
        let on = if self.pop.is_none() {
            // (nobody was poked: it never grew much)
            0.35 * ss(LOOSE + 0.3, POP, self.beats(t))
        } else {
            ss(LOOSE + 0.3, POP - 0.02, self.beats(t))
        };
        let off = self.lets_go() + 0.35 * self.beat;
        on * (1.0 - ss(off, off + 0.8 * self.beat, t))
    }

    /// Whether the stick is drawn long at `t` (else the hands hold it).
    pub(super) fn long(&self, t: f64) -> bool {
        self.beats(t) >= SHAKEN && self.grown(t) > 0.0
    }

    /// Where the second mallet's head is, as it strolls.
    fn rest(s: &Scene<'_>) -> P2 {
        Hands::stroll(s).rest.map_or(s.me_px(), |m| m.head)
    }

    /// The tip of the club as it strolls or is shaken; the stick is bare from [`LOOSE`] on.
    fn club(&self, s: &Scene<'_>) -> Option<Mallet> {
        let mut m = Hands::stroll(s).club?;
        let (b, c) = (self.beats(s.t), s.me_px());
        let on = ss(SHAKEN - 0.25, SHAKEN, b) * (1.0 - ss(0.0, 0.5, self.dawn(s.t)));
        if on > 0.0 && b < POP {
            // up it goes, and is given two good shakes
            let up = dmath::atan2(m.head.1 - c.1, m.head.0 - c.0);
            let to = -0.5 * PI - 0.12 * (s.foe_px().0 - c.0).signum();
            let d = (to - up + PI).rem_euclid(TAU) - PI;
            let shake = 0.32 * dmath::sin(TAU * 2.4 * (b - SHAKEN) / (LOOSE - SHAKEN)) * ss(LOOSE + 0.1, SHAKEN, b);
            let th = up + d * on + shake * f64::from(u8::from(b > SHAKEN));
            m.grip = polar(c, th, 14.0);
            m.head = polar(c, th, lerp(STICK, STICK + 9.0, on));
            m.r = lerp(HEAD, BIG, on);
        }
        if !self.head_on(s.t) {
            m.r = 0.0;
        }
        Some(m)
    }

    /// Whether it still has something to say about what the Vibraphone holds.
    pub(super) fn has_hands(&self, t: f64) -> bool {
        t >= self.t0 && t < self.next
    }

    pub(super) fn hands(&self, s: &Scene<'_>) -> Hands {
        // (the fight has the cap in the air for as long as the dream lasts; here it is home as soon as it lands)
        let base = if s.t < self.end.unwrap_or(f64::MAX) {
            Hands::stroll(&Scene {
                pose: Pose { cap: 0, ..s.pose },
                ..*s
            })
        } else {
            Hands::stroll(s)
        };
        let b = self.beats(s.t);
        let club = if self.long(s.t) { None } else { self.club(s) };
        // the second mallet is put away for the time being: this is played with one
        let away = ss(1.5, 2.1, b) * (1.0 - ss(0.55, 0.95, self.dawn(s.t)));
        let rest = base.rest.filter(|_| away < 1.0).map(|m| Mallet {
            head: lerp_p(m.head, m.grip, away),
            r: m.r * (1.0 - away),
            ..m
        });
        let hat: Option<Hat> = base.hat.filter(|_| !self.cap_out(s.t));
        Hands {
            club,
            rest,
            hat,
            slippers: !self.dreams(s.t) || self.night(s.t) < 0.5,
        }
    }

    /// Whether the yarn head comes off at all: the dream may be broken off before.
    fn beheaded(&self) -> bool {
        self.wake > self.at(LOOSE)
    }

    /// Whether the yarn head is on its stick (again).
    fn head_on(&self, t: f64) -> bool {
        !self.beheaded() || self.beats(t) < LOOSE || t >= self.head_back().1
    }

    /// From when to when the yarn head hops back on its stick: before its next move, or once the fight is over.
    fn head_back(&self) -> (f64, f64) {
        let by = if self.next < f64::MAX {
            self.next - 0.02
        } else {
            (self.ko + 1.9).max(self.awake() + 0.6)
        };
        (by - (HOME * self.beat).max(0.25), by)
    }

    // ------------------------------------------------------------------ the moon

    /// The crook of the moon it sits in: it comes up under it as the floor goes, rocks with every blow, and sets in the
    /// morning.
    pub(super) fn draw_moon(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let b = self.beats(s.t);
        let up = pop((b - 1.0) / 1.1);
        let sets = ss(0.02, 0.5, self.dawn(s.t));
        if b < 1.0 || sets >= 1.0 || self.wake <= self.at(1.0) {
            return;
        }
        let c = s.me_px();
        let k = s.ball_r(s.me) + RING;
        let mut rock = 0.05 * dmath::sin(PI * self.clock(s.t));
        for v in self.blows.iter().filter(|v| v.t <= s.t) {
            rock += 0.13 * spring(s.t - v.t, 1.6, 4.5) * if v.note % 2 == 0 { 1.0 } else { -1.0 };
        }
        let at = (c.0, c.1 + 3.0 + 74.0 * (1.0 - up) + 90.0 * sets * sets);
        let at = (at.0 - 3.0, at.1 + 1.0);
        let (ro, ri) = (k + 14.0, k + 13.0);
        // the bite out of it is up and to the right, where the stick goes
        let g = -0.5 * PI + 0.42 + rock;
        let bite = polar(at, g, 20.0);
        let hush = 0.45 * self.hush(s.t);
        let night = [44.0, 40.0, 84.0];
        round(at, ro + 1.0, ro + 1.0, |x, y, _| {
            let (px_, py) = (x as f64 + 0.5, y as f64 + 0.5);
            let (o, i) = (
                dmath::hypot(px_ - at.0, py - at.1),
                dmath::hypot(px_ - bite.0, py - bite.1),
            );
            if i < ri - 1.0 {
                return;
            }
            let col = if o > ro || i < ri {
                INK
            } else {
                // lit from the left and above
                let v = ((px_ - at.0) * -0.62 + (py - at.1) * -0.5) / ro;
                let c = if v > 0.22 || (o > ro - 2.4 && v > -0.3) {
                    MOON[0]
                } else if v > -0.42 {
                    MOON[1]
                } else {
                    MOON[2]
                };
                mix(c, night, hush)
            };
            put(arr, x, y, col, 1.0);
        });
        for (a, d, r) in [(2.35, 5.0, 3.2), (1.75, 4.0, 2.4), (1.1, 6.0, 2.0)] {
            let p = polar(at, a + rock, ro - d - r);
            oval(arr, p, r, 0.8 * r, mix(MOON[2], night, hush), 1.0);
            oval(
                arr,
                (p.0 + 0.8, p.1 + 0.9),
                0.6 * r,
                0.45 * r,
                mix(MOON[1], night, hush),
                1.0,
            );
        }
    }

    /// Its slippers dangle over the moon.
    pub(super) fn draw_feet(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let way = s.faces();
        let kick = self
            .struck(s.t)
            .map_or(0.0, |v| 5.0 * spring(s.t - v.t, 2.6, 6.0).max(0.0));
        for (x, h) in [(-12.0, 0.4), (12.0, 1.0)] {
            foot_at(s, arr, (x + 2.0 * way, 2.0 + kick * h), way);
        }
    }

    // ------------------------------------------------------------------ the stick

    /// Where the stick's butt and its tip are, and how far it bows between them (pixels to its left).
    fn stick(&self, s: &Scene<'_>) -> (P2, P2, f64) {
        let (t, c) = (s.t, s.me_px());
        let g = self.grown(t);
        let base = self.club(s).map_or(polar(c, -PI / 2.0, STICK), |m| m.head);
        let foe = s.foe_px();
        // (it is in the enemy as far as its ring)
        let touch = s.ball_r(s.foe) + RING - 5.0;
        let d = dist(c, foe).max(1.0);
        let tip_on = lerp_p(c, foe, ((d - touch) / d).max(0.1));
        // after the last blow it swings through, over to the other side
        let since = (t - self.lets_go()).max(0.0);
        let tip = if self.holds(t) || since <= 0.0 {
            tip_on
        } else {
            let at = self.fly.map_or(foe, |f| {
                let p = px(s.cam(), f.0, bf_picture::scene::R_BALL);
                let d = dist(c, p).max(1.0);
                lerp_p(c, p, ((d - touch) / d).max(0.1))
            });
            let a = dmath::atan2(at.1 - c.1, at.0 - c.0);
            let r = dist(at, c);
            polar(c, a - 0.7 * (1.0 - dmath::exp(-9.0 * since)), r)
        };
        let g = if self.pop.is_some() && self.beats(t) < POP {
            // it shoots out
            pop(g)
        } else {
            g
        };
        let tip = {
            // round its ball, not through it
            let (a, z) = (
                dmath::atan2(base.1 - c.1, base.0 - c.0),
                dmath::atan2(tip.1 - c.1, tip.0 - c.0),
            );
            let turn = (z - a + PI).rem_euclid(TAU) - PI;
            polar(c, a + turn * g.min(1.0), lerp(dist(base, c), dist(tip, c), g))
        };
        let r = dist(tip, c).max(1.0);
        // (its butt stands out behind its back, more of it the nearer the enemy is)
        let behind = lerp(-14.0, (LONG - r).clamp(46.0, 66.0), g.min(1.0));
        let butt = (c.0 - (tip.0 - c.0) / r * behind, c.1 - (tip.1 - c.1) / r * behind);
        // it bends after its tip, and shivers after a blow
        let bow = if self.holds(t) && self.beats(t) > POP + 0.05 {
            let at = |dt: f64| {
                let t = t + dt;
                let q = s.was(1 - s.k, t);
                let z = self.lift(t, self.poses.at(t).foe_z);
                px(s.cam(), q, bf_picture::scene::R_BALL + z)
            };
            let (p, q) = (at(-0.03), at(0.012));
            let v = ((q.0 - p.0) / 0.042, (q.1 - p.1) / 0.042);
            let n = ((tip.1 - c.1) / r, -(tip.0 - c.0) / r);
            let mut bow = -0.035 * (v.0 * n.0 + v.1 * n.1);
            if let Some(b) = self.struck(t) {
                let w = if b.note >= 5 { 9.0 } else { 5.0 };
                let u = t - b.t;
                bow = bow * ss(0.0, 0.06, u) + w * dmath::exp(-9.0 * u) * dmath::sin(TAU * 9.0 * u);
            }
            bow.clamp(-15.0, 15.0)
        } else {
            0.0
        };
        (butt, tip, bow * g.min(1.0))
    }

    /// The bare stick, from behind its back to the enemy.
    pub(super) fn draw_stick(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (a, z, bow) = self.stick(s);
        let c = s.me_px();
        let l = dist(a, z).max(1.0);
        let n = ((z.1 - a.1) / l, -(z.0 - a.0) / l);
        // straight as far as it is held, bowed from there to the tip
        let held = (dist(a, c) / l).clamp(0.05, 0.9);
        let at = |u: f64| -> P2 {
            let p = lerp_p(a, z, u);
            let v = ((u - held) / (1.0 - held)).max(0.0);
            let k = bow * 4.0 * v * (1.0 - v);
            (p.0 + n.0 * k, p.1 + n.1 * k)
        };
        const N: usize = 16;
        let pts: Vec<P2> = (0..=N).map(|i| at(i as f64 / N as f64)).collect();
        for w in pts.windows(2) {
            line(arr, w[0], w[1], WIDE + 2.2, INK, 1.0);
        }
        // lit from above
        let up = if n.1 < 0.0 { 1.0 } else { -1.0 };
        for (o, w, col) in [(0.0, WIDE, CANE[1]), (-1.9, 1.8, CANE[2]), (1.8, 2.2, CANE[0])] {
            let d = (n.0 * o * up, n.1 * o * up);
            for q in pts.windows(2) {
                line(
                    arr,
                    (q[0].0 + d.0, q[0].1 + d.1),
                    (q[1].0 + d.0, q[1].1 + d.1),
                    w,
                    col,
                    1.0,
                );
            }
        }
        // the tape it is held by, wound round the butt
        let long = (30.0 / l).min(0.4);
        for i in 0..5 {
            let u = long * (f64::from(i) + 0.5) / 5.0;
            let (p, q) = (at(u - 0.5 * long / 5.0), at(u + 0.42 * long / 5.0));
            let col = if i % 2 == 0 { PETROL } else { mix(PETROL, BLUSH, 0.75) };
            line(arr, p, q, WIDE + 0.6, col, 1.0);
        }
        if self.holds(s.t) {
            // the collar where it went in
            let p = lerp_p(z, at(0.9), 0.25);
            oval(arr, p, 6.2, 6.2, INK, 1.0);
            oval(arr, p, 5.0, 5.0, CANE[0], 1.0);
        }
    }

    /// The pop, where the stick goes in.
    pub(super) fn draw_pop(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some(p) = self.pop else { return };
        let age = s.t - p;
        let life = 0.95 * self.beat;
        if !(0.0..life).contains(&age) {
            return;
        }
        let (_, z, _) = self.stick(s);
        if age < 0.2 {
            star(arr, z, 8.0, 30.0, 8, age / 0.2, 77, CREAM);
        }
        // the word stays where it was said
        let (c, e) = (s.me_px(), px(s.cam(), s.was(1 - s.k, p), bf_picture::scene::R_BALL));
        let mid = lerp_p(c, e, 0.5);
        let at = super::super::draw::clear_spot(
            &[
                (mid.0, e.1.min(c.1) - 58.0),
                (e.0 + 62.0, e.1 - 34.0),
                (e.0 - 62.0, e.1 - 34.0),
            ],
            (24.0, 9.0),
            &[c, e, s.foe_px()],
        );
        let k = pop(age / 0.12) * (1.0 - ss(0.75 * life, life, age));
        if k < 0.3 {
            return;
        }
        word(
            arr,
            "POP!",
            (at.0, at.1 - 8.0 * ss(0.0, life, age)),
            2,
            k,
            [CREAM, BLUSH],
            1.0,
        );
    }

    // ------------------------------------------------------------------ the yarn head

    /// The yarn head off its mallet at `t`: where on the floor, how high over it (pixels), how far it has rolled.
    fn head(&self, s: &Scene<'_>) -> Option<(P2, P2, f64)> {
        let (t, cam) = (s.t, s.cam());
        let b = self.beats(t);
        if self.head_on(t) {
            return None;
        }
        let home = px(cam, LIES, 0.0);
        let u = ((b - LOOSE) / ROLLS).clamp(0.0, 1.0);
        let from = s.was(s.k, self.at(LOOSE));
        let (q, high) = {
            // up like a cork, down, over the bars in ever smaller hops, and it rolls out
            let q = lerp2(from, LIES, Self::rolled(u));
            let h = if u < 0.24 {
                let v = u / 0.24;
                (STICK + 28.0) * (1.0 - v) + 118.0 * v * (1.0 - v)
            } else if u < 0.48 {
                30.0 * dmath::sin(PI * (u - 0.24) / 0.24)
            } else if u < 0.7 {
                13.0 * dmath::sin(PI * (u - 0.48) / 0.22)
            } else if u < 0.84 {
                5.0 * dmath::sin(PI * (u - 0.7) / 0.14)
            } else {
                0.0
            };
            (q, h)
        };
        let ground = if u >= 1.0 { home } else { px(cam, q, 0.0) };
        // it hops where it lies when the big ones fall
        let mut high = high;
        for v in self.blows.iter().filter(|v| v.note >= 5) {
            let a = (t - v.t - 0.08) / 0.3;
            if (0.0..1.0).contains(&a) {
                high += 9.0 * dmath::sin(PI * a);
            }
        }
        let roll = 7.0 * u * (2.0 - u) + 0.4;
        let (a, z) = self.head_back();
        if self.lost && self.next == f64::MAX && t > z - 1.0 {
            // nobody is left to carry it: it rolls away under the ropes
            let v = (t - z + 1.0).clamp(0.0, 1.0);
            let far = 130.0 * v * v;
            let down = 60.0 * ss(0.55, 1.0, v) * v;
            return Some((
                (ground.0 + far, ground.1 + down),
                (ground.0 + far, ground.1 + down - BIG - high),
                roll + far / BIG,
            ));
        }
        if t > a {
            // home: a hop on to the stick
            let v = (t - a) / (z - a);
            let to = Hands::stroll(s).club.map_or(ground, |m| m.head);
            let p = arc((ground.0, ground.1 - BIG), to, 44.0, v);
            let under = lerp_p(ground, px(cam, s.me, 0.0), v);
            return Some((under, p, roll + TAU * v));
        }
        Some((ground, (ground.0, ground.1 - BIG - high), roll))
    }

    /// How much of its way it has gone, `u` of the time after it came off.
    fn rolled(u: f64) -> f64 {
        let v = ((u - 0.06) / 0.94).max(0.0);
        v * (2.1 - 1.1 * v)
    }

    /// How deep it lies.
    pub(super) fn head_depth(&self, s: &Scene<'_>) -> Option<f64> {
        self.head(s)?;
        let b = self.beats(s.t);
        let u = ((b - LOOSE) / ROLLS).clamp(0.0, 1.0);
        if s.t > self.head_back().0 && !self.lost {
            return Some(f64::MIN);
        }
        let q = lerp2(s.was(s.k, self.at(LOOSE)), LIES, Self::rolled(u));
        Some(super::super::draw::deep(s.cam(), q, 0.5) - if u < 0.36 { 3.0 } else { 0.0 })
    }

    pub(super) fn draw_head(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some((g, c, roll)) = self.head(s) else {
            return;
        };
        let high = (g.1 - c.1 - BIG).max(0.0);
        let k = 1.0 / (1.0 + 0.02 * high);
        shadow(arr, (g.0 + 2.0, g.1), 14.0 * k, 7.0 * k, 0.4);
        // its loose end
        let u = ((self.beats(s.t) - LOOSE) / ROLLS).clamp(0.0, 1.0);
        if u >= 0.8 && s.t <= self.head_back().0 {
            let mut last = (c.0 - 8.0, c.1 + 8.0);
            for i in 1..=6 {
                let v = f64::from(i) / 6.0;
                let p = (
                    c.0 - 8.0 - 17.0 * v * ss(0.8, 1.0, u),
                    g.1 - 1.0 + 3.0 * dmath::sin(5.5 * v),
                );
                line(arr, last, p, 3.6, INK, 1.0);
                last = p;
            }
            let mut last = (c.0 - 8.0, c.1 + 8.0);
            for i in 1..=6 {
                let v = f64::from(i) / 6.0;
                let p = (
                    c.0 - 8.0 - 17.0 * v * ss(0.8, 1.0, u),
                    g.1 - 1.0 + 3.0 * dmath::sin(5.5 * v),
                );
                line(arr, last, p, 1.7, CREAM, 1.0);
                last = p;
            }
        }
        let (a, z) = self.head_back();
        let r = lerp(BIG, HEAD, ((s.t - a) / (z - a)).clamp(0.0, 1.0));
        yarn(arr, c, r, roll, (1.0, 1.0), 1.0);
        // wool flies as it comes off
        let off = self.at(LOOSE);
        if s.t - off < 0.9 {
            tufts(
                arr,
                polar(
                    px(s.cam(), s.was(s.k, off), bf_picture::scene::R_BALL),
                    -PI / 2.0,
                    STICK + 9.0,
                ),
                s.t - off,
                9,
                41,
            );
        }
    }

    // ------------------------------------------------------------------ the cap

    /// When the cap is back on its mallet.
    fn cap_home(&self) -> f64 {
        (self.lets_go() + (1.7 * self.beat).max(0.5)).min(self.awake())
    }

    /// Whether the cap is off its mallet.
    fn cap_out(&self, t: f64) -> bool {
        self.lets_go() > self.at(CAP.0) && self.beats(t) >= CAP.0 && t < self.cap_home()
    }

    /// The nightcap: flicked off its mallet, on the enemy, off again with the last blow. Its brim, its size, its tip to the
    /// left, its turn; whether it is worn.
    fn cap_at(&self, s: &Scene<'_>) -> Option<(P2, f64, bool, f64, bool)> {
        let (t, b) = (s.t, self.beats(s.t));
        if !self.cap_out(t) {
            return None;
        }
        let left = s.foe_px().0 < s.me_px().0;
        let side = if left { -1.0 } else { 1.0 };
        let crown = |e: P2, r: f64| (e.0 + 2.0 * side, e.1 - r + 1.0);
        let r = s.ball_r(s.foe) + RING;
        let hang = |p: P2| (p.0, p.1 + 3.0);
        let off = self.lets_go();
        // flicked over to the enemy, one somersault
        let there = |t: f64| {
            let u = ((self.beats(t) - CAP.0) / (CAP.1 - CAP.0)).clamp(0.0, 1.0);
            (arc(hang(Self::rest(s)), crown(s.foe_px(), r), 40.0, u), TAU * u * side)
        };
        if t >= off {
            let u = (t - off) / (self.cap_home() - off);
            let at = if self.fly.is_some() {
                px(s.cam(), self.fly.map_or(s.foe, |f| f.0), bf_picture::scene::R_BALL)
            } else {
                // (it may have been up in the air just then)
                let up = self.lift(off - 0.04, self.poses.at(off - 0.04).foe_z);
                px(s.cam(), s.was(1 - s.k, off), bf_picture::scene::R_BALL + up)
            };
            // (or it turns round in the air)
            let from = if off < self.at(CAP.1) {
                there(off).0
            } else {
                crown(at, r)
            };
            // (with nobody left to hang it on it sails out of the picture)
            let to = if self.lost && off >= self.ko {
                let out = if left { W as f64 + 30.0 } else { -30.0 };
                (out, from.1 + 40.0)
            } else {
                hang(Self::rest(s))
            };
            return Some((arc(from, to, 62.0, u), 1.0, left, -TAU * 2.0 * u * side, false));
        }
        if b < CAP.1 {
            let (at, th) = there(t);
            return Some((at, 1.0, left, th, false));
        }
        // it flops as it lands, and after every blow
        let mut flop = 0.35 * spring(t - self.at(CAP.1), 3.0, 5.0);
        let mut jump = 0.0;
        for v in self.blows.iter().filter(|v| v.t <= t) {
            flop += 0.22 * spring(t - v.t, 3.4, 6.0);
            jump += 7.0 * dmath::sin(PI * ((t - v.t) / 0.22).clamp(0.0, 1.0));
        }
        let c = crown(s.foe_px(), r);
        Some(((c.0, c.1 - jump), 1.0, left, side * 0.1 + flop, true))
    }

    pub(super) fn draw_cap(&self, s: &Scene<'_>, arr: &mut Img<f32>, worn: bool) {
        if let Some((c, k, left, th, on)) = self.cap_at(s)
            && on == worn
            && (!worn || s.f.fs[1 - s.k].vis)
        {
            cap(arr, c, k, left, th, 1.0);
        }
    }

    /// Whether the cap is on the enemy.
    pub(super) fn capped(&self, t: f64) -> bool {
        self.beats(t) >= CAP.1 && t < self.lets_go()
    }

    /// Three z's as it falls asleep.
    pub(super) fn draw_zs(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let b = self.beats(s.t);
        let e = s.foe_px();
        let side = if s.me_px().0 < e.0 { 1.0 } else { -1.0 };
        for i in 0..3 {
            let v = f64::from(i);
            let from = CAP.1 + 0.3 * v;
            let u = (b - from) / 1.25;
            if !(0.0..1.0).contains(&u) || self.at(from) >= self.lets_go() {
                continue;
            }
            let c = (
                e.0 + side * (18.0 + 20.0 * u + 5.0 * dmath::sin(TAU * u + rnd(i as u64, 1))),
                e.1 - 34.0 - 44.0 * u,
            );
            zed(arr, c, 13.0 * pop(u / 0.2) * (1.0 - ss(0.75, 1.0, u)), 1.0);
        }
    }

    // ------------------------------------------------------------------ its body

    /// How high it is drawn, for a height of the fight's: what is up in the air has to show, so near the middle of a swing
    /// it is drawn as high as it feels.
    pub(super) fn lift(&self, t: f64, z: f64) -> f64 {
        if self.fly.is_some_and(|f| t >= f.2) {
            1.35 * z
        } else {
            1.85 * z
        }
    }
}
