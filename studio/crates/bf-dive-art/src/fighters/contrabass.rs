//! Contrabass, the elephant: A big gentle elephant that never looks where it is going, or where it sits down.

use super::prelude::*;

pub static ART: Art = Art {
    play,
    body,
    ..Art::NONE
};

/// Its skin in three tones, the inside of its ears, its tusks and toenails.
const SKIN: V3 = [134.0, 150.0, 196.0];
const DARK: V3 = [92.0, 104.0, 150.0];
const PALE: V3 = [178.0, 192.0, 226.0];
const PINK: V3 = [244.0, 152.0, 180.0];
const IVORY: V3 = [255.0, 246.0, 214.0];
/// The lamp for going backwards.
const LAMP: V3 = [255.0, 150.0, 24.0];

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => backing_track(fx, s, p, b),
        Slot::Lv2 => {}
        Slot::Lv3 => {}
        Slot::Low => the_elephant(fx, s, p, b),
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => backed_onto(s, p, b, who),
        Slot::Lv2 => Body::SAME,
        Slot::Lv3 => Body::SAME,
        Slot::Low => trampled(s, p, b, who),
    }
}

// ---- the elephant

/// What its head does: how far its ears stand out (0: laid back along its neck, 1: spread wide), the points of its trunk
/// from between its tusks on, and where it looks, its eyes open so far.
struct Face<'t> {
    ears: f64,
    trunk: &'t [P3],
    look: P3,
    open: f64,
}

/// Two big ears that grow from `(ahead, right, up)` and the other side of its head, `k` of their size.
fn ears(c: &mut Critter, (a, r, h): P3, k: f64, open: f64) {
    const RIM: [(f64, f64); 10] = [
        (0.0, 0.34),
        (0.2, 0.68),
        (0.52, 0.84),
        (0.86, 0.7),
        (1.04, 0.28),
        (1.0, -0.22),
        (0.82, -0.7),
        (0.56, -1.0),
        (0.3, -0.86),
        (0.06, -0.36),
    ];
    let mean = RIM.iter().fold((0.0, 0.0), |m, q| (m.0 + 0.1 * q.0, m.1 + 0.1 * q.1));
    let (co, si) = (dmath::cos(open * dmath::PI / 2.0), dmath::sin(open * dmath::PI / 2.0));
    for side in [-1.0, 1.0] {
        let ear = |k1: f64, out: f64| -> Vec<P3> {
            (RIM.iter())
                .map(|&(u, v)| {
                    let (u, v) = (lerp(mean.0, u, k1), lerp(mean.1, v, k1));
                    // (it is bent back a little at its rim)
                    let out = (out - 7.0 * u * u) * k;
                    (
                        a - 46.0 * k * u * co + out * si,
                        side * (r + 46.0 * k * u * si + out * co),
                        h + 40.0 * k * v,
                    )
                })
                .collect()
        };
        c.plate(&ear(1.0, 0.0), SKIN).plate(&ear(0.7, 4.0), PINK);
    }
}

/// A trunk through `pts` with its wrinkles, `r0` thick where it grows and `r1` at its end.
fn trunk(c: &mut Critter, pts: &[P3], (r0, r1): (f64, f64), col: V3) {
    let line = smooth(pts, 3);
    let n = (line.len() - 1) as f64;
    for (i, l) in line.windows(2).enumerate() {
        let r = |i: f64| lerp(r0, r1, i / n);
        c.limb(l[0], l[1], r(i as f64), r(i as f64 + 1.0), col)
            .nearer(0.6 * i as f64);
    }
}

