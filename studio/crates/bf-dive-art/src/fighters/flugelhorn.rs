//! Flugelhorn, the moth: big soft pale green wings behind its ball, a lamp it can't leave alone, a floor of wool, a puff of air
//! that grows up on its way, and a string of fairy lights.

use bf_picture::dive::air::Panes;

use super::prelude::*;

pub static ART: Art = Art {
    play,
    stay,
    body,
    held: |_, _, _, _| Body::SAME,
};

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => lamp(fx, s, p, b),
        Slot::Lv2 => loose_thread(fx, s, p, b),
        Slot::Lv3 => butterfly_effect(fx, s, p, b),
        Slot::Low => fairy_lights(fx, s, p, b),
    }
    let wings = Wings::of(s, p, b);
    moth(fx, s, p.who, &wings, there(b, -4.0, 4.0, 0.12));
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if it.came.name == "gap" {
        gap(fx, s, it, b);
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => round_the_lamp(s, p, b, who),
        Slot::Lv2 => on_the_wool(s, p, b, who),
        Slot::Lv3 => in_the_storm(p, b, who),
        Slot::Low => on_the_string(p, b, who),
    }
}

const GREEN: V3 = [172.0, 238.0, 184.0];
const CREAM: V3 = [250.0, 244.0, 208.0];
const PINK: V3 = [255.0, 120.0, 166.0];
const WARM: V3 = [255.0, 208.0, 92.0];
const WINE: V3 = [158.0, 24.0, 62.0];
const WOOL: V3 = [236.0, 62.0, 88.0];

/// Which way something falls over on the screen that goes toward `way` over the floor: 1 to the right, -1 to the left.
fn leans(way: f64) -> f64 {
    if dmath::cos(way) < -0.05 { -1.0 } else { 1.0 }
}

/// How the moth holds its wings.
struct Wings {
    /// How far they are open, 0 folded to 1 spread.
    open: f64,
    /// Where they are in their beat, 1 up to -1 down.
    flap: f64,
    /// Whether it turns its back on us, so that they are before it.
    back: bool,
    /// How far they are round something that it holds before it.
    hug: f64,
    /// How far it leans, degrees.
    roll: f64,
}

impl Wings {
    fn of(s: &Scene, p: &Played, b: f64) -> Wings {
        let calm = 0.3 * wave(0.5 * b);
        let fast = |a: f64, z: f64| lerp(calm, wave(4.0 * b), there(b, a, z, 0.1));
        let mut w = Wings {
            open: 1.0,
            flap: calm,
            back: false,
            hug: 0.0,
            roll: body(s, p, b, p.who).roll,
        };
        match p.slot {
            Slot::Ability => w.flap = fast(-1.6, 0.7),
            Slot::Lv2 => w.flap = fast(-1.4, 0.7),
            Slot::Lv3 => {
                // one single flap, and then it wasn't there
                w.flap = lerp(calm, 0.9, seg(b, -3.4, -3.0)) - 2.0 * bump(seg(b, FLAP - 0.4, FLAP + 0.4));
                w.back = (AWAY.0..AWAY.1).contains(&b);
                w.open = 1.0 - 0.16 * there(b, AWAY.0 - 0.2, AWAY.1 + 0.2, 0.2);
            }
            Slot::Low => {
                w.flap = fast(-0.5, 0.3);
                w.hug = there(b, 0.35, 3.8, 0.3);
                w.open = 1.0 - 0.3 * w.hug;
            }
        }
        w
    }
}

/// The moth is its ball: wings on its back, feelers on top, `k` of their size.
fn moth(fx: &mut Fx, s: &Scene, who: usize, w: &Wings, k: f64) {
    if k < 0.04 || !s.there(who) {
        return;
    }
    let Some(((x, y, h), r)) = s.ball(who) else { return };
    let (size, a) = (k * r / MID, w.roll * dmath::PI / 180.0);
    // a wing that is level looks narrower than one that is up or down
    let wide = w.open * (0.74 + 0.26 * w.flap.abs());
    let place = |(x, y): (f64, f64)| {
        // (seen from behind the two of them meet in the middle)
        let x = if w.back { (x - 11.0) * 0.92 } else { x };
        (wide * x, y + 0.30 * w.flap * x)
    };
    let wing = |t: &mut Tool, pts: &[(f64, f64)], col: V3| {
        for side in [-1.0, 1.0] {
            let pts: Vec<(f64, f64)> = pts.iter().map(|&p| (side * place(p).0, place(p).1)).collect();
            t.slab(&pts, col);
        }
    };
    let spot = |t: &mut Tool, p: (f64, f64), r: f64| {
        for side in [-1.0, 1.0] {
            let c = (side * place(p).0, place(p).1);
            t.oval(c, wide * r, r, PINK).oval(c, 0.5 * wide * r, 0.5 * r, CREAM);
        }
    };
    let at = |d: f64| Place::facing(moved((x, y, h), (0.0, d, d)), a);
    let front = if w.back { -1.0 } else { 1.0 };
    let mut low = Tool::sized(at(-34.0 * front), size);
    wing(
        &mut low,
        &[
            (12.0, -4.0),
            (48.0, -2.0),
            (80.0, -16.0),
            (80.0, -42.0),
            (64.0, -58.0),
            (68.0, -82.0),
            (56.0, -90.0),
            (44.0, -66.0),
            (24.0, -50.0),
            (10.0, -28.0),
        ],
        mix(GREEN, [110.0, 190.0, 150.0], 0.45),
    );
    spot(&mut low, (56.0, -32.0), 9.0);
    let mut high = Tool::sized(at(-26.0 * front), size);
    wing(
        &mut high,
        &[
            (14.0, 4.0),
            (38.0, 40.0),
            (76.0, 68.0),
            (110.0, 66.0),
            (108.0, 36.0),
            (84.0, 4.0),
            (48.0, -12.0),
            (12.0, -12.0),
        ],
        GREEN,
    );
    wing(
        &mut high,
        &[
            (14.0, 4.0),
            (38.0, 40.0),
            (76.0, 68.0),
            (110.0, 66.0),
            (109.0, 56.0),
            (78.0, 57.0),
            (44.0, 32.0),
            (20.0, 0.0),
        ],
        CREAM,
    );
    spot(&mut high, (78.0, 34.0), 11.5);
    if w.back {
        // its furry back between them
        high.taper(&[(0.0, 20.0), (0.0, -34.0)], 11.0, 6.0, CREAM);
    }
    fx.tool(low);
    fx.tool(high);
    feelers(
        fx,
        at(if w.back { -14.0 } else { 14.0 }),
        size,
        4.0 * wave(0.5 * w.flap),
    );
}

/// Two soft feathery feelers, on both sides of its bar.
fn feelers(fx: &mut Fx, place: Place, size: f64, nods: f64) {
    let mut t = Tool::sized(place, size);
    for side in [-1.0, 1.0] {
        const N: usize = 10;
        let rib = |u: f64| (side * (13.0 + 47.0 * u), 33.0 + 58.0 * dmath::pow(u, 1.4) + nods * u);
        let edge = |i: usize, k: f64| {
            let u = i as f64 / N as f64;
            let w = (2.0 + 11.0 * bump(dmath::pow(u, 1.3))) * if i.is_multiple_of(2) { 1.0 } else { 0.66 };
            let (x, y) = rib(u);
            (x + side * 0.72 * k * w, y - 0.70 * k * w)
        };
        let leaf: Vec<(f64, f64)> = (0..=N)
            .map(|i| edge(i, 1.0))
            .chain((0..=N).rev().map(|i| edge(i, -1.0)))
            .collect();
        t.slab(&leaf, [255.0, 214.0, 142.0])
            .taper(&[rib(0.0), rib(0.5), rib(0.94)], 2.8, 1.6, [176.0, 116.0, 74.0]);
    }
    fx.tool(t);
}

