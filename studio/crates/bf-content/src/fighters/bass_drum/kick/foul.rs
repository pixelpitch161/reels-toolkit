//! FOUL PLAY in the picture: the fountains of tears, and the referee: a mole with thick round glasses that comes up out of the canvas beside the enemy, holds up a card
//! bigger than itself, and swats the enemy flat with it.

use bf_core::dmath::{self, PI};
use bf_picture::img::Img;
use bf_picture::look::{FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::body::screen;
use super::lay::{Board, INK, Lay, P2, Rgb, WHITE};
use super::play::puff;
use super::show::{Card, Show, W2};
use super::spot;

pub(super) const FUR: Rgb = [226, 204, 190];
const FUR_SHADE: Rgb = [178, 150, 142];
pub(super) const PAW: Rgb = [255, 134, 164];
const PAW_SHADE: Rgb = [214, 84, 124];
const SHIRT: Rgb = [38, 36, 52];
pub(super) const LENS: Rgb = [196, 236, 255];
const EARTH: Rgb = [134, 92, 62];
const EARTH_LIGHT: Rgb = [168, 122, 84];
const EARTH_DARK: Rgb = [96, 62, 46];
const HOLE: Rgb = [40, 24, 30];
/// Its tears: the water, its light and its shade.
const TEAR: Rgb = [120, 206, 255];
const SHINE: Rgb = [226, 246, 255];
const DEEP: Rgb = [30, 96, 190];
/// The cards: their face, their edge and their light, yellow and red.
const CARDS: [[Rgb; 3]; 2] = [
    [[255, 220, 48], [200, 140, 16], [255, 244, 150]],
    [[238, 44, 52], [150, 16, 40], [255, 132, 124]],
];

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn lerp(a: P2, b: P2, u: f64) -> P2 {
    (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
}

/// Seconds the mole takes to come up and to go, and the card from its top to the enemy.
const UP: f64 = 0.16;
const DOWN: f64 = 0.2;
const SWAT: f64 = 0.13;
/// How long the card lies on the enemy, and how long it takes to go.
const LIES: f64 = 0.42;
const OFF: f64 = 0.16;

/// The cards that are out at `t` (their moles with them).
fn out(show: &Show, t: f64) -> impl Iterator<Item = &Card> {
    show.cards.iter().filter(move |c| t >= c.t - 0.06 && t < c.gone + 0.3)
}

/// The moles among the balls: where on the floor, and what to draw.
pub(super) fn moles(show: &Show, f: &FrameCtx<'_>, t: f64) -> Vec<(W2, Lay)> {
    out(show, t)
        .chain(spot::referee(show, t).as_ref())
        .map(|c| (c.mole, mole(f, c, t)))
        .collect()
}

/// Lays what `g` draws on `l`, with a dark edge `n` pixels wide and the white one.
fn stamp(l: &mut Lay, c: P2, n: i32, g: impl FnOnce(&mut Lay)) {
    let mut s = Lay::round(c, 60.0, 60.0);
    g(&mut s);
    l.lay(&s.ink(n));
}

/// How far the mole is out of its hole, and its hill out of the floor.
fn risen(c: &Card, t: f64) -> (f64, f64) {
    let up = ss(c.t, c.t + UP, t) * (1.0 - ss(c.gone - DOWN, c.gone, t));
    let hill = ss(c.t - 0.06, c.t + 0.06, t) * (1.0 - ss(c.gone + 0.1, c.gone + 0.3, t));
    (up, hill)
}

/// The angle of its raised arm on the screen: 0 along the floor, 1 straight up.
fn arm(c: &Card, t: f64) -> f64 {
    ss(c.up - 0.14, c.up, t) * (1.0 - ss(c.slap - SWAT, c.slap, t))
}

fn hand(m: P2, c: &Card, t: f64, side: f64) -> P2 {
    let u = arm(c, t);
    let swat = ss(c.slap - SWAT, c.slap, t);
    // up beside its head; toward the enemy as it swats
    let rest = (m.0 + 17.0 * side, m.1 + 6.0);
    let high = (m.0 + 20.0 * side, m.1 - 30.0);
    let hit = (m.0 + 32.0 * side, m.1 - 8.0);
    if swat > 0.0 {
        lerp(high, hit, swat)
    } else {
        lerp(rest, high, u)
    }
}

/// Which side of the mole the enemy is on.
fn side(f: &FrameCtx<'_>, c: &Card) -> f64 {
    if screen(f.cam, c.foe, 0.0).0 >= screen(f.cam, c.mole, 0.0).0 {
        1.0
    } else {
        -1.0
    }
}

fn mole(f: &FrameCtx<'_>, c: &Card, t: f64) -> Lay {
    let g = screen(f.cam, c.mole, 0.0);
    let s = side(f, c);
    let (up, hill) = risen(c, t);
    let mut l = Lay::round(g, 70.0, 80.0);
    // the hill, and the hole in it
    stamp(&mut l, g, 2, |l| {
        l.oval((g.0, g.1 + 2.0), 28.0 * hill, 11.0 * hill, 0.0, EARTH);
        l.oval(
            (g.0 - 15.0 * hill, g.1 - 1.0),
            11.0 * hill,
            7.0 * hill,
            0.0,
            EARTH_LIGHT,
        );
        l.oval((g.0 + 16.0 * hill, g.1), 10.0 * hill, 7.0 * hill, 0.0, EARTH_DARK);
    });
    l.oval((g.0, g.1 - 1.0), 18.0 * hill, 6.5 * hill, 0.0, HOLE);
    if up <= 0.01 {
        return l;
    }
    // a little hop as it comes up, a nod as it whistles
    let hop = 4.0 * dmath::sin(PI * ((t - c.t) / (1.8 * UP)).clamp(0.0, 1.0));
    let m = (g.0, g.1 - 15.0 + 48.0 * (1.0 - up) - hop);
    let mut b = Lay::round(m, 60.0, 70.0);
    stamp(&mut b, m, 2, |l| {
        // the shirt, its collar
        l.oval((m.0, m.1 + 10.0), 14.5, 19.0, 0.0, SHIRT);
        l.poly(
            &[
                (m.0 - 7.0, m.1 - 6.0),
                (m.0 + 7.0, m.1 - 6.0),
                (m.0 + 1.5, m.1 + 4.0),
                (m.0 - 1.5, m.1 + 4.0),
            ],
            WHITE,
        );
    });
    stamp(&mut b, m, 2, |l| {
        for e in [-1.0, 1.0] {
            l.disc((m.0 + 10.0 * e, m.1 - 27.0), 4.4, FUR_SHADE);
        }
        l.oval((m.0, m.1 - 16.0), 15.5, 13.5, 0.0, FUR_SHADE);
        l.oval((m.0 - 1.0, m.1 - 17.5), 14.0, 11.6, 0.0, FUR);
        l.oval((m.0 + 4.0 * s, m.1 - 9.0), 9.0, 6.0, 0.0, FUR);
    });
    // thick glasses: two huge lenses with a pinprick of an eye in each
    let look = 1.6 * s;
    for e in [-1.0, 1.0] {
        let q = (m.0 + 7.2 * e + 1.5 * s, m.1 - 18.0);
        b.disc(q, 7.4, INK);
        b.disc(q, 5.8, LENS);
        b.disc((q.0 - 2.0, q.1 - 2.0), 1.7, WHITE);
        b.disc((q.0 + look, q.1 + 0.6), 1.7, INK);
    }
    b.oval((m.0 + 9.0 * s, m.1 - 8.6), 5.2, 4.2, 0.0, INK);
    b.oval((m.0 + 9.0 * s, m.1 - 8.6), 4.0, 3.0, 0.0, PAW);
    // the whistle, in its mouth while it blows
    let blows = t < c.t + 0.45;
    if blows {
        let q = (m.0 + 9.0 * s, m.1 - 1.0);
        stamp(&mut b, q, 1, |l| {
            l.disc((q.0 + 1.0 * s, q.1 + 1.0), 3.6, [232, 48, 60]);
            l.line(&[(q.0, q.1 - 1.0), (q.0 + 9.0 * s, q.1 - 2.0)], 3.4, [232, 48, 60]);
        });
        if t > c.t + 0.04 && ((t - c.t) / 0.07) as i64 % 2 == 0 {
            for a in [-0.55, 0.0, 0.55] {
                let (x, y) = (dmath::cos(a) * s, dmath::sin(a));
                let o = (q.0 + 12.0 * s, q.1 - 2.0);
                let mut d = Lay::round(o, 26.0, 26.0);
                d.line(
                    &[(o.0 + 6.0 * x, o.1 + 6.0 * y), (o.0 + 15.0 * x, o.1 + 15.0 * y)],
                    2.6,
                    [255, 232, 90],
                );
                d.edge(1, INK);
                b.lay(&d);
            }
        }
    }
    // the other arm on its hip
    stamp(&mut b, m, 2, |l| {
        l.line(
            &[
                (m.0 - 11.0 * s, m.1 + 2.0),
                (m.0 - 19.0 * s, m.1 + 7.0),
                (m.0 - 13.0 * s, m.1 + 12.0),
            ],
            7.0,
            SHIRT,
        );
        l.oval((m.0 - 12.0 * s, m.1 + 12.0), 5.0, 4.4, 0.0, PAW);
    });
    b.above(g.1 + 1.0);
    l.lay(&b);
    // the near rim of the hill
    stamp(&mut l, g, 1, |l| {
        l.arc(
            (g.0, g.1 + 1.0),
            20.0 * hill,
            6.5 * hill,
            0.12 * PI,
            0.88 * PI,
            5.0,
            EARTH,
        );
    });
    l
}

/// The corners of a card `w` wide and `h` high round `c`, turned by `deg`, narrower at the top; and the same without its corners' tips.
fn corners(c: P2, w: f64, h: f64, deg: f64, sy: f64) -> Vec<P2> {
    const CUT: f64 = 0.09;
    let b = Board::new(c, 1.0, deg, false);
    let (x, y) = (0.5 * w, 0.5 * h * sy);
    let (cx, cy) = (CUT * w, CUT * w * sy);
    b.all(&[
        (-x + cx, -y),
        (x - cx, -y),
        (x, -y + cy),
        (x, y - cy),
        (x - cx, y),
        (-x + cx, y),
        (-x, y - cy),
        (-x, -y + cy),
    ])
}

/// The card and the arm that holds it, over the balls: nothing covers it.
fn card(f: &FrameCtx<'_>, c: &Card, foe: P2, t: f64) -> Option<Lay> {
    if t < c.up - 0.14 || t >= c.slap + LIES + OFF && t >= c.gone {
        return None;
    }
    let s = side(f, c);
    let g = screen(f.cam, c.mole, 0.0);
    let (up, _) = risen(c, t);
    let m = (g.0, g.1 - 15.0 + 48.0 * (1.0 - up));
    let h = hand(m, c, t, s);
    let k = if c.red { 1.5 } else { 1.0 };
    let (w, hi) = (62.0 * k, 78.0 * k);
    let paint = CARDS[usize::from(c.red)];
    // up: standing on its hand; swat: over and flat on them
    let held = (h.0 + 2.0 * s, h.1 - 0.5 * hi - 2.0);
    let swat = ((t - (c.slap - SWAT)) / SWAT).clamp(0.0, 1.0);
    // it leans back before it comes down
    let lean = -16.0 * ss(c.slap - SWAT - 0.16, c.slap - SWAT, t) * (1.0 - swat);
    let grow = ss(c.up - 0.14, c.up, t);
    let mut l = Lay::round(lerp(held, foe, 0.5), 190.0, 190.0);
    let (at, deg, sy, sx) = if t < c.slap - SWAT {
        // it comes up from behind the mole, and trembles there with pride
        let y = (1.0 - grow) * 46.0;
        let tremble = 1.2 * dmath::sin((t - c.up) * 40.0) * dmath::exp(-(t - c.up).max(0.0) * 6.0) * 4.0;
        (
            (held.0 + lean * 0.5 * s, held.1 + y),
            (7.0 + tremble) * s + lean * s,
            0.35 + 0.65 * grow,
            1.0,
        )
    } else if t < c.slap {
        let q = lerp(held, foe, swat * swat);
        (
            (q.0, q.1 - 16.0 * dmath::sin(PI * swat)),
            (7.0 + 40.0 * swat) * s,
            1.0 - 0.35 * dmath::sin(PI * swat),
            1.0,
        )
    } else {
        // flat on them; then it is taken off by a corner
        let dt = t - c.slap;
        let off = ss(LIES, LIES + OFF, dt);
        let flat = 1.0 + 0.12 * dmath::exp(-dt * 16.0);
        (
            (foe.0 + 30.0 * off * s, foe.1 - 46.0 * off),
            (-9.0 - 60.0 * off) * s,
            0.9 / flat,
            flat * (1.0 - 0.9 * off),
        )
    };
    let mut p = Lay::round(at, 0.8 * hi, 0.8 * hi);
    let thick = 5.0;
    p.poly(&corners((at.0, at.1 + thick), w * sx, hi, deg, sy), paint[1]);
    p.poly(&corners(at, w * sx, hi, deg, sy), paint[2]);
    p.poly(
        &corners((at.0 + 1.6, at.1 + 1.8), w * sx - 5.0, hi - 5.0, deg, sy),
        paint[0],
    );
    let dt = t - c.slap;
    if c.hit && (0.0..LIES).contains(&dt) {
        // somebody is under it
        p.arc((at.0, at.1 + 4.0), 23.0, 19.0, 1.06 * PI, 1.94 * PI, 4.0, paint[2]);
        p.arc(
            (at.0 + 1.0, at.1 + 6.0),
            23.0,
            19.0,
            0.06 * PI,
            0.94 * PI,
            3.4,
            paint[1],
        );
    }
    if t < c.slap + LIES + OFF {
        l.lay(&p.ink(3));
    }
    if (0.0..0.2).contains(&dt) {
        // SLAP: short lines all round it
        let mut q = Lay::round(foe, 150.0, 150.0);
        let go = 8.0 + 60.0 * dt;
        for i in 0..10 {
            let a = PI * (0.1 + f64::from(i) / 5.0);
            let (x, y) = (dmath::cos(a), dmath::sin(a));
            let far = 1.0 / dmath::hypot(x / (0.5 * w), y / (0.5 * hi)) + go;
            let e = |r: f64| (foe.0 + x * r, foe.1 + y * r);
            q.line(&[e(far), e(far + 15.0 * (1.0 - dt / 0.2) + 3.0)], 3.4, WHITE);
        }
        q.edge(2, INK);
        l.lay(&q);
    }
    // the arm in front of it all
    if up > 0.5 && t < c.gone - DOWN {
        let mut a = Lay::round(m, 70.0, 80.0);
        a.line(&[(m.0 + 11.0 * s, m.1 + 1.0), h], 7.0, SHIRT);
        let mut a = a.ink(2);
        let mut q = Lay::round(h, 20.0, 20.0);
        q.oval((h.0, h.1 + 1.0), 7.0, 6.2, 0.0, PAW_SHADE);
        q.oval(h, 6.4, 5.4, 0.0, PAW);
        for i in [-1.0, 0.0, 1.0] {
            q.rod((h.0 + 3.4 * i, h.1 - 3.0), (h.0 + 4.2 * i, h.1 - 8.0), 1.6, 1.0, WHITE);
        }
        a.lay(&q.ink(2));
        l.lay(&a);
    }
    Some(l)
}

fn cards(show: &Show, f: &FrameCtx<'_>, t: f64) -> Vec<Lay> {
    let foe = &f.fs[1 - show.k];
    out(show, t)
        .filter_map(|c| {
            // (the one for itself comes when it lies there)
            let (at, lift) = if c.mine || t >= c.slap {
                (c.foe, 0.0)
            } else {
                (foe.p, foe.lift)
            };
            card(f, c, screen(f.cam, at, R + lift), t)
        })
        .collect()
}

/// On the canvas: the puddle, and the earth the mole throws up.
pub(super) fn floor(show: &Show, p: &PictureCtx, f: &FrameCtx<'_>, t: f64, arr: &mut Img<f32>) {
    puddle(show, p, f, t, arr);
    for c in &show.cards {
        puff(f.cam, c.mole, t - c.t, 1.2, arr);
        if c.hit {
            puff(f.cam, c.foe, t - c.slap, if c.red { 2.2 } else { 1.7 }, arr);
        }
    }
}

/// Over the picture: the card, and the tears.
pub(super) fn over(show: &Show, f: &FrameCtx<'_>, img: &mut Pic, t: f64) {
    for l in cards(show, f, t) {
        l.on(img, 1.0);
    }
    tears(show, f, img, t);
}

/// The pixels no HP ring may be drawn over.
pub(super) fn covers(show: &Show, f: &FrameCtx<'_>, t: f64) -> Vec<usize> {
    cards(show, f, t).iter().flat_map(Lay::covers).collect()
}

/// How it cries at `t`: how hard (0 to 1), and how far the fountains have come out (they come in a gush on every beat, each harder than the
/// one before; the less it was touched, the harder).
fn weeps(show: &Show, t: f64) -> Option<(f64, f64)> {
    let d = show.dives.iter().rev().find(|d| d.t <= t)?;
    let i = ((t - d.ow) / show.beat).floor();
    let from = d.ow + i * show.beat;
    let more = if d.once {
        i < 1.0
    } else {
        i < 3.0 && from <= d.lies - 0.3 * show.beat
    };
    if i < 0.0 || !more {
        return None;
    }
    let u = (t - from) / show.beat;
    let hard = i + f64::from(d.loud) + if d.touched { 0.0 } else { 1.0 };
    Some((
        (hard / 3.0).min(1.0),
        ss(0.0, 0.16, u) * (1.0 - 0.55 * ss(0.55, 1.0, u)),
    ))
}

/// Two fountains of tears out of its eyes, wherever it is just then.
fn tears(show: &Show, f: &FrameCtx<'_>, img: &mut Pic, t: f64) {
    let Some((hard, out)) = weeps(show, t) else { return };
    let me = &f.fs[show.k];
    let c = screen(f.cam, me.p, R + me.lift);
    let s = me.scale;
    let (wide, high) = ((30.0 + 26.0 * hard) * s, (17.0 + 27.0 * hard) * s);
    let mut l = Lay::round(c, wide + 44.0 * s, high + 64.0 * s);
    let mut light = Lay::round(c, wide + 44.0 * s, high + 64.0 * s);
    for sd in [-1.0, 1.0] {
        let eye = (c.0 + 11.0 * sd * s, c.1 - 6.0 * s);
        // up out of the corner of the eye, over, and down to the floor beside it
        let at = |u: f64, k: f64| {
            (
                eye.0 + sd * wide * k * u,
                eye.1 - 4.0 * high * k * u * (1.0 - u) + 32.0 * s * u * u,
            )
        };
        // two jets, the inner one lower: whole where they leave the eye, and drops from the top of the arc on
        for (k, w, late) in [(1.0, 1.7 + 0.9 * hard, 0.0), (0.62, 1.2 + 0.6 * hard, 0.37)] {
            let whole = 0.5 * out;
            let n = 10;
            for i in 0..n {
                let (u, v) = (
                    whole * f64::from(i) / f64::from(n),
                    whole * f64::from(i + 1) / f64::from(n),
                );
                l.rod(at(u, k), at(v, k), w * s, w * s, TEAR);
                light.line(&[at(u, k), at(v, k)], 0.8 * w * s, SHINE);
            }
            for i in 0..6 {
                let v = (2.6 * t + late + f64::from(i) / 6.0).fract();
                let u = whole + (out - whole) * v;
                if out - whole < 0.08 {
                    continue;
                }
                let (q, on) = (at(u, k), at(u + 0.05, k));
                // a drop: round in front, a tail behind
                let r = (1.7 + 1.3 * hard) * (if i % 2 == 0 { 1.0 } else { 0.75 }) * s;
                l.rod(q, on, 0.45 * r, r, TEAR);
                light.disc((on.0 - 0.35 * r, on.1 - 0.4 * r), 0.42 * r, SHINE);
            }
        }
    }
    l.edge(1, DEEP);
    l.lay(&light);
    l.on(img, 1.0);
}

/// On the canvas: the puddle it cries, bigger with every gush, dry again soon after.
fn puddle(show: &Show, p: &PictureCtx, f: &FrameCtx<'_>, t: f64, arr: &mut Img<f32>) {
    const DRY: f64 = 1.1;
    let Some(d) = show.dives.iter().rev().find(|d| d.ow <= t) else {
        return;
    };
    let ends = if d.once { d.ow + show.beat } else { d.lies.max(d.ow) };
    if t > ends + DRY {
        return;
    }
    // (it stays where the drum lay last)
    let at = if d.once || t < ends {
        f.fs[show.k].p
    } else {
        p.run.p(p.sim_i(ends), show.k)
    };
    let g = screen(f.cam, at, 0.0);
    let full = ss(d.ow, ends.max(d.ow + 0.3), t) * (1.0 - ss(ends, ends + DRY, t));
    if full < 0.03 {
        return;
    }
    let big = (22.0 + 30.0 * full) * (0.6 + 0.4 * full);
    let mut l = Lay::round(g, big + 14.0, 0.6 * big + 10.0);
    for (x, y, k) in [
        (0.0, 0.0, 1.0),
        (-0.62, 0.14, 0.46),
        (0.66, -0.1, 0.42),
        (0.3, 0.3, 0.4),
    ] {
        l.oval((g.0 + x * big, g.1 + y * big), k * big, 0.46 * k * big, 0.0, TEAR);
    }
    l.edge(1, DEEP);
    l.oval((g.0 - 0.45 * big, g.1 - 0.16 * big), 0.2 * big, 0.06 * big, 0.0, SHINE);
    l.on(arr, 0.85 * full.min(0.5) * 2.0);
}
