//! THE LAST GRAIN (`bf_sim::brain::boboe::grain`) in the picture. Old Saturn's hands (`hands.rs`) bring an hourglass
//! (`hourglass.rs`) in over the ropes in two halves and close it round the enemy; the fight's dust rises into it as
//! gold and pours on the enemy's head; the hands turn it over, and the enemy is the cork in its neck. The whole
//! instrument comes down on the glass like an axe: TINK, 0. A finger taps the lid, one grain falls, the glass cracks and
//! breaks, and its sand stays on the canvas (`dunes.rs`).
//!
//! Every time is in quarters of a beat from the start ([`Shot::q`]), the engine's own. Points are `[x, z]`: across the
//! screen and down it toward the camera.

use std::sync::Arc;

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::config::BAYER;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;

use super::age::Age;
use super::beard::table;
use super::cel::{paint, quad, word};
use super::clock::{self, hub};
use super::dunes::{self, Dunes};
use super::dust::{self, Dust};
use super::hands::{self, Hand};
use super::hourglass::{
    self, BURST, CRACK, END, FALL, FINGER, FREE, Glass, HIGH, Half, Lies, MEET, POUR, RAISE, SAND, TAP, TINK, TO_LID,
    TURN, apart, lifted, line, star, turned,
};
use super::kit::{P2, Win, mix, px, ring, ss, within, xz};
use super::part::{Part, Pose, Tug};
use super::vfx::{noise3, rnd};

/// Seconds the hour hand still whirls when the special starts on a clean clap: the instrument is the clock's until then
/// (`closing.rs`).
const WHIRL: f64 = 0.26;
/// How dark the room is.
const ROOM: [[f64; 2]; 9] = [
    [0.0, 1.0],
    [3.0, 0.46],
    [TINK, 0.46],
    [TINK + 1.0, 0.34],
    [FALL[1], 0.34],
    [BURST, 0.40],
    [BURST + 0.8, 0.90],
    [END + 2.0, 0.90],
    [END + 6.0, 1.0],
];
/// How full the bulb is that the sand rises into, and the one it runs into.
const FROM: [[f64; 2]; 5] = [[0.0, 0.0], [1.4, 0.04], [3.9, 0.58], [POUR[0], 0.58], [POUR[1], 0.0]];
const INTO: [[f64; 2]; 2] = [[POUR[0], 0.0], [POUR[1], 0.56]];
/// How steep the heap's sides are.
const SLOPE: [[f64; 2]; 5] = [
    [TURN[0], 0.42],
    [TURN[0] + 1.5, 0.05],
    [TURN[1], 0.05],
    [TURN[1] + 2.0, 0.30],
    [BURST, 0.30],
];
/// The raised finger.
const RAISED: [[f64; 2]; 5] = [[FINGER, 0.0], [21.9, 0.86], [22.6, 1.0], [23.65, 1.0], [TAP, 0.0]];
/// How far the hands are open once the glass is gone (1 closed), and how high they start up.
const STARTLED: [[f64; 2]; 4] = [[0.0, 1.0], [0.4, 0.12], [1.5, 0.22], [2.4, 1.0]];
/// The hands hold it a little outside the lids' middles, this high.
const GRIP: f64 = 0.26;
const HANDS: f64 = 0.95;
/// Quarters the hands take the halves off in when the move is broken off.
const GOES: f64 = 6.0;
/// How many grains rise.
const RISING: usize = 460;
/// The instrument: how far its two ends are from the ball's middle, and its bearing as it is carried (the thin end
/// away from the glass, up the screen).
const CROOK: f64 = 1.53;
const BELL: f64 = 1.85;
const CARRIED: [f64; 2] = [0.55, -0.835];
/// The blow: the instrument's angle over the canvas in degrees (past 90 it is over the ball, away from the glass). It
/// goes up, draws back, comes down on the glass, bites, springs off, and sinks slowly, ashamed.
const AXE: [[f64; 2]; 10] = [
    [18.6, 116.0],
    [19.2, 120.0],
    [19.5, 128.0],
    [19.62, 126.0],
    [19.82, 74.0],
    [TINK, -4.0],
    [TINK + 0.55, -4.0],
    [TINK + 1.0, 38.0],
    [TINK + 2.0, 26.0],
    [FALL[1], 9.0],
];
/// How long the enemy keeps the sand in its beard, in quarters.
const SANDY: [[f64; 2]; 4] = [[5.0, 0.0], [9.0, 0.9], [BURST + 20.0, 0.9], [BURST + 80.0, 0.0]];

const WHITE: V3 = [255.0, 255.0, 255.0];
const STEEL: [V3; 2] = [[250.0, 252.0, 255.0], [178.0, 200.0, 240.0]];
const WARM: V3 = [255.0, 190.0, 96.0];

/// A grain of the fight's dust on its way up into the glass: where it lay (and how high), when it goes and when it is
/// there, in quarters, and its number.
#[derive(Clone, Copy, Debug)]
struct Riser {
    from: V3,
    goes: f64,
    there: f64,
    n: u64,
}

/// One use of it.
#[derive(Clone, Debug)]
struct Shot {
    t0: f64,
    quarter: f64,
    /// The side of the glass the fighter stands on: -1 left, 1 right.
    side: f64,
    /// Where the instrument points as the clock's hands leave it to us, if they have just clapped shut.
    clapped: Option<f64>,
    /// Where the enemy was taken.
    foe: [f64; 2],
    /// The quarter it was broken off at (or endless).
    broken: f64,
    /// When the pieces move on after the burst: the enemy is let go, or the bell has rung.
    free: f64,
    /// How far the sand's surface leans and the sleeves trail, every [`SWAY`] quarters.
    sways: Vec<[f64; 2]>,
    rising: Vec<Riser>,
    dunes: Dunes,
}

/// The step of [`Shot::sways`].
const SWAY: f64 = 0.05;

