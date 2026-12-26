//! THE WORKS (`bf_sim::brain::boboe::works`) in the picture: the canvas parts along a slit of amber light, two brass
//! gears rise out of the clock's movement below it (`pit.rs`), the enemy drops between them, and the fighter works
//! them with the shut bass oboe as the ratchet lever: the beard goes in first, then the glass, a tooth at a time. The
//! biting teeth are drawn over the glass, the glass gives way, thin and tall, and cracks; one last heave pops it out
//! below, and it springs round again. The canvas closes over a greasy print of both wheels.
//!
//! The balls go where the engine has them; all times are quarter beats (`q`) after the blow that throws the enemy.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_core::show::HITSTOP;
use bf_picture::bold::hits::lost_colour;
use bf_picture::bold::pale;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::BAYER;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL;

use super::beard::table;
use super::cel::{lamp, quad, set, under, word};
use super::clock;
use super::kit::{P2, mix, px, ring, ss, within, xz};
use super::part::{Part, Pose, Tug};
use super::pit::{self, AMBER, GREASE, INK, Machine, NIP, Shade, TOP, near, outside, print};
use super::vfx::rnd;

// ------------------------------------------------------------------ the engine's numbers (keep in step)

/// The lever's length; the moments of it.
const LEVER: f64 = 2.05;
const CLANK: f64 = 4.0;
const TEETH: [f64; 3] = [6.0, 8.0, 10.0];
const JAM: f64 = 12.0;
const LAST: f64 = 16.0;
const POPS: f64 = 0.7;
const MESH: f64 = 17.0;
const JERK: f64 = 0.45;
const CRADLE: f64 = 1.30;
const BITTEN: f64 = 0.79;
const JAMMED: f64 = 0.35;
const OUT: f64 = -0.55;
const SLIPS: f64 = 0.10;
const PART: f64 = 0.42;
const FALLS: f64 = 0.4;

// ------------------------------------------------------------------ the picture's

/// Seconds after a clap in which the standard attack still has the instrument (the hour hand's whirl).
const WHIRL: f64 = 0.26;
/// The machine opens and rises, sinks and closes, in quarter beats.
const OPENS: f64 = 3.0;
const RISES: [f64; 2] = [0.8, 3.5];
const SINKS: [f64; 2] = [19.4, 21.4];
const CLOSES: [f64; 2] = [20.8, 23.5];
/// The same after the lever is lost and after it is broken off, from then.
const FREED: [[f64; 2]; 2] = [[2.4, 4.4], [4.0, 6.9]];
const BROKEN: [[f64; 2]; 2] = [[0.0, 1.5], [0.9, 3.0]];
/// The enemy's glass between the wheels: how wide it is with its middle so far before the line of the shafts, and how
/// much taller it may get.
const WIDTH: [[f64; 2]; 9] = [
    [0.0, 0.40],
    [0.35, 0.43],
    [0.6, 0.50],
    [0.79, 0.61],
    [0.9, 0.68],
    [1.0, 0.75],
    [1.1, 0.83],
    [1.2, 0.92],
    [1.28, 1.0],
];
const TALLEST: f64 = 1.38;
/// How high it is thrown into the cradle, and how high it hops as it pops out.
const HOP: f64 = 0.9;
const CORK: f64 = 0.55;
/// Pixels of a unit up the screen over pixels of a unit across it, in the ring's camera.
const STEEP: f64 = 0.53;
/// The instrument in the fighter's hands: how high the bell is on the shaft, and before it drops there.
const BELL: f64 = 0.52;
const RAISED: f64 = 1.75;
/// The blow of the shut instrument that throws the enemy if no clap does: how far it is drawn back and goes on after
/// it, in radians, how high the bell is there; seconds of the swing; quarter beats before the end of one that never
/// came at which it is put away.
const WOUND: f64 = 2.2;
const FOLLOWS: f64 = 1.3;
const OVER_HEAD: f64 = 1.55;
const SWING: f64 = 0.10;
const PUTS_AWAY: f64 = 3.2;
/// The health ring round the squeezed glass: how far out it reaches, in pixels; quarter beats after the last heave
/// until the glass is round enough for the usual one.
const RIM_OUT: f64 = 5.0;
const RIM_INK: V3 = [14.0, 11.0, 26.0];
const ROUND_AGAIN: f64 = 3.6;
/// The room while the machine runs.
const DIM: f64 = 0.80;
/// The enemy's beard after it: how much of it is left; quarter beats until it is whole again.
const STUMP: f64 = 0.55;
const REGROWN: f64 = 48.0;
/// Quarter beats the print lies there.
const PRINT: f64 = 64.0;

const WHITE: V3 = [255.0, 255.0, 255.0];
const CREAM: V3 = [255.0, 244.0, 214.0];
const GOLD: V3 = [250.0, 200.0, 96.0];
const HOT: V3 = [255.0, 176.0, 60.0];
const GLASS: V3 = [226.0, 240.0, 255.0];
const CRACK: V3 = [46.0, 48.0, 84.0];
const SWOOSH: [V3; 3] = [[132.0, 152.0, 228.0], [184.0, 204.0, 250.0], [244.0, 250.0, 255.0]];
const HAIR: [V3; 3] = [[214.0, 208.0, 200.0], [150.0, 144.0, 148.0], [84.0, 72.0, 80.0]];

/// How it ended before its time.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cut {
    /// A knock cost the fighter the lever after so many teeth.
    Freed(i64),
    /// Something broke it off, or the fight was over.
    Broken,
}

/// One THE WORKS, read off the fight.
#[derive(Clone, Debug)]
struct Run {
    /// When the windup for the blow began (none if the clap threw the enemy).
    wind: Option<f64>,
    /// The blow, if it came; seconds of a quarter beat.
    t0: Option<f64>,
    qs: f64,
    side: f64,
    clap: bool,
    /// Where the enemy and the fighter were at the blow, on the screen's floor.
    from: [f64; 2],
    own: [f64; 2],
    /// When it was cut short, in quarter beats, and how.
    cut: Option<(f64, Cut)>,
    /// When all of it is over.
    over: f64,
}

/// THE WORKS, read off the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Works {
    k: usize,
    t_ko: f64,
    runs: Vec<Run>,
    /// Where the enemy is on the screen's floor, frame by frame of the recording from `t_fight` on.
    foe: Vec<[f64; 2]>,
    t_fight: f64,
    fps: f64,
}

fn jerk(x: f64) -> f64 {
    let u = 1.0 - (x / JERK).clamp(0.0, 1.0);
    1.0 - u * u * u
}

/// How far before the line of the shafts the machine has the enemy's middle at `q`.
fn depth(q: f64) -> f64 {
    if q >= LAST {
        let u = ((q - LAST) / POPS).min(1.0);
        return JAMMED + (OUT - JAMMED) * u * u;
    }
    if q >= JAM {
        return BITTEN + (JAMMED - BITTEN) * jerk((q - JAM) / 2.0);
    }
    if q >= TEETH[2] {
        return CRADLE + (BITTEN - CRADLE) * jerk((q - TEETH[2]) / 2.0);
    }
    let slip = |at: f64| {
        let x = (q - at) / 2.0;
        if (0.0..1.0).contains(&x) {
            jerk(x) * (1.0 - ss(0.0, 0.5, x - JERK))
        } else {
            0.0
        }
    };
    CRADLE - SLIPS * (slip(TEETH[0]) + slip(TEETH[1]))
}

