//! Bari Sax, the building site: a yellow hard hat, a crane with bricks and a tiny flag, a steel beam that turns round with it, a
//! mixer that pours somebody out as a cube, and a desk toy with five balls as big as the stage.

use bf_picture::dive::air::{Finish, Form, Part, What};

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    // (with its beam on the shoulder it keeps the hat on, see [`beam`])
    let until = if p.slot == Slot::Lv2 { 0.0 } else { 1.9 };
    if b < until {
        hard_hat(fx, s, p.who, seg(b, -3.95, -3.55), seg(b, 1.5, 1.9));
    }
    match p.slot {
        Slot::Ability => brick_by_brick(fx, s, p, b),
        Slot::Lv2 => coming_through(fx, s, p, b),
        Slot::Lv3 => blockhead(fx, s, p, b),
        Slot::Low => click_clack(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "tower" => tower(fx, s, it, b),
        "beam" => beam(fx, s, it, b),
        "cube" => cube(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        // (from the big beat on see [`struck`])
        Slot::Lv2 if b < 0.0 => under_the_beam(s, p.who, who, b, 0.0),
        Slot::Lv3 => swallowed(p, b, who),
        Slot::Low => hung_up(s, p, b, who),
        Slot::Ability | Slot::Lv2 => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "tower" => laden(it, b, who),
        "beam" => struck(s, it, b, who),
        "cube" => in_the_cube(s, it, b, who),
        _ => Body::SAME,
    }
}

const YELLOW: V3 = [255.0, 206.0, 36.0];
const BRICK: V3 = [214.0, 78.0, 52.0];
const BRICK_DUST: V3 = [226.0, 150.0, 124.0];
const ORANGE: V3 = [255.0, 132.0, 28.0];
const CONCRETE: V3 = [170.0, 172.0, 180.0];
const STEEL: V3 = [178.0, 186.0, 204.0];
const BLACK: V3 = [58.0, 54.0, 72.0];

// ---- what the building site is made of

/// `p` turned by `ang` about the line through the middle of the world along `axis` (one unit long).
fn turned(p: P3, axis: P3, ang: f64) -> P3 {
    let (c, s) = (dmath::cos(ang), dmath::sin(ang));
    let dot = (p.0 * axis.0 + p.1 * axis.1 + p.2 * axis.2) * (1.0 - c);
    (
        p.0 * c + (axis.1 * p.2 - axis.2 * p.1) * s + axis.0 * dot,
        p.1 * c + (axis.2 * p.0 - axis.0 * p.2) * s + axis.1 * dot,
        p.2 * c + (axis.0 * p.1 - axis.1 * p.0) * s + axis.2 * dot,
    )
}

fn times(p: P3, k: f64) -> P3 {
    (p.0 * k, p.1 * k, p.2 * k)
}

/// How near the camera a point is: nearer ones hide the others.
fn nearness(p: P3) -> f64 {
    0.53 * p.1 + 0.85 * p.2
}

/// Three ways that lead from the middle of a block to the middles of its faces: right, front, top.
type Ways = [P3; 3];

/// A block standing straight, half as wide, deep and high as `half` says, turned by `yaw` about the upright and leaning by
/// `lean` to the right.
fn ways(half: P3, yaw: f64, lean: f64) -> Ways {
    [(half.0, 0.0, 0.0), (0.0, half.1, 0.0), (0.0, 0.0, half.2)]
        .map(|w| turned(turned(w, (0.0, 1.0, 0.0), lean), (0.0, 0.0, 1.0), yaw))
}

/// The six faces of a block with its middle at `at`, the far ones first, each with the way it looks.
fn faces(at: P3, ways: &Ways, col: V3) -> Vec<(P3, Part)> {
    let mut all: Vec<(P3, Part)> = Vec::with_capacity(6);
    for i in 0..3 {
        for k in [-1.0, 1.0] {
            let (out, u, v) = (times(ways[i], k), ways[(i + 1) % 3], ways[(i + 2) % 3]);
            let mid = moved(at, out);
            let pts = [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)]
                .map(|(p, q)| moved(moved(mid, times(u, p)), times(v, q)));
            let long = (out.0 * out.0 + out.1 * out.1 + out.2 * out.2).sqrt().max(1e-6);
            let light = 0.80 + 0.26 * (out.2 / long).max(0.0) + 0.05 * out.1 / long - 0.12 * out.0 / long;
            let part = Part {
                form: Form::Poly(pts.to_vec()),
                col: col.map(|c| (c * light).min(255.0)),
                finish: Finish::Plain,
            };
            all.push((out, part));
        }
    }
    all.sort_by(|a, b| nearness(a.0).total_cmp(&nearness(b.0)));
    all
}

/// A block in one dark outline.
fn block(fx: &mut Fx, at: P3, ways: &Ways, col: V3) {
    let parts = faces(at, ways, col).into_iter().map(|f| f.1).collect();
    fx.air(at, What::Body(parts));
}

/// Where a chunk is that was thrown from `from` as fast as `by` says, `age` seconds ago: it falls, bounces off the boards once
/// and lies there, `r` high. And how long it has turned.
fn thrown(from: P3, by: P3, r: f64, age: f64) -> (P3, f64) {
    const FALLS: f64 = 1500.0;
    let hits = (by.2 + (by.2 * by.2 + 2.0 * FALLS * (from.2 - r).max(0.0)).sqrt()) / FALLS;
    let up_again = 0.32 * (FALLS * hits - by.2);
    let rests = 2.0 * up_again / FALLS;
    let a = (age - hits).clamp(0.0, rests);
    let goes = age.min(hits) + 0.6 * a;
    let h = if age < hits {
        from.2 + by.2 * age - 0.5 * FALLS * age * age
    } else {
        r + up_again * a - 0.5 * FALLS * a * a
    };
    ((from.0 + by.0 * goes, from.1 + by.1 * goes, h), goes)
}

/// `n` pieces of something in `col` that has burst at `at`, about `size` big, `age` seconds ago; they are gone after `life`.
#[allow(clippy::too_many_arguments)]
fn rubble(fx: &mut Fx, at: P3, n: u32, size: f64, speed: f64, col: V3, age: f64, life: f64, seed: u32) {
    if !(0.0..life).contains(&age) {
        return;
    }
    for i in 0..n {
        let d = |k: u64| dice(seed, 900 + 10 * u64::from(i) + k);
        let out = polar(
            (0.0, 0.0),
            dmath::TAU * (f64::from(i) + d(0)) / f64::from(n),
            speed * (0.5 + 0.6 * d(1)),
        );
        let size = size * (0.6 + 0.6 * d(2)) * (1.0 - ei(seg(age, 0.72 * life, life)));
        let (q, spun) = thrown(at, (out.0, out.1, speed * (0.9 + 0.8 * d(3))), 0.5 * size, age);
        let half = (
            0.5 * size * (0.8 + 0.5 * d(4)),
            0.4 * size,
            0.4 * size * (0.8 + 0.4 * d(5)),
        );
        block(
            fx,
            q,
            &ways(half, 7.0 * spun + d(6), 9.0 * spun),
            mix(col, WHITE, 0.2 * d(7)),
        );
    }
}

/// The hook of the crane, `at` its lowest point, on a cable that comes from above.
fn hook(fx: &mut Fx, at: P3) {
    let foot = up((at.0, at.1), at.2 + 80.0);
    fx.pipe(
        &[(up((at.0, at.1), at.2 + 640.0), 3.6), (foot, 3.6)],
        mix(STEEL, WHITE, 0.3),
        0.3,
    );
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.taper(
        &[
            (0.0, 26.0),
            (0.0, 15.0),
            (8.0, 8.0),
            (6.0, -1.0),
            (-3.0, -3.0),
            (-9.0, 4.0),
        ],
        4.6,
        3.2,
        STEEL,
    )
    .slab(&[(-13.0, 22.0), (-15.0, 48.0), (15.0, 48.0), (13.0, 22.0)], YELLOW)
    .slab(&[(-14.0, 31.0), (-14.5, 38.0), (14.5, 38.0), (14.0, 31.0)], BLACK)
    .flat();
    fx.tool(t);
}

