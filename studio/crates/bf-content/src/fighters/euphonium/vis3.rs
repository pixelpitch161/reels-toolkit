//! EUPHONIUM's visual treatments, round 2 of the switch: the bomb it lobs over its own head (high, outlined, a
//! plumb line down to where it will land) and four ways to show that the two are about to change places and
//! then have: `LI4` trading places (two arrows fill up), `LI5` hook and chain, `LI6` revolving stage, `LI7`
//! brass tubing (three valves count it down). See `vis.rs`.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::bold;
use bf_picture::bold::floor;
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::lab::scene_half;
use super::vis::{FIRE, GOLD_L, HOT, HOT_L, SOOT, floor_line};
use super::{BRASS, BRASS_HI, EuphoniumLook, SMOKE, ShellRow};

/// How high the bomb goes, in ring units.
const APEX: f64 = 5.2;
/// How long the hook takes to reach the enemy, and the tubes to grow.
const REACH: f64 = 0.16;
/// How far past the two the stage's rim lies.
const STAGE: f64 = 0.95;

type P2 = (f64, f64);
type W2 = [f64; 2];

/// One call of the switch.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sw {
    /// The salvo of its bomb.
    salvo: i64,
    /// When it was called, and how long until the two change places.
    t0: f64,
    secs: f64,
    /// Where the Euphonium stood: the bomb comes down there.
    mark: W2,
    /// When they changed places, where the enemy stood then and where the Euphonium did.
    swap: Option<(f64, W2, W2)>,
    /// When a hit on the Euphonium broke the call.
    off: Option<f64>,
}

fn lerp(a: W2, b: W2, w: f64) -> W2 {
    [a[0] + (b[0] - a[0]) * w, a[1] + (b[1] - a[1]) * w]
}

fn dist(a: W2, b: W2) -> f64 {
    dmath::hypot(b[0] - a[0], b[1] - a[1])
}

/// A path over the floor from `a` to `b` in `n` steps that bows `bow` units to its left, `cut0` short of `a` and
/// `cut1` short of `b`.
fn bowed(a: W2, b: W2, bow: f64, cut0: f64, cut1: f64, n: usize) -> Vec<W2> {
    let len = dist(a, b).max(1e-6);
    let (ux, uz) = ((b[0] - a[0]) / len, (b[1] - a[1]) / len);
    let (w0, w1) = ((cut0 / len).min(0.45), 1.0 - (cut1 / len).min(0.45));
    (0..=n)
        .map(|i| {
            let w = w0 + (w1 - w0) * i as f64 / n as f64;
            let off = bow * 4.0 * w * (1.0 - w);
            [a[0] + (b[0] - a[0]) * w - uz * off, a[1] + (b[1] - a[1]) * w + ux * off]
        })
        .collect()
}

/// The half turn round `m` that starts at `from`, in `n` steps.
fn half_turn(m: W2, from: W2, n: usize) -> Vec<W2> {
    let r = dist(m, from);
    let a0 = dmath::atan2(from[1] - m[1], from[0] - m[0]);
    (0..=n)
        .map(|i| {
            let a = a0 + PI * i as f64 / n as f64;
            [m[0] + r * dmath::cos(a), m[1] + r * dmath::sin(a)]
        })
        .collect()
}

fn on_floor(cam: &Cam, pts: &[W2]) -> Vec<P2> {
    pts.iter().map(|q| bold::at(cam, q[0], q[1], 0.02)).collect()
}

/// The point `w` of the way along a path.
fn along<T: Copy>(pts: &[T], w: f64, mix: impl Fn(T, T, f64) -> T) -> T {
    let x = w.clamp(0.0, 1.0) * (pts.len() - 1) as f64;
    let i = (x.floor() as usize).min(pts.len().saturating_sub(2));
    mix(pts[i], pts[(i + 1).min(pts.len() - 1)], x - i as f64)
}

fn mix2(a: P2, b: P2, w: f64) -> P2 {
    (a.0 + (b.0 - a.0) * w, a.1 + (b.1 - a.1) * w)
}

/// The first `w` of a screen path.
fn part(pts: &[P2], w: f64) -> Vec<P2> {
    if pts.len() < 2 {
        return pts.to_vec();
    }
    let x = w.clamp(0.0, 1.0) * (pts.len() - 1) as f64;
    let i = (x.floor() as usize).min(pts.len() - 2);
    let mut out = pts[..=i].to_vec();
    out.push(mix2(pts[i], pts[i + 1], x - i as f64));
    out
}

/// The way a screen path is heading where it ends.
fn heading(pts: &[P2]) -> P2 {
    let (q, b) = (pts[pts.len() - 1], pts[pts.len().saturating_sub(3)]);
    let l = dmath::hypot(q.0 - b.0, q.1 - b.1).max(1e-6);
    ((q.0 - b.0) / l, (q.1 - b.1) / l)
}

