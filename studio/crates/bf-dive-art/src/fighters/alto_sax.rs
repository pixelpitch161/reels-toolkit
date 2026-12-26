//! Alto Sax, the light show: It only moves the lights, and the lights do things lights should never do.

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};

use bf_picture::dive::air::{Band, Panes};
use bf_picture::dive::tricks::*;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => shadow_boxing(fx, s, p, b),
        Slot::Lv2 => laser_show(fx, s, p, b),
        Slot::Lv3 => live_via_satellite(fx, s, p, b),
        Slot::Low => sunny_side_up(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if it.came.name == "film" {
        the_film(fx, s, it, b);
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => punched(s, p, b, who),
        Slot::Lv2 => pounces(s, p, b, who),
        Slot::Lv3 => stomps(s, p, b, who),
        Slot::Low => fries(s, p, b, who),
    }
}

fn held(_: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    pressed(stepped_on(it, b) * 0.45)
}

// ---- what it works with

/// The colour of its light.
const ORCHID: V3 = [226.0, 92.0, 236.0];
/// A shadow, and what is black of its lamps.
const BLACK: V3 = [16.0, 12.0, 24.0];
const CASE: V3 = [54.0, 48.0, 70.0];

/// Everybody on the stage now.
fn everybody(s: &Scene) -> Vec<usize> {
    let mut all = Vec::new();
    while let Some(f) = s.nearest((0.0, 0.0), f64::MAX, |v| all.contains(&v)) {
        all.push(f);
    }
    all
}

/// A point as it is seen: to the right and up the screen, in floor units.
fn seen(p: P3) -> (f64, f64) {
    (p.0, (p.2 - p.1) * FRAC_1_SQRT_2)
}

