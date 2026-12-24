//! Piano, the unfinished tune: a red key with a bomb wired to it, a stage of black and white keys, a grand without a brake, and
//! bombs on piano strings.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => wrong_note(fx, s, p, b),
        Slot::Lv2 => black_and_white(fx, s, p, b),
        Slot::Lv3 => piano_roll(fx, s, p, b),
        Slot::Low => high_strung(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "key" => red_key(fx, s, it, b),
        "keys" => stage_of_keys(fx, s, it, b),
        "strings" => strings(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability if who == p.who => plays_a_tune(b),
        Slot::Lv2 if who == p.who => strikes(b),
        Slot::Lv3 => on_the_lid(s, p, b, who),
        Slot::Low if who == p.who => throws_strings(b),
        _ => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "key" => holds_its_breath(s, it, b, who),
        "keys" => thrown_up(s, it, b, who),
        "strings" => on_a_string(s, it, b, who),
        _ => Body::SAME,
    }
}

/// Its lacquer, its keys, and its brass.
const BLUE: V3 = [70.0, 128.0, 255.0];
const DEEP: V3 = [30.0, 54.0, 146.0];
const IVORY: V3 = [248.0, 244.0, 234.0];
const EBONY: V3 = [46.0, 42.0, 60.0];
const SHINE: V3 = [178.0, 174.0, 208.0];
const FUSES: V3 = [240.0, 214.0, 164.0];
/// The keys that lie on the floor, where the show's light falls on them.
const WHITES: V3 = [204.0, 198.0, 194.0];
const UNDER: V3 = [112.0, 106.0, 130.0];
const BLACKS: V3 = [32.0, 28.0, 46.0];

/// White and black keys that fly out of `at`, `b` beats after they have come loose.
fn keys_fly(fx: &mut Fx, at: P3, b: f64, n: u64, seed: u32) {
    for i in 0..n {
        let d = |k: u64| dice(seed, 10 * i + k);
        let Some(u) = after(b, 0.04 * d(1), 1.0 + 0.5 * d(2)) else {
            continue;
        };
        let ang = dmath::TAU * (i as f64 + 0.7 * d(3)) / n as f64;
        let (x, y) = polar((at.0, at.1), ang, (60.0 + 100.0 * d(4)) * eo(u));
        let high = at.2 + (300.0 + 110.0 * d(5)) * u - (420.0 + 110.0 * d(5)) * u * u;
        if high < 8.0 {
            continue;
        }
        let turns = (1.6 * u + d(6)) * if i % 2 == 0 { 1.0 } else { -1.0 };
        piano_key(
            fx,
            Place::facing((x, y, high), dmath::TAU * turns),
            i % 3 != 2,
            1.15 - 0.5 * ei(u),
        );
    }
}

/// One piano key on the page of `place`, a white one or a black one.
fn piano_key(fx: &mut Fx, place: Place, white: bool, size: f64) {
    let mut t = Tool::sized(place, size);
    if white {
        t.slab(&[(-10.0, -28.0), (-10.0, 28.0), (10.0, 28.0), (10.0, -28.0)], IVORY)
            .slab(
                &[(-10.0, -28.0), (-10.0, -20.0), (10.0, -20.0), (10.0, -28.0)],
                mix(IVORY, INK, 0.25),
            );
    } else {
        t.slab(&[(-7.5, -21.0), (-7.5, 21.0), (7.5, 21.0), (7.5, -21.0)], EBONY)
            .rod((-1.5, -12.0), (-1.5, 15.0), 2.2, SHINE);
    }
    fx.tool(t);
}

/// A fat round bomb with its middle at `at`, `r` in radius: black, with a white shine, a steel cap and a fuse that bends over to
/// the side `off`; `left` of it is still there. It spits fire, more with every beat.
fn bomb(fx: &mut Fx, at: P3, r: f64, left: f64, b: f64, (roll, off): (f64, f64)) {
    const IRON: V3 = [40.0, 38.0, 54.0];
    const FUSE: [(f64, f64); 5] = [(0.0, 22.0), (2.0, 33.0), (10.0, 40.0), (20.0, 38.5), (28.0, 44.0)];
    let (place, k) = (Place::facing(at, roll), r / 20.0);
    let fuse: Vec<(f64, f64)> = (0..=6)
        .map(|i| along_path(&FUSE, left.max(0.2) * f64::from(i) / 6.0).0)
        .map(|(x, y)| (off * x, y))
        .collect();
    let mut t = Tool::sized(place, k);
    t.taper(&fuse, 2.7, 2.7, FUSES)
        .slab(
            &[(-6.5, 16.0), (-6.5, 24.5), (6.5, 24.5), (6.5, 16.0)],
            [128.0, 126.0, 150.0],
        )
        .dot((0.0, 0.0), 20.0, IRON)
        .oval((-7.5, 7.5), 4.6, 3.4, WHITE)
        .flat()
        .oval((-12.6, 0.6), 1.7, 2.2, WHITE)
        .flat();
    fx.tool(t);
    if let Some(&(x, y)) = fuse.last() {
        let beats = 1.0 - seg(b.rem_euclid(1.0), 0.0, 0.5);
        spits(
            fx,
            behind(place.point((x * k, y * k)), -6.0),
            (0.55 + 0.25 * beats) * r,
            b,
        );
    }
}

/// Fire that spits out of the end of a fuse at `at`, `r` out to its points.
fn spits(fx: &mut Fx, at: P3, r: f64, b: f64) {
    if r < 2.0 {
        return;
    }
    // (it jumps four times a beat)
    let turn = 0.9 * (4.0 * b).floor();
    let points = |r: f64| -> Vec<(f64, f64)> {
        (0..16)
            .map(|i| {
                let out = if i % 2 == 0 { r } else { 0.5 * r };
                polar((0.0, 0.0), turn + f64::from(i) * dmath::TAU / 16.0, out)
            })
            .collect()
    };
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.slab(&points(r), FIRE)
        .flat()
        .slab(&points(0.72 * r), GOLD)
        .flat()
        .dot((0.0, 0.0), 0.34 * r, WHITE)
        .flat();
    fx.tool(t);
    fx.glow(at, 1.9 * r, FIRE, 0.4);
}

// ---- Wrong note

/// It hops with every note of its tune.
fn plays_a_tune(b: f64) -> Body {
    let hops = (-3..=0).map(|k| hop(b, f64::from(k) - 0.04, f64::from(k) + 0.42));
    let hops = hops.fold(0.0, f64::max);
    Body {
        roll: 8.0 * wave(0.5 * b) * there(b, -3.3, -0.1, 0.3),
        squash: (1.0 + 0.13 * hops, 1.0 - 0.17 * hops),
        ..Body::SAME
    }
}

