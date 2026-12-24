//! What a ball wears while something lasts that is not a blow (the better version, r02 3.6 and r10 3.3), in the hand the
//! strikes are drawn in: hard edges, one ink outline, the ordered dither. Each can be named from a still picture:
//!
//! | The ball is | What stands on it |
//! | --- | --- |
//! | under a dome | a glass dome over all of its mat; cracks run over it as a blow lands on it |
//! | frozen | a block of ice with snow at its foot, a blue fermata over it: hold |
//! | about to lose its turn | a whole-bar rest over it |
//! | trapped (damage is left on it) | a round note with a burning flag on its mat's corner, an arc that runs down |
//! | weakened | grey arrows that sink beside it, then a big *p*: soft |
//! | low, a fifth of its drink or less | a ring in its colour that runs out on every beat, two drops of sweat |
//! | getting HP back | drink poured in from above |
//! | a winner | gold stars round it on the beat; two or three of them clink glasses |
//! | letting go | a small star at its rim and two puffs, after its colour lay on the paper round it |
//!
//! What a fighter's show draws of its own (`wears`) is left out here. What lies under the ball ([`under`]) is drawn
//! before the balls, the rest over them ([`over`]). A dome and a block of ice burst with the blow or the thaw that ends
//! them: [`super::litter`] has their pieces.

use bf_barfight::Play;
use bf_barfight::world::StatusKind;
use bf_core::dmath::{PI, TAU, atan2, cos, sin};

use super::air::{INK, WHITE, heats, mix, puff};
use super::burst::{self, Star};
use super::fx::{DUST, Fx, Tint};
use super::geom::{eo, len, polar, rnd};
use super::hit::DOME;
use super::litter::{Scale, drop};
use super::plot::{self, Mask, S};
use crate::camera::V3;
use crate::config::{W, ease, ss};
use crate::img::Img;
use crate::page::balls::{self, POURS, State};
use crate::page::glass::{self, grain, steps};
use crate::page::lit::{World, lifted};
use crate::page::{Draw, Leaves, pose};

/// Glass and ice as they tint what is under them, their lit edge, and the line of cold colour inside it.
const GLASS: V3 = [214.0, 240.0, 255.0];
const EDGE: V3 = [236.0, 250.0, 255.0];
const COLD: V3 = [110.0, 190.0, 236.0];
/// How long after a blow a dome's cracks are there, seconds.
const CRACKS: f64 = 0.034;
/// The block of ice: its body, its shaded edge, and how far its corners are out.
const BLOCK: V3 = [150.0, 206.0, 238.0];
const SHADED: V3 = [96.0, 168.0, 220.0];
const CORNERS: (f64, f64) = (1.30, 1.48);
/// A fermata's blue, a trap's red as it blinks, the grey of what is weak, a winner's gold.
const HOLD: V3 = [30.0, 98.0, 184.0];
const HOT: V3 = [255.0, 60.0, 40.0];
const WEAK: V3 = [150.0, 142.0, 158.0];
const GOLD: V3 = [255.0, 206.0, 70.0];
/// The cream edge a sign has round its ink, so that it reads on notes and stains too.
const CREAM: V3 = [255.0, 246.0, 226.0];
/// How far out the ring of a low ball runs on a beat, balls.
const CALLS: (f64, f64) = (1.80, 2.30);
/// From how much drink down a ball is about to go: it trembles and small ticks stand round it.
pub(crate) const GOING: f64 = 0.10;
/// Where the arc of a trap stands, and where the winners' stars do.
const FUSE: f64 = 1.80;
const STARS: f64 = 1.92;
/// The star at the rim of a ball that lets go: its size, its spikes, how far out it is, how long it is there; and how
/// long its puffs roll off, seconds.
const MUZZLE: (f64, usize, f64, f64) = (0.85, 8, 1.55, 0.07);
const PUFFS: f64 = 0.42;

/// A ball of the frame: its number, its place on the screen, how far it stands from there just now, its side's colour,
/// and how it is drawn.
#[derive(Clone, Copy)]
struct Of {
    ball: usize,
    c: S,
    off: S,
    col: V3,
    scale: Scale,
}

impl Of {
    /// The screen point (`x`, `y`) pixels from the ball's place, for a ball drawn as the paintings have it.
    fn at(&self, x: f64, y: f64) -> S {
        (self.c.0 + x * self.k(), self.c.1 + y * self.k())
    }
    /// The same from where it stands just now.
    fn on(&self, x: f64, y: f64) -> S {
        let p = self.at(x, y);
        (p.0 + self.off.0, p.1 + self.off.1)
    }
    /// How many pixels one of the paintings' is.
    fn k(&self) -> f64 {
        self.scale.rp / glass::NOMINAL
    }
}

