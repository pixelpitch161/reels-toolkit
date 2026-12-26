//! What a blow knocks off a ball (the better version, r02 3.4 and 3.8): drops of its drink, which come down on the stains
//! they leave ([`spill::drops`]), and chips of its glass; and of a ball that pops the shards of all of it, and its
//! instrument, thrown out of its glass up at the lens. What is left of a blow that pops its ball flies on to the next
//! one as a lump of the drink, and a shot that a dome throws back flies home in ice ([`flung`]); a struck ball shakes the
//! last drops off. Glass is solid here, white where the light meets its edge: it
//! flies, falls and lies on the page for some turns, until it is swept away ([`SWEPT`]).
//!
//! All of it is what the *ball* loses, so no show can switch it off or change it: it goes by the blow alone ([`Took`]).
//! What flies low and what lies goes under the balls ([`under`]), the rest over them ([`over`]).

use bf_barfight::page::BALL_R;
use bf_core::dmath::{PI, TAU, cos, sin};

use super::air::{INK, WHITE, mix};
use super::geom::{angle, len, polar, rnd};
use super::hit::DOME;
use super::plot::{self, Mask, S};
use super::show;
use crate::camera::V3;
use crate::config::{lerp, ss};
use crate::img::Img;
use crate::page::balls::{Burst, Took, drawn_r};
use crate::page::glass::{self, NOMINAL};
use crate::page::lit::{World, glass_lamp};
use crate::page::{pose, spares, spill};

/// A piece of glass knocked off a ball. Lengths are in balls, times in seconds from when the ball is let go.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Chip {
    /// Which way it flies from the ball's middle, how far out it starts and how far it comes down.
    way: f64,
    from: f64,
    far: f64,
    /// How long it flies and how high.
    flies: f64,
    high: f64,
    /// How big it is, how it lies and how far it turns in the air (radians).
    r: f64,
    lies: f64,
    turns: f64,
    seed: u64,
}

/// How many chips a blow knocks off by its size, and how many shards a glass bursts into: any, and the last one of the
/// match.
const CHIPS: [u64; 3] = [0, 3, 7];
const SHARDS: (u64, u64) = (14, 18);
/// Glass that has lain on the page for some turns has lost its shine: from when to when that goes, in bars, and how much of
/// its light is left. (All of it bright, a match's last turns would glitter all over the page and nobody would find the balls.)
const DULLED: ((f64, f64), f64) = ((1.0, 3.5), 0.62);
/// What lies on the page does not stay for good, or a match's last turns would be fought on a rubbish heap: from when to when a
/// splinter shrinks away, in bars after its blow, the first of them and the last.
const SWEPT: [(f64, f64); 2] = [(3.0, 4.0), (7.0, 8.5)];
/// How long a popped ball's instrument is in the air, seconds, and when it starts to go.
const THROWN: (f64, f64) = (0.95, 0.80);
/// How many slabs a dome breaks into, and a block of ice; and their colour, dome's and ice's.
const SLABS: (u64, u64) = (13, 9);
const COLD: [V3; 2] = [[170.0, 222.0, 250.0], [196.0, 230.0, 250.0]];
/// How far up the screen a thing in the air is drawn for its height over the page, a share of it: a little, so that it
/// flies in a bow; most of its height shows in its shadow and its size, or it would hide the ball it left.
const BOW: f64 = 0.35;
/// How long the drink gushes out of a struck glass before it is drops, seconds; and its three blobs: how far out of the
/// ball's middle, how big, and how high (balls).
const GUSH: f64 = 0.09;
const BLOBS: [(f64, f64, f64); 3] = [(1.02, 0.33, 0.08), (1.30, 0.25, 0.15), (1.55, 0.18, 0.23)];

