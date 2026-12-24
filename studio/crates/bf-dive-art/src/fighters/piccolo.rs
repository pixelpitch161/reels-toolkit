//! Piccolo, the sharpshooter: a disco ball shot off its cable, a shooting gallery with tin ducks, a seat high over the band, and a
//! floor of glass.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => crack_shot(fx, s, p, b),
        Slot::Lv2 => fair_game(fx, s, p, b),
        Slot::Lv3 => over_the_band(fx, s, p, b),
        Slot::Low => glass_shatter(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "belt" => belt_runs(fx, s, it, b),
        "perch" => up_there(fx, s, it, b),
        "glass" => glass_lies(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => under_the_ball(s, p, b, who),
        Slot::Lv2 => shot_flat(s, p, b, who),
        Slot::Lv3 => leaps(s, p, b, who),
        Slot::Low => cracked(p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "belt" => tipped(s, it, b, who),
        "perch" => sits(s, it, b, who),
        _ => Body::SAME,
    }
}

// ---- the shot

const LEMON: V3 = [255.0, 236.0, 70.0];
const STEEL: V3 = [150.0, 162.0, 186.0];
/// How its pipe lies in its ball: its angle on the screen, degrees, down to the right.
const LIES: f64 = 38.0;

/// It takes aim at whatever it shoots at (when, and at what), and every shot kicks it back.
fn aims(mid: P3, b: f64, (at, to): (f64, P3)) -> Body {
    let (dx, dy) = (to.0 - mid.0, 0.707 * (to.1 - mid.1 - to.2 + mid.2));
    let way = dmath::atan2(dy, dx);
    // (its pipe has two ends; and a ball's roll goes against the clock)
    let turn = (LIES - way * 180.0 / dmath::PI + 90.0).rem_euclid(180.0) - 90.0;
    let k = eo(seg(b, at - 0.85, at - 0.35)) * (1.0 - ei(seg(b, at + 0.45, at + 1.0)));
    let kick = hop(b, at - 0.02, at + 0.45);
    Body {
        roll: turn * k,
        by: (-17.0 * dmath::cos(way) * kick, 0.0, 17.0 * dmath::sin(way) * kick),
        squash: (1.0 + 0.1 * kick, 1.0 - 0.1 * kick),
        ..Body::SAME
    }
}

/// A shot from the ball at `mid` to `to`, a line as thin as a hair, `b` beats after it was fired.
fn shot(fx: &mut Fx, s: &Scene, mid: P3, to: P3, b: f64) {
    let Some(u) = after(b, 0.0, 0.55) else { return };
    let far = dist((mid.0, mid.1 - mid.2), (to.0, to.1 - to.2)).max(1.0);
    let muzzle = behind(between(mid, to, (50.0 / far).min(1.0)), -30.0);
    fx.beam(muzzle, to, 7.0 * (1.0 - u) + 1.5, LEMON, 1.0 - ei(u));
    fx.star(muzzle, 26.0, WHITE, b * s.beat, 7);
}

// ---- Crack shot

/// The colours that flash up in the mirrors.
const LIGHTS: [V3; 4] = [[255.0, 96.0, 190.0], LEMON, [90.0, 230.0, 255.0], [170.0, 120.0, 255.0]];
const MIRROR: V3 = [70.0, 78.0, 112.0];
/// How big the disco ball is.
const DISCO: f64 = 60.0;
/// When its cable is shot through, and when it falls.
const TING: f64 = -1.0;
const DROPS: f64 = -0.42;

/// How high over the boards at `p` the picture's top bar begins (the ability has no ribbon with its name).
fn roof(s: &Scene, p: (f64, f64)) -> f64 {
    /// The bar's foot on the screen.
    const BAR: f64 = 142.0;
    let (x, y, _) = s.geo.whole();
    let view = s.geo.view((x, y, 1.0), (0.0, 0.0));
    let row = |h: f64| view.to_screen(p.0, p.1, h).1;
    200.0 * (row(0.0) - BAR) / (row(0.0) - row(200.0))
}

/// A disco ball `r` big at `at`, gone round `spin` times; `half`: only the upper half of it, broken off.
fn disco(fx: &mut Fx, at: P3, r: f64, roll: f64, spin: f64, half: bool, seed: u32) {
    /// The mirrors go round in rows, this wide.
    const STEP: f64 = dmath::PI / 6.0;
    const HALF: f64 = dmath::PI / 2.0;
    if r < 4.0 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll));
    t.rod((0.0, 0.9 * r), (0.0, 1.14 * r), 0.15 * r, STEEL);
    if half {
        let mut rim: Vec<(f64, f64)> = (0..=12)
            .map(|i| polar((0.0, 0.0), f64::from(i) * dmath::PI / 12.0, r))
            .collect();
        rim.extend((1..8).map(|i| {
            (
                lerp(-r, r, f64::from(i) / 8.0),
                if i % 2 == 0 { 0.1 * r } else { -0.2 * r },
            )
        }));
        t.slab(&rim, MIRROR);
    } else {
        t.oval((0.0, 0.0), r, r, MIRROR);
    }
    let turned = spin * 12.0;
    let spot = |lon: f64, lat: f64| (0.96 * r * dmath::cos(lat) * dmath::sin(lon), 0.96 * r * dmath::sin(lat));
    for row in if half { 3 } else { 0 }..6u32 {
        let lat = (f64::from(row) - 2.5) * STEP;
        for k in -4..=4 {
            let lon = STEP * (f64::from(k) + turned.rem_euclid(1.0));
            let (a, z) = ((lon - 0.42 * STEP).max(-HALF), (lon + 0.42 * STEP).min(HALF));
            if z - a < 0.08 {
                continue;
            }
            let (low, high) = (lat - 0.41 * STEP, lat + 0.41 * STEP);
            // (each its own light; a few flash up in colour as they come by)
            let n = (i64::from(k) - turned.floor() as i64).rem_euclid(12) as u64;
            let d = dice(seed + 31 * row, n);
            let shade = 0.55 + 0.45 * dmath::cos(lon + 0.6) * dmath::cos(lat - 0.5);
            let col = if d > 0.74 {
                LIGHTS[(n as usize + row as usize) % 4]
            } else {
                mix(MIRROR, WHITE, (0.35 + 0.9 * d) * shade)
            };
            t.slab(&[spot(a, low), spot(z, low), spot(z, high), spot(a, high)], col)
                .flat();
        }
    }
    fx.tool(t);
}

