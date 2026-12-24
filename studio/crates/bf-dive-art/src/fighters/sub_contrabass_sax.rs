//! Sub-Contrabass Sax, the biggest and slowest: a horn that falls over like a tree, a giant sax in five parts, a snail with the
//! post, and 164 years on one beat.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => topple(fx, s, p, b),
        Slot::Lv2 => plan_is_drawn(fx, s, p, b),
        Slot::Lv3 => hoop(fx, s, p, b),
        Slot::Low => years_go_by(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "plan" => assembly(fx, s, it, b),
        "snail" => snail_mail(fx, s, it, b),
        "old" => old_one(fx, s, it, b),
        _ => {}
    }
}

fn body(_: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => felled(p, b, who),
        Slot::Lv2 if who == p.who => heavy(b),
        Slot::Lv2 => Body::SAME,
        Slot::Lv3 => run_over(p, b, who),
        Slot::Low => ages(p, b, who),
    }
}

fn held(_: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "plan" => under_a_part(it, b, who),
        "snail" => sends(it, b, who),
        "old" => shaky(it, b, who),
        _ => Body::SAME,
    }
}

/// Its horn, and the light on it.
const BLACK: V3 = [50.0, 44.0, 68.0];
const SHEEN: V3 = [128.0, 122.0, 164.0];
/// The inside of a bell.
const INSIDE: V3 = [122.0, 70.0, 26.0];

/// It takes every beat like a step of its own: so heavy is it.
fn heavy(b: f64) -> Body {
    let beats = [-3.0, -2.0, -1.0, 0.0];
    let k: f64 = beats.map(|at| hop(b, at - 0.05, at + 0.4)).into_iter().sum();
    Body {
        squash: (1.0 + 0.1 * k, 1.0 - 0.12 * k),
        ..Body::SAME
    }
}

// ---- Topple

/// When the horn has grown, and when it begins to fall.
const GROWN: f64 = -2.0;
const TIPS: f64 = -0.85;
/// When its ball sets off for the other end, and is there.
const UP: (f64, f64) = (0.5, 0.95);

/// Where it stands, and where its top comes down: three squares on.
fn lies(s: &Scene, p: &Played) -> Option<((f64, f64), (f64, f64))> {
    let t = p.told("fall")?;
    let (from, dir) = (s.at(*t.sq.first()?), Dir(t.n as u8));
    let to = (
        from.0 + 300.0 * f64::from(dir.dc()),
        from.1 + 300.0 * f64::from(dir.dr()),
    );
    Some((from, to))
}

/// How steep the horn stands, degrees: 90 upright, 0 flat on the boards.
fn steep(b: f64) -> f64 {
    let sways = 90.0 + 5.0 * wave(0.5 * (b - GROWN)) * seg(b, GROWN, GROWN + 0.3);
    let back = 90.0 + 13.0 * eo(seg(b, -1.3, TIPS));
    let stands = lerp(sways, back, seg(b, -1.35, -1.1));
    let u = seg(b, TIPS, 0.0);
    stands * (1.0 - u * u * u.sqrt()) + 8.0 * hop(b, 0.0, 0.2) + 3.0 * hop(b, 0.2, 0.34)
}

fn topple(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((from, to)) = lies(s, p) else { return };
    let (way, far, age) = (angle(from, to), dist(from, to), b * s.beat);
    for step in &p.steps {
        // one heavy step
        let at = s.at(step.1);
        fx.dust(at, 74.0, seg(b, step.0.1, step.0.1 + 0.8), p.sn.into());
        fx.shock(at, 100.0, seg(b, step.0.1, step.0.1 + 0.5), GOLD);
    }
    // its long shadow over three squares
    let grown = eo(seg(b, -2.8, GROWN));
    let dark = grown * (1.0 - seg(b, 0.4, 0.8));
    if dark > 0.0 {
        let end = polar(from, way, (far + 40.0) * grown);
        let side = way + 0.5 * dmath::PI;
        let neck = polar(from, way, far * grown * 0.72);
        let shape = [
            polar(from, side, 20.0),
            polar(neck, side, 30.0),
            polar(end, side, 62.0),
            polar(end, side, -62.0),
            polar(neck, side, -30.0),
            polar(from, side, -20.0),
        ];
        fx.floor().poly(&shape, [18.0, 6.0, 36.0], 0.6 * dark);
        let soon = 0.25 + 0.5 * seg(b, TIPS, 0.0);
        for &q in p.told("fall").into_iter().flat_map(|t| t.sq.iter().skip(1)) {
            fx.square(q, GOLD, soon * dark);
        }
    }
    // the horn itself: tall as a house, as far as there is room; and at the end its ball takes it in from its other end
    let (x, y, h) = s.mid(p.who);
    let left = 1.0 - seg(b, UP.0, UP.1);
    if b > -2.8 && left > 0.0 {
        let deg = steep(b);
        let room = (headroom(s, up(from, 0.0)) - MID - 14.0).clamp(150.0, far);
        let tall = lerp(room, far + 36.0, 1.0 - seg(deg, 0.0, 60.0)) * spring(seg(b, -2.8, GROWN));
        let slips = 1.0 - ei(1.0 - left);
        let long = if b > UP.0 {
            (dist((x, y), to) + 36.0) * slips
        } else {
            tall
        };
        let a = deg * dmath::PI / 180.0;
        let (cos, sin) = (dmath::cos(a), dmath::sin(a));
        let dir = (cos * dmath::cos(way), cos * dmath::sin(way), sin);
        // (it lies on whoever is under it)
        horn(fx, Place::axis((x, y - 4.0, h - 4.0 * (1.0 - sin)), dir), long);
        if (TIPS..0.0).contains(&b) {
            let tip = moved((x, y, h), (0.8 * long * dir.0, 0.8 * long * dir.1, 0.8 * long * dir.2));
            fx.streaks(tip, way, 120.0, 40.0, WHITE, 0.8 * seg(b, -0.4, -0.05));
        }
    }
    if b < 0.0 {
        return;
    }
    for i in 0..3u32 {
        let at = along(from, to, (f64::from(i) + 1.0) / 3.0);
        let seed = p.sn * 9 + i;
        if !fx.over_boards(at) {
            continue;
        }
        fx.shock(at, 118.0, seg(age, 0.02 * f64::from(i), 0.42), GOLD);
        for side in [-1.0, 1.0] {
            let puff = polar(at, way + 0.5 * dmath::PI * side, 46.0);
            cloud(
                fx,
                up(puff, 12.0),
                52.0,
                3,
                SMOKE,
                seg(b, 0.0, 0.95),
                seed * 2 + side as u32,
            );
        }
        fx.chips(up(at, 14.0), None, age, 0.7, 5, 330.0, WOOD, seed.into());
    }
    fx.flash(up(along(from, to, 0.66), 60.0), GOLD, 1.8, 220.0, age);
    for (i, foe) in p.told("fall").into_iter().flat_map(|t| t.who.iter()).enumerate() {
        if s.there(*foe) {
            let (x, y) = s.foot(*foe);
            fx.blow(
                (x, y + 30.0, 46.0),
                None,
                GOLD,
                1.35,
                age,
                u64::from(p.sn) * 3 + i as u64,
            );
        }
    }
    if let Some(u) = after(b, UP.1 - 0.05, 0.6) {
        let at = s.foot(p.who);
        fx.dust(at, 64.0, u, u64::from(p.sn) * 5);
        fx.shock(at, 90.0, seg(u, 0.0, 0.7), GOLD);
    }
}

