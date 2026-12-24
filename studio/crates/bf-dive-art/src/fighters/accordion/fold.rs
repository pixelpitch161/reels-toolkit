//! Short cut: the floor in between goes up in steep pleats, light and dark, whoever is at its end rides in on its square like on
//! a drawer, and bumps into the keys. Then it all springs flat again.

use super::*;

/// How steep the pleats are at last.
const STEEP: f64 = 1.44;
const BEGINS: f64 = -1.1;
/// The boards of a pleat that looks into the light, and of one that turns away from it. (Still boards: it is the floor that
/// folds up, not something that lies on it.)
const LIT: V3 = [168.0, 142.0, 214.0];
const AWAY: V3 = [58.0, 40.0, 92.0];
/// The light along a crease.
const CREASE: V3 = [255.0, 96.0, 190.0];
/// When it springs flat, and when it is.
const SPRINGS: (f64, f64) = (0.14, 0.5);

pub fn steep(b: f64) -> f64 {
    if b < SPRINGS.0 {
        STEEP * (0.34 * eo(seg(b, BEGINS, -0.6)) + 0.66 * ei(seg(b, -0.6, -0.02)))
    } else {
        let flat = eo(seg(b, SPRINGS.0, SPRINGS.1));
        STEEP * (1.0 - flat) + 0.3 * hop(b, SPRINGS.1, SPRINGS.1 + 0.25)
    }
}

/// The folded row as it is now.
struct Fold {
    links: Vec<Plate>,
    /// The square at its end, that comes along like a drawer.
    last: Plate,
    /// Which way it goes from the Accordion.
    way: f64,
}

/// The square at the end, then the ones in between, from the Accordion on.
fn lane(p: &Played) -> Option<(Sq, &[Sq])> {
    let t = p.told("folds")?;
    t.sq.split_first().map(|(&z, row)| (z, row))
}

fn fold(s: &Scene, p: &Played, b: f64) -> Option<Fold> {
    if !(BEGINS..SPRINGS.1 + 0.25).contains(&b) {
        return None;
    }
    let (z, row) = lane(p)?;
    let a = s.at(p.at);
    let way = angle(a, s.at(z));
    let tilt = steep(b);
    let long = Geo::SQ * row.len() as f64;
    let from = polar(a, way, 0.5 * Geo::SQ);
    let links = chain(s, row, from, way, long, 2 * row.len(), |i| {
        if i % 2 == 0 { tilt } else { -tilt }
    })
    .into_iter()
    .enumerate()
    .map(|(i, l)| {
        // (one that goes up looks back at the Accordion)
        let looks = if i % 2 == 0 { -1.0 } else { 1.0 };
        let lit = looks * (0.5 * dmath::sin(way) - 0.8 * dmath::cos(way)) > 0.0;
        let k = seg(tilt, 0.0, 0.5);
        let l = l.painted(if lit { LIT } else { AWAY }, 0.72 * k).thick(9.0);
        // its ridge shines
        let edge = 0.5 * Geo::SQ * (i + 1 - i % 2) as f64;
        let across = |d: f64| {
            let p = polar(from, way, d);
            [
                polar(p, way - 1.571, 0.5 * Geo::SQ),
                polar(p, way + 1.571, 0.5 * Geo::SQ),
            ]
        };
        let ([p, q], [r, t]) = (across(edge), across(edge + 4.5 * looks * seg(k, 0.0, 0.4)));
        l.paint(&[p, q, t, r], CREASE.map(|v| 0.4 * v), CREASE.map(|v| 0.8 * v * k))
    })
    .collect();
    // (with nothing in between it is only pulled up close)
    let comes = long * (1.0 - dmath::cos(tilt)) + if row.is_empty() { 14.0 * tilt } else { 0.0 };
    let last = Plate::of(s, &[z]).moved((-comes * dmath::cos(way), -comes * dmath::sin(way), 0.0));
    Some(Fold { links, last, way })
}