/// A splinter of a mirror or of glass, `r` long.
fn splinter(fx: &mut Fx, at: P3, r: f64, roll: f64, col: V3) {
    let mut t = Tool::sized(Place::facing(at, roll), r / 20.0);
    t.slab(&[(-9.0, -9.0), (10.0, -5.0), (2.0, 20.0)], col)
        .slab(&[(-6.0, -6.0), (1.0, -5.0), (1.0, 14.0)], mix(col, WHITE, 0.7))
        .flat();
    fx.tool(t);
}

fn crack_shot(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((&q, &foe)) = p.told("ball").and_then(|t| Some((t.sq.first()?, t.who.first()?))) else {
        return;
    };
    let (foot, age, seed) = (s.at(q), b * s.beat, p.sn * 7);
    // (in the back row there is only room for a smaller one, half behind its head)
    let room = roof(s, foot);
    let r = (0.36 * (room - 62.0)).clamp(44.0, DISCO);
    let hangs = (room - 1.55 * r).min(285.0);
    if (-3.5..0.0).contains(&b) {
        // down it comes on its cable, and swings
        let down = spring(seg(b, -3.4, -2.6));
        let falls = ei(seg(b, DROPS, 0.0));
        let swings = 26.0 * wave(0.5 * b) * (1.0 - 0.7 * seg(b, TING, DROPS));
        let shakes = 3.0 * wave(9.0 * b) * there(b, TING, DROPS + 0.1, 0.05);
        let h = lerp(hangs + 420.0 * (1.0 - down), 96.0, falls);
        let at = (foot.0 + swings * (1.0 - falls) + shakes, foot.1 + 6.0, h);
        let at = if r < DISCO {
            behind(at, 60.0 * (1.0 - falls))
        } else {
            at
        };
        let lean = -0.012 * swings;
        disco(fx, at, r, lean, 0.16 * b + 0.8 * falls, false, 5);
        let knot = |up: f64| (at.0 + 0.18 * swings * up / 100.0, at.1, at.2 + 1.1 * r + up);
        let cut = seg(b, TING, TING + 0.3);
        let rope = |fx: &mut Fx, a: P3, z: P3| fx.pipe(&[(a, 4.0), (z, 4.0)], [60.0, 58.0, 78.0], 0.4);
        if b < TING {
            rope(fx, knot(0.0), (foot.0, at.1, at.2 + 560.0));
        } else {
            // the stump, and the rest whips up
            rope(fx, knot(0.0), knot(20.0));
            if cut < 1.0 {
                let end = (at.0 + 40.0 * bump(cut), at.1, h + 1.1 * r + 40.0 + 420.0 * ei(cut));
                rope(fx, end, (foot.0, at.1, h + 640.0));
            }
        }
        shot(fx, s, s.mid(p.who), knot(26.0), b - TING);
        fx.star(knot(26.0), 40.0, WHITE, (b - TING) * s.beat, seed.into());
        fx.sparks(knot(26.0), LEMON, 12, (b - TING) * s.beat, seed.into());
        // its lights go round over the boards
        let k = there(b, -3.0, 0.1, 0.35);
        for i in 0..12u32 {
            let way = f64::from(i) * dmath::TAU / 12.0 + 0.9 * b;
            let far = if i % 2 == 0 { 105.0 } else { 185.0 };
            let spot = polar(foot, way, far);
            if fx.over_boards(spot) {
                fx.light().disc(spot, 13.0, LIGHTS[i as usize % 4], 0.55 * k);
                fx.pool(spot, 27.0, LIGHTS[i as usize % 4], 0.9 * k);
            }
        }
        fx.lit(at, WHITE, 0.9 * k, 120.0);
        // where it is going to come down
        fx.floor().disc(foot, 0.9 * r * falls, INK, 0.4 * falls);
        return;
    }
    if b < 0.0 {
        return;
    }
    // CRASH
    let top = up((foot.0, foot.1 + 4.0), 92.0);
    fx.blow(top, None, WHITE, 1.7, age, seed.into());
    fx.star(top, 66.0, LEMON, age - 0.03, u64::from(seed) + 1);
    fx.shock(foot, 170.0, seg(age, 0.0, 0.45), [200.0, 226.0, 255.0]);
    fx.sparks(top, LEMON, 26, age, u64::from(seed) + 2);
    let mirrors = [WHITE, [186.0, 204.0, 236.0], LEMON, [120.0, 226.0, 255.0]];
    for i in 0..22u32 {
        let d = |k: u64| dice(seed + i, k);
        let Some(u) = after(b, 0.0, 1.0 + 0.7 * d(0)) else {
            continue;
        };
        let way = (f64::from(i) + d(1)) * dmath::TAU / 22.0;
        let far = lerp(24.0, 90.0 + 130.0 * d(2), eo(1.3 * u));
        // (up, down, and there it lies)
        let h = (92.0 + 160.0 * d(3) * u * 2.4 - 330.0 * u * u).max(7.0);
        let left = 1.0 - ei(seg(u, 0.8, 1.0));
        let spin = if h > 7.0 { 9.0 * u * (d(4) - 0.5) } else { 4.0 * d(4) };
        splinter(
            fx,
            up(polar(foot, way, far), h),
            (15.0 + 13.0 * d(5)) * left,
            spin,
            mirrors[i as usize % 4],
        );
    }
    // the ones that fly over to those beside it
    let hits = p.told("ball").map_or(&[][..], |t| &t.who[1..]);
    for (i, &v) in hits.iter().enumerate() {
        const FLIES: f64 = 0.25;
        let to = s.mid(v);
        if (0.0..FLIES).contains(&b) {
            let fly = Throw::new(top, to, 30.0);
            fx.trail(&fly.trail(b / FLIES, 0.8), 20.0, WHITE, 0.9);
            splinter(fx, fly.at(b / FLIES), 34.0, 9.0 * b, mirrors[1]);
        }
        let (at, way) = s.side(v, foot);
        fx.blow(
            at,
            Some(way),
            LIGHTS[2],
            0.8,
            (b - FLIES) * s.beat,
            u64::from(seed) + 9 + i as u64,
        );
    }
    // what is left of it sits on its head like a hat, until it slips off
    let slips = ei(seg(b, 1.35, 1.75));
    if slips < 1.0 {
        let (x, y, h) = s.top(foe);
        let tilt = 0.24 * wave(0.75 * b) * (1.0 - seg(b, 0.2, 1.2)) + 1.6 * slips;
        let at = (x + 60.0 * slips, y, h - 22.0 - 40.0 * slips);
        disco(fx, behind(at, -34.0), 52.0 * (1.0 - 0.8 * slips), tilt, 0.1, true, 5);
    }
    dizzy(fx, s.top(foe), 0.6 * b, there(b, 0.35, 1.9, 0.2), LEMON);
}