/// How far the big wheel has turned at `q`, in teeth, if nothing cuts it short.
fn turned(q: f64) -> f64 {
    let mut n = 0.0;
    for at in TEETH {
        n += jerk((q - at) / 2.0);
    }
    // the fourth stops short: jammed
    n += 0.86 * jerk((q - JAM) / 2.0);
    if (JAM + 1.0..LAST).contains(&q) {
        let u = (q - JAM - 1.0) / (LAST - JAM - 1.0);
        n += (0.03 + 0.04 * u) * dmath::sin(4.4 * PI * q);
    }
    if q >= LAST {
        let x = q - LAST;
        n += 0.14 + (x / 0.6).min(1.0) + 5.0 * (1.0 - dmath::exp(-(x - 0.6).max(0.0) / 2.2));
    }
    n
}

impl Run {
    fn q(&self, t: f64) -> f64 {
        self.t0.map_or(-99.0, |t0| (t - t0) / self.qs)
    }

    /// Which way round a blow swings that throws the enemy at `foe` toward the nip: 1 with the clock, -1 against it.
    fn swings(&self, own: [f64; 2], foe: [f64; 2]) -> f64 {
        let (d, to) = (
            [foe[0] - own[0], foe[1] - own[1]],
            [self.side * NIP - foe[0], -CRADLE - foe[1]],
        );
        if d[0] * to[1] - d[1] * to[0] >= 0.0 { 1.0 } else { -1.0 }
    }

    /// Quarter beats since it was cut short.
    fn since(&self, q: f64) -> Option<(f64, Cut)> {
        self.cut.filter(|c| q >= c.0).map(|c| (q - c.0, c.1))
    }

    /// Whether the machine has the enemy at `q`.
    fn holds(&self, q: f64) -> bool {
        (CLANK..LAST + POPS).contains(&q) && self.since(q).is_none()
    }

    /// The machine at `q`, with the enemy `d` before the line of the shafts.
    fn machine(&self, q: f64, d: f64) -> Option<Machine> {
        let seat = |q: f64| {
            // up a little too far, then it drops into place with a clank
            let up = 1.07 * ss(RISES[0], RISES[1], q);
            let x = ((q - RISES[1]) / (CLANK - RISES[1])).clamp(0.0, 1.0);
            let after = q - CLANK;
            let bounce = if after > 0.0 {
                0.022 * dmath::exp(-after / 0.5) * dmath::sin(6.0 * after).abs()
            } else {
                0.0
            };
            up - 0.07 * x * x + bounce
        };
        let part = |q: f64| {
            let wedged = 1.0 - ((d - 0.9) / (CRADLE - 0.9)).clamp(0.0, 1.0);
            PART * wedged * (1.0 - ss(MESH - FALLS, MESH, q))
        };
        let after = |t0: f64, k: f64, fade: f64| {
            if q >= t0 { k * dmath::exp(-(q - t0) / fade) } else { 0.0 }
        };
        let mut m = Machine {
            side: self.side,
            open: ss(0.0, OPENS, q) * (1.0 - ss(CLOSES[0], CLOSES[1], q)),
            rise: seat(q) * (1.0 - ss(SINKS[0], SINKS[1], q)),
            turned: turned(q),
            part: if q < LAST + POPS {
                part(q)
            } else {
                PART * (1.0 - ss(MESH - FALLS, MESH, q))
            },
            flare: after(CLANK, 0.5, 0.8)
                + after(JAM, 1.0, 1.0)
                + after(LAST, 1.4, 1.4)
                + if q < LAST { 0.9 * ss(JAM + 1.0, LAST, q) } else { 0.0 },
            // jammed teeth rub hot while it hauls, and cool in the open
            heat: if q < LAST {
                ss(JAM + 0.5, LAST - 0.5, q)
            } else {
                1.0 - ss(0.0, 3.0, q - LAST)
            },
        };
        if let Some((u, cut)) = self.since(q) {
            let c = q - u;
            let [sinks, closes] = if cut == Cut::Broken { BROKEN } else { FREED };
            m.open = ss(0.0, OPENS, c) * (1.0 - ss(closes[0], closes[1], u));
            m.rise = seat(c).max(0.0) * (1.0 - ss(sinks[0], sinks[1], u));
            m.turned = turned(c);
            m.part = 0.0;
            if let Cut::Freed(_) = cut {
                m.turned -= 5.5 * (1.0 - dmath::exp(-u / 1.4));
            }
            m.flare = if u < 3.0 { 0.8 * dmath::exp(-u) } else { 0.0 };
            m.heat = 0.0;
        }
        (m.open > 0.0).then_some(m)
    }

    /// The enemy's glass at `q` with its middle `d` before the line of the shafts: how wide and how high it is.
    fn squeezed(&self, q: f64, d: f64) -> [f64; 2] {
        let tall = |w: f64| [w, (1.0 / w).sqrt().min(TALLEST)];
        let ring = |x: f64, k: f64| k * dmath::exp(-x / 0.75) * dmath::cos(2.0 * PI * x / 1.3);
        if q < CLANK {
            return [1.0, 1.0];
        }
        if q < TEETH[0] {
            // it lands
            let k = ring(q - CLANK, 0.24);
            return [1.0 + 0.7 * k, 1.0 - k];
        }
        if q < TEETH[2] {
            // the beard pulls, it braces itself
            let at = if q < TEETH[1] { TEETH[0] } else { TEETH[1] };
            let k = ring(q - at, 0.16);
            return [1.0 - 0.6 * k, 1.0 + k];
        }
        if q < LAST + POPS {
            return tall(table(&WIDTH, d.abs()));
        }
        // it springs round again, wider than it was, and settles
        let x = q - LAST - POPS;
        let w = 1.0 - 0.60 * dmath::exp(-x / 1.1) * dmath::cos(2.0 * PI * x / 2.7);
        if w < 1.0 { tall(w) } else { [w, 1.0 / w] }
    }
}

/// The lift that puts the middle of a ball `sy` as high as it was at the height `y`: it is squashed about its foot.
fn centred(y: f64, sy: f64) -> f64 {
    y - R_BALL - (sy - 1.0) * R_BALL / STEEP
}

impl Works {
    /// The machine's own time at `t` of the video: it stands still with everything through the freeze after a K.O. Every
    /// hook asks for this first; all other times in this file are the machine's.
    fn clock(&self, t: f64) -> f64 {
        if t < self.t_ko { t } else { self.t_ko.max(t - HITSTOP) }
    }

    /// The one under way at `t`, and its quarter beat.
    fn now(&self, t: f64) -> Option<(&Run, f64)> {
        let r = self.last(t)?;
        (t < r.over).then(|| (r, r.q(t)))
    }

    /// The last one begun by `t`.
    fn last(&self, t: f64) -> Option<&Run> {
        self.runs
            .iter()
            .rev()
            .find(|r| t >= r.wind.or(r.t0).unwrap_or(f64::MAX))
    }

    /// The last one whose blow has come by `t`, over or not, and its quarter beat.
    fn past(&self, t: f64) -> Option<(&Run, f64)> {
        let r = self.runs.iter().rev().find(|r| r.t0.is_some_and(|t0| t >= t0))?;
        Some((r, r.q(t)))
    }