fn wrong_note(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(to) = p.told("note").and_then(|t| t.sq.get(1).copied()) else {
        return;
    };
    let (age, seed, on, top) = (b * s.beat, u64::from(p.sn), s.at(to), s.top(p.who));
    // its tune: a right note on every beat
    for (i, col) in [BLUE, IVORY, GOLD].into_iter().enumerate() {
        let from = i as f64 - 3.0;
        if let Some(u) = after(b, from, 1.3) {
            let off = if i % 2 == 0 { -1.0 } else { 1.0 };
            let at = (top.0 + off * (14.0 + 40.0 * eo(u)), top.1, top.2 + 24.0 + 92.0 * eo(u));
            let size = 50.0 * eo(5.0 * u) * (1.0 - ei(seg(u, 0.55, 1.0)));
            fx.note(behind(at, -30.0), size, col, 0.2 * off + 0.25 * wave(1.5 * u));
        }
        if b < 0.0 {
            fx.square(to, RED, 0.75 * (1.0 - seg((b - from).abs(), 0.05, 0.8)));
        }
    }
    // and there comes the wrong one
    let fly = Throw::new(up((top.0, top.1), top.2 + 26.0), up(on, 36.0), 190.0).in_view(s, 40.0);
    if (-0.95..0.0).contains(&b) {
        let u = seg(b, -0.95, 0.0);
        fx.trail(&fly.trail(u, 0.4), 24.0, RED, 0.6);
        fx.note(fly.at(u), 78.0, RED, 9.0 * u);
    }
    if b < 0.0 {
        return;
    }
    // PLINK
    fx.blow(behind(up(on, 40.0), -52.0), None, RED, 1.2, age, seed);
    fx.shock(on, 130.0, seg(age, 0.0, 0.4), RED);
    fx.chips(up(on, 12.0), None, age, 0.8, 10, 300.0, WOOD, seed);
}

/// Three keys of a piano round the middle `on` of a square, the black ones between them, `k` of them there: whoever stands there
/// stands on the red one, which is pressed down by `down`. The front ends stick out before the ball, as that hides the rest.
fn red_square(fx: &mut Fx, on: (f64, f64), down: f64, k: f64, glow: f64) {
    const LIT: V3 = [255.0, 46.0, 46.0];
    let (x, back) = (on.0, on.1 - 60.0);
    // (shorter in the front row)
    let (long, black) = if fx.over_boards((x, on.1 + 90.0)) {
        (140.0, 92.0)
    } else {
        (84.0, 52.0)
    };
    let mut pen = fx.floor();
    pen.rrect(x - 98.0, back - 6.0, 196.0, long + 29.0, 8.0, [14.0, 8.0, 18.0], k);
    for left in [x - 93.0, x + 38.0] {
        pen.rrect(left, back, 55.0, long + 16.0, 5.0, UNDER, k);
        pen.rrect(left, back, 55.0, long, 5.0, WHITES, k);
        pen.rect(left + 4.0, back + long - 8.0, 47.0, 4.0, [255.0; 3], k);
    }
    // (it lies lower than the others: they throw a shadow on it, and less of its front is seen)
    pen.rrect(
        x - 35.0,
        back + down,
        70.0,
        long + 17.0 - down,
        5.0,
        [112.0, 6.0, 24.0],
        k,
    );
    pen.rrect(x - 35.0, back + down, 70.0, long - 1.0, 5.0, LIT, k);
    pen.rect(x - 35.0, back + down, 0.7 * down, long - 5.0, [168.0, 14.0, 34.0], k);
    pen.rect(x - 24.0, back + long - 9.0 + down, 54.0, 5.0, [255.0, 150.0, 138.0], k);
    for (left, wide) in [(x - 93.0, 14.0), (x - 53.0, 32.0), (x + 21.0, 32.0), (x + 79.0, 14.0)] {
        pen.rrect(left, back - 4.0, wide, black + 13.0, 4.0, [8.0, 6.0, 14.0], k);
        pen.rrect(left + 2.0, back - 4.0, wide - 4.0, black, 3.0, BLACKS, k);
        pen.rect(left + 5.0, back, 4.0, black - 14.0, SHINE, 0.8 * k);
    }
    fx.light()
        .rrect(x - 35.0, back + down, 70.0, long, 5.0, [255.0, 30.0, 30.0], glow * k);
}

/// Where the bombs stand that are wired to the red key round `on`, from its middle: at its front corners, the first one where
/// nobody stood beside the key when that came, at second `t`. And how long their fuses are: short if they would hide somebody.
fn at_its_corners(fx: &Fx, s: &Scene, on: (f64, f64), t: f64) -> ([(f64, f64); 4], f64) {
    // (in the front row, and before a gap, there is less room)
    let room = |(x, y): (f64, f64)| fx.over_boards((on.0 + 1.2 * x, on.1 + 1.2 * y));
    let corner = |side: f64| {
        let beside = (on.0 + 100.0 * side, on.1);
        let mut all = (0..8).filter_map(|f| s.ball_at(f, t));
        let nobody = all.all(|((x, y, _), _)| dist((x, y), beside) > 50.0);
        let (before, next) = ((86.0 * side, 72.0), (94.0 * side, 26.0));
        match (room(before), room(next) && nobody) {
            (true, _) => (before, 1 + u8::from(nobody)),
            (_, true) => (next, 2),
            _ => ((46.0 * side, 34.0), 0),
        }
    };
    let ((left, a), (right, z)) = (corner(-1.0), corner(1.0));
    let (first, second) = if a >= z { (left, right) } else { (right, left) };
    let front = if room((0.0, 104.0)) { 104.0 } else { 34.0 };
    let third = (46.0 * first.0.signum(), front);
    let long = if a.max(z) == 2 { 1.0 } else { 0.5 };
    ([first, second, third, (-third.0, front)], long)
}

