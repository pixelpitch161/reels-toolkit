//! HIGH NOTE: a note that climbs until a glass ball bursts, the bare little instrument, and the pieces it has to collect.

use bf_picture::dive::air::Band;

use super::*;

/// When the note cracks the glass: from when on how many of the eight lines run out from the point where it hits it.
const CRACKS: [(f64, usize); 3] = [(-2.0, 2), (-1.0, 5), (-0.5, 8)];

/// Whom it sings at.
fn at_whom(p: &Played) -> Option<usize> {
    p.told("note").and_then(|t| t.who.first().copied())
}

pub(super) fn high_note(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = at_whom(p) else { return };
    let (mine, its) = (s.mid(p.who), s.mid(foe));
    let way = angle((mine.0, mine.1), (its.0, its.1));
    let age = b * s.beat;
    let from = up(polar((mine.0, mine.1), way, 40.0), mine.2 + 12.0);
    let to = up(polar((its.0, its.1), way, -46.0), its.2 + 4.0);
    if (-3.0..0.06).contains(&b) {
        // one long note: its waves get closer and closer together, and higher
        let there = eo(seg(b, -3.0, -2.55));
        let gone = seg(b, 0.0, 0.06);
        let climbs = seg(b, -3.0, -0.25);
        let long = dist((from.0, from.1), (to.0, to.1)).max(30.0);
        let waves = lerp(1.2, 9.5, climbs * climbs) * long / 240.0;
        let high = lerp(26.0, 15.0, climbs);
        let n = ((waves * 9.0).ceil() as u32).clamp(14, 96);
        // (it swings across its way as one sees that, or it would look like a chain where it goes to the front or the back)
        const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
        let (gx, gy) = (to.0 - from.0, H * (to.2 - to.1 - from.2 + from.1));
        let far = dmath::hypot(gx, gy).max(1.0);
        let across = (-gy / far, -H * gx / far, H * gx / far);
        let col = mix(ROSE, WHITE, 0.2 + 0.6 * climbs);
        let wide = lerp(8.0, 6.0, climbs);
        let pts: Vec<(P3, f64)> = (0..=n)
            .map(|i| {
                let u = there * f64::from(i) / f64::from(n);
                let a = waves * u - (2.0 + 3.0 * climbs) * b;
                let open = seg(u, 0.0, 0.14) * (1.0 - 0.75 * seg(u, 0.86, 1.0));
                let at = between(from, to, u);
                (moved(at, times(across, high * open * wave(a))), 0.5 * wide)
            })
            .collect();
        let band = |wide: f64, col: V3, core: f64, ink: bool, a: f64| Band {
            pts: pts.iter().map(|&(p, r)| (p, r * wide)).collect(),
            col,
            core,
            ink,
            a,
        };
        fx.band(band(3.2, ROSE, 0.0, false, 0.28 * (1.0 - gone)), 4);
        fx.band(band(1.0, col, 0.35, true, 1.0 - gone), 4);
        // rings at the glass, in time
        for i in 0..3 {
            let u = (2.0 * b - f64::from(i) / 3.0).rem_euclid(1.0);
            if there >= 1.0 {
                fx.ring3(its, 44.0 + 26.0 * u, 5.0, BLUSH, 0.8 * (1.0 - u) * (0.3 + 0.7 * climbs));
            }
        }
        // the ting it starts with
        if let Some(u) = after(b, -2.6, 0.5) {
            little_star(fx, moved(to, (0.0, 0.0, 26.0)), 17.0 * bump(u), 0.8 * u, WHITE);
        }
    }
    cracks(fx, s, foe, b, way, p.sn);
    if b >= 0.0 {
        fx.blow(moved(its, (0.0, 0.0, 12.0)), None, ROSE, 1.5, age, p.sn.into());
        fx.shock(s.foot(foe), 150.0, seg(age, 0.0, 0.4), BLUSH);
        let glass = mix(s.color(foe), WHITE, 0.35);
        fx.chips(its, None, age, 0.9, 16, 420.0, glass, p.sn.into());
        fx.chips(its, None, age, 0.8, 8, 300.0, WHITE, u64::from(p.sn) + 9);
    }
}

