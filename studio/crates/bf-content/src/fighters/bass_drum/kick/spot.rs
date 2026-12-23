//! SUDDEN DEATH in the picture: grass rolls out over the ring, the drum behind the ropes with a boot that grows and turns to gold, the frozen kick, the
//! hole in the net, and the word with the hole in it that the enemy falls into.

use bf_core::dmath::{self, PI};
use bf_picture::camera::V3;
use bf_picture::config::W;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{A, R_BALL as R};

use super::body::{RP, heads, screen};
use super::goal::{HIGH, floor as at_goal};
use super::lay::{INK, Lay, Rgb, WHITE, star};
use super::play::puff;
use super::show::{Card, Penalty, Show, W2, ud};

const YELLOW: Rgb = [255, 212, 56];
const GRASS: [V3; 2] = [[62.0, 150.0, 62.0], [44.0, 124.0, 52.0]];
const LINE: V3 = [240.0, 250.0, 240.0];
/// The roll of grass: its light, its dark and the earth inside it.
const ROLL: [Rgb; 3] = [[104, 206, 88], [44, 122, 50], [122, 84, 56]];
/// Seconds the grass takes to be rolled up again.
const AWAY: f64 = 0.4;
/// Seconds they take from the spot to the net, and from there over the stands.
const TO_NET: f64 = 0.1;
const OVER: f64 = 0.42;
const TWINKLE: f64 = 0.3;

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// The penalty whose grass lies (or is rolled out or up) at `t`, and up to where along z: it covers what is nearer to us than that.
fn turf(show: &Show, t: f64) -> Option<(&Penalty, f64)> {
    let q = show.pens.iter().find(|q| t >= q.grass.0 && t < q.end + AWAY)?;
    let out = ss(q.grass.0, q.grass.1, t) * (1.0 - ss(q.end, q.end + AWAY, t));
    Some((q, A - 2.0 * A * out))
}

/// Whether the grass hides the canvas.
pub(super) fn hides(show: &Show, t: f64) -> bool {
    turf(show, t).is_some_and(|(_, z)| z < -0.99 * A)
}

/// The grass on the canvas, lit by the ring's lights (never so little that it is not green).
pub(super) fn paint(show: &Show, c: &CanvasCtx<'_>, t: f64, col: &mut [V3], ic: &[V3]) {
    let Some((q, front)) = turf(show, t) else { return };
    let near = |v: f64, at: f64| (v - at).abs() < 0.05;
    for (j, px) in col.iter_mut().enumerate() {
        let (x, z) = (c.sxp[j], c.szp[j]);
        if z < front || x.abs() > A || z.abs() > A {
            continue;
        }
        let lum = (ic[j][0] + ic[j][1] + ic[j][2]) / 3.0;
        let light = (0.42 + 0.58 * lum).clamp(0.42, 1.12);
        let stripe = (((z + A) / 0.75).floor() as i64).rem_euclid(2) as usize;
        let box_big = (near(x.abs(), 2.7) && z < 0.95) || (near(z, 0.95) && x.abs() < 2.75);
        let box_small = (near(x.abs(), 1.75) && z < -1.9) || (near(z, -1.9) && x.abs() < 1.8);
        let arc = z > 0.95 && near(dmath::hypot(x, z - 0.35), 1.15);
        let spot = dmath::hypot(x - q.spot[0], z - q.spot[1]) < 0.13;
        let edge = near(x.abs(), 2.93) || near(z.abs(), 2.93);
        let base = if box_big || box_small || arc || spot || edge {
            LINE
        } else {
            GRASS[stripe]
        };
        *px = base.map(|v| v * light);
    }
}

/// On the canvas under everything: the roll of grass, dust where the letters and the enemy come down.
pub(super) fn floor(show: &Show, f: &FrameCtx<'_>, t: f64, arr: &mut Img<f32>) {
    if let Some((_, z)) = turf(show, t)
        && z > -0.99 * A
        && z < 0.99 * A
    {
        let r = 0.10 + 0.22 * (z + A) / (2.0 * A);
        let q = |x: f64, h: f64| screen(f.cam, [x, z], h);
        let mut l = Lay::frame();
        let w = r * 38.0;
        let (a, b) = (q(-A, r), q(A, r));
        l.rod(a, b, w, w, ROLL[1]);
        l.rod((a.0, a.1 - 0.3 * w), (b.0, b.1 - 0.3 * w), 0.6 * w, 0.6 * w, ROLL[0]);
        l.disc(b, 0.8 * w, ROLL[2]);
        l.disc(b, 0.45 * w, ROLL[1]);
        l.ink(2).on(arr, 1.0);
    }
    for q in &show.pens {
        puff(f.cam, q.at, t - q.the_o, 2.4, arr);
        puff(f.cam, q.spot, t - q.gone, 2.0, arr);
    }
}