/// How far the sand's surface leans and the sleeves trail behind as the glass is turned to `side`, in radians.
fn sways(side: f64, quarter: f64) -> Vec<[f64; 2]> {
    let (mut tilt, mut lag, mut speed) = (0.0f64, 0.0, 0.0);
    let dt = SWAY * quarter;
    (0..(BURST / SWAY) as usize)
        .map(|i| {
            let q = i as f64 * SWAY;
            let by = side * (turned(q + SWAY) - turned(q)) * PI / 180.0;
            let still = by.abs() < 0.5 * dt;
            tilt = (tilt + by).clamp(-0.60, 0.60) * dmath::exp(-dt / if still { 0.30 } else { 9.0 });
            speed += (-60.0 * lag - 7.0 * speed) * dt - 2.2 * by;
            lag += speed * dt;
            [tilt, lag]
        })
        .collect()
}

/// `a` to `b` on the short way round, `k` of it.
fn swing(a: f64, b: f64, k: f64) -> f64 {
    a + ((b - a + PI).rem_euclid(2.0 * PI) - PI) * k
}

/// The way `a` turned toward `b`, `k` of it.
fn lean(a: V3, b: V3, k: f64) -> V3 {
    let v = mix(a, b, k);
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    v.map(|c| c / l)
}

impl Shot {
    /// The quarter it is at `t`.
    fn q(&self, t: f64) -> f64 {
        (t - self.t0) / self.quarter
    }

    fn t(&self, q: f64) -> f64 {
        self.t0 + q * self.quarter
    }

    /// Whether the hands are on the picture at quarter `q`, and whether the glass is.
    fn hands_on(&self, q: f64) -> bool {
        q >= 0.0 && q < (BURST + 6.0).min(self.broken + GOES)
    }

    fn whole(&self, q: f64) -> bool {
        self.hands_on(q) && (q < BURST || self.broken < BURST)
    }

    /// How far each half is from its place, along the glass and up: coming in, taken off again, or only the lids after
    /// the burst.
    fn off(&self, q: f64) -> (f64, f64) {
        if q > self.broken {
            let u = q - self.broken;
            let (far, up) = apart(self.broken);
            return (
                far + 11.0 * dmath::pow(u / GOES, 1.8),
                up + lifted(self.broken) + 1.3 * ss(0.0, 2.0, u),
            );
        }
        if q < BURST {
            let (far, up) = apart(q);
            return (far, up + lifted(q));
        }
        // startled, a moment's stare, then away
        let u = q - BURST;
        let away = ((u - 1.3) / 4.4).max(0.0);
        (
            0.30 * ss(0.0, 0.4, u) + 11.0 * dmath::pow(away, 1.9),
            0.45 * ss(0.0, 0.4, u) + 1.0 * ss(1.2, 3.4, u),
        )
    }

    /// The two halves at quarter `q`, the first upper one first.
    fn halves(&self, q: f64) -> [Half; 2] {
        let (far, lift) = self.off(q);
        let a = self.side * turned(q.min(self.broken)) * PI / 180.0;
        let turn = [dmath::sin(a), dmath::cos(a)];
        [-far, far].map(|r| Half {
            at: [-r * turn[0], r * turn[1]],
            lift,
            turn,
        })
    }

    fn sway(&self, q: f64) -> [f64; 2] {
        let i = (q.min(self.broken).max(0.0) / SWAY) as usize;
        self.sways.get(i).copied().unwrap_or([0.0; 2])
    }

    /// How far the neck bulges round the enemy.
    fn bulge(q: f64) -> f64 {
        0.10 * table(&[[TURN[1], 0.0], [TURN[1] + 0.5, 1.0], [FALL[1], 1.0], [BURST, 1.8]], q)
    }

    /// Seconds after the burst for all that flies: it hangs in the air, almost still, until the enemy is let go.
    fn debris(&self, t: f64) -> f64 {
        let u = t - self.t(BURST);
        let (start, slow) = (0.05, 0.10);
        let held = self.free - self.t(BURST);
        if u < start {
            u
        } else {
            start + slow * (u.min(held) - start) + (u - held).max(0.0)
        }
    }

    /// The way the instrument points (its thin end, `[x, z, up]`) at quarter `q`, and the size it has.
    fn axe(&self, q: f64) -> (V3, f64) {
        let carried = dmath::atan2(CARRIED[1], self.side * CARRIED[0]);
        let flat = |a: f64| [dmath::cos(a), dmath::sin(a), 0.0];
        let out = WHIRL / self.quarter;
        let end = (END - 0.4).min(self.broken + 2.0);
        let size = match self.clapped {
            Some(_) => 1.0,
            None => ss(0.0, 1.0, q),
        } * (1.0 - ss(end - 1.0, end, q));
        let carry = flat(match self.clapped {
            Some(a) => swing(a, carried, ss(out, out + 2.6, q)),
            None => carried,
        });
        let q = q.min(self.broken);
        if q < RAISE {
            return (carry, size);
        }
        let mut a = table(&AXE, q);
        let since = q - TINK;
        if since > 0.0 {
            // it rings in the hands
            a += 5.0 * dmath::exp(-0.8 * since) * dmath::sin(9.0 * since);
        }
        let a = a * PI / 180.0;
        let up = [-self.side * dmath::cos(a), 0.02, dmath::sin(a)];
        let way = lean(carry, up, ss(RAISE, AXE[0][0], q));
        (lean(way, carry, ss(BURST + 1.0, END - 1.0, q)), size)
    }

    /// The instrument is over its ball, not behind it.
    fn swung(q: f64) -> bool {
        (RAISE + 0.7..END - 2.2).contains(&q)
    }

    /// Whether the instrument is out at quarter `q`.
    fn out(&self, q: f64) -> bool {
        q >= 0.0 && q < (END - 0.4).min(self.broken + 2.0)
    }