/// The points of a curve through `pts`, `n` for each stretch.
fn smooth(pts: &[P3], n: usize) -> Vec<P3> {
    let at = |i: isize| pts[i.clamp(0, pts.len() as isize - 1) as usize];
    let mut all = vec![pts[0]];
    for i in 0..pts.len() as isize - 1 {
        let (p, q, r, t) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 1..=n {
            let u = k as f64 / n as f64;
            let of = |a: f64, b: f64, c: f64, d: f64| {
                0.5 * (2.0 * b
                    + (c - a) * u
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * u * u
                    + (3.0 * b - a - 3.0 * c + d) * u * u * u)
            };
            all.push((of(p.0, q.0, r.0, t.0), of(p.1, q.1, r.1, t.1), of(p.2, q.2, r.2, t.2)));
        }
    }
    all
}

/// Its head round the point that `c` counts from now, `k` of its size.
fn head(c: &mut Critter, k: f64, face: &Face, b: f64) {
    ears(c, (-6.0 * k, 17.0 * k, 6.0 * k), k, face.ears);
    c.ball((0.0, 0.0, 0.0), 25.0 * k, SKIN)
        .ball((5.0 * k, 0.0, 13.0 * k), 17.0 * k, SKIN)
        .nearer(0.5);
    for side in [-1.0, 1.0] {
        c.bend(
            &[
                (17.0 * k, 11.0 * k * side, -11.0 * k),
                (30.0 * k, 14.0 * k * side, -17.0 * k),
                (40.0 * k, 13.0 * k * side, -9.0 * k),
            ],
            4.6 * k,
            2.0 * k,
            IVORY,
        );
    }
    trunk(c, face.trunk, (12.0 * k, 6.0 * k), SKIN);
    let open = if (b + 1.1).rem_euclid(4.3) < 0.16 {
        0.0
    } else {
        face.open
    };
    c.eyes_open((18.0 * k, 12.5 * k, 9.0 * k), 6.4 * k, face.look, open);
}

/// Two thick legs with their toenails, at `a` ahead, `high`.
fn legs(c: &mut Critter, a: f64, side: f64, high: f64, r: f64, (run, much): (f64, f64)) {
    for (k, side) in [-side, side].into_iter().enumerate() {
        let u = run + 0.5 * k as f64;
        let step = 0.6 * high * much * wave(u);
        let lift = 0.42 * high * much * wave(u + 0.25).max(0.0);
        let foot = (a + step, side, 0.72 * r + lift);
        c.limb((a, 0.9 * side, high), foot, 1.12 * r, r, SKIN).nearer(-6.0);
        for toe in [-0.62, 0.0, 0.62] {
            c.patch(
                (
                    foot.0 + r * (0.95 - 0.35 * toe * toe),
                    side + r * toe,
                    foot.2 - 0.35 * r,
                ),
                0.24 * r,
                IVORY,
            )
            .nearer(3.0);
        }
    }
}

// ---- Backing track

/// Where it is and what it does at beat `b` of its reverse.
struct Reverse {
    /// How much of an elephant it is.
    there: f64,
    /// Under the middle of its ball: a floor point, and how high that ball is over where it usually is.
    foot: (f64, f64),
    high: f64,
    /// Which way its behind goes.
    way: f64,
    /// How far behind the ball's middle its behind is, and how high over the floor.
    rump: (f64, f64),
    /// How much it sits.
    sits: f64,
    /// How it waddles.
    roll: f64,
    /// How far it has walked, in squares.
    steps: f64,
    walks: f64,
}

/// When it gets up again.
const UP: f64 = 0.85;

