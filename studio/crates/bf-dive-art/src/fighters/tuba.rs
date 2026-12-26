//! Tuba, the big eater: It eats everything in sight, people and floor, and nothing stays down for long.

use super::prelude::*;
use bf_picture::dive::tricks::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => gulp(fx, s, p, b),
        Slot::Lv2 => oompah(fx, s, p, b),
        Slot::Lv3 => dinner_bell(fx, s, p, b),
        Slot::Low => {
            for t in p.all("hic") {
                ate_too_fast(fx, s, p, t, b);
                hic(fx, s, p.who, t, b, p.sn);
            }
        }
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "holes" => holes(fx, s, it, b),
        "bell" => under_the_bell(fx, s, it, b),
        "hiccups" => {
            still_has_them(fx, s, it, b);
            for t in it.all("hic") {
                hic(fx, s, it.by, t, b, it.id * 7 + (2.0 * t.b) as u32);
            }
        }
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => eaten(s, p, b, who),
        Slot::Lv2 => bulging(p, b, who),
        Slot::Lv3 => throwing(p, b, who),
        Slot::Low => {
            let hops = p
                .all("hic")
                .fold(Body::SAME, |all, t| all.and(hopping(s, p.who, t, b, who)));
            if who == p.who { hops.and(upset(b)) } else { hops }
        }
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "bell" => covered(it, b, who),
        "hiccups" => {
            let hops = it
                .all("hic")
                .fold(Body::SAME, |all, t| all.and(hopping(s, it.by, t, b, who)));
            if who == it.by && b < it.goes {
                hops.and(twitching(it, b))
            } else {
                hops
            }
        }
        _ => Body::SAME,
    }
}

// ---- its things

const SUN: V3 = [255.0, 214.0, 84.0];
const DARK: V3 = [96.0, 52.0, 24.0];

/// `p` by `d` nearer to the camera: drawn over what is there, at the same place in the picture.
fn nearer(p: P3, d: f64) -> P3 {
    (p.0, p.1 + d, p.2 + d)
}

/// The way over the floor at angle `ang`.
fn level(ang: f64) -> P3 {
    (dmath::cos(ang), dmath::sin(ang), 0.0)
}

/// Slow at both ends.
fn smooth(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Nothing is left to be seen of somebody but its ring and, `h` high, its bar and what it loses.
fn gone(h: f64, ring: f64) -> Body {
    Body {
        by: (0.0, 0.0, h),
        scale: 0.02,
        ring,
        ..Body::SAME
    }
}

/// Its big golden bell, `k` of it out of its ball toward `way`: where the middle of its mouth is.
fn big_bell(fx: &mut Fx, s: &Scene, who: usize, way: P3, k: f64) -> P3 {
    let (c, r) = s.ball(who).unwrap_or((s.mid(who), MID));
    let l = (way.0 * way.0 + way.1 * way.1 + way.2 * way.2).sqrt().max(1e-9);
    let way = (way.0 / l, way.1 / l, way.2 / l);
    let out = 0.62 * r + 10.0 * k;
    let at = (c.0 + out * way.0, c.1 + out * way.1, c.2 + out * way.2);
    let page = Place::axis(at, way);
    if k > 0.03 {
        let mut t = Tool::sized(page, 1.25 * k * (r / MID).max(1.0).sqrt());
        t.oval((41.0, 0.0), 11.0, 37.0, DARK);
        t.slab(
            &[
                (-8.0, 12.0),
                (8.0, 14.0),
                (22.0, 20.0),
                (33.0, 29.0),
                (41.0, 40.0),
                (36.0, 20.0),
                (34.0, 0.0),
                (36.0, -20.0),
                (41.0, -40.0),
                (33.0, -29.0),
                (22.0, -20.0),
                (8.0, -14.0),
                (-8.0, -12.0),
            ],
            BRASS,
        )
        .metal();
        fx.tool(t);
    }
    page.point((50.0 * k, 0.0))
}

/// A star of brass with eight points under somebody who has come down hard, `u` (0 to 1) of its life over.
fn brass_star(fx: &mut Fx, at: (f64, f64), r: f64, u: f64) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    let r = r * eo((3.0 * u).min(1.0));
    let a = 1.0 - seg(u, 0.55, 1.0);
    let shape = |k: f64| -> Vec<(f64, f64)> {
        (0..16)
            .map(|i| {
                polar(
                    at,
                    f64::from(i) * dmath::TAU / 16.0,
                    k * if i % 2 == 0 { r } else { 0.55 * r },
                )
            })
            .collect()
    };
    fx.floor().poly(&shape(1.1), DARK, a);
    fx.floor().poly(&shape(1.0), BRASS, a);
    fx.floor().poly(&shape(0.6), SUN, a);
    fx.light().poly(&shape(1.0), BRASS, 0.5 * a);
}

// ---- Gulp

/// When its bell comes out, when it turns to somebody, when that one gives way, when it is inside, and when it is spat out.
const OUT: f64 = -3.0;
const TURNS: f64 = -1.8;
const LIFTS: f64 = -1.2;
const INSIDE: f64 = -0.88;
const PTOO: f64 = -0.34;
/// How big the Tuba is with somebody in it.
const FULL: f64 = 1.9;

/// A place on the floor.
type Foot = (f64, f64);

/// Whom it eats, from where on the floor, and onto which place of it that one is spat.
fn meal(s: &Scene, p: &Played) -> Option<(usize, Foot, Foot)> {
    let t = p.told("eats")?;
    let [_, at, to] = t.sq.as_slice() else { return None };
    Some((*t.who.first()?, s.at(*at), s.at(*to)))
}

/// Where the mouth of its bell is as it looks from floor point `me` toward `to`.
fn jaws(me: (f64, f64), to: (f64, f64)) -> P3 {
    up(polar(me, angle(me, to), 92.0), 52.0)
}

