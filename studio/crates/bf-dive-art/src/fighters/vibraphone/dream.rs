//! IN YOUR DREAMS: a nightcap, the best turn of your life, and the mallet that wakes you up.

use super::*;

/// How long the dream goes on after its own big beat: until there it is all true. Then the mallet has half a beat.
const CROWN: f64 = 0.35;
const BOWS: f64 = 0.8;
const WOBBLES: f64 = 1.2;
const ENDS: f64 = 1.625;
const BONK: f64 = 2.0;
/// How much bigger it is in its dream.
const GIANT: f64 = 2.02;

const PINK: V3 = [255.0, 176.0, 212.0];
const PUFF: V3 = [246.0, 138.0, 186.0];

/// A long nightcap on a ball round `mid` that is `r` in radius: turned by `roll`, its tip hanging to `side`, and `sways` with it.
fn nightcap_on(fx: &mut Fx, mid: P3, r: f64, roll: f64, (side, sways): (f64, f64)) {
    let k = r / MID;
    if k < 0.05 {
        return;
    }
    // (before its ball, and round the same middle)
    let mut t = Tool::sized(Place::facing(moved(mid, (0.0, 26.0 * k, 26.0 * k)), roll), k);
    let up = 4.0;
    let deep = [140.0, 100.0, 224.0];
    let tip = (side * (52.0 + 5.0 * sways), up + 58.0 - 15.0 * sways);
    let pts = [
        (0.0, up + 34.0),
        (side * 4.0, up + 60.0),
        (side * 18.0, up + 82.0),
        (side * 38.0, up + 80.0),
        tip,
    ];
    t.taper(&pts, 27.0, 6.5, LILAC);
    // stripes round it
    for (a, z, r0) in [(0usize, 0.62, 23.5), (1, 0.55, 18.0), (2, 0.5, 12.5), (3, 0.45, 8.0)] {
        let (p, q) = (pts[a], pts[a + 1]);
        let at = along(p, q, z);
        let across = angle(p, q) + 0.5 * dmath::PI;
        t.taper(&[polar(at, across, -r0), polar(at, across, r0)], 3.6, 3.6, deep)
            .flat();
    }
    t.dot(tip, 11.0, WHITE)
        .dot((tip.0 - 3.0, tip.1 + 3.0), 6.0, WHITE)
        .flat();
    // the fur round its rim
    for i in 0..7 {
        let v = f64::from(i) / 3.0 - 1.0;
        t.dot((29.0 * v, up + 33.0 - 6.0 * v * v), 8.0, WHITE);
    }
    t.taper(
        &[(-28.0, up + 29.0), (0.0, up + 35.0), (28.0, up + 29.0)],
        5.0,
        5.0,
        WHITE,
    )
    .flat();
    fx.tool(t);
}

/// Which way the tip hangs: to the side with more room.
fn side_of(s: &Scene, who: usize) -> f64 {
    if s.foot(who).0 < s.geo.side() / 2.0 { 1.0 } else { -1.0 }
}

// ---- it gets the cap