/// Cracks in the glass of `foe`: they run out from the point where the note, coming along `way`, hits it, more and more of them, and
/// at last all of it is a white web.
fn cracks(fx: &mut Fx, s: &Scene, foe: usize, b: f64, way: f64, seed: u32) {
    let n = CRACKS.iter().filter(|c| b >= c.0).map(|c| c.1).max().unwrap_or(0);
    if n == 0 || b >= 0.0 {
        return;
    }
    // (on the glass as that trembles and swells)
    let (shakes, swells) = trembles(b);
    let (x, y, h) = s.mid(foe);
    let place = Place::facing(behind((x + shakes, y, h + MID * (swells - 1.0)), -34.0), 0.0);
    let hub = polar((0.0, 4.0), way, -15.0);
    let hub = (hub.0, 4.0 + 0.5 * (4.0 - hub.1));
    // the point of line `i` at `u` of its way from there to the rim: crooked, but the same in every frame
    let line = |i: usize, u: f64| {
        let i = i % 8;
        let a = 0.3 + i as f64 * dmath::TAU / 8.0 + 0.35 * (dice(seed, i as u64) - 0.5);
        let (x, y) = along(hub, polar((0.0, 0.0), a, 41.0), u);
        let bend = 5.0 * bump(u) * wave(1.5 * u + dice(seed, 40 + i as u64));
        polar((x, y), a + dmath::PI / 2.0, bend)
    };
    // (the first two lie across from each other, and the others between them)
    const ORDER: [usize; 8] = [1, 5, 3, 7, 0, 4, 2, 6];
    let mut lines: Vec<Vec<(f64, f64)>> = Vec::new();
    for (k, &i) in ORDER.iter().enumerate().take(n) {
        let from = CRACKS.iter().find(|c| k < c.1).map_or(0.0, |c| c.0);
        let runs = eo(seg(b, from, from + 0.2));
        lines.push((0..=5).map(|j| line(i, runs * f64::from(j) / 5.0)).collect());
    }
    let white = spring(seg(b, -0.62, -0.4));
    if white <= 0.0 {
        for pts in lines {
            let pts: Vec<(P3, f64)> = pts.iter().map(|&p| (place.point(p), 1.5)).collect();
            fx.band(
                Band {
                    pts: pts.into(),
                    col: WHITE,
                    core: 1.0,
                    ink: false,
                    a: 1.0,
                },
                4,
            );
        }
        return;
    }
    let mut t = Tool::new(place);
    let r = 43.0 * swells * white;
    t.dot((0.0, 0.0), r, [172.0, 176.0, 220.0])
        .flat()
        .oval((-0.05 * r, 0.09 * r), 0.92 * r, 0.9 * r, [234.0, 240.0, 255.0])
        .flat();
    for u in [0.36, 0.72] {
        // (what holds the web together)
        lines.push(
            (0..=8)
                .map(|i| line(i, u + 0.12 * (dice(seed, 60 + (i % 8) as u64) - 0.5)))
                .collect(),
        );
    }
    for pts in lines {
        t.taper(&pts, 1.2, 1.2, [112.0, 96.0, 168.0]).flat();
    }
    fx.tool(t);
}

/// How the glass that is sung at trembles, and how it swells before it bursts.
fn trembles(b: f64) -> (f64, f64) {
    let k = seg(b, -2.6, -0.4);
    (
        (0.8 + 3.4 * k * k) * wave((5.0 + 6.0 * k) * b),
        1.0 + 0.1 * seg(b, -0.62, -0.45),
    )
}