    /// What it does to the fighter's own ball: a step's bounce is the walk's; here it ducks under the glass, winds up
    /// and strikes, starts at the tap and at the burst.
    fn own(&self, q: f64) -> Option<Pose> {
        if q > self.broken {
            return None;
        }
        let hit = |at: f64, k: f64, fast: f64| {
            let u = q - at;
            if u < 0.0 {
                0.0
            } else {
                k * dmath::exp(-fast * u) * dmath::cos(3.0 * u)
            }
        };
        let sy = 1.0 - 0.10 * ss(11.5, 13.0, q) * (1.0 - ss(14.4, 15.6, q)) + 0.10 * ss(RAISE, 18.4, q)
            - 0.10 * ss(18.4, 19.3, q)
            - 0.10 * ss(19.3, 19.5, q)
            + 0.24 * ss(19.55, 19.9, q)
            - 0.14 * ss(19.9, 20.0, q)
            - hit(TINK, 0.14, 0.9)
            + hit(TAP, 0.05, 1.2)
            - hit(BURST, 0.22, 0.7);
        ((sy - 1.0).abs() > 0.004).then(|| Pose {
            sx: 2.0 - sy,
            sy,
            lift: 0.16 * ss(19.5, 19.8, q) * (1.0 - ss(19.85, 20.0, q)),
            ..Pose::default()
        })
    }

    /// ... and to the enemy.
    fn foe(&self, q: f64) -> Option<Pose> {
        if q < 1.8 || q > self.broken || q > FREE + 4.0 {
            return None;
        }
        let bias = if q < BURST { 3.0 } else { 0.0 };
        let (mut sx, mut sy) = (1.0, 1.0);
        if q > TURN[1] - 0.8 {
            // squeezed into the neck, it swings to rest; as the glass gives it swells
            let u = q - TURN[1];
            let k = ss(-0.8, 0.0, u);
            let w = if u > 0.0 {
                dmath::exp(-1.1 * u) * dmath::cos(4.4 * u)
            } else {
                1.0
            };
            let gives = ss(CRACK, BURST, q);
            let shivers = 0.02 * gives * dmath::sin(11.0 * q);
            sx = 1.0 - k * (0.06 + 0.05 * w - 0.06 * gives) + shivers;
            sy = 1.0 + k * (0.05 + 0.06 * w - 0.03 * gives) - shivers;
        }
        if q >= BURST {
            // blown up, then long on its way out
            let u = q - FREE;
            let k = if u < 0.0 { -0.14 } else { 0.24 * dmath::exp(-0.8 * u) };
            (sx, sy) = (1.0 - k, 1.0 + k);
        }
        Some(Pose {
            lift: if q < BURST { lifted(q) } else { 0.0 },
            sx,
            sy,
            bias,
            hidden: false,
        })
    }

    /// The hand at end `h` of the glass.
    fn hand(&self, h: usize, q: f64, t: f64, room: f64) -> Hand {
        let half = self.halves(q)[h];
        let out = if h == 0 { -1.0 } else { 1.0 };
        let a = dmath::atan2(half.turn[0], half.turn[1]);
        // after the turn the second hand is the upper one: it has the finger
        let raised = if h == 1 && q < self.broken {
            table(&RAISED, q)
        } else {
            0.0
        };
        Hand {
            at: half.point(out * (TO_LID + GRIP), 0.0),
            high: HANDS + half.lift,
            point: if h == 0 { a } else { a + PI },
            mirror: self.side * out,
            closed: if q < BURST { 1.0 } else { table(&STARTLED, q - BURST) },
            raised,
            lag: self.sway(q)[1],
            dim: (room + 0.5).min(1.0),
            shadow: ((3.0 + 6.0 * half.lift) as i64, (7.0 + 17.0 * half.lift) as i64),
            t,
        }
    }

    /// Draws the hands and the lids they hold.
    fn hold(&self, f: &FrameCtx<'_>, q: f64, room: f64, arr: &mut Img<f32>) {
        let halves = self.halves(q);
        let hands = [0, 1].map(|h| self.hand(h, q, f.t, room));
        for h in [0, 1] {
            let at = halves[h].point(if h == 0 { -TO_LID } else { TO_LID }, 0.0);
            hands::lid(arr, f.cam, at, hands[h].point, halves[h].lift, (room + 0.45).min(1.0));
        }
        // the lower one first
        let first = usize::from(halves[1].turn[1] > 0.0);
        for h in [first, 1 - first] {
            hands::draw(arr, f.cam, &hands[h]);
        }
    }

    /// The dust that rises into the glass: the fight's own, as many grains as there is room for, and the rest from the
    /// enemy's rim.
    fn rise(&self, dust: &Dust) -> Vec<Riser> {
        let lay = dust.taken(self.t0);
        let step = (lay.len() as f64 / RISING as f64).max(1.0);
        let there = |goes: f64, n: u64| (1.7 + 0.62 * goes + 0.5 * rnd(221, n)).clamp(goes + 1.0, 4.4);
        let mut out: Vec<Riser> = (0..)
            .map(|i| (i as f64 * step) as usize)
            .map_while(|i| lay.get(i))
            .enumerate()
            .map(|(n, &(at, gone))| {
                let (n, goes) = (n as u64, self.q(gone));
                Riser {
                    from: [at[0], at[1], 0.03],
                    goes,
                    there: there(goes, n),
                    n,
                }
            })
            .collect();
        for n in out.len()..RISING {
            let n = n as u64;
            let (a, goes) = (2.0 * PI * rnd(222, n), 2.4 * rnd(223, n));
            out.push(Riser {
                from: [
                    self.foe[0] + 0.55 * dmath::cos(a),
                    self.foe[1] + 0.5 * dmath::sin(a),
                    HIGH,
                ],
                goes,
                there: there(goes, n),
                n,
            });
        }
        out
    }
}

/// THE LAST GRAIN, read off the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Grain {
    k: usize,
    shots: Vec<Shot>,
    /// When the fight is decided, whether our ball is gone then, and when the video goes home.
    t_ko: f64,
    lost: bool,
    home: [f64; 2],
}

