//! INSIDE JOB in the picture: it has swollen to a whole grand piano, seen from the player's stool, and its own ball sits on the
//! music desk. (0, 0) is the middle of that ball; every number is a pixel at full size. The enemy goes in under the lid, and
//! comes up as a bump in it right above the key that plays by itself.

use bf_core::dmath::{self, PI};
use bf_picture::camera::Cam;
use bf_picture::img::Img;

use super::board::*;
use super::body::Flame;
use super::read::Job;

const WALNUT: [Rgb; 2] = [[118, 62, 34], [176, 104, 56]];
// the plan of a grand: the bass side straight on the left, the bent side on the right. Twelve corners that belong together
const SHUT: [P2; 12] = [
    (-77.0, -10.0),
    (-76.0, -52.0),
    (-74.0, -76.0),
    (-66.0, -88.0),
    (-48.0, -92.0),
    (-28.0, -89.0),
    (-12.0, -78.0),
    (8.0, -66.0),
    (34.0, -60.0),
    (60.0, -52.0),
    (75.0, -36.0),
    (77.0, -10.0),
];
const OPEN: [P2; 12] = [
    (-70.0, -40.0),
    (-78.0, -86.0),
    (-72.0, -122.0),
    (-58.0, -140.0),
    (-38.0, -146.0),
    (-18.0, -140.0),
    (-2.0, -126.0),
    (18.0, -114.0),
    (42.0, -106.0),
    (64.0, -92.0),
    (76.0, -72.0),
    (71.0, -40.0),
];
const INSIDE: [P2; 12] = [
    (-71.0, -14.0),
    (-70.0, -52.0),
    (-68.0, -72.0),
    (-62.0, -82.0),
    (-47.0, -86.0),
    (-30.0, -83.0),
    (-15.0, -73.0),
    (6.0, -61.0),
    (33.0, -55.0),
    (57.0, -47.0),
    (69.0, -34.0),
    (71.0, -14.0),
];
/// Its white keys, C3 to B5, each 7 pixels wide.
const KEYS: usize = 21;
const WIDE: f64 = 7.0;
/// Where on the lid a bump stands, and where the one that nobody has played.
const BUMP_Y: f64 = -38.0;
const KNOCKS: P2 = (-24.0, -50.0);
/// The key under that one, and the chord's.
const UNDER: usize = 7;
const CHORD: [usize; 8] = [0, 4, 7, 9, 11, 14, 16, 18];

/// The white key of a pitch of its tune.
fn key_of(midi: i64) -> usize {
    let oct = midi.div_euclid(12) - 4;
    let step = [0, 0, 1, 1, 2, 3, 3, 4, 4, 5, 5, 6][midi.rem_euclid(12) as usize];
    (oct * 7 + step).clamp(0, KEYS as i64 - 1) as usize
}

fn key_x(i: usize) -> f64 {
    -73.5 + WIDE * (i as f64 + 0.5)
}

/// A bump in the lid: where, how far out (0 to 1), whether it has just come.
#[derive(Clone, Copy, Debug)]
struct Bump {
    at: P2,
    h: f64,
    new: bool,
}

/// How it looks at one moment.
#[derive(Clone, Debug)]
pub(super) struct Grand {
    /// Its size, how it is tilted, how far it is pushed to the side.
    k: f64,
    tilt: f64,
    roll: f64,
    shut: f64,
    /// How far each key is down.
    down: [f64; KEYS],
    bumps: Vec<Bump>,
    /// Both flames: their shape, which way they look.
    eyes: Flame,
    look: [i32; 2],
    /// Pixels of candle.
    wax: f64,
    soot: bool,
    /// Since the lid clapped.
    clap: Option<f64>,
}

/// How far out a bump is `since` seconds after it came.
fn comes(since: f64) -> f64 {
    if since < 0.0 {
        0.0
    } else {
        ss(0.0, 0.06, since) + 0.2 * hill(0.04, 0.2, since)
    }
}