fn red_key(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(on) = it.came.sq.first().map(|&q| s.at(q)) else {
        return;
    };
    let (out, seed) = (b - it.goes, it.id * 11);
    if out >= 0.0 && it.all("again").next().is_some() {
        // (it lies on the stage of keys now)
        return;
    }
    let first = it.came.n as usize;
    let n = it.last("another", b.min(it.goes)).map_or(first, |t| t.n as usize);
    let pulse = 1.0 - seg(b.rem_euclid(1.0), 0.0, 0.7);
    let bang = it.all("bang").next();
    let (spots, long) = at_its_corners(fx, s, on, it.from);
    if out < 0.0 {
        let down = 13.0 * spring(seg(b, 0.0, 0.35));
        red_square(fx, on, down, seg(b, -0.02, 0.05), 0.06 + 0.26 * pulse);
        for (i, spot) in spots.into_iter().enumerate().take(n) {
            let came = match i.checked_sub(first) {
                Some(later) => it.all("another").nth(later).map_or(b, |t| t.b),
                None => 0.0,
            };
            let k = spring(seg(b, came + 0.08, came + 0.5));
            if k < 0.05 {
                continue;
            }
            let high = 20.0 + 36.0 * bump(seg(b, came + 0.08, came + 0.4));
            let at = (on.0 + spot.0, on.1 + spot.1, high);
            // a black wire from the red key to it
            let wire = [
                (on.0 + 0.24 * spot.0, on.1 + 44.0),
                (on.0 + 0.5 * spot.0, on.1 + 36.0),
                (on.0 + 0.74 * spot.0, on.1 + 0.8 * spot.1),
                (at.0, at.1 + 6.0),
            ];
            for w in wire.windows(2) {
                fx.floor().line(w[0], w[1], 7.0, [12.0, 8.0, 20.0], k.min(1.0));
            }
            let rocks = 0.12 * wave(0.5 * b + 0.3 * i as f64);
            bomb(fx, at, 23.0 * k, long, b, (rocks, spot.0.signum()));
        }
        return;
    }
    let Some(bang) = bang else {
        // nobody is there any more: it comes up, and the fuse goes out
        red_square(fx, on, 13.0 * (1.0 - eo(3.0 * out)), 1.0 - seg(out, 0.3, 0.8), 0.0);
        cloud(
            fx,
            up((on.0 + spots[0].0, on.1 + spots[0].1), 26.0),
            34.0,
            5,
            SMOKE,
            seg(out, 0.0, 1.0),
            seed,
        );
        return;
    };
    // up comes the key, BANG
    let more = f64::from(bang.n as u32 - 1);
    let age = out * s.beat;
    explosion(fx, up(on, 46.0), 92.0 + 34.0 * more, age, seed);
    keys_fly(fx, up(on, 50.0), out, 9 + 4 * more as u64, seed + 1);
    if let Some(u) = after(out, 0.0, 1.25) {
        let high = 14.0 + 460.0 * u - 470.0 * u * u;
        let turns = dmath::TAU * 1.5 * u * if on.0 > s.geo.whole().0 { -1.0 } else { 1.0 };
        let mut t = Tool::sized(
            Place::facing((on.0, on.1 + 10.0, high.max(8.0)), turns),
            1.0 - 0.6 * ei(u),
        );
        // (a key as those that fly round it, but the red one, and large)
        t.slab(
            &[(-24.0, -62.0), (-24.0, 62.0), (24.0, 62.0), (24.0, -62.0)],
            [255.0, 48.0, 48.0],
        )
        .slab(
            &[(-24.0, -62.0), (-24.0, -44.0), (24.0, -44.0), (24.0, -62.0)],
            [150.0, 14.0, 34.0],
        )
        .rod((-14.0, -30.0), (-14.0, 48.0), 3.6, [255.0, 176.0, 164.0]);
        fx.tool(t);
    }
    cloud(
        fx,
        up(on, 70.0),
        90.0 + 20.0 * more,
        8,
        SOOT,
        seg(out, 0.15, 2.0),
        seed + 2,
    );
}

/// Whoever stands on the red key trembles and holds its breath; then it flies up, black with soot.
fn holds_its_breath(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    let out = b - it.goes;
    let snaps = it
        .all("another")
        .map(|t| hop(b, t.b - 0.02, t.b + 0.5))
        .fold(hop(b, -0.02, 0.5), f64::max);
    let on = seg(b, 0.0, 0.3) * (1.0 - seg(out, -0.45, -0.2));
    let breath = seg(b, 0.5, 1.0) * (1.0 - seg(out, -0.4, 0.0));
    let sits = Body {
        by: (1.8 * breath * wave(3.0 * b), 3.0 * on, 0.0),
        squash: (1.0 + 0.18 * snaps + 0.07 * breath, 1.0 - 0.24 * snaps + 0.02 * breath),
        ..Body::SAME
    };
    if out < 0.0 || it.all("bang").next().is_none() {
        return sits;
    }
    let soot = seg(out, 0.0, 0.08) * (1.0 - seg(out, 1.3, 2.0));
    let off = if it.id.is_multiple_of(2) { 1.0 } else { -1.0 };
    Body {
        by: (0.0, 0.0, 78.0 * bump(seg(out, 0.0, 0.8))),
        roll: 360.0 * off * eo(seg(out, 0.0, 0.85)),
        squash: (1.0 + 0.22 * hop(out, 0.78, 1.15), 1.0 - 0.28 * hop(out, 0.78, 1.15)),
        tint: dyed(s.color(who), SOOT, 0.85 * soot),
        ..Body::SAME
    }
}

// ---- BLACK AND WHITE

/// When the stage turns into keys.
const KEYS: f64 = -1.0;
/// How long whoever is thrown up is in the air.
const AIR: f64 = 1.15;

/// How high somebody over floor point `foot` is, `b` beats after the key under it has shot up: never behind the ribbon with the
/// move's name.
fn high(s: &Scene, foot: (f64, f64), b: f64) -> f64 {
    let most = headroom(s, up(foot, 0.0)) - 2.0 * MID - 12.0;
    most.clamp(100.0, 175.0) * bump(seg(b, 0.0, AIR))
}

/// Its ball goes down with its hands.
fn strikes(b: f64) -> Body {
    let (down, ready) = (hop(b, -0.08, 0.6), seg(b, -1.0, -0.4) * (1.0 - seg(b, -0.2, 0.0)));
    Body {
        by: (0.0, 0.0, 26.0 * ready),
        squash: (1.0 + 0.26 * down - 0.06 * ready, 1.0 - 0.32 * down + 0.08 * ready),
        ..Body::SAME
    }
}

fn thrown_up(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let chord = it.all("chord").next();
    if it.by == who {
        // the second chord
        return chord.map_or(Body::SAME, |t| strikes(b - t.b));
    }
    let hits = std::iter::once(&it.came).chain(chord);
    let mut all = Body::SAME;
    for t in hits.filter(|t| t.who.contains(&who)) {
        let (b, off) = (
            b - t.b,
            if (who + it.id as usize).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            },
        );
        let lands = hop(b, AIR - 0.02, AIR + 0.4);
        all = all.and(Body {
            by: (0.0, 0.0, high(s, s.foot(who), b)),
            roll: 360.0 * off * seg(b, 0.0, AIR) * f64::from(u8::from(b < AIR)),
            squash: (1.0 + 0.3 * lands, 1.0 - 0.36 * lands),
            ring: 1.0 - f64::from(u8::from((0.0..AIR).contains(&b))),
            ..Body::SAME
        });
    }
    all
}

/// Two big white gloves over `who`, `b` beats after they have come down on the keys.
fn hands(fx: &mut Fx, s: &Scene, who: usize, b: f64) {
    let k = spring(seg(b, -3.0, -2.6)) * (1.0 - seg(b, 0.7, 1.0));
    if k < 0.05 {
        return;
    }
    let (x, y) = s.foot(who);
    for side in [-1.0, 1.0] {
        let plays = 13.0 * wave(b + 0.25 * side) * there(b, -2.7, -0.9, 0.3);
        let raised = eo(seg(b, -1.0, -0.35));
        let down = ei(seg(b, -0.2, 0.0)) - eo(seg(b, 0.35, 0.8));
        let high = lerp(104.0 + plays + 66.0 * raised, 26.0, down.max(0.0));
        let at = (x + side * (64.0 + 12.0 * raised), y + 34.0, high);
        glove(fx, at, side, 0.16 * side * (1.0 - 2.0 * raised), 1.25 * k);
    }
}