fn gulp(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((foe, at, to)) = meal(s, p) else { return };
    let me = s.foot(p.who);
    let (to_foe, to_there) = (level(angle(me, at)), level(angle(me, to)));
    let up_there = (0.0, 0.12, 1.0);
    let turned = between(up_there, to_foe, smooth(seg(b, TURNS, LIFTS - 0.05)));
    let aims = between(
        up_there,
        moved(to_there, (0.0, 0.0, 0.5)),
        smooth(seg(b, INSIDE + 0.12, PTOO - 0.02)),
    );
    let way = if b < INSIDE {
        turned
    } else if b < INSIDE + 0.12 {
        between(to_foe, up_there, seg(b, INSIDE, INSIDE + 0.12))
    } else if b < 0.45 {
        aims
    } else {
        between(aims, up_there, smooth(seg(b, 0.45, 0.8)))
    };
    // it opens wider to swallow, and is shut while somebody is inside
    let gapes =
        0.3 * bump(seg(b, TURNS, INSIDE)) - 0.35 * there(b, INSIDE, PTOO, 0.08) + 0.35 * bump(seg(b, PTOO, 0.2));
    let k = spring(seg(b, OUT, OUT + 0.5)) * (1.0 - ei(seg(b, 1.1, 1.5))) * (1.0 + gapes);
    let mouth = big_bell(fx, s, p.who, way, k);
    // white streaks of air rush in
    let blows = there(b, TURNS + 0.15, INSIDE + 0.05, 0.12);
    if blows > 0.0 {
        let mid = up(at, MID);
        for i in 0..18u32 {
            let d = |k: u64| dice(p.sn, 5 * u64::from(i) + k);
            let u = (1.9 * b + d(0)).rem_euclid(1.0);
            let a = d(1) * dmath::TAU;
            let r = 62.0 + 84.0 * d(2);
            let from = (
                mid.0 + r * dmath::cos(a),
                mid.1 + 0.6 * r * dmath::sin(a),
                mid.2 + 84.0 * (d(3) - 0.4),
            );
            let on = |u: f64| between(from, mouth, ei(u.clamp(0.0, 1.0)));
            let pts: Vec<P3> = (0..6).map(|j| on(u - 0.09 * f64::from(5 - j))).collect();
            fx.trail(&pts, 13.0, WHITE, blows * bump(u).sqrt());
        }
    }
    // the little ball rattles in there
    if (INSIDE..PTOO).contains(&b) {
        let page = s.inside(p.who);
        let u = b - INSIDE;
        let c = page.point((15.0 * wave(3.4 * u), -2.0 + 13.0 * wave(4.7 * u + 0.2)));
        fx.inside(Card::new(foe, page.moved(c)).size(0.6).roll(800.0 * u));
        let (mid, r) = s.ball(p.who).unwrap_or((s.mid(p.who), MID));
        for i in 0..4 {
            // it bumps against the glass
            let hit = INSIDE + 0.06 + 0.12 * f64::from(i);
            let a = f64::from(i) * 2.3 + 0.5;
            let at = nearer((mid.0 + r * dmath::cos(a), mid.1, mid.2 + r * dmath::sin(a)), 12.0);
            fx.star(at, 26.0, SUN, (b - hit) * s.beat, u64::from(p.sn) + i as u64);
        }
    }
    if let Some(u) = after(b, PTOO, 0.55) {
        fx.star(mouth, 52.0, WHITE, (b - PTOO) * s.beat, u64::from(p.sn) + 7);
        cloud(fx, mouth, 34.0, 6, SMOKE, u, p.sn);
    }
    if b >= 0.0 {
        let age = b * s.beat;
        brass_star(fx, to, 104.0, seg(b, 0.0, 1.5));
        fx.blow(up((to.0, to.1 + 26.0), 34.0), None, BRASS, 1.35, age, u64::from(p.sn));
        fx.shock(to, 142.0, seg(b, 0.0, 0.7), SUN);
        for h in p.blows.iter().filter(|h| h.who != foe && b >= h.b) {
            let (at, way) = s.side(h.who, to);
            fx.blow(
                at,
                Some(way),
                BRASS,
                0.8,
                (b - h.b) * s.beat,
                u64::from(p.sn) + h.who as u64,
            );
        }
        // and that was good: a little one comes up
        if let Some(u) = after(b, 0.85, 0.7) {
            fx.puff(moved(mouth, (6.0 * u, 0.0, 34.0 * u)), 17.0, SMOKE, u, u64::from(p.sn));
        }
    }
}