/// Its wings close round what it holds before it: `k` of the way.
fn wings_round(fx: &mut Fx, at: P3, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.0));
    for side in [-1.0, 1.0] {
        let p = |x: f64, y: f64| (side * (x + 26.0 * (1.0 - k)), y);
        t.slab(
            &[
                p(56.0, 16.0),
                p(42.0, 30.0),
                p(26.0, 25.0),
                p(16.0, 6.0),
                p(12.0, -12.0),
                p(20.0, -30.0),
                p(44.0, -34.0),
                p(58.0, -10.0),
            ],
            GREEN,
        )
        .slab(
            &[
                p(26.0, 25.0),
                p(16.0, 6.0),
                p(12.0, -12.0),
                p(20.0, -30.0),
                p(22.0, -14.0),
                p(24.0, 4.0),
                p(32.0, 20.0),
            ],
            CREAM,
        )
        .oval(p(41.0, -2.0), 7.0, 8.0, PINK)
        .oval(p(41.0, -2.0), 3.5, 4.0, CREAM);
    }
    fx.tool(t);
}

/// Flat pieces in the air, sorted among the balls as if they were at `at`.
fn pane(fx: &mut Fx, at: P3, panes: Vec<(Vec<P3>, V3, f64)>) {
    let edge = Vec::new();
    fx.panes(
        at,
        Panes {
            edge,
            panes,
            glint: 0.0,
        },
    );
}

// ---- Lamp

/// When the shade is on its head, when the light clicks on, when the moth is there, and when it bumps into it twice.
const SHADE: f64 = -2.0;
const CLICK: f64 = -1.5;
const THERE: f64 = -1.0;
const TOKS: [f64; 2] = [-0.5, -0.25];

/// Where the moth is over the floor from [`THERE`] on, how high, and on which side of the lamp.
fn flutters(s: &Scene, t: &Told, b: f64) -> Option<((f64, f64), f64, f64)> {
    let (on, to) = (s.at(*t.sq.get(1)?), s.at(*t.sq.get(2)?));
    let (a0, far) = (angle(on, to), dist(on, to));
    let whirl = seg(b, THERE, TOKS[0]);
    let r = if b < TOKS[0] {
        lerp(
            lerp(far, 92.0, seg(b, THERE, THERE + 0.12)),
            80.0,
            seg(b, TOKS[0] - 0.08, TOKS[0]),
        )
    } else if b < TOKS[1] {
        80.0 + 44.0 * bump(seg(b, TOKS[0], TOKS[1]))
    } else if b < 0.0 {
        let u = seg(b, TOKS[1], 0.0);
        lerp(80.0, 62.0, u) + 84.0 * bump(u)
    } else {
        lerp(62.0, far, eo(seg(b, 0.0, 0.55)))
    };
    let high = 26.0 * there(b, THERE - 0.1, 0.0, 0.1) + 52.0 * bump(seg(b, 0.0, 0.55));
    Some((polar(on, a0 + dmath::TAU * whirl, r), high, a0 + dmath::TAU * whirl))
}

fn is_lit(b: f64) -> f64 {
    if !(CLICK..0.03).contains(&b) {
        return 0.0;
    }
    let dips: f64 = TOKS.iter().map(|&t| hop(b, t, t + 0.14)).sum();
    (1.0 - 0.7 * dips) * (0.94 + 0.06 * wave(3.0 * b))
}

fn round_the_lamp(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("lamp") else { return Body::SAME };
    let (Some(&on), Some(&to)) = (t.sq.get(1), t.sq.get(2)) else {
        return Body::SAME;
    };
    let way = angle(s.at(to), s.at(on));
    if who == p.who {
        if b < CLICK {
            // it has seen something
            let k = seg(b, SHADE, SHADE + 0.3);
            return Body {
                by: (0.0, 0.0, 9.0 * k * wave(2.0 * b).abs()),
                ..Body::SAME
            };
        }
        let Some((at, high, _)) = flutters(s, t, b).filter(|_| b >= THERE) else {
            return Body {
                roll: 14.0 * wave(2.0 * b),
                ..Body::SAME
            };
        };
        let home = s.at(to);
        let flat = 0.34 * hop(b, -0.02, 0.2)
            + 0.12 * (hop(b, TOKS[0] - 0.02, TOKS[0] + 0.12) + hop(b, TOKS[1] - 0.02, TOKS[1] + 0.12));
        let after_that = 1.0 - seg(b, 1.0, 1.9);
        return Body {
            by: (at.0 - home.0, at.1 - home.1, high),
            roll: if b < 0.0 {
                leans(way) * 26.0 * seg(b, TOKS[1], 0.0)
            } else {
                leans(way) * lerp(26.0, -360.0, eo(seg(b, 0.0, 0.6)))
                    + 9.0 * after_that * wave(1.2 * b) * seg(b, 0.6, 0.7)
            },
            squash: (1.0 - 0.6 * flat, 1.0 + 0.4 * flat),
            ..Body::SAME
        };
    }
    if t.who.first() == Some(&who) {
        let lit = is_lit(b);
        let dark = there(b, 0.03, 1.7, 0.25).min(seg(b, 0.03, 0.06)) * (1.0 - seg(b, 1.0, 1.7));
        let shade = 0.22 * hop(b, SHADE - 0.03, SHADE + 0.35);
        let k = 1.0 - 0.72 * dark;
        let knocked = 26.0 * hop(b, 0.0, 0.7);
        let off = polar((0.0, 0.0), way, knocked);
        let toks: f64 = TOKS.iter().map(|&t| hop(b, t, t + 0.2)).sum();
        return Body {
            by: (off.0, off.1, 0.0),
            roll: leans(way) * (9.0 * toks + 26.0 * hop(b, 0.0, 0.8)),
            squash: (1.0 + shade, 1.0 - shade),
            tint: [k, lerp(k, 0.94, lit * 0.5), k * (1.0 - 0.45 * lit)],
            glow: 0.32 * lit,
            ..Body::SAME
        };
    }
    // whoever stands beside it is bumped as the moth comes by
    let Some(hit) = p.blows.iter().find(|x| x.who == who && b >= x.b) else {
        return Body::SAME;
    };
    let away = angle(s.at(on), s.foot_at(who, p.one));
    let k = hop(b, hit.b, hit.b + 0.6);
    let off = polar((0.0, 0.0), away, 30.0 * k);
    Body {
        by: (off.0, off.1, 26.0 * k),
        roll: leans(away) * 34.0 * k,
        ..Body::SAME
    }
}