impl Grand {
    /// It at `t`: `big` how far it has swollen, `to` the way to the enemy (pixels), `hp` its health, `vx` how fast it rolls.
    pub(super) fn of(j: &Job, t: f64, big: f64, to: f64, hp: f64, vx: f64, soot: bool) -> Grand {
        let k = match big {
            b if b < 0.3 => 0.5,
            b if b < 0.62 => 0.75,
            b if b < 0.95 => 1.08,
            _ => 1.0,
        };
        let mut g = Grand {
            k,
            tilt: (vx / 60.0).clamp(-4.0, 4.0),
            roll: 0.0,
            shut: 0.0,
            down: [0.0; KEYS],
            bumps: Vec::new(),
            eyes: Flame::Wide,
            look: [if to.abs() < 20.0 { 0 } else { to.signum() as i32 }; 2],
            wax: 4.0 + 16.0 * hp / 100.0,
            soot,
            clap: None,
        };
        let mut got = None;
        for &(t0, caught) in &j.claps {
            if t < t0 - 0.07 {
                continue;
            }
            g.shut = ss(t0 - 0.07, t0, t);
            if caught {
                got = Some(t0);
            } else {
                g.shut *= 1.0 - ss(t0 + 0.24, t0 + 0.42, t);
            }
            if (0.0..0.16).contains(&(t - t0)) {
                g.clap = Some(t - t0);
            }
            if (0.0..0.5).contains(&(t - t0)) {
                g.eyes = Flame::Slit;
            }
        }
        if let Some(t0) = got {
            g.plays(j, t, t0);
        }
        if let Some((t0, _)) = j.pop {
            let since = t - t0;
            if since >= -0.02 {
                g.shut = 1.0 - ss(-0.02, 0.05, since) + 0.12 * hill(0.08, 0.3, since);
                g.bumps.clear();
                g.eyes = Flame::Wide;
                g.look = [0; 2];
                g.tilt = -5.0 * (1.0 - ss(0.0, 0.5, since));
                g.roll = 0.0;
                for i in CHORD {
                    g.down[i] = 1.0 - ss(0.4, 0.5, since);
                }
            }
        }
        g
    }