/// Its horn, black and gold, `long` from its neck in the middle of `place` to its bell on the right.
fn horn(fx: &mut Fx, place: Place, long: f64) {
    if long < 24.0 {
        return;
    }
    let k = (long / 240.0).clamp(0.4, 1.0);
    let mut t = Tool::new(place);
    let bell = [
        (long - 92.0 * k, 22.0 * k),
        (long - 40.0 * k, 34.0 * k),
        (long - 2.0, 68.0 * k),
        (long + 4.0 * k, 0.0),
        (long - 2.0, -68.0 * k),
        (long - 40.0 * k, -34.0 * k),
        (long - 92.0 * k, -22.0 * k),
    ];
    t.slab(&bell, GOLD)
        .metal()
        .oval((long, 0.0), 14.0 * k, 60.0 * k, INSIDE)
        .taper(&[(8.0, 0.0), (long - 78.0 * k, 0.0)], 15.0 * k, 25.0 * k, BLACK)
        .taper(&[(26.0, 7.0 * k), (long - 90.0 * k, 13.0 * k)], 2.6 * k, 4.4 * k, SHEEN);
    // the tube goes back once and comes again
    t.taper(
        &[
            (0.36 * long, 24.0 * k),
            (0.34 * long, 38.0 * k),
            (0.44 * long, 40.0 * k),
            (0.66 * long, 40.0 * k),
            (0.7 * long, 28.0 * k),
        ],
        7.5 * k,
        7.5 * k,
        BRASS,
    )
    .metal();
    for u in [0.16, 0.46, 0.8] {
        let x = u * (long - 80.0 * k) + 8.0;
        let r = lerp(17.0, 27.0, u) * k;
        t.rod((x, -r), (x, r), 4.6 * k, GOLD).metal();
    }
    for u in [0.28, 0.5, 0.72] {
        t.dot((u * (long - 70.0 * k) + 8.0, -5.0 * k), 11.5 * k, GOLD).metal();
    }
    fx.tool(t);
}

/// Who falls, and whom it falls on.
fn felled(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        let steps: f64 = p.steps.iter().map(|step| hop(b, step.0.1 - 0.03, step.0.1 + 0.4)).sum();
        // it strains under it, and gets up at the other end
        let strains = there(b, -2.7, 0.3, 0.3) * (0.07 + 0.03 * wave(4.0 * b));
        let lands = hop(b, UP.1 - 0.03, UP.1 + 0.4);
        let k = 0.2 * steps + strains + 0.18 * lands;
        return Body {
            squash: (1.0 + 0.8 * k, 1.0 - k),
            ..Body::SAME
        };
    }
    if !p.told("fall").is_some_and(|t| t.who.contains(&who)) {
        return Body::SAME;
    }
    // flat as a pancake, until the horn is off it
    let flat = seg(b, -0.02, 0.02) * (1.0 - seg(b, UP.0 + 0.1, UP.0 + 0.25));
    let out = hop(b, UP.0 + 0.15, UP.0 + 0.7);
    let late = (b - UP.0 - 0.7).max(0.0);
    let wobble = 0.12 * dmath::exp(-3.0 * late) * wave(2.0 * late) * seg(late, 0.0, 0.05);
    Body {
        by: (0.0, 0.0, 44.0 * out - 14.0 * flat),
        squash: (
            1.0 + 0.5 * flat - 0.12 * out + wobble,
            1.0 - 0.62 * flat + 0.16 * out - wobble,
        ),
        ..Body::SAME
    }
}

// ---- ASSEMBLY REQUIRED

/// The blue of the plan.
const BLUE: V3 = [26.0, 84.0, 214.0];
/// How many parts it has.
const PARTS: usize = 5;
/// The middle of each part, on the page of the whole sax (its bow at the bottom, its bell on the right).
const MIDDLE: [(f64, f64); PARTS] = [(2.0, -100.0), (-48.0, 4.0), (72.0, -14.0), (-40.0, 0.0), (-92.0, 104.0)];
/// The bow at the bottom, its body, and its neck, as lines through their middles.
const BOW: [(f64, f64); 6] = [
    (-48.0, -62.0),
    (-45.0, -94.0),
    (-20.0, -118.0),
    (18.0, -120.0),
    (46.0, -100.0),
    (54.0, -66.0),
];
const TUBE: [(f64, f64); 2] = [(-48.0, -62.0), (-48.0, 76.0)];
const NECK: [(f64, f64); 4] = [(-48.0, 78.0), (-52.0, 112.0), (-84.0, 128.0), (-118.0, 114.0)];
/// The outline of its bell.
const BELL: [(f64, f64); 6] = [
    (26.0, -66.0),
    (82.0, -66.0),
    (94.0, -14.0),
    (134.0, 42.0),
    (10.0, 42.0),
    (24.0, -14.0),
];

/// Part `i` of the giant sax, drawn on `t`.
fn part_of(t: &mut Tool, i: usize) {
    match i {
        0 => t
            .taper(&BOW, 26.0, 29.0, BLACK)
            .taper(&[(-34.0, -96.0), (-14.0, -108.0), (14.0, -109.0)], 3.4, 4.0, SHEEN)
            .rod((-74.0, -64.0), (-22.0, -64.0), 6.0, GOLD)
            .metal()
            .rod((26.0, -68.0), (83.0, -68.0), 6.0, GOLD)
            .metal(),
        1 => t
            .taper(&TUBE, 25.0, 17.0, BLACK)
            .taper(&[(-61.0, -50.0), (-57.0, 66.0)], 3.6, 2.8, SHEEN)
            .rod((-66.0, 72.0), (-30.0, 72.0), 6.0, GOLD)
            .metal(),
        2 => t
            .slab(&BELL, GOLD)
            .metal()
            .oval((72.0, 42.0), 62.0, 17.0, GOLD)
            .metal()
            .oval((72.0, 42.0), 51.0, 11.0, INSIDE),
        3 => t
            .rod((-14.0, -58.0), (-14.0, 66.0), 5.0, GOLD)
            .metal()
            .rod((-48.0, -36.0), (-14.0, -36.0), 4.0, GOLD)
            .rod((-48.0, 4.0), (-14.0, 4.0), 4.0, GOLD)
            .rod((-48.0, 42.0), (-14.0, 42.0), 4.0, GOLD)
            .dot((-48.0, -36.0), 16.0, GOLD)
            .metal()
            .dot((-48.0, 4.0), 14.5, GOLD)
            .metal()
            .dot((-48.0, 42.0), 13.0, GOLD)
            .metal(),
        _ => t
            .taper(&NECK, 12.0, 9.0, GOLD)
            .metal()
            .taper(&[(-114.0, 116.0), (-144.0, 100.0)], 11.0, 7.0, BLACK),
    };
}