fn lamp(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("lamp") else { return };
    let Some((&foe, others)) = t.who.split_first() else {
        return;
    };
    if !(-3.2..2.4).contains(&b) {
        return;
    }
    let (x, y, h) = s.mid(foe);
    let foot = s.foot(foe);
    let seed = u64::from(p.sn);
    // the light
    let lit = is_lit(b);
    if lit > 0.0 {
        fx.pool(foot, 176.0, WARM, 1.25 * lit);
        fx.lit((x, y, h + 30.0), WARM, 1.8 * lit, 210.0);
        fx.glow((x, y, h), 150.0, WARM, 0.62 * lit);
        let edge = |k: f64, w: f64, up: f64| (x + k * w, y, up);
        pane(
            fx,
            (x, y - 30.0, h),
            vec![(
                vec![
                    edge(-1.0, 52.0, h + 24.0),
                    edge(1.0, 52.0, h + 24.0),
                    edge(1.0, 128.0, 0.0),
                    edge(-1.0, 128.0, 0.0),
                ],
                WARM,
                0.26 * lit,
            )],
        );
    }
    if b >= CLICK {
        fx.star((x + 40.0, y + 30.0, h + 6.0), 30.0, WARM, (b - CLICK) * s.beat, seed);
    }
    // its shade: down onto its head, and off again when the bulb has gone
    let falls = 1.0 - ei(seg(b, SHADE - 0.7, SHADE));
    let off = seg(b, 0.0, 1.0);
    let to = angle(s.at(t.sq[2]), s.at(t.sq[1]));
    let away = polar((0.0, 0.0), to, 120.0 * off);
    let at = (
        x + away.0,
        y + away.1 + 18.0,
        h + 18.0 + 330.0 * falls + 150.0 * bump(off),
    );
    let size = seg(b, SHADE - 0.72, SHADE - 0.6) * (1.0 - ei(seg(b, 0.85, 1.05)));
    if size > 0.05 {
        let flat = 0.2 * hop(b, SHADE - 0.02, SHADE + 0.3);
        let pull = 14.0 * there(b, CLICK - 0.14, CLICK + 0.16, 0.12);
        shade(
            fx,
            Place::facing(at, leans(to) * 5.6 * off + 0.05 * wave(b)),
            size,
            flat,
            pull,
            lit,
        );
    }
    // one fast ring of wings
    if let Some((_, _, a)) = flutters(s, t, b) {
        let gone = 1.0 - seg(b, TOKS[0], TOKS[0] + 0.3);
        if b > THERE && gone > 0.0 {
            let from = (a - 3.6).max(a - dmath::TAU * seg(b, THERE, TOKS[0]) - 0.2);
            fx.blade(up(foot, 52.0), 96.0, from, a, 62.0 * gone, GREEN, gone);
            fx.blade(up(foot, 74.0), 88.0, from, a - 0.3, 26.0 * gone, CREAM, gone);
        }
    }
    let side = angle(s.at(t.sq[1]), s.at(t.sq[2]));
    let glass = up(polar(foot, side, 44.0), 52.0);
    for (i, &tok) in TOKS.iter().enumerate() {
        fx.star(
            moved(glass, (0.0, 64.0, 70.0)),
            40.0,
            WHITE,
            (b - tok) * s.beat,
            seed + i as u64,
        );
    }
    for (i, &other) in others.iter().enumerate() {
        for hit in p.blows.iter().filter(|x| x.who == other && b >= x.b) {
            let (at, way) = s.side(other, foot);
            fx.blow(at, Some(way), GREEN, 0.8, (b - hit.b) * s.beat, seed + 7 + i as u64);
        }
    }
    if b >= 0.0 {
        let age = b * s.beat;
        fx.blow(glass, Some(side + dmath::PI), WARM, 1.5, age, seed + 3);
        fx.chips(
            (x, y, h + 10.0),
            None,
            age,
            0.8,
            16,
            380.0,
            [255.0, 240.0, 190.0],
            seed + 4,
        );
        fx.flash((x, y, h), WARM, 2.8, 230.0, age);
        for i in 0..4u32 {
            if let Some(u) = after(b, 0.2 + 0.28 * f64::from(i), 0.8) {
                let to = 14.0 * wave(0.4 * f64::from(i));
                fx.puff(
                    (x + to, y + 6.0, h + 40.0 + 70.0 * u),
                    12.0 + 16.0 * u,
                    SMOKE,
                    u,
                    seed + u64::from(i),
                );
            }
        }
        lights_round(fx, s, p.who, b);
    }
}

/// Little lights go round before the eyes of a moth that has found its lamp.
fn lights_round(fx: &mut Fx, s: &Scene, who: usize, b: f64) {
    let k = there(b, 0.5, 2.3, 0.25);
    if k <= 0.02 {
        return;
    }
    let (x, y, h) = s.top(who);
    for i in 0..4 {
        let u = 0.6 * b + 0.25 * f64::from(i);
        let at = (x + 54.0 * wave(u + 0.25), y + 28.0 * wave(u), h + 10.0);
        little_star(fx, at, 11.0 * k, 0.4 * wave(u), WARM);
    }
}

/// A lampshade of wine-red cloth with a gold fringe and a little chain, its foot a bit over the middle of a ball on `place`.
fn shade(fx: &mut Fx, place: Place, size: f64, flat: f64, pull: f64, lit: f64) {
    let mut t = Tool::sized(place, size);
    let (w, top) = (1.0 + flat, 66.0 - 20.0 * flat);
    let cloth = mix(WINE, [255.0, 120.0, 70.0], 0.55 * lit);
    // the chain hangs down at the side
    let end = -22.0 - pull;
    t.rod((44.0, 18.0), (44.0, end), 2.2, ROYAL)
        .dot((44.0, end - 4.0), 6.0, ROYAL);
    for i in 0..10 {
        let x = -45.0 + 10.0 * f64::from(i);
        t.rod((w * x, 16.0), (w * x, 6.0), 3.0, ROYAL);
    }
    t.slab(
        &[(-54.0 * w, 16.0), (-25.0 * w, top), (25.0 * w, top), (54.0 * w, 16.0)],
        cloth,
    )
    .slab(
        &[
            (-22.0 * w, 20.0),
            (-10.0 * w, top - 2.0),
            (4.0 * w, top - 2.0),
            (2.0 * w, 20.0),
        ],
        mix(cloth, WHITE, 0.24),
    )
    .slab(
        &[(-55.0 * w, 13.0), (-52.0 * w, 22.0), (52.0 * w, 22.0), (55.0 * w, 13.0)],
        ROYAL,
    )
    .slab(
        &[
            (-26.0 * w, top - 5.0),
            (-25.0 * w, top + 2.0),
            (25.0 * w, top + 2.0),
            (26.0 * w, top - 5.0),
        ],
        ROYAL,
    )
    .rod((0.0, top + 2.0), (0.0, top + 9.0), 5.0, ROYAL);
    fx.tool(t);
}

const ROYAL: V3 = [255.0, 200.0, 56.0];

// ---- LOOSE THREAD

/// The row of squares that are knitted, from the moth on.
struct Knitted {
    squares: Vec<Sq>,
    way: f64,
    /// Which of them the first enemy stands on.
    first: usize,
}

/// When it has the thread, and when it pulls.
const BITES: f64 = -1.5;
/// When whoever has fallen in climbs out, and how long that takes.
const CLIMBS: (f64, f64) = (0.48, 0.42);

impl Knitted {
    fn of(s: &Scene, me: (f64, f64), squares: &[Sq], first: f64) -> Option<Knitted> {
        let way = angle(me, s.at(*squares.first()?));
        Some(Knitted {
            squares: squares.to_vec(),
            way,
            first: first as usize,
        })
    }

    /// When square `i` is gone.
    fn goes(&self, i: usize) -> f64 {
        match i.checked_sub(self.first) {
            None => i as f64 / self.first as f64 - 1.0,
            Some(after) => 0.06 * after as f64,
        }
    }

    /// How many squares are gone at beat `b`, the one it is at just now in part.
    fn gone(&self, b: f64) -> f64 {
        let one = if self.first == 0 {
            0.5
        } else {
            (1.0 / self.first as f64).min(0.4)
        };
        let each = |i: usize| {
            let from = if i == 0 { self.goes(0) - one } else { self.goes(i - 1) };
            seg(b, from, self.goes(i))
        };
        (0..self.squares.len()).map(each).sum()
    }

