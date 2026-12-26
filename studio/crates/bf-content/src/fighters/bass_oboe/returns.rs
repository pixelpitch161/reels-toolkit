//! HAPPY RETURNS in the picture: a birthday cake heaves up through the canvas under the enemy, a candle on it for every
//! ten years of its age, the age itself in wax behind its head. The fighter breathes in through the bell of its bass
//! oboe, and blows them out. It is dark; the smoke of the wicks plaits into one thread. Then a spark runs back along
//! it, every wick lights at once and they are one fire that carries the enemy off into the ropes. The cake slumps and
//! sinks, and leaves a slick of icing and a burnt lane.
//!
//! The enemy, its flight and the times are the engine's (`boboe/returns.rs`, keep in sync); the cake is drawn by
//! `cake.rs`, what burns and smokes by `fire.rs`. All times are quarters of a beat from the start.

use std::sync::Arc;

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL;

use super::beard::{grown as beard_of, table};
use super::cake::{self, Cake, Glows, Lamp, PLATE, Wax, Wear, glow, in_front, inside, slick, torn};
use super::cel::{lamp, paint, set, times, under, word};
use super::clock::{self, WHOLE, hub};
use super::dust::{Dust, Heap, SAND};
use super::fire::{Blaze, Flame, Sparks, Veil, bayer, burn, puffs};
use super::kit::{P2, grown, mix, px, ring, ss, within, xz};
use super::part::{Mound, Part, Pose, Tug};
use super::vfx::{fbm3, noise3, rnd};

// the engine's (keep in sync)
const SPLAT: f64 = 4.0;
const OUT: f64 = 14.0;
const RELIGHT: f64 = 18.0;
const FIRE: f64 = 20.0;
const ROPES: f64 = 24.0;
const END: f64 = 28.0;
/// The candles light one after the other from the first time to the second, then the numerals.
const LIGHTS: [f64; 2] = [5.0, 10.5];
const SIGN: f64 = 10.9;
/// It breathes in.
const BREATH: f64 = 12.0;
/// A spark at the far end of the smoke.
const SPARK: f64 = 17.0;
/// The fire goes out, from the first time to the second; the cake slumps, and sinks; the hole closes over it.
const DIES: [f64; 2] = [22.6, 24.8];
const SLUMPS: [f64; 2] = [22.4, 25.4];
const SINKS: f64 = 25.5;
const SHUTS: [f64; 2] = [26.0, 27.2];
/// The slick spreads, lies so long, and dries.
const SLICK: [f64; 2] = [25.6, 27.4];
const LIES: f64 = 32.0;
const DRIES: f64 = 5.0;
/// A ball carries icing so far from it, and the track is gone after so many seconds.
const CARRIED: f64 = 2.4;
const TRACK: f64 = 4.0;
/// The closing clock has the instrument for so many seconds more ([`super::closing`]); it goes back into the ball.
const HANDED: f64 = 0.26;
const HOME: [f64; 2] = [24.8, 26.6];
/// How far the enemy's middle is over the canvas when it sits in the cake, less a ball's radius; how much deeper it goes
/// in as it lands; how high it is tossed.
const SEAT: f64 = 0.60;
const SINKS_IN: f64 = 0.10;
const TOSS: f64 = 1.15;
/// The bell's mouth is here when it blows, from the cake's middle, and the top of the crook so much higher.
const BELL: V3 = [-1.16, 0.06, 1.12];
const HIGHER: f64 = 0.90;
/// How dark the room gets.
const ROOM: [[f64; 2]; 10] = [
    [0.0, 1.0],
    [2.5, 0.88],
    [5.5, 0.52],
    [OUT, 0.44],
    [OUT + 0.4, 0.27],
    [RELIGHT, 0.24],
    [RELIGHT + 0.4, 0.38],
    [DIES[0], 0.50],
    [SINKS, 0.80],
    [END, 1.0],
];
/// The light of a flame on what is round it, and what it adds to any floor.
const WARM: V3 = [0.72, 0.50, 0.12];
const ORANGE: V3 = [112.0, 66.0, 14.0];
const GAIN: f64 = 1.5;
/// Smoke, dark and light; the breath; the soot of the fire.
const SMOKE: [V3; 2] = [[104.0, 98.0, 130.0], [212.0, 206.0, 232.0]];
const BREATHS: [V3; 3] = [[112.0, 116.0, 156.0], [176.0, 182.0, 214.0], [236.0, 240.0, 252.0]];
const SOOT: [V3; 3] = [[34.0, 24.0, 34.0], [58.0, 44.0, 54.0], [92.0, 74.0, 80.0]];
const INK: V3 = [24.0, 18.0, 34.0];
const CREAMY: [V3; 2] = [[255.0, 252.0, 236.0], [240.0, 214.0, 170.0]];

/// Its things in the painter pass, from the back.
const CAKE: u32 = 0;
const BLAZE: u32 = 1;
const GUEST: u32 = 2;
const FRONT: u32 = 3;
const OBOE: u32 = 4;
const AIR: u32 = 5;
const SOOTY: u32 = 6;

/// One HAPPY RETURNS.
#[derive(Clone, Debug, Default)]
struct Show {
    t0: f64,
    /// Seconds in a quarter beat, and frames a second of the recording.
    q: f64,
    fps: f64,
    cake: Cake,
    /// The candles on it, and when each lights.
    spots: Vec<[f64; 2]>,
    lights: Vec<f64>,
    years: i64,
    /// Where the fire meets the ropes, where the enemy was, and the two balls (ours first) from the start on.
    ropes: [f64; 2],
    from: [f64; 2],
    balls: Vec<[[f64; 2]; 2]>,
    /// It was cut short: when, and how many quarters later the cake begins to sink.
    cut: Option<[f64; 2]>,
    /// The fight ended in it (or just after).
    ko: Option<f64>,
    /// The enemy died in the fire, and sits where it was.
    burnt: bool,
    /// The sand that lay on the canvas when it breathed in.
    sand: Vec<Heap>,
    /// Icing the balls have carried off the slick: when, where, and how much.
    tracks: Vec<(f64, [f64; 2], f64)>,
}

/// Where in it a moment is.
#[derive(Clone, Copy, Debug)]
struct Now {
    t: f64,
    q: f64,
    /// Quarters since it was cut short.
    cut: Option<f64>,
}

impl Show {
    /// Where in it `t` is; none before it and once nothing of it is left.
    fn now(&self, t: f64) -> Option<Now> {
        let end = self.t0 + (END + LIES + DRIES) * self.q;
        if t < self.t0 || t >= end {
            return None;
        }
        let cut = self.cut.filter(|c| t >= c[0]).map(|c| (t - c[0]) / self.q);
        if cut.is_some_and(|c| c > 9.0) {
            return None;
        }
        Some(Now {
            t,
            q: (self.cut.map_or(t, |c| t.min(c[0])) - self.t0) / self.q,
            cut,
        })
    }

    /// The cake at a moment.
    fn wear(&self, n: &Now) -> Wear {
        let q = n.q;
        let up = if q < 2.2 {
            let v = 1.0 - q / 2.2;
            -1.0 + 1.12 * (1.0 - v * v * v)
        } else if q < SPLAT {
            0.12 * (1.0 - ss(2.2, 3.8, q))
        } else {
            -0.07 * dmath::sin(((q - SPLAT) / 1.2).min(1.0) * PI) - 0.62 * ss(SINKS, SINKS + 2.2, q)
        };
        let sinks = n.cut.map_or(0.0, |c| ss(0.0, 2.4, c - self.waits()));
        Wear {
            up: up - 0.62 * sinks,
            slump: 0.72 * ss(SLUMPS[0], SLUMPS[1], q).max(sinks),
            hole: ss(SPLAT, SPLAT + 0.3, q),
            bite: ss(FIRE, FIRE + 0.3, q),
        }
    }

    /// Cut short, the cake waits so many quarters before it sinks.
    fn waits(&self) -> f64 {
        self.cut.map_or(0.0, |c| c[1])
    }

    /// How far the canvas is torn open.
    fn open(&self, n: &Now) -> f64 {
        let shuts = n.cut.map_or(0.0, |c| ss(1.2, 2.6, c - self.waits()));
        table(&[[0.0, 0.55], [0.4, 1.0], [SHUTS[0], 1.0], [SHUTS[1], 0.0]], n.q) * (1.0 - shuts)
    }