fn eaten(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some((foe, at, to)) = meal(s, p) else {
        return Body::SAME;
    };
    let me = s.foot(p.who);
    if who == p.who {
        // it leans back to get it all in, swells, and shrinks with a jerk
        let big = eo(seg(b, INSIDE - 0.05, INSIDE + 0.12)) * (1.0 - eo(seg(b, PTOO, PTOO + 0.16)));
        let sucks = there(b, TURNS, INSIDE, 0.15);
        let side = if at.0 < me.0 { 1.0 } else { -1.0 };
        let spits = bump(seg(b, PTOO, PTOO + 0.4));
        let shakes = if big > 0.5 { wave(8.0 * b) } else { 0.0 };
        return Body {
            scale: 1.0 + (FULL - 1.0) * big,
            squash: (
                1.0 - 0.12 * sucks + 0.16 * spits + 0.04 * shakes,
                1.0 + 0.12 * sucks - 0.16 * spits - 0.04 * shakes,
            ),
            roll: 9.0 * side * sucks + 3.0 * shakes,
            ..Body::SAME
        };
    }
    if who != foe {
        return Body::SAME;
    }
    let foot = s.foot(foe);
    let place = |p: P3| (p.0 - foot.0, p.1 - foot.1, p.2);
    let gulps = jaws(me, at);
    if b < LIFTS {
        // it holds on as long as it can
        let pull = seg(b, TURNS + 0.1, LIFTS);
        let way = angle(at, me);
        return Body {
            by: (
                13.0 * pull * dmath::cos(way) + 2.5 * pull * wave(7.0 * b),
                13.0 * pull * dmath::sin(way),
                0.0,
            ),
            roll: 17.0 * pull * dmath::cos(way),
            ..Body::SAME
        };
    }
    if b < INSIDE {
        // long and thin, and in it goes
        let u = seg(b, LIFTS, INSIDE);
        let from = up(polar(at, angle(at, me), 13.0), MID);
        let c = between(from, gulps, ei(u));
        let (x, y) = (gulps.0 - from.0, 0.7 * (gulps.1 - from.1) - 0.7 * (gulps.2 - from.2));
        // (a ball is stretched along the picture or up and down in it, whichever way it is pulled more)
        let wide = x.abs() / (x.abs() + y.abs()).max(1.0);
        let long = bump(seg(u, 0.0, 1.2)).max(seg(u, 0.0, 0.4));
        let small = 1.0 - 0.72 * ei(u);
        return Body {
            by: place((c.0, c.1, c.2 - MID)),
            squash: (
                1.0 + long * lerp(-0.45, 0.85, wide),
                1.0 + long * lerp(0.85, -0.45, wide),
            ),
            scale: small,
            ring: 1.0 - u,
            ..Body::SAME
        };
    }
    if b < PTOO {
        return Body {
            by: place(up(me, 2.0 * MID + 40.0)),
            scale: 0.02,
            ring: 0.0,
            bar: 0.0,
            ..Body::SAME
        };
    }
    if b < 0.0 {
        // out it flies, in a low arc
        let u = seg(b, PTOO, 0.0);
        let from = jaws(me, to);
        let fly = Throw::new((from.0, from.1, from.2 - 20.0), up(to, 0.0), 78.0).in_view(s, 2.0 * MID);
        return Body {
            by: place(fly.at(u)),
            roll: 540.0 * u * if to.0 < me.0 { -1.0 } else { 1.0 },
            scale: lerp(0.4, 1.0, eo(seg(u, 0.0, 0.6))),
            ring: seg(u, 0.7, 1.0),
            ..Body::SAME
        };
    }
    // (who goes out over it is still where it was eaten, for the rules)
    let away = dist(foot, at) < 1.0 && dist(at, to) > 1.0;
    let lies = 1.0 - seg(b, 0.1, 0.75);
    let wobble = 0.12 * wave(2.2 * b) * (1.0 - seg(b, 0.3, 1.5));
    Body {
        by: if away { place(up(to, 0.0)) } else { (0.0, 0.0, 0.0) },
        squash: (1.0 + 0.42 * lies + wobble, 1.0 - 0.42 * lies - wobble),
        ..Body::SAME
    }
}

// ---- OOMPAH

/// When the first square tears loose, how many beats later the next one does, how long it rises and how long it whirls into
/// the bell.
const OOM: f64 = -2.0;
const NEXT: f64 = 0.14;
const RISES: f64 = 0.28;
const WHIRLS: f64 = 0.5;
/// How many beats each square flies, and how long it stays on the glass.
const FLIES: f64 = 0.24;
const STICKS: f64 = 0.5;

/// When each of the squares hits, as the rules have it.
fn clacks(i: usize) -> f64 {
    0.25 * i as f64
}

/// What square there is in the floor, on its way: a thick piece of the stage, so its boards stay as they are.
fn tile(s: &Scene, q: Sq) -> Plate {
    Plate::of(s, &[q])
        .thick(22.0)
        .painted(SUN, 0.08)
        .glowing([255.0, 190.0, 90.0], 0.16)
}

fn oompah(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("tears") else { return };
    let Some(&foe) = t.who.first() else { return };
    let bits = t.sq.get(1..).unwrap_or(&[]);
    let (me, there_at) = (s.foot(p.who), s.foot(foe));
    let ang = angle(me, there_at);
    let up_there = (0.0, 0.12, 1.0);
    let way = between(
        up_there,
        moved(level(ang), (0.0, 0.0, 0.18)),
        smooth(seg(b, -0.75, -0.35)),
    );
    let way = between(way, up_there, smooth(seg(b, 0.8, 1.1)));
    let last = clacks(bits.len().saturating_sub(1));
    let shot = (0..bits.len())
        .map(|i| bump(seg(b, clacks(i) - FLIES - 0.06, clacks(i) - FLIES + 0.16)))
        .fold(0.0, f64::max);
    let k = spring(seg(b, -2.9, -2.4)) * (1.0 - ei(seg(b, 1.2, 1.6))) * (1.0 + 0.25 * shot);
    square_belly(fx, s, p, b, bits.len());
    let mouth = big_bell(fx, s, p.who, way, k);
    for (i, &q) in bits.iter().enumerate() {
        let seed = p.sn + 11 * i as u32;
        let tears = OOM + NEXT * i as f64;
        let (rises, whirls) = (
            seg(b, tears, tears + RISES),
            seg(b, tears + RISES, tears + RISES + WHIRLS),
        );
        let from = s.at(q);
        if b >= tears - 0.05 && whirls < 1.0 {
            // it tears loose, hangs there and shivers, and whirls into the bell
            let shiver = 0.10 * wave(6.0 * b) * (1.0 - whirls);
            let high = 74.0 * spring(rises);
            let a = angle(me, from) + 1.6 * dmath::TAU * ei(whirls);
            let r = dist(me, from) * (1.0 - ei(whirls));
            let h = lerp(high, mouth.2 + 34.0 * bump(whirls), whirls);
            let at = polar(me, a, r);
            let plate = tile(s, q)
                .turned(1.2 * dmath::TAU * ei(whirls))
                .tipped(a, shiver + 0.5 * whirls)
                .sized(lerp(1.0, 0.22, ei(whirls)))
                .to((at.0, at.1, h));
            plate.draw(fx);
        }
        if let Some(age) = Some((b - tears) * s.beat).filter(|a| *a >= 0.0) {
            fx.chips(up(from, 8.0), None, age, 0.8, 8, 240.0, CRUMB, u64::from(seed));
            fx.dust(from, 62.0, seg(b, tears, tears + 0.8), u64::from(seed));
            fx.pool(from, 84.0, SUN, 0.8 * (1.0 - seg(b, tears, tears + 0.7)));
        }
        // pah: like a playing card, flat onto the glass
        let hits = clacks(i);
        let flies = seg(b, hits - FLIES, hits);
        let side = [-0.16, 0.2, -0.05][i % 3];
        let front = |k: f64| -> P3 {
            let (c, r) = s.ball(foe).unwrap_or((s.mid(foe), MID));
            (
                c.0 + 9.0 * (i as f64 - 1.0),
                c.1 + (r + 6.0 + 9.0 * i as f64) * k,
                c.2 + 6.0 * (i as f64 - 1.0) + 0.5 * r * k,
            )
        };
        if flies > 0.0 && b < hits {
            let at = between(mouth, front(0.7), flies);
            let plate = tile(s, q)
                .turned(2.5 * dmath::TAU * flies)
                .sized(lerp(0.3, 0.72, eo(flies)))
                .tipped(ang, 0.25)
                .to(at);
            plate.draw(fx);
            fx.streaks(at, ang, 90.0, 26.0, SUN, 0.8);
        }
        let falls = hits + STICKS;
        if b >= hits && b < falls + 0.8 {
            let age = (b - hits) * s.beat;
            fx.blow(
                front(1.0),
                Some(ang),
                SUN,
                0.95 + 0.12 * i as f64,
                age,
                u64::from(seed) + 3,
            );
            // it sticks there, and then it is off, up and away
            let u = seg(b, falls, falls + 0.8);
            let at = front(0.72);
            let at = (at.0 + 70.0 * (i as f64 - 1.0) * u, at.1, at.2 + 420.0 * u * u);
            let jolt = 0.10 * wave(3.0 * (b - hits)) * (1.0 - seg(b, hits, hits + 0.5));
            let plate = tile(s, q)
                .sized(0.72 * (1.0 - 0.6 * u))
                .turned(side + jolt + 5.0 * u)
                .stood(0.5)
                .to(at);
            plate.draw(fx);
        }
    }
    if b >= 0.0 {
        fx.shock(there_at, 120.0, seg(b, 0.0, 0.7), SUN);
        fx.shock(there_at, 150.0, seg(b, last, last + 0.7), SUN);
    }
}