fn under_the_ball(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("ball") else { return Body::SAME };
    if who == p.who {
        let foot = s.at(t.sq[0]);
        return aims(s.mid(who), b, (TING, up(foot, 330.0)));
    }
    if t.who.first() == Some(&who) {
        // it looks up, makes itself small, and gets it on the head
        let looks = there(b, TING + 0.1, 0.0, 0.25);
        let (flat, small) = (hop(b, -0.02, 0.55), 0.5 * hop(b, DROPS - 0.1, 0.02));
        return Body {
            roll: -16.0 * looks + 18.0 * wave(0.75 * b) * seg(b, 0.0, 0.1) * (1.0 - seg(b, 0.2, 1.7)),
            squash: (1.0 + 0.4 * flat + 0.12 * small, 1.0 - 0.5 * flat - 0.24 * small),
            ..Body::SAME
        };
    }
    if t.who.contains(&who) {
        let u = b - 0.2;
        return Body {
            roll: 22.0 * wave(1.2 * u) * seg(u, 0.0, 0.05) * (1.0 - seg(u, 0.1, 1.0)),
            ..Body::SAME
        };
    }
    Body::SAME
}

// ---- FAIR GAME

const RED: V3 = [230.0, 40.0, 56.0];
const CREAM: V3 = [255.0, 246.0, 226.0];
const DUCK: V3 = [255.0, 204.0, 40.0];
const BEAK: V3 = [255.0, 122.0, 34.0];
/// How long the belt takes for a square, in beats.
const JERK: f64 = 0.35;

/// The shooting gallery along a row of the stage.
struct Gallery<'a> {
    /// Its squares, in the order they move.
    row: &'a [Sq],
    /// Whose it is.
    by: usize,
    /// How far its posts are up, and how many of its bulbs burn.
    up: f64,
    lit: f64,
    /// How many squares it has moved on.
    moved: f64,
}

impl Gallery<'_> {
    /// Which way it moves: 1 to the right, -1 to the left.
    fn way(&self) -> f64 {
        match self.row {
            [first, .., last] if last.c < first.c => -1.0,
            _ => 1.0,
        }
    }

    fn draw(&self, fx: &mut Fx, s: &Scene, b: f64) {
        let Some(&first) = self.row.first() else { return };
        let (n, way, y) = (self.row.len(), self.way(), s.at(first).1);
        let goes = self.moved.rem_euclid(1.0);
        // the belt, with an arrow on every square, and stripes along both its edges
        for &q in self.row {
            let (x, _) = s.at(q);
            let x0 = x - 50.0;
            let mut pen = fx.floor();
            pen.rect(x0, y - 44.0, 100.0, 88.0, [84.0, 16.0, 40.0], 0.9 * self.up);
            for edge in [y - 46.0, y + 38.0] {
                pen.rect(x0, edge, 100.0, 9.0, CREAM, self.up);
                let from = x0 + 100.0 * (way * goes).rem_euclid(1.0);
                for k in [-1.0, 0.0] {
                    let (a, z) = ((from + 100.0 * k).max(x0), (from + 100.0 * k + 50.0).min(x0 + 100.0));
                    if z > a {
                        pen.rect(a, edge, z - a, 9.0, RED, self.up);
                    }
                }
            }
            let tip = x + way * 100.0 * goes;
            let at = |dx: f64, dy: f64| (tip + way * dx, y + dy);
            let arrow = [
                at(26.0, 0.0),
                at(4.0, 26.0),
                at(-16.0, 26.0),
                at(6.0, 0.0),
                at(-16.0, -26.0),
                at(4.0, -26.0),
            ];
            let left = 1.0 - bump(goes);
            pen.poly(&arrow, LEMON, 0.8 * self.up * left);
        }
        // the ducks ride along wherever nobody stands
        for i in 0..n {
            let on = i as f64 + self.moved;
            let slot = (on.floor() as i64).rem_euclid(n as i64) as usize;
            let x = |slot: usize| s.at(self.row[slot]).0;
            let (at, tips) = if slot + 1 < n {
                (lerp(x(slot), x(slot + 1), goes), 0.0)
            } else if goes < 0.5 {
                (x(slot) + way * 60.0 * goes, seg(goes, 0.0, 0.4))
            } else {
                (x(0) - way * 40.0 * (1.0 - goes), -seg(goes, 1.0, 0.55))
            };
            let near = s.nearest((at, y), 200.0, |_| false);
            let room = near.map_or(1.0, |f| seg(dist(s.foot(f), (at, y)), 52.0, 84.0));
            let bobs = 4.0 * hop(b.rem_euclid(1.0), 0.0, 0.35);
            duck(fx, (at, y + 4.0, bobs), self.up * room, way, tips);
        }
        // its posts, and the bulbs between them
        let (left, right) = self.row.iter().fold((f64::MAX, f64::MIN), |(a, z), &q| {
            let x = s.at(q).0;
            (a.min(x - 58.0), z.max(x + 58.0))
        });
        let high = 142.0 * self.up;
        for x in [left, right] {
            post(fx, (x, y - 8.0), high);
        }
        let wide = right - left;
        let many = (wide / 34.0).round().max(2.0) as u32;
        let mut t = Tool::new(Place::axis((left, y - 8.0, high), (1.0, 0.0, 0.0)));
        let hang = |u: f64| (wide * u, -17.0 * bump(u));
        for i in 0..8 {
            let u = f64::from(i) / 8.0;
            t.rod(hang(u), hang(u + 0.125), 1.6, [70.0, 50.0, 80.0]);
        }
        for i in 1..many {
            let u = f64::from(i) / f64::from(many);
            let (x, h) = hang(u);
            // (every other one burns, and they change on the half beat)
            let on = (i + (2.0 * b).floor().rem_euclid(2.0) as u32).is_multiple_of(2) && u <= self.lit;
            t.dot(
                (x, h - 7.0),
                7.5,
                if on {
                    [255.0, 236.0, 130.0]
                } else {
                    [176.0, 116.0, 50.0]
                },
            );
            if on {
                t.hot();
            }
        }
        if self.up > 0.05 {
            fx.tool(t);
        }
        fx.lit(
            ((left + right) / 2.0, y, 120.0),
            [255.0, 214.0, 120.0],
            0.8 * self.lit,
            0.4 * wide,
        );
        // every enemy on it is a target
        let mut had: Vec<usize> = Vec::new();
        while let Some(f) = s.nearest((left, y), 2.0 * wide, |f| had.contains(&f)) {
            had.push(f);
            let (foot, mid) = (s.foot(f), s.mid(f));
            let on_it = (foot.1 - y).abs() < 30.0 && (left..right).contains(&foot.0);
            if s.ring(f) != s.ring(self.by) && on_it {
                let r = s.ball(f).map_or(MID, |b| b.1);
                target(
                    fx,
                    behind(mid, 34.0),
                    68.0 * self.lit.min(1.0) * r / MID,
                    (r / MID).min(1.0),
                );
            }
        }
    }
}