/// The line round all of these, as they are seen.
fn round_all(pts: &[P3]) -> Vec<P3> {
    let mut all = pts.to_vec();
    all.sort_by(|a, b| {
        seen(*a)
            .0
            .total_cmp(&seen(*b).0)
            .then(seen(*a).1.total_cmp(&seen(*b).1))
    });
    let turns = |o: P3, a: P3, b: P3| {
        let (o, a, b) = (seen(o), seen(a), seen(b));
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    let half = |pts: &mut dyn Iterator<Item = &P3>| {
        let mut line: Vec<P3> = Vec::new();
        for &p in pts {
            while line.len() > 1 && turns(line[line.len() - 2], line[line.len() - 1], p) <= 0.0 {
                line.pop();
            }
            line.push(p);
        }
        line.pop();
        line
    };
    let mut line = half(&mut all.iter());
    line.extend(half(&mut all.iter().rev()));
    line
}

/// An oval on the floor round `at`, `long` toward `way` and `wide` across.
fn oval(at: (f64, f64), way: f64, long: f64, wide: f64) -> Vec<(f64, f64)> {
    let turn = |i: u32| {
        let (x, y) = polar((0.0, 0.0), f64::from(i) * dmath::TAU / 28.0, 1.0);
        polar(polar(at, way, long * x), way + FRAC_PI_2, wide * y)
    };
    (0..28).map(turn).collect()
}

/// A lamp with two doors at `at` that shines at `to`, `k` of its size; `on` is how bright.
fn lamp(fx: &mut Fx, at: P3, to: P3, k: f64, on: f64) {
    let page = Place::axis(at, (to.0 - at.0, to.1 - at.1, to.2 - at.2));
    let mut t = Tool::sized(page, k);
    t.slab(
        &[
            (-36.0, -15.0),
            (-28.0, -21.0),
            (14.0, -25.0),
            (14.0, 25.0),
            (-28.0, 21.0),
            (-36.0, 15.0),
        ],
        CASE,
    );
    for x in [-24.0, -12.0] {
        t.slab(&[(x, -20.0), (x + 5.0, -21.0), (x + 5.0, 21.0), (x, 20.0)], BLACK);
    }
    t.slab(&[(12.0, -30.0), (23.0, -30.0), (23.0, 30.0), (12.0, 30.0)], ORCHID);
    let glass = mix([120.0, 110.0, 140.0], WHITE, on);
    t.slab(&[(23.0, -24.0), (29.0, -20.0), (29.0, 20.0), (23.0, 24.0)], glass);
    if on > 0.3 {
        t.hot();
    }
    for y in [-1.0, 1.0] {
        t.slab(
            &[(20.0, 30.0 * y), (24.0, 26.0 * y), (46.0, 40.0 * y), (44.0, 47.0 * y)],
            CASE,
        );
    }
    fx.tool(t);
}

/// A ray of light from `p` to `q`, `w` wide.
fn ray(fx: &mut Fx, p: P3, q: P3, w: f64, col: V3, a: f64) {
    let line = Band {
        pts: (0..=8).map(|i| (between(p, q, f64::from(i) / 8.0), 0.5 * w)).collect(),
        col,
        core: 0.22,
        ink: false,
        a,
    };
    fx.band(line, 2);
}

/// The light between a lamp at `from` and an oval on the floor, sorted at `at`.
fn cone(fx: &mut Fx, from: P3, r: f64, on: &[(f64, f64)], at: P3, k: f64) {
    let lens = (0..8).map(|i| {
        let (x, y) = polar((0.0, 0.0), f64::from(i) * dmath::TAU / 8.0, r);
        (from.0 + x, from.1 - y * FRAC_1_SQRT_2, from.2 + y * FRAC_1_SQRT_2)
    });
    let line: Vec<P3> = lens.chain(on.iter().map(|&p| up(p, 0.0))).collect();
    fx.panes(
        at,
        Panes {
            edge: Vec::new(),
            panes: vec![(round_all(&line), [255.0, 250.0, 236.0], 0.34 * k)],
            glint: 0.0,
        },
    );
}

// ---- Shadow boxing

/// When the lamp clicks, when the shadow gets up, and when the light goes out again.
const CLICK: f64 = -3.0;
const RISES: f64 = -1.4;
const OFF: f64 = 0.6;

/// A boxing glove on a page: where its fist is, which way that points, and how big it is.
#[derive(Clone, Copy)]
struct Glove {
    at: (f64, f64),
    way: f64,
    big: f64,
}

/// The middle of the shadow's body, on its page: a ball's shadow is a disc.
const BELLY: (f64, f64) = (0.0, 74.0);

/// A shadow as a flat black paper doll with a glowing edge, its feet in the middle of `page`: the round shadow of the ball of
/// `foe`, with its instrument on it, but with legs, arms and two gloves.
fn boxer(fx: &mut Fx, foe: usize, page: Place, size: f64, stands: f64, gloves: [Glove; 2]) {
    // (its body, what is on that, and its arms before both: sorted at its belly, and under everybody's feet while it lies)
    let belly = page.point((BELLY.0 * size, BELLY.1 * size));
    let nearer = |by: f64| Place {
        at: behind(belly, -by),
        ..page
    };
    let own = |p: (f64, f64)| (p.0 - BELLY.0, p.1 - BELLY.1);
    let side = |i: usize| if i == 0 { -1.0 } else { 1.0 };
    let shoulder = |i: usize| (34.0 * side(i), 78.0);
    let elbow = |i: usize| {
        let (a, c) = (
            shoulder(i),
            polar(gloves[i].at, gloves[i].way + PI, 28.0 * gloves[i].big),
        );
        let bent = (1.0 - dist(a, c) / 66.0).max(0.0);
        (
            lerp(a.0, c.0, 0.5) + 34.0 * side(i) * bent,
            lerp(a.1, c.1, 0.5) - 30.0 * bent,
        )
    };
    let edges = [(5.0, ORCHID), (0.0, BLACK)];
    let mut t = Tool::sized(nearer(0.0), size);
    for (more, col) in edges {
        for x in [-1.0, 1.0] {
            let leg = [own((13.0 * x, 40.0)), own((19.0 * x, 8.0))];
            t.taper(&leg, 9.0 + more, 8.0 + more, col).flat();
            t.oval(own((25.0 * x, 7.0)), 15.0 + more, 9.0 + more, col).flat();
        }
        t.oval((0.0, 0.0), 42.0 + more, 42.0 + more, col).flat();
    }
    fx.tool(t);
    let card = Card::instrument(foe, nearer(9.0 + 3.0 * stands)).size(1.15 * size);
    fx.card(card.tint([0.95, 0.42, 3.2]));
    let mut t = Tool::sized(nearer(3.0 + 13.0 * stands), size);
    for (more, col) in edges {
        for (i, glove) in gloves.iter().enumerate() {
            let wrist = polar(glove.at, glove.way + PI, 24.0 * glove.big);
            let arm = [own(shoulder(i)), own(elbow(i)), own(wrist)];
            t.taper(&arm, 8.0 + more, 8.0 + more, col).flat();
        }
    }
    for (i, Glove { at, way, big }) in gloves.into_iter().enumerate() {
        // (its thumb is on the inside)
        let put = |x: f64, y: f64| own(polar(polar(at, way, big * x), way + FRAC_PI_2, big * y * side(i)));
        for (more, col) in [(5.0, BLACK), (0.0, ORCHID)] {
            let m = more / big;
            let cuff = [
                put(-14.0, -14.0 - m),
                put(-32.0 - m, -13.0 - m),
                put(-32.0 - m, 13.0 + m),
                put(-14.0, 14.0 + m),
            ];
            t.slab(&cuff, if more > 0.0 { col } else { WHITE }).flat();
            let fist = [put(-4.0, 0.0), put(8.0, -1.0)];
            t.taper(&fist, 20.0 * big + more, 21.0 * big + more, col).flat();
        }
        for (more, col) in [(3.5, BLACK), (0.0, mix(ORCHID, WHITE, 0.28))] {
            let thumb = [put(-9.0, 15.0), put(9.0, 19.0)];
            t.taper(&thumb, 7.0 * big + more, 8.0 * big + more, col).flat();
        }
        t.oval(put(12.0, -8.0), 6.5 * big, 5.0 * big, mix(ORCHID, WHITE, 0.75))
            .flat();
    }
    fx.tool(t);
}

/// A place on the floor.
type Foot = (f64, f64);

/// The two squares it is about: that of the one in the light, and that of its shadow, and who stands there.
fn lit_and_shaded(s: &Scene, p: &Played) -> Option<(Foot, Foot, Option<usize>)> {
    let t = p.told("shadow")?;
    let (at, on) = (s.at(*t.sq.first()?), s.at(*t.sq.get(1)?));
    // (with nothing behind it, it stands right behind its owner)
    let on = if at == on { (at.0, at.1 - 60.0) } else { on };
    Some((at, on, t.who.get(1).copied()))
}

fn shadow_boxing(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (Some((at, on, other)), Some(foe)) = (lit_and_shaded(s, p), p.foe()) else {
        return;
    };
    let (way, far) = (angle(at, on), dist(at, on));
    // the lamp comes up out of the Alto, and its light goes on
    let me = s.mid(p.who);
    let comes = eo(seg(b, -3.7, -3.2)) - ei(seg(b, OFF + 0.25, OFF + 0.6));
    let room = headroom(s, me) - 36.0;
    let high = room.min(120.0);
    let aside = polar(
        (0.0, 0.0),
        angle((me.0, me.1), at),
        lerp(92.0, 26.0, seg(high, 30.0, 100.0)),
    );
    let hangs = (
        me.0 + aside.0 * comes,
        me.1 + aside.1 * comes,
        me.2 + (high + 5.0 * wave(b / 2.0)) * comes,
    );
    let lit = if b < CLICK { 0.0 } else { 1.0 - seg(b, OFF, OFF + 0.12) };
    if comes > 0.02 {
        lamp(fx, hangs, up(at, 40.0), comes, lit);
    }
    fx.out.dark = fx
        .out
        .dark
        .max(0.6 * eo(seg(b, -3.4, CLICK)) * (1.0 - seg(b, OFF + 0.2, OFF + 0.9)));
    if lit > 0.0 {
        let pool = oval(polar(at, way, 0.46 * far), way, 0.5 * far + 72.0, 72.0);
        fx.light().poly(&pool, [255.0, 250.0, 236.0], 0.66 * lit);
        let on = oval(at, 0.0, 58.0, 58.0);
        cone(fx, hangs, 20.0 * comes, &on, behind(up(at, MID), 46.0), lit);
        fx.flash(hangs, WHITE, 1.0, 90.0, (b - CLICK) * s.beat);
    }
    // the shadow: it grows over the floor, gets up, winds up, punches, and drops flat when the light is gone
    let grows = eo(seg(b, CLICK, -2.45));
    let gone = seg(b, OFF + 0.45, OFF + 0.8);
    if grows <= 0.0 || gone >= 1.0 {
        return;
    }
    let stands = if b < OFF {
        spring(seg(b, RISES, RISES + 0.6))
    } else {
        1.0 - ei(seg(b, OFF, OFF + 0.4))
    };
    let (dx, dy) = polar((0.0, 0.0), way, 1.0);
    // (lying it is as long as the floor lets it, standing it is big, but it never hides its owner or leaves the picture)
    let floor = |d: &f64| s.geo.holds(polar(at, way, *d));
    let ends = (4..20)
        .map(|i| 10.0 * f64::from(i))
        .take_while(floor)
        .last()
        .unwrap_or(40.0);
    let long = lerp(((ends - 14.0) / 142.0).clamp(0.6, 1.25), 1.0, stands);
    let most = (headroom(s, up(on, 0.0)) / 118.0).max(0.88);
    let big = if other.is_some() {
        1.45
    } else {
        lerp(1.25, 0.8, dy.max(0.0))
    };
    let size = grows * lerp(1.0, big.min(most), stands.clamp(0.0, 1.0)) * (1.0 - gone);
    let lies = up(polar(at, way, 14.0), 3.0);
    let back = if other.is_some() { 36.0 } else { 0.0 };
    let foot = polar(on, way + PI, 6.0);
    let foot = (foot.0, foot.1 + 14.0 - back, 4.0);
    // (it leans back to wind up, and into the punch)
    let into = seen(up(at, MID)).0 - seen(foot).0;
    let into = if into > 0.0 { 1.0 } else { -1.0 };
    let winds = eo(seg(b, -0.85, -0.4));
    let out = if b < 0.0 {
        ei(seg(b, -0.13, 0.0))
    } else {
        1.0 - 0.8 * eo(seg(b, 0.22, 0.6))
    };
    let upright = Place::facing(foot, into * (0.34 * out - 0.2 * winds * (1.0 - out)));
    let y = between((dx, dy, 0.0), upright.y, stands);
    let l = (y.0 * y.0 + y.1 * y.1 + y.2 * y.2).sqrt().max(0.2) / long;
    let page = Place {
        at: between(lies, foot, stands),
        x: between((-dy, dx, 0.0), upright.x, stands),
        y: (y.0 / l, y.1 / l, y.2 / l),
    };
    // where somebody is on the page of the standing one
    let on_page = |q: P3| {
        let (a, c) = (seen(q), seen(page.at));
        ((a.0 - c.0) / size.max(0.1), (a.1 - c.1) / size.max(0.1))
    };
    // it warms up on the floor, winds up as it stands, and then one straight punch
    let warm = (1.0 - stands).clamp(0.0, 1.0) * seg(b, -2.6, -2.4);
    let jab = |i: usize| hop((b * 2.0).rem_euclid(2.0), i as f64, i as f64 + 0.7) * warm;
    let guard = |i: usize| Glove {
        at: (
            if i == 0 { -52.0 } else { 52.0 },
            104.0 + 30.0 * jab(i) + 3.0 * wave(b + 0.5 * i as f64),
        ),
        way: FRAC_PI_2 + if i == 0 { -0.25 } else { 0.25 },
        big: 1.0,
    };
    let punch = |from: Glove, at: (f64, f64), r: f64, away: f64| {
        let to = angle(from.at, at);
        let back = polar(from.at, to + PI, away);
        let ready = along(from.at, back, winds * (1.0 - out));
        Glove {
            at: along(ready, polar(at, to + PI, r), out),
            way: turned(from.way, to, winds),
            big: 1.0 + 0.4 * out,
        }
    };
    // (with the arm that has the longer way)
    let i = usize::from(into < 0.0);
    let mut gloves = [guard(0), guard(1)];
    gloves[i] = punch(gloves[i], on_page(up(at, MID)), 66.0, 44.0);
    if let Some(v) = other {
        gloves[1 - i] = punch(gloves[1 - i], on_page(s.top(v)), 26.0, 20.0);
    }
    boxer(fx, foe, page, size, stands, gloves);
    // its shadow on the floor ties it to its owner
    let tie = [polar(at, way, 20.0), (page.at.0, page.at.1)];
    fx.floor().line(tie[0], tie[1], 22.0 * size, ORCHID, 0.9);
    fx.floor().line(tie[0], tie[1], 13.0 * size, BLACK, 1.0);
    if let Some(age) = after(b, 0.0, 1.5) {
        let age = age * s.beat;
        fx.blow(
            up(polar(at, way, 40.0), MID),
            Some(way + PI),
            ORCHID,
            1.1,
            age,
            u64::from(p.sn),
        );
        if let Some(v) = other {
            fx.blow(s.top(v), None, ORCHID, 0.7, age, u64::from(p.sn) + 7);
        }
    }
}

/// The punch throws its owner toward the light, and hits whoever stands in the shadow on the head.
fn punched(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some((at, on, other)) = lit_and_shaded(s, p) else {
        return Body::SAME;
    };
    if b < 0.0 {
        return Body::SAME;
    }
    if p.foe() == Some(who) {
        let far = 46.0 * eo(seg(b, 0.0, 0.16)) * (1.0 - ei(seg(b, 0.5, 1.0)));
        let by = polar((0.0, 0.0), angle(on, at), far);
        return Body {
            by: (by.0, by.1, 20.0 * hop(b, 0.0, 0.45)),
            roll: 30.0 * by.0.signum() * bump(seg(b, 0.0, 1.0)),
            squash: (1.0 - 0.3 * (1.0 - seg(b, 0.0, 0.3)), 1.0),
            ..Body::SAME
        };
    }
    if other == Some(who) {
        let flat = 1.0 - seg(b, 0.0, 0.5);
        return Body {
            squash: (1.0 + 0.2 * flat, 1.0 - 0.45 * flat),
            ..Body::SAME
        };
    }
    Body::SAME
}

// ---- LASER SHOW

/// When each pounce lands, how long it is in the air, and when the dot is gone for good.
const LANDS: [f64; 3] = [-1.5, -0.5, 0.0];
const LEAPS: [f64; 3] = [0.35, 0.35, 0.45];
const DARK: f64 = -0.2;

/// The four squares the cat is on, one after the other.
fn stops(s: &Scene, p: &Played) -> Option<[(f64, f64); 4]> {
    let t = p.told("dot")?;
    let at = |i: usize| t.sq.get(i).map(|&q| s.at(q));
    let (from, mut way) = (at(0)?, [at(1)?, at(2)?, at(3)?]);
    if let Some(splat) = p.told("splat") {
        way[2] = s.at(*splat.sq.get(1)?);
    }
    Some([from, way[0], way[1], way[2]])
}

/// Where the dot is on the floor.
fn dot_at(stops: &[(f64, f64); 4], b: f64) -> Option<(f64, f64)> {
    if !(-3.05..DARK).contains(&b) {
        return None;
    }
    // (just before its paws)
    let ahead = |i: usize| {
        let (p, q) = (stops[i], stops[i + 1]);
        if dist(p, q) < 1.0 {
            (p.0 + 64.0, p.1 + 10.0)
        } else {
            polar(p, angle(p, q), 66.0)
        }
    };
    let ways = [
        (-2.0, 0.22, ahead(0), stops[1]),
        (-1.64, 0.16, stops[1], ahead(1)),
        (-1.0, 0.22, ahead(1), stops[2]),
        (-0.64, 0.14, stops[2], ahead(2)),
        (-0.46, 0.3, ahead(2), stops[3]),
    ];
    let mut at = ahead(0);
    for (t, takes, p, q) in ways {
        if b >= t {
            at = along(p, q, eo(seg(b, t, t + takes)));
        }
    }
    let (x, y) = polar((0.0, 0.0), dmath::TAU * 1.5 * b, 9.0);
    Some((at.0 + x, at.1 + 0.7 * y))
}

fn laser_show(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (Some(stops), Some(foe)) = (stops(s, p), p.foe()) else {
        return;
    };
    let light = 1.0 - seg(b, 0.45, 1.0);
    fx.out.dark = fx.out.dark.max(0.86 * eo(seg(b, -3.7, -3.4)) * light);
    let me = s.top(p.who);
    // first the great show, all colours at once: and then it is one little dot
    if b < -3.0 {
        let k = eo(seg(b, -3.8, -3.6));
        let shut = ei(seg(b, -3.3, -3.0));
        let to = dot_at(&stops, -3.0).unwrap_or(stops[0]);
        for i in 0..8 {
            let col = [ORCHID, [40.0, 214.0, 255.0], [70.0, 250.0, 110.0], [255.0, 206.0, 40.0]][i % 4];
            let fan = 0.34 * i as f64 - 1.2 + 0.3 * wave(1.5 * b + 0.25 * i as f64);
            let end = (
                me.0 + 900.0 * dmath::sin(fan),
                me.1 - 120.0 + 90.0 * (i % 2) as f64,
                me.2 + 620.0 * dmath::cos(fan),
            );
            ray(fx, me, between(end, up(to, 2.0), shut), 14.0, col, 0.9 * k);
        }
    }
    if let Some(dot) = dot_at(&stops, b) {
        ray(fx, me, up(dot, 2.0), 5.0, ORCHID, 0.75);
        fx.pool(dot, 52.0, ORCHID, 1.0);
        fx.floor().disc(dot, 15.0, ORCHID, 1.0);
        fx.light().disc(dot, 15.0, ORCHID, 0.8);
        fx.light().disc(dot, 7.5, WHITE, 1.0);
        fx.lit(up(dot, 20.0), ORCHID, 0.5, 130.0);
    }
    // (and there it is again)
    let k = seg(b, 0.62, 0.68) * (1.0 - seg(b, 1.05, 1.1));
    if k > 0.0 {
        let top = s.top(foe);
        let on = behind((top.0, top.1, top.2 - 10.0), -40.0);
        ray(fx, me, on, 5.0, ORCHID, 0.75 * k);
        fx.glow(on, 34.0, ORCHID, k);
        let mut dot = Tool::sized(Place::facing(on, 0.0), k);
        dot.oval((0.0, 0.0), 13.0, 9.0, ORCHID)
            .flat()
            .oval((0.0, 0.0), 6.0, 4.0, WHITE)
            .flat();
        fx.tool(dot);
    }
    let own = pounces(s, p, b, foe);
    let i = LANDS.iter().position(|&t| b < t).unwrap_or(2);
    let air = seg(b, LANDS[i] - LEAPS[i], LANDS[i] - LEAPS[i] + 0.12) * (1.0 - seg(b, 0.0, 0.05));
    let look = match dot_at(&stops, b) {
        Some(q) if air <= 0.0 => angle((s.mid(foe).0, s.mid(foe).1), q),
        _ => angle(stops[i], stops[i + 1]),
    };
    let grown = spring(seg(b, -3.0, -2.6)) * (1.0 - ei(seg(b, 0.95, 1.1)));
    cat(fx, s, foe, &own, look, air, grown, b);
    if let Some(age) = after(b, 0.0, 1.5) {
        let age = age * s.beat;
        let at = if p.told("splat").is_some_and(|t| t.who.len() > 1) {
            up(stops[3], 60.0)
        } else {
            up(stops[3], 14.0)
        };
        fx.blow(at, None, ORCHID, 1.2, age, u64::from(p.sn));
    }
}

/// What makes a cat of the ball of `foe`: two ears, a tail and two paws, `grown` 0 to 1. It looks toward `look`, and `air` is how
/// far it is stretched out in a leap.
#[allow(clippy::too_many_arguments)]
fn cat(fx: &mut Fx, s: &Scene, foe: usize, own: &Body, look: f64, air: f64, grown: f64, b: f64) {
    if grown <= 0.02 {
        return;
    }
    let mid = s.mid(foe);
    let fur = s.color(foe);
    let (dark, pale) = (mix(fur, INK, 0.45), mix(fur, WHITE, 0.45));
    let tilt = own.roll.to_radians();
    // (a point of its ball, right and up from its middle, wherever that is and however flat)
    let on = |x: f64, y: f64| {
        let (x, y) = polar((0.0, 0.0), angle((0.0, 0.0), (x, -y)) + tilt, dist((0.0, 0.0), (x, y)));
        (x * own.squash.0, (42.0 - y) * own.squash.1 - 42.0)
    };
    let mut ears = Tool::new(Place::facing(behind(mid, 6.0), 0.0));
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        // (they flick, first one and then the other)
        let flick = 9.0 * hop((b + 0.5 * i as f64).rem_euclid(1.0), 0.0, 0.25);
        let high = 40.0 + 36.0 * grown;
        let ear = |wide: f64, k: f64| {
            [
                on(side * (30.0 - wide), 28.0 + 3.0 * k),
                on(side * (30.0 + flick), lerp(34.0, high, k)),
                on(side * (30.0 + 0.7 * wide), 18.0 + 3.0 * k),
            ]
        };
        ears.slab(&ear(22.0, 1.0), fur);
        ears.slab(&ear(11.0, 0.72), [255.0, 150.0, 190.0]).flat();
    }
    fx.tool(ears);
    // its tail is on the other side of where it looks, and never still
    let (lx, ly) = polar((0.0, 0.0), look, 1.0);
    let back = if lx > 0.15 { -1.0 } else { 1.0 };
    let sway = 16.0 * wave(b) + 7.0 * wave(3.0 * b);
    let curve = |u: f64| {
        let bow = |p: [(f64, f64); 3], u: f64| along(along(p[0], p[1], u), along(p[1], p[2], u), u);
        if u < 0.6 {
            bow([(26.0, -18.0), (92.0, -34.0), (86.0, 18.0)], u / 0.6)
        } else {
            bow([(86.0, 18.0), (81.0, 52.0), (104.0, 62.0)], (u - 0.6) / 0.4)
        }
    };
    let tail: Vec<(P3, f64)> = (0..=12)
        .map(|i| {
            let u = f64::from(i) / 12.0;
            let (x, y) = curve(u);
            let (x, y) = (
                back * (26.0 + (x - 26.0) * grown + sway * u * u),
                (y + 18.0) * grown - 18.0 - 30.0 * air * u,
            );
            let (x, y) = on(x, y);
            let at = (mid.0 + x, mid.1 - y * FRAC_1_SQRT_2, mid.2 + y * FRAC_1_SQRT_2);
            (behind(at, 24.0), lerp(9.5, 7.0, u) * grown.min(1.0))
        })
        .collect();
    fx.pipe(&tail[..10], fur, 0.0);
    fx.pipe(&tail[9..], pale, 0.0);
    // two paws, tucked in or stretched out for the dot
    let mut paws = Tool::new(Place::facing(behind(mid, -30.0), 0.0));
    for side in [-1.0, 1.0] {
        let tucked = on(side * 17.0 + 12.0 * lx, -36.0);
        let (x, y) = (lx, -ly * FRAC_1_SQRT_2);
        let out = (52.0 * x - side * 14.0 * y, 52.0 * y + side * 14.0 * x + 8.0);
        let c = along(tucked, out, air);
        paws.oval(c, 12.0 * grown, 10.0 * grown, fur);
        for toe in [-0.45, 0.45] {
            paws.oval((c.0 + toe * 11.0, c.1 - 4.0), 1.8, 4.0, dark).flat();
        }
    }
    fx.tool(paws);
}

