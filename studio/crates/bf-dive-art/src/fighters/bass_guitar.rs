//! Bass Guitar, the pick and four strings: a pick that plays billiards, a puppet on its cross, a boxing ring, and a slingshot
//! made of two necks.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => pick_toss(fx, s, p, b),
        Slot::Lv2 => strings_come_down(fx, s, p, b),
        Slot::Lv3 => on_the_ropes(fx, s, p, b),
        Slot::Low => slingshot(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "strings" => strings(fx, s, it, b),
        "ropes" => ring(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => tossed(s, p, b, who),
        Slot::Lv2 => hooked(p, b, who),
        Slot::Lv3 => roped(s, p, b, who),
        Slot::Low => shot(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "strings" => puppet(s, it, b, who),
        "ropes" => bounces_off(s, it, b, who),
        _ => Body::SAME,
    }
}

const VIOLET: V3 = [146.0, 62.0, 255.0];
const LILAC: V3 = [214.0, 170.0, 255.0];
const PLUM: V3 = [188.0, 96.0, 255.0];
const NIGHT: V3 = [50.0, 32.0, 84.0];
const STEEL: V3 = [198.0, 204.0, 222.0];
const CHROME: V3 = [142.0, 152.0, 188.0];
const WOOD: V3 = [198.0, 122.0, 62.0];
const BLUE: V3 = [40.0, 96.0, 232.0];
const LINEN: V3 = [246.0, 244.0, 255.0];
const CANVAS: V3 = [84.0, 96.0, 142.0];

/// The long neck of a bass on a page whose x runs from its body to its head: `long` up to the nut.
fn neck(t: &mut Tool, long: f64) {
    t.rod((0.0, 0.0), (long, 0.0), 14.0, VIOLET)
        .slab(
            &[
                (long - 4.0, 14.0),
                (long + 12.0, 24.0),
                (long + 54.0, 22.0),
                (long + 68.0, 8.0),
                (long + 60.0, -18.0),
                (long + 12.0, -22.0),
                (long - 4.0, -14.0),
            ],
            VIOLET,
        )
        .rod((0.0, 0.0), (long + 2.0, 0.0), 8.5, NIGHT);
    for i in 0..(long / 25.0) as u32 {
        let x = 16.0 + 25.0 * f64::from(i);
        t.rod((x, -7.0), (x, 7.0), 1.7, [126.0, 104.0, 176.0]).flat();
    }
    for y in [-3.6, 3.6] {
        t.rod((0.0, y), (long + 34.0, 1.6 * y), 1.0, LILAC).flat();
    }
    // its four pegs
    for (x, y) in [(16.0, 30.0), (42.0, 29.0), (16.0, -28.0), (42.0, -26.0)] {
        t.dot((long + x, y), 7.5, STEEL).metal();
    }
}

/// A whole bass on a page whose x runs from its head to its tail, held by its head like a club: `long` to where its body begins.
fn bass(t: &mut Tool, long: f64) {
    // the head with its four pegs, and the neck
    for (x, y) in [(2.0, 17.0), (17.0, 17.0), (2.0, -16.0), (17.0, -16.0)] {
        t.dot((x, y), 5.6, STEEL).metal();
    }
    t.slab(
        &[
            (-14.0, -9.0),
            (-8.0, -14.0),
            (22.0, -13.0),
            (33.0, -8.0),
            (33.0, 8.0),
            (22.0, 14.0),
            (-8.0, 13.0),
            (-14.0, 6.0),
        ],
        PLUM,
    );
    t.rod((26.0, 0.0), (long + 6.0, 0.0), 9.0, WOOD);
    t.rod((34.0, 0.0), (long + 14.0, 0.0), 5.5, NIGHT).flat();
    for i in 0..((long - 34.0).max(0.0) / 19.0) as u32 {
        let x = 42.0 + 19.0 * f64::from(i);
        t.rod((x, -5.0), (x, 5.0), 1.3, STEEL).flat();
    }
    // its body: two horns, a waist, and a round tail
    let on = |(x, y): (f64, f64)| (long + 1.2 * x, 1.2 * y);
    t.slab(
        &[
            (2.0, -9.0),
            (-9.0, -15.0),
            (-17.0, -25.0),
            (-5.0, -33.0),
            (12.0, -29.0),
            (25.0, -21.0),
            (41.0, -31.0),
            (60.0, -29.0),
            (72.0, -13.0),
            (73.0, 6.0),
            (62.0, 26.0),
            (43.0, 31.0),
            (27.0, 21.0),
            (14.0, 28.0),
            (1.0, 30.0),
            (-7.0, 23.0),
            (0.0, 13.0),
        ]
        .map(on),
        VIOLET,
    );
    t.slab(
        &[
            (5.0, 10.0),
            (6.0, 21.0),
            (18.0, 17.0),
            (29.0, 10.0),
            (44.0, 14.0),
            (48.0, 3.0),
            (40.0, -14.0),
            (24.0, -9.0),
            (10.0, -19.0),
        ]
        .map(on),
        [248.0, 244.0, 255.0],
    )
    .flat();
    t.rod(on((27.0, -8.0)), on((27.0, 8.0)), 4.0, INK).flat();
    t.rod(on((57.0, -9.0)), on((57.0, 9.0)), 3.4, STEEL).metal();
}

/// One of its strings through these points, `r` thick from its middle.
fn string(fx: &mut Fx, pts: impl Iterator<Item = P3>, r: f64, col: V3) {
    let pts: Vec<(P3, f64)> = pts.map(|at| (at, r)).collect();
    fx.pipe(&pts, col, 0.08);
}

// ---- Pick toss

/// How big the pick is after none, one, two and three edges.
const SIZES: [f64; 4] = [24.0, 38.0, 58.0, 84.0];

/// The way of the pick over the floor.
struct Flight {
    /// All its points.
    pts: Vec<(f64, f64)>,
    /// Which of them are edges, and whether they run from the wall to the crowd, or across, or both: a corner.
    edges: Vec<(usize, bool, bool)>,
    /// When it sets off.
    starts: f64,
}

impl Flight {
    fn of(s: &Scene, p: &Played) -> Option<Flight> {
        let t = p.told("pick")?;
        let (mut dc, mut dr) = match t.n as u8 {
            1 => (1, 1),
            3 => (-1, 1),
            5 => (-1, -1),
            _ => (1, -1),
        };
        let mut pts = vec![s.at(*t.sq.first()?)];
        let mut edges = Vec::new();
        for way in t.sq.windows(2) {
            let (from, to) = (way[0], way[1]);
            if (to.c - from.c, to.r - from.r) != (dc, dr) {
                let (deep, across) = (to.c == from.c, to.r == from.r);
                edges.push((pts.len(), deep, across));
                pts.push(s.geo.tc(
                    f64::from(from.c) + 0.5 * f64::from(dc),
                    f64::from(from.r) + 0.5 * f64::from(dr),
                ));
                dc = if deep { -dc } else { dc };
                dr = if across { -dr } else { dr };
            }
            pts.push(s.at(to));
        }
        let starts = if edges.is_empty() { -1.0 } else { -2.0 };
        Some(Flight { pts, edges, starts })
    }

    /// When it is at the end of its leg `i`: at edge `i`, or at the enemy after all of them.
    fn at_edge(&self, i: usize) -> f64 {
        self.starts * (1.0 - (i as f64 + 1.0) / (self.edges.len() as f64 + 1.0))
    }

    /// The points of its leg `i`.
    fn leg(&self, i: usize) -> &[(f64, f64)] {
        let from = if i == 0 { 0 } else { self.edges[i - 1].0 };
        let to = self.edges.get(i).map_or(self.pts.len() - 1, |e| e.0);
        &self.pts[from..=to]
    }

    /// Where it is at beat `b`, and on which leg.
    fn at(&self, b: f64) -> ((f64, f64), usize) {
        let last = self.edges.len();
        let i = (0..last).find(|&i| b < self.at_edge(i)).unwrap_or(last);
        let start = if i == 0 { self.starts } else { self.at_edge(i - 1) };
        (on_line(self.leg(i), seg(b, start, self.at_edge(i))), i)
    }
}

/// The point `u` of the way along a line.
fn on_line(pts: &[(f64, f64)], u: f64) -> (f64, f64) {
    let long: f64 = pts.windows(2).map(|w| dist(w[0], w[1])).sum();
    let mut left = u.clamp(0.0, 1.0) * long;
    for w in pts.windows(2) {
        let far = dist(w[0], w[1]);
        if left <= far && far > 0.0 {
            return along(w[0], w[1], left / far);
        }
        left -= far;
    }
    pts[pts.len() - 1]
}

/// A pick at `at`, `r` big, its tip down when `roll` is 0.
fn pick(fx: &mut Fx, at: P3, r: f64, roll: f64) {
    if r < 2.0 {
        return;
    }
    // a triangle with round sides and round corners
    let shape = |k: f64| -> Vec<(f64, f64)> {
        (0..30)
            .map(|i| {
                let ang = f64::from(i) * dmath::TAU / 30.0;
                let corner = dmath::cos(3.0 * (ang + dmath::PI / 2.0));
                polar((0.0, 0.0), ang, k * r * (0.86 + 0.14 * corner))
            })
            .collect()
    };
    let mut t = Tool::new(Place::facing(at, roll));
    t.slab(&shape(1.0), VIOLET).slab(&shape(0.62), PLUM);
    if r > 30.0 {
        t.rod((-0.44 * r, 0.34 * r), (0.04 * r, 0.44 * r), 0.075 * r, WHITE)
            .flat();
    }
    fx.tool(t);
}

fn pick_toss(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (Some(way), Some(foe)) = (Flight::of(s, p), p.foe()) else {
        return;
    };
    let (seed, age) = (p.sn * 5, b * s.beat);
    let last = way.edges.len();
    let big = SIZES[last.min(3)];
    if b < way.starts {
        // it flips it like a coin
        let (x, y, h) = s.top(p.who);
        let u = seg(b, -3.4, way.starts).min(1.0) * if last == 0 { 2.0 } else { 1.0 };
        let r = SIZES[0] * 1.15 * eo(seg(b, -3.5, -3.1));
        pick(fx, (x, y + 8.0, h + 26.0 + 74.0 * bump(u.rem_euclid(1.0))), r, 14.0 * u);
        return;
    }
    // where it has been the boards glow
    let glows = 1.0 - seg(b, 0.5, 1.5);
    let (now, leg) = way.at(b.min(0.0));
    let mut line: Vec<(f64, f64)> = Vec::new();
    for i in 0..=leg {
        line.push(way.leg(i)[0]);
    }
    line.push(now);
    for w in line.windows(2) {
        fx.floor().line(w[0], w[1], 15.0, VIOLET, 0.75 * glows);
        fx.light().line(w[0], w[1], 22.0, VIOLET, 0.55 * glows);
    }
    // DING: the edge is a cushion
    for (i, &(k, deep, across)) in way.edges.iter().enumerate() {
        let (at, hit) = (way.pts[k], way.at_edge(i));
        let Some(u) = after(b, hit, 1.5) else { continue };
        let pops = spring(seg(b, hit, hit + 0.3)) * (1.0 - ei(seg(b, hit + 0.8, hit + 1.5)));
        for (is, x) in [(deep, (0.0, 1.0, 0.0)), (across, (1.0, 0.0, 0.0))] {
            if !is {
                continue;
            }
            let half = 118.0;
            let mut t = Tool::new(Place {
                at: up(at, 0.0),
                x,
                y: (0.0, 0.0, 1.0),
            });
            let high = 40.0 * pops;
            t.slab(
                &[(-half, 0.0), (-half + 12.0, high), (half - 12.0, high), (half, 0.0)],
                mix(LILAC, VIOLET, seg(u, 0.0, 0.4)),
            );
            if u < 0.35 {
                t.hot();
            }
            fx.tool(t);
            let (p, q) = (
                (at.0 - half * x.0, at.1 - half * x.1),
                (at.0 + half * x.0, at.1 + half * x.1),
            );
            fx.light().line(p, q, 60.0, VIOLET, 0.7 * (1.0 - u));
        }
        let mid = up(at, 40.0);
        let r = SIZES[i + 1];
        fx.star(
            mid,
            1.1 * r + 16.0,
            LILAC,
            (b - hit) * s.beat,
            u64::from(seed) + i as u64,
        );
        fx.ring3(mid, r + 60.0 * eo(u), 9.0, WHITE, 1.0 - 1.6 * u);
        fx.flash(mid, VIOLET, 1.3 + 0.4 * i as f64, 150.0, (b - hit) * s.beat);
    }
    if b < 0.0 {
        let size = |i: usize| SIZES[i.min(3)];
        let grown = if leg == 0 {
            size(0)
        } else {
            let hit = way.at_edge(leg - 1);
            lerp(size(leg - 1), size(leg), spring(seg(b, hit, hit + 0.2)))
        };
        let high = 30.0 + 0.5 * grown;
        let tail: Vec<P3> = (0..=6)
            .map(|k| up(way.at((b - 0.05 * f64::from(k)).max(way.starts)).0, high))
            .collect();
        fx.trail(&tail, 1.1 * grown, VIOLET, 0.6);
        pick(fx, up(now, high), grown, 13.0 * b);
        fx.lit(up(now, high + 20.0), VIOLET, 1.1, 110.0);
        return;
    }
    // WHAM, and it stands in the floor and hums
    let (x, y, h) = s.mid(foe);
    let from = way.pts[way.pts.len() - 2];
    let ang = angle(from, way.pts[way.pts.len() - 1]);
    fx.blow(
        (x, y + 4.0, h + 24.0),
        Some(ang),
        VIOLET,
        0.95 + 0.3 * last as f64,
        age,
        seed.into(),
    );
    let q = way.pts[way.pts.len() - 1];
    let side = if from.0 <= q.0 { 1.0 } else { -1.0 };
    let beside = |side: f64| (q.0 + 96.0 * side, q.1 + 26.0);
    let side = if fx.over_boards(beside(side)) { side } else { -side };
    let (land, big) = (beside(side), 0.8 * big);
    let fly = Throw::new((x, y + 20.0, h + 10.0), up(land, 0.62 * big), 110.0);
    let u = seg(b, 0.0, 0.42);
    let hums = b - 0.42;
    let goes = 1.0 - ei(seg(b, 1.5, 1.9));
    let roll = if hums < 0.0 {
        side * dmath::TAU * (1.0 - u)
    } else {
        0.34 * dmath::exp(-2.2 * hums) * wave(4.0 * hums)
    };
    if goes <= 0.0 {
        return;
    }
    pick(fx, fly.at(u), big * goes, roll);
    if let Some(u) = after(hums, 0.0, 0.9) {
        fx.dust(land, 46.0, u, seed.into());
        for k in 0..2 {
            let r = big + 14.0 + 20.0 * f64::from(k) + 10.0 * wave(3.0 * hums).abs();
            for a in [0.0, dmath::PI] {
                fx.arc3(up(land, 0.7 * big), r, a - 0.5, a + 0.5, 7.0, LILAC, 1.0 - u);
            }
        }
    }
}

fn tossed(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(way) = Flight::of(s, p) else { return Body::SAME };
    if who == p.who {
        let throws = hop(b, way.starts - 0.25, way.starts + 0.35);
        return Body {
            squash: (1.0 + 0.16 * throws, 1.0 - 0.18 * throws),
            ..Body::SAME
        };
    }
    if Some(who) != p.foe() || b < 0.0 {
        return Body::SAME;
    }
    let big = 0.6 + 0.4 * way.edges.len() as f64;
    let n = way.pts.len();
    let (dx, dy) = polar((0.0, 0.0), angle(way.pts[n - 2], way.pts[n - 1]), 34.0 * big);
    let k = eo(seg(b, 0.0, 0.18)) * (1.0 - spring(seg(b, 0.45, 1.1)));
    let side = if dx >= 0.0 { 1.0 } else { -1.0 };
    Body {
        by: (dx * k, dy * k, 26.0 * big * hop(b, 0.0, 0.5)),
        roll: side * 34.0 * big * k,
        ..Body::SAME
    }
}

// ---- STRINGS ATTACHED

/// How high over the floor at `q` the cross hangs.
fn hangs(s: &Scene, q: (f64, f64)) -> f64 {
    (headroom(s, up(q, 0.0)) - 26.0).clamp(150.0, 236.0)
}

/// The wooden cross at `at`, leaning by `lean`: its four ends, from the left one in front round to the right one there.
fn cross(fx: &mut Fx, at: P3, lean: f64) -> [P3; 4] {
    let (c, n) = (dmath::cos(lean), dmath::sin(lean));
    let place = Place {
        at,
        x: (c, 0.0, -n),
        y: (0.0, -1.0, 0.0),
    };
    let ends = [(-66.0, -34.0), (-54.0, 36.0), (54.0, 36.0), (66.0, -34.0)];
    let mut t = Tool::new(place);
    t.rod(ends[1], ends[3], 11.0, mix(WOOD, INK, 0.12))
        .rod(ends[0], ends[2], 11.0, WOOD)
        .dot((0.0, 0.0), 8.0, STEEL)
        .metal();
    for end in ends {
        t.dot(end, 6.5, mix(WOOD, INK, 0.45));
    }
    fx.tool(t);
    ends.map(|e| place.point(e))
}

/// Where the four strings are hooked into a ball `r` big, in the order of the cross's ends, seen from its middle.
fn hooks(r: f64) -> [P3; 4] {
    [
        (-0.84 * r, 0.30 * r, 0.42 * r),
        (-0.40 * r, -0.10 * r, 0.90 * r),
        (0.40 * r, -0.10 * r, 0.90 * r),
        (0.84 * r, 0.30 * r, 0.42 * r),
    ]
}

/// A string from `from` to its hook at `to`, as loose as `slack` says.
fn hangs_on(fx: &mut Fx, from: P3, to: P3, slack: f64, b: f64, i: usize) {
    let side = if i < 2 { -1.0 } else { 1.0 };
    string(
        fx,
        (0..=9).map(|k| {
            let v = f64::from(k) / 9.0;
            let curl = slack * bump(v);
            moved(
                between(from, to, v),
                (side * curl * (20.0 + 16.0 * wave(1.4 * v + 0.6 * b)), 0.0, -16.0 * curl),
            )
        }),
        4.6,
        if i.is_multiple_of(3) { VIOLET } else { PLUM },
    );
    let mut t = Tool::new(Place::facing(behind(to, -5.0), 0.0));
    t.dot((0.0, 0.0), 8.0, STEEL).metal().dot((0.0, 0.0), 3.4, NIGHT);
    fx.tool(t);
}

fn strings_come_down(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.told("hooks").and_then(|t| t.who.first().copied()) else {
        return;
    };
    let (x, y, h) = s.mid(foe);
    let (seed, age) = (p.sn * 3, b * s.beat);
    if (-3.6..0.0).contains(&b) {
        // the cross first, then the strings one by one, and they feel for it
        let high = hangs(s, (x, y)) + 260.0 * (1.0 - spring(seg(b, -3.6, -2.7)));
        let ends = cross(fx, (x, y, high), 0.16 * wave(0.5 * b));
        for (i, (end, hook)) in ends.into_iter().zip(hooks(MID)).enumerate() {
            let falls = seg(b, -2.6 + 0.28 * i as f64, -1.9 + 0.28 * i as f64);
            if falls <= 0.0 {
                continue;
            }
            let feels = 16.0 * wave(0.9 * b + 0.25 * i as f64);
            let near = (
                x + 1.55 * hook.0 + feels,
                y + 1.4 * hook.1 + 8.0,
                h + hook.2 + 24.0 + 10.0 * wave(0.7 * b + 0.3 * i as f64),
            );
            let on = moved((x, y, h), hook);
            let to = between(near, on, ei(seg(b, -0.22, 0.0)));
            hangs_on(
                fx,
                end,
                between(end, to, eo(falls)),
                0.7 * (1.0 - seg(b, -0.22, 0.0)),
                b,
                i,
            );
        }
        return;
    }
    if b < 0.0 {
        return;
    }
    if p.told("strings").is_none() && b < 1.0 {
        // (that was the end of it: up it goes again, with nobody on its strings)
        let over = s.foot_at(foe, p.one);
        let ends = cross(fx, up(over, hangs(s, over) + 420.0 * b * b), 0.0);
        for (i, end) in ends.into_iter().enumerate() {
            let hook = moved(up(over, MID), hooks(MID)[i]);
            hangs_on(
                fx,
                end,
                between(hook, moved(end, (0.0, 0.0, -70.0)), eo(seg(b, 0.0, 0.3))),
                1.0,
                b,
                i,
            );
        }
    }
    fx.blow((x, y, h + 40.0), None, VIOLET, 0.9, age, seed.into());
    for (i, hook) in hooks(MID).into_iter().enumerate() {
        fx.star(
            moved((x, y + 6.0, h), hook),
            26.0,
            GOLD,
            age,
            u64::from(seed) + i as u64,
        );
    }
}

/// The hooks jerk it up.
fn hooked(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        let plucks = 0.12 * hop(b, -0.1, 0.3) + 0.06 * hop(b, -2.7, -2.4);
        return Body {
            squash: (1.0 + plucks, 1.0 - plucks),
            ..Body::SAME
        };
    }
    Body::SAME
}

