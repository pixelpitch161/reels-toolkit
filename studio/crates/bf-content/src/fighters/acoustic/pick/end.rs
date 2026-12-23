//! The end of a fight. He won: one perfect chord, a bow, and the pick slips: the very same arc as at the start, into his own guitar, PLINK. He
//! looks at us; he turns the guitar upside down and shakes it, and out comes everything but the pick. (If he never found it, the beaten enemy first
//! finishes its sentence: `-HEAD.`) He lost: his guitar and his sandals fly, and the pick lands, the same arc again, on the WINNER's head, who
//! notices nothing.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::Cam;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::DrawnBall;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::Scene;
use super::guitar::{HOLE, Lie, PIECES, SUNBURST, piece};
use super::kit::{
    CREAM, Lay, OUT, P2, PICKS, W2, YELLOW, arc, bubble, dist, lerp, lerp_p, line, pick_px, pop, ppu, put, px, rnd, shadow, spring,
    sprite, ss, star, word,
};
use super::man::{HIGH, Man, OFF, TILT};

/// Seconds from the end of the K.O.'s freeze until he stands in the middle with his guitar.
const READY: f64 = 1.7;
/// Beats from then on: the chord, the bow, the pick slips, it is in, he looks at us, he turns the guitar over, the first shake, one shake to the next.
const CHORD: f64 = 1.0;
const BOW: f64 = 2.6;
const SLIP: f64 = 3.6;
const PLINK: f64 = 4.8;
const TURN: f64 = 7.0;
const SHAKE: f64 = 8.5;
const EACH: f64 = 2.5;
/// Beats before all that if the pick is still on his head: the enemy says it, it slides, he sees it.
const SAYS: f64 = 0.5;
const SLIDES: f64 = 2.5;
const SEES: f64 = 3.5;
const LATE: f64 = 5.5;
/// What falls out of it, one thing a shake; then only picks.
const THINGS: [&str; 9] = ["coin", "sock", "keys", "sandwich", "glasses", "toaster", "dust_bunny", "plant", "gnome"];
/// How long the pick flies to the winner's head (seconds), and beats until he sees it there, and from one try to tell to the next.
const FLIES: f64 = 1.5;
const TELLS: f64 = 5.0;
const AGAIN: f64 = 9.0;

/// Who won, and what the pick was doing.
#[derive(Clone, Debug, Default)]
pub(super) struct End {
    won: bool,
    /// He had found the pick.
    found: bool,
    /// The enemy had begun to tell him.
    began: bool,
    /// The K.O.'s freeze is over; when he begins; when everything comes back together.
    hs: f64,
    from: f64,
    till: f64,
    glide: f64,
    beat: f64,
}

/// His shatter parts, and how many of each.
const PARTS: [(&str, usize); 2] = [("string", 4), ("sandal", 2)];

pub(super) fn parts() -> Vec<String> {
    (0..PIECES)
        .map(|i| format!("wood{i}"))
        .chain((0..6).map(|i| format!("pick{i}")))
        .chain(PARTS.iter().flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n)))
        .collect()
}

/// One of them, flying or lying; whether it was one of these.
pub(super) fn part(arr: &mut Img<f32>, cam: &Cam, kind: &str, pos: V3, rot: f64, size: f64) -> bool {
    let q: W2 = [pos[0], pos[2]];
    let c = px(cam, q, pos[1] + 0.1);
    let k = ppu(cam, q, pos[1]) / 35.0;
    if pos[1] > 0.06 {
        shadow(arr, px(cam, q, 0.0), 9.0, 4.0, 0.25);
    }
    if let Some(i) = kind.strip_prefix("wood").and_then(|i| i.parse().ok()) {
        piece(arr, &SUNBURST, i, c, rot, k);
        return true;
    }
    if let Some(i) = kind.strip_prefix("pick").and_then(|i| i.parse::<usize>().ok()) {
        pick_px(c, rot, 11.0 * k, PICKS[i % 8], false, |x, y, col| put(arr, x, y, col, 1.0));
        return true;
    }
    match kind {
        "sandal" => sprite(if size > 0.16 { "sandal_a" } else { "sandal_b" }).draw(
            arr,
            c,
            &Lay {
                k: (1.25 * k, 1.25 * k),
                th: rot,
                ..Lay::default()
            },
        ),
        _ => return false,
    }
    true
}