/// The referee, for the whistle.
pub(super) fn referee(show: &Show, t: f64) -> Option<Card> {
    let q = show
        .pens
        .iter()
        .find(|q| t >= q.whistle - 0.06 && t < q.whistle + 2.0 * show.beat)?;
    Some(Card {
        t: q.whistle,
        mole: ud(1.9, 0.7),
        foe: ud(0.0, 0.0),
        up: 1e9,
        slap: 1e9,
        red: false,
        gone: q.whistle + 1.5 * show.beat,
        hit: false,
        mine: false,
    })
}

/// The boot at `t`: how many times as big as usual, and how far it is gold.
pub(super) fn boot(show: &Show, t: f64) -> (f64, f64) {
    const SIZES: [f64; 4] = [1.0, 1.7, 2.5, 3.5];
    let Some(q) = show.penalty(t) else { return (1.0, 0.0) };
    let mut k = 1.0;
    let mut gold = 0.0;
    for (i, &g) in q.grow.iter().enumerate() {
        if t >= g {
            let dt = t - g;
            let over = 0.18 * dmath::exp(-dt * 11.0) * dmath::sin(dt * 34.0);
            k = SIZES[i] + (SIZES[i + 1] - SIZES[i]) * (ss(0.0, 0.1, dt) + over);
            gold = (i as f64 + ss(0.0, 0.1, dt)) / 3.0;
        }
    }
    // and small again once they are gone
    let back = ss(q.gone + 0.1, q.gone + 0.3, t);
    (k + (1.0 - k) * back, gold * (1.0 - back))
}

/// Whether everything stands still: the boot is at the ball, and nothing happens for a whole beat.
pub(super) fn frozen(show: &Show, t: f64) -> bool {
    show.penalty(t).is_some_and(|q| t >= q.kick && t < q.gone)
}

/// What it does to the enemy's ball.
pub(super) fn state(show: &Show, st: &mut BallState, t: f64) {
    let Some(q) = show.penalty(t) else { return };
    if frozen(show, t) {
        (st.sx, st.sy) = (Some(0.78), Some(1.16));
        st.lift = 0.25;
    } else if t >= q.gone && t < q.gone + TO_NET {
        let u = (t - q.gone) / TO_NET;
        let to = at_goal(1, 0.0, 0.5);
        st.p = [q.spot[0] + (to[0] - q.spot[0]) * u, q.spot[1] + (to[1] - q.spot[1]) * u];
        st.lift = 0.25 + 0.7 * u;
        (st.sx, st.sy) = (Some(0.9), Some(1.12));
    } else if t >= q.gone && t < q.the_o - 0.7 * show.beat {
        st.vis = false;
    } else if t >= q.the_o && t < q.the_o + 0.3 {
        let k = 0.26 * dmath::exp(-(t - q.the_o) * 12.0) * dmath::cos((t - q.the_o) * 30.0);
        (st.sx, st.sy) = (Some(1.0 + k), Some(1.0 - k));
    }
}

/// The hole in the net: along the goal, how high, how big.
pub(super) fn hole(show: &Show, t: f64) -> Option<(f64, f64, f64)> {
    let q = show.pens.iter().find(|q| t >= q.gone + TO_NET && t < q.end)?;
    let dt = t - q.gone - TO_NET;
    Some((0.0, 0.5 * HIGH, 25.0 * (1.0 + 0.3 * dmath::exp(-dt * 14.0))))
}

/// Behind the enemy as the giant boot is at them.
pub(super) fn bang(show: &Show, f: &FrameCtx<'_>, t: f64) -> Option<Lay> {
    let q = show.penalty(t)?;
    if t < q.kick || t >= q.gone + 0.12 {
        return None;
    }
    let w = heads(f.cam, q.spot, [0.0, -1.0]);
    let c = screen(f.cam, q.spot, R);
    let c = (c.0 + 16.0 * w.0, c.1 + 16.0 * w.1);
    // it jumps out, and then nothing moves
    let k = ss(0.0, 0.07, t - q.kick);
    let out = 40.0 + 58.0 * k;
    let mut l = Lay::round(c, 116.0, 116.0);
    l.poly(&star(c, out, 0.62 * out, 12, 0.13), WHITE);
    let mut l = l.ink(3);
    l.poly(&star(c, 0.86 * out, 0.54 * out, 12, 0.13), YELLOW);
    let open = ss(q.gone, q.gone + 0.12, t);
    if open > 0.0 {
        l.hole(&star(c, 1.1 * out * open, 0.8 * out * open, 12, 0.3));
    }
    Some(l)
}

/// Over the picture: where the ball goes, the enemy as a speck over the stands, and the word.
pub(super) fn over(show: &Show, p: &PictureCtx, f: &FrameCtx<'_>, img: &mut Pic, t: f64) {
    let Some(q) = show.pens.iter().rev().find(|q| t >= q.whistle) else {
        return;
    };
    there(show, f, q, img, t);
    speck(show, p, f, q, img, t);
    word(f, q, img, t);
}

