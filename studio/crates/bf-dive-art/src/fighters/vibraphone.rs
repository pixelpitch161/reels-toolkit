//! Vibraphone, the Sandman: a bubble that grows out of a sleeper, a yawn that everybody catches, a dream of a victory, and
//! what lives under the bed.

mod bed;
mod dream;
mod yawn;

use bf_picture::dive::air::{Band, Panes};
use bf_picture::dive::tricks::*;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => snooze(fx, s, p, b),
        Slot::Lv2 => yawn::contagious(fx, s, p, b),
        Slot::Lv3 => dream::nightcap(fx, s, p, b),
        Slot::Low => bed::arms(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_ref() {
        "contagious" => yawn::goes_round(fx, s, it, b),
        "drowsy" => yawn::sand_in_it(fx, s, it, b),
        "cap" => dream::cap(fx, s, it, b),
        _ => bed::stays(fx, s, it, b),
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => sleepwalks(s, p, b, who),
        Slot::Lv2 => yawn::yawns(s, p, b, who),
        Slot::Lv3 => dream::gets_it(s, p, b, who),
        Slot::Low => bed::pulled(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_ref() {
        "contagious" => yawn::catches_it(s, it, b, who),
        "drowsy" => Body::SAME,
        "cap" => dream::dreams(s, it, b, who),
        _ => bed::held(s, it, b, who),
    }
}

/// Its own two colours, its sand, and the skin of a sleep bubble.
const LILAC: V3 = [205.0, 187.0, 255.0];
const ROSE_GOLD: V3 = [240.0, 160.0, 138.0];
/// The yarn of its mallet: its light, its shade and its threads; and the cane of its stick.
const WOOL: [V3; 3] = [[255.0, 248.0, 232.0], [226.0, 208.0, 214.0], [150.0, 112.0, 164.0]];
const CANE: V3 = [226.0, 184.0, 122.0];
const SAND: V3 = [255.0, 212.0, 92.0];
const SKIN: V3 = [150.0, 214.0, 255.0];
const NIGHT: V3 = [44.0, 40.0, 140.0];

/// Its mallet: a stick with a ball of yarn on its end, `at` the middle of that, seen from its hand `from`. At size 1 the yarn is
/// 70 across.
fn mallet(fx: &mut Fx, from: P3, at: P3, size: f64) {
    if size < 0.05 {
        return;
    }
    let to = (at.0 - from.0, at.1 - from.1, at.2 - from.2);
    let long = (to.0 * to.0 + to.1 * to.1 + to.2 * to.2).sqrt() / size;
    let mut t = Tool::sized(Place::axis(at, to), size);
    t.taper(&[(-long, 0.0), (-20.0, 0.0)], 5.6, 5.6, CANE).taper(
        &[(-long, 0.0), (0.24 * -long - 36.0, 0.0)],
        7.8,
        6.8,
        [92.0, 54.0, 104.0],
    );
    fx.tool(t);
    // its head: a ball of cream yarn, round from wherever it is seen, and wound this way and that
    let a = dmath::atan2(std::f64::consts::FRAC_1_SQRT_2 * (to.2 - to.1), to.0);
    let (co, si) = (dmath::cos(a), dmath::sin(a));
    let turned = |(x, y): (f64, f64)| (co * x - si * y, si * x + co * y);
    let mut t = Tool::sized(Place::facing(behind(at, -4.0), 0.0), size);
    let collar = [(-47.0, 8.0), (-28.0, 16.0), (-28.0, -16.0), (-47.0, -8.0)].map(turned);
    t.slab(&collar, ROSE_GOLD)
        .dot((0.0, 0.0), 37.0, WOOL[1])
        .oval((-2.0, 4.0), 31.0, 30.0, WOOL[0])
        .flat();
    let mut thread = |from: (f64, f64), to: (f64, f64), bend: f64| {
        let l = dist(from, to);
        let n = ((from.1 - to.1) / l, (to.0 - from.0) / l);
        let line = [0.0, 0.25, 0.5, 0.75, 1.0_f64].map(|u| {
            let (x, y) = along(from, to, u);
            turned((x + bend * bump(u) * n.0, y + bend * bump(u) * n.1))
        });
        t.taper(&line, 1.9, 1.9, WOOL[2]).flat();
    };
    // four turns from side to side, and three that go under them
    for i in 0..4 {
        let x = -20.0 + 13.0 * f64::from(i);
        let half = (35.0_f64 * 35.0 - x * x).sqrt();
        thread((x, 0.1 * half), (x + 4.0, -0.96 * half), 7.0);
    }
    for i in 0..3 {
        let y = 5.0 + 11.0 * f64::from(i);
        let half = (35.0_f64 * 35.0 - y * y).sqrt();
        thread((-0.94 * half, y), (0.94 * half, y + 1.0), 6.0);
    }
    fx.tool(t);
}

/// A pinch of golden sand on its way from `from` to `to`, `u` of the way, and then down over that one.
fn sand(fx: &mut Fx, from: P3, to: P3, u: f64, seed: u32) {
    if u <= 0.0 || u >= 1.9 {
        return;
    }
    let fly = Throw::new(from, moved(to, (0.0, 0.0, 34.0)), 54.0);
    let mut t = Tool::new(Place::facing(fly.at(u.min(1.0)), 0.0));
    let base = fly.at(u.min(1.0));
    let spread = lerp(0.4, 1.0, u.min(1.0));
    let falls = (u - 1.0).max(0.0);
    for i in 0..36u32 {
        let d = |k: u64| dice(seed, 5 * u64::from(i) + k);
        // (the ones behind come later)
        let mine = fly.at((u - 0.4 * d(0) * (1.0 - falls).max(0.0)).clamp(0.0, 1.0));
        let at = (
            mine.0 - base.0 + 34.0 * spread * (d(1) - 0.5) * 2.0,
            mine.2 - base.2 + 22.0 * spread * (d(2) - 0.5) * 2.0 - 78.0 * falls * (0.4 + 0.6 * d(3)),
        );
        let r = (3.2 + 2.8 * d(4)) * (1.0 - seg(falls, 0.5, 0.9));
        if r > 0.6 {
            t.dot(at, r, if i % 3 == 0 { [255.0, 240.0, 170.0] } else { SAND });
        }
    }
    fx.tool(t);
    fx.glow(base, 46.0, SAND, 0.5 * (1.0 - seg(falls, 0.3, 0.9)));
}

/// A yellow crescent moon, `r` in radius, round `c` on the page of `t`.
fn moon(t: &mut Tool, c: (f64, f64), r: f64) {
    let round = |from: f64, to: f64, r: f64, x: f64| {
        (0..=12).map(move |i| {
            let p = polar((0.0, 0.0), lerp(from, to, f64::from(i) / 12.0), r);
            (c.0 + p.0 + x, c.1 + p.1)
        })
    };
    let line: Vec<(f64, f64)> = round(0.9, dmath::TAU - 0.9, r, 0.0)
        .chain(round(5.0, 1.28, 0.82 * r, 0.375 * r))
        .collect();
    t.slab(&line, SAND);
}

/// A sleep bubble, `r` in radius, that sits on `on`: a light blue skin with a white gleam, and in it a small night with a moon and stars.
fn bubble(fx: &mut Fx, on: P3, r: f64) {
    if r < 3.0 {
        return;
    }
    let mid = moved(on, (0.0, 0.0, 0.92 * r));
    let page = Place::facing(moved(mid, (0.0, 6.0, 0.0)), 0.0);
    let ring = |r: f64| (0..=28).map(move |i| polar((0.0, 0.0), f64::from(i) * dmath::TAU / 28.0, r));
    let world = |r: f64| ring(r).map(|p| page.point(p)).collect::<Vec<P3>>();
    // see-through, a bit fuller toward its foot
    let foot: Vec<P3> = (0..=14)
        .map(|i| polar((0.0, 0.0), dmath::PI * (1.0 + f64::from(i) / 14.0), 0.9 * r))
        .chain((0..=14).map(|i| {
            let a = f64::from(i) / 14.0;
            (lerp(0.9 * r, -0.9 * r, a), -0.42 * r * bump(a) - 0.02 * r)
        }))
        .map(|p| page.point(p))
        .collect();
    fx.panes(
        page.at,
        Panes {
            edge: world(r),
            panes: vec![(world(r), NIGHT, 0.62), (foot, SKIN, 0.22)],
            glint: 0.0,
        },
    );
    // the night in it
    let mut t = Tool::new(Place::facing(moved(page.at, (0.0, 1.5, 1.5)), 0.0));
    moon(&mut t, (-0.08 * r, -0.04 * r), 0.44 * r);
    for (x, y, k) in [(0.5, 0.36, 0.17), (0.42, -0.44, 0.13), (-0.2, 0.66, 0.11)] {
        t.slab(&dream::star(x * r, y * r, k * r), WHITE).flat();
    }
    fx.tool(t);
    let wide = (0.1 * r).clamp(2.4, 4.6);
    fx.band(
        Band {
            pts: ring(r).map(|p| (page.point(p), wide)).collect(),
            col: SKIN,
            core: 0.3,
            ink: true,
            a: 1.0,
        },
        7,
    );
    let mut t = Tool::new(Place::facing(moved(page.at, (0.0, 3.0, 0.0)), 0.0));
    let gleam: Vec<(f64, f64)> = (0..=6)
        .map(|i| polar((0.0, 0.0), dmath::PI * (0.58 + 0.055 * f64::from(i)), 0.72 * r))
        .collect();
    t.taper(&gleam, 0.05 * r, 0.1 * r, WHITE)
        .flat()
        .dot(polar((0.0, 0.0), 1.05 * dmath::PI, 0.72 * r), 0.06 * r, WHITE)
        .flat();
    fx.tool(t);
}

/// The bubble bursts, `b` beats ago: its skin flies off in drops.
fn pops(fx: &mut Fx, mid: P3, r: f64, b: f64, seed: u32) {
    let Some(u) = after(b, 0.0, 0.8) else { return };
    let mut t = Tool::new(Place::facing(moved(mid, (0.0, 10.0, 0.0)), 0.0));
    for i in 0..18u32 {
        let d = |k: u64| dice(seed, 90 + 5 * u64::from(i) + k);
        let a = (f64::from(i) + 0.6 * d(0)) * dmath::TAU / 18.0;
        let from = polar((0.0, 0.0), a, r * (0.95 + 0.12 * d(1)) + (50.0 + 60.0 * d(2)) * eo(u));
        let at = (from.0, from.1 - 90.0 * u * u);
        let to = polar(at, a, 12.0 * (1.0 - u));
        let thick = (4.0 + 4.0 * d(3)) * (1.0 - u);
        if thick > 0.8 {
            t.taper(&[at, to], thick, 0.6 * thick, mix(SKIN, WHITE, 0.6 * d(4)));
        }
    }
    fx.tool(t);
    // its stars fly off
    for i in 0..5u32 {
        let a = -2.6 + 0.52 * f64::from(i) + 0.3 * dice(seed, 80 + u64::from(i));
        let q = polar((0.0, 0.0), a, 0.4 * r + 85.0 * eo(u));
        let at = moved(mid, (q.0, 14.0, -q.1 - 60.0 * u * u));
        little_star(fx, at, 17.0 * (1.0 - u * u), a + 2.0 * u, SAND);
    }
    fx.ring3(mid, r + 46.0 * eo(u), 9.0, SKIN, 1.0 - u);
}

// ---- Snooze

/// When the sand is over it, and it sleeps.
const SPRINKLES: f64 = -2.625;
const SLEEPS: f64 = -2.25;

/// How big its bubble is at beat `b`: an apple, a ball, two balls, a bit bigger with every breath out.
fn breath(b: f64) -> f64 {
    let grown = 20.0 * eo(seg(b, SLEEPS, -2.0)) + 23.0 * eo(seg(b, -1.75, -1.45)) + 42.0 * eo(seg(b, -1.25, -0.9));
    // (in and out, until it holds its breath)
    grown * (1.0 - 0.13 * hop(b, -2.0, -1.72) - 0.13 * hop(b, -1.5, -1.22)) + 3.0 * eo(seg(b, -0.6, -0.4))
}

/// Which way `foe` leans in its sleep: 1 to the right.
fn leans(s: &Scene, p: &Played, foe: usize) -> f64 {
    let (x, me) = (s.foot(foe).0, s.foot(p.who).0);
    if x >= me { -1.0 } else { 1.0 }
}

/// Where the bubble comes out of `foe`: the top of its ball, which is tilted.
fn crown_of(s: &Scene, p: &Played, foe: usize) -> P3 {
    let (x, y, h) = s.mid(foe);
    (x + 9.0 * leans(s, p, foe), y, h + 38.0)
}

fn snooze(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("sand") else { return };
    let (foe, seed) = (t.who[0], p.sn);
    let me = p.who;
    let hand = moved(s.top(me), (0.0, 0.0, 4.0));
    let u = seg(b, SPRINKLES, SLEEPS) + 0.9 * seg(b, SLEEPS, SLEEPS + 0.5);
    sand(fx, hand, s.mid(foe), u, seed);
    // silver bars light up under its feet, one square after the other
    let bars = std::iter::once((SLEEPS, t.sq[1])).chain(p.all("step").map(|t| (t.b, t.sq[0])));
    for (i, (from, q)) in bars.enumerate() {
        if i > 0 {
            silver_bars(fx, s, q, b - from);
        }
    }
    for t in p.all("treads") {
        if let Some(u) = after(b, t.b, 0.5) {
            fx.dust(s.at(t.sq[0]), 50.0, u, u64::from(seed) + 5);
        }
    }
    let on = crown_of(s, p, foe);
    if b < 0.0 {
        bubble(fx, on, breath(b).min(0.62 * (headroom(s, on) - on.2 + 60.0)));
        if (-0.62..-0.1).contains(&b) {
            // nothing moves but one gleam
            let u = seg(b, -0.62, -0.1);
            little_star(fx, moved(on, (40.0, 12.0, 118.0)), 20.0 * bump(u), 0.6 * u, WHITE);
        }
    }
    let r = breath(-0.01);
    let big = moved(on, (0.0, 0.0, 0.92 * r));
    pops(fx, big, r, b, seed);
    // up goes the mallet behind it, and down
    let (mine, its) = (s.mid(me), s.at(p.told("bang").map_or(t.sq[1], |t| t.sq[0])));
    let hand = (mine.0, mine.1 + 4.0, 92.0);
    let hits = (its.0, its.1, 98.0);
    let way = angle((hand.0, hand.1), its);
    let far = dist((hand.0, hand.1), its).max(60.0);
    let long = (far * far + (hits.2 - hand.2) * (hits.2 - hand.2)).sqrt();
    let there = eo(seg(b, -2.0, -1.5)) * (1.0 - ei(seg(b, 0.95, 1.25)));
    let lifts = eo(seg(b, -1.8, -0.9));
    // (as far up as there is room, else rather back)
    let room = ((headroom(s, hand) - hand.2 - 38.0) / long).clamp(-0.2, 1.0);
    // (at the side of the stage, too, it would leave the picture as it leans back: there it goes straight up)
    let end = hand.0 + 1.1 * long.min(far.max(120.0)) * dmath::cos(way) * dmath::cos(2.05);
    let off = (s.geo.x0 + 26.0 - end).max(end - s.geo.x1() + 26.0);
    let least = lerp(2.05, 1.36, seg(off, 0.0, 26.0));
    let back = (dmath::PI - dmath::asin(room)).max(least);
    let steep = lerp(0.3, back, lifts) + 0.12 * eo(seg(b, -0.45, -0.12));
    let down = ei(seg(b, -0.12, 0.0));
    let rest = dmath::atan2(hits.2 - hand.2, far);
    let back = 0.55 * eo(seg(b, 0.12, 0.6)) - 0.1 * hop(b, 0.6, 0.9);
    let a = lerp(steep, rest, down) + back;
    let long = long.min(far.max(120.0)) * there.max(0.01);
    let at = up(
        polar((hand.0, hand.1), way, long * dmath::cos(a)),
        hand.2 + long * dmath::sin(a),
    );
    if down > 0.0 && b < 0.12 {
        let swung: Vec<P3> = (0..=7)
            .map(|i| {
                let a = lerp(a, steep, f64::from(7 - i) / 7.0);
                up(
                    polar((hand.0, hand.1), way, long * dmath::cos(a)),
                    hand.2 + long * dmath::sin(a),
                )
            })
            .collect();
        fx.trail(&swung, 54.0, mix(ROSE_GOLD, WHITE, 0.4), 0.7);
    }
    mallet(fx, hand, at, there);
    if b >= 0.0 {
        fx.blow(up(its, 84.0), None, ROSE_GOLD, 1.25, b * s.beat, seed.into());
    }
}

/// The silver bars of a vibraphone on square `q`, side by side on two rails, the long ones on the left: they ring since `b` beats.
fn silver_bars(fx: &mut Fx, s: &Scene, q: Sq, b: f64) {
    let k = seg(b, -0.12, 0.0) * (1.0 - seg(b, 0.7, 1.3));
    if k <= 0.0 {
        return;
    }
    let (x, y) = s.at(q);
    let rings = (1.0 - seg(b, 0.0, 0.8)) * seg(b, -0.05, 0.0);
    let half = |i: f64| 45.0 - 5.5 * i;
    for side in [-1.0, 1.0] {
        let end = |i: f64| (x - 40.0 + 20.0 * i, y + side * 0.55 * half(i));
        fx.floor().line(end(-0.4), end(4.4), 11.0, INK, 0.9 * k);
        fx.floor().line(end(-0.4), end(4.4), 6.0, ROSE_GOLD, k);
    }
    for i in 0..5 {
        let i = f64::from(i);
        let (cx, h) = (x - 40.0 + 20.0 * i, half(i));
        fx.floor()
            .rrect(cx - 9.5, y - h - 2.0, 19.0, 2.0 * h + 4.0, 5.0, INK, 0.9 * k);
        fx.floor()
            .rrect(cx - 7.5, y - h, 15.0, 2.0 * h, 4.0, [104.0, 112.0, 156.0], k);
        fx.floor()
            .rrect(cx - 7.5, y - h, 7.5, 2.0 * h, 4.0, [186.0, 194.0, 226.0], k);
        for side in [-1.0, 1.0] {
            fx.floor().disc((cx, y + side * 0.55 * h), 3.4, INK, 0.9 * k);
        }
        fx.light()
            .rrect(cx - 7.5, y - h, 15.0, 2.0 * h, 4.0, LILAC, 0.3 * rings);
    }
    fx.pool((x, y), 74.0, LILAC, 0.6 * rings);
}

/// The sleeper leans and nods along; bang, and it is wide awake. The Vibraphone tiptoes away.
fn sleepwalks(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("sand") else { return Body::SAME };
    let side = leans(s, p, t.who[0]);
    if who == p.who {
        // it throws, lifts the mallet, and later sneaks off on its toes
        let throws = hop(b, SPRINKLES - 0.3, SPRINKLES + 0.2);
        let strikes = hop(b, -0.12, 0.35);
        let sneaks = [0.75, 1.15, 1.55].map(|at| hop(b, at, at + 0.32)).iter().sum::<f64>();
        let away = eo(seg(b, 0.75, 1.8)) * (1.0 - eo(seg(b, 2.0, 2.6)));
        return Body {
            by: (-side * -14.0 * away, 0.0, 10.0 * sneaks),
            roll: -side * (10.0 * throws + 13.0 * strikes) + side * 9.0 * away,
            squash: (1.0 - 0.07 * sneaks, 1.0 + 0.12 * sneaks),
            ..Body::SAME
        };
    }
    if t.who.first() != Some(&who) {
        // whoever is trodden on is flat for a moment
        let Some(t) = p.all("treads").find(|t| t.who.first() == Some(&who)) else {
            return Body::SAME;
        };
        let k = hop(b, t.b, t.b + 0.45);
        return Body {
            squash: (1.0 + 0.3 * k, 1.0 - 0.4 * k),
            ..Body::SAME
        };
    }
    if b < 0.0 {
        let k = eo(seg(b, SLEEPS - 0.05, SLEEPS + 0.2));
        let breath = wave(b + 0.25) * (1.0 - seg(b, -0.7, -0.5));
        return Body {
            roll: side * k * (22.0 + 5.0 * breath),
            squash: (1.0 + 0.05 * k * breath, 1.0 - 0.05 * k * breath),
            tint: [1.0 - 0.12 * k, 1.0 - 0.1 * k, 1.0],
            ..Body::SAME
        };
    }
    // flat, then bolt upright, and it looks about: where am I?
    let flat = 1.0 - eo(seg(b, 0.1, 0.35));
    let up = hop(b, 0.28, 0.75);
    let looks = there(b, 0.8, 1.9, 0.15) * wave(1.1 * (b - 0.8));
    Body {
        by: (0.0, 0.0, 46.0 * up),
        squash: (1.0 + 0.42 * flat - 0.18 * up, 1.0 - 0.5 * flat + 0.26 * up),
        roll: 12.0 * looks,
        turn: 55.0 * looks,
        ..Body::SAME
    }
}
