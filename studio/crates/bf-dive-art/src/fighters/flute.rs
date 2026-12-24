//! Flute, the snake charmer: a tune that winds round whoever has to dance to it, a cobra in a basket, a snake to slide down with
//! its ladder, and the tiniest one, with its antidote.

use std::sync::Arc;

use bf_picture::dive::air::Band;

use super::prelude::*;

mod cobra;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => charm_offensive(fx, s, p, b),
        Slot::Lv2 => basket_flies(fx, s, p, b),
        Slot::Lv3 => snake_falls(fx, s, p, b),
        Slot::Low => piccolo(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "basket" => cobra_on_guard(fx, s, it, b),
        "snake" => snake_and_ladder(fx, s, it, b),
        "poison" => poison(fx, s, it, b),
        _ => {}
    }
}

fn body(_: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => dancing(p, b, who),
        _ if who == p.who => plays(b),
        _ => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "snake" => sliding(s, it, b, who),
        "poison" => poisoned(s, it, b, who),
        _ => Body::SAME,
    }
}

/// It sways as it plays.
fn plays(b: f64) -> Body {
    let k = there(b, -3.4, 0.6, 0.6);
    Body {
        roll: 7.0 * k * wave(0.5 * b),
        ..Body::SAME
    }
}

/// Its tune.
const TUNE_GOLD: V3 = [255.0, 184.0, 28.0];
/// The colours of its snakes.
const STEEL: V3 = [92.0, 150.0, 214.0];
const DEEP: V3 = [44.0, 84.0, 150.0];
const PALE: V3 = [214.0, 238.0, 250.0];
const MINT: V3 = [120.0, 255.0, 196.0];
const TONGUE: V3 = [236.0, 40.0, 60.0];
const VENOM: V3 = [96.0, 226.0, 70.0];

// ---- Charm offensive

/// When the tune starts, and it has wound itself round the other one.
const TUNE: (f64, f64) = (-3.7, -3.05);

/// Both sway to the tune, and as it stops the other one falls flat on its face.
fn dancing(p: &Played, b: f64, who: usize) -> Body {
    let foe = p.foe();
    let k = there(b, -3.5, 0.02, 0.3);
    let sway = Body {
        roll: 13.0 * k * wave(0.5 * b + 0.25),
        turn: 16.0 * k * wave(0.5 * b + 0.25),
        ..Body::SAME
    };
    if who == p.who {
        return sway;
    }
    if Some(who) != foe {
        return Body::SAME;
    }
    // flat on its face, a moment on the floor, and up again
    let falls = ei(seg(b, -0.16, 0.0)) * (1.0 - eo(seg(b, 1.0, 1.7)));
    let flat = falls * (1.0 - seg(b, 0.25, 1.4) * 0.55);
    sway.and(Body {
        roll: 88.0 * falls + 6.0 * hop(b, 1.55, 2.2) - 4.0 * hop(b, 2.1, 2.6),
        squash: (1.0 + 0.24 * flat, 1.0 - 0.30 * flat),
        ..Body::SAME
    })
}

fn charm_offensive(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let age = b * s.beat;
    if b < 0.12 && s.there(foe) {
        // out of the Flute, over to the other one, and round and round it
        let grown = seg(b, TUNE.0, TUNE.1);
        let (from, foot) = (s.top(p.who), s.foot(foe));
        let from = up((from.0, from.1), from.2 + 6.0);
        let a0 = angle(foot, (from.0, from.1));
        let gone = seg(b, 0.0, 0.12);
        let spot = |v: f64| -> P3 {
            const OVER: f64 = 0.36;
            let first = up(polar(foot, a0, 56.0), 84.0);
            if v < OVER {
                let u = v / OVER;
                let (x, y, h) = between(from, first, u);
                (x, y, h + 26.0 * bump(u) + 9.0 * wave(1.5 * u - 0.75 * b) * bump(u))
            } else {
                let u = (v - OVER) / (1.0 - OVER);
                let ang = a0 + dmath::TAU * 2.1 * u;
                up(
                    polar(foot, ang, 56.0 + 3.0 * wave(3.0 * u - b) + 30.0 * gone),
                    84.0 - 70.0 * u,
                )
            }
        };
        const N: usize = 44;
        let pts: Arc<[(P3, f64)]> = (0..=N)
            .map(|i| {
                let v = grown * i as f64 / N as f64;
                // thick in its middle, thin where it starts and at its tail
                (spot(v), 4.6 * (0.25 + 0.75 * bump(0.08 + 0.86 * i as f64 / N as f64)))
            })
            .collect();
        fx.band(
            Band {
                pts,
                col: TUNE_GOLD,
                core: 0.18,
                ink: true,
                a: 1.0 - gone,
            },
            2,
        );
        // the notes ride along on it
        for i in 0..7u32 {
            let v = (f64::from(i) / 7.0 + 0.17 * (b + 4.0)).rem_euclid(1.0);
            if v < grown - 0.02 && gone < 0.5 {
                let (x, y, h) = spot(v);
                fx.note((x, y, h + 14.0), 25.0, GOLD, 0.3 * wave(0.5 * b + f64::from(i) / 7.0));
            }
        }
        fx.lit(up(foot, 60.0), GOLD, 0.7 * grown, 90.0);
    }
    // a puff at both their feet with every hop
    for (i, hop) in p.all("hop").enumerate() {
        let u = seg(b, hop.b, hop.b + 0.7);
        if u > 0.0 {
            for who in [p.who, foe] {
                let at = s.foot_at(who, p.one + hop.b * s.beat);
                fx.dust(at, 40.0, u, u64::from(p.sn) * 5 + i as u64);
            }
        }
    }
    if b < 0.0 {
        return;
    }
    // the tune has stopped: BONK, with the notes falling out of the air
    let foot = s.foot(foe);
    let at = up((foot.0 + 30.0, foot.1 + 14.0), 16.0);
    fx.blow(at, None, WHITE, 1.05, age, u64::from(p.sn));
    fx.shock(foot, 120.0, seg(age, 0.0, 0.4), GOLD);
    for i in 0..7u32 {
        let d = |k: u64| dice(p.sn, 10 * u64::from(i) + k);
        let out = polar(
            foot,
            dmath::TAU * (f64::from(i) + d(0)) / 7.0,
            58.0 + 34.0 * eo(age / 0.5),
        );
        let h = 90.0 * (1.0 - 0.8 * d(1)) + 60.0 * age - 420.0 * age * age;
        if h > 4.0 && age < 0.8 {
            fx.note(up(out, h), 20.0, GOLD, 9.0 * age * (d(2) - 0.5) * 2.0);
        }
    }
    dizzy(fx, s.top(foe), 0.55 * b, there(b, 0.1, 2.6, 0.3), [255.0, 246.0, 200.0]);
}