/// The items' numbers.
const CARRY: u32 = 0;
const BACK: u32 = 1;
const FRONT: u32 = 2;
const AFTER: u32 = 3;

impl Grain {
    /// The last one that has started by `t`, and its quarter.
    fn last(&self, t: f64) -> Option<(&Shot, f64)> {
        let s = self.shots.iter().rev().find(|s| s.t0 <= t)?;
        Some((s, s.q(t)))
    }

    /// Whether the instrument is on the picture in our hands: the ball is there, and the clock has let go of it.
    fn shows(&self, s: &Shot, q: f64, f: &FrameCtx<'_>) -> bool {
        let there = !self.lost || (f.fs[self.k].vis && f.t < self.t_ko);
        s.out(q) && there && (s.clapped.is_none() || f.t - s.t0 >= WHIRL)
    }

    /// How much of the dunes is left at `t`: they go with the video.
    fn left(&self, t: f64) -> f64 {
        1.0 - ss(self.home[0], self.home[0] + 0.7 * (self.home[1] - self.home[0]), t)
    }
}

/// Draws the instrument from the middle `c` of its ball, pointing `way`, `size` big, its crook curling to `side`.
fn oboe(arr: &mut Img<f32>, f: &FrameCtx<'_>, c: V3, (way, size): (V3, f64), side: f64, room: f64) {
    if size < 0.05 {
        return;
    }
    let [crook, bell] = reach(c, (way, size));
    clock::oboe_in(arr, f.cam, crook, bell, side, (room + 0.42).min(1.0));
}

/// The two ends of the instrument, its middle at `c`, that points `way` and is `size` of its length.
fn reach(c: V3, (way, size): (V3, f64)) -> [V3; 2] {
    [-CROOK, BELL].map(|r| std::array::from_fn(|i| c[i] + r * size * way[i]))
}

/// The sand in the bulbs and what runs between them, over the enemy at `foe` on the screen.
fn sand(s: &Shot, glass: &mut Glass<'_>, q: f64, t: f64, foe: (P2, [f64; 2]), arr: &mut Img<f32>) {
    let now = q.min(s.broken);
    let runs = (POUR[0]..POUR[1]).contains(&now);
    let from = Lies {
        full: table(&FROM, now),
        slope: 0.10,
        dip: 0.34 * ss(POUR[0], POUR[0] + 1.5, now),
        tilt: 0.0,
        runs: if runs { 0.6 } else { 0.0 },
        crown: None,
    };
    glass.sand(arr, 0, &from, t);
    // set down, it slops to and fro
    let u = now - TURN[1];
    let slops = if u > 0.0 {
        0.10 * dmath::exp(-0.7 * u) * dmath::sin(3.6 * u)
    } else {
        0.0
    };
    let tilt = s.sway(q)[0] + s.side * slops;
    let into = Lies {
        full: table(&INTO, now),
        slope: table(&SLOPE, now),
        dip: 0.0,
        tilt,
        runs: if tilt.abs() > 0.40 {
            1.0
        } else if runs {
            0.6
        } else {
            0.0
        },
        crown: (now > TURN[1] - 1.4).then_some(foe),
    };
    glass.sand(arr, 1, &into, t);
    if !(POUR[0]..POUR[1] + 0.2).contains(&now) || now < q {
        return;
    }
    // the stream, and how it breaks on the enemy's head
    let top = glass.at(-0.55, 0.0);
    let head = foe.0.1 - foe.1[1];
    let k = table(
        &[
            [POUR[0], 0.0],
            [POUR[0] + 0.4, 1.0],
            [POUR[1] - 0.5, 1.0],
            [POUR[1] + 0.2, 0.0],
        ],
        q,
    );
    let foot = top.1 + (head - top.1) * ((q - POUR[0]) / 0.5).min(1.0);
    for y in top.1 as i64..foot as i64 {
        let wob = 2.0 * noise3(y as f64 * 0.16 - t * 40.0, 3.0, 2.0) - 1.0;
        for dx in -5..=5i64 {
            if (dx as f64 - wob).abs() < 4.2 * k {
                let x = top.0 as i64 + dx;
                let g = noise3(x as f64 * 0.9, y as f64 * 0.35 - t * 60.0, 1.0);
                paint(
                    arr,
                    x,
                    y,
                    SAND[if g > 0.62 {
                        5
                    } else if g > 0.34 {
                        4
                    } else {
                        3
                    }],
                );
            }
        }
    }
    if q < POUR[0] + 0.5 {
        return;
    }
    let frame = (t * 30.0).floor() as u64;
    for i in 0..56u64 {
        let r = |j: u64| rnd(224, frame * 4096 + i * 8 + j);
        let (a, v) = (-0.14 - 2.86 * r(0), (2.0 + 22.0 * r(1)) * k);
        let x = top.0 + dmath::cos(a) * v * 1.35;
        let y = head + 2.0 + dmath::sin(a) * v * 0.55 + (v / 9.0) * (v / 9.0);
        let (x, y) = (x.floor() as i64, y.floor() as i64);
        let col = SAND[3 + (i % 3) as usize];
        paint(arr, x, y, col);
        if i % 4 == 0 {
            paint(arr, x + 1, y, col);
            paint(arr, x, y + 1, col);
        }
    }
}