    /// Where the machine has the enemy on the screen's floor at `q` (a few fighters ride on in their own attack for a
    /// moment after it has taken hold of them).
    fn feed(r: &Run, q: f64) -> [f64; 2] {
        let d = depth(q);
        let to = [r.side * (NIP + 0.042 + 0.048 * (d / CRADLE).clamp(0.0, 1.0)), -d];
        let u = (q / CLANK).clamp(0.0, 1.0);
        [r.from[0] + (to[0] - r.from[0]) * u, r.from[1] + (to[1] - r.from[1]) * u]
    }

    /// Where the enemy is on the screen's floor at `t`.
    fn foe_at(&self, t: f64) -> [f64; 2] {
        let i = ((t.min(self.t_ko) - self.t_fight) * self.fps).round().max(0.0) as usize;
        self.foe
            .get(i.min(self.foe.len().saturating_sub(1)))
            .copied()
            .unwrap_or([0.0; 2])
    }

    /// How far before the line of the shafts the enemy is at `t`.
    fn before(&self, t: f64) -> f64 {
        match self.now(t) {
            Some((r, q)) if (0.0..LAST + POPS).contains(&q) && r.since(q).is_none() => -Self::feed(r, q)[1],
            _ => -self.foe_at(t)[1],
        }
    }

    fn machine(&self, t: f64) -> Option<(&Run, f64, Machine)> {
        let (r, q) = self.now(t)?;
        (q >= 0.0).then_some(())?;
        Some((r, q, r.machine(q, self.before(t))?))
    }

    /// The enemy's pose at `t`: its lift, its width and height.
    fn posed(&self, t: f64) -> Option<(f64, [f64; 2])> {
        let (r, q) = self.now(t)?;
        if q < 0.0 || r.since(q).is_some_and(|(u, _)| u > 2.5) {
            return None;
        }
        if let Some((u, _)) = r.since(q) {
            // let go: up out of the wheels, and round again
            let c = q - u;
            let [w, h] = r.squeezed(c, self.before(self.t_cut(r)));
            let x = ss(0.0, 1.2, u);
            let s = [w + (1.0 - w) * x, h + (1.0 - h) * x];
            let from = if c >= CLANK { centred(TOP, h) } else { self.flight(c) };
            let hop = 0.5 * 4.0 * (u / 2.5) * (1.0 - u / 2.5);
            return Some((from * (1.0 - x) + hop, s));
        }
        if q < CLANK {
            return Some((self.flight(q), [1.0, 1.0]));
        }
        let s = r.squeezed(q, self.before(t));
        let high = centred(TOP, s[1]);
        if q < LAST + POPS {
            return Some((high, s));
        }
        let x = (q - LAST - POPS) / 3.0;
        if x >= 1.0 {
            return Some((0.0, s));
        }
        Some((high * (1.0 - ss(0.0, 0.45, x)) + CORK * 4.0 * x * (1.0 - x), s))
    }

    /// How high the enemy is on its way into the cradle at `q`.
    fn flight(&self, q: f64) -> f64 {
        let u = (q / CLANK).clamp(0.0, 1.0);
        HOP * 4.0 * u * (1.0 - u) + centred(TOP, 1.0) * u * u
    }

    fn t_cut(&self, r: &Run) -> f64 {
        r.cut.map_or(0.0, |c| r.t0.unwrap_or(0.0) + c.0 * r.qs)
    }

    /// The instrument at `t` with the fighter's ball at `own`: its crook's end and its bell's.
    fn instrument(&self, t: f64, own: [f64; 2]) -> Option<(V3, V3)> {
        let (r, q) = self.now(t)?;
        let hold = |bearing: f64, reach: f64, y: [f64; 2], size: f64| {
            let (c, s) = (dmath::cos(bearing), dmath::sin(bearing));
            let on = |a: f64, y: f64| [own[0] + a * size * c, own[1] + a * size * s, y];
            // the crook is as far below its middle as the bell is above it
            let slope = (y[1] - y[0]) / reach;
            Some((
                on(reach - clock::WHOLE, y[0] + slope * (reach - clock::WHOLE)),
                on(reach, y[1]),
            ))
        };
        let t0 = r.t0.unwrap_or(f64::INFINITY);
        if t < t0 {
            // drawn back over its shoulder, away from where the enemy shall go, until the blow
            let foe = self.foe_at(t);
            let noon = dmath::atan2(foe[1] - own[1], foe[0] - own[0]);
            let w = (t - r.wind?) / r.qs;
            let gone = ss(0.0, 1.4, (t - r.over) / r.qs + PUTS_AWAY);
            let u = 1.0 - ((t0 - t) / SWING).clamp(0.0, 1.0);
            let back = (WOUND * ss(0.4, 2.8, w) + 0.14 * ss(2.8, 3.8, w)) * (1.0 - u * u);
            let up = R_BALL + (OVER_HEAD - R_BALL) * ss(0.4, 2.8, w) * (1.0 - u);
            let size = ss(0.0, 0.9, w) * (1.0 - gone);
            if size <= 0.02 {
                return None;
            }
            return hold(noon - r.swings(own, foe) * back, LEVER, [R_BALL, up], size);
        }
        let noon = dmath::atan2(r.from[1] - r.own[1], r.from[0] - r.own[0]);
        if r.clap && t < t0 + WHIRL {
            return None;
        }
        let shaft = self.shaft(r, t);
        let to = dmath::atan2(shaft[1] - own[1], shaft[0] - own[0]);
        if let Some((u, _)) = r.since(q) {
            // torn out of its hands, home in a whirl
            let size = 1.0 - ss(0.2, 1.8, u);
            return if size > 0.02 {
                hold(to - r.side * 3.4 * u, LEVER, [R_BALL, 0.9], size)
            } else {
                None
            };
        }
        if q < CLANK {
            // swung over to the shaft, bell up, then down onto it
            let drop = ((q - 3.45) / 0.55).clamp(0.0, 1.0);
            let (from, starts, low) = if r.clap {
                (noon, 2.0, R_BALL)
            } else {
                // the blow goes on past the enemy and up
                let on = 1.0 - dmath::exp(-q / 0.35);
                (
                    noon + r.swings(r.own, r.from) * FOLLOWS * on,
                    1.0,
                    R_BALL + (OVER_HEAD - R_BALL) * on,
                )
            };
            let turn = (to - from + PI).rem_euclid(2.0 * PI) - PI;
            let up = low + (RAISED - low) * ss(starts + 0.2, 3.4, q);
            return hold(
                from + turn * ss(starts, 3.3, q),
                LEVER,
                [R_BALL, up + (BELL - up) * drop * drop],
                1.0,
            );
        }
        let size = 1.0 - ss(17.8, 19.0, q);
        if size <= 0.02 {
            return None;
        }
        let up = BELL + 0.8 * ss(17.2, 18.2, q);
        hold(to, LEVER, [R_BALL, up], size)
    }

    /// The big wheel's shaft on the screen's floor at `t`.
    fn shaft(&self, r: &Run, t: f64) -> [f64; 2] {
        let m = r.machine(r.q(t).max(0.5), self.before(t));
        m.map_or([r.side * (NIP - 1.3), 0.0], |m| m.shaft())
    }

