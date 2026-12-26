//! House down: a painted front stands up behind the Cimbasso and comes down flat on everybody round it. It has one open window, and
//! that is where the Cimbasso stands. Every time it is a grander house.

use super::super::prelude::*;
use super::{LIME, PLANK};

/// In the beats of the move: it stands up, creaks, stops half way, and is down on the big beat; then it bursts.
const CLACK: f64 = -2.0;
const CREAKS: f64 = -1.0;
const STOPS: f64 = -0.5;
const FALLS: f64 = -0.3;
const BURSTS: f64 = 0.75;

/// The open window: how far it goes to each side of the middle, and from where to where up the front.
const HALF: f64 = 55.0;
const SILL: f64 = 95.0;
const LINTEL: f64 = 205.0;
/// How wide the front is to each side, and how high.
const WIDE: f64 = 150.0;
const HIGH: f64 = 300.0;

const INSIDE: V3 = [48.0, 34.0, 60.0];
const LAMP: V3 = [255.0, 214.0, 92.0];

/// A house front, painted on boards.
#[derive(Clone, Copy)]
struct Front {
    /// The middle of the line it stands on, and how much of its foot is cut off at the stage's back.
    x: f64,
    y: f64,
    cut: f64,
    /// Which house: a hut, a saloon, a church, a castle, and then the hut again, mended.
    kind: u32,
    /// How far it is up: 0 flat on the boards, PI / 2 upright.
    up: f64,
    /// How much of its height there is (it pops up, and is lower where there is no room).
    tall: f64,
}

impl Front {
    /// The world point `u` to the right of its middle and `v` up its front.
    fn at(&self, u: f64, v: f64) -> P3 {
        let v = (v - self.cut).max(0.0) * self.tall;
        (
            self.x + u,
            self.y + v * dmath::cos(self.up),
            3.0 + v * dmath::sin(self.up),
        )
    }

    /// The highest point of it over `u`.
    fn top(&self, u: f64) -> f64 {
        let u = u.abs();
        match self.kind % 4 {
            0 => 296.0 - 0.72 * u,
            1 if u < 102.0 => HIGH,
            1 => 246.0,
            2 if u < 55.0 => HIGH - 1.0 * u,
            2 => 232.0 - 0.64 * (u - 55.0),
            _ if u > 102.0 => 286.0,
            _ => 238.0,
        }
    }

    /// Its boards from the ground to the top between `u0` and `u1`, round the window.
    fn boards(&self, u0: f64, u1: f64) -> Vec<Vec<P3>> {
        let (t0, t1) = (self.top(u0 + 0.01), self.top(u1 - 0.01));
        let all =
            |v0: f64, v1: (f64, f64)| vec![self.at(u0, v0), self.at(u0, v1.0), self.at(u1, v1.1), self.at(u1, v0)];
        if u0.min(u1) >= HALF || u0.max(u1) <= -HALF {
            return vec![all(0.0, (t0, t1))];
        }
        vec![all(0.0, (SILL, SILL)), all(LINTEL, (t0, t1))]
    }

    /// A painted piece of it.
    fn paint(&self, t: &mut Tool, pts: &[(f64, f64)], col: V3) {
        let pts: Vec<P3> = pts.iter().map(|&(u, v)| self.at(u, v)).collect();
        t.side(&pts, col);
    }

    fn rect(&self, t: &mut Tool, (u0, v0): (f64, f64), (u1, v1): (f64, f64), col: V3) {
        if v1 > self.cut {
            self.paint(t, &[(u0, v0), (u0, v1), (u1, v1), (u1, v0)], col);
        }
    }
}

/// Where the boards of a front meet.
const SEAMS: [f64; 7] = [-WIDE, -102.0, -HALF, 0.0, HALF, 102.0, WIDE];