pub(super) fn nightcap(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("nightcap") else { return };
    let foe = t.who[0];
    if b < 0.0 {
        // shaken out over its own head, and off it spins
        let grown = spring(seg(b, -3.2, -2.5));
        let u = seg(b, -0.8, 0.0);
        let side = side_of(s, foe);
        let own = moved(s.mid(p.who), (0.0, 0.0, 66.0 + 5.0 * wave(b)));
        let over = moved(s.mid(foe), (0.0, 0.0, 0.0));
        let at = Throw::new(own, over, 74.0).in_view(s, 60.0).at(eo(u) * u.sqrt());
        let shakes = 0.3 * wave(2.0 * b) * (1.0 - seg(b, -1.2, -0.8));
        let turned = shakes + side * dmath::TAU * eo(u);
        nightcap_on(fx, at, 1.1 * MID * grown, turned, (side, wave(1.0 * b)));
        return;
    }
    if let Some(u) = after(b, 0.0, 0.8) {
        // poff
        let (x, y, h) = s.mid(foe);
        for i in 0..10u32 {
            let d = |k: u64| dice(p.sn, 7 * u64::from(i) + k);
            let a = (f64::from(i) + 0.6 * d(0)) * dmath::TAU / 10.0;
            let q = polar((0.0, 0.0), a, 34.0 + 52.0 * eo(u));
            let at = (x + q.0, y + 20.0, h + 34.0 + 0.6 * q.1);
            fx.puff(
                at,
                20.0 + 8.0 * d(1),
                if i % 2 == 0 { LILAC } else { PUFF },
                u,
                u64::from(p.sn + i),
            );
        }
        for i in 0..3 {
            let a = 0.5 + 1.05 * f64::from(i);
            let q = polar((0.0, 0.0), -a, 40.0 + 60.0 * eo(u));
            little_star(fx, (x + q.0, y + 24.0, h + 30.0 - q.1), 15.0 * (1.0 - u), 0.5 * u, SAND);
        }
    }
}

pub(super) fn gets_it(_: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("nightcap") else { return Body::SAME };
    if t.who[0] == who {
        let k = hop(b, -0.05, 0.4);
        return Body {
            squash: (1.0 + 0.3 * k, 1.0 - 0.34 * k),
            ..Body::SAME
        };
    }
    if who == p.who {
        let k = hop(b, -1.05, -0.5);
        return Body {
            by: (0.0, 0.0, 20.0 * k),
            squash: (1.0 - 0.08 * k, 1.0 + 0.12 * k),
            ..Body::SAME
        };
    }
    Body::SAME
}

// ---- its turn

/// What there is to know of a dream.
struct Dream<'t> {
    t: &'t Told,
    /// Its own big beat, in beats of the cap.
    one: f64,
}

impl Dream<'_> {
    fn of(it: &Stay) -> Option<Dream<'_>> {
        it.all("dream").next().map(|t| Dream { t, one: t.b + 3.0 })
    }

    /// The beat of its turn, if it dreams just now.
    fn now(&self, it: &Stay, b: f64) -> Option<f64> {
        let c = b - self.one;
        ((-3.0..ENDS).contains(&c) && b < it.goes).then_some(c)
    }

    /// Where it is in its dream at beat `c`: its foot, how high over the floor, and how big.
    fn hero(&self, s: &Scene, c: f64) -> ((f64, f64), f64, f64) {
        let all = &self.t.sq;
        let n = all.len() - 2;
        let lands = |i: usize| -1.0 - 0.7 * (n - 1 - i) as f64;
        let (mut at, mut high) = (s.at(all[0]), 0.0);
        let mut big = 1.0;
        for i in 0..n {
            let u = seg(c, lands(i) - 0.42, lands(i));
            at = along(at, s.at(all[i + 1]), u * u * (3.0 - 2.0 * u));
            high += 60.0 * bump(u);
            let grows = seg(c, lands(i), lands(i) + 0.3);
            big += (GIANT - 1.0) / n as f64 * (spring(grows));
        }
        if n == 0 {
            big = lerp(1.0, GIANT, spring(seg(c, -2.8, -1.2)));
        }
        // the leap: right onto where the other one stands
        let u = seg(c, -0.55, 0.0);
        let to = s.at(all[all.len() - 1]);
        let (x, y) = along(at, to, u);
        // (then it steps back from what is left)
        let back = 44.0_f64.min(y + 10.0).max(0.0) * eo(seg(c, 0.22, 0.45));
        (
            (x, y - back),
            high + 150.0 * bump(dmath::pow(u, 0.8)) + 24.0 * hop(c, 0.22, 0.45),
            big,
        )
    }
}

