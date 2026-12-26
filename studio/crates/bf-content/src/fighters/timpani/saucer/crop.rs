//! CROP CIRCLE: wheat shoots up all over the ring, the saucer hangs over its middle like the point of a compass, and the
//! enemy in its light is the pen. Round once, both mallets smash two eyes, a grin, into the ropes: a smiley. Every second
//! time the mallets fall flat and the enemy is the bar between them: an H in a circle, and the saucer lands on it.

use bf_core::dmath;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::ring::state::BallState;

use super::craft::{lean, mallet, star};
use super::flight::{Craft, bits};
use super::kit::{INK, P2, Sheet, W2, across, at as place, between, ease, ease_out, part, rnd, spot};
use super::scene::Scene;
use super::track::{Crop, Track, crop as at};

/// The eyes: how far from the middle, how high, how big, in units.
const EYES: (f64, f64, f64) = (0.9, 0.72, 0.60);
/// Half as wide as the road the enemy presses.
const ROAD: f64 = 0.37;
/// The wheat goes as far as this from the middle, along the ring's own two ways.
const FIELD: f64 = 2.98;
/// How long it stands after it is done, in beats from its start, and when it has sunk away.
const SINK: f64 = 11.0;
const GONE: f64 = 12.0;

const EARTH: V3 = [96.0, 58.0, 24.0];
const ROOT: V3 = [84.0, 50.0, 20.0];
const STEM: V3 = [150.0, 100.0, 34.0];
const EAR: [V3; 3] = [[196.0, 140.0, 44.0], [178.0, 122.0, 36.0], [214.0, 160.0, 58.0]];
const TIP: V3 = [246.0, 206.0, 104.0];
const PRESSED: [V3; 4] = [
    [255.0, 240.0, 170.0],
    [250.0, 226.0, 140.0],
    [238.0, 204.0, 110.0],
    [224.0, 184.0, 92.0],
];
/// The colours of the straw that flies.
const STRAW: [V3; 3] = [PRESSED[0], PRESSED[2], EAR[0]];

/// The one on the picture now: until its wheat has sunk away.
fn now<'a>(s: &'a Scene) -> Option<(&'a Crop, f64, f64)> {
    let q = s.tr.crops.iter().rev().find(|q| q.t <= s.t)?;
    let u = (s.t - q.t) / q.beat;
    // (broken off, it sinks at once)
    let end = q.broke.map_or(GONE, |b| ((b - q.t) / q.beat + 1.0).min(GONE));
    (u < end).then_some((q, u, end))
}

/// Where a mallet's blow falls: the place of its eye, or the top of its post.
fn mark(q: &Crop, side: f64) -> W2 {
    if q.park {
        place(side * at::BAR.0, -at::BAR.1)
    } else {
        place(side * EYES.0, -EYES.1)
    }
}

/// How the saucer holds itself in it.
pub(super) fn craft(s: &Scene, c: &mut Craft) {
    let Some((q, u)) = s.tr.crop(s.t).filter(|(_, u)| *u < at::END) else {
        return;
    };
    let b = s.mine();
    let on = ease(part(u, 0.2, 0.9)) * (1.0 - ease(part(u, at::DONE, at::BLOW)));
    if on > 0.0 {
        // its belly follows the pen
        let (dx, dy) = across([s.foe.p[0] - s.me.p[0], s.foe.p[1] - s.me.p[1]]);
        c.steer(b, lean(-0.17 * dx * on, -0.13 * dy * on), 1.0);
    }
    if q.park && (at::BLOW - 0.1..at::OFF).contains(&u) {
        let x = (u - at::BLOW) * q.beat;
        let w = 0.16 * dmath::exp(-x.max(0.0) * 6.0) * dmath::sin(x * 26.0);
        c.steer(b, lean(w, 0.10), 1.0);
        // parked: its lamps blink all at once
        let lit = (u * 2.0).fract() < 0.5;
        c.drum.lamps = c.drum.lamps.map(|l| l && lit);
        c.arms.down = [0.0; 2];
        c.drum.dints.clear();
    }
    c.arms.away = reach(u) > 0.0;
    if c.arms.away {
        c.drum.dints.clear();
    }
}

/// How far its mallets have come down to the floor, 0 to 1.
fn reach(u: f64) -> f64 {
    if !(3.45..4.62).contains(&u) {
        return 0.0;
    }
    if u < at::STAMP {
        let v = part(u, 3.5, at::STAMP);
        0.05 + 0.95 * v * v * v
    } else {
        1.0 - ease(part(u, 4.3, 4.6))
    }
}