// ---- FLUTTER TONGUE

/// When the basket leaves, when it lands, and when its lid is off.
const THROWN: (f64, f64) = (-1.45, -0.4);

/// How high the basket's rim is.
const RIM: f64 = 34.0;

fn basket_flies(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(q) = p.told("basket").and_then(|t| t.sq.first()).map(|&q| s.at(q)) else {
        return;
    };
    let (t0, t1) = THROWN;
    if (t0..t1).contains(&b) {
        let from = s.mid_at(p.who, p.one + t0 * s.beat);
        let fly = Throw::new(up((from.0, from.1), 2.0 * MID), up(q, 0.0), 210.0).in_view(s, 48.0);
        let u = seg(b, t0, t1);
        fx.trail(&fly.trail(u, 0.35), 34.0, MINT, 0.35);
        basket(fx, fly.at(u), 0.55 + 0.45 * eo(3.0 * u), 1.1 * wave(0.9 * u), 0.0, 0.0);
    } else if (t1..0.0).contains(&b) {
        // it stands, its lid flies off, and out she comes
        let lid = seg(b, t1 + 0.12, 0.35);
        let first = p.blows.first().map(|h| h.who);
        let rise = eo(seg(b, t1 + 0.14, -0.02));
        let look = first.map_or(dmath::PI / 2.0, |f| angle(q, s.foot(f)));
        basket(fx, up(q, 0.0), 1.0, 0.0, lid, 1.0 - 0.3 * hop(b, t1 - 0.01, t1 + 0.25));
        let mut she = rears(s, q, 0.8 * rise, look, b);
        (she.hood, she.anger) = (0.2 + 0.6 * rise, 1.0);
        cobra::cobra(fx, &she);
        lip(fx, q);
    }
    fx.dust(q, 58.0, seg(b, t1, t1 + 0.9), u64::from(p.sn));
    guarded(fx, s, q, seg(b, t1, 0.0));
}

/// The eight squares round `q` that she guards glow, `k` strong.
fn guarded(fx: &mut Fx, s: &Scene, q: (f64, f64), k: f64) {
    if k <= 0.0 {
        return;
    }
    let (c, r) = s.geo.square_at(q);
    for (dc, dr) in [(-1, -1), (0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0)] {
        if s.geo.on(c + dc, r + dr) {
            fx.square(Sq::new((c + dc) as i8, (r + dr) as i8), MINT, 0.62 * k);
        }
    }
}

fn cobra_on_guard(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&sq) = it.came.sq.first() else { return };
    let (q, out) = (s.at(sq), b - it.goes);
    // she sinks back in, the lid shuts, and it is gone
    let sinks = seg(out, 0.0, 0.7);
    let shut = seg(out, 0.55, 0.85);
    let left = 1.0 - ei(seg(out, 1.2, 1.6));
    let beat = 1.0 - 0.35 * (b.rem_euclid(1.0));
    guarded(fx, s, q, beat * (1.0 - sinks));
    let lid = if out < 0.0 {
        seg(b + 0.28, 0.0, 0.63)
    } else {
        1.0 - shut
    };
    let jump = 0.12 * hop(out, 0.82, 1.1);
    basket(fx, up(q, 0.0), left, 0.0, lid, 1.0 - jump);
    cloud(fx, up(q, 20.0), 44.0, 7, SMOKE, seg(out, 1.3, 1.95), it.id);
    if sinks >= 1.0 {
        return;
    }
    // her last lunge, or the next one: she rears back, throws herself at it, holds on, and swings back
    let near = |t: &&Told| b >= t.b - REARS && b < t.b + 0.9;
    let bite = it.all("bite").rfind(near);
    let mut she = rears(s, q, 1.0 - ei(sinks), watches(s, it.by, q), b);
    she.hood *= 1.0 - 0.8 * sinks;
    if let Some((t, &who)) = bite.and_then(|t| Some((t, t.who.first()?))) {
        // (while it lasts she bites where it stood)
        let foot = s.foot_at(who, it.from + (t.b * s.beat).max(0.0));
        let way = angle(q, foot);
        let since = b - t.b;
        let back = hop(since, -REARS, -REACHES);
        // (she holds on for a moment)
        let out = if since < 0.0 {
            ei(seg(since, -REACHES, 0.0))
        } else {
            1.0 - eo(seg(since, 0.34, 0.88))
        };
        // she comes from the side, a little from above: over it stands its number, which would cover her head
        let (co, si) = (dmath::cos(way), dmath::sin(way));
        let side = if co.abs() > 0.1 {
            co.signum()
        } else {
            // (right before or behind her: from the stage's middle)
            (foot.0 - 0.5 * (s.geo.x0 + s.geo.x1())).signum()
        };
        let aim = up(foot, MID);
        let steep = lerp(0.15, 0.35, seg(si, -0.8, 0.0));
        let (dx, dy) = (74.0 * side * dmath::cos(steep), 0.7 * 74.0 * dmath::sin(steep));
        let head = moved(aim, (-dx, -dy, dy));
        (she.aim, she.side) = (aim, side);
        she.way = turned(she.way, way, seg(since, -REARS, -0.2) * (1.0 - seg(since, 0.5, 0.9)));
        let rest = moved(
            she.head,
            (
                -30.0 * back * dmath::cos(way),
                -22.0 * back * dmath::sin(way),
                10.0 * back,
            ),
        );
        she.head = between(rest, head, out);
        she.thrust = out;
        she.hood *= (1.0 + 0.16 * back) * lerp(1.0, 0.8, out);
        she.jaw = (0.7 * back).max(if since < 0.0 { out } else { 0.8 * out });
        she.anger = 1.0 - seg(since, 0.5, 0.9);
        she.lean *= 1.0 - out;
        she.tongue *= 1.0 - out.max(back);
    }
    cobra::cobra(fx, &she);
    lip(fx, q);
    for t in it.all("bite") {
        let Some(&who) = t.who.first() else { continue };
        let foot = s.foot_at(who, it.from + t.b * s.beat);
        let (way, age) = (angle(q, foot), (b - t.b) * s.beat);
        let at = up(polar(foot, way, -0.8 * MID), MID + 10.0);
        let seed = u64::from(it.id) * 3 + (t.b * 4.0) as u64;
        fx.blow(at, Some(way), MINT, 0.85, age, seed);
        // one long white lunge at whoever else she gets with it
        let hers = bite.is_some_and(|x| x.b == t.b && x.who == t.who);
        let k = 1.0 - seg(b, t.b + 0.02, t.b + 0.4);
        if b >= t.b - 0.06 && k > 0.0 && !hers {
            let from = up(q, 86.0);
            let pts: Vec<P3> = (0..=8).map(|i| between(from, at, f64::from(i) / 8.0)).collect();
            fx.trail(&pts, 30.0 * k, WHITE, 0.8 * k);
        }
    }
}

