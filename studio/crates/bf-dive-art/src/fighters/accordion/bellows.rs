//! DA CAPO: the Accordion's bellows shoots out over the stage, bites onto somebody's back with a steel clip, and its other end
//! flips over and is bolted to the floor. However far that one walks, the bellows gets longer and thinner, and twang, it is
//! back where it began.

use super::*;

/// What its clip is made of.
const STEEL: V3 = [150.0, 160.0, 188.0];

/// The bellows itself from `from` to `to`, `wide` across and `arch` higher in its middle: ridges and valleys, a chrome frame
/// where it begins, and at its other end a clip, `open` so far (0 to 1).
fn pleats(fx: &mut Fx, from: P3, to: P3, wide: f64, arch: f64, open: f64) {
    const N: u32 = 8;
    let on = |i: u32| {
        let v = f64::from(i) / f64::from(N);
        moved(between(from, to, v), (0.0, 0.0, arch * bump(v)))
    };
    let mut way = (1.0, 0.0, 0.0);
    // (in pieces, so that it goes behind one ball and before the other)
    for i in 0..N {
        let (a, z) = (on(i), on(i + 1));
        way = (z.0 - a.0, z.1 - a.1, z.2 - a.2);
        let l = dmath::hypot(dmath::hypot(way.0, way.1), way.2).max(1.0);
        let mut t = Tool::new(Place::axis(a, way));
        let r = 0.5 * wide;
        let v = lerp(0.9, 0.68, seg(l, 4.0, 12.0)) * r;
        if l > 7.0 {
            t.slab(&[(0.0, -v), (0.5 * l, -r), (0.5 * l, r), (0.0, v)], MAGENTA);
            t.slab(&[(0.5 * l, -r), (l, -v), (l, v), (0.5 * l, r)], DEEP);
            let w = (0.12 * l).clamp(1.0, 3.4);
            t.taper(&[(0.5 * l, -r), (0.5 * l, r)], w, w, PALE).flat();
        } else {
            // (shut: nothing but its colour, with thin dark lines)
            t.slab(&[(0.0, -r), (l, -r), (l, r), (0.0, r)], MAGENTA);
            t.slab(
                &[(0.0, -r), (0.3 * l, -r), (0.3 * l, r), (0.0, r)],
                if i % 2 == 0 { DEEP } else { PALE },
            )
            .flat();
        }
        if i == 0 {
            frame(&mut t, -5.0, 0.5 * wide + 4.0);
        }
        fx.tool(t);
    }
    // its clip: two steel jaws with teeth, before whoever they hold
    let mut t = Tool::new(Place::axis(behind(to, -14.0), way));
    let r = (0.5 * wide).max(15.0) + 3.0;
    t.slab(&[(-4.0, -r), (3.0, -r), (3.0, r), (-4.0, r)], PLEAT);
    for v in [-1.0, 1.0] {
        let a = v * 0.62 * open;
        let (c, n) = (dmath::cos(a), dmath::sin(a));
        let on = |(x, y): (f64, f64)| (2.0 + x * c - y * v * n, 6.0 * v * open + x * n + y * v * c);
        let jaw = [
            (0.0, 1.0),
            (0.0, 17.0),
            (9.0, 19.0),
            (24.0, 12.0),
            (27.0, -2.0),
            (22.0, 5.0),
            (18.0, -1.0),
            (14.0, 5.0),
            (9.0, 0.0),
            (5.0, 5.0),
        ];
        t.slab(&jaw.map(on), STEEL).metal();
        t.slab(
            &[
                (1.0, 12.5),
                (1.0, 15.5),
                (9.0, 17.5),
                (22.0, 11.0),
                (20.0, 9.0),
                (9.0, 14.0),
            ]
            .map(on),
            CHROME,
        )
        .flat();
    }
    fx.tool(t);
}

fn frame(t: &mut Tool, x: f64, r: f64) {
    t.slab(&[(x, -r), (x + 6.0, -r), (x + 6.0, r), (x, r)], PLEAT);
    for v in [-1.0, 1.0] {
        t.slab(
            &[
                (x - 2.0, 0.45 * r * v),
                (x + 8.0, 0.45 * r * v),
                (x + 8.0, 1.06 * r * v),
                (x - 2.0, 1.06 * r * v),
            ],
            CHROME,
        )
        .metal();
    }
}

