//! Trombone, the artist: A dead serious painter in a red beret: what it paints is real, and what it rubs out is gone.

use super::prelude::*;
use bf_picture::dive::tricks::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => one_way(fx, s, p, b),
        Slot::Lv2 => sad_trombone(fx, s, p, b),
        Slot::Lv3 => look_down(fx, s, p, b),
        Slot::Low => just_paint(fx, s, p, b),
    }
    beret(fx, nearer(s.mid(p.who), 4.0), there(b, -3.7, 2.2, 0.25), 1.0);
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "arrow" => arrow(fx, s, it, b),
        "crumbs" => scribble(fx, s, it, b),
        "down" => down_there(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => painted_at(s, p, b, who),
        Slot::Lv2 => rubbed(p, b, who),
        Slot::Lv3 => over_nothing(p, b, who),
        Slot::Low => run_over(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "arrow" => sent(s, it, b, who),
        "crumbs" => scribbled(it, b, who),
        "down" => climbing(it, b, who),
        _ => Body::SAME,
    }
}

// ---- its things

const PINK: V3 = [255.0, 52.0, 158.0];
const CREAM: V3 = [255.0, 244.0, 214.0];
const STEEL: V3 = [206.0, 212.0, 226.0];
const RUBBER: V3 = [255.0, 138.0, 158.0];
const BLUE: V3 = [52.0, 116.0, 236.0];
const SUN: V3 = [255.0, 206.0, 62.0];
const INK: V3 = [16.0, 13.0, 24.0];

/// `p` by `d` nearer to the camera: drawn over what is there, at the same place in the picture.
fn nearer(p: P3, d: f64) -> P3 {
    (p.0, p.1 + d, p.2 + d)
}

/// The angle over the floor that the rules name with a number.
fn way_of(n: f64) -> f64 {
    n * dmath::PI / 4.0
}

/// Where something is at beat `b` that goes from one of these points to the next, each at its beat, and slows down there.
fn poses(b: f64, all: &[(f64, P3)]) -> P3 {
    let smooth = |u: f64| u * u * (3.0 - 2.0 * u);
    let next = all.iter().position(|q| q.0 > b).unwrap_or(all.len());
    match (next.checked_sub(1).map(|i| all[i]), all.get(next)) {
        (Some(p), Some(q)) => between(p.1, q.1, smooth(seg(b, p.0, q.0))),
        (Some(p), None) => p.1,
        (None, _) => all[0].1,
    }
}

/// The red beret of a serious painter, on a ball (or a train) with its middle at `mid`.
fn beret(fx: &mut Fx, mid: P3, k: f64, size: f64) {
    if k <= 0.02 {
        return;
    }
    let up_there = (1.0 - eo(k)) * 40.0;
    let mut t = Tool::sized(Place::facing(mid, -0.16), size * (0.4 + 0.6 * spring(k)));
    let y = MID - 4.0 + up_there;
    t.oval((1.0, y), 22.0, 7.0, [138.0, 20.0, 34.0]);
    t.oval((-5.0, y + 9.0), 32.0, 11.5, RED);
    t.oval((-12.0, y + 12.0), 13.0, 4.0, [246.0, 104.0, 104.0]).flat();
    t.rod((-4.0, y + 19.0), (-1.0, y + 27.0), 2.6, RED);
    fx.tool(t);
}

/// What sits on the end of its slide.
#[derive(Clone, Copy)]
enum Head {
    Brush(V3),
    Eraser,
}

/// The slide of `who`, shot out as long as it takes: its tip is at `tip`.
fn slide(fx: &mut Fx, s: &Scene, who: usize, tip: P3, head: Head) {
    let mid = s.mid(who);
    let way = (tip.0 - mid.0, tip.1 - mid.1, tip.2 - mid.2);
    let far = (way.0 * way.0 + way.1 * way.1 + way.2 * way.2).sqrt();
    let l = far - 0.8 * MID;
    if l < 34.0 {
        return;
    }
    // (its page is at the tip, so it is seen before whoever stands there)
    let mut t = Tool::new(Place::axis(tip, way));
    let end = -40.0;
    for y in [8.5, -8.5] {
        t.rod((-l, y), (end, y), 3.8, BRASS).metal();
    }
    for x in [0.35, 0.8] {
        let x = lerp(-l, end, x);
        t.rod((x, -8.5), (x, 8.5), 2.8, BRASS).metal();
    }
    t.taper(
        &[
            (end, 8.5),
            (end + 7.0, 6.5),
            (end + 10.0, 0.0),
            (end + 7.0, -6.5),
            (end, -8.5),
        ],
        3.8,
        3.8,
        BRASS,
    )
    .metal();
    match head {
        Head::Brush(col) => {
            t.rod((end + 6.0, 0.0), (end + 18.0, 0.0), 9.0, STEEL).metal();
            t.slab(
                &[
                    (end + 17.0, 11.0),
                    (end + 28.0, 14.5),
                    (0.0, 3.0),
                    (4.0, 0.0),
                    (-2.0, -5.0),
                    (end + 28.0, -14.5),
                    (end + 17.0, -11.0),
                ],
                col,
            );
            t.slab(
                &[
                    (end + 19.0, 4.0),
                    (end + 30.0, 7.0),
                    (end + 31.0, 1.0),
                    (end + 19.0, 0.0),
                ],
                mix(col, WHITE, 0.5),
            )
            .flat();
        }
        Head::Eraser => {
            let block = |x0: f64, x1: f64, w: f64| [(x0, -w), (x1, 5.0 - w), (x1, w - 5.0), (x0, w)];
            t.slab(&block(end + 34.0, end + 44.0, 27.0), RUBBER);
            t.slab(&block(end + 16.0, end + 35.0, 32.0), RUBBER);
            t.slab(
                &[
                    (end + 2.0, -25.0),
                    (end + 20.0, -29.0),
                    (end + 20.0, 29.0),
                    (end + 2.0, 25.0),
                ],
                BLUE,
            );
            t.slab(
                &[
                    (end + 9.0, -26.5),
                    (end + 14.0, -27.5),
                    (end + 14.0, 27.5),
                    (end + 9.0, 26.5),
                ],
                WHITE,
            )
            .flat();
        }
    }
    fx.tool(t);
}

/// Its middle's height at the edge of the ball of `who`, on the side of `to`: where its slide comes out.
fn mouth(s: &Scene, who: usize, to: (f64, f64)) -> P3 {
    let (mid, foot) = (s.mid(who), s.foot(who));
    let (x, y) = polar((mid.0, mid.1), angle(foot, to), 0.9 * MID);
    (x, y, mid.2)
}