/// It crouches before every leap, stretches in it, and comes down flat on its nose; or it hits the friend who is in its way and
/// drops back.
fn pounces(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let (Some(stops), Some(splat)) = (stops(s, p), p.told("splat")) else {
        return Body::SAME;
    };
    let friend = splat.who.get(1).copied();
    if friend == Some(who) {
        let flat = if b < 0.0 { 0.0 } else { 1.0 - spring(seg(b, 0.1, 0.7)) };
        return Body {
            squash: (1.0 + 0.3 * flat, 1.0 - 0.45 * flat),
            ..Body::SAME
        };
    }
    if p.foe() != Some(who) {
        return Body::SAME;
    }
    // (its bar would lie across its ears)
    let mut own = Body {
        bar: 1.0 - seg(b, -3.0, -2.8) * (1.0 - seg(b, 0.0, 0.1)),
        ..Body::SAME
    };
    for i in 0..3 {
        let (lands, takes) = (LANDS[i], LEAPS[i]);
        let side = (stops[i + 1].0 - stops[i].0).signum();
        let crouch =
            seg(b, lands - takes - 0.4, lands - takes - 0.15) * (1.0 - seg(b, lands - takes - 0.05, lands - takes));
        own.squash.0 += 0.14 * crouch;
        own.squash.1 -= 0.2 * crouch;
        own.by.0 += 5.0 * crouch * wave(4.0 * b);
        let flies = hop(b, lands - takes, lands);
        own.squash.0 -= 0.1 * flies;
        own.squash.1 += 0.1 * flies;
        // (the dot goes out under its nose: it paddles in the air)
        let paddles = if i == 2 {
            16.0 * wave(3.5 * b) * seg(b, DARK - 0.02, DARK + 0.05)
        } else {
            0.0
        };
        own.roll += (16.0 * side + paddles) * flies;
        if i < 2 {
            let down = hop(b, lands - 0.02, lands + 0.2);
            own.squash.0 += 0.12 * down;
            own.squash.1 -= 0.16 * down;
        }
    }
    let mut falls = 0.0;
    if friend.is_some() {
        // over to its friend and off its head again
        let (here, end) = (stops[2], stops[3]);
        falls = 0.4;
        let (u, back) = (seg(b, -LEAPS[2], 0.0), eo(seg(b, 0.0, falls)));
        let k = u * (1.0 - back);
        own.by.0 += (end.0 - here.0) * k;
        own.by.1 += (end.1 - here.1) * k;
        own.by.2 += 74.0 * k + 70.0 * bump(u) * f64::from(u8::from(b < 0.0)) + 30.0 * hop(b, 0.0, falls);
    }
    if b >= falls {
        let flat = 1.0 - spring(seg(b, falls + 0.55, falls + 1.1));
        own.squash = (1.0 + 0.5 * flat, 1.0 - 0.62 * flat);
    }
    own
}