/// Where it stands and how it falls, `b` beats after the big one.
fn front(s: &Scene, p: &Played, b: f64) -> Option<Front> {
    let told = p.told("house")?;
    let (x, y) = s.at(*told.sq.first()?);
    // (in the back row its foot is behind the stage)
    let foot = (y - WIDE).max(-12.0);
    let cut = foot - (y - WIDE);
    let up = match b {
        b if b < CREAKS => 0.04 * wave(1.5 * (b - CLACK)) * (1.0 - seg(b, CLACK, CLACK + 0.7)),
        b if b < STOPS => lerp(0.0, 0.42, eo(seg(b, CREAKS, STOPS - 0.1))) + 0.03 * wave(4.0 * b),
        b if b < FALLS => 0.42 + 0.012 * wave(9.0 * b),
        _ => lerp(0.42, dmath::PI / 2.0, seg(b, FALLS, 0.0) * seg(b, FALLS, 0.0)),
    };
    let up = dmath::PI / 2.0 - up;
    let room = room_over(s, (x, foot)) / (HIGH - cut);
    let fits = lerp(1.0, room.clamp(0.5, 1.15), seg(up, 0.5, 1.1));
    let pops = spring(seg(b, CLACK - 0.42, CLACK + 0.3));
    Some(Front {
        x,
        y: foot,
        cut,
        kind: told.n as u32,
        up,
        tall: pops.max(0.02) * fits,
    })
}