/// When the puppet starts to dance, when it strikes, and whom.
fn act(it: &Stay) -> Option<(f64, f64, usize)> {
    let dances = it.all("dances").next()?;
    let whom = *dances.who.first()?;
    Some((dances.b, it.all("strikes").next().map_or(dances.b + 3.0, |t| t.b), whom))
}

/// How it hangs and jerks on its strings: up, and leaning (-1 to 1).
fn jerks(it: &Stay, b: f64) -> (f64, f64) {
    let hanging = 11.0 + 5.0 * wave(0.5 * b);
    let sways = 0.22 * wave(0.25 * b);
    let Some((starts, strikes, _)) = act(it) else {
        return (hanging, sways);
    };
    let on = there(b, starts - 0.3, strikes - 0.05, 0.3);
    // left up, right up, one on every half beat
    let turn = wave(0.5 * (b - starts) + 0.25);
    (
        lerp(hanging, 16.0 + 26.0 * wave(0.5 * (b - starts)).abs(), on),
        lerp(sways, turn.clamp(-0.85, 0.85) / 0.85, on),
    )
}

/// It never quite touches the floor. On its big beat it flies at its friend, or up high and down on itself; then the strings
/// let go and it flops down.
fn puppet(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(&on) = it.came.who.first() else {
        return Body::SAME;
    };
    let act = act(it);
    if who != on {
        // the friend that gets it
        return match act {
            Some((_, strikes, whom)) if whom == who && b >= strikes => {
                let from = s.foot(on);
                let (dx, dy) = polar((0.0, 0.0), angle(from, s.foot(who)), 58.0);
                let k = eo(seg(b, strikes, strikes + 0.15)) * (1.0 - spring(seg(b, strikes + 0.4, strikes + 1.0)));
                let side = if dx >= 0.0 { 1.0 } else { -1.0 };
                Body {
                    by: (dx * k, dy * k, 18.0 * hop(b, strikes, strikes + 0.4)),
                    roll: 40.0 * side * k,
                    ..Body::SAME
                }
            }
            _ => Body::SAME,
        };
    }
    let (lift, lean) = jerks(it, b);
    let hooked = 40.0 * hop(b, 0.0, 0.6);
    let Some((_, strikes, whom)) = act.filter(|a| b > a.1 - 0.7) else {
        // (its turn was over before it could play)
        let left = 1.0 - ei(seg(b, it.goes, it.goes + 0.3));
        return Body {
            by: (0.0, 0.0, (lift + hooked) * left),
            roll: 24.0 * lean * left,
            ..Body::SAME
        };
    };
    let now = b - strikes;
    let left = 1.0 - seg(now, -0.7, -0.4);
    let flops = 0.34 * hop(now, 0.88, 1.2);
    if whom == who {
        // up, up, and down on its own head
        let high = 150.0 * eo(seg(now, -0.7, -0.22)) * (1.0 - ei(seg(now, -0.2, 0.0)));
        let flat = 1.0 - spring(seg(now, 0.35, 1.0));
        let flat = if now < 0.0 { 0.0 } else { flat };
        return Body {
            by: (0.0, 0.0, high + lift * left),
            roll: 180.0 * eo(seg(now, -0.6, -0.1)) * (1.0 - seg(now, 0.4, 0.8)),
            squash: (1.0 + 0.44 * flat, 1.0 - 0.52 * flat),
            ..Body::SAME
        };
    }
    let (from, to) = (s.foot(who), s.foot(whom));
    let far = (dist(from, to) - 66.0).max(24.0);
    let back = -72.0 * hop(now, -0.75, -0.2);
    let out = far * ei(seg(now, -0.28, 0.0)) * (1.0 - eo(seg(now, 0.25, 0.8)));
    let (dx, dy) = polar((0.0, 0.0), angle(from, to), back + out);
    let side = if to.0 >= from.0 { 1.0 } else { -1.0 };
    let swings = -38.0 * hop(now, -0.7, -0.2) + 74.0 * hop(now, -0.25, 0.7);
    Body {
        by: (
            dx,
            dy,
            lift * left + 34.0 * there(now, -0.6, 0.85, 0.25) + 44.0 * hop(now, -0.75, -0.02),
        ),
        roll: 24.0 * lean * left + side * swings,
        squash: (1.0 + flops, 1.0 - flops),
        ..Body::SAME
    }
}