fn reverse(s: &Scene, p: &Played, b: f64) -> Option<Reverse> {
    let sits = p.told("sits")?;
    let &[at, on] = sits.sq.as_slice() else { return None };
    let (at, on) = (s.at(at), s.at(on));
    let there = spring(seg(b, -3.95, -3.45)) * (1.0 - ei(seg(b, 1.45, 1.8)));
    // Its way: every step backwards, and in the end towards whoever is there.
    let mut from = s.at(p.from);
    let mut way = None;
    let mut steps = 0.0;
    let mut walks: f64 = 0.0;
    for &((a, z), q) in &p.steps {
        let to = s.at(q);
        let goes = angle(from, to);
        way = Some(way.map_or(goes, |w| turned(w, goes, seg(b, a - 0.2, a + 0.15))));
        steps += seg(b, a, z);
        walks = walks.max(hop(b, a, z).sqrt());
        from = to;
    }
    let goes = angle(at, on);
    let way = way.map_or(goes, |w| turned(w, goes, seg(b, -0.9, -0.5)));
    // It lifts its behind, and there it goes.
    let back = eo(seg(b, -0.34, 0.0)) * (1.0 - ei(seg(b, UP, UP + 0.45)));
    let far = dist(at, on);
    let by = back * (far - 62.0).max(0.0);
    let lifts = 34.0 * hop(b, -0.4, 0.0) + 22.0 * hop(b, UP - 0.1, UP + 0.45);
    let foot = s.foot(p.who);
    let wiggle = 9.0 * wave(3.0 * b) * there_and_back(b, -0.9, -0.35);
    Some(Reverse {
        there,
        foot: polar(foot, way, by),
        high: 21.0 * there + 3.0 * walks + lifts + 16.0 * back,
        way,
        rump: (
            lerp(37.0, 50.0, back),
            lerp(61.0, 40.0, back) + 26.0 * hop(b, -0.42, -0.04) - 9.0 * hop(b, -0.02, 0.3),
        ),
        sits: back,
        roll: 5.0 * wave(0.5 * steps) * walks + wiggle,
        steps,
        walks,
    })
}

/// How much something is there between beats `a` and `z`: in and out softly.
fn there_and_back(b: f64, a: f64, z: f64) -> f64 {
    there(b, a, z, 0.15)
}

fn backed_onto(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(it) = reverse(s, p, b) else { return Body::SAME };
    let mid = s.foot(who);
    if who == p.who {
        return Body {
            by: (it.foot.0 - mid.0, it.foot.1 - mid.1, it.high),
            roll: it.roll,
            ..Body::SAME
        };
    }
    let Some(sits) = p.told("sits") else { return Body::SAME };
    let on = s.at(sits.sq[1]);
    match sits.who.iter().position(|&v| v == who) {
        // It looks up at what is coming, and is a plate. Then it pops round again.
        Some(0) => {
            let looks = there_and_back(b, -0.8, 0.0);
            let flat = seg(b, -0.03, 0.02) * (1.0 - spring(seg(b, UP + 0.2, UP + 0.95)));
            Body {
                roll: -12.0 * looks * dmath::cos(it.way).signum(),
                squash: (1.0 + 0.62 * flat + 0.07 * looks, 1.0 - 0.74 * flat - 0.1 * looks),
                ..Body::SAME
            }
        }
        // Squeezed aside.
        Some(_) => {
            let k = seg(b, -0.04, 0.05) * (1.0 - spring(seg(b, UP, UP + 0.7)));
            let away = angle(on, mid);
            let to = polar((0.0, 0.0), away, 17.0 * k);
            Body {
                by: (to.0, to.1, 26.0 * hop(b, 0.0, 0.4)),
                roll: 16.0 * k * dmath::cos(away).signum(),
                squash: (1.0 - 0.24 * k, 1.0 + 0.16 * k),
                ..Body::SAME
            }
        }
        // The floor shakes.
        None => Body::up(15.0 * hop(b, 0.02, 0.32)),
    }
}