    /// What shades the wheels: the enemy.
    fn shades(&self, q: f64, r: &Run, m: &Machine, foe: [f64; 2], s: [f64; 2]) -> Vec<Shade> {
        if !(3.0..18.5).contains(&q) || r.since(q).is_some_and(|(u, _)| u > 1.5) {
            return Vec::new();
        }
        let p = m.off_floor(foe);
        vec![Shade {
            at: [p[0] + 0.05 * m.side, p[1] + 0.13],
            r: [0.58 * s[0] + 0.07, 0.62],
            k: 0.45,
        }]
    }
}

/// The items' numbers, in the order they are drawn.
const PIT: u32 = 0;
const TUFT: u32 = 1;
const HELD: u32 = 2;
const HUB: u32 = 3;
const RIM: u32 = 4;
const BITE: u32 = 5;
const HEALTH: u32 = 6;
const BITS: u32 = 7;
const WORDS: u32 = 8;

impl Part for Works {
    fn read(&mut self, p: &PictureCtx, k: usize) {
        self.k = k;
        self.t_ko = p.t_ko;
        self.t_fight = p.show.grid.t_fight;
        self.fps = p.rec_fps();
        let last = p.sim_i(p.t_ko);
        self.foe = (0..=last).map(|i| xz(p.run.p(i, 1 - k))).collect();
        self.runs.clear();
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            let t = e.t;
            let at = |i: usize| xz([e.f(i), e.f(i + 1)]);
            if e.kind == "bow_wind" {
                self.runs.push(Run {
                    wind: Some(t),
                    t0: None,
                    qs: e.f(3) / 4.0,
                    side: 1.0,
                    clap: false,
                    from: [0.0; 2],
                    own: [0.0; 2],
                    cut: None,
                    over: f64::INFINITY,
                });
                continue;
            }
            if e.kind == "bow_start" {
                pit::ready();
                let wound = self.runs.pop_if(|r| r.t0.is_none() && r.over == f64::INFINITY);
                self.runs.push(Run {
                    wind: wound.and_then(|r| r.wind),
                    t0: Some(t),
                    qs: e.f(9),
                    side: e.i(3) as f64,
                    clap: e.i(4) != 0,
                    from: at(5),
                    own: at(7),
                    cut: None,
                    over: f64::INFINITY,
                });
                continue;
            }
            let Some(r) = self.runs.last_mut() else {
                continue;
            };
            match e.kind.as_str() {
                "bow_free" => {
                    let q = r.q(t);
                    r.cut = Some((q, Cut::Freed(e.i(3))));
                    r.over = t + 7.0 * r.qs;
                }
                "bow_end" if e.i(3) != 0 => {
                    r.cut = r.t0.map(|_| (r.q(t), Cut::Broken));
                    r.over = t + PUTS_AWAY * r.qs;
                }
                "bow_end" => r.over = r.over.min(t),
                _ => {}
            }
        }
        // the fight ends in the middle of one: it folds up after the freeze ([`Works::clock`])
        if let Some(r) = self.runs.last_mut().filter(|r| r.over > p.t_ko) {
            let q = r.q(p.t_ko) + 1e-3;
            if r.t0.is_some() && r.cut.is_none() && q < SINKS[0] {
                r.cut = Some((q, Cut::Broken));
                r.over = p.t_ko + PUTS_AWAY * r.qs;
            } else {
                r.over = r.over.min(p.t_ko + 5.0 * r.qs);
            }
        }
    }

    fn foe(&self, t: f64) -> Option<Pose> {
        let t = self.clock(t);
        let (lift, [sx, sy]) = self.posed(t)?;
        let q = self.now(t)?.1;
        Some(Pose {
            lift: lift.max(0.0),
            sx,
            sy,
            bias: if q < CLANK { 0.5 * lift.max(0.0) } else { 0.0 },
            hidden: false,
        })
    }

    fn foe_state(&self, _p: &PictureCtx, st: &mut BallState, t: f64) {
        let t = self.clock(t);
        let Some((lift, _)) = self.posed(t) else {
            return;
        };
        let Some((r, q)) = self.now(t) else {
            return;
        };
        if (0.0..LAST + POPS).contains(&q) && r.since(q).is_none() {
            let [x, z] = Self::feed(r, q);
            st.p = ring(x, z);
        }
        // it sinks in between the wheels
        st.lift = lift;
        let held = r.holds(q);
        if self.ringed(t) {
            // (a ball under 0.95 of its size has no health ring round it: the teeth are there)
            st.scale = st.scale.min(0.949);
        }
        if held {
            // it scrabbles, then it only shivers
            let k = if q < JAM { 0.014 } else { 0.010 };
            let j = k * dmath::sin(t * 2.0 * PI * if q < JAM { 9.0 } else { 14.0 });
            let d = ring(j, 0.0);
            st.p = [st.p[0] + d[0], st.p[1] + d[1]];
        }
    }

    /// Beaten between the wheels, it comes up out of them as they sink, and is round again.
    fn foe_end(&self, _p: &PictureCtx, st: &mut BallState, t: f64) {
        if let Some((lift, [sx, sy])) = self.posed(self.clock(t)) {
            st.lift = lift;
            (st.sx, st.sy) = (Some(sx), Some(sy));
        }
    }

    /// The usual star of a hit would stand right over the squeezed glass.
    fn pops(&self, e: &Event) -> bool {
        !matches!(e.s(7), "works" | "crunch")
    }

    /// What is inside the glass goes thin with it.
    fn squeezes_foe(&self, t: f64) -> bool {
        self.now(self.clock(t))
            .is_some_and(|(_, q)| (TEETH[2]..SINKS[0]).contains(&q))
    }

    fn own(&self, t: f64) -> Option<Pose> {
        let t = self.clock(t);
        let (r, q) = self.now(t)?;
        if !r.clap && r.t0.is_some() && (-4.0..2.0).contains(&q) {
            // it crouches to swing, and shoots up with the blow
            let k = if q < 0.0 {
                -0.12 * ss(-3.6, -1.4, q)
            } else {
                0.16 * dmath::exp(-q / 0.5) * dmath::cos(2.0 * PI * q / 1.8)
            };
            return Some(Pose {
                sx: 1.0 - 0.7 * k,
                sy: 1.0 + k,
                ..Pose::default()
            });
        }
        if q < CLANK || r.since(q).is_some() {
            return None;
        }
        // it throws itself against the lever: long the way it hauls, then flat again
        let haul = |at: f64, k: f64| {
            let x = q - at;
            if (0.0..2.0).contains(&x) {
                k * dmath::exp(-x / 0.5) * dmath::cos(2.0 * PI * x / 1.8)
            } else {
                0.0
            }
        };
        let lean = 0.10 * ss(JAM + 1.0, JAM + 2.4, q) * (1.0 - ss(LAST - 0.1, LAST, q));
        let strain = if (JAM + 2.4..LAST).contains(&q) {
            0.02 * dmath::sin(t * 2.0 * PI * 13.0)
        } else {
            0.0
        };
        let k = haul(TEETH[0], 0.12) + haul(TEETH[1], 0.13) + haul(TEETH[2], 0.14) + haul(JAM, 0.10) + haul(LAST, 0.24)
            - haul(CLANK, 0.14)
            - lean
            + strain;
        Some(Pose {
            sx: 1.0 - 0.8 * k,
            sy: 1.0 + k,
            ..Pose::default()
        })
    }

    /// The glass goes white as the wheels crunch, and cracks from where the teeth have it.
    fn on_glass(&self, t: f64, arr: &mut Img<f32>, s: (f64, f64), r: f64) {
        let t = self.clock(t);
        let Some((run, q)) = self.past(t) else {
            return;
        };
        if q < TEETH[2] || q > PRINT || t > self.t_ko || run.cut.is_some_and(|c| c.0 < TEETH[2]) {
            return;
        }
        let [sx, sy] = self.posed(t).map_or([1.0; 2], |p| p.1);
        let (rx, ry) = (r * sx, r * sy);
        let mut each = |f: &mut dyn FnMut(f64, f64) -> Option<(V3, f64)>| {
            let (w, h) = (rx.ceil() as i64 + 1, ry.ceil() as i64 + 1);
            for y in s.1 as i64 - h..=s.1 as i64 + h {
                for x in s.0 as i64 - w..=s.0 as i64 + w {
                    let d = ((x as f64 + 0.5 - s.0) / rx, (y as f64 + 0.5 - s.1) / ry);
                    if d.0 * d.0 + d.1 * d.1 > 1.0 || x < 0 || y < 0 || x >= arr.w as i64 || y >= arr.h as i64 {
                        continue;
                    }
                    if let Some((c, k)) = f(d.0, d.1) {
                        for (v, c) in arr.px_mut(x as usize, y as usize).iter_mut().zip(c) {
                            *v = (f64::from(*v) * (1.0 - k) + c * k) as f32;
                        }
                    }
                }
            }
        };
        // the cracks run in from both sides, further with every bite, and heal in the end
        let long = [
            (TEETH[2], 0.26),
            (JAM, 0.30),
            (JAM + 1.5, 0.12),
            (JAM + 2.5, 0.12),
            (JAM + 3.4, 0.12),
            (LAST, 0.35),
        ]
        .iter()
        .filter(|c| run.cut.is_none_or(|cut| c.0 < cut.0))
        .map(|&(at, k)| k * ss(0.0, 0.5, q - at))
        .sum::<f64>();
        let left = 1.0 - ss(0.5 * PRINT, 0.75 * PRINT, q);
        if left > 0.0 {
            each(&mut |x, y| {
                let near = (0..4).fold(9.0_f64, |near, i| {
                    let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                    let from = [-0.10, 0.12, 0.42, -0.46][i as usize];
                    let u = 1.0 - side * x;
                    if u > 1.1 * long * [1.0, 0.92, 0.7, 0.62][i as usize] * left {
                        return near;
                    }
                    // a broken line
                    let s = u * 5.0 + 3.0;
                    let knee = |n: f64| 0.34 * (rnd(51, (n * 8.0) as u64 + i as u64 * 131) - 0.5);
                    let y0 = from + knee(s.floor()) + (knee(s.floor() + 1.0) - knee(s.floor())) * (s - s.floor());
                    let off = (y - y0) * ry;
                    // white, with its shade below it
                    near.min(if off < 0.8 { off.abs() } else { off })
                });
                match near {
                    v if v < 0.8 => Some((WHITE, 0.95)),
                    v if v < 1.8 => Some((CRACK, 0.55)),
                    _ => None,
                }
            });
        }
        let flash = |at: f64, k: f64| {
            if q >= at {
                k * (1.0 - (q - at) / 0.9).max(0.0)
            } else {
                0.0
            }
        };
        let k = flash(JAM, 0.8).max(flash(LAST, 0.9)).max(flash(TEETH[2], 0.4));
        if k > 0.05 && run.since(q).is_none() {
            each(&mut |_, _| Some((GLASS, k)));
        }
    }

    fn beard(&self, t: f64) -> Option<Tug> {
        let t = self.clock(t);
        let (r, q) = self.past(t)?;
        let (cut, bitten) = match r.since(q) {
            Some((u, _)) => (Some(u), r.cut.is_some_and(|c| c.0 >= TEETH[0])),
            None => (None, q >= TEETH[0]),
        };
        let caught = 5.7;
        if cut.is_none() && (CLANK..LAST + 0.3).contains(&q) {
            let [x, z] = ring(r.side * (NIP + 0.03), 0.04);
            return Some(Tug {
                pin: (q >= caught).then_some([x, z, TOP + 0.02]),
                taut: 0.95 * ss(caught, 6.6, q),
                floor: TOP,
                ..Tug::default()
            });
        }
        let u = cut.unwrap_or(q - LAST);
        if !bitten || u >= REGROWN {
            return None;
        }
        Some(Tug {
            length: STUMP + (1.0 - STUMP) * ss(0.2 * REGROWN, REGROWN, u),
            torn: 1.0 - ss(0.35 * REGROWN, 0.9 * REGROWN, u),
            ..Tug::default()
        })
    }

    fn out(&self, t: f64) -> bool {
        let t = self.clock(t);
        self.instrument(t, [0.0; 2]).is_some()
            || self
                .now(t)
                .is_some_and(|(r, q)| (0.0..CLANK).contains(&q) && r.since(q).is_none() && t < self.t_ko)
    }

    fn lasts(&self, t: f64) -> bool {
        self.runs.last().is_some_and(|r| self.clock(t) < r.over)
    }

    fn room(&self, t: f64) -> f64 {
        let Some((r, q, _)) = self.machine(self.clock(t)) else {
            return 1.0;
        };
        let back = r.since(q).map_or(ss(SINKS[0], CLOSES[1], q), |(u, _)| ss(0.5, 3.0, u));
        1.0 - (1.0 - DIM) * ss(0.0, 2.0, q) * (1.0 - back)
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bow_clank" => Some(0.8),
            "bow_tooth" => Some(0.45),
            "bow_crunch" if e.i(3) == 1 => Some(1.7),
            "bow_crunch" => Some(2.6),
            "bow_mesh" => Some(0.8),
            "bow_free" => Some(1.0),
            "bow_shut" => Some(0.6),
            _ => None,
        }
    }

    /// The amber light that spills on the canvas round the hole, and the greasy print after it.
    fn paint(&self, p: &PictureCtx, col: &mut [V3], _ic: &[V3], c: &CanvasCtx<'_>) {
        let dark = p.dark_floor();
        if let Some((_, _, m)) = self.machine(self.clock(c.t)) {
            // the light by how far from the hole it is
            const REACH: f64 = 0.8;
            let falls: [f64; 128] = std::array::from_fn(|i| {
                let far = REACH * i as f64 / 128.0;
                m.open * (0.42 + 0.25 * m.flare.min(1.0)) * dmath::exp(-far * (4.2 - 1.2 * dark))
            });
            for (j, col) in col.iter_mut().enumerate() {
                let q = m.off_floor(xz([c.sxp[j], c.szp[j]]));
                if !near(q) {
                    continue;
                }
                let far = outside(q);
                if !(0.0..REACH).contains(&far) {
                    continue;
                }
                let b = BAYER[c.ys[j] % 4][c.xs[j] % 4] - 0.5;
                let k = falls[(far / REACH * 128.0) as usize];
                let k = ((k * 6.0 + b).round() / 6.0).clamp(0.0, 0.75);
                let bright = 0.45 + 0.55 * ((col[0] + col[1] + col[2]) / 420.0).min(1.0);
                *col = mix(*col, AMBER.map(|v| v * bright.max(0.62 * dark)), k);
            }
        }
        let Some((r, q)) = self.past(c.t) else {
            return;
        };
        let (from, clean) = match r.cut {
            Some((at, Cut::Freed(n))) => (at + FREED[1][0], n > 0),
            Some((at, Cut::Broken)) => (at + BROKEN[1][0], at >= TEETH[0]),
            None => (CLOSES[0], true),
        };
        let left = 1.0 - ss(0.25 * PRINT, PRINT, q);
        if !clean || q < from || left <= 0.0 || c.t >= self.t_ko {
            return;
        }
        // grease shows as a stain on a light floor, as a dull shine on a dark one
        let (tone, most) = if dark > 0.5 {
            ([150.0, 122.0, 90.0], 0.52)
        } else {
            (GREASE, 0.48)
        };
        for (j, col) in col.iter_mut().enumerate() {
            let at = xz([c.sxp[j], c.szp[j]]);
            let at = [r.side * at[0] - NIP, at[1]];
            if !near(at) || left <= BAYER[c.ys[j] % 4][c.xs[j] % 4] {
                continue;
            }
            let k = print(at);
            if k > 0.0 {
                *col = mix(*col, tone, most * k);
            }
        }
    }

    fn items(&self, _p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, u32)> {
        let t = self.clock(f.t);
        let mut out = Vec::new();
        let Some((r, q)) = self.now(t) else {
            return out;
        };
        let deep = |k: usize| {
            let at = xz(f.fs[k].p);
            px(f.cam, at[0], at[1], R_BALL).1
        };
        let front = px(f.cam, 0.0, 4.0, 1.0).1 - 1.0;
        if self.machine(t).is_some() {
            out.push((1e4, PIT));
            out.push((1e4 - 1.0, TUFT));
        }
        let own = xz(f.fs[self.k].p);
        if self.instrument(t, own).is_some() {
            out.push((deep(self.k) + 0.01, HELD));
            out.push((deep(self.k) - 0.02, HUB));
        }
        let st = &f.fs[1 - self.k];
        if t <= self.t_ko && st.vis && self.ringed(t) {
            let w = px(f.cam, xz(st.p)[0], xz(st.p)[1], R_BALL + st.lift).1 - st.air_bias;
            out.push((w - 0.03, RIM));
            if r.holds(q) {
                out.push((w - 0.05, BITE));
            }
            out.push((w - 0.07, HEALTH));
        }
        if q >= 0.0 {
            out.push((front + 0.5, BITS));
            out.push((front, WORDS));
        }
        out
    }

    fn draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, which: u32) {
        let t = self.clock(f.t);
        let Some((r, q)) = self.now(t) else {
            return;
        };
        let own = xz(f.fs[self.k].p);
        let st = &f.fs[1 - self.k];
        let foe = xz(st.p);
        let shape = [st.sx.unwrap_or(1.0), st.sy.unwrap_or(1.0)];
        // the hall's light on the wheels: most of what they are lit by is their own
        let hall = |at: [f64; 2]| lamp(f, [at[0], at[1], TOP]).map(|v| 0.45 + 0.62 * v);
        match which {
            PIT => {
                if let Some((_, _, m)) = self.machine(t) {
                    m.draw(f.cam, fr, hall([0.0; 2]), &self.shades(q, r, &m, foe, shape));
                }
            }
            HELD => {
                if let Some((a, b)) = self.instrument(t, own) {
                    self.smear(f.cam, fr, r, t, own);
                    within(fr, clock::room(f.cam, [a, b]), |arr| {
                        clock::oboe_in(arr, f.cam, a, b, r.side, 1.0);
                    });
                }
            }
            HUB => {
                let shaft = self.shaft(r, t);
                let noon = dmath::atan2(shaft[1] - own[1], shaft[0] - own[0]);
                let y = R_BALL + f.fs[self.k].lift;
                within(fr, clock::room(f.cam, [[own[0], own[1], y]]), |arr| {
                    clock::hub(arr, f.cam, own, y, noon);
                });
            }
            RIM | BITE | HEALTH => {
                let (c, z) = px(f.cam, foe[0], foe[1], R_BALL + st.lift);
                let rp = R_BALL * f.cam.f / z * st.scale;
                let c = (c.0, c.1 + rp * (1.0 - shape[1]));
                let r = (rp * shape[0], rp * shape[1]);
                match which {
                    RIM => self.rim(p, fr, t, (c, r), z),
                    BITE => {
                        if let Some((_, _, m)) = self.machine(t) {
                            m.bite(f.cam, fr, hall(foe), (c, (r.0 + RIM_OUT, r.1 + RIM_OUT)), z - 0.06);
                        }
                    }
                    _ => self.health(p, fr, t, (c, r), z - 0.08),
                }
            }
            TUFT => {
                if let Some((_, _, m)) = self.machine(t) {
                    self.tuft(f.cam, fr, r, q, &m);
                }
            }
            BITS => self.bits(f.cam, fr, r, q),
            _ => self.words(f.cam, fr, r, q),
        }
    }
}

