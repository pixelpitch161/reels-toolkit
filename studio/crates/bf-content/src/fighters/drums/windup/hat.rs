//! HAT TRICK: it takes the drum off its head and plays it on its lap, and the ring is that drum: a skin closes over the floor, and two giant sticks reach in
//! from the bottom of the picture and do what its little ones do.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::Cam;
use bf_picture::config::H;
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL as R;

use super::act::{Now, Scene, lerp, scale, screen};
use super::foe::{colour, disc, shadow, sprite};
use super::monkey::{self, CORD, Eyes, Hands, Mouth, Pose, RED, RP, Tail, WOOD};
use super::show::{LATER, Show, Trick, W2, ramp, ss, ud};
use crate::fighters::shared::lay::{Lay, P2, Rgb, WHITE, mix};

/// The skin's radius in the ring (`bf_sim::brain::drumkit::hat::SKIN`), and how deep the drum's shell is, in pixels.
const SKIN: f64 = 3.3;
const DEEP: f64 = 27.0;
/// The skin: in the light, as it is, its edge under the hoop, a dent from its edge to its bottom.
const HIDE: [Rgb; 3] = [[222, 198, 158], [212, 186, 144], [176, 146, 104]];
const DENT: [Rgb; 4] = [[198, 170, 128], [176, 146, 106], [148, 118, 82], [112, 84, 58]];
const TAN: Rgb = [200, 160, 110];
/// Beats: the shell and the hoop come up; the skin starts to close; it opens again, so long before the end.
const COMES: f64 = 1.0;
const CLOSES: f64 = 1.35;
const OPENS: f64 = 1.5;
/// Seconds everything takes to go when it is broken off.
const FLEES: f64 = 0.35;
/// The drum on its lap: where the middle of its bottom is on its board, and how wide it is to either side, how high.
const LAP: P2 = (0.0, 46.0);
const LAP_W: f64 = 18.0;
const LAP_H: f64 = 14.0;
/// How long before a stroke is due a stick whips down, seconds.
const WHIPS: f64 = 0.07;

/// The one whose traces are to be seen at `t`: under way, or just broken off.
fn seen(show: &Show, t: f64) -> Option<&Trick> {
    Show::last(&show.tricks, t, |q| q.t).filter(|q| t < q.end.min(q.over + 0.1) + FLEES)
}

fn broken(e: &Trick) -> bool {
    e.end < e.over - 0.05
}

/// The drum at `t`: how far it is up (0 to 1), and how wide the hole in its skin still is (0 to 1).
fn drum(e: &Trick, beat: f64, t: f64) -> Option<(f64, f64)> {
    let from = e.t + COMES * beat;
    let at = |t: f64| {
        let o = ramp(e.over - OPENS * beat, e.over, t);
        let up = ss(from, from + 0.4 * beat, t) * (1.0 - ss(0.62, 1.0, o));
        let hole = (1.0 - ss(e.t + CLOSES * beat, e.shut, t)).max(ss(0.0, 0.7, o));
        (up, hole)
    };
    if t < from {
        return None;
    }
    if t < e.end || !broken(e) {
        return (t < e.over).then(|| at(t));
    }
    let u = (t - e.end) / FLEES;
    let (up, hole) = at(e.end);
    (u < 1.0).then(|| (up * (1.0 - ss(0.5, 1.0, u)), hole.max(ss(0.0, 0.6, u))))
}

/// A point `a` round the skin, `r` of its radius out (0 to the right, a quarter turn is nearest to us).
fn rim(cam: &Cam, r: f64, a: f64) -> P2 {
    screen(cam, ud(SKIN * r * dmath::cos(a), SKIN * r * dmath::sin(a)), 0.0)
}

fn circle(cam: &Cam, r: f64, a0: f64, a1: f64, n: usize) -> Vec<P2> {
    (0..=n)
        .map(|i| rim(cam, r, a0 + (a1 - a0) * i as f64 / n as f64))
        .collect()
}