fn strings(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    let Some((mid, r)) = s.ball(on) else { return };
    let act = act(it);
    let strikes = act.map_or(it.goes, |a| a.1);
    // they are slack from the moment it is done, and off it a little later
    let slack = seg(b, strikes + 0.3, strikes + 0.7);
    let off = seg(b, strikes.max(it.goes) + 0.6, strikes.max(it.goes) + 1.5);
    if off >= 1.0 {
        return;
    }
    // the cross comes along over it, a moment late
    let (_, lean) = jerks(it, b);
    let over = s.foot_at(on, (s.t - 0.07).max(it.from));
    let at = up(over, hangs(s, over) + 16.0 * lean.abs() + 420.0 * off * off);
    let ends = cross(fx, at, -0.42 * lean);
    for (i, (end, hook)) in ends.into_iter().zip(hooks(r)).enumerate() {
        let hook = moved(mid, hook);
        // (off it, they are pulled up with the cross)
        let to = between(hook, moved(end, (0.0, 0.0, -70.0)), eo(seg(off, 0.0, 0.3)));
        // the side that is not lifted hangs loose
        let side = if i < 2 { -1.0 } else { 1.0 };
        let loose = 0.8 * (side * lean).clamp(0.0, 1.0);
        hangs_on(fx, end, to, loose.max(slack), b, i);
    }
    let Some((_, strikes, whom)) = act else { return };
    let (seed, age) = (it.id * 7, (b - strikes) * s.beat);
    if age < 0.0 {
        return;
    }
    let (x, y, h) = s.mid(whom);
    if whom == on {
        fx.blow((x, y, 30.0), None, GOLD, 1.3, age, seed.into());
        fx.dust((x, y), 92.0, seg(b, strikes, strikes + 0.9), seed.into());
        fx.shock((x, y), 130.0, seg(age, 0.0, 0.35), GOLD);
    } else {
        // it plays right into it
        let ang = angle((mid.0, mid.1), (x, y));
        if let Some(u) = after(b, strikes, 0.7) {
            fx.blast(up((mid.0, mid.1), mid.2), ang, 170.0, 0.55, GOLD, u, 4);
        }
        fx.blow((x, y, h + 20.0), Some(ang), GOLD, 1.5, age, seed.into());
        fx.chips(
            (x, y, h + 20.0),
            Some(ang),
            age,
            0.9,
            9,
            330.0,
            s.color(on),
            seed.into(),
        );
    }
}

