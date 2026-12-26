//! MIND THE GAP: a crack runs right across the stage and opens on black water, somebody holds on to both banks and is pulled as long
//! as chewing gum, everybody else trots over it, and at last it lets go.

use super::*;
use bf_picture::dive::tricks::Bar;

/// How wide the river is when it is all open.
const OPEN: f64 = 86.0;
const CRACK: f64 = 9.0;
/// How long the bridge is against a ball.
const LONG: f64 = 1.72;

/// How far it has opened at beat `b`: a little wider with every beat, and all the way with a twang.
fn opened(b: f64) -> f64 {
    0.3 * eo(seg(b, -2.0, -1.5)) + 0.3 * eo(seg(b, -1.0, -0.5)) + 0.4 * ei(seg(b, -0.3, 0.0))
}

/// Each run of `squares` that hang together: from the middle of its left edge to the middle of its right edge.
fn runs(s: &Scene, squares: &[Sq]) -> Vec<((f64, f64), (f64, f64))> {
    let mut all = squares.to_vec();
    all.sort_by_key(|q| q.c);
    let half = 0.5 * Geo::SQ;
    let mut out: Vec<((f64, f64), (f64, f64))> = Vec::new();
    for (x, y) in all.into_iter().map(|q| s.at(q)) {
        match out.last_mut() {
            Some(l) if (l.1.0 - (x - half)).abs() < 9.0 => l.1.0 = x + half,
            _ => out.push(((x - half, y), (x + half, y))),
        }
    }
    out
}

/// The river along `squares`, `run` (0 to 1) of its way and `wide`, with the moon on it.
fn river(fx: &mut Fx, s: &Scene, squares: &[Sq], run: f64, wide: f64, b: f64) {
    for (i, (p, q)) in (0_u32..).zip(runs(s, squares)) {
        rift(fx, s, (p, q), run, wide, [9.0, 15.0, 32.0], 40 + u64::from(i));
        if wide < 0.5 * OPEN {
            continue;
        }
        let n = ((q.0 - p.0) / 36.0) as u32;
        for k in 0..n {
            let (d, e) = (dice(31 + i, k.into()), dice(37 + i, k.into()));
            let u = (f64::from(k) / f64::from(n) + (0.02 + 0.02 * e) * b).rem_euclid(1.0);
            let at = (lerp(p.0 + 20.0, q.0 - 20.0, u), p.1 + wide * lerp(-0.14, 0.34, d));
            let (long, w) = ((9.0 + 15.0 * e) * there(u, 0.0, 1.0, 0.07), 2.0 + 1.4 * e);
            if long < 3.0 {
                continue;
            }
            let mut t = Tool::new(Place::level(up(at, 2.0), 0.0));
            t.taper(
                &[(-long, -1.0), (0.0, 2.5), (long, -1.0)],
                w,
                w,
                mix(DEEP, SHEEN, 0.35 + 0.6 * e),
            )
            .flat();
            fx.tool(t);
        }
    }
}

/// A ball whose middle is to be seen at `mid`, but `by` nearer to the camera than it is, so that it lies over what is there.
fn lies_over(s: &Scene, foot: (f64, f64), mid: P3, by: f64, squash: (f64, f64)) -> Body {
    let (near, scale) = set_back(s, mid, -by);
    Body {
        by: (near.0 - foot.0, near.1 - foot.1, near.2 - MID * scale * squash.1),
        scale,
        squash,
        ..Body::SAME
    }
}

/// It lies across the river, `k` (0 to 1, and a little more) as long as it can be, and hangs down `sag`.
fn stretched(s: &Scene, foot: (f64, f64), k: f64, sag: f64) -> Body {
    let u = k.min(1.0);
    let squash = (lerp(1.0, 0.76, k) + 0.004 * sag, lerp(1.0, LONG, k) - 0.006 * sag);
    Body {
        ring: 1.0 - u,
        bar: f64::from(u8::from(u <= 0.0)),
        ..lies_over(s, foot, up(foot, lerp(MID, 9.0, u) - 0.5 * sag), 74.0 * u, squash)
    }
}