/// Every ball standing on the page of the world `w`, where its mat lies.
fn standing(w: &World) -> Vec<Of> {
    let (d, scale) = (w.d, Scale::of(w));
    (w.balls.iter().zip(&w.stances))
        .map(|(b, s)| {
            let place = d.pic.scene.lives.place(b.ball, w.now);
            Of {
                ball: b.ball,
                c: d.at(place.0, place.1),
                off: (s.off.0 * scale.rp, s.off.1 * scale.rp),
                col: glass::worn_colour(d.color(b.side)),
                scale,
            }
        })
        .collect()
}

/// How far the state `what` of the ball `ball` has come, 0 to 1, where no show draws it; and when it began and ends.
fn state(w: &World, ball: usize, what: impl Fn(&State) -> bool) -> Option<(f64, f64, f64)> {
    let d = w.d;
    (d.pic.scene.lives.spans(ball))
        .filter(|sp| what(&sp.what) && !w.struck.wears(ball, sp.t0))
        .map(|sp| (sp.shown(d.p, d.bar() / 8.0), sp.t0, sp.t1))
        .filter(|s| s.0 > 0.0)
        .reduce(|a, b| if b.0 >= a.0 { b } else { a })
}

/// What a ball wears that lies under it, over its mat, drawn into `arr`: the block of ice it stands in, the ring that
/// says it is low; and the star at the rim of the one that lets go.
pub(crate) fn under(arr: &mut Img<f32>, w: &World) {
    for of in standing(w) {
        if let Some((shown, ..)) = state(w, of.ball, |s| *s == State::Frozen) {
            let pts = corners(&of, shown);
            let shadow: Vec<S> = pts.iter().map(|p| (p.0 + 3.0 * of.k(), p.1 + 4.0 * of.k())).collect();
            plot::poly(arr, &shadow, [0.0; 3], 0.4);
            solid(arr, &pts, BLOCK.map(|c| c * of.scale.room), of.scale.line);
        }
        if balls::low(w.d, of.ball, w.now) {
            calls(arr, w, &of);
        }
    }
    lets_go(arr, w);
}

/// The paper round the ball that shoots in the turn `k` takes its colour from its aim until it lets go: added to what
/// the shows draw, `fx`, in balls of `u` page units.
pub(super) fn aims(fx: &mut Fx, d: &Draw, k: usize, now: f64, u: f64) {
    let (m, go) = (d.m(), pose::lets_go(d, k));
    let turn = &m.turns[k];
    let Some(me) = (turn.ball.filter(|_| now < go + 0.3)).map(|i| d.pic.scene.lives.place(i, now)) else {
        return;
    };
    let there = ss(0.0, 0.25, now - turn.t_aim) * (1.0 - ss(0.0, 0.3, now - go));
    let col = mix(glass::worn_colour(d.color(turn.side)), WHITE, 0.45);
    if there > 0.0 {
        fx.out.aims.push(Tint {
            at: (me.0 / u, me.1 / u),
            r: (1.0, 2.3),
            col,
            k: 0.5 * there,
        });
    }
}

/// The ball that lets something fly: a small star at its rim, on the side the shot leaves by, and two puffs that roll
/// off beside it.
fn lets_go(arr: &mut Img<f32>, w: &World) {
    let (d, scale) = (w.d, Scale::of(w));
    let m = d.m();
    for (k, turn) in m.turns.iter().enumerate().take_while(|(_, turn)| turn.t_aim <= d.p) {
        let flies = matches!(d.pic.scene.ways[k].first(), Some(Leaves::Shooter));
        let stands = |i: &usize| w.balls.iter().any(|b| b.ball == *i);
        let shot = flies && !matches!(turn.play, Play::Lost | Play::Over) && !w.struck.unlaunched.contains(&k);
        let Some(me) = turn.ball.filter(|i| shot && stands(i)) else {
            continue;
        };
        let t = w.now - pose::lets_go(d, k);
        if !(0.0..PUFFS).contains(&t) {
            continue;
        }
        let (way, seed) = (pose::shot_way(d, k), m.seed ^ (k as u64 * 211 + 5));
        let me = d.pic.scene.lives.place(me, w.now);
        let at = polar(d.at(me.0, me.1), way, MUZZLE.2 * scale.rp);
        for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
            let u = t / PUFFS;
            let c = polar(at, way + side * 1.35, (0.35 + 0.55 * eo(u)) * scale.rp);
            let r = (0.16 + 0.20 * eo(u)) * scale.rp;
            puff(arr, c, r, DUST.map(|c| c * scale.room), u, seed + i as u64);
        }
        if t < MUZZLE.3 {
            let star = Star {
                at: (0.0, 0.0),
                r: MUZZLE.0,
                heat: heats(lifted(d.color(turn.side))),
                spikes: MUZZLE.1,
                way,
                t,
                round: false,
                cut: None,
                seed,
            };
            star.draw(arr, at, MUZZLE.0 * scale.rp);
        }
    }
}