/// How much of a square its ball is at beat `b` with `n` squares in it: they come in one after the other, and are shot out so.
fn squareness(b: f64, n: usize) -> f64 {
    let part = 1.0 / n.max(1) as f64;
    (0..n)
        .map(|i| {
            let comes = OOM + NEXT * i as f64 + RISES + WHIRLS;
            let goes = clacks(i) - FLIES;
            part * spring(seg(b, comes - 0.04, comes + 0.36)) * (1.0 - eo(seg(b, goes, goes + 0.14)))
        })
        .sum()
}

/// Its ball with squares in it: as wide as before, but with corners.
fn square_belly(fx: &mut Fx, s: &Scene, p: &Played, b: f64, n: usize) {
    let k = squareness(b, n);
    if k <= 0.02 {
        return;
    }
    let foot = s.foot(p.who);
    let shake = 3.0 * wave(5.0 * b) * k;
    let page = Place::facing(
        up((foot.0 + shake, foot.1), MID * (1.0 + 0.16 * k)),
        0.03 * wave(3.0 * b) * k,
    );
    // from round to square
    let sharp = 2.0 + 9.0 * k * k;
    let size = 1.0 + 0.5 * k;
    let wide = 1.0 + 0.12 * k;
    let line: Vec<(f64, f64)> = (0..48)
        .map(|i| {
            let a = f64::from(i) * dmath::TAU / 48.0;
            let (x, y) = (dmath::cos(a), dmath::sin(a));
            let r = wide / dmath::pow(dmath::pow(x.abs(), sharp) + dmath::pow(y.abs(), sharp), 1.0 / sharp);
            (r * x / size, r * y / size)
        })
        .collect();
    fx.card(Card::new(p.who, page).size(size).only(&line).edge(s.ring(p.who), 6.0));
}

fn bulging(p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("tears") else { return Body::SAME };
    let n = t.sq.len().saturating_sub(1);
    if who == p.who {
        let k = squareness(b, n);
        if k > 0.02 {
            return gone(2.0 * MID + 12.0 * k, 1.0);
        }
        // oom: it draws in its breath
        let sucks = there(b, OOM - 0.2, OOM + RISES + WHIRLS, 0.2);
        return Body {
            squash: (1.0 - 0.1 * sucks, 1.0 + 0.12 * sucks),
            ..Body::SAME
        };
    }
    if t.who.first() != Some(&who) {
        return Body::SAME;
    }
    (0..n).fold(Body::SAME, |all, i| {
        let u = b - clacks(i);
        if u < 0.0 {
            return all;
        }
        let k = 1.0 - eo(seg(u, 0.0, 0.3));
        all.and(Body {
            squash: (1.0 - 0.2 * k, 1.0 + 0.1 * k),
            roll: 9.0 * k * if i % 2 == 0 { 1.0 } else { -1.0 },
            ..Body::SAME
        })
    })
}

/// The holes that are left, until the squares drop back into them.
fn holes(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    const DROPS: f64 = 0.55;
    let n = it.came.sq.len();
    let tears = |i: usize| NEXT * i as f64;
    let lands = |i: usize| it.goes - 0.1 * (n - 1 - i) as f64;
    const OPENS: f64 = 0.12;
    // (those that are open are one pit)
    let open: Vec<Sq> = (0..n)
        .filter(|&i| b >= tears(i) + OPENS && b < lands(i))
        .map(|i| it.came.sq[i])
        .collect();
    Hole::of(s, &open).rim(BRASS).torn(0.45).draw(fx);
    for (i, &q) in it.came.sq.iter().enumerate() {
        let (tears, lands) = (tears(i), lands(i));
        if b < tears || b >= lands + 0.8 {
            continue;
        }
        let at = s.at(q);
        if b < lands {
            if b < tears + OPENS {
                Hole::of(s, &[q])
                    .open(eo(seg(b, tears, tears + OPENS)))
                    .rim(BRASS)
                    .draw(fx);
            }
            let u = seg(b, lands - DROPS, lands);
            if u > 0.0 {
                let turn = 0.5 * dmath::PI * (1.0 - u);
                tile(s, q).turned(turn).up(430.0 * (1.0 - u * u)).draw(fx);
            }
        } else {
            let k = 1.0 - seg(b, lands, lands + 0.8);
            fx.square(q, SUN, 0.8 * k);
            fx.dust(at, 74.0, seg(b, lands, lands + 0.8), u64::from(it.id) + i as u64);
        }
    }
}