/// A wicker basket at `at`, `size` of its size, turned by `roll`; its lid is `off` (0 lies on it, 1 is gone), and it is
/// pressed to `tall` of its height.
fn basket(fx: &mut Fx, at: P3, size: f64, roll: f64, off: f64, tall: f64) {
    if size < 0.05 {
        return;
    }
    const CANE: V3 = [214.0, 164.0, 92.0];
    const DARK: V3 = [150.0, 102.0, 52.0];
    let tall = if tall <= 0.0 { 1.0 } else { tall };
    let top = RIM * tall;
    let mut t = Tool::sized(Place::facing(behind(at, 0.0), roll), size);
    t.oval((0.0, 4.0), 27.0, 15.0, DARK).slab(
        &[
            (-27.0, 4.0),
            (-34.0, 0.55 * top),
            (-31.0, top),
            (31.0, top),
            (34.0, 0.55 * top),
            (27.0, 4.0),
        ],
        CANE,
    );
    // the weave
    for (i, y) in [0.16, 0.42, 0.68].into_iter().enumerate() {
        let w = 28.0 + 9.0 * bump(0.2 + 0.7 * y);
        for k in 0..5 {
            let x = -w + (f64::from(k) + 0.5 * (i % 2) as f64) * 2.0 * w / 5.0;
            t.rod(
                (x + 1.5, 5.0 + y * top),
                ((x + 9.0).min(w - 2.0), 5.0 + y * top),
                2.6,
                DARK,
            );
        }
    }
    t.oval((0.0, top), 33.0, 19.0, mix(CANE, WHITE, 0.25))
        .oval((0.0, top), 27.0, 14.0, [58.0, 36.0, 26.0]);
    if off <= 0.0 {
        t.oval((0.0, top + 5.0), 34.0, 19.0, CANE)
            .oval((0.0, top + 9.0), 24.0, 13.0, mix(CANE, WHITE, 0.3))
            .dot((0.0, top + 17.0), 5.5, DARK);
    }
    fx.tool(t);
    if (0.001..1.0).contains(&off) {
        // it flies off, spinning, and is gone
        let far = (52.0 * off, -20.0 * off, 0.7 * top + 120.0 * off * (1.6 - off));
        let place = Place::facing(behind(moved(at, far), 90.0 * off.min(0.5)), 7.0 * off);
        let mut lid = Tool::sized(place, size * (1.0 - ei(off)));
        lid.oval((0.0, 0.0), 34.0, 19.0, CANE)
            .oval((0.0, 4.0), 24.0, 13.0, mix(CANE, WHITE, 0.3))
            .dot((0.0, 12.0), 5.5, DARK);
        fx.tool(lid);
    }
}

/// The front of the basket's mouth again, before what comes out of it.
fn lip(fx: &mut Fx, q: (f64, f64)) {
    let rim = |r: (f64, f64), i: u32| {
        let a = dmath::PI * (1.0 + f64::from(i) / 8.0);
        (r.0 * dmath::cos(a), RIM + r.1 * dmath::sin(a))
    };
    let (out, inner) = ((33.0, 19.0), (27.0, 14.0));
    let mut t = Tool::new(Place::facing(behind(up(q, 0.0), -14.0), 0.0));
    let pts: Vec<(f64, f64)> = (0..=8)
        .map(|i| rim(out, i))
        .chain((0..=8).rev().map(|i| rim(inner, i)))
        .collect();
    t.slab(&pts, mix([214.0, 164.0, 92.0], WHITE, 0.25)).flat();
    fx.tool(t);
}