/// The ring of a low ball: it runs out from its mat on every beat and thins away.
fn calls(arr: &mut Img<f32>, w: &World, of: &Of) {
    let beat = w.d.bar() / 4.0;
    let u = (w.now / beat).rem_euclid(1.0) / 0.55;
    if u < 1.0 {
        let (r, col) = (CALLS.0 + (CALLS.1 - CALLS.0) * eo(u), mix(of.col, WHITE, 0.15));
        let keep = 1.0 - ss(0.45, 1.0, u);
        let wide = 3.4 * of.k() * (1.0 - 0.5 * u);
        burst::wave(arr, of.c, r * of.scale.rp, wide, of.scale.line, &[col; 3], keep);
    }
}

/// What the balls of the world `w` wear over them, drawn into `arr`.
pub(crate) fn over(arr: &mut Img<f32>, w: &World) {
    let (d, now) = (w.d, w.now);
    let lives = &d.pic.scene.lives;
    let beat = d.bar() / 4.0;
    let all = standing(w);
    for &of in &all {
        let seed = d.m().seed ^ of.ball as u64;
        for h in lives.healed(of.ball).iter().filter(|h| !w.struck.wears(of.ball, h.t)) {
            pour(arr, &of, now - h.t, lives.drink(of.ball, now).0);
        }
        if balls::low(d, of.ball, now) {
            sweat(arr, &of, now / beat);
            if lives.drink(of.ball, now).0 <= GOING {
                ticks(arr, &of);
            }
        }
        if let Some((shown, ..)) = state(w, of.ball, |s| *s == State::Frozen) {
            block(arr, &of, shown);
            fermata(arr, of.at(0.0, -57.0), of.k() * ease(shown), of.scale.room);
        }
        if let Some((shown, t0, _)) = state(w, of.ball, |s| *s == State::Weakened) {
            weak(arr, &of, shown, now - t0, beat);
        }
        if let Some((shown, t0, t1)) = state(w, of.ball, |s| matches!(s, State::Pending(_))) {
            let by = (lives.spans(of.ball)).find_map(|sp| match sp.what {
                State::Pending(side) if sp.t0 == t0 => Some(side),
                _ => None,
            });
            let col = by.map_or(of.col, |side| glass::worn_colour(d.color(side)));
            trap(arr, &of, shown, (now - t0, t1 - t0), col, beat);
        }
        if let Some((up, cracks)) = domed(w, of.ball) {
            dome(
                arr,
                of.c,
                DOME * of.scale.rp * (0.6 + 0.4 * ease(up)),
                of.scale.line,
                of.scale.room,
            );
            if let Some(way) = cracks {
                crazed(arr, of.c, DOME * of.scale.rp, of.scale.line, way, seed);
            }
        }
        if let Some(t) = silent(w, of.ball) {
            bar_rest(arr, &of, ss(0.0, 0.10, t));
        }
        if balls::cheers(d, of.ball, now).is_some() {
            twinkles(arr, &of, now / beat);
        }
    }
    clink(arr, w, &all);
}

/// The dome over the ball `ball`, where no show draws it: how far it has come up, 0 to 1, and the way the blow goes that
/// is cracking it. It stands until the blow it takes lets the ball go.
fn domed(w: &World, ball: usize) -> Option<(f64, Option<f64>)> {
    let d = w.d;
    let lives = &d.pic.scene.lives;
    let blow = (lives.took(ball).iter()).find(|b| b.shielded && (b.t..b.t + b.held.max(CRACKS)).contains(&w.now));
    (lives.spans(ball))
        .filter(|sp| sp.what == State::Shield && !w.struck.wears(ball, sp.t0) && sp.t0 <= d.p)
        .find(|sp| d.p < sp.t1 || blow.is_some_and(|b| b.t == sp.t1))
        .map(|sp| {
            // (the old drawing of a shield has drawn it up by the one)
            let up = if w.struck.draws(sp.turn) {
                ((d.p - sp.t0) / (d.bar() / 16.0)).clamp(0.0, 1.0)
            } else {
                1.0
            };
            (up, blow.filter(|b| w.now - b.t >= CRACKS).map(|b| b.way))
        })
}

