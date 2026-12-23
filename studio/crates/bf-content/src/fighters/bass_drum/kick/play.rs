//! What a kick leaves in the picture: the chalked line it aims along, the bang behind the enemy, the net, the score plate, the number under it, and the
//! black patches that stick on the enemy's glass, two a goal, until it is a football.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::bold::px::Surface;
use bf_picture::camera::Cam;
use bf_picture::img::Img;
use bf_picture::look::{FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};

use super::body::{RP, STOP, heads, screen};
use super::goal::{GoalNow, along};
use super::lay::{INK, Lay, P2, Rgb, WHITE, mix, star};
use super::show::{Do, Show, W2};
use super::spot;

const YELLOW: Rgb = [255, 212, 56];
const ORANGE: Rgb = [255, 128, 48];
const CHALK: Rgb = [246, 246, 252];
const DUST: Rgb = [226, 220, 238];
const PATCH: Rgb = [30, 26, 40];

/// Seconds a goal takes to drop in, and to hop out.
const DROP: f64 = 0.3;
const HOP: f64 = 0.28;

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// The goals of this moment: the one that stands, and the one that is on its way out.
pub(super) fn goals(show: &Show, t: f64) -> Vec<GoalNow> {
    let mut out = Vec::new();
    for (i, g) in show.goals.iter().enumerate() {
        let next = show.goals.get(i + 1);
        let from = g.lands - DROP;
        if t < from {
            continue;
        }
        // it hops out when the next one is asked for (at the latest when that one comes)
        let leaves = next.map_or(show.ends.home, |n| n.t);
        let same = next.is_some_and(|n| n.end == g.end);
        if t >= leaves + if same { 0.0 } else { HOP } {
            continue;
        }
        let mut now = GoalNow {
            end: g.end,
            half: g.half,
            up: 0.0,
            squash: 0.0,
            bulge: None,
            hole: None,
            shake: 0.0,
        };
        let since = t - g.lands;
        if since < 0.0 {
            let u = -since / DROP;
            now.up = 11.0 * u * (0.4 + 0.6 * u);
        } else if since < 0.35 {
            // it lands on its feet, gives, and springs back
            now.squash = 0.16 * dmath::exp(-since * 12.0) * dmath::cos(since * 34.0);
        }
        if t > leaves {
            let u = (t - leaves) / HOP;
            now.up = 11.0 * u * u;
        }
        if since >= 0.0 {
            hits(show, &mut now, t);
        }
        out.push(now);
    }
    out
}

/// What the ball does to the goal: the net bulges and sways after it, the post trembles.
fn hits(show: &Show, g: &mut GoalNow, t: f64) {
    if let Some((dt, m)) = Show::last(&show.ins, t, 1.6)
        && m.n == g.end as i64
    {
        let u = along(g.end, m.at);
        let held = show.outs.iter().find(|o| o.t > m.t).map_or(m.t + 0.9, |o| o.t);
        let d = if t < held {
            0.95 * (1.0 - dmath::exp(-dt * 26.0)) * (1.0 - 0.22 * dmath::exp(-dt * 7.0) * dmath::sin(dt * 24.0))
        } else {
            let v = t - held;
            0.95 * dmath::exp(-v * 7.0) * dmath::cos(v * 26.0)
        };
        g.bulge = Some((u, 0.95, d));
    }
    g.hole = spot::hole(show, t).filter(|_| g.end == 1);
    if let Some((dt, _)) = Show::last(&show.posts, t, 0.7) {
        g.shake += 2.6 * dmath::exp(-dt * 6.0) * dmath::sin(dt * 95.0);
    }
}

/// The kick that has the enemy in the air at `t`, and how long already.
fn kicked(show: &Show, t: f64, back: f64) -> Option<(f64, usize)> {
    let i = show.kicks.iter().rposition(|k| k.t <= t + 1e-6)?;
    let dt = t - show.kicks[i].t;
    (dt < back).then_some((dt, i))
}