impl Works {
    /// Whether the enemy's health is drawn round its squeezed glass at `t`, in place of the round ring every ball has.
    fn ringed(&self, t: f64) -> bool {
        self.now(t)
            .is_some_and(|(r, q)| (CLANK..LAST + ROUND_AGAIN).contains(&q) && r.since(q).is_none_or(|(u, _)| u < 1.2))
    }

    /// The enemy's health ring, squeezed with its glass (middle `c`, half as wide and high as `r`, `z` deep): the same
    /// colours as the round one, so that it stays the same fighter between the wheels.
    fn rim(&self, p: &PictureCtx, fr: &mut Frame, t: f64, (c, r): (P2, P2), z: f64) {
        let k = 1 - self.k;
        let col = p.col[k];
        let q = self.now(t).map_or(0.0, |n| n.1);
        let hp = |t: f64| (p.hp_at(k, t) / 100.0).clamp(0.0, 1.0);
        let (now, was) = (hp(t), hp((t - 0.45).max(self.t_fight)));
        let hot = [TEETH[2], JAM, LAST].iter().any(|at| (0.0..0.7).contains(&(q - at)));
        // the line in the middle of the band
        let (a, b) = (r.0 + 0.5 * RIM_OUT, r.1 + 0.5 * RIM_OUT);
        let (w, h) = ((a + RIM_OUT).ceil() as i64, (b + RIM_OUT).ceil() as i64);
        for y in c.1 as i64 - h..=c.1 as i64 + h {
            for x in c.0 as i64 - w..=c.0 as i64 + w {
                let d = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
                let far = dmath::hypot(d.0 / a, d.1 / b).max(1e-6);
                let slope = dmath::hypot(d.0 / (a * a), d.1 / (b * b)) / far;
                let off = (far - 1.0) / slope.max(1e-6);
                if off.abs() > 0.5 * RIM_OUT + 1.0 {
                    continue;
                }
                // how far round it is from the top, with the clock
                let round = (dmath::atan2(d.0 / a, -d.1 / b) / (2.0 * PI)).rem_euclid(1.0);
                let tone = if off.abs() > 0.5 * RIM_OUT {
                    RIM_INK
                } else if hot {
                    WHITE
                } else if round <= now {
                    let k = if off > 0.18 * RIM_OUT { 0.45 } else { 0.0 };
                    mix(col, pale(col), k)
                } else if round <= was {
                    [255.0, 84.0, 64.0]
                } else {
                    lost_colour(col)
                };
                set(fr, x, y, tone, z - 0.04);
            }
        }
    }

