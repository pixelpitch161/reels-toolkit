//! MIND THE GLASS: a pane so clean that only a gleam and a pale blue edge show it. Whoever walks into it sticks to it, and squeaks
//! slowly down. The third one goes through.

use bf_picture::dive::air::Panes;

use super::super::prelude::*;
use super::LIME;

/// How high the pane is, and how far it goes to each side.
const HIGH: f64 = 156.0;
const WIDE: f64 = 150.0;
/// When it comes out of the floor before the Cimbasso, when it is on its way, and when it stands ready to hit.
const COMES: f64 = -3.3;
const GOES: f64 = -2.5;
const READY: f64 = -0.7;
/// How far from its line it waits.
const AWAY: f64 = 96.0;
/// How high somebody's middle is as it hits the glass.
const HITS: f64 = 72.0;

const ICE: V3 = [150.0, 212.0, 255.0];
const SIDE: V3 = [58.0, 176.0, 160.0];

/// Where the pane stands.
#[derive(Clone, Copy)]
struct Stand {
    x: f64,
    /// Its line, and where the one it was meant for stands: 1 behind it as we see it, -1 before it.
    y: f64,
    side: f64,
}

fn stand(s: &Scene, told: &Told) -> Option<Stand> {
    let (x, y) = s.at(*told.sq.first()?);
    let side = if told.n > 0.5 { 1.0 } else { -1.0 };
    Some(Stand {
        x,
        y: y + 50.0 * side,
        side,
    })
}

/// The glass round `x` on the line `y`, `up` over the boards and so high, with a gleam that has run `gleam` of its way over it.
fn pane(fx: &mut Fx, s: &Scene, (x, y): (f64, f64), up: f64, high: f64, gleam: f64, more: Vec<(Vec<P3>, V3, f64)>) {
    let (a, z) = ((x - WIDE).max(s.geo.x0 - 4.0), (x + WIDE).min(s.geo.x1() + 4.0));
    if high < 4.0 || z - a < 20.0 {
        return;
    }
    let quad = |x0: f64, x1: f64, h0: f64, h1: f64| {
        vec![(x0, y, up + h0), (x1, y, up + h0), (x1, y, up + h1), (x0, y, up + h1)]
    };
    let mut panes = vec![(quad(a, z, 0.0, high), [196.0, 236.0, 255.0], 0.2)];
    // two bands of light run over it, slanting
    let slant = 46.0;
    let band = |from: f64, wide: f64| {
        let at = |x: f64, h: f64| (x.clamp(a, z), y, up + h);
        vec![
            at(from, 0.0),
            at(from + wide, 0.0),
            at(from + wide + slant, high),
            at(from + slant, high),
        ]
    };
    // (as every pane is drawn: a broad gleam and a narrow one across a corner, always, but not over whoever is behind its middle)
    let from = if x - a < 120.0 { z - slant - 48.0 } else { a + 22.0 };
    panes.push((band(from, 20.0), WHITE, 0.55));
    panes.push((band(from + 30.0, 8.0), WHITE, 0.55));
    if (0.0..1.0).contains(&gleam) {
        let from = lerp(a - 90.0, z + 10.0, gleam);
        panes.push((band(from, 30.0), WHITE, 0.55));
        panes.push((band(from + 44.0, 11.0), WHITE, 0.5));
    }
    panes.extend(more);
    let r = 7.0_f64.min(0.4 * high);
    for edge in [
        quad(a, z, 0.0, r),
        quad(a, z, high - r, high),
        quad(a, a + r, 0.0, high),
        quad(z - r, z, 0.0, high),
    ] {
        panes.push((edge, ICE, 0.95));
    }
    // how thick it is: the green that glass has at its edge
    let deep = 9.0;
    panes.push((
        vec![
            (a, y, up + high),
            (z, y, up + high),
            (z, y - deep, up + high),
            (a, y - deep, up + high),
        ],
        SIDE,
        1.0,
    ));
    fx.panes(
        (0.5 * (a + z), y, up + 0.6 * high),
        Panes {
            edge: vec![
                (a, y, up),
                (z, y, up),
                (z, y, up + high),
                (z, y - deep, up + high),
                (a, y - deep, up + high),
                (a, y, up + high),
            ],
            panes,
            glint: 0.25,
        },
    );
}

