//! Cuckoo: it taps here, and over there, at the end of the enemy's row, a little door opens and a giant cuckoo shoots out.

use super::super::prelude::*;
use super::{LINE, SKY, YELLOW, mallet, tinkles};

const TAP: f64 = -1.0;
const OPENS: f64 = -0.5;

const WOOD: V3 = [146.0, 86.0, 42.0];
const DARK_WOOD: V3 = [98.0, 52.0, 26.0];
const LIGHT_WOOD: V3 = [196.0, 128.0, 68.0];
const BEAK: V3 = [240.0, 52.0, 44.0];
const BLUE: V3 = [52.0, 128.0, 240.0];

/// What the rules told: whom, from which side (1: from the right end of the row), how many pecks.
struct House {
    foe: usize,
    side: f64,
    pecks: usize,
    at: (f64, f64),
}

impl House {
    fn of(s: &Scene, p: &Played) -> Option<House> {
        let t = p.told("door")?;
        let side = t.n.signum();
        let row = s.at(*t.sq.first()?).1;
        let foe = *t.who.first()?;
        let edge = if side > 0.0 { s.geo.x1() } else { s.geo.x0 };
        // (all of it on the stage, as far as whoever stands there leaves room for it)
        let room = (edge - s.foot_at(foe, p.one - 0.02).0).abs();
        let edge = edge - side * (room - 130.0).clamp(-24.0, 54.0);
        Some(House {
            foe,
            side,
            pecks: t.n.abs() as usize,
            at: (edge, row),
        })
    }

    fn last(&self) -> f64 {
        0.5 * (self.pecks as f64 - 1.0)
    }

    /// How far the bird is out: 0 in its house, 1 with its beak on the enemy.
    fn out(&self, b: f64) -> f64 {
        if b < 0.0 {
            return ei(seg(b, -0.16, 0.0));
        }
        let last = self.last();
        if b >= last {
            return 1.0 - ei(seg(b, last + 0.28, last + 0.75));
        }
        // (back a little, and again)
        let u = (b * 2.0).rem_euclid(1.0);
        1.0 - 0.42 * eo(seg(u, 0.1, 0.55)) * (1.0 - ei(seg(u, 0.7, 1.0)))
    }

    /// How far the door is open.
    fn open(&self, b: f64) -> f64 {
        spring(seg(b, OPENS, OPENS + 0.25)) * (1.0 - ei(seg(b, self.last() + 0.75, self.last() + 0.95)))
    }

    /// The door itself, there or not.
    fn there(&self, b: f64) -> f64 {
        eo(seg(b, -1.0, -0.7)) * (1.0 - ei(seg(b, self.last() + 1.3, self.last() + 1.6)))
    }
}

pub fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(house) = House::of(s, p) else {
        return Body::SAME;
    };
    let mut own = Body::SAME;
    if who == p.who {
        // it bends over for the tap, so gently
        let k = there(b, -1.9, -0.7, 0.4);
        own.roll = 9.0 * k * if s.mid(house.foe).0 >= s.mid(who).0 { 1.0 } else { -1.0 };
        own.squash = (1.0 + 0.04 * k, 1.0 - 0.05 * k);
        return own;
    }
    if who != house.foe {
        return own;
    }
    // it looks at the Glockenspiel: what was that?
    let toward = if s.mid(p.who).0 >= s.mid(who).0 { 1.0 } else { -1.0 };
    own.roll = 13.0 * toward * there(b, TAP + 0.1, 0.02, 0.15);
    for i in 0..house.pecks {
        let last = i + 1 == house.pecks;
        let Some(u) = after(b, 0.5 * i as f64, if last { 0.9 } else { 0.45 }) else {
            continue;
        };
        let much = if last { 1.0 } else { 0.4 };
        let back = 1.0 - spring(u);
        own.by.0 -= house.side * (46.0 * much) * bump((u * 1.5).min(1.0));
        own.by.2 += if last { 26.0 * bump((1.6 * u).min(1.0)) } else { 0.0 };
        own.roll -= house.side * 44.0 * much * back;
        own.squash.0 *= 1.0 - 0.24 * much * (1.0 - seg(u, 0.0, 0.3));
        own.squash.1 *= 1.0 + 0.16 * much * (1.0 - seg(u, 0.0, 0.3));
    }
    own
}