/// The referee whistles for the spot: an arrow hops over it, twice a beat.
fn there(show: &Show, f: &FrameCtx<'_>, q: &Penalty, img: &mut Pic, t: f64) {
    let (dt, long) = (t - q.whistle, 2.0 * show.beat);
    if !(0.0..long).contains(&dt) || q.grass.0 >= super::show::LATER {
        return;
    }
    let g = screen(f.cam, q.spot, 0.0);
    let hop = 13.0 * dmath::sin(2.0 * PI * dt / show.beat).abs();
    let k = ss(0.0, 0.08, dt) * (1.0 - ss(long - 0.12, long, dt));
    let y = g.1 - 8.0 - hop;
    let at = |x: f64, h: f64| (g.0 + x * k, y - h * k);
    let mut l = Lay::round((g.0, y - 24.0), 34.0, 40.0);
    l.poly(
        &[
            at(0.0, 0.0),
            at(19.0, 21.0),
            at(8.5, 21.0),
            at(8.5, 44.0),
            at(-8.5, 44.0),
            at(-8.5, 21.0),
            at(-19.0, 21.0),
        ],
        YELLOW,
    );
    l.ink(3).on(img, 1.0);
}

/// They are gone: smaller and smaller over the stands, and a last twinkle.
fn speck(show: &Show, p: &PictureCtx, f: &FrameCtx<'_>, q: &Penalty, img: &mut Pic, t: f64) {
    let dt = t - q.gone - TO_NET;
    if !(0.0..OVER + TWINKLE).contains(&dt) {
        return;
    }
    let from = screen(f.cam, at_goal(1, 0.0, 0.5), 1.4);
    let to = (316.0, 116.0);
    let u = (dt / OVER).min(1.0);
    let c = (
        from.0 + (to.0 - from.0) * u,
        from.1 + (to.1 - from.1) * u - 34.0 * dmath::sin(PI * u),
    );
    if dt < OVER {
        let r = RP * (1.0 - 0.88 * u);
        let mut l = Lay::round(c, r + 5.0, r + 5.0);
        l.disc(c, r, p.col[1 - show.k].map(|v| v.clamp(0.0, 255.0) as u8));
        l.disc(c, 0.78 * r, WHITE);
        for i in 0..5 {
            super::play::patch(
                &mut l,
                c,
                2.0 * PI * f64::from(i) / 5.0 + 9.0 * u,
                0.8 * r,
                r / RP,
                (1.0, 1.0),
            );
        }
        l.only_in(c, r, r);
        l.ink(1).on(img, 1.0);
    } else {
        let v = (dt - OVER) / TWINKLE;
        let r = 17.0 * dmath::sin(PI * v);
        let mut l = Lay::round(to, 24.0, 24.0);
        l.poly(&star(to, r, 0.22 * r, 4, 0.0), WHITE);
        l.on(img, 1.0);
    }
}

/// How big the letters are, and the slots of G O O O (the enemy) A L, in pixels.
const K: i32 = 6;
const SLOT: f64 = 36.0;
const BALL: f64 = 66.0;

/// G O O O _ A L, a letter on each stroke, and the hole in it for the enemy.
fn word(f: &FrameCtx<'_>, q: &Penalty, img: &mut Pic, t: f64) {
    if t < q.word {
        return;
    }
    let o = screen(f.cam, q.at, R);
    let hit = t - q.the_o;
    for (i, ch) in "GOOOAL".chars().enumerate() {
        let from = q.word + (q.the_o - q.word) * 0.16 * i as f64;
        let dt = t - from;
        if dt < 0.0 {
            break;
        }
        let x = if i < 4 {
            o.0 - 0.5 * BALL - SLOT * (3.5 - i as f64)
        } else {
            o.0 + 0.5 * BALL + SLOT * (i as f64 - 3.5)
        };
        let side = if i < 4 { -1.0 } else { 1.0 };
        // it stamps itself down; they all jump when the O lands
        let k = if dt < 0.05 { K + 2 } else { K };
        let mut y = o.1;
        let mut x = x.clamp(18.0, W as f64 - 18.0);
        if hit >= 0.0 {
            let near = if i < 4 { 3.0 - i as f64 } else { i as f64 - 4.0 };
            let late = hit - 0.025 * near;
            y -= 9.0 * dmath::exp(-late.max(0.0) * 9.0) * dmath::sin(late.max(0.0) * 24.0).max(0.0) * 2.0;
            x += side * 3.0 * dmath::exp(-hit * 5.0);
        }
        // and drop out of the picture, one after the other
        let v = (t - q.fall - 0.05 * i as f64).max(0.0);
        y += 1500.0 * v * v;
        if y > 700.0 {
            continue;
        }
        let mut l = Lay::round((x, y), 40.0, 44.0);
        l.words(&ch.to_string(), (x, y), k, YELLOW);
        l.edge(3, INK);
        l.edge(1, WHITE);
        l.on(img, 1.0);
    }
}

/// Whether the floor point is outside the two near ropes.
pub(super) fn outside(p: W2) -> bool {
    p[0] > A + 0.05 || p[1] > A + 0.05
}