/// A round tin target behind a ball.
fn target(fx: &mut Fx, at: P3, r: f64, _k: f64) {
    if r < 8.0 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.dot((0.0, 0.0), r, RED)
        .dot((0.0, 0.0), 0.86 * r, CREAM)
        .flat()
        .dot((0.0, 0.0), 0.73 * r, RED)
        .flat();
    fx.tool(t);
}

/// A post in red and white, `high`, with a ball of gold on it.
fn post(fx: &mut Fx, at: (f64, f64), high: f64) {
    if high < 6.0 {
        return;
    }
    let mut t = Tool::new(Place::axis(up(at, 0.0), (0.0, 0.0, 1.0)));
    t.rod((0.0, 0.0), (10.0, 0.0), 15.0, GOLD)
        .rod((8.0, 0.0), (high, 0.0), 9.5, CREAM);
    let mut x = 14.0;
    while x + 24.0 < high {
        t.slab(&[(x, -9.5), (x + 12.0, -9.5), (x + 22.0, 9.5), (x + 10.0, 9.5)], RED)
            .flat();
        x += 26.0;
    }
    t.dot((high + 8.0, 0.0), 14.0, GOLD).metal();
    fx.tool(t);
}

/// A tin duck, looking to the right (1) or to the left (-1), tipped over by so much.
fn duck(fx: &mut Fx, at: P3, size: f64, face: f64, tips: f64) {
    if size < 0.08 {
        return;
    }
    let f = face;
    let lies = tips.abs();
    let mut t = Tool::sized(
        Place::facing((at.0, at.1, at.2 - 18.0 * lies), 1.5 * f * tips),
        1.12 * size * (1.0 - 0.75 * lies),
    );
    t.rod((0.0, 0.0), (0.0, 18.0), 4.0, STEEL)
        .slab(&[(-f * 16.0, 26.0), (-f * 36.0, 46.0), (-f * 12.0, 42.0)], DUCK)
        .oval((0.0, 32.0), 25.0, 15.0, DUCK)
        .taper(&[(f * 24.0, 51.0), (f * 39.0, 48.0)], 5.5, 3.0, BEAK)
        .dot((f * 15.0, 52.0), 12.5, DUCK)
        .oval((-f * 4.0, 33.0), 13.0, 7.0, mix(DUCK, BEAK, 0.5))
        .flat()
        .dot((f * 19.0, 55.0), 3.4, INK);
    fx.tool(t);
}

fn fair_game(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    if let Some(t) = p.told("gallery").filter(|_| (-3.2..0.0).contains(&b)) {
        let gallery = Gallery {
            row: &t.sq,
            by: p.who,
            up: spring(seg(b, -3.1, -2.2)),
            lit: seg(b, -2.1, -1.1),
            moved: 0.0,
        };
        gallery.draw(fx, s, b);
        let row = t.sq.iter().map(|&q| s.at(q));
        for (i, at) in row.enumerate() {
            fx.dust(at, 46.0, seg(b, -3.1, -2.1), u64::from(p.sn) + i as u64);
        }
    }
    let Some(foe) = p.told("shot").and_then(|t| t.who.first().copied()) else {
        return;
    };
    let to = s.mid_at(foe, p.one);
    shot(fx, s, s.mid(p.who), to, b);
    // PING
    let age = b * s.beat;
    fx.blow((to.0, to.1 + 6.0, to.2 + 12.0), None, LEMON, 1.35, age, p.sn.into());
    if let Some(u) = after(b, 0.0, 0.7) {
        fx.ring3(up((to.0, to.1), 44.0), 40.0 + 96.0 * eo(u), 9.0, WHITE, 1.0 - u);
    }
    dizzy(fx, s.top(foe), 0.6 * b, there(b, 0.6, 1.9, 0.25), LEMON);
}

/// Flat on its back like a tin figure, and up again.
fn shot_flat(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(&foe) = p.told("shot").and_then(|t| t.who.first()) else {
        return Body::SAME;
    };
    if who == p.who {
        return aims(s.mid(who), b, (0.0, s.mid_at(foe, p.one)));
    }
    if who != foe {
        return Body::SAME;
    }
    falls_back(ei(seg(b, 0.0, 0.13)) * (1.0 - spring(seg(b, 0.55, 1.15))))
}

/// `k` of the way flat on its back.
fn falls_back(k: f64) -> Body {
    Body {
        squash: (1.0 + 0.1 * k, 1.0 - 0.82 * k),
        by: (0.0, -34.0 * k, 0.0),
        ..Body::SAME
    }
}

/// How far the belt has moved by beat `b`.
fn moved_on(it: &Stay, b: f64) -> f64 {
    it.all("moves").map(|t| eo(seg(b, t.b, t.b + JERK))).sum()
}