/// Sets part `i` down with its middle at `at`: its page stands up by `tilt` (0: flat on the boards) and leans by `lean`.
fn set(fx: &mut Fx, i: usize, at: P3, tilt: f64, lean: f64, size: f64) {
    if size < 0.05 {
        return;
    }
    let page = page_at(at, tilt, lean);
    let (cx, cy) = MIDDLE[i];
    let mut t = Tool::sized(page.moved(page.point((-size * cx, -size * cy))), size);
    part_of(&mut t, i);
    fx.tool(t);
}

fn page_at(at: P3, tilt: f64, lean: f64) -> Place {
    let (ct, st) = (dmath::cos(tilt), dmath::sin(tilt));
    let (cl, sl) = (dmath::cos(lean), dmath::sin(lean));
    Place {
        at,
        x: (cl, -sl * ct, sl * st),
        y: (-sl, -cl * ct, cl * st),
    }
}

/// The plan on its nine squares, `k` of it there: blue paper with white lines. `lines` is how much of each part's outline is
/// drawn.
fn blueprint(fx: &mut Fx, s: &Scene, sq: &[Sq], lines: [f64; PARTS], k: f64) {
    let Some(&mid) = sq.first() else { return };
    if k <= 0.0 {
        return;
    }
    let (mx, my) = s.at(mid);
    let mut pen = fx.floor();
    for &q in &sq[1..] {
        let (x, y) = s.at(q);
        let r = 50.0 * k;
        pen.rect(x - r, y - r, 2.0 * r, 2.0 * r, BLUE, 0.86 * k);
        for i in [-1.0, 0.0, 1.0] {
            let o = 33.0 * i * k;
            pen.line((x + o, y - r), (x + o, y + r), 1.6, [130.0, 180.0, 255.0], 0.42 * k);
            pen.line((x - r, y + o), (x + r, y + o), 1.6, [130.0, 180.0, 255.0], 0.42 * k);
        }
        pen.rect(x - r, y - r, 2.0 * r, 5.0, WHITE, 0.5 * k);
        pen.rect(x - r, y - r, 5.0, 2.0 * r, WHITE, 0.5 * k);
        pen.rect(x + r - 5.0, y - r, 5.0, 2.0 * r, WHITE, 0.5 * k);
        pen.rect(x - r, y + r - 5.0, 2.0 * r, 5.0, WHITE, 0.5 * k);
    }
    let on = |p: (f64, f64)| (mx + p.0, my - p.1);
    // every outline first in white and then, a bit thinner, in blue
    for (edge, col) in [(5.0, WHITE), (0.0, [48.0, 112.0, 236.0])] {
        let mut tube = |pts: &[(f64, f64)], r0: f64, r1: f64, k: f64| {
            let n = pts.len() - 1;
            for (i, w) in pts.windows(2).enumerate() {
                let u = (k * n as f64 - i as f64).clamp(0.0, 1.0);
                if u > 0.0 {
                    let r = lerp(r0, r1, (i as f64 + 0.5) / n as f64) + edge;
                    pen.line(on(w[0]), on(along(w[0], w[1], u)), 2.0 * r, col, k);
                }
            }
        };
        tube(&BOW, 25.0, 28.0, lines[0]);
        tube(&TUBE, 24.0, 16.0, lines[1]);
        tube(&NECK, 11.0, 9.0, lines[4]);
        tube(&[(-114.0, 116.0), (-142.0, 101.0)], 10.0, 7.0, lines[4]);
        for (y, r) in [(-36.0, 15.0), (4.0, 13.0), (42.0, 11.0)] {
            pen.disc(on((-48.0, y)), (r + edge) * eo(lines[3]), col, lines[3]);
        }
        if lines[2] > 0.0 {
            let c = MIDDLE[2];
            let wide = 1.0 + edge / 46.0;
            let bell = BELL.map(|q| on((c.0 + wide * (q.0 - c.0), c.1 + wide * (q.1 - c.1))));
            pen.poly(&bell, col, lines[2]);
        }
    }
}

/// White lines draw the plan on blue squares, and the first part is on its way.
fn plan_is_drawn(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(plan) = p.told("plan") else { return };
    if b >= 0.0 {
        return;
    }
    let mut lines = [0.0; PARTS];
    for (i, k) in lines.iter_mut().enumerate() {
        *k = seg(b, -3.0 + 0.45 * i as f64, -2.4 + 0.45 * i as f64);
    }
    blueprint(fx, s, &plan.sq, lines, eo(seg(b, -3.9, -3.1)));
    let on = plan.who.first().filter(|v| s.there(**v)).map(|v| s.foot(*v));
    let mid = s.at(plan.sq[0]);
    comes_down(fx, s, 0, mid, on, b);
}

/// How long a part falls, and how long it takes to hop from a head to its place on the plan.
const DROPS: f64 = 0.45;
const HOPS: f64 = 0.35;

/// Part `i` of the sax on the plan round `mid`, `b` beats after it has come down, on the head of who stands at `on`.
fn comes_down(fx: &mut Fx, s: &Scene, i: usize, mid: (f64, f64), on: Option<(f64, f64)>, b: f64) {
    let home = (mid.0 + MIDDLE[i].0, mid.1 - MIDDLE[i].1, 10.0);
    let first = on.map_or(home, |(x, y)| (x, y + 6.0, 2.0 * MID + 16.0));
    if b < -DROPS {
        return;
    }
    if b < 0.0 {
        let u = seg(b, -DROPS, 0.0);
        let high = 620.0 * (1.0 - u * u);
        set(fx, i, (first.0, first.1, first.2 + high), 0.75, 0.5 * (1.0 - u), 1.0);
        fx.floor()
            .ellipse((first.0, first.1), 60.0 * u, 44.0 * u, [10.0, 10.0, 60.0], 0.5 * u);
        return;
    }
    let lands = if on.is_some() { HOPS } else { 0.0 };
    let u = seg(b, 0.0, lands.max(0.01));
    let fly = Throw::new(first, home, 62.0);
    let bounce = 12.0 * hop(b, lands, lands + 0.2);
    let at = if u < 1.0 {
        fly.at(u)
    } else {
        up((home.0, home.1), home.2 + bounce)
    };
    set(fx, i, at, 0.75 * (1.0 - u), 0.35 * bump(u), 1.0);
    // clang
    let (age, seed) = (b * s.beat, 31 * i as u64);
    if on.is_some() {
        fx.blow((first.0, first.1 + 16.0, first.2 - 6.0), None, GOLD, 1.0, age, seed);
    }
    let down = (b - lands) * s.beat;
    let foot = (home.0, home.1);
    fx.star(up(foot, 26.0), 44.0, GOLD, down, seed + 1);
    fx.shock(foot, 110.0, seg(down, 0.0, 0.35), WHITE);
    fx.dust(foot, 62.0, seg(b, lands, lands + 0.7), seed + 2);
    fx.sparks(up(foot, 20.0), GOLD, 7, down, seed + 3);
}