/// What flies on from one ball to the next ([`flung`]): a popped ball's drink is so many beats on its way, so high (balls);
/// a shot that a dome throws back so many.
const FLIES_ON: (f64, f64) = (1.0, 0.9);
const THROWN_BACK: f64 = 0.7;
/// The shot in ice that a dome throws back: its splinters, the last one first, how far behind the head each is, a share
/// of its way, and how big (balls).
const ICY: [(f64, f64); 3] = [(0.15, 0.20), (0.08, 0.32), (0.0, 0.50)];
/// The drops of a popped ball's drink that flies on: how far behind it, a share of its way, and how big (balls).
const LUMP: [(f64, f64); 4] = [(0.17, 0.11), (0.11, 0.17), (0.055, 0.25), (0.0, 0.40)];
/// The drops a struck ball shakes off itself: how many, from when to when they fly (seconds from when it starts), how
/// big, how far out they come down and how high (balls).
const SHAKEN: (u64, (f64, f64), f64, f64, f64) = (6, (0.03, 0.38), 0.10, 2.0, 0.35);

/// The chips the blow `b` knocks off its ball: mostly out of the side it is driven to.
fn chips(b: &Took) -> impl Iterator<Item = Chip> {
    let (seed, way, above) = (b.seed, b.way, b.above);
    let r = move |i: u64, k: u64| rnd(seed, 3000 + 16 * i + k);
    let n = if b.bursts() || b.shielded || b.from <= b.to {
        0
    } else {
        CHIPS[b.size as usize]
    };
    (0..n).map(move |i| Chip {
        way: if above {
            TAU * (i as f64 + r(i, 0)) / n as f64
        } else {
            way + 2.2 * (r(i, 0) - 0.5)
        },
        from: 1.0,
        far: 1.6 + 2.0 * r(i, 1),
        flies: 0.22 + 0.16 * r(i, 2),
        high: 0.38 + 0.69 * r(i, 3),
        r: 0.10 + 0.08 * r(i, 4),
        lies: TAU * r(i, 5),
        turns: 6.0 * (r(i, 6) - 0.5),
        seed: seed ^ (i * 131),
    })
}

/// The shards the glass breaks into that the blow `b` bursts: all round, farther the way it was driven.
fn shards(b: &Took) -> impl Iterator<Item = Chip> {
    let (seed, way, above) = (b.seed, b.way, b.above);
    let r = move |i: u64, k: u64| rnd(seed, 4000 + 16 * i + k);
    let n = match (b.bursts(), b.last) {
        (false, _) => 0,
        (true, false) => SHARDS.0,
        (true, true) => SHARDS.1,
    };
    (0..n).map(move |i| {
        let a = TAU * i as f64 / n as f64 + 0.5 * (r(i, 0) - 0.5);
        let ahead = if above || cos(a - way) > 0.0 { 1.2 } else { 0.85 };
        Chip {
            way: a,
            from: 0.6,
            far: (1.7 + 2.9 * r(i, 1)) * ahead,
            flies: 0.26 + 0.24 * r(i, 2),
            high: 0.77 + 1.3 * r(i, 3),
            r: 0.155 + 0.25 * r(i, 4),
            lies: TAU * r(i, 5),
            turns: 8.0 * (r(i, 6) - 0.5),
            seed: seed ^ (i * 137),
        }
    })
}

/// The slabs the dome or the block of ice `b` bursts into: they fly from its rim, farther the way the blow drove, and
/// stay lying.
fn slabs(b: &Burst) -> impl Iterator<Item = Chip> {
    let (seed, way, ice) = (b.seed, b.way, b.ice);
    let r = move |i: u64, k: u64| rnd(seed, 5000 + 16 * i + k);
    let (n, from) = if ice { (SLABS.1, 1.0) } else { (SLABS.0, 0.92 * DOME) };
    (0..n).map(move |i| {
        let a = TAU * i as f64 / n as f64 + 0.4 * (r(i, 0) - 0.5);
        let ahead = match way {
            Some(way) if cos(a - way) > 0.0 => 1.25,
            Some(_) => 0.8,
            None => 1.0,
        };
        Chip {
            way: a,
            from,
            far: from * (1.0 + (0.35 + 0.70 * r(i, 1)) * ahead),
            flies: 0.26 + 0.16 * r(i, 2),
            high: 0.54 + 0.61 * r(i, 3),
            r: 0.18 + 0.20 * r(i, 4),
            lies: TAU * r(i, 5),
            turns: 7.0 * (r(i, 6) - 0.5),
            seed: seed ^ (i * 149),
        }
    })
}