// ---- One way

/// An arrow over the floor round `c` toward `ang`, `k` of its size, `more` wider all round.
fn arrow_shape(c: (f64, f64), ang: f64, k: f64, more: f64) -> Vec<(f64, f64)> {
    let m = more;
    [
        (-68.0 - m, -19.0 - m),
        (-2.0 - m, -19.0 - m),
        (-2.0 - m, -54.0 - 2.4 * m),
        (72.0 + 1.6 * m, 0.0),
        (-2.0 - m, 54.0 + 2.4 * m),
        (-2.0 - m, 19.0 + m),
        (-68.0 - m, 19.0 + m),
    ]
    .map(|p| on_floor(c, ang, (k * p.0, k * p.1)))
    .to_vec()
}

/// The floor point `p.0` ahead of `c` toward `ang` and `p.1` to the right of that.
fn on_floor(c: (f64, f64), ang: f64, p: (f64, f64)) -> (f64, f64) {
    polar(polar(c, ang, p.0), ang + dmath::PI / 2.0, p.1)
}

fn one_way(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("paints") else { return };
    let (Some(&q), Some(&foe)) = (t.sq.last(), t.who.first()) else {
        return;
    };
    let (c, ang) = (s.at(q), way_of(t.n));
    let on = |u: f64, v: f64, h: f64| up(on_floor(c, ang, (u, v)), h);
    // two strokes, and the brush is swung back for the third
    if b < 0.02 {
        let mut pen = fx.floor();
        let shaft = seg(b, -2.4, -2.0);
        if shaft > 0.0 {
            let (a, z) = (
                on_floor(c, ang, (-60.0, 0.0)),
                on_floor(c, ang, (lerp(-60.0, 14.0, shaft), 0.0)),
            );
            pen.line(a, z, 30.0, PINK, 0.95);
            pen.disc(z, 15.0, PINK, 0.95);
        }
        let half = seg(b, -1.35, -1.0);
        if half > 0.0 {
            let (a, z) = (
                on_floor(c, ang, (58.0, 0.0)),
                on_floor(c, ang, (lerp(58.0, 8.0, half), -42.0 * half)),
            );
            pen.line(a, z, 26.0, PINK, 0.95);
            pen.disc(z, 13.0, PINK, 0.95);
        }
    }
    let home = mouth(s, p.who, c);
    let tip = poses(
        b,
        &[
            (-2.95, home),
            (-2.4, on(-60.0, 0.0, 6.0)),
            (-2.0, on(14.0, 0.0, 6.0)),
            (-1.7, on(46.0, 0.0, 44.0)),
            (-1.35, on(58.0, 0.0, 6.0)),
            (-1.0, on(8.0, -42.0, 6.0)),
            (-0.42, on(-10.0, 0.0, 118.0)),
            (0.0, on(20.0, 12.0, 4.0)),
            (0.3, on(20.0, 12.0, 4.0)),
            (0.85, home),
        ],
    );
    if (-2.95..0.85).contains(&b) {
        slide(fx, s, p.who, tip, Head::Brush(PINK));
    }
    let age = b * s.beat;
    if b >= 0.0 {
        // splat
        fx.blow(up((c.0, c.1 + 26.0), 40.0), Some(ang), PINK, 1.2, age, u64::from(p.sn));
        fx.shock(c, 128.0, seg(b, 0.0, 0.7), PINK);
        fx.splash(up(c, 12.0), age, 0.8, 18, 330.0, PINK, u64::from(p.sn) + 5);
        blobs(fx, c, seg(b, 0.0, 0.12), 1.0 - seg(b, 1.6, 3.0), p.sn);
        drips(fx, s, foe, c, 1.0 - seg(b, 1.6, 3.0), p.sn);
    }
}

/// Paint that has flown out of the middle of `c` and lies all round it.
fn blobs(fx: &mut Fx, c: (f64, f64), out: f64, a: f64, seed: u32) {
    if a <= 0.0 || out <= 0.0 {
        return;
    }
    for i in 0..9u32 {
        let d = |k: u64| dice(seed, 200 + 4 * u64::from(i) + k);
        let way = (f64::from(i) + 0.7 * d(0)) * dmath::TAU / 9.0;
        let at = polar(c, way, (62.0 + 34.0 * d(1)) * out);
        if fx.over_boards(at) {
            fx.floor().disc(at, 5.0 + 6.0 * d(2), PINK, 0.95 * a);
        }
    }
}

/// The trail of paint that `who` drips on its way from floor point `from` to where it is now.
fn drips(fx: &mut Fx, s: &Scene, who: usize, from: (f64, f64), a: f64, seed: u32) {
    let to = s.foot(who);
    let long = dist(from, to);
    if a <= 0.0 || !(60.0..700.0).contains(&long) {
        return;
    }
    let n = (long / 17.0) as u32;
    for i in 3..n {
        let d = |k: u64| dice(seed, 300 + 3 * u64::from(i) + k);
        let at = along(from, to, f64::from(i) / f64::from(n));
        let at = (at.0 + 22.0 * (d(0) - 0.5), at.1 + 14.0 * (d(1) - 0.5));
        if fx.over_boards(at) {
            fx.floor().disc(at, 4.5 + 5.0 * d(2), PINK, 0.95 * a);
        }
    }
}

/// How somebody in the colour `color` looks that `beats` ago has got onto an arrow toward `ang`: pink, and leaning into its
/// slide.
fn on_an_arrow(color: V3, ang: f64, beats: f64) -> Body {
    if beats < 0.0 {
        return Body::SAME;
    }
    let hit = 1.0 - seg(beats, 0.0, 0.35);
    let slides = there(beats, 0.0, 0.75, 0.14);
    Body {
        roll: -20.0 * dmath::cos(ang) * slides + 5.0 * wave(2.0 * beats) * (1.0 - seg(beats, 0.6, 1.4)),
        squash: (1.0 + 0.2 * hit, 1.0 - 0.2 * hit),
        tint: dyed(color, PINK, 0.8 * (1.0 - seg(beats, 1.2, 3.0))),
        ..Body::SAME
    }
}

fn painted_at(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("paints") else { return Body::SAME };
    if t.who.first() == Some(&who) {
        // (it wonders what is going on under it)
        let tickled = there(b, -2.4, -0.2, 0.2);
        return on_an_arrow(s.color(who), way_of(t.n), b).and(Body {
            roll: 4.0 * wave(1.5 * b) * tickled,
            ..Body::SAME
        });
    }
    Body::SAME
}