fn backing_track(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(it) = reverse(s, p, b) else { return };
    let Some(sits) = p.told("sits") else { return };
    let on = s.at(sits.sq[1]);
    let seed = p.sn;
    if it.there > 0.02 {
        let k = it.there;
        let run = (0.5 * it.steps, it.walks);
        let ball = it.high + MID;
        // Its behind: two big cheeks, a tail, two legs, and the lamp.
        let lit = [-3.0, -2.0, -1.0]
            .iter()
            .filter_map(|&at| after(b, at - 0.04, 0.5))
            .last();
        let near = 0.5 * dmath::sin(it.way);
        let mut c = Critter::new(behind(up(it.foot, 0.0), -30.0 * near - 14.0), it.way, k);
        c.leaning(it.roll.to_radians(), 0.0);
        let (a, h) = it.rump;
        // (when it sits, they spread)
        let wide = 1.0 + 0.3 * it.sits;
        c.limb((0.35 * a, 0.0, ball - 4.0), (a, 0.0, h + 2.0), 37.0, 41.0, SKIN);
        for side in [-1.0, 1.0] {
            c.ball((a + 14.0 - 8.0 * it.sits, 19.0 * wide * side, h - 5.0), 29.0, SKIN)
                .nearer(4.0);
        }
        if it.sits < 0.5 {
            legs(&mut c, a + 4.0, 21.0, 36.0, 15.5, run);
        }
        let swing = 0.9 * wave(b) + 0.4 * it.roll / 9.0;
        c.bend(
            &[
                (a + 33.0, 0.0, h + 27.0),
                (a + 48.0, 5.0 * swing, h + 14.0),
                (a + 50.0, 14.0 * swing, h - 8.0),
            ],
            4.8,
            3.2,
            SKIN,
        )
        .nearer(18.0)
        .ball((a + 50.0, 16.0 * swing, h - 15.0), 6.6, DARK)
        .nearer(20.0);
        let lamp = (a - 2.0, 0.0, h + 46.0);
        c.ball((lamp.0, 0.0, lamp.2 - 4.0), 10.5, [70.0, 66.0, 92.0])
            .nearer(6.0);
        let on_now = lit.map_or(0.0, |u| 1.0 - ei(u));
        c.ball(lamp, 9.5, mix([190.0, 92.0, 30.0], [255.0, 226.0, 120.0], on_now))
            .nearer(8.0);
        let bulb = c.spot(lamp);
        c.draw(fx);
        if let Some(u) = lit {
            fx.glow(bulb, 44.0, LAMP, 0.9 * (1.0 - u));
            fx.lit(bulb, LAMP, 2.2 * (1.0 - u), 150.0);
            // beep
            for side in [-1.0f64, 1.0] {
                let mid = dmath::PI / 2.0 + side * 0.95;
                for ring in [0.0, 1.0] {
                    let r = 20.0 + 13.0 * ring + 16.0 * eo(u);
                    let (from, to) = (mid - 0.42, mid + 0.42);
                    let arc: Vec<P3> = (0..=6)
                        .map(|j| {
                            let q = polar((0.0, 0.0), lerp(from, to, f64::from(j) / 6.0), r);
                            Place::facing(bulb, 0.0).point(q)
                        })
                        .collect();
                    fx.trail(&arc, 5.0, LAMP, 1.0 - u);
                }
            }
        }
        // Its front: it looks the other way, of course.
        let mut c = Critter::new(behind(up(it.foot, 0.0), 30.0 * near - 14.0), it.way + dmath::PI, k);
        c.leaning(it.roll.to_radians(), 0.0);
        let up_ = 12.0 * it.sits;
        legs(&mut c, 22.0 + 10.0 * it.sits, 19.0, 40.0, 14.0, (run.0 + 0.25, run.1));
        c.limb(
            (26.0, 0.0, ball + 2.0),
            (42.0, 0.0, ball + 12.0 + up_),
            28.0,
            24.0,
            SKIN,
        );
        let nod = 0.07 * wave(b) - 0.25 * it.sits;
        c.from((62.0, 0.0, ball + 22.0 + up_), 0.0, nod);
        let sway = 6.0 * wave(0.5 * b);
        let curl = [
            (20.0, 0.0, -4.0),
            (37.0, 0.4 * sway, -14.0),
            (41.0, sway, -36.0),
            (52.0, 1.3 * sway, -46.0),
        ];
        let toot = [
            (20.0, 0.0, -4.0),
            (42.0, 0.0, -8.0),
            (54.0, 0.0, 12.0),
            (46.0, 0.0, 32.0),
        ];
        let t = it.sits;
        let pts: Vec<P3> = curl.iter().zip(&toot).map(|(p, q)| between(*p, *q, t)).collect();
        let ahead = polar(it.foot, it.way + dmath::PI, 400.0);
        head(
            &mut c,
            0.95,
            &Face {
                ears: 0.5 + 0.1 * wave(b) + 0.3 * it.sits,
                trunk: &pts,
                look: up(ahead, 60.0),
                open: if it.sits > 0.5 { 0.35 } else { 1.0 },
            },
            b,
        );
        c.draw(fx);
    }
    // It comes, and turns up, in a puff.
    for at in [-3.9, 1.6] {
        if let Some(u) = after(b, at, 0.6) {
            cloud(fx, up(it.foot, 50.0), 74.0, 8, PALE, u, seed + at as u32);
        }
    }
    // Its shadow, and it sits.
    let k = seg(b, -0.7, -0.05);
    if k > 0.0 && b < 0.0 {
        fx.scorch(on, 58.0 * eo(k), 0.5 * k, u64::from(seed));
    }
    if b >= 0.0 {
        let age = b * s.beat;
        fx.blow(up(on, 24.0), None, PALE, 1.25, age, u64::from(seed));
        fx.shock(on, 190.0, seg(b, 0.0, 0.6), WHITE);
        fx.dust(on, 120.0, seg(b, 0.0, 0.9), u64::from(seed) + 3);
    }
}