impl End {
    pub(super) fn of(p: &PictureCtx, k: usize, found: bool, began: bool) -> End {
        let beat = p.show.grid.beat;
        let hs = p.t_hs;
        End {
            won: k == p.win,
            found,
            began,
            hs,
            from: hs + READY + if found { 0.0 } else { LATE * beat },
            till: p.show.grid.t_reassemble,
            glide: p.show.grid.t_glide,
            beat,
        }
    }

    /// Beats since he began with his guitar.
    fn b(&self, t: f64) -> f64 {
        (t - self.from) / self.beat
    }

    /// Whether his guitar covers his number.
    pub(super) fn hides_hp(&self, t: f64) -> bool {
        self.won && t >= self.from && t < self.till + 0.35
    }

    /// Which shake it is at beat `b`, and how far into it (beats).
    fn shake(b: f64) -> Option<(usize, f64)> {
        (b >= SHAKE).then(|| {
            let n = ((b - SHAKE) / EACH).floor();
            (n as usize, b - SHAKE - n * EACH)
        })
    }

    /// Whether there is time for shake `n`.
    fn fits(&self, n: usize) -> bool {
        self.from + (SHAKE + EACH * n as f64 + 1.2) * self.beat < self.till
    }

    /// How he himself moves when he has won: his roll, and how he is squashed.
    pub(super) fn moves(&self, t: f64) -> (f64, f64, f64) {
        if !self.won || t < self.hs || t >= self.till {
            return (0.0, 1.0, 1.0);
        }
        let b = self.b(t);
        let bow = ss(BOW, BOW + 0.7, b) * (1.0 - ss(SLIP + 0.1, SLIP + 0.35, b));
        let mut sq = if b >= CHORD { 0.14 * spring((b - CHORD) * self.beat, 3.0, 8.0) } else { 0.0 };
        // he sees it on himself, and he hears it fall in
        for q in [SEES - LATE, PLINK] {
            if b >= q && (q > 0.0 || !self.found) {
                sq -= 0.16 * spring((b - q) * self.beat, 5.0, 8.0);
            }
        }
        if let Some((n, r)) = End::shake(b).filter(|q| self.fits(q.0)) {
            sq += 0.13 * spring(r * self.beat, 6.0, 8.0) * if n == 0 { 1.3 } else { 1.0 };
        }
        (0.7 * bow, 1.0 + sq, 1.0 - sq)
    }

    /// How he holds his guitar at beat `b`, his ball at `c`, `k` the size of things there.
    fn lie(&self, c: P2, k: f64, b: f64) -> Lie {
        let come = ss(0.0, 0.6, b);
        let bow = ss(BOW, BOW + 0.7, b) * (1.0 - ss(SLIP + 0.1, SLIP + 0.35, b));
        let plays = Lie {
            at: (c.0 + 1.0, c.1 + 21.0 * k + 70.0 * (1.0 - come) + 6.0 * bow),
            u0: 64.0,
            ang: -0.42 + 0.4 * bow + 0.9 * (1.0 - come),
            k: 0.74 * k,
            sq: 1.0,
        };
        let u = ss(TURN, TURN + 0.8, b);
        let mut l = Lie {
            at: lerp_p(plays.at, (c.0 + 58.0, c.1 - 34.0), u),
            ang: lerp(plays.ang, PI / 2.0 + 0.16, u),
            ..plays
        };
        if let Some((n, r)) = End::shake(b)
            && self.fits(n)
        {
            // up slowly, down with a jerk
            let wind = ss(EACH - 0.8, EACH - 0.1, r) * if self.fits(n + 1) { 1.0 } else { 0.0 };
            let side = if n % 2 == 0 { 1.0 } else { -1.0 };
            l.at.1 += 13.0 * dmath::exp(-6.0 * r) * dmath::cos(18.0 * r) - 13.0 * wind;
            l.ang += side * 0.2 * dmath::exp(-5.0 * r) * dmath::cos(16.0 * r);
        }
        l
    }

    /// Over the finished ring, from the end of the K.O.'s freeze on.
    pub(super) fn draw(&self, s: &Scene<'_>, arr: &mut Img<f32>, drawn: &[DrawnBall]) {
        if s.f.t < self.hs || s.f.t >= self.glide {
            return;
        }
        let Some(b) = drawn.iter().find(|b| b.k == s.p.win) else { return };
        if self.won {
            self.wins(s, arr, b);
        } else {
            self.loses(s, arr, b);
        }
    }