/// The arrow lies there and shows where it goes, and whoever comes onto it is off that way.
fn arrow(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&q) = it.came.sq.first() else { return };
    let gone = it.out(b, 0.7);
    let k = spring(it.up(b, 0.45)) * (1.0 - ei(gone));
    if k <= 0.03 || b < 0.0 {
        return;
    }
    let (c, ang) = (s.at(q), way_of(it.came.n));
    let sends = it
        .all("sends")
        .filter_map(|t| after(b, t.b, 0.9))
        .fold(0.0, |k: f64, u| k.max(1.0 - u));
    let k = k * (1.0 + 0.16 * sends);
    fx.pool(c, 112.0 * k, PINK, 0.55 + 0.45 * sends);
    fx.floor().poly(&arrow_shape(c, ang, k, 11.0), INK, 0.9);
    fx.floor().poly(&arrow_shape(c, ang, k, 7.0), CREAM, 1.0);
    fx.floor().poly(&arrow_shape(c, ang, k, 0.0), [255.0, 24.0, 96.0], 1.0);
    let beat = s.t / s.beat;
    let left = 1.0 - (beat - beat.floor());
    fx.light().poly(
        &arrow_shape(c, ang, k, 0.0),
        [255.0, 0.0, 70.0],
        0.45 + 0.35 * left * left + 0.4 * sends,
    );
    // light runs along it
    for i in 0..3 {
        let u = (beat * (0.5 + sends) + f64::from(i) / 3.0).rem_euclid(1.0);
        let x = lerp(-52.0, 40.0, u) * k;
        let w = lerp(13.0, 16.0, u) * k;
        let bright = 0.42 * bump(u);
        for side in [-1.0, 1.0] {
            let (a, z) = (on_floor(c, ang, (x - w, side * w)), on_floor(c, ang, (x, 0.0)));
            fx.light().line(a, z, 7.0 * k, WHITE, bright);
        }
    }
    for t in it.all("sends") {
        let age = (b - t.b) * s.beat;
        if age >= 0.0 {
            fx.splash(up(c, 12.0), age, 0.7, 10, 260.0, PINK, u64::from(it.id) + 9);
            fx.shock(c, 96.0, seg(b, t.b, t.b + 0.6), PINK);
            for &who in &t.who {
                fx.blow(up((c.0, c.1 + 22.0), 34.0), Some(ang), PINK, 0.8, age, u64::from(it.id));
                drips(fx, s, who, c, 1.0 - seg(b, t.b + 1.0, t.b + 2.2), it.id);
            }
        }
    }
}

fn sent(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let on = it.all("sends").filter(|t| t.who.contains(&who) && t.b <= b);
    on.last()
        .map_or(Body::SAME, |t| on_an_arrow(s.color(who), way_of(it.came.n), b - t.b))
}

// ---- SAD TROMBONE

/// In which order it rubs out the quarters of a ball, and where on its page they are.
const QUARTERS: [(usize, (f64, f64)); 4] = [
    (1, (19.0, 19.0)),
    (0, (-19.0, 19.0)),
    (2, (-19.0, -19.0)),
    (3, (19.0, -19.0)),
];

fn sad_trombone(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(&foe) = p.told("eraser").and_then(|t| t.who.first()) else {
        return;
    };
    let gone: Vec<f64> = p.all("gone").map(|t| t.b).collect();
    let page = Place::facing(its_place(s, foe), 0.0);
    let left = gone.iter().filter(|&&g| b < g).count();
    // what is left of it
    if left < gone.len() && left > 0 {
        let card = Card::new(foe, page);
        let card = QUARTERS[..gone.len() - left]
            .iter()
            .fold(card, |card, q| card.without(q.0));
        fx.card(card);
    }
    // the eraser goes to and fro
    let from = |i: usize| {
        if i == 0 {
            -2.45
        } else {
            gone[i - 1] + if i == 3 { 0.25 } else { 0.05 }
        }
    };
    let rubs = |i: usize| -> P3 {
        let u = seg(b, from(i), gone[i]);
        let (far, times) = if i == 3 { (34.0, 2.5) } else { (20.0, 1.5) };
        let (x, y) = QUARTERS[i].1;
        let to = far * dmath::sin(dmath::TAU * times * u);
        page.point((x + to, y + 0.35 * to))
    };
    let home = mouth(s, p.who, s.foot(foe));
    let i = gone.iter().position(|&g| b < g).unwrap_or(3);
    if !gone.is_empty() && (-3.0..0.8).contains(&b) {
        let here = rubs(i.min(gone.len() - 1));
        let tip = if b < -2.45 {
            between(home, here, eo(seg(b, -3.0, -2.45)))
        } else if b >= 0.0 {
            between(rubs(3.min(gone.len() - 1)), home, ei(seg(b, 0.15, 0.8)))
        } else {
            here
        };
        slide(fx, s, p.who, nearer(tip, 46.0), Head::Eraser);
    }
    for (i, &g) in gone.iter().enumerate() {
        let age = (b - g) * s.beat;
        let seed = u64::from(p.sn) * 7 + i as u64;
        let (x, y) = QUARTERS[i.min(3)].1;
        let at = nearer(page.point((x, y)), 30.0);
        if age >= 0.0 {
            fx.chips(at, None, age, 0.9, 7, 210.0, RUBBER, seed);
            fx.chips(at, None, age, 0.8, 3, 180.0, WHITE, seed + 50);
            fx.star(at, 34.0, RUBBER, age, seed);
        }
        // a sad note sinks out of its bell
        let (u, side) = (seg(b, g - 0.1, g + 1.3), i as f64);
        if u > 0.0 && u < 1.0 {
            let me = s.mid(p.who);
            let at = (
                me.0 - 48.0 - 13.0 * side,
                me.1 + 20.0,
                me.2 + 62.0 - 58.0 * u * u + 10.0 * side,
            );
            fx.note(
                at,
                38.0 * there(u, 0.0, 1.0, 0.15),
                [96.0, 150.0, 255.0],
                0.35 + 0.5 * u,
            );
        }
    }
    if b >= 0.0 {
        let at = nearer(its_place(s, foe), 30.0);
        fx.blow(at, None, RUBBER, 1.15, b * s.beat, u64::from(p.sn));
        fx.shock(s.foot(foe), 110.0, seg(b, 0.0, 0.7), RUBBER);
    }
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

/// Where the middle of a ball would be that stands where `who` stands.
fn its_place(s: &Scene, who: usize) -> P3 {
    up(s.foot(who), MID)
}

fn rubbed(p: &Played, b: f64, who: usize) -> Body {
    if p.told("eraser").and_then(|t| t.who.first()) != Some(&who) {
        return Body::SAME;
    }
    match p.told("gone") {
        Some(t) if b >= t.b && b < 0.0 => gone(2.0 * MID, 1.0),
        Some(t) if b < t.b => Body {
            roll: 7.0 * wave(3.0 * b) * seg(b, -2.45, -2.3),
            ..Body::SAME
        },
        _ => Body::SAME,
    }
}

/// How many beats it takes to draw itself again.
const DRAWS: f64 = 0.8;

fn scribbled(it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) || b < 0.0 {
        return Body::SAME;
    }
    if b < it.goes + 0.3 {
        return gone(2.0 * MID, 1.0);
    }
    let u = it.out(b - 0.3, 0.5);
    let k = 0.75 + 0.25 * spring(u);
    Body {
        squash: (k, 2.0 - k),
        ..Body::SAME
    }
}