/// The dust on its way up into the glass.
fn rising(s: &Shot, f: &FrameCtx<'_>, q: f64, arr: &mut Img<f32>) {
    let up = s.halves(q)[0];
    for g in &s.rising {
        let u = (q - g.goes) / (g.there - g.goes);
        if !(0.0..1.0).contains(&u) {
            continue;
        }
        let r = |j: u64| rnd(225, g.n * 8 + j);
        // in a wide bow, up and round, into the open neck
        let to = up.point(-0.05 - 0.9 * ss(0.75, 1.0, u), 0.55 * (r(0) + r(1) - 1.0));
        let v = u * u * (3.0 - 2.0 * u);
        let bow = dmath::sin(PI * u);
        let d = [to[0] - g.from[0], to[1] - g.from[1]];
        let at = [
            g.from[0] + d[0] * v - 0.30 * bow * d[1],
            g.from[1] + d[1] * v + 0.30 * bow * d[0],
        ];
        let high = g.from[2] + (HIGH + up.lift - g.from[2]) * v + bow * (0.5 + 0.9 * r(2));
        let c = px(f.cam, at[0], at[1], high).0;
        let gold = ss(0.05, 0.6, u);
        let col = mix(dust::SAND[(g.n % 2) as usize], SAND[3 + (g.n % 3) as usize], gold);
        let (x, y) = (c.0.floor() as i64, c.1.floor() as i64);
        paint(arr, x, y, col);
        if g.n % 3 == 0 {
            for (dx, dy) in [(1, 0), (0, 1), (1, 1)] {
                paint(arr, x + dx, y + dy, col);
            }
        } else {
            paint(arr, x - 1, y, col);
        }
    }
}

/// Bits that fly off a point `c` on the screen and fall, `u` seconds after: `n` of them, `fast` pixels a second.
fn bits(arr: &mut Img<f32>, c: P2, u: f64, (n, fast, life): (u64, f64, f64), cols: &[V3], seed: u64) {
    for i in 0..n {
        let r = |j: u64| rnd(226 + seed, i * 8 + j);
        if u < 0.0 || u > life * (0.5 + 0.5 * r(0)) {
            continue;
        }
        let (a, v) = (2.0 * PI * r(1), fast * (0.35 + 0.65 * r(2)));
        let x = c.0 + dmath::cos(a) * v * u;
        let y = c.1 + (0.8 * dmath::sin(a) - 0.35) * v * u + 260.0 * u * u;
        let col = cols[i as usize % cols.len()];
        let (x, y) = (x.floor() as i64, y.floor() as i64);
        paint(arr, x, y, col);
        if i % 3 == 0 {
            paint(arr, x + 1, y, col);
            paint(arr, x, y + 1, col);
        }
    }
}

/// The one grain: it waits under the lid, lets go, falls and lands; and the glass that cracks round it.
fn marks(s: &Shot, f: &FrameCtx<'_>, glass: &Glass<'_>, q: f64, arr: &mut Img<f32>) {
    let since = |at: f64| (q - at) * s.quarter;
    if (0.0..0.4).contains(&since(MEET)) {
        // the halves ring together, and the cord goes round
        for (i, b) in [-0.47, 0.47].into_iter().enumerate() {
            let c = glass.at(0.0, b);
            let u = since(MEET);
            if u < 0.10 {
                star(arr, c, 9.0 * (1.0 - u / 0.12), WHITE);
            }
            bits(arr, c, u, (14, 150.0, 0.32), &[SAND[5], SAND[4], STEEL[1]], i as u64);
        }
    }
    if (0.0..0.6).contains(&since(TURN[1])) {
        // the cord snaps
        for (i, b) in [-0.5, 0.5].into_iter().enumerate() {
            let c = glass.at(0.0, b);
            bits(
                arr,
                c,
                since(TURN[1]),
                (20, 190.0, 0.5),
                &[SAND[4], SAND[3], SAND[2]],
                2 + i as u64,
            );
        }
    }
    let blow = since(TINK);
    if (0.0..0.35).contains(&blow) {
        let c = glass.at(0.0, 0.56 * -s.side);
        if blow < 0.14 {
            star(arr, c, (15.0 * (1.0 - blow / 0.16)).round(), WHITE);
        }
        bits(arr, c, blow, (18, 210.0, 0.32), &STEEL, 4);
    }
    if (0.0..0.16).contains(&since(TAP)) {
        // four short lines round the finger's tip
        let tip = s.hand(1, q, f.t, 1.0).tip(f.cam);
        let u = since(TAP) / 0.16;
        for a in [-0.5, 0.25, 2.9, 3.65] {
            let way = (dmath::cos(a), dmath::sin(a));
            let at = |r: f64| (tip.0 + way.0 * r, tip.1 + 0.8 * way.1 * r);
            line(arr, at(9.0 + 5.0 * u), at(13.0 + 7.0 * u), 0, WHITE);
        }
    }
    // the grain
    let hangs = glass.at(2.66, 0.50 * s.side);
    if q > FINGER && q < FALL[1] + 0.5 {
        let u = ((q - FALL[0]) / (FALL[1] - FALL[0])).clamp(0.0, 1.0);
        let lands = glass.surface(hangs.0, hangs.1).unwrap_or(hangs.1 + 40.0) - 1.0;
        let c = (
            hangs.0 + 1.2 * dmath::sin(7.0 * u),
            hangs.1 + (lands - hangs.1) * dmath::pow(u, 1.35),
        );
        if q > FALL[0] {
            for (r, k) in [(13.0, 0.10), (8.0, 0.14), (4.6, 0.26)] {
                disc(arr, c, r, k);
            }
            for j in 1..7 {
                let y = c.1 - 3.0 * f64::from(j);
                if y > hangs.1 {
                    let col = mix([60.0, 40.0, 60.0], SAND[4], 0.75 - 0.11 * f64::from(j));
                    line(arr, (c.0, y), (c.0, y + 1.0), 0, col);
                }
            }
        }
        let (x, y) = (c.0.floor() as i64, c.1.floor() as i64);
        for (dx, dy) in (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))) {
            let core = dx == 0 || dy == 0;
            paint(arr, x + dx, y + dy, if core { [255.0, 255.0, 248.0] } else { SAND[4] });
        }
        if q > FALL[1] {
            let v = 1.0 + 2.0 * (q - FALL[1]);
            for (way, j) in [-1.0, 1.0]
                .into_iter()
                .flat_map(|w| (0..4).map(move |j| (w, f64::from(j))))
            {
                let at = (c.0 + way * (3.0 + 2.4 * j) * v, c.1 - 3.0 + 0.4 * j);
                paint(arr, at.0.floor() as i64, at.1.floor() as i64, SAND[5]);
            }
        }
    }
    if q > CRACK {
        let u = (q - CRACK) / (BURST - CRACK);
        glass.cracks(arr, 1.05 * dmath::pow(u, 1.7));
    }
}