// ---- THE ELEPHANT

/// How big it is: twice as high as a ball.
const HUGE: f64 = 1.5;

/// Its run: the points it comes past, from where it stood on, and the beat it gets to each.
struct Bolt {
    pts: Vec<(f64, (f64, f64))>,
}

impl Bolt {
    fn of(s: &Scene, p: &Played) -> Option<Bolt> {
        let run = p.told("run")?;
        let pts = run.sq.iter().enumerate();
        let pts: Vec<_> = pts.map(|(i, &q)| (0.5 * (i as f64 - run.n), s.at(q))).collect();
        (pts.len() > 1).then_some(Bolt { pts })
    }

    fn goes(&self) -> f64 {
        self.pts[0].0
    }

    fn ends(&self) -> f64 {
        self.pts[self.pts.len() - 1].0
    }

    /// Where it is at beat `b`, which way it goes, and how far it has come, in squares.
    fn at(&self, b: f64) -> ((f64, f64), f64, f64) {
        let b = b.clamp(self.goes(), self.ends());
        let i = self.pts.windows(2).position(|w| b <= w[1].0).unwrap_or(0);
        let ((a, p), (z, q)) = (self.pts[i], self.pts[i + 1]);
        let u = seg(b, a, z);
        let mut way = angle(p, q);
        if i > 0 {
            way = turned(angle(self.pts[i - 1].1, p), way, 0.5 + 1.6 * u);
        }
        if let Some(&(_, r)) = self.pts.get(i + 2) {
            way = turned(way, angle(q, r), (1.6 * (u - 0.7)).max(0.0));
        }
        (along(p, q, u), way, i as f64 + u)
    }
}

/// When it is the elephant, and when it is a ball again.
fn is_huge(run: &Bolt) -> (f64, f64) {
    (run.goes() - 0.42, run.ends() + 0.35)
}

/// The square that jumps under its feet at the end of every step: how high.
fn jumps(b: f64, lands: f64) -> f64 {
    24.0 * hop(b, lands - 0.02, lands + 0.36)
}