fn down(p: &[P2], by: f64) -> Vec<P2> {
    p.iter().map(|q| (q.0, q.1 + by)).collect()
}

/// What the skin has felt lately: when, where, how wide a dent, how deep.
fn felt(e: &Trick) -> impl Iterator<Item = (f64, W2, f64, f64)> + '_ {
    let boom = e.boom;
    let strokes = e.strokes.iter().enumerate().filter(|(_, s)| s.how.is_some());
    strokes
        .map(move |(i, s)| {
            if boom == Some(i) {
                (s.t, s.at, 74.0, 15.0)
            } else {
                (s.t, s.at, 46.0, 10.0)
            }
        })
        .chain(e.taps.iter().map(|m| (m.t, m.at, 28.0, 6.0)))
        .chain(e.lands.iter().map(|m| (m.t, m.at, 38.0, 7.0)))
}

/// The ring as the drum: its shell, its hoop, its skin with what is on it.
pub(super) fn floor(show: &Show, f: &FrameCtx<'_>, t: f64, arr: &mut Img<f32>) {
    let Some(e) = seen(show, t) else { return };
    let Some((up, hole)) = drum(e, show.beat, t) else {
        return;
    };
    let cam = f.cam;
    let c = rim(cam, 0.0, 0.0);
    let deep = DEEP * up;
    let mut l = Lay::round((c.0, c.1 + 14.0), 142.0, 134.0);
    // the shell, red, with its gold cord up and down
    let front = circle(cam, 1.0, 0.0, PI, 48);
    let side = |a0: f64, a1: f64| {
        let top = circle(cam, 1.0, a0, a1, 32);
        let mut p = down(&top, deep);
        p.reverse();
        p.extend(top);
        p
    };
    l.part(|l| {
        l.poly(&side(0.0, PI), RED[0]);
        l.poly(&side(0.0, 1.05), RED[1]);
        let zig: Vec<P2> = (0..=18)
            .map(|i| {
                let q = rim(cam, 1.0, PI * f64::from(i) / 18.0);
                (q.0, q.1 + if i % 2 == 1 { 0.24 * deep } else { 0.92 * deep })
            })
            .collect();
        l.line(&zig, 3.0, CORD);
        l.line(&down(&front, deep), 4.0, CORD);
    });
    // the hoop
    let k = 0.94 + 0.06 * up;
    let ring = |r: f64, by: f64| down(&circle(cam, r * k, 0.0, TAU, 60), by);
    l.part(|l| {
        l.poly(&ring(1.03, 0.0), [190, 140, 30]);
        l.poly(&ring(1.02, -2.0), CORD);
    });
    l.poly(&ring(0.955, -1.0), HIDE[2]);
    // the skin
    let mut skin = Lay::round((c.0, c.1 + 14.0), 142.0, 134.0);
    skin.poly(&ring(0.945, 0.5), HIDE[1]);
    let lit: Vec<P2> = ring(0.76, 0.0).iter().map(|q| (q.0 - 8.0, q.1 - 9.0)).collect();
    skin.poly(&lit, HIDE[0]);
    skin.lay_on(&marks(cam, e, t));
    if hole > 0.0 {
        // it closes like an iris, from the hoop to the middle, turning
        let blades: Vec<P2> = (0..18)
            .map(|i| {
                let a = TAU * f64::from(i) / 18.0 + 2.2 * hole;
                rim(cam, 0.97 * hole * if i % 2 == 0 { 1.0 } else { 0.86 }, a)
            })
            .collect();
        l.hole(&ring(0.95, 0.0));
        let mut edge = blades.clone();
        edge.push(blades[0]);
        skin.line(&edge, 4.0, HIDE[2]);
        skin.hole(&blades);
    }
    l.lay(&skin);
    l.on(arr, 1.0);
    if hole < 0.6 {
        for st in f.fs.iter().filter(|st| st.vis) {
            let k = 1.0 / (1.0 + 0.16 * st.lift);
            shadow(arr, screen(cam, st.p, 0.0), 27.0 * k, 10.0 * k);
        }
        // where the next stroke will be: the shadow of the stick, darker and darker
        for s in e.strokes.iter().filter(|s| t >= s.aimed && t < s.t && t < e.end) {
            let u = ramp(s.aimed, s.t, t);
            let q = screen(cam, s.at, 0.0);
            let k = 1.0 + 0.9 * (1.0 - u);
            for dx in if s.stick == 2 { [-13.0, 13.0] } else { [0.0, 0.0] } {
                shadow(arr, (q.0 + dx * k, q.1), 15.0 * k, 7.5 * k);
                if s.stick != 2 {
                    break;
                }
            }
        }
    }
}