/// What lies on the plan already, and in the end the whole sax: up, one note, and down.
fn assembly(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&mid) = it.came.sq.first() else { return };
    let mid = s.at(mid);
    let falls = it.all("falls").next();
    let last = it.all("part").find(|t| t.n as usize == PARTS).map(|t| t.b);
    let gone = falls.map_or(b - it.goes, |t| b - t.b);
    blueprint(fx, s, &it.came.sq, [1.0; PARTS], 1.0 - seg(gone, 0.3, 1.1));
    let stands = last.map_or(-1.0, |at| b - at);
    if falls.is_none() || stands < 0.12 {
        let left = 1.0 - seg(gone, 0.0, 0.4);
        for (i, (x, y)) in MIDDLE.into_iter().enumerate() {
            let (when, on) = match i {
                0 => (it.came.b, it.came.who.first()),
                _ => match it.all("part").find(|t| t.n as usize == i + 1) {
                    Some(t) => (t.b, t.who.first()),
                    None => continue,
                },
            };
            // (where whoever got it on the head stood then)
            let on = on.map(|&v| s.foot(v)).filter(|_| b - when < HOPS);
            if left >= 1.0 {
                comes_down(fx, s, i, mid, on, b - when);
            } else {
                set(fx, i, (mid.0 + x, mid.1 - y, 10.0), 0.0, 0.0, left);
            }
        }
        if stands < 0.0 {
            return;
        }
    }
    one_screw(fx, mid, stands, gone);
    let Some(falls) = falls else { return };
    if stands < 0.12 {
        return;
    }
    // it stands on its bow, tall as a house, and wobbles more and more
    let rise = spring(seg(stands, 0.12, 0.45));
    let tilt = 1.15 * rise;
    let wobbles = seg(stands, 0.4, falls.b - last.unwrap_or(0.0));
    let lean = 0.24 * wobbles * wave(2.2 * (stands - 0.4));
    let blows = hop(stands, 0.42, 0.8);
    // (as tall as there is room for, and further to the front where there is little)
    const TALL: f64 = 400.0;
    let room = headroom(s, up((mid.0, mid.1 + 62.0), 0.0));
    let front = (TALL - room).clamp(0.0, 70.0);
    let foot = (mid.0, mid.1 + lerp(150.0, 62.0 + front, rise.min(1.0)), 4.0);
    let fits = ((room + front) / TALL).clamp(0.8, 1.0);
    let size = lerp(1.0, fits, rise.min(1.0)) * (1.0 + 0.1 * blows);
    let page = page_at(foot, tilt, lean);
    // (its bow is 148 down the page)
    let place = |i: usize| page.point((size * MIDDLE[i].0, size * (MIDDLE[i].1 + 148.0)));
    if gone < 0.0 {
        for i in 0..PARTS {
            set(fx, i, place(i), tilt, lean, size);
        }
        let mouth = page.point((size * 72.0, size * 200.0));
        one_note(fx, s, mouth, mid, stands - 0.42, it.id);
        return;
    }
    // and there it all lies again, on everybody round it
    let age = gone * s.beat;
    for i in 0..PARTS {
        let d = |n: u64| dice(it.id * 11 + i as u32, n);
        let way = dmath::TAU * (i as f64 + 0.6 * d(0)) / PARTS as f64;
        let to = polar(mid, way, 118.0 + 40.0 * d(1));
        let lands = 0.42 + 0.12 * d(2);
        let u = seg(gone, 0.0, lands);
        let fly = Throw::new(place(i), up(to, 14.0), 60.0);
        let hopped = 26.0 * hop(gone, lands, lands + 0.28);
        let mut at = fly.at(u);
        at.2 += hopped;
        let left = 1.0 - ei(seg(gone, 1.2, 1.6));
        let turn = (if i % 2 == 0 { 2.4 } else { -2.8 }) * u;
        set(fx, i, at, tilt * (1.0 - u), lean + turn, left);
        fx.dust(to, 70.0, seg(gone, lands, lands + 0.8), u64::from(it.id) + i as u64);
        fx.shock(to, 80.0, seg(gone, lands, lands + 0.5), GOLD);
    }
    fx.shock(mid, 260.0, seg(age, 0.0, 0.5), GOLD);
    fx.dust(mid, 140.0, seg(gone, 0.0, 1.2), u64::from(it.id) * 5);
    fx.chips(up(mid, 90.0), None, age, 0.8, 12, 420.0, GOLD, u64::from(it.id) * 7);
    for (i, &foe) in falls.who.iter().enumerate() {
        if s.there(foe) {
            let (x, y, h) = s.mid(foe);
            fx.blow(
                (x, y + 24.0, h + 14.0),
                None,
                GOLD,
                1.15,
                age,
                u64::from(it.id) + i as u64,
            );
        }
    }
}

/// Its one note, `b` beats after it has begun to blow: out of its bell at `at`, and over the boards round `mid`.
fn one_note(fx: &mut Fx, s: &Scene, at: P3, mid: (f64, f64), b: f64, seed: u32) {
    if b < 0.0 {
        return;
    }
    let age = b * s.beat;
    for i in 0..3 {
        let u = seg(b, 0.13 * f64::from(i), 0.13 * f64::from(i) + 0.5);
        if u > 0.0 && u < 1.0 {
            fx.ring3(at, 30.0 + 150.0 * u, 15.0 * (1.0 - u) + 3.0, GOLD, 1.0 - u);
        }
        fx.shock(mid, 250.0, u, GOLD);
    }
    fx.star(at, 60.0, GOLD, age, seed.into());
    let out = eo(seg(b, 0.0, 0.45));
    let note = (at.0 + 64.0 * out, at.1 + 96.0 * out, at.2 + 16.0 - 40.0 * out);
    fx.note(note, 84.0 * spring(seg(b, 0.0, 0.3)), GOLD, 0.2 * wave(2.0 * b));
    fx.lit(at, GOLD, 2.0 * (1.0 - seg(b, 0.1, 0.6)), 240.0);
}

/// One little screw is left over. `b` beats ago the last part came down, and `gone` beats ago it all fell apart.
fn one_screw(fx: &mut Fx, mid: (f64, f64), b: f64, gone: f64) {
    let left = 1.0 - seg(gone, 1.7, 1.95);
    let high =
        90.0 * hop(b, 0.05, 0.4) + 26.0 * hop(b, 0.4, 0.62) + 120.0 * hop(gone, 0.0, 0.5) + 40.0 * hop(gone, 0.5, 0.8);
    let turn = 9.0 * seg(b, 0.05, 0.62) + 12.0 * seg(gone, 0.0, 0.8);
    let at = (mid.0 + 118.0, mid.1 + 112.0, 16.0 + high);
    let mut t = Tool::sized(Place::facing(at, 0.6 + turn), 1.25 * left);
    t.slab(
        &[(-6.0, -5.0), (24.0, -4.0), (31.0, 0.0), (24.0, 4.0), (-6.0, 5.0)],
        [214.0, 220.0, 236.0],
    )
    .metal()
    .rod((3.0, -6.0), (6.0, 6.0), 1.6, [96.0, 100.0, 130.0])
    .rod((11.0, -6.0), (14.0, 6.0), 1.6, [96.0, 100.0, 130.0])
    .rod((19.0, -5.0), (21.0, 5.0), 1.4, [96.0, 100.0, 130.0])
    .slab(&[(-18.0, -14.0), (-6.0, -14.0), (-6.0, 14.0), (-18.0, 14.0)], GOLD)
    .metal();
    fx.tool(t);
    if let Some(u) = after(gone, 0.85, 0.5) {
        fx.star(up((at.0, at.1), 34.0), 30.0 * bump(u), WHITE, 0.1, 3);
    }
}