/// A white glove, its fingers down, its middle at `at`; `side`: which hand it is.
fn glove(fx: &mut Fx, at: P3, side: f64, roll: f64, size: f64) {
    const GLOVE: V3 = [250.0, 248.0, 255.0];
    let mut t = Tool::sized(Place::facing(at, roll), size);
    t.slab(&[(-15.0, 14.0), (-18.0, 32.0), (18.0, 32.0), (15.0, 14.0)], EBONY)
        .rod((-14.0, 14.0), (14.0, 14.0), 6.0, IVORY)
        .oval((0.0, 2.0), 21.0, 14.0, GLOVE)
        .rod((-side * 17.0, 2.0), (-side * 29.0, -10.0), 6.5, GLOVE);
    for (i, long) in [20.0, 25.0, 24.0, 18.0].into_iter().enumerate() {
        let x = -15.0 + 10.0 * i as f64;
        t.rod((x, -2.0), (1.12 * x, -long), 6.0, GLOVE);
    }
    fx.tool(t);
}

fn black_and_white(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(first) = p.told("keys") else { return };
    hands(fx, s, p.who, b);
    if (KEYS..0.0).contains(&b) {
        // a flash, and every square is a key
        let from = s.foot(p.who);
        let look = Keys {
            red: &|q| first.sq.contains(&q),
            there: &|d| eo(seg(b, KEYS + d / 2400.0, KEYS + 0.12 + d / 2400.0)),
            glows: (first.n as i32, 0.25 + 0.5 * seg(b, KEYS, 0.0)),
            down: (0, 0.0),
        };
        look.draw(fx, s, from);
        let flash = 1.0 - seg(b, KEYS, KEYS + 0.35);
        fx.shock(from, 420.0, seg(b, KEYS, KEYS + 0.7), WHITE);
        fx.lit(up(from, 160.0), WHITE, 5.0 * flash, 900.0);
    }
    if b >= 0.0 {
        chord(fx, s, p.who, &first.who, first.n as i32, b, p.sn);
    }
}

/// The squares of the stage as keys.
struct Keys<'a> {
    /// The squares that are red keys: they stay as they are.
    red: &'a dyn Fn(Sq) -> bool,
    /// How much of a key is there, by how far it is from the Piano.
    there: &'a dyn Fn(f64) -> f64,
    /// The colour that glows (0 white, 1 black), and how much.
    glows: (i32, f64),
    /// The one that is down, and how far.
    down: (i32, f64),
}

impl Keys<'_> {
    fn draw(&self, fx: &mut Fx, s: &Scene, from: (f64, f64)) {
        for (c, r) in s.geo.squares() {
            let q = Sq::new(c as i8, r as i8);
            let (x, y) = s.at(q);
            let k = (self.there)(dist((x, y), from));
            if k <= 0.02 || (self.red)(q) {
                continue;
            }
            let col = (c + r).rem_euclid(2);
            let low = if col == self.down.0 { 15.0 * self.down.1 } else { 0.0 };
            let (face, edge, shine) = if col == 0 {
                (WHITES, UNDER, WHITE)
            } else {
                (BLACKS, [10.0, 8.0, 18.0], [126.0, 120.0, 160.0])
            };
            let (x, y, high) = (x - 50.0, y - 49.0 + low, 82.0 - low);
            let mut pen = fx.floor();
            pen.rect(x, y - 1.0 - low, 100.0, 100.0, [8.0, 6.0, 14.0], k);
            pen.rrect(x + 3.0, y, 94.0, high + 15.0, 8.0, edge, k);
            pen.rrect(x + 3.0, y, 94.0, high, 8.0, face, k);
            // (a golden frame round those that are next; round a white one it has to be darker)
            let g = self.glows.1.min(1.0) * k;
            if col == self.glows.0 && g > 0.0 {
                let (gold, wide, more) = if col == 0 {
                    ([255.0, 142.0, 0.0], 15.0, 0.34)
                } else {
                    (GOLD, 11.0, 0.16)
                };
                let (w, h) = (94.0 - 2.0 * wide, high - 2.0 * wide);
                pen.rrect(x + 3.0, y, 94.0, high, 8.0, gold, g);
                pen.rrect(x + 3.0 + wide, y + wide, w, h, 6.0, mix(face, gold, more * g), 1.0);
                fx.light().rrect(x + 3.0, y, 94.0, high, 8.0, gold, 0.12 * g);
            }
            fx.floor()
                .rrect(x + 19.0, y + 15.0, 9.0, high - 32.0, 4.5, shine, 0.75 * k);
        }
    }
}

fn stage_of_keys(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let (first, out) = (it.came.n as i32, b - it.goes);
    let second = it.all("chord").next();
    let by = it.by;
    let from = s.foot(by);
    let down = |b: f64| eo(seg(b, 0.0, 0.07)) * (1.0 - eo(seg(b, 0.55, 0.95)));
    let folds = |d: f64| 1.0 - eo(seg(out, 1.0 + d / 1100.0, 1.25 + d / 1100.0));
    let quick = |_: f64| 1.0 - seg(out, 0.0, 0.5);
    let pulse = 1.0 - seg(b.rem_euclid(1.0), 0.0, 0.8);
    let waits = seg(b, 0.6, 1.0) * (1.0 - seg(out, 0.0, 0.5));
    let look = Keys {
        // (they have been laid again on top of it)
        red: &|_| false,
        there: if second.is_some() { &folds } else { &quick },
        glows: (1 - first, waits * (0.5 + 0.5 * pulse) + down(out)),
        down: if out < 0.0 {
            (first, down(b))
        } else {
            (1 - first, down(out))
        },
    };
    look.draw(fx, s, from);
    if let Some(t) = second {
        if b >= t.b - 1.6 && s.there(by) {
            hands(fx, s, by, (b - t.b).max(-1.5));
        }
        if b >= t.b {
            chord(fx, s, by, &t.who, t.n as i32, b - t.b, it.id * 13);
        }
    }
}

/// The hands come down: the keys under all of `whom` shoot up, `b` beats ago.
fn chord(fx: &mut Fx, s: &Scene, by: usize, whom: &[usize], col: i32, b: f64, seed: u32) {
    let (age, one, from) = (b * s.beat, u64::from(seed), s.foot(by));
    fx.blow(behind(up(from, 26.0), -60.0), None, GOLD, 1.5, age, one);
    fx.shock(from, 520.0, seg(b, 0.0, 0.9), GOLD);
    for i in 0..4u64 {
        if let Some(u) = after(b, 0.03 * i as f64, 1.2) {
            let off = i as f64 - 1.5;
            let at = (
                from.0 + 46.0 * off * (0.5 + eo(u)),
                from.1,
                70.0 + 150.0 * eo(u) - 14.0 * off * off,
            );
            fx.note(
                at,
                58.0 * eo(5.0 * u) * (1.0 - ei(u)),
                if i % 2 == 0 { IVORY } else { EBONY },
                0.16 * off,
            );
        }
    }
    let (face, edge) = if col == 0 {
        (IVORY, [255.0; 3])
    } else {
        ([40.0, 36.0, 56.0], SHINE)
    };
    for &v in whom.iter().filter(|&&v| s.there(v)) {
        let (x, y) = s.foot(v);
        let pops = (high(s, (x, y), b) - 6.0).min(92.0) * (1.0 - ei(seg(b, 0.45, 0.85)));
        if pops > 5.0 && b < 0.85 {
            fx.block(Solid::block(x - 45.0, y - 46.0, x + 45.0, y + 44.0, 0.0, pops, face));
            // its edge shines
            fx.pipe(
                &[
                    (up((x - 44.0, y + 44.0), pops), 3.4),
                    (up((x + 44.0, y + 44.0), pops), 3.4),
                ],
                edge,
                0.4,
            );
        }
        fx.blow(behind(up((x, y), 88.0), -50.0), None, GOLD, 1.15, age, one + v as u64);
        keys_fly(fx, up((x, y), 40.0), b, 5, seed + v as u32);
        fx.dust((x, y), 80.0, seg(b, AIR, AIR + 0.9), one + v as u64);
    }
}