/// How long the ball `ball` has been silent on the beat it would have shot on, seconds: it was frozen and sits the turn
/// out. `None` while it has not, or a bar after.
fn silent(w: &World, ball: usize) -> Option<f64> {
    let bar = w.d.bar();
    (w.d.m().turns.iter())
        .filter(|t| (t.status.iter()).any(|st| st.ball == ball && st.what == StatusKind::Thawed))
        .map(|t| w.now - t.t_one)
        .find(|t| (0.0..bar).contains(t))
}

/// Four short ticks of ink close round a ball that is about to go.
fn ticks(arr: &mut Img<f32>, of: &Of) {
    for i in 0..4 {
        let a = PI / 4.0 + PI / 2.0 * f64::from(i);
        let c = of.on(0.0, 0.0);
        let (p, q) = (polar(c, a, 1.16 * of.scale.rp), polar(c, a, 1.38 * of.scale.rp));
        plot::line(arr, p, q, (2.4 * of.k()).max(1.4), INK, 1.0);
    }
}

/// Eight small gold stars round a winner, `beats` into the video: every other one is there on a beat, the others on the
/// next.
fn twinkles(arr: &mut Img<f32>, of: &Of, beats: f64) {
    let (n, u) = (beats.floor() as i64, beats.rem_euclid(1.0));
    let size = 5.2 * of.k() * ss(0.0, 0.12, u) * (1.0 - 0.85 * ss(0.35, 0.95, u));
    for i in 0..8_i64 {
        if (i + n) % 2 == 0 {
            let a = TAU * (i as f64 + 0.35) / 8.0 + 0.10 * (n % 4) as f64;
            spark(arr, polar(of.c, a, STARS * of.scale.rp), size, of.scale);
        }
    }
}

/// A gold star of four spikes, `r` pixels to each, round `c`.
fn spark(arr: &mut Img<f32>, c: S, r: f64, scale: Scale) {
    if r < 1.2 {
        return;
    }
    let pts: Vec<S> = (0..8)
        .map(|i| {
            polar(
                c,
                PI / 4.0 * f64::from(i) - PI / 2.0,
                if i % 2 == 0 { r } else { 0.36 * r },
            )
        })
        .collect();
    solid(arr, &pts, GOLD, scale.line);
    plot::disc(arr, c, 0.26 * r, WHITE, 1.0);
}

/// Two or three winners who lean together ([`pose`]) and whose rims meet: a gold star there, and a splash of their
/// drink.
fn clink(arr: &mut Img<f32>, w: &World, all: &[Of]) {
    const LONG: f64 = 0.45;
    let Some(t) = pose::clinks(w.d, w.now).filter(|&t| t < LONG) else {
        return;
    };
    let won: Vec<&Of> = (all.iter())
        .filter(|of| balls::cheers(w.d, of.ball, w.now).is_some())
        .collect();
    let u = t / LONG;
    for (i, a) in won.iter().enumerate() {
        for b in &won[i + 1..] {
            let (p, q) = (a.c, b.c);
            if len(p.0 - q.0, p.1 - q.1) > 2.0 * (1.0 + pose::LEANS) * a.scale.rp {
                continue;
            }
            let m = ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0);
            for n in 0..6u32 {
                let an = TAU * f64::from(n) / 6.0 + 0.4;
                let at = polar(m, an, (6.0 + 20.0 * eo(u)) * a.k());
                let r = 2.8 * a.k() * (1.0 - 0.6 * u);
                drop(
                    arr,
                    at,
                    0.0,
                    r,
                    an,
                    1.3,
                    if n % 2 == 0 { a.col } else { b.col },
                    a.scale,
                );
            }
            spark(arr, m, 11.0 * a.k() * (1.0 - 0.8 * ss(0.2, 1.0, u)), a.scale);
        }
    }
}

/// Paints the polygon `pts` in `col` with `line` pixels of ink round it.
fn solid(arr: &mut Img<f32>, pts: &[S], col: V3, line: f64) {
    for (p, q) in pts.iter().zip(pts.iter().cycle().skip(1)) {
        plot::line(arr, *p, *q, 2.0 * line.max(0.9), INK, 1.0);
    }
    plot::poly(arr, pts, col, 1.0);
}