    /// How far a square reaches along the row from its middle.
    fn half(&self) -> f64 {
        0.5 * Geo::SQ * (dmath::cos(self.way).abs() + dmath::sin(self.way).abs())
    }

    /// Where the wool is loose just now if `n` squares are gone: a point on the edge of what is left, going from side to side.
    fn end(&self, s: &Scene, n: f64) -> (f64, f64) {
        let i = (n.floor() as usize).min(self.squares.len() - 1);
        let part = n - i as f64;
        let c = polar(s.at(self.squares[i]), self.way, lerp(-1.0, 1.0, part) * self.half());
        polar(c, self.way + dmath::PI / 2.0, 34.0 * wave(2.0 * n))
    }

    /// The hole where `n` squares are gone, and the stitches of the others, `k` (0 to 1) of them to be seen from the front on.
    fn draw(&self, fx: &mut Fx, s: &Scene, n: f64, seen: &dyn Fn(usize) -> f64) {
        let whole = (n + 1e-6).floor() as usize;
        let quarter = dmath::PI / 2.0;
        let next_to = |w: &[Sq]| dist(s.at(w[0]), s.at(w[1])) < 1.2 * Geo::SQ;
        let straight =
            self.squares.windows(2).all(next_to) && (self.way / quarter - (self.way / quarter).round()).abs() < 0.02;
        if straight && n > 0.02 {
            // (one hole up to where the wool is loose, without a seam)
            let start = polar(s.at(self.squares[0]), self.way, -self.half());
            let end = polar(start, self.way, n * Geo::SQ);
            let side = |c: (f64, f64), k: f64| polar(c, self.way + quarter, 0.5 * k * Geo::SQ);
            let all = [side(start, -1.0), side(end, -1.0), side(end, 1.0), side(start, 1.0)];
            Hole::under(s, &Plate::cut(s, &all)).rim(WOOL).draw(fx);
        } else if whole > 0 {
            Hole::of(s, &self.squares[..whole.min(self.squares.len())])
                .rim(WOOL)
                .draw(fx);
        }
        for (i, &q) in self.squares.iter().enumerate().skip(whole) {
            let part = if i == whole { n - whole as f64 } else { 0.0 };
            let lim = lerp(-1.0, 1.0, part) * self.half();
            let c = s.at(q);
            if part > 0.02 && !straight {
                let gone = cut_square(c, self.way, lim, true);
                if gone.len() > 2 {
                    Hole::under(s, &Plate::cut(s, &gone)).rim(WOOL).draw(fx);
                }
            }
            let k = seen(i);
            if k > 0.0 {
                self.stitches(fx, c, lim, k);
            }
        }
    }

    /// One knitted square with its middle at `c`, from `lim` along the row on.
    fn stitches(&self, fx: &mut Fx, c: (f64, f64), lim: f64, k: f64) {
        let rest = cut_square(c, self.way, lim, false);
        if rest.len() < 3 {
            return;
        }
        fx.floor().poly(&rest, mix(WOOL, INK, 0.62), 0.96 * k);
        // rows of stitches, lying along the square's own sides
        let quarter = dmath::PI / 2.0;
        let lies = (self.way / quarter).round() * quarter;
        for row in 0..4 {
            for col in 0..3 {
                let (u, v) = (-37.5 + 25.0 * f64::from(row), -33.0 + 33.0 * f64::from(col));
                let mid = polar(polar(c, lies, u), lies + quarter, v);
                let far = (mid.0 - c.0) * dmath::cos(self.way) + (mid.1 - c.1) * dmath::sin(self.way);
                if far < lim + 8.0 {
                    continue;
                }
                for side in [-1.0, 1.0] {
                    let at = |x: f64, y: f64| polar(polar(mid, lies, x), lies + quarter, side * y);
                    let col = if side > 0.0 { WOOL } else { mix(WOOL, WHITE, 0.34) };
                    let leg = [
                        at(-10.0, 1.0),
                        at(-13.0, 4.0),
                        at(-1.0, 15.0),
                        at(8.0, 15.5),
                        at(12.0, 12.0),
                        at(4.0, 1.0),
                    ];
                    fx.floor().poly(&leg, col, k);
                }
            }
        }
    }
}

/// What is left of the square round `c` on one side of a line across `way`, `lim` from its middle: before it or behind it.
fn cut_square(c: (f64, f64), way: f64, lim: f64, before: bool) -> Vec<(f64, f64)> {
    let r = 0.5 * Geo::SQ;
    let all = [(-r, -r), (r, -r), (r, r), (-r, r)].map(|(x, y)| (c.0 + x, c.1 + y));
    let (dx, dy) = (dmath::cos(way), dmath::sin(way));
    let far = |p: (f64, f64)| ((p.0 - c.0) * dx + (p.1 - c.1) * dy - lim) * if before { -1.0 } else { 1.0 };
    let mut out = Vec::new();
    for i in 0..4 {
        let (p, q) = (all[i], all[(i + 1) % 4]);
        let (a, z) = (far(p), far(q));
        if a >= 0.0 {
            out.push(p);
        }
        if (a >= 0.0) != (z >= 0.0) {
            out.push(along(p, q, a / (a - z)));
        }
    }
    out
}

/// Where the ball of wool lies: behind the moth, or beside it where the stage ends.
fn wool_lies(s: &Scene, me: (f64, f64), way: f64) -> (f64, f64) {
    let around = [
        dmath::PI,
        0.75 * dmath::PI,
        -0.75 * dmath::PI,
        0.5 * dmath::PI,
        -0.5 * dmath::PI,
    ];
    let there = around
        .into_iter()
        .map(|a| polar(me, way + a, 74.0))
        .find(|&q| s.geo.holds(q));
    there.unwrap_or(polar(me, way + dmath::PI, 50.0))
}

/// The ball of wool at floor point `at`, with the wool of `n` squares on it.
fn ball_of_wool(fx: &mut Fx, at: (f64, f64), n: f64, k: f64) {
    let r = (8.0 + 15.0 * n.max(0.0).sqrt()) * k;
    if n < 0.05 || r < 4.0 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, 0.8 * r), 1.9 * n));
    let (dark, light) = (mix(WOOL, INK, 0.45), mix(WOOL, WHITE, 0.35));
    t.dot((0.0, 0.0), r, WOOL);
    for (i, col) in [light, dark, light, dark, light].into_iter().enumerate() {
        let v = -0.62 + 0.31 * i as f64;
        let w = (1.0 - v * v).sqrt() * 0.93;
        t.taper(
            &[(-w * r, v * r), (0.0, (v + 0.24) * r), (w * r, v * r)],
            0.07 * r,
            0.07 * r,
            col,
        );
    }
    t.taper(
        &[(-0.5 * r, 0.75 * r), (0.1 * r, 0.1 * r), (0.2 * r, -0.85 * r)],
        0.07 * r,
        0.07 * r,
        light,
    )
    .taper(
        &[(-0.8 * r, 0.4 * r), (-0.25 * r, -0.05 * r), (-0.2 * r, -0.9 * r)],
        0.07 * r,
        0.07 * r,
        dark,
    );
    fx.tool(t);
}

/// A crinkled thread of wool from `p` to `q`, hanging down by `sag`.
fn thread(fx: &mut Fx, p: P3, q: P3, sag: f64, crinkle: f64, b: f64) {
    const N: usize = 22;
    let side = angle((p.0, p.1), (q.0, q.1)) + dmath::PI / 2.0;
    let pts: Vec<(P3, f64)> = (0..=N)
        .map(|i| {
            let u = i as f64 / N as f64;
            let w = crinkle * wave(5.0 * u + 2.0 * b) * bump(u).sqrt();
            let off = polar((0.0, 0.0), side, w);
            let (x, y, h) = between(p, q, u);
            ((x + off.0, y + off.1, (h - sag * bump(u) + 0.6 * w).max(3.0)), 4.6)
        })
        .collect();
    fx.pipe(&pts, WOOL, 0.3);
}