// ---- PIANO ROLL

/// The way it rolls.
struct Ride {
    /// The middles of the squares, its own first.
    at: Vec<(f64, f64)>,
    /// When it sets off, and how many beats a square takes.
    from: f64,
    each: f64,
}

/// When the grand is there, and when it is gone again.
const GRAND: (f64, f64) = (-3.7, 1.6);
/// How high its lid is.
const LID: f64 = 66.0;
/// How many beats after one another they fly off it, and how long each one is in the air.
const FLIES: f64 = 0.25;
const AWAY: f64 = 0.7;

impl Ride {
    fn of(s: &Scene, p: &Played) -> Option<Ride> {
        let roll = p.told("roll")?;
        let at: Vec<(f64, f64)> = roll.sq.iter().map(|&q| s.at(q)).collect();
        let legs = at.len().checked_sub(1).filter(|&n| n > 0)?;
        Some(Ride {
            from: roll.b,
            each: roll.n / legs as f64,
            at,
        })
    }

    /// Which way its nose points: round the bend it turns over half a square.
    fn way(&self, b: f64) -> f64 {
        let legs = self.at.len() - 1;
        let leg = |i: usize| angle(self.at[i], self.at[i + 1]);
        let u = ((b - self.from) / self.each).clamp(0.0, legs as f64 - 1e-6);
        let (i, f) = (u as usize, u.fract());
        let bend = |i: usize| {
            let d = leg(i + 1) - leg(i);
            d - dmath::TAU * (d / dmath::TAU).round()
        };
        let mut way = leg(i);
        if i + 1 < legs {
            way += 0.5 * bend(i) * seg(f, 0.6, 1.0);
        }
        if i > 0 {
            way -= 0.5 * bend(i - 1) * (1.0 - seg(f, 0.0, 0.4));
        }
        way
    }

    /// Where the middle of the `n`th one on its lid is, against the foot of the Piano's ball, as it goes `way`.
    fn seat(n: usize, way: f64, b: f64) -> P3 {
        let (far, high) = [(24.0, 0.0), (72.0, 0.0), (48.0, 54.0), (2.0, 60.0)][n.min(3)];
        let (x, y) = polar((0.0, 0.0), way, far + stops(b));
        (x, y, LID + 36.0 + high + 5.0 * wave(2.0 * b + 0.2 * n as f64).abs())
    }
}

/// How far it lurches on as it brakes, and rocks back then: its keys would hide whoever lands right in front of it.
fn stops(b: f64) -> f64 {
    22.0 * hop(b, -0.1, 0.5) - 34.0 * eo(seg(b, 0.4, 0.8))
}

/// How much of the grand is there.
fn grand_there(b: f64) -> f64 {
    spring(seg(b, GRAND.0, GRAND.0 + 0.5)) * (1.0 - ei(seg(b, GRAND.1 - 0.35, GRAND.1)))
}

/// It sits behind its keys; and whoever is scooped up sits on the lid until it brakes.
fn on_the_lid(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(ride) = Ride::of(s, p) else { return Body::SAME };
    if who == p.who {
        let k = grand_there(b).min(1.0);
        let shakes = there(b, -3.0, ride.from, 0.1) * wave(4.0 * b);
        let (x, y) = polar((0.0, 0.0), ride.way(b), (stops(b) - 46.0) * k);
        // on the tail of the lid, so high that the lid doesn't hide it; and in the back row not behind the move's name
        let most = headroom(s, up(s.foot(who), 0.0)) - 2.0 * MID - 6.0;
        let sits = (LID + 8.0).min(most.max(LID - 16.0));
        return Body {
            by: (x + 2.5 * shakes, y, sits * k),
            roll: 10.0 * dmath::cos(ride.way(b)) * hop(b, -0.1, 0.6),
            ring: 1.0 - 0.7 * k,
            ..Body::SAME
        };
    }
    let Some(scoop) = p.all("scoop").find(|t| t.who.first() == Some(&who)) else {
        return Body::SAME;
    };
    let n = scoop.n as usize;
    let flies = p.all("flies").find(|t| t.who.first() == Some(&who));
    let off = flies.map_or(0.0, |t| t.b + FLIES * t.n);
    // on it goes over the keys, and off it flies from there
    let on = eo(seg(b, scoop.b - 0.75 * ride.each, scoop.b + 0.08));
    let flown = seg(b, off, off + AWAY);
    let t = b.min(off);
    let foot = s.foot_at(p.who, p.one + t * s.beat);
    let seat = moved(Ride::seat(n, ride.way(t), t), (foot.0, foot.1, 0.0));
    let (here, k) = (s.mid(who), on * (1.0 - flown));
    Body {
        by: (
            (seat.0 - here.0) * k,
            (seat.1 - here.1) * k,
            (seat.2 - here.2) * k + 46.0 * bump(on) + 40.0 * bump(flown),
        ),
        roll: 12.0 * wave(b + 0.3 * n as f64) * k + 360.0 * eo(flown) * f64::from(u8::from(flown < 1.0)),
        scale: 1.0 - 0.16 * k,
        ring: 1.0 - k,
        ..Body::SAME
    }
}