/// Crumbs on its square and a line where it was; on its turn it draws itself again, like a child would, and waddles about so.
fn scribble(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let draws = it.all("draws").next().map_or(f64::INFINITY, |t| t.b);
    let ends = it.goes + 0.3;
    let (mid, foot) = (its_place(s, foe), s.foot(foe));
    let seed = it.id * 13;
    let left = 1.0 - seg(b, ends, ends + 1.0);
    if b < 0.0 || left <= 0.0 {
        return;
    }
    for i in 0..13u32 {
        let d = |k: u64| dice(seed, 3 * u64::from(i) + k);
        let at = polar(foot, d(0) * dmath::TAU, 12.0 + 34.0 * d(1));
        let col = if i % 4 == 0 { WHITE } else { RUBBER };
        fx.floor().disc(at, (3.5 + 3.5 * d(2)) * left, col, 1.0);
    }
    if b < draws && b < ends {
        // where it was
        let a = 0.75 + 0.2 * wave(0.5 * b);
        let mut t = Tool::new(Place::facing(mid, 0.0));
        for i in 0..11 {
            let (a0, a1) = (
                f64::from(i) * dmath::TAU / 11.0,
                (f64::from(i) + 0.5) * dmath::TAU / 11.0,
            );
            let p = |a: f64| polar((0.0, 0.0), a, MID - 3.0);
            t.taper(
                &[p(a0), p(0.5 * (a0 + a1)), p(a1)],
                2.3,
                2.3,
                [214.0 * a, 206.0 * a, 226.0 * a],
            )
            .flat();
        }
        fx.tool(t);
        return;
    }
    let u = seg(b, draws, draws + DRAWS);
    if b < ends {
        let walks = seg(b, draws + DRAWS, draws + DRAWS + 0.3);
        let waddle = 0.16 * wave(b) * walks;
        let hops = 7.0 * wave(b).abs() * walks;
        let page = Place::facing(up((mid.0, mid.1), mid.2 + hops), waddle);
        let mut card = Card::crayon(foe, page, seed + (b * 3.0).floor().max(0.0) as u32);
        if u < 1.0 {
            // round and round, as a child draws
            let to = dmath::PI / 2.0 - dmath::TAU * u;
            let mut slice = vec![(0.0, 0.0)];
            slice.extend((0..=20).map(|i| polar((0.0, 0.0), lerp(dmath::PI / 2.0, to, f64::from(i) / 20.0), 1.7)));
            card = card.only(&slice);
            fx.card(card);
            let at = nearer(page.point(polar((0.0, 0.0), to, MID)), 20.0);
            let mut t = Tool::new(Place::facing(at, 0.5 + 0.25 * wave(4.0 * b)));
            let col = [RED, BLUE, SUN][(3.0 * u) as usize % 3];
            t.rod((4.0, 6.0), (0.0, 0.0), 2.6, col);
            t.rod((22.0, 33.0), (6.0, 9.0), 7.0, col);
            t.rod((17.0, 25.5), (13.0, 19.5), 7.4, CREAM).flat();
            fx.tool(t);
        } else {
            fx.card(card);
        }
        return;
    }
    // and there it is again
    let age = (b - ends) * s.beat;
    for (i, col) in [RED, BLUE, SUN].into_iter().enumerate() {
        fx.chips(
            nearer(mid, 20.0),
            None,
            age,
            0.8,
            5,
            260.0,
            col,
            u64::from(seed) + i as u64,
        );
    }
    fx.star(nearer(mid, 20.0), 48.0, WHITE, age, u64::from(seed));
}

// ---- LOOK DOWN

/// When the hole is painted, when it is pulled over, when it is there, when whoever is over it sees that, and when it falls.
const PAINTED: f64 = -3.1;
const PULLED: f64 = -2.95;
const UNDER: f64 = -2.2;
const SEES: f64 = -1.0;
const FALLS: f64 = -0.62;

/// The painted hole: a black one with a cream rim, and a tiny river far below.
fn painted_hole(fx: &mut Fx, s: &Scene, at: (f64, f64), k: f64, b: f64) {
    if k <= 0.03 {
        return;
    }
    fx.floor().ellipse(at, 57.0 * k, 57.0 * k, INK, 0.8);
    Hole::round(s, at, 50.0).rim(CREAM).deep(64.0).open(k).draw(fx);
    let mut t = Tool::sized(Place::level((at.0, at.1 - 1.0, 1.5), 0.0), k);
    // (up its page is toward the wall)
    let mid = -8.0;
    t.oval((0.0, mid), 33.0, 21.0, [44.0, 84.0, 62.0]).flat();
    t.oval((-3.0, mid + 1.5), 27.0, 16.0, [84.0, 150.0, 76.0]).flat();
    let bend = |x: f64| (x, mid + 8.0 * wave(0.021 * x));
    let river: Vec<(f64, f64)> = (0..=8).map(|i| bend(lerp(-29.0, 27.0, f64::from(i) / 8.0))).collect();
    t.taper(&river, 5.2, 6.4, [64.0, 160.0, 255.0]).flat();
    for i in 0..2 {
        let u = (0.4 * b + 0.5 * f64::from(i)).rem_euclid(1.0);
        t.dot(bend(lerp(-24.0, 22.0, u)), 2.6, WHITE).flat();
    }
    fx.tool(t);
}