// ---- LIVE VIA SATELLITE

/// When the first of the nine squares goes dark, and when the picture is on.
const GOES_DARK: f64 = -2.3;
const LIVE: f64 = -1.5;
/// How long the Alto is in the air before it lands on the picture.
const JUMPS: f64 = 0.55;

/// A ball pressed flat, `k` of the way (1: a pancake).
fn pressed(k: f64) -> Body {
    Body {
        squash: (1.0 + 0.5 * k, 1.0 - 0.7 * k),
        ..Body::SAME
    }
}

/// How hard somebody steps on the one on the picture just now.
fn stepped_on(it: &Stay, b: f64) -> f64 {
    let one = |t: &Told| {
        if b < t.b {
            0.0
        } else {
            1.0 - spring(seg(b, t.b + 0.08, t.b + 0.5))
        }
    };
    it.all("step").map(one).fold(0.0, f64::max)
}

/// The enemy `on` as a film on `nine` squares round `mid`: `dark` is how far each has gone dark, `light` how bright the picture is,
/// `press` how flat the enemy is pressed on it.
#[allow(clippy::too_many_arguments)]
fn film(
    fx: &mut Fx,
    (on, color): (usize, V3),
    mid: (f64, f64),
    nine: &[Sq],
    b: f64,
    dark: impl Fn(usize) -> f64,
    light: f64,
    press: f64,
) {
    let bob = bump(b.rem_euclid(1.0));
    let place = Place::level((mid.0, mid.1 - 12.0 * bob * (1.0 - press) + 50.0 * press, 0.0), 0.0);
    let card = Card::new(on, place)
        .size(2.9)
        .squash(1.0 + 0.03 * bob + 0.12 * press, 1.0 - 0.03 * bob - 0.6 * press)
        .roll(7.0 * wave(b / 2.0))
        .edge(color, 3.0)
        .fade(1.7 * light);
    for (i, &q) in nine.iter().enumerate() {
        fx.film(&[q], &card, dark(i));
    }
}