    /// The keys that go down by themselves, and what comes up.
    fn plays(&mut self, j: &Job, t: f64, t0: f64) {
        self.eyes = if t < t0 + 0.5 { Flame::Slit } else { Flame::Tall };
        self.look = [0; 2];
        let n = j.keys.partition_point(|k| k.0 <= t);
        if n == 0 {
            // somebody is in there
            self.bumps.push(Bump {
                at: (10.0, BUMP_Y),
                h: 0.55 * comes(t - t0 - 0.05),
                new: false,
            });
        }
        let next = |i: usize| {
            j.keys
                .get(i + 1)
                .map_or(j.knock.or(j.pop.map(|p| p.0)).unwrap_or(f64::MAX), |k| k.0)
        };
        for (i, &(tk, midi)) in j.keys[..n].iter().enumerate() {
            let key = key_of(midi);
            self.down[key] = self.down[key].max(ss(tk - 0.04, tk, t) * (1.0 - ss(tk + 0.3, tk + 0.38, t)));
            let off = next(i);
            let h = if t < off {
                comes(t - tk)
            } else {
                // it goes down again as the next one comes: half, and then flat
                0.45 + 0.55 * (1.0 - ss(off, off + 0.05, t)) - 0.45 * ss(off + 0.16, off + 0.3, t)
            };
            if h > 0.05 {
                self.bumps.push(Bump {
                    at: (key_x(key), BUMP_Y),
                    h,
                    new: t < off,
                });
            }
            if t < off {
                self.look = if key_x(key) > 10.0 { [1, 0] } else { [0, -1] };
                self.roll = if i % 2 == 0 { 3.0 } else { -3.0 } * (1.0 - ss(tk, tk + 0.25, t));
            }
        }
        if let Some(tk) = j.knock.filter(|tk| t >= *tk) {
            let push = j.push.unwrap_or(f64::MAX);
            let look = j.look.unwrap_or(f64::MAX);
            // nobody has played that one
            let h = comes(t - tk) * (1.15 - 1.05 * ss(push - 0.45, push, t));
            if h > 0.12 {
                self.bumps.push(Bump {
                    at: KNOCKS,
                    h,
                    new: true,
                });
            }
            let shoved = 1.0 - ss(push - 0.45, push, t);
            self.roll = 5.0 * comes(t - tk).min(1.0) * shoved;
            self.tilt = 3.0 * comes(t - tk).min(1.0) * shoved;
            if t >= look {
                self.eyes = Flame::Wide;
                self.look = [1, -1];
            } else {
                self.look = [1, 0];
            }
            if t > push - 0.2 {
                self.eyes = if t < push + 0.1 { Flame::Slit } else { Flame::Tall };
                self.down[UNDER] = ss(push - 0.5, push, t) * (1.0 - ss(push + 0.25, push + 0.4, t));
            }
        }
        for &(tk, midi) in &j.shivers {
            if t >= tk {
                let key = key_of(midi);
                self.down[key] = 1.0 - ss(tk + 0.16, tk + 0.24, t);
                self.tilt += 1.5 * hill(tk, tk + 0.18, t) * if midi % 2 == 0 { 1.0 } else { -1.0 };
                let h = 0.4 * hill(tk, tk + 0.24, t);
                if h > 0.05 {
                    self.bumps.push(Bump {
                        at: (key_x(key), BUMP_Y - 4.0),
                        h,
                        new: false,
                    });
                }
                self.look = [0; 2];
            }
        }
    }

    fn board(&self, c: P2) -> Board {
        Board::new((c.0 + self.roll, c.1), 150, 180)
            .tilt(self.tilt)
            .zoom(self.k)
    }

    /// The way it looks from its ball at `me` (in the ring) to the back of it: how far the strings reach.
    pub(super) const BACK: f64 = 2.3;

    /// Where the enemy's number belongs (the bump that has just come).
    pub(super) fn number_at(&self, c: P2) -> Option<P2> {
        let b = self.bumps.iter().rev().find(|b| b.new || self.bumps.len() == 1)?;
        let q = self.board(c).at(b.at);
        (b.h > 0.4).then_some((q.0, q.1 - 20.0 * b.h + 6.0))
    }

    /// Its shadow on the floor, its ball standing at `p` in the ring.
    pub(super) fn shadow(&self, arr: &mut Img<f32>, cam: &Cam, p: W2) {
        let c = px(cam, [p[0] + 1.62, p[1] + 1.62], 0.0);
        let mut b = Board::over(&[(c.0 - 80.0, c.1 - 20.0), (c.0 + 80.0, c.1 + 20.0)], 2.0);
        b.ellipse((c.0 + self.roll, c.1), 76.0 * self.k, 15.0 * self.k, [14, 8, 34]);
        b.lay_thin(arr, 0.42);
    }

    fn legs(&self, b: &mut Board) {
        for x in [-60.0, 60.0] {
            let y = 70.0;
            let mut c = b.sub();
            c.poly(
                &[(x - 7.0, y), (x + 7.0, y), (x + 4.0, y + 20.0), (x - 4.0, y + 20.0)],
                LAC[0],
            );
            c.line((x - 5.0, y + 2.0), (x - 3.0, y + 18.0), 1.6, LAC[2]);
            c.outline(INK);
            c.disc((x, y + 24.0), 4.5, BRASS[0]);
            c.disc((x - 1.0, y + 23.0), 1.8, BRASS[1]);
            c.outline(INK);
            b.stamp(&c);
        }
    }