/// Whoever gets a part on the head, and whoever the whole sax falls on.
fn under_a_part(it: &Stay, b: f64, who: usize) -> Body {
    let mut k = 0.0;
    if it.came.who.first() == Some(&who) {
        k += hop(b, it.came.b - 0.02, it.came.b + 0.5);
    }
    for t in it.all("part").filter(|t| t.who.first() == Some(&who)) {
        k += hop(b, t.b - 0.02, t.b + 0.5);
    }
    for t in it.all("falls").filter(|t| t.who.contains(&who)) {
        k += 1.2 * hop(b, t.b - 0.02, t.b + 0.7);
    }
    Body {
        squash: (1.0 + 0.3 * k, 1.0 - 0.42 * k),
        ..Body::SAME
    }
}

// ---- SNAIL MAIL

/// Where the hoop is on its way from `a` to `z` at beat `b`, 0 to 1 and beyond: it rolls on with a push on every beat.
fn rolled(b: f64) -> f64 {
    const PUSH: [(f64, f64, f64); 4] = [
        (-3.0, -2.3, 0.26),
        (-2.0, -1.3, 0.28),
        (-1.0, 0.0, 0.46),
        (0.0, 0.75, 0.5),
    ];
    PUSH.iter()
        .map(|&(a, z, far)| {
            far * if a == -1.0 {
                ei(seg(b, a, z)).sqrt()
            } else {
                eo(seg(b, a, z))
            }
        })
        .sum()
}

/// Its slow black ring rolls out of its bell, right over the enemy, on for a bit, and falls over.
fn hoop(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(&foe) = p.foe().as_ref() else { return };
    const R: f64 = 62.0;
    // (it leaves its bell while the ball still walks)
    let (a, z) = (s.foot(p.who), s.foot(foe));
    let way = angle(a, z);
    let far = rolled(b);
    let at = along(a, z, far);
    let size = spring(seg(b, -3.7, -3.0)) * (1.0 - seg(b, 0.85, 1.1));
    if b < -3.7 || size <= 0.0 {
        return;
    }
    // up over whoever is in its way
    let over = 58.0 * bump(seg(far, 0.8, 1.3));
    let falls = ei(seg(b, 0.55, 0.85));
    let turn = far * dist(a, z) / R * if dmath::cos(way) < 0.0 { -1.0 } else { 1.0 };
    let page = Place::facing(
        (at.0, at.1 + 8.0, (R * size + 10.0 + over) * (1.0 - 0.85 * falls)),
        turn,
    );
    let thin = 1.0 - 0.75 * falls;
    let round = |r: f64| -> Vec<(f64, f64)> {
        (0..=24)
            .map(|i| {
                let (x, y) = polar((0.0, 0.0), dmath::TAU * f64::from(i) / 24.0, r);
                (x, y * thin)
            })
            .collect()
    };
    let mut t = Tool::sized(page, size);
    t.taper(&round(R), 14.0, 14.0, BLACK);
    t.taper(&round(R - 1.0), 4.0, 4.0, GOLD).metal();
    for i in 0..4 {
        let c = polar((0.0, 0.0), dmath::TAU * f64::from(i) / 4.0, R);
        t.dot((c.0, c.1 * thin), 10.0, GOLD).metal();
    }
    fx.tool(t);
    fx.floor().ellipse(at, 54.0 * size, 18.0 * size, INK, 0.5);
    for (i, at) in [-3.0, -2.0, -1.0].into_iter().enumerate() {
        let on = along(a, z, rolled(at));
        fx.shock(on, 74.0, seg(b, at, at + 0.6), GOLD);
        fx.dust(on, 50.0, seg(b, at, at + 0.8), i as u64);
    }
    if b >= 0.0 && s.there(foe) {
        let age = b * s.beat;
        fx.blow((z.0, z.1 + 30.0, 40.0), Some(way), GOLD, 1.3, age, p.sn.into());
        fx.shock(z, 130.0, seg(age, 0.0, 0.42), GOLD);
        fx.dust(z, 70.0, seg(b, 0.0, 0.9), 9);
    }
}

fn run_over(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        let k = hop(b, -3.7, -3.0) + 0.5 * hop(b, -3.0, -2.5);
        return Body {
            squash: (1.0 - 0.1 * k, 1.0 + 0.12 * k),
            ..Body::SAME
        };
    }
    if p.foe() != Some(who) {
        return Body::SAME;
    }
    let flat = seg(b, -0.12, 0.0) * (1.0 - spring(seg(b, 0.22, 0.9)));
    Body {
        by: (0.0, 0.0, -10.0 * flat),
        squash: (1.0 + 0.42 * flat, 1.0 - 0.52 * flat),
        ..Body::SAME
    }
}

/// When the snail plops down beside the enemy.
const PLOPS: f64 = 0.55;
/// How long it takes over a square.
const CREEPS: f64 = 0.7;

/// Where the snail is at beat `b`, and which way it looks: right 1, left -1.
fn snail_at(s: &Scene, it: &Stay, b: f64) -> ((f64, f64), f64) {
    let mut at = it.came.sq.first().map_or((0.0, 0.0), |&q| s.at(q));
    let foe = it.came.who.first().map_or(at, |&v| s.foot(v));
    let mut face = if foe.0 < at.0 { -1.0 } else { 1.0 };
    if let Some(to) = it.all("load").next().filter(|t| b >= t.b).and_then(|t| t.sq.get(2)) {
        face = if s.at(*to).0 < at.0 { -1.0 } else { 1.0 };
    }
    for t in it.all("creeps").filter(|t| b >= t.b) {
        let (a, z) = (s.at(t.sq[0]), s.at(t.sq[1]));
        // (it pushes itself along twice)
        let u = seg(b, t.b, t.b + CREEPS);
        at = along(a, z, 0.5 * eo(seg(u, 0.0, 0.45)) + 0.5 * eo(seg(u, 0.5, 1.0)));
        if (z.0 - a.0).abs() > 1.0 {
            face = if z.0 < a.0 { -1.0 } else { 1.0 };
        }
    }
    (at, face)
}