pub fn cuckoo(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(house) = House::of(s, p) else { return };
    tap(fx, s, p, &house, b);
    let k = house.there(b);
    if k <= 0.01 {
        return;
    }
    // the bird comes from inside: its house is behind it
    house_of_wood(fx, &house, k, house.open(b), b);
    let out = house.out(b);
    if b >= OPENS && house.open(b) > 0.1 {
        let (x, y, z) = s.mid(house.foe);
        let near = (x + house.side * 116.0, y + 6.0, z.max(MID) + 6.0);
        // (where it was before it was hit: it stays there with its beak)
        let near = if b >= 0.0 {
            let (fx_, fy) = s.foot_at(house.foe, p.one - 0.02);
            (fx_ + house.side * 112.0, fy + 6.0, MID + 8.0)
        } else {
            near
        };
        let home = (house.at.0 - 14.0 * house.side, house.at.1 + 6.0, 62.0);
        let at = (
            lerp(home.0, near.0, out),
            lerp(home.1, near.1, out),
            lerp(home.2, near.2, out) + 8.0 * bump(out),
        );
        if out > 0.02 {
            tongs(fx, home, (at.0 + 44.0 * house.side, at.1 - 4.0, at.2 - 6.0), out);
        }
        // open before a peck, shut on it
        let gape = {
            let u = (2.0 * b).rem_euclid(1.0);
            if b < 0.0 || b >= house.last() + 0.12 {
                if b > house.last() + 0.75 { 0.2 } else { 1.0 }
            } else {
                seg(u, 0.2, 0.6)
            }
        };
        let size = lerp(0.62, 1.0, seg(out, 0.0, 0.5));
        bird(fx, at, -house.side, size, gape, b);
    }
    for i in 0..house.pecks {
        let (t, last) = (0.5 * i as f64, i + 1 == house.pecks);
        let (x, y) = s.foot_at(house.foe, p.one - 0.02);
        let at = (x + house.side * 40.0, y + 10.0, MID + 6.0);
        let way = if house.side > 0.0 { dmath::PI } else { 0.0 };
        let age = (b - t) * s.beat;
        fx.blow(
            at,
            Some(way),
            if last { YELLOW } else { SKY },
            if last { 1.35 } else { 0.55 },
            age,
            u64::from(p.sn) * 7 + i as u64,
        );
        if last {
            fx.star(at, 62.0, YELLOW, age, u64::from(p.sn));
            fx.flash(at, YELLOW, 1.3, 120.0, age);
            for n in 0..5u32 {
                feather(fx, at, house.side, (b - t) / 1.6, u64::from(p.sn + n));
            }
        }
    }
}

/// One yellow feather that sails down.
fn feather(fx: &mut Fx, from: P3, side: f64, u: f64, seed: u64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let d = |n: u64| dice(seed as u32, n);
    let x = from.0 + side * (20.0 + 90.0 * d(1)) * eo(u) + 16.0 * wave(1.5 * u + d(2));
    let at = (
        x,
        from.1 + 40.0 * (d(3) - 0.3) * u,
        (from.2 + 40.0 * bump((2.0 * u).min(1.0))) * (1.0 - u) + 5.0,
    );
    let mut t = Tool::sized(
        Place::facing(at, 1.2 * wave(1.5 * u + d(2))),
        1.0 - 0.6 * seg(u, 0.85, 1.0),
    );
    t.slab(
        &[
            (-16.0, 0.0),
            (-6.0, 7.0),
            (10.0, 6.0),
            (16.0, 0.0),
            (10.0, -6.0),
            (-6.0, -7.0),
        ],
        YELLOW,
    )
    .rod((-20.0, 0.0), (10.0, 0.0), 1.6, WHITE)
    .flat();
    fx.tool(t);
}

/// The Glockenspiel's own part: one bar of steel, one tiny tap.
fn tap(fx: &mut Fx, s: &Scene, p: &Played, house: &House, b: f64) {
    let k = there(b, -2.8, 0.7, 0.35);
    if k <= 0.0 {
        return;
    }
    let (x, y, _) = s.mid(p.who);
    let dir = if s.mid(house.foe).0 >= x { 1.0 } else { -1.0 };
    let bar = (x + 64.0 * dir, y + 26.0, 26.0 + 2.0 * wave(b));
    let mut t = Tool::sized(Place::facing(bar, 0.0), eo(k));
    t.slab(
        &[(-26.0, -7.0), (-26.0, 7.0), (26.0, 7.0), (26.0, -7.0)],
        [196.0, 222.0, 240.0],
    )
    .metal()
    .dot((-18.0, 0.0), 3.0, LINE)
    .flat()
    .dot((18.0, 0.0), 3.0, LINE)
    .flat();
    fx.tool(t);
    // up, a long wait, and the smallest touch
    let lift = 46.0 * eo(seg(b, -2.4, -1.7)) * (1.0 - ei(seg(b, TAP - 0.25, TAP))) + 22.0 * eo(seg(b, TAP, TAP + 0.3));
    let ang = -dmath::PI / 2.0 - dir * (0.9 - 0.5 * seg(lift, 0.0, 46.0));
    mallet(fx, (bar.0, bar.1 + 4.0, bar.2 + 20.0 + lift), ang, eo(k));
    tinkles(fx, (bar.0, bar.1 + 6.0, bar.2 + 10.0), b - TAP);
}