/// How long she rears back before she bites, and how long her way there takes, beats.
const REARS: f64 = 0.55;
const REACHES: f64 = 0.13;

/// Which way she looks from floor point `q`: at whoever of the others is near, the nearer the more.
fn watches(s: &Scene, by: usize, q: (f64, f64)) -> f64 {
    let (mut x, mut y) = (0.0, 0.02);
    let mut seen = Vec::new();
    while let Some(f) = s.nearest(q, 900.0, |f| seen.contains(&f) || s.ring(f) == s.ring(by)) {
        let to = s.foot(f);
        let far = dist(q, to).max(60.0) / 100.0;
        let k = 0.01 / (far * far * far * far * far);
        (x, y) = (x + k * (to.0 - q.0), y + k * (to.1 - q.1));
        seen.push(f);
    }
    dmath::atan2(y, x)
}

/// The angle `k` of the way from `a` to `b`, the short way round.
fn turned(a: f64, b: f64, k: f64) -> f64 {
    a + k * ((b - a + dmath::PI).rem_euclid(dmath::TAU) - dmath::PI)
}

/// How high she stands over the rim of the basket at floor point `q`: as high as there is room.
fn tall(s: &Scene, q: (f64, f64)) -> f64 {
    128.0f64.min(headroom(s, up(q, 0.0)) - 26.0)
}

/// She sways upright out of the basket at floor point `q`, `k` of her height, looking `way`.
fn rears(s: &Scene, q: (f64, f64), k: f64, way: f64, b: f64) -> cobra::Pose {
    let sway = wave(0.5 * b);
    // (its mouth is drawn so far up the page)
    let rim = RIM * std::f64::consts::FRAC_1_SQRT_2;
    let tall = tall(s, q);
    let tick = b.rem_euclid(1.0);
    // she leans aside for whoever stands right behind her
    let spot = (q.0, q.1 - 100.0);
    let aside = s.nearest(spot, 80.0, |_| false).map_or(0.0, |f| {
        let foot = s.foot(f);
        let near = 1.0 - dist(foot, spot) / 80.0;
        near * near * (3.0 - 2.0 * near) * ((14.0 - (foot.0 - q.0)) / 14.0).clamp(-1.0, 1.0)
    });
    cobra::Pose {
        from: (q.0, q.1 - rim, rim),
        head: (
            q.0 + (15.0 - 6.0 * aside.abs()) * sway + 8.0 * dmath::cos(way) + 44.0 * k * aside,
            q.1 + 7.0 * dmath::sin(way),
            lerp(RIM + 14.0, 30.0 + tall, k) + 4.0 * k * wave(b),
        ),
        way,
        hood: 1.0 + 0.09 * (1.0 - seg(tick, 0.0, 0.5)),
        thrust: 0.0,
        aim: up(q, 0.0),
        side: 1.0,
        jaw: 0.0,
        anger: 0.0,
        lean: 0.1 * sway + 0.2 * k * aside,
        size: lerp(0.4, 0.88, k) * (6.0 * k).min(1.0),
        tongue: bump(seg(tick, 0.0, 0.22)).max(bump(seg(tick, 0.28, 0.5))),
    }
}

// ---- SNAKES AND LADDERS

/// How long somebody slides, beats: the rules' own.
const SLIDES: f64 = 1.0;
/// How thick the snake is.
const THICK: f64 = 19.0;

/// Where the snake lies: from its head's square to its tail's.
struct Lies {
    head: (f64, f64),
    tail: (f64, f64),
    /// How often it winds from side to side.
    winds: f64,
}

impl Lies {
    fn of(s: &Scene, sq: &[Sq]) -> Option<Lies> {
        let &[head, tail] = sq else { return None };
        let (head, tail) = (s.at(head), s.at(tail));
        Some(Lies {
            head,
            tail,
            winds: (dist(head, tail) / 210.0).max(0.75).round().max(1.0),
        })
    }

    /// How far to its left it is, `u` of the way from its head to its tail.
    fn bend(&self, u: f64) -> f64 {
        let ends = (6.0 * u).min(6.0 * (1.0 - u)).clamp(0.0, 1.0);
        30.0 * ends * wave(self.winds * u)
    }

    /// The floor point there; before its head and behind its tail straight on.
    fn spot(&self, u: f64) -> (f64, f64) {
        let side = angle(self.head, self.tail) + dmath::PI / 2.0;
        polar(along(self.head, self.tail, u), side, self.bend(u.clamp(0.0, 1.0)))
    }

    /// The same for the ladder beside it: over boards, if one of its sides is.
    fn beside(&self, fx: &Fx) -> ((f64, f64), f64) {
        let way = angle(self.tail, self.head);
        let mid = along(self.head, self.tail, 0.5);
        let sides = [way + dmath::PI / 2.0, way - dmath::PI / 2.0];
        // (the nearer one to the camera, if it can be)
        let mut sides = sides.map(|a| polar(mid, a, 66.0));
        sides.sort_by(|a, b| b.1.total_cmp(&a.1));
        let at = sides.into_iter().find(|&p| fx.over_boards(p)).unwrap_or(sides[0]);
        (at, way)
    }
}

/// When the dice leave the Flute, and when they lie still.
const ROLLS: (f64, f64) = (-2.9, -1.1);