// ---- DINNER BELL

/// When its bell comes off, and when it is home again after it has flown back.
const OFF: f64 = -1.15;
const HOME: f64 = 0.85;

/// The bell as a cover, its mouth down on the floor at `at` or `at.2` over it, leaning by `roll`: `dents` beats after the first
/// blow from inside.
fn cover(fx: &mut Fx, at: P3, roll: f64, k: f64, dents: Option<f64>, seed: u32) {
    let page = Place::facing(nearer(at, 4.0), roll);
    let mut t = Tool::sized(page, k);
    // what is seen of its mouth when it is in the air
    if at.2 > 6.0 {
        t.oval((0.0, 2.0), 60.0, 13.0, DARK);
    }
    const HALF: [(f64, f64); 11] = [
        (66.0, -2.0),
        (61.0, 7.0),
        (54.0, 18.0),
        (50.0, 34.0),
        (48.0, 56.0),
        (43.0, 74.0),
        (33.0, 90.0),
        (20.0, 102.0),
        (13.0, 112.0),
        (12.0, 126.0),
        (15.0, 130.0),
    ];
    let mut line: Vec<(f64, f64)> = HALF.to_vec();
    line.extend(HALF.iter().rev().map(|p| (-p.0, p.1)));
    // (its rim is round: the near side of it comes toward the viewer)
    line.extend((1..8).map(|i| {
        let a = dmath::PI * f64::from(i) / 8.0;
        (-66.0 * dmath::cos(a), -2.0 - 13.0 * dmath::sin(a))
    }));
    t.slab(&line, BRASS).metal();
    let band = |y: f64, w: f64| -> Vec<(f64, f64)> {
        (0..=8)
            .map(|i| {
                let a = dmath::PI * f64::from(i) / 8.0;
                (-w * dmath::cos(a), y - 0.2 * w * dmath::sin(a))
            })
            .collect()
    };
    t.taper(&band(-1.0, 64.0), 3.6, 3.6, SUN).flat();
    t.taper(&band(20.0, 52.0), 1.8, 1.8, [176.0, 116.0, 38.0]).flat();
    t.taper(&band(114.0, 13.0), 2.4, 2.4, SUN).flat();
    // light runs down its side
    t.slab(
        &[(-34.0, 20.0), (-24.0, 14.0), (-24.0, 72.0), (-31.0, 66.0)],
        [255.0, 240.0, 186.0],
    )
    .flat();
    if let Some(u) = dents {
        const AT: [(f64, f64); 6] = [
            (24.0, 58.0),
            (-22.0, 36.0),
            (6.0, 82.0),
            (34.0, 30.0),
            (-30.0, 68.0),
            (4.0, 24.0),
        ];
        for (i, &c) in AT.iter().enumerate() {
            let k = spring(seg(u, 0.09 * i as f64, 0.09 * i as f64 + 0.25));
            if u >= 0.09 * i as f64 && k > 0.05 {
                t.dot(c, 15.0 * k, [214.0, 150.0, 52.0]).metal();
                t.dot((c.0 - 4.0 * k, c.1 + 4.0 * k), 5.0 * k, [255.0, 244.0, 200.0])
                    .flat();
            }
        }
    }
    let _ = seed;
    fx.tool(t);
}

/// Its instrument without the bell, in its empty ball.
fn without_bell(fx: &mut Fx, s: &Scene, who: usize) {
    let page = s.inside(who);
    let low = [(-1.2, -1.2), (1.2, -1.2), (1.2, 0.16), (-1.2, 0.16)];
    fx.inside(Card::instrument(who, page).only(&low));
}

fn dinner_bell(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(&foe) = p.told("covers").and_then(|t| t.who.first()) else {
        return;
    };
    let up_there = (0.0, 0.12, 1.0);
    let k = spring(seg(b, -3.0, -2.5));
    if b < OFF {
        // it rings a little before it comes off
        let shakes = 0.22 * wave(2.0 * b) * seg(b, -2.2, -1.5);
        big_bell(
            fx,
            s,
            p.who,
            moved(up_there, (shakes, 0.0, 0.0)),
            k * (1.0 + 0.12 * seg(b, -1.6, OFF)),
        );
        return;
    }
    if b < 0.0 {
        without_bell(fx, s, p.who);
        let (from, to) = (s.top(p.who), s.foot(foe));
        // (it is as high as a ball and a half: there has to be room for all of it)
        let room = |p: (f64, f64)| headroom(s, up(p, 0.0)) - 142.0;
        let over = f64::min(140.0, room(to).max(96.0));
        let half = along((from.0, from.1), to, 0.5);
        let lift = (room(half) - 0.5 * (from.2 + over)).clamp(0.0, 60.0);
        let u = seg(b, OFF, -0.22);
        let fly = Throw::new((from.0, from.1, from.2 - 12.0), up(to, over), lift);
        let at = if u < 1.0 {
            fly.at(smooth(u))
        } else {
            up(to, over * (1.0 - ei(seg(b, -0.2, 0.0))))
        };
        // it turns over on its way
        let roll =
            dmath::PI * (1.0 - smooth(seg(u, 0.05, 0.7))) + 0.22 * wave(1.4 * u) * u * (1.0 - seg(b, -0.3, -0.1));
        let mid = nearer(at, 8.0);
        // (turned about its middle, not its rim)
        let h = 58.0;
        let (c, z) = (dmath::cos(roll), dmath::sin(roll));
        let page = Place::facing(moved(mid, (0.0, -0.7 * h, 0.7 * h)), 0.0);
        let rim = page.point((-h * z, -h * c));
        cover(fx, rim, roll, lerp(0.72, 1.0, seg(u, 0.0, 0.6)), None, p.sn);
        return;
    }
    let foot = s.foot(foe);
    fx.blow(
        up((foot.0, foot.1 + 30.0), 8.0),
        None,
        SUN,
        1.15,
        b * s.beat,
        u64::from(p.sn),
    );
    // bong
    for i in 0..3 {
        let at = 0.16 * f64::from(i);
        fx.shock(foot, 120.0 + 46.0 * f64::from(i), seg(b, at, at + 0.7), SUN);
    }
}