/// What the note does to who sings and to who is sung at.
pub(super) fn sung_at(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        // it fills its lungs, leans back and gets longer with every beat; after that it bows
        let sings = seg(b, -3.0, -0.2) * (1.0 - seg(b, 0.0, 0.25));
        let breath = hop(b, -3.7, -3.0);
        let trills = 0.02 * wave(6.0 * b) * sings;
        let bows = hop(b, 0.7, 1.7);
        return Body {
            by: (0.0, 0.0, 9.0 * sings),
            squash: (
                1.0 + 0.12 * breath - 0.1 * sings - trills,
                1.0 - 0.06 * breath + 0.2 * sings + trills,
            ),
            roll: 26.0 * bows,
            glow: 0.22 * sings,
            ..Body::SAME
        };
    }
    if at_whom(p) != Some(who) || !(-2.6..0.0).contains(&b) {
        return Body::SAME;
    }
    let k = seg(b, -2.6, -0.4);
    let white = seg(b, -0.62, -0.45);
    let (shakes, swells) = trembles(b);
    Body {
        by: (shakes, 0.0, 0.0),
        squash: (swells, swells),
        glow: 0.12 * k + 0.6 * white,
        ..Body::SAME
    }
}

// ---- the pieces

/// How long a piece flies until it lies there, and how long until it is part of the ball again.
const FALLS: f64 = 0.6;
const JOINS: f64 = 0.34;
/// How long after the pieces have gone the ball is whole.
const WHOLE: f64 = 0.4;

/// A fat curved piece of glass in `col` with a white edge, `size` 1 about 60 wide, turned by `roll`; `k` its colour's strength.
fn shell(fx: &mut Fx, at: P3, roll: f64, size: f64, col: V3, k: f64) {
    let arc = |r: f64, a0: f64, a1: f64, n: u32| {
        (0..=n).map(move |i| {
            let a = lerp(a0, a1, f64::from(i) / f64::from(n));
            (r * dmath::cos(a), r * dmath::sin(a) - 16.0)
        })
    };
    let mut t = Tool::sized(Place::facing(at, roll), size);
    // its thick white edge, broken in points
    let jags = [
        (-24.0, -14.0),
        (-14.0, -4.0),
        (-5.0, -19.0),
        (6.0, -7.0),
        (15.0, -20.0),
        (25.0, -10.0),
    ];
    let outer: Vec<(f64, f64)> = arc(36.0, 0.0, dmath::PI, 9).chain(jags).collect();
    t.slab(&outer, WHITE);
    let deep = mix(col, [70.0, 90.0, 190.0], 0.25);
    let inner: Vec<(f64, f64)> = arc(30.0, 0.06, dmath::PI - 0.06, 9)
        .chain(jags.map(|(x, y)| (0.84 * x, y + 6.0)))
        .collect();
    t.slab(&inner, mix(WHITE, deep, 0.9 * k)).flat();
    t.slab(
        &[
            (-20.0, -4.0),
            (-14.0, 6.0),
            (-4.0, 11.0),
            (-3.0, 5.0),
            (-11.0, 1.0),
            (-15.0, -7.0),
        ],
        WHITE,
    )
    .flat();
    fx.tool(t);
}

/// The third number `i` of a ball's round, for the pieces of glass that are back on it.
fn third(i: usize) -> Vec<(f64, f64)> {
    let a0 = 0.5 + i as f64 * dmath::TAU / 3.0;
    let arc = (0..=6).map(|k| polar((0.0, 0.0), a0 + f64::from(k) * dmath::TAU / 18.0, 1.3));
    std::iter::once((0.0, 0.0)).chain(arc).collect()
}

/// When the piece on square `q` was collected.
fn collected(it: &Stay, q: Sq) -> Option<f64> {
    it.all("clink").find(|t| t.sq.first() == Some(&q)).map(|t| t.b)
}