// ---- ON THE ROPES

/// When the ropes are tight, and when the enemy flies into the left one and the right one: the rules' own.
const TIGHT: f64 = -2.0;
const TWANGS: [f64; 2] = [-1.0, -0.5];
/// How high the four ropes hang, and how high the posts are.
const ROPES: [f64; 4] = [12.0, 35.0, 58.0, 81.0];
const POST: f64 = 106.0;

/// The ring of 3 by 3 squares round `mid`, as far as the stage goes: its left, back, right and front.
fn ring_of(s: &Scene, mid: Sq) -> [f64; 4] {
    let (x, y) = s.at(mid);
    let (left, back) = s.geo.tc(-0.5, -0.5);
    [
        (x - 150.0).max(left) + 8.0,
        (y - 150.0).max(back) + 8.0,
        (x + 150.0).min(s.geo.x1()) - 8.0,
        (y + 150.0).min(s.geo.front()) - 8.0,
    ]
}

fn corners([x0, y0, x1, y1]: [f64; 4]) -> [(f64, f64); 4] {
    [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

/// The padding of its four corners, from the left one at the back round to the left one in front: a red one, a blue one opposite,
/// and two white ones, as every ring has them.
const PADS: [V3; 4] = [RED, LINEN, BLUE, LINEN];

/// A corner post, `k` of its height, with its padding in `pad`.
fn post(fx: &mut Fx, at: (f64, f64), k: f64, pad: V3) {
    if k <= 0.02 {
        return;
    }
    let mut t = Tool::new(Place {
        at: up(at, 0.0),
        x: (1.0, 0.0, 0.0),
        y: (0.0, 0.0, 1.0),
    });
    let top = POST * k;
    t.rod((0.0, 0.0), (0.0, top), 8.0, CHROME).metal();
    t.rod((0.0, 0.16 * top), (0.0, 0.84 * top), 13.0, pad);
    for h in ROPES.into_iter().filter(|h| *h < 0.84 * top && *h > 0.16 * top) {
        t.rod((-12.0, h), (12.0, h), 1.6, mix(pad, INK, 0.45)).flat();
    }
    t.dot((0.0, top + 4.0), 10.5, CHROME).metal();
    fx.tool(t);
}

/// One side of the ropes, from `p` to `q`, hanging as loose as `slack` says, pressed out by `push` at `v` of the way.
#[allow(clippy::too_many_arguments)]
fn side(
    fx: &mut Fx,
    p: (f64, f64),
    q: (f64, f64),
    out: (f64, f64),
    slack: f64,
    (v0, push): (f64, f64),
    k: f64,
    b: f64,
) {
    for (i, h) in ROPES.into_iter().enumerate() {
        let shakes = slack * (9.0 * wave(1.1 * b + 0.3 * i as f64));
        string(
            fx,
            (0..=12).map(|j| {
                let v = f64::from(j) / 12.0;
                let near = if v < v0 { v / v0 } else { (1.0 - v) / (1.0 - v0) };
                let near = near * near * (3.0 - 2.0 * near) * push;
                let (x, y) = along(p, q, v);
                (
                    x + out.0 * near,
                    y + out.1 * near,
                    (h * k - 30.0 * slack * bump(v) + shakes * wave(1.5 * v)).max(4.0),
                )
            }),
            3.7,
            [BLUE, LINEN, LINEN, RED][i],
        );
    }
}

/// How far a rope still swings, `u` beats after something flew into it.
fn swings(u: f64) -> f64 {
    if u < -0.14 {
        0.0
    } else if u < 0.0 {
        46.0 * eo((u + 0.14) / 0.14)
    } else {
        46.0 * dmath::exp(-2.6 * u) * wave(2.4 * u + 0.25)
    }
}

/// The posts shoot up, the ropes are pulled round; then the enemy flies about, and into the neck.
fn on_the_ropes(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(&[mid, at]) = p.told("ropes").map(|t| t.sq.as_slice()) else {
        return;
    };
    let Some(foe) = p.foe() else { return };
    let (ring, seed) = (ring_of(s, mid), p.sn * 11);
    if b < TIGHT {
        let ends = corners(ring);
        for (i, &q) in ends.iter().enumerate() {
            let up_at = -3.35 + 0.12 * i as f64;
            post(fx, q, spring(seg(b, up_at, up_at + 0.4)), PADS[i]);
            fx.dust(q, 40.0, seg(b, up_at, up_at + 0.7), u64::from(seed) + i as u64);
        }
        let slack = 1.0 - ei(seg(b, -2.5, TIGHT));
        let k = eo(seg(b, -2.95, -2.6));
        if k > 0.0 {
            for i in 0..4 {
                side(fx, ends[i], ends[(i + 1) % 4], (0.0, 0.0), slack, (0.5, 0.0), k, b);
            }
        }
        return;
    }
    // a whole bass, swung flat over the boards like a club
    let (me, to) = (s.foot(p.who), s.at(at));
    let way = angle(me, to);
    let far = dist(me, to);
    let long = (far - 78.0).max(40.0);
    let turn = if dmath::cos(way) >= 0.0 { -1.0 } else { 1.0 };
    let swing = 1.9 * (1.0 - ei(seg(b, -0.34, 0.0))) + 0.35 * hop(b, -0.9, -0.34) - 0.5 * eo(seg(b, 0.0, 0.4));
    let grows = spring(seg(b, -1.45, -1.0)) * (1.0 - ei(seg(b, 0.75, 1.15)));
    if grows > 0.03 {
        let ang = way + turn * swing;
        let foot = up(polar(me, ang, 34.0), 58.0);
        if (-0.34..0.12).contains(&b) {
            let pts: Vec<P3> = (0..=8)
                .map(|i| {
                    let back = ang + turn * 0.13 * f64::from(8 - i);
                    up(polar(me, back, 34.0 + 0.8 * long + 30.0), 58.0)
                })
                .collect();
            fx.trail(&pts, 0.7 * long + 50.0, VIOLET, 0.6);
        }
        // (its flat side to the viewer, whichever way it points)
        const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
        let (c, n) = (dmath::cos(ang), dmath::sin(ang));
        let l = dmath::hypot(c, H * n).max(1e-6);
        let page = Place {
            at: foot,
            x: (c, n, 0.0),
            y: (H * n / l, -H * c / l, H * c / l),
        };
        let mut t = Tool::sized(page, grows);
        bass(&mut t, long);
        fx.tool(t);
    }
    if b >= 0.0 && hits(p, foe).any(|at| at > -0.1) {
        let (x, y, h) = s.mid(foe);
        fx.blow((x, y, h + 26.0), Some(way), VIOLET, 1.7, b * s.beat, seed.into());
        fx.shock(to, 140.0, seg(b * s.beat, 0.0, 0.36), LILAC);
    }
}

fn ring(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let &[mid, at] = it.came.sq.as_slice() else { return };
    let (ring, seed, q) = (ring_of(s, mid), it.id * 11, s.at(mid));
    let [x0, y0, x1, y1] = ring;
    let ends = corners(ring);
    let out = b - it.goes;
    let sinks = ei(seg(out, 0.15, 0.7));
    if sinks >= 1.0 {
        return;
    }
    // what makes the sides swing: the enemy, left and right, and whoever runs into them from outside
    let its = ((s.at(at).1 - y0) / (y1 - y0)).clamp(0.15, 0.85);
    let mut push = [(0.5, 0.0); 4];
    push[3] = (1.0 - its, swings(b + TIGHT - TWANGS[0]));
    push[1] = (its, swings(b + TIGHT - TWANGS[1]));
    let mut lit = 1.0 - seg(b, 0.0, 0.6);
    for t in it.all("stops").filter(|t| b >= t.b && b < t.b + 2.0) {
        let Some(&who) = t.who.first() else { continue };
        let (x, y) = s.foot(who);
        let (dx, dy) = (x - q.0, y - q.1);
        let i = if dy.abs() > dx.abs() {
            if dy < 0.0 { 0 } else { 2 }
        } else if dx > 0.0 {
            1
        } else {
            3
        };
        push[i] = (0.5, -swings(b - t.b));
        lit = lit.max(1.0 - seg(b, t.b, t.b + 0.7));
        let on = along(ends[i], ends[(i + 1) % 4], 0.5);
        fx.star(up(on, 48.0), 60.0, LILAC, (b - t.b) * s.beat, seed.into());
        fx.ring3(
            up(on, 48.0),
            30.0 + 60.0 * eo(seg(b, t.b, t.b + 0.6)),
            9.0,
            WHITE,
            1.0 - seg(b, t.b, t.b + 0.6),
        );
    }
    // a canvas under the lamp, with a red border
    let on = seg(b, 0.0, 0.12) * (1.0 - seg(out, 0.0, 0.4));
    let (wide, deep) = (x1 - x0, y1 - y0);
    fx.floor().rrect(x0, y0, wide, deep, 10.0, RED, 0.8 * on);
    fx.floor()
        .rrect(x0 + 9.0, y0 + 9.0, wide - 18.0, deep - 18.0, 6.0, CANVAS, 0.86 * on);
    fx.light()
        .ellipse(q, 0.46 * (x1 - x0), 0.46 * (y1 - y0), [255.0, 226.0, 170.0], 0.16 * on);
    for (i, &p) in ends.iter().enumerate() {
        fx.light().line(p, ends[(i + 1) % 4], 16.0, VIOLET, 0.5 * lit * on);
    }
    fx.lit(up(q, 120.0), [255.0, 226.0, 180.0], 0.8 * on, 190.0);
    let ways = [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)];
    for i in 0..4 {
        let slack = 0.10 * hop(b.rem_euclid(1.0), 0.0, 0.5) * seg(b, 2.5, 3.0) + seg(out, 0.0, 0.3);
        side(fx, ends[i], ends[(i + 1) % 4], ways[i], slack, push[i], 1.0 - sinks, b);
    }
    for (&p, pad) in ends.iter().zip(PADS) {
        post(fx, p, 1.0 - sinks, pad);
    }
    if out < 0.0 {
        lamp(fx, s, q, on, b);
    }
}

/// Whoever runs into the ropes flies back to where it came from.
fn bounces_off(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let runs = it
        .all("stops")
        .find(|t| t.who.first() == Some(&who) && (-0.4..1.1).contains(&(b - t.b)));
    let (Some(t), Some(&mid)) = (runs, it.came.sq.first()) else {
        return Body::SAME;
    };
    let (now, foot, q) = (b - t.b, s.foot(who), s.at(mid));
    let [x0, y0, x1, y1] = ring_of(s, mid);
    // (as far as the ropes, and a bit into them)
    let to = if (x0..x1).contains(&foot.0) && (y0..y1).contains(&foot.1) {
        along(q, foot, 2.0)
    } else {
        (foot.0.clamp(x0, x1), foot.1.clamp(y0, y1))
    };
    let far = (dist(foot, to) - 20.0).clamp(16.0, 130.0);
    let k = ei(seg(now, -0.4, 0.0)) * (1.0 - eo(seg(now, 0.05, 0.75)));
    let (dx, dy) = polar((0.0, 0.0), angle(foot, to), far * k);
    let side = if to.0 >= foot.0 { 1.0 } else { -1.0 };
    let thin = 0.28 * hop(now, -0.08, 0.16);
    Body {
        by: (dx, dy, 70.0 * hop(now, 0.05, 0.75)),
        roll: -side * 360.0 * eo(seg(now, 0.05, 0.9)),
        squash: (1.0 - thin, 1.0 + 0.6 * thin),
        ..Body::SAME
    }
}

/// The lamp over the ring at `q`.
fn lamp(fx: &mut Fx, s: &Scene, q: (f64, f64), on: f64, b: f64) {
    let high = (headroom(s, up(q, 0.0)) - 10.0).clamp(150.0, 300.0) + 160.0 * (1.0 - eo(seg(b, 0.0, 0.3)));
    let at = up(q, high);
    let mut t = Tool::new(Place::facing(at, 0.05 * wave(0.25 * b)));
    t.rod((0.0, 20.0), (0.0, 220.0), 3.2, NIGHT)
        .slab(
            &[(-13.0, 26.0), (13.0, 26.0), (42.0, -6.0), (-42.0, -6.0)],
            [70.0, 58.0, 104.0],
        )
        .oval((0.0, -7.0), 24.0, 10.0, [255.0, 240.0, 190.0])
        .hot();
    fx.tool(t);
    fx.glow(up(q, high - 10.0), 70.0, [255.0, 226.0, 160.0], 0.7 * on);
}

/// When `who` is hit, in beats.
fn hits(p: &Played, who: usize) -> impl Iterator<Item = f64> + '_ {
    p.blows.iter().filter(move |h| h.who == who).map(|h| h.b)
}