fn snail_mail(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let (mut at, face) = snail_at(s, it, b);
    if let Some(f) = s.nearest(at, 66.0, |_| false) {
        // (it makes room for a ball)
        at.1 += 40.0 * (1.0 - seg(dist(s.foot(f), at), 30.0, 66.0));
    }
    let load = it.all("load").next();
    let brings = it.all("brings").next();
    let done = brings.map_or(b - it.goes, |t| b - t.b);
    if b < 0.2 {
        return;
    }
    // the address, and the way there
    if let Some((t, &to)) = load.and_then(|t| Some((t, t.sq.get(2)?))) {
        let k = seg(b, t.b, t.b + 0.3) * (1.0 - seg(done, 0.0, 0.3));
        let z = s.at(to);
        let beat = 1.0 - 0.16 * b.rem_euclid(1.0);
        if k > 0.0 {
            let n = (dist(at, z) / 30.0) as u32;
            for i in 1..n {
                fx.floor()
                    .disc(along(at, z, f64::from(i) / f64::from(n)), 6.0, WHITE, 0.75 * k);
            }
            for (r, col) in [(47.0, INK), (43.0, RED), (32.0, WHITE), (21.0, RED), (10.0, WHITE)] {
                fx.floor().disc(z, r * beat * k, col, 1.0);
            }
        }
    }
    // its trail shines
    for t in it.all("creeps").filter(|t| b >= t.b) {
        let (a, z) = (s.at(t.sq[0]), s.at(t.sq[1]));
        let k = (1.0 - seg(b, t.b + 1.0, t.b + 6.0)) * (1.0 - seg(done, 0.8, 1.6));
        let end = along(a, z, seg(b, t.b, t.b + CREEPS));
        fx.floor().line(
            (a.0, a.1 + 12.0),
            (end.0, end.1 + 12.0),
            20.0,
            [196.0, 244.0, 150.0],
            0.5 * k,
        );
    }
    let falls = ei(seg(b, 0.2, PLOPS));
    let high = 330.0 * (1.0 - falls);
    let plop = hop(b, PLOPS - 0.02, PLOPS + 0.45);
    let creep: f64 = it
        .all("creeps")
        .map(|t| hop(b, t.b, t.b + 0.5 * CREEPS) + hop(b, t.b + 0.5 * CREEPS, t.b + CREEPS))
        .sum();
    let gets = load.map_or(0.0, |t| hop(b, t.b - 0.02, t.b + 0.4));
    // (and then it goes home: into its shell, and gone)
    let left = 1.0 - ei(seg(done, 1.1, 1.6));
    let squash = 0.34 * plop + 0.3 * gets - 0.16 * creep;
    let look = s.mid(foe);
    let shape = Snail {
        at: (at.0 - 12.0 * face, at.1 + 16.0, high),
        face,
        size: 0.92 * left,
        squash,
        hides: seg(done, 0.7, 1.1),
        eyes: if load.is_none_or(|t| b < t.b) {
            face * (look.0 - at.0).signum()
        } else {
            1.0
        },
        bob: 0.05 * wave(b),
    };
    let top = shape.draw(fx);
    if let Some(u) = after(b, PLOPS, 0.7) {
        fx.dust(at, 60.0, u, it.id.into());
        fx.shock(at, 84.0, seg(u, 0.0, 0.7), [196.0, 244.0, 150.0]);
    }
    let Some(load) = load else { return };
    let col = s.color(foe);
    // the shot, slow, and plop, onto its back
    let from = s.mid_at(foe, s.t - (b - load.b + 0.5) * s.beat);
    if (-1.3..-0.5).contains(&(b - load.b)) {
        let u = seg(b, load.b - 1.3, load.b - 0.5);
        fx.glow((from.0, from.1, from.2 + MID), 50.0 * u, col, 1.0);
        fx.ring3((from.0, from.1, from.2 + MID), 60.0 * (1.0 - u) + 14.0, 7.0, WHITE, u);
    }
    if (-0.5..0.0).contains(&(b - load.b)) {
        let fly = Throw::new((from.0, from.1, from.2 + MID), top, 90.0).in_view(s, 30.0);
        let u = seg(b, load.b - 0.5, load.b);
        fx.trail(&fly.trail(u, 0.5), 30.0, WHITE, 0.8);
        letter(fx, Place::facing(fly.at(u), 7.0 * u * face), 1.0);
        return;
    }
    if b < load.b {
        return;
    }
    if let Some(u) = after(b, load.b, 0.6) {
        fx.ring3(top, 20.0 + 60.0 * eo(u), 9.0, WHITE, 1.0 - u);
        fx.star(top, 40.0, GOLD, (b - load.b) * s.beat, it.id.into());
    }
    if done < -0.25 {
        let lies = Place::facing(up((top.0, top.1), top.2 + 14.0 - 10.0 * gets), 0.12 * wave(0.5 * b));
        letter(fx, lies, 1.12);
        return;
    }
    // it is there
    let Some(brings) = brings else { return };
    let z = brings.sq.first().map_or(at, |&q| s.at(q));
    let hit = brings.who.first().copied().filter(|&v| s.there(v));
    if done < 0.0 {
        let aim = hit.map_or(up(z, 34.0), |v| s.mid(v));
        let fly = Throw::new(top, moved(aim, (0.0, 30.0, 10.0)), 80.0).in_view(s, 30.0);
        let u = seg(done, -0.25, 0.0);
        letter(fx, Place::facing(fly.at(u), 6.0 * u * face), 1.12);
        return;
    }
    let age = done * s.beat;
    match hit {
        Some(v) => {
            let (x, y, h) = s.mid(v);
            explosion(fx, (x, y + 26.0, h), 84.0, age, it.id);
            fx.blow((x, y + 40.0, h + 10.0), None, col, 1.3, age, it.id.into());
        }
        None => {
            // nobody is there any more: puff
            cloud(fx, up(z, 24.0), 58.0, 7, SMOKE, seg(done, 0.0, 1.1), it.id);
            let u = seg(done, 0.0, 1.0);
            let falls = (z.0 + 16.0 * wave(1.2 * u), z.1 + 26.0, 34.0 * (1.0 - u) + 8.0);
            letter(
                fx,
                Place::facing(falls, 0.3 * wave(1.2 * u)),
                1.0 - ei(seg(done, 1.0, 1.4)),
            );
        }
    }
}

/// A white letter with a red seal, 56 wide, its middle in the middle of `place`.
fn letter(fx: &mut Fx, place: Place, size: f64) {
    if size < 0.05 {
        return;
    }
    let fold = [168.0, 160.0, 190.0];
    let mut t = Tool::sized(place, size);
    t.slab(
        &[(-30.0, -20.0), (30.0, -20.0), (30.0, 20.0), (-30.0, 20.0)],
        [255.0, 250.0, 238.0],
    )
    .taper(&[(-28.0, 18.0), (0.0, -3.0), (28.0, 18.0)], 2.4, 2.4, fold)
    .dot((0.0, -2.0), 8.5, RED);
    fx.tool(t);
}

/// The snail: where it sits, how big it is, how flat, and how far it is in its shell.
struct Snail {
    at: P3,
    face: f64,
    size: f64,
    squash: f64,
    hides: f64,
    /// Where its eyes look: 1 ahead, -1 behind it.
    eyes: f64,
    bob: f64,
}