    /// Where the pick sits on a ball that is drawn like this.
    fn seat(b: &DrawnBall, sy: f64, ring: f64) -> P2 {
        Man::seat(b.s, b.rp, ring, 1.0, sy)
    }

    fn wins(&self, s: &Scene<'_>, arr: &mut Img<f32>, ball: &DrawnBall) {
        let t = s.f.t;
        let b = self.b(t);
        let c = ball.s;
        let k = ball.rp / 21.0;
        let gone = 1.0 - ss(self.till - 0.05, self.till + 0.35, t);
        if gone <= 0.0 {
            return;
        }
        let up = sprite("pick_up");
        let ring = super::kit::RING * (1.0 - ss(self.hs, self.hs + 0.2, t));
        let (_, _, sy) = self.moves(t);
        let hand = |l: &Lie| l.p(56.0, 3.0);
        if !self.found && b < 0.0 {
            // it is still on his head: the enemy finishes its sentence
            let q = b + LATE;
            let seat = End::seat(ball, sy, ring);
            let foe = px(s.cam(), s.p.p_ko[1 - s.k], 0.1);
            if (SAYS..SLIDES + 0.3).contains(&q) {
                let lines: &[&str] = if self.began { &["-HEAD."] } else { &["IT'S ON", "YOUR HEAD."] };
                let side = if foe.0 > c.0 { 1.0 } else { -1.0 };
                bubble(
                    arr,
                    lines,
                    (foe.0 + side * 14.0, foe.1 - 40.0),
                    foe,
                    2.0,
                    ((q - SAYS) / 0.35).min(1.0),
                    1.0 - ss(SLIDES + 0.1, SLIDES + 0.3, q),
                );
            }
            let l = self.lie(c, k, 0.0);
            let to = (c.0 + 0.62 * ball.rp, c.1 + 0.4 * ball.rp);
            let (at, th) = if q < SLIDES {
                (seat, TILT)
            } else if q < SEES {
                let u = q - SLIDES;
                (lerp_p(seat, to, u * u), lerp(TILT, PI - 0.3, u))
            } else {
                (lerp_p(to, hand(&l), ss(LATE - 0.5, LATE, q)), PI - 0.3)
            };
            up.draw(arr, at, &Lay { th, ..Lay::default() });
            if (SEES..LATE - 0.2).contains(&q) {
                bubble(
                    arr,
                    &["OH."],
                    (c.0, c.1 - ball.rp - 42.0),
                    (c.0, c.1 - 0.4 * ball.rp),
                    4.0,
                    ((q - SEES) / 0.2).min(1.0),
                    1.0 - ss(LATE - 0.4, LATE - 0.2, q),
                );
            }
            return;
        }
        if b < 0.0 {
            // he holds it up for everybody to see
            let u = ss(-2.4, -1.4, b) * (1.0 - ss(-0.5, 0.0, b));
            let side = (c.0 + 0.62 * ball.rp, c.1 + 0.4 * ball.rp);
            let high = (c.0 + 0.8 * ball.rp, c.1 - ball.rp - 10.0);
            let at = lerp_p(side, high, u);
            if u > 0.98 {
                for i in 0..6 {
                    let a = TAU * (f64::from(i) / 6.0 + 0.12 * t);
                    let p = |r: f64| (at.0 + r * dmath::cos(a), at.1 + r * dmath::sin(a));
                    line(arr, p(18.0), p(26.0), 3.0, OUT, 0.8);
                    line(arr, p(18.5), p(25.0), 1.6, YELLOW[0], 1.0);
                }
            }
            up.draw(
                arr,
                at,
                &Lay {
                    th: lerp(PI - 0.3, 0.0, u),
                    ..Lay::default()
                },
            );
            return;
        }
        // what lies there already
        for n in 0.. {
            let at = SHAKE + EACH * n as f64;
            if b < at || !self.fits(n) || n > 40 {
                break;
            }
            self.thing(arr, n, self.lie(c, k, at).p(HOLE, 0.0), c, k, (b - at) * self.beat, gone);
        }
        let l = self.lie(c, k, b);
        let shake = if b >= CHORD { 4.5 * spring((b - CHORD) * self.beat, 17.0, 2.2) * (1.0 - ss(SLIP, PLINK, b)) } else { 0.0 };
        let st = SUNBURST.whole(&l, 4, shake);
        st.lay(arr, gone);
        let hole = l.p(HOLE, 0.0);
        if (CHORD..CHORD + 2.0).contains(&b) {
            // one perfect chord
            for j in 0..4 {
                let u = ((b - CHORD) * self.beat - 0.09 * f64::from(j)) / 0.8;
                if !(0.0..1.0).contains(&u) {
                    continue;
                }
                let r = 26.0 + 110.0 * u;
                let mut was: Option<P2> = None;
                for i in 0..=36 {
                    let a = TAU * f64::from(i) / 36.0;
                    let q = (hole.0 + r * dmath::cos(a), hole.1 + 0.86 * r * dmath::sin(a));
                    if let Some(p) = was {
                        line(arr, p, q, 3.6, OUT, 0.5 * (1.0 - u));
                        line(arr, p, q, 1.8, CREAM, 1.0 - u);
                    }
                    was = Some(q);
                }
            }
        }
        if b < SLIP {
            let down = if b >= CHORD { 9.0 * (1.0 - ss(0.0, 0.3, (b - CHORD) * self.beat)) } else { -5.0 * ss(CHORD - 0.6, CHORD, b) };
            let h = hand(&l);
            up.draw(
                arr,
                (h.0, h.1 + down),
                &Lay {
                    k: (0.85, 0.85),
                    th: PI - 0.35,
                    ..Lay::default()
                },
            );
        } else if b < PLINK {
            // the same arc, the same two turns
            let u = (b - SLIP) / (PLINK - SLIP);
            let from = hand(&self.lie(c, k, SLIP));
            let q = lerp_p(from, hole, u);
            let kk = (0.85 + 0.35 * dmath::sin(PI * u)) * (1.0 - 0.45 * ss(0.8, 1.0, u));
            up.draw(
                arr,
                (q.0 + 10.0 * dmath::sin(PI * u), q.1 - 1.7 * HIGH * 4.0 * u * (1.0 - u)),
                &Lay {
                    k: (kk, kk),
                    th: 2.0 * TAU * u,
                    ..Lay::default()
                },
            );
        } else {
            let age = (b - PLINK) * self.beat;
            if age < 0.25 {
                star(arr, hole, 12.0, 24.0, 6, age / 0.25, 8, [255.0, 240.0, 220.0]);
            }
            if b < TURN - 0.6 {
                let kk = 2.0 * pop(age / 0.16);
                word(arr, "PLINK", (c.0, c.1 + ball.rp + 44.0), kk, kk, YELLOW, 1.0 - ss(TURN - 1.2, TURN - 0.6, b));
            }
            // a full beat: he looks at us
            if (PLINK + 0.7..TURN).contains(&b) {
                bubble(
                    arr,
                    &["..."],
                    (c.0 - 34.0, c.1 - ball.rp - 26.0),
                    (c.0 - 8.0, c.1 - 0.5 * ball.rp),
                    2.0,
                    ((b - PLINK - 0.7) / 0.3).min(1.0),
                    1.0 - ss(TURN - 0.2, TURN, b),
                );
            }
        }
    }