/// The nightcap: on its head until it wakes up.
pub(super) fn cap(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let on = it.came.who[0];
    if !s.there(on) {
        return;
    }
    let side = side_of(s, on);
    let dream = Dream::of(it);
    let c = dream.as_ref().and_then(|d| d.now(it, b));
    let (mid, r) = s.ball(on).unwrap_or((s.mid(on), MID));
    if let (Some(d), Some(c)) = (&dream, c) {
        dreamt(fx, s, it, d, c);
        let bows = bow(c);
        nightcap_on(fx, mid, r, bows, (side, wave(0.7 * c) - 0.6 * hop(c, -0.5, 0.0)));
        crown(fx, mid, r, bows, seg(c, CROWN - 0.25, CROWN));
        return;
    }
    // awake again, it hops off by itself
    let out = seg(b, it.goes + 0.75, it.goes + 1.15);
    let sleeps = 0.12 * wave(0.25 * b) * eo(seg(b, 0.4, 1.0));
    let woken = 9.0 * hop(b, it.goes, it.goes + 0.4);
    if out < 1.0 {
        let at = moved(mid, (0.0, 0.0, 40.0 * eo(out) + woken));
        nightcap_on(
            fx,
            at,
            r * (1.0 - ei(out)),
            sleeps * side + side * 2.0 * out,
            (side, wave(0.25 * b)),
        );
    }
    if let Some(d) = &dream {
        wakes(fx, s, it, on, b - d.one);
    }
}

/// It bows to the left and to the right, radians.
fn bow(c: f64) -> f64 {
    0.5 * hop(c, BOWS - 0.05, BOWS + 0.32) - 0.5 * hop(c, BOWS + 0.32, BOWS + 0.7)
}

/// What is to be seen of the dream at beat `c` besides the two of them.
fn dreamt(fx: &mut Fx, s: &Scene, it: &Stay, d: &Dream, c: f64) {
    let at = s.at(d.t.sq[d.t.sq.len() - 1]);
    let (hero, high, big) = d.hero(s, c);
    // thud, thud
    let n = d.t.sq.len() - 2;
    for i in 0..n {
        let lands = -1.0 - 0.7 * (n - 1 - i) as f64;
        let q = s.at(d.t.sq[i + 1]);
        fx.dust(q, 60.0 + 14.0 * i as f64, seg(c, lands, lands + 0.7), it.id.into());
        fx.shock(
            q,
            90.0 + 30.0 * i as f64,
            seg(c, lands, lands + 0.45),
            s.color(it.came.who[0]),
        );
    }
    if c < 0.0 {
        // its shadow comes over the little one
        let near = seg(c, -0.5, 0.0);
        if near > 0.0 {
            fx.floor().ellipse(at, 84.0 * near, 74.0 * near, [10.0, 4.0, 20.0], 0.5);
        }
        if high > 60.0 {
            let trail: Vec<P3> = (0..=6)
                .map(|i| {
                    let (p, h, big) = d.hero(s, (c - 0.03 * f64::from(6 - i)).max(-0.55));
                    up(p, h + MID * big)
                })
                .collect();
            fx.trail(&trail, 90.0 * 0.5 * big, s.color(it.came.who[0]), 0.4);
        }
        return;
    }
    let age = c * s.beat;
    fx.blow(up(at, 50.0), None, SAND, 2.3, age, it.id.into());
    let dips = 26.0 * dmath::exp(-4.0 * c) * dmath::cos(9.0 * c);
    let water = seg(c, WOBBLES, ENDS);
    fx.stage(Moved {
        by: (0.0, 0.0, -dips),
        ..Moved::tipped(5.0 * water * wave(2.6 * c), 3.0 * water * wave(2.6 * c + 0.25))
    });
    fx.apart(5.0 * water);
    wreck(fx, s, it, at, c);
    // its health runs out, to nothing, and the empty bar falls down
    let left = 1.0 - eo(seg(c, 0.05, 0.5));
    let falls = ei(seg(c, 0.55, 0.85));
    let (x, y) = (hero.0, at.1 + 58.0);
    let h = lerp(74.0, 10.0, falls);
    let slant = 16.0 * eo(seg(c, 0.45, 0.6));
    fx.bar(Bar::of(s, it.by, (x - 34.0, y, h + slant), (x + 34.0, y, h - slant)).filled(left));
    // it is only a dream: everything is pink, and a cloud lies round the picture
    let pink = eo(seg(c, 0.0, 0.25));
    fx.lamps().fill(PINK, 0.85 * pink);
    for (col, row) in s.geo.squares() {
        let (x, y, w, h) = s.geo.sq_rect(f64::from(col), f64::from(row), 0.0);
        fx.floor().rect(x, y, w, h, PINK, 0.3 * pink);
    }
    clouds(fx, s, c, spring(seg(c, 0.0, 0.35)));
}

