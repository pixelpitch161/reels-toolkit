//! Mellophone, the halftime show: a blast with an echo that stays where it stood, a football field on which both teams change
//! ends, two who have to kiss on the big screen, and somebody tied to a rocket.

use super::prelude::*;
use bf_picture::dive::tricks::*;

pub static ART: Art = Art {
    play,
    stay: echo,
    body,
    held: hit_by_the_echo,
};

/// Its own blue, and that of its echo.
const ROYAL: V3 = [48.0, 86.0, 236.0];
const PALE: V3 = [150.0, 208.0, 255.0];
const PINK: V3 = [255.0, 104.0, 176.0];
const ROSE: V3 = [236.0, 34.0, 82.0];

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => slapback(fx, s, p, b),
        Slot::Lv2 => halftime(fx, s, p, b),
        Slot::Lv3 => kiss_cam(fx, s, p, b),
        Slot::Low => grand_finale(fx, s, p, b),
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => blasting(s, p, b, who),
        Slot::Lv2 => running(s, p, b, who),
        Slot::Lv3 => kissing(s, p, b, who),
        Slot::Low => on_the_rocket(s, p, b, who),
    }
}

// ---- Slapback

/// How long a blast is on its way, beats.
const FLIES: f64 = 0.5;

/// Three waves of sound that go from floor point `from` to `to`, the first one there at `b` = 0: thick ones in white and blue, or
/// the thin ones of the echo.
fn waves(fx: &mut Fx, from: (f64, f64), to: (f64, f64), b: f64, echo: bool) {
    let (way, far) = (angle(from, to), dist(from, to));
    for i in 0..3 {
        let late = 0.13 * f64::from(i);
        let u = (b + FLIES - late) / FLIES;
        if !(0.0..1.0).contains(&u) {
            continue;
        }
        let r = lerp(44.0, (far - 26.0).max(62.0), u);
        // (as wide as a ball and a half, however far it goes)
        let half = (66.0 / r).min(1.0);
        let at = polar(from, way, r);
        let page = Place::level(up(at, MID + 4.0), way);
        let bow = |r1: f64, half: f64| -> Vec<(f64, f64)> {
            (0..=12)
                .map(|n| {
                    let a = lerp(-half, half, f64::from(n) / 12.0);
                    (r1 * dmath::cos(a) - r, r1 * dmath::sin(a))
                })
                .collect()
        };
        let mut wave = Tool::new(page);
        if echo {
            wave.taper(&bow(r, half), 4.5, 4.5, PALE).flat();
        } else {
            wave.taper(&bow(r, half), 13.0, 13.0, ROYAL)
                .taper(&bow(r + 1.5, 0.92 * half), 5.5, 5.5, WHITE)
                .flat();
        }
        fx.tool(wave);
        fx.glow(up(at, MID), 50.0, if echo { PALE } else { ROYAL }, 0.35);
    }
}

/// Who blasts swells, and is pushed back by it, `b` beats after it went off, toward `way`.
fn blasts(b: f64, way: f64, much: f64) -> Body {
    let breath = seg(b, -0.9, -0.12) * (1.0 - seg(b, -0.06, 0.05));
    let kick = much * (eo(seg(b, 0.0, 0.1)) - eo(seg(b, 0.14, 0.7)));
    let back = polar((0.0, 0.0), way, 9.0 * breath * much - 22.0 * kick);
    Body {
        by: (back.0, back.1, 0.0),
        scale: 1.0 + 0.13 * breath * much,
        roll: dmath::cos(way) * (-13.0 * breath - 16.0 * kick),
        ..Body::SAME
    }
}

/// Whoever a blast hits is blown back toward `way` and rocks, `b` beats after it.
fn blown(b: f64, way: f64, much: f64) -> Body {
    let k = much * (eo(seg(b, 0.0, 0.12)) - eo(seg(b, 0.2, 1.0)));
    let by = polar((0.0, 0.0), way, 26.0 * k);
    let rock = much * 22.0 * wave(1.6 * b) * (1.0 - seg(b, 0.0, 1.3)) * f64::from(u8::from(b > 0.0));
    Body {
        by: (by.0, by.1, 0.0),
        roll: dmath::cos(way) * (26.0 * k) + rock,
        ..Body::SAME
    }
}

fn blasting(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some((t, foe)) = p.told("blast").and_then(|t| Some((t, *t.who.first()?))) else {
        return Body::SAME;
    };
    let from = s.at(t.sq[0]);
    let way = angle(from, s.foot_at(foe, p.one));
    if who == p.who {
        blasts(b + FLIES, way, 1.0)
    } else if who == foe {
        blown(b, way, 1.0)
    } else {
        Body::SAME
    }
}

fn slapback(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((t, foe)) = p.told("blast").and_then(|t| Some((t, *t.who.first()?))) else {
        return;
    };
    let (from, to) = (s.at(t.sq[0]), s.foot_at(foe, p.one));
    let way = angle(from, to);
    waves(fx, from, to, b, false);
    // out of its bell
    let mouth = up(polar(from, way, 44.0), MID + 6.0);
    let shot = (b + FLIES) * s.beat;
    fx.star(mouth, 34.0, WHITE, shot, u64::from(p.sn));
    fx.flash(mouth, ROYAL, 1.6, 130.0, shot);
    if let Some(u) = after(b, -FLIES, 0.9) {
        fx.lane(from, along(from, to, eo(2.0 * u)), 86.0, ROYAL, 0.8 * (1.0 - u));
    }
    if b >= 0.0 {
        let (at, way) = s.side(foe, from);
        fx.blow(at, Some(way), ROYAL, 1.15, b * s.beat, u64::from(p.sn));
    }
}

/// The see-through copy of it: it stays where it stood, with its bell up, until it has blasted somebody as well.
fn echo(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&q) = it.came.sq.first() else { return };
    let at = s.at(q);
    if b >= it.goes {
        bubble_bursts(fx, up(at, MID + 4.0), b - it.goes, PALE, it.id);
    }
    let again = it.all("again").next();
    let foe = again.and_then(|t| t.who.first().copied());
    let to = foe.map(|v| s.foot_at(v, it.from + it.goes * s.beat));
    if let (Some(t), Some(to)) = (again, to) {
        waves(fx, at, to, b - t.b, true);
        if b >= t.b {
            let (hit, way) = s.side(foe.unwrap_or(it.by), at);
            fx.blow(hit, Some(way), PALE, 0.8, (b - t.b) * s.beat, u64::from(it.id) * 3);
        }
    }
    if b >= it.goes {
        return;
    }
    const BLUE: (V3, V3) = (PALE, [0.62, 0.92, 1.3]);
    let pulse = 1.0 - b.rem_euclid(1.0);
    let ring = seg(b, 0.4, 0.8) * pulse;
    fx.light().ring(at, 44.0 + 40.0 * (1.0 - pulse), 4.0, PALE, 0.75 * ring);
    // it swells out of the real one, and is not to be seen while that stands there
    let born = hop(b, 0.15, 1.5);
    let k = seg(dist(s.foot(it.by), at), 24.0, 80.0);
    if born > 0.0 {
        let size = 1.0 + 0.5 * eo(seg(b, 0.15, 1.5));
        bubble(fx, it.by, up(at, MID + 6.0), size, 64.0, BLUE, 0.9 * born * (1.0 - k));
    }
    if k <= 0.0 {
        return;
    }
    // it sways, and swells before its own blast
    let wind = again.map_or(0.0, |t| seg(b, t.b - 1.3, t.b - FLIES) - 0.7 * seg(b, t.b - FLIES, t.b));
    let size = 1.0 + 0.04 * wave(0.5 * b) + 0.24 * wind;
    let (mid, bell_up) = (MID + 8.0 + 5.0 * wave(0.25 * b), 64.0 + 5.0 * wave(0.5 * b));
    bubble(fx, it.by, up(at, mid), size, bell_up, BLUE, k);
}