/// On which side of the one who stands at `at` the bellows is bolted down: away from the Accordion, if there is room.
fn side(s: &Scene, by: usize, at: (f64, f64), t: f64) -> f64 {
    let side = if s.foot_at(by, t).0 > at.0 + 1.0 { -1.0 } else { 1.0 };
    let x = bolted(at, side).0;
    if x - 26.0 < s.geo.x0 || x + 26.0 > s.geo.x1() {
        -side
    } else {
        side
    }
}

/// The floor point it is bolted to.
fn bolted(at: (f64, f64), side: f64) -> (f64, f64) {
    (at.0 + 46.0 * side, at.1 - 22.0)
}

/// Its chrome plate on the floor with four big bolts, `k` (0 to 1) of it there.
fn plate(fx: &mut Fx, at: (f64, f64), k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::level(up(at, 2.0), 0.0), k);
    let quad = |w: f64| [(-w, -w), (w, -w), (w, w), (-w, w)];
    t.slab(&quad(31.0), CHROME).metal();
    t.slab(&quad(26.0), [160.0, 170.0, 196.0]).flat();
    for (x, y) in quad(21.0) {
        t.dot((x, y), 6.2, PLEAT).flat();
        t.dot((x, y), 4.2, CHROME).flat();
    }
    fx.tool(t);
}

/// The point `far` from the middle `mid` of a ball, on the side where `to` is.
fn rim_of(mid: P3, to: P3, far: f64) -> P3 {
    let (dx, dy) = (to.0 - mid.0, to.1 - mid.1);
    let d = dmath::hypot(dx, dy).max(1.0);
    (mid.0 + far * dx / d, mid.1 + far * dy / d, mid.2 + 2.0)
}

/// Where it holds the ball whose middle is at `mid`, coming from `from`.
fn back_of(mid: P3, from: P3) -> P3 {
    rim_of(mid, from, 42.0)
}

/// How wide it is when it is so long.
fn wide(long: f64) -> f64 {
    lerp(50.0, 22.0, seg(long, 40.0, 420.0))
}

fn long(p: P3, q: P3) -> f64 {
    dmath::hypot(dmath::hypot(p.0 - q.0, p.1 - q.1), p.2 - q.2)
}

/// When it shoots out, and when its other end is bolted down, after it has bitten.
const SHOOTS: f64 = -0.8;
const BOLTED: f64 = 0.46;
/// How much higher its middle is while it is stretched out from ball to ball.
const ARCH: f64 = 22.0;

/// It comes out of the Accordion, snaps with its clip twice, shoots out and bites.
pub fn bites(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let (me, it) = (s.mid(p.who), s.mid(foe));
    let grown = eo(seg(b, -2.5, -2.1));
    if b < 0.0 && grown > 0.0 {
        let from = rim_of(me, it, 30.0);
        let to = back_of(it, me);
        // (shut on every beat, open between them)
        let breath = 0.5 + 0.5 * wave(b - 0.25);
        let near = long(from, to);
        let rests = rim_of(me, it, 30.0 + (lerp(20.0, 46.0, breath) * grown).min(0.8 * near));
        let u = seg(b, SHOOTS, 0.0);
        let front = Throw::new(rests, to, 1.3 * ARCH).in_view(s, 30.0).at(u * u);
        let open = lerp(breath, 1.0, seg(u, 0.0, 0.3)) * (1.0 - seg(u, 0.9, 1.0));
        pleats(fx, from, front, wide(long(from, front)) * grown, ARCH * u * u, open);
    }
    // clack
    fx.blow(
        to_edge(me, it),
        Some(angle((me.0, me.1), (it.0, it.1))),
        PALE,
        1.1,
        b * s.beat,
        5,
    );
}

/// The point on the edge of the ball round `it` where something from `me` strikes it.
fn to_edge(me: P3, it: P3) -> P3 {
    rim_of(it, me, 33.0)
}

/// When it has snapped back, after it began to.
const BACK: f64 = 0.2;