    /// How dark the room is.
    fn room(&self, n: &Now) -> f64 {
        let r = table(&ROOM, n.q);
        let up = n.cut.map_or(0.0, |c| ss(0.0, 2.5, c));
        let up = self.ko.map_or(up, |ko| up.max(ss(ko, ko + 0.3, n.t)));
        r + (1.0 - r) * up
    }

    /// How high the enemy's ball is.
    fn lift(&self, n: &Now) -> f64 {
        let q = n.q;
        let w = self.wear(n);
        if q < SPLAT {
            let u = q / SPLAT;
            let toss = (SEAT - SINKS_IN) * u + TOSS * 4.0 * u * (1.0 - u);
            return toss * n.cut.map_or(1.0, |c| 1.0 - ss(0.0, 2.0, c));
        }
        let wobble = dmath::exp(-1.4 * (q - SPLAT)) * dmath::cos(4.2 * (q - SPLAT));
        let sits = (SEAT - SINKS_IN * wobble) * (1.0 - 0.62 * w.slump) + w.up;
        if let Some(c) = n.cut {
            // held no longer it drops; dead it goes down with the cake
            let falls = if self.ko.is_some() { 1.0 } else { 1.0 - ss(0.0, 2.0, c) };
            return (sits * falls).max(0.0);
        }
        if q < FIRE || self.burnt {
            return sits.max(0.0);
        }
        if q >= ROPES {
            // it may come back over what is left of the cake
            return self.over(1, n, &w);
        }
        let u = (q - FIRE) / (ROPES - FIRE);
        let u = u * (1.25 - 0.25 * u);
        SEAT * (1.0 - u * u) + 2.0 * u * (1.0 - u)
    }

    /// How high what is left of the cake is under ball `who` (0 ours).
    fn over(&self, who: usize, n: &Now, w: &Wear) -> f64 {
        let i = (((n.t - self.t0) * self.fps).round() as usize).min(self.balls.len().saturating_sub(1));
        let Some(b) = self.balls.get(i) else { return 0.0 };
        let d = [b[who][0] - self.cake.at[0], b[who][1] - self.cake.at[1]];
        self.cake.hill(dmath::hypot(d[0], d[1]), w)
    }

    /// Each flame's size and lean; the last two are the numerals'.
    fn flames(&self, n: &Now) -> Vec<(f64, P2)> {
        let q = n.q;
        let way = self.cake.way;
        let numerals = [SIGN; 2];
        let each = self.lights.iter().chain(&numerals).enumerate();
        each.map(|(i, &from)| {
            let (s, sign) = (q - from, i >= self.lights.len());
            if s < 0.0 || q >= OUT + 0.6 || n.cut.is_some_and(|c| c > 0.6) {
                return (0.0, (0.0, 0.0));
            }
            let k = i as f64;
            let mut size = if sign {
                table(&[[0.0, 0.4], [0.18, 2.0], [0.6, 0.95], [1.2, 1.15]], s)
            } else {
                table(&[[0.0, 0.35], [0.18, 1.75], [0.5, 0.80], [1.1, 1.0]], s)
            };
            let mut lean = (0.0, 0.0);
            if q >= BREATH {
                // it leans to the bell that draws it in
                let b = ss(BREATH, BREATH + 2.1, q);
                lean = (-15.5 * b * (1.0 + 0.12 * dmath::sin(17.0 * q + k)), -b);
                size *= 1.0 + 0.18 * b;
            }
            if q >= OUT {
                let u = (q - OUT - 0.12 * (i % 3) as f64) / 0.45;
                lean = (22.0 * (3.0 * u).clamp(0.0, 1.0), 3.0);
                size *= (1.1 - 1.1 * u).clamp(0.0, 1.0);
            }
            let left = n.cut.map_or(1.0, |c| 1.0 - (c / 0.6).min(1.0));
            (size * left, (way * lean.0, lean.1))
        })
        .collect()
    }

    /// How big the flames are that the wicks throw up all at once, and how far they are drawn together.
    fn crown(n: &Now) -> [f64; 2] {
        let q = n.q;
        if q < RELIGHT || n.cut.is_some() {
            return [0.0; 2];
        }
        let size = table(
            &[
                [RELIGHT, 0.2],
                [RELIGHT + 0.22, 1.0],
                [DIES[0], 1.0],
                [DIES[0] + 1.4, 0.0],
            ],
            q,
        );
        [size, ss(RELIGHT + 1.0, FIRE, q)]
    }

    /// Where the fire is on the screen over the cake's middle, and where it meets the ropes.
    fn lane(&self, cam: &Cam) -> [P2; 2] {
        let to = [self.ropes[0] - 0.30 * self.cake.way, self.cake.at[1] - 0.05];
        [(self.cake.on(0.15, 0.0), 1.25), (to, 1.0)].map(|(p, y)| px(cam, p[0], p[1], y).0)
    }

    /// How much of the fire is torn apart.
    fn dead(q: f64) -> f64 {
        ((q - DIES[0]) / (DIES[1] - DIES[0])).clamp(0.0, 1.0)
    }

    /// The one fire.
    fn blaze(&self, cam: &Cam, n: &Now) -> Option<Blaze> {
        let q = n.q;
        if !(RELIGHT + 0.9..DIES[1]).contains(&q) || n.cut.is_some() {
            return None;
        }
        let [from, to] = self.lane(cam);
        let grow = table(&[[RELIGHT + 0.9, 0.0], [FIRE - 0.05, 0.52], [FIRE + 0.9, 1.45]], q);
        Some(Blaze::new(from, to, [grow, Self::dead(q)], n.t))
    }

    /// The lights of all that burns.
    fn lamps(&self, n: &Now) -> Vec<Lamp> {
        let (q, t) = (n.q, n.t);
        let c = &self.cake;
        let up = self.wear(n).up;
        let mut out = Vec::new();
        let mut add = |p: [f64; 2], y: f64, power: f64| {
            if power > 0.01 {
                out.push(Lamp {
                    at: [p[0], p[1], y],
                    power,
                });
            }
        };
        let flicker = |k: f64| 1.0 + 0.16 * dmath::sin(31.0 * t + 2.0 * k) + 0.10 * dmath::sin(53.0 * t + k);
        let flames = self.flames(n);
        let (spots, sign) = flames.split_at(self.spots.len());
        for (i, (f, s)) in spots.iter().zip(&self.spots).enumerate() {
            add(c.on(s[0], s[1]), 1.30 + up, 0.50 * f.0 * flicker(i as f64));
        }
        for (j, f) in sign.iter().enumerate() {
            add(
                c.on(0.34 * j as f64 - 0.17, -1.16),
                1.75,
                0.50 * f.0 * flicker(20.0 + j as f64),
            );
        }
        if n.cut.is_some() || q < SPARK {
            return out;
        }
        let far = self.far();
        if q < RELIGHT {
            // the spark on its way back
            let u = ((q - SPARK) / (RELIGHT - SPARK) * 1.6).min(1.0);
            add(c.on(far - 0.4 - (far - 0.6) * u, 0.0), 1.5, 0.55 + 0.3 * u);
            return out;
        }
        let [crown, _] = Self::crown(n);
        let after = 1.0 - ss(FIRE - 0.1, FIRE + 0.5, q);
        for (i, s) in self.spots.iter().enumerate() {
            add(
                c.on(1.1 * s[0], 1.1 * s[1]),
                1.6,
                0.62 * crown * after * flicker(i as f64),
            );
        }
        let left = dmath::pow((1.0 - (q - DIES[0]) / (DIES[1] - DIES[0])).clamp(0.0, 1.0), 1.4);
        let run = ss(FIRE - 0.1, FIRE + 0.9, q);
        for k in 0..8 {
            let u = f64::from(k) / 7.0;
            if u <= 1.05 * run && run > 0.0 {
                add(
                    c.on(0.15 + (far - 0.4) * u, 0.0),
                    1.1,
                    0.62 * left * (0.75 + 0.5 * u) * flicker(f64::from(k)),
                );
            }
        }
        add(c.at, 1.9, 0.75 * left * ss(RELIGHT + 0.9, FIRE, q));
        out
    }

