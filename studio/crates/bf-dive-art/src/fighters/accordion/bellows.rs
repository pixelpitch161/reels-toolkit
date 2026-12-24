//! DA CAPO: a bellows with chrome corners bites onto somebody's back and is bolted to the floor. However far it walks, the
//! bellows gets longer and thinner, and twang, it is back where it began.

use super::*;

/// The bellows itself from `from` to `to`, `wide` across: ridges and valleys, and a chrome frame at both ends.
fn pleats(fx: &mut Fx, from: P3, to: P3, wide: f64) {
    let way = (to.0 - from.0, to.1 - from.1, to.2 - from.2);
    let long = dmath::hypot(dmath::hypot(way.0, way.1), way.2).max(8.0);
    const N: u32 = 8;
    // (in pieces, so that it goes behind one ball and before the other)
    for i in 0..N {
        let (a, z) = (f64::from(i) / f64::from(N), f64::from(i + 1) / f64::from(N));
        let mut t = Tool::new(Place::axis(between(from, to, a), way));
        let (l, r) = (long * (z - a), 0.5 * wide);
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
        if i + 1 == N {
            frame(&mut t, l, 0.5 * wide + 4.0);
        }
        fx.tool(t);
    }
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

/// Its chrome plate on the floor, `k` (0 to 1) of it there.
fn plate(fx: &mut Fx, at: (f64, f64), k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::level(up(at, 2.0), 0.0), k);
    let quad = |w: f64| [(-w, -w), (w, -w), (w, w), (-w, w)];
    t.slab(&quad(25.0), CHROME).metal();
    t.slab(&quad(15.0), PLEAT);
    for (x, y) in quad(20.0) {
        t.dot((x, y), 3.6, [92.0, 100.0, 120.0]);
    }
    fx.tool(t);
}

/// Where it holds the ball whose middle is at `mid`, coming from `from`.
fn back_of(mid: P3, from: P3) -> P3 {
    let (dx, dy) = (from.0 - mid.0, from.1 - mid.1);
    let d = dmath::hypot(dx, dy).max(1.0);
    (mid.0 + 33.0 * dx / d, mid.1 + 33.0 * dy / d, mid.2 + 2.0)
}

/// How wide it is when it is so long.
fn wide(long: f64) -> f64 {
    lerp(54.0, 20.0, seg(long, 50.0, 420.0))
}

/// It flies over, opens, and bites.
pub fn bites(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let foot = s.foot(foe);
    let side = side(s, p.who, foot, p.one);
    let from = up(bolted(foot, side), 16.0);
    let to = back_of(s.mid(foe), from);
    let age = b * s.beat;
    if b < 0.0 {
        // it swells beside the Accordion, creaks open and shut, and flies
        let grown = eo(seg(b, -2.4, -1.9));
        if grown > 0.0 {
            let (me, u) = (s.mid(p.who), seg(b, -0.95, 0.0));
            let lean = angle(s.foot(p.who), foot);
            let rest = (
                me.0 + 34.0 * dmath::cos(lean),
                me.1 + 34.0 * dmath::sin(lean) + 8.0,
                me.2 + 34.0,
            );
            let mid = between(from, to, 0.5);
            let at = Throw::new(rest, mid, 96.0).in_view(s, 40.0).at(lerp(u, u * u, 0.5));
            let breath = 0.5 + 0.5 * wave(b - 0.25);
            let long = lerp(lerp(34.0, 78.0, breath), 48.0, seg(u, 0.0, 0.3)) + 40.0 * hop(b, -0.3, 0.0);
            let turn = dmath::TAU * eo(u) * side;
            let (own, last) = ((1.0, 0.0), (to.0 - from.0, to.2 - from.2));
            let d = dmath::hypot(last.0, last.1).max(1.0);
            let d = (lerp(own.0, last.0 / d, u), lerp(own.1, last.1 / d, u));
            let (c, n) = (dmath::cos(turn), dmath::sin(turn));
            let d = (d.0 * c - d.1 * n, d.0 * n + d.1 * c);
            let half = 0.5 * long * grown;
            let one = (at.0 - half * d.0, at.1, at.2 - half * d.1);
            let two = (at.0 + half * d.0, at.1, at.2 + half * d.1);
            pleats(fx, one, two, 54.0 * grown);
        }
        return;
    }
    // clack
    fx.blow(to, Some(angle(s.foot(p.who), foot)), PALE, 1.1, age, 5);
    fx.chips(from, None, age, 0.7, 10, 260.0, CHROME, 6);
    if let Some(u) = after(b, 0.0, 0.6) {
        fx.dust((from.0, from.1), 60.0, u, 7);
    }
}

/// When it has snapped back, after it began to.
const BACK: f64 = 0.2;

/// It holds somebody, longer and thinner with every step, until it snaps back.
pub fn stretches(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let at = s.at(it.came.sq[0]);
    let side = side(s, it.by, at, it.from);
    let from = up(bolted(at, side), 16.0);
    let snaps = it.last("snaps", f64::MAX);
    let over = snaps.map_or(it.goes, |t| t.b + BACK);
    let gone = seg(b, over + 0.35, over + 1.1);
    plate(fx, (from.0, from.1), eo(seg(b, 0.0, 0.12)) * (1.0 - ei(gone)));
    if gone < 1.0 {
        let holds = back_of(s.mid(foe), from);
        // (it lets go of its back at last, and folds up)
        let to = between(
            holds,
            (from.0, from.1, from.2 + 26.0),
            eo(seg(b, over + 0.1, over + 0.4)),
        );
        let long = dmath::hypot(dmath::hypot(to.0 - from.0, to.1 - from.1), to.2 - from.2);
        let creaks = 1.0 + 0.05 * wave(3.0 * b) * seg(long, 80.0, 200.0);
        pleats(fx, from, to, wide(long) * creaks * (1.0 - 0.9 * ei(gone)));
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