/// What the blow sounds like, and what it does: nothing, big and white, that drops off at the tap.
fn words(s: &Shot, f: &FrameCtx<'_>, q: f64, arr: &mut Img<f32>) {
    let c = px(f.cam, 0.0, 0.0, HIGH).0;
    let mut put = |x: i64, y: i64, col: V3| paint(arr, x, y, col);
    if (TINK..TINK + 1.6).contains(&q) {
        let sc = if q < TINK + 0.6 { 3 } else { 2 };
        word(&mut put, "TINK", (c.0 + 74.0 * s.side, c.1 - 45.0), sc, STEEL);
    }
    if (TINK + 0.3..TAP + 1.0).contains(&q) {
        let falls = (q - TAP).max(0.0);
        let sc = if q < TINK + 0.8 { 5 } else { 4 - (3.0 * falls) as i64 };
        let y = c.1 - 8.0 - 4.0 * ss(0.3, 1.3, q - TINK) + 30.0 * falls * falls;
        word(&mut put, "0", (c.0 - 64.0 * s.side, y), sc, [WHITE, STEEL[1]]);
    }
}

/// A flat disc of warm light over what is there.
fn disc(arr: &mut Img<f32>, c: P2, r: f64, k: f64) {
    let n = r.ceil() as i64;
    let (x, y) = (c.0.floor() as i64, c.1.floor() as i64);
    for (dx, dy) in (-n..=n).flat_map(|dy| (-n..=n).map(move |dx| (dx, dy))) {
        let on = (dx * dx + dy * dy) as f64 <= r * r;
        if on && (0..arr.w as i64).contains(&(x + dx)) && (0..arr.h as i64).contains(&(y + dy)) {
            let p = arr.px_mut((x + dx) as usize, (y + dy) as usize);
            for (v, c) in p.iter_mut().zip(WARM) {
                *v = (*v + (c * k) as f32).min(255.0);
            }
        }
    }
}

/// The way the axe has just come: three hard bands from where it was, the brightest at the edge that cuts.
fn smear(s: &Shot, f: &FrameCtx<'_>, c: V3, q: f64, arr: &mut Img<f32>) {
    if !(19.66..TINK + 0.25).contains(&q) {
        return;
    }
    let from = (q - 0.34).max(19.6);
    let n = 10;
    let at = |i: i32, r: f64| {
        let w = s.axe(from + (q.min(TINK) - from) * f64::from(i) / f64::from(n)).0;
        px(f.cam, c[0] + r * w[0], c[1] + r * w[1], c[2] + r * w[2]).0
    };
    for (r0, r1, col, old) in [
        (0.75, 1.15, [66.0, 88.0, 168.0], 4),
        (1.15, 1.62, STEEL[1], 2),
        (1.62, 1.88, WHITE, 0),
    ] {
        for i in old..n {
            let p = [at(i, r0), at(i, r1), at(i + 1, r1), at(i + 1, r0)];
            quad(p, [[]; 4], &mut |x, y, _: [f64; 0]| paint(arr, x, y, col));
        }
    }
}

impl Part for Grain {
    fn read(&mut self, p: &PictureCtx, k: usize) {
        let g = &p.show.grid;
        self.k = k;
        (self.t_ko, self.lost) = (p.t_ko, p.lose == k);
        self.home = [g.t_reassemble, g.t_glide];
        self.shots.clear();
        let ours = |e: &&Event| e.who() == Some(k) && e.kind.starts_with("bog_");
        for e in p.rec.events.iter().filter(ours) {
            match e.kind.as_str() {
                "bog_start" => {
                    let (quarter, side) = (e.f(3), e.f(4));
                    let (foe, own) = (xz([e.f(5), e.f(6)]), xz([e.f(7), e.f(8)]));
                    let noon = dmath::atan2(foe[1] - own[1], foe[0] - own[0]);
                    self.shots.push(Shot {
                        t0: e.t,
                        quarter,
                        side,
                        clapped: (e.i(9) != 0).then_some(noon),
                        foe,
                        broken: f64::INFINITY,
                        free: e.t + FREE * quarter,
                        sways: sways(side, quarter),
                        rising: Vec::new(),
                        dunes: Dunes::default(),
                    });
                }
                "bog_end" if e.i(3) != 0 => {
                    if let Some(s) = self.shots.last_mut() {
                        s.broken = e.f(4);
                    }
                }
                _ => {}
            }
        }
        if !self.shots.is_empty() {
            hands::ready();
            hourglass::ready();
        }
        let last = p.sim_i(p.t_ko);
        let fps = p.rec_fps();
        for s in &mut self.shots {
            let burst = s.t(BURST);
            if s.broken < BURST || burst > p.t_ko + 1e-6 {
                // (the fight may end in the middle of it: only by our own end)
                s.broken = s.broken.min(s.q(p.t_ko));
                continue;
            }
            if s.free > p.t_ko {
                s.free = p.t_hs;
            }
            let balls: Vec<[V3; 2]> = (p.sim_i(burst)..=last)
                .map(|i| {
                    [0, 1].map(|b| {
                        let q = xz(p.run.p(i, b));
                        [q[0], q[1], 0.0]
                    })
                })
                .collect();
            s.dunes = Dunes::laid(&balls, fps);
        }
    }

    fn takes_dust(&self) -> Vec<f64> {
        self.shots.iter().map(|s| s.t0).collect()
    }