/// The Bass Guitar hops into its ring and swings; the enemy flies left, right, and back to it.
fn roped(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(&[mid, at]) = p.told("ropes").map(|t| t.sq.as_slice()) else {
        return Body::SAME;
    };
    let q = s.at(at);
    if who == p.who {
        let way = if q.0 >= s.foot(who).0 { 1.0 } else { -1.0 };
        let back = seg(b, -1.0, -0.4) * (1.0 - seg(b, -0.34, 0.0));
        let forth = seg(b, -0.25, 0.0) * (1.0 - seg(b, 0.3, 0.9));
        return Body {
            roll: way * (24.0 * forth - 14.0 * back),
            ..Body::up(26.0 * hop(b, TIGHT, TIGHT + 0.45))
        };
    }
    if p.told("ropes").and_then(|t| t.who.first()) != Some(&who) || b < TIGHT {
        return Body::SAME;
    }
    // (out at one of the ropes, it flies on from there)
    let last = hits(p, who).last().unwrap_or(0.0);
    let (b, stays) = if last < -0.1 && b > last {
        (last, 1.0 - seg(b, last, last + 0.5))
    } else {
        (b, 1.0)
    };
    let ring = ring_of(s, mid);
    let (left, right) = (ring[0] + 14.0, ring[2] - 14.0);
    let [first, then] = TWANGS;
    let (x, turns) = if b < first {
        let u = seg(b, first - 0.7, first);
        (lerp(q.0, left, u), -u)
    } else if b < then {
        let u = seg(b, first, then);
        (lerp(left, right, u), -1.0 + 2.0 * u)
    } else {
        let u = seg(b, then, 0.0);
        (lerp(right, q.0, u), 1.0 - u)
    };
    let hops = 30.0 * hop(b, first - 0.7, first) + 34.0 * hop(b, first, then) + 26.0 * hop(b, then, 0.0);
    let thin = 0.30 * (hop(b, first - 0.1, first + 0.12) + hop(b, then - 0.1, then + 0.12));
    let out = after(b, 0.0, 1.0).map_or(0.0, |u| 1.0 - spring(u));
    let way = angle(s.foot(p.who), q);
    let (dx, dy) = polar((0.0, 0.0), way, 26.0 * out * seg(b, 0.0, 0.1));
    Body {
        by: ((x - q.0) * stays + dx, dy, hops + 46.0 * hop(b, 0.0, 0.7)),
        roll: 40.0 * turns * stays + if b >= 0.0 { 360.0 * eo(seg(b, 0.0, 0.8)) } else { 0.0 },
        squash: (1.0 - thin, 1.0 + 0.7 * thin),
        ..Body::SAME
    }
}