/// A loop in a piece of wool, as in joined-up writing.
fn loop_of_wool(fx: &mut Fx, at: P3, r: f64, a: f64) {
    let page = Place::facing(at, 0.5 * wave(a));
    let pts: Vec<(P3, f64)> = (0..=13)
        .map(|i| {
            let u = f64::from(i) / 13.0;
            let (x, y) = polar((0.0, 0.0), 0.5 * dmath::PI + dmath::TAU * 1.12 * (u - 0.5), r);
            (page.point((x + 1.7 * r * (u - 0.5), y)), 5.0)
        })
        .collect();
    fx.pipe(&pts, WOOL, 0.3);
}

fn on_the_wool(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("thread") else { return Body::SAME };
    let Some((&me, row)) = t.sq.split_first() else {
        return Body::SAME;
    };
    let me = s.at(me);
    let Some(knit) = Knitted::of(s, me, row, t.n) else {
        return Body::SAME;
    };
    let way = knit.way;
    if who == p.who {
        let bites = there(b, BITES - 0.4, BITES + 0.12, 0.16);
        let pulls = eo(seg(b, BITES + 0.05, -1.05)) * (1.0 - seg(b, 0.0, 0.06));
        let jerks: f64 = (0..knit.squares.len())
            .map(|i| hop(b, knit.goes(i) - 0.02, knit.goes(i) + 0.14))
            .sum();
        // when the last of it gives way it tumbles backwards
        let u = seg(b, 0.0, 0.9);
        let tumbles = if b >= 0.0 { bump(u) } else { 0.0 };
        let off = 34.0 * bites - 34.0 * pulls - 9.0 * jerks.min(1.0) * pulls - 44.0 * tumbles;
        let off = polar((0.0, 0.0), way, off);
        return Body {
            by: (
                off.0,
                off.1,
                16.0 * pulls + 40.0 * tumbles + 4.0 * pulls * wave(3.0 * b),
            ),
            roll: leans(way) * (24.0 * bites - 24.0 * pulls - 360.0 * eo(u) * f64::from(u8::from(b >= 0.0))),
            squash: (1.0 + 0.12 * pulls, 1.0 - 0.10 * pulls),
            ..Body::SAME
        };
    }
    let Some(fall) = p.all("falls").find(|f| f.who.first() == Some(&who)) else {
        return Body::SAME;
    };
    if b < fall.n {
        // the floor under it gets thin
        let k = seg(b, fall.n - 0.3, fall.n);
        return Body {
            roll: 9.0 * k * wave(4.0 * b),
            by: (0.0, 0.0, -5.0 * k),
            ..Body::SAME
        };
    }
    let k = eo(seg(b, fall.n, fall.n + 0.12)) * (1.0 - seg(b, CLIMBS.0, CLIMBS.0 + 0.16));
    let flat = 0.24 * hop(b, CLIMBS.0 + CLIMBS.1 - 0.03, CLIMBS.0 + CLIMBS.1 + 0.3);
    if k > 0.0 {
        return hangs(5.0 * b, k);
    }
    Body {
        squash: (1.0 + flat, 1.0 - flat),
        ..Body::SAME
    }
}

fn loose_thread(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("thread") else { return };
    let Some((&me, row)) = t.sq.split_first() else { return };
    let me = s.at(me);
    let Some(knit) = Knitted::of(s, me, row, t.n) else {
        return;
    };
    let (way, seed) = (knit.way, u64::from(p.sn));
    if !(-3.2..2.2).contains(&b) {
        return;
    }
    let n = knit.gone(b);
    let near = polar(s.at(row[0]), way, -knit.half() + 6.0);
    if b < 0.0 {
        // square after square shows its stitches
        let seen = |i: usize| seg(b, -2.9 + 0.11 * i as f64, -2.55 + 0.11 * i as f64);
        knit.draw(fx, s, n, &seen);
        ball_of_wool(fx, wool_lies(s, me, way), n, 1.0);
    }
    let mouth = moved(s.mid(p.who), up(polar((0.0, 0.0), way, 34.0), -4.0));
    if b < BITES {
        // the loose end sticks out of the first one
        let k = spring(seg(b, -2.75, -2.35));
        if k > 0.05 {
            let pts: Vec<(P3, f64)> = (0..=9)
                .map(|i| {
                    let u = f64::from(i) / 9.0;
                    let a = 5.2 * u + 0.5 * wave(b);
                    let r = 25.0 * u;
                    let foot = polar(near, way, 26.0);
                    (
                        (
                            foot.0 + r * dmath::sin(a),
                            foot.1 + 5.0 * u,
                            k * (78.0 * u + 10.0 * wave(0.6 * u)),
                        ),
                        6.0,
                    )
                })
                .collect();
            fx.pipe(&pts, WOOL, 0.35);
        }
    } else if n < row.len() as f64 - 0.01 {
        let end = up(knit.end(s, n), 5.0);
        let tight = seg(b, BITES, -1.05);
        thread(fx, mouth, end, 26.0 * (1.0 - tight), 5.0 + 9.0 * (1.0 - tight), b);
    }
    if b >= BITES {
        fx.star(
            up(polar(near, way, 14.0), 44.0),
            26.0,
            WHITE,
            (b - BITES) * s.beat,
            seed,
        );
    }
    // loops of wool jump up where a square has just gone
    for (i, &q) in row.iter().enumerate() {
        let c = s.at(q);
        if let Some(u) = after(b, knit.goes(i) - 0.1, 0.62) {
            for j in 0..2u64 {
                let a = dmath::TAU * dice(p.sn, 9 * i as u64 + j);
                let at = polar(c, a, 16.0 + 26.0 * u);
                let r = 24.0 * (1.0 - ei(u)) + 3.0;
                loop_of_wool(fx, up(at, 16.0 + 96.0 * bump(0.75 * u)), r, a + 2.0 * u);
            }
        }
    }
    for fall in p.all("falls") {
        let (Some(&foe), Some(&from)) = (fall.who.first(), fall.sq.first()) else {
            continue;
        };
        let u = b - fall.n;
        if u < 0.0 || !s.there(foe) {
            continue;
        }
        let from = s.at(from);
        fx.blow(
            up((from.0, from.1 + 20.0), 26.0),
            None,
            WOOL,
            1.4,
            u * s.beat,
            seed + 5 + foe as u64,
        );
        fx.shock(from, 130.0, seg(u * s.beat, 0.0, 0.4), WOOL);
        tangled(fx, s, foe, from, b, fall.n);
        if let Some(d) = after(b, CLIMBS.0 + CLIMBS.1, 0.8) {
            fx.dust(s.foot(foe), 54.0, d, seed + foe as u64);
        }
    }
}