/// The dents in the skin, and the waves that run away from them.
fn marks(cam: &Cam, e: &Trick, t: f64) -> Lay {
    let mut l = Lay::frame();
    for (at, q, wide, deep) in felt(e) {
        let u = t - at;
        if !(0.0..0.5).contains(&u) {
            continue;
        }
        let c = screen(cam, q, 0.0);
        let r = 0.7 * wide + 190.0 * u;
        let w = 3.0 * (1.0 - u / 0.5);
        l.arc(c, r, 0.86 * r, 0.0, TAU, w, mix(HIDE[1], HIDE[2], 1.0 - u / 0.5));
        let a = dmath::exp(-u / 0.13);
        if a < 0.12 {
            continue;
        }
        for (i, col) in DENT.into_iter().enumerate() {
            let k = [1.0, 0.78, 0.56, 0.36][i] * (0.55 + 0.45 * a);
            let at = (c.0, c.1 + deep * a * i as f64 / 3.0);
            l.oval(at, wide * k, 0.55 * wide * k, 0.0, mix(HIDE[1], col, a * 1.4));
        }
    }
    l
}

/// The star of the last stroke, on the skin.
pub(super) fn bang(show: &Show, f: &FrameCtx<'_>, t: f64) -> Option<Lay> {
    let e = seen(show, t)?;
    let s = e.strokes.get(e.boom?)?;
    let u = t - s.t;
    if !(0.0..0.3).contains(&u) {
        return None;
    }
    let c = screen(f.cam, s.at, 0.2);
    let k = 0.75 + 0.25 * ramp(0.0, 0.05, u);
    let mut l = Lay::round(c, 170.0, 170.0);
    if u < 0.16 {
        let p = monkey::crash(c, 112.0 * k, 62.0 * k, 15, 0.1);
        l.part(|l| l.poly(&p, [255, 250, 214]));
        let p = monkey::crash(c, 80.0 * k, 46.0 * k, 15, 0.24);
        l.poly(&p, [255, 214, 80]);
    }
    let r = 104.0 * k + 130.0 * u;
    monkey::rays(&mut l, c, r, r + 34.0 * (1.0 - u / 0.3), 18, 0.1, 4.0, WHITE);
    Some(l)
}

// ------------------------------------------------------------------ the sticks

/// Where the tip of a giant stick is at a time, and whether it is whipped there.
#[derive(Clone, Copy)]
struct Key {
    t: f64,
    p: P2,
    hits: bool,
}

/// How a giant stick waits, from the drum's middle: the left one, the right one.
const WAITS: [P2; 2] = [(-52.0, 112.0), (78.0, 118.0)];
/// How it is raised over a spot.
const RAISED: [P2; 2] = [(-34.0, -46.0), (40.0, -44.0)];