/// What a camera shows round its picture: its four corners, and a red light that blinks on the beats.
fn finder(fx: &mut Fx, s: &Scene, nine: &[Sq], b: f64, k: f64) {
    let ends = |of: fn(&Sq) -> i8| {
        (
            nine.iter().map(of).min().unwrap_or(0),
            nine.iter().map(of).max().unwrap_or(0),
        )
    };
    let ((c0, c1), (r0, r1)) = (ends(|q| q.c), ends(|q| q.r));
    for (c, x) in [(c0, 1.0), (c1, -1.0)] {
        for (r, y) in [(r0, 1.0), (r1, -1.0)] {
            if !nine.contains(&Sq { c, r }) {
                continue;
            }
            let at = s.at(Sq { c, r });
            let at = (at.0 - 38.0 * x, at.1 - 38.0 * y);
            for (dx, dy) in [(38.0 * x, 0.0), (0.0, 38.0 * y)] {
                fx.floor().line(at, (at.0 + dx, at.1 + dy), 7.0, WHITE, 0.9 * k);
                fx.light().line(at, (at.0 + dx, at.1 + dy), 7.0, WHITE, 0.6 * k);
            }
        }
    }
    let red = nine.first().map(|&q| s.at(q)).map(|(x, y)| (x - 12.0, y - 12.0));
    if let Some(at) = red.filter(|_| b.rem_euclid(1.0) < 0.55) {
        fx.floor().disc(at, 17.0, INK, k);
        fx.floor().disc(at, 13.0, [255.0, 16.0, 0.0], k);
    }
}

/// A white satellite with two orchid wings, its middle at `at`: its dish looks along `aim` on the page.
fn satellite(fx: &mut Fx, at: P3, size: f64, roll: f64, aim: f64, blinks: bool) {
    let mut t = Tool::sized(Place::facing(at, roll), size);
    let shade = [178.0, 186.0, 206.0];
    let white = [240.0, 242.0, 248.0];
    for x in [-1.0, 1.0] {
        t.rod((22.0 * x, 2.0), (44.0 * x, 2.0), 4.5, shade);
        t.slab(
            &[
                (38.0 * x, -22.0),
                (112.0 * x, -22.0),
                (112.0 * x, 26.0),
                (38.0 * x, 26.0),
            ],
            mix(ORCHID, INK, 0.55),
        );
        for i in 0..3 {
            let a = 42.0 + 23.5 * f64::from(i);
            let cell = |y0: f64, y1: f64| [(a * x, y0), ((a + 19.0) * x, y0), ((a + 19.0) * x, y1), (a * x, y1)];
            t.slab(&cell(-18.0, 0.0), ORCHID)
                .slab(&cell(4.0, 22.0), mix(ORCHID, WHITE, 0.3));
        }
    }
    t.slab(&[(-26.0, -28.0), (26.0, -28.0), (26.0, 34.0), (-26.0, 34.0)], white);
    t.slab(&[(10.0, -28.0), (26.0, -28.0), (26.0, 34.0), (10.0, 34.0)], shade);
    t.slab(&[(-26.0, -8.0), (26.0, -8.0), (26.0, 4.0), (-26.0, 4.0)], GOLD);
    t.rod((0.0, 34.0), (0.0, 46.0), 3.5, shade);
    let lamp = if blinks {
        [255.0, 84.0, 76.0]
    } else {
        [120.0, 24.0, 34.0]
    };
    t.dot((0.0, 50.0), 9.0, lamp);
    // the dish: a bowl that opens to what it looks at
    let c = polar((0.0, -30.0), aim, 8.0);
    let bowl: Vec<(f64, f64)> = (0..=10)
        .map(|i| polar(c, aim + FRAC_PI_2 + PI * f64::from(i) / 10.0, 30.0))
        .collect();
    t.slab(&bowl, white)
        .slab(&oval(c, aim + FRAC_PI_2, 30.0, 12.0), [104.0, 92.0, 150.0]);
    t.rod(c, polar(c, aim, 25.0), 3.0, shade)
        .dot(polar(c, aim, 27.0), 7.0, ORCHID);
    fx.tool(t);
    if blinks {
        let place = Place::facing(at, roll).point((0.0, 50.0 * size));
        fx.glow(place, 46.0, [255.0, 60.0, 60.0], 0.9);
    }
}

/// The two boots the Alto jumps in, under a ball with its middle at `mid`.
fn boots(fx: &mut Fx, mid: P3, k: f64) {
    if k <= 0.02 {
        return;
    }
    let mut t = Tool::sized(Place::facing(behind(mid, -34.0), 0.0), k);
    for x in [-1.0, 1.0] {
        let c = (19.0 * x, -46.0);
        t.slab(
            &[
                (c.0 - 11.0, c.1),
                (c.0 + 11.0, c.1),
                (c.0 + 10.0, c.1 + 18.0),
                (c.0 - 10.0, c.1 + 18.0),
            ],
            WHITE,
        );
        t.oval((c.0 + 3.0 * x, c.1 - 2.0), 18.0, 10.0, mix(ORCHID, INK, 0.35));
        t.slab(
            &[
                (c.0 - 15.0 + 3.0 * x, c.1 - 13.0),
                (c.0 + 15.0 + 3.0 * x, c.1 - 13.0),
                (c.0 + 17.0 + 3.0 * x, c.1 - 6.0),
                (c.0 - 17.0 + 3.0 * x, c.1 - 6.0),
            ],
            INK,
        );
    }
    fx.tool(t);
}