fn throwing(p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("covers") else { return Body::SAME };
    if who == p.who {
        if b < OFF {
            let swings = seg(b, -1.9, OFF);
            return Body {
                squash: (1.0 + 0.12 * swings, 1.0 - 0.14 * swings),
                ..Body::SAME
            };
        }
        let jerk = 1.0 - eo(seg(b, OFF, OFF + 0.5));
        return Body {
            squash: (1.0 - 0.14 * jerk, 1.0 + 0.16 * jerk),
            ..Body::EMPTY
        };
    }
    if t.who.first() == Some(&who) && b < 0.0 {
        // it looks up and ducks
        let ducks = seg(b, -0.6, -0.15);
        return Body {
            squash: (1.0 + 0.16 * ducks, 1.0 - 0.2 * ducks),
            ..Body::SAME
        };
    }
    Body::SAME
}

/// The bell over somebody: a line of light under its rim, it waddles along, and it is beaten from inside.
fn under_the_bell(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let foot = s.foot(foe);
    let rung = it.all("dents").next().map(|t| t.b);
    if b < 0.0 || b > it.goes + 2.0 {
        return;
    }
    if b < it.goes + HOME {
        without_bell(fx, s, it.by);
    }
    if b >= it.goes {
        // up, and home
        let u = seg(b, it.goes, it.goes + HOME);
        if let Some(v) = after(b, it.goes, 1.1).filter(|_| rung.is_some()) {
            cloud(fx, up((foot.0, foot.1 + 8.0), 60.0), 46.0, 8, SOOT, v, it.id);
        }
        if u < 1.0 {
            let to = s.top(it.by);
            let half = along(foot, (to.0, to.1), 0.5);
            let lift = (headroom(s, up(half, 0.0)) - 150.0 - 0.5 * to.2).clamp(20.0, 90.0);
            let fly = Throw::new(up(foot, 0.0), (to.0, to.1, to.2 - 30.0), lift);
            let roll = -0.35 * wave(0.5 * u);
            let dents = rung.map(|r| b - r);
            cover(fx, fly.at(smooth(u)), roll, lerp(1.0, 0.55, ei(u)), dents, it.id);
        } else {
            fx.star(s.top(it.by), 44.0, SUN, (b - it.goes - HOME) * s.beat, u64::from(it.id));
        }
        return;
    }
    // it jumps when it is beaten, and rocks as it walks
    let (mid, _) = s.ball(foe).unwrap_or((s.mid(foe), MID));
    let hop_now = (mid.2 - (2.0 * MID + 34.0)).max(0.0);
    let ring_out = 1.0 - seg(b, 0.0, 0.6);
    let mut roll = 0.07 * wave(3.0 * b) * ring_out;
    let mut high = hop_now;
    let mut wide = 1.0 + 0.10 * (1.0 - eo(seg(b, 0.0, 0.25)));
    if let Some(r) = rung.filter(|r| b >= *r) {
        let u = b - r;
        roll += 0.13 * wave(4.0 * u) * (1.0 - seg(u, 0.5, 0.95));
        high += 46.0 * hop(b, r, r + 0.4) + 18.0 * hop(b, r + 0.4, r + 0.7);
        wide += 0.08 * bump(seg(u, 0.0, 0.3));
        for i in 0..3 {
            let at = 0.12 * f64::from(i);
            fx.shock(foot, 96.0 + 34.0 * f64::from(i), seg(u, at, at + 0.6), SUN);
        }
        for i in 0..5u32 {
            let a = dmath::PI * (0.1 + 0.2 * f64::from(i));
            let at = Place::facing(up((foot.0, foot.1 + 20.0), 56.0 + high), 0.0).point(polar((0.0, 0.0), a, 78.0));
            fx.star(at, 30.0, SUN, (u - 0.1 * f64::from(i)) * s.beat, u64::from(it.id + i));
        }
    } else if hop_now > 1.0 {
        roll += 0.10 * wave(b);
    }
    // the light inside shines out under it
    fx.light().ellipse(foot, 74.0, 66.0, SUN, 0.35);
    fx.pool(foot, 104.0, SUN, 0.5);
    cover(fx, up(foot, high), roll, wide, rung.map(|r| b - r), it.id);
}

fn covered(it: &Stay, b: f64, who: usize) -> Body {
    if who == it.by && b >= 0.0 && b < it.goes + HOME {
        return Body::EMPTY;
    }
    if it.came.who.first() != Some(&who) || b < 0.0 {
        return Body::SAME;
    }
    if b < it.goes {
        return gone(2.0 * MID + 34.0, 1.0);
    }
    // black with soot, and dizzy
    let rung = it.all("dents").next().is_some();
    let k = if rung {
        1.0 - seg(b, it.goes + 1.3, it.goes + 1.95)
    } else {
        0.0
    };
    Body {
        tint: [1.0 - 0.84 * k, 1.0 - 0.85 * k, 1.0 - 0.81 * k],
        roll: 7.0 * wave(1.5 * (b - it.goes)) * k,
        ..Body::SAME
    }
}

// ---- HICCUPS