/// Its yellow hard hat: it drops onto its head as `on` goes from 0 to 1, and hops off as `off` does.
fn hard_hat(fx: &mut Fx, s: &Scene, who: usize, on: f64, off: f64) {
    if on <= 0.0 || off >= 1.0 || !s.there(who) {
        return;
    }
    let (x, y, h) = s.mid(who);
    let drop = 90.0 * (1.0 - ei(on)) + 70.0 * eo(off);
    let jolt = 0.14 * bump(seg(on, 0.6, 1.0));
    let mut t = Tool::sized(
        Place::facing(behind((x, y, h + drop), -46.0), jolt - 0.12 + 1.4 * off),
        1.0 - ei(off),
    );
    let dome: Vec<(f64, f64)> = (0..=12)
        .map(|i| {
            let a = dmath::PI * f64::from(i) / 12.0;
            (28.0 * dmath::cos(a), 27.0 + 25.0 * dmath::sin(a))
        })
        .collect();
    t.oval((0.0, 26.0), 37.0, 9.0, mix(YELLOW, ORANGE, 0.45))
        .slab(&dome, YELLOW)
        .rod((0.0, 30.0), (0.0, 50.0), 4.2, mix(YELLOW, WHITE, 0.45))
        .rod((-26.0, 27.0), (26.0, 27.0), 3.0, mix(YELLOW, ORANGE, 0.3));
    fx.tool(t);
}

/// Something the crane lowers in jerks, one on every beat: how high it still hangs, and the last bit it falls.
fn lowered(b: f64, steps: &[(f64, f64)]) -> f64 {
    let mut h = steps.first().map_or(0.0, |s| s.1);
    for w in steps.windows(2) {
        let to = w[1].1;
        let last = to == 0.0;
        let u = seg(b, w[1].0 - if last { 0.3 } else { 0.45 }, w[1].0);
        h = lerp(h, to, if last { ei(u) } else { spring(u) });
    }
    h
}

// ---- Brick by brick

/// Half a brick's width, depth and height.
const HALF: P3 = (41.0, 24.0, 20.0);

/// How the tower on somebody's head sways, `b` beats after it came: slowly, on the beats.
fn sway(b: f64) -> f64 {
    wave(0.25 * b) + 0.35 * wave(0.5 * b + 0.2)
}

/// The middle of brick `i` (from 0) of a tower on the head of `on` at `t` seconds, and how it leans. It comes along a little
/// late, the more the higher it lies.
fn brick_at(s: &Scene, on: usize, i: f64, t: f64, sway: f64) -> (P3, f64) {
    let (x, y, h) = s.mid_at(on, t - 0.035 * (i + 1.0));
    let r = s.ball_at(on, t).map_or(MID, |b| b.1);
    // (up the screen is a little to the back, too: a tower that shows how high it is)
    let l = i + 0.6;
    let at = (
        x + 2.6 * sway * l * l,
        y - 10.0 * l,
        h + r - 4.0 + HALF.2 * (2.0 * i + 1.0),
    );
    (at, 0.035 * sway * l)
}

/// How brick `i` lies: none of them quite straight.
fn askew(i: usize) -> f64 {
    [0.10, -0.16, 0.13][i % 3]
}

fn brick(fx: &mut Fx, at: P3, ways: &Ways) {
    let mut parts: Vec<Part> = faces(at, ways, BRICK).into_iter().map(|f| f.1).collect();
    // the hollow in its top
    let top = moved(at, times(ways[2], 1.02));
    let pts = [(-0.62, -0.5), (-0.62, 0.5), (0.62, 0.5), (0.62, -0.5)]
        .map(|(p, q)| moved(moved(top, times(ways[0], p)), times(ways[1], q)));
    parts.push(Part {
        form: Form::Poly(pts.to_vec()),
        col: mix(BRICK, INK, 0.34),
        finish: Finish::Flat,
    });
    fx.air(at, What::Body(parts));
}

/// The crane lowers a brick onto its head, or, very gently, a tiny flag.
fn brick_by_brick(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(told) = p.told("brick") else { return };
    let Some(&foe) = told.who.first() else { return };
    let i = told.n - 1.0;
    let (on, _) = brick_at(s, foe, i, s.t, 0.0);
    if told.n > 3.0 {
        // so gently that nothing moves at all
        let h = 330.0 * (1.0 - eo(seg(b, -3.9, -2.4))) + 34.0 * (1.0 - seg(b, -2.4, -1.05));
        let away = 420.0 * ei(seg(b, -0.8, 0.3));
        let at = moved(on, (0.0, 0.0, h - HALF.2));
        if b < -1.0 {
            flag(fx, at, 0.05 * wave(0.5 * b), b);
        }
        if b < 0.3 {
            hook(fx, moved(at, (0.0, -14.0, 44.0 + away)));
        }
        return;
    }
    let h = lowered(
        b,
        &[(-4.0, 420.0), (-3.0, 215.0), (-2.0, 150.0), (-1.0, 92.0), (0.0, 0.0)],
    );
    let swings = 0.10 * wave(0.5 * b) * seg(h, 0.0, 90.0);
    let at = moved(on, (150.0 * swings, 0.0, h));
    if b < 0.0 {
        // (it hangs on two ropes)
        let mut ropes = Tool::new(Place::facing(at, 0.0));
        ropes.rod((-30.0, 14.0), (0.0, 62.0), 1.8, [240.0, 226.0, 190.0]).rod(
            (30.0, 14.0),
            (0.0, 62.0),
            1.8,
            [240.0, 226.0, 190.0],
        );
        fx.tool(ropes);
        brick(fx, at, &ways(HALF, askew(i as usize) + 1.6 * swings, swings));
        // its shadow on whoever is under it
        fx.floor().disc(
            s.foot(foe),
            30.0 + 20.0 * seg(b, -3.5, 0.0),
            [10.0, 6.0, 16.0],
            0.3 * seg(b, -3.5, 0.0),
        );
    }
    let away = 430.0 * ei(seg(b, 0.0, 0.9));
    if b < 0.9 {
        hook(fx, moved(at, (0.0, -16.0, 40.0 + away)));
    }
    if b >= 0.0 {
        let (age, seed) = (b * s.beat, u64::from(p.sn));
        let foot = moved(on, (0.0, 24.0, -HALF.2));
        for (k, side) in [(0, -1.0), (1, 1.0)] {
            fx.star(moved(foot, (side * 40.0, 6.0, 0.0)), 30.0, GOLD, age, seed + k);
        }
        fx.flash(foot, GOLD, 1.0, 100.0, age);
        cloud(fx, foot, 58.0, 8, BRICK_DUST, seg(b, 0.0, 0.8), p.sn);
        fx.chips(foot, None, age, 0.7, 6, 250.0, BRICK, seed);
    }
}

/// A tiny yellow flag, its foot at `at`.
fn flag(fx: &mut Fx, at: P3, lean: f64, b: f64) {
    let mut t = Tool::new(Place::facing(behind(at, -26.0), lean));
    let w = 3.0 * wave(0.9 * b);
    t.rod((0.0, 0.0), (0.0, 48.0), 2.4, WHITE)
        .slab(
            &[
                (1.0, 48.0),
                (17.0, 43.0 + w),
                (32.0, 36.0 - w),
                (16.0, 32.0 + w),
                (1.0, 27.0),
            ],
            YELLOW,
        )
        .dot((0.0, 49.0), 3.4, RED);
    fx.tool(t);
}

/// When the tower gives way, before it has come down.
const GIVES: f64 = 0.34;