// ---- SLINGSHOT

/// When the enemy is in it, when it is let go, and how it sticks to the wall after that.
const LOADED: f64 = -2.1;
const LETS_GO: f64 = -0.3;
const STICKS: f64 = 0.5;
const DOWN: f64 = 0.95;
/// How far the two necks stand apart, half of it, and how long they are.
const FORK: f64 = 84.0;
const LONG: f64 = 170.0;
const CRASH: V3 = [96.0, 220.0, 255.0];

/// Where the one it shoots is, its ball's middle, and how big it looks.
fn flies(s: &Scene, from: (f64, f64), to: (f64, f64), b: f64) -> (P3, f64) {
    let front = s.geo.front();
    let x = from.0;
    let wall = at_the_wall(s, x);
    let rest = up(from, MID);
    let loaded = (x, front + 16.0, 128.0);
    if b < LOADED {
        let u = seg(b, -2.75, LOADED);
        let (px, py, ph) = between(rest, loaded, u);
        return ((px, py, ph + 120.0 * bump(u)), lerp(1.0, 1.2, u));
    }
    if b < LETS_GO {
        // back it goes, a jerk on every half beat
        let k = [-2.0, -1.5, -1.0].iter().map(|&t| eo(seg(b, t, t + 0.42))).sum::<f64>() / 3.0;
        let shakes = 4.0 * seg(b, -1.0, LETS_GO) * wave(9.0 * b);
        return (
            (x + shakes, front + 16.0 + 170.0 * k, 128.0 + 34.0 * k),
            lerp(1.2, 3.0, k),
        );
    }
    if b < 0.0 {
        let u = seg(b, LETS_GO, 0.0);
        let (px, py, ph) = between((x, front + 186.0, 162.0), wall, u);
        return ((px, py, ph + 30.0 * bump(u)), lerp(3.0, 0.9, eo(u)));
    }
    if b < STICKS {
        return (wall, 0.95);
    }
    // it slides down, and is where the rules have it
    let u = seg(b, STICKS, DOWN);
    let foot = (wall.0, wall.1, MID + 4.0);
    let at = if u < 0.6 {
        between(wall, foot, u / 0.6)
    } else {
        let v = (u - 0.6) / 0.4;
        let (px, py, ph) = between(foot, up(to, MID), v);
        (px, py, ph + 16.0 * bump(v))
    };
    (at, lerp(0.95, 1.0, u))
}