fn look_down(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("hole") else { return };
    let (Some(&from), Some(&to), Some(&foe)) = (t.sq.first(), t.sq.last(), t.who.first()) else {
        return;
    };
    let (from, to) = (s.at(from), s.at(to));
    let ang = angle(from, to);
    // it is painted beside the Trombone, and then pushed over the floor like a rug
    let start = polar(from, ang, (0.5 * dist(from, to)).min(92.0));
    let goes = seg(b, PULLED, UNDER);
    let at = along(start, to, goes * goes * (3.0 - 2.0 * goes));
    if (-3.6..0.0).contains(&b) {
        painted_hole(fx, s, at, spring(seg(b, -3.55, PAINTED)), b);
    }
    let home = mouth(s, p.who, to);
    let round = |u: f64| up(polar(start, dmath::TAU * u, 38.0), 8.0);
    let edge = up(polar(at, ang + dmath::PI, 46.0), 8.0);
    let tip = match b {
        _ if b < -3.55 => between(home, round(0.0), seg(b, -3.8, -3.55)),
        _ if b < PAINTED => round(1.5 * seg(b, -3.55, PAINTED)),
        _ if b < PULLED => between(round(1.5), edge, seg(b, PAINTED, PULLED)),
        _ => between(edge, home, ei(seg(b, UNDER + 0.05, UNDER + 0.65))),
    };
    if (-3.8..UNDER + 0.65).contains(&b) {
        slide(fx, s, p.who, tip, Head::Brush(INK));
    }
    // it sees it: drops of sweat fly off
    let mid = s.mid(foe);
    if let Some(u) = after(b, SEES, 0.6) {
        for i in 0..5 {
            let a = lerp(0.15, 0.85, f64::from(i) / 4.0) * dmath::PI;
            let (p, q) = (
                polar((0.0, 0.0), a, MID + 4.0 + 40.0 * eo(u)),
                polar((0.0, 0.0), a, MID + 18.0 + 52.0 * eo(u)),
            );
            let mut t = Tool::new(Place::facing(nearer(mid, 10.0), 0.0));
            t.taper(
                &[p, q],
                9.0 * (1.0 - 0.6 * u),
                3.0 * (1.0 - 0.6 * u),
                [120.0, 206.0, 255.0],
            );
            fx.tool(t);
        }
    }
    if b >= 0.0 {
        // far below, a thud
        fx.blow(
            up((to.0, to.1 + 4.0), 6.0),
            None,
            CREAM,
            0.75,
            b * s.beat,
            u64::from(p.sn),
        );
        fx.shock(to, 120.0, seg(b, 0.0, 0.7), CREAM);
        far_dust(fx, to, seg(b, 0.0, 1.0), p.sn);
    }
}

/// A little ring of dust that comes up from far below.
fn far_dust(fx: &mut Fx, at: (f64, f64), u: f64, seed: u32) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    for i in 0..7u32 {
        let a = f64::from(i) * dmath::TAU / 7.0;
        let r = 8.0 + 26.0 * eo(u);
        let q = (at.0 + r * dmath::cos(a), at.1 + 0.8 * r * dmath::sin(a) + 12.0);
        fx.puff(up(q, 12.0 + 22.0 * u), 13.0, SMOKE, u, u64::from(seed + i));
    }
}

fn over_nothing(p: &Played, b: f64, who: usize) -> Body {
    if p.told("hole").and_then(|t| t.who.first()) != Some(&who) || b >= 0.0 {
        return Body::SAME;
    }
    let hangs = seg(b, UNDER - 0.25, UNDER);
    if b < SEES {
        return Body {
            by: (0.0, 0.0, (9.0 + 2.5 * wave(0.7 * b)) * hangs),
            ring: 1.0 - hangs,
            ..Body::SAME
        };
    }
    if b < FALLS {
        // it tips forward, sees it, and jumps
        let u = seg(b, SEES, FALLS);
        let looks = seg(u, 0.0, 0.35);
        let shivers = if u > 0.35 { wave(9.0 * u) } else { 0.0 };
        return Body {
            by: (3.0 * shivers, 0.0, 9.0 + 12.0 * bump(seg(u, 0.3, 0.75))),
            roll: 16.0 * looks * (1.0 - seg(u, 0.35, 0.5)),
            squash: (1.0 - 0.14 * seg(u, 0.35, 0.5), 1.0 + 0.18 * seg(u, 0.35, 0.5)),
            ring: 0.0,
            ..Body::SAME
        };
    }
    let u = seg(b, FALLS, -0.08);
    if u >= 1.0 {
        return gone(26.0, 0.0);
    }
    Body {
        ring: 0.0,
        ..falls(u).and(Body::up(9.0 * (1.0 - seg(b, FALLS, FALLS + 0.15))))
    }
}

/// The hole, with somebody in it. The next one may fall on top of that, and at last it climbs out.
fn down_there(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&q) = it.came.sq.first() else { return };
    let at = s.at(q);
    painted_hole(fx, s, at, 1.0 - ei(it.out(b - 0.35, 0.5)), b);
    let climbs = it.all("climbs").next().map_or(f64::INFINITY, |t| t.b);
    if b > 0.9 && b < climbs.min(it.goes) {
        // little stars: somebody is down there
        let k = seg(b, 0.9, 1.3) * (1.0 - seg(b, climbs - 0.3, climbs));
        for i in 0..3 {
            let u = 0.35 * b + f64::from(i) / 3.0;
            let p = (at.0 + 24.0 * wave(u + 0.25), at.1 + 6.0 + 13.0 * wave(u), 10.0);
            little_star(fx, p, 9.0 * k, 0.4 * wave(2.0 * u), GOLD);
        }
    }
    for t in it.all("on_top") {
        let hit = t.b + IN;
        if b >= hit {
            let age = (b - hit) * s.beat;
            fx.blow(up((at.0, at.1 + 6.0), 10.0), None, CREAM, 0.95, age, u64::from(it.id));
            fx.shock(at, 110.0, seg(b, hit, hit + 0.6), CREAM);
            far_dust(fx, at, seg(b, hit, hit + 0.9), it.id + 40);
        }
    }
}

/// How long the next one falls before it lands on the first.
const IN: f64 = 0.28;

fn climbing(it: &Stay, b: f64, who: usize) -> Body {
    if let Some(t) = it
        .all("on_top")
        .find(|t| t.who.first() == Some(&who) && b >= t.b && b < t.b + 1.6)
    {
        let u = b - t.b;
        return if u < IN {
            Body {
                ring: 0.0,
                ..falls(0.75 * seg(u, 0.0, IN))
            }
        } else {
            Body {
                roll: 360.0 * seg(u, 0.3, 0.75),
                scale: lerp(0.5, 1.0, eo(seg(u, IN, 0.5))),
                ring: seg(u, 0.6, 0.75),
                ..Body::SAME
            }
        };
    }
    if it.came.who.first() != Some(&who) || b < 0.0 || b > it.goes + 0.5 {
        return Body::SAME;
    }
    match it.all("climbs").next() {
        Some(t) if b >= t.b => climbs(seg(b, t.b, t.b + 2.0)),
        _ => gone(26.0, 0.0),
    }
}