/// It holds somebody, longer and thinner with every step, until it snaps back.
pub fn stretches(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let at = s.at(it.came.sq[0]);
    let side = side(s, it.by, at, it.from);
    let bolt = up(bolted(at, side), 16.0);
    // (its other end lets go of the Accordion, flips over and slams down)
    let flips = seg(b, 0.08, BOLTED);
    let from = if flips < 1.0 {
        let start = rim_of(s.mid(it.by), s.mid(foe), 30.0);
        let lift = lerp(40.0, 110.0, seg(long(start, bolt), 60.0, 200.0));
        Throw::new(start, bolt, lift)
            .in_view(s, 30.0)
            .at(flips * flips * (3.0 - 2.0 * flips))
    } else {
        bolt
    };
    let snaps = it.last("snaps", f64::MAX);
    let over = snaps.map_or(it.goes, |t| t.b + BACK);
    let gone = seg(b, over + 0.35, over + 1.1);
    plate(
        fx,
        (bolt.0, bolt.1),
        eo(seg(b, BOLTED - 0.06, BOLTED + 0.06)) * (1.0 - ei(gone)),
    );
    if let Some(u) = after(b, BOLTED, 0.6) {
        let age = u * 0.6 * s.beat;
        fx.dust((bolt.0, bolt.1), 60.0, u, 7);
        fx.chips(bolt, None, age, 0.6, 9, 260.0, CHROME, 6);
        fx.star((bolt.0, bolt.1 + 10.0, 12.0), 30.0, PALE, age, 8);
    }
    if gone < 1.0 {
        let holds = back_of(s.mid(foe), from);
        // (it lets go of its back at last, and folds up)
        let to = between(
            holds,
            (from.0, from.1, from.2 + 26.0),
            eo(seg(b, over + 0.1, over + 0.4)),
        );
        let long = long(from, to);
        let creaks = 1.0 + 0.05 * wave(3.0 * b) * seg(long, 80.0, 200.0);
        pleats(
            fx,
            from,
            to,
            wide(long) * creaks * (1.0 - 0.9 * ei(gone)),
            ARCH * (1.0 - flips),
            0.8 * seg(b, over + 0.05, over + 0.15),
        );
    }
    let Some(t) = snaps else { return };
    let since = b - t.b;
    // twang: back over all the way it has walked
    if t.sq.len() > 1 {
        let (a, z) = (s.at(t.sq[0]), s.at(t.sq[1]));
        if let Some(u) = after(since, 0.0, 0.6) {
            let (p, q) = (seg(since, 0.1, 0.45), seg(since, 0.0, BACK));
            for h in [22.0, 44.0, 66.0] {
                let on = |v: f64| up((lerp(a.0, z.0, v), lerp(a.1, z.1, v)), h);
                fx.trail(
                    &[on(p), on(q)],
                    9.0 * (1.0 - u),
                    if h == 44.0 { WHITE } else { PALE },
                    0.85,
                );
            }
        }
        let age = (since - BACK) * s.beat;
        fx.blow(up(z, 46.0), Some(angle(a, z)), MAGENTA, 1.1, age, 9);
        if let Some(u) = after(since, BACK, 0.7) {
            fx.dust(z, 84.0, u, 10);
        }
    }
    // thin air
    if let Some(t) = it.last("thin air", f64::MAX) {
        if let Some(u) = after(b, t.b, 0.8) {
            let (me, to) = (s.mid(foe), s.foot(it.by));
            let way = angle((me.0, me.1), to);
            let mut line: Vec<P3> = Vec::new();
            for i in 0..=6 {
                let v = f64::from(i) / 6.0 * eo(2.0 * u).min(1.0);
                let p = polar((me.0, me.1), way - 0.9 + 1.8 * v, 62.0);
                line.push((p.0, p.1, me.2 + 24.0 * bump(v)));
            }
            fx.trail(&line, 10.0 * (1.0 - u), WHITE, 0.8);
        }
        dizzy(fx, s.top(foe), 0.5 * b, there(b, t.b + 0.3, t.b + 1.9, 0.3), GOLD);
    }
}

/// It leans against the pull while it walks, and is squashed when it smacks onto its old square.
pub fn pulled(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    let at = s.at(it.came.sq[0]);
    let foot = s.foot(who);
    let far = dist(at, foot);
    if let Some(t) = it.last("snaps", b) {
        let since = b - t.b;
        let hit = hop(since, BACK, BACK + 0.35);
        let flies = 1.0 - seg(since, BACK, BACK + 0.05);
        let lean = if foot.0 > at.0 { 1.0 } else { -1.0 };
        return Body {
            roll: 24.0 * lean * flies * seg(far, 0.0, 60.0),
            squash: (1.0 + 0.3 * hit, 1.0 - 0.28 * hit),
            ..Body::SAME
        };
    }
    let k = seg(far, 60.0, 300.0);
    let lean = if foot.0 > at.0 { 1.0 } else { -1.0 };
    Body {
        roll: 9.0 * k * lean,
        squash: (1.0 + 0.07 * k, 1.0 - 0.03 * k),
        ..Body::SAME
    }
}