    fn lid(&self, b: &mut Board, foe: Rgb) {
        let p = morph(&OPEN, &SHUT, self.shut.clamp(0.0, 1.0));
        let rim = if self.soot { [90, 84, 96] } else { RIM };
        let mut c = b.sub();
        c.poly(&p, if self.soot { [36, 34, 40] } else { LAC[1] });
        let mid = (
            p.iter().map(|q| q.0).sum::<f64>() / 12.0,
            p.iter().map(|q| q.1).sum::<f64>() / 12.0,
        );
        if !self.soot {
            let mut s = b.sub();
            for (l, r, col) in [(-44.0, -24.0, LAC[2]), (-14.0, -8.0, LAC[3])] {
                s.poly(
                    &[
                        (mid.0 + l - 14.0, mid.1 + 70.0),
                        (mid.0 + r - 14.0, mid.1 + 70.0),
                        (mid.0 + r + 14.0, mid.1 - 70.0),
                        (mid.0 + l + 14.0, mid.1 - 70.0),
                    ],
                    col,
                );
            }
            let mut inner = b.sub();
            let small: Vec<P2> = p.iter().map(|q| lerp2(*q, mid, 0.1)).collect();
            inner.poly(&small, INK);
            c.stamp_in(&s, &inner);
        }
        c.path(&p, 1.6, rim);
        if self.shut > 0.8 {
            // how thick the lid is: its front edge
            c.poly(&[(-77.0, -11.0), (77.0, -11.0), (77.0, -4.0), (-77.0, -4.0)], LAC[0]);
            c.line((-77.0, -11.0), (77.0, -11.0), 1.6, rim);
        }
        c.outline2(INK);
        if self.shut > 0.8 {
            for q in &self.bumps {
                bump(&mut c, *q, foe);
            }
        }
        b.stamp(&c);
    }

    /// Behind whoever goes in: the legs, the open lid, the gold and the strings.
    pub(super) fn back(&self, c: P2) -> Board {
        let mut b = self.board(c);
        self.legs(&mut b);
        if self.shut < 0.8 {
            self.lid(&mut b, WHITE);
            let mut q = b.sub();
            let mut p = SHUT[..11].to_vec();
            p.extend([(77.0, 0.0), (-77.0, 0.0)]);
            q.poly(&p, LAC[0]);
            q.outline2(INK);
            q.poly(&INSIDE, GOLD[2]);
            let small: Vec<P2> = INSIDE.iter().map(|q| lerp2(*q, (-4.0, -46.0), 0.07)).collect();
            q.poly(&small, GOLD[0]);
            q.poly(
                &[(-64.0, -22.0), (60.0, -22.0), (56.0, -40.0), (-62.0, -40.0)],
                WALNUT[0],
            );
            q.poly(
                &[(-64.0, -22.0), (60.0, -22.0), (59.0, -27.0), (-63.5, -27.0)],
                WALNUT[1],
            );
            // strings: long on the bass side, short on the treble side
            let tops = [
                -78.0, -82.0, -81.0, -76.0, -68.0, -60.0, -56.0, -53.0, -50.0, -48.0, -44.0, -40.0,
            ];
            for (i, top) in tops.into_iter().enumerate() {
                let x = -60.0 + 10.4 * i as f64;
                let col = if i % 2 == 1 { GOLD[1] } else { [255, 244, 196] };
                q.line((x, -24.0), (x * 0.97 - 1.0, top), 1.0, col);
            }
            b.stamp(&q);
        }
        b
    }