fn tower(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    // (somebody has it in a mixer, see [`blockhead`])
    if it.all("away").any(|t| (t.b..t.b + t.n).contains(&b)) {
        return;
    }
    let bricks = 1 + it.all("brick").filter(|t| t.b <= b).count();
    let crash = it.all("crash").next();
    let planted = it.all("flag").next().map(|t| t.b);
    // (with the flag on top it stands quite still, and then it trembles)
    let still = planted.map_or(1.0, |f| 1.0 - seg(b, f - 1.0, f));
    let gives = crash.map_or(0.0, |c| seg(b, c.b - GIVES, c.b));
    let trembles = crash.map_or(0.0, |c| {
        if planted.is_some() {
            seg(b, c.b - 0.55, c.b - 0.2)
        } else {
            0.0
        }
    });
    let sways = sway(b) * still + 0.8 * trembles * wave(5.0 * b);
    if b < it.goes {
        for i in 0..bricks {
            let land = if i == 0 {
                0.0
            } else {
                it.all("brick").nth(i - 1).map_or(0.0, |t| t.b)
            };
            let (at, lean) = brick_at(s, on, i as f64, s.t, sways);
            // (it bounces as it lands, and those under it feel that)
            let hop_up = 9.0 * hop(b, land + 0.02, land + 0.34);
            // before it all comes down the middle bulges out and the top drops
            let side = [-1.0, 1.0, -0.4][i % 3];
            let at = moved(at, (30.0 * gives * side, 8.0 * gives, hop_up - 26.0 * gives * i as f64));
            brick(
                fx,
                at,
                &ways(HALF, askew(i) + 0.8 * gives * side, lean + 0.5 * gives * side),
            );
        }
        if let Some(f) = planted.filter(|&f| b >= f) {
            let (at, lean) = brick_at(s, on, bricks as f64, s.t, sways);
            flag(
                fx,
                moved(at, (0.0, 0.0, -HALF.2 - 60.0 * gives)),
                lean + 0.4 * gives,
                b - f,
            );
        }
        return;
    }
    let Some(crash) = crash else {
        // it has only gone: into dust
        cloud(
            fx,
            moved(s.top(on), (0.0, 0.0, 20.0)),
            60.0,
            9,
            BRICK_DUST,
            seg(b, it.goes, it.goes + 0.9),
            it.id,
        );
        return;
    };
    // down it comes: a brick for everybody beside it, the others round about
    let (u, age, seed) = (b - crash.b, (b - crash.b) * s.beat, it.id * 13);
    let then = it.from + crash.b * s.beat;
    let top = up(s.foot_at(on, then), 2.0 * MID);
    let foot = (top.0, top.1);
    let many = crash.n as usize;
    let gone = 1.0 - ei(seg(u, 1.5, 1.9));
    for i in 0..many + 1 {
        let half = if i < many { HALF } else { (22.0, 24.0, 20.0) };
        let at_whom = crash.who.get(i).map(|&w| s.foot_at(w, then));
        let ang = at_whom.map_or(0.55 + 2.2 * i as f64, |q| angle(foot, q));
        let (from, v) = match at_whom {
            Some(q) => (up(q, 2.0 * MID + 20.0), polar((0.0, 0.0), ang, 90.0)),
            None => (
                moved(top, (0.0, 0.0, 10.0 + 14.0 * i as f64)),
                polar((0.0, 0.0), ang, 190.0),
            ),
        };
        let (q, spun) = thrown(from, (v.0, v.1, 330.0 + 60.0 * i as f64), 18.0, age);
        if fx.over_boards((q.0, q.1)) || q.2 > 30.0 {
            brick(fx, q, &ways(times(half, gone), 5.0 * spun + askew(i), 8.0 * spun));
        }
        if let Some(q) = at_whom {
            fx.blow(up(q, 2.0 * MID), None, BRICK, 0.8, age, u64::from(seed) + i as u64);
        }
    }
    rubble(fx, top, 9, 30.0, 300.0, BRICK, age, 0.9, seed);
    fx.star(up(foot, 70.0), 96.0, GOLD, age, seed.into());
    fx.flash(top, FIRE, 1.8, 170.0, age);
    fx.shock(foot, 150.0, seg(age, 0.0, 0.42), BRICK_DUST);
    cloud(fx, up(foot, 34.0), 104.0, 13, BRICK_DUST, seg(u, 0.0, 1.5), seed);
    // and last of all, down comes the flag
    if planted.is_some() && (0.0..2.0).contains(&u) {
        let falls = seg(u, 0.0, 1.0);
        let top = s.top(on);
        let h = 150.0 * bump(0.35 + 0.65 * falls) / bump(0.35);
        let k = 26.0 * wave(1.5 * falls) * (1.0 - falls);
        let sits = moved(top, (k, 0.0, h * (1.0 - falls) - 8.0));
        flag(fx, sits, 0.02 * k + 0.3 * hop(u, 1.0, 1.3) + 0.12, b);
    }
}

/// Under a tower: each brick presses the ball down, and in the end all of it squashes it flat.
fn laden(it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return match it.all("crash").next() {
            Some(c) if c.who.contains(&who) => pressed(b - c.b, 0.5, 0.9),
            _ => Body::SAME,
        };
    }
    let bricks = it
        .all("brick")
        .fold(pressed(b, 0.42, 0.7), |all, t| all.and(pressed(b - t.b, 0.42, 0.7)));
    match it.all("crash").next() {
        Some(c) => bricks.and(pressed(b - c.b, 0.8, 1.7)),
        None => bricks,
    }
}

/// Pressed flat by `much` (0 to 1) at beat 0, and all right again after `lasts` beats.
fn pressed(b: f64, much: f64, lasts: f64) -> Body {
    if !(0.0..lasts).contains(&b) {
        return Body::SAME;
    }
    let u = b / lasts;
    let k = much * (1.0 - spring(seg(u, 0.25, 1.0)));
    Body {
        squash: (1.0 + 0.5 * k, 1.0 - 0.62 * k),
        ..Body::SAME
    }
}

// ---- COMING THROUGH

/// Half as long as the beam is: its ends are over the squares two squares away.
const REACH: f64 = 248.0;

/// One turn of the beam: when it hits, and which way it lay before and lies then.
struct Swing {
    at: f64,
    from: f64,
    to: f64,
}

/// The way from fighter `me` to `v` at beat `b` of something that came at `one` seconds.
fn way_to(s: &Scene, me: usize, v: usize, t: f64) -> f64 {
    angle(s.foot_at(me, t), s.foot_at(v, t))
}

/// All its turns: the first one on the big beat, and one for everybody who plays. One of its ends gets to whom it hits, after half
/// a turn at least, now this way round and now that.
fn swings(s: &Scene, me: usize, from: f64, first: Option<usize>, later: &[&Told]) -> Vec<Swing> {
    let mut all: Vec<Swing> = Vec::new();
    let whom =
        std::iter::once((0.0, first)).chain(later.iter().map(|t| (t.b, t.who.get(1).or(t.who.first()).copied())));
    for (i, (b, whom)) in whom.enumerate() {
        let from_way = all.last().map_or(START, |l: &Swing| l.to);
        let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
        let to = whom.map_or(from_way, |v| way_to(s, me, v, from + b * s.beat));
        let more = (dir * (to - from_way)).rem_euclid(dmath::PI);
        all.push(Swing {
            at: b,
            from: from_way,
            to: from_way + dir * (more + dmath::PI),
        });
    }
    all
}

/// How it lies on its shoulder before the first turn.
const START: f64 = 0.12;
/// How long it swings before it hits, beats.
const SWINGS: f64 = 0.42;

/// Which way it lies at beat `b`, and how far through a turn it is (0 to 1, and more than 1 when that is over).
fn lies(all: &[Swing], b: f64) -> (f64, f64) {
    let Some(now) = all.iter().rfind(|w| b >= w.at - SWINGS - 0.3).or(all.first()) else {
        return (START, 0.0);
    };
    let dir = (now.to - now.from).signum();
    let u = (b - now.at + SWINGS) / SWINGS;
    let back = 0.3 * eo(seg(b, now.at - SWINGS - 0.3, now.at - SWINGS));
    let after = (b - now.at).max(0.0);
    let ang = if u < 1.0 {
        lerp(now.from - dir * back, now.to, dmath::pow(u.max(0.0), 1.6))
    } else {
        // (it springs back off whom it has hit)
        now.to - dir * 0.24 * dmath::exp(-3.0 * after) * wave(1.6 * after).abs()
    };
    (ang, u)
}