/// The way of the tip of stick `i` (0 the left one).
fn keys(cam: &Cam, e: &Trick, beat: f64, i: usize) -> Vec<Key> {
    let c = rim(cam, 0.0, 0.0);
    let sg = [-1.0, 1.0][i];
    let rel = |p: P2| (c.0 + p.0, c.1 + p.1);
    let (waits, out) = (rel(WAITS[i]), (c.0 + sg * 90.0, H as f64 + 60.0));
    let mut k: Vec<Key> = Vec::new();
    let mut to = |t: f64, p: P2, hits: bool| {
        // (two that are too near each other: the later one counts, unless the first is a stroke)
        while k.last().is_some_and(|q| q.t >= t - 1e-6 && !q.hits) {
            k.pop();
        }
        if k.last().is_none_or(|q| q.t < t) {
            k.push(Key { t, p, hits });
        }
    };
    let b = |x: f64| e.t + x * beat;
    let apart = rel((sg * 34.0 + 10.0, 74.0));
    let click = rel((sg * 6.0 + 10.0, 62.0));
    to(b(1.35), out, false);
    to(b(1.85), apart, false);
    to(b(2.0), click, true);
    to(b(2.1), click, false);
    to(b(2.5), apart, false);
    to(b(3.0) - WHIPS, apart, false);
    to(b(3.0), click, true);
    to(b(3.1), click, false);
    let raised = |p: P2, high: f64| (p.0 + high * RAISED[i].0, p.1 + high * RAISED[i].1);
    for s in e.strokes.iter().filter(|s| s.stick == i as i64) {
        let q = screen(cam, s.at, 0.1);
        to(s.t - 0.62 * beat, waits, false);
        to(s.t - WHIPS - 0.05, raised(q, 1.0), false);
        to(s.t - WHIPS, raised(q, 1.0), false);
        to(s.t, q, true);
        to(s.t + 0.09, q, false);
        to(s.t + 0.5 * beat, waits, false);
    }
    for (j, m) in e.taps.iter().enumerate().filter(|(j, _)| 1 - j % 2 == i) {
        let q = screen(cam, m.at, 0.1);
        to(m.t - 0.05, raised(q, 0.6), false);
        to(m.t, q, true);
        if j + 2 < e.taps.len() {
            to(m.t + 0.25 * beat, raised(q, 0.6), false);
        }
    }
    // both of them: up, and there they hang; and down, and out of the picture
    if let Some(s) = e.strokes.iter().find(|s| s.stick == 2) {
        let q = screen(cam, s.at, 0.1);
        let spot = (q.0 + sg * 13.0, q.1);
        let hang = (c.0 + sg * 82.0 + 0.3 * (q.0 - c.0), c.1 - 66.0);
        to(
            e.taps.last().map_or(s.t - 2.0 * beat, |m| m.t) + 0.5 * beat,
            hang,
            false,
        );
        to(s.t - WHIPS, hang, false);
        to(s.t, spot, true);
        to(s.t + 0.6 * beat, spot, false);
        to(s.t + 1.6 * beat, out, false);
    }
    k
}

/// Where the tip of stick `i` is at `t`, if it is in the picture.
fn tip(cam: &Cam, e: &Trick, beat: f64, i: usize, t: f64) -> Option<P2> {
    let k = keys(cam, e, beat, i);
    let at = |t: f64| -> Option<P2> {
        let n = k.partition_point(|q| q.t <= t);
        let a = k.get(n.checked_sub(1)?)?;
        let Some(b) = k.get(n) else { return Some(a.p) };
        let u = ramp(a.t, b.t, t);
        Some(lerp(a.p, b.p, if b.hits { u * u } else { u * u * (3.0 - 2.0 * u) }))
    };
    if t < e.end {
        // one that goes wild shakes in the hand
        let shy = e.wilds.iter().any(|&w| {
            let s = e.strokes.iter().find(|s| s.aimed >= w - 1e-3);
            s.is_some_and(|s| s.stick == i as i64 && t >= s.aimed && t < s.t - WHIPS)
        });
        let d = if shy { 7.0 * dmath::sin(48.0 * t) } else { 0.0 };
        return at(t).map(|p| (p.0 + d, p.1 + 0.5 * d));
    }
    let p = at(e.end)?;
    Some((p.0, p.1 + 420.0 * ss(0.0, 1.0, (t - e.end) / FLEES)))
}