    /// Before them, and behind its own ball: the shut lid with its bumps, the case, the music desk. `foe`: the enemy's colour.
    pub(super) fn middle(&self, c: P2, foe: Rgb) -> Board {
        let mut b = self.board(c);
        if self.shut >= 0.8 {
            self.lid(&mut b, foe);
        }
        let mut q = b.sub();
        q.poly(&[(-77.0, -5.0), (77.0, -5.0), (84.0, 30.0), (-84.0, 30.0)], LAC[0]);
        q.poly(&[(-70.0, 2.0), (70.0, 2.0), (75.0, 24.0), (-75.0, 24.0)], [36, 40, 68]);
        q.line((-76.0, -3.0), (-83.0, 26.0), 1.4, RIM);
        q.line((76.0, -3.0), (83.0, 26.0), 1.4, LAC[2]);
        q.outline2(INK);
        b.stamp(&q);
        let mut q = b.sub();
        q.poly(&[(-40.0, 26.0), (-35.0, -16.0), (35.0, -16.0), (40.0, 26.0)], LAC[0]);
        q.line((-34.0, -15.0), (34.0, -15.0), 1.6, RIM);
        q.poly(&[(-30.0, 20.0), (-27.0, -10.0), (27.0, -10.0), (30.0, 20.0)], LAC[1]);
        q.outline(INK);
        b.stamp(&q);
        b
    }

    /// Before its own ball: the keys, the rail of the desk, the candles.
    pub(super) fn front(&self, c: P2, t: f64) -> Board {
        let mut b = self.board(c);
        self.keyboard(&mut b);
        let mut q = b.sub();
        q.line((-40.0, 26.0), (40.0, 26.0), 4.0, BRASS[0]);
        q.line((-40.0, 25.0), (40.0, 25.0), 1.2, BRASS[1]);
        q.outline(INK);
        b.stamp(&q);
        for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
            let p = (side * 60.0, 0.0);
            let mut c = b.sub();
            c.path(
                &[(side * 60.0, 24.0), (side * 66.0, 14.0), (side * 60.0, 3.0)],
                4.4,
                BRASS[0],
            );
            c.path(
                &[
                    (side * 60.0 - 1.0, 23.0),
                    (side * 66.0 - 1.0, 14.0),
                    (side * 60.0 - 1.0, 4.0),
                ],
                1.4,
                BRASS[1],
            );
            c.outline(INK);
            let mut d = b.sub();
            d.ellipse((p.0, p.1 + 2.0), 11.0, 4.0, BRASS[0]);
            d.line((p.0 - 7.0, p.1 + 1.0), (p.0 + 5.0, p.1 + 1.0), 1.2, BRASS[1]);
            let top = p.1 - self.wax;
            d.poly_by(
                &[(p.0 - 5.5, top), (p.0 + 5.5, top), (p.0 + 5.5, p.1), (p.0 - 5.5, p.1)],
                IV[0],
                0.0,
            );
            d.poly_by(
                &[(p.0 + 2.5, top), (p.0 + 5.5, top), (p.0 + 5.5, p.1), (p.0 + 2.5, p.1)],
                IV[1],
                0.0,
            );
            d.ellipse((p.0 - 3.5, top + 5.0), 2.0, 4.0, WHITE);
            d.outline(INK);
            c.stamp(&d);
            b.stamp(&c);
            big_flame(&mut b, (p.0, top), self.eyes, self.look[i], t + 2.0 * i as f64);
        }
        b
    }

    /// The keys that play themselves, between two cheeks of lacquer.
    fn keyboard(&self, b: &mut Board) {
        let mut c = b.sub();
        c.poly(
            &[
                (-84.0, 26.0),
                (84.0, 26.0),
                (86.0, 66.0),
                (80.0, 72.0),
                (-80.0, 72.0),
                (-86.0, 66.0),
            ],
            LAC[0],
        );
        c.line((-83.0, 27.0), (83.0, 27.0), 1.4, RIM);
        c.outline2(INK);
        let r = |c: &mut Board, x0: f64, y0: f64, x1: f64, y1: f64, col: Rgb| {
            c.poly_by(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], col, 0.0);
        };
        r(&mut c, -74.5, 31.0, 74.5, 35.0, FELT[0]);
        r(&mut c, -74.5, 35.0, 74.5, 62.0, INK);
        for i in 0..KEYS {
            let x = -73.5 + WIDE * i as f64;
            let d = 3.0 * self.down[i].clamp(0.0, 1.0);
            let lit = self.down[i] > 0.3;
            let (top, low) = if lit {
                ([120, 190, 255], BLUE[2])
            } else {
                (IV[0], IV[2])
            };
            r(&mut c, x + 0.5, 35.0, x + WIDE - 0.5, 57.0 + d, top);
            r(&mut c, x + 0.5, 57.0 + d, x + WIDE - 0.5, 61.0 + 0.4 * d, low);
        }
        for i in 0..KEYS - 1 {
            if !matches!(i % 7, 2 | 6) {
                let x = -73.5 + WIDE * (i + 1) as f64;
                r(&mut c, x - 2.2, 35.0, x + 2.2, 49.0, EB[0]);
                c.line((x - 1.0, 36.0), (x - 1.0, 46.0), 1.0, EB[1]);
            }
        }
        b.stamp(&c);
    }

    /// What the clap does to the air: three strokes on either side.
    pub(super) fn claps(&self, arr: &mut Img<f32>, c: P2) {
        let Some(since) = self.clap else { return };
        let o = 1.0 + since * 3.0;
        for side in [-1.0, 1.0] {
            for (a, b, d) in [(86.0, -4.0, -14.0), (88.0, 8.0, 8.0), (84.0, -20.0, -38.0)] {
                wedge(
                    arr,
                    (c.0 + side * a * o, c.1 - 12.0 + b),
                    (c.0 + side * (a * o + 30.0), c.1 - 12.0 + d),
                    6.0,
                );
            }
        }
    }
}