fn trampled(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(run) = Bolt::of(s, p) else { return Body::SAME };
    let (from, to) = is_huge(&run);
    if who == p.who {
        if (from..to).contains(&b) {
            return Body::HIDDEN;
        }
        // It stands still, and then the fright goes right through it.
        let fright = seg(b, from - 0.32, from - 0.2) * f64::from(u8::from(b < from));
        let lands = seg(b, to, to + 0.4);
        return Body {
            by: (
                2.4 * wave(12.0 * b) * fright,
                0.0,
                16.0 * hop(b, from - 0.36, from - 0.12),
            ),
            squash: (
                1.0 - 0.1 * fright + 0.2 * (1.0 - spring(lands)) * f64::from(u8::from(b >= to)),
                1.0 + 0.16 * fright - 0.24 * (1.0 - spring(lands)) * f64::from(u8::from(b >= to)),
            ),
            ..Body::SAME
        };
    }
    let foot = s.foot(who);
    let under = (run.pts.iter().skip(1))
        .filter(|(_, q)| dist(*q, foot) < 8.0)
        .map(|&(at, _)| jumps(b, at))
        .fold(0.0, f64::max);
    let mut hits = p.all("tramples").filter(|t| t.who.first() == Some(&who)).map(|t| t.b);
    let Some(first) = hits.next() else {
        // The floor shakes with its every step.
        let near = run
            .pts
            .iter()
            .skip(1)
            .map(|&(at, q)| hop(b, at, at + 0.3) * (1.0 - dist(q, foot) / 330.0).max(0.0));
        return Body::up(under.max(20.0 * near.fold(0.0, f64::max)));
    };
    // Flat as a rug, until it is all over.
    let last = hits.next().unwrap_or(first);
    let flat = seg(b, first - 0.06, first + 0.03) * (1.0 - spring(seg(b, last + 0.95, last + 1.6)));
    let peeks = hop(b, first + 0.55, last - 0.1);
    Body {
        by: (0.0, 0.0, under + 26.0 * hop(b, last + 0.95, last + 1.4)),
        squash: (1.0 + 0.6 * flat - 0.25 * peeks, 1.0 - 0.68 * flat + 0.25 * peeks),
        ..Body::SAME
    }
}