/// A copy of fighter `who` in a soap bubble at `at`, its bell turned up by `bell` degrees: the bubble's edge and what its glass is
/// tinted with are `col`, and `k` of it is there.
fn bubble(fx: &mut Fx, who: usize, at: P3, size: f64, bell: f64, (col, tint): (V3, V3), k: f64) {
    let page = Place::facing(at, 0.0);
    fx.glow(at, 64.0, col, 0.25 * k);
    let skin = Card::glass(who, page).size(size).tint(tint);
    fx.card(skin.edge(mix(col, WHITE, 0.35), 3.0).fade(0.48 * k));
    let horn = Card::instrument(who, page).size(1.08 * size).roll(bell);
    fx.card(horn.tint(tint.map(|v| 1.3 * v)).fade(0.92 * k));
}

fn hit_by_the_echo(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(t) = it.all("again").next().filter(|t| t.who.first() == Some(&who)) else {
        return Body::SAME;
    };
    let from = it.came.sq.first().map_or((0.0, 0.0), |&q| s.at(q));
    blown(b - t.b, angle(from, s.foot_at(who, it.from + it.goes * s.beat)), 0.6)
}

/// A soap bubble in `col` bursts at `at`, `b` beats ago: its skin flies apart in drops, and a thin ring goes out.
fn bubble_bursts(fx: &mut Fx, at: P3, b: f64, col: V3, seed: u32) {
    let Some(u) = after(b, 0.0, 0.7) else { return };
    let out = eo(u);
    let mut skin = Tool::new(Place::facing(at, 0.0));
    for i in 0..12u32 {
        let d = |k: u64| dice(seed, 7 * u64::from(i) + k);
        let a = (f64::from(i) + 0.5 * d(0)) * dmath::TAU / 12.0;
        let far = 42.0 + (34.0 + 34.0 * d(1)) * out;
        let c = polar((0.0, 0.0), a, far);
        let r = (7.0 + 4.0 * d(2)) * (1.0 - u);
        if r > 1.0 {
            skin.dot((c.0, c.1 - 26.0 * u * u), r, mix(col, WHITE, 0.45 + 0.4 * d(3)))
                .flat();
        }
    }
    fx.tool(skin);
    fx.star(at, 44.0, col, b * 0.5, u64::from(seed));
    fx.glow(at, 70.0, col, 0.5 * (1.0 - u));
}

// ---- HALFTIME

/// When the turf is rolled out, and when it is rolled up again.
const TURF: (f64, f64) = (-3.4, 1.5);
const GRASS: V3 = [38.0, 150.0, 66.0];
const LAWN: V3 = [64.0, 184.0, 80.0];

/// One of them on its way: who, from where, where it is in the middle, and to where.
struct Runner {
    who: usize,
    from: (f64, f64),
    meets: (f64, f64),
    to: (f64, f64),
}

/// All of them. They meet on a ring round the middle, everybody as near as it can to where it comes from, but a quarter
/// further to the right: so they pass each other.
fn runners(s: &Scene, p: &Played) -> Vec<Runner> {
    let mid = middle(s);
    let mut all: Vec<Runner> = (p.all("runs"))
        .filter_map(|t| {
            let (from, to) = (s.at(*t.sq.first()?), s.at(*t.sq.get(1)?));
            Some(Runner {
                who: *t.who.first()?,
                from,
                meets: mid,
                to,
            })
        })
        .collect();
    let comes = |r: &Runner| match dist(mid, r.from) > 20.0 {
        true => angle(mid, r.from),
        false => angle(mid, r.to) + 0.01 * r.who as f64,
    };
    all.sort_by(|a, b| comes(a).total_cmp(&comes(b)));
    let n = all.len().max(1) as f64;
    // (the turn of the ring that fits best)
    let (mut x, mut y) = (0.0, 0.0);
    for (i, r) in all.iter().enumerate() {
        let off = comes(r) - i as f64 * dmath::TAU / n;
        (x, y) = (x + dmath::cos(off), y + dmath::sin(off));
    }
    let turn = dmath::atan2(y, x) + 0.5 * dmath::PI;
    let r = [0.0, 40.0, 48.0, 62.0, 74.0, 84.0, 96.0, 108.0, 120.0][all.len().min(8)];
    for (i, one) in all.iter_mut().enumerate() {
        one.meets = polar(mid, turn + i as f64 * dmath::TAU / n, r);
    }
    all
}

/// The floor point in the middle of the stage.
fn middle(s: &Scene) -> (f64, f64) {
    let g = s.geo;
    g.tc(0.5 * (f64::from(g.cols) - 1.0), 0.5 * (f64::from(g.rows) - 1.0))
}

impl Runner {
    /// Where it is at beat `b`: slow and friendly to the middle, then fast to the other end.
    fn at(&self, b: f64) -> (f64, f64) {
        let x = seg(b, -3.0, 0.0);
        let y = seg(b, 0.0, 1.0);
        let u = 0.5 * (0.75 * x + 0.25 * x * x) + 0.5 * (1.0 - (1.0 - y) * (1.0 - y));
        let (c, m) = (along(self.from, self.to, u), along(self.from, self.to, 0.5));
        let k = dmath::sin(dmath::PI * u);
        let k = k * k;
        (c.0 + (self.meets.0 - m.0) * k, c.1 + (self.meets.1 - m.1) * k)
    }

    /// How high it hops there: twice a beat, and right over a gap.
    fn high(&self, s: &Scene, b: f64) -> f64 {
        if !(-3.0..1.0).contains(&b) {
            return 0.0;
        }
        let open = (-3..=3)
            .filter(|&i| !s.geo.holds(self.at(b + 0.09 * f64::from(i))))
            .count();
        let over = open as f64 / 7.0;
        15.0 * wave(b).abs() * (1.0 - over) + 58.0 * over
    }
}