/// A hard wedge: `w` pixels wide at `a`, sharp at `b`.
pub(super) fn wedge(arr: &mut Img<f32>, a: P2, b: P2, w: f64) {
    let l = ((b.0 - a.0) * (b.0 - a.0) + (b.1 - a.1) * (b.1 - a.1)).sqrt().max(1e-6);
    let n = (-(b.1 - a.1) / l * w / 2.0, (b.0 - a.0) / l * w / 2.0);
    let mut c = Board::over(&[a, b], w + 3.0);
    c.poly(&[(a.0 + n.0, a.1 + n.1), b, (a.0 - n.0, a.1 - n.1)], WHITE);
    c.outline(INK);
    c.lay(arr);
}

/// The enemy's ball, punched up from below: a dome as wide as a ball, with gold in the cracks round its foot and an edge in
/// the enemy's colour.
fn bump(b: &mut Board, q: Bump, foe: Rgb) {
    let ((x, y), r, t) = (q.at, 23.0, 27.0 * q.h);
    if q.new {
        let mut c = b.sub();
        for (i, l) in [26.0, 17.0, 24.0, 15.0, 24.0, 26.0, 15.0, 26.0, 18.0, 24.0]
            .into_iter()
            .enumerate()
        {
            let a = dmath::TAU * (i as f64 + 0.5) / 10.0;
            let e = |q: f64, o: f64| {
                (
                    x + (22.0 + q) * dmath::cos(a + o),
                    y + (9.0 + q * 0.5) * dmath::sin(a + o),
                )
            };
            c.poly_by(
                &[
                    e(0.0, -0.14),
                    e(l * 0.5, 0.0),
                    e(l, 0.0),
                    e(l * 0.5, 0.16),
                    e(0.0, 0.14),
                ],
                GOLD[1],
                0.2,
            );
        }
        c.outline(INK);
        b.stamp(&c);
    }
    let mut d = b.sub();
    d.ellipse((x, y), r + 3.0, 10.0, INK);
    let dome = |i: i32| {
        let a = PI * f64::from(i) / 12.0;
        (x + r * dmath::cos(a), y - t * dmath::sin(a))
    };
    let mut p: Vec<P2> = (0..13).map(dome).collect();
    p.extend([
        (x - r, y),
        (x - r * 0.7, y + 6.0),
        (x, y + 8.0),
        (x + r * 0.7, y + 6.0),
        (x + r, y),
    ]);
    d.poly(&p, [82, 100, 172]);
    let mut p: Vec<P2> = (0..5).map(dome).collect();
    p.extend([
        (x + 9.0, y - t * 0.45),
        (x + 12.0, y + 7.0),
        (x + r * 0.7, y + 6.0),
        (x + r, y),
    ]);
    d.poly(&p, [50, 60, 108]);
    d.poly(
        &[
            (x - 16.0, y - t * 0.3),
            (x - 12.0, y - t * 0.66),
            (x - 4.0, y - t * 0.86),
            (x - 6.0, y - t * 0.5),
            (x - 10.0, y - t * 0.2),
        ],
        LAC[3],
    );
    for i in 0..12 {
        d.line(dome(i), dome(i + 1), 2.0, foe);
    }
    d.outline(INK);
    b.stamp(&d);
}