/// Its mallets, as long as it takes.
pub(super) fn sticks(s: &Scene, c: &Craft, sh: &mut Sheet) {
    let Some((q, u)) = s.tr.crop(s.t) else { return };
    let v = reach(u);
    if v <= 0.0 {
        return;
    }
    for side in [-1.0, 1.0] {
        let k = c.r / 22.0;
        let root = (c.dome.0 + side * 13.0 * k, c.dome.1 - 19.0 * k);
        let up = (c.dome.0 + side * 34.0 * k, c.dome.1 - 52.0 * k);
        let to = spot(s.cam, mark(q, side), 0.2).0;
        let mut head = between(up, to, v);
        let mut bend = (c.dome.0 + side * (34.0 + 26.0 * v) * k, c.dome.1 - 40.0 * k + 60.0 * v);
        if q.park && u >= at::STAMP - 0.12 {
            // it falls flat along the post
            let end = spot(s.cam, place(side * at::BAR.0, at::BAR.1), 0.15).0;
            let w = ease(part(u, at::STAMP - 0.12, at::STAMP)) * v;
            head = between(head, end, w);
            bend = between(bend, to, w);
        }
        mallet(sh, root, bend, head, 5.0, 8.0 + 9.0 * v);
    }
}

/// How the balls are drawn in it.
pub(super) fn shape(tr: &Track, own: bool, st: &mut BallState, t: f64) {
    let Some((q, u)) = tr.crop(t) else { return };
    if own {
        return;
    }
    if (at::PEN..at::ROUND).contains(&u) || (at::AGAIN..at::DONE).contains(&u) {
        // it ploughs
        let w = 0.05 * dmath::sin(t * 31.0);
        st.sx = Some(1.07 + w);
        st.sy = Some(0.92 - w);
    }
    if q.park && (at::BLOW - 0.02..at::OFF).contains(&u) {
        let k = ease_out(part(u, at::BLOW - 0.02, at::BLOW + 0.05));
        st.sx = Some(1.0 + 0.34 * k);
        st.sy = Some(1.0 - 0.52 * k);
    }
}

/// Whether the saucer has sat down on the enemy.
pub(super) fn sits(q: &Crop, u: f64) -> bool {
    q.park && (at::BLOW - 0.05..at::OFF).contains(&u)
}

/// Half the width of the H's posts.
const POST: f64 = 0.40;

/// When a place in the field is pressed flat, and which way its stalks lie there (across, down).
fn pressed(q: &Crop, p: P2) -> Option<(f64, P2)> {
    let stamp = q.t + at::STAMP * q.beat;
    for side in [-1.0, 1.0] {
        if q.park {
            if (p.0 - side * at::BAR.0).abs() < POST && p.1.abs() < at::BAR.1 {
                return Some((stamp, (0.0, 1.0)));
            }
        } else {
            let d = (p.0 - side * EYES.0, p.1 + EYES.1);
            let n = dmath::hypot(d.0, d.1);
            if n < EYES.2 {
                // swirled round its middle
                return Some((
                    stamp,
                    (
                        d.0 / n.max(0.05) * 0.6 - d.1 / n.max(0.05) * 0.8,
                        d.1 / n.max(0.05) * 0.6 + d.0 / n.max(0.05) * 0.8,
                    ),
                ));
            }
        }
    }
    // (not on the lap's own ring: the bar stops at the posts)
    let mut last: Option<P2> = None;
    for &(t, w, draws) in &q.pens {
        let c = across(w);
        if draws > 0
            && let Some(a) = last
        {
            // how near the pen's last step comes
            let (ex, ey) = (c.0 - a.0, c.1 - a.1);
            let n2 = (ex * ex + ey * ey).max(1e-9);
            let v = (((p.0 - a.0) * ex + (p.1 - a.1) * ey) / n2).clamp(0.0, 1.0);
            let (dx, dy) = (p.0 - a.0 - ex * v, p.1 - a.1 - ey * v);
            let road = if q.park && draws == 2 { POST + 0.08 } else { ROAD };
            if dx * dx + dy * dy < road * road {
                let n = n2.sqrt();
                return Some((t, (ex / n, ey / n)));
            }
        }
        last = (draws > 0).then_some(c);
    }
    None
}