// ---- JUST PAINT

/// How many squares its train goes in a beat (as the rules have it), and how many it is from one car to the next.
const SPEED: f64 = 6.0;
const CAR: f64 = 1.22;
/// When the tunnel is painted, and when the rails.
const TUNNEL: (f64, f64) = (-3.6, -2.9);
const RAILS: (f64, f64) = (-2.75, -0.75);
/// How far from the middle of its square an edge of the stage is where the canvas stands.
const EDGE: f64 = 58.0;

/// The way of its rails over the floor.
struct Track {
    row: Vec<(f64, f64)>,
    from: (f64, f64),
    to: (f64, f64),
    /// On which of the squares it is on the big beat.
    first: f64,
    /// Which ways the mouths of its two tunnels look.
    mouths: (f64, f64),
}

impl Track {
    fn new(s: &Scene, p: &Played) -> Option<Track> {
        let t = p.told("rails")?;
        let row: Vec<(f64, f64)> = t.sq.iter().map(|&q| s.at(q)).collect();
        let (&a, &z) = (row.first()?, row.last()?);
        let edge = |i: f64| {
            let t = p.all("tunnel").find(|t| (t.n / 10.0).floor() == i)?;
            Some(way_of(t.n.rem_euclid(10.0)))
        };
        let far = |way: f64| if dmath::sin(way).abs() > 0.5 { EDGE } else { 0.82 * EDGE };
        let first = edge(0.0).unwrap_or(-dmath::PI / 2.0);
        // (it goes on straight where there is no edge)
        let last = edge(1.0).unwrap_or(match row.as_slice() {
            [.., p, q] => angle(*p, *q),
            _ => first + dmath::PI,
        });
        Some(Track {
            from: polar(a, first, far(first)),
            to: polar(z, last, far(last)),
            first: t.n,
            mouths: (first + dmath::PI, last + dmath::PI),
            row,
        })
    }

    /// Where on the floor its way is after `x` squares (0: the middle of the first one), and which way it goes there.
    fn at(&self, x: f64) -> ((f64, f64), f64) {
        let n = self.row.len();
        let i = (x.round().max(0.0) as usize).min(n - 1);
        let q = self.row[i];
        let a = if i == 0 {
            self.from
        } else {
            along(self.row[i - 1], q, 0.5)
        };
        let z = if i + 1 == n {
            self.to
        } else {
            along(q, self.row[i + 1], 0.5)
        };
        let u = (x - i as f64 + 0.5).clamp(0.0, 1.0);
        let (p, r) = (along(a, q, u), along(q, z, u));
        (along(p, r, u), angle(p, r))
    }

    /// Up to where it goes.
    fn end(&self) -> f64 {
        self.row.len() as f64 - 0.5
    }
}

fn just_paint(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(way) = Track::new(s, p) else { return };
    let head = way.first + SPEED * b;
    let end = way.end();
    // when the last car is in the tunnel again
    let over = (end + 2.0 * CAR + 0.6 - way.first) / SPEED;
    let painted = lerp(-0.5, end, seg(b, RAILS.0, RAILS.1));
    // the rails lie there until the train is over them
    let tail = head - 2.0 * CAR - 0.5;
    let gone = |x: f64| seg(tail, x, x + 1.0);
    let lit = seg(b, RAILS.0, -0.2);
    let n = (4.0 * (end + 0.5)) as i32;
    for i in 0..=n {
        let x = -0.5 + f64::from(i) / 4.0;
        let k = seg(painted, x, x + 0.4) * (1.0 - gone(x));
        if k > 0.0 {
            let (c, ang) = way.at(x);
            let side = |d: f64| polar(c, ang + dmath::PI / 2.0, d * k);
            fx.floor().line(side(-35.0), side(35.0), 11.0, [84.0, 48.0, 30.0], 1.0);
            fx.floor().line(side(-33.0), side(33.0), 6.5, [158.0, 98.0, 56.0], 1.0);
        }
    }
    for side in [-19.0, 19.0] {
        for i in 0..(3 * n) {
            let (x, y) = (-0.5 + f64::from(i) / 12.0, -0.5 + f64::from(i + 1) / 12.0);
            if y > painted || gone(x) > 0.5 || y > end + 0.02 {
                continue;
            }
            let on = |x: f64| {
                let (c, ang) = way.at(x);
                polar(c, ang + dmath::PI / 2.0, side)
            };
            fx.floor().line(on(x), on(y), 8.0, [70.0, 72.0, 96.0], 1.0);
            fx.floor().line(on(x), on(y), 4.5, STEEL, 1.0);
        }
    }
    let shows = there(b, TUNNEL.0 - 0.15, over + 0.75, 0.25);
    let strokes = seg(b, TUNNEL.0, TUNNEL.1);
    canvas(
        fx,
        way.from,
        way.mouths.0,
        spring(shows),
        strokes,
        lit * (1.0 - seg(head, -0.2, 0.6)),
        p.sn,
    );
    // the second one is there as soon as the rails get to it
    let other = seg(b, RAILS.1 - 0.35, RAILS.1) * (1.0 - seg(b, over + 0.5, over + 0.75));
    canvas(fx, way.to, way.mouths.1, spring(other), other, 0.0, p.sn + 1);
    // its brush
    let home = mouth(s, p.who, way.from);
    let page = canvas_page(way.from, way.mouths.0);
    let on = |x: f64, y: f64| nearer(page.point((x, y)), 6.0);
    let tip = if b < TUNNEL.1 {
        let len = TUNNEL.1 - TUNNEL.0;
        let beat = |u: f64| TUNNEL.0 + u * len;
        poses(
            b,
            &[
                (TUNNEL.0 - 0.3, home),
                (beat(0.0), on(-24.0, 12.0)),
                (beat(0.3), on(-24.0, 62.0)),
                (beat(0.6), on(24.0, 62.0)),
                (beat(1.0), on(20.0, 12.0)),
            ],
        )
    } else {
        let at = up(way.at(painted.max(-0.5)).0, 8.0);
        let at = between(on(20.0, 12.0), at, seg(b, TUNNEL.1, RAILS.0));
        let home = mouth(s, p.who, way.at(end).0);
        between(at, home, ei(seg(b, RAILS.1 + 0.05, RAILS.1 + 0.55)))
    };
    if (TUNNEL.0 - 0.3..RAILS.1 + 0.55).contains(&b) {
        slide(
            fx,
            s,
            p.who,
            tip,
            Head::Brush(if b < RAILS.0 { INK } else { [150.0, 92.0, 52.0] }),
        );
    }
    train(fx, s, &way, head, b, p.sn);
    for (i, hit) in p.blows.iter().enumerate() {
        if b >= hit.b {
            let age = (b - hit.b) * s.beat;
            let x = way.first + SPEED * hit.b;
            let (c, ang) = way.at(x);
            let size = if i == 0 { 1.9 } else { 1.3 };
            fx.blow(
                up((c.0, c.1 + 30.0), 60.0),
                Some(ang),
                SUN,
                size,
                age,
                u64::from(p.sn) + i as u64,
            );
            fx.shock(c, 100.0 * size, seg(b, hit.b, hit.b + 0.6), SUN);
        }
    }
}