fn belt_runs(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let out = b - it.goes;
    let gallery = Gallery {
        row: &it.came.sq,
        by: it.by,
        up: 1.0 - ei(seg(out, 0.5, 1.2)),
        lit: 1.0 - seg(out, 0.0, 0.5),
        moved: moved_on(it, b),
    };
    gallery.draw(fx, s, b);
    let row = &it.came.sq;
    for t in it.all("moves") {
        // clack
        let (Some(&first), Some(&last)) = (t.sq.first(), t.sq.last()) else {
            continue;
        };
        let u = seg(b, t.b, t.b + 0.7);
        for q in [first, last] {
            fx.dust(s.at(q), 44.0, u, u64::from(it.id) + t.b as u64);
        }
        if t.n > 0.0 && !t.who.is_empty() {
            let at = up(s.at(last), 60.0);
            let way = if last.c < first.c { dmath::PI } else { 0.0 };
            fx.blow(at, Some(way), RED, 1.0, (b - t.b - 0.1) * s.beat, u64::from(it.id) * 3);
            if let Some(&v) = t.who.first() {
                dizzy(fx, s.top(v), 0.6 * b, there(b, t.b + 0.5, t.b + 1.7, 0.2), LEMON);
            }
        }
    }
    // it is packed up with a puff
    for (i, &q) in row.iter().enumerate() {
        cloud(
            fx,
            up(s.at(q), 24.0),
            40.0,
            4,
            SMOKE,
            seg(out, 0.9, 1.7),
            it.id + i as u32,
        );
    }
}

/// Whoever reaches the end tips over it, and comes up again at the other.
fn tipped(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let mut its = it.all("moves").filter(|t| t.who.contains(&who));
    let Some(t) = its.find(|t| (t.b..t.b + 1.2).contains(&b)) else {
        return Body::SAME;
    };
    let (Some(&first), Some(&last)) = (t.sq.first(), t.sq.last()) else {
        return Body::SAME;
    };
    let way = if last.c < first.c { -1.0 } else { 1.0 };
    let (u, mid) = (seg(b, t.b, t.b + 0.5), s.mid(who));
    if u < 0.5 {
        let ((x, y), k) = (s.at(last), ei(2.0 * u));
        return Body {
            by: (x + way * 46.0 * k - mid.0, y - mid.1, MID - 40.0 * k - mid.2),
            roll: -way * 100.0 * k,
            squash: (1.0, 1.0 - 0.6 * k),
            scale: 1.0 - 0.45 * k,
            ring: 1.0 - k,
            ..Body::SAME
        };
    }
    let ((x, y), k) = (s.at(first), spring(seg(b, t.b + 0.25, t.b + 0.95)));
    let there = 1.0 - seg(b, t.b + 0.9, t.b + 1.2);
    Body {
        by: ((x - mid.0) * there, (y - mid.1) * there, (MID - mid.2) * there),
        ..falls_back(1.0 - k)
    }
}

// ---- OVER THE BAND

/// How small it is up there.
const TINY: f64 = 0.58;
/// When it leaps, and when it sits.
const LEAP: (f64, f64) = (-3.1, -2.2);

/// The middle of its ball on its ledge on the LED wall, right of the ribbon with the move's name, when it shoots at somebody on
/// square `q`.
fn seat(s: &Scene, q: Option<&Sq>) -> P3 {
    let w = s.geo.wall();
    let at = |u: f64| lerp(w.x0, w.x1, u);
    // (who stands in the back row would hide it)
    let clear = |x: f64| q.is_none_or(|&q| q.r > 0 || (s.at(q).0 - x).abs() > 68.0);
    let x = [0.83, 0.9, 0.72].map(at).into_iter().find(|&x| clear(x));
    (x.unwrap_or(at(0.72)), w.y + 32.0, 73.0)
}

/// The ledge at the edge of the wall, `k` of it there.
fn ledge(fx: &mut Fx, (x, y, h): P3, k: f64, b: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing((x, y - 4.0, h - 1.41 * MID * TINY - 7.0), 0.0), k);
    t.slab(&[(-66.0, -8.0), (66.0, -8.0), (66.0, 8.0), (-66.0, 8.0)], STEEL);
    for i in 0..6 {
        let on = (i + b.floor() as i64).rem_euclid(2) == 0;
        let lamp = (-50.0 + 20.0 * i as f64, 0.0);
        t.dot(lamp, 4.6, if on { LEMON } else { [120.0, 96.0, 40.0] }).flat();
    }
    fx.tool(t);
}

/// The target ring round a ball, `r` in radius: four pieces of a ring with a line in each gap, `thick` of their thickness.
fn target_ring(fx: &mut Fx, at: P3, (r, thick): (f64, f64), roll: f64, col: V3) {
    if r < 8.0 || thick < 0.1 {
        return;
    }
    let r = r / thick;
    let mut t = Tool::sized(Place::facing(behind(at, -40.0), roll), thick);
    for i in 0..4 {
        let a0 = f64::from(i) * dmath::PI / 2.0 + 0.2;
        let bow = |k: i32, r: f64| polar((0.0, 0.0), a0 + f64::from(k) * (dmath::PI / 2.0 - 0.4) / 7.0, r);
        let pts: Vec<(f64, f64)> = (0..=7)
            .map(|k| bow(k, r + 5.0))
            .chain((0..=7).rev().map(|k| bow(k, r - 5.0)))
            .collect();
        t.slab(&pts, col);
        let line = |far: f64| polar((0.0, 0.0), a0 - 0.2, far);
        t.rod(line(r - 15.0), line(r + 15.0), 3.2, col);
    }
    fx.tool(t);
}

fn over_the_band(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((&foe, q)) = p.told("shot").and_then(|t| Some((t.who.first()?, t.sq.first()))) else {
        return;
    };
    let mid = s.mid(p.who);
    if b < 0.0 {
        ledge(fx, seat(s, q), spring(seg(b, -3.4, -2.7)), b);
        // one thin leap
        let (from, sits) = LEAP;
        let line: Vec<P3> = (0..=8)
            .map(|i| s.mid_at(p.who, s.t - 0.055 * f64::from(8 - i) * s.beat))
            .collect();
        fx.trail(&line, 20.0, LEMON, 0.8 * there(b, from, sits + 0.3, 0.1));
        fx.dust(
            s.foot_at(p.who, p.one + (from - 0.1) * s.beat),
            56.0,
            seg(b, from, from + 0.8),
            p.sn.into(),
        );
        cloud(fx, mid, 40.0, 6, WHITE, seg(b, sits, sits + 0.7), p.sn);
        // the ring slides over the squares, past somebody else's, and closes round it
        let to = s.mid(foe);
        let (w, h) = (s.geo.x1() - s.geo.x0, s.geo.front());
        let far = (s.geo.x0 + 0.5 * w - 0.55 * (to.0 - s.geo.x0 - 0.5 * w), 0.5 * h, MID);
        let off = (
            to.0 + if to.0 > far.0 { -150.0 } else { 150.0 },
            (to.1 + 120.0).min(h - 40.0),
            MID,
        );
        let at = if b < -1.5 {
            between(far, off, spring(seg(b, -2.45, -1.85)))
        } else {
            between(off, to, spring(seg(b, -1.35, -0.8)))
        };
        let grown = eo(seg(b, -2.7, -2.3));
        let r = lerp(86.0, 60.0, spring(seg(b, -1.1, -0.6))) * grown;
        target_ring(fx, at, (r, 1.0), 0.5 * dmath::PI * eo(seg(b, -2.4, -0.6)), LEMON);
        fx.pool((at.0, at.1), 74.0, LEMON, 0.7 * grown);
        return;
    }
    let to = s.mid_at(foe, p.one);
    pings(fx, s, (mid, to), b, p.sn);
}