/// Wool all over the ball of `foe`, and as long as it hangs in the hole at `from`, threads up to the edges.
fn tangled(fx: &mut Fx, s: &Scene, foe: usize, from: (f64, f64), b: f64, fell: f64) {
    let k = seg(b, fell, fell + 0.1) * (1.0 - seg(b, 1.3, 1.6));
    if k <= 0.0 {
        return;
    }
    let (x, y, h) = s.mid(foe);
    let mut t = Tool::new(Place::facing(moved((x, y, h), (0.0, 34.0, 34.0)), 0.16 * wave(2.5 * b)));
    let r = 4.8 * k;
    t.taper(&[(-40.0, 8.0), (-6.0, 20.0), (40.0, 2.0)], r, r, WOOL)
        .taper(
            &[(-34.0, -20.0), (6.0, -8.0), (36.0, -20.0)],
            r,
            r,
            mix(WOOL, WHITE, 0.25),
        )
        .taper(
            &[(-18.0, 38.0), (-4.0, 4.0), (-16.0, -36.0)],
            r,
            r,
            mix(WOOL, WHITE, 0.12),
        )
        .taper(&[(24.0, 34.0), (14.0, 4.0), (22.0, -34.0)], r, r, WOOL);
    fx.tool(t);
    let holds = k * (1.0 - seg(b, CLIMBS.0, CLIMBS.0 + 0.12));
    if holds > 0.0 {
        for (dx, dy) in [(-50.0, -44.0), (50.0, -44.0), (-52.0, 6.0), (52.0, 6.0)] {
            let edge = up((from.0 + dx, from.1 + dy), 3.0);
            let ball = (x + 0.66 * dx, y + 24.0, h + 14.0);
            let mid = moved(between(edge, ball, 0.5), (0.0, 0.0, -9.0 + 4.0 * wave(3.0 * b)));
            let pts = [edge, mid, ball].map(|q| (q, 4.4 * holds));
            fx.pipe(&pts, WOOL, 0.3);
        }
    }
}

/// The hole as long as it is there, the ball of wool beside it, and at the end two needles that knit it shut.
fn gap(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    /// How long before its end they begin, and when they are done.
    const KNITS: (f64, f64) = (-1.15, -0.08);
    let me = s.foot_at(it.by, it.from);
    let Some(knit) = Knitted::of(s, me, &it.came.sq, it.came.n) else {
        return;
    };
    let out = b - it.goes;
    let many = it.came.sq.len() as f64;
    let shut = seg(out, KNITS.0, KNITS.1);
    let n = knit.gone(b).min(many * (1.0 - shut));
    // the stitches can be seen for a while after they are made
    let seen = |i: usize| {
        let made = shut > 0.0 && (i as f64) >= n - 1.0;
        f64::from(u8::from(made)) * (1.0 - seg(out, 0.2, 0.9))
    };
    let first = |i: usize| f64::from(u8::from(b < 0.6)).max(seen(i));
    knit.draw(fx, s, n, &first);
    let lies = wool_lies(s, me, knit.way);
    ball_of_wool(fx, lies, n, 1.0 + 0.05 * wave(b).max(0.0));
    if shut > 0.0 && shut < 1.0 {
        let end = knit.end(s, n);
        thread(fx, up(lies, 20.0), up(end, 10.0), 0.0, 9.0, b);
        for side in [-1.0, 1.0] {
            let clicks = 0.16 * wave(3.0 * b) * side;
            let mut t = Tool::new(Place::facing(up((end.0, end.1 + 14.0), 16.0), side * 0.72 + clicks));
            t.rod((0.0, -12.0), (0.0, 96.0), 5.0, [255.0, 214.0, 120.0])
                .dot((0.0, 100.0), 10.0, PINK);
            fx.tool(t);
        }
    }
}

// ---- BUTTERFLY EFFECT

/// When it flaps.
const FLAP: f64 = -2.4;
/// From when until when it looks the other way.
const AWAY: (f64, f64) = (-1.75, 1.9);
/// When the storm lets go of whoever it has picked up.
const SLAMS: f64 = 0.86;

fn in_the_storm(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        // it has nothing to do with that, and looks the other way
        let away = there(b, AWAY.0 - 0.2, AWAY.1 + 0.2, 0.2);
        let k = bump(seg(b, FLAP - 0.4, FLAP + 0.4));
        // (it turns round like a coin)
        let thin = 1.0 - 0.75 * (hop(b, AWAY.0 - 0.2, AWAY.0 + 0.2) + hop(b, AWAY.1 - 0.2, AWAY.1 + 0.2));
        return Body {
            by: (0.0, 0.0, 14.0 * k),
            roll: 7.0 * away * wave(0.5 * b),
            squash: (thin, 1.0),
            ..Body::SAME
        };
    }
    let Some(t) = p.told("air") else { return Body::SAME };
    if t.who.first() != Some(&who) {
        return Body::SAME;
    }
    if b < 0.0 {
        // the wind gets hold of it
        let k = ei(seg(b, -0.6, 0.0));
        return Body {
            roll: 12.0 * k * wave(4.0 * b),
            by: (0.0, 0.0, 10.0 * k),
            ..Body::SAME
        };
    }
    let u = seg(b, 0.0, SLAMS);
    if u >= 1.0 {
        let flat = 0.46 * (1.0 - eo(seg(b, SLAMS, SLAMS + 0.7)));
        return Body {
            squash: (1.0 + flat, 1.0 - flat),
            by: (0.0, 0.0, 22.0 * hop(b, SLAMS + 0.2, SLAMS + 0.6)),
            ..Body::SAME
        };
    }
    let high = 10.0 + 118.0 * eo(seg(u, 0.0, 0.5)) * (1.0 - ei(seg(u, 0.78, 1.0))) - 10.0 * seg(u, 0.78, 1.0);
    let out = 40.0 * seg(u, 0.0, 0.15) * (1.0 - seg(u, 0.72, 0.9));
    let a = 2.6 * u;
    Body {
        by: (out * wave(a + 0.25), 0.55 * out * wave(a), high),
        roll: 1080.0 * eo(u),
        ..Body::SAME
    }
}

fn butterfly_effect(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("air") else { return };
    let (Some(&foe), Some(&from), Some(&to)) = (t.who.first(), t.sq.first(), t.sq.get(1)) else {
        return;
    };
    if !(-3.0..2.6).contains(&b) {
        return;
    }
    let (me, on) = (s.at(from), s.at(to));
    let (way, seed) = (angle(me, on), u64::from(p.sn));
    let starts = polar(me, way, 56.0);
    // one tiny puff
    if let Some(u) = after(b, FLAP - 0.05, 0.5) {
        for a in [-0.5, 0.0, 0.5] {
            let at = up(polar(me, way + a, 52.0 + 26.0 * u), 44.0);
            fx.puff(at, 7.0 + 7.0 * u, mix(GREEN, WHITE, 0.6), u, seed + (10.0 * a) as u64);
        }
    }
    let u = seg(b, FLAP, 0.0);
    let grown = u * u.sqrt();
    let most = 74.0 + 24.0 * t.n.min(7.0);
    let gone = seg(b, SLAMS - 0.04, SLAMS + 0.16);
    if u > 0.0 && gone < 1.0 {
        let at = along(starts, on, u);
        let high = lerp(16.0, most, grown);
        let col = mix(mix(GREEN, WHITE, 0.5), [126.0, 130.0, 152.0], (1.6 * grown).min(1.0));
        if u < 0.36 {
            curl(fx, up(at, 40.0), 13.0 + 44.0 * u, col, 1.4 * b, leans(way));
        } else {
            let k = spring(seg(u, 0.34, 0.46)) * (1.0 - gone);
            tornado(fx, up(at, 150.0 * gone), high * (1.0 - 0.85 * gone), k, col, b, p.sn);
            for i in 0..2u32 {
                let v = (1.4 * b + 0.5 * f64::from(i)).rem_euclid(1.0);
                fx.dust(at, (24.0 + 60.0 * grown) * (1.0 - gone), v, seed + 30 + u64::from(i));
            }
        }
    }
    // it whistles to itself
    for (i, at) in [-1.4, -0.7, 0.1, 0.9].into_iter().enumerate() {
        if let Some(u) = after(b, at, 1.2) {
            let (x, y, h) = s.top(p.who);
            let side = if i % 2 == 0 { -leans(way) } else { leans(way) };
            let k = there(u, 0.0, 1.0, 0.16);
            fx.note(
                (x + side * (30.0 + 40.0 * u), y + 30.0, h + 26.0 + 54.0 * u),
                30.0 * k,
                CREAM,
                0.3 * wave(u + 0.3 * i as f64),
            );
        }
    }
    if b >= 0.0 {
        let (at, to) = s.side(foe, me);
        let size = 0.9 + 0.09 * t.n.min(7.0);
        fx.blow(at, Some(to), [214.0, 222.0, 240.0], size, b * s.beat, seed + 1);
    }
    if b >= SLAMS {
        let (age, d) = ((b - SLAMS) * s.beat, b - SLAMS);
        fx.blow(
            up((on.0, on.1 + 26.0), 14.0),
            None,
            WHITE,
            0.8 + 0.09 * t.n.min(7.0),
            age,
            seed + 2,
        );
        fx.shock(on, 90.0 + 18.0 * t.n.min(7.0), seg(age, 0.0, 0.42), WHITE);
        fx.dust(on, 96.0, seg(d, 0.0, 1.1), seed + 3);
        cloud(
            fx,
            up(on, 60.0 + 0.55 * most),
            0.42 * most,
            9,
            [176.0, 180.0, 202.0],
            seg(d, 0.0, 0.8),
            p.sn + 5,
        );
        fx.scorch(on, 60.0, 0.8 * (1.0 - seg(d, 0.9, 1.7)), seed);
        dizzy(fx, s.top(foe), 0.6 * b, there(d, 0.3, 1.7, 0.2), CREAM);
    }
}