fn coming_through(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    if !(-3.9..0.0).contains(&b) {
        return;
    }
    let first = p.told("beam").and_then(|t| t.who.first().copied());
    let all = swings(s, p.who, p.one, first, &[]);
    let (ang, _) = lies(&all, b);
    // the crane lays it on its shoulder, and off it walks
    let h = 420.0 * (1.0 - eo(seg(b, -3.9, -3.05))) + 12.0 * hop(b, -3.05, -2.7);
    let rocks = 0.10 * wave(0.5 * b) * seg(b, -3.0, -2.6) * (1.0 - seg(b, -0.8, -0.4));
    let at = moved(s.top(p.who), (0.0, 0.0, h));
    girder(fx, at, ang, rocks - DIPS * seg(b, -0.25, 0.0), b);
    let away = 440.0 * ei(seg(b, -2.9, -2.1));
    if b < -2.1 {
        hook(fx, moved(at, (0.0, 0.0, 34.0 + away)));
    }
    if h < 1.0 && b < -2.5 {
        fx.dust(s.foot(p.who), 56.0, seg(b, -3.05, -2.4), u64::from(p.sn));
    }
    swish(fx, s.top(p.who), &all, b);
}

/// How far the end that hits dips.
const DIPS: f64 = 0.15;

/// The air its ends cut through as it turns.
fn swish(fx: &mut Fx, top: P3, all: &[Swing], b: f64) {
    let Some(now) = all.iter().find(|w| b >= w.at - SWINGS && b < w.at + 0.25) else {
        return;
    };
    let (ang, u) = lies(all, b.min(now.at));
    let dir = (now.to - now.from).signum();
    let long = (1.5 * u).min(1.25) * (1.0 - seg(b, now.at, now.at + 0.25));
    for end in [0.0, dmath::PI] {
        let a1 = ang + end;
        fx.blade(
            up((top.0, top.1), top.2 - 6.0),
            REACH - 18.0,
            a1 - dir * long,
            a1,
            44.0,
            mix(ORANGE, WHITE, 0.45),
            0.75,
        );
    }
}

fn beam(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let gone = b - it.goes;
    if gone > 1.0 || !s.there(it.by) {
        return;
    }
    let later: Vec<&Told> = it.all("turns").collect();
    let all = swings(s, it.by, it.from, it.came.who.first().copied(), &later);
    let (ang, _) = lies(&all, b.min(it.goes));
    // the end that hits dips onto them, the other one goes up
    let dips: f64 = all
        .iter()
        .map(|w| DIPS * seg(b, w.at - 0.25, w.at) * (1.0 - spring(seg(b, w.at + 0.1, w.at + 0.9))))
        .sum();
    let rocks = 0.05 * wave(0.5 * b) - dips;
    let away = 520.0 * ei(seg(gone, 0.0, 0.8));
    let top = s.top(it.by);
    if gone < 0.8 {
        girder(fx, moved(top, (0.0, 0.0, away)), ang, rocks, b);
    }
    if (-0.4..0.8).contains(&gone) {
        // the crane has it back
        hook(
            fx,
            moved(top, (0.0, 0.0, 34.0 + away + 300.0 * (1.0 - eo(seg(gone, -0.4, 0.0))))),
        );
    }
    hard_hat(fx, s, it.by, 1.0, seg(gone, 0.0, 0.5));
    swish(fx, top, &all, b);
    let hits = std::iter::once((0.0, it.came.who.as_slice()))
        .chain(later.iter().map(|t| (t.b, t.who.get(1..).unwrap_or(&[]))));
    for (at, whom) in hits {
        let u = b - at;
        if !(0.0..1.2).contains(&u) {
            continue;
        }
        let (age, then) = (u * s.beat, it.from + at * s.beat);
        let me = s.foot_at(it.by, then);
        for &v in whom {
            let foot = s.foot_at(v, then);
            let q = up(along(me, foot, 1.0 - 0.8 * MID / dist(me, foot).max(1.0)), MID + 22.0);
            fx.blow(
                q,
                Some(angle(me, foot)),
                ORANGE,
                1.15,
                age,
                u64::from(it.id) * 7 + v as u64 + (at * 2.0) as u64,
            );
            // bong: it rings
            for k in 0..2 {
                if let Some(r) = after(u, 0.12 * f64::from(k), 0.6) {
                    fx.ring3(
                        up(foot, MID + 10.0),
                        48.0 + 62.0 * eo(r),
                        9.0 * (1.0 - r) + 2.0,
                        GOLD,
                        1.0 - r,
                    );
                }
            }
        }
    }
}

/// A steel beam lying on point `at`, along `ang` over the floor, its end that way up by `rise`: orange, with a red rag at both ends,
/// as long loads have it.
fn girder(fx: &mut Fx, at: P3, ang: f64, rise: f64, b: f64) {
    let long = |w: P3| turned(turned(w, (0.0, 1.0, 0.0), -rise), (0.0, 0.0, 1.0), ang);
    let mut parts: Vec<Part> = Vec::new();
    let mut plate = |h: f64, half: P3, col: V3| {
        let ways = [(half.0, 0.0, 0.0), (0.0, half.1, 0.0), (0.0, 0.0, half.2)].map(long);
        parts.extend(
            faces(moved(at, long((0.0, 0.0, h))), &ways, col)
                .into_iter()
                .map(|f| f.1),
        );
    };
    plate(4.0, (REACH, 15.0, 4.0), ORANGE);
    plate(16.0, (REACH, 4.0, 9.0), mix(ORANGE, INK, 0.28));
    plate(28.0, (REACH, 15.0, 4.0), ORANGE);
    // rivets along its top, and white ends
    for end in [-1.0, 1.0] {
        let pts = [(0.86, -15.0), (0.86, 15.0), (1.0, 15.0), (1.0, -15.0)]
            .map(|(x, y)| moved(at, long((end * REACH * x, y, 32.6))));
        parts.push(Part {
            form: Form::Poly(pts.to_vec()),
            col: WHITE,
            finish: Finish::Flat,
        });
    }
    for i in -4..=4 {
        let c = moved(at, long((50.0 * f64::from(i), 0.0, 33.0)));
        parts.push(Part {
            form: Form::Dot(c, 4.6),
            col: mix(ORANGE, INK, 0.45),
            finish: Finish::Flat,
        });
    }
    // (it is over everybody's head: nobody hides it)
    let near = [-1.0, 1.0].map(|e| moved(at, long((e * REACH, 0.0, 16.0))));
    let near = if nearness(near[0]) > nearness(near[1]) {
        near[0]
    } else {
        near[1]
    };
    fx.air((at.0, near.1.max(at.1), near.2.max(at.2)), What::Body(parts));
    for (k, end) in [-1.0, 1.0].into_iter().enumerate() {
        let q = moved(at, long((end * (REACH - 14.0), 0.0, 2.0)));
        let w = 6.0 * wave(0.8 * b + 0.4 * k as f64);
        let mut rag = Tool::new(Place::facing(behind(q, -12.0), 0.0));
        rag.slab(
            &[
                (-9.0, 4.0),
                (9.0, 4.0),
                (13.0 + w, -26.0),
                (w, -20.0),
                (-9.0 + w, -30.0),
            ],
            RED,
        );
        fx.tool(rag);
    }
}

/// Who stands right beside it ducks as the beam goes over: from half a beat before beat `at` on. And it turns with its beam itself.
fn under_the_beam(s: &Scene, me: usize, who: usize, b: f64, at: f64) -> Body {
    if who == me {
        let u = seg(b, at - SWINGS, at);
        return Body {
            turn: if u < 1.0 { 360.0 * dmath::pow(u, 1.6) } else { 0.0 },
            squash: (
                1.0 + 0.10 * hop(b, at - SWINGS - 0.4, at),
                1.0 - 0.14 * hop(b, at - SWINGS - 0.4, at),
            ),
            ..Body::SAME
        };
    }
    if dist(s.foot(me), s.foot(who)) > 160.0 {
        return Body::SAME;
    }
    let k = there(b, at - SWINGS - 0.15, at + 0.45, 0.2);
    Body {
        squash: (1.0 + 0.24 * k, 1.0 - 0.4 * k),
        ..Body::SAME
    }
}