/// White gloves hold on to both banks, `half` the river's width from its middle at `at`, with their fingers over the edge, and its
/// health bar is pulled along.
fn holds(fx: &mut Fx, s: &Scene, who: usize, at: (f64, f64), (half, k): (f64, f64), grown: f64) {
    if grown < 0.05 {
        return;
    }
    for v in [-1.0, 1.0] {
        let (near, size) = set_back(s, up((at.0, at.1 + v * half), 3.0), -82.0);
        let mut t = Tool::sized(Place::facing(near, 0.0), size * grown);
        for side in [-1.0, 1.0] {
            let x = side * lerp(38.0, 33.0, k);
            t.oval((x - 3.0 * side, 10.0 * v), 9.0, 7.0, s.color(who));
            t.oval((x, 4.0 * v), 11.5, 5.5, [206.0, 212.0, 232.0]);
            t.oval((x, -4.0 * v), 13.0, 10.0, WHITE);
            for i in [-1.0, 0.0, 1.0] {
                t.oval((x + 8.0 * i, (-14.0 + 2.5 * f64::abs(i)) * v), 4.8, 7.5, WHITE);
            }
        }
        fx.tool(t);
    }
    let (near, _) = set_back(s, up(at, 9.0), -80.0);
    let high = 0.707 * (MID * lerp(1.0, LONG, k) + 13.0);
    let end = |x: f64| (near.0 + x, near.1 - high, near.2 + high);
    fx.bar_among(end(0.0), Bar::of(s, who, end(-29.0), end(29.0)));
}

/// The lines that something plucked draws beside itself, `u` (0 to 1) of their time, `r` from its middle.
fn hums(fx: &mut Fx, s: &Scene, mid: P3, (r, long): (f64, f64), u: f64) {
    let (near, size) = set_back(s, mid, -86.0);
    let mut t = Tool::sized(Place::facing(near, 0.0), size);
    for side in [-1.0, 1.0] {
        for i in 0..2 {
            let i = f64::from(i);
            let l = (long - 13.0 * i) * (1.0 - 0.5 * u);
            let out = r + 15.0 * i + 14.0 * eo(u);
            let line: Vec<(f64, f64)> = (-4..=4)
                .map(|j| f64::from(j) / 4.0)
                .map(|j| (side * (out + 9.0 * (1.0 - j * j)), l * j))
                .collect();
            let w = 3.4 * (1.0 - u) + 0.6;
            t.taper(&line, w, w, WHITE);
        }
    }
    fx.tool(t);
}

/// The squares of the river that is to come, that of the bridge first.
fn wet(p: &Played) -> Vec<Sq> {
    p.told("river")
        .or(p.told("splits"))
        .map_or_else(Vec::new, |t| t.sq.clone())
}

/// Who is to be the bridge.
fn bridge(p: &Played) -> Option<usize> {
    p.told("splits").and_then(|t| t.who.first().copied())
}

/// The crack runs, and the river opens.
pub fn splits(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (Some(foe), squares) = (bridge(p), wet(p)) else {
        return;
    };
    let foot = s.foot(foe);
    let age = b * s.beat;
    if b < 0.0 {
        let (run, k) = (seg(b, -3.4, -2.45), opened(b));
        river(fx, s, &squares, run, lerp(CRACK, OPEN, k), b);
        if let Some(u) = after(b, -3.4, 0.95) {
            for (i, (l, r)) in (0_u64..).zip(runs(s, &squares)) {
                let at = (lerp(l.0, r.0, u), l.1);
                fx.chips(
                    up(at, 6.0),
                    None,
                    0.12 * s.beat,
                    0.5,
                    7,
                    170.0,
                    [150.0, 136.0, 170.0],
                    60 + i,
                );
                fx.puff(up(at, 10.0), 26.0, [214.0, 206.0, 226.0], 0.4, 61 + i);
            }
        }
        for (i, at) in (0_u64..).zip([-2.0, -1.0]) {
            if let Some(u) = after(b, at, 0.7) {
                for side in [-1.0, 1.0] {
                    fx.puff(
                        up((foot.0 + side * 46.0, foot.1 - 30.0), 8.0),
                        20.0,
                        [214.0, 206.0, 226.0],
                        u,
                        70 + i,
                    );
                }
            }
        }
        if k > 0.0 {
            let half = 0.5 * lerp(CRACK, OPEN, k) + 5.0;
            holds(fx, s, foe, foot, (half, k), eo(seg(b, -2.0, -1.75)));
        }
    }
    // twang!
    fx.blow(up(foot, 26.0), None, [255.0, 240.0, 210.0], 1.1, age, 5);
    // and whoever else stood in the row
    for t in p.all("falls") {
        let from = s.at(t.sq[0]);
        if let Some(u) = after(b, -0.12, 0.8) {
            crown(fx, from, 34.0, 70.0, u, SHEEN, 14);
        }
        fx.blow(up(from, 30.0), None, [176.0, 214.0, 255.0], 0.7, age, 6);
        fx.splash(up(from, 12.0), age, 0.8, 12, 380.0, SHEEN, 15);
    }
}