/// Where it hits the video wall, in the column at `x`.
fn at_the_wall(s: &Scene, x: f64) -> P3 {
    let y = s.geo.wall().y + 22.0;
    (x, y, (0.62 * headroom(s, (x, y, 0.0))).clamp(58.0, 120.0))
}

fn slingshot(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("shot") else { return };
    let &[from, to] = t.sq.as_slice() else { return };
    let (from, to) = (s.at(from), s.at(to));
    let (x, front) = (from.0, s.geo.front());
    let (seed, age) = (p.sn * 3, b * s.beat);
    // the fork
    let up_now = spring(seg(b, -3.45, -2.9)) * (1.0 - ei(seg(b, 0.9, 1.4)));
    let (ball, big) = flies(s, from, to, b);
    let r = MID * big;
    let bends =
        there(b, -2.0, LETS_GO, 0.2) * 0.07 - 0.10 * swings(b - LETS_GO) / 46.0 * seg(b, LETS_GO, LETS_GO + 0.02);
    let mut tops = [(0.0, 0.0, 0.0); 2];
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let foot = (x + side * FORK, front + 10.0, -46.0);
        let roll = -dmath::PI / 2.0 + side * (0.14 - bends);
        let place = Place::facing(foot, roll);
        tops[i] = place.point(((LONG + 30.0) * up_now, 0.0));
        if up_now > 0.04 {
            let mut t = Tool::sized(place, up_now);
            neck(&mut t, LONG);
            fx.tool(t);
        }
        fx.dust(
            (x + side * FORK, front - 6.0),
            60.0,
            seg(b, -3.4, -2.6),
            u64::from(seed) + i as u64,
        );
    }
    // its strings: across, round the enemy, and across again
    let loaded = (LOADED..LETS_GO + 0.04).contains(&b);
    if b > -3.0 && b < 1.0 {
        for k in 0..2 {
            let low = 26.0 * f64::from(k) - 13.0;
            if loaded {
                for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
                    let on = moved(ball, (side * 0.86 * r, -0.3 * r, low * big * 0.7));
                    let top = moved(tops[i], (0.0, 0.0, -low));
                    string(
                        fx,
                        (0..=4).map(|j| between(top, on, f64::from(j) / 4.0)),
                        4.6,
                        if k == 0 { PLUM } else { VIOLET },
                    );
                }
            } else {
                let shakes = if b < 0.0 { 0.0 } else { 1.3 * swings(b - LETS_GO) };
                string(
                    fx,
                    (0..=10).map(|j| {
                        let v = f64::from(j) / 10.0;
                        let at = moved(between(tops[0], tops[1], v), (0.0, 0.0, -low));
                        moved(at, (0.0, 0.4 * shakes * bump(v), -(shakes + 14.0) * bump(v)))
                    }),
                    4.6,
                    if k == 0 { PLUM } else { VIOLET },
                );
            }
        }
    }
    if loaded && b < LETS_GO {
        // creak, on every jerk
        for (i, t) in [-2.0, -1.5, -1.0].into_iter().enumerate() {
            if let Some(u) = after(b, t, 0.45) {
                for top in tops {
                    fx.ring3(top, 18.0 + (26.0 + 10.0 * i as f64) * eo(u), 6.0, WHITE, 1.0 - u);
                }
            }
        }
    }
    let shot = b - LETS_GO;
    if let Some(u) = after(shot, 0.0, 0.5) {
        // TWANG
        let mid = between(tops[0], tops[1], 0.5);
        fx.ring3(mid, 60.0 + 110.0 * eo(u), 12.0, LILAC, 1.0 - u);
        fx.flash(mid, VIOLET, 1.8, 190.0, shot * s.beat);
    }
    if (LETS_GO..0.25).contains(&b) {
        let pts: Vec<P3> = (0..=10)
            .map(|i| flies(s, from, to, (b.min(-0.001) - 0.028 * f64::from(i)).max(LETS_GO)).0)
            .collect();
        fx.trail(&pts, 1.5 * r.min(80.0), VIOLET, 0.75 * (1.0 - seg(b, 0.0, 0.25)));
    }
    // those it knocks over on its way
    for (i, &v) in p.all("bowls").flat_map(|t| &t.who).enumerate() {
        let hit = b - passes(s, from.0, s.foot(v).1);
        let (vx, vy, vh) = s.mid(v);
        fx.star(
            (vx, vy + 8.0, vh + 20.0),
            78.0,
            GOLD,
            hit * s.beat,
            u64::from(seed) + 5 + i as u64,
        );
        fx.dust(s.foot(v), 62.0, seg(hit, 0.0, 0.9), u64::from(seed) + i as u64);
    }
    if b < 0.0 {
        return;
    }
    let wall = at_the_wall(s, x);
    cracks(fx, s, wall, b, seed);
    fx.blow(moved(wall, (0.0, 10.0, 8.0)), None, CRASH, 2.0, age, seed.into());
    fx.chips(
        wall,
        Some(dmath::PI / 2.0),
        age,
        1.3,
        16,
        430.0,
        [206.0, 244.0, 255.0],
        seed.into(),
    );
    fx.chips(wall, None, age, 1.1, 8, 360.0, CRASH, u64::from(seed) + 1);
    fx.sparks(wall, GOLD, 24, age, seed.into());
}