/// One little curl of air at `at`, `r` big.
fn curl(fx: &mut Fx, at: P3, r: f64, col: V3, turns: f64, side: f64) {
    let pts: Vec<(f64, f64)> = (0..=14)
        .map(|i| {
            let u = f64::from(i) / 14.0;
            let a = dmath::TAU * (1.5 * u - turns * side);
            polar((0.0, 0.0), a, r * (0.12 + 0.88 * u))
        })
        .collect();
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.taper(&pts, 0.12 * r + 2.0, 0.22 * r + 1.0, col);
    fx.tool(t);
}

/// A whirlwind that stands on `at`, `high` over the page, `k` of its width.
fn tornado(fx: &mut Fx, at: P3, high: f64, k: f64, col: V3, b: f64, seed: u32) {
    if k < 0.05 {
        return;
    }
    let wide = 0.40 * high;
    let half = |v: f64| k * (7.0 + wide * (0.22 * v + 0.78 * v * v));
    let sways = |v: f64| 0.10 * high * v * wave(1.1 * b + 0.55 * v);
    let page = Place::facing(moved(at, (0.0, 34.0, 34.0)), 0.0);
    let mut t = Tool::new(page);
    let mut edge = Vec::new();
    const N: usize = 9;
    for i in 0..=N {
        let v = i as f64 / N as f64;
        let bulge = 1.0 + 0.10 * wave(2.5 * v - 3.0 * b);
        edge.push((sways(v) - half(v) * bulge, high * v));
    }
    for i in (0..=N).rev() {
        let v = i as f64 / N as f64;
        let bulge = 1.0 + 0.10 * wave(2.5 * v - 3.0 * b + 0.5);
        edge.push((sways(v) + half(v) * bulge, high * v));
    }
    let (light, dark) = (mix(col, WHITE, 0.45), mix(col, INK, 0.42));
    t.slab(&edge, col);
    // the bands on it wind up and round
    for i in 0..5 {
        let v = (f64::from(i) / 5.0 + 0.9 * b).rem_euclid(1.0);
        let (c, w, y) = (sways(v), 0.96 * half(v), high * v);
        let thick = 0.028 * high * (0.4 + v);
        let tone = if i % 2 == 0 { light } else { dark };
        t.taper(
            &[(c - w, y + 0.10 * w), (c, y - 0.24 * w), (c + w, y + 0.10 * w)],
            thick,
            thick,
            tone,
        );
    }
    let (c, w) = (sways(1.0), half(1.0));
    t.oval((c, high), 1.06 * w, 0.24 * w, light)
        .oval((c, high), 0.72 * w, 0.13 * w, dark);
    fx.tool(t);
    // what it has torn off on its way
    for i in 0..6u64 {
        let v = 0.25 + 0.7 * dice(seed, i);
        let a = 1.7 * b + i as f64 / 6.0;
        let out = 1.22 * half(v) + 8.0;
        let near = wave(a);
        let mid = page.point((sways(v) + out * wave(a + 0.25), high * v - 0.24 * out * near));
        let mut bit = Tool::new(Place::facing(
            moved(mid, (0.0, 20.0 * near, 20.0 * near)),
            6.0 * b + i as f64,
        ));
        let r = (6.0 + 5.0 * dice(seed, 20 + i)) * k * (0.6 + high / 500.0);
        bit.slab(
            &[(-r, -0.5 * r), (r, -0.6 * r), (0.9 * r, 0.5 * r), (-0.8 * r, 0.6 * r)],
            [196.0, 140.0, 214.0],
        );
        fx.tool(bit);
    }
}

// ---- FAIRY LIGHTS

/// While the cable flies out, and when it lies round everybody.
const WINDS: (f64, f64) = (-3.1, -0.75);

fn on_the_string(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        let plucks = hop(b, -0.42, 0.04);
        let hugs = there(b, 0.35, 3.6, 0.3);
        return Body {
            by: (0.0, 0.0, 20.0 * plucks + 12.0 * hop(b, 0.02, 0.4)),
            roll: 16.0 * plucks + 7.0 * hugs * wave(0.5 * b),
            squash: (1.0 + 0.05 * hugs, 1.0 - 0.05 * hugs),
            ..Body::SAME
        };
    }
    if !p.told("string").is_some_and(|t| t.who.contains(&who)) {
        return Body::SAME;
    }
    if b < 0.0 {
        return Body::SAME;
    }
    // black all over, and shaken
    let k = 1.0 - 0.84 * (1.0 - seg(b, 1.5, 2.6));
    let shakes = 1.0 - seg(b, 0.0, 0.55);
    Body {
        by: (9.0 * shakes * wave(7.0 * b), 0.0, 40.0 * hop(b, 0.0, 0.5)),
        roll: 16.0 * shakes * wave(4.5 * b),
        squash: (1.0 + 0.24 * hop(b, 0.45, 0.8), 1.0 - 0.24 * hop(b, 0.45, 0.8)),
        tint: [k, k, k],
        ..Body::SAME
    }
}