/// Two dice roll over the boards, as in any board game.
fn dice_roll(fx: &mut Fx, s: &Scene, p: &Played, lies: &Lies, b: f64) {
    if !(ROLLS.0..0.5).contains(&b) {
        return;
    }
    let from = s.foot_at(p.who, s.t - (b - ROLLS.0) * s.beat);
    // beside where the snake is going to lie, if there is floor
    let mid = along(lies.head, lies.tail, 0.5);
    let beside = [(mid.0, mid.1 + 92.0), (mid.0, mid.1 - 92.0), along(from, mid, 0.5)];
    let to = beside
        .into_iter()
        .find(|&q| s.geo.holds(q))
        .unwrap_or((from.0, from.1 + 20.0));
    let u = seg(b, ROLLS.0, ROLLS.1);
    // three hops, each lower than the one before; off they jump when the snake comes down
    let hops = [(0.0, 0.45, 95.0), (0.45, 0.78, 42.0), (0.78, 1.0, 14.0)];
    let high: f64 = hops.iter().map(|&(a, z, h)| h * bump(seg(u, a, z))).sum();
    let away = seg(b, 0.0, 0.5);
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let at = along(from, (to.0 + 30.0 * side, to.1 + 11.0 * side), eo(u));
        let h = 23.0 + high * (1.0 - 0.12 * side) + 70.0 * (1.0 - u) * (1.0 - u) + 260.0 * away;
        let still = u >= 1.0 - 0.06 * i as f64;
        let face = if still {
            [6, 5][i]
        } else {
            1 + (b * 9.0 + 100.0 + 2.0 * i as f64) as u32 % 6
        };
        let roll = (1.0 - u) * (5.0 + side) + 0.16 * side + 9.0 * away;
        die(fx, up(at, h), roll, face, 1.25 - 0.9 * away);
    }
}

/// A white die with `face` spots at `at`.
fn die(fx: &mut Fx, at: P3, roll: f64, face: u32, size: f64) {
    const W: f64 = 16.0;
    let mut t = Tool::sized(Place::facing(at, roll), size);
    t.slab(&[(-W, W), (-W + 7.0, W + 8.0), (W + 7.0, W + 8.0), (W, W)], WHITE)
        .slab(
            &[(W, W), (W + 7.0, W + 8.0), (W + 7.0, -W + 8.0), (W, -W)],
            [176.0, 178.0, 206.0],
        )
        .slab(&[(-W, -W), (-W, W), (W, W), (W, -W)], [238.0, 238.0, 248.0]);
    const FAR: f64 = 8.6;
    let spots: &[(f64, f64)] = match face {
        1 => &[(0.0, 0.0)],
        2 => &[(-FAR, FAR), (FAR, -FAR)],
        3 => &[(-FAR, FAR), (0.0, 0.0), (FAR, -FAR)],
        4 => &[(-FAR, FAR), (FAR, FAR), (-FAR, -FAR), (FAR, -FAR)],
        5 => &[(-FAR, FAR), (FAR, FAR), (0.0, 0.0), (-FAR, -FAR), (FAR, -FAR)],
        _ => &[
            (-FAR, FAR),
            (FAR, FAR),
            (-FAR, 0.0),
            (FAR, 0.0),
            (-FAR, -FAR),
            (FAR, -FAR),
        ],
    };
    for &q in spots {
        t.dot(q, 3.4, [34.0, 28.0, 52.0]);
    }
    fx.tool(t);
}

/// It comes down out of the sky, tail first.
fn snake_falls(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(lies) = p.told("snake").and_then(|t| Lies::of(s, &t.sq)) else {
        return;
    };
    dice_roll(fx, s, p, &lies, b);
    // its shadow comes first, from the tail on
    if (-1.6..0.0).contains(&b) {
        let near = seg(b, -1.6, 0.0);
        for i in 0..=24 {
            let u = f64::from(i) / 24.0;
            let k = seg(near, 0.5 * (1.0 - u), 0.5 * (1.0 - u) + 0.5);
            fx.floor()
                .disc(lies.spot(u), 10.0 + 12.0 * k, [8.0, 6.0, 20.0], 0.26 * k);
        }
    }
    if !(-1.3..0.0).contains(&b) {
        return;
    }
    let height =
        |u: f64| 520.0 * (1.0 - ei(seg(b, -1.3 - 0.3 * u, 0.0 - 0.25 * u))) + 24.0 * wave(1.5 * u + 2.0 * b) * -b;
    snake(fx, s, &lies, 0.0, height, b);
}

fn snake_and_ladder(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(lies) = Lies::of(s, &it.came.sq) else { return };
    let out = b - it.goes;
    let age = b * s.beat;
    // it has landed, all along
    for i in 0..6u32 {
        let u = f64::from(i) / 5.0;
        let at = lies.spot(u);
        fx.dust(at, 44.0, seg(b, 0.0, 1.0), u64::from(it.id * 7 + i));
        fx.shock(at, 70.0, seg(age, 0.0, 0.35), STEEL);
    }
    // it slithers off over its head at the end, and the ladder is pulled up
    let gone = seg(out, 0.0, 1.9);
    let long = dist(lies.head, lies.tail);
    let shift = gone * gone * (long + 620.0) / long;
    snake(fx, s, &lies, shift, |_| 0.0, b);
    let (at, way) = lies.beside(fx);
    let drops = if b < 0.95 {
        330.0 * (1.0 - ei(seg(b, 0.35, 0.95)))
    } else {
        16.0 * hop(b, 0.95, 1.25)
    };
    let h = drops + 420.0 * ei(seg(out, 0.1, 0.9));
    if b > 0.35 && out < 0.9 {
        ladder(fx, up(at, 6.0 + h), way, long - 50.0);
    }
    fx.dust(at, 60.0, seg(b, 0.95, 1.7), u64::from(it.id) * 3);
    // where somebody has slid off
    for slide in it.all("slides") {
        let Some(&who) = slide.who.first() else { continue };
        let u = b - slide.b;
        if (0.0..SLIDES).contains(&u) {
            let (now, was) = (s.foot(who), s.foot_at(who, s.t - 0.04));
            fx.streaks(up(now, MID + 16.0), angle(was, now), 90.0, 26.0, WHITE, 0.9 * bump(u));
        }
        let end = s.at(slide.sq[1]);
        fx.blow(
            up(end, 20.0),
            None,
            STEEL,
            0.7,
            (u - SLIDES) * s.beat,
            u64::from(it.id) + slide.b as u64,
        );
    }
}