fn the_elephant(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(run) = Bolt::of(s, p) else { return };
    let (goes, ends) = (run.goes(), run.ends());
    let (from, to) = is_huge(&run);
    let start = run.pts[0].1;
    mouse(fx, s, &run, b);
    // The squares jump under it.
    let told = p.told("run");
    for (i, &(at, q)) in run.pts.iter().enumerate().skip(1) {
        let h = jumps(b, at);
        let Some(sq) = told.and_then(|t| t.sq.get(i)).filter(|_| h > 0.5) else {
            continue;
        };
        let tips = 0.13 * (h / 24.0) * wave(1.4 * (b - at));
        Hole::of(s, &[*sq]).draw(fx);
        Plate::of(s, &[*sq]).up(h).tipped(run.at(at - 0.1).1, tips).draw(fx);
        fx.dust(q, 100.0, seg(b, at, at + 0.7), u64::from(p.sn) + i as u64);
    }
    for (i, hit) in p.all("tramples").enumerate() {
        let on = s.at(hit.sq[0]);
        let age = (b - hit.b) * s.beat;
        if age >= 0.0 {
            fx.blow(
                up(on, 26.0),
                None,
                [255.0, 236.0, 150.0],
                1.35,
                age,
                u64::from(p.sn) + 7 * i as u64,
            );
            fx.shock(on, 170.0, seg(b, hit.b, hit.b + 0.55), WHITE);
        }
    }
    if let Some(u) = after(b, from - 0.05, 0.6) {
        cloud(fx, up(start, 60.0), 120.0, 10, PALE, u, p.sn);
    }
    if let Some(u) = after(b, to - 0.1, 0.7) {
        cloud(fx, up(run.at(ends).0, 60.0), 120.0, 10, PALE, u, p.sn + 1);
    }
    if !(from..to).contains(&b) {
        return;
    }
    // Out of its skin, up on its hind legs, and off.
    let grown = spring(seg(b, from, from + 0.3)) * (1.0 - ei(seg(b, ends + 0.12, to)));
    let (foot, way, far) = run.at(b);
    let runs = seg(b, goes - 0.05, goes + 0.1) * (1.0 - seg(b, ends - 0.05, ends + 0.1));
    let rears = seg(b, from, from + 0.2) * (1.0 - eo(seg(b, goes - 0.02, goes + 0.22)));
    let bound = bump(far.rem_euclid(1.0)) * runs;
    let looks = polar(foot, way, 300.0);
    let mut c = Critter::new(
        up(foot, 26.0 * bound),
        way,
        HUGE * (0.45 + 0.55 * grown) * grown.min(1.0),
    );
    c.leaning(0.07 * wave(far) * runs, -0.62 * rears + 0.13 * wave(far + 0.2) * runs);
    let stride = (far, runs);
    legs(
        &mut c,
        27.0,
        19.0,
        42.0,
        14.5,
        (stride.0 + 0.3, stride.1.max(0.5 * rears)),
    );
    legs(&mut c, -27.0, 20.0, 42.0, 15.5, stride);
    c.limb((-22.0, 0.0, 62.0), (20.0, 0.0, 64.0), 38.0, 34.0, SKIN);
    for side in [-1.0, 1.0] {
        c.ball((-36.0, 17.0 * side, 56.0), 27.0, SKIN).nearer(3.0);
    }
    c.bend(
        &[
            (-60.0, 0.0, 82.0),
            (-78.0, 6.0 * wave(2.0 * far), 92.0),
            (-92.0, 12.0 * wave(2.0 * far), 86.0),
        ],
        4.6,
        3.0,
        SKIN,
    )
    .ball((-96.0, 13.0 * wave(2.0 * far), 86.0), 6.4, DARK);
    c.limb((26.0, 0.0, 72.0), (46.0, 0.0, 84.0), 27.0, 23.0, SKIN);
    c.from(
        (60.0, 0.0, 94.0),
        0.16 * wave(0.7 * far) * runs,
        -0.12 + 0.12 * wave(far),
    );
    let toot = 8.0 * wave(2.0 * b);
    head(
        &mut c,
        1.12,
        &Face {
            ears: 0.94 + 0.2 * wave(2.0 * far + 2.0 * b),
            trunk: &[
                (22.0, 0.0, -4.0),
                (46.0, 0.3 * toot, -4.0),
                (62.0, 0.6 * toot, 20.0),
                (58.0, toot, 48.0),
                (70.0, 1.2 * toot, 60.0),
            ],
            look: up(
                if rears > 0.3 { start } else { looks },
                if rears > 0.3 { 0.0 } else { 60.0 },
            ),
            open: 1.0,
        },
        0.0,
    );
    c.draw(fx);
}

/// The square nearest to the middle of the stage where nobody stands.
fn middle(s: &Scene) -> (f64, f64) {
    let mid = (0.5 * (s.geo.x0 + s.geo.x1()), s.geo.front() - 0.5 * s.geo.depth());
    let far = |q: (f64, f64)| {
        dist(q, mid)
            + if s.nearest(q, 70.0, |_| false).is_some() {
                500.0
            } else {
                0.0
            }
    };
    let all = s.geo.squares().map(|(c, r)| s.geo.tc(f64::from(c), f64::from(r)));
    all.min_by(|&p, &q| far(p).total_cmp(&far(q))).unwrap_or(mid)
}