/// How the frame lays the page: how many pixels a ball is, and how thick its lines are.
#[derive(Clone, Copy)]
pub(crate) struct Scale {
    pub(crate) rp: f64,
    pub(crate) line: f64,
    /// How lit the room is.
    pub(crate) room: f64,
}

impl Scale {
    /// The frame's of the world `w`.
    pub(super) fn of(w: &World) -> Scale {
        let rp = drawn_r(w.d.z());
        Scale {
            rp,
            line: (rp / NOMINAL).max(0.7),
            room: glass_lamp(w.dim),
        }
    }
}

/// Every dome and block of ice that has burst by now, where no show draws it: its ball's middle on the screen and how
/// long ago that was.
fn burst(w: &World, mut f: impl FnMut(&Burst, S, f64)) {
    let d = w.d;
    for b in d.pic.scene.lives.burst() {
        let free = w.now - b.t;
        if free > 0.0 && !show::wears(d, b.turn) {
            let [x, y] = d.m().place(b.ball, b.t);
            f(b, d.at(x, y), free);
        }
    }
}

/// Every blow that has let its ball go by now, with where the ball's middle was then on the screen, how long ago that was,
/// its side's colour and how a frame draws it.
fn each(w: &World, mut f: impl FnMut(usize, &Took, S, f64, V3, Scale)) {
    let (d, scale) = (w.d, Scale::of(w));
    for (i, ball) in d.m().balls.iter().enumerate() {
        let col = glass::worn_colour(d.color(ball.side));
        for b in d.pic.scene.lives.took(i) {
            let (c, free) = (d.at(b.at.0, b.at.1), w.now - b.t - b.held);
            if free > 0.0 && !b.shielded {
                f(i, b, c, free, col, scale);
            }
        }
    }
}

/// The screen point `far` balls from the ball at `c` the way `way`, through the zoom `z`: as far over the page as the
/// stains lie, whatever size the balls are drawn at.
fn out(c: S, way: f64, far: f64, z: f64) -> S {
    polar(c, way, far * BALL_R * z)
}

/// What lies on the page by now and the chips flying low over it, drawn into `arr` under the balls of the world `w`.
pub(crate) fn under(arr: &mut Img<f32>, w: &World) {
    let (z, bar) = (w.d.z(), w.d.bar());
    // (how much is left of a splinter that has lain there for `free` seconds)
    let swept = |chip: &Chip, free: f64| {
        let k = rnd(chip.seed, 91);
        let [first, last] = SWEPT;
        1.0 - ss(lerp(first.0, last.0, k), lerp(first.1, last.1, k), free / bar)
    };
    // (how lit what has lain there for `free` seconds still is)
    let dulled = |scale: Scale, free: f64| {
        let ((from, to), left) = DULLED;
        Scale {
            room: scale.room * lerp(1.0, left, ss(from, to, free / bar)),
            ..scale
        }
    };
    each(w, |_, b, c, free, col, scale| {
        let scale = dulled(scale, free);
        for chip in chips(b) {
            glint(arr, &chip, c, free, mix(col, WHITE, 0.25), scale, z, swept(&chip, free));
        }
        for shard in shards(b).filter(|s| free >= s.flies) {
            glint(
                arr,
                &shard,
                c,
                free,
                mix(col, WHITE, 0.22),
                scale,
                z,
                swept(&shard, free),
            );
        }
    });
    let scale = Scale::of(w);
    burst(w, |b, c, free| {
        for slab in slabs(b).filter(|s| free >= s.flies) {
            glint(
                arr,
                &slab,
                c,
                free,
                COLD[usize::from(b.ice)],
                dulled(scale, free),
                z,
                swept(&slab, free),
            );
        }
    });
}