/// One of these boots as big and see-through as a ghost, its sole at `at`: `a` is how clear.
fn ghost_boot(fx: &mut Fx, at: P3, size: f64, a: f64) {
    if a <= 0.0 {
        return;
    }
    let page = Place::facing(at, 0.0);
    let on = |pts: &[(f64, f64)]| -> Vec<P3> { pts.iter().map(|&(x, y)| page.point((size * x, size * y))).collect() };
    let shoe = [
        (-21.0, 7.0),
        (21.0, 7.0),
        (20.0, 15.0),
        (14.0, 22.0),
        (-14.0, 22.0),
        (-20.0, 15.0),
    ];
    let shaft = [(-12.0, 21.0), (12.0, 21.0), (13.0, 50.0), (-13.0, 50.0)];
    let sole = [(-22.0, 0.0), (22.0, 0.0), (22.0, 8.0), (-22.0, 8.0)];
    let edge = [
        (-22.0, 0.0),
        (22.0, 0.0),
        (22.0, 9.0),
        (20.0, 15.0),
        (13.0, 22.0),
        (13.0, 50.0),
        (-13.0, 50.0),
        (-13.0, 22.0),
        (-20.0, 15.0),
        (-22.0, 9.0),
    ];
    fx.panes(
        behind(at, -30.0),
        Panes {
            edge: on(&edge),
            panes: vec![
                (on(&shaft), WHITE, 0.85 * a),
                (on(&shoe), mix(ORCHID, INK, 0.2), 0.85 * a),
                (on(&sole), INK, 0.85 * a),
            ],
            glint: 0.6,
        },
    );
}

fn live_via_satellite(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (Some(t), Some(foe)) = (p.told("live"), p.foe()) else {
        return;
    };
    let Some((&mid, nine)) = t.sq.get(1).zip(t.sq.get(2..)) else {
        return;
    };
    let mid = s.at(mid);
    fx.out.dark = fx.out.dark.max(0.5 * eo(seg(b, -3.4, -2.6)) * (1.0 - seg(b, 0.3, 1.0)));
    // it slides in from the nearer side, and is off again once the picture is on the floor
    let side = if mid.0 < 0.5 * s.geo.side() { -1.0 } else { 1.0 };
    let high = (headroom(s, up((mid.0, mid.1 - 40.0), 0.0)) - 66.0).clamp(90.0, 215.0);
    let (comes, leaves) = (eo(seg(b, -3.8, -2.9)), ei(seg(b, 0.45, 1.3)));
    // (over the picture, or beside it if it hid somebody there)
    let feet: Vec<P3> = everybody(s)
        .into_iter()
        .map(|f| s.mid_at(f, p.one - 3.0 * s.beat))
        .collect();
    let free = |x: f64| {
        let at = seen((x, mid.1 - 40.0, high));
        let far = |&p: &P3| dist((0.6 * at.0, at.1), (0.6 * seen(p).0, seen(p).1));
        feet.iter().map(far).fold(100.0, f64::min)
    };
    let mut over = mid.0;
    for x in [mid.0 - 130.0 * side, mid.0 + 130.0 * side, mid.0 - 240.0 * side] {
        if free(x) > free(over) + 1.0 && x > 90.0 && x < s.geo.side() - 90.0 {
            over = x;
        }
    }
    let at = (
        over + side * (620.0 * (1.0 - comes) + 700.0 * leaves),
        mid.1 - 40.0,
        high + 7.0 * wave(b / 2.0) + 260.0 * leaves,
    );
    let them = s.mid(foe);
    let (from, to) = (seen(at), seen(them));
    let aim = angle((from.0, from.1), (to.0, to.1));
    if comes > 0.0 && leaves < 1.0 {
        satellite(
            fx,
            at,
            0.92,
            side * 0.16 * (1.0 - comes) - side * 0.3 * leaves,
            aim,
            (2.0 * b).rem_euclid(1.0) < 0.5,
        );
    }
    // what it sees, and what it throws on the floor
    let films = eo(seg(b, -2.75, -2.5)) * (1.0 - seg(b, 0.35, 0.5));
    let lens = up((at.0, at.1), at.2 - 34.0);
    if films > 0.0 {
        let ball: Vec<P3> = (0..18)
            .map(|i| Place::facing(them, 0.0).point(polar((0.0, 0.0), f64::from(i) * dmath::TAU / 18.0, 54.0)))
            .chain([(lens.0 - 5.0, lens.1, lens.2), (lens.0 + 5.0, lens.1, lens.2)])
            .collect();
        let pulse = 0.12 * hop(b, 0.0, 0.3);
        let eye = Panes {
            edge: Vec::new(),
            panes: vec![(round_all(&ball), ORCHID, (0.30 + pulse) * films)],
            glint: 0.0,
        };
        fx.panes(behind(them, 40.0), eye);
        let shows = seg(b, LIVE - 0.1, LIVE + 0.1) * films;
        let corners: Vec<P3> = nine
            .iter()
            .flat_map(|&q| {
                [(-50.0, -50.0), (50.0, -50.0), (50.0, 50.0), (-50.0, 50.0)]
                    .map(|(x, y)| (s.at(q).0 + x, s.at(q).1 + y, 1.0))
            })
            .chain([(lens.0 - 6.0, lens.1, lens.2), (lens.0 + 6.0, lens.1, lens.2)])
            .collect();
        let throws = Panes {
            edge: Vec::new(),
            panes: vec![(round_all(&corners), [150.0, 200.0, 255.0], (0.13 + pulse) * shows)],
            glint: 0.0,
        };
        fx.panes((mid.0, mid.1 - 150.0, 0.0), throws);
    }
    // the squares go dark one by one, and then the picture is on
    if b < 0.0 {
        let dark = |i: usize| eo(seg(b, GOES_DARK + 0.07 * i as f64, GOES_DARK + 0.07 * i as f64 + 0.15));
        let flickers = if b < LIVE + 0.3 && (b * 16.0).rem_euclid(2.0) < 1.0 {
            0.35
        } else {
            1.0
        };
        let light = seg(b, LIVE, LIVE + 0.1) * flickers;
        film(fx, (foe, s.color(foe)), mid, nine, b, dark, light, 0.0);
        finder(fx, s, nine, b, seg(b, LIVE, LIVE + 0.2));
    }
    // both feet on the picture, and on the one it shows
    let k = spring(seg(b, -0.95, -0.7)) * (1.0 - seg(b, 0.7, 0.85));
    boots(fx, s.mid(p.who), k);
    let falls = ei(seg(b, -0.3, 0.0));
    let clear = seg(b, -0.34, -0.2) * (1.0 - seg(b, 0.4, 0.65));
    let top = s.top(foe);
    for x in [-1.0, 1.0] {
        ghost_boot(
            fx,
            (top.0 + 40.0 * x, top.1, top.2 - 6.0 + 150.0 * (1.0 - falls)),
            1.7,
            clear,
        );
    }
    if let Some(age) = after(b, 0.0, 1.5) {
        let seed = u64::from(p.sn);
        fx.shock(mid, 170.0, seg(b, 0.0, 0.7), ORCHID);
        fx.blow(up(mid, 10.0), None, ORCHID, 0.9, age * s.beat, seed + 1);
        fx.blow(up((them.0, them.1), 14.0), None, ORCHID, 1.2, age * s.beat, seed);
    }
}