/// An arrowhead on the end of a screen path.
fn arrowhead(img: &mut Pic, pts: &[P2], size: f64, col: V3, a: f64) {
    if pts.len() < 2 {
        return;
    }
    let (q, (ux, uy)) = (pts[pts.len() - 1], heading(pts));
    let tri = [
        (q.0 + ux * size, q.1 + uy * size),
        (q.0 - uy * size * 0.8, q.1 + ux * size * 0.8),
        (q.0 + uy * size * 0.8, q.1 - ux * size * 0.8),
    ];
    px::ink_poly(img, &tri, col, a);
}

/// The after-image of a ball that went along the screen path `pts`, `age` seconds after it left: a tail of its
/// colour that swells toward where it went, there in three frames and gone in half a second.
fn streak(img: &mut Pic, pts: &[P2], col: V3, rp: f64, age: f64) {
    let fade = 1.0 - age / 0.5;
    if fade <= 0.0 || pts.len() < 2 {
        return;
    }
    let reach = (age / 0.09).min(1.0) * 0.86;
    let n = 26;
    let mut core = Vec::new();
    for j in 0..=n {
        let w = f64::from(j) / f64::from(n) * 0.86;
        if w > reach {
            break;
        }
        let s = along(pts, w, mix2);
        px::disc(img, s, rp * (0.12 + 0.75 * w), col, fade * 0.8);
        core.push(s);
    }
    px::polyline(img, &core, 1.6, bold::WHITE, fade);
}

/// The floor path `path` at the height of a ball's middle, on the screen.
fn at_ball(cam: &Cam, path: &[W2]) -> Vec<P2> {
    path.iter().map(|q| bold::at(cam, q[0], q[1], R)).collect()
}

/// A leap through the air from the screen point `a` to `b`, `h` pixels high. `side` bows it further up the
/// screen (1) or back down (-1), so that two leaps the opposite way stay apart, also when one of the two stands
/// straight above the other.
fn leap(a: P2, b: P2, h: f64, side: f64, n: usize) -> Vec<P2> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = dmath::hypot(dx, dy).max(1e-6);
    let (ux, uy) = (dx / l, dy / l);
    let (nx, ny) = if -ux > 0.0 || (ux == 0.0 && uy > 0.0) {
        (-uy, ux)
    } else {
        (uy, -ux)
    };
    let lat = side * (10.0 + 24.0 * uy.abs());
    (0..=n)
        .map(|i| {
            let w = i as f64 / n as f64;
            let arc = 4.0 * w * (1.0 - w);
            (a.0 + dx * w + nx * lat * arc, a.1 + dy * w + (ny * lat - h) * arc)
        })
        .collect()
}

/// The stretch of a screen path from `w0` to `w1` of its length.
fn stretch(pts: &[P2], w0: f64, w1: f64) -> Vec<P2> {
    let n = pts.len().max(2) * 2;
    (0..=n)
        .map(|i| along(pts, w0 + (w1 - w0) * i as f64 / n as f64, mix2))
        .collect()
}

/// How far the tubes bow out: enough to go round both when they stand close.
fn tube_bow(d: f64) -> f64 {
    (0.1 * d + 0.2).max(1.25 - 0.3 * d)
}

/// A ball has arrived: a ring of its colour jumps off it, and chips.
fn arrive(img: &mut Pic, d: &DrawnBall, col: V3, age: f64, seed: u64) {
    let u = age / 0.45;
    if u >= 1.0 {
        return;
    }
    px::ink_ring(
        img,
        d.s,
        d.rp * (1.15 + 1.0 * bold::ease_out(u)),
        1.0 + 2.5 * (1.0 - u),
        col,
        1.0 - u,
    );
    if age < 0.12 {
        px::ring(img, d.s, d.rp * 1.12, 2.5, bold::WHITE, 1.0 - age / 0.12);
    }
    px::chips(img, d.s, age, 0.45, 8, d.rp * 2.4, seed, col);
}

/// A puff of steam going up from the screen point `s`.
fn steam(img: &mut Pic, s: P2, age: f64, seed: u64) {
    let w = age / 0.65;
    if !(0.0..1.0).contains(&w) {
        return;
    }
    for i in 0..5u64 {
        let dx = (px::rnd(seed, i) - 0.5) * 16.0;
        let up = (9.0 + 16.0 * px::rnd(seed, i + 9)) * bold::ease_out(w);
        px::disc(
            img,
            (s.0 + dx * (0.4 + w), s.1 - up),
            3.0 + 4.0 * w,
            SMOKE,
            0.8 * (1.0 - w),
        );
    }
}

/// The flared mouth of a tube that ends at `tip`, opening along `dir`.
fn mouth(img: &mut Pic, tip: P2, dir: P2, col: V3, a: f64) {
    let (nx, ny) = (-dir.1, dir.0);
    let out = (tip.0 + dir.0 * 6.0, tip.1 + dir.1 * 6.0);
    let flare = [
        (tip.0 + nx * 3.3, tip.1 + ny * 3.3),
        (out.0 + nx * 7.5, out.1 + ny * 7.5),
        (out.0 - nx * 7.5, out.1 - ny * 7.5),
        (tip.0 - nx * 3.3, tip.1 - ny * 3.3),
    ];
    px::ink_poly(img, &flare, col, a);
    px::line(img, flare[1], flare[2], 1.4, BRASS_HI, a);
}