/// What flies over the balls of the world `w`, drawn into `arr`: drops, shards, a popped ball's instrument, the slabs
/// of a dome.
pub(crate) fn over(arr: &mut Img<f32>, w: &World) {
    let (d, z) = (w.d, w.d.z());
    let scale = Scale::of(w);
    flung(arr, w, scale);
    shaken(arr, w, scale);
    burst(w, |b, c, free| {
        for slab in slabs(b).filter(|s| free < s.flies) {
            glint(arr, &slab, c, free, COLD[usize::from(b.ice)], scale, z, 1.0);
        }
    });
    each(w, |i, b, c, free, col, scale| {
        let wet = mix(col, [0.0; 3], 0.05);
        for shard in shards(b).filter(|s| free < s.flies) {
            glint(arr, &shard, c, free, mix(col, WHITE, 0.22), scale, z, 1.0);
        }
        if free < GUSH && !b.above && !b.bursts() && b.from > b.to {
            let off = (w.balls.iter().zip(&w.stances))
                .find(|(ball, _)| ball.ball == i)
                .map_or((0.0, 0.0), |(_, s)| s.off);
            let c = (c.0 + off.0 * scale.rp, c.1 + off.1 * scale.rp);
            for (n, (far, r, high)) in BLOBS.into_iter().enumerate() {
                let at = polar(
                    polar(c, b.way, far * scale.rp),
                    b.way + PI / 2.0,
                    0.08 * scale.rp * [-1.0, 1.0][n % 2],
                );
                let r = r * (1.0 - 0.4 * free / GUSH);
                drop(arr, at, high * scale.rp, r * scale.rp, b.way, 1.66, wet, scale);
            }
        }
        for one in spill::drops(b) {
            let u = free / one.flies;
            if u < 1.0 {
                let from = if b.bursts() { 0.5 } else { 0.9 };
                let at = out(c, one.way, from + (one.far - from) * u, z);
                let high = 4.0 * one.high * u * (1.0 - u) * scale.rp;
                // (its tail follows it, up and over)
                let tilt = -0.25 * (1.0 - 2.0 * u);
                let (vx, vy) = (cos(one.way), sin(one.way) + tilt);
                let way = angle((0.0, 0.0), (vx, vy));
                drop(
                    arr,
                    at,
                    high,
                    1.08 * one.r * scale.rp,
                    way,
                    1.0 + 0.54 * len(vx, vy),
                    wet,
                    scale,
                );
            }
        }
        let side = d.m().balls[i].side.index();
        if b.broke > 0 {
            // (it goes along with a ball that is knocked away)
            let place = d.pic.scene.lives.place(i, w.now);
            spares::toss(arr, w, side, d.at(place.0, place.1), free, scale);
        }
        if b.popped && free < THROWN.0 {
            let u = free / THROWN.0;
            let size = 1.0 + 2.0 * sin((1.15 * u).min(1.0) * PI / 2.0);
            let up = (5.8 * u - 2.3 * u * u) * scale.rp;
            let ahead = if b.above { 0.0 } else { cos(b.way) };
            let at = (c.0 + (2.7 * ahead - 0.77) * u * scale.rp, c.1 + 1.15 * u * scale.rp);
            glass::bare(
                arr,
                &d.pic.scene.instruments[side],
                (at.0, at.1 - up),
                size * scale.rp,
                0.4 + 7.2 * u,
                (4.0 * scale.line + 0.35 * up, 6.0 * scale.line + 1.25 * up),
                1.0 - ss(THROWN.1, THROWN.0, free),
                scale.room,
            );
        }
    });
}