impl Snail {
    /// Draws it, and tells where the top of its shell is.
    fn draw(&self, fx: &mut Fx) -> P3 {
        const SKIN: V3 = [206.0, 222.0, 106.0];
        const SHELL: V3 = [250.0, 180.0, 44.0];
        const SPIRAL: V3 = [150.0, 78.0, 20.0];
        let page = Place::facing(moved(self.at, (0.0, 10.0, 0.0)), 0.0);
        let (wide, tall) = (1.0 + self.squash, (1.0 - self.squash).max(0.3));
        let out = 1.0 - self.hides;
        let on = |x: f64, y: f64| (self.face * x * wide, y * tall);
        let mut t = Tool::sized(page, self.size);
        if out > 0.05 {
            let far = |x: f64| -10.0 + (x + 10.0) * out;
            let skin = [
                on(far(-66.0), 6.0),
                on(far(-34.0), 11.0),
                on(far(14.0), 13.0),
                on(far(42.0), 17.0),
                on(far(56.0), 36.0 + 6.0 * self.bob),
                on(far(60.0), 52.0),
            ];
            t.taper(&skin, 7.0, 15.0, SKIN);
            for (x, y) in [(50.0, 88.0), (76.0, 82.0)] {
                let eye = on(far(x), y + 60.0 * self.bob);
                t.rod(on(far(61.0), 58.0), eye, 4.4, SKIN);
                t.dot(eye, 11.0, WHITE);
                t.dot((eye.0 + 4.5 * self.face * self.eyes, eye.1), 5.4, INK);
            }
        }
        t.dot(on(-14.0, 48.0), 41.0, SHELL);
        let spiral: Vec<(f64, f64)> = (0..=16)
            .map(|i| {
                let u = f64::from(i) / 16.0;
                let (x, y) = polar((0.0, 0.0), 1.9 * dmath::TAU * u, 4.0 + 29.0 * u);
                on(x - 14.0, y + 48.0)
            })
            .collect();
        t.taper(&spiral, 3.2, 5.0, SPIRAL);
        fx.tool(t);
        page.point((self.size * self.face * -14.0 * wide, self.size * 92.0 * tall))
    }
}

/// Whoever's hit goes by snail: it gathers it, and lets go.
fn sends(it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    let Some(load) = it.all("load").next() else {
        return Body::SAME;
    };
    let b = b - load.b;
    let gathers = seg(b, -1.3, -0.6) * (1.0 - seg(b, -0.55, -0.45));
    let lets_go = hop(b, -0.5, 0.0);
    Body {
        squash: (
            1.0 + 0.16 * gathers - 0.14 * lets_go,
            1.0 - 0.2 * gathers + 0.18 * lets_go,
        ),
        ..Body::SAME
    }
}

// ---- 164 YEARS

/// How many half days go by until beat `b`, faster and faster.
fn half_days(b: f64) -> f64 {
    let u = seg(b, -3.7, 0.0);
    6.0 * (0.4 * u + 0.6 * u * u)
}

/// Sun and moon race over the stage, and then all those years come down on everybody at once.
fn years_go_by(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(years) = p.told("years") else { return };
    let k = there(b, -3.95, 0.35, 0.35);
    if k > 0.0 {
        let (cx, cy) = (0.5 * (s.geo.x0 + s.geo.x1()), 0.5 * (s.geo.y0 + s.geo.front()));
        let wide = 0.5 * (s.geo.x1() - s.geo.x0) - 10.0;
        let high = (headroom(s, (cx, cy, 0.0)) - 120.0).clamp(110.0, 250.0);
        let now = half_days(b);
        // (an even one is a day, an odd one a night, with a dusk between them)
        let night = 0.5 - 0.5 * dmath::cos(dmath::PI * (now - 0.5));
        let day = 1.0 - night;
        fx.out.dark = fx.out.dark.max(k * (0.42 + 0.16 * night));
        let (w, h) = (s.geo.x1() - s.geo.x0, s.geo.front() - s.geo.y0);
        let tint = mix([255.0, 176.0, 84.0], [26.0, 36.0, 124.0], night);
        fx.floor().rect(s.geo.x0, s.geo.y0, w, h, tint, 0.6 * k);
        let place = |half: f64| {
            let a = dmath::PI * half;
            (cx - wide * dmath::cos(a), cy, 50.0 + high * dmath::sin(a))
        };
        for (first, sun) in [(0.0, true), (1.0, false)] {
            let at = (now - first).rem_euclid(2.0);
            if at > 1.12 && at < 1.88 {
                continue;
            }
            let at = if at > 1.5 { at - 2.0 } else { at };
            // (it ends behind the sun, and at the moon's round back)
            let (end, wide) = if sun { (0.0, 64.0) } else { (0.1, 44.0) };
            let tail: Vec<P3> = (0..=8)
                .map(|i| place(at - end - 0.42 * (1.0 - f64::from(i) / 8.0)))
                .collect();
            let col = if sun { GOLD } else { [190.0, 206.0, 255.0] };
            fx.trail(&tail, wide * k, col, 0.55);
            if sun {
                the_sun(fx, place(at), k, 0.3 * b);
            } else {
                the_moon(fx, place(at), k);
            }
        }
        // everybody's shadow goes round with the sun
        let sun = place(now.rem_euclid(1.0));
        for (foot, r) in fx.clear.clone() {
            let long = ((foot.0 - sun.0) * 0.5).clamp(-120.0, 120.0);
            fx.floor().line(
                foot,
                (foot.0 + long, foot.1 + 34.0),
                1.5 * r,
                [16.0, 6.0, 40.0],
                0.4 * k * day,
            );
        }
    }
    if b < 0.0 {
        return;
    }
    let age = b * s.beat;
    for (i, &foe) in years.who.iter().enumerate().filter(|(_, v)| s.there(**v)) {
        let ((x, y), seed) = (s.foot(foe), p.sn * 13 + i as u32);
        fx.blow((x, y + 30.0, 52.0), None, DUST, 1.4, age, seed.into());
        cloud(fx, (x, y + 14.0, 30.0), 104.0, 11, DUST, seg(b, 0.0, 1.15), seed);
        fx.shock((x, y), 150.0, seg(age, 0.0, 0.5), GOLD);
        fx.dust((x, y), 100.0, seg(b, 0.0, 1.4), seed.into());
    }
}

/// The dust of 164 years.
const DUST: V3 = [206.0, 186.0, 156.0];

fn the_sun(fx: &mut Fx, at: P3, k: f64, turn: f64) {
    let mut t = Tool::sized(Place::facing(at, turn), k);
    for i in 0..10 {
        let a = dmath::TAU * f64::from(i) / 10.0;
        let (p, q, r) = (
            polar((0.0, 0.0), a - 0.2, 44.0),
            polar((0.0, 0.0), a, 78.0),
            polar((0.0, 0.0), a + 0.2, 44.0),
        );
        t.slab(&[p, q, r], [255.0, 150.0, 40.0]);
    }
    t.dot((0.0, 0.0), 46.0, [255.0, 190.0, 50.0])
        .dot((-4.0, 4.0), 32.0, [255.0, 232.0, 120.0])
        .flat();
    fx.tool(t);
    fx.glow(at, 90.0, GOLD, 0.5 * k);
}