/// What a kick does to the enemy's ball: squeezed along the way as the boot meets it, long as it flies.
pub(super) fn enemy(show: &Show, st: &mut BallState, t: f64) {
    if let Some((dt, i)) = kicked(show, t, 0.42) {
        let w = show.kicks[i].way;
        // across the screen or up it
        let x = (w[0] - w[1]).abs() / 1.42;
        let (thin, wide) = (0.7, 1.2);
        if dt < STOP {
            st.sx = Some(thin * x + wide * (1.0 - x));
            st.sy = Some(wide * x + 0.74 * (1.0 - x));
        } else if show.height(1, t).is_some() {
            let k = 0.14 * (1.0 - ((dt - STOP) / 0.3).min(1.0));
            st.sx = Some(1.0 + k * (2.0 * x - 1.0));
            st.sy = Some(1.0 - k * (2.0 * x - 1.0));
        }
    }
    if let Some((dt, _)) = Show::last(&show.ins, t, 0.3) {
        let k = 0.2 * dmath::exp(-dt * 9.0);
        st.sx = Some(1.0 + k);
        st.sy = Some(1.0 - k);
    }
    if let Some((dt, _)) = Show::last(&show.posts, t, 0.24) {
        let k = 0.32 * (1.0 - dt / 0.24);
        st.sx = Some(1.0 - k);
        st.sy = Some(1.0 + 0.7 * k);
    }
}

/// How far the enemy's instrument has tumbled round, in degrees.
pub(super) fn tumble(show: &Show, t: f64) -> f64 {
    let Some((dt, i)) = kicked(show, t, 0.75) else {
        return 0.0;
    };
    if show.height(1, t).is_none() {
        return 0.0;
    }
    let w = show.kicks[i].way;
    let hand = if w[0] - w[1] >= 0.0 { 1.0 } else { -1.0 };
    let v = ((dt - STOP) / 0.3).clamp(0.0, 1.0);
    // (it has gone all the way round when the net has it)
    hand * 360.0 * v
}

/// The bang behind the enemy as the boot meets it.
pub(super) fn bang(show: &Show, f: &FrameCtx<'_>, t: f64) -> Option<Lay> {
    let (dt, i) = kicked(show, t, 0.2)?;
    let k = show.kicks[i];
    let at = screen(f.cam, k.at, R + if k.over { f.fs[1 - show.k].lift } else { 0.0 });
    let w = heads(f.cam, k.at, k.way);
    let c = (at.0 + 14.0 * w.0, at.1 + 14.0 * w.1);
    let grow = if dt < 0.04 { 0.75 } else { 1.0 };
    let thin = 1.0 - ss(0.12, 0.2, dt);
    let mut l = Lay::round(c, 74.0, 74.0);
    let rot = 0.15 + 0.7 * i as f64;
    let out = 56.0 * grow;
    l.poly(&star(c, out, 0.62 * out, 9, rot), WHITE);
    let mut l = l.ink(2);
    l.poly(&star(c, 0.82 * out, 0.54 * out, 9, rot), YELLOW);
    if thin < 1.0 {
        // it opens from the middle
        l.hole(&star(
            c,
            0.98 * out * (1.0 - thin),
            0.68 * out * (1.0 - thin),
            9,
            rot + 0.2,
        ));
    }
    Some(l)
}