/// What the beam does to everybody while it is there: those it hits ring like a bell, those beside it duck.
fn struck(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let ended = |at: f64| (at - 1.0..at + 1.6).contains(&b);
    let mut body = Body::SAME;
    let hits = std::iter::once((0.0, it.came.who.as_slice()))
        .chain(it.all("turns").map(|t| (t.b, t.who.get(1..).unwrap_or(&[]))));
    for (at, whom) in hits.filter(|h| ended(h.0)) {
        if whom.contains(&who) {
            let u = (b - at).max(0.0);
            let k = if b < at {
                0.0
            } else {
                dmath::exp(-2.6 * u) * (1.0 - seg(u, 1.2, 1.6))
            };
            body = body.and(Body {
                by: (13.0 * k * wave(4.0 * u), 0.0, 0.0),
                roll: 26.0 * k * wave(4.0 * u + 0.25),
                ..Body::SAME
            });
        } else {
            body = body.and(under_the_beam(s, it.by, who, b, at));
        }
    }
    body
}

// ---- BLOCKHEAD

/// When the mixer swallows somebody, when it tips over, and when the cube slides out of it.
const GULP: f64 = -2.5;
const TIPS: f64 = -0.5;
const OUT: f64 = -0.2;

/// Sucked up into the drum, and not to be seen until the cube is out.
fn swallowed(p: &Played, b: f64, who: usize) -> Body {
    if p.told("mixer").and_then(|t| t.who.first()) != Some(&who) || b >= 0.0 {
        return Body::SAME;
    }
    if b >= GULP {
        return Body::HIDDEN;
    }
    let u = ei(seg(b, GULP - 0.4, GULP));
    let scared = there(b, GULP - 0.9, GULP - 0.3, 0.2);
    Body {
        by: (3.0 * scared * wave(6.0 * b), 0.0, 52.0 * u),
        turn: 420.0 * u,
        scale: 1.0 - 0.6 * u,
        squash: (1.0 - 0.2 * u, 1.0 + 0.3 * u),
        ..Body::SAME
    }
}

fn blockhead(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(told) = p.told("mixer") else { return };
    let Some(on) = told.sq.first().map(|&q| s.at(q)) else {
        return;
    };
    if b < 1.4 {
        // in on the crane, down over it, up again, and away
        let comes = 1.0 - eo(seg(b, -3.95, -3.2));
        let gulps = ei(seg(b, GULP - 0.35, GULP)) * (1.0 - eo(seg(b, GULP + 0.05, GULP + 0.45)));
        let goes = ei(seg(b, 0.35, 1.4));
        let clonk = |at: f64| hop(b, at - 0.02, at + 0.3);
        let jolt = clonk(-2.0) + clonk(-1.0);
        let h = 150.0 + 430.0 * comes - 62.0 * gulps + 480.0 * goes + 9.0 * jolt;
        let at = (on.0 + 260.0 * comes, on.1 - 6.0, h);
        // on its side while it turns, and its mouth down before and after
        let lies = spring(seg(b, GULP + 0.2, GULP + 0.8)) * (1.0 - ei(seg(b, TIPS, OUT)));
        let full = seg(b, GULP - 0.05, GULP) * (1.0 - seg(b, OUT, OUT + 0.1));
        let squeezed = hop(b, OUT - 0.12, OUT + 0.25);
        let round = 1.2 * (b - GULP).clamp(0.0, 2.0) + 0.15 * b;
        let size = 1.0 + 0.10 * full + 0.07 * jolt + 0.12 * squeezed;
        mixer(fx, at, 1.75 * lies + 0.10 * wave(0.5 * b) * (1.0 - lies), round, size);
        hook(fx, moved(at, (0.0, -30.0, 66.0)));
    }
    // cement splashes out as it goes clonk
    for (i, at) in [-2.0, -1.0].into_iter().enumerate() {
        let age = (b - at) * s.beat;
        fx.splash(
            (on.0 + 60.0, on.1, 150.0),
            age,
            0.6,
            7,
            210.0,
            CONCRETE,
            u64::from(p.sn) * 3 + i as u64,
        );
    }
    if (GULP - 0.2..GULP + 0.6).contains(&b) {
        fx.dust(on, 60.0, seg(b, GULP - 0.2, GULP + 0.6), u64::from(p.sn));
    }
    // out slides the cube
    if (OUT..0.0).contains(&b) {
        let u = seg(b, OUT, 0.0);
        let k = 0.7 + 0.3 * u;
        let at = (on.0, on.1, SIDE * k + 88.0 * (1.0 - ei(u)));
        solid_cube(fx, at, &ways((SIDE * k, SIDE * k, SIDE * k), 0.0, 0.0), None);
    }
    if b >= 0.0 {
        let age = b * s.beat;
        fx.shock(on, 170.0, seg(age, 0.0, 0.45), CONCRETE);
        fx.dust(on, 92.0, seg(b, 0.0, 1.2), u64::from(p.sn) + 5);
        fx.star(up((on.0 - 52.0, on.1 + 50.0), 14.0), 44.0, WHITE, age, 3);
        fx.star(up((on.0 + 52.0, on.1 + 50.0), 14.0), 44.0, WHITE, age, 4);
        fx.flash(up(on, 60.0), WHITE, 1.4, 130.0, age);
        fx.splash(up(on, 20.0), age, 0.7, 10, 260.0, CONCRETE, u64::from(p.sn));
    }
}

/// The drum of a cement mixer hanging in its fork at `at`, its mouth down, but turned by `roll`; `round` is how far it has turned
/// about itself.
fn mixer(fx: &mut Fx, at: P3, roll: f64, round: f64, size: f64) {
    let mut fork = Tool::new(Place::facing(at, 0.0));
    fork.taper(
        &[
            (-64.0, -6.0),
            (-66.0, 40.0),
            (-30.0, 74.0),
            (30.0, 74.0),
            (66.0, 40.0),
            (64.0, -6.0),
        ],
        6.0,
        6.0,
        STEEL,
    )
    .metal();
    fx.tool(fork);
    // how wide it is, from its mouth to its back
    const SHAPE: [(f64, f64); 7] = [
        (-66.0, 31.0),
        (-54.0, 27.0),
        (-26.0, 47.0),
        (4.0, 57.0),
        (30.0, 52.0),
        (50.0, 38.0),
        (60.0, 20.0),
    ];
    let wide = |y: f64| -> f64 {
        let i = SHAPE.iter().rposition(|p| p.0 <= y).unwrap_or(0).min(SHAPE.len() - 2);
        let (p, q) = (SHAPE[i], SHAPE[i + 1]);
        lerp(p.1, q.1, seg(y, p.0, q.0))
    };
    let mut t = Tool::sized(Place::facing(behind(at, -14.0), roll), size);
    let edge: Vec<(f64, f64)> = SHAPE
        .iter()
        .map(|p| (-p.1, p.0))
        .chain(SHAPE.iter().rev().map(|p| (p.1, p.0)))
        .collect();
    t.slab(&edge, ORANGE).slab(&edge, ORANGE).flat();
    // the white bands that run round it
    for k in 0..3 {
        let v = (f64::from(k) / 3.0 + round).rem_euclid(1.0);
        let y0 = lerp(-58.0, 62.0, v);
        let line = |up: f64| (0..=6).map(move |j| (f64::from(j) / 3.0 - 1.0, up));
        let spot = |(q, up): (f64, f64)| {
            let y = (y0 + 17.0 * q + up).clamp(-50.0, 58.0);
            (q * wide(y), y)
        };
        let pts: Vec<(f64, f64)> = line(8.0)
            .map(spot)
            .chain(line(-8.0).map(spot).collect::<Vec<_>>().into_iter().rev())
            .collect();
        t.slab(&pts, [255.0, 244.0, 226.0]).flat();
    }
    // wet concrete hangs from its mouth, whichever way that looks
    for (x, long) in [(-20.0, 17.0), (-7.0, 30.0), (9.0, 21.0), (22.0, 12.0)] {
        let long = long * (1.0 + 0.25 * wave(1.3 * round + 0.05 * x));
        let (p, q) = (
            (x, -66.0),
            (x + long * dmath::sin(roll), -66.0 - long * dmath::cos(roll)),
        );
        t.taper(&[p, q], 4.5, 6.0, CONCRETE);
    }
    t.oval((0.0, -66.0), 33.0, 11.0, STEEL)
        .oval((0.0, -67.0), 25.0, 7.0, CONCRETE)
        .dot((-64.0, -6.0), 9.0, BLACK)
        .dot((64.0, -6.0), 9.0, BLACK);
    fx.tool(t);
}