/// The Alto jumps on the middle of the picture and off it again, and far away the one it shows is a pancake.
fn stomps(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("live") else { return Body::SAME };
    if who == p.who
        && let (Some(&from), Some(&mid)) = (t.sq.first(), t.sq.get(1))
    {
        let (from, mid) = (s.at(from), s.at(mid));
        let (there, back) = (seg(b, -JUMPS, 0.0), seg(b, 0.18, 0.68));
        let k = there * (1.0 - back);
        let flat = if b < 0.0 { 0.0 } else { 1.0 - seg(b, 0.0, 0.2) };
        let crouch = hop(b, -JUMPS - 0.35, -JUMPS + 0.05);
        let up = 150.0 * bump(there) * f64::from(u8::from(b < 0.0)) + 80.0 * bump(back);
        return Body {
            by: ((mid.0 - from.0) * k, (mid.1 - from.1) * k, up + 12.0 * k),
            squash: (1.0 + 0.2 * flat + 0.12 * crouch, 1.0 - 0.3 * flat - 0.18 * crouch),
            ..Body::SAME
        };
    }
    if p.foe() == Some(who) && b >= 0.0 {
        return pressed(1.0 - spring(seg(b, 0.45, 1.0)));
    }
    Body::SAME
}

/// The picture stays on the floor: every step on it is a boot on the head of the one it shows. At its end it shuts like an old
/// television.
fn the_film(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let (Some(&on), Some((&mid, nine))) = (it.came.who.first(), it.came.sq.first().zip(it.came.sq.get(1..))) else {
        return;
    };
    let mid = s.at(mid);
    let left = b - it.goes;
    if left >= 0.45 {
        return;
    }
    if left >= 0.0 {
        // (first to a line, then to a dot, and off)
        let (flat, small) = (eo(seg(left, 0.0, 0.16)), eo(seg(left, 0.16, 0.36)));
        film(
            fx,
            (on, s.color(on)),
            mid,
            nine,
            b,
            |_| 1.0 - seg(left, 0.3, 0.45),
            1.0 - flat,
            0.0,
        );
        let (w, h) = (145.0 * (1.0 - small) + 8.0, lerp(145.0, 5.0, flat));
        let line = [
            (mid.0 - w, mid.1 - h),
            (mid.0 + w, mid.1 - h),
            (mid.0 + w, mid.1 + h),
            (mid.0 - w, mid.1 + h),
        ];
        fx.light()
            .poly(&line, [220.0, 236.0, 255.0], 0.9 * flat * (1.0 - seg(left, 0.32, 0.42)));
        return;
    }
    let first = if b < 0.5 { 1.0 - spring(seg(b, 0.1, 0.6)) } else { 0.0 };
    film(
        fx,
        (on, s.color(on)),
        mid,
        nine,
        b,
        |_| 1.0,
        1.0,
        first.max(0.7 * stepped_on(it, b)),
    );
    finder(fx, s, nine, b, 1.0);
    for t in it.all("step") {
        let Some(&q) = t.sq.first() else { continue };
        let at = s.at(q);
        fx.shock(at, 62.0, seg(b, t.b, t.b + 0.5), ORCHID);
        let falls = ei(seg(b, t.b - 0.2, t.b));
        let clear = seg(b, t.b - 0.22, t.b - 0.1) * (1.0 - seg(b, t.b + 0.25, t.b + 0.45));
        let top = s.top(on);
        ghost_boot(fx, (top.0, top.1, top.2 - 4.0 + 110.0 * (1.0 - falls)), 1.4, clear);
        if let Some(age) = after(b, t.b, 1.0) {
            fx.star(
                up((top.0, top.1), top.2),
                40.0,
                ORCHID,
                age * s.beat,
                u64::from(it.id) + (t.b * 4.0) as u64,
            );
        }
    }
}

// ---- SUNNY SIDE UP

/// When the sun sets again, and when it is down.
const SETS: f64 = 0.8;
const DOWN: f64 = 1.5;
/// The sun red, gold and white, and what it fries on.
const RED_SUN: V3 = [255.0, 74.0, 34.0];
const GOLD_SUN: V3 = [255.0, 170.0, 40.0];
const WHITE_SUN: V3 = [255.0, 236.0, 170.0];
const HOT: V3 = [255.0, 112.0, 14.0];
/// Half as wide as somebody's shadow.
const WIDE: f64 = 41.0;

/// How far the sun is up: a push on each of the three beats before the big one, and down again after it.
fn sun_up(b: f64) -> f64 {
    let push = |i: u32| eo(seg(b, f64::from(i) - 3.5, f64::from(i) - 2.95)) / 3.0;
    (0..3).map(push).sum::<f64>() * (1.0 - ei(seg(b, SETS, DOWN)))
}

/// The sun's colour, as far as it is up.
fn sunlight(up: f64) -> V3 {
    mix(
        mix(RED_SUN, GOLD_SUN, seg(up, 0.35, 0.65)),
        WHITE_SUN,
        seg(up, 0.7, 1.0),
    )
}

/// Who throws a shadow down the stage: where from.
fn in_its_way(s: &Scene) -> Vec<(f64, f64)> {
    let stand = everybody(s).into_iter().filter(|&f| s.mid(f).2 > 0.4 * MID);
    stand.map(|f| s.foot(f)).collect()
}

/// How far down the stage the light comes at `x`, if nothing stops it before `front`.
fn light_ends(them: &[(f64, f64)], x: f64, front: f64) -> f64 {
    let over = them.iter().filter(|p| (x - p.0).abs() < WIDE);
    let ends = over.map(|p| p.1 - 0.6 * (WIDE * WIDE - (x - p.0) * (x - p.0)).sqrt());
    ends.fold(front, f64::min).max(0.0)
}

/// The line across the stage where the light ends, from left to right.
fn line_of_light(s: &Scene, them: &[(f64, f64)], front: f64) -> Vec<(f64, f64)> {
    let side = s.geo.side();
    let mut xs = vec![0.0, side];
    for p in them {
        xs.extend((0..=8).map(|i| p.0 + 0.999 * WIDE * (f64::from(i) / 4.0 - 1.0)));
        xs.extend([p.0 - WIDE - 0.1, p.0 + WIDE + 0.1]);
    }
    xs.retain(|x| (0.0..=side).contains(x));
    xs.sort_by(f64::total_cmp);
    xs.into_iter().map(|x| (x, light_ends(them, x, front))).collect()
}

/// Whether somebody stands between fighter `who` and the sun.
fn shaded(s: &Scene, who: usize) -> bool {
    let (x, y) = s.foot(who);
    in_its_way(s)
        .into_iter()
        .any(|p| (p.0 - x).abs() < 50.0 && p.1 < y - 50.0)
}

/// How flat an egg is that broke on the big beat.
fn broken(b: f64) -> f64 {
    1.0 - spring(seg(b, 0.0, 0.4))
}

/// The white of a fried egg on the floor round `at`, `k` of its size: with a brown crisp edge, and bubbles in it.
fn egg_white(fx: &mut Fx, at: (f64, f64), k: f64, b: f64, seed: u32) {
    if k <= 0.02 {
        return;
    }
    let own = 6.0 * dice(seed, 1);
    let edge = |more: f64| -> Vec<(f64, f64)> {
        let one = |i: u32| {
            let a = f64::from(i) * dmath::TAU / 48.0;
            let lobes = 0.11 * dmath::sin(3.0 * a + own) + 0.07 * dmath::sin(5.0 * a + 2.0 * own + 0.5 * wave(b));
            polar(at, a, k * (78.0 * (1.0 + lobes) + more))
        };
        (0..48).map(one).collect()
    };
    fx.floor().poly(&edge(9.0), INK, 1.0);
    fx.floor().poly(&edge(4.0), [222.0, 128.0, 46.0], 1.0);
    fx.floor().poly(&edge(-4.0), [255.0, 250.0, 240.0], 1.0);
    fx.light().poly(&edge(-4.0), [255.0, 246.0, 226.0], 0.55);
    for i in 0..5u32 {
        let q = polar(at, own + 1.3 * f64::from(i), k * 62.0);
        let u = (2.0 * b + dice(seed, 10 + u64::from(i))).rem_euclid(1.0);
        fx.floor()
            .ring(q, 3.0 + 7.0 * u, 3.0, [214.0, 190.0, 160.0], k * (1.0 - u));
    }
}