/// How high something may stand on floor point `p` before the bar at the top of the picture hides it. (An ability has no ribbon.)
fn room_over(s: &Scene, p: (f64, f64)) -> f64 {
    const TOP: f64 = 146.0;
    let (x, y, _) = s.geo.whole();
    let view = s.geo.view((x, y, 1.0), (0.0, 0.0));
    let (mut low, mut high) = (0.0, 1000.0);
    for _ in 0..12 {
        let mid = 0.5 * (low + high);
        if view.to_screen(p.0, p.1, mid).1 > TOP {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}

/// Who is under it: the enemies on the squares round `mid`.
fn under<'p>(s: &'p Scene, p: &'p Played) -> impl Iterator<Item = usize> + 'p {
    p.blows
        .iter()
        .filter(|h| h.b.abs() < 0.2)
        .map(|h| h.who)
        .filter(|&v| s.there(v))
}

pub fn body(_: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        // it does not even turn round; and then it flicks off one crumb
        let k = hop(b, 1.15, 1.6);
        return Body {
            roll: 9.0 * k,
            ..Body::SAME
        };
    }
    if !p.blows.iter().any(|h| h.who == who && h.b.abs() < 0.2) || b < 0.0 {
        // (whoever stands in its shadow shrinks a little)
        let near = p.blows.iter().any(|h| h.who == who) && b < 0.0;
        let k = if near { 0.12 * seg(b, STOPS, STOPS + 0.2) } else { 0.0 };
        return Body {
            squash: (1.0 + 0.5 * k, 1.0 - k),
            ..Body::SAME
        };
    }
    if b < BURSTS {
        // (only its number is seen, over the bump)
        return Body {
            by: (0.0, 0.0, 34.0),
            scale: 0.03,
            ring: 0.0,
            bar: 0.0,
            ..Body::SAME
        };
    }
    // up through the boards, flat, and round again
    let k = spring(seg(b, BURSTS, BURSTS + 0.5));
    Body {
        by: (0.0, 0.0, 46.0 * hop(b, BURSTS, BURSTS + 0.45)),
        squash: (lerp(1.35, 1.0, k), lerp(0.45, 1.0, k)),
        ..Body::SAME
    }
}

pub fn house_down(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(f) = front(s, p, b) else { return };
    let Some(told) = p.told("house") else { return };
    let mid = s.at(told.sq[0]);
    let (age, seed) = (b * s.beat, p.sn * 13);
    if !(CLACK - 0.42..BURSTS + 1.2).contains(&b) {
        return;
    }
    if b < 0.0 {
        // its shadow lies on all it is going to fall on
        let k = seg(b, CREAKS, 0.0);
        let far = lerp(30.0, HIGH - f.cut, eo(k));
        let a = 0.25 * seg(b, CLACK, CLACK + 0.4) + 0.4 * k;
        let (x0, x1) = (f.x - WIDE, f.x + WIDE);
        let (y0, y1) = (f.y.max(0.0), f.y + far);
        fx.floor()
            .poly(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], [12.0, 6.0, 22.0], a);
        // but for the window
        let lit = seg(b, CREAKS + 0.2, STOPS);
        let w = HALF * lit;
        fx.light().poly(
            &[
                (mid.0 - w, mid.1 - w),
                (mid.0 + w, mid.1 - w),
                (mid.0 + w, mid.1 + w),
                (mid.0 - w, mid.1 + w),
            ],
            LIME,
            0.22 * lit,
        );
        if let Some(u) = after(b, CLACK, 0.8) {
            for (i, x) in [-130.0, -50.0, 50.0, 130.0].into_iter().enumerate() {
                fx.puff((f.x + x, f.y + 14.0, 10.0), 30.0, SMOKE, u, u64::from(seed) + i as u64);
            }
        }
    }
    if b < BURSTS {
        whole(fx, s, p, &f, mid, b);
    }
    if b >= 0.0 {
        fx.shock(mid, 236.0, seg(age, 0.0, 0.5), LIME);
        fx.flash(up(mid, 120.0), WHITE, 1.6, 240.0, age);
        // dust rolls out from under all four sides
        for i in 0..14u32 {
            let d = |k: u64| dice(seed, u64::from(i) * 7 + k);
            let ang = (f64::from(i) + 0.4 * d(0)) * dmath::TAU / 14.0;
            let edge = 150.0 / dmath::cos(ang).abs().max(dmath::sin(ang).abs());
            let u = seg(b, 0.0, 0.9 + 0.3 * d(1));
            let at = polar(mid, ang, edge * (0.92 + 0.32 * eo(u)));
            fx.puff(
                up(at, 10.0 + 22.0 * u),
                34.0 + 12.0 * d(2),
                [240.0, 226.0, 206.0],
                u,
                u64::from(seed + i),
            );
        }
        for v in under(s, p) {
            let (x, y) = s.foot(v);
            fx.blow((x, y, 26.0), None, LIME, 0.8, age, u64::from(seed) + v as u64);
        }
        for (i, (x, y)) in [(-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .into_iter()
            .enumerate()
        {
            let at = (mid.0 + 140.0 * x, mid.1 + 140.0 * y, 14.0);
            let way = angle(mid, (at.0, at.1));
            fx.chips(at, Some(way), age, 0.8, 4, 330.0, PLANK, u64::from(seed) + i as u64);
        }
        crumb(fx, s, p, b);
    }
    if b >= BURSTS {
        bursts(fx, &f, b, seed);
        for v in under(s, p) {
            let (x, y) = s.foot(v);
            fx.chips(
                (x, y, 20.0),
                None,
                (b - BURSTS) * s.beat,
                0.7,
                9,
                300.0,
                PLANK,
                u64::from(seed) + 40 + v as u64,
            );
        }
    }
}

/// The house as it stands, falls or lies.
fn whole(fx: &mut Fx, s: &Scene, p: &Played, f: &Front, mid: (f64, f64), b: f64) {
    let seen = f.up > dmath::PI / 4.0;
    let sorted = if seen { f.y } else { mid.1 - 2.0 };
    let mut t = Tool::new(Place::facing((f.x, sorted, 0.0), 0.0));
    if seen {
        painted(&mut t, f);
    } else {
        raw(&mut t, f, b);
        // bumps: whoever is under it
        for v in under(s, p) {
            let (x, y) = s.foot(v);
            let k = spring(seg(b, 0.02, 0.4)) * (1.0 + 0.1 * wave(5.0 * b));
            // (a dark hole, and five broken boards that stand up round it)
            let hole: Vec<P3> = (0..10)
                .map(|i| up(polar((x, y), f64::from(i) * dmath::TAU / 10.0, 40.0), 6.0))
                .collect();
            t.side(&hole, [62.0, 36.0, 34.0]);
            for i in 0..7 {
                let way = -dmath::PI / 2.0 + f64::from(i) * dmath::TAU / 7.0;
                let (foot, tip) = (polar((x, y), way, 47.0), polar((x, y), way + 0.12, 14.0));
                let side = |p: (f64, f64), w: f64| polar(p, way + dmath::PI / 2.0, w);
                let h = k * (44.0 + 10.0 * wave(0.37 * f64::from(i)));
                let tone = if dmath::sin(way) > 0.2 { 0.86 } else { 1.1 };
                t.side(
                    &[
                        up(side(foot, -20.0), 5.0),
                        up(side(tip, -11.0), h),
                        up(side(tip, 9.0), h - 9.0),
                        up(side(foot, 20.0), 5.0),
                    ],
                    PLANK.map(|c| (c * tone).min(255.0)),
                );
            }
        }
        // a window of its own for every friend
        for &v in p.told("house").iter().flat_map(|t| &t.who) {
            let (x, y) = s.foot(v);
            for (r, col) in [(54.0, WHITE), (44.0, [70.0, 52.0, 116.0])] {
                let pts = [(-r, -r), (r, -r), (r, r), (-r, r)].map(|(a, b)| (x + a, y + b, 5.0));
                t.side(&pts, col);
            }
        }
    }
    shutters(&mut t, f, b);
    fx.tool(t);
}

/// Its back: raw planks and two cross beams.
fn raw(t: &mut Tool, f: &Front, b: f64) {
    // (its edge toward us)
    if b >= 0.0 {
        for l in SEAMS.windows(2) {
            let (a, z) = (f.at(l[0], f.top(l[0] + 0.01)), f.at(l[1], f.top(l[1] - 0.01)));
            t.side(
                &[a, z, (z.0, z.1 + 2.0, -8.0), (a.0, a.1 + 2.0, -8.0)],
                [120.0, 78.0, 50.0],
            );
        }
    }
    for (i, l) in SEAMS.windows(2).enumerate() {
        let tone = [1.0, 0.86, 1.06, 0.92, 1.02][i % 5];
        for board in f.boards(l[0], l[1]) {
            t.side(&board, PLANK.map(|c| (c * tone).min(255.0)));
        }
    }
    let beam = [156.0, 100.0, 58.0];
    for v in [48.0, 222.0] {
        f.rect(t, (-WIDE + 6.0, v - 13.0), (WIDE - 6.0, v + 13.0), beam);
    }
}

/// Open shutters, and the frame of the window.
fn shutters(t: &mut Tool, f: &Front, b: f64) {
    // they clap once after the fall
    let clap = hop(b, 0.38, 0.62);
    for side in [-1.0, 1.0] {
        let out = HALF + 40.0 * (1.0 - 1.6 * clap);
        f.rect(t, (side * HALF, SILL - 4.0), (side * out, LINTEL + 4.0), LIME);
        let slat = [120.0, 172.0, 30.0];
        for v in [122.0, 150.0, 178.0] {
            f.rect(
                t,
                (side * lerp(HALF, out, 0.2), v - 5.0),
                (side * lerp(HALF, out, 0.8), v + 5.0),
                slat,
            );
        }
        f.rect(
            t,
            (side * (HALF - 9.0), SILL - 9.0),
            (side * (HALF + 3.0), LINTEL + 9.0),
            WHITE,
        );
    }
    for v in [SILL - 9.0, LINTEL - 3.0] {
        f.rect(t, (-HALF - 3.0, v), (HALF + 3.0, v + 12.0), WHITE);
    }
}

/// Its front, as the painter left it.
fn painted(t: &mut Tool, f: &Front) {
    let kind = f.kind % 4;
    let wall: V3 = [
        [196.0, 130.0, 78.0],
        [206.0, 84.0, 60.0],
        [244.0, 238.0, 226.0],
        [150.0, 156.0, 176.0],
    ][kind as usize];
    for l in SEAMS.windows(2) {
        for board in f.boards(l[0], l[1]) {
            t.side(&board, wall);
        }
    }
    let door = |t: &mut Tool, wide: f64, high: f64, col: V3| {
        f.rect(t, (-wide - 6.0, 0.0), (wide + 6.0, high + 6.0), INSIDE);
        f.rect(t, (-wide, 0.0), (wide, high), col);
    };
    let light = |t: &mut Tool, u: f64, v: f64, r: f64| {
        f.rect(t, (u - r - 5.0, v - r - 5.0), (u + r + 5.0, v + r + 5.0), INSIDE);
        f.rect(t, (u - r, v - r), (u + r, v + r), LAMP);
        f.rect(t, (u - 2.5, v - r), (u + 2.5, v + r), INSIDE);
    };
    match kind {
        0 => {
            // logs, a thatched roof, a crooked chimney
            for v in [24.0, 60.0] {
                f.rect(t, (-WIDE, v - 3.0), (WIDE, v + 3.0), [142.0, 88.0, 50.0]);
            }
            let straw = [240.0, 194.0, 84.0];
            f.rect(t, (84.0, 200.0), (116.0, 286.0), [150.0, 150.0, 166.0]);
            for side in [-1.0, 1.0] {
                f.paint(
                    t,
                    &[(0.0, HIGH), (side * 168.0, 176.0), (side * 162.0, 138.0), (0.0, 240.0)],
                    straw,
                );
                for k in [0.25, 0.5, 0.75] {
                    let (u, v) = (side * 166.0 * k, lerp(HIGH, 176.0, k) - 8.0);
                    f.paint(
                        t,
                        &[(u - 4.0, v), (u + 4.0, v), (u + 4.0, v - 30.0), (u - 4.0, v - 30.0)],
                        [206.0, 150.0, 52.0],
                    );
                }
            }
            door(t, 28.0, 78.0, RED);
            light(t, -124.0, 104.0, 16.0);
            light(t, 124.0, 104.0, 16.0);
        }
        1 => {
            // a false front with a star, a porch roof, and half doors
            for v in [225.0, 246.0] {
                f.rect(t, (-WIDE, v - 3.0), (WIDE, v + 3.0), [160.0, 56.0, 42.0]);
            }
            f.rect(t, (-WIDE - 8.0, 240.0), (WIDE + 8.0, 254.0), [246.0, 228.0, 190.0]);
            f.rect(t, (-110.0, 290.0), (110.0, 304.0), [246.0, 228.0, 190.0]);
            let star: Vec<(f64, f64)> = (0..10)
                .map(|i| {
                    let r = if i % 2 == 0 { 26.0 } else { 11.0 };
                    polar((0.0, 268.0), dmath::PI / 2.0 + f64::from(i) * dmath::TAU / 10.0, r)
                })
                .collect();
            f.paint(t, &star, GOLD);
            f.rect(t, (-46.0, 0.0), (46.0, 84.0), INSIDE);
            for side in [-1.0, 1.0] {
                f.rect(t, (side * 3.0, 22.0), (side * 42.0, 62.0), [250.0, 190.0, 92.0]);
            }
            light(t, -120.0, 60.0, 20.0);
            light(t, 120.0, 60.0, 20.0);
            for u in [-WIDE + 6.0, WIDE - 6.0] {
                f.rect(t, (u - 7.0, 0.0), (u + 7.0, 236.0), [246.0, 228.0, 190.0]);
            }
        }
        2 => {
            // a tower with a bell under a pointed roof, and a slate roof to both sides
            let slate = [74.0, 96.0, 170.0];
            for side in [-1.0, 1.0] {
                f.paint(
                    t,
                    &[
                        (side * 50.0, 240.0),
                        (side * 166.0, 166.0),
                        (side * 162.0, 138.0),
                        (side * 50.0, 208.0),
                    ],
                    slate,
                );
            }
            f.rect(t, (-50.0, 208.0), (50.0, 262.0), wall);
            f.paint(t, &[(-62.0, 256.0), (0.0, 326.0), (62.0, 256.0)], slate);
            f.rect(t, (-22.0, 214.0), (22.0, 252.0), INSIDE);
            f.paint(t, &[(-15.0, 220.0), (-9.0, 246.0), (9.0, 246.0), (15.0, 220.0)], GOLD);
            f.paint(
                t,
                &[(-34.0, 0.0), (-34.0, 56.0), (0.0, 88.0), (34.0, 56.0), (34.0, 0.0)],
                INSIDE,
            );
            f.paint(
                t,
                &[(-27.0, 0.0), (-27.0, 52.0), (0.0, 78.0), (27.0, 52.0), (27.0, 0.0)],
                RED,
            );
            for u in [-116.0, 116.0] {
                f.paint(
                    t,
                    &[
                        (u - 18.0, 40.0),
                        (u - 18.0, 92.0),
                        (u, 114.0),
                        (u + 18.0, 92.0),
                        (u + 18.0, 40.0),
                    ],
                    INSIDE,
                );
                f.paint(
                    t,
                    &[
                        (u - 12.0, 46.0),
                        (u - 12.0, 90.0),
                        (u, 104.0),
                        (u + 12.0, 90.0),
                        (u + 12.0, 46.0),
                    ],
                    LAMP,
                );
            }
        }
        _ => {
            // two towers with red points, battlements, a gate with a grating
            let dark = [112.0, 118.0, 142.0];
            for i in 0..4 {
                let u = -78.0 + 52.0 * f64::from(i);
                f.rect(t, (u - 14.0, 234.0), (u + 14.0, 262.0), wall);
            }
            for side in [-1.0, 1.0] {
                let u = side * 122.0;
                f.rect(t, (u - 34.0, 0.0), (u + 34.0, 262.0), [168.0, 174.0, 194.0]);
                f.paint(t, &[(u - 42.0, 256.0), (u, 340.0), (u + 42.0, 256.0)], RED);
                f.rect(t, (u - 9.0, 176.0), (u + 9.0, 214.0), INSIDE);
                f.rect(t, (u - 9.0, 60.0), (u + 9.0, 98.0), INSIDE);
                for (a, v) in [(-20.0, 130.0), (14.0, 36.0), (16.0, 234.0)] {
                    f.rect(t, (u + a - 9.0, v - 5.0), (u + a + 9.0, v + 5.0), dark);
                }
            }
            f.paint(
                t,
                &[(-40.0, 0.0), (-40.0, 58.0), (0.0, 86.0), (40.0, 58.0), (40.0, 0.0)],
                INSIDE,
            );
            for u in [-22.0, 0.0, 22.0] {
                f.rect(t, (u - 4.0, 0.0), (u + 4.0, 66.0), [214.0, 170.0, 90.0]);
            }
            for v in [22.0, 48.0] {
                f.rect(t, (-38.0, v - 4.0), (38.0, v + 4.0), [214.0, 170.0, 90.0]);
            }
        }
    }
    if f.kind >= 4 {
        // mended with whatever there was
        for (u, v, lean) in [(-104.0, 60.0, 18.0), (92.0, 150.0, -22.0), (-70.0, 232.0, 12.0)] {
            f.paint(
                t,
                &[
                    (u - 44.0, v - lean - 11.0),
                    (u - 44.0, v - lean + 11.0),
                    (u + 44.0, v + lean + 11.0),
                    (u + 44.0, v + lean - 11.0),
                ],
                PLANK,
            );
        }
    }
}

/// It bursts into its boards: they jump up, turn over and are gone.
fn bursts(fx: &mut Fx, f: &Front, b: f64, seed: u32) {
    let u = seg(b, BURSTS, BURSTS + 0.75);
    if u >= 1.0 {
        return;
    }
    let mid = f.at(0.0, 150.0);
    for i in 0..10u32 {
        let d = |k: u64| dice(seed, 300 + u64::from(i) * 9 + k);
        let (u0, v0) = (
            [-120.0, -60.0, 0.0, 60.0, 120.0][(i % 5) as usize],
            if i < 5 { 40.0 } else { 260.0 },
        );
        let from = f.at(u0, v0);
        let way = angle((mid.0, mid.1), (from.0, from.1));
        let far = polar((from.0, from.1), way, (40.0 + 30.0 * d(0)) * eo(u));
        let h = 8.0 + 4.0 * (46.0 + 30.0 * d(1)) * u * (1.0 - u);
        let k = 1.0 - ei(seg(u, 0.4, 1.0));
        let mut t = Tool::sized(Place::level(up(far, h), way + 5.0 * d(2) * u), k);
        let tone = 0.85 + 0.25 * d(3);
        t.slab(
            &[(-42.0, -13.0), (-42.0, 13.0), (42.0, 13.0), (42.0, -13.0)],
            PLANK.map(|c| (c * tone).min(255.0)),
        );
        fx.tool(t);
    }
}

/// One crumb on its ball, flicked off.
fn crumb(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (x, y, h) = s.top(p.who);
    let lies = (x + 6.0, y - 16.0, h + 4.0);
    if b < 0.7 {
        return;
    }
    let at = match after(b, 1.3, 0.6) {
        _ if b < 1.3 => up((lies.0, lies.1), lies.2 + 90.0 * (1.0 - ei(seg(b, 0.7, 1.0)))),
        Some(u) => Throw::new(lies, (x + 120.0, y + 20.0, 6.0), 50.0).at(u),
        None => return,
    };
    let mut t = Tool::new(Place::facing(at, 6.0 * b));
    t.slab(&[(-9.0, -5.0), (-6.0, 7.0), (8.0, 6.0), (9.0, -6.0)], PLANK);
    fx.tool(t);
}