/// The field.
pub(super) fn floor(s: &Scene, arr: &mut Img<f32>) {
    let Some((q, u, end)) = now(s) else { return };
    let sink = part(u, end - (GONE - SINK), end);
    let mut sh = Sheet::new();
    const DX: f64 = 0.112;
    const DY: f64 = 0.098;
    let n = 38;
    let m = 44;
    let cow = across(s.pose.cow);
    let eats = if s.pose.doing == 0 {
        0.35 + 0.75 * part(u, 7.0, SINK)
    } else {
        0.0
    };
    // from the far corner to the near one
    for j in -m..=m {
        for i in -n..=n {
            let id = ((j + m) * (2 * n + 1) + i + n) as usize;
            let x = f64::from(i) * DX + 0.03 * (rnd(id, 5) - 0.5) + if j % 2 == 0 { 0.0 } else { DX * 0.5 };
            let y = f64::from(j) * DY + 0.05 * (rnd(id, 6) - 0.5);
            let w = place(x, y);
            if w[0].abs() > FIELD || w[1].abs() > FIELD {
                continue;
            }
            // it comes up from the middle out, and goes down here and there
            let up = part(u, 0.10 + 0.13 * dmath::hypot(x, y), 0.45 + 0.13 * dmath::hypot(x, y));
            let down = part(sink, 0.55 * rnd(id, 7), 0.55 * rnd(id, 7) + 0.45);
            let mut tall = up * (1.0 - down);
            if tall <= 0.02 {
                continue;
            }
            let (c, ppu, _) = spot(s.cam, w, 0.0);
            let k = ppu / 35.5;
            let flat = pressed(q, (x, y)).filter(|(t, _)| *t <= s.t);
            if let Some((t, d)) = flat {
                if down > 0.5 {
                    continue;
                }
                sh.oval(c, 3.0 * k, 2.0 * k, EARTH);
                let v = part(s.t, t, t + 0.10);
                let col = PRESSED[(rnd(id, 8) * 4.0) as usize % 4];
                let r = 5.6 * k;
                if v < 1.0 {
                    // it is going down
                    let e = (c.0 + 9.0 * k * d.0 * v, c.1 + 6.0 * k * d.1 * v - 11.0 * k * (1.0 - v));
                    sh.seg(c, e, 1.0, EAR[2]);
                    sh.oval(e, 1.6, 1.6, TIP);
                } else {
                    let a = (c.0 - r * d.0, c.1 - r * 0.8 * d.1);
                    let e = (c.0 + r * d.0, c.1 + r * 0.8 * d.1);
                    sh.seg(a, e, if rnd(id, 9) < 0.6 { 2.0 } else { 1.0 }, col);
                }
                continue;
            }
            if dmath::hypot(x - cow.0, y - cow.1 - 0.1) < eats {
                tall *= 0.22;
            }
            let h = 10.0 * k * tall;
            let sway = 1.7 * dmath::sin(c.0 * 0.06 + c.1 * 0.045 + s.t * 3.1);
            sh.oval(c, 2.6 * k, 1.8 * k, EARTH);
            let (mid, top) = ((c.0 + 0.4 * sway, c.1 - h * 0.5), (c.0 + sway, c.1 - h));
            sh.seg((c.0, c.1 + 1.0), mid, 1.0, ROOT);
            sh.seg(mid, top, 1.0, STEM);
            if tall > 0.5 {
                let (tx, ty) = (top.0.round() as i64, top.1.round() as i64);
                let ear = EAR[(rnd(id, 8) * 3.0) as usize % 3];
                for y in -3..=1 {
                    sh.set(tx, ty + y, ear);
                    sh.set(tx - 1, ty + y + 1, ear);
                }
                sh.set(tx, ty - 4, TIP);
            }
        }
    }
    sh.lay(arr, |_, _| true);
}

/// Straw and dust, and the blows' stars.
pub(super) fn marks(s: &Scene, sh: &mut Sheet) {
    let Some((q, u, _)) = now(s) else { return };
    let mut top = Sheet::new();
    if s.tr.crop(s.t).is_some() {
        for (i, w) in q.pens.windows(2).enumerate() {
            let (t, p, draws) = w[1];
            // the pen throws straw up on both sides
            if draws > 0 && i % 2 == 0 && t <= s.t && s.t - t < 0.5 {
                bits(&mut top, s, p, s.t - t, 3, 0.45, 3.2, &STRAW, 1000 + i as u64);
            }
        }
        let x = (u - at::STAMP) * q.beat;
        if x >= 0.0 {
            for (n, side) in [-1.0, 1.0].into_iter().enumerate() {
                bits(&mut top, s, mark(q, side), x, 16, 0.5, 5.0, &STRAW, 1200 + n as u64);
                if x < 0.09 {
                    let (c, ppu, _) = spot(s.cam, mark(q, side), 0.1);
                    star(&mut top, c, ppu * (1.0 - 5.0 * x), [255.0, 236.0, 160.0]);
                }
            }
        }
        let x = (u - at::BLOW) * q.beat;
        if x >= 0.0 {
            let p = if q.park {
                [0.0, 0.0]
            } else {
                q.rope.unwrap_or([0.0, 0.0])
            };
            bits(&mut top, s, p, x, 24, 0.8, 5.2, &STRAW, 1300);
        }
    }
    if !top.empty() {
        top.outline(1, INK);
        sh.put(&top);
    }
}

/// The bent shadow of the parked saucer.
pub(super) fn shadow(s: &Scene, sh: &mut Sheet) {
    if let Some((q, u)) = s.tr.crop(s.t)
        && q.park
        && (at::DONE..at::OFF + 0.4).contains(&u)
    {
        let k = part(u, at::DONE, at::BLOW);
        super::flight::shade(sh, s, [0.0, 0.0], 1.1 + 0.5 * k, 0.0);
    }
}