/// What is left of the Vibraphone: its glass, and its silver bars that rain down one after the other.
fn wreck(fx: &mut Fx, s: &Scene, it: &Stay, at: (f64, f64), c: f64) {
    let glass = mix(s.color(it.by), WHITE, 0.35);
    for i in 0..20u32 {
        let d = |k: u64| dice(it.id, 300 + 8 * u64::from(i) + k);
        let bar = i % 2 == 0;
        let way = (f64::from(i) + 0.6 * d(0)) * dmath::TAU / 20.0;
        let far = 84.0 + 62.0 * d(1);
        let lands = 0.42 + 0.3 * d(2);
        let u = seg(c, 0.0, lands);
        let p = polar(at, way, far * (0.3 + 0.7 * eo(u)));
        let h = 5.0 + 4.0 * (50.0 + 70.0 * d(3)) * u * (1.0 - u) + 12.0 * hop(c, lands, lands + 0.16);
        let turns = 9.0 * d(4) + 7.0 * (1.0 - u);
        let page = if u < 1.0 {
            Place::facing(up(p, h), turns)
        } else {
            Place::level(up(p, h), turns)
        };
        let mut t = Tool::new(page);
        if bar {
            let half = 16.0 + 9.0 * d(5);
            t.rod((-half, 0.0), (half, 0.0), 6.5, [206.0, 212.0, 236.0])
                .metal()
                .dot((-0.7 * half, 0.0), 1.8, INK)
                .flat()
                .dot((0.7 * half, 0.0), 1.8, INK)
                .flat();
        } else {
            let r = 13.0 + 8.0 * d(5);
            let corner = |a: f64, k: f64| polar((0.0, 0.0), a, k * r);
            t.slab(
                &[corner(0.1, 1.2), corner(2.0, 0.9), corner(3.4, 1.0), corner(4.7, 0.5)],
                glass,
            );
        }
        fx.tool(t);
    }
}

/// A golden crown round the rim of the cap, `u` of its way down.
fn crown(fx: &mut Fx, mid: P3, r: f64, roll: f64, u: f64) {
    if u <= 0.0 {
        return;
    }
    let k = r / MID;
    let place = Place::facing(moved(mid, (0.0, 30.0 * k, 30.0 * k)), roll);
    let high = 100.0 * (1.0 - u * u);
    let mut t = Tool::sized(place.moved(place.point((0.0, high))), k);
    let gold = [255.0, 204.0, 60.0];
    let y = |v: f64| 31.0 - 7.0 * v * v;
    let mut line = vec![(-31.0, y(1.0) - 2.0)];
    for i in 0..5 {
        let v = f64::from(i) / 2.0 - 1.0;
        line.push((33.0 * v, y(v) + 26.0));
        if i < 4 {
            let v = v + 0.25;
            line.push((32.0 * v, y(v) + 11.0));
        }
    }
    line.extend([
        (31.0, y(1.0) - 2.0),
        (16.0, y(0.5) - 4.0),
        (0.0, y(0.0) - 5.0),
        (-16.0, y(0.5) - 4.0),
    ]);
    t.slab(&line, gold);
    for i in 0..5 {
        let v = f64::from(i) / 2.0 - 1.0;
        t.dot(
            (33.0 * v, y(v) + 27.0),
            4.0,
            if i % 2 == 0 { [255.0, 96.0, 130.0] } else { WHITE },
        );
    }
    t.taper(
        &[(-30.0, y(1.0) + 3.0), (0.0, y(0.0) + 1.0), (30.0, y(1.0) + 3.0)],
        2.4,
        2.4,
        [214.0, 140.0, 30.0],
    )
    .flat();
    fx.tool(t);
    if u >= 1.0 {
        fx.glow(place.point((0.0, 40.0 * k)), 60.0 * k, SAND, 0.5);
    }
}