/// A line through `pts`, `wide` pixels wide, in ink with a cream edge.
fn sign(arr: &mut Img<f32>, strokes: &[(&[S], f64)], col: V3, line: f64, room: f64) {
    for (more, tone) in [(2.6 * line + 1.6, CREAM), (1.2 * line, INK), (0.0, col)] {
        for (pts, wide) in strokes {
            for q in pts.windows(2) {
                plot::line(arr, q[0], q[1], wide + more, tone.map(|c| c * room), 1.0);
            }
        }
    }
}

/// A glass dome `rad` pixels out round the screen point `c`, clear over its middle and pale toward its rim: ink, a white
/// edge, a line of cold colour, two shines up on the left and one down on the right.
pub(crate) fn dome(arr: &mut Img<f32>, c: S, rad: f64, line: f64, room: f64) {
    let far = rad + 1.5 * line.max(0.8);
    let Some((xa, ya, xb, yb)) = plot::span((arr.w, arr.h), c.0 - far, c.1 - far, c.0 + far, c.1 + far) else {
        return;
    };
    let (rim, cold) = (rad - 2.4 * line, rad - 3.6 * line);
    for y in ya..=yb {
        for x in xa..=xb {
            let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
            let d = (dx * dx + dy * dy).sqrt();
            if d > far {
                continue;
            }
            let tone = if d > rad {
                Some(INK)
            } else if d > rim {
                Some(EDGE)
            } else if d > cold {
                Some(COLD)
            } else if (d - 0.87 * rad).abs() < 1.7 * line && shines(atan2(dy, dx), d - 0.87 * rad, line) {
                Some(WHITE)
            } else {
                None
            };
            let px = arr.px_mut(x, y);
            let (tone, k) = tone.map_or_else(
                || {
                    let out = ((d / rad - 0.55) / 0.45).clamp(0.0, 1.0);
                    (GLASS, steps(0.20 + 0.38 * out * out, 5.0, grain(x, y)))
                },
                |t| (t, 1.0),
            );
            for (o, t) in px.iter_mut().zip(tone) {
                *o += ((t * room - f64::from(*o)) * k) as f32;
            }
        }
    }
}

/// Whether a dome's shine lies at the angle `a`, `off` pixels from its middle line.
fn shines(a: f64, off: f64, line: f64) -> bool {
    ((a + 2.3).abs() < 0.50 && off.abs() < 1.6 * line)
        || ((a + 1.55).abs() < 0.10 && off.abs() < line)
        || ((a - 0.8).abs() < 0.35 && off.abs() < 0.9 * line)
}

/// The cracks that run over the dome of `rad` pixels round `c` from where a blow going the way `way` touched it.
fn crazed(arr: &mut Img<f32>, c: S, rad: f64, line: f64, way: f64, seed: u64) {
    let box_of = [(c.0 - rad, c.1 - rad), (c.0 + rad, c.1 + rad)];
    let Some(mut on) = Mask::round(&box_of, 2.0, (arr.w, arr.h)) else {
        return;
    };
    for i in 0..7u64 {
        let r = |k: u64| rnd(seed, 700 + 16 * i + k);
        let mut at = polar(c, way + PI, rad);
        let mut an = way + (i as f64 - 3.0) * 0.42;
        for j in 0..5 {
            let to = polar(at, an, rad * (0.22 + 0.18 * r(j)));
            on.line(at, to, line.max(1.0));
            at = to;
            an += 1.1 * (r(8 + j) - 0.5);
        }
    }
    let inside = |x: i32, y: i32| len(f64::from(x) + 0.5 - c.0, f64::from(y) + 0.5 - c.1) < rad - 2.4 * line;
    on.paint(arr, |on, x, y| {
        if !inside(x, y) {
            None
        } else if on.has(x, y) {
            Some(WHITE)
        } else {
            on.has(x - 1, y - 1).then_some([40.0, 90.0, 140.0])
        }
    });
}

/// The corners of the block of ice the ball `of` stands in, as much of it grown as `shown`.
fn corners(of: &Of, shown: f64) -> Vec<S> {
    let r = |k: u64| rnd(0x1CE ^ of.ball as u64, k);
    let grown = 0.75 + 0.25 * ease(shown);
    (0..8)
        .map(|i| {
            let a = TAU * i as f64 / 8.0 + 0.2 + 0.2 * (r(i) - 0.5);
            let out = CORNERS.0 + (CORNERS.1 - CORNERS.0) * r(20 + i);
            polar(of.c, a, out * grown * of.scale.rp)
        })
        .collect()
}