    /// The icing the balls carry off the slick, worked out from where they roll.
    fn track(&self) -> Vec<(f64, [f64; 2], f64)> {
        let mut out = Vec::new();
        for who in 0..2 {
            let mut left = 0.0;
            for (i, w) in self.balls.windows(2).enumerate() {
                let t = self.t0 + (i + 1) as f64 / self.fps;
                let (a, b) = (w[0][who], w[1][who]);
                let went = dmath::hypot(b[0] - a[0], b[1] - a[1]);
                let off = dmath::hypot(b[0] - self.cake.at[0], b[1] - self.cake.at[1]);
                if t < self.t0 + SLICK[1] * self.q {
                    continue;
                }
                left = if off < 0.9 { 1.0 } else { left - went / CARRIED };
                if left > 0.0 && off >= 0.8 && went > 1e-3 {
                    out.push((t, b, left));
                }
            }
        }
        out
    }

    /// How far it is from the cake's middle to the ropes.
    fn far(&self) -> f64 {
        (self.ropes[0] - self.cake.at[0]).abs()
    }

    /// How big the instrument is (0 it is in the ball).
    fn held(&self, n: &Now) -> f64 {
        if n.t < self.t0 + HANDED {
            return 0.0;
        }
        let home = 1.0 - ss(HOME[0], HOME[1], n.q);
        let gone = n.cut.map_or(1.0, |c| 1.0 - ss(0.0, 1.6, c));
        home.min(gone)
            .min(self.ko.map_or(1.0, |ko| 1.0 - ss(ko, ko + 0.16, n.t)))
    }

    /// How much breath it has in it, 0 to 1.
    fn breath(n: &Now) -> f64 {
        ss(BREATH, BREATH + 2.0, n.q) * (1.0 - ((n.q - OUT) / 0.5).clamp(0.0, 1.0))
    }

    /// The top of the crook and the mouth of the bell while the ball is at `own`.
    fn oboe(&self, own: [f64; 2], n: &Now) -> [V3; 2] {
        let q = n.q;
        let c = &self.cake;
        let mouth = c.on(BELL[0], BELL[1]);
        let to = [mouth[0] - own[0], mouth[1] - own[1]];
        let first = self.balls.first().map_or(own, |b| b[0]);
        // it comes round from where the clock had it, on the enemy
        let was = dmath::atan2(self.from[1] - first[1], self.from[0] - first[0]);
        let mut turn = dmath::atan2(to[1], to[0]) - was;
        turn -= 2.0 * PI * (turn / (2.0 * PI)).round();
        let there = ss(1.0, 4.6, q);
        let a = was + turn * there;
        let way = [dmath::cos(a), dmath::sin(a)];
        // the breath draws it to the cake, the blow throws it back; it starts back from the fire
        let kick = |at: f64, much: f64| {
            let s = q - at;
            if s > 0.0 {
                much * ss(0.0, 0.25, s) * dmath::exp(-1.6 * s)
            } else {
                0.0
            }
        };
        let back = kick(OUT, 0.42) + 0.20 * ss(RELIGHT + 0.1, RELIGHT + 0.9, q) - 0.10 * ss(BREATH, OUT, q)
            + 0.10 * ss(OUT, OUT + 0.4, q);
        let out = 1.85 + (dmath::hypot(to[0], to[1]) - 1.85) * there - back;
        let high = 0.70 + (BELL[2] - 0.70) * there;
        let slope = HIGHER * there;
        let flat = (WHOLE * WHOLE - slope * slope).sqrt();
        [
            [
                own[0] + way[0] * (out - flat),
                own[1] + way[1] * (out - flat),
                high + slope,
            ],
            [own[0] + way[0] * out, own[1] + way[1] * out, high],
        ]
    }

    /// How far each candle is out of the cake.
    fn grown(&self, n: &Now, i: usize) -> f64 {
        ((n.q - 2.6 - 0.12 * i as f64) / 0.8).clamp(0.0, 1.0)
    }

    /// Every wick on the screen, the numerals' last.
    fn wicks(&self, cam: &Cam, n: &Now) -> Vec<P2> {
        let w = self.wear(n);
        let each = self.spots.iter().enumerate();
        let mut out: Vec<P2> = each
            .map(|(i, &s)| self.cake.wick(cam, s, i, &w, self.grown(n, i)))
            .collect();
        out.extend(self.cake.sign_wicks(cam, &w, Self::sign_out(n)));
        out
    }

    /// How far the numerals are out of the cake.
    fn sign_out(n: &Now) -> f64 {
        ((n.q - SPLAT + 0.6) / 0.9).clamp(0.0, 1.0)
    }
}

/// A round lump with its ink.
fn lump(c: P2, r: f64, col: V3, fr: &mut Frame, z: f64) {
    let n = r.ceil() as i64 + 1;
    for (dx, dy) in (-n..=n).flat_map(|y| (-n..=n).map(move |x| (x, y))) {
        let d = f64::from((dx * dx + dy * dy) as i32).sqrt();
        if d < r + 1.0 {
            let c0 = if d < r { col } else { INK };
            set(fr, c.0 as i64 + dx, c.1 as i64 + dy, c0, z);
        }
    }
}

/// A burning thread through `pts`, in `ink`'s widths and colours, one over the other.
fn fuse(pts: &[P2], ink: &[(f64, V3)], fr: &mut Frame, z: f64) {
    for &(wide, col) in ink {
        let line: Vec<(P2, f64, f64)> = pts.iter().map(|&p| (p, wide, 1.0)).collect();
        let mut v = Veil::new();
        v.thread(&line);
        v.lay(col, fr, z);
    }
}

/// HAPPY RETURNS, read off the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Returns {
    k: usize,
    t_ko: f64,
    shows: Vec<Show>,
}

impl Returns {
    /// The show that is on at `t`, and where in it that is.
    fn on(&self, t: f64) -> Option<(&Show, Now)> {
        self.shows.iter().rev().find_map(|s| Some((s, s.now(t)?)))
    }
}