/// Whoever slides goes round every bend of it, on its back.
fn sliding(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(slide) = it
        .all("slides")
        .rfind(|t| t.who.first() == Some(&who) && b >= t.b && b < t.b + SLIDES + 0.1)
    else {
        return Body::SAME;
    };
    let Some(lies) = Lies::of(s, &slide.sq) else {
        return Body::SAME;
    };
    let long = dist(lies.head, lies.tail).max(1.0);
    let u = (dist(lies.head, s.foot(who)) / long).clamp(0.0, 1.0);
    let side = angle(lies.head, lies.tail) + dmath::PI / 2.0;
    let on = seg(b, slide.b, slide.b + 0.12) * (1.0 - seg(u, 0.9, 1.0));
    let (x, y) = polar((0.0, 0.0), side, lies.bend(u));
    let away = if lies.tail.0 >= lies.head.0 { 1.0 } else { -1.0 };
    Body {
        by: (x, y, 1.7 * THICK * on),
        roll: away * (360.0 * u * (long / 260.0).round().max(1.0)),
        ..Body::SAME
    }
}

/// The big snake along `lies`, gone on by `shift` of its length over its head, and `lifted` off the floor.
fn snake(fx: &mut Fx, s: &Scene, lies: &Lies, shift: f64, lifted: impl Fn(f64) -> f64, b: f64) {
    const N: usize = 30;
    let long = dist(lies.head, lies.tail).max(1.0);
    // past the edge of the stage it goes down the side of it
    let spot = |u: f64| -> Option<P3> {
        let v = u - shift;
        let p = lies.spot(v);
        let off = s.geo.off(p).max(0.0);
        (off < 90.0).then(|| up(p, THICK + lifted(u) - 1.3 * off))
    };
    let thick = |u: f64| THICK * (0.24 + 0.86 * bump(0.12 + 0.74 * (1.0 - u))) * (0.9 + 0.06 * wave(2.0 * u - b));
    let pts: Vec<(P3, f64)> = (0..=N)
        .map(|i| i as f64 / N as f64)
        .filter_map(|u| Some((spot(u)?, thick(u))))
        .collect();
    if pts.len() > 1 {
        fx.pipe(&pts, STEEL, 0.0);
    }
    // gold spots down its back
    let many = (long / 44.0).round() as u32;
    for i in 1..many {
        let u = f64::from(i) / f64::from(many);
        let (Some(p), r) = (spot(u), thick(u)) else { continue };
        let ang = angle(lies.spot(u - shift - 0.02), lies.spot(u - shift + 0.02));
        let mut spots = Tool::new(Place::level(up((p.0, p.1 - 2.0), p.2 + 0.72 * r), ang));
        spots
            .oval((0.0, 0.0), 0.62 * r, 0.42 * r, DEEP)
            .flat()
            .oval((0.0, 0.0), 0.46 * r, 0.29 * r, GOLD)
            .flat();
        fx.tool(spots);
    }
    let Some(head) = spot(0.0) else { return };
    // its head, flat and wide, two eyes, a tongue
    let way = angle(lies.spot(0.06 - shift), lies.spot(-shift));
    let mut t = Tool::new(Place::level(up((head.0, head.1), head.2 + 8.0), way));
    let flick = 0.5 + 0.5 * wave(1.5 * b);
    let tip = 40.0 + 16.0 * flick;
    t.rod((30.0, 0.0), (tip, 0.0), 2.4, TONGUE)
        .rod((tip, 0.0), (tip + 9.0, 6.0), 1.8, TONGUE)
        .rod((tip, 0.0), (tip + 9.0, -6.0), 1.8, TONGUE)
        .slab(
            &[
                (-24.0, -14.0),
                (-8.0, -27.0),
                (14.0, -23.0),
                (34.0, -10.0),
                (38.0, 0.0),
                (34.0, 10.0),
                (14.0, 23.0),
                (-8.0, 27.0),
                (-24.0, 14.0),
            ],
            mix(STEEL, WHITE, 0.14),
        )
        .slab(
            &[(-14.0, -9.0), (10.0, -7.0), (20.0, 0.0), (10.0, 7.0), (-14.0, 9.0)],
            GOLD,
        );
    for y in [-15.0, 15.0] {
        t.dot((10.0, y), 6.4, [255.0, 246.0, 210.0])
            .dot((13.0, y), 3.2, [20.0, 16.0, 30.0]);
    }
    fx.tool(t);
}

/// A yellow wooden ladder lying at `at` along `way`, `long`.
fn ladder(fx: &mut Fx, at: P3, way: f64, long: f64) {
    const PAINT: V3 = [250.0, 206.0, 66.0];
    let l = 0.5 * long;
    let mut t = Tool::new(Place::level(at, way));
    let rungs = (long / 32.0).round().max(2.0) as u32;
    for i in 0..rungs {
        let x = -l + long * (f64::from(i) + 0.5) / f64::from(rungs);
        t.rod((x, -17.0), (x, 17.0), 4.0, mix(PAINT, WOOD, 0.35));
    }
    for y in [-18.0, 18.0] {
        t.rod((-l, y), (l, y), 5.4, PAINT);
    }
    fx.tool(t);
}

// ---- PICCOLO