/// The face of the block of ice over the ball `of`, seen through: its lit edges, three streaks, and snow at its foot.
fn block(arr: &mut Img<f32>, of: &Of, shown: f64) {
    let (k, room) = (of.k(), of.scale.room);
    let pts = corners(of, shown);
    let Some(mut on) = Mask::round(&pts, 2.0, (arr.w, arr.h)) else {
        return;
    };
    on.poly(&pts);
    let Some(mut streaks) = Mask::round(&pts, 2.0, (arr.w, arr.h)) else {
        return;
    };
    for ((a, b), (p, q)) in [
        ((-1.0, -0.35), (-0.55, -0.95)),
        ((-0.85, -0.05), (-0.65, -0.35)),
        ((0.55, 0.95), (1.0, 0.45)),
    ] {
        let r = 1.05 * glass::NOMINAL;
        streaks.line(of.at(a * r, b * r), of.at(p * r, q * r), (2.0 * k).max(1.0));
    }
    let deep = (2.0 * k).round().max(1.0) as i32;
    let c = of.c;
    // (paler up on the left, where the light falls on it, and thin over the ball's middle, so that its instrument reads)
    on.tint(arr, [222.0, 244.0, 255.0].map(|c| c * room), |x, y| {
        let (dx, dy) = (
            (f64::from(x) + 0.5 - c.0) / of.scale.rp,
            (f64::from(y) + 0.5 - c.1) / of.scale.rp,
        );
        let lit = if dx + dy < -0.7 { 0.22 } else { 0.0 };
        (0.20 + 0.16 * ss(0.3, 1.0, len(dx, dy)) + lit) * shown
    });
    on.paint(arr, |on, x, y| {
        let tone = if on.has(x, y) {
            let edge = |d: i32| !(on.has(x - d, y) && on.has(x + d, y) && on.has(x, y - d) && on.has(x, y + d));
            let low = f64::from(x) + f64::from(y) + 1.0 > c.0 + c.1;
            if low && !on.has(x + deep, y + deep) {
                SHADED
            } else if edge(deep) {
                EDGE
            } else if streaks.has(x, y) {
                WHITE
            } else {
                return None;
            }
        } else if on.beside(x, y) {
            INK
        } else {
            return None;
        };
        Some(tone.map(|c| c * room))
    });
    for (x, y, r) in [(-30.0, 26.0, 7.0), (28.0, 30.0, 7.5), (2.0, 38.0, 6.5)] {
        snow(arr, of.at(x, y), r * k * ease(shown), of.scale);
    }
}

/// A heap of snow `r` pixels round at `c`.
fn snow(arr: &mut Img<f32>, c: S, r: f64, scale: Scale) {
    if r < 1.0 {
        return;
    }
    let lobes = [(-0.62, 0.18, 0.62), (0.62, 0.22, 0.58), (0.0, -0.28, 0.74)];
    let tones = [
        (0.0, scale.line.max(1.0), INK),
        (0.0, 0.0, [150.0, 190.0, 224.0]),
        (-0.16, -0.14 * r, [214.0, 234.0, 250.0]),
        (-0.30, -0.34 * r, [255.0; 3]),
    ];
    for (off, more, tone) in tones {
        for (x, y, s) in lobes {
            let at = (c.0 + (x + off) * r, c.1 + (y + off) * r);
            plot::disc(arr, at, s * r + more, tone.map(|c| c * scale.room), 1.0);
        }
    }
}

/// A fermata over a frozen ball, its dot at `c`, `k` pixels for one of the paintings': hold.
fn fermata(arr: &mut Img<f32>, c: S, k: f64, room: f64) {
    if k < 0.2 {
        return;
    }
    let bow: Vec<S> = (0..=12)
        .map(|i| polar(c, PI + PI * f64::from(i) / 12.0, 12.5 * k))
        .collect();
    let dot = [c, c];
    sign(arr, &[(&bow, 4.2 * k), (&dot, 5.4 * k)], HOLD, k, room);
}

/// The whole-bar rest over a ball whose turn is lost, as much of it as `shown`: a bar of ink hanging from its line.
fn bar_rest(arr: &mut Img<f32>, of: &Of, shown: f64) {
    let (k, room) = (of.k() * shown, of.scale.room);
    if k < 0.2 {
        return;
    }
    let c = of.at(0.0, -56.0);
    let line = [(c.0 - 22.0 * k, c.1), (c.0 + 22.0 * k, c.1)];
    let block = [(c.0 - 9.0 * k, c.1 + 5.5 * k), (c.0 + 9.0 * k, c.1 + 5.5 * k)];
    sign(arr, &[(&line, 2.4 * k), (&block, 9.0 * k)], INK, k, room);
}