/// A round smear on the pane at `x` that is `h` high, as strong as `k`, and the streak it left on its way `down`.
fn smear(x: f64, y: f64, h: f64, down: f64, k: f64) -> Vec<(Vec<P3>, V3, f64)> {
    let round = |c: (f64, f64), r: f64| -> Vec<P3> {
        let at = |i: u32| polar(c, f64::from(i) * dmath::TAU / 14.0, r);
        (0..14).map(at).map(|(u, v)| (x + u, y, h + 0.92 * v)).collect()
    };
    let mut all = vec![
        (round((0.0, 0.0), 45.0), WHITE, 0.3 * k),
        (round((-3.0, 4.0), 30.0), WHITE, 0.22 * k),
    ];
    if down > 2.0 {
        for (u, w) in [(-34.0, 12.0), (-6.0, 9.0), (22.0, 14.0)] {
            let foot = (h - 30.0 - down).max(8.0);
            let quad = vec![
                (x + u, y, foot),
                (x + u + w, y, foot),
                (x + u + w, y, h - 34.0),
                (x + u, y, h - 34.0),
            ];
            all.push((quad, WHITE, 0.3 * k));
        }
    }
    all
}

/// On its way in, up to the hit.
pub fn slides_in(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(at) = p.told("pane").and_then(|t| stand(s, t)) else {
        return;
    };
    if !(COMES..0.0).contains(&b) {
        return;
    }
    let (x, y) = s.foot_at(p.who, p.one + GOES * s.beat);
    let from = (x, y + 58.0);
    let wait = (at.x, at.y + AWAY * at.side);
    let u = seg(b, GOES, READY);
    let mut now = along(from, wait, u * u * (3.0 - 2.0 * u));
    // a little back, and then right into it
    let hit = seg(b, -0.28, 0.0);
    let back = 16.0 * hop(b, READY + 0.05, -0.2);
    now.1 += at.side * (back - AWAY * hit * hit);
    let high = HIGH * spring(seg(b, COMES, COMES + 0.6));
    pane(fx, s, now, 0.0, high, (0.9 * (b - COMES)).rem_euclid(1.35), Vec::new());
    let fast = there(b, GOES + 0.3, READY, 0.4);
    if fast > 0.0 && dist(from, wait) > 80.0 {
        let way = angle(from, wait);
        for k in [0.2, 0.8] {
            fx.streaks((now.0, now.1, HIGH * k), way, 90.0, 60.0, ICE, 0.6 * fast);
        }
    }
}

/// The Cimbasso gives it a push, and looks the other way.
pub fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who != p.who {
        return Body::SAME;
    }
    let Some(at) = p.told("pane").and_then(|t| stand(s, t)) else {
        return Body::SAME;
    };
    let way = if at.x >= s.foot(who).0 { 1.0 } else { -1.0 };
    Body {
        roll: way * (20.0 * hop(b, GOES - 0.35, GOES + 0.4) - 9.0 * there(b, -1.0, 0.5, 0.3)),
        ..Body::SAME
    }
}

/// One of those who run into the glass: when, who, where on it, and from which side.
struct Smack {
    b: f64,
    who: usize,
    x: f64,
    from: (f64, f64),
    side: f64,
    last: bool,
}

/// All of them, the one it came with first.
fn smacks(s: &Scene, it: &Stay) -> Vec<Smack> {
    let Some(at) = stand(s, &it.came) else {
        return Vec::new();
    };
    let first = it.came.who.first().map(|&who| Smack {
        b: 0.0,
        who,
        x: at.x,
        from: (at.x, at.y - 50.0 * at.side),
        side: at.side,
        last: false,
    });
    let later = it.all("smack").filter_map(|t| {
        let (from, to) = (s.at(*t.sq.first()?), s.at(*t.sq.get(1)?));
        Some(Smack {
            b: t.b,
            who: *t.who.first()?,
            x: 0.5 * (from.0 + to.0),
            from,
            side: if from.1 < to.1 { 1.0 } else { -1.0 },
            last: t.n > 2.5,
        })
    });
    first.into_iter().chain(later).collect()
}