/// When it has a little hiccup before the first big one, and when it holds its breath.
const LITTLE: [f64; 2] = [-2.5, -1.75];
const HOLDS: (f64, f64) = (-1.3, -0.74);

/// It has eaten too fast: two little hiccups, and then it holds its breath, which doesn't help.
fn ate_too_fast(fx: &mut Fx, s: &Scene, p: &Played, t: &Told, b: f64) {
    let k = spring(seg(b, -3.2, -2.75));
    if b >= t.b - 0.45 || k < 0.03 {
        return;
    }
    let jerk = LITTLE
        .map(|l| bump(seg(b, l - 0.05, l + 0.25)))
        .into_iter()
        .sum::<f64>();
    let mouth = big_bell(
        fx,
        s,
        p.who,
        (0.12 * wave(1.5 * b), 0.12, 1.0),
        0.72 * k * (1.0 + 0.4 * jerk),
    );
    for (i, l) in LITTLE.into_iter().enumerate() {
        if let Some(u) = after(b, l, 1.2) {
            bubbles(fx, s, mouth, u, (3 + i as u32, 0.8), p.sn + 7 * i as u32);
        }
    }
}

/// `n` bubbles that a hiccup blows out of its bell at `mouth`, `size` big, `u` (0 to 1) through their life: they shoot out to
/// all sides, slow down, wobble up and burst.
fn bubbles(fx: &mut Fx, s: &Scene, mouth: P3, u: f64, (n, size): (u32, f64), seed: u32) {
    // (as high as there is room under the move's name)
    let room = (headroom(s, up((mouth.0, mouth.1), 0.0)) - mouth.2 - 16.0).clamp(16.0, 150.0);
    for i in 0..n {
        let d = |k: u64| dice(seed, 700 + 10 * u64::from(i) + k);
        let life = 0.62 + 0.38 * d(0);
        let k = u / life;
        if !(0.0..1.0).contains(&k) {
            continue;
        }
        let side = (f64::from(i) + 0.5) / f64::from(n) * 2.0 - 1.0;
        let x = size * (76.0 * side + 14.0 * (d(1) - 0.5)) * eo(k) + 5.0 * wave(1.5 * k + d(2));
        // (every other one goes high)
        let high = room.min(130.0 * size) * (0.62 * f64::from(i % 2) + 0.38 * d(3));
        let at = moved(mouth, (x, -30.0, high * (0.7 * eo(k) + 0.3 * k) - 30.0));
        let r = size * (9.0 + 9.0 * d(4)) * eo((5.0 * k).min(1.0));
        let mut t = Tool::new(Place::facing(at, 0.0));
        if k > 0.88 {
            // (its skin flies apart)
            for j in 0..6 {
                let c = polar(
                    (0.0, 0.0),
                    f64::from(j) * dmath::TAU / 6.0,
                    r * (1.0 + 3.0 * (k - 0.88)),
                );
                t.dot(c, 0.2 * r, WHITE).flat();
            }
        } else {
            t.dot((0.0, 0.0), r, [116.0, 186.0, 236.0])
                .flat()
                .dot((0.0, 0.0), 0.74 * r, [190.0, 230.0, 250.0])
                .flat()
                .oval((-0.26 * r, 0.32 * r), 0.32 * r, 0.22 * r, WHITE)
                .flat();
        }
        fx.tool(t);
    }
}

/// How the Tuba looks before the first big hiccup.
fn upset(b: f64) -> Body {
    let jerk = LITTLE
        .map(|l| bump(seg(b, l - 0.05, l + 0.25)))
        .into_iter()
        .sum::<f64>();
    let holds = seg(b, HOLDS.0, HOLDS.1) * (1.0 - seg(b, HOLDS.1, HOLDS.1 + 0.1));
    let shakes = holds * wave(9.0 * b);
    Body {
        by: (2.0 * shakes, 0.0, 16.0 * jerk),
        scale: 1.0 + 0.16 * holds,
        squash: (1.0 - 0.10 * jerk, 1.0 + 0.12 * jerk),
        tint: [1.0 + 0.25 * holds, 1.0 - 0.3 * holds, 1.0 - 0.3 * holds],
        ..Body::SAME
    }
}

/// How big it looks high up, so near to the viewer.
const NEARER: f64 = 1.34;

/// The same on its way from floor point `from` to `to`: not as big in the back row, where there is little room over it.
fn grows(s: &Scene, from: (f64, f64), to: (f64, f64)) -> f64 {
    let room = headroom(s, up(from, 0.0)).min(headroom(s, up(to, 0.0)));
    lerp(1.0, NEARER, seg(room, 170.0, 250.0))
}

/// Where the Tuba is in the air, `u` (0 to 1) of its way from floor point `from` to `to`: kicked up, it hangs there, and drops.
fn thrown(s: &Scene, from: (f64, f64), to: (f64, f64), u: f64) -> P3 {
    // (its bell sticks out at the top)
    let room = |p: (f64, f64)| headroom(s, up(p, 0.0)) - grows(s, from, to) * (2.0 * MID + 50.0);
    let high = f64::min(250.0, room(from).min(room(to)).max(54.0));
    let h = if u < 0.38 {
        high * eo(seg(u, 0.0, 0.38))
    } else if u < 0.7 {
        high + 5.0 * bump(seg(u, 0.38, 0.7))
    } else {
        high * (1.0 - ei(seg(u, 0.7, 1.0)))
    };
    up(along(from, to, smooth(seg(u, 0.12, 0.72))), h)
}