/// The way of the string: from the moth to the first enemy, a few times round it, on to the next one.
fn string_goes(s: &Scene, p: &Played, t: &Told) -> Vec<P3> {
    let ring = |c: P3, a: f64, z: f64| {
        let r = (49.0 * 49.0 - z * z).max(100.0).sqrt();
        (c.0 + r * dmath::cos(a), c.1 + r * dmath::sin(a), c.2 + z)
    };
    let (mut pts, mut last) = (Vec::new(), {
        let (x, y, h) = s.mid(p.who);
        (x, y + 20.0, h - 16.0)
    });
    pts.push(last);
    for (i, &foe) in t.who.iter().enumerate() {
        let c = s.mid(foe);
        let a0 = angle((c.0, c.1), (last.0, last.1));
        let on = t.who.get(i + 1).map(|&f| s.mid(f));
        let a1 = on.map_or(a0, |q| angle((c.0, c.1), (q.0, q.1)));
        // (once less round each of three, or it is too many bulbs)
        let rounds = if t.who.len() > 2 { 1.0 } else { 2.0 };
        let turns = rounds * dmath::TAU + (a1 - a0).rem_euclid(dmath::TAU);
        // it hangs through on the way there
        let to = ring(c, a0, -26.0);
        let far = dist((last.0, last.1), (to.0, to.1));
        let n = (far / 34.0).ceil().clamp(2.0, 8.0) as usize;
        for j in 1..n {
            let u = j as f64 / n as f64;
            let (x, y, h) = between(last, to, u);
            pts.push((x, y, (h - 0.16 * far * bump(u)).max(6.0)));
        }
        let n = (turns / 0.6).ceil() as usize;
        for j in 0..=n {
            let u = j as f64 / n as f64;
            pts.push(ring(c, a0 + turns * u, -26.0 + 52.0 * u));
        }
        last = pts[pts.len() - 1];
    }
    pts
}

fn fairy_lights(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("string") else { return };
    let seed = u64::from(p.sn);
    let night = there(b, -3.3, 0.12, 0.5);
    fx.out.dark = fx.out.dark.max(0.80 * night);
    if (-3.2..1.4).contains(&b) {
        let pts = string_goes(s, p, t);
        let far: Vec<f64> = pts
            .windows(2)
            .scan(0.0, |sum, w| {
                let d = (w[1].0 - w[0].0, w[1].1 - w[0].1, w[1].2 - w[0].2);
                *sum += (d.0 * d.0 + d.1 * d.1 + d.2 * d.2).sqrt();
                Some(*sum)
            })
            .collect();
        let long = far.last().copied().unwrap_or(0.0);
        let out = long * seg(b, WINDS.0, WINDS.1);
        // burnt, it falls down and is gone
        let burnt = b >= 0.0;
        let falls = ei(seg(b, 0.15, 0.7));
        let thin = 1.0 - seg(b, 0.9, 1.35);
        let drop = |(x, y, h): P3| (x, y, lerp(h, 4.0, falls));
        let shown = 1 + far.iter().take_while(|&&f| f <= out).count();
        let cable: Vec<(P3, f64)> = pts.iter().take(shown).map(|&q| (drop(q), 3.8 * thin)).collect();
        if cable.len() > 1 && thin > 0.05 {
            fx.pipe(
                &cable,
                if burnt { [44.0, 40.0, 48.0] } else { [36.0, 120.0, 84.0] },
                0.2,
            );
        }
        let place = |d: f64| -> P3 {
            let i = far.iter().position(|&f| f >= d).unwrap_or(far.len() - 1);
            let from = if i == 0 { 0.0 } else { far[i - 1] };
            between(
                pts[i],
                pts[i + 1],
                ((d - from) / (far[i] - from).max(0.1)).clamp(0.0, 1.0),
            )
        };
        // (the more of them there are to be wound round, the farther apart are the bulbs: never more than 40 of them)
        let apart = (35.0 + 5.0 * t.who.len() as f64).max(long / 40.0);
        let many = (long / apart) as usize;
        for i in 0..many {
            let d = apart * (0.6 + i as f64);
            // they come on one after another, each with a wink
            let comes = lerp(WINDS.0, WINDS.1, d / long) + 0.12;
            let k = spring(seg(b, comes, comes + 0.2));
            if k < 0.05 || thin < 0.05 {
                continue;
            }
            let at = drop(place(d));
            if burnt {
                let mut bulb = Tool::new(Place::facing(moved(at, (0.0, 3.0, -2.0)), 0.0));
                bulb.dot((0.0, 0.0), 6.0 * thin, [58.0, 52.0, 62.0]);
                fx.tool(bulb);
                continue;
            }
            // every other one is brighter, in turns, on every half beat
            let twinkles = if ((2.0 * b).floor() as i64 + i as i64).rem_euclid(2) == 0 {
                1.0
            } else {
                0.55
            };
            let mut bulb = Tool::new(Place::facing(moved(at, (0.0, 4.0, -2.0)), 0.0));
            let r = 9.4 * k * (0.8 + 0.2 * twinkles);
            bulb.dot((0.0, 0.0), r, mix([255.0, 168.0, 30.0], WARM, twinkles)).dot(
                (-0.22 * r, 0.25 * r),
                0.36 * r,
                WHITE,
            );
            fx.tool(bulb);
            fx.glow(at, 30.0 * k, WARM, 0.75 * twinkles);
        }
        if !burnt {
            for &foe in &t.who {
                let c = s.mid(foe);
                let near = seg(out, 0.0, long);
                fx.lit(c, WARM, 1.1 * near, 90.0);
                fx.pool(s.foot(foe), 96.0, WARM, 0.8 * near);
            }
        }
    }
    if b >= 0.0 {
        let age = b * s.beat;
        for (i, &foe) in t.who.iter().enumerate() {
            let (x, y, h) = s.mid(foe);
            let seed = seed + 11 * i as u64;
            let size = [1.7, 1.45, 1.25][t.who.len().clamp(1, 3) - 1];
            fx.blow((x, y + 30.0, h + 20.0), None, WARM, size, age, seed);
            fx.shock(s.foot(foe), 170.0, seg(age, 0.0, 0.42), WARM);
            fx.chips((x, y, h), None, age, 0.8, 12, 360.0, [255.0, 226.0, 150.0], seed + 1);
            fx.flash((x, y, h), WARM, 2.4, 180.0, age);
            for j in 0..3u32 {
                if let Some(u) = after(b, 0.35 + 0.35 * f64::from(j), 0.9) {
                    let side = 16.0 * wave(0.37 * f64::from(j));
                    fx.puff(
                        (x + side, y + 8.0, h + 34.0 + 78.0 * u),
                        12.0 + 18.0 * u,
                        SOOT,
                        u,
                        seed + 40 + u64::from(j),
                    );
                }
            }
        }
    }
    // and it has its little light
    let (x, y, h) = s.mid(p.who);
    fx.star((x, y + 60.0, h + 74.0), 34.0, WHITE, (b + 0.16) * s.beat, seed + 60);
    let k = spring(seg(b, -0.2, 0.05)) * (1.0 - seg(b, 3.5, 3.8));
    if k > 0.05 {
        let (x, y, h) = s.mid(p.who);
        let lifted = 40.0 * (1.0 - eo(seg(b, 0.1, 0.5)));
        let hug = there(b, 0.35, 3.8, 0.3);
        let at = (x, y + 40.0, h + 40.0 - 6.0 * hug + lifted);
        let warm = 0.75 + 0.25 * (1.0 - b.rem_euclid(1.0));
        fx.pool(s.foot(p.who), 120.0, WARM, 1.0 * k * warm);
        fx.lit(at, WARM, 0.8 * k * warm, 130.0);
        fx.glow(at, 74.0, WARM, 0.6 * k * warm);
        let r = 23.0 + 1.6 * wave(b);
        let mut t = Tool::sized(Place::facing(at, 0.12 * wave(0.5 * b)), k);
        t.rod((0.0, 20.0), (0.0, 30.0), 8.0, [60.0, 140.0, 100.0])
            .dot((0.0, 0.0), r, [255.0, 196.0, 60.0])
            .dot((0.0, -2.0), 0.62 * r, [255.0, 232.0, 130.0])
            .oval((-7.0, 7.0), 4.4, 6.4, WHITE)
            .flat();
        fx.tool(t);
        wings_round(fx, moved(at, (0.0, 14.0, 6.0)), hug);
    }
}