/// Who rides on it: the one at its end, and whoever is pinched in between.
pub fn rides_in(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let (Some(now), Some((z, row))) = (fold(s, p, b), lane(p)) else {
        return Body::SAME;
    };
    let foot = s.foot(who);
    let flat = dmath::cos(now.way).abs() > 0.5;
    let press = |k: f64| {
        if flat {
            (1.0 - 0.36 * k, 1.0 + 0.16 * k)
        } else {
            (1.0 + 0.16 * k, 1.0 - 0.26 * k)
        }
    };
    if dist(foot, s.at(z)) < 40.0 {
        // bonk: it bumps into the keys and back
        let bumps = 16.0 * hop(b, -0.1, 0.16);
        let rides = now.last.rides(s, who, foot);
        let (x, y, h) = rides.by;
        return Body {
            by: (x - bumps * dmath::cos(now.way), y - bumps * dmath::sin(now.way), h),
            roll: 0.0,
            ring: 1.0,
            squash: press(hop(b, -0.06, 0.2)),
            ..rides
        };
    }
    let Some(i) = row.iter().position(|&q| dist(foot, s.at(q)) < 40.0) else {
        return Body::SAME;
    };
    // (it stands on the ridge between two pleats)
    let ridge = now.links[2 * i].at(up(foot, 0.0));
    let k = steep(b) / STEEP;
    Body {
        by: (ridge.0 - foot.0, ridge.1 - foot.1, ridge.2),
        ring: 1.0 - k,
        squash: press(k),
        ..Body::SAME
    }
}

pub fn short_cut(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((z, row)) = lane(p) else { return };
    let (a, end) = (s.at(p.at), s.at(z));
    let way = angle(a, end);
    let age = b * s.beat;
    if let Some(now) = fold(s, p, b) {
        let mut all = row.to_vec();
        all.push(z);
        Hole::of(s, &all).deep(120.0).glowing(DEEP, 0.55).draw(fx);
        let foe = p.told("folds").and_then(|t| t.who.first().copied());
        let last = match foe {
            Some(f) if dist(s.foot(f), end) < 40.0 => now.last.ring(s, f, end),
            _ => now.last,
        };
        last.draw(fx);
        for l in &now.links {
            l.draw(fx);
        }
    }
    let grown = there(b, BEGINS, 1.3, 0.3);
    if grown > 0.02 {
        keys(fx, s, polar(a, way, 48.0 - 9.0 * hop(b, 0.0, 0.3)), way, grown);
    }
    // bonk
    let hit = up(polar(a, way, 74.0), 46.0);
    fx.blow(hit, Some(way), CREAM, 1.1, age, 5);
    // the wheeze as it springs flat, and dust where it slams down
    for (i, &q) in (0_u32..).zip(row) {
        for side in [-1.0, 1.0] {
            if let Some(u) = after(b, SPRINGS.0 + 0.08 * f64::from(i), 0.8) {
                let p = polar(s.at(q), way + side * 1.571, 54.0 + 18.0 * eo(u));
                fx.puff(
                    up(p, 12.0 + 12.0 * u),
                    19.0,
                    PALE,
                    0.1 + 0.9 * u,
                    20 + u64::from(2 * i) + u64::from(side > 0.0),
                );
            }
        }
    }
    for &v in p.told("folds").iter().flat_map(|t| &t.who) {
        dizzy(fx, s.top(v), 0.55 * b, there(b, 0.3, 2.2, 0.25), GOLD);
    }
}

/// Its keyboard, held out against whatever comes: cream keys and black ones in a magenta case with chrome corners. `at` is the
/// floor point under its middle, `way` where it looks.
fn keys(fx: &mut Fx, s: &Scene, at: (f64, f64), way: f64, grown: f64) {
    let flat = dmath::cos(way).abs() > 0.5;
    let front = dmath::sin(way) > 0.5;
    // (upright beside it, or lying across before or behind it)
    let (high, roll) = if flat {
        (46.0, 0.10 * dmath::cos(way).signum())
    } else {
        (if front { 26.0 } else { 58.0 }, 1.571)
    };
    let (_, k) = (s, grown);
    let mut t = Tool::sized(
        Place::facing((at.0, at.1 + if front { 6.0 } else { 14.0 }, high), roll),
        0.96 * k,
    );
    let quad = |w: f64, h: f64| [(-w, -h), (w, -h), (w, h), (-w, h)];
    t.slab(&quad(20.0, 54.0), DEEP);
    t.slab(&quad(15.5, 48.0), CREAM);
    for i in 1..8 {
        let y = lerp(-48.0, 48.0, f64::from(i) / 8.0);
        t.slab(
            &[(-15.5, y - 0.9), (15.5, y - 0.9), (15.5, y + 0.9), (-15.5, y + 0.9)],
            [150.0, 132.0, 120.0],
        )
        .flat();
    }
    for i in [1, 2, 4, 5, 6] {
        let y = lerp(-48.0, 48.0, f64::from(i) / 8.0);
        t.slab(
            &[(-15.5, y - 3.6), (3.0, y - 3.6), (3.0, y + 3.6), (-15.5, y + 3.6)],
            PLEAT,
        );
    }
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        t.slab(
            &[(21.5 * x, 55.5 * y), (21.5 * x, 43.0 * y), (12.0 * x, 55.5 * y)],
            CHROME,
        )
        .metal();
    }
    fx.tool(t);
}