fn piccolo(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(way) = p.told("snake") else { return };
    let (Some(&foe), Some(&nips)) = (way.who.first(), way.sq.last()) else {
        return;
    };
    // (it puts the basket down where it stands, and goes its own way)
    let (from, to) = (s.at(p.from), s.at(nips));
    let ang = angle(from, to);
    // the smallest basket there ever was, at its foot
    let there_now = there(b, -3.7, 0.9, 0.3);
    let door = polar(from, ang, 52.0);
    basket(fx, up(door, 0.0), 0.42 * there_now, 0.0, seg(b, -3.2, -2.7), 1.0);
    // and out of it a shoelace of a snake
    let stop = polar(to, ang, -MID - 2.0);
    let long = dist(door, stop).max(1.0);
    let u = 0.85 * seg(b, -3.0, -0.35) + 0.15 * ei(seg(b, -0.35, 0.0));
    let gone = seg(b, 0.05, 0.5);
    let body = (118.0 / long).min(0.9);
    if b > -3.0 && gone < 1.0 {
        let side = ang + dmath::PI / 2.0;
        let spot = |v: f64| -> (f64, f64) {
            let far = v * long;
            let bend = 13.0 * wave(far / 74.0) * (far / 40.0).clamp(0.0, 1.0) * ((long - far) / 30.0).clamp(0.0, 1.0);
            polar(along(door, stop, v), side, bend)
        };
        // the way it came glows a while
        let trail: Vec<(f64, f64)> = (0..=26).map(|i| spot(u * f64::from(i) / 26.0)).collect();
        for w in trail.windows(2) {
            fx.light().line(w[0], w[1], 6.0, MINT, 0.30 * (1.0 - gone));
        }
        let tail = (u - body * (1.0 - gone)).max(0.0);
        let bite = 46.0 * ei(seg(b, -0.35, 0.0)) * (1.0 - gone);
        let pts: Vec<(P3, f64)> = (0..=18)
            .map(|i| {
                let k = f64::from(i) / 18.0;
                (up(spot(lerp(tail, u, k)), 7.0 + bite * k * k), 2.6 + 3.2 * k)
            })
            .collect();
        fx.pipe(&pts, MINT, 0.35);
        if let Some(&(head, _)) = pts.last() {
            let mut face = Tool::new(Place::along(behind(head, -5.0), ang));
            face.oval((2.0, 0.0), 11.0, 7.5, mix(MINT, WHITE, 0.3))
                .dot((4.0, 3.4), 2.2, [20.0, 40.0, 40.0])
                .rod((12.0, -1.0), (19.0, -2.0), 1.2, TONGUE);
            fx.tool(face);
            fx.glow(head, 34.0, MINT, 0.55);
            fx.lit(up((head.0, head.1), 40.0), MINT, 0.8, 70.0);
        }
    }
    if b >= 0.0 {
        let (at, way) = s.side(foe, from);
        let at = up((at.0, at.1), 34.0);
        let age = b * s.beat;
        fx.star(at, 30.0, MINT, age, u64::from(p.sn));
        fx.sparks(at, MINT, 14, age, u64::from(p.sn));
        fx.embers(at, way + dmath::PI, age, 0.5, 8, 230.0, MINT, u64::from(p.sn));
        fx.flash(at, VENOM, 1.7, 110.0, age);
        fx.shock(to, 100.0, seg(b, 0.15, 1.0), VENOM);
    }
}

/// Green from the bottom up, and swollen.
fn poisoned(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    let k = seg(b, 0.05, 0.9) * (1.0 - seg(b, it.goes, it.goes + 0.9));
    let gulp = it
        .all("hurts")
        .map(|t| hop(b, t.b, t.b + 0.7))
        .fold(hop(b, 0.5, 1.4), f64::max);
    let ill = 0.05 * wave(0.5 * b) * k;
    Body {
        tint: dyed(s.color(who), VENOM, 0.85 * k),
        squash: (1.0 + 0.13 * gulp + ill, 1.0 + 0.10 * gulp - ill),
        roll: 5.0 * k * wave(0.25 * b),
        ..Body::SAME
    }
}