/// The page of a canvas that stands at floor point `at`, its painted side looking toward `mouth` (turned a little to the viewer).
fn canvas_page(at: (f64, f64), mouth: f64) -> Place {
    let off = (mouth - dmath::PI / 2.0 + dmath::PI).rem_euclid(dmath::TAU) - dmath::PI;
    let off = if off.abs() < 0.1 { 0.0 } else { off };
    Place::facing(up(at, 0.0), 0.0).turned(-0.5 * off)
}

/// A white canvas with a black tunnel on it: `strokes` (0 to 1) of that painted, and a light `lit` deep in it.
fn canvas(fx: &mut Fx, at: (f64, f64), mouth: f64, k: f64, strokes: f64, lit: f64, seed: u32) {
    if k <= 0.03 {
        return;
    }
    let page = canvas_page(at, mouth);
    let from_behind = (mouth + dmath::PI / 2.0).rem_euclid(dmath::TAU) < 0.2;
    let mut t = Tool::sized(page, k);
    let sheet = |m: f64| {
        [
            (-56.0 - m, 4.0 - m),
            (56.0 + m, 4.0 - m),
            (56.0 + m, 108.0 + m),
            (-56.0 - m, 108.0 + m),
        ]
    };
    t.rod((-40.0, 0.0), (-46.0, -14.0), 4.0, WOOD);
    t.rod((40.0, 0.0), (46.0, -14.0), 4.0, WOOD);
    t.slab(&sheet(4.0), WOOD);
    t.slab(&sheet(-1.0), if from_behind { [222.0, 206.0, 176.0] } else { WHITE });
    if from_behind {
        t.rod((-52.0, 56.0), (52.0, 56.0), 4.0, WOOD);
        t.rod((0.0, 8.0), (0.0, 104.0), 4.0, WOOD);
        fx.tool(t);
        return;
    }
    // a green hill round it, and its black mouth: up, over, and down
    let arch = |r: f64, foot: f64| -> Vec<(f64, f64)> {
        let mut pts = vec![(-r, foot)];
        pts.extend((0..=10).map(|i| {
            let (x, y) = polar((0.0, 48.0), dmath::PI * (1.0 - f64::from(i) / 10.0), r);
            (x, y)
        }));
        pts.push((r, foot));
        pts
    };
    let (one, two, three) = (seg(strokes, 0.0, 0.3), seg(strokes, 0.3, 0.6), seg(strokes, 0.6, 1.0));
    if three >= 1.0 {
        t.slab(&arch(44.0, 6.0), [122.0, 118.0, 136.0]).flat();
        t.slab(&arch(34.0, 6.0), INK).flat();
        for i in 0..7 {
            let a = dmath::PI * (0.07 + 0.86 * f64::from(i) / 6.0);
            let (p, q) = (polar((0.0, 48.0), a, 35.0), polar((0.0, 48.0), a, 43.0));
            t.rod(p, q, 1.6, [70.0, 66.0, 84.0]).flat();
        }
    } else {
        if one > 0.0 {
            t.rod((-24.0, 12.0), (-24.0, lerp(12.0, 60.0, one)), 11.0, INK).flat();
        }
        if two > 0.0 {
            let top: Vec<(f64, f64)> = (0..=8)
                .map(|i| polar((0.0, 48.0), dmath::PI * (1.0 - two * f64::from(i) / 8.0), 24.0))
                .collect();
            t.taper(&top, 11.0, 11.0, INK).flat();
        }
        if three > 0.0 {
            t.rod(
                (20.0, 56.0),
                (lerp(20.0, 14.0, three), lerp(56.0, 14.0, three)),
                13.0,
                INK,
            )
            .flat();
            t.rod((0.0, 60.0), (0.0, lerp(60.0, 16.0, three)), 14.0 * three.sqrt(), INK)
                .flat();
        }
    }
    if lit > 0.02 {
        let c = (0.0, 40.0);
        t.dot(c, 8.0 + 20.0 * lit, mix(INK, SUN, 0.35 + 0.3 * lit)).flat();
        t.dot(c, 4.0 + 13.0 * lit, SUN).flat();
        t.dot(c, 2.0 + 7.0 * lit, WHITE).hot();
    }
    fx.tool(t);
    if lit > 0.02 {
        let glow = page.point((0.0, 40.0));
        fx.glow(glow, 60.0, SUN, 0.7 * lit);
        for i in 0..3 {
            let far = 40.0 + 62.0 * f64::from(i);
            fx.pool(polar(at, mouth, far), (44.0 + 0.32 * far) * lit.sqrt(), SUN, 0.75 * lit);
        }
        fx.lit(up(polar(at, mouth, 40.0), 50.0), SUN, 1.2 * lit, 150.0);
    }
    let _ = seed;
}

/// A box of a car: `x` from its back to its front, `w` wide to either side, `z` from its floor to its roof.
fn case(c: &mut Critter, x: (f64, f64), w: f64, z: (f64, f64), col: V3, roof: V3) {
    let side = |y: f64| [(x.0, y, z.0), (x.1, y, z.0), (x.1, y, z.1), (x.0, y, z.1)];
    let end = |x: f64| [(x, -w, z.0), (x, w, z.0), (x, w, z.1), (x, -w, z.1)];
    let shade = col.map(|v| 0.78 * v);
    c.plate(&side(-w), col)
        .plate(&side(w), col)
        .plate(&end(x.0), shade)
        .plate(&end(x.1), shade);
    c.plate(&[(x.0, -w, z.1), (x.1, -w, z.1), (x.1, w, z.1), (x.0, w, z.1)], roof);
}

/// Wheels on both sides at these places, `r` in radius, turned by `turn`.
fn wheels(c: &mut Critter, at: &[f64], r: f64, turn: f64) {
    for &x in at {
        for y in [-24.0, 24.0] {
            let face = (0.0, y, 0.0);
            c.disc((x, y, r), face, r, [52.0, 48.0, 66.0]).nearer(4.0);
            c.disc((x, 1.06 * y, r), face, 0.45 * r, SUN).nearer(6.0);
            let (dx, dz) = (0.75 * r * dmath::cos(turn), 0.75 * r * dmath::sin(turn));
            c.limb((x - dx, 1.06 * y, r - dz), (x + dx, 1.06 * y, r + dz), 1.6, 1.6, CREAM)
                .nearer(5.0);
        }
    }
}