/// Black five-cornered patches on the enemy's glass, two for each goal.
pub(super) fn patches(show: &Show, f: &FrameCtx<'_>, foe: &BallState, t: f64) -> Option<Lay> {
    let goals = show.scores.iter().filter(|s| s.t <= t).count();
    // (a penalty makes a whole football of them)
    let goals = if show.penalty(t).is_some_and(|q| t >= q.grass.0) {
        3
    } else {
        goals
    };
    // (they fall off when both go home)
    if goals == 0 || t >= show.ends.home {
        return None;
    }
    let w = to_world(foe.p[0], foe.p[1], R + foe.lift);
    let c = f.cam.wp(&[w])[0];
    let r = R * f.cam.f / f.cam.depth(&[w])[0] * foe.scale;
    let (sx, sy) = (foe.sx.unwrap_or(1.0), foe.sy.unwrap_or(1.0));
    let c = (c.0, c.1 + r * (1.0 - sy));
    let turn = tumble(show, t).to_radians();
    let newest = show.scores.iter().rev().find(|s| s.t <= t).map_or(1.0, |s| t - s.t);
    let mut l = Lay::round(c, r * sx + 3.0, r * sy + 3.0);
    football(
        &mut l,
        c,
        goals,
        turn,
        r / RP,
        (sx, sy),
        1.0 + 0.9 * (1.0 - ss(0.0, 0.14, newest)),
    );
    l.only_in(c, (r - 1.6) * sx, (r - 1.6) * sy);
    Some(l)
}

/// The patches of `goals` goals round `c`, two each, five in all: turned by `turn`, `s` times as big as on a ball in the ring, the newest `new` times.
pub(super) fn football(l: &mut Lay, c: P2, goals: usize, turn: f64, s: f64, sq: P2, new: f64) {
    // (the lowest ones are beside the HP number)
    const ORDER: [usize; 5] = [1, 4, 0, 2, 3];
    let n = (2 * goals).min(ORDER.len());
    for (j, &q) in ORDER.iter().take(n).enumerate() {
        let big = if j + 2 >= n { new } else { 1.0 };
        patch(l, c, TAU * q as f64 / 5.0 - 0.5 * PI + turn, 17.8 * s, big * s, sq);
    }
}

/// One patch `far` from the middle `c` at the angle `a`: dark, with a thin white seam round it.
pub(super) fn patch(l: &mut Lay, c: P2, a: f64, far: f64, k: f64, (sx, sy): P2) {
    let (cs, sn) = (dmath::cos(a), dmath::sin(a));
    for (col, grow) in [(WHITE, 1.24), (PATCH, 1.0)] {
        let p: Vec<P2> = [(-9.0, 0.0), (-2.0, 7.6), (6.0, 5.2), (6.0, -5.2), (-2.0, -7.6)]
            .iter()
            .map(|&(x, y)| {
                let (x, y) = (far + x * k * grow, y * k * grow);
                (c.0 + sx * (x * cs - y * sn), c.1 + sy * (x * sn + y * cs))
            })
            .collect();
        l.poly(&p, col);
    }
}

/// On the canvas, under everything that stands: the chalked line of a shot, the dust of its feet, its own shadow's bits.
pub(super) fn floor(show: &Show, f: &FrameCtx<'_>, t: f64, arr: &mut Img<f32>) {
    if let Some(p) = show.plays.iter().rev().find(|p| p.t <= t)
        && t >= p.plant - 0.05
        && t < p.kick + 0.5
        && show.act(t).what != Do::Air
    {
        aim_line(
            f.cam,
            p.spot,
            p.aim,
            ss(p.plant - 0.05, p.plant + 0.2, t),
            1.0 - ss(p.kick + 0.2, p.kick + 0.5, t),
            arr,
        );
    }
    for q in &show.plays {
        puff(f.cam, q.spot, t - q.plant, 0.8, arr);
    }
    for g in show.goals.iter().skip(1) {
        for foot in (GoalNow {
            end: g.end,
            half: g.half,
            up: 0.0,
            squash: 0.0,
            bulge: None,
            hole: None,
            shake: 0.0,
        })
        .feet()
        {
            puff(f.cam, foot, t - g.lands, 1.3, arr);
        }
    }
    slide_track(show, f, t, arr);
}