/// How long somebody sticks, when it is down on the floor, and when it is back on its square.
const STICKS: f64 = 0.35;
const DOWN: f64 = 0.75;
const BACK: f64 = 0.95;

pub fn stays(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(at) = (it.came.name == "pane").then(|| stand(s, &it.came)).flatten() else {
        return;
    };
    let all = smacks(s, it);
    let broken = all.iter().find(|m| m.last);
    for (i, m) in all.iter().enumerate() {
        let (age, seed) = ((b - m.b) * s.beat, u64::from(it.id) * 7 + i as u64);
        if b >= m.b {
            let hit = (m.x, at.y + 4.0, HITS + 34.0);
            fx.blow(hit, None, LIME, if m.last { 1.3 } else { 1.0 }, age, seed);
            if let Some(u) = after(b, m.b, 0.5) {
                // the whole pane rings
                for k in 0..2 {
                    let r = 50.0 + 50.0 * eo((u - 0.2 * f64::from(k)).max(0.0));
                    ring_on(fx, (m.x, at.y + 6.0, HITS), r, 6.0, 0.8 * (1.0 - u));
                }
            }
        }
    }
    if let Some(m) = broken.filter(|m| b >= m.b) {
        shatters(fx, (m.x, at.y, HITS), at.x, b - m.b, it.id);
        return;
    }
    let gone = it.out(b, 0.7);
    if gone >= 1.0 {
        return;
    }
    let mut more = Vec::new();
    for m in all.iter().filter(|m| b >= m.b) {
        let down = 30.0 * eo(seg(b, m.b + STICKS, m.b + DOWN));
        let k = lerp(1.0, 0.5, seg(b, m.b + BACK, m.b + 2.0));
        if b < m.b + DOWN && !m.last {
            // (round the middle of the ball, as we see it through the glass)
            ring_on(fx, (m.x, at.y + 2.0, HITS + 12.0 - down), 50.0, 7.0, 0.85);
        }
        more.extend(smear(m.x, at.y, HITS, down, k));
    }
    // it hops out of the way of a friend
    let lift: f64 = it.all("lets").map(|t| 128.0 * hop(b, t.b - 0.55, t.b + 0.4)).sum();
    // and trembles after a smack
    let hum: f64 = all
        .iter()
        .filter_map(|m| Some(4.0 * wave(7.0 * (b - m.b)) * (1.0 - after(b, m.b, 0.6)?)))
        .sum();
    pane(
        fx,
        s,
        (at.x + hum, at.y),
        lift,
        HIGH * (1.0 - ei(gone)),
        // (not over whoever sticks to it)
        (0.5 * (b - 1.4)).rem_euclid(2.0),
        more,
    );
}

/// A ring drawn on the glass round `at`.
fn ring_on(fx: &mut Fx, at: P3, r: f64, w: f64, a: f64) {
    let point = |i: u32, r: f64| {
        let (u, v) = polar((0.0, 0.0), f64::from(i) * dmath::TAU / 18.0, r);
        (at.0 + u, at.1, (at.2 + 0.92 * v).max(2.0))
    };
    let panes = (0..18)
        .map(|i| {
            (
                vec![point(i, r - w), point(i + 1, r - w), point(i + 1, r), point(i, r)],
                WHITE,
                a,
            )
        })
        .collect();
    fx.panes(
        at,
        Panes {
            edge: Vec::new(),
            panes,
            glint: 0.0,
        },
    );
}