    fn dusted(&mut self, dust: &Arc<Dust>) {
        for s in &mut self.shots {
            s.rising = s.rise(dust);
        }
    }

    fn foe(&self, t: f64) -> Option<Pose> {
        let (s, q) = self.last(t)?;
        s.foe(q)
    }

    fn own(&self, t: f64) -> Option<Pose> {
        let (s, q) = self.last(t)?;
        s.own(q)
    }

    fn lasts(&self, t: f64) -> bool {
        self.last(t)
            .is_some_and(|(s, _)| s.broken < BURST || self.left(t) > 0.0)
    }

    fn beard(&self, t: f64) -> Option<Tug> {
        let (s, q) = self.last(t)?;
        let sandy = table(&SANDY, q);
        let closed = q >= MEET - 0.2 && q < BURST.min(s.broken);
        if !closed {
            return (sandy > 0.0 && q > MEET).then(|| Tug {
                sandy,
                ..Tug::default()
            });
        }
        // down the screen is down in the glass
        let [x, z] = ring(0.0, 13.0);
        Some(Tug {
            wind: [x, z, 0.0],
            floor: lifted(q) + 0.28,
            flask: Some(s.halves(q)[0].turn),
            sandy,
            ..Tug::default()
        })
    }

    fn out(&self, t: f64) -> bool {
        self.last(t).is_some_and(|(s, q)| s.out(q))
    }