/// A giant stick from the bottom of the picture.
fn stick(l: &mut Lay, foot: P2, tip: P2) {
    let (dx, dy) = (tip.0 - foot.0, tip.1 - foot.1);
    let n = dmath::hypot(dx, dy).max(1.0);
    let (ux, uy) = (dx / n, dy / n);
    let (px, py) = (-uy, ux);
    let neck = (tip.0 - 14.0 * ux, tip.1 - 14.0 * uy);
    let a = dmath::atan2(uy, ux);
    l.part(|l| {
        l.rod(foot, neck, 17.0, 6.5, WOOD[1]);
        // the light comes from the left
        let s = if px < 0.0 { 1.0 } else { -1.0 };
        let on = |p: P2, d: f64| (p.0 + s * d * px, p.1 + s * d * py);
        l.rod(on(foot, 4.5), on(neck, 1.6), 11.0, 4.2, WOOD[0]);
        l.rod(on(foot, 9.0), on(neck, 3.6), 2.2, 0.8, [255, 238, 204]);
        l.oval(tip, 15.0, 10.5, a, WOOD[1]);
        l.oval((tip.0 - 1.0, tip.1 - 1.0), 13.5, 9.0, a, WOOD[0]);
        l.oval((tip.0 - 3.0, tip.1 - 3.5), 5.0, 2.6, a, [255, 238, 204]);
    });
}

/// Both sticks at `t`, on one layer.
fn sticks(show: &Show, cam: &Cam, t: f64) -> Option<Lay> {
    let e = seen(show, t)?;
    let c = rim(cam, 0.0, 0.0);
    let mut l = Lay::frame();
    let mut any = false;
    for i in 0..2 {
        let Some(p) = tip(cam, e, show.beat, i, t).filter(|p| p.1 < H as f64 + 24.0) else {
            continue;
        };
        let base = c.0 + [-128.0, 150.0][i];
        let foot = (
            base + 0.3 * (p.0 - c.0 - WAITS[i].0),
            (H as f64 + 40.0).max(p.1 + 300.0),
        );
        stick(&mut l, foot, p);
        any = true;
    }
    any.then_some(l)
}

/// Over everything: the sticks, the splinters where they hit, the streaks under one that is thrown up.
pub(super) fn over(show: &Show, f: &FrameCtx<'_>, t: f64) -> Vec<Lay> {
    let mut out = Vec::new();
    let Some(e) = seen(show, t) else { return out };
    let foe = &f.fs[1 - show.k];
    let up = speed(show, t);
    if foe.vis && up > 7.0 {
        let c = screen(f.cam, foe.p, R + foe.lift);
        let mut l = Lay::round((c.0, c.1 + 60.0), 40.0, 60.0);
        let long = (1.6 * up).min(46.0);
        l.part(|l| {
            for (dx, k) in [(-13.0, 0.8), (0.0, 1.0), (13.0, 0.7)] {
                l.line(&[(c.0 + dx, c.1 + 32.0), (c.0 + dx, c.1 + 32.0 + k * long)], 2.0, WHITE);
            }
        });
        out.push(l);
    }
    out.extend(sticks(show, f.cam, t));
    for (at, q, wide, _) in felt(e).filter(|m| (0.0..0.14).contains(&(t - m.0))) {
        let c = screen(f.cam, q, 0.1);
        let u = t - at;
        let mut l = Lay::round(c, 90.0, 90.0);
        let r = 0.62 * wide + 110.0 * u;
        monkey::rays(&mut l, c, r, r + 10.0, 9, 0.3, 3.0, TAN);
        out.push(l);
    }
    // the count: click
    for b in [2.0, 3.0] {
        let u = t - e.t - b * show.beat;
        if (0.0..0.14).contains(&u) && t < e.end {
            let c = rim(f.cam, 0.0, 0.0);
            let c = (c.0 + 10.0, c.1 + 58.0);
            let mut l = Lay::round(c, 60.0, 60.0);
            monkey::rays(&mut l, c, 18.0 + 90.0 * u, 30.0 + 90.0 * u, 9, 0.2, 3.0, WHITE);
            out.push(l);
        }
    }
    out
}