/// The runs of a floor ring round `m` that lie inside the ropes, on the screen.
fn rim_runs(cam: &Cam, m: W2, r: f64) -> Vec<Vec<P2>> {
    let lim = scene_half() - 0.1;
    let mut runs = vec![Vec::new()];
    for i in 0..=56 {
        let a = f64::from(i) * TAU / 56.0;
        let (x, z) = (m[0] + r * dmath::cos(a), m[1] + r * dmath::sin(a));
        if x.abs() <= lim && z.abs() <= lim {
            runs.last_mut().unwrap().push(bold::at(cam, x, z, 0.02));
        } else if !runs.last().unwrap().is_empty() {
            runs.push(Vec::new());
        }
    }
    runs
}

/// The bomb's place at `t`: straight up out of the bell, a long hang at the top, and down fast.
fn bomb_pos(sh: &ShellRow, t: f64) -> (f64, f64, f64, f64) {
    let s = ((t - sh.t0) / (sh.t1 - sh.t0).max(1e-6)).clamp(0.0, 1.0);
    let lift = dmath::pow((4.0 * s * (1.0 - s)).max(0.0), 0.6);
    let w = bold::ease_out((s / 0.2).min(1.0));
    let (x, z) = (sh.x0 + (sh.x1 - sh.x0) * w, sh.z0 + (sh.z1 - sh.z0) * w);
    (x, z, R * 1.7 * (1.0 - s) + 0.05 * s + APEX * lift, s)
}

/// What the looks need of a frame.
struct Ctx<'a> {
    cam: &'a Cam,
    drawn: &'a [DrawnBall],
    t: f64,
    flick: u64,
    me: &'a DrawnBall,
    foe: &'a DrawnBall,
    /// The Euphonium's colour and the enemy's.
    col: V3,
    col_o: V3,
    seed: u64,
}