/// Who gives whom a high five: every enemy gets as many hands as the rules say, those of the nearest.
fn fives(p: &Played, all: &[Runner], s: &Scene) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    let us = s.ring(p.who);
    let foes: Vec<usize> = p.all("five").filter_map(|t| t.who.first().copied()).collect();
    for t in p.all("five") {
        let Some(foe) = t.who.first().and_then(|w| all.iter().find(|r| r.who == *w)) else {
            continue;
        };
        let mut hands: Vec<&Runner> = (all.iter())
            .filter(|r| !foes.contains(&r.who) && (r.who == p.who || s.ring(r.who) == us))
            .collect();
        // (whoever has the fewest so far comes first)
        let had = |r: &Runner| pairs.iter().filter(|&&(m, _): &&(usize, usize)| m == r.who).count() as f64;
        let mut worth: Vec<(f64, usize)> = hands
            .drain(..)
            .map(|r| (dist(r.meets, foe.meets) + 60.0 * had(r), r.who))
            .collect();
        worth.sort_by(|a, b| a.0.total_cmp(&b.0));
        pairs.extend(worth.iter().take(t.n as usize).map(|&(_, m)| (m, foe.who)));
    }
    pairs
}

fn running(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let all = runners(s, p);
    let Some(one) = all.iter().find(|r| r.who == who) else {
        return Body::SAME;
    };
    if b < -3.0 {
        return Body::SAME;
    }
    let (at, foot, h) = (one.at(b), s.foot(who), one.high(s, b));
    let by = if b < 1.0 {
        (at.0 - foot.0, at.1 - foot.1, h)
    } else {
        (0.0, 0.0, 0.0)
    };
    let side = dmath::cos(angle(one.from, one.to));
    let trot = Body {
        by,
        roll: if b < 1.0 { 9.0 * side + 7.0 * wave(b) } else { 0.0 },
        squash: (1.0 - 0.003 * h.min(20.0), 1.0 + 0.004 * h.min(20.0)),
        ..Body::SAME
    };
    let smacked = p.all("five").any(|t| t.who.first() == Some(&who));
    if !smacked || b < 0.0 {
        return trot;
    }
    // like a top: round and round, slower and slower, and it reels before it stands
    let left = 1.0 - seg(b, 0.6, 3.2);
    Body {
        turn: 2160.0 * eo(seg(b, 0.0, 3.2)),
        roll: 17.0 * left * wave(1.25 * b),
        squash: (1.0 + 0.10 * left * wave(2.5 * b).abs(), 1.0 - 0.07 * left),
        ..trot
    }
}

fn halftime(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let all = runners(s, p);
    turf(fx, s, &all, b);
    // their feet
    for r in &all {
        for i in 0..8 {
            let step = -3.0 + 0.5 * f64::from(i);
            if let Some(u) = after(b, step, 0.45) {
                let at = r.at(step);
                if s.geo.holds(at) {
                    fx.puff(
                        up(at, 7.0),
                        17.0,
                        [196.0, 226.0, 178.0],
                        u,
                        u64::from(p.sn) * 9 + i as u64,
                    );
                }
            }
        }
    }
    let pairs = fives(p, &all, s);
    let spot = |who: usize| all.iter().find(|r| r.who == who).map_or((0.0, 0.0), |r| r.meets);
    let screen = |p: P3, q: P3| {
        // (which way it is from one to the other on the screen, clockwise from up)
        dmath::atan2(q.0 - p.0, (q.2 - p.2) - (q.1 - p.1) * 0.72)
    };
    for (i, &(me, foe)) in pairs.iter().enumerate() {
        let k = spring(seg(b, -2.6, -2.1)) * (1.0 - ei(seg(b, 1.1, 1.6)));
        if k <= 0.02 {
            continue;
        }
        let second = pairs[..i].iter().any(|x| x.0 == me);
        let its_side = if second { -1.0 } else { 1.0 };
        // (before whom it hits)
        let mid = behind(s.mid(me), -52.0 * eo(seg(b, -0.3, -0.05)) * (1.0 - seg(b, 0.35, 0.8)));
        // up it goes, waving; back; and down on the other one
        // (held out to its sides, so that nobody takes them for a crown)
        let rest = its_side * (1.12 + 0.30 * wave(b * 0.5 + 0.25 * i as f64));
        // (the short way round)
        let far = screen(up(spot(me), MID), up(spot(foe), MID)) - rest;
        let goal = rest + far - dmath::TAU * (far / dmath::TAU).round();
        let back = rest - 0.55 * (goal - rest).signum() * seg(b, -0.7, -0.25);
        let swing = ei(seg(b, -0.25, 0.0));
        let home = eo(seg(b, 0.28, 0.9));
        let turn = lerp(lerp(back, goal, swing), rest, home);
        let reach = 37.0 + 5.0 * swing * (1.0 - home);
        let base = Place::facing(mid, turn).point((0.0, reach));
        let flat = hop(b, -0.04, 0.2);
        foam_hand(fx, base, turn, 0.92 * k, its_side * (1.0 + 0.22 * flat));
    }
    for t in p.all("five") {
        let Some(&foe) = t.who.first() else { continue };
        let age = b * s.beat;
        if b >= 0.0 {
            let from = pairs.iter().find(|x| x.1 == foe).map_or(spot(foe), |x| spot(x.0));
            let (mut at, way) = s.side(foe, from);
            if b > 0.05 {
                let m = spot(foe);
                at = up(along(m, from, 0.42), MID + 10.0);
            }
            fx.blow(at, Some(way), GOLD, 1.35, age, u64::from(p.sn) + foe as u64);
            fx.chips(
                at,
                Some(way),
                age,
                0.8,
                9,
                340.0,
                ROYAL,
                u64::from(p.sn) * 5 + foe as u64,
            );
            if let Some(u) = after(b, 0.0, 0.5) {
                fx.ring3(at, 40.0 + 90.0 * eo(u), 14.0 * (1.0 - 0.5 * u), WHITE, 1.0 - u);
            }
        }
        // round and round
        if (0.05..3.0).contains(&b) && s.there(foe) {
            let left = 1.0 - seg(b, 1.2, 3.0);
            let (x, y, h) = s.mid(foe);
            for i in 0..2 {
                let a = dmath::TAU * (3.2 * b - 0.35 * b * b) + dmath::PI * f64::from(i);
                let high = h - 14.0 + 30.0 * f64::from(i);
                fx.arc3((x, y, high), 55.0, a, a + 1.9, 10.0 * left, WHITE, 0.9 * left);
            }
        }
    }
}