fn piano_roll(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(ride) = Ride::of(s, p) else { return };
    let (age, seed, way) = (b * s.beat, u64::from(p.sn), ride.way(b));
    let by = on_the_lid(s, p, b, p.who).by;
    let foot = s.foot(p.who);
    let foot = (foot.0 - by.0, foot.1 - by.1);
    let k = grand_there(b);
    let nose = polar(foot, way, stops(b));
    // black tyre marks from where it brakes
    let marks = 1.0 - seg(b, 1.6, 3.0);
    if b > -0.5 && marks > 0.0 {
        let from = s.foot_at(p.who, p.one - 0.5 * s.beat);
        let from = if dist(from, foot) > 60.0 {
            along(foot, from, 60.0 / dist(from, foot))
        } else {
            from
        };
        for side in [-1.0, 1.0] {
            let off = |q: (f64, f64)| polar(q, way + dmath::PI / 2.0, 40.0 * side);
            fx.floor().line(
                off(from),
                off(polar(nose, way, 40.0)),
                12.0,
                [14.0, 10.0, 22.0],
                0.75 * marks,
            );
        }
    }
    if k > 0.05 {
        let rolls = seg(b, ride.from, 0.0);
        let spins = 5.0 * seg(b, -3.0, ride.from) * f64::from(u8::from(b < ride.from)) + 4.0 * rolls;
        grand(fx, nose, way, k, spins);
    }
    // the brake at its front wheel snaps off, on the side one sees
    let inside = if foot.0 < s.geo.whole().0 { 0.5 } else { -0.5 };
    let seen = |side: f64| dmath::sin(way + side) + inside * dmath::cos(way + side);
    let right = dmath::PI / 2.0;
    let across = way + if seen(right) > seen(-right) { right } else { -right };
    let wheel = polar(polar(foot, way, 48.0), across, 52.0);
    let brake = |fx: &mut Fx, at: P3, roll: f64, size: f64| {
        let mut t = Tool::sized(Place::facing(at, roll), size);
        t.rod((0.0, -20.0), (0.0, 16.0), 6.0, BRASS)
            .metal()
            .rod((-13.0, -20.0), (13.0, -20.0), 6.5, BRASS)
            .metal()
            .dot((0.0, 23.0), 11.5, RED);
        fx.tool(t);
    };
    if b < -3.0 && k > 0.05 {
        brake(fx, up(wheel, 30.0), 0.14 * wave(4.0 * b), 1.2 * k.min(1.0));
    }
    if let Some(u) = after(b, -3.0, 1.4) {
        let at = polar(wheel, across, 80.0 * eo(u));
        brake(fx, up(at, 30.0 + 330.0 * u - 345.0 * u * u), 12.0 * u, 1.35);
        fx.star(up(wheel, 34.0), 44.0, GOLD, (b + 3.0) * s.beat, seed);
        fx.sparks(up(wheel, 34.0), GOLD, 12, (b + 3.0) * s.beat, seed);
    }
    // it runs up on the spot, and smokes
    for i in 0..9u32 {
        let from = -2.9 + 0.34 * f64::from(i);
        if from < 0.0 && k > 0.05 {
            let at = s.foot_at(p.who, p.one + from.min(b) * s.beat);
            let at = polar(at, ride.way(from), -74.0);
            cloud(fx, up(at, 16.0), 40.0, 4, SMOKE, seg(b, from, from + 0.8), p.sn * 9 + i);
        }
    }
    // every one it scoops up
    for t in p.all("scoop") {
        let Some(&q) = t.sq.first() else { continue };
        fx.star(up(s.at(q), 60.0), 46.0, IVORY, (b - t.b) * s.beat, seed + t.n as u64);
        fx.dust(s.at(q), 70.0, seg(b, t.b, t.b + 0.8), seed + 5);
    }
    if b < 0.0 || p.told("brake").is_none() {
        return;
    }
    // it stops dead
    let front = polar(nose, way, 92.0);
    fx.blow(behind(up(front, 58.0), -40.0), Some(way), GOLD, 1.7, age, seed);
    keys_fly(fx, up(front, 56.0), b, 11, p.sn * 5);
    for side in [-1.0, 1.0] {
        for along_it in [-46.0, 46.0] {
            let at = polar(polar(nose, way, along_it), way + dmath::PI / 2.0, 44.0 * side);
            for i in 0..3u64 {
                fx.embers(up(at, 10.0), way, age - 0.1 * i as f64, 0.6, 7, 420.0, GOLD, seed + i);
            }
        }
    }
    fx.shock(front, 150.0, seg(age, 0.0, 0.4), BLUE);
    for t in p.all("flies") {
        let (Some(&v), Some(&q)) = (t.who.first(), t.sq.first()) else {
            continue;
        };
        let (to, now) = (s.at(q), b - t.b - FLIES * t.n);
        if (0.0..AWAY).contains(&now) && s.there(v) {
            let (x, y, h) = s.mid(v);
            fx.streaks(
                (x, y, h),
                angle(foot, to),
                110.0,
                34.0,
                WHITE,
                0.6 * (1.0 - seg(now, 0.4, AWAY)),
            );
        }
        fx.star(up(to, 30.0), 44.0, BLUE, (now - AWAY) * s.beat, seed + 20 + t.n as u64);
        fx.dust(to, 84.0, seg(now, AWAY, 1.5), seed + 30 + t.n as u64);
    }
}

/// The blue grand with its middle over `at`, its keys in front as it goes `way`: `size` of it there, its wheels turned by `spins`.
fn grand(fx: &mut Fx, at: (f64, f64), way: f64, size: f64, spins: f64) {
    let side = way + dmath::PI / 2.0;
    let on = |(u, v): (f64, f64)| polar(polar(at, way, u * size), side, v * size);
    // straight on one side and round on the other
    const RIM: [(f64, f64); 13] = [
        (66.0, -54.0),
        (66.0, 54.0),
        (30.0, 55.0),
        (8.0, 48.0),
        (-10.0, 34.0),
        (-30.0, 27.0),
        (-58.0, 24.0),
        (-78.0, 10.0),
        (-86.0, -12.0),
        (-80.0, -36.0),
        (-64.0, -50.0),
        (-40.0, -55.0),
        (0.0, -55.0),
    ];
    let rim: Vec<(f64, f64)> = RIM.into_iter().map(on).collect();
    let shadow: Vec<(f64, f64)> = rim.iter().map(|p| (p.0 + 4.0, p.1 + 12.0)).collect();
    fx.floor().poly(&shadow, [10.0, 6.0, 20.0], 0.45 * size.min(1.0));
    // three legs on brass wheels
    for (u, v) in [(48.0, -44.0), (48.0, 44.0), (-56.0, -18.0)] {
        let foot = on((u, v));
        fx.pipe(&[(up(foot, 40.0), 9.0), (up(foot, 22.0), 7.5)], DEEP, 0.2);
        let mut wheel = Tool::sized(Place::along(up(foot, 16.0), way), size);
        wheel.dot((0.0, 0.0), 16.0, BRASS).metal().dot((0.0, 0.0), 10.0, EBONY);
        for i in 0..2 {
            let spoke = polar((0.0, 0.0), -dmath::TAU * (spins + 0.25 * f64::from(i)), 10.0);
            wheel.rod((-spoke.0, -spoke.1), spoke, 2.6, BRASS);
        }
        wheel.dot((0.0, 0.0), 4.5, GOLD);
        fx.tool(wheel);
    }
    // its case
    let (low, high) = (30.0, LID - 4.0);
    let mut faces = vec![(
        rim.iter().map(|p| (p.0, p.1, high)).collect::<Vec<_>>(),
        [0.0, 0.0, 1.0],
    )];
    for (i, &p) in rim.iter().enumerate() {
        let q = rim[(i + 1) % rim.len()];
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let l = (dx * dx + dy * dy).sqrt().max(1e-6);
        let mid = ((p.0 + q.0) / 2.0 - at.0, (p.1 + q.1) / 2.0 - at.1);
        let out = if dy * mid.0 - dx * mid.1 >= 0.0 { 1.0 } else { -1.0 };
        faces.push((
            vec![(p.0, p.1, low), (q.0, q.1, low), (q.0, q.1, high), (p.0, p.1, high)],
            [out * dy / l, -out * dx / l, 0.0],
        ));
    }
    let mut case = Solid::block(0.0, 0.0, 1.0, 1.0, 0.0, 1.0, DEEP);
    case.faces = faces;
    fx.block(case);
    // its keys on a shelf in front
    let mut keys = Tool::sized(Place::level(up(at, 44.0), way), size);
    keys.slab(&[(62.0, -52.0), (62.0, 52.0), (102.0, 52.0), (102.0, -52.0)], IVORY);
    for i in 1..8 {
        let v = -52.0 + 13.0 * f64::from(i);
        keys.rod((66.0, v), (101.0, v), 1.2, EBONY);
        if i % 4 != 3 {
            keys.rod((64.0, v), (84.0, v), 4.6, EBONY);
        }
    }
    fx.tool(keys);
    // and its lid, shut
    let mut lid = Tool::sized(Place::level(up(at, LID), way), size);
    // (a level page has its up to the left of its way)
    let flat: Vec<(f64, f64)> = RIM.iter().map(|&(u, v)| (u, -v)).collect();
    lid.slab(&flat, BLUE)
        .taper(
            &[(52.0, 40.0), (0.0, 43.0), (-44.0, 42.0)],
            4.0,
            2.4,
            mix(BLUE, WHITE, 0.6),
        )
        .taper(&[(50.0, 26.0), (22.0, 28.0)], 3.0, 2.0, mix(BLUE, WHITE, 0.4))
        .rod((44.0, -50.0), (44.0, 50.0), 2.2, mix(BLUE, INK, 0.35));
    fx.tool(lid);
}