    /// What shake `n` brings out of the guitar, `age` seconds after it.
    #[allow(clippy::too_many_arguments)]
    fn thing(&self, arr: &mut Img<f32>, n: usize, hole: P2, c: P2, k: f64, age: f64, a: f64) {
        // they come to lie in a wide ring round him, in front of him first
        let spot = |i: usize| {
            const AT: [f64; 9] = [0.32, 0.62, 0.45, 0.8, 0.2, 0.55, 0.92, 0.7, 0.08];
            let th = PI * AT[i % 9];
            let far = 1.0 + 0.16 * (rnd(i as u64, 61) - 0.5) + 0.28 * ((i / 9) % 2) as f64;
            (c.0 + 84.0 * k * far * dmath::cos(th), c.1 + 26.0 * k + 58.0 * k * far * dmath::sin(th))
        };
        let fall = |to: P2, i: u64| {
            let u = (age / (0.42 + 0.1 * rnd(i, 3))).min(1.0);
            let late = age - 0.45;
            let hop = if (0.0..0.22).contains(&late) { 8.0 * dmath::sin(PI * late / 0.22) } else { 0.0 };
            let q = arc(hole, to, 26.0, u);
            ((q.0, q.1 - hop), u)
        };
        if let Some(name) = THINGS.get(n) {
            let to = spot(n);
            let (q, u) = fall(to, n as u64);
            shadow(arr, (to.0, to.1 + 8.0), 11.0, 4.0, 0.32 * u * a);
            let th = if *name == "gnome" || *name == "plant" { TAU * (1.0 - u) } else { 2.0 * TAU * (1.0 - u) + 0.3 * (rnd(n as u64, 9) - 0.5) };
            let big = if *name == "coin" { 1.5 } else { 1.0 };
            sprite(name).draw(
                arr,
                q,
                &Lay {
                    k: (big, big),
                    th,
                    a,
                    ..Lay::default()
                },
            );
            return;
        }
        for i in 0..3 {
            let id = (n * 3 + i) as u64;
            let to = spot(n + 3 * i);
            let to = (to.0 + 16.0 * (rnd(id, 1) - 0.5), to.1 + 10.0 * (rnd(id, 2) - 0.5));
            let (q, u) = fall(to, id);
            shadow(arr, (to.0, to.1 + 4.0), 5.0, 2.2, 0.32 * u * a);
            pick_px(q, TAU * rnd(id, 4) + 8.0 * (1.0 - u), 13.0, PICKS[id as usize % 8], false, |x, y, col| put(arr, x, y, col, a));
        }
    }