/// It bursts round `hit` into big triangles that turn as they fall.
fn shatters(fx: &mut Fx, hit: P3, mid: f64, b: f64, seed: u32) {
    let u = seg(b, 0.0, 1.5);
    if u >= 1.0 {
        return;
    }
    for i in 0..13u32 {
        let d = |k: u64| dice(seed, 70 + 9 * u64::from(i) + k);
        let (x, h) = (
            mid - 135.0 + 270.0 * f64::from(i % 7) / 6.0,
            if i < 7 { 28.0 } else { 88.0 },
        );
        let out = (x - hit.0) / 60.0;
        let t = 1.5 * u;
        let far = (
            x + 74.0 * out.clamp(-2.0, 2.0) * eo(u),
            hit.1 + (200.0 * d(0) - 70.0) * eo(u),
        );
        let high = (h + (130.0 + 70.0 * d(1)) * t - 260.0 * t * t).max(5.0);
        let lies = high <= 5.0;
        let turn = dmath::TAU * d(2) + if lies { 0.0 } else { (5.0 * d(3) - 2.5) * t };
        let size = (34.0 + 20.0 * d(4)) * (1.0 - ei(seg(u, 0.7, 1.0)));
        let place = if lies {
            Place::level(up(far, high), turn)
        } else {
            Place::facing(up(far, high), turn).turned(3.0 * t * (d(5) - 0.5))
        };
        let tri: Vec<P3> = [(0.0, 1.0), (0.95, -0.55), (-0.7, -0.8)]
            .map(|(a, b)| place.point((size * a, size * b)))
            .to_vec();
        let shine: Vec<P3> = [(0.0, 0.8), (0.3, 0.2), (-0.45, -0.6), (-0.6, -0.6)]
            .map(|(a, b)| place.point((size * a, size * b)))
            .to_vec();
        fx.panes(
            up(far, high),
            Panes {
                edge: tri.clone(),
                panes: vec![(tri, [176.0, 220.0, 255.0], 0.62), (shine, WHITE, 0.8)],
                glint: 0.8,
            },
        );
    }
}

/// Whoever runs into it: flat on the glass, slowly down, and back on its square.
pub fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    /// How long it is on its way into the glass.
    const RUNS: f64 = 0.3;
    if it.came.name != "pane" {
        return Body::SAME;
    }
    let Some(at) = stand(s, &it.came) else {
        return Body::SAME;
    };
    let all = smacks(s, it);
    let Some(m) = all
        .iter()
        .find(|m| m.who == who && (m.b - 0.95..m.b + BACK + 0.3).contains(&b))
    else {
        return Body::SAME;
    };
    let t = b - m.b;
    let (dx, dy) = (m.x - m.from.0, at.y - 9.0 * m.side - m.from.1);
    let feels = 0.24 * hop(t, -0.95, -0.4);
    if t < 0.0 {
        // (it feels ahead first, finds nothing, and walks)
        let u = seg(t, -RUNS, 0.0);
        let k = u * u;
        return Body {
            by: (dx * (k + feels), dy * (k + feels), (HITS - MID) * k),
            roll: 10.0 * feels * dx.signum(),
            ..Body::SAME
        };
    }
    if m.last {
        // right through, and over
        let u = seg(t, 0.0, 0.8);
        return Body {
            by: (
                dx * (1.0 - eo(u)),
                dy * (1.0 - eo(u)),
                40.0 * bump(u) + (HITS - MID) * (1.0 - eo(3.0 * u)),
            ),
            roll: 360.0 * eo(u),
            ..Body::SAME
        };
    }
    let down = eo(seg(t, STICKS, DOWN));
    let back = eo(seg(t, DOWN, BACK));
    let flat = (1.0 - back) * (1.0 + 0.12 * hop(t, 0.0, 0.2));
    let shakes = 2.5 * wave(9.0 * t) * there(t, STICKS, DOWN, 0.1);
    Body {
        by: (
            dx * (1.0 - back) + shakes,
            dy * (1.0 - back),
            (HITS - MID) * (1.0 - down) * (1.0 - back) + 16.0 * hop(t, DOWN, BACK + 0.2),
        ),
        squash: (1.0 + 0.24 * flat, 1.0 + (0.16 - 0.24 * down) * flat),
        roll: 14.0 * flat * wave(0.31 * (it.id as f64 + m.b)),
        ..Body::SAME
    }
}