/// Half of an eggshell at `at`, its broken edge up at `roll` 0.
fn shell(fx: &mut Fx, at: P3, roll: f64, size: f64) {
    if size <= 0.02 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, roll), size);
    let mut line: Vec<(f64, f64)> = (0..=10)
        .map(|i| polar((0.0, 0.0), PI + PI * f64::from(i) / 10.0, 40.0))
        .collect();
    let teeth = [
        (40.0, 0.0),
        (28.0, 12.0),
        (16.0, -2.0),
        (4.0, 13.0),
        (-9.0, -2.0),
        (-22.0, 12.0),
        (-32.0, -1.0),
        (-40.0, 4.0),
    ];
    line.extend(teeth);
    t.slab(&line, [252.0, 246.0, 234.0]);
    t.slab(
        &[(16.0, -36.0), (31.0, -25.0), (39.0, -6.0), (28.0, 2.0), (24.0, -16.0)],
        [214.0, 196.0, 180.0],
    );
    fx.tool(t);
}

fn sunny_side_up(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(fried) = p.told("fried") else { return };
    let up = sun_up(b);
    fx.out.dark = fx
        .out
        .dark
        .max(0.62 * eo(seg(b, -3.6, -2.9)) * (1.0 - seg(b, 1.1, 1.7)));
    if up <= 0.0 {
        return;
    }
    let col = sunlight(up);
    fx.lamps().sun(up, col, seg(up, 0.0, 0.12));
    // it shines down the stage, and everybody is in its way
    let them = in_its_way(s);
    let front = s.geo.depth() * up;
    let sizzles = seg(b, -0.15, 0.0) * (1.0 - seg(b, 0.6, 1.3));
    let floor = mix(col, HOT, 0.85 * sizzles);
    let side = s.geo.side();
    let edge = line_of_light(s, &them, front);
    let lit: Vec<(f64, f64)> = edge.iter().copied().chain([(side, 0.0), (0.0, 0.0)]).collect();
    let dark: Vec<(f64, f64)> = edge.iter().copied().chain([(side, front), (0.0, front)]).collect();
    fx.floor().poly(&lit, mix(floor, GOLD_SUN, 0.4 * (1.0 - sizzles)), 0.75);
    fx.light().poly(&lit, floor, 0.42);
    fx.floor().poly(&dark, BLACK, 0.86 * seg(up, 0.0, 0.2));
    // the boards sizzle
    let seed = p.sn;
    for i in 0..52u32 {
        let n = u64::from(i) * 7;
        let (born, lasts) = (-0.4 + 1.3 * dice(seed, n), 0.45 + 0.3 * dice(seed, n + 1));
        let u = seg(b, born, born + lasts);
        let at = (side * dice(seed, n + 2), s.geo.depth() * dice(seed, n + 3));
        if u <= 0.0 || u >= 1.0 || at.1 > light_ends(&them, at.0, front) - 14.0 || !s.geo.holds(at) {
            continue;
        }
        let r = 11.0 + 12.0 * dice(seed, n + 4);
        if u < 0.75 {
            let r = r * eo(u / 0.75);
            fx.floor().disc(at, r, mix(floor, WHITE, 0.55), 0.9);
            fx.floor().ring(at, r, 4.0, INK, 0.7);
            fx.light().disc((at.0 - 0.3 * r, at.1 - 0.3 * r), 0.3 * r, WHITE, 0.9);
        } else {
            let k = (u - 0.75) / 0.25;
            for j in 0..5 {
                let a = f64::from(j) * dmath::TAU / 5.0;
                let (from, to) = (polar(at, a, r * (1.0 + 0.5 * k)), polar(at, a, r * (1.2 + 1.0 * k)));
                fx.light().line(from, to, 4.0, WHITE, 1.0 - k);
            }
        }
    }
    // and whoever stands in the sun is a fried egg
    for (i, &v) in fried.who.iter().enumerate() {
        if b < 0.0 {
            continue;
        }
        let own = seed.wrapping_add(31 * (i as u32 + 1));
        let foot = s.foot_at(v, p.one);
        let mid = s.mid(v);
        let k = (0.8 + 0.2 * spring(seg(b, 0.0, 0.35))) * (1.0 - ei(seg(b, 1.05, 1.48)));
        egg_white(fx, foot, k, b, own);
        let flat = broken(b);
        let page = Place::facing((mid.0, mid.1, mid.2 - 13.0 * flat), 0.0);
        let round = |(x, y): (f64, f64)| page.point((x * (1.0 + 0.28 * flat), y * (1.0 - 0.34 * flat)));
        let yolk: Vec<P3> = (0..24)
            .map(|j| round(polar((0.0, 0.0), f64::from(j) * dmath::TAU / 24.0, 40.0)))
            .collect();
        let shine = [(-26.0, 10.0), (-20.0, 24.0), (-8.0, 31.0), (-12.0, 20.0), (-19.0, 8.0)].map(round);
        let a = if s.there(v) { 1.0 - seg(b, 1.1, 1.5) } else { 0.0 };
        fx.panes(
            behind(mid, -26.0),
            Panes {
                edge: Vec::new(),
                panes: vec![(yolk, [255.0, 184.0, 20.0], 0.62 * a), (shine.to_vec(), WHITE, 0.8 * a)],
                glint: 0.0,
            },
        );
        for x in [-1.0, 1.0] {
            let u = seg(b, 0.0, 0.85);
            let at = (
                foot.0 + x * (74.0 + 66.0 * eo(u)),
                foot.1 + 10.0,
                MID + 170.0 * u - 250.0 * u * u,
            );
            if u < 1.0 {
                shell(fx, at, x * (75.0 + 230.0 * u), 0.95 - 0.95 * ei(seg(u, 0.7, 1.0)));
            }
        }
        if let Some(age) = after(b, 0.0, 1.5) {
            fx.blow((foot.0, foot.1, 12.0), None, HOT, 0.9, age * s.beat, u64::from(own));
        }
    }
}

/// Who fries hops like an egg in a pan, who stands in a shadow stays dark and cool, and the Alto lifts the sun up.
fn fries(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let up = sun_up(b);
    if up <= 0.0 {
        return Body::SAME;
    }
    let own = p.told("fried").is_some_and(|t| t.who.contains(&who));
    if own && b >= 0.0 {
        let flat = broken(b);
        let hops = 30.0 * bump(seg(b, 0.3, 0.7)) + 20.0 * bump(seg(b, 0.75, 1.1));
        return Body {
            by: (0.0, 0.0, hops),
            roll: 9.0 * wave(2.0 * b) * (1.0 - seg(b, 0.9, 1.3)),
            squash: (1.0 + 0.28 * flat, 1.0 - 0.34 * flat),
            ..Body::SAME
        };
    }
    if who == p.who {
        let lifts: f64 = (-3..=0).map(|i| hop(b, f64::from(i) - 0.45, f64::from(i) + 0.3)).sum();
        return Body {
            by: (0.0, 0.0, 16.0 * lifts),
            roll: -9.0 * lifts,
            ..Body::SAME
        };
    }
    if !own && shaded(s, who) {
        let k = seg(up, 0.0, 0.5);
        return Body {
            tint: [1.0 - 0.5 * k, 1.0 - 0.48 * k, 1.0 - 0.25 * k],
            ..Body::SAME
        };
    }
    Body::SAME
}