    /// The number of its health, at the foot of the glass, over the teeth.
    fn health(&self, p: &PictureCtx, fr: &mut Frame, t: f64, (c, r): (P2, P2), z: f64) {
        let hp = p.hp_at(1 - self.k, t) * p.hp_x;
        let s = format!("{}", (hp - 1e-6).ceil().max(0.0) as i64);
        let wide = s.len() as i64 * 6 - 1;
        let (x0, y0) = (
            (c.0 - wide as f64 / 2.0).round() as i64,
            (c.1 + r.1 - 10.0).round() as i64,
        );
        for y in y0 - 1..y0 + 8 {
            for x in x0 - 2..x0 + wide + 2 {
                let dark = mix(under(fr, x, y), RIM_INK, 0.75);
                set(fr, x, y, dark, z);
            }
        }
        let mut put = |x: i64, y: i64, c: V3| set(fr, x, y, c, z);
        word(&mut put, &s, (c.0, y0 as f64 + 3.5), 1, [CREAM, CREAM]);
    }

    /// The blow's swing: a crescent along the way its bell has just come, thin at its tail, in flat tones.
    fn smear(&self, cam: &Cam, fr: &mut Frame, r: &Run, t: f64, own: [f64; 2]) {
        const LONG: f64 = 0.055;
        const CUTS: i32 = 9;
        if r.clap || !r.t0.is_some_and(|t0| (t0 - SWING..t0 + 0.05).contains(&t)) {
            return;
        }
        let z = px(cam, own[0], own[1], R_BALL).1 + 0.02;
        // `u` of the way from its tail to the bell: its inner and its outer edge
        let edges = |u: f64| {
            let (a, b) = self.instrument(t - LONG * (1.0 - u), own)?;
            let on = |k: f64| {
                let p: V3 = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k);
                px(cam, p[0], p[1], p[2]).0
            };
            Some([on(0.98 - 0.30 * u * u), on(1.02)])
        };
        for i in 0..CUTS {
            let at = |i: i32| edges(f64::from(i) / f64::from(CUTS));
            let (Some(a), Some(b)) = (at(i), at(i + 1)) else {
                continue;
            };
            let (tone, solid) = match i {
                0..=2 => (SWOOSH[0], 0.55),
                3..=5 => (SWOOSH[1], 0.80),
                _ => (SWOOSH[2], 0.95),
            };
            quad([a[0], a[1], b[1], b[0]], [[0.0; 0]; 4], &mut |x, y, _| {
                set(fr, x, y, mix(under(fr, x, y), tone, solid), z);
            });
        }
    }

    /// What the wheels have of the beard: what comes out below the nip, then a tuft that goes round with the teeth.
    fn tuft(&self, cam: &Cam, fr: &mut Frame, r: &Run, q: f64, m: &Machine) {
        let teeth = turned(r.cut.map_or(q, |c| c.0.min(q))).min(4.0);
        if teeth <= 0.05 {
            return;
        }
        let z = px(cam, 0.0, 0.0, 0.0).1;
        let y = m.top() + 0.03;
        // a lock from `a` toward `b`, both on the floor, wavy, thin at its end
        let mut lock = |a: [f64; 2], b: [f64; 2], wave: f64, wide: f64| {
            let (p, e) = (px(cam, a[0], a[1], y).0, px(cam, b[0], b[1], y).0);
            let d = (e.0 - p.0, e.1 - p.1);
            let l = dmath::hypot(d.0, d.1).max(1e-6);
            let n = (-d.1 / l, d.0 / l);
            let steps = (l * 1.5).ceil() as i64;
            for pass in 0..2 {
                for i in 0..=steps {
                    let u = i as f64 / steps.max(1) as f64;
                    let s = wave * dmath::sin(u * 5.0 + wave) * u;
                    let w = (wide * (1.0 - 0.7 * u)).max(0.6);
                    let c = (p.0 + d.0 * u + n.0 * s, p.1 + d.1 * u + n.1 * s);
                    let reach = if pass == 0 { w + 1.0 } else { w };
                    let far = reach.ceil() as i64;
                    for v in -far..=far {
                        let v = v as f64;
                        if v.abs() > reach {
                            continue;
                        }
                        let col = match pass {
                            0 => INK,
                            _ if v.abs() < 0.5 && i % 5 < 3 => HAIR[2],
                            _ if v < 0.0 => HAIR[0],
                            _ => HAIR[1],
                        };
                        set(fr, (c.0 + n.0 * v) as i64, (c.1 + n.1 * v) as i64, col, z);
                    }
                }
            }
        };
        if q < LAST && r.since(q).is_none() {
            let out = 0.17 * teeth;
            for (i, side) in [(0.0, -1.0), (1.0, 1.0), (2.0, 0.2)] {
                let a = m.on_floor([0.02, 0.10]);
                let b = m.on_floor([0.02 + 0.10 * side, 0.12 + out * (1.0 - 0.18 * i)]);
                lock(a, b, 1.6 * side, 2.2);
            }
        } else {
            // it goes round on the big wheel
            let back = m.turned - turned(r.cut.map_or(LAST, |c| c.0));
            for i in 0..3 {
                let a = m.on_rim(back + 0.25 * f64::from(i));
                let b = m.on_rim(back - 0.95 + 0.4 * f64::from(i));
                lock(a, b, 1.2, 2.0);
            }
        }
    }

    /// Everything that flies: sparks where the teeth meet, splinters of glass, grease, dust from under its feet.
    fn bits(&self, cam: &Cam, fr: &mut Frame, r: &Run, q: f64) {
        let z = px(cam, 0.0, 4.0, 1.0).1;
        let end = r.cut.map_or(f64::MAX, |c| c.0);
        let at = |u: f64, zz: f64, y: f64| px(cam, r.side * (NIP + u), zz, y).0;
        let mut dot = |p: P2, c: V3| set(fr, p.0.floor() as i64, p.1.floor() as i64, c, z);
        let secs = r.qs;
        // sparks: straight streaks that fall, from both wheels
        let mut spray = |t0: f64, seed: u64, n: u64, from: [f64; 3], fast: f64, life: f64| {
            let u = (q - t0) * secs;
            if u < 0.0 || t0 > end {
                return;
            }
            for i in 0..n {
                let v = |j: u64| rnd(seed, i * 11 + j);
                let life = life * (0.45 + 0.55 * v(0));
                if u > life {
                    continue;
                }
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let go = fast * (0.35 + 0.65 * v(1));
                let a = 2.0 * PI * v(2);
                let way = [side * (0.35 + 0.65 * v(3)), 0.8 * dmath::sin(a), 0.5 + 0.9 * v(4)];
                let slow = (1.0 - dmath::exp(-3.0 * u)) / 3.0;
                let spot = |s: f64| {
                    at(
                        from[0] + side * 0.06 + way[0] * go * s,
                        from[1] + way[1] * go * s,
                        (from[2] + way[2] * go * s - 5.5 * u * u).max(0.03),
                    )
                };
                let (p, b) = (spot(slow), spot((slow - 0.012 - 0.02 * v(5)).max(0.0)));
                let l = dmath::hypot(p.0 - b.0, p.1 - b.1).ceil().max(1.0);
                for j in 0..=l as i64 {
                    let s = j as f64 / l;
                    let young = u < 0.35 * life;
                    let c = if s < 0.35 && young {
                        WHITE
                    } else if s < 0.6 || young {
                        GOLD
                    } else {
                        HOT
                    };
                    dot((p.0 + (b.0 - p.0) * s, p.1 + (b.1 - p.1) * s), c);
                }
            }
        };
        spray(CLANK, 61, 10, [-0.02, 0.0, TOP], 2.6, 0.24);
        for (i, t0) in TEETH.into_iter().enumerate() {
            spray(t0, 62 + i as u64, 7 + 2 * i as u64, [0.0, 0.05, TOP], 2.6, 0.22);
        }
        spray(JAM, 66, 26, [0.04, -0.30, TOP], 5.5, 0.42);
        // the jammed teeth grind, more and more
        for i in 0..6_u32 {
            let t0 = JAM + 1.1 + 0.5 * f64::from(i);
            spray(
                t0,
                90 + u64::from(i),
                5 + 2 * u64::from(i),
                [0.04, -0.30, TOP],
                2.2 + 0.3 * f64::from(i),
                0.22,
            );
        }
        spray(LAST, 67, 44, [0.04, 0.0, TOP], 7.5, 0.55);
        spray(MESH, 68, 14, [0.0, 0.0, TOP], 3.5, 0.3);
        // splinters of glass turn as they fly and lie where they fall for a while; grease only falls
        let mut chips = |t0: f64, seed: u64, n: u64, from: [f64; 2], glass: bool| {
            let u = (q - t0) * secs;
            if u < 0.0 || u > 1.5 || t0 > end {
                return;
            }
            for i in 0..n {
                let v = |j: u64| rnd(seed, i * 13 + j);
                let a = 2.0 * PI * v(0);
                let go = 1.0 + 2.6 * v(1);
                let up = 2.2 + 2.2 * v(2);
                let lands = (up + (up * up + 22.0 * 0.6).sqrt()) / 11.0;
                let s = u.min(lands);
                let y = (0.6 + up * s - 5.5 * s * s).max(0.02);
                let p = at(from[0] + dmath::cos(a) * go * s, from[1] + dmath::sin(a) * go * s, y);
                if u > 0.9 + 0.6 * v(3) {
                    continue;
                }
                if glass {
                    let turn = v(4) * 6.0 + 14.0 * s;
                    let (c, sn) = (dmath::cos(turn), dmath::sin(turn));
                    let big = 1.4 + 1.8 * v(5);
                    for j in -4..=4_i32 {
                        for k in -4..=4_i32 {
                            let (x, y) = (f64::from(j), f64::from(k));
                            let (a, b) = (x * c + y * sn, (y * c - x * sn) * 1.7);
                            if a.abs() + b.abs() <= big + 1.0 {
                                let col = if a.abs() + b.abs() <= big {
                                    if a + b < 0.0 { WHITE } else { GLASS.map(|c| c * 0.82) }
                                } else {
                                    [58.0, 66.0, 104.0]
                                };
                                dot((p.0 + x, p.1 + y), col);
                            }
                        }
                    }
                } else {
                    for (j, k) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        dot((p.0 + f64::from(j), p.1 + f64::from(k)), GREASE);
                    }
                    dot(p, [150.0, 140.0, 160.0]);
                }
            }
        };
        chips(JAM, 71, 7, [0.04, -0.35], true);
        chips(LAST, 72, 13, [0.04, -0.1], true);
        chips(LAST, 73, 9, [0.0, 0.0], false);
        // the enemy's feet slip on the teeth
        let mut puffs = |t0: f64, seed: u64, n: u64, long: f64, spot: &dyn Fn(f64, f64) -> [f64; 3]| {
            let u = (q - t0) / long;
            if !(0.0..1.0).contains(&u) || t0 > end {
                return;
            }
            for i in 0..n {
                let (a, b) = (rnd(seed, i * 5), rnd(seed, i * 5 + 1));
                let [x, zz, y] = spot(a, u);
                let p = at(x, zz + 0.12 * (b - 0.5), y + 0.35 * u * b);
                let big = ((1.0 - u) * 2.6 * (0.5 + 0.5 * b)).round() as i64;
                for j in 0..big {
                    for k in 0..big {
                        dot(
                            (p.0 + j as f64, p.1 + k as f64),
                            if j + k < big { CREAM } else { [196.0, 184.0, 176.0] },
                        );
                    }
                }
            }
        };
        // the leaves meet: a puff all along the seam
        let shut = r.cut.map_or(CLOSES[1] - 0.2, |c| {
            c.0 + if c.1 == Cut::Broken { BROKEN[1][1] } else { FREED[1][1] } - 0.3
        });
        if r.cut.is_none() {
            puffs(shut, 81, 26, 1.6, &|a, u| {
                let s = if a < 0.5 { -1.0 } else { 1.0 };
                [
                    s * (0.05 + 0.5 * u * (0.4 + a)),
                    2.0 * (a * 7.3 - (a * 7.3).floor()) - 1.0,
                    0.05,
                ]
            });
        }
    }

    /// THOCK, CLANK, CRUNCH and CRUNCH!, or RRRIP.
    fn words(&self, cam: &Cam, fr: &mut Frame, r: &Run, q: f64) {
        let z = px(cam, 0.0, 4.0, 1.0).1 - 1.0;
        // nothing more is said once it is broken off or the fight is over
        let end = r.cut.map_or(f64::MAX, |c| c.0).min(r.q(self.t_ko));
        let mut say = |s: &str, t0: f64, life: f64, at: [f64; 2], sc: [i64; 2], ink: [V3; 2]| {
            let u = q - t0;
            if !(0.0..life).contains(&u) || t0 > end + 1e-6 {
                return;
            }
            let c = px(cam, r.side * at[0], at[1], 0.3).0;
            // it comes too big, rattles, and is eaten from below
            let big = if u < 0.35 { sc[1] } else { sc[0] };
            let rattle = (2.5 * dmath::exp(-u / 0.8) * dmath::sin(u * 9.0)).round();
            let foot = c.1 + 3.5 * big as f64 + 2.0;
            let gone = foot - ss(0.75 * life, life, u) * (7.0 * big as f64 + 5.0);
            let mut put = |x: i64, y: i64, c: V3| {
                if (y as f64) < gone {
                    set(fr, x, y, c, z);
                }
            };
            word(&mut put, s, (c.0 + rattle, c.1), big, ink);
        };
        if !r.clap {
            // farther back than the enemy flies, or it would stand on its glass
            say(
                "THOCK",
                0.0,
                2.6,
                [r.side * r.from[0], r.from[1].min(-CRADLE) - 1.55],
                [2, 3],
                [CREAM, GOLD],
            );
        }
        say("CLANK", CLANK, 2.6, [2.6, 1.4], [2, 3], [CREAM, GOLD]);
        // (above the wheels, but the number of the last hit stands there)
        let at = if r.q(self.t_ko) < LAST {
            [-1.7, 2.05]
        } else {
            [-0.95, -2.25]
        };
        say("CRUNCH", JAM, 3.6, at, [3, 4], [CREAM, GOLD]);
        say("CRUNCH!", LAST, 5.0, [-1.7, 2.05], [4, 5], [WHITE, HOT]);
        if let Some((at, Cut::Freed(teeth))) = r.cut {
            let s = if teeth > 0 { "RRRIP" } else { "WHIRR" };
            say(s, at, 4.0, [-0.6, 2.2], [3, 4], [WHITE, [255.0, 120.0, 104.0]]);
        }
    }
}