/// A soft pink cloud all round the stage, `k` of it there; it swells to and fro.
fn clouds(fx: &mut Fx, s: &Scene, c: f64, k: f64) {
    if k <= 0.02 {
        return;
    }
    let (wide, deep) = (s.geo.side(), s.geo.depth());
    let mut lump = |at: P3, r: f64, i: u32| {
        let d = |n: u64| dice(900 + i, n);
        let swell = 1.0 + 0.07 * wave(0.9 * c + d(0));
        let r = r * k * swell * (0.85 + 0.3 * d(1));
        let mut t = Tool::new(Place::facing(at, 0.0));
        t.dot((0.0, 0.0), r, PUFF)
            .dot((-0.75 * r, -0.2 * r), 0.72 * r, PUFF)
            .dot((0.78 * r, -0.25 * r), 0.68 * r, PUFF)
            .oval((-0.1 * r, 0.1 * r), 0.8 * r, 0.66 * r, [255.0, 192.0, 218.0])
            .flat();
        fx.tool(t);
    };
    let n = (wide / 74.0).ceil() as u32;
    for i in 0..=n {
        let x = lerp(-34.0, wide + 34.0, f64::from(i) / f64::from(n));
        lump((x, deep + 34.0, -8.0), 50.0, i);
        lump((x, -30.0, 128.0), 44.0, 40 + i);
    }
    let n = (deep / 74.0).ceil() as u32;
    for i in 0..n {
        let y = lerp(0.0, deep, (f64::from(i) + 0.3) / f64::from(n));
        lump((-40.0, y, 12.0), 46.0, 80 + i);
        lump((wide + 40.0, y, 12.0), 46.0, 120 + i);
    }
}

/// Beat `c` after the dream: the mallet hangs over it, bonk; then it is tucked in.
fn wakes(fx: &mut Fx, s: &Scene, it: &Stay, on: usize, c: f64) {
    if !(ENDS..BONK + 1.4).contains(&c) {
        return;
    }
    let (x, y, _) = s.mid(on);
    let mine = s.foot(it.by);
    let side = if mine.0 >= x { 1.0 } else { -1.0 };
    let there = eo(seg(c, ENDS, ENDS + 0.15)) * (1.0 - ei(seg(c, BONK + 0.5, BONK + 0.75)));
    let hand = (x + 118.0 * side, y + 6.0, 96.0);
    let down = ei(seg(c, BONK - 0.13, BONK));
    let back = 0.5 * eo(seg(c, BONK + 0.08, BONK + 0.45));
    let a = lerp(1.35, 0.06, down) + back;
    let long = 116.0 * there.max(0.01);
    let head = (
        hand.0 - side * long * dmath::cos(a),
        hand.1,
        hand.2 + long * dmath::sin(a),
    );
    mallet(fx, hand, head, there);
    if c >= BONK {
        fx.blow(
            (x, y, 92.0),
            None,
            ROSE_GOLD,
            1.0,
            (c - BONK) * s.beat,
            u64::from(it.id) + 9,
        );
        dizzy(
            fx,
            s.top(on),
            1.4 * (c - BONK),
            there * seg(c, BONK + 0.1, BONK + 0.3),
            SAND,
        );
    }
    // a small blanket, up to its chin
    let u = seg(c, BONK + 0.4, BONK + 0.7);
    let gone = seg(c, BONK + 1.15, BONK + 1.4);
    if u > 0.0 && gone < 1.0 {
        let fall = 70.0 * (1.0 - eo(u));
        let mut t = Tool::sized(
            Place::facing((x, y + 34.0, MID + 34.0 + fall), 0.25 * side * (1.0 - eo(u))),
            1.0 - ei(gone),
        );
        blanket(&mut t);
        fx.tool(t);
    }
}