fn the_moon(fx: &mut Fx, at: P3, k: f64) {
    let mut t = Tool::sized(Place::facing(at, -0.4), k);
    let mut moon: Vec<(f64, f64)> = (0..=12)
        .map(|i| polar((0.0, 0.0), dmath::PI * (0.5 + f64::from(i) / 12.0), 52.0))
        .collect();
    moon.extend((1..12).map(|i| {
        let (x, y) = polar((0.0, 0.0), dmath::PI * (1.5 - f64::from(i) / 12.0), 52.0);
        (0.32 * x, y)
    }));
    t.slab(&moon, [226.0, 234.0, 255.0])
        .dot((-32.0, 14.0), 7.0, [176.0, 188.0, 230.0])
        .dot((-30.0, -16.0), 5.0, [176.0, 188.0, 230.0]);
    fx.tool(t);
    fx.glow(at, 80.0, [160.0, 180.0, 255.0], 0.5 * k);
}

/// They grow old before our eyes: they shake, and sink together.
fn ages(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        return heavy(b);
    }
    if !p.told("years").is_some_and(|t| t.who.contains(&who)) {
        return Body::SAME;
    }
    let k = seg(b, -2.6, 0.0) * (1.0 - seg(b, 0.0, 0.3));
    let hit = hop(b, -0.02, 0.6);
    Body {
        by: (4.0 * k * wave(4.0 * b), 0.0, 0.0),
        squash: (1.0 + 0.08 * k + 0.26 * hit, 1.0 - 0.12 * k - 0.32 * hit),
        ..Body::SAME
    }
}

/// A long white beard, a walking stick, and cobwebs on its glass; in the end the beard drops off.
fn old_one(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&who) = it.came.who.first().filter(|v| s.there(**v)) else {
        return;
    };
    let grows = spring(seg(b, it.came.b + 0.05, it.came.b + 0.6));
    let late = b - it.goes;
    if grows <= 0.0 || late > 1.4 {
        return;
    }
    let (x, y, h) = s.mid(who);
    let was = s.foot_at(who, s.t - 0.1);
    // it hangs a bit behind when it walks
    let swing = (0.5 * (was.0 - x)).clamp(-26.0, 26.0) + 5.0 * wave(0.5 * b);
    let drops = ei(seg(late, 0.0, 0.4));
    let left = 1.0 - ei(seg(late, 0.9, 1.4));
    // (close to its own ball: another one may stand right before it)
    let beard = Place::facing((x, y + 41.0 + 21.0 * drops, h + 23.0 - 55.0 * drops), 0.0);
    a_beard(fx, beard, 0.92 * grows * left, swing, 1.0 - 0.6 * drops);
    // its stick: a tap on every beat, and it falls over
    let taps = 16.0 * hop(b, b.floor() + 0.55, b.floor() + 1.0) * (1.0 - drops);
    let foot = (x + 62.0, y + 26.0, taps);
    let falls = 1.45 * ei(seg(late, 0.1, 0.55));
    let mut stick = Tool::sized(Place::facing(foot, 0.06 + falls), grows * left);
    stick.taper(
        &[
            (0.0, 0.0),
            (0.0, 96.0),
            (-5.0, 112.0),
            (-19.0, 117.0),
            (-31.0, 108.0),
            (-32.0, 96.0),
        ],
        6.4,
        6.4,
        [150.0, 88.0, 46.0],
    );
    fx.tool(stick);
    if late < 0.0 {
        cobweb(fx, Place::facing((x, y + 31.0, h + 31.0), 0.0), grows);
    }
    if let Some(u) = after(late, 0.35, 0.6) {
        fx.dust((x, y + 40.0), 50.0, u, it.id.into());
    }
    // it has walked, and is out of breath
    for t in it.all("puffs") {
        for i in 0..3 {
            let Some(u) = after(b, t.b + 0.32 * f64::from(i), 0.8) else {
                continue;
            };
            let at = (x - 40.0 - 46.0 * eo(u), y + 30.0, h + 26.0 + 30.0 * u);
            fx.puff(at, 13.0 + 11.0 * u, WHITE, u, u64::from(it.id) + i as u64);
        }
    }
}

/// A white beard with a moustache on it, hung on the middle of `place`: its tips swing by `swing`, `long` of its length.
fn a_beard(fx: &mut Fx, place: Place, size: f64, swing: f64, long: f64) {
    if size < 0.05 {
        return;
    }
    const HAIR: V3 = [250.0, 248.0, 252.0];
    const STRAND: V3 = [186.0, 184.0, 212.0];
    let on = |x: f64, y: f64| (x + swing * (y / -90.0).clamp(0.0, 1.2), y * long);
    let mut t = Tool::sized(place, size);
    t.slab(
        &[
            on(-38.0, -2.0),
            on(-37.0, -34.0),
            on(-25.0, -66.0),
            on(-17.0, -58.0),
            on(-4.0, -98.0),
            on(9.0, -62.0),
            on(20.0, -72.0),
            on(35.0, -36.0),
            on(38.0, -2.0),
            on(0.0, -14.0),
        ],
        HAIR,
    )
    .taper(&[on(-17.0, -22.0), on(-12.0, -52.0)], 2.6, 1.8, STRAND)
    .taper(&[on(1.0, -24.0), on(-2.0, -72.0)], 2.6, 1.8, STRAND)
    .taper(&[on(18.0, -22.0), on(14.0, -54.0)], 2.6, 1.8, STRAND)
    .taper(
        &[(-2.0, -5.0), (-20.0, -13.0), (-38.0, -6.0), (-48.0, 6.0)],
        9.0,
        3.0,
        HAIR,
    )
    .taper(&[(2.0, -5.0), (20.0, -13.0), (38.0, -6.0), (48.0, 6.0)], 9.0, 3.0, HAIR);
    fx.tool(t);
}

/// A cobweb over the upper left of a ball, `k` of it there.
fn cobweb(fx: &mut Fx, place: Place, k: f64) {
    const THREAD: V3 = [236.0, 238.0, 250.0];
    let hub = (-34.0, 30.0);
    let mut t = Tool::sized(place, k);
    let ways = [-1.35, -0.8, -0.25, 0.3];
    for a in ways {
        t.rod(hub, polar(hub, a, 38.0), 1.7, THREAD);
    }
    for r in [14.0, 24.0, 34.0] {
        let arc: Vec<(f64, f64)> = ways.iter().map(|&a| polar(hub, a, r)).collect();
        t.taper(&arc, 1.7, 1.7, THREAD);
    }
    t.flat();
    fx.tool(t);
}

/// It shakes on its old legs, bent over its stick; and is young again when the beard drops off.
fn shaky(it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    let late = b - it.goes;
    let k = seg(b, it.came.b + 0.3, it.came.b + 0.8) * (1.0 - seg(late, 0.0, 0.2));
    let young = hop(late, 0.1, 0.65);
    let breath = |t: &Told| {
        (0..3)
            .map(|i| hop(b, t.b + 0.32 * f64::from(i), t.b + 0.32 * f64::from(i) + 0.3))
            .sum::<f64>()
    };
    let puffs: f64 = it.all("puffs").map(breath).sum();
    Body {
        by: (1.8 * k * wave(3.0 * b), 0.0, 40.0 * young),
        roll: 7.0 * k + 2.0 * k * wave(3.0 * b + 0.2),
        squash: (
            1.0 + 0.04 * k - 0.1 * young + 0.1 * puffs,
            1.0 - 0.07 * k + 0.14 * young - 0.12 * puffs,
        ),
        ..Body::SAME
    }
}