/// White dashes from the ball to the goal, drawn as far as `u`, `a` of them left.
fn aim_line(cam: &Cam, from: W2, to: W2, u: f64, a: f64, arr: &mut Img<f32>) {
    if a <= 0.02 {
        return;
    }
    let d = [to[0] - from[0], to[1] - from[1]];
    let n = dmath::hypot(d[0], d[1]).max(1e-6);
    let mut l = Lay::frame();
    let mut x = 0.75;
    while x + 0.2 < (n - 0.1) * u {
        let q = |s: f64| screen(cam, [from[0] + d[0] / n * s, from[1] + d[1] / n * s], 0.0);
        l.line(&[q(x), q(x + 0.2)], 3.0, CHALK);
        x += 0.42;
    }
    l.edge(1, mix(INK, CHALK, 0.12));
    l.on(arr, a);
}

/// Dust thrown up at the floor point `q`, `dt` seconds ago.
pub(super) fn puff(cam: &Cam, q: W2, dt: f64, k: f64, arr: &mut Img<f32>) {
    const LIFE: f64 = 0.42;
    if !(0.0..LIFE).contains(&dt) {
        return;
    }
    let u = dt / LIFE;
    let c = screen(cam, q, 0.05);
    let mut l = Lay::round(c, 60.0 * k, 40.0 * k);
    for i in 0..6 {
        let a = TAU * f64::from(i) / 6.0 + 0.4;
        let far = k * (8.0 + 24.0 * (1.0 - (1.0 - u) * (1.0 - u)));
        let r = k * 5.0 * (1.0 - u);
        l.oval(
            (c.0 + far * dmath::cos(a), c.1 + 0.6 * far * dmath::sin(a) - 5.0 * u),
            r,
            0.8 * r,
            0.0,
            DUST,
        );
    }
    l.edge(1, [110, 96, 150]);
    l.on(arr, 0.95);
}

/// Two scraped lines behind it as it slides on its knees or on its seat.
fn slide_track(show: &Show, f: &FrameCtx<'_>, t: f64, arr: &mut Img<f32>) {
    let a = show.act(t);
    if !matches!(a.what, Do::Knees | Do::Slide) {
        return;
    }
    let me = f.fs[show.k].p;
    let far = show.mile(0, t) - show.mile(0, a.t0);
    if far < 0.15 {
        return;
    }
    let back = [-a.way[0], -a.way[1]];
    let side = [-a.way[1], a.way[0]];
    let fade = if a.what == Do::Knees {
        1.0 - ss(0.6, 1.0, (t - a.t0) / (a.t1 - a.t0))
    } else {
        1.0
    };
    let mut l = Lay::frame();
    for s in [-0.16, 0.16] {
        let q = |x: f64| {
            screen(
                f.cam,
                [me[0] + back[0] * x + side[0] * s, me[1] + back[1] * x + side[1] * s],
                0.0,
            )
        };
        l.rod(q(0.1), q(far.min(1.8)), 1.8, 0.6, DUST);
    }
    l.edge(1, [110, 96, 150]);
    l.on(arr, 0.9 * fade);
}

// ------------------------------------------------------------------ over the picture

/// The score plate and the two words of the first kick, on the finished picture.
pub(super) fn over(show: &Show, p: &PictureCtx, img: &mut Img<u8>, t: f64) {
    plate(show, p, img, t);
    words(show, img, t);
}

/// The orange streak of the boot's swing in the last pictures before the ball.
pub(super) fn smear(show: &Show, f: &FrameCtx<'_>, t: f64, img: &mut Pic) {
    let Some(k) = show.kicks.iter().find(|k| !k.over && t >= k.t - 0.07 && t < k.t + 0.07) else {
        return;
    };
    let me = &f.fs[show.k];
    let c = screen(f.cam, me.p, R + me.lift);
    let w = heads(f.cam, k.at, k.way);
    let a1 = dmath::atan2(w.1 * 0.7, w.0);
    // down and round under it, from behind
    let hand = if w.0 >= 0.0 { -1.0 } else { 1.0 };
    let gone = ss(k.t, k.t + 0.07, t);
    let (from, to) = (a1 - hand * 2.3 * (1.0 - gone), a1);
    let mut l = Lay::round(c, 80.0, 80.0);
    let n = 16;
    for i in 0..n {
        let u = f64::from(i) / f64::from(n - 1);
        let a = from + (to - from) * u;
        let q = (c.0 + 48.0 * dmath::cos(a), c.1 + 4.0 + 42.0 * dmath::sin(a));
        l.disc(q, 1.0 + 6.0 * u, if u > 0.55 { ORANGE } else { [255, 196, 120] });
    }
    l.edge(1, INK);
    l.on(img, 0.85 * (1.0 - gone));
}