/// It hits: a hair of light, and dust of glass.
fn pings(fx: &mut Fx, s: &Scene, (from, to): (P3, P3), b: f64, seed: u32) {
    let age = b * s.beat;
    if age < 0.0 {
        return;
    }
    shot(fx, s, from, to, b);
    let at = (to.0 + 8.0, to.1 + 8.0, to.2 + 22.0);
    fx.blow(at, None, LEMON, 1.15, age, seed.into());
    for i in 0..12u32 {
        let d = |k: u64| dice(seed * 5 + i, k);
        let Some(u) = after(b, 0.0, 0.7 + 0.5 * d(0)) else {
            continue;
        };
        let far = lerp(20.0, 60.0 + 70.0 * d(1), eo(u));
        let h = (at.2 + 70.0 * d(2) * u - 150.0 * u * u).max(6.0);
        let way = (f64::from(i) + d(3)) * dmath::TAU / 12.0;
        let (x, y) = polar((at.0, at.1), way, far);
        splinter(
            fx,
            (x, y, h),
            (9.0 + 6.0 * d(4)) * (1.0 - ei(u)),
            6.0 * u,
            [206.0, 240.0, 255.0],
        );
    }
}

/// It crouches, leaps, and sits up there; the one it hits is spun by the shot.
fn leaps(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some((&foe, q)) = p.told("shot").and_then(|t| Some((t.who.first()?, t.sq.first()))) else {
        return Body::SAME;
    };
    if who == foe {
        return spun(b);
    }
    if who != p.who || b >= 0.0 {
        return Body::SAME;
    }
    let (from, sits) = LEAP;
    if b < from {
        let k = seg(b, from - 0.4, from);
        return Body {
            squash: (1.0 + 0.2 * k, 1.0 - 0.3 * k),
            ..Body::SAME
        };
    }
    let (mid, to, u) = (s.mid(who), seat(s, q), seg(b, from, sits));
    let at = Throw::new(mid, to, 90.0).at(eo(u));
    let on = seg(b, sits - 0.05, sits);
    let lands = hop(b, sits - 0.02, sits + 0.35);
    let small = lerp(1.0, TINY, eo(u));
    let there = Body {
        by: (at.0 - mid.0, at.1 - mid.1, at.2 - mid.2),
        roll: 360.0 * eo(u),
        scale: small,
        squash: (1.0 - 0.2 * bump(u) + 0.2 * lands, 1.0 + 0.3 * bump(u) - 0.24 * lands),
        ring: 0.0,
        ..Body::SAME
    };
    there.and(aims(to, b, (0.0, s.mid(foe))).part(on))
}

/// Spun round by a shot at beat 0.
fn spun(b: f64) -> Body {
    let k = hop(b, -0.02, 0.4);
    Body {
        turn: 720.0 * eo(seg(b, 0.0, 0.9)),
        squash: (1.0 - 0.14 * k, 1.0 + 0.1 * k),
        by: (0.0, 0.0, 26.0 * hop(b, 0.0, 0.45)),
        ..Body::SAME
    }
}

/// When it jumps down again, and where to.
fn jumps(it: &Stay) -> Option<(f64, Sq)> {
    it.all("jumps").next().and_then(|t| Some((t.b, *t.sq.first()?)))
}

fn sits(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let again = it.all("again").next();
    if who != it.by {
        let its = again.filter(|t| t.who.first() == Some(&who) && b >= t.b);
        return its.map_or(Body::SAME, |t| spun(b - t.b));
    }
    let (mid, up_there) = (s.mid(who), seat(s, it.came.sq.get(1)));
    if let Some((at, to)) = jumps(it).filter(|j| b >= j.0) {
        // down it dives, and lands on one point
        let u = seg(b, at, at + 0.95);
        if u >= 1.0 {
            let lands = hop(b, at + 0.93, at + 1.45);
            return Body {
                squash: (1.0 + 0.32 * lands, 1.0 - 0.34 * lands),
                ..Body::SAME
            };
        }
        let fly = Throw::new(up_there, up(s.at(to), MID), 70.0).at(u);
        return Body {
            by: (fly.0 - mid.0, fly.1 - mid.1, fly.2 - mid.2),
            roll: 720.0 * u,
            scale: lerp(TINY, 1.0, u),
            ring: seg(u, 0.6, 1.0),
            ..Body::SAME
        };
    }
    // (it rocks with the band)
    let rocks = Body {
        by: (
            up_there.0 - mid.0,
            up_there.1 - mid.1,
            up_there.2 - mid.2 + 7.0 * hop(b.rem_euclid(1.0), 0.0, 0.4),
        ),
        roll: 9.0 * wave(0.5 * b),
        scale: TINY,
        ring: 0.0,
        ..Body::SAME
    };
    let foe = it.came.who.first().filter(|&&f| s.there(f));
    let shot = match (again, foe) {
        (Some(t), Some(&f)) if b > t.b - 1.0 => aims(up_there, b, (t.b, s.mid(f))),
        (_, Some(&f)) if b < 1.5 => aims(up_there, b, (0.0, s.mid(f))),
        _ => Body::SAME,
    };
    rocks.and(shot)
}