impl Part for Returns {
    fn read(&mut self, p: &PictureCtx, k: usize) {
        self.k = k;
        self.t_ko = p.t_ko;
        self.shows.clear();
        let fps = p.rec_fps();
        let q = p.show.grid.beat / 4.0;
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            let at = |i: usize| xz([e.f(i), e.f(i + 1)]);
            match e.kind.as_str() {
                "bor_start" => {
                    cake::ready();
                    let spots = Cake::candles(e.i(7) as usize);
                    // they light from both back corners round to the front: left, right, left
                    let n = spots.len();
                    let turn = |i: usize| if 2 * i < n { 2 * i } else { 2 * (n - 1 - i) + 1 };
                    let step = (LIGHTS[1] - LIGHTS[0]) / n as f64;
                    let last = p.sim_i(p.t_ko);
                    let frames = ((END + LIES) * q * fps) as usize;
                    let balls = (0..frames).map(|i| {
                        let j = p.sim_i(e.t + i as f64 / fps).min(last);
                        [k, 1 - k].map(|k| xz(p.run.p(j, k)))
                    });
                    self.shows.push(Show {
                        t0: e.t,
                        q,
                        fps,
                        cake: Cake::new(at(3), -(e.i(5) as f64)),
                        lights: (0..n).map(|i| LIGHTS[0] + step * turn(i) as f64).collect(),
                        spots,
                        years: e.f(6).round() as i64,
                        ropes: at(10),
                        from: at(12),
                        balls: balls.collect(),
                        ..Show::default()
                    });
                    if let Some(s) = self.shows.last_mut() {
                        s.tracks = s.track();
                    }
                }
                "bor_cake" => {
                    if let Some(s) = self.shows.last_mut() {
                        s.years = e.f(4).round() as i64;
                    }
                }
                "bor_end" if e.i(3) != 0 => {
                    if let Some(s) = self.shows.last_mut() {
                        s.cut = Some([e.t, 0.0]);
                    }
                }
                _ => {}
            }
        }
        // the fight ends in the middle of one: the fire burns out by itself, anything else goes down
        if let Some(s) = self
            .shows
            .last_mut()
            .filter(|s| s.t0 + END * s.q > p.t_ko && s.cut.is_none())
        {
            let at = (p.t_ko - s.t0) / s.q;
            s.ko = Some(p.t_ko);
            s.burnt = (FIRE - 0.1..FIRE + 0.5).contains(&at) && p.win == k;
            if at < FIRE - 0.1 {
                s.cut = Some([p.t_ko, if p.win == k { 3.5 } else { 0.5 }]);
            }
        }
    }

    fn dusted(&mut self, dust: &Arc<Dust>) {
        for s in &mut self.shows {
            s.sand = dust.heaps(s.t0 + BREATH * s.q);
        }
    }

    fn foe(&self, t: f64) -> Option<Pose> {
        let (s, n) = self.on(t)?;
        let q = n.q;
        let (sx, sy) = if q < SPLAT {
            let k = 0.12 * dmath::sin(PI * q / SPLAT);
            (1.0 - k, 1.0 + k)
        } else if q < SPLAT + 2.0 {
            let k = 0.16 * dmath::exp(-1.4 * (q - SPLAT)) * dmath::cos(4.2 * (q - SPLAT));
            (1.0 + k, 1.0 - k)
        } else if (FIRE..ROPES).contains(&q) && n.cut.is_none() {
            let k = dmath::exp(-5.0 * (q - FIRE) * s.q);
            (1.0 + 0.30 * k, 1.0 - 0.20 * k)
        } else {
            (1.0, 1.0)
        };
        Some(Pose {
            lift: s.lift(&n),
            sx,
            sy,
            ..Pose::default()
        })
    }

    fn own(&self, t: f64) -> Option<Pose> {
        let (s, n) = self.on(t)?;
        let full = Show::breath(&n);
        let blow = if n.q > OUT { dmath::exp(-2.2 * (n.q - OUT)) } else { 0.0 };
        Some(Pose {
            lift: if n.q > ROPES { s.over(0, &n, &s.wear(&n)) } else { 0.0 },
            sx: 1.0 + 0.13 * full - 0.06 * blow,
            sy: 1.0 + 0.05 * full - 0.04 * blow,
            ..Pose::default()
        })
    }

    fn foe_end(&self, _p: &PictureCtx, st: &mut BallState, t: f64) {
        if let Some((s, n)) = self.on(t) {
            st.lift = st.lift.max(s.lift(&n));
        }
    }

    fn lasts(&self, t: f64) -> bool {
        self.on(t).is_some_and(|(s, _)| s.ko.is_some())
    }

    fn beard(&self, t: f64) -> Option<Tug> {
        let (s, n) = self.on(t)?;
        let q = n.q;
        let way = s.cake.way;
        let w = s.wear(&n);
        // to the bell, away from the blow, up and off in the heat
        let wind = if n.cut.is_some() {
            [0.0; 2]
        } else if (BREATH..OUT).contains(&q) {
            [-30.0 * ss(BREATH, BREATH + 2.0, q), 3.0]
        } else if (OUT..OUT + 1.2).contains(&q) {
            [46.0, 4.0]
        } else if (RELIGHT..FIRE).contains(&q) {
            [26.0, 10.0]
        } else {
            [0.0; 2]
        };
        let across = ring(way * wind[0], 0.0);
        // its tips burn in the fire, and grow out again
        let burns = if n.cut.is_none() && q > FIRE {
            ss(FIRE + 0.4, DIES[0], q)
        } else {
            0.0
        };
        Some(Tug {
            wind: [across[0], across[1], wind[1]],
            mound: (w.up > -0.9).then(|| Mound {
                at: ring(s.cake.at[0], s.cake.at[1]),
                high: s.cake.hill(0.0, &w),
                top: 0.72,
                foot: 1.50,
            }),
            burnt: 0.34 * burns * (1.0 - ss(DIES[1], DIES[1] + LIES, q)),
            alight: if burns > 0.0 {
                1.2 * (1.0 - ss(DIES[1], END, q))
            } else {
                0.0
            },
            ..Tug::default()
        })
    }

    fn out(&self, t: f64) -> bool {
        t < self.t_ko && self.on(t).is_some_and(|(s, n)| s.held(&n) > 0.02)
    }

    fn room(&self, t: f64) -> f64 {
        self.on(t).map_or(1.0, |(s, n)| s.room(&n))
    }

    fn lamps(&self, t: f64) -> Vec<(V3, V3, f64)> {
        let Some((s, n)) = self.on(t) else {
            return Vec::new();
        };
        // the candles are one light, the fire three
        let all = s.lamps(&n);
        let near = |lo: f64, hi: f64| {
            let some: Vec<&Lamp> = all
                .iter()
                .filter(|l| (lo..hi).contains(&(s.cake.way * (l.at[0] - s.cake.at[0]))))
                .collect();
            let power: f64 = some.iter().map(|l| l.power).sum();
            let mid = |i: usize| some.iter().map(|l| l.at[i] * l.power).sum::<f64>() / power.max(1e-9);
            (power > 0.02).then(|| {
                let k = 0.42 * power / (1.0 + 0.16 * power);
                ([mid(0), mid(1), mid(2) + 0.3], [1.10 * k, 0.72 * k, 0.32 * k], 1.3)
            })
        };
        [near(-2.0, 1.2), near(1.2, 2.4), near(2.4, 9.0)]
            .into_iter()
            .flatten()
            .collect()
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bor_start" => Some(0.5),
            "bor_cake" => Some(0.9),
            "bor_fire" => Some(1.6),
            _ => None,
        }
    }

    fn paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        let Some((s, n)) = self.on(c.t) else { return };
        let lamps = s.lamps(&n);
        let open = s.open(&n);
        let wet = [ss(SLICK[0], SLICK[1], n.q), ss(END + LIES, END + LIES + DRIES, n.q)];
        let burnt = if n.cut.is_none() {
            ss(FIRE + 0.6, FIRE + 2.6, n.q) * (1.0 - wet[1])
        } else {
            0.0
        };
        let ember = (1.0 - (n.q - DIES[0]) / 9.0).clamp(0.0, 1.0);
        let far = s.far();
        // on a near-black floor the light is only its own orange, and the burnt lane is ash
        let black = p.dark_floor();
        let orange = ORANGE.map(|c| c * (1.0 + 0.7 * black));
        let char_ = mix([26.0, 16.0, 22.0], [74.0, 62.0, 66.0], black);
        let glows = (!lamps.is_empty()).then(|| Glows::new(&lamps));
        for (j, v) in col.iter_mut().enumerate() {
            let q = xz([c.sxp[j], c.szp[j]]);
            let d = [s.cake.way * (q[0] - s.cake.at[0]), q[1] - s.cake.at[1]];
            if glows.is_none() && d[1].abs() >= 2.2 {
                continue;
            }
            let at = (c.xs[j] as i64, c.ys[j] as i64);
            let was = *v;
            let warm = glows.as_ref().map_or(0.0, |g| {
                (GAIN * g.at(q) * 9.0 + 0.8 * (bayer(at.0, at.1) + 0.5)).floor() / 9.0
            });
            // the lane the fire went down, its rim still alight
            if burnt > 0.0 {
                let al = (d[0] - 1.25) / (far - 1.55);
                if (-0.06..1.02).contains(&al) && d[1].abs() < 1.1 {
                    let wide = (0.20 + 0.42 * al.clamp(0.0, 1.0)) * burnt;
                    // (where no noise can make it burnt it is not asked)
                    let e = 1.0 - d[1].abs() / wide - (7.0 * (0.10 - al)).clamp(0.0, 2.0);
                    let e = if e > -0.65 {
                        e + 1.3 * (fbm3(2.4 * q[0] + 9.0, 3.0 * q[1] + 4.0, 2.0) - 0.5)
                    } else {
                        e
                    };
                    let glows = || noise3(6.0 * q[0], 6.0 * q[1], 5.0 * c.t) > 0.30;
                    if e > 0.18 {
                        let k = 0.72 * burnt;
                        *v = mix(*v, char_, k);
                    } else if e > 0.06 && ember > 0.0 && glows() {
                        *v = mix(*v, mix([90.0, 30.0, 20.0], [255.0, 130.0, 36.0], ember), 0.75);
                    } else if e > 0.0 {
                        *v = v.map(|c| 0.72 * c);
                    }
                }
            }
            if d[0].abs() < 2.2 && d[1].abs() < 2.2 {
                let light = (0.3 * ic[j][0] + 0.5 * ic[j][1] + 0.2 * ic[j][2] + 0.8 * warm).min(1.1);
                // the cake's own shadow, the flaps it stands in, and what is left of it
                let shade = dmath::hypot(d[0] * s.cake.way - 0.16, d[1] - 0.14);
                if open > 0.5 && shade < PLATE + 0.12 {
                    *v = v.map(|c| 0.66 * c);
                }
                *v = torn(d[0], d[1], open, *v, light);
                let deep = inside(d[0], d[1], wet);
                if deep > -0.03 {
                    *v = slick(d, deep, light, at);
                } else if open < 0.02 && deep > -0.2 && inside(d[0] - 0.05, d[1] - 0.06, wet) > -0.03 {
                    *v = v.map(|c| 0.7 * c);
                }
            }
            if warm > 0.0 {
                let own: V3 = std::array::from_fn(|i| was[i] / ic[j][i].max(0.05));
                *v = std::array::from_fn(|i| v[i] + warm * (own[i] * WARM[i] + orange[i]));
            }
        }
    }

    fn floor(&self, _p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let Some((s, n)) = self.on(f.t) else { return };
        for (i, &(t, at, much)) in s.tracks.iter().enumerate() {
            let old = (n.t - t) / TRACK;
            if n.cut.is_some() || !(0.0..1.0).contains(&old) {
                continue;
            }
            let c = px(f.cam, at[0], at[1], 0.0).0;
            for (dx, dy) in (-1..=1).flat_map(|y| (-2..=2).map(move |x| (x, y))) {
                let (x, y) = (c.0 as i64 + dx, c.1 as i64 + dy);
                // streaky, and thinner the further it went and the older it is
                if noise3(0.35 * x as f64, 0.35 * y as f64, 6.0) < 0.75 * much * (1.0 - old) {
                    let col = if i % 7 == 0 { [92.0, 112.0, 200.0] } else { CREAMY[1] };
                    let light = lamp(f, [at[0], at[1], 0.0]);
                    paint(arr, x, y, times(col, light));
                }
            }
        }
    }

    fn items(&self, _p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, u32)> {
        let Some((s, n)) = self.on(f.t) else {
            return Vec::new();
        };
        let deep = |k: usize| {
            let (st, c) = (&f.fs[k], xz(f.fs[k].p));
            px(f.cam, c[0], c[1], R_BALL + st.lift).1 - st.air_bias
        };
        let (own, foe) = (deep(self.k), deep(1 - self.k));
        let mut out = Vec::new();
        let sunk = n.q > SINKS + 2.4 || n.cut.is_some_and(|c| c > s.waits() + 2.6);
        let cake = own.max(foe) + 0.05;
        if !sunk {
            out.push((cake, CAKE));
            // with its guest gone the front candles are only the cake's
            out.push((
                if n.q < FIRE + 0.8 || s.burnt {
                    foe - 0.01
                } else {
                    cake - 0.01
                },
                FRONT,
            ));
        }
        if (RELIGHT + 0.9..DIES[1]).contains(&n.q) && n.cut.is_none() {
            out.push((foe + 0.008, BLAZE));
        }
        if (RELIGHT + 0.9..END + 7.0).contains(&n.q) && n.cut.is_none() {
            out.push((foe + 0.009, SOOTY));
        }
        if n.q >= SPLAT && (n.q < DIES[1] || s.burnt) {
            out.push((foe - 0.004, GUEST));
        }
        if s.held(&n) > 0.02 {
            out.push((own - 0.03, OBOE));
        }
        if n.q < END + 2.0 {
            out.push((own.min(foe) - 1.0, AIR));
        }
        out
    }

    fn draw(&self, _p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, which: u32) {
        let Some((s, n)) = self.on(f.t) else { return };
        let z = {
            // (as deep as the thing is sorted)
            let c = s.cake.at;
            px(f.cam, c[0], c[1], 0.6).1
        };
        match which {
            CAKE => s.draw_cake(f, &n, fr, z),
            FRONT => s.draw_candles(f, &n, true, fr, z),
            BLAZE => {
                if let Some(b) = s.blaze(f.cam, &n) {
                    for (x, y) in b.cells() {
                        burn(fr, x, y, b.heat(x as f64 + 0.5, y as f64 + 0.5), z);
                    }
                }
            }
            GUEST => s.draw_guest(f, &n, &f.fs[1 - self.k], fr, z),
            OBOE => {
                let own = xz(f.fs[self.k].p);
                let at = [own[0], own[1], R_BALL + f.fs[self.k].lift];
                if f.t < self.t_ko {
                    within(fr, clock::room(f.cam, [at]), |arr| {
                        hub(arr, f.cam, own, at[2], -PI / 2.0)
                    });
                }
                let [crook, bell] = s.oboe(own, &n);
                let c = px(f.cam, own[0], own[1], R_BALL).0;
                let warm = 0.35 * glow(&s.lamps(&n), bell[0], bell[1]).min(1.0);
                let light = (0.34 + 0.66 * s.room(&n) + warm).min(1.0);
                let win = clock::room(f.cam, [crook, bell]);
                within(fr, win, |arr| {
                    grown(arr, win, c, s.held(&n), |a| {
                        clock::oboe_in(a, f.cam, crook, bell, s.cake.way, light);
                    });
                });
            }
            SOOTY => s.soot(f.cam, &n, fr, z),
            _ => s.draw_air(f, &n, xz(f.fs[self.k].p), fr, z),
        }
    }

    fn over(&self, _p: &PictureCtx, f: &FrameCtx<'_>, _fr: &mut Frame, arr: &mut Img<f32>, _depth: &mut Img<f32>) {
        let Some((s, n)) = self.on(f.t) else { return };
        if n.cut.is_some() {
            return;
        }
        let mut say = |from: f64, to: f64, what: &str, at: P2, big: i64| {
            if (from..to).contains(&n.q) {
                // it comes big and shrinks to its size
                let sc = if n.q - from < 0.6 { big + 1 } else { big };
                let gone = ss(to - 0.8, to, n.q);
                let mut put = |x: i64, y: i64, c: V3| {
                    if rnd(88, (y * 640 + x) as u64) >= gone {
                        paint(arr, x, y, c);
                    }
                };
                word(&mut put, what, at, sc, CREAMY);
            }
        };
        let c = s.cake.on(1.65, 1.35);
        say(SPLAT, SPLAT + 3.4, "SPLAT", px(f.cam, c[0], c[1], 0.0).0, 3);
        let c = s.cake.on(0.0, -1.16);
        let at = px(f.cam, c[0], c[1], 1.0).0;
        say(SIGN, OUT, &format!("AGE {}", s.years), (at.0, at.1 - 52.0), 2);
    }
}