/// What a weakened ball wears, `t` seconds after it was weakened: arrows that sink beside it for two beats, and a *p*
/// beside its mat, on the side where the screen has room.
fn weak(arr: &mut Img<f32>, of: &Of, shown: f64, t: f64, beat: f64) {
    let (k, room) = (of.k(), of.scale.room);
    for (i, (x, y)) in [(-44.0, -20.0), (44.0, -8.0), (-42.0, 14.0)].into_iter().enumerate() {
        let u = t / beat - 0.35 * i as f64;
        if !(0.0..1.3).contains(&u) {
            continue;
        }
        let size = k * (1.0 - ss(1.0, 1.3, u));
        let c = of.at(x, y + 16.0 * eo(u) - 8.0);
        let pts = [
            (-4.0, -7.0),
            (4.0, -7.0),
            (4.0, 0.0),
            (8.5, 0.0),
            (0.0, 9.0),
            (-8.5, 0.0),
            (-4.0, 0.0),
        ]
        .map(|(a, b): (f64, f64)| (c.0 + a * size, c.1 + b * size));
        solid(arr, &pts, WEAK.map(|c| c * room), of.scale.line);
    }
    let size = 1.05 * k * ease(shown) * (1.0 + 0.25 * (1.0 - ss(0.0, 0.25, t)));
    if size < 0.2 {
        return;
    }
    // (outside the mat, whose band it would hide)
    let side = if of.c.0 + 62.0 * k > W as f64 - 22.0 { -1.0 } else { 1.0 };
    let c = of.at(49.0 * side, 6.0);
    let at = |x: f64, y: f64| (c.0 + x * size, c.1 + y * size);
    let stem = [at(-1.5, -11.0), at(-7.0, 14.0)];
    let foot = [at(-10.5, 14.5), at(-3.0, 14.5)];
    let head = [at(-5.0, -9.5), at(-1.5, -11.0)];
    let bowl: Vec<S> = (0..=10)
        .map(|i| {
            let a = -2.5 + 4.9 * f64::from(i) / 10.0;
            at(2.8 + 6.0 * cos(a) - 1.6 * sin(a), -3.4 + 7.4 * sin(a))
        })
        .collect();
    sign(
        arr,
        &[
            (&stem, 4.4 * size),
            (&foot, 2.4 * size),
            (&head, 2.4 * size),
            (&bowl, 3.6 * size),
        ],
        INK,
        size,
        room,
    );
}

/// The trap on the ball `of`: a round note with a burning flag on its mat's lower right corner, blinking red as it
/// nears, and an arc in the trapper's colour `col` that runs down to the moment it goes off. `t` seconds of the `long`
/// it burns are gone.
fn trap(arr: &mut Img<f32>, of: &Of, shown: f64, (t, long): (f64, f64), col: V3, beat: f64) {
    let (k, room) = (of.k(), of.scale.room);
    if long.is_finite() && long > 0.0 {
        let left = (1.0 - t / long).clamp(0.0, 1.0);
        let n = (30.0 * left).ceil() as u32;
        let pts: Vec<S> = (0..=n)
            .map(|i| {
                polar(
                    of.c,
                    -PI / 2.0 + TAU * left * f64::from(i) / f64::from(n.max(1)),
                    FUSE * of.scale.rp,
                )
            })
            .collect();
        for (wide, tone) in [(4.4 * k + 2.0 * of.scale.line, INK), (4.4 * k, col.map(|c| c * room))] {
            for q in pts.windows(2) {
                plot::line(arr, q[0], q[1], wide * shown, tone, 1.0);
            }
        }
    }
    let size = 1.1 * k * ease(shown);
    if size < 0.2 {
        return;
    }
    let c = of.at(26.0, 27.0);
    let at = |x: f64, y: f64| (c.0 + x * size, c.1 + y * size);
    let (head, stem) = ([c, c], [at(6.2, -2.0), at(6.2, -20.0)]);
    let edge = size.max(0.8);
    for (more, tone) in [(3.4 * edge, CREAM), (0.0, INK)] {
        plot::line(arr, stem[0], stem[1], 2.6 * size + more, tone.map(|c| c * room), 1.0);
        plot::line(arr, head[0], head[1], 17.0 * size + more, tone.map(|c| c * room), 1.0);
    }
    // it blinks on the beat, twice as fast over its last bar
    let last = long.is_finite() && long - t < 4.0 * beat;
    let on = (t / beat * if last { 4.0 } else { 1.0 }).rem_euclid(1.0) < 0.5;
    if on {
        plot::disc(arr, c, 5.5 * size, mix(INK, HOT, if last { 1.0 } else { 0.6 }), 1.0);
    }
    plot::disc(
        arr,
        at(-2.6, -3.0),
        2.0 * size,
        [150.0, 140.0, 170.0].map(|c| c * room),
        1.0,
    );
    let flick = (t * 15.0) as u64;
    let fire = Star {
        at: (0.0, 0.0),
        r: 6.5 / glass::NOMINAL,
        heat: [[226.0, 74.0, 18.0], [255.0, 190.0, 50.0], WHITE],
        spikes: 7,
        way: 0.7 * flick as f64,
        t: 0.0,
        round: true,
        cut: None,
        seed: flick,
    };
    fire.draw(arr, at(6.2, -21.0), 6.8 * size);
}