fn up_there(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let down = jumps(it).map_or(it.goes, |j| j.0);
    ledge(
        fx,
        seat(s, it.came.sq.get(1)),
        1.0 - ei(seg(b, down + 0.3, down + 0.9)),
        b,
    );
    if let Some((at, to)) = jumps(it) {
        if (at..at + 1.1).contains(&b) {
            let line: Vec<P3> = (0..=8)
                .map(|i| s.mid_at(it.by, s.t - 0.05 * f64::from(8 - i) * s.beat))
                .collect();
            fx.trail(&line, 22.0, LEMON, 0.8);
        }
        let (foot, u) = (s.at(to), b - at - 0.95);
        fx.shock(foot, 110.0, seg(u, 0.0, 0.6), LEMON);
        fx.dust(foot, 62.0, seg(u, 0.0, 0.9), it.id.into());
    }
    let Some(&foe) = it.came.who.first() else { return };
    let again = it.all("again").next();
    let ends = again.map_or(it.goes, |t| t.b);
    if b < ends && s.there(foe) {
        // it stays on it wherever it goes, and closes in before the second shot
        let beat = 5.0 * hop(b.rem_euclid(1.0), 0.0, 0.4);
        let soon = again.map_or(0.0, |t| seg(b, t.b - 1.0, t.b));
        let r = (60.0 + beat) * spring(seg(b, 0.25, 0.8)) - 12.0 * ei(soon);
        let col = mix(
            LEMON,
            [255.0, 60.0, 70.0],
            if soon > 0.0 { 0.5 + 0.5 * wave(3.0 * b) } else { 0.0 },
        );
        let foot = s.foot(foe);
        target_ring(fx, s.mid(foe), (r, 1.0), 0.25 * dmath::PI * b, col);
        fx.pool(foot, 70.0, LEMON, 0.55);
    } else if let Some(t) = again {
        let to = s.mid_at(foe, it.from + t.b * s.beat);
        pings(fx, s, (s.mid(it.by), to), b - t.b, it.id * 3 + 1);
        // and the ring flies apart
        if let Some(u) = after(b, t.b, 0.5) {
            let ring = (50.0 + 70.0 * eo(u), 1.0 - u);
            target_ring(fx, to, ring, 1.5 * u, mix(LEMON, WHITE, u));
        }
    }
}

// ---- GLASS SHATTER

const ICE: V3 = [150.0, 226.0, 255.0];
const DEEP: V3 = [28.0, 92.0, 150.0];

/// The first `clear` rows of the stage as clear as a window, but for the `holes` in it; `k`: how much of that is there.
fn glass(fx: &mut Fx, s: &Scene, clear: f64, k: f64, b: f64, holes: &[Sq]) {
    let geo = s.geo;
    for r in 0..geo.rows {
        let a = k * eo(seg(clear, f64::from(r), f64::from(r) + 1.0));
        if a <= 0.0 {
            continue;
        }
        let fresh = bump(seg(clear, f64::from(r), f64::from(r) + 1.6)) * k;
        for c in 0..geo.cols {
            let q = Sq::new(c as i8, r as i8);
            if !geo.on(c.into(), r.into()) || holes.contains(&q) {
                continue;
            }
            let (x, y, w, h) = geo.sq_rect(c.into(), r.into(), 0.0);
            let mid = (x + 0.5 * w, y + 0.5 * h);
            let mut pen = fx.floor();
            pen.rect(x + 2.0, y + 2.0, w - 4.0, h - 4.0, DEEP, 0.62 * a);
            // the lamp under it
            pen.disc(mid, 28.0, ICE, 0.16 * a);
            pen.disc(mid, 14.0, [226.0, 250.0, 255.0], 0.3 * a);
            // light runs over it with every other beat
            let run = f64::from(c) + f64::from(r) - 7.0 * (0.5 * b).rem_euclid(1.0) * 2.0;
            let glint = 0.2 + 0.5 * bump(seg(run, -1.6, 1.6)) + 0.6 * fresh;
            for (at, wide) in [(0.2, 0.13), (0.42, 0.05)] {
                let from = x + w * (at + 0.3 * dice(u32::from(c) * 7 + u32::from(r), 3));
                let band = [
                    (from, y + 6.0),
                    (from + w * wide, y + 6.0),
                    (from + w * (wide - 0.24), y + h - 6.0),
                    (from - w * 0.24, y + h - 6.0),
                ];
                pen.poly(&band, WHITE, (glint * a).min(0.9));
            }
            pen.rrect(x + 1.0, y + 1.0, w - 2.0, 4.0, 1.0, ICE, 0.8 * a);
            pen.rrect(x + 1.0, y + 1.0, 4.0, h - 2.0, 1.0, ICE, 0.8 * a);
        }
    }
}

/// A crack from `p` to `q`, run `u` of its way, with a few that branch off, `k` strong.
fn crack(fx: &mut Fx, p: (f64, f64), q: (f64, f64), u: f64, k: f64, seed: u32) {
    let (l, way) = (dist(p, q), angle(p, q));
    let n = (l / 42.0).ceil().max(2.0) as u32;
    let joint = |i: u32| {
        let off = if i == 0 || i == n {
            0.0
        } else {
            34.0 * (dice(seed, u64::from(i)) - 0.5)
        };
        polar(along(p, q, f64::from(i) / f64::from(n)), way + dmath::PI / 2.0, off)
    };
    for i in 0..n {
        let run = seg(u * f64::from(n), f64::from(i), f64::from(i) + 1.0);
        if run <= 0.0 || k <= 0.0 {
            break;
        }
        let (a, z) = (joint(i), along(joint(i), joint(i + 1), run));
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let twig = polar(a, way + side * (0.7 + 0.5 * dice(seed, 40 + u64::from(i))), 34.0 * run);
        let mut pen = fx.floor();
        for (w, col, a) in [(11.0, [14.0, 34.0, 66.0], 0.7 * k), (5.0, WHITE, k)] {
            pen.line(joint(i), z, w, col, a);
            pen.line(joint(i), twig, 0.55 * w, col, a);
        }
        if run < 1.0 {
            fx.glow(up(z, 4.0), 40.0, ICE, 0.8);
        }
    }
    // a star of cracks where it ends
    let star = seg(u, 0.96, 1.0) * k;
    if star > 0.0 {
        for i in 0..9u32 {
            let ray = polar(
                q,
                (f64::from(i) + 0.7 * dice(seed, 60 + u64::from(i))) * dmath::TAU / 9.0,
                58.0 + 34.0 * dice(seed, 80 + u64::from(i)),
            );
            let mut pen = fx.floor();
            pen.line(q, ray, 7.0, [14.0, 34.0, 66.0], 0.5 * star);
            pen.line(q, ray, 3.0, WHITE, star);
        }
    }
}