/// What flies on from one ball of the world `w` to the next, drawn into `arr`: what was left in a popped ball, in one lump
/// with splinters of its glass in it, dripping; and the shot that a dome throws back at its shooter, in ice.
fn flung(arr: &mut Img<f32>, w: &World, scale: Scale) {
    let d = w.d;
    let beat = d.bar() / 4.0;
    for f in d.pic.scene.lives.flung() {
        let long = beat * if f.back { THROWN_BACK } else { FLIES_ON.0 };
        let u = 1.0 - (f.t - w.now) / long;
        if !(0.0..1.0).contains(&u) {
            continue;
        }
        let a = &d.m().balls[f.from];
        let [p, q] = [f.from, f.to].map(|i| d.m().place(i, f.t)).map(|[x, y]| d.at(x, y));
        let way = angle(p, q);
        // (from the rim of the dome, or out of the middle of the burst, to the rim of the next)
        let far = len(q.0 - p.0, q.1 - p.1) - scale.rp;
        let first = if f.back { DOME * scale.rp } else { 0.0 };
        let at = |u: f64| polar(p, way, first + (far - first) * u.max(0.0));
        if f.back {
            let cold = COLD[0];
            for (i, (late, r)) in ICY.into_iter().enumerate() {
                let v = u - late;
                if v > 0.0 {
                    let turn = 9.0 * v + i as f64;
                    let seed = f.seed + i as u64;
                    slab(
                        arr,
                        at(v),
                        0.5 * scale.rp,
                        r * scale.rp,
                        turn,
                        cold,
                        seed,
                        scale.line,
                        scale.room,
                    );
                }
            }
            continue;
        }
        let wet = mix(glass::worn_colour(d.color(a.side)), [0.0; 3], 0.05);
        let high = |u: f64| 4.0 * FLIES_ON.1 * u * (1.0 - u) * scale.rp;
        for (late, r) in LUMP {
            let v = u - late;
            if v > 0.0 {
                // (it wobbles as it flies)
                let long = 1.3 + 0.15 * sin(TAU * 3.0 * v);
                drop(arr, at(v), high(v), r * scale.rp, way, long, wet, scale);
            }
        }
        for i in 0..3_u64 {
            let r = |k: u64| rnd(f.seed, 10 * i + k);
            let on = polar(at(u), TAU * (i as f64 + r(0)) / 3.0, 0.30 * scale.rp);
            let (turn, size) = (TAU * r(1) + 6.0 * u, (0.12 + 0.07 * r(2)) * scale.rp);
            let col = mix(wet, WHITE, 0.45);
            slab(
                arr,
                on,
                high(u) + 0.2 * scale.rp,
                size,
                turn,
                col,
                f.seed + i,
                scale.line,
                scale.room,
            );
        }
    }
}

/// The drops the struck balls of the world `w` shake off themselves ([`pose::shaken`]), drawn into `arr`.
fn shaken(arr: &mut Img<f32>, w: &World, scale: Scale) {
    let (n, (from, to), r, far, high) = SHAKEN;
    let (d, z) = (w.d, w.d.z());
    for ball in &w.balls {
        let Some((t, turn)) = pose::shaken(d, ball.ball, w.now).filter(|s| (from..to).contains(&s.0)) else {
            continue;
        };
        let at = d.pic.scene.lives.place(ball.ball, w.now);
        let (c, u) = (d.at(at.0, at.1), (t - from) / (to - from));
        let wet = mix(glass::worn_colour(d.color(ball.side)), [0.0; 3], 0.05);
        let seed = d.m().seed ^ (turn as u64 * 8111 + ball.ball as u64);
        for i in 0..n {
            let k = |j: u64| rnd(seed, 7000 + 8 * i + j);
            let way = TAU * (i as f64 + 0.7 * k(0)) / n as f64;
            let on = out(c, way, 0.95 + (far * (0.8 + 0.4 * k(1)) - 0.95) * u, z);
            let up = 4.0 * high * u * (1.0 - u) * scale.rp;
            drop(arr, on, up, r * scale.rp * (0.8 + 0.5 * k(2)), way, 1.4, wet, scale);
        }
    }
}

/// The piece of glass `chip` in the colour `col`, `free` seconds after its ball at `c` was let go: in the air on its
/// way, turning, or where it lies, as much of it as is left (`left`).
#[allow(clippy::too_many_arguments)] // a splinter's own numbers
fn glint(arr: &mut Img<f32>, chip: &Chip, c: S, free: f64, col: V3, scale: Scale, z: f64, left: f64) {
    let u = (free / chip.flies).min(1.0);
    let at = out(c, chip.way, chip.from + (chip.far - chip.from) * u, z);
    let arc = 4.0 * u * (1.0 - u);
    let r = chip.r * (1.0 + 0.35 * arc) * scale.rp * left;
    if r < 0.9 {
        return;
    }
    if at.0 + 3.0 * r < 0.0
        || at.0 - 3.0 * r > arr.w as f64
        || at.1 + 3.0 * r < 0.0
        || at.1 - 4.0 * scale.rp > arr.h as f64
    {
        return;
    }
    slab(
        arr,
        at,
        arc * chip.high * scale.rp,
        r,
        chip.lies + chip.turns * u,
        col,
        chip.seed,
        scale.line,
        scale.room,
    );
}

