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
        Slot::Lv3 | Slot::Low => {}
    }
}

fn stay(_: &mut Fx, _: &Scene, _: &Stay, _: f64) {}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => punched(s, p, b, who),
        Slot::Lv2 => pounces(s, p, b, who),
        Slot::Lv3 | Slot::Low => Body::SAME,
    }
}

fn held(_: &Scene, _: &Stay, _: f64, _: usize) -> Body {
    Body::SAME
}

// ---- what it works with

/// The colour of its light.
const ORCHID: V3 = [226.0, 92.0, 236.0];
/// A shadow, and what is black of its lamps.
const BLACK: V3 = [16.0, 12.0, 24.0];
const CASE: V3 = [54.0, 48.0, 70.0];

/// A point as it is seen: to the right and up the screen, in floor units.
fn seen(p: P3) -> (f64, f64) {
    (p.0, (p.2 - p.1) * FRAC_1_SQRT_2)
}

/// The line round all of these, as they are seen.
fn round_all(pts: &[P3]) -> Vec<P3> {
    let mut all = pts.to_vec();
    all.sort_by(|a, b| seen(*a).0.total_cmp(&seen(*b).0).then(seen(*a).1.total_cmp(&seen(*b).1)));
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
    t.slab(&[(-36.0, -15.0), (-28.0, -21.0), (14.0, -25.0), (14.0, 25.0), (-28.0, 21.0), (-36.0, 15.0)], CASE);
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
        t.slab(&[(20.0, 30.0 * y), (24.0, 26.0 * y), (46.0, 40.0 * y), (44.0, 47.0 * y)], CASE);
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
        let (a, c) = (shoulder(i), polar(gloves[i].at, gloves[i].way + PI, 28.0 * gloves[i].big));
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
        for i in 0..2 {
            let wrist = polar(gloves[i].at, gloves[i].way + PI, 24.0 * gloves[i].big);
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
        t.oval(put(12.0, -8.0), 6.5 * big, 5.0 * big, mix(ORCHID, WHITE, 0.75)).flat();
    }
    fx.tool(t);
}

/// The two squares it is about: that of the one in the light, and that of its shadow, and who stands there.
fn lit_and_shaded(s: &Scene, p: &Played) -> Option<((f64, f64), (f64, f64), Option<usize>)> {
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
    let aside = polar((0.0, 0.0), angle((me.0, me.1), at), lerp(92.0, 26.0, seg(high, 30.0, 100.0)));
    let hangs = (me.0 + aside.0 * comes, me.1 + aside.1 * comes, me.2 + (high + 5.0 * wave(b / 2.0)) * comes);
    let lit = if b < CLICK { 0.0 } else { 1.0 - seg(b, OFF, OFF + 0.12) };
    if comes > 0.02 {
        lamp(fx, hangs, up(at, 40.0), comes, lit);
    }
    fx.out.dark = fx.out.dark.max(0.6 * eo(seg(b, -3.4, CLICK)) * (1.0 - seg(b, OFF + 0.2, OFF + 0.9)));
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
    let ends = (4..20).map(|i| 10.0 * f64::from(i)).take_while(floor).last().unwrap_or(40.0);
    let long = lerp(((ends - 14.0) / 142.0).clamp(0.6, 1.25), 1.0, stands);
    let most = (headroom(s, up(on, 0.0)) / 118.0).max(0.88);
    let big = if other.is_some() { 1.45 } else { lerp(1.25, 0.8, dy.max(0.0)) };
    let size = grows * lerp(1.0, big.min(most), stands.clamp(0.0, 1.0)) * (1.0 - gone);
    let lies = up(polar(at, way, 14.0), 3.0);
    let back = if other.is_some() { 36.0 } else { 0.0 };
    let foot = polar(on, way + PI, 6.0);
    let foot = (foot.0, foot.1 + 14.0 - back, 4.0);
    // (it leans back to wind up, and into the punch)
    let into = seen(up(at, MID)).0 - seen(foot).0;
    let into = if into > 0.0 { 1.0 } else { -1.0 };
    let winds = eo(seg(b, -0.85, -0.4));
    let out = if b < 0.0 { ei(seg(b, -0.13, 0.0)) } else { 1.0 - 0.8 * eo(seg(b, 0.22, 0.6)) };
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
        at: (if i == 0 { -52.0 } else { 52.0 }, 104.0 + 30.0 * jab(i) + 3.0 * wave(b + 0.5 * i as f64)),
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
        fx.blow(up(polar(at, way, 40.0), MID), Some(way + PI), ORCHID, 1.1, age, u64::from(p.sn));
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
        if dist(p, q) < 1.0 { (p.0 + 64.0, p.1 + 10.0) } else { polar(p, angle(p, q), 66.0) }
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
        dot.oval((0.0, 0.0), 13.0, 9.0, ORCHID).flat().oval((0.0, 0.0), 6.0, 4.0, WHITE).flat();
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
        let at = if p.told("splat").is_some_and(|t| t.who.len() > 1) { up(stops[3], 60.0) } else { up(stops[3], 14.0) };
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
        let crouch = seg(b, lands - takes - 0.4, lands - takes - 0.15) * (1.0 - seg(b, lands - takes - 0.05, lands - takes));
        own.squash.0 += 0.14 * crouch;
        own.squash.1 -= 0.2 * crouch;
        own.by.0 += 5.0 * crouch * wave(4.0 * b);
        let flies = hop(b, lands - takes, lands);
        own.squash.0 -= 0.1 * flies;
        own.squash.1 += 0.1 * flies;
        // (the dot goes out under its nose: it paddles in the air)
        let paddles = if i == 2 { 16.0 * wave(3.5 * b) * seg(b, DARK - 0.02, DARK + 0.05) } else { 0.0 };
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