/// The one under whom it opens, and the others in its row, who just fall in.
pub fn over_the_crack(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if b >= 0.0 {
        return Body::SAME;
    }
    if Some(who) == bridge(p) {
        return stretched(s, s.foot(who), opened(b), 0.0);
    }
    if p.all("falls").any(|t| t.who.contains(&who)) {
        return falls(seg(b, -1.0, -0.08));
    }
    Body::SAME
}

/// When the gap begins to close, and when it is shut.
fn closes(it: &Stay) -> (f64, f64) {
    if it.all("lets go").next().is_some() {
        (it.goes - 0.4, it.goes)
    } else {
        (it.goes, it.goes + 0.3)
    }
}

/// How far a bridge hangs down at beat `b` with everybody who walks over it.
fn sags(it: &Stay, b: f64) -> f64 {
    it.all("boing")
        .map(|t| {
            let (on, off) = (seg(b, t.b - 0.25, t.b), b - t.b);
            if off < 0.0 { 13.0 * on } else { 13.0 * spring(0.9 * off) }
        })
        .sum()
}

/// The river while it lies there.
pub fn river_lies(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    let (shuts, shut) = closes(it);
    let open = 1.0 - ei(seg(b, shuts, shut));
    let at = s.at(it.came.sq[0]);
    if b < shut + 0.4 {
        let wide = OPEN * open + CRACK * (1.0 - open) * (1.0 - seg(b, shut, shut + 0.4));
        river(fx, s, &it.came.sq, 1.0, wide, b);
    }
    // clack
    if let Some(u) = after(b, shut, 0.8) {
        for (i, (l, r)) in (0_u64..).zip(runs(s, &it.came.sq)) {
            let n = ((r.0 - l.0) / 50.0) as u64;
            for k in 0..=n {
                let x = lerp(l.0, r.0, k as f64 / n.max(1) as f64);
                let side = if k % 2 == 0 { -1.0 } else { 1.0 };
                let p = up((x, l.1 + side * 26.0 * eo(u)), 8.0 + 16.0 * eo(u));
                fx.puff(p, 20.0, [222.0, 214.0, 232.0], 0.15 + 0.85 * u, 80 + 9 * i + k);
            }
        }
    }
    let lets = it.last("lets go", f64::MAX).map_or(it.goes, |t| t.b);
    if b < lets {
        holds(fx, s, on, at, (0.5 * OPEN + 5.0, 1.0), 1.0);
        if let Some(u) = after(b, 0.0, 0.9) {
            hums(fx, s, up(at, 9.0), (38.0, 46.0), u);
        }
    }
    for t in it.all("boing") {
        if let Some(u) = after(b, t.b - 0.1, 0.7) {
            hums(fx, s, up(at, 12.0), (44.0, 34.0), u);
        }
    }
    if b >= lets && lets < it.goes {
        the_swan_bites(fx, s, it, at, b - lets);
    }
}

/// How long after it lets go it falls into the water, and is bitten.
const SPLASH: f64 = 0.42;
const BITES: f64 = 1.0;

/// It lets go: splash, snap, the swan. `b` beats after that.
fn the_swan_bites(fx: &mut Fx, s: &Scene, it: &Stay, at: (f64, f64), b: f64) {
    let age = |z: f64| (b - z) * s.beat;
    if let Some(u) = after(b, SPLASH, 0.8) {
        crown(fx, at, 36.0, 84.0, u, SHEEN, 24);
    }
    fx.splash(up(at, 10.0), age(SPLASH), 0.8, 16, 420.0, SHEEN, 25);
    // the ring of foam round it while it is in the water
    if (SPLASH + 0.1..BITES).contains(&b) {
        rings_round(fx, s, at, b);
    }
    // she comes up beside it, where there is water, and rather in the middle of the stage
    let q = it.came.sq[0];
    let wet = |c: i8| it.came.sq.contains(&Sq { c, r: q.r });
    let side = match (wet(q.c - 1), wet(q.c + 1)) {
        (true, false) => -1.0,
        (false, true) => 1.0,
        _ if at.0 > 0.5 * (s.geo.x0 + s.geo.x1()) => -1.0,
        _ => 1.0,
    };
    let foot = (at.0 + 84.0 * side, at.1 + 2.0);
    let (up_at, dives) = ((0.4, 0.72), (1.25, 1.6));
    let deep = 60.0 * (1.0 - eo(seg(b, up_at.0, up_at.1))) + 70.0 * ei(seg(b, dives.0, dives.1));
    let hit = up(at, 40.0);
    let out = if b < 0.86 {
        -bump(0.5 * seg(b, 0.6, 0.86))
    } else if b < BITES {
        lerp(-1.0, 1.0, ei(seg(b, 0.86, BITES)))
    } else {
        1.0 - eo(seg(b, BITES + 0.14, BITES + 0.45))
    };
    if deep < 46.0 {
        let her = Swan {
            at: foot,
            way: angle(foot, at),
            size: 0.92,
            deep,
            out,
            to: hit,
            jaw: seg(b, 0.6, 0.86) * (1.0 - seg(b, BITES + 0.03, BITES + 0.2)),
            wings: 1.0,
            look: hit,
        };
        swan(fx, &her, b);
        before(
            fx,
            s,
            foot,
            43.0,
            (42.0, 32.0 * (1.0 - seg(deep, 10.0, 50.0)), 9.0),
            b,
            26,
        );
    }
    for (at, seed) in [(up_at.0 + 0.1, 27), (dives.0 + 0.15, 28)] {
        if let Some(u) = after(b, at, 0.6) {
            crown(fx, foot, 34.0, 40.0, u, SHEEN, seed);
        }
    }
    fx.blow(hit, Some(angle(foot, at)), [200.0, 222.0, 255.0], 0.9, age(BITES), 29);
}

