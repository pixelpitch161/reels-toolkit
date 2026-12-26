//! EUPHONIUM's second form in the bold picture, IDENTITY CRISIS's switch: the bomb it lobs over its own head
//! (high, outlined, a plumb line down to whoever is under it) and the brass tubing that shows the two are about
//! to change places and then have (two tubes grow between them and three valves count it down). See `form2.rs`.

use bf_core::dmath;
use bf_picture::bold;
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::comic::{B_DARK, B_DEEP, B_LIGHT, B_MID, SHADOW, floor_disc, puff, tq};
use super::form2::{FIRE, HOT, SOOT, floor_line};
use super::{BRASS, BRASS_HI, EuphoniumLook, SMOKE, ShellRow};

/// How high the bomb goes, in ring units.
const APEX: f64 = 5.2;
/// How long the hook takes to reach the enemy, and the tubes to grow.
const REACH: f64 = 0.16;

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

/// Steam going up from the screen point `s`: flat comic puffs, in steps.
fn steam(img: &mut Pic, s: P2, age: f64, seed: u64) {
    let w = tq(age, 12.0) / 0.65;
    if !(0.0..1.0).contains(&w) {
        return;
    }
    for i in 0..4u64 {
        let dx = (px::rnd(seed, i) - 0.5) * 16.0;
        let up = (9.0 + 16.0 * px::rnd(seed, i + 9)) * bold::ease_out(w);
        puff(
            img,
            (s.0 + dx * (0.4 + w), s.1 - up),
            (2.5 + 3.5 * w) * (1.0 - 0.6 * w * w),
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
    pub(super) fn switch_setup(&mut self, p: &PictureCtx, k: usize) {
        self.switches.clear();
        if !self.form2 {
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
        self.switches.iter().any(|s| s.salvo == salvo)
    }

    /// The floor under the switch, hard-edged under the balls (comic look, `canvas_overlay`): the bomb's
    /// shadow, small and pale while it is high.
    pub(super) fn switch_floor(&self, p: &PictureCtx, cam: &Cam, t: f64, arr: &mut Img<f32>) {
        for sw in &self.switches {
            let age = tq(t - sw.t0, 12.0);
            let end = sw.secs + 0.5 * p.show.grid.beat;
            if !(0.0..end).contains(&age) {
                continue;
            }
            let s = age / end;
            let lift = dmath::pow((4.0 * s * (1.0 - s)).max(0.0), 0.6);
            floor_disc(
                arr,
                cam,
                sw.mark[0],
                sw.mark[1],
                0.6 - 0.3 * lift,
                SHADOW,
                0.25 + 0.3 * (1.0 - lift),
            );
        }
    }

    /// The switch: what tells that the two will change places, what shows that they have, and the bomb above.
    pub(super) fn switch_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if !self.form2 {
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
                tell(img, &x, age, sw.secs, wa, wb);
            }
            if let Some((ts, q, was)) = sw.swap
                && t >= ts
            {
                swapped(img, &x, t - ts, [was, q, sw.mark]);
            }
        }
    }

    /// The bombs in the air, over everything.
    pub(super) fn switch_bombs(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if !self.form2 {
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
                        puff(img, bold::at(cam, q.0, q.1, q.2), rp * (0.7 - 0.14 * i as f64));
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
            px::disc(img, c, rp, if hot { FIRE } else { B_DARK }, 1.0);
            px::disc(
                img,
                (c.0 - rp * 0.16, c.1 - rp * 0.18),
                rp * 0.8,
                if hot { HOT } else { B_MID },
                1.0,
            );
            let rock = 0.35 * dmath::sin(t * 7.0) + if falling { 0.5 } else { -0.2 };
            let band = (dmath::cos(rock) * rp * 0.98, dmath::sin(rock) * rp * 0.98);
            px::line(
                img,
                (c.0 - band.0, c.1 - band.1),
                (c.0 + band.0, c.1 + band.1),
                2.4,
                B_DEEP,
                1.0,
            );
            px::disc(img, (c.0 - rp * 0.4, c.1 - rp * 0.42), rp * 0.3, B_LIGHT, 1.0);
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
fn tell(img: &mut Pic, x: &Ctx<'_>, age: f64, secs: f64, wa: W2, wb: W2) {
    let (cam, drawn) = (x.cam, x.drawn);
    let u = age / secs;
    let last = u > 0.78 && x.flick.is_multiple_of(2);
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
        floor_line(img, drawn, &pts, swell, if last { B_LIGHT } else { B_DARK }, 1.0, true);
        let mid: Vec<P2> = pts.iter().map(|q| (q.0 - 0.5, q.1 - 1.0)).collect();
        floor_line(
            img,
            drawn,
            &mid,
            swell * 0.55,
            if last { BRASS_HI } else { B_MID },
            1.0,
            false,
        );
        let hi: Vec<P2> = pts.iter().map(|q| (q.0 - 1.0, q.1 - 1.8)).collect();
        floor_line(img, drawn, &hi, 1.4, B_LIGHT, 1.0, false);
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

/// What shows that the two have changed places, `sa` seconds after. `at` is where the Euphonium stood, where
/// the enemy stood (the Euphonium is there now) and the mark the enemy was put on.
fn swapped(img: &mut Pic, x: &Ctx<'_>, sa: f64, at: [W2; 3]) {
    let (cam, drawn, me, foe) = (x.cam, x.drawn, x.me, x.foe);
    let (pal, pal_o) = (bold::pale(x.col), bold::pale(x.col_o));
    let [was, q, mark] = at;
    if sa > 1.2 {
        return;
    }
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
    arrive(img, me, pal, sa, x.seed + 11);
    arrive(img, foe, pal_o, sa, x.seed + 17);
}