/// The stage is a football field while they run: grass in two greens, a white line between every two rows, the middle
/// one thicker, and an end zone at both ends.
fn turf(fx: &mut Fx, s: &Scene, all: &[Runner], b: f64) {
    let k = there(b, TURF.0, TURF.1 + 0.5, 0.5);
    if k <= 0.0 {
        return;
    }
    let g = *s.geo;
    // the rows go across the way they run
    let (dx, dy) = all.iter().fold((0.0, 0.0), |d: (f64, f64), r| {
        (d.0 + (r.to.0 - r.from.0).abs(), d.1 + (r.to.1 - r.from.1).abs())
    });
    let sideways = dx >= dy;
    let (rows, cells) = if sideways { (g.cols, g.rows) } else { (g.rows, g.cols) };
    let far = 0.5 * f64::from(rows) * Geo::SQ;
    for i in 0..rows {
        // it is rolled out from the middle to both ends
        let off = (f64::from(i) + 0.5) * Geo::SQ - far;
        let here = eo(seg(k * 1.6 - 0.6 * off.abs() / far.max(1.0), 0.0, 1.0));
        if here <= 0.0 {
            continue;
        }
        let end = i == 0 || i + 1 == rows;
        let col = match (end, i % 2 == 0) {
            (true, _) => mix(ROYAL, GRASS, 0.25),
            (_, true) => GRASS,
            _ => LAWN,
        };
        let mut from = None;
        for j in 0..=cells {
            let on = j < cells
                && if sideways {
                    g.on(i.into(), j.into())
                } else {
                    g.on(j.into(), i.into())
                };
            match (on, from) {
                (true, None) => from = Some(j),
                (false, Some(a)) => {
                    from = None;
                    let (a, z) = (f64::from(a), f64::from(j));
                    let row = f64::from(i);
                    let ((x, y), (w, h)) = if sideways {
                        ((g.x0 + 100.0 * row, 100.0 * a), (100.0, 100.0 * (z - a)))
                    } else {
                        ((g.x0 + 100.0 * a, 100.0 * row), (100.0 * (z - a), 100.0))
                    };
                    fx.floor().rect(x, y, w, h, col, 0.88 * here);
                    // stripes in the end zones, a white line where the row begins
                    if end {
                        let many = ((z - a) * 2.0) as u32;
                        for n in 0..many {
                            let c = 50.0 * f64::from(n) + 25.0;
                            let (p, q) = if sideways {
                                ((x + 22.0, y + c + 16.0), (x + 78.0, y + c - 16.0))
                            } else {
                                ((x + c - 16.0, y + 78.0), (x + c + 16.0, y + 22.0))
                            };
                            fx.floor().line(p, q, 9.0, [226.0, 234.0, 255.0], 0.75 * here);
                        }
                    }
                    if i > 0 {
                        let thick = if (off - 50.0).abs() < 1.0 { 11.0 } else { 6.0 };
                        let (p, q) = if sideways {
                            ((x, y), (x, y + h))
                        } else {
                            ((x, y), (x + w, y))
                        };
                        fx.floor().line(p, q, thick, WHITE, 0.95 * here);
                    }
                    // the short marks between the lines
                    if !end {
                        for n in 0..(z - a) as u32 {
                            let c = 100.0 * f64::from(n) + 50.0;
                            for m in [25.0, 50.0, 75.0] {
                                let (p, q) = if sideways {
                                    ((x + m, y + c - 7.0), (x + m, y + c + 7.0))
                                } else {
                                    ((x + c - 7.0, y + m), (x + c + 7.0, y + m))
                                };
                                fx.floor().line(p, q, 4.0, WHITE, 0.7 * here);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

/// A huge foam hand, wide open, its wrist at `base` and its fingers toward `turn` (clockwise from up on the screen). `wide` is how
/// wide it is, less than 0 for the left one: the thumb is on the other side.
fn foam_hand(fx: &mut Fx, base: P3, turn: f64, size: f64, wide: f64) {
    let (light, dark) = (mix(ROYAL, WHITE, 0.22), mix(ROYAL, INK, 0.45));
    let mut t = Tool::sized(Place::facing(base, turn), size);
    // (thumbs up, whichever side it is on)
    let x = |x: f64| -x * wide;
    t.taper(&[(x(20.0), 26.0), (x(40.0), 44.0), (x(47.0), 58.0)], 10.5, 9.5, ROYAL);
    for (at, long, tilt) in [
        (-22.0, 84.0, -7.0),
        (-7.5, 95.0, -2.0),
        (7.5, 95.0, 3.0),
        (21.5, 85.0, 8.0),
    ] {
        t.rod((x(at), 50.0), (x(at + tilt), long), 9.4, light);
    }
    t.slab(
        &[
            (x(-24.0), 12.0),
            (x(-31.0), 28.0),
            (x(-31.0), 56.0),
            (x(-22.0), 64.0),
            (x(22.0), 64.0),
            (x(31.0), 56.0),
            (x(31.0), 28.0),
            (x(24.0), 12.0),
        ],
        ROYAL,
    )
    .taper(&[(x(-24.0), 44.0), (x(-4.0), 47.0), (x(12.0), 54.0)], 1.8, 1.8, dark)
    .flat()
    .taper(&[(x(-23.0), 33.0), (x(-4.0), 35.0), (x(8.0), 29.0)], 1.8, 1.8, dark)
    .flat()
    .taper(&[(x(22.0), 46.0), (x(12.0), 36.0), (x(10.0), 20.0)], 1.8, 1.8, dark)
    .flat()
    .slab(
        &[(x(-27.0), 0.0), (x(-27.0), 13.0), (x(27.0), 13.0), (x(27.0), 0.0)],
        WHITE,
    );
    fx.tool(t);
}

// ---- KISS CAM

/// The line of a heart, `r` from its middle to its sides.
fn heart(r: f64) -> Vec<(f64, f64)> {
    (0..26)
        .map(|i| {
            let t = f64::from(i) * dmath::TAU / 26.0;
            let side = dmath::sin(t);
            let y = 13.0 * dmath::cos(t) - 5.0 * dmath::cos(2.0 * t) - 2.0 * dmath::cos(3.0 * t) - dmath::cos(4.0 * t);
            (r * side * side * side, r * y / 16.0)
        })
        .collect()
}

/// A plump heart at `at`, leaning by `roll`.
fn plump_heart(fx: &mut Fx, at: P3, r: f64, roll: f64, col: V3) {
    if r < 2.0 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll));
    t.slab(&heart(r), col)
        .oval((-0.45 * r, 0.38 * r), 0.2 * r, 0.13 * r, mix(col, WHITE, 0.75))
        .flat();
    fx.tool(t);
}

/// One half of a broken heart.
fn half_heart(fx: &mut Fx, at: P3, r: f64, roll: f64, left: bool, col: V3) {
    let side = if left { -1.0 } else { 1.0 };
    let crack = [(0.0, 0.32), (0.16, 0.1), (-0.12, -0.18), (0.12, -0.45), (0.0, -1.05)];
    let mut line: Vec<(f64, f64)> = heart(r).into_iter().filter(|p| p.0 * side > 0.04 * r).collect();
    // (from the notch at its top round the outside to its tip)
    line.sort_by(|a, b| {
        let turn = |p: &(f64, f64)| dmath::atan2(p.1 + 0.2 * r, side * p.0);
        turn(b).total_cmp(&turn(a))
    });
    line.extend(crack.iter().rev().map(|&(x, y)| (x * r, y * r)));
    let mut t = Tool::new(Place::facing(at, roll));
    t.slab(&line, col);
    fx.tool(t);
}

/// Red lips printed on the glass of `who`, `k` of them there.
fn lips(fx: &mut Fx, s: &Scene, who: usize, side: f64, k: f64) {
    if k <= 0.0 || !s.there(who) {
        return;
    }
    let (x, y, h) = s.mid(who);
    let mut t = Tool::sized(
        Place::facing((x + 15.0 * side, y + 34.0, h + 34.0), 0.28 * side),
        1.25 * k,
    );
    t.slab(
        &[
            (-20.0, 1.0),
            (-12.0, 8.0),
            (-5.0, 11.0),
            (0.0, 8.0),
            (5.0, 11.0),
            (12.0, 8.0),
            (20.0, 1.0),
            (0.0, 2.5),
        ],
        ROSE,
    )
    .flat()
    .slab(
        &[
            (-20.0, -1.0),
            (0.0, -0.5),
            (20.0, -1.0),
            (11.0, -10.0),
            (0.0, -13.0),
            (-11.0, -10.0),
        ],
        ROSE,
    )
    .flat();
    fx.tool(t);
}

/// How far they have been dragged at beat `b`: a jerk on every beat, and the rest at once.
fn dragged(b: f64) -> f64 {
    0.24 * eo(seg(b, -2.0, -1.55)) + 0.26 * eo(seg(b, -1.0, -0.6)) + 0.5 * ei(seg(b, -0.42, 0.0))
}

/// One of the two in the heart: who, from where, to where, and where the other one is going to be.
type Sweetheart = (usize, (f64, f64), (f64, f64), (f64, f64));

/// The two in the heart, or the one who is alone in it.
fn sweethearts(s: &Scene, p: &Played) -> Vec<Sweetheart> {
    if let Some(t) = p.told("couple").filter(|t| t.sq.len() == 4 && t.who.len() == 2) {
        let q: Vec<(f64, f64)> = t.sq.iter().map(|&q| s.at(q)).collect();
        return vec![(t.who[0], q[0], q[2], q[3]), (t.who[1], q[1], q[3], q[2])];
    }
    let alone = p.told("echo").filter(|t| t.sq.len() == 2);
    let alone = alone.and_then(|t| Some((*t.who.first()?, s.at(t.sq[0]), s.at(t.sq[1]))));
    alone.map(|(who, from, to)| (who, from, to, to)).into_iter().collect()
}

fn kissing(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(&(_, from, to, other)) = sweethearts(s, p).iter().find(|x| x.0 == who) else {
        return Body::SAME;
    };
    if b < -3.0 {
        return Body::SAME;
    }
    let alone = other == to;
    // (which way it is pulled on the screen; two who are over each other lean to the right)
    let goal = if alone { to } else { other };
    let way = angle(from, goal);
    let side = if (goal.0 - from.0).abs() < 8.0 {
        1.0
    } else {
        (goal.0 - from.0).signum()
    };
    let (at, foot) = (along(from, to, dragged(b)), s.foot(who));
    // it leans back with all its might, and goes in head first
    let pull = seg(b, -2.3, -1.9) * (1.0 - seg(b, -0.3, -0.08));
    let shiver = 2.5 * pull * wave(6.0 * b);
    let mut body = Body {
        by: if b < 0.0 {
            (at.0 - foot.0, at.1 - foot.1, 0.0)
        } else {
            (0.0, 0.0, 0.0)
        },
        roll: side * (-24.0 * pull + 30.0 * seg(b, -0.2, 0.0) * (1.0 - seg(b, 0.0, 0.5))) + shiver,
        ..Body::SAME
    };
    if alone {
        // flat on its face
        let flat = eo(seg(b, 0.02, 0.2)) * (1.0 - spring(seg(b, 1.25, 1.75)));
        body.squash = (1.0 + 0.42 * flat, 1.0 - 0.55 * flat);
        body.roll += side * 78.0 * eo(seg(b, 0.02, 0.2)) * (1.0 - eo(seg(b, 1.25, 1.6)));
        return body;
    }
    // glass on glass, and then they sit there and glow
    let touch = 9.0 * (ei(seg(b, -0.12, 0.0)) - eo(seg(b, 0.35, 0.9)));
    let on = polar((0.0, 0.0), way, touch);
    let press = hop(b, -0.06, 0.45);
    let blush = eo(seg(b, 0.05, 0.35)) * (1.0 - seg(b, 2.2, 3.2));
    let toward = angle(to, other);
    let across = dmath::cos(toward).abs();
    body.by = (body.by.0 + on.0, body.by.1 + on.1, 0.0);
    body.squash = (
        1.0 - 0.16 * press * across,
        1.0 + 0.10 * press * across - 0.10 * press * (1.0 - across),
    );
    body.tint = dyed(s.color(who), PINK, 0.62 * blush);
    body.glow = 0.22 * blush;
    body.roll += 6.0 * blush * wave(0.5 * b) * side;
    body
}

fn kiss_cam(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let both = sweethearts(s, p);
    let Some(&(first, _, to, other)) = both.first() else {
        return;
    };
    let alone = both.len() == 1;
    let beat = 1.0 - b.rem_euclid(1.0);
    big_screen(fx, p, &both, b);
    // where they kiss, and how it is seen
    let kiss = if alone { to } else { along(to, other, 0.5) };
    let love = seg(b, -2.9, -2.5) * (1.0 - seg(b, 2.0, 2.8));
    let pulse = 1.0 + 0.10 * beat * beat;
    // everybody in the picture stands in a heart of light, and they meet in a big one
    let mut lit = |at: (f64, f64), r: f64, k: f64| {
        let line: Vec<(f64, f64)> = heart(r).iter().map(|&(x, y)| (at.0 + x, at.1 - y)).collect();
        fx.floor().poly(&line, ROSE, 0.55 * k);
        fx.light().poly(&line, PINK, 0.45 * k);
    };
    let big = spring(seg(b, -0.05, 0.4)) * love;
    if big > 0.0 {
        lit((kiss.0, kiss.1 + 8.0), 128.0 * big * pulse, 1.0);
    }
    for &(who, ..) in &both {
        let k = love * (1.0 - seg(b, -0.1, 0.1));
        if k > 0.0 {
            lit(s.foot(who), 66.0 * k * pulse, k);
        }
    }
    if alone {
        // the echo waits for it, all in pink
        let k = seg(b, -2.8, -2.3) * f64::from(u8::from(b < 0.0));
        if k > 0.0 {
            lit(to, 60.0 * k * pulse, 0.8 * k);
            let at = up(to, MID + 7.0 + 4.0 * wave(0.5 * b));
            bubble(
                fx,
                p.who,
                at,
                1.0 + 0.07 * beat,
                14.0 * wave(0.5 * b),
                (PINK, [1.3, 0.80, 1.12]),
                k,
            );
        }
        bubble_bursts(fx, up(to, MID + 6.0), b, mix(PALE, PINK, 0.35), p.sn);
    }
    // a string of little hearts pulls them together
    let ends = if alone {
        (s.foot(first), to)
    } else {
        (s.foot(first), s.foot(both[1].0))
    };
    let gap = dist(ends.0, ends.1);
    if (-2.7..-0.05).contains(&b) && gap > 100.0 {
        let k = seg(b, -2.7, -2.3);
        let n = (gap / 46.0).round().max(2.0);
        for i in 1..n as u32 {
            let u = f64::from(i) / n;
            let hang = 26.0 * (1.0 - seg(b, -2.1, -1.8)) * bump(u);
            let at = along(ends.0, ends.1, u);
            let r = k * (11.0 + 4.0 * wave(b + 0.13 * f64::from(i)).abs());
            plump_heart(fx, up(at, MID + 4.0 - hang), r, 0.0, PINK);
        }
    }
    // red hearts over their heads
    let heads: Vec<P3> = both.iter().map(|&(who, ..)| s.top(who)).collect();
    for (i, &(x, y, h)) in heads.iter().enumerate() {
        let k = spring(seg(b, -2.8, -2.3)) * (1.0 - seg(b, -0.06, 0.0));
        let at = (x, y + 1.0, h + 58.0 + 5.0 * wave(b + 0.3 * i as f64));
        plump_heart(
            fx,
            at,
            27.0 * k * (1.0 + 0.22 * beat * beat),
            0.12 * wave(0.5 * b),
            ROSE,
        );
    }
    // their heels scrape over the boards
    for &(who, ..) in &both {
        for (i, at) in [-2.0, -1.0, -0.42].into_iter().enumerate() {
            if let Some(u) = after(b, at, 0.6) {
                let foot = s.foot_at(who, p.one + at * s.beat);
                fx.dust(foot, 44.0, u, u64::from(p.sn) + i as u64);
            }
        }
    }
    if b < 0.0 {
        return;
    }
    let (age, seed) = (b * s.beat, u64::from(p.sn));
    if alone {
        fx.blow(up(to, 20.0), None, PALE, 1.1, age, seed);
        fx.dust(to, 90.0, seg(b, 0.02, 0.7), seed);
        // its heart breaks, and the halves fall down beside it
        let (x, y, h) = (to.0, to.1, 104.0 + 20.0 * (1.0 - seg(b, 0.0, 0.3)));
        let split = eo(seg(b, 0.15, 0.6));
        let falls = ei(seg(b, 0.6, 1.5));
        if b < 1.9 {
            let r = 40.0 * spring(seg(b, 0.0, 0.2)) * (1.0 - seg(b, 1.6, 1.9));
            for (left, side) in [(true, -1.0), (false, 1.0)] {
                let at = (
                    x + side * (22.0 * split + 26.0 * falls),
                    y + 2.0,
                    (h - 86.0 * falls).max(16.0),
                );
                half_heart(fx, at, r, side * (0.35 * split + 0.9 * falls), left, ROSE);
            }
        }
        return;
    }
    let at = up(kiss, MID + 10.0);
    fx.blow(at, None, PINK, 1.5, age, seed);
    fx.shock(kiss, 210.0, seg(age, 0.0, 0.45), PINK);
    // one fat heart over them, and it bursts into little ones
    let over = (headroom(s, up(kiss, 0.0)) - 70.0).clamp(96.0, 168.0);
    let fat = up(kiss, over);
    const POP: f64 = 0.75;
    if b < POP {
        let r = 62.0 * spring(seg(b, 0.0, 0.35)) * (1.0 + 0.25 * ei(seg(b, POP - 0.2, POP)));
        plump_heart(fx, fat, r, 0.05 * wave(b), ROSE);
    } else if let Some(u) = after(b, POP, 1.5) {
        fx.star(fat, 70.0, PINK, (b - POP) * s.beat, seed + 3);
        for i in 0..11u32 {
            let d = |k: u64| dice(p.sn, 5 * u64::from(i) + k);
            let a = (f64::from(i) + 0.6 * d(0)) * dmath::TAU / 11.0;
            let far = (70.0 + 80.0 * d(1)) * eo(u);
            let (x, y) = polar((0.0, 0.0), a, far);
            let at = (fat.0 + x, fat.1 + 2.0, fat.2 + 0.75 * y - 150.0 * u * u);
            let r = (13.0 + 9.0 * d(2)) * (1.0 - ei(u));
            plump_heart(fx, at, r, 0.6 * wave(u + d(3)), if i % 2 == 0 { ROSE } else { PINK });
        }
    }
    let k = seg(b, 0.12, 0.25) * (1.0 - seg(b, 2.3, 2.9));
    let side = if both[0].2.0 <= both[1].2.0 { 1.0 } else { -1.0 };
    lips(fx, s, both[0].0, side, k);
    lips(fx, s, both[1].0, -side, k);
}

/// The big screen: all pink, both of them in one heart. Alone in it, the heart breaks.
fn big_screen(fx: &mut Fx, p: &Played, both: &[Sweetheart], b: f64) {
    let k = seg(b, -3.2, -2.9) * (1.0 - seg(b, 2.4, 2.9));
    if k <= 0.0 {
        return;
    }
    let alone = both.len() == 1;
    let (a, z) = (both[0].0, both.get(1).map_or(p.who, |x| x.0));
    // (left is who is on the left)
    let (a, z) = match !alone && both[0].1.0 > both[1].1.0 {
        true => (z, a),
        false => (a, z),
    };
    let beat = 1.0 - b.rem_euclid(1.0);
    // (the show writes the move's name on the wall when there are two in all: small beside it)
    let (near, r) = if alone {
        (0.33, 0.36)
    } else {
        (0.44 - 0.16 * eo(seg(b, -0.3, 0.05)), 0.46)
    };
    let wide = if alone { 0.88 } else { 1.06 } + 0.09 * beat * beat;
    let broken = if alone { eo(seg(b, 0.1, 0.5)) } else { 0.0 };
    let lamps = fx.lamps();
    lamps.fill(mix(PINK, [120.0, 40.0, 90.0], 0.75 * broken), k);
    for x in [-2.35, 2.35] {
        if !alone {
            lamps.heart((x, 0.05 * wave(b)), 0.42 * wide, mix(ROSE, WHITE, 0.55), k);
        }
    }
    lamps.heart((0.0, -0.05), wide, ROSE, k);
    lamps.fighter(a, (-near, 0.12), r, k);
    lamps.fighter(z, (near, 0.12), r, k * if alone { 0.55 * (1.0 - broken) } else { 1.0 });
    if broken > 0.0 {
        let line = [(0.0, 0.95), (0.22, 0.45), (-0.2, 0.1), (0.2, -0.35), (0.0, -1.0)];
        for w in line.windows(2) {
            lamps.line(w[0], w[1], 0.2 * broken, INK, k);
        }
    }
}

// ---- GRAND FINALE

/// When the rocket is lit, when it is out of sight, when its passenger comes back, and when that lies on the boards again.
const LIT: f64 = -2.0;
const GONE: f64 = -0.35;
const FALLS: f64 = 0.55;
const LANDS: f64 = 1.05;
/// How long the picture in the sky lives, beats.
const GLITTERS: f64 = 2.7;

/// Whom it is tied to, and the floor point it stands on.
fn passenger(s: &Scene, p: &Played) -> Option<(usize, (f64, f64))> {
    let t = p.told("rocket")?;
    Some((*t.who.first()?, s.at(*t.sq.first()?)))
}

/// The middle of its picture in the sky: over its own square, but as far to the front and to the middle as all of it needs
/// to be seen.
fn sky(s: &Scene, foot: (f64, f64)) -> P3 {
    const HIGH: f64 = 236.0;
    let g = s.geo;
    let x = foot.0.clamp(g.x0 + 150.0, (g.x1() - 150.0).max(g.x0 + 150.0));
    let (mut y, front) = (foot.1, Geo::SQ * f64::from(g.rows));
    while y < front && headroom(s, (x, y, 0.0)) < HIGH + 70.0 {
        y += 50.0;
    }
    (x, y, (headroom(s, (x, y, 0.0)) - HIGH).clamp(50.0, 250.0))
}

/// How high the rocket is over the boards.
fn risen(b: f64) -> f64 {
    let u = seg(b, LIT, GONE);
    900.0 * u * u * (0.35 + 0.65 * u)
}

fn on_the_rocket(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some((_, foot)) = passenger(s, p).filter(|x| x.0 == who) else {
        return if who == p.who { bows(b) } else { Body::SAME };
    };
    if b < GONE {
        let shake = 2.4 * wave(9.0 * b) * seg(b, -2.6, LIT) * (1.0 - seg(b, LIT, LIT + 0.4));
        return Body {
            by: (shake, 0.0, risen(b)),
            scale: 1.0 - 0.45 * seg(b, LIT, GONE),
            ring: 1.0 - 0.6 * seg(b, LIT, LIT + 0.4),
            ..Body::SAME
        };
    }
    if b < -0.03 {
        return Body {
            hidden: true,
            ring: 0.4,
            ..Body::SAME
        };
    }
    // there it hangs in the middle of its own picture, black all over; then down it comes, and flops
    let top = sky(s, foot);
    let u = seg(b, FALLS, LANDS);
    let flop = hop(b, LANDS - 0.04, LANDS + 0.5);
    let bounce = 26.0 * hop(b, LANDS + 0.3, LANDS + 0.75);
    let soot = 1.0 - seg(b, 2.6, 3.9);
    let (over, down) = (1.0 - u, 1.0 - u * u);
    let kicks = 14.0 * wave(3.0 * b) * f64::from(u8::from(b < FALLS));
    let rocks = 9.0 * wave(2.0 * (b - LANDS)) * (1.0 - seg(b, LANDS, 2.2)) * f64::from(u8::from(b > LANDS));
    Body {
        by: (
            (top.0 - foot.0) * over,
            (top.1 - foot.1) * over,
            (top.2 - 24.0) * down + bounce,
        ),
        roll: kicks - 200.0 * u * (1.0 - u) + rocks,
        scale: 0.58 + 0.42 * u,
        squash: (1.0 + 0.45 * flop, 1.0 - 0.55 * flop),
        tint: [lerp(1.0, 0.20, soot), lerp(1.0, 0.18, soot), lerp(1.0, 0.22, soot)],
        ring: 0.4 + 0.6 * u,
        ..Body::SAME
    }
}

/// It lights the fuse, and looks up.
fn bows(b: f64) -> Body {
    let k = hop(b, -3.0, -2.2) + 0.7 * hop(b, -0.1, 0.8);
    Body {
        squash: (1.0 + 0.08 * k, 1.0 - 0.10 * k),
        ..Body::SAME
    }
}

fn grand_finale(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((foe, foot)) = passenger(s, p) else { return };
    let (seed, one) = (p.sn, u64::from(p.sn));
    // it is night
    let night = seg(b, -2.4, -0.7) * (1.0 - seg(b, 1.5, 2.6));
    fx.out.dark = fx.out.dark.max(0.62 * night);
    let col = s.color(foe);
    let bright = mix(col, WHITE, 0.25);
    let lamps = fx.lamps();
    lamps.fill([14.0, 16.0, 58.0], night);
    for i in 0..15u32 {
        let d = |k: u64| dice(77, 3 * u64::from(i) + k);
        let at = (-5.6 + 0.8 * f64::from(i) + 0.5 * d(0), -0.75 + 1.5 * d(1));
        lamps.disc(at, 0.07 + 0.05 * wave(0.5 * b + d(2)).abs(), WHITE, 0.9 * night);
    }
    if let Some(u) = after(b, 0.0, 0.9) {
        lamps.fill(bright, 0.8 * (1.0 - u));
    }
    if b < GONE {
        rocket(fx, s, foe, foot, b, seed);
    }
    if b >= LIT {
        // what it leaves behind: smoke at its foot, and a pillar of it
        cloud(fx, up(foot, 18.0), 92.0, 12, SMOKE, seg(b, LIT, LIT + 1.5), seed);
        for i in 0..9u32 {
            let at = LIT + 0.35 + 0.14 * f64::from(i);
            if let Some(u) = after(b, at, 1.4) {
                let high = risen(at) + 20.0;
                fx.puff(
                    up((foot.0 + 8.0 * wave(0.37 * f64::from(i)), foot.1), high),
                    30.0,
                    SMOKE,
                    0.15 + 0.85 * u,
                    one * 13 + u64::from(i),
                );
            }
        }
        fx.flash(up(foot, 30.0), FIRE, 2.0, 160.0, (b - LIT) * s.beat);
        fx.scorch(foot, 46.0, 0.8 * seg(b, LIT, LIT + 0.3) * (1.0 - seg(b, 2.4, 3.4)), one);
    }
    if b < 0.0 {
        return;
    }
    // boom: the whole sky is its instrument
    let (g, sky) = (s.geo, sky(s, foot));
    let age = b * s.beat;
    fx.star(sky, 150.0, bright, age, one);
    fx.glow(sky, 230.0, bright, 0.8 * (1.0 - seg(b, 0.0, 0.7)));
    fx.flash(sky, bright, 2.6, 400.0, age);
    for i in 0..3u32 {
        fx.embers(
            sky,
            f64::from(i) * dmath::TAU / 3.0 + 0.4,
            age,
            1.0,
            16,
            620.0,
            bright,
            one + u64::from(i),
        );
    }
    if let Some(u) = after(b, 0.0, 0.8) {
        fx.ring3(sky, 40.0 + 210.0 * eo(u), 16.0 * (1.0 - u), WHITE, 1.0 - u);
    }
    if let Some(u) = after(b, -0.12, GLITTERS) {
        fx.sparks_of(Sparks {
            who: foe,
            place: Place::facing(sky, 0.0),
            size: 4.3,
            u,
            seed,
        });
        let shines = 1.0 - seg(u, 0.6, 1.0);
        fx.lit(sky, bright, 1.7 * shines, 330.0);
        // the nine squares under it are bright, and it rains on them
        for i in 0..26u32 {
            let d = |k: u64| dice(seed, 900 + 6 * u64::from(i) + k);
            let at = 0.32 + 1.15 * d(0);
            if let Some(v) = after(b, at, 0.6) {
                let q = (foot.0 + 290.0 * (d(1) - 0.5), foot.1 + 290.0 * (d(2) - 0.5));
                if !g.holds(q) {
                    continue;
                }
                let h = lerp(260.0, 4.0, ei(v));
                let hot = if i % 3 == 0 { GOLD } else { bright };
                fx.trail(&[up(q, h + 60.0), up(q, h + 30.0), up(q, h)], 9.0, hot, 1.0);
                fx.glow(up(q, h), 18.0, hot, 0.6);
            }
        }
    }
    for (i, t) in p.all("sparks").enumerate() {
        let Some(&v) = t.who.first().filter(|_| b >= t.b) else {
            continue;
        };
        let (x, y, h) = s.top(v);
        fx.blow(
            (x, y + 4.0, h - 6.0),
            None,
            GOLD,
            0.95,
            (b - t.b) * s.beat,
            one * 5 + i as u64,
        );
        fx.sparks((x, y, h), bright, 16, (b - t.b) * s.beat, one + i as u64);
    }
    // plop
    if s.there(foe) && b >= FALLS {
        if b < LANDS {
            let (x, y, h) = s.mid(foe);
            for i in 0..5u32 {
                let up_there = f64::from(i) * 44.0 + 30.0;
                fx.puff(
                    (x, y - 1.0, h + up_there),
                    26.0 - 2.0 * f64::from(i),
                    SOOT,
                    0.2 + 0.14 * f64::from(i),
                    one + u64::from(i),
                );
            }
        } else {
            let late = b - LANDS;
            cloud(
                fx,
                up(foot, 12.0),
                86.0,
                10,
                mix(SOOT, SMOKE, 0.35),
                seg(late, 0.0, 1.0),
                seed + 7,
            );
            fx.shock(foot, 100.0, seg(late, 0.0, 0.5), SMOKE);
            // it goes on smoking
            let (x, y, h) = s.top(foe);
            for i in 0..5u32 {
                let u = (0.55 * b + f64::from(i) / 5.0).rem_euclid(1.0);
                let k = 1.0 - seg(b, 3.0, 3.9);
                fx.puff(
                    (x + 12.0 * wave(0.6 * u + 0.2 * f64::from(i)), y, h + 6.0 + 62.0 * u),
                    (13.0 + 9.0 * u) * k,
                    SOOT,
                    0.2 + 0.8 * u,
                    one * 3 + u64::from(i),
                );
            }
        }
    }
}

/// The rocket behind its passenger, in royal blue with a white stripe, tied on with a white strap; its fuse hisses, and
/// then it goes.
fn rocket(fx: &mut Fx, s: &Scene, foe: usize, foot: (f64, f64), b: f64, seed: u32) {
    let k = spring(seg(b, -3.3, -2.85));
    if k <= 0.0 {
        return;
    }
    let u = seg(b, LIT, GONE);
    // (in the back there is less room over it)
    let fits = (headroom(s, up(foot, 0.0)) / 190.0).clamp(0.62, 1.0);
    let size = k * (1.0 - 0.45 * u) * fits;
    let (x, y, h) = s.mid(foe);
    // (it stands on the side where there is room)
    let side = if foot.0 > 0.5 * (s.geo.x0 + s.geo.x1()) + 20.0 {
        -1.0
    } else {
        1.0
    };
    let at = (x + 40.0 * side * size, y - 20.0, h + 10.0 * size);
    let place = Place::facing(at, 0.0);
    let mut t = Tool::sized(place, size);
    // the stick, the tube, its cone, its fins
    t.rod((0.0, -52.0), (0.0, 20.0), 4.0, [206.0, 160.0, 100.0]);
    for fin in [-1.0, 1.0] {
        t.slab(
            &[
                (16.0 * fin, -26.0),
                (33.0 * fin, -42.0),
                (33.0 * fin, -22.0),
                (16.0 * fin, 2.0),
            ],
            ROSE,
        );
    }
    t.slab(&[(-19.0, -30.0), (-19.0, 74.0), (19.0, 74.0), (19.0, -30.0)], ROYAL)
        .slab(&[(-19.0, 34.0), (-19.0, 54.0), (19.0, 54.0), (19.0, 34.0)], WHITE)
        .slab(&[(-19.0, -24.0), (-19.0, -14.0), (19.0, -14.0), (19.0, -24.0)], WHITE)
        .slab(&[(-26.0, 74.0), (0.0, 122.0), (26.0, 74.0)], ROSE)
        .slab(&[(-13.0, 78.0), (-2.0, 106.0), (-3.0, 78.0)], mix(ROSE, WHITE, 0.45))
        .flat();
    let tail = place.point((0.0, -34.0 * size));
    fx.tool(t);
    // the strap round both
    let mut strap = Tool::sized(Place::facing((x, y + 40.0 * size, h + 34.0 * size), 0.0), size);
    let line: Vec<(f64, f64)> = (0..=8)
        .map(|i| {
            let v = f64::from(i) / 8.0;
            (side * lerp(-41.0, 52.0, v), 1.0 - 12.0 * bump(v) + 4.0 * v)
        })
        .collect();
    strap
        .taper(&line, 6.0, 6.0, WHITE)
        .dot((side * 4.0, -10.0), 8.5, GOLD)
        .metal();
    fx.tool(strap);
    if b < LIT {
        // the fuse, shorter and shorter
        let left = 1.0 - seg(b, -2.9, LIT);
        let tip = (
            tail.0 - side * 10.0 * left,
            tail.1 + 24.0 * left,
            tail.2 - 14.0 * (1.0 - left),
        );
        fx.pipe(
            &[(tail, 2.6), (between(tail, tip, 0.5), 2.6), (tip, 2.6)],
            [214.0, 188.0, 140.0],
            0.0,
        );
        fx.glow(tip, 26.0, FIRE, 0.9);
        fx.sparks(
            tip,
            GOLD,
            9,
            (b * 3.0).rem_euclid(1.0) * 0.25,
            u64::from(seed) + (b * 3.0).floor().abs() as u64,
        );
        little_star(fx, tip, 13.0 + 4.0 * wave(5.3 * b), 3.0 * b, GOLD);
        return;
    }
    // fire
    let flick = 1.0 + 0.16 * wave(8.7 * b);
    let mut fire = Tool::sized(Place::facing(tail, 0.0), size * flick);
    for (wide, long, col) in [
        (21.0, 96.0, FIRE),
        (14.0, 66.0, GOLD),
        (7.0, 36.0, [255.0, 250.0, 226.0]),
    ] {
        fire.slab(
            &[
                (-wide, 2.0),
                (-0.95 * wide, -0.3 * long),
                (0.0, -long),
                (0.95 * wide, -0.3 * long),
                (wide, 2.0),
            ],
            col,
        )
        .flat();
    }
    fx.tool(fire);
    fx.glow(tail, 70.0 * size, FIRE, 0.8);
    fx.lit(tail, FIRE, 2.6 * (1.0 - 0.6 * u), 190.0);
}