/// The door in its frame with the carved roof over it, half turned to the row: `open` 0 to 1, `k` of it there.
fn house_of_wood(fx: &mut Fx, house: &House, k: f64, open: f64, b: f64) {
    let (x, y) = house.at;
    let shakes = 1.6 * wave(6.0 * b) * there(b, OPENS - 0.3, OPENS + 0.4, 0.1);
    let at = (x + shakes, y - 14.0, 0.0);
    let size = 0.2 + 0.8 * spring(k).min(1.15);
    let mut t = Tool::sized(Place::facing(at, 0.0), size * if k < 0.05 { 0.0 } else { 1.0 });
    let m = |px: f64| -house.side * px;
    // (a page on which `into the row` is +1)
    let on = |pts: &[(f64, f64)]| -> Vec<(f64, f64)> { pts.iter().map(|q| (m(q.0), q.1)).collect() };
    // its roof with the carved leaves, the frame and the dark inside
    t.slab(
        &on(&[
            (-70.0, 96.0),
            (0.0, 158.0),
            (70.0, 96.0),
            (62.0, 84.0),
            (0.0, 138.0),
            (-62.0, 84.0),
        ]),
        DARK_WOOD,
    );
    t.slab(
        &on(&[(-60.0, 0.0), (-60.0, 90.0), (0.0, 144.0), (60.0, 90.0), (60.0, 0.0)]),
        WOOD,
    );
    t.slab(
        &on(&[(-44.0, 6.0), (-44.0, 98.0), (44.0, 98.0), (44.0, 6.0)]),
        [28.0, 16.0, 30.0],
    )
    .flat();
    for i in 0..6 {
        // leaves along the roof
        let u = (f64::from(i) + 0.5) / 6.0;
        let (lx, ly) = if u < 0.5 {
            (lerp(-70.0, 0.0, 2.0 * u), lerp(94.0, 156.0, 2.0 * u))
        } else {
            (lerp(0.0, 70.0, 2.0 * u - 1.0), lerp(156.0, 94.0, 2.0 * u - 1.0))
        };
        t.oval((m(lx), ly), 13.0, 9.0, [82.0, 142.0, 60.0]);
    }
    t.dot((0.0, 124.0), 9.0, BEAK);
    // the door leaf turns about the side away from the row
    let wide = 88.0 * dmath::cos(2.2 * open.min(1.0));
    let hinge = -44.0;
    let edge = hinge + wide;
    let lean = 9.0 * dmath::sin(2.2 * open.min(1.0));
    t.slab(
        &on(&[(hinge, 6.0), (hinge, 98.0), (edge, 98.0 + lean), (edge, 6.0 - lean)]),
        LIGHT_WOOD,
    );
    let c = |u: f64, h: f64| (m(hinge + wide * u), h);
    let heart: Vec<(f64, f64)> = (0..18)
        .map(|i| {
            let a = f64::from(i) * dmath::TAU / 18.0;
            let sn = dmath::sin(a);
            let hx = sn * sn * sn;
            let hy = 0.81 * dmath::cos(a)
                - 0.31 * dmath::cos(2.0 * a)
                - 0.125 * dmath::cos(3.0 * a)
                - 0.06 * dmath::cos(4.0 * a);
            c(0.5 + 0.27 * hx, 58.0 + 23.0 * hy)
        })
        .collect();
    t.slab(&heart, [40.0, 20.0, 30.0]).flat();
    t.dot(c(0.86, 34.0), 4.5, YELLOW);
    fx.tool(t);
}

/// The zigzag arm that shoots it out, from its house to its back.
fn tongs(fx: &mut Fx, from: P3, to: P3, out: f64) {
    let long = (to.0 - from.0).abs();
    let n = 2 + (long / 74.0) as usize;
    let high = lerp(34.0, 22.0, out);
    let mut t = Tool::new(Place::facing(from, 0.0));
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let end = (to.0 - from.0, h * ((to.2 - from.2) - (to.1 - from.1)));
    let p = |i: usize, up: f64| {
        let (x, y) = along((0.0, 0.0), end, i as f64 / n as f64);
        (x, y + up * high)
    };
    for i in 0..n {
        for (a, z, col) in [(-1.0, 1.0, [150.0, 162.0, 186.0]), (1.0, -1.0, [206.0, 216.0, 234.0])] {
            t.rod(p(i, a), p(i + 1, z), 9.4, LINE).flat();
            t.rod(p(i, a), p(i + 1, z), 7.0, col).metal();
        }
    }
    for i in 0..n {
        let c = along(p(i, 0.0), p(i + 1, 0.0), 0.5);
        t.dot(c, 6.0, YELLOW);
    }
    fx.tool(t);
}