/// Where the score stands, and how big its figures are.
const PLATE: P2 = (180.0, 76.0);

/// The plate: its colour, the score, the enemy's colour. The enemy never scores.
fn plate<S: Surface + ?Sized>(show: &Show, p: &PictureCtx, s: &mut S, t: f64) {
    if t < show.t_fight - 0.6 {
        return;
    }
    let goals = show.scores.iter().rev().find(|m| m.t <= t);
    let n = goals.map_or(0, |m| m.n);
    let dt = goals.map_or(9.0, |m| t - m.t);
    let hop = if dt < 0.24 {
        5.0 * dmath::sin(PI * dt / 0.24)
    } else {
        0.0
    };
    let home = show.ends.home;
    if t > home + 0.3 {
        return;
    }
    let there = ss(show.t_fight - 0.6, show.t_fight - 0.3, t) * (1.0 - ss(home, home + 0.3, t));
    let c = (PLATE.0, PLATE.1 - hop - 60.0 * (1.0 - there));
    let mut l = Lay::round(c, 62.0, 20.0);
    let rect = |l: &mut Lay, x: f64, y: f64, w: f64, h: f64, col: Rgb| {
        l.poly(
            &[
                (c.0 + x, c.1 + y),
                (c.0 + x + w, c.1 + y),
                (c.0 + x + w, c.1 + y + h),
                (c.0 + x, c.1 + y + h),
            ],
            col,
        );
    };
    rect(&mut l, -52.0, -13.0, 104.0, 26.0, INK);
    l.edge(1, [168, 168, 188]);
    l.edge(1, INK);
    let col = |v: [f64; 3]| -> Rgb { v.map(|x| x.clamp(0.0, 255.0) as u8) };
    let hud = |b: usize| col(p.looks.get(b).and_then(|q| q.hud_colour()).unwrap_or(p.col[b]));
    // its own colour is on the side its bar is
    let k = show.k;
    let (left, right) = if k == 0 { (n, 0) } else { (0, n) };
    rect(&mut l, -49.0, -10.0, 13.0, 20.0, mix(hud(0), WHITE, 0.25));
    rect(&mut l, 36.0, -10.0, 13.0, 20.0, mix(hud(1), WHITE, 0.25));
    let ink = |mine: bool| if mine && dt < 0.9 { YELLOW } else { WHITE };
    l.words(&left.to_string(), (c.0 - 19.0, c.1), 3, ink(k == 0));
    l.words("-", c, 2, [160, 160, 176]);
    l.words(&right.to_string(), (c.0 + 19.0, c.1), 3, ink(k == 1));
    l.on(s, 1.0);
}

/// KICK DRUM, once, in the empty front of the ring as the boot meets them for the first time.
fn words<S: Surface + ?Sized>(show: &Show, s: &mut S, t: f64) {
    const LONG: f64 = 1.05;
    let Some(k) = show.kicks.first() else { return };
    let dt = t - k.t;
    if !(0.0..LONG).contains(&dt) {
        return;
    }
    let c = (180.0, 414.0);
    let y = c.1 + if dt < 0.09 { 5.0 } else { 0.0 } + 40.0 * ss(LONG - 0.16, LONG, dt);
    let mut l = Lay::round((c.0, y), 130.0, 26.0);
    l.words("KICK     ", (c.0, y), 4, [255, 112, 44]);
    l.words("     DRUM", (c.0, y), 4, WHITE);
    l.ink(3).on(s, 1.0);
}