// ---- HIGH STRUNG

/// A red piano string.
const STRING: V3 = [255.0, 34.0, 44.0];

/// Its strings rattle in it, and shoot out.
fn throws_strings(b: f64) -> Body {
    let k = there(b, -3.0, -0.1, 0.6) * (0.4 + 0.2 * (b + 3.0));
    let out = hop(b, -0.35, 0.35);
    Body {
        by: (4.0 * k * wave(4.0 * b), 0.0, 0.0),
        roll: 5.0 * k * wave(2.0 * b),
        squash: (1.0 - 0.14 * out, 1.0 + 0.2 * out),
        ..Body::SAME
    }
}

/// A string from the Piano to one it has tied up, with a bomb on it like a bead.
struct Strung {
    /// Where it starts, on the side of the Piano's glass, where the bomb is, and where the loop round the other one is tied.
    from: P3,
    bomb: P3,
    to: P3,
    /// How tight it is, 0 to 1.
    tight: f64,
    /// Which way the fuse leans over (1: to the right), how far, and how long it is at most: between two who stand side by side
    /// it is short and upright, or its fire would hide one of them.
    off: f64,
    lean: f64,
    fuse: f64,
}

impl Strung {
    fn of(s: &Scene, by: usize, v: usize) -> Strung {
        let (a, c) = (s.mid(by), s.mid(v));
        let (p, q) = ((a.0, a.1), (c.0, c.1));
        let (way, tight) = (angle(p, q), seg(dist(p, q), 110.0, 460.0));
        let on = |m: P3, way: f64| up(polar((m.0, m.1), way, 43.0), m.2 + 6.0);
        let (from, to) = (on(a, way), on(c, way + dmath::PI));
        let mid = between(from, to, 0.5);
        // A slack one lies on the boards before the two; and beside them, toward the middle, if one stands behind the other.
        let (side, ahead) = (dmath::sin(way), dmath::cos(way));
        let inside = ((s.geo.whole().0 + 25.0 - mid.0) / 40.0).clamp(-1.0, 1.0);
        let x = lerp(inside, -side * ahead.signum(), eo(2.0 * ahead.abs()));
        let off = (68.0 + 8.0 * side.abs()) * (1.0 - tight);
        let right = match c.0 - a.0 {
            x if x.abs() > 1.0 => x.signum(),
            _ => inside.signum(),
        };
        Strung {
            from,
            bomb: (
                mid.0 + off * x,
                mid.1 + off * ahead.abs(),
                lerp(29.0, mid.2 - 16.0, tight),
            ),
            to,
            tight,
            off: right,
            lean: 0.5 * right * (1.0 - tight) * (1.0 - ahead.abs()),
            fuse: 1.0 - 0.6 * (1.0 - tight) * ahead.abs(),
        }
    }

    /// Its points, sagging, and humming by `hum`.
    fn line(&self, hum: f64, r: f64) -> Vec<(P3, f64)> {
        let sag = 15.0 * (1.0 - self.tight);
        let half = |p: P3, q: P3, u: f64| {
            let (x, y, h) = between(p, q, u);
            let mid = 4.0 * u * (1.0 - u);
            ((x, y, (h + (hum - sag) * mid).max(r)), r)
        };
        (0..=4)
            .map(|i| half(self.from, self.bomb, f64::from(i) / 4.0))
            .chain((1..=4).map(|i| half(self.bomb, self.to, f64::from(i) / 4.0)))
            .collect()
    }
}

/// The loop of string round the glass of fighter `who`, tied on the side toward `way`, `k` of it there.
fn loop_round(fx: &mut Fx, s: &Scene, who: usize, way: f64, k: f64, col: V3) {
    let Some(((x, y, h), r)) = s.ball(who).filter(|_| k > 0.02) else {
        return;
    };
    let r = lerp(r + 30.0, r + 1.5, k);
    let round: Vec<(P3, f64)> = (0..=16)
        .map(|i| {
            let at = polar((x, y), way + dmath::TAU * f64::from(i) / 16.0, r);
            (up(at, h + 6.0), 4.6)
        })
        .collect();
    fx.pipe(&round, col, 0.12);
    let mut knot = Tool::new(Place::facing(behind(round[0].0, -5.0), 0.0));
    knot.dot((0.0, 0.0), 8.0, col);
    fx.tool(knot);
}

fn high_strung(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(tied) = p.told("strings") else { return };
    let (age, seed, top) = (b * s.beat, u64::from(p.sn), s.top(p.who));
    // broken strings stand out of it like springs, one more with every half beat, and shake
    for (i, ang) in [1.05, 2.3, 0.35, 1.7, 2.85, 1.38].into_iter().enumerate() {
        let from = -3.0 + 0.5 * i as f64;
        let k = spring(seg(b, from, from + 0.45)) * (1.0 - seg(b, -0.4, -0.15));
        if k < 0.05 {
            continue;
        }
        let (c, h) = (dmath::cos(ang), dmath::sin(ang));
        let bends = 0.16 * wave(2.0 * b + 0.3 * i as f64);
        let long = (70.0 + 16.0 * dice(p.sn, i as u64)) * k;
        let pts: Vec<(P3, f64)> = (0..=18)
            .map(|j| {
                let u = f64::from(j) / 18.0;
                // (three turns, wider toward its end)
                let off = (4.0 + 8.0 * u) * wave(3.0 * u) + 60.0 * bends * u * u;
                let far = 18.0 + long * u;
                (
                    (top.0 + far * c - off * h, top.1 + 6.0, top.2 - 14.0 + far * h + off * c),
                    3.2,
                )
            })
            .collect();
        fx.pipe(&pts, STRING, 0.12);
    }
    if b < 0.0 {
        // they shoot over to everybody
        let u = ei(seg(b, -0.35, 0.0));
        for &v in tied.who.iter().filter(|_| u > 0.0) {
            let it = Strung::of(s, p.who, v);
            let to = between(it.from, it.to, u);
            fx.pipe(
                &[(it.from, 5.5), (between(it.from, to, 0.5), 5.5), (to, 5.5)],
                STRING,
                0.12,
            );
            loop_round(fx, s, v, angle(s.foot(v), s.foot(p.who)), seg(u, 0.6, 1.0), STRING);
        }
        return;
    }
    for &v in &tied.who {
        fx.blow(behind(s.top(v), -40.0), None, RED, 0.95, age, seed + v as u64);
    }
}