/// The fat yellow cuckoo from its side, its breast at `at`, looking to `dir`, its beak open by `gape`.
fn bird(fx: &mut Fx, at: P3, dir: f64, size: f64, gape: f64, b: f64) {
    let mut t = Tool::sized(Place::facing(at, 0.0), size);
    let on = |x: f64, y: f64| (dir * x, y);
    let line = |t: &mut Tool, pts: &[(f64, f64)], col: V3| {
        for i in 0..pts.len() {
            t.rod(pts[i], pts[(i + 1) % pts.len()], 2.4, LINE).flat();
        }
        t.slab(pts, col);
    };
    // the tail
    line(
        &mut t,
        &[
            on(-34.0, 8.0),
            on(-78.0, 30.0),
            on(-84.0, 14.0),
            on(-74.0, 2.0),
            on(-80.0, -10.0),
            on(-36.0, -14.0),
        ],
        BLUE,
    );
    // the body and the head in one fat drop
    t.oval(on(-8.0, -6.0), 46.4, 40.4, LINE).flat();
    t.dot(on(24.0, 26.0), 33.4, LINE).flat();
    t.oval(on(-8.0, -6.0), 44.0, 38.0, YELLOW);
    t.dot(on(24.0, 26.0), 31.0, YELLOW);
    t.oval(on(6.0, 4.0), 30.0, 30.0, YELLOW).flat();
    t.oval(on(2.0, -22.0), 28.0, 16.0, [255.0, 246.0, 178.0]).flat();
    // a tuft
    for (x, y) in [(6.0, 74.0), (18.0, 80.0), (32.0, 74.0)] {
        t.taper(&[on(22.0, 54.0), on(x, y)], 6.4, 4.2, LINE).flat();
        t.taper(&[on(22.0, 54.0), on(x, y)], 4.2, 2.2, BLUE).flat();
    }
    // its beak, wide open: cuck-oo
    let up_now = 26.0 * gape;
    let throat = [on(44.0, 34.0), on(62.0, 28.0), on(62.0, 14.0), on(44.0, 8.0)];
    if gape > 0.1 {
        t.slab(&throat, [120.0, 16.0, 40.0]).flat();
        t.oval(on(56.0, 16.0 - 0.1 * up_now), 12.0, 5.0, [255.0, 136.0, 160.0])
            .flat();
    }
    line(
        &mut t,
        &[
            on(46.0, 42.0),
            on(82.0, 24.0 + up_now),
            on(86.0, 18.0 + 0.8 * up_now),
            on(50.0, 21.0),
        ],
        BEAK,
    );
    line(
        &mut t,
        &[
            on(48.0, 20.0),
            on(80.0, 15.0 - 0.8 * up_now),
            on(74.0, 8.0 - 0.8 * up_now),
            on(44.0, 2.0),
        ],
        [204.0, 30.0, 40.0],
    );
    // a round eye and a red cheek
    t.dot(on(28.0, 36.0), 12.0, LINE).flat();
    t.dot(on(28.0, 36.0), 10.0, WHITE).flat();
    t.dot(on(31.0, 36.0), 5.6, INK).flat();
    t.dot(on(33.0, 39.0), 2.0, WHITE).flat();
    t.oval(on(22.0, 14.0), 8.0, 5.0, [255.0, 150.0, 70.0]).flat();
    // its wing flaps a little
    let flap = 9.0 * wave(3.0 * b);
    line(
        &mut t,
        &[
            on(8.0, 4.0),
            on(-14.0, 14.0 + 0.4 * flap),
            on(-44.0, 8.0 + flap),
            on(-56.0, -6.0 + flap),
            on(-34.0, -20.0),
            on(-6.0, -18.0),
        ],
        BLUE,
    );
    t.taper(
        &[on(-12.0, 4.0), on(-40.0, -1.0 + 0.7 * flap)],
        3.0,
        2.0,
        [140.0, 196.0, 255.0],
    )
    .flat();
    t.taper(
        &[on(-10.0, -7.0), on(-32.0, -10.0 + 0.4 * flap)],
        3.0,
        2.0,
        [140.0, 196.0, 255.0],
    )
    .flat();
    fx.tool(t);
}