/// Half a side of the cube.
const SIDE: f64 = 44.0;
/// How far the middle of the ball in it is from the cube's own, and how big that ball is.
const LOOKS: f64 = 29.0;
const CAST: f64 = 0.82;
/// How long it takes to tip over, beats.
const FALLS: f64 = 0.62;

/// The cube as it is at beat `b`: its middle, and its three ways as they were poured (the last one is the side where the one in it
/// looks out).
fn pose(s: &Scene, it: &Stay, b: f64, bare: P3) -> (P3, Ways) {
    let mut sides = ways((SIDE, SIDE, SIDE), 0.0, 0.0);
    let mut at = (bare.0, bare.1, bare.2 - MID + SIDE);
    for t in it.all("tips") {
        let &[from, to] = t.sq.as_slice() else { continue };
        let (p, q) = (s.at(from), s.at(to));
        // (round a corner it tips twice)
        let legs: Vec<((f64, f64), (f64, f64))> = if p.0 != q.0 && p.1 != q.1 {
            vec![(p, (q.0, p.1)), ((q.0, p.1), q)]
        } else {
            vec![(p, q)]
        };
        let each = FALLS / legs.len() as f64;
        for (i, (p, q)) in legs.iter().enumerate() {
            let from_b = t.b - FALLS + each * i as f64;
            let u = seg(b, from_b, from_b + each);
            if u <= 0.0 {
                break;
            }
            // heavy: slowly up onto its edge, and down it falls
            let turn = dmath::PI / 2.0 * (0.55 * u + 0.45 * dmath::pow(u, 5.0));
            let way = angle(*p, *q);
            let axis = (-dmath::sin(way), dmath::cos(way), 0.0);
            sides = sides.map(|w| turned(w, axis, turn));
            let far = dist(*p, *q);
            let (c, si) = (dmath::cos(turn), dmath::sin(turn));
            let ahead = SIDE * (1.0 - c + si) + (far - 2.0 * SIDE) * u;
            let here = polar(*p, way, ahead);
            if u < 1.0 || b < t.b + 0.05 {
                at = up(here, SIDE * (si + c));
            }
        }
    }
    (at, sides)
}

/// Where the one in the cube is: in its middle, looking out of the side it was poured with on top.
fn looks_out(at: P3, sides: &Ways) -> P3 {
    // (a little further when it lies on its side: half of it is to be seen then)
    let far = LOOKS + 17.0 * (1.0 - (sides[2].2 / SIDE).abs());
    let out = times(sides[2], far / SIDE);
    // (not when it lies on that)
    let k = 1.0 - seg(-out.2, 4.0, 20.0);
    moved(at, (out.0 * k, out.1 * k, out.2.max(-4.0)))
}

fn in_the_cube(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    let bare = s.mid(who);
    if b >= it.goes {
        // out it pops
        let u = b - it.goes;
        return Body {
            by: (0.0, 0.0, 74.0 * hop(u, 0.0, 0.8)),
            roll: 360.0 * eo(seg(u, 0.0, 0.8)) * f64::from(u8::from(u < 0.8)),
            ..Body::SAME
        };
    }
    let (at, sides) = pose(s, it, b, bare);
    let now = looks_out(at, &sides);
    let lands = it
        .all("tips")
        .fold(hop(b, 0.0, 0.3), |all, t| all + hop(b, t.b, t.b + 0.3));
    Body {
        by: (now.0 - bare.0, now.1 - bare.1, now.2 - bare.2 + 5.0 * lands),
        roll: dmath::atan2(sides[2].0, sides[2].2.abs().max(1e-6)) * 180.0 / dmath::PI,
        scale: CAST,
        ..Body::SAME
    }
}

fn cube(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&who) = it.came.who.first() else { return };
    if b < it.goes {
        // (the ball as it is drawn says where: it looks out of the cube)
        let ball = s.mid(who);
        let (_, sides) = pose(s, it, b, (0.0, 0.0, 0.0));
        let out = looks_out((0.0, 0.0, 0.0), &sides);
        let mid = moved(ball, (-out.0, -out.1, -out.2 + 0.06 * MID));
        solid_cube(fx, mid, &sides, Some(ball));
        for (i, t) in it.all("tips").enumerate() {
            let Some(&to) = t.sq.last() else { continue };
            let (foot, age) = (s.at(to), (b - t.b) * s.beat);
            fx.shock(foot, 120.0, seg(age, 0.0, 0.4), CONCRETE);
            fx.dust(foot, 78.0, seg(b, t.b, t.b + 1.0), u64::from(it.id) + i as u64);
            fx.flash(up(foot, 30.0), WHITE, 0.8, 100.0, age);
        }
        return;
    }
    let u = b - it.goes;
    let (age, foot) = (u * s.beat, s.foot_at(who, it.from + it.goes * s.beat));
    let cracked = it.all("cracks").next().is_some();
    let (speed, seed) = (if cracked { 330.0 } else { 150.0 }, it.id * 5);
    // the big pieces of its corners, and the small ones
    for i in 0..8u32 {
        let side = |bit: u32| if i >> bit & 1 == 1 { 1.0 } else { -1.0 };
        let from = moved(up(foot, SIDE), (side(0) * 24.0, side(1) * 24.0, side(2) * 22.0));
        let d = |k: u64| dice(seed, 10 * u64::from(i) + k);
        let by = (
            side(0) * speed * (0.5 + 0.5 * d(0)),
            side(1) * speed * (0.5 + 0.4 * d(1)),
            speed * (0.8 + 0.5 * side(2) + 0.5 * d(2)),
        );
        let k = 1.0 - ei(seg(u, 1.1, 1.6));
        let (q, spun) = thrown(from, by, 17.0, age);
        if k > 0.02 && (fx.over_boards((q.0, q.1)) || q.2 > 20.0) {
            let half = times((24.0, 22.0, 21.0), k * (0.75 + 0.35 * d(3)));
            block(fx, q, &ways(half, 5.0 * spun * side(1), 7.0 * spun * side(0)), CONCRETE);
        }
    }
    rubble(fx, up(foot, SIDE), 8, 20.0, 1.2 * speed, CONCRETE, age, 0.8, seed);
    cloud(
        fx,
        up(foot, 40.0),
        92.0,
        12,
        [226.0, 226.0, 232.0],
        seg(u, 0.0, 1.3),
        seed,
    );
    if cracked {
        fx.star(up((foot.0, foot.1 + 20.0), 70.0), 100.0, WHITE, age, u64::from(it.id));
        fx.shock(foot, 170.0, seg(age, 0.0, 0.42), WHITE);
        fx.flash(up(foot, 70.0), WHITE, 1.8, 170.0, age);
    }
}