/// The pixels of the giant sticks: they are in front of the HP rings.
pub(super) fn covers(show: &Show, f: &FrameCtx<'_>, t: f64) -> Vec<usize> {
    sticks(show, f.cam, t).map_or_else(Vec::new, |l| l.covers())
}

/// How fast the enemy goes up, units a second.
fn speed(show: &Show, t: f64) -> f64 {
    let h = |t: f64| show.height(1, t).unwrap_or(0.0);
    (h(t + 0.02) - h(t - 0.02)) / 0.04
}

/// The enemy's ball on the skin: long as it flies, flat as it is hit and lands.
pub(super) fn state(show: &Show, st: &mut BallState, t: f64) {
    let Some(e) = show.trick_at(t) else { return };
    let k = (speed(show, t).abs() * 0.014).min(0.22);
    let near = felt(e).map(|m| t - m.0).filter(|u| *u >= 0.0).fold(9.0, f64::min);
    let flat = 0.4 * dmath::exp(-near / 0.05);
    st.sx = Some(1.0 - k + flat);
    st.sy = Some(1.0 + k - 1.1 * flat);
}

// ------------------------------------------------------------------ the little one

/// The drum on its way between its head and its lap: `u` from 0 (on its head) to 1.
fn carried(pose: &mut Pose, u: f64) {
    let head = (0.0, -42.0);
    let p = lerp(head, LAP, ss(0.0, 1.0, u));
    let side = 34.0 * dmath::sin(PI * u);
    let at = (p.0 + side, p.1);
    let w = 13.0 + (LAP_W - 13.0) * u;
    pose.hat = None;
    pose.lap = Some((at, w, 12.0 + (LAP_H - 12.0) * u));
    pose.hands = Hands::Bare([(at.0 - w, at.1 - 6.0), (at.0 + w, at.1 - 6.0)]);
}

/// How far its stick `i` is up: 0 as it hits, 1 as far as it goes for a stroke, more for the last one.
fn raised(e: &Trick, beat: f64, i: usize, t: f64) -> f64 {
    let mine = |s: &super::show::Stroke| s.stick == 2 || s.stick == i as i64;
    let taps = e
        .taps
        .iter()
        .enumerate()
        .filter(|(j, _)| 1 - j % 2 == i)
        .map(|(_, m)| (m.t, 0.7));
    let strokes = e
        .strokes
        .iter()
        .filter(|s| mine(s))
        .map(|s| (s.t, if s.stick == 2 { 1.7 } else { 1.0 }));
    let (mut next, mut last) = ((LATER, 1.0), -LATER);
    for (at, high) in taps.chain(strokes) {
        if at > t && at < next.0 {
            next = (at, high);
        }
        if at <= t {
            last = last.max(at);
        }
    }
    let high = if next.0 - t < 2.2 * beat { next.1 } else { 0.5 };
    high * ramp(0.05, 0.05 + 0.22 * high, t - last) * ramp(0.0, WHIPS, next.0 - t)
}