/// When it flies past `y` on its way to the wall.
fn passes(s: &Scene, x: f64, y: f64) -> f64 {
    let (far, near) = (at_the_wall(s, x).1, s.geo.front() + 186.0);
    lerp(LETS_GO, 0.0, ((near - y) / (near - far)).clamp(0.0, 1.0))
}

/// The video wall is broken like a star round `at`, until it goes on.
fn cracks(fx: &mut Fx, s: &Scene, at: P3, b: f64, seed: u32) {
    let k = eo(seg(b, 0.0, 0.12)) * (1.0 - seg(b, 2.2, 2.8));
    if k <= 0.0 {
        return;
    }
    let mut t = Tool::new(Place {
        at: (at.0, s.geo.wall().y + 5.0, at.2),
        x: (1.0, 0.0, 0.0),
        y: (0.0, 0.0, 1.0),
    });
    // (nothing of it under the boards)
    let on = |(x, y): (f64, f64)| (x, y.max(4.0 - at.2));
    const RAYS: u32 = 11;
    let ray = |i: u32, r: f64| {
        let d = |n: u64| dice(seed, 60 + 10 * u64::from(i % RAYS) + n) - 0.5;
        let bends = if r > 50.0 && r < 100.0 { 0.22 } else { -0.08 };
        on(polar(
            (0.0, 0.0),
            (f64::from(i) + 0.5 * d(0)) * dmath::TAU / f64::from(RAYS) + bends * d(1).signum(),
            k * r * (1.0 + 0.3 * d(2)),
        ))
    };
    let dark: Vec<(f64, f64)> = (0..RAYS).map(|i| ray(i, 66.0)).collect();
    t.slab(&dark, [16.0, 12.0, 34.0]).flat();
    for i in 0..RAYS {
        let long = 140.0 + 70.0 * dice(seed, 200 + u64::from(i));
        let pts = [ray(i, 24.0), ray(i, 66.0), ray(i, 0.62 * long), ray(i, long)];
        t.taper(&pts, 5.5, 1.6, [226.0, 248.0, 255.0]).hot();
        for r in [44.0, 92.0] {
            if dice(seed, 300 + u64::from(i) + r as u64) < 0.72 {
                t.rod(ray(i, r), ray(i + 1, r), 2.4, [190.0, 232.0, 255.0]).flat();
            }
        }
    }
    fx.tool(t);
    fx.glow(at, 110.0, CRASH, 0.5 * (1.0 - seg(b, 0.1, 1.2)));
}

fn shot(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        // it pulls with all its might, and jumps for joy
        let pulls = there(b, -2.0, LETS_GO + 0.05, 0.12);
        return Body {
            by: (
                0.0,
                16.0 * pulls,
                54.0 * hop(b, LETS_GO, 0.35) + 36.0 * hop(b, 0.4, 0.95),
            ),
            squash: (1.0 + 0.10 * pulls, 1.0 - 0.12 * pulls),
            ..Body::SAME
        };
    }
    let Some(t) = p.told("shot") else { return Body::SAME };
    let &[from, to] = t.sq.as_slice() else {
        return Body::SAME;
    };
    let (from, to) = (s.at(from), s.at(to));
    if t.who.first() == Some(&who) {
        if !(-2.75..DOWN + 0.4).contains(&b) {
            return Body::SAME;
        }
        let ((x, y, h), scale) = flies(s, from, to, b);
        // (seen from its square and not from its ball: that may be on its way into the crowd by now)
        let foot = s.foot(who);
        let at = if b < 0.1 && dist(foot, from) < dist(foot, to) {
            from
        } else {
            to
        };
        let flat = there(b, -0.02, STICKS + 0.2, 0.05).min(1.0 - 0.6 * seg(b, STICKS, STICKS + 0.2));
        let lands = 0.22 * hop(b, DOWN, DOWN + 0.35);
        return Body {
            by: (x - at.0, y - at.1, h - MID),
            scale,
            roll: 200.0 * ei(seg(b, LETS_GO, 0.0)) * (1.0 - seg(b, 0.0, 0.01)) + 12.0 * flat,
            squash: (1.0 + 0.30 * flat + lands, 1.0 + 0.14 * flat - lands),
            ring: seg(b, DOWN - 0.1, DOWN) + (1.0 - seg(b, -2.75, -2.6)),
            ..Body::SAME
        };
    }
    if p.all("bowls").any(|t| t.who.contains(&who)) {
        let foot = s.foot(who);
        let u = b - passes(s, from.0, foot.1);
        let side = if who.is_multiple_of(2) { 1.0 } else { -1.0 };
        return Body {
            by: (side * 40.0 * hop(u, 0.0, 0.95), 0.0, 84.0 * hop(u, 0.0, 0.8)),
            roll: side * 360.0 * eo(seg(u, 0.0, 0.85)),
            ..Body::SAME
        };
    }
    Body::SAME
}