    fn room(&self, t: f64) -> f64 {
        self.last(t).map_or(1.0, |(s, q)| {
            let now = table(&ROOM, q.min(s.broken));
            now + (1.0 - now) * ss(0.0, 4.0, q - s.broken)
        })
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bog_meet" => Some(1.6),
            "bog_cork" => Some(2.6),
            "bog_tink" => Some(1.0),
            "bog_burst" => Some(4.5),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bog_cork" => Some(0.4),
            "bog_burst" => Some(1.0),
            _ => None,
        }
    }

    fn late(&self, own: bool, at: [f64; 2], t: f64) -> bool {
        let Some((s, q)) = self.last(t) else {
            return false;
        };
        let clear = at[0].max(at[1]) < 1.65;
        if own {
            !(self.lost && t >= self.t_ko) && s.hands_on(q) && (q > 0.9 || clear)
        } else {
            q < (FREE + 2.0).min(s.broken) && (clear || (2.2..FREE).contains(&q))
        }
    }

    fn light(&self, _p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let falls = |(s, q): &(&Shot, f64)| *q > FALL[0] && s.broken > BURST;
        let Some((_, q)) = self.last(c.t).filter(falls) else {
            return;
        };
        // the falling grain, the light in the cracks, the burst
        let grain = ss(FALL[0], FALL[0] + 1.0, q) * (1.0 - ss(CRACK, CRACK + 0.5, q));
        let u = ((q - CRACK) / (BURST - CRACK)).max(0.0);
        let cracks = if q < BURST { u * u } else { 0.0 };
        let burst = if q < BURST { 0.0 } else { dmath::exp(-(q - BURST) / 1.6) };
        let z = -2.2 + 1.4 * ((q - FALL[0]) / (FALL[1] - FALL[0])).clamp(0.0, 1.0);
        for (at, wide, col) in [
            ([0.0, z], 1.9, [0.42 * grain, 0.28 * grain, 0.10 * grain]),
            ([0.0, 0.0], 2.4 + 1.6 * u, [0.22 * cracks, 0.36 * cracks, 0.80 * cracks]),
            ([0.0, 0.0], 3.6, [0.90 * burst, 0.70 * burst, 0.40 * burst]),
        ] {
            if col[2] < 0.01 {
                continue;
            }
            for (j, light) in ic.iter_mut().enumerate() {
                let [x, z] = xz([c.sxp[j], c.szp[j]]);
                let d = (x - at[0]) * (x - at[0]) + (z - at[1]) * (z - at[1]);
                if d >= wide * wide {
                    continue;
                }
                let d = d.sqrt() / wide;
                let k = ((1.0 - d) * 4.0 + BAYER[c.ys[j] % 4][c.xs[j] % 4]).floor() / 4.0;
                for ch in 0..3 {
                    light[ch] += col[ch] * k;
                }
            }
        }
    }

    fn floor(&self, _p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let Some((s, q)) = self.last(f.t) else {
            return;
        };
        let on = |at: [f64; 2]| {
            let r = ring(at[0], at[1]);
            r[0].abs().max(r[1].abs()) < 3.55
        };
        if s.whole(q) {
            Glass::shadow(f.cam, &s.halves(q), on, arr);
        }
        if q >= BURST && s.broken > BURST {
            let u = s.debris(f.t);
            s.dunes.draw(f, (f.t - s.t(BURST), u / s.quarter), self.left(f.t), arr);
            dunes::shards(f.cam, u, true, self.room(f.t), arr);
        }
    }

    fn items(&self, _p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, u32)> {
        let Some((s, q)) = self.last(f.t) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let foe = &f.fs[1 - self.k];
        let near = px(f.cam, 0.0, 4.0, 1.0).1 - 1.0;
        if self.shows(s, q, f) && !Shot::swung(q) {
            out.push((Age::ball(f, &f.fs[self.k]).2 + 1e-2, CARRY));
        }
        if s.whole(q) {
            // the glass is round the enemy, or on its way there
            let z = if foe.vis && q >= 1.8 { Age::ball(f, foe).2 } else { near };
            out.push((z + 0.02, BACK));
            out.push((z - 0.01, FRONT));
        } else if s.broken > BURST && (s.hands_on(q) || s.debris(f.t) < 1.6) {
            out.push((near, AFTER));
        }
        out
    }

    fn draw(&self, _p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, which: u32) {
        let Some((s, q)) = self.last(f.t) else {
            return;
        };
        let room = self.room(f.t);
        let st = &f.fs[self.k];
        let own = xz(st.p);
        let glass = || Glass::new(f.cam, s.halves(q), Shot::bulge(q.min(s.broken)), room);
        match which {
            CARRY => {
                let c = [own[0], own[1], HIGH + st.lift];
                within(fr, clock::room(f.cam, reach(c, s.axe(q))), |arr| {
                    oboe(arr, f, c, s.axe(q), -s.side, room);
                });
                return;
            }
            BACK => {
                let glass = glass();
                within(fr, glass.win(), |arr| glass.back(arr));
                return;
            }
            _ => {}
        }
        within(fr, Win::ALL, |arr| {
            if self.shows(s, q, f) {
                // the empty ball, and what is swung over it
                hub(arr, f.cam, own, HIGH + st.lift, -PI / 2.0);
                if Shot::swung(q) {
                    let c = [own[0], own[1] + 0.02, HIGH + 0.25 + st.lift];
                    smear(s, f, c, q, arr);
                    oboe(arr, f, c, s.axe(q), s.side, room);
                }
            }
            if which == FRONT {
                let mut glass = glass();
                let foe = &f.fs[1 - self.k];
                let (c, r, _) = Age::ball(f, foe);
                let (sx, sy) = (foe.sx.unwrap_or(1.0), foe.sy.unwrap_or(1.0));
                let ball = ((c.0, c.1 + r * (1.0 - sy)), [r * sx, r * sy]);
                sand(s, &mut glass, q, f.t, ball, arr);
                let rings = (TINK..TINK + 2.0).contains(&q).then_some(1.7 * (q - TINK));
                glass.front(arr, rings);
                if (MEET - 0.4..TURN[1]).contains(&q) && q < s.broken {
                    glass.cord(arr, ss(MEET - 0.4, MEET + 0.3, q));
                }
                s.hold(f, q, room, arr);
                if q < s.broken {
                    rising(s, f, q, arr);
                    marks(s, f, &glass, q, arr);
                    words(s, f, q, arr);
                }
            } else {
                let u = s.debris(f.t);
                if u < 1.6 {
                    dunes::flash(f.cam, f.t - s.t(BURST), arr);
                    dunes::spray(f.cam, u, room, arr);
                    dunes::shards(f.cam, u, false, room, arr);
                }
                if s.hands_on(q) {
                    s.hold(f, q, room, arr);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shot(side: f64) -> Shot {
        let (t0, quarter) = (10.0, 0.107);
        Shot {
            t0,
            quarter,
            side,
            clapped: None,
            foe: [0.0, 1.0],
            broken: f64::INFINITY,
            free: t0 + FREE * quarter,
            sways: sways(side, quarter),
            rising: Vec::new(),
            dunes: Dunes::default(),
        }
    }

    /// The bell comes down on the glass's neck on the beat, from either side, and from above.
    #[test]
    fn the_blow_lands_in_both_corners() {
        // (`bf_sim::brain::boboe::grain::BESIDE`: keep in sync)
        let beside = 2.5;
        for side in [-1.0, 1.0] {
            let s = shot(side);
            let bell = |q: f64| {
                let (way, size) = s.axe(q);
                assert_eq!(size, 1.0);
                [beside + side * BELL * way[0], HIGH + 0.25 + BELL * way[2]]
            };
            let [x, y] = bell(TINK);
            assert!((0.45..0.75).contains(&x), "{x}");
            assert!((y - HIGH).abs() < 0.2, "{y}");
            assert!(bell(TINK - 0.25)[1] > y + 0.8);
            // it springs off
            assert!(bell(TINK + 1.0)[1] > y + 0.6);
        }
    }

    #[test]
    fn every_grain_is_in_the_glass_before_it_pours() {
        let rising = shot(1.0).rise(&Dust::default());
        assert_eq!(rising.len(), RISING);
        assert!(rising.iter().all(|r| r.goes >= 0.0 && r.there >= r.goes + 1.0));
        assert!(rising.iter().all(|r| r.there < POUR[0]));
    }

    /// The sand leans with the turn, to the other side in the other corner, and is still when the finger taps.
    #[test]
    fn the_sand_leans_and_comes_to_rest() {
        let (left, right) = (shot(-1.0), shot(1.0));
        let most = |s: &Shot| {
            (0..320)
                .map(|i| s.sway(0.1 * f64::from(i))[0].abs())
                .fold(0.0, f64::max)
        };
        assert!(most(&left) > 0.3);
        for i in 0..320 {
            let q = 0.1 * f64::from(i);
            let (a, b) = (left.sway(q), right.sway(q));
            assert!((a[0] + b[0]).abs() < 1e-9 && (a[1] + b[1]).abs() < 1e-9);
        }
        let still = left.sway(TAP);
        assert!(still.iter().all(|a| a.abs() < 0.05), "{still:?}");
    }

    /// What the burst throws hangs in the air until the enemy is let go, and never goes back.
    #[test]
    fn the_shards_hang_and_then_fly() {
        let mut s = shot(1.0);
        for free in [s.free, s.free + 2.0] {
            s.free = free;
            let at = |i: i32| s.debris(s.t(BURST) + 0.005 * f64::from(i));
            assert_eq!(at(0), 0.0);
            for i in 0..600 {
                let by = at(i + 1) - at(i);
                assert!(by > 0.0 && by < 0.0051, "{by} at {i}");
            }
        }
    }

    /// Broken off at any quarter the halves go from where they are, and are gone in time.
    #[test]
    fn broken_off_the_halves_are_taken_away() {
        for q in [1.0, 7.0, 13.0, 25.0] {
            let mut s = shot(1.0);
            let before = s.off(q);
            s.broken = q;
            let after = s.off(q + 1e-6);
            assert!((after.0 - before.0).abs() < 1e-3 && (after.1 - before.1).abs() < 1e-3);
            assert!(s.whole(q + 1.0) && !s.whole(q + GOES));
            assert!(s.off(q + GOES).0 > 10.0);
            assert!(!s.out(q + 2.0));
        }
    }
}