/// Two rings of foam round whoever is in the water at `at`.
fn rings_round(fx: &mut Fx, s: &Scene, at: (f64, f64), b: f64) {
    let (near, size) = set_back(s, up(at, 1.0), -60.0);
    let mut t = Tool::sized(Place::level(near, 0.0), size);
    for i in 0..2 {
        let r = 38.0 + 8.0 * f64::from(i) + 3.0 * wave(b);
        let line: Vec<(f64, f64)> = (0..=10)
            .map(|k| polar((0.0, 0.0), -dmath::PI * f64::from(k) / 10.0, r))
            .map(|(x, y)| (x, 0.62 * y - 2.0))
            .collect();
        t.taper(&line, 2.4, 2.4, if i == 0 { SWAN } else { SHEEN }).flat();
    }
    fx.tool(t);
}

/// The bridge itself, and whoever trots over it.
pub fn on_the_river(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let at = s.at(it.came.sq[0]);
    let lets = it.last("lets go", f64::MAX).map(|t| t.b);
    if it.came.who.first() != Some(&who) {
        let foot = s.foot(who);
        let (dx, dy) = ((foot.0 - at.0).abs(), foot.1 - at.1);
        if dx > 50.0 || !(-98.0..60.0).contains(&dy) || b > lets.unwrap_or(it.goes) {
            return Body::SAME;
        }
        let near = dmath::cos(0.5 * dmath::PI * (dy / 78.0).clamp(-1.0, 1.0));
        let high = 30.0 * near * near - 0.8 * sags(it, b).max(0.0);
        let mid = s.mid(who);
        return lies_over(s, foot, (mid.0, mid.1, mid.2 + high.max(0.0)), 96.0, (1.0, 1.0));
    }
    let foot = s.foot(who);
    let Some(lets) = lets else {
        let k = 1.0 - eo(seg(b, it.goes, it.goes + 0.3));
        return if k > 0.0 {
            stretched(s, foot, k * tight(b), sags(it, b))
        } else {
            Body::SAME
        };
    };
    let since = b - lets;
    if since < 0.0 {
        return stretched(s, foot, tight(b), sags(it, b));
    }
    if since < SPLASH {
        // snap! it is a ball again, over the water, and falls
        let round = spring(1.6 * since);
        let body = falls(0.86 * seg(since, 0.14, SPLASH));
        return Body {
            squash: (1.0 - 0.3 * round, 1.0 + 0.5 * round),
            ring: 0.0,
            ..body
        };
    }
    if since < BITES {
        let up_again = eo(seg(since, SPLASH + 0.05, SPLASH + 0.3));
        return Body {
            roll: 12.0 * wave(1.5 * since),
            ring: 0.0,
            ..Body::up(lerp(-88.0, -24.0, up_again) + 4.0 * wave(2.0 * since))
        };
    }
    // the swan throws it out, and the floor is there again when it comes down
    let u = seg(since, BITES, it.goes - lets);
    Body {
        roll: 720.0 * eo(u) * f64::from(u8::from(u < 1.0)),
        ring: seg(u, 0.7, 1.0),
        squash: (
            1.0 + 0.2 * hop(b, it.goes, it.goes + 0.3),
            1.0 - 0.2 * hop(b, it.goes, it.goes + 0.3),
        ),
        ..Body::up(lerp(-24.0, 0.0, u) + 104.0 * bump(u) * f64::from(u8::from(u < 1.0)))
    }
}

/// How tight it is pulled after the twang.
fn tight(b: f64) -> f64 {
    1.0 + 0.22 * spring(0.8 * b) + 0.015 * wave(0.5 * b)
}