/// A cube of concrete, its middle at `at`; the `ball` is cast into the face the last of its `sides` leads to.
fn solid_cube(fx: &mut Fx, at: P3, sides: &Ways, ball: Option<P3>) {
    // what the one in it hides, and what hides that one
    let mut behind_it: Vec<Part> = Vec::new();
    let mut before_it: Vec<Part> = Vec::new();
    let open = times(sides[2], 1.0 / SIDE);
    let flat = |form: Form, col: V3| Part {
        form,
        col,
        finish: Finish::Flat,
    };
    // where the ball comes out of that face: a ring so far from its middle
    let far = LOOKS + 17.0 * (1.0 - open.2.abs());
    let deep = (SIDE - far).abs() / (CAST * MID);
    let ring = CAST * MID * (1.0 - deep * deep).max(0.0).sqrt() / SIDE;
    for (n, (out, face)) in faces(at, sides, CONCRETE).into_iter().enumerate() {
        let is_open = dist3(out, sides[2]) < 1.0;
        // (looking out on top it is only behind the front; out of the front nothing hides it; otherwise all of the cube does, but
        // never the side it looks out of, as long as one sees that)
        let to = if (is_open && nearness(open) > 0.0)
            || (open.2 > 0.6 && out.1 < 0.5 * SIDE)
            || (open.2 <= 0.6 && open.1 > 0.5)
        {
            &mut behind_it
        } else {
            &mut before_it
        };
        // which two ways this face runs
        let runs: Vec<P3> = sides
            .iter()
            .copied()
            .filter(|w| (w.0 * out.0 + w.1 * out.1 + w.2 * out.2).abs() < 1.0)
            .collect();
        let (col, mid) = (face.col, moved(at, out));
        // (first as it is, for its shadow, and then all in one colour)
        to.push(face.clone());
        to.push(Part {
            finish: Finish::Flat,
            ..face
        });
        let &[u, v] = runs.as_slice() else { continue };
        let on_it = |x: f64, y: f64| moved(moved(mid, times(u, x)), times(v, y));
        // the seams the boards of its mould have left, grains, and a crack that runs in from its edge
        let line = |pts: &[(f64, f64)]| pts.iter().map(|&(x, y)| on_it(x, y)).collect::<Vec<P3>>();
        for y in [-0.34, 0.33] {
            to.push(flat(
                Form::Rod(line(&[(-0.96, y), (0.96, y)]), 1.3, 1.3),
                mix(col, INK, 0.22),
            ));
        }
        if !is_open {
            for i in 0..7u64 {
                let d = |k: u64| dice(61 + n as u32, 5 * i + k);
                let (x, y) = (1.7 * d(0) - 0.85, 1.7 * d(1) - 0.85);
                let grain = if i % 3 == 0 { WHITE } else { INK };
                to.push(flat(Form::Dot(on_it(x, y), 1.5 + 1.3 * d(2)), mix(col, grain, 0.36)));
            }
            let k = if n % 2 == 0 { 1.0 } else { -1.0 };
            let crack = [(0.52, 0.97), (0.38, 0.66), (0.56, 0.42), (0.40, 0.16)].map(|(x, y)| (k * x, y));
            to.push(flat(Form::Rod(line(&crack), 2.2, 0.8), mix(col, INK, 0.62)));
            // (and a corner is gone)
            let chip = [(-0.98, -0.98), (-0.56, -0.98), (-0.66, -0.76), (-0.98, -0.60)].map(|(x, y)| (k * x, y));
            to.push(flat(Form::Poly(line(&chip)), mix(col, INK, 0.36)));
        }
        let edge =
            [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].map(|(x, y)| (0.98 * x, 0.98 * y));
        to.push(flat(Form::Rod(line(&edge), 2.2, 2.2), mix(col, INK, 0.55)));
        if is_open && ball.is_some() {
            // the front of that face hides the foot of the ball, and a lumpy collar of it has crept up the glass
            if open.2 > 0.9 {
                let mut front: Vec<(f64, f64)> = (0..=10)
                    .map(|i| dmath::PI * f64::from(i) / 10.0)
                    .map(|a| (-ring * dmath::cos(a), ring * dmath::sin(a)))
                    .collect();
                front.extend([(0.96, 0.0), (0.96, 0.96), (-0.96, 0.96), (-0.96, 0.0)]);
                let (right, near) = ((u.0 > 0.5 * SIDE) as u8, (v.1 > 0.5 * SIDE) as u8);
                if (right, near) == (1, 1) {
                    before_it.push(flat(Form::Poly(line(&front)), col));
                }
            }
            for i in 0..19u64 {
                let a = dmath::TAU * (i as f64 + 0.5 * dice(72, i)) / 19.0;
                let (x, y) = ((ring + 0.03) * dmath::cos(a), (ring + 0.03) * dmath::sin(a));
                let p = on_it(x, y);
                let lump = Part {
                    form: Form::Dot(p, 4.6 + 5.4 * dice(71, i)),
                    col: mix(col, WHITE, 0.10),
                    finish: Finish::Plain,
                };
                let near = nearness(moved(times(u, x), times(v, y))) > 0.0;
                if near || open.1 > 0.5 {
                    before_it.push(lump);
                } else {
                    behind_it.push(lump);
                }
            }
        }
    }
    let ball = ball.unwrap_or(at);
    for (parts, near) in [(behind_it, 7.0), (before_it, -5.0)] {
        if !parts.is_empty() {
            fx.air(behind(ball, near), What::Body(parts));
        }
    }
}

fn dist3(p: P3, q: P3) -> f64 {
    ((p.0 - q.0) * (p.0 - q.0) + (p.1 - q.1) * (p.1 - q.1) + (p.2 - q.2) * (p.2 - q.2)).sqrt()
}

// ---- CLICK CLACK

/// How high its rails are, and how long the strings: a ball hangs just over the boards.
const RAIL: f64 = 212.0;
const STRING: f64 = 146.0;
/// How big a ball in it is.
const HUNG: f64 = 0.8 * MID;
/// Half as long and as deep as its frame is.
const FRAME: (f64, f64) = (184.0, 44.0);
/// When the frame stands, when all of them hang in it, and when the strings let go.
const STANDS: f64 = -3.1;
const HANG: f64 = -2.55;
const LETS_GO: f64 = 1.05;

/// The toy: the floor point under its middle, and at which end it is struck (-1 the left one).
struct Cradle {
    at: (f64, f64),
    side: f64,
}

impl Cradle {
    fn of(s: &Scene, me: usize, hung: &[usize], one: f64) -> Cradle {
        let feet: Vec<(f64, f64)> = hung.iter().map(|&v| s.foot_at(v, one - 4.0 * s.beat)).collect();
        let n = feet.len().max(1) as f64;
        let mean = feet.iter().fold((0.0, 0.0), |m, p| (m.0 + p.0 / n, m.1 + p.1 / n));
        let (x0, x1) = (s.geo.x0, s.geo.x0 + f64::from(s.geo.cols) * Geo::SQ);
        let x = mean
            .0
            .clamp((x0 + 250.0).min(0.5 * (x0 + x1)), (x1 - 250.0).max(0.5 * (x0 + x1)));
        let mine = s.foot_at(me, one);
        // in a row where nobody else stands and all of it is to be seen, the nearer the better
        let row = |r: u8| (x, (f64::from(r) + 0.5) * Geo::SQ);
        let bad = |q: (f64, f64)| {
            let hidden = (RAIL + 14.0 - headroom(s, up(q, 0.0))).max(0.0);
            let mine = if (mine.0 - q.0).abs() < 250.0 && (mine.1 - q.1).abs() < 70.0 {
                260.0
            } else {
                0.0
            };
            8.0 * hidden + mine + (q.1 - mean.1).abs()
        };
        let at = (0..s.geo.rows)
            .map(row)
            .min_by(|a, b| bad(*a).total_cmp(&bad(*b)))
            .unwrap_or(mean);
        let side = if mine.0 <= mean.0 { -1.0 } else { 1.0 };
        Cradle { at, side }
    }

    /// Where ball `i` (0 is the one that strikes, 4 the one that flies) is with its string at angle `swung`.
    fn ball(&self, i: usize, swung: f64) -> P3 {
        let x = self.at.0 + self.side * 2.0 * HUNG * (2.0 - i as f64);
        (
            x + self.side * STRING * dmath::sin(swung),
            self.at.1,
            RAIL - STRING * dmath::cos(swung),
        )
    }

    /// How far the string of ball `i` has swung out at beat `b`: the first one is pulled up, strikes, and from then on the two
    /// ends take turns.
    fn swung(&self, i: usize, b: f64) -> f64 {
        let half = |a: f64, far: f64| far * hop(b, a, a + 1.0);
        let rattle = 0.05
            * [-2.0, -1.0, 0.0, 1.0]
                .iter()
                .map(|&c| dmath::exp(-5.0 * (b - c).max(0.0)) * f64::from(u8::from(b >= c)) * wave(3.0 * (b - c)))
                .sum::<f64>();
        match i {
            0 if b < -2.0 => 0.85 * eo(seg(b, HANG, -2.32)) * (1.0 - ei(seg(b, -2.32, -2.0))),
            0 => half(-1.0, 0.92),
            4 => -half(-2.0, 0.75) - half(0.0, 1.05),
            _ => rattle,
        }
    }