/// The flames of the big one: four hard layers, the wick is the pupil.
pub(super) fn big_flame(b: &mut Board, at: P2, kind: Flame, look: i32, t: f64) {
    const TALL: &[P2] = &[
        (0.0, -32.0),
        (5.0, -22.0),
        (9.0, -12.0),
        (9.0, -5.0),
        (5.0, 0.0),
        (-5.0, 0.0),
        (-9.0, -5.0),
        (-9.0, -12.0),
        (-4.0, -20.0),
    ];
    const WIDE: &[P2] = &[
        (1.0, -34.0),
        (6.0, -25.0),
        (11.0, -30.0),
        (13.0, -16.0),
        (13.0, -6.0),
        (7.0, 0.0),
        (-7.0, 0.0),
        (-13.0, -6.0),
        (-13.0, -15.0),
        (-10.0, -26.0),
        (-5.0, -22.0),
    ];
    const SLIT: &[P2] = &[
        (-11.0, -13.0),
        (-3.0, -8.0),
        (3.0, -8.0),
        (11.0, -13.0),
        (12.0, -5.0),
        (6.0, 0.0),
        (-6.0, 0.0),
        (-12.0, -5.0),
    ];
    let (p, wick) = match kind {
        Flame::Wide => (WIDE, (6.0, 9.0)),
        Flame::Slit => (SLIT, (6.0, 4.0)),
        _ => (TALL, (4.0, 10.0)),
    };
    let top = p.iter().map(|q| q.1).fold(0.0, f64::min);
    let lean = 1.6 * dmath::sin(15.0 * t) + 1.5 * f64::from(look);
    let of = |u: f64, dy: f64| -> Vec<P2> {
        p.iter()
            .map(|q| {
                let y = q.1 * u;
                (at.0 + q.0 * u + lean * (y / top) * (y / top), at.1 + y + dy)
            })
            .collect()
    };
    let mut c = b.sub();
    c.poly(&of(1.0, 0.0), [226, 84, 20]);
    c.poly(&of(0.8, -1.0), [255, 150, 34]);
    c.poly(&of(0.6, -2.0), [255, 214, 84]);
    if kind != Flame::Slit {
        c.poly(&of(0.4, -3.0), [255, 250, 214]);
    }
    let x = at.0 + if kind == Flame::Slit { 3.0 } else { 4.0 } * f64::from(look);
    let y = at.1 - 2.0;
    c.poly_by(
        &[
            (x - wick.0 / 2.0, y - wick.1),
            (x + wick.0 / 2.0, y - wick.1),
            (x + wick.0 / 2.0, y),
            (x - wick.0 / 2.0, y),
        ],
        [40, 24, 30],
        0.0,
    );
    c.outline([92, 26, 14]);
    b.stamp(&c);
}