pub(super) fn pieces(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let (Some(&foe), Some((&at, lie))) = (it.came.who.first(), it.came.sq.split_first()) else {
        return;
    };
    if !s.there(foe) {
        return;
    }
    let (col, start) = (s.color(foe), up(s.at(at), MID));
    let mid = s.mid(foe);
    let gone = b - it.goes;
    let mut back = 0;
    for (i, &q) in lie.iter().enumerate() {
        let turned = [-0.5, 0.35, 2.7][i % 3];
        let lies = up(s.at(q), 24.0);
        let joins = collected(it, q).unwrap_or(it.goes);
        let u = seg(b, joins, joins + JOINS);
        if u >= 1.0 {
            back += 1;
            continue;
        }
        if b < FALLS {
            // flying off, over and over
            let v = seg(b, 0.0, FALLS - 0.08 * i as f64);
            let fly = Throw::new(start, lies, 130.0 + 24.0 * i as f64).in_view(s, 30.0);
            shell(fx, fly.at(v), turned + 7.0 * (1.0 - v), 1.0, col, 1.0);
            continue;
        }
        if u > 0.0 {
            // it jumps back on
            let fly = Throw::new(lies, mid, 60.0);
            shell(fx, fly.at(ei(u)), turned + 3.0 * u, 1.0 - 0.25 * u, col, 1.0);
            continue;
        }
        // it lies there and glints on the beat
        let beat = (b + f64::from(it.id) + 0.25 * i as f64).rem_euclid(2.0);
        fx.floor().ellipse(s.at(q), 33.0, 20.0, INK, 0.4);
        fx.square(q, s.ring(foe), 0.3);
        let nods = 0.06 * wave(0.5 * b + 0.3 * i as f64);
        shell(fx, lies, turned + nods, 1.0, col, 1.0);
        if beat < 0.5 {
            let k = bump(2.0 * beat);
            little_star(fx, moved(lies, (14.0, 4.0, 16.0)), 12.0 * k, 0.6 * beat, WHITE);
        }
    }
    for t in it.all("clink") {
        if let Some(u) = after(b, t.b + JOINS, 0.4) {
            fx.ring3(mid, 40.0 + 26.0 * eo(u), 7.0, WHITE, 1.0 - u);
            fx.sparks(
                mid,
                WHITE,
                7,
                (b - t.b - JOINS) * s.beat,
                u64::from(it.id) + (t.b * 8.0) as u64,
            );
        }
    }
    if gone < WHOLE {
        // the bare little instrument: it shivers and turns its back
        let cold = if (b * 2.0).rem_euclid(2.0) < 0.7 { 1.0 } else { 0.25 };
        let shivers = 2.6 * wave(8.0 * b) * cold * seg(b, 0.4, 0.8);
        let turns = 180.0 * eo(seg(b, 0.9, 1.5));
        let (x, y, h) = mid;
        let low = h - 5.0 + 24.0 * hop(b, 0.0, 0.5);
        let page = Place::facing((x + shivers, y, low), 0.0);
        let pink = mix([1.0; 3], [1.0, 0.72, 0.8], 0.8 * seg(b, 0.6, 1.2));
        fx.card(
            Card::instrument(foe, page)
                .size(1.32)
                .yaw(turns)
                .tint(pink)
                .edge(BLUSH, 3.4),
        );
        for i in 0..back {
            fx.card(Card::glass(foe, Place::facing(behind(mid, -4.0), 0.0)).only(&third(i)));
        }
        let top = (x, y, h + MID + 12.0);
        fx.bar_among(
            moved(top, (0.0, 30.0, 0.0)),
            Bar::of(s, foe, moved(top, (-30.0, 0.0, 0.0)), moved(top, (30.0, 0.0, 0.0))),
        );
    } else if let Some(u) = after(b, it.goes + WHOLE, 0.5) {
        fx.ring3(mid, 44.0 + 44.0 * eo(u), 9.0, mix(col, WHITE, 0.5), 1.0 - u);
    }
}

/// Its ball is gone while the pieces lie about.
pub(super) fn bare(_: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) || b < 0.0 {
        return Body::SAME;
    }
    if b < it.goes + WHOLE {
        return Body {
            hidden: true,
            ..Body::SAME
        };
    }
    let back = 0.12 * wave(1.6 * (b - it.goes - WHOLE)) * (1.0 - seg(b, it.goes + WHOLE, it.goes + 1.4));
    Body {
        squash: (1.0 + back, 1.0 - back),
        ..Body::SAME
    }
}