/// A tall splinter of ice blue that stands up out of the floor, `h` high, leaning over.
fn spike(fx: &mut Fx, at: (f64, f64), h: f64, lean: f64) {
    if h < 8.0 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, 0.0), lean));
    let w = 0.17 * h + 5.0;
    t.slab(
        &[
            (-w, -4.0),
            (w, -4.0),
            (0.5 * w, 0.62 * h),
            (0.0, h),
            (-0.7 * w, 0.5 * h),
        ],
        ICE,
    )
    .slab(
        &[(-0.6 * w, 0.0), (0.0, 0.0), (0.0, 0.86 * h), (-0.45 * w, 0.46 * h)],
        [236.0, 250.0, 255.0],
    )
    .flat();
    fx.tool(t);
}

fn glass_shatter(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("cracks") else { return };
    let from = t.sq.first().map_or(s.foot(p.who), |&q| s.at(q));
    let rows = f64::from(s.geo.rows);
    if (-3.3..0.0).contains(&b) {
        // from the back to the front, in three goes
        let goes: f64 = [-3.0, -2.0, -1.0]
            .iter()
            .map(|&at| eo(seg(b, at - 0.12, at + 0.6)) / 3.0)
            .sum();
        glass(fx, s, (rows + 0.4) * goes, 1.0, b, &[]);
    }
    let feet: Vec<(f64, f64)> = t.who.iter().map(|&v| s.foot_at(v, p.one)).collect();
    if (-0.4..0.0).contains(&b) {
        for (i, &foot) in feet.iter().enumerate() {
            crack(fx, from, foot, ei(seg(b, -0.4, 0.0)), 1.0, p.sn * 9 + i as u32);
        }
        return;
    }
    if b < 0.0 {
        return;
    }
    // and up it bursts under everybody
    let age = b * s.beat;
    for (i, &foot) in feet.iter().enumerate() {
        let seed = p.sn * 17 + 100 * i as u32;
        let grown = eo(seg(b, 0.0, 0.14)) * (1.0 - ei(seg(b, 0.7, 1.25)));
        for j in 0..9u32 {
            let d = |k: u64| dice(seed + j, k);
            let way = (f64::from(j) + 0.6 * d(1)) * dmath::TAU / 9.0;
            let at = polar(foot, way, 46.0 + 16.0 * d(2));
            spike(
                fx,
                at,
                (66.0 + 58.0 * d(3)) * grown,
                0.62 * dmath::cos(way) + 0.2 * (d(4) - 0.5),
            );
        }
        fx.blow(up((foot.0, foot.1 + 20.0), 30.0), None, ICE, 1.3, age, seed.into());
        fx.chips(up(foot, 30.0), None, age, 0.9, 12, 380.0, WHITE, seed.into());
        fx.shock(foot, 150.0, seg(age, 0.0, 0.42), ICE);
    }
}

/// Thrown up by the splinters, and down again.
fn cracked(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        // it stamps on the big beat
        let (up, down) = (hop(b, -0.75, 0.0), hop(b, -0.02, 0.45));
        return Body {
            by: (0.0, 0.0, 46.0 * up),
            squash: (1.0 + 0.3 * down - 0.1 * up, 1.0 - 0.34 * down + 0.14 * up),
            ..Body::SAME
        };
    }
    if !p.told("cracks").is_some_and(|t| t.who.contains(&who)) {
        return Body::SAME;
    }
    let lands = hop(b, 0.78, 1.1);
    Body {
        by: (0.0, 0.0, 74.0 * hop(b, 0.0, 0.82)),
        roll: 24.0 * wave(1.4 * b) * there(b, 0.0, 0.8, 0.1),
        squash: (1.0 + 0.24 * lands, 1.0 - 0.28 * lands),
        ..Body::SAME
    }
}

fn glass_lies(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let out = b - it.goes;
    let (rows, k) = (f64::from(s.geo.rows) + 1.0, 1.0 - seg(out, 0.35, 1.1));
    let breaks: Vec<(f64, Sq, u32)> = it
        .all("breaks")
        .filter(|t| t.b <= b)
        .enumerate()
        .filter_map(|(i, t)| Some((t.b, *t.sq.first()?, i as u32)))
        .collect();
    let holes: Vec<Sq> = breaks.iter().map(|h| h.1).collect();
    glass(fx, s, rows, k, b, &holes);
    if let [from, to @ ..] = it.came.sq.as_slice() {
        for (i, &q) in to.iter().enumerate() {
            crack(fx, s.at(*from), s.at(q), 1.0, 0.8 * k, (it.id + 1) * 9 + i as u32);
        }
    }
    let shut = eo(seg(out, 0.0, 0.5));
    for &(at, q, i) in &breaks {
        let u = b - at;
        let foot = s.at(q);
        if shut < 1.0 {
            Hole::of(s, &[q])
                .rim(ICE)
                .glowing([40.0, 130.0, 210.0], 0.7)
                .deep(80.0)
                .open(eo(seg(u, 0.0, 0.22)) * (1.0 - shut))
                .draw(fx);
        }
        // its pieces jump up once, and fall in
        let seed = it.id * 31 + i * 7;
        for j in 0..7u32 {
            let d = |k: u64| dice(seed + j, k);
            let Some(u) = after(u, 0.0, 0.75) else { break };
            let way = (f64::from(j) + 0.6 * d(1)) * dmath::TAU / 7.0;
            let at = polar(foot, way, lerp(16.0, 34.0 + 20.0 * d(2), u));
            let h = 10.0 + (70.0 + 50.0 * d(3)) * bump(u);
            splinter(
                fx,
                up(at, h),
                (24.0 + 12.0 * d(4)) * (1.0 - ei(u)),
                5.0 * u * (d(5) - 0.5),
                ICE,
            );
        }
        fx.blow(up(foot, 14.0), None, ICE, 0.7, u * s.beat, seed.into());
    }
    // the boards are back with a last ring
    if let Some(u) = after(out, 0.35, 0.8) {
        let mid = (s.geo.x0 + 0.5 * (s.geo.x1() - s.geo.x0), 0.5 * s.geo.front());
        fx.ring3(up(mid, 6.0), 330.0 * eo(u), 9.0, ICE, 1.0 - u);
    }
}
