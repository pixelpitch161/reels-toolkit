//! After the K.O. It won: it sits down on the sleeping dog's nose and plays MY DOG HAS, and waits, and the dog, asleep,
//! thumps the last note with a paw. It lost: the enemy is no dog any more, and proud of it, until a very small thing climbs
//! out of the splinters, takes three hops, and lands: minus one. Two floppy ears.

use bf_core::dmath::{self, TAU};
use bf_core::grid::Grid;
use bf_picture::camera::Cam;
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::acts::{self, COCKED, HIT};
use super::hop::{self, Hop};
use super::ink::W2;
use super::ink::{
    CREAM, CREAM_D, DUST, Fit, GOLD, KOA, KOA_D, KOA_L, PINK, PLUM, Pen, WHITE, dust_ring, lerp, lerp_p, lerp2, mix,
    pop, ppu, puff, px, spring, sprite, ss, still, word,
};
use super::mutt::{Ears, Grown, Mutt};
use super::scene::Scene;
use super::{scratch, sneeze};

/// Its shatter parts and how many of each.
pub(crate) const PARTS: [(&str, usize); 5] = [("neck", 2), ("shoe", 2), ("head", 1), ("peg", 4), ("string", 4)];

/// What sounds in one of its last bars.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Note {
    /// The first three notes of the tune, one string each.
    Tune(usize),
    /// The dog's paw: the fourth.
    Thump,
    Down,
    Up,
    Stop,
    Chunk,
}

/// A note and when it sounds, in seconds.
pub(crate) type Played = (f64, Note);

/// What it plays when it has won, from `solo` until the loser is put together again: the tune, a bar of strumming, the tune.
pub(crate) fn plays(g: &Grid, solo: f64) -> Vec<Played> {
    const STRUM: [Played; 7] = [
        (0.0, Note::Down),
        (1.0, Note::Down),
        (1.5, Note::Up),
        (2.0, Note::Down),
        (2.5, Note::Stop),
        (3.0, Note::Down),
        (3.5, Note::Chunk),
    ];
    const TUNE: [Played; 4] = [
        (0.0, Note::Tune(0)),
        (1.0, Note::Tune(1)),
        (2.0, Note::Tune(2)),
        (3.0, Note::Thump),
    ];
    let bars = ((g.t_reassemble - solo) / g.bar + 0.01).floor().max(0.0) as usize;
    let mut out = Vec::new();
    for n in 0..bars {
        // (the first bar and the last are the tune)
        let tune = n == 0 || (bars - 1 - n).is_multiple_of(2);
        let row: &[Played] = if tune { &TUNE } else { &STRUM };
        let t0 = solo + n as f64 * g.bar;
        out.extend(row.iter().map(|&(b, what)| (t0 + b * g.beat, what)));
    }
    out
}

/// When it has lost: the moment it lands on the winner all the same, if the winner's solo from `solo` on leaves time for it.
pub(crate) fn comes_back(g: &Grid, solo: f64) -> Option<f64> {
    let t = solo + g.bar;
    (t + g.bar <= g.t_reassemble).then_some(t)
}

/// The end of a fight, from the end of the K.O.'s freeze on.
pub(super) struct End<'a> {
    p: &'a PictureCtx,
    k: usize,
    /// The picture's own clock.
    t: f64,
    notes: Vec<Played>,
}