impl Show {
    /// The cake, and what stands on it behind its guest.
    fn draw_cake(&self, f: &FrameCtx<'_>, n: &Now, fr: &mut Frame, z: f64) {
        let c = self.cake.at;
        // the arena's light as a tint only: how bright it is, the room says
        let l = lamp(f, [c[0], c[1], 0.6]);
        let most = l.iter().copied().fold(1e-6, f64::max);
        let tint = l.map(|v| 0.6 + 0.4 * v / most);
        let w = self.wear(n);
        self.cake.draw(f.cam, &w, self.room(n), &self.lamps(n), tint, fr, z);
        self.draw_candles(f, n, false, fr, z);
    }

    /// The candles in front of its guest, or those behind it and the numerals; then their flames.
    fn draw_candles(&self, f: &FrameCtx<'_>, n: &Now, front: bool, fr: &mut Frame, z: f64) {
        let w = self.wear(n);
        if w.up < -0.95 {
            return;
        }
        let flames = self.flames(n);
        let burning: f64 = flames.iter().map(|f| f.0).sum();
        let [crown, drawn] = Self::crown(n);
        let light = self.room(n) + 0.72 * (burning / 3.0).min(1.0).max(crown);
        let glow = if n.q > OUT + 0.4 && crown <= 0.0 {
            (1.0 - (n.q - OUT) / 6.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let wax = |i: usize, out: f64| Wax {
            out,
            light: light.min(1.12),
            lit: flames[i].0 > 0.0 || crown > 0.0,
            glow,
        };
        let mut some: Vec<usize> = (0..self.spots.len())
            .filter(|&i| in_front(self.spots[i]) == front)
            .collect();
        some.sort_by(|&a, &b| self.spots[a][1].total_cmp(&self.spots[b][1]));
        for &i in &some {
            let out = self.grown(n, i);
            if out > 0.0 {
                self.cake.candle(f.cam, self.spots[i], i, &w, &wax(i, out), fr, z);
            }
        }
        if !front {
            let out = Self::sign_out(n);
            if out > 0.0 {
                some.extend([flames.len() - 2, flames.len() - 1]);
                let look = wax(flames.len() - 1, out);
                self.cake.numerals(f.cam, self.years, &w, &look, fr, z);
            }
        }
        let wicks = self.wicks(f.cam, n);
        let mid = px(f.cam, self.cake.at[0], self.cake.at[1], 1.25).0;
        for i in some {
            let (at, k) = (wicks[i], i as f64);
            if crown > 0.0 {
                // three candles high; then they lean to the middle and close over it
                let big = 2.55 + 0.45 * dmath::sin(2.7 * k + 40.0 * f.t);
                let sway = 9.0 * dmath::sin(1.7 * k + 9.0 * f.t) * (1.0 - drawn);
                Flame {
                    at,
                    size: big * (1.0 - 0.30 * drawn) * crown,
                    lean: ((mid.0 - at.0) * 0.62 * drawn + sway, (mid.1 - at.1) * 0.30 * drawn),
                    seed: k,
                }
                .draw(1.6 * f.t, fr, z);
            } else {
                Flame {
                    at,
                    size: flames[i].0,
                    lean: flames[i].1,
                    seed: k,
                }
                .draw(f.t, fr, z);
            }
            // each spits as it lights
            let since = (n.q - self.lights.get(i).copied().unwrap_or(SIGN)) * self.q;
            let spit = Sparks {
                seed: 40 + i as u64,
                n: 7,
                life: 0.18,
                fall: 210.0,
            };
            if (0.0..0.4).contains(&since) {
                let start = |g: [f64; 3]| (at, (100.0 * g[0] - 50.0, -95.0 + 75.0 * g[1]));
                spit.draw(since + 0.03, start, fr, z);
            }
        }
    }

    /// The smoke over the fire, and after it.
    fn soot(&self, cam: &Cam, n: &Now, fr: &mut Frame, z: f64) {
        let [a, b] = self.lane(cam);
        let lumps: Vec<(P2, f64)> = (0..26)
            .filter_map(|i| {
                let g = |j: u64| rnd(4, i * 8 + j);
                let u = g(0);
                let s = (n.q - RELIGHT - 0.5 - 1.6 * u - 2.5 * g(1)) * self.q;
                let r = (5.0 + 17.0 * s + 4.0 * g(2)) * (1.25 - s).clamp(0.0, 1.0);
                let x = a.0 + (b.0 - a.0) * u + self.cake.way * s * (40.0 + 30.0 * g(3));
                let y = a.1 + (b.1 - a.1) * u - 12.0 - 62.0 * s - 6.0 * g(4);
                (s > 0.0 && r > 2.0).then_some(((x, y), r))
            })
            .collect();
        puffs(&lumps, SOOT, 1.0 - Self::dead(n.q), fr, z);
    }

    /// The cream its guest sits in; then, in the fire, the enemy as a dark shape with a burning edge and flames before
    /// it.
    fn draw_guest(&self, f: &FrameCtx<'_>, n: &Now, st: &BallState, fr: &mut Frame, z: f64) {
        let c = xz(st.p);
        let (s, _) = px(f.cam, c[0], c[1], R_BALL + st.lift);
        let r = px(f.cam, c[0] + R_BALL, c[1], R_BALL + st.lift).0.0 - s.0;
        if n.q < FIRE || self.burnt {
            let long = beard_of(self.years as f64);
            let gap = if long > 0.1 {
                9.0 * (long / 0.7).clamp(0.5, 1.4)
            } else {
                0.0
            };
            let light = (self.room(n) + 0.9 * glow(&self.lamps(n), c[0], c[1] + 0.5).min(0.8)).min(1.1);
            let w = self.wear(n);
            if w.up > -0.5 && w.slump < 0.4 && n.cut.is_none_or(|_| self.ko.is_some()) {
                self.cake.collar((s, r), n.q - SPLAT, gap, light, fr, z);
            }
        }
        let Some(b) = self.blaze(f.cam, n) else { return };
        let hot = table(&[[FIRE - 0.3, 0.0], [FIRE, 1.0], [DIES[0], 1.0], [DIES[1], 0.0]], n.q);
        let (sx, sy) = (st.sx.unwrap_or(1.0), st.sy.unwrap_or(1.0));
        let mid = (s.0, s.1 + r * (1.0 - sy));
        let edge = (r * sx + 5.0, r * sy + 5.0);
        let far = 12.0;
        let (x0, y0) = ((mid.0 - edge.0 - far) as i64, (mid.1 - edge.1 - far) as i64);
        let (x1, y1) = ((mid.0 + edge.0 + far) as i64, (mid.1 + edge.1 + far) as i64);
        for (x, y) in (y0..=y1).flat_map(|y| (x0..=x1).map(move |x| (x, y))) {
            let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
            let d = ((px - mid.0) / edge.0, (py - mid.1) / edge.1);
            let r2 = d.0 * d.0 + d.1 * d.1;
            if r2 <= 1.0 && hot > 0.0 {
                let was = under(fr, x, y);
                // the rim that looks at the cake is white hot
                let near =
                    (-1.5 * self.cake.way * d.0 + 0.1 + 0.5 * noise3(0.3 * px, 0.3 * py, 20.0 * f.t)).clamp(0.0, 1.0);
                let c = if r2 > 0.80 {
                    mix(was, [255.0, 214.0, 120.0], near * hot)
                } else {
                    was.map(|v| v * (1.0 - 0.36 * hot))
                };
                set(fr, x, y, c, z);
            }
            if b.runs() && r2 < 1.7 {
                // licks that pass in front of it
                let lick = fbm3(0.055 * px * self.cake.way - 16.0 * f.t, 0.17 * py, 6.0 * f.t + 4.0);
                if lick > 0.57 || (py > mid.1 + 15.0 && lick > 0.46) {
                    let heat = b.heat(px, py);
                    if heat > 0.0 {
                        burn(fr, x, y, 0.62 * heat + 0.10, z);
                    }
                }
            }
        }
    }

    /// What is in the air before everything: cream and crumbs, the breath, the smoke and the spark on it, embers.
    fn draw_air(&self, f: &FrameCtx<'_>, n: &Now, own: [f64; 2], fr: &mut Frame, z: f64) {
        let q = n.q;
        let way = self.cake.way;
        let at = |p: [f64; 2], y: f64| px(f.cam, p[0], p[1], y).0;
        let top = at(self.cake.at, 0.82);
        let splat = (q - SPLAT + n.cut.unwrap_or(0.0)) * self.q;
        if q >= SPLAT && splat < 0.27 {
            // cream flies up all round it
            for i in 0..22 {
                let g = |j: u64| rnd(2, i * 8 + j);
                let (a, v) = (2.0 * PI * g(0), 60.0 + 90.0 * g(1));
                let x = top.0 + dmath::cos(a) * (26.0 + 0.75 * v * splat);
                let y = top.1 + dmath::sin(a) * (17.0 + 0.5 * v * splat) - (90.0 + 80.0 * g(2)) * splat
                    + 260.0 * splat * splat;
                let col = if i % 4 == 0 {
                    [60.0, 78.0, 170.0]
                } else {
                    [250.0, 238.0, 212.0]
                };
                lump((x, y), 1.0 + 2.0 * g(3), col, fr, z);
            }
        }
        if n.cut.is_some() {
            return;
        }
        let [crook, bell] = self.oboe(own, n);
        let mouth = at([bell[0], bell[1]], bell[2]);
        let from = at([crook[0], crook[1]], crook[2]);
        let long = dmath::hypot(mouth.0 - from.0, mouth.1 - from.1).max(1.0);
        let blows = ((mouth.0 - from.0) / long, (mouth.1 - from.1) / long);
        if (BREATH..OUT).contains(&q) {
            self.breathe_in(f.cam, n, mouth, fr, z);
        }
        if (OUT - 0.05..OUT + 1.6).contains(&q) {
            // one hard white puff
            let u = (q - OUT + 0.05) / 1.65;
            let lumps: Vec<(P2, f64)> = (0..24)
                .filter_map(|i| {
                    let g = |j: u64| rnd(9, i * 4 + j);
                    let v = g(0);
                    let out = 8.0 + (20.0 + 125.0 * v) * (1.7 * u + 0.10).min(1.0);
                    let side = (g(1) - 0.5) * (6.0 + 34.0 * v) * (1.7 * u + 0.1).min(1.0);
                    let r = (4.0 + 8.0 * v) * dmath::pow(1.0 - u, 0.7);
                    let c = (
                        mouth.0 + blows.0 * out - blows.1 * side,
                        mouth.1 + blows.1 * out * 0.5 + blows.0.abs() * side,
                    );
                    (r > 1.2).then_some((c, r))
                })
                .collect();
            puffs(&lumps, BREATHS, 0.0, fr, z);
        }
        if (OUT + 0.4..RELIGHT + 0.1).contains(&q) {
            self.smoke(f.cam, n, fr, z);
        }
        if q > FIRE {
            // embers all along the fire
            let (a, b) = (at(self.cake.on(0.15, 0.0), 1.25), at(self.ropes, 1.0));
            let start = |g: [f64; 3]| {
                let p = (a.0 + (b.0 - a.0) * g[0], a.1 + (b.1 - a.1) * g[0] + 16.0 * g[1] - 8.0);
                (p, (way * (40.0 + 210.0 * g[2]), -120.0 + 166.0 * g[1]))
            };
            let all = Sparks {
                seed: 5,
                n: 80,
                life: 1.0,
                fall: 70.0,
            };
            all.draw((q - FIRE) * self.q + 0.05, start, fr, z);
        }
        if (FIRE..FIRE + 3.4).contains(&q) {
            // crumb and cream fly out behind the enemy
            let s = (q - FIRE) * self.q;
            for i in 0..20 {
                let g = |j: u64| rnd(12, i * 8 + j);
                let (a, v) = (2.5 * g(0) - 1.25, 90.0 + 240.0 * g(1));
                let x = top.0 + way * (14.0 + dmath::cos(a) * (16.0 + v * s * (1.0 - 0.7 * s)));
                let y = top.1 + 10.0 + dmath::sin(a) * (16.0 + 0.55 * v * s) - 46.0 * s + 330.0 * s * s;
                let col = [[214.0, 156.0, 96.0], [255.0, 240.0, 212.0], [122.0, 68.0, 52.0]][(i % 3) as usize];
                lump((x, y), 0.8 + 1.6 * g(2), col, fr, z);
            }
        }
    }

    /// The breath in: dust and light run to the bell, with some of the sand off the canvas.
    fn breathe_in(&self, cam: &Cam, n: &Now, mouth: P2, fr: &mut Frame, z: f64) {
        let u = (n.q - BREATH) / (OUT - BREATH);
        let mut streak = |p: P2, u: f64, col: V3| {
            // faster the nearer it is
            let k = (1.0 - u) * (1.0 - u).sqrt();
            let d = (p.0 - mouth.0, p.1 - mouth.1);
            let (x, y) = (mouth.0 + d.0 * k, mouth.1 + d.1 * k);
            let long = dmath::hypot(d.0, d.1).max(1.0);
            for j in 0..(3.0 + 7.0 * u) as i64 {
                let j = j as f64;
                set(fr, (x + d.0 / long * j) as i64, (y + d.1 / long * j) as i64, col, z);
            }
        };
        for i in 0..64 {
            // out of the air over the cake and round it
            let g = |j: u64| rnd(8, i * 4 + j);
            let p = self.cake.on(3.6 * g(0) - 1.0, 3.4 * g(1) - 1.7);
            let go = 1.5 * u - 0.75 * g(2);
            if (0.0..1.0).contains(&go) {
                let col = if i % 3 == 0 { SMOKE[1] } else { [255.0, 236.0, 196.0] };
                streak(px(cam, p[0], p[1], 0.6 + 1.2 * g(3)).0, go, col);
            }
        }
        let near = |h: &&Heap| (h.at[0] - self.cake.at[0]).abs() < 3.2;
        for (k, h) in self.sand.iter().filter(near).enumerate() {
            for i in 0..(h.grains / 4).clamp(3, 9) as u64 {
                let g = |j: u64| rnd(90 + k as u64, i * 4 + j);
                let p = [h.at[0] + h.r * (2.0 * g(0) - 1.0), h.at[1] + h.r * (2.0 * g(1) - 1.0)];
                let go = 1.35 * u - 0.45 * g(2);
                if (0.0..1.0).contains(&go) {
                    streak(px(cam, p[0], p[1], 0.05).0, go, SAND[(i % 2) as usize]);
                }
            }
        }
    }

    /// The smoke of the wicks: every thread leans over the enemy and they plait into one, which is the fuse the spark
    /// runs back along.
    fn smoke(&self, cam: &Cam, n: &Now, fr: &mut Frame, z: f64) {
        const ROPE: usize = 18;
        const THREAD: usize = 30;
        let (q, t, way) = (n.q, n.t, self.cake.way);
        let u = ((q - OUT - 0.30) / 2.0).clamp(0.0, 1.0);
        let spark = ((q - SPARK) / (RELIGHT - SPARK)).clamp(0.0, 1.0);
        let at = |x: f64, y: f64| {
            let p = self.cake.on(x, -0.10);
            px(cam, p[0], p[1], y).0
        };
        let (knot, end) = (at(2.05, 1.75), at(self.far() - 0.45, 1.55));
        let rope: Vec<P2> = (0..ROPE)
            .map(|i| {
                let v = i as f64 / (ROPE - 1) as f64;
                (
                    knot.0 + (end.0 - knot.0) * v,
                    knot.1 + (end.1 - knot.1) * v + 2.6 * dmath::sin(7.0 * v - 7.0 * t),
                )
            })
            .collect();
        let (mut dark, mut light) = (Veil::new(), Veil::new());
        let far = (ROPE as f64 * (2.0 * u - 1.0).clamp(0.0, 1.0)) as usize;
        let strand = |to: usize, shift: f64, wide: [f64; 2], thick: f64| -> Vec<(P2, f64, f64)> {
            (0..to)
                .map(|i| {
                    let v = i as f64 / (ROPE - 1) as f64;
                    let p = (rope[i].0, rope[i].1 + shift);
                    (p, wide[0] - wide[1] * v, thick * (1.0 - 0.45 * v))
                })
                .collect()
        };
        dark.thread(&strand(far, 0.0, [7.0, 2.5], 0.60));
        light.thread(&strand(far, -1.5, [3.0, 1.0], 0.80));
        let threads: Vec<Vec<P2>> = self
            .wicks(cam, n)
            .into_iter()
            .enumerate()
            .map(|(i, w)| {
                let k = i as f64;
                let (c1, c2) = (
                    (w.0 + 3.0 * way, w.1 - 16.0 - ((i * 5) % 7) as f64),
                    (knot.0 - 46.0 * way, knot.1 - 9.0 + 2.2 * ((i * 3) % 7) as f64),
                );
                (0..THREAD)
                    .map(|j| {
                        let v = j as f64 / (THREAD - 1) as f64;
                        let o = 1.0 - v;
                        let b = [o * o * o, 3.0 * v * o * o, 3.0 * v * v * o, v * v * v];
                        let x = b[0] * w.0 + b[1] * c1.0 + b[2] * c2.0 + b[3] * knot.0;
                        let y = b[0] * w.1 + b[1] * c1.1 + b[2] * c2.1 + b[3] * knot.1;
                        (
                            x + 2.0 * v * dmath::sin(9.0 * v + k - 5.0 * t),
                            y + 2.8 * dmath::sin(3.1 * v) * dmath::cos(10.0 * v + 2.0 * k - 6.0 * t),
                        )
                    })
                    .collect()
            })
            .collect();
        let so_far = 3 + (27.0 * (1.6 * u).min(1.0)) as usize;
        for p in &threads {
            let v = |j: usize| j as f64 / (THREAD - 1) as f64;
            let below = |j: usize| {
                let wide = table(&[[0.0, 1.5], [0.3, 3.0], [1.0, 4.0]], v(j));
                (
                    (p[j].0, p[j].1 + 1.0),
                    wide,
                    table(&[[0.1, 0.60], [0.8, 0.45], [1.0, 0.30]], v(j)),
                )
            };
            let above = |j: usize| {
                let wide = table(&[[0.0, 1.0], [0.3, 1.4], [1.0, 2.0]], v(j));
                (
                    p[j],
                    wide,
                    table(&[[0.0, 0.95], [0.1, 0.85], [0.8, 0.62], [1.0, 0.45]], v(j)),
                )
            };
            dark.thread(&(0..so_far).map(below).collect::<Vec<_>>());
            light.thread(&(0..so_far).map(above).collect::<Vec<_>>());
        }
        dark.lay(SMOKE[0], fr, z);
        light.lay(SMOKE[1], fr, z);
        // the fire runs back along the rope, then down every thread to its wick
        if spark <= 0.0 {
            return;
        }
        let down = ((spark - 0.35) / 0.65).clamp(0.0, 1.0);
        if spark < 0.6 {
            let j = ((1.0 - (spark / 0.38).min(1.0)) * (ROPE - 1) as f64) as usize;
            fuse(&rope[j..], &[(6.0, [212.0, 60.0, 22.0])], fr, z);
            fuse(&rope[j..(j + 9).min(ROPE)], &[(3.0, [255.0, 170.0, 50.0])], fr, z);
            head(rope[j], 3.5, fr, z);
        }
        if down > 0.0 {
            for p in &threads {
                let j = ((1.0 - down) * (THREAD - 1) as f64) as usize;
                fuse(&p[j..(j + 12).min(THREAD)], &[(4.0, [226.0, 84.0, 26.0])], fr, z);
                fuse(&p[j..(j + 9).min(THREAD)], &[(2.0, [255.0, 190.0, 70.0])], fr, z);
                head(p[j], 2.5, fr, z);
            }
        }
    }
}

/// The spark at the head of a fuse.
fn head(c: P2, r: f64, fr: &mut Frame, z: f64) {
    let n = r.ceil() as i64;
    for (dx, dy) in (-n..=n).flat_map(|y| (-n..=n).map(move |x| (x, y))) {
        let d = f64::from((dx * dx + dy * dy) as i32).sqrt();
        if d < r {
            let col = if d < 0.6 * r {
                [255.0, 254.0, 236.0]
            } else {
                [255.0, 196.0, 70.0]
            };
            set(fr, c.0 as i64 + dx, c.1 as i64 + dy, col, z);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A show at 10 s on a beat of .4 s, its fire going right (`way` 1) or left (-1); the enemy flies to the ropes and
    /// rolls back over the cake.
    fn show(way: f64) -> Show {
        let cake = Cake::new([-0.3 * way, 0.2], way);
        let own = [cake.at[0] - 2.65 * way, cake.at[1] - 0.5];
        let spots = Cake::candles(6);
        Show {
            t0: 10.0,
            q: 0.1,
            fps: 120.0,
            lights: (0..6).map(|i| LIGHTS[0] + f64::from(i)).collect(),
            spots,
            years: 57,
            ropes: [4.0 * way, 0.2],
            from: [0.4 * way, 0.9],
            balls: (0..700)
                .map(|i| {
                    let u = (f64::from(i) / 12.0 - FIRE).max(0.0) / (ROPES - FIRE);
                    let out = 3.4 * if u < 1.0 { u } else { (1.5 - 0.5 * u).max(-0.8) };
                    [own, cake.on(out, 0.0)]
                })
                .collect(),
            cake,
            ..Show::default()
        }
    }

    fn at(s: &Show, q: f64) -> Now {
        s.now(s.t0 + q * s.q).unwrap()
    }

    /// Nothing jumps: the enemy's height, the cake, the room, from one 240th of a second to the next.
    #[test]
    fn nothing_jumps() {
        let mut dead = show(1.0);
        (dead.ko, dead.burnt) = (Some(12.0), true);
        let mut cut = show(1.0);
        cut.cut = Some([11.1, 0.0]);
        for s in [show(1.0), show(-1.0), dead, cut] {
            let mut last: Option<[f64; 4]> = None;
            for i in 0..1000 {
                let Some(n) = s.now(s.t0 + f64::from(i) / 240.0) else {
                    break;
                };
                let w = s.wear(&n);
                let now = [s.lift(&n), w.up, w.slump, s.room(&n)];
                if let Some(was) = last {
                    let step = [0, 1, 2, 3]
                        .map(|j| (now[j] - was[j]).abs())
                        .into_iter()
                        .fold(0.0, f64::max);
                    assert!(step < 0.09, "{step} at {}: {was:?} {now:?}", n.q);
                }
                last = Some(now);
            }
            assert!(last.is_some_and(|l| l[0] < 0.05 && l[3] > 0.99), "{last:?}");
        }
    }

    /// The enemy sits in the top tier, and is carried off through the air.
    #[test]
    fn it_sits_on_the_cake() {
        let s = show(1.0);
        for q in [7.0, 12.0, 19.0] {
            assert!((s.lift(&at(&s, q)) - SEAT).abs() < 0.02);
        }
        assert!(s.lift(&at(&s, 2.0)) > 1.2 && s.lift(&at(&s, 21.5)) > 0.7);
    }

    /// The candles burn from their turn on until they are blown out, lean to the bell, and are one crown at the end.
    #[test]
    fn the_candles_have_their_turn() {
        for way in [1.0, -1.0] {
            let s = show(way);
            let lit = |q: f64| s.flames(&at(&s, q)).iter().filter(|f| f.0 > 0.0).count();
            assert_eq!([4.0, 7.5, 11.5, 13.9, 15.0].map(lit), [0, 3, 8, 8, 0]);
            assert!(s.flames(&at(&s, 13.9)).iter().all(|f| f.1.0 * way < -8.0));
            assert_eq!(
                [Show::crown(&at(&s, 17.0))[0], Show::crown(&at(&s, 19.0))[0]],
                [0.0, 1.0]
            );
            assert!(s.lamps(&at(&s, 15.0)).is_empty() && s.lamps(&at(&s, 21.0)).len() > 8);
        }
    }

    /// The bell's mouth ends up at the cake on our side of it, the instrument at its true length, whichever side.
    #[test]
    fn the_bell_is_at_the_cake() {
        for way in [1.0, -1.0] {
            let s = show(way);
            let n = at(&s, 11.0);
            let [crook, bell] = s.oboe(s.balls[0][0], &n);
            let d: f64 = (0..3).map(|i| (crook[i] - bell[i]) * (crook[i] - bell[i])).sum();
            assert!((d.sqrt() - WHOLE).abs() < 1e-9);
            assert!(((bell[0] - s.cake.at[0]) * way - BELL[0]).abs() < 0.05);
            assert!((s.held(&n), s.held(&at(&s, 27.0))) == (1.0, 0.0));
        }
    }

    /// A ball that rolls through the slick leaves a track that runs dry.
    #[test]
    fn a_ball_carries_icing_away() {
        let mut s = show(1.0);
        for (i, b) in s.balls.iter_mut().enumerate() {
            // over the slick and on to the right, from quarter 30 on
            b[0] = [s.cake.at[0] - 1.5 + 0.02 * (i as f64 - 360.0).max(0.0), 0.2];
            b[1] = [3.0, 0.0];
        }
        let track = s.track();
        assert!(!track.is_empty());
        assert!(track.windows(2).all(|w| w[1].2 <= w[0].2 + 1e-9 || w[0].2 == 1.0));
        assert!(track.iter().all(|q| q.1[0] - s.cake.at[0] < 0.9 + CARRIED + 0.05));
    }
}