impl EuphoniumLook {
    /// Reads the calls of the switch from the recording.
    pub(super) fn vis3_setup(&mut self, p: &PictureCtx, k: usize) {
        self.switches.clear();
        if self.vis.i < 4 {
            return;
        }
        let mut shell = (f64::NEG_INFINITY, -1);
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            match e.kind.as_str() {
                "fx_shell" => shell = (e.t, e.i(3)),
                "switch_call" => self.switches.push(Sw {
                    salvo: if (shell.0 - e.t).abs() < 1e-6 { shell.1 } else { -1 },
                    t0: e.t,
                    secs: e.f(3),
                    mark: [e.f(4), e.f(5)],
                    swap: None,
                    off: None,
                }),
                "switch" => {
                    if let Some(s) = self.switches.last_mut() {
                        s.swap = Some((e.t, [e.f(5), e.f(6)], [e.f(7), e.f(8)]));
                    }
                }
                "switch_off" => {
                    if let Some(s) = self.switches.last_mut()
                        && s.swap.is_none()
                    {
                        s.off = Some(e.t);
                    }
                }
                _ => {}
            }
        }
    }

    /// Whether a salvo is the switch's bomb, drawn here.
    pub(super) fn bomb(&self, salvo: i64) -> bool {
        self.vis.i >= 4 && self.switches.iter().any(|s| s.salvo == salvo)
    }

    /// The floor under the switch.
    pub(super) fn vis3_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if self.vis.i < 4 {
            return;
        }
        let (k, t) = (self.k, c.t.min(p.t_ko));
        let i = p.sim_i(t);
        let (wa, wb) = (p.run.p(i, k), p.run.p(i, 1 - k));
        for sw in &self.switches {
            let age = t - sw.t0;
            if !(0.0..sw.secs + 1.2).contains(&age) {
                continue;
            }
            // the bomb's shadow, small while it is high
            if age < sw.secs + 0.5 * p.show.grid.beat {
                let s = age / (sw.secs + 0.5 * p.show.grid.beat);
                let lift = dmath::pow((4.0 * s * (1.0 - s)).max(0.0), 0.6);
                floor::shade(
                    ic,
                    c,
                    sw.mark[0],
                    sw.mark[1],
                    0.95 - 0.45 * lift,
                    0.3 + 0.25 * (1.0 - lift),
                );
            }
            let live = age < sw.secs && !sw.off.is_some_and(|ts| t >= ts);
            if self.vis.i == 6 {
                // the stage: a dark round plate with a lit rim and spokes
                let (a, b, turn, k_in) = match sw.swap {
                    Some((ts, q, was)) if t >= ts => {
                        let sa = t - ts;
                        let turn = PI * bold::ease_out((sa / 0.22).min(1.0));
                        (was, q, turn, (1.0 - sa / 0.9).max(0.0))
                    }
                    _ if live => {
                        let u = age / sw.secs;
                        // it strains against its catch, harder as the count runs out
                        (wa, wb, 0.07 * u * dmath::sin(t * 26.0), (age / 0.15).min(1.0))
                    }
                    _ => continue,
                };
                if k_in <= 0.0 {
                    continue;
                }
                let (m, r) = (lerp(a, b, 0.5), dist(a, b) / 2.0 + STAGE);
                let base = dmath::atan2(b[1] - a[1], b[0] - a[0]) + turn;
                floor::shade(ic, c, m[0], m[1], r, 0.5 * k_in);
                let hot = sw.swap.is_some_and(|(ts, ..)| t >= ts && t - ts < 0.14);
                let tint = if hot { HOT_L } else { GOLD_L };
                floor::ring(ic, c, m[0], m[1], r - 0.04, 0.07, tint, 1.5 * k_in);
                floor::ring(ic, c, m[0], m[1], r * 0.4, 0.03, tint, 0.9 * k_in);
                let blur = if turn > 0.1 && turn < PI - 0.02 { 3 } else { 1 };
                for i in 0..6 {
                    for j in 0..blur {
                        let ang = base + f64::from(i) * TAU / 6.0 - 0.14 * f64::from(j);
                        let rim = [m[0] + r * 0.96 * dmath::cos(ang), m[1] + r * 0.96 * dmath::sin(ang)];
                        let k_s = if i % 3 == 0 { 1.6 } else { 0.9 };
                        floor::lane(ic, c, m, rim, 0.045, tint, k_s * k_in / f64::from(j + 1));
                    }
                }
            }
        }
    }

    /// The switch: what tells that the two will change places, what shows that they have, and the bomb above.
    pub(super) fn vis3_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let v = self.vis;
        if v.i < 4 {
            return;
        }
        let k = self.k;
        let t = f.t.min(p.t_ko);
        let (Some(me), Some(foe)) = (drawn.iter().find(|d| d.k == k), drawn.iter().find(|d| d.k == 1 - k)) else {
            return;
        };
        let i = p.sim_i(t);
        let (wa, wb) = (p.run.p(i, k), p.run.p(i, 1 - k));
        for sw in &self.switches {
            let age = t - sw.t0;
            if !(0.0..sw.secs + 1.2).contains(&age) {
                continue;
            }
            let x = Ctx {
                cam: f.cam,
                drawn,
                t,
                flick: (f.f / 2) as u64,
                me,
                foe,
                col: p.col[k],
                col_o: p.col[1 - k],
                seed: (sw.t0 * 1000.0) as u64,
            };
            if let Some(ts) = sw.off
                && t >= ts
            {
                // broken: what tied them falls apart between them
                let mid = mix2(me.s, foe.s, 0.5);
                px::chips(img, mid, t - ts, 0.4, 9, 30.0, x.seed, SOOT);
                px::chips(img, me.s, t - ts, 0.4, 6, 24.0, x.seed + 3, BRASS);
            } else if age < sw.secs {
                tell(img, &x, v.i, age, sw.secs, wa, wb);
            }
            if let Some((ts, q, was)) = sw.swap
                && t >= ts
            {
                swapped(img, &x, v.i, t - ts, [was, q, sw.mark]);
            }
        }
    }

    /// The bombs in the air, over everything.
    pub(super) fn vis3_bombs(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if self.vis.i < 4 {
            return;
        }
        let t = f.t.min(p.t_ko);
        let flick = (f.f / 2) as u64;
        for sh in self.live_shells(p, t) {
            if !self.bomb(sh.salvo) || sh.ts.is_some_and(|ts| t >= ts) {
                continue;
            }
            let (x, z, y, s) = bomb_pos(&sh, t);
            if s <= 0.0 || s >= 1.0 {
                continue;
            }
            let cam = f.cam;
            let c = bold::at(cam, x, z, y);
            let rp = (0.42 * bold::px_per_unit(cam, x, z, y)).max(8.0);
            let falling = s > 0.5;
            // the plumb line: dashes run down it to whoever stands underneath
            let foot = bold::at(cam, sh.x1, sh.z1, R);
            let under = drawn
                .iter()
                .find(|d| dmath::hypot(d.s.0 - foot.0, d.s.1 - foot.1) < d.rp * 1.2);
            let end = under.map_or(foot, |d| (d.s.0, d.s.1 - d.rp - 2.0));
            let top = (c.0, c.1 + rp + 3.0);
            let len = dmath::hypot(end.0 - top.0, end.1 - top.1);
            if end.1 > top.1 + 4.0 {
                let danger = s > 0.8 && flick.is_multiple_of(2);
                let n = (len / 7.0).ceil() as u32;
                let run = (t * 5.0).fract();
                for i in 0..n {
                    let w0 = (f64::from(i) + run) / f64::from(n);
                    let w1 = (w0 + 0.5 / f64::from(n)).min(1.0);
                    if w0 < 1.0 {
                        px::ink_line(
                            img,
                            mix2(top, end, w0),
                            mix2(top, end, w1),
                            1.4,
                            if danger { HOT } else { BRASS_HI },
                            0.95,
                        );
                    }
                }
                // and an arrowhead where it will come down
                let tip = (end.0, end.1 + 1.0);
                px::ink_poly(
                    img,
                    &[tip, (tip.0 - 4.5, tip.1 - 7.0), (tip.0 + 4.5, tip.1 - 7.0)],
                    if danger { HOT } else { BRASS },
                    1.0,
                );
            }
            // its way: smoke under it going up, streaks over it coming down
            if s < 0.3 {
                for i in 1..=4u64 {
                    let q = bomb_pos(&sh, t - 0.035 * i as f64);
                    if q.3 > 0.0 {
                        px::disc(
                            img,
                            bold::at(cam, q.0, q.1, q.2),
                            rp * (0.75 - 0.12 * i as f64),
                            SMOKE,
                            0.8 - 0.15 * i as f64,
                        );
                    }
                }
                px::speed_lines(img, c, rp * 1.2, (0.0, -1.0), 20.0, 5, SMOKE, 0.9);
            } else if s > 0.78 {
                px::speed_lines(img, c, rp * 1.2, (0.0, 1.0), 26.0, 6, BRASS_HI, 0.9);
            }
            // drops of brass fall off it
            for i in 0..3u64 {
                let ph = (t * 2.4 + i as f64 / 3.0).fract();
                let q = (c.0 + (i as f64 - 1.0) * rp * 0.55, c.1 + rp * 0.8 + ph * ph * rp * 2.6);
                px::ink_disc(img, q, 2.4 * (1.0 - ph) + 0.8, BRASS, 1.0 - ph);
            }
            // the bomb: a white rim, a dark rim, a ball of brass that glows, a band round it, a lit fuse
            let hot = s > 0.8 && flick.is_multiple_of(2);
            px::disc(img, c, rp + 3.6, bold::WHITE, 1.0);
            px::disc(img, c, rp + 2.0, bold::INK, 1.0);
            px::disc(img, c, rp, if hot { FIRE } else { bold::deep(BRASS) }, 1.0);
            px::disc(
                img,
                (c.0 - rp * 0.12, c.1 - rp * 0.14),
                rp * 0.84,
                if hot { HOT } else { BRASS },
                1.0,
            );
            let rock = 0.35 * dmath::sin(t * 7.0) + if falling { 0.5 } else { -0.2 };
            let band = (dmath::cos(rock) * rp * 0.98, dmath::sin(rock) * rp * 0.98);
            px::line(
                img,
                (c.0 - band.0, c.1 - band.1),
                (c.0 + band.0, c.1 + band.1),
                2.4,
                bold::deep(BRASS),
                1.0,
            );
            px::disc(img, (c.0 - rp * 0.4, c.1 - rp * 0.42), rp * 0.3, BRASS_HI, 1.0);
            px::disc(img, (c.0 - rp * 0.46, c.1 - rp * 0.48), rp * 0.12, bold::WHITE, 1.0);
            let nub = (c.0 + rp * 0.5, c.1 - rp * 0.86);
            let tip = (nub.0 + rp * 0.34, nub.1 - rp * 0.42);
            px::ink_line(img, nub, tip, 2.0, SOOT, 1.0);
            px::ink_star(
                img,
                tip,
                4.5 + 3.0 * px::rnd(flick, 3),
                1.8,
                5,
                flick as f64 * 0.9,
                HOT,
                1.0,
            );
            px::chips(img, tip, (t * 6.0).fract() * 0.16, 0.16, 4, 12.0, flick, FIRE);
        }
    }
}