    fn loses(&self, s: &Scene<'_>, arr: &mut Img<f32>, ball: &DrawnBall) {
        let t = s.f.t;
        let age = t - self.hs;
        let up = sprite("pick_up");
        let mine = px(s.cam(), s.p.p_ko[s.k], R);
        let start = (mine.0 + OFF, mine.1 - 0.9 * ball.rp);
        let ring = super::kit::RING * (1.0 - ss(self.hs, self.hs + 0.4, t));
        let seat = End::seat(ball, 1.0, ring);
        if age < FLIES {
            let u = age / FLIES;
            let q = lerp_p(start, seat, u);
            let k = 1.0 + 0.35 * dmath::sin(PI * u);
            up.draw(
                arr,
                (q.0, q.1 - 1.8 * HIGH * 4.0 * u * (1.0 - u)),
                &Lay {
                    k: (k, k),
                    th: 2.0 * TAU * u + TILT * u,
                    ..Lay::default()
                },
            );
            return;
        }
        // back to him it goes with everything else
        let back = ss(self.till, self.glide - 0.1, t);
        let late = age - FLIES;
        if back <= 0.0 {
            up.draw(
                arr,
                seat,
                &Lay {
                    th: TILT + 0.35 * spring(late, 5.0, 6.0),
                    ..Lay::default()
                },
            );
            if late < 0.22 {
                star(arr, (seat.0, seat.1 + 8.0), 14.0, 26.0, 5, late / 0.22, 5, [255.0, 240.0, 200.0]);
            }
        } else if back < 1.0 {
            let q = arc(seat, start, HIGH, back);
            up.draw(
                arr,
                q,
                &Lay {
                    th: TILT - 2.0 * TAU * back,
                    ..Lay::default()
                },
            );
        }
        // he tries to tell it: shorter every time
        let floor = px(s.cam(), s.p.p_ko[s.k], 0.1);
        for (i, lines) in [&["IT'S ON", "YOUR-"][..], &["ON YOUR-"], &["YOUR-"], &["..."]].into_iter().enumerate() {
            let q = (late / self.beat) - (TELLS - 3.0) - AGAIN * i as f64;
            let end = self.till - 0.2;
            if !(0.0..3.0).contains(&q) || t + (2.8 - q).max(0.0) * self.beat > end + 0.5 {
                continue;
            }
            // up, and it falls flat again
            let drop = ss(2.3, 2.9, q);
            let side = if floor.0 > ball.s.0 { 1.0 } else { -1.0 };
            let mut c = (floor.0 + side * 12.0, floor.1 - 44.0 + 34.0 * drop * drop);
            if dist(c, ball.s) < 58.0 {
                c.0 += side * 40.0;
            }
            bubble(arr, lines, c, floor, 2.0, (q / 0.35).min(1.0), 1.0 - ss(2.7, 2.95, q));
        }
    }
}