/// Who is still tied to it at beat `b`, and how far away each one is; the furthest is the last.
fn still_tied(s: &Scene, it: &Stay) -> Vec<(usize, f64)> {
    let from = s.foot(it.by);
    let there = it.came.who.iter().copied().filter(|&v| s.there(v));
    let mut all: Vec<(usize, f64)> = there.map(|v| (v, dist(from, s.foot(v)))).collect();
    all.sort_by(|a, b| a.1.total_cmp(&b.1));
    all
}

/// It pulls at whoever it is tied to; and up flies the one whose string snaps.
fn on_a_string(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let out = b - it.goes;
    if let Some(snap) = it.all("snap").next().filter(|_| out >= 0.0) {
        if snap.who.first() != Some(&who) {
            return Body::SAME;
        }
        let soot = seg(out, 0.0, 0.08) * (1.0 - seg(out, 1.3, 2.0));
        let lands = hop(out, 1.0, 1.4);
        return Body {
            by: (0.0, 0.0, 130.0 * bump(seg(out, 0.0, 1.02))),
            roll: 720.0 * eo(seg(out, 0.0, 1.02)),
            squash: (1.0 + 0.3 * lands, 1.0 - 0.36 * lands),
            tint: dyed(s.color(who), SOOT, 0.85 * soot),
            ..Body::SAME
        };
    }
    if !it.came.who.contains(&who) || out >= 0.0 {
        return Body::SAME;
    }
    let way = angle(s.foot(who), s.foot(it.by));
    let tug = hop(b.rem_euclid(1.0), 0.0, 0.5) * seg(b, 0.6, 1.0);
    let (x, y) = polar((0.0, 0.0), way, 9.0 * tug);
    Body {
        by: (x, y, 0.0),
        roll: 6.0 * tug * dmath::cos(way),
        ..Body::SAME
    }
}

fn strings(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let (by, out) = (it.by, b - it.goes);
    let snap = it.all("snap").next();
    let last = snap.and_then(|t| t.who.first().copied());
    let pulse = 1.0 - seg(b.rem_euclid(1.0), 0.0, 0.6);
    if out < 0.0 {
        let all = still_tied(s, it);
        let most = all.last().map(|w| w.0);
        // the last beats before it snaps
        let creaks = if snap.is_some() { seg(out, -3.1, -0.2) } else { 0.0 };
        for &(v, _) in &all {
            let (mine, mut it) = (most == Some(v), Strung::of(s, by, v));
            if mine && snap.is_some() {
                // and there it goes, over to the one it is for
                it.bomb = between(it.bomb, it.to, 0.8 * ei(seg(out, -0.4, 0.0)));
            }
            let hum = (1.0 + 2.5 * it.tight + if mine { 5.0 * creaks } else { 0.0 }) * wave(5.0 * b);
            let r = 5.4 - 1.0 * it.tight - if mine { creaks } else { 0.0 };
            let col = mix([255.0, 92.0, 76.0], STRING, it.tight);
            fx.pipe(&it.line(hum, r), col, if mine { 0.1 + 0.3 * pulse } else { 0.1 });
            loop_round(fx, s, v, angle(s.foot(v), s.foot(by)), 1.0, col);
            let mut knot = Tool::new(Place::facing(behind(it.from, -4.0), 0.0));
            knot.dot((0.0, 0.0), 7.0, col);
            fx.tool(knot);
            // the bomb that goes off first is the one that swells, and lights up the boards under it
            let k = spring(seg(b, 0.05, 0.45));
            let size = (27.0 + if mine { 3.0 + (2.0 + 5.0 * creaks) * pulse } else { 0.0 }) * k;
            if size > 2.0 {
                if mine {
                    fx.pool((it.bomb.0, it.bomb.1), 74.0, RED, (0.35 + 0.65 * pulse) * k.min(1.0));
                }
                let rocks = 0.12 * wave(0.5 * b + 0.17 * v as f64) + it.lean;
                let left = it.fuse.min(1.0 - 0.75 * creaks);
                bomb(fx, behind(it.bomb, -6.0), size, left, b, (rocks, it.off));
            }
        }
        return;
    }
    let seed = it.id * 17;
    // the bombs that are left fizzle out
    for &v in it.came.who.iter().filter(|&&v| Some(v) != last && s.there(v)) {
        let (mut it, gone) = (Strung::of(s, by, v), seg(out, 0.0, 0.35));
        if gone < 1.0 {
            it.to = between(it.to, it.from, eo(gone));
            fx.pipe(&it.line(0.0, 5.0), STRING, 0.12);
            bomb(fx, it.bomb, 27.0 * (1.0 - gone), 0.0, b, (2.0 * gone, 1.0));
        }
        cloud(fx, it.bomb, 36.0, 5, SMOKE, seg(out, 0.1, 1.1), seed + v as u32);
    }
    let (Some(snap), Some(v)) = (snap, last) else { return };
    let &[from_sq, to_sq] = snap.sq.as_slice() else { return };
    let (a, c) = (s.at(from_sq), s.at(to_sq));
    // TWANG: its two ends whip back
    if let Some(u) = after(out, 0.0, 0.5) {
        for (root, tip) in [(up(a, MID), up(c, MID)), (up(c, MID), up(a, MID))] {
            let long = 0.5 * (1.0 - eo(u));
            let pts: Vec<(P3, f64)> = (0..=8)
                .map(|i| {
                    let w = f64::from(i) / 8.0;
                    let p = between(root, tip, long * w);
                    let whips = 60.0 * w * (1.0 - u);
                    let (x, h) = (0.4 * wave(1.3 * w + 3.0 * u), wave(1.3 * w + 3.0 * u + 0.25));
                    (moved(p, (whips * x, 0.0, whips * h)), 5.0 * (1.0 - ei(u)))
                })
                .collect();
            fx.pipe(&pts, STRING, 0.12);
        }
    }
    // BOOM
    let at = if s.there(v) { s.foot(v) } else { c };
    let at = if out < 0.2 { at } else { c };
    explosion(fx, up(at, 50.0), 150.0, out * s.beat, seed);
    keys_fly(fx, up(at, 60.0), out, 7, seed + 3);
    cloud(fx, up(at, 90.0), 130.0, 10, SOOT, seg(out, 0.2, 2.0), seed + 4);
}