pub(super) fn pose(q: &Scene<'_>, e: &Trick, pose: &mut Pose) {
    let (t, beat) = (q.t, q.show.beat);
    let b = (t - e.t) / beat;
    // it sits there and looks at us
    let u = ss(0.2, 1.0, b);
    let w = lerp(pose.way, (0.0, 1.0), u);
    let n = dmath::hypot(w.0, w.1).max(1e-6);
    pose.way = if n < 0.1 { (0.0, 1.0) } else { (w.0 / n, w.1 / n) };
    pose.tilt = 0.0;
    pose.feet = [0.0; 2];
    (pose.eyes, pose.mouth) = (Eyes::Open, Mouth::Grin);
    if b < 1.0 {
        pose.tail = Tail::Folded;
        return;
    }
    pose.sits = 1.0;
    pose.tail = Tail::Folded;
    let on = (e.off - e.t) / beat;
    let back = (e.over - t) / beat;
    if b < on {
        carried(pose, ramp(1.0, on - 0.15, b));
        return;
    }
    if back < 1.0 {
        carried(pose, ramp(0.15, 0.9, back));
        return;
    }
    pose.hat = None;
    pose.lap = Some((LAP, LAP_W, LAP_H));
    let foe = q.board(screen(q.cam, q.foe.p, 1.2 * R + q.foe.lift));
    let far = dmath::hypot(foe.0, foe.1).max(1e-6);
    pose.looks = Some((foe.0 / far, (foe.1 / far).max(0.1)));
    if e.strokes.is_empty() && b < 3.2 {
        // it counts in: click, click
        let near = [2.0, 3.0].map(|c| (b - c).abs() * beat).into_iter().fold(9.0, f64::min);
        let k = ramp(0.03, 0.16, near);
        let stick = |sg: f64| ((sg * (30.0 + 4.0 * k), 2.0), (sg * (3.0 + 15.0 * k), -14.0 - 8.0 * k));
        pose.hands = Hands::Sticks([stick(-1.0), stick(1.0)]);
        return;
    }
    let up = [0, 1].map(|i| raised(e, beat, i, t));
    let stick = |i: usize| {
        let sg = [-1.0, 1.0][i];
        let k = up[i];
        (
            (sg * (35.0 + 3.0 * k), 13.0 - 22.0 * k),
            (sg * (8.0 + 12.0 * k), LAP.1 - LAP_H - 3.0 - 40.0 * k),
        )
    };
    pose.hands = Hands::Sticks([stick(0), stick(1)]);
    let boom = e.boom.and_then(|i| e.strokes.get(i)).map_or(LATER, |s| s.t);
    if e.taps.last().is_some_and(|m| t > m.t + 0.15) && t < boom {
        // nothing. nothing.
        pose.eyes = Eyes::Big;
        pose.mouth = Mouth::Oh;
    } else if felt(e).any(|m| (0.0..0.2).contains(&(t - m.0))) {
        pose.mouth = Mouth::Wide;
    }
}

/// Broken off: the drum is back on its head with a jump.
pub(super) fn after(show: &Show, t: f64, pose: &mut Pose) {
    let Some(e) = Show::last(&show.tricks, t, |q| q.t) else {
        return;
    };
    let u = t - e.end;
    if broken(e) && e.end > e.t + 1.2 * show.beat && (0.0..0.22).contains(&u) {
        pose.hat = Some(26.0 * (1.0 - u / 0.22));
    }
}

/// A tiny enemy hops on the drum in its lap, as the big one does on the ring.
pub(super) fn tiny(p: &PictureCtx, show: &Show, f: &FrameCtx<'_>, t: f64, now: &Now, l: &mut Lay) {
    let Some((at, w, h)) = now.pose.lap else { return };
    let Some(e) = show.trick_at(t) else { return };
    if t < e.shut || t > e.over - show.beat {
        return;
    }
    let foe = &f.fs[1 - show.k];
    let c = rim(f.cam, 0.0, 0.0);
    let q = screen(f.cam, foe.p, 0.0);
    let b = monkey::board(now.c, now.s, 0.0);
    let (u, v) = ((q.0 - c.0) / 119.0, (q.1 - c.1) / 102.0);
    let hop = (4.0 * foe.lift).min(30.0);
    let r = 5.5;
    let o = b.at(at.0 + 0.8 * w * u, at.1 - h + 0.2 * w * v - r - hop);
    let spr = sprite(p, 1 - show.k, foe, t, RP * scale(f.cam, foe));
    disc(l, o, r * now.s, r * now.s, 0.0, colour(p, 1 - show.k), &spr, 0.0);
}