/// The mouse: it trots in, stands still, trots after the elephant, and in the end sits in the middle and washes its
/// whiskers.
fn mouse(fx: &mut Fx, s: &Scene, run: &Bolt, b: f64) {
    const LEAVES: f64 = 1.7;
    let (goes, ends) = (run.goes(), run.ends());
    let start = run.pts[0].1;
    // From the nearer side of the stage, and up to its feet.
    let (x0, x1) = (s.geo.x0, s.geo.x1());
    let side = if start.0 - x0 < x1 - start.0 { 1.0 } else { -1.0 };
    let stops = (start.0 + 70.0 * side, start.1 + 24.0);
    let comes = (stops.0 + 150.0 * side, stops.1 + 44.0);
    let middle = middle(s);
    let gone = ends + 0.7 + LEAVES;
    let here = seg(b, goes - 1.9, goes - 1.7) * (1.0 - ei(seg(b, gone, gone + 0.3)));
    if here <= 0.0 {
        return;
    }
    let trot = |p, q, a: f64, z: f64| (along(p, q, seg(b, a, z)), angle(p, q), dist(p, q) * seg(b, a, z) / 30.0);
    let (at, way, runs, sits) = if b < goes - 0.75 {
        let (at, way, n) = trot(comes, stops, goes - 1.9, goes - 0.8);
        (at, way, (n, 1.0 - seg(b, goes - 0.9, goes - 0.78)), 0.0)
    } else if b < goes + 0.7 {
        (stops, angle(stops, start), (0.0, 0.0), 0.0)
    } else if b < ends + 0.3 {
        // two squares behind it, in its tracks
        let b1 = b - 0.95;
        let (at, way, far) = run.at(b1);
        if b1 < goes {
            let (at, way, n) = trot(stops, start, goes + 0.7, goes + 0.95);
            (at, way, (n, 1.0), 0.0)
        } else {
            (at, way, (2.0 * far, 1.0), 0.0)
        }
    } else {
        let b1 = ends + 0.3 - 0.95;
        let (p, _, _) = run.at(b1);
        let (at, way, n) = trot(p, middle, ends + 0.3, ends + 1.0);
        let there = seg(b, ends + 1.0, ends + 1.15);
        (at, turned(way, dmath::PI / 2.0 - 0.3, there), (n, 1.0 - there), there)
    };
    const WHITE_COAT: V3 = [250.0, 248.0, 255.0];
    const TAIL: V3 = [250.0, 160.0, 186.0];
    let bob = 5.0 * runs.1 * wave(runs.0).abs();
    let mut c = Critter::new(up(at, bob), way, 0.74 * here);
    let wash = sits * wave(3.0 * b);
    if sits < 0.5 {
        c.legs(&[(12.0, 8.0), (-12.0, 9.0)], 13.0, 3.6, runs, WHITE_COAT, TAIL)
            .limb((-13.0, 0.0, 21.0), (9.0, 0.0, 20.0), 16.0, 12.0, WHITE_COAT);
        c.from((22.0, 0.0, 29.0), 0.0, 0.0);
    } else {
        c.ball((0.0, 0.0, 17.0), 17.0, WHITE_COAT)
            .limb((0.0, 0.0, 22.0), (3.0, 0.0, 36.0), 13.0, 10.0, WHITE_COAT);
        c.from((7.0, 0.0, 48.0), 0.0, 0.1);
    }
    c.ball((0.0, 0.0, 0.0), 13.0, WHITE_COAT)
        .limb((8.0, 0.0, -2.0), (17.0, 0.0, -5.0), 8.0, 4.0, WHITE_COAT)
        .ball((20.5, 0.0, -4.5), 3.6, TAIL)
        .eyes(
            (9.0, 7.5, 4.5),
            4.6,
            up(if b < goes + 0.7 { start } else { middle }, 90.0),
            b,
        );
    for side in [-1.0, 1.0] {
        c.ball((-4.0, 12.0 * side, 13.0), 10.5, WHITE_COAT)
            .patch((-0.5, 12.5 * side, 13.0), 6.8, TAIL);
    }
    c.from((0.0, 0.0, 0.0), 0.0, 0.0);
    if sits >= 0.5 {
        // both paws at its whiskers
        for side in [-1.0, 1.0] {
            c.limb(
                (6.0, 9.0 * side, 27.0),
                (20.0, 6.0 * side, 41.0 + 5.0 * wash * side),
                4.0,
                3.6,
                WHITE_COAT,
            )
            .nearer(8.0);
        }
    }
    c.tail((-22.0, 0.0, 12.0), 40.0, 0.35, 0.8 * wave(1.5 * b), (3.4, 2.2), TAIL);
    c.draw(fx);
}