fn poison(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let out = b - it.goes;
    let drinks = it.all("drinks").next();
    if let Some(&foe) = it.came.who.first()
        && s.there(foe)
    {
        // it bubbles, more when it hurts
        let k = seg(b, 0.1, 0.8) * (1.0 - seg(out, 0.0, 0.7));
        let (foot, (x, y, h)) = (s.foot(foe), s.mid(foe));
        for i in 0..6u32 {
            let d = |n: u64| dice(it.id, 10 * u64::from(i) + n);
            let u = (0.7 * b + f64::from(i) / 6.0).rem_euclid(1.0);
            let ang = dmath::TAU * (f64::from(i) / 6.0 + 0.3 * d(1));
            let at = polar(foot, ang, 34.0 + 12.0 * u);
            let r = (4.0 + 4.5 * d(2)) * bump(0.1 + 0.85 * u) * k;
            if r > 1.0 {
                bubble(fx, up(at, 20.0 + 96.0 * u), r);
            }
        }
        fx.lit((x, y + 30.0, h + 30.0), VENOM, 0.8 * k, 80.0);
        for t in it.all("hurts") {
            let age = (b - t.b) * s.beat;
            let at = (x, y + 16.0, h + 10.0);
            fx.star(at, 46.0, VENOM, age, u64::from(it.id));
            fx.splash(at, age, 0.8, 12, 260.0, VENOM, u64::from(it.id) + t.b as u64);
            fx.flash(at, VENOM, 1.6, 100.0, age);
            cloud(
                fx,
                at,
                60.0,
                7,
                mix(VENOM, WHITE, 0.25),
                seg(b, t.b, t.b + 1.1),
                it.id + t.b as u32,
            );
        }
    }
    let Some(&q) = it.came.sq.first() else { return };
    let at = s.at(q);
    // the bottle drops far away and glows; whoever gets there drinks it
    let size = (headroom(s, up(at, 0.0)) * std::f64::consts::FRAC_1_SQRT_2 / 78.0).clamp(0.88, 1.15);
    // (it stands a step aside, to the stage's middle, for whoever stands right before it)
    let spot = (at.0, at.1 + 100.0);
    let hidden = s.nearest(spot, 90.0, |_| false).map_or(0.0, |f| {
        let near = 1.0 - dist(s.foot(f), spot) / 90.0;
        eo((2.0 * near).min(1.0))
    });
    let inner = if at.0 > 0.5 * (s.geo.x0 + s.geo.x1()) {
        -1.0
    } else {
        1.0
    };
    let stands = (at.0 + 50.0 * hidden * inner, at.1);
    let falls = seg(b, 0.6, 1.3);
    if b < 0.6 {
        return;
    }
    fx.dust(stands, 46.0, seg(b, 1.3, 2.1), u64::from(it.id));
    let drinker = drinks.and_then(|t| t.who.first().copied()).filter(|_| out > 0.0);
    let pulse = 0.75 + 0.25 * wave(b);
    let left = 1.0 - seg(out, 0.6, 0.9);
    if left <= 0.0 {
        return;
    }
    if out <= 0.0 {
        fx.pool(at, 74.0, VENOM, 0.85 * falls * pulse);
        fx.lit(up(at, 60.0), VENOM, 1.1 * falls * pulse, 90.0);
    }
    let h = if b < 1.3 {
        380.0 * (1.0 - ei(falls))
    } else {
        14.0 * hop(b, 1.3, 1.65) + 5.0 * wave(0.5 * b).max(0.0)
    };
    let (foot, roll) = match drinker {
        // up over its head, and down it goes
        Some(who) => {
            let (x, y, top) = s.top(who);
            let u = eo(seg(out, 0.0, 0.3));
            (between(up(stands, h), (x + 40.0, y, top + 20.0), u), -2.1 * u)
        }
        None => (up(stands, h), 0.0),
    };
    let shut = drinker.is_none() || out < 0.08;
    if !shut {
        // glug, glug, glug out of its neck into the glass
        let far = 62.0 * size * left;
        let (x, y) = (
            far * dmath::sin(roll),
            far * dmath::cos(roll) * std::f64::consts::FRAC_1_SQRT_2,
        );
        let mouth = behind(moved(foot, (x, -y, y)), -4.0);
        for i in 0..3 {
            let k = seg(out, 0.18 + 0.12 * f64::from(i), 0.42 + 0.12 * f64::from(i));
            if k > 0.0 && k < 1.0 {
                let fall = 0.707 * (4.0 + 34.0 * k * k);
                let mut t = Tool::sized(
                    Place::facing(moved(mouth, (-3.0, fall, -fall)), 0.0),
                    bump(0.25 + 0.6 * k),
                );
                t.slab(&[(-6.0, 1.0), (0.0, 14.0), (6.0, 1.0)], BREW)
                    .dot((0.0, 0.0), 6.5, BREW);
                fx.tool(t);
            }
        }
    }
    bottle(fx, foot, size * left, roll, shut);
}

/// A bubble of the poison.
fn bubble(fx: &mut Fx, at: P3, r: f64) {
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.dot((0.0, 0.0), r, mix(VENOM, WHITE, 0.15))
        .dot((-0.3 * r, 0.35 * r), 0.34 * r, WHITE)
        .hot();
    fx.tool(t);
}

/// What is in the bottle.
const BREW: V3 = [132.0, 236.0, 150.0];

/// The antidote: a fat green bottle with a red cross on its white label, and with its cork if it is `shut`.
fn bottle(fx: &mut Fx, at: P3, size: f64, roll: f64, shut: bool) {
    if size < 0.05 {
        return;
    }
    const GLASS: V3 = [48.0, 184.0, 92.0];
    const DEEP: V3 = [22.0, 118.0, 70.0];
    const RED: V3 = [228.0, 40.0, 54.0];
    let mut t = Tool::sized(Place::facing(at, roll), size);
    if shut {
        t.slab(
            &[(-7.0, 60.0), (-8.5, 76.0), (8.5, 76.0), (7.0, 60.0)],
            [206.0, 150.0, 92.0],
        );
    }
    t.slab(&[(-13.0, 38.0), (-9.0, 60.0), (9.0, 60.0), (13.0, 38.0)], GLASS)
        .slab(&[(2.0, 40.0), (2.0, 60.0), (9.0, 60.0), (12.0, 40.0)], DEEP)
        .flat()
        .rod((-10.0, 60.5), (10.0, 60.5), 3.6, BREW)
        .oval((0.0, 24.0), 28.0, 25.0, GLASS);
    // its dark side
    let round = |r: f64, a: f64| (r * 28.0 * dmath::cos(a), 24.0 + r * 25.0 * dmath::sin(a));
    let mut side: Vec<(f64, f64)> = (0..=8).map(|i| round(0.98, -1.9 + 2.6 * f64::from(i) / 8.0)).collect();
    side.push((10.0, 24.0));
    t.slab(&side, DEEP)
        .flat()
        .slab(
            &[
                (-20.0, 9.0),
                (-22.0, 23.0),
                (-20.0, 37.0),
                (20.0, 37.0),
                (22.0, 23.0),
                (20.0, 9.0),
            ],
            [255.0, 253.0, 244.0],
        )
        .flat()
        .rod((-9.0, 23.0), (9.0, 23.0), 3.8, RED)
        .flat()
        .rod((0.0, 14.0), (0.0, 32.0), 3.8, RED)
        .flat()
        .taper(&[(-14.0, 42.0), (-7.5, 47.0), (-6.0, 56.0)], 2.6, 1.8, WHITE)
        .hot();
    fx.tool(t);
}