/// The train: a red engine with a beret, a blue car and a yellow one, its front `head` squares along its way.
fn train(fx: &mut Fx, s: &Scene, way: &Track, head: f64, b: f64, seed: u32) {
    let end = way.end();
    const SIZE: f64 = 1.32;
    for i in (0..3).rev() {
        let x = head - 0.35 - CAR * f64::from(i);
        if x < -0.5 || x > end {
            continue;
        }
        // (it grows out of its tunnel and shrinks into the other one)
        let k = lerp(0.45, 1.0, seg(x, -0.5, 0.05)) * lerp(0.45, 1.0, seg(end - x, 0.0, 0.5));
        let (c, ang) = way.at(x);
        let jolt = 2.5 * wave(3.1 * x + 0.3 * f64::from(i)).abs();
        let mut car = Critter::new(up(c, jolt), ang, SIZE * k);
        car.leaning(3.0 * wave(1.3 * x) * dmath::PI / 180.0, 0.0);
        let turn = x * 100.0 / 13.0;
        if i == 0 {
            wheels(&mut car, &[-26.0, 4.0, 28.0], 13.0, turn);
            car.limb((-10.0, 0.0, 39.0), (30.0, 0.0, 39.0), 21.0, 21.0, RED);
            car.disc((44.0, 0.0, 39.0), (1.0, 0.0, 0.0), 19.0, [70.0, 62.0, 84.0])
                .nearer(8.0);
            car.ball((49.0, 0.0, 42.0), 9.0, [255.0, 240.0, 170.0]).nearer(14.0);
            case(&mut car, (-46.0, -16.0), 25.0, (16.0, 78.0), RED, [150.0, 26.0, 40.0]);
            for y in [-25.5, 25.5] {
                car.plate(
                    &[(-41.0, y, 48.0), (-21.0, y, 48.0), (-21.0, y, 68.0), (-41.0, y, 68.0)],
                    [255.0, 232.0, 150.0],
                )
                .nearer(6.0);
            }
            car.limb((24.0, 0.0, 56.0), (24.0, 0.0, 80.0), 7.0, 11.0, [70.0, 62.0, 84.0])
                .nearer(3.0);
            car.ball((2.0, 0.0, 62.0), 8.5, SUN).nearer(2.0);
            car.plate(&[(42.0, -22.0, 20.0), (42.0, 22.0, 20.0), (60.0, 0.0, 4.0)], SUN)
                .nearer(10.0);
            car.draw(fx);
            let roof = car.spot((-31.0, 0.0, 78.0));
            beret(
                fx,
                nearer(up((roof.0, roof.1), roof.2 - (MID - 6.0) * k), 14.0),
                1.0,
                1.0 * k,
            );
            let lamp = car.spot((52.0, 0.0, 42.0));
            fx.glow(lamp, 60.0, SUN, 0.9);
            fx.lit(lamp, SUN, 1.6, 170.0);
            for j in 0..3 {
                let far = 80.0 + 60.0 * f64::from(j);
                fx.pool(polar(c, ang, far), 40.0 + 0.16 * far, SUN, 0.45);
            }
            fx.streaks(car.spot((-40.0, 0.0, 40.0)), ang, 150.0, 40.0, WHITE, 0.5);
        } else {
            let (col, roof) = if i == 1 {
                (BLUE, [34.0, 70.0, 170.0])
            } else {
                (SUN, [214.0, 150.0, 30.0])
            };
            wheels(&mut car, &[-24.0, 24.0], 13.0, turn);
            case(&mut car, (-40.0, 40.0), 25.0, (17.0, 62.0), col, roof);
            for y in [-25.5, 25.5] {
                car.plate(
                    &[(-38.0, y, 34.0), (38.0, y, 34.0), (38.0, y, 43.0), (-38.0, y, 43.0)],
                    CREAM,
                )
                .nearer(6.0);
            }
            car.draw(fx);
        }
        // dust and sparks off the rails
        for j in 0..2u32 {
            let back = 0.12 + 0.16 * f64::from(j);
            let u = back / 0.3 * 0.5;
            let (q, a) = way.at((x - back * 2.0).max(-0.5));
            let side = if (i + j as i32) % 2 == 0 { 30.0 } else { -30.0 };
            fx.puff(
                up(polar(q, a + dmath::PI / 2.0, side), 8.0),
                17.0,
                SMOKE,
                u,
                u64::from(seed + j),
            );
        }
    }
    // smoke out of its chimney hangs over its way
    for j in 0..22u32 {
        let x = f64::from(j) * 0.55;
        let went = (x - way.first) / SPEED;
        let u = seg(b, went, went + 1.25);
        if u > 0.0 && u < 1.0 && x < end {
            let (q, _) = way.at(x);
            let d = dice(seed, 600 + u64::from(j));
            let at = up((q.0 + 16.0 * (d - 0.5), q.1 - 6.0), 116.0 + 44.0 * eo(u));
            fx.puff(at, 25.0 + 9.0 * d, [206.0, 200.0, 216.0], u, u64::from(seed + 9 * j));
        }
    }
    let _ = s;
}

fn run_over(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(i) = p.blows.iter().position(|h| h.who == who) else {
        // (everybody's square shakes as the train goes by)
        return Body::SAME;
    };
    let at = p.blows[i].b;
    if b < at {
        let near = seg(b, at - 0.35, at);
        return Body {
            by: (0.0, 0.0, 3.0 * wave(9.0 * b).abs() * near),
            squash: (1.0 + 0.1 * near, 1.0 - 0.1 * near),
            ..Body::SAME
        };
    }
    // up it goes, over the whole train, and comes down flat
    let (high, lasts) = if i == 0 { (190.0, 1.25) } else { (130.0, 1.0) };
    let u = seg(b, at, at + lasts);
    let mid = s.foot(who);
    let high = f64::min(high, (headroom(s, up(mid, 0.0)) - 2.6 * MID).max(56.0));
    let flat = there(b, at + lasts, at + lasts + 0.5, 0.12);
    Body {
        by: (0.0, 0.0, high * bump(u.powf(0.8))),
        roll: if i % 2 == 0 { 360.0 } else { -360.0 } * eo(u),
        squash: (1.0 + 0.24 * flat, 1.0 - 0.24 * flat),
        ..Body::SAME
    }
}