/// What tells that the two will change places: `age` seconds into a count of `secs`.
fn tell(img: &mut Pic, x: &Ctx<'_>, look: u8, age: f64, secs: f64, wa: W2, wb: W2) {
    let (cam, drawn, me, foe) = (x.cam, x.drawn, x.me, x.foe);
    let u = age / secs;
    let (pal, pal_o) = (bold::pale(x.col), bold::pale(x.col_o));
    let last = u > 0.78 && x.flick.is_multiple_of(2);
    match look {
        4 => {
            // each is shown its leap: an arc through the air to the other that fills from its head to the
            // arrowhead over the other's
            let grow = bold::ease_out((age / 0.14).min(1.0));
            for (pts, c0) in [
                (leap(me.s, foe.s, me.rp * 3.2, 1.0, 30), x.col),
                (leap(foe.s, me.s, foe.rp * 1.4, -1.0, 30), x.col_o),
            ] {
                let pts = stretch(&pts, 0.1, 0.1 + 0.8 * grow);
                for q in pts.iter().step_by(3) {
                    px::ink_disc(img, *q, 1.1, bold::pale(c0), 1.0);
                }
                let c1 = if last { bold::WHITE } else { c0 };
                px::ink_polyline(img, &part(&pts, u), 3.6, c1, 1.0);
                arrowhead(img, &pts, 6.5 + 1.5 * dmath::sin(age * 14.0).abs(), c1, 1.0);
            }
        }
        5 => {
            // a hook on a chain flies out and clamps on; the slack is pulled out of the chain, and a bead of
            // each colour runs along it to the other end
            let way = (foe.s.0 - me.s.0, foe.s.1 - me.s.1);
            let wl = dmath::hypot(way.0, way.1).max(1e-6);
            let (ux, uy) = (way.0 / wl, way.1 / wl);
            let a = (me.s.0 + ux * me.rp * 1.12, me.s.1 + uy * me.rp * 1.12);
            let b = (foe.s.0 - ux * foe.rp * 1.12, foe.s.1 - uy * foe.rp * 1.12);
            let out = bold::ease_out((age / REACH).min(1.0));
            let end = mix2(a, b, out);
            let len = dmath::hypot(end.0 - a.0, end.1 - a.1);
            let taut = bold::ease_in(u);
            let (nx, ny) = if ux < 0.0 { (uy, -ux) } else { (-uy, ux) };
            let slack = (1.0 - taut) * (15.0 + 0.1 * len) * out;
            let brass = if last { HOT } else { BRASS };
            let at = |w: f64| {
                let shake = taut * 1.5 * dmath::sin(w * PI * 5.0 + x.t * 55.0) * dmath::sin(w * PI);
                let off = slack * 4.0 * w * (1.0 - w) + shake;
                let q = mix2(a, end, w);
                (q.0 + nx * off, q.1 + ny * off)
            };
            let n = (((len + 1.6 * slack) / 6.5) as usize).max(4);
            for i in 0..=n {
                let w = i as f64 / n as f64;
                if i % 2 == 0 {
                    px::ink_ring(img, at(w), 3.1, 1.6, brass, 1.0);
                } else {
                    let h = 0.45 / n as f64;
                    px::ink_line(img, at(w - h), at(w + h), 2.0, BRASS_HI, 1.0);
                }
            }
            if out < 1.0 {
                let ang = dmath::atan2(uy, ux);
                px::ink_arc(img, end, 4.5, 2.0, ang - 2.0, ang + 2.0, BRASS_HI, 1.0);
                return;
            }
            let since = age - REACH;
            for (d, amt, seed) in [(foe, 1.0, 1u64), (me, 0.5, 2)] {
                let j = taut * amt * 1.6;
                let c = (
                    d.s.0 + j * (px::rnd(x.flick + seed, 1) - 0.5),
                    d.s.1 + j * (px::rnd(x.flick + seed, 2) - 0.5),
                );
                px::ink_ring(img, c, d.rp * 1.18, 4.2, brass, 1.0);
                px::ring(img, c, d.rp * 1.18 - 1.2, 1.0, BRASS_HI, 1.0);
                for r in 0..4 {
                    let ang = f64::from(r) * TAU / 4.0 + PI / 4.0;
                    px::disc(
                        img,
                        (c.0 + d.rp * 1.18 * dmath::cos(ang), c.1 + d.rp * 1.18 * dmath::sin(ang)),
                        1.7,
                        bold::INK,
                        1.0,
                    );
                }
            }
            if since < 0.22 {
                px::ink_star(
                    img,
                    b,
                    5.0 + 50.0 * since,
                    2.5,
                    6,
                    x.seed as f64,
                    bold::WHITE,
                    1.0 - since / 0.22,
                );
                px::chips(img, b, since, 0.22, 6, 20.0, x.seed, BRASS_HI);
            }
            let w = (since / (secs - REACH)).clamp(0.0, 1.0);
            for (q, c0) in [(at(w), x.col), (at(1.0 - w), x.col_o)] {
                px::disc(img, q, 7.6, bold::WHITE, 1.0);
                px::ink_disc(img, q, 5.4, c0, 1.0);
            }
        }
        6 => {
            // a round stage under both: its rim, arrows that run round it faster and faster, a seat for each
            let (m, r) = (lerp(wa, wb, 0.5), dist(wa, wb) / 2.0 + STAGE);
            let k_in = (age / 0.15).min(1.0);
            for run in rim_runs(cam, m, r) {
                floor_line(img, drawn, &run, 2.6, if last { HOT } else { BRASS }, k_in, true);
            }
            let spin = age * (1.4 + 3.2 * u);
            let lim = scene_half() - 0.15;
            let n = ((r * 4.5).round() as i32).max(6);
            for i in 0..n {
                let a0 = spin + f64::from(i) * TAU / f64::from(n);
                let at = |da: f64, dr: f64| {
                    let (qx, qz) = (
                        m[0] + (r + dr) * dmath::cos(a0 + da),
                        m[1] + (r + dr) * dmath::sin(a0 + da),
                    );
                    (qx.abs() <= lim && qz.abs() <= lim).then(|| bold::at(cam, qx, qz, 0.02))
                };
                let reach = 0.4 / r.max(0.5);
                if let (Some(tip), Some(l), Some(rr)) = (at(reach, 0.0), at(-reach * 0.4, 0.3), at(-reach * 0.4, -0.3))
                    && !drawn
                        .iter()
                        .any(|d| dmath::hypot(tip.0 - d.s.0, tip.1 - d.s.1) < d.rp * 1.25)
                {
                    px::ink_poly(img, &[tip, l, rr], if last { bold::WHITE } else { BRASS_HI }, k_in);
                }
            }
            let hub = bold::at(cam, m[0], m[1], 0.02);
            px::ink_disc(img, hub, 4.0, BRASS, k_in);
            px::disc(img, hub, 1.8, BRASS_HI, k_in);
            for (w, c0) in [(wa, pal_o), (wb, pal)] {
                let seat: Vec<P2> = (0..=24)
                    .map(|i| {
                        let a = f64::from(i) * TAU / 24.0;
                        bold::at(cam, w[0] + 0.82 * dmath::cos(a), w[1] + 0.82 * dmath::sin(a), 0.02)
                    })
                    .collect();
                floor_line(img, drawn, &seat, 2.0, if last { bold::WHITE } else { c0 }, k_in, true);
            }
        }
        _ => {
            // two brass tubes grow from it to the enemy, a mouth at each end; three valves go down one by one
            let bow = tube_bow(dist(wa, wb));
            let grow = bold::ease_out((age / REACH).min(1.0));
            let swell = if last { 8.0 } else { 6.6 };
            let there = bowed(wa, wb, bow, 0.78, 0.82, 26);
            for (path, mine) in [(there.clone(), true), (bowed(wb, wa, bow, 0.82, 0.78, 26), false)] {
                let mut pts = on_floor(cam, &path);
                // both grow out of the Euphonium
                if !mine {
                    pts.reverse();
                }
                let pts = part(&pts, grow);
                floor_line(img, drawn, &pts, swell, if last { BRASS_HI } else { BRASS }, 1.0, true);
                let hi: Vec<P2> = pts.iter().map(|q| (q.0 - 1.0, q.1 - 1.6)).collect();
                floor_line(img, drawn, &hi, 1.6, BRASS_HI, 0.95, false);
                let mut back = pts.clone();
                back.reverse();
                mouth(img, pts[pts.len() - 1], heading(&pts), BRASS, 1.0);
                mouth(img, back[back.len() - 1], heading(&back), BRASS, 1.0);
            }
            if grow < 1.0 {
                return;
            }
            for (n, (w, press)) in [(0.36, 0.3), (0.5, 0.55), (0.64, 0.8)].into_iter().enumerate() {
                let q = along(&there, w, lerp);
                let base = bold::at(cam, q[0], q[1], 0.02);
                let down = u >= press;
                let bob = if down {
                    0.0
                } else {
                    1.2 * dmath::sin(x.t * 9.0 + n as f64)
                };
                let cap = (base.0, base.1 - if down { 8.0 } else { 17.0 + bob });
                px::ink_line(img, (base.0, base.1 + 2.0), (base.0, base.1 - 8.0), 7.0, BRASS, 1.0);
                px::line(
                    img,
                    (base.0 - 1.5, base.1 + 1.0),
                    (base.0 - 1.5, base.1 - 7.0),
                    1.4,
                    BRASS_HI,
                    1.0,
                );
                px::ink_line(img, (base.0, base.1 - 8.0), cap, 2.0, BRASS_HI, 1.0);
                px::ink_disc(img, cap, 4.8, if down { HOT } else { BRASS_HI }, 1.0);
                let since = age - press * secs;
                if (0.0..0.2).contains(&since) {
                    px::ring(img, cap, 4.0 + 60.0 * since, 2.0, bold::WHITE, 1.0 - since / 0.2);
                    px::chips(img, cap, since, 0.2, 5, 16.0, x.seed + n as u64, HOT);
                }
            }
        }
    }
}