    fn now(&self, i: usize, b: f64) -> P3 {
        let (x, y, h) = self.ball(i, self.swung(i, b));
        (x, y, h + self.lifted(b))
    }

    /// How high the frame still, or again, is over the boards.
    fn lifted(&self, b: f64) -> f64 {
        620.0 * (1.0 - ei(seg(b, -3.95, STANDS)))
            + 14.0 * hop(b, STANDS, STANDS + 0.3)
            + 640.0 * ei(seg(b, LETS_GO + 0.15, 2.1))
    }
}

/// Which places the enemies hang in, the nearest one at the end that flies.
const PLACES: [usize; 3] = [4, 3, 2];

fn hung_up(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(told) = p.told("frame") else { return Body::SAME };
    let Some(i) = told.who.iter().position(|&v| v == who) else {
        return Body::SAME;
    };
    let cradle = Cradle::of(s, p.who, &told.who, p.one);
    let (place, bare) = (PLACES[i.min(2)], s.mid(who));
    // up it goes into its string, and at the end down again
    let up_there = eo(seg(b, STANDS - 0.1, HANG));
    let falls = seg(b, LETS_GO, LETS_GO + 0.75);
    let swung = cradle.swung(place, b.min(LETS_GO));
    let (x, y, h) = cradle.ball(place, swung);
    let k = up_there * (1.0 - eo(falls));
    let drop = up_there * (1.0 - falls * falls);
    Body {
        by: (
            (x - bare.0) * k,
            (y - bare.1) * k,
            (h - bare.2) * drop + 60.0 * hop(b, STANDS - 0.1, HANG),
        ),
        roll: -cradle.side * swung * 55.0 * (1.0 - falls),
        squash: {
            let click = [-2.0, -1.0, 0.0, 1.0]
                .iter()
                .map(|&c| hop(b, c - 0.03, c + 0.22))
                .sum::<f64>();
            let lands = hop(b, LETS_GO + 0.7, LETS_GO + 1.1);
            (1.0 - 0.2 * click + 0.2 * lands, 1.0 + 0.14 * click - 0.25 * lands)
        },
        scale: 1.0 - 0.2 * k,
        ring: 1.0 - 0.5 * k,
        ..Body::SAME
    }
}

fn click_clack(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    if !(-3.95..2.1).contains(&b) {
        return;
    }
    let Some(told) = p.told("frame") else { return };
    let cradle = Cradle::of(s, p.who, &told.who, p.one);
    let (at, high) = (cradle.at, cradle.lifted(b));
    let shakes = 5.0 * (hop(b, 0.0, 0.25) - hop(b, 0.2, 0.45)) * cradle.side;
    let post = |x: f64, y: f64, h: f64| (at.0 + x * FRAME.0 + shakes * h / RAIL, at.1 + y * FRAME.1, h + high);
    let tube = |fx: &mut Fx, p: P3, q: P3| fx.pipe(&[(p, 8.0), (between(p, q, 0.5), 8.0), (q, 8.0)], STEEL, 0.34);
    // its foot, the legs at the back, then those in front, and the rails on top
    let plate = up(at, 7.0 + high);
    let mut foot: Vec<Part> = faces(plate, &ways((FRAME.0 + 26.0, FRAME.1 + 16.0, 7.0), 0.0, 0.0), BLACK)
        .into_iter()
        .map(|f| f.1)
        .collect();
    foot.push(Part {
        form: Form::Poly(
            [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)]
                .map(|(x, y)| moved(plate, (x * (FRAME.0 + 8.0), y * (FRAME.1 + 2.0), 7.4)))
                .to_vec(),
        ),
        col: mix(BLACK, WHITE, 0.22),
        finish: Finish::Flat,
    });
    fx.air(moved(plate, (0.0, -70.0, 0.0)), What::Body(foot));
    for y in [-1.0, 1.0] {
        for x in [-1.0, 1.0] {
            tube(fx, post(x, y, 12.0), post(x, y, RAIL));
        }
        tube(fx, post(-1.0, y, RAIL), post(1.0, y, RAIL));
    }
    // the crane that has brought it
    for x in [-0.55, 0.55] {
        let q = post(x, 0.0, RAIL);
        if b < STANDS + 0.6 || b > LETS_GO + 0.1 {
            let away = 460.0 * ei(seg(b, STANDS + 0.05, STANDS + 0.6)) * f64::from(u8::from(b < 0.0));
            hook(fx, moved(q, (0.0, 0.0, 6.0 + away)));
        }
    }
    // five of them on their strings: black steel, but for those who were not asked
    for i in 0..5 {
        let hung = PLACES
            .iter()
            .position(|&k| k == i)
            .and_then(|k| told.who.get(k))
            .copied();
        let ball = match hung {
            Some(v) if !s.there(v) => continue,
            Some(_) if !(HANG..LETS_GO).contains(&b) => continue,
            Some(v) => s.mid(v),
            None => cradle.now(i, b),
        };
        let x = cradle.ball(i, 0.0).0 + shakes;
        for y in [-1.0, 1.0] {
            let rail = (x, at.1 + y * FRAME.1, RAIL + high);
            let hold = between(ball, rail, 0.92 * HUNG / dist3(ball, rail).max(1.0));
            fx.pipe(&[(rail, 2.2), (hold, 2.2)], [240.0, 240.0, 250.0], 0.0);
        }
        if hung.is_none() {
            let mut t = Tool::sized(Place::facing(ball, 0.0), HUNG / MID);
            t.dot((0.0, 0.0), MID, BLACK)
                .oval((-3.0, 4.0), 31.0, 29.0, mix(BLACK, WHITE, 0.14))
                .flat()
                .oval((-14.0, 17.0), 12.0, 8.0, [236.0, 240.0, 255.0])
                .flat()
                .oval((12.0, -20.0), 10.0, 5.0, mix(BLACK, WHITE, 0.4))
                .flat();
            fx.tool(t);
        }
    }
    fx.dust(at, 150.0, seg(b, STANDS, STANDS + 0.9), u64::from(p.sn));
    // click, clack: where one end strikes, and where the other one leaves
    for t in p.all("click") {
        let u = b - t.b;
        if !(0.0..0.8).contains(&u) {
            continue;
        }
        let first = (t.n as u32).is_multiple_of(2);
        let (size, age) = ([0.8, 0.95, 1.5, 0.6][(t.n as usize).min(3)], u * s.beat);
        let (i, j) = if first { (0, 1) } else { (4, 3) };
        let q = between(cradle.ball(i, 0.0), cradle.ball(j, 0.0), 0.5);
        let col = if first { GOLD } else { [120.0, 220.0, 255.0] };
        fx.star(moved(q, (0.0, 34.0, 10.0)), 62.0 * size, col, age, t.n as u64);
        fx.sparks(q, col, 14, age, t.n as u64);
        fx.flash(q, col, 1.6 * size, 150.0, age);
        let r = seg(u, 0.0, 0.5);
        if r < 1.0 {
            let mut lines = Tool::new(Place::facing(moved(q, (0.0, 50.0, 50.0)), 0.0));
            for k in 0..8 {
                let a = dmath::TAU * (f64::from(k) + 0.5) / 8.0;
                let (r0, r1) = (30.0 + 46.0 * size * eo(r), 44.0 + 62.0 * size * eo(r));
                lines
                    .taper(
                        &[polar((0.0, 0.0), a, r0), polar((0.0, 0.0), a, r1)],
                        1.5,
                        4.5 * (1.0 - r) + 0.5,
                        WHITE,
                    )
                    .flat();
            }
            fx.tool(lines);
        }
        for &v in told.who.iter().filter(|&&v| s.there(v)) {
            fx.glow(s.mid(v), 60.0, col, 0.5 * (1.0 - r));
        }
        if t.n == 2.0 {
            fx.shock(at, 240.0, seg(age, 0.0, 0.5), GOLD);
        }
    }
    if b > LETS_GO {
        for &v in &told.who {
            fx.dust(s.foot(v), 60.0, seg(b, LETS_GO + 0.75, LETS_GO + 1.6), v as u64);
        }
    }
}