/// A hiccup of `who`, told in `t` as it leaves the floor: bubbles out of its bell, up it goes, and down flat onto somebody.
fn hic(fx: &mut Fx, s: &Scene, who: usize, t: &Told, b: f64, seed: u32) {
    let (Some(&from), Some(&to)) = (t.sq.first(), t.sq.get(1)) else {
        return;
    };
    let (from, to) = (s.at(from), s.at(to));
    let (u, lands) = (seg(b, t.b, t.b + t.n), t.b + t.n);
    // its bell comes out just before and twitches
    let k = there(b, t.b - 0.45, lands + 0.9, 0.2);
    if k > 0.02 {
        let twitch = if b < t.b {
            0.35 * wave(7.0 * b)
        } else {
            0.12 * wave(2.0 * b)
        };
        let pops = 0.35 * bump(seg(b, t.b - 0.1, t.b + 0.25));
        big_bell(fx, s, who, (twitch, 0.12, 1.0), 0.86 * k * (1.0 + pops));
    }
    if let Some(v) = after(b, t.b - 0.06, 1.4) {
        // (they stay where it was, and it shoots up past them)
        bubbles(fx, s, up(from, 2.0 * MID + 34.0), v, (6, 1.2), seed);
    }
    if b >= t.b {
        // as if somebody had kicked it
        let age = (b - t.b) * s.beat;
        fx.star(up((from.0, from.1 + 16.0), 12.0), 60.0, WHITE, age, u64::from(seed) + 3);
        fx.dust(from, 78.0, seg(b, t.b, t.b + 0.8), u64::from(seed) + 4);
    }
    if u > 0.0 && u < 0.4 {
        let (c, r) = s.ball(who).unwrap_or((s.mid(who), MID));
        for i in 0..3 {
            let x = c.0 + 26.0 * f64::from(i - 1);
            fx.trail(
                &[(x, c.1 - 4.0, 6.0), (x, c.1 - 4.0, (c.2 - r).max(8.0))],
                7.0,
                WHITE,
                0.7 * (1.0 - u / 0.4),
            );
        }
    }
    if u > 0.7 && b < lands {
        // where it will come down
        let k = seg(u, 0.7, 1.0);
        fx.floor().disc(to, 52.0 * k, [20.0, 12.0, 30.0], 0.45 * k);
    }
    if b >= lands {
        let age = (b - lands) * s.beat;
        let hits = !t.who.is_empty();
        let size = if hits { 1.35 } else { 0.7 };
        fx.blow(up((to.0, to.1 + 24.0), 22.0), None, SUN, size, age, u64::from(seed) + 5);
        fx.shock(to, 235.0 * size, seg(b, lands, lands + 0.95), SUN);
        fx.shock(to, 150.0 * size, seg(b, lands + 0.12, lands + 0.9), WHITE);
        fx.dust(to, 96.0, seg(b, lands, lands + 0.9), u64::from(seed) + 6);
    }
}

fn hopping(s: &Scene, me: usize, t: &Told, b: f64, who: usize) -> Body {
    let (Some(&from), Some(&to)) = (t.sq.first(), t.sq.get(1)) else {
        return Body::SAME;
    };
    let (from, to, lands) = (s.at(from), s.at(to), t.b + t.n);
    if who == me {
        if b < t.b {
            // it holds its breath
            let holds = seg(b, t.b - 0.4, t.b);
            return Body {
                squash: (1.0 + 0.10 * holds, 1.0 - 0.14 * holds),
                ..Body::SAME
            };
        }
        let u = seg(b, t.b, lands);
        if b < lands {
            let foot = s.foot(who);
            let at = thrown(s, from, to, u);
            let kicked = 1.0 - eo(seg(u, 0.0, 0.4));
            let hangs = there(u, 0.36, 0.74, 0.08);
            let drops = seg(u, 0.72, 1.0);
            return Body {
                by: (at.0 - foot.0, at.1 - foot.1, at.2),
                scale: lerp(1.0, grows(s, from, to), there(u, 0.05, 0.98, 0.3)),
                squash: (
                    1.0 - 0.24 * kicked + 0.08 * hangs + 0.16 * drops,
                    1.0 + 0.3 * kicked - 0.06 * hangs - 0.14 * drops,
                ),
                roll: 9.0 * wave(3.0 * u) * hangs,
                ring: 1.0 - seg(u, 0.0, 0.2) + seg(u, 0.9, 1.0),
                ..Body::SAME
            };
        }
        let flat = 1.0 - spring(seg(b, lands, lands + 0.55));
        return Body {
            squash: (1.0 + 0.36 * flat, 1.0 - 0.36 * flat),
            ..Body::SAME
        };
    }
    if t.who.first() == Some(&who) && b >= lands - 0.1 && b < lands + 1.2 {
        // flat as a pancake under it, it slides out from there, and springs up again
        let flat = seg(b, lands - 0.1, lands) * (1.0 - spring(seg(b, lands + 0.24, lands + 1.0)));
        return Body {
            squash: (1.0 + 0.46 * flat, 1.0 - 0.6 * flat),
            ..Body::SAME
        };
    }
    Body::SAME
}

/// Whether it is just being thrown up by one of the big ones.
fn busy(it: &Stay, b: f64) -> bool {
    it.all("hic").any(|t| b > t.b - 0.45 && b < t.b + t.n + 0.9)
}

/// While it has the hiccups its bell stays out, and on every beat a few little bubbles come up out of it.
fn still_has_them(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let k = there(b, 0.9, it.goes + 0.4, 0.2);
    if k < 0.03 || busy(it, b) {
        return;
    }
    let u = b.rem_euclid(1.0);
    let k = 0.62 * k * (1.0 + 0.3 * bump(seg(u, 0.0, 0.3)));
    let mouth = big_bell(fx, s, it.by, (0.10 * wave(0.5 * b), 0.12, 1.0), k);
    if b < it.goes {
        bubbles(fx, s, mouth, u, (3, 0.7), it.id * 9 + b.floor() as u32);
    }
}

/// While it has the hiccups it can't keep still: a little one on every beat.
fn twitching(it: &Stay, b: f64) -> Body {
    if b < 0.9 || busy(it, b) {
        return Body::SAME;
    }
    let k = bump(seg(b.rem_euclid(1.0), 0.0, 0.3));
    Body {
        by: (0.0, 0.0, 13.0 * k),
        squash: (1.0 - 0.08 * k, 1.0 + 0.11 * k),
        ..Body::SAME
    }
}