/// What shows that the two have changed places, `sa` seconds after. `at` is where the Euphonium stood, where
/// the enemy stood (the Euphonium is there now) and the mark the enemy was put on.
fn swapped(img: &mut Pic, x: &Ctx<'_>, look: u8, sa: f64, at: [W2; 3]) {
    let (cam, drawn, me, foe) = (x.cam, x.drawn, x.me, x.foe);
    let (pal, pal_o) = (bold::pale(x.col), bold::pale(x.col_o));
    let [was, q, mark] = at;
    if sa > 1.2 {
        return;
    }
    match look {
        4 => {
            // each has leapt: its arc stays a moment, dust where it came down
            let fade = 1.0 - sa / 0.7;
            let (a, b, c) = (
                bold::at(cam, was[0], was[1], R),
                bold::at(cam, q[0], q[1], R),
                bold::at(cam, mark[0], mark[1], R),
            );
            for (pts, c0, rp, land) in [
                (leap(a, b, me.rp * 3.2, 1.0, 30), x.col, me.rp, q),
                (leap(b, c, foe.rp * 1.4, -1.0, 30), x.col_o, foe.rp, mark),
            ] {
                if fade > 0.0 {
                    let arc = stretch(&pts, 0.1, 0.9);
                    let c1 = if sa < 0.1 { bold::WHITE } else { c0 };
                    px::ink_polyline(img, &arc, 1.2 + 2.4 * fade, c1, fade);
                    arrowhead(img, &arc, 7.0, c1, fade);
                }
                streak(img, &pts, c0, rp, sa);
                let w = sa / 0.5;
                if w < 1.0 {
                    let r = 0.75 + 0.7 * bold::ease_out(w);
                    let ring: Vec<P2> = (0..=28)
                        .map(|i| {
                            let a = f64::from(i) * TAU / 28.0;
                            bold::at(cam, land[0] + r * dmath::cos(a), land[1] + r * dmath::sin(a), 0.02)
                        })
                        .collect();
                    floor_line(img, drawn, &ring, 1.0 + 2.0 * (1.0 - w), SMOKE, 1.0 - w, false);
                }
            }
        }
        5 => {
            // the chain hauls each past the other and snaps
            let (a, b) = (bold::at(cam, was[0], was[1], R), bold::at(cam, q[0], q[1], R));
            streak(img, &at_ball(cam, &[was, q]), x.col, me.rp, sa);
            streak(img, &at_ball(cam, &[q, mark]), x.col_o, foe.rp, sa);
            if sa < 0.14 {
                let k = 1.0 - sa / 0.14;
                px::ink_line(img, a, b, 1.0 + 3.0 * k, bold::WHITE, k);
                px::ink_star(img, mix2(a, b, 0.5), 8.0 + 130.0 * sa, 5.0, 8, x.seed as f64, HOT, k);
            }
            for i in 0..7u64 {
                let c = mix2(a, b, (i as f64 + 0.5) / 7.0);
                px::chips(
                    img,
                    c,
                    sa,
                    0.55,
                    4,
                    24.0,
                    x.seed + i,
                    if i % 2 == 0 { BRASS } else { BRASS_HI },
                );
            }
            // the shackles spring open
            let w = sa / 0.4;
            if w < 1.0 {
                for d in [me, foe] {
                    let off = 3.0 + 16.0 * bold::ease_out(w);
                    px::ink_arc(
                        img,
                        (d.s.0 - off, d.s.1),
                        d.rp * 1.18,
                        4.0,
                        PI * 0.5,
                        PI * 1.5,
                        BRASS,
                        1.0 - w,
                    );
                    px::ink_arc(
                        img,
                        (d.s.0 + off, d.s.1),
                        d.rp * 1.18,
                        4.0,
                        -PI * 0.5,
                        PI * 0.5,
                        BRASS,
                        1.0 - w,
                    );
                }
            }
            if sa < 0.3 {
                let k = 1.0 - sa / 0.3;
                px::speed_lines(img, me.s, me.rp, (b.0 - a.0, b.1 - a.1), 24.0, 7, pal, k);
                px::speed_lines(img, foe.s, foe.rp, (a.0 - b.0, a.1 - b.1), 24.0, 7, pal_o, k);
            }
        }
        6 => {
            // the stage has turned half round: each rode its half of the rim, dust flies off the edge
            let (m, r) = (lerp(was, q, 0.5), dist(was, q) / 2.0 + STAGE);
            let fade = 1.0 - sa / 0.9;
            if fade > 0.0 {
                for run in rim_runs(cam, m, r) {
                    floor_line(
                        img,
                        drawn,
                        &run,
                        2.6,
                        if sa < 0.14 { bold::WHITE } else { BRASS },
                        fade,
                        true,
                    );
                }
                let hub = bold::at(cam, m[0], m[1], 0.02);
                px::ink_disc(img, hub, 4.0, BRASS, fade);
            }
            streak(img, &at_ball(cam, &half_turn(m, was, 20)), x.col, me.rp, sa);
            streak(
                img,
                &at_ball(cam, &half_turn(lerp(q, mark, 0.5), q, 20)),
                x.col_o,
                foe.rp,
                sa,
            );
            let w = sa / 0.6;
            if w < 1.0 {
                let lim = scene_half();
                for i in 0..12u64 {
                    let ang = i as f64 * TAU / 12.0 + px::rnd(x.seed, i);
                    let d = r + 0.1 + 0.6 * bold::ease_out(w);
                    let (qx, qz) = (m[0] + d * dmath::cos(ang), m[1] + d * dmath::sin(ang));
                    if qx.abs() <= lim && qz.abs() <= lim {
                        px::disc(
                            img,
                            bold::at(cam, qx, qz, 0.1 + 0.25 * w),
                            3.5 + 3.5 * w,
                            SMOKE,
                            0.75 * (1.0 - w),
                        );
                    }
                }
            }
        }
        _ => {
            // each shoots through its tube and out of the far mouth; steam, and the tubes go
            let bow = tube_bow(dist(was, q));
            let fade = 1.0 - sa / 0.8;
            let go = sa / 0.15;
            for (path, c0, seed) in [
                (bowed(was, q, bow, 0.78, 0.82, 26), x.col, 0u64),
                (bowed(q, mark, bow, 0.82, 0.78, 26), x.col_o, 5),
            ] {
                let pts = on_floor(cam, &path);
                if fade > 0.0 {
                    let c1 = if sa < 0.1 { bold::WHITE } else { BRASS };
                    floor_line(img, drawn, &pts, 1.5 + 5.0 * fade, c1, fade, true);
                    let mut back = pts.clone();
                    back.reverse();
                    mouth(img, pts[pts.len() - 1], heading(&pts), BRASS, fade);
                    mouth(img, back[back.len() - 1], heading(&back), BRASS, fade);
                }
                if go < 1.0 {
                    for (lag, r) in [(0.0, 7.5), (0.12, 6.0), (0.24, 4.5)] {
                        if go - lag > 0.0 {
                            let c = along(&pts, go - lag, mix2);
                            px::disc(img, c, r + 1.6, bold::WHITE, 1.0);
                            px::ink_disc(img, c, r, c0, 1.0);
                        }
                    }
                }
                steam(img, pts[pts.len() - 1], sa - 0.12, x.seed + seed);
                steam(img, pts[0], sa - 0.05, x.seed + seed + 20);
            }
        }
    }
    arrive(img, me, pal, sa, x.seed + 11);
    arrive(img, foe, pal_o, sa, x.seed + 17);
}