/// A night blue blanket with stars on it over the lower half of a ball round the middle of the page.
fn blanket(t: &mut Tool) {
    let blue = [52.0, 62.0, 158.0];
    let mut line = vec![(-44.0, 6.0), (0.0, 0.0), (44.0, 6.0), (52.0, -30.0)];
    for i in 0..=6 {
        let v = 1.0 - f64::from(i) / 3.0;
        line.push((50.0 * v, -44.0 + if i % 2 == 0 { 0.0 } else { -7.0 }));
    }
    line.push((-52.0, -30.0));
    t.slab(&line, blue);
    // its white hem is turned down
    t.taper(&[(-44.0, 6.0), (0.0, 0.0), (44.0, 6.0)], 5.5, 5.5, WHITE);
    for (x, y, r) in [(-28.0, -16.0, 6.5), (2.0, -26.0, 8.0), (29.0, -14.0, 6.0)] {
        t.slab(&star(x, y, r), SAND).flat();
    }
}

/// A star with five points on a page.
pub(super) fn star(x: f64, y: f64, r: f64) -> Vec<(f64, f64)> {
    let point = |i: i32| {
        let a = dmath::PI * (0.5 + 0.2 * f64::from(i));
        polar((x, y), a, if i % 2 == 0 { r } else { 0.45 * r })
    };
    (0..10).map(point).collect()
}

pub(super) fn dreams(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let on = it.came.who[0];
    let sleepy = |b: f64| Body {
        roll: 7.0 * wave(0.25 * b),
        ..Body::SAME
    };
    let Some(d) = Dream::of(it) else {
        return if who == on && b < it.goes {
            sleepy(b).part(eo(seg(b, 0.4, 1.0)))
        } else {
            Body::SAME
        };
    };
    if let Some(c) = d.now(it, b) {
        let water = 8.0 * seg(c, WOBBLES, ENDS) * wave(3.0 * c);
        if who == on {
            let (at, high, big) = d.hero(s, c);
            let from = s.at(d.t.sq[0]);
            let ducks = hop(c, -0.95, -0.45);
            let flat = hop(c, -0.03, 0.4);
            let turned = bow(c).to_degrees();
            return Body {
                by: (at.0 - from.0 + water, at.1 - from.1, high),
                scale: big,
                squash: (1.0 + 0.16 * ducks + 0.22 * flat, 1.0 - 0.2 * ducks - 0.24 * flat),
                roll: turned,
                // (its crown is there)
                bar: 1.0 - seg(c, 0.0, 0.1),
                ..Body::SAME
            };
        }
        if who == it.by {
            // so small, and how it trembles
            if c >= 0.0 {
                return Body::HIDDEN;
            }
            let fear = seg(c, -1.6, -1.2);
            return Body {
                by: (2.4 * fear * wave(8.0 * c), 0.0, 0.0),
                squash: (1.0 + 0.1 * fear, 1.0 - 0.16 * fear),
                ..Body::SAME
            };
        }
        return Body {
            by: (water, 0.0, 30.0 * hop(c, 0.03, 0.4)),
            ..Body::SAME
        };
    }
    let c = b - d.one;
    if c < -3.0 {
        return if who == on { sleepy(b) } else { Body::SAME };
    }
    if who == on {
        let k = hop(c, BONK - 0.05, BONK + 0.45);
        let sleeps = 1.0 - seg(c, BONK - 0.1, BONK);
        return Body {
            squash: (1.0 + 0.4 * k, 1.0 - 0.46 * k),
            ..sleepy(b).part(sleeps)
        };
    }
    if who == it.by {
        // whole again, it has a good stretch
        let k = hop(c, ENDS, BONK - 0.02);
        return Body {
            squash: (1.0 - 0.12 * k, 1.0 + 0.24 * k),
            ..Body::SAME
        };
    }
    Body::SAME
}