/// A splinter of glass `r` pixels in radius round the screen point `at`, `high` pixels over the page, turned by `turn`:
/// three to five corners, white along its upper left edge, darker along the other, its shadow on the page under it.
#[allow(clippy::too_many_arguments)] // a splinter's own numbers
pub(super) fn slab(arr: &mut Img<f32>, at: S, high: f64, r: f64, turn: f64, col: V3, seed: u64, line: f64, room: f64) {
    let k = |i: u64| rnd(seed, 60 + i);
    let n = 3 + (3.0 * k(0)) as u64;
    let shape = |c: S| -> Vec<S> {
        (0..n)
            .map(|i| {
                let a = turn + TAU * i as f64 / n as f64;
                let (p, q) = (a + 0.6 * (k(10 + i) - 0.5), a + 0.6 * (k(20 + i) - 0.5));
                (
                    c.0 + cos(p) * r * (0.6 + 0.55 * k(30 + i)),
                    c.1 + sin(q) * r * (0.5 + 0.5 * k(40 + i)),
                )
            })
            .collect()
    };
    plot::poly(
        arr,
        &shape((at.0 + 1.5 * line + 0.3 * high, at.1 + 2.0 * line + 0.55 * high)),
        [0.0; 3],
        0.45,
    );
    let pts = shape((at.0, at.1 - BOW * high));
    let Some(mut on) = Mask::round(&pts, 2.0, (arr.w, arr.h)) else {
        return;
    };
    on.poly(&pts);
    let (face, dark) = (mix(col, WHITE, 0.35), mix(col, [0.0; 3], 0.25));
    on.paint(arr, |on, x, y| {
        let tone = match (on.has(x, y), on.has(x - 1, y - 1), on.has(x + 1, y + 1)) {
            (true, false, _) => WHITE,
            (true, true, false) => dark,
            (true, true, true) => face,
            _ if on.beside(x, y) => INK,
            _ => return None,
        };
        Some(tone.map(|c| c * room))
    });
}

/// A drop of drink of the colour `col`, `r` pixels in radius, over the screen point `at`, `high` pixels up, flying the
/// way `way` and `long` times as long as wide: ink round it, a pale upper edge, a white glint, its shadow on the page.
#[allow(clippy::too_many_arguments)] // a drop's own numbers
pub(super) fn drop(arr: &mut Img<f32>, at: S, high: f64, r: f64, way: f64, long: f64, col: V3, scale: Scale) {
    let r = r.max(1.3);
    let oval = |c: S, a: f64, b: f64| -> Vec<S> {
        (0..14)
            .map(|i| {
                let t = TAU * f64::from(i) / 14.0;
                let (x, y) = (a * cos(t), b * sin(t));
                (c.0 + x * cos(way) - y * sin(way), c.1 + x * sin(way) + y * cos(way))
            })
            .collect()
    };
    let under = (at.0 + scale.line + 0.3 * high, at.1 + 2.0 * scale.line + 0.55 * high);
    plot::poly(arr, &oval(under, 0.9 * r, 0.7 * r), [0.0; 3], 0.42);
    let c = (at.0, at.1 - BOW * high);
    let pts = oval(c, r * long, r / long.sqrt());
    let Some(mut on) = Mask::round(&pts, 2.0, (arr.w, arr.h)) else {
        return;
    };
    on.poly(&pts);
    let pale = mix(col, WHITE, 0.55);
    let shine = (c.0 - 0.35 * r, c.1 - 0.30 * r);
    on.paint(arr, |on, x, y| {
        let tone = if on.has(x, y) {
            let (dx, dy) = (f64::from(x) + 0.5 - shine.0, f64::from(y) + 0.5 - shine.1);
            if r >= 2.2 && dx * dx + dy * dy < 0.9 * (r / 3.0).max(1.0) {
                WHITE
            } else if on.has(x - 1, y - 1) {
                col
            } else {
                pale
            }
        } else if on.beside(x, y) {
            INK
        } else {
            return None;
        };
        Some(tone.map(|c| c * scale.room))
    });
}