impl<'a> End<'a> {
    pub(super) fn of(p: &'a PictureCtx, k: usize, t: f64) -> Option<End<'a>> {
        (p.t_ko.is_finite() && t >= p.t_hs).then(|| End {
            p,
            k,
            t,
            notes: if p.win == k {
                plays(&p.show.grid, p.show.t_solo)
            } else {
                Vec::new()
            },
        })
    }

    pub(super) fn won(&self) -> bool {
        self.p.win == self.k
    }

    fn g(&self) -> &Grid {
        &self.p.show.grid
    }

    /// 0 until both glide home, 1 when they are there: then the video begins again.
    pub(super) fn home(&self) -> f64 {
        ss(self.g().t_glide, self.g().t_rev, self.t)
    }

    /// The last note that has sounded and how long ago; how long until the next, and which.
    fn note(&self, want: impl Fn(Note) -> bool) -> (Option<Played>, Option<Played>) {
        let i = self.notes.partition_point(|n| n.0 <= self.t);
        let last = self.notes[..i]
            .iter()
            .rev()
            .find(|n| want(n.1))
            .map(|n| (self.t - n.0, n.1));
        let next = self.notes[i..].iter().find(|n| want(n.1)).map(|n| (n.0 - self.t, n.1));
        (last, next)
    }

    /// The dog's paw: how high (pixels), and how long ago it came down.
    pub(super) fn paw(&self) -> (f64, f64) {
        let (last, next) = self.note(|n| n == Note::Thump);
        let up = next.map_or(0.0, |n| {
            ss(0.62 * self.g().beat, 0.36 * self.g().beat, n.0) * ss(0.0, 0.05, n.0)
        });
        (40.0 * up, last.map_or(9.0, |l| l.0))
    }

    /// How much lower the dog lies while it is played to: the captions are over its head (pixels).
    pub(super) fn low(&self) -> f64 {
        18.0 * ss(self.p.t_hs + 0.4, self.p.t_hs + 0.9, self.t) * (1.0 - self.home())
    }

    /// When the dog comes up if it was asleep behind the ring, and when it goes back there.
    pub(super) fn dog_comes(&self) -> f64 {
        self.p.t_hs + 0.3
    }

    pub(super) fn dog_goes(&self) -> f64 {
        if self.won() {
            self.g().t_glide + 0.05
        } else {
            self.p.t_hs + 0.45
        }
    }

    // ---------------------------------------------------------------- it won

    /// How far it is on its way to the nose, from 0 to 1.
    fn seated(&self) -> f64 {
        let from = self.p.t_hs + 0.85;
        ((self.t - from) / 0.5).clamp(0.0, 1.0)
    }

    /// Where it is (the ring has it at `q`, gliding home by `gl`) and how high; `was` is how high it was at the K.O.
    pub(super) fn seat(&self, q: W2, gl: f64, was: f64) -> (W2, f64) {
        let nose = sneeze::nose();
        let ko = self.p.p_ko[self.k];
        let there = super::scene::norm(super::scene::sub(nose, ko)) < 0.35;
        let u = if there { 1.0 } else { self.seated() };
        let mut lift = if there {
            lerp(was, sneeze::SEAT, ss(self.p.t_hs, self.p.t_hs + 0.3, self.t))
        } else {
            was * (1.0 - ss(self.p.t_hs, self.p.t_hs + 0.35, self.t)) + sneeze::SEAT * u + 2.6 * 4.0 * u * (1.0 - u)
        };
        // every thump throws it up, a little higher every time
        let (_, age) = self.paw();
        let n = self
            .notes
            .iter()
            .filter(|n| n.1 == Note::Thump && n.0 <= self.t)
            .count() as f64;
        let long = 0.8 * self.g().beat;
        if age < long {
            let v = age / long;
            lift += (1.5 + 0.25 * n.min(5.0)) * 4.0 * v * (1.0 - v);
        }
        lift = lift * (1.0 - gl) + 1.4 * 4.0 * gl * (1.0 - gl);
        let at = lerp2(ko, nose, u);
        (lerp2(at, q, gl), lift)
    }

    /// How the flea holds itself; `was` is how it did at the K.O.
    pub(super) fn hop(&self, was: &Hop) -> Hop {
        if !self.won() || self.t >= self.g().t_glide {
            return Hop::between(&Hop::with(hop::TUCK), &acts::idle(self.g(), self.t), self.home());
        }
        let u = self.seated();
        let settle = ss(self.p.t_hs, self.p.t_hs + 0.3, self.t);
        let low = |mut h: Hop| {
            h.off.1 -= u * self.low();
            h
        };
        if u < 1.0 {
            let up = if u > 0.0 {
                Hop::with(hop::TUCK)
            } else {
                Hop::with(hop::FOLD)
            };
            return low(Hop::between(was, &up, settle));
        }
        let mut h = Hop::with(hop::NOSE);
        let beat = self.g().beat;
        let (last, _) = self.note(|n| n != Note::Thump);
        let (_, thump) = self.paw();
        h.arm = 1.0;
        h.hand = (12.0, -4.0);
        if let Some((age, what)) = last {
            let hit = ss(-0.02, 0.05, age);
            let back = ss(0.14, 0.24, age);
            let (from, to) = match what {
                Note::Tune(n) => (-8.0 + 5.0 * n as f64, 3.0 + 5.0 * n as f64),
                Note::Down => (-10.0, 15.0),
                Note::Up => (15.0, -10.0),
                _ => (4.0, 4.0),
            };
            let y = lerp(lerp(from, to, hit), -8.0, back);
            h.hand = (
                if matches!(what, Note::Stop | Note::Chunk) {
                    6.0
                } else {
                    11.0
                },
                y,
            );
            h.lean = 0.004 * y;
            h.sy = 1.0 - 0.06 * dmath::exp(-age / 0.09);
            h.sx = 1.0 + 0.05 * dmath::exp(-age / 0.09);
            if what == Note::Tune(2) && age > 0.4 * beat {
                // and it waits: the hand up, its neck down to whoever it sits on
                let w = ss(0.4 * beat, 0.6 * beat, age);
                h.hand = lerp_p(h.hand, (31.0, -22.0), w);
                h.head = 0.7 * w;
                h.neck = 1.0 + 0.15 * w;
            }
        }
        if thump < 0.8 * beat {
            let v = thump / (0.8 * beat);
            h = Hop {
                turn: TAU * ss(0.05, 0.9, v),
                ..Hop::with(hop::TUCK)
            };
        }
        let down = Hop::with(hop::LAND).squash(1.2, 0.8);
        low(Hop::between(&down, &h, ss(0.0, 0.2, self.t - self.p.t_hs - 1.35)))
    }

    // ---------------------------------------------------------------- it lost

    /// When it lands on the winner, if there is time for it.
    fn lands(&self) -> f64 {
        let at = comes_back(self.g(), self.p.show.t_solo).filter(|_| !self.won());
        at.unwrap_or(f64::MAX)
    }

    /// How much of the enemy is still, or again, a dog: its ears and tail; and what the paws and bites left on it.
    pub(super) fn grown(&self) -> (Grown, f64) {
        if self.won() {
            // (it is in splinters; and when it is whole again it is nobody's dog)
            return (Grown::default(), 0.0);
        }
        let beat = self.g().beat;
        let left = 1.0 - ss(self.p.t_hs + 0.25, self.p.t_hs + 0.4, self.t);
        let again = |b: f64| ((self.t - self.lands() - b * beat) / 0.24).clamp(0.0, 1.0);
        let end = 1.0 - ss(self.g().t_reassemble + beat, self.g().t_reassemble + 1.5 * beat, self.t);
        (
            Grown {
                ears: left.max(again(1.0) * end),
                tail: left.max(again(1.75) * end),
            },
            left,
        )
    }

    /// How the enemy stands there; `was` is how it did at the K.O.
    pub(super) fn mutt(&self, was: &Mutt) -> Mutt {
        let settle = ss(self.p.t_hs, self.p.t_hs + 0.25, self.t);
        if settle < 1.0 {
            let n = (8.0 * settle).round() as usize;
            let mut all = vec![*was; 8 - n];
            all.extend(std::iter::repeat_n(Mutt::REST, n));
            let mut m = Mutt::mean(&all);
            m.turn = 0.0;
            return m;
        }
        let beat = self.g().beat;
        let b = (self.t - self.lands()) / beat;
        let mut m = Mutt::REST;
        if self.won() || b < 0.0 || self.t > self.g().t_reassemble {
            return m;
        }
        // it lands
        let q = dmath::exp(-b * beat / 0.08);
        (m.sx, m.sy) = (1.0 + 0.16 * q, 1.0 - 0.18 * q);
        if b < 2.0 {
            m = m.ears(Ears::Alert, Ears::Alert);
            m.wag = 0.0;
            return m;
        }
        // and from now on, twice at the end of every bar, all by itself
        let r = b.rem_euclid(4.0);
        let near = |at: f64| (r - at) * beat;
        let mut leg = |h, over: bool| {
            m.hind[1] = h;
            m.over = [false, over];
        };
        if (1.7..2.96).contains(&r) || (3.22..3.46).contains(&r) {
            leg(COCKED, false);
            m = m.ears(Ears::Alert, Ears::Alert);
            m.off.0 = -4.0 * ss(1.7, 2.0, r) + dmath::sin(self.t * 60.0);
        }
        for at in [3.0, 3.5] {
            let age = near(at);
            if (-0.02..0.11).contains(&age) {
                m.hind[1] = HIT;
                m.over = [false, true];
                m = m.ears(Ears::Hang, Ears::Alert);
                (m.sx, m.sy) = (0.82, 1.14);
                m.off.0 = -7.0 * (1.0 - ss(0.05, 0.11, age));
            }
        }
        if (3.77..4.0).contains(&r) {
            m = m.ears(Ears::Over, Ears::Over);
        }
        m
    }

    /// Where the small thing is, and how big, on the picture.
    fn speck(&self, s: &Scene<'_>) -> Option<((f64, f64), bool)> {
        let land = self.lands();
        let (beat, z) = (self.g().beat, s.size(s.foe));
        let from = land - 3.0 * beat;
        if land == f64::MAX || self.t < from - 2.0 * beat || self.t > self.g().t_reassemble + beat {
            return None;
        }
        let ko = self.p.p_ko[self.k];
        let top = || {
            let c = s.foe_px();
            (c.0 + 1.0, c.1 - 30.0 * z)
        };
        let start = s.px(ko, 0.0);
        if self.t < from {
            // it climbs out of what is left; it looks round
            let u = ss(from - 2.0 * beat, from - 1.4 * beat, self.t);
            return Some(((start.0, start.1 + 7.0 * (1.0 - u)), u < 0.05));
        }
        let hops = |a: (f64, f64), b: (f64, f64), v: f64, n: f64, h: f64| {
            let i = (v * n).floor().min(n - 1.0);
            let u = v * n - i;
            let (p, q) = (lerp_p(a, b, i / n), lerp_p(a, b, (i + 1.0) / n));
            let c = lerp_p(p, q, u);
            (c.0, c.1 - h * 4.0 * u * (1.0 - u))
        };
        if self.t < land {
            return Some((hops(start, top(), (self.t - from) / (land - from), 3.0, 34.0), false));
        }
        if self.t > self.g().t_reassemble {
            // it is wanted elsewhere
            let u = (self.t - self.g().t_reassemble) / beat;
            return Some((hops(top(), s.px(ko, R), u, 1.0, 60.0), false));
        }
        // it is not there when the paw is
        let r = ((self.t - land) / beat).rem_euclid(4.0);
        let up = |at: f64| {
            let u = ((r - at + 0.2) / 0.5).clamp(0.0, 1.0);
            26.0 * 4.0 * u * (1.0 - u)
        };
        let c = top();
        let air = if self.t - land > 4.0 * beat {
            up(3.0) + up(3.5)
        } else {
            0.0
        };
        Some(((c.0, c.1 - air * z), false))
    }

    // ---------------------------------------------------------------- what is drawn for it

    pub(super) fn over(&self, s: &Scene<'_>, pen: &mut Pen<'_>) {
        if self.won() {
            // the paw's dust
            let (_, age) = self.paw();
            let (c, z) = sneeze::paw_at(s);
            for i in 0..5 {
                let u = age / 0.42;
                if u < 1.0 {
                    let g = 0.35 + 0.6 * f64::from(i);
                    let at = (
                        c.0 + z * 34.0 * u * dmath::cos(g),
                        c.1 + z * (6.0 + 9.0 * u * dmath::sin(g)),
                    );
                    puff(pen, at, z * 7.0 * (1.0 - 0.6 * u), DUST, 1.0 - u);
                }
            }
            for &(t0, what) in self.notes.iter().filter(|n| !matches!(n.1, Note::Stop | Note::Chunk)) {
                scratch::note(
                    pen,
                    s,
                    self.t - t0,
                    what == Note::Down || matches!(what, Note::Tune(_)),
                    t0,
                );
            }
            return;
        }
        // what made it a dog goes up in fur
        let age = self.t - self.p.t_hs - 0.25;
        if (0.0..0.6).contains(&age) {
            let (c, z) = (s.foe_px(), s.size(s.foe));
            for i in 0..6 {
                let g = TAU * f64::from(i) / 6.0;
                let u = age / 0.6;
                let far = z * (22.0 + 24.0 * u);
                puff(
                    pen,
                    (c.0 + far * dmath::cos(g), c.1 + far * dmath::sin(g) - 10.0 * u),
                    z * 9.0 * (1.0 - u),
                    s.coat.ear(),
                    1.0 - u,
                );
            }
        }
        if let Some((c, false)) = self.speck(s) {
            let left = s.px(self.p.p_ko[self.k], 0.0).0 > s.foe_px().0;
            sprite("speck").draw(pen, &Fit::at(c).scaled(1.6).mirrored(left));
        }
        dust_ring(pen, s.cam(), s.foe, self.t - self.lands(), 0.4, 8, 0.9, 881);
    }

    pub(super) fn words(&self, s: &Scene<'_>, pen: &mut Pen<'_>) {
        let beat = self.g().beat;
        if !self.won() {
            let age = self.t - self.lands();
            if (0.0..1.6 * beat).contains(&age) {
                let k = pop((age / 0.14).min(1.0)) * (1.0 - ss(1.45 * beat, 1.6 * beat, age));
                let c = s.foe_px();
                word(
                    pen,
                    "-1",
                    (c.0 + 62.0, c.1 - 30.0),
                    7.0 * k,
                    [mix(PINK, WHITE, 0.4), PINK],
                    still,
                );
            }
            return;
        }
        // a line of a song, a word a note
        for w in self.notes.windows(4).filter(|w| w[0].1 == Note::Tune(0)) {
            let end = w[3].0 + 0.95 * beat;
            if !(w[0].0..end).contains(&self.t) {
                continue;
            }
            let out = 1.0 - ss(end - 0.12, end, self.t);
            for ((text, x), n) in [("MY", -64.0), ("DOG", -9.0), ("HAS", 56.0)].into_iter().zip(w) {
                if self.t >= n.0 {
                    let k = pop(((self.t - n.0) / 0.12).min(1.0)) * out;
                    word(pen, text, (180.0 + x, 26.0), 3.0 * k, [WHITE, CREAM], still);
                }
            }
            if self.t >= w[3].0 {
                let age = self.t - w[3].0;
                let k = pop((age / 0.12).min(1.0)) * out;
                let jolt = |n: usize| (0.0, 4.0 * dmath::sin(40.0 * age + n as f64) * dmath::exp(-7.0 * age));
                word(
                    pen,
                    "FLEAS!",
                    (180.0, 62.0),
                    5.0 * k,
                    [mix(PINK, WHITE, 0.4), PINK],
                    jolt,
                );
            }
        }
    }
}

/// How much the dog jumps by its own paw.
pub(super) fn jump(age: f64) -> f64 {
    4.0 * spring(age, 4.0, 8.0)
}

// ------------------------------------------------------------------ what is left of it

/// One of its shatter parts, flying or lying; `false` if it is none of this form's.
pub(crate) fn part(arr: &mut Img<f32>, cam: &Cam, kind: &str, pos: [f64; 3], rot: f64) -> bool {
    let q: W2 = [pos[0], pos[2]];
    let k = R * ppu(cam, q, pos[1]) / super::scene::BALL;
    let c = px(cam, q, pos[1] + 0.05);
    let mut pen = Pen::on(arr);
    let f = Fit::at(c).scaled(k).turned(rot);
    if pos[1] > 0.06 {
        pen.shadow(px(cam, q, 0.0), 9.0 * k, 4.0 * k, 0.28);
    }
    match kind {
        "neck" => {
            // a thigh: a neck with its frets, broken off at one end
            let m = f.line(&[(-15.0, 0.0), (14.0, 0.0)], 8.0).or(&f.poly(&[
                (12.0, -4.0),
                (21.0, -2.0),
                (15.0, 0.0),
                (19.0, 4.0),
                (12.0, 4.0),
            ]));
            pen.obj(&m, KOA_D, Some(KOA), (1, 2), 2);
            for x in [-11.0, -5.0, 0.0, 5.0, 9.0] {
                pen.put(&f.line(&[(x, -3.4), (x, 3.4)], 1.3).and(&m), CREAM);
            }
            pen.obj(&f.ell((-17.0, 0.0), 4.0, 4.0, 0.0), KOA_L, Some(KOA), (-1, -2), 1);
        }
        "shoe" => {
            let m = f
                .ell((3.0, 0.0), 8.0, 4.4, 0.0)
                .or(&f.ell((-2.0, -3.0), 4.6, 4.4, 0.0))
                .or(&f.line(&[(-2.0, -3.0), (-3.0, -12.0)], 5.0));
            pen.obj(&m, CREAM, Some(CREAM_D), (0, -2), 2);
        }
        "head" => sprite("headstock").draw(&mut pen, &f.scaled(1.15)),
        "peg" => {
            pen.obj(&f.line(&[(-6.0, 0.0), (0.0, 0.0)], 2.8), GOLD, None, (0, 0), 1);
            pen.obj(&f.ell((3.0, 0.0), 4.6, 3.4, 0.0), PINK, Some(PLUM), (-1, -2), 1);
        }
        _ => return false,
    }
    true
}