/// Two drops of sweat off a ball that is low, `beats` into the video: they well up and run off, one after the other.
fn sweat(arr: &mut Img<f32>, of: &Of, beats: f64) {
    for (i, (x, y, r)) in [(18.0, -25.0, 2.9), (26.0, -15.0, 2.4)].into_iter().enumerate() {
        let u = (0.5 * beats + 0.35 * i as f64).rem_euclid(1.0);
        let grows = ss(0.0, 0.3, u) * (1.0 - ss(0.88, 1.0, u));
        if grows > 0.2 {
            let at = of.at(x + 7.0 * u * u, y + 15.0 * u * u);
            drop(
                arr,
                at,
                0.0,
                r * of.k() * grows,
                PI / 2.0 - 0.3,
                1.35,
                [150.0, 205.0, 240.0],
                of.scale,
            );
        }
    }
}

/// Drink poured into the ball `of` from above, `t` seconds after it began: the stream comes down, runs, and runs out;
/// where it goes in, the surface at `level` splashes.
fn pour(arr: &mut Img<f32>, of: &Of, t: f64, level: f64) {
    const FALLS: f64 = 0.08;
    if !(0.0..POURS + FALLS).contains(&t) {
        return;
    }
    let (k, room) = (of.k(), of.scale.room);
    let surface = 0.93 * glass::NOMINAL * (1.0 - 2.0 * level);
    let (from, to) = (-78.0, surface);
    let top = from + (to - from) * ss(POURS, POURS + FALLS, t);
    let foot = from + (to - from) * (t / FALLS).min(1.0);
    let pale = mix(of.col, WHITE, 0.72).map(|c| c * room);
    let wet = mix(of.col, WHITE, 0.22).map(|c| c * room);
    if foot > top + 1.0 {
        // (it narrows as it falls and wavers a little)
        let half = |y: f64| 4.2 - 1.6 * ((y - from) / (to - from)).clamp(0.0, 1.0);
        let mid = |y: f64| -2.0 + 1.6 * sin(0.09 * y + 14.0 * t);
        let rows: Vec<f64> = (0..=6).map(|i| top + (foot - top) * f64::from(i) / 6.0).collect();
        let side = |s: f64, k_: f64| -> Vec<S> { rows.iter().map(|&y| of.at(mid(y) + s * half(y) * k_, y)).collect() };
        let mut pts = side(-1.0, 1.0);
        pts.extend(side(1.0, 1.0).into_iter().rev());
        solid(arr, &pts, wet, of.scale.line);
        let mut shine = side(-1.0, 0.85);
        shine.extend(side(-1.0, 0.25).into_iter().rev());
        plot::poly(arr, &shine, pale, 1.0);
    }
    if t > FALLS {
        for i in 0..5u32 {
            let a = -2.75 + 0.6 * f64::from(i);
            let u = (4.0 * t + 0.37 * f64::from(i)).rem_euclid(1.0);
            let at = of.at(cos(a) * (5.0 + 17.0 * u), surface - 2.0 + sin(a) * 26.0 * u * (1.4 - u));
            drop(
                arr,
                at,
                0.0,
                2.7 * k * (1.0 - 0.4 * u),
                a,
                1.3,
                mix(of.col, WHITE, 0.2),
                of.scale,
            );
        }
        let ring = [of.at(-9.0, surface), of.at(9.0, surface)];
        plot::line(arr, ring[0], ring[1], (2.4 * k).max(1.0), pale, 1.0);
    }
}
