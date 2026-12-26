//! OPHICLEIDE's look (a Studio fighter: no kit look to match). The ball is its model (a tarnished-brass bass
//! ophicleide built from web photos) and it is the serpent's head. Behind it lies the KEYED SERPENT: a brass body
//! along the path the ball took, rebuilt from the ball's recorded positions and the recorded `SERPENT` rows, which
//! flashes when its keys clap shut; a bite is a key snapping out on its lever onto the enemy. SHED SKIN leaves a pale husk on the canvas; CONSTRICT winds the body round the
//! enemy, pulls the loop tight and squashes the enemy on every squeeze; THE SERPENT is a long black wooden snake
//! with yellow eyes that winds in from outside the ropes. It breaks into brass, keys and its crook.
//!
//! Both looks (this one and `bold.rs`) draw from the same lines: [`OphicleideLook::body_line`] and
//! [`OphicleideLook::great_at`].

use bf_core::dmath;
use bf_core::event::{Event, Value};
use bf_core::py::{py_max, py_min};
use bf_core::roster::FighterCfg;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::fx::Emit;
use bf_picture::img::Img;
use bf_picture::look::{DefaultLook, FrameCtx, Fx, Look, Phase, Spark};
use bf_picture::np;
use bf_picture::raster::Frame;
use bf_picture::ring::state::BallState;
use bf_picture::ring::{self, PictureCtx};
use bf_picture::scene::{R_BALL as R, to_world};
use bf_picture::shadows::proj_point;

use super::form2::{Second, poster};
use super::state::{self, Row};
use crate::fighters::shared::reeds::{self, Num};

/// The same moves with the bold effects.
#[path = "bold.rs"]
mod bold;

/// The body's brass, and its shaded side.
const BRASS: V3 = [222.0, 184.0, 72.0];
const BRASS_DK: V3 = [128.0, 98.0, 22.0];
/// A key cup's pale pad.
const PAD: V3 = [240.0, 228.0, 190.0];
/// A shed husk: old, pale skin, and the hollow inside it.
const HUSK: V3 = [226.0, 216.0, 182.0];
const HOLLOW: V3 = [112.0, 104.0, 92.0];
/// The great serpent's black wood.
const WOOD: V3 = [46.0, 38.0, 50.0];
/// Its eyes.
const EYE: V3 = [255.0, 214.0, 64.0];
/// A bright flash.
const HOT: V3 = [255.0, 244.0, 208.0];
/// Seconds a let-go coil takes to shrink back to the body's own length.
const RELAX_S: f64 = 0.35;
/// Seconds the enemy stays squashed after a squeeze.
const SQUASH_S: f64 = 0.16;
/// Seconds a key that snapped out and bit stays out.
const SNAP_S: f64 = 0.13;
/// How much of the great serpent shows behind its head, in ring units.
const GREAT_LEN: f64 = 8.0;
/// A recorded step longer than this is a jump (a rewind, a throw), not a slither.
const JUMP: f64 = 1.5;

/// A hit's kind (`e[7]`), or `""`.
fn how(e: &Event) -> &str {
    match (e.kind.as_str(), e.fields.get(5)) {
        ("hit", Some(Value::Str(s))) => s,
        _ => "",
    }
}

/// The event's fighter as a side.
fn owner(e: &Event) -> usize {
    e.who().filter(|&k| k < 2).unwrap_or(0)
}

fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    dmath::hypot(a[0] - b[0], a[1] - b[1])
}

fn lerp(a: [f64; 2], b: [f64; 2], u: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
}

/// The length of the line through `pts`.
fn length(pts: &[[f64; 2]]) -> f64 {
    pts.windows(2).map(|w| dist(w[0], w[1])).sum()
}

/// One round of corner cutting: the line through `pts` with its corners rounded (the ends stay).
fn chaikin(pts: &[[f64; 2]]) -> Vec<[f64; 2]> {
    if pts.len() < 3 {
        return pts.to_vec();
    }
    let mut out = vec![pts[0]];
    for w in pts.windows(2) {
        out.push(lerp(w[0], w[1], 0.25));
        out.push(lerp(w[0], w[1], 0.75));
    }
    out.push(pts[pts.len() - 1]);
    out
}

/// The line through `pts` sampled again with a point every `step`, and its last point.
fn resample(pts: &[[f64; 2]], step: f64) -> Vec<[f64; 2]> {
    let Some(&first) = pts.first() else {
        return Vec::new();
    };
    let step = step.max(1e-3);
    let mut out = vec![first];
    let mut need = step;
    for w in pts.windows(2) {
        let d = dist(w[0], w[1]);
        let mut at = 0.0;
        while d - at >= need && d > 1e-12 {
            at += need;
            out.push(lerp(w[0], w[1], at / d));
            need = step;
        }
        need -= d - at;
    }
    let last = pts[pts.len() - 1];
    if out.last().is_none_or(|q| dist(*q, last) > step * 0.3) {
        out.push(last);
    }
    out
}

/// A body as both looks draw it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct BodyLine {
    /// Its line, the neck's end first.
    pub pts: Vec<[f64; 2]>,
    /// Half its width.
    pub hw: f64,
    /// Its keys are shut on a clap.
    pub clap: bool,
    /// It has an enemy coiled.
    pub coiled: bool,
}

/// The great serpent as both looks draw it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct GreatLine {
    /// Its line, the head first.
    pub pts: Vec<[f64; 2]>,
    /// The head's heading and radius.
    pub th: f64,
    pub r: f64,
    /// Off (else it waits outside the ropes), and the seconds in that phase.
    pub going: bool,
    pub age: f64,
}

/// One recorded frame of a great serpent's head.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Head {
    i: usize,
    going: bool,
    age: f64,
    p: [f64; 2],
    th: f64,
    r: f64,
}

/// Ring-frame points to the screen.
fn wp(cam: &Cam, pts: &[V3]) -> Vec<(f64, f64)> {
    let world: Vec<V3> = pts.iter().map(|q| to_world(q[0], q[1], q[2])).collect();
    cam.wp(&world)
}

/// A filled disc of radius `rp` pixels at screen point `c`, with a dark rim.
fn disc(img: &mut Img<f32>, c: (f64, f64), rp: f64, col: V3) {
    let (x0, x1) = ((c.0 - rp - 2.0) as i64, (c.0 + rp + 3.0) as i64);
    let (y0, y1) = ((c.1 - rp - 2.0) as i64, (c.1 + rp + 3.0) as i64);
    for y in y0.max(0)..y1.min(H as i64) {
        for x in x0.max(0)..x1.min(W as i64) {
            let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
            let dd = (dx * dx + dy * dy) / (rp * rp);
            let rim = (1.0 + 2.0 / rp) * (1.0 + 2.0 / rp);
            let px = img.px_mut(x as usize, y as usize);
            if dd <= 1.0 {
                for (v, c) in px.iter_mut().zip(col) {
                    *v = c as f32;
                }
            } else if dd <= rim {
                for v in px.iter_mut() {
                    *v *= 0.45;
                }
            }
        }
    }
}

/// A line through ring points at height `y`, `width` pixels, blended in `col`.
fn line(img: &mut Img<f32>, cam: &Cam, pts: &[[f64; 2]], y: f64, width: u32, col: V3, alpha: f64) {
    if pts.len() < 2 {
        return;
    }
    let q: Vec<V3> = pts.iter().map(|q| [q[0], q[1], y]).collect();
    let sp = wp(cam, &q);
    let mk = reeds::mask(&[], std::slice::from_ref(&sp), width);
    reeds::blend(img, &mk, col, Num::Py(alpha));
}

/// OPHICLEIDE's look.
#[derive(Default)]
pub struct OphicleideLook {
    k: usize,
    /// Its CONSTRICTs.
    coils: Vec<state::Coil>,
    /// When its squeezes landed (the pull tight is the first).
    squeezes: Vec<f64>,
    /// Its great serpents' heads, frame by frame.
    track: Vec<Head>,
    /// The most famous snake in the world, if this fight is fought in the second form: then it draws everything.
    second: Option<Second>,
    /// The form it has on the VS card.
    form: i64,
}

impl std::fmt::Debug for OphicleideLook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OphicleideLook")
            .field("k", &self.k)
            .field("coils", &self.coils.len())
            .field("second", &self.second.is_some())
            .finish()
    }
}

impl OphicleideLook {
    /// Its rows showing at `t`, from the recorded `SERPENT`.
    fn live(&self, p: &PictureCtx, t: f64) -> Vec<Row> {
        if !(p.show.grid.t_fight <= t && t < p.t_hs) || !p.run.has("SERPENT") {
            return Vec::new();
        }
        let i = p.sim_i(py_min(t, p.t_ko));
        p.run
            .nested("SERPENT", i)
            .map_or_else(Vec::new, |frame| state::rows(frame, self.k))
    }

    /// The path behind its ball at recording frame `i`, from `from` to `to` ring units behind the ball's centre
    /// along the positions it was recorded at, the nearest point first.
    fn trail(&self, p: &PictureCtx, i: usize, from: f64, to: f64) -> Vec<[f64; 2]> {
        let mut out = Vec::new();
        let mut prev = p.run.p(i, self.k);
        let mut s = 0.0;
        for j in (0..i).rev() {
            let q = p.run.p(j, self.k);
            let d = dist(q, prev);
            if d < 1e-9 {
                continue;
            }
            if d > JUMP {
                break;
            }
            let s1 = s + d;
            if s1 >= from && s <= to {
                if out.is_empty() {
                    out.push(lerp(prev, q, ((from - s) / d).clamp(0.0, 1.0)));
                }
                out.push(lerp(prev, q, ((to - s) / d).clamp(0.0, 1.0)));
            }
            if s1 >= to {
                break;
            }
            prev = q;
            s = s1;
        }
        out
    }

    /// How far its ball went between the recording frames `i0` and `i1`.
    fn went(&self, p: &PictureCtx, i0: usize, i1: usize) -> f64 {
        (i0..i1)
            .map(|j| dist(p.run.p(j, self.k), p.run.p(j + 1, self.k)))
            .filter(|&d| d <= JUMP)
            .sum()
    }

    /// The CONSTRICT whose loop the body is in at `t`: one that has the enemy caught, or let go less than
    /// [`RELAX_S`] ago.
    fn coil_near(&self, t: f64) -> Option<&state::Coil> {
        self.coils
            .iter()
            .find(|c| c.caught && c.t0 <= t && t < c.t_end + RELAX_S)
    }

    /// How hard the loop is pulled at `t`, 0 to about 1.15: tight from when it pulls tight, harder for a moment on
    /// every squeeze.
    fn grip(&self, c: &state::Coil, t: f64) -> f64 {
        if t < c.t_tight || t >= c.t_end {
            return 0.0;
        }
        let tight = ((t - c.t_tight) / 0.12).clamp(0.0, 1.0);
        let pulse = self
            .squeezes
            .iter()
            .map(|&ts| 1.0 - (t - ts) / SQUASH_S)
            .filter(|u| (0.0..=1.0).contains(u))
            .fold(0.0, f64::max);
        tight * (2.0 - tight) * (1.0 + 0.15 * pulse)
    }

    /// Its body at `t`: the line it lies along and its width, or `None` when it has none to show. In a CONSTRICT
    /// the body is as long as the loop the head has run, and once the loop is tight it is drawn in against the
    /// enemy.
    pub(super) fn body_line(&self, p: &PictureCtx, t: f64) -> Option<BodyLine> {
        let rows = self.live(p, t);
        let (clap, len, d0, avail, hw) = rows.iter().find_map(|r| match r {
            Row::Body {
                clap,
                len,
                d0,
                avail,
                hw,
            } => Some((*clap, *len, *d0, *avail, *hw)),
            _ => None,
        })?;
        let i = p.sim_i(py_min(t, p.t_ko));
        let coil = self.coil_near(t);
        let mut len = len;
        if let Some(c) = coil {
            let run = self.went(p, p.sim_i(c.t0), p.sim_i(py_min(t, c.t_end)));
            let relax = 1.0 - ((t - c.t_end) / RELAX_S).clamp(0.0, 1.0);
            len += run * relax * relax;
        }
        let to = d0 + len.min(avail * 0.98 - d0);
        if to < d0 + 0.08 {
            return None;
        }
        let mut pts = chaikin(&chaikin(&self.trail(p, i, d0, to)));
        if pts.len() < 2 {
            return None;
        }
        let coiled = coil.is_some_and(|c| t < c.t_end);
        if let Some(c) = coil {
            let g = self.grip(c, t);
            let orbit = rows.iter().find_map(|r| match r {
                Row::Coil { orbit, .. } => Some(*orbit),
                _ => None,
            });
            if let (true, Some(orbit)) = (g > 0.0, orbit) {
                let e = p.run.p(i, 1 - self.k);
                let hug = R + hw * 1.05;
                let (mut s, mut prev) = (0.0, pts[0]);
                for q in pts.iter_mut() {
                    s += dist(prev, *q);
                    prev = *q;
                    let r = dist(*q, e);
                    if r < 1e-6 {
                        continue;
                    }
                    // only what lies round the enemy is pulled in, and the neck stays on the head
                    let near = ((1.5 * orbit - r) / (0.35 * orbit)).clamp(0.0, 1.0);
                    let w = g.min(1.0) * near * (s / 0.5).clamp(0.0, 1.0);
                    let target = (hug / g.max(1.0) + 0.035 * s).min(r);
                    let r2 = r + (target - r) * w;
                    *q = [e[0] + (q[0] - e[0]) * r2 / r, e[1] + (q[1] - e[1]) * r2 / r];
                }
            }
        }
        Some(BodyLine { pts, hw, clap, coiled })
    }

    /// Its husks at `t`: each one's line, half its width, the share of its time left and whether its keys are shut.
    pub(super) fn husks(&self, p: &PictureCtx, t: f64) -> Vec<(Vec<[f64; 2]>, f64, f64, bool)> {
        self.live(p, t)
            .into_iter()
            .filter_map(|r| match r {
                Row::Husk { left, clap, hw, pts } if pts.len() >= 2 => Some((pts, hw, left, clap)),
                _ => None,
            })
            .collect()
    }

    /// The keys that have just snapped out and bitten, at `t`: where on the body each came from, where on the
    /// enemy's edge it shut, and the seconds since. Each shows for [`SNAP_S`], held where it bit.
    pub(super) fn snaps(&self, p: &PictureCtx, t: f64) -> Vec<([f64; 2], [f64; 2], f64)> {
        if !(p.show.grid.t_fight <= t && t < p.t_hs) {
            return Vec::new();
        }
        let i0 = p.ev_t.partition_point(|&te| te < t - SNAP_S);
        let i1 = p.ev_t.partition_point(|&te| te <= t);
        p.rec.events[i0..i1.max(i0)]
            .iter()
            .filter(|e| owner(e) == self.k && how(e) == "clap")
            .map(|e| {
                let from = [e.f(5), e.f(6)];
                let foe = p.run.p(p.sim_i(e.t), 1 - self.k);
                let d = dist(from, foe).max(1e-9);
                let edge = (R * 0.9).min(d);
                let to = [
                    foe[0] + (from[0] - foe[0]) / d * edge,
                    foe[1] + (from[1] - foe[1]) / d * edge,
                ];
                (from, to, t - e.t)
            })
            .collect()
    }

    /// The coil's row at `t`: its phase, the enemy and the loop's radius.
    pub(super) fn coil_row(&self, p: &PictureCtx, t: f64) -> Option<(i64, [f64; 2], f64)> {
        self.live(p, t).into_iter().find_map(|r| match r {
            Row::Coil {
                phase, enemy, orbit, ..
            } => Some((phase, enemy, orbit)),
            _ => None,
        })
    }

    /// Its great serpent at `t`: the head and the line of its body behind it. After the fight has let it go (it
    /// has left the ring, or its time ran out) the picture keeps it sliding straight on until its tail is out.
    pub(super) fn great_at(&self, p: &PictureCtx, t: f64) -> Option<GreatLine> {
        if !(p.show.grid.t_fight <= t && t < p.t_hs) {
            return None;
        }
        let i = p.sim_i(py_min(t, p.t_ko));
        let j = self.track.partition_point(|h| h.i <= i);
        let last = *self.track.get(j.checked_sub(1)?)?;
        // the frames of this serpent, the newest first
        let mut run = vec![last];
        for m in (0..j - 1).rev() {
            let h = self.track[m];
            let newer = run[run.len() - 1];
            // an earlier serpent's frames are not this one's: a going frame never comes before a waiting one, and
            // the seconds in a phase only grow
            if h.i + 1 != newer.i || (h.going && (!newer.going || h.age > newer.age)) {
                break;
            }
            run.push(h);
        }
        if !last.going {
            if last.i != i {
                return None;
            }
            return Some(GreatLine {
                pts: vec![last.p],
                th: last.th,
                r: last.r,
                going: false,
                age: last.age,
            });
        }
        let mut pts: Vec<[f64; 2]> = run.iter().filter(|h| h.going).map(|h| h.p).collect();
        let mut age = last.age;
        if last.i != i {
            // let go: it slides on at the speed it had
            let before = run.get(1).filter(|h| h.going)?;
            let step = dist(last.p, before.p);
            let far = step * (i - last.i) as f64;
            if step < 0.02 || far > GREAT_LEN + 2.0 {
                return None;
            }
            let head = [
                last.p[0] + dmath::cos(last.th) * far,
                last.p[1] + dmath::sin(last.th) * far,
            ];
            pts.insert(0, head);
            age += (i - last.i) as f64 / p.rec_fps();
        }
        // no longer than it is
        let mut s = 0.0;
        let mut cut = pts.len();
        for (n, w) in pts.windows(2).enumerate() {
            s += dist(w[0], w[1]);
            if s > GREAT_LEN {
                cut = n + 2;
                break;
            }
        }
        pts.truncate(cut);
        Some(GreatLine {
            pts: chaikin(&pts),
            th: last.th,
            r: last.r,
            going: true,
            age,
        })
    }

    /// The beads of a great serpent, the head first: `(x, z, radius)`, the body tapering to its tail. A waiting one
    /// is its head and a short neck back from the ropes.
    pub(super) fn great_beads(g: &GreatLine) -> Vec<(f64, f64, f64)> {
        let body_r = g.r * 0.6;
        let head = g.pts[0];
        let mut out = vec![(head[0], head[1], g.r)];
        if g.going {
            let line = resample(&g.pts, body_r * 0.55);
            let total = length(&line).max(1e-6);
            let mut s = 0.0;
            for w in line.windows(2) {
                s += dist(w[0], w[1]);
                if s < g.r * 0.7 {
                    continue;
                }
                let u = s / GREAT_LEN.max(total);
                let taper = if u < 0.55 { 1.0 } else { 1.0 - 0.75 * (u - 0.55) / 0.45 };
                out.push((w[1][0], w[1][1], body_r * taper.max(0.2)));
            }
        } else {
            for n in 1..=5 {
                let back = g.r * 0.7 + body_r * 0.55 * f64::from(n);
                out.push((
                    head[0] - dmath::cos(g.th) * back,
                    head[1] - dmath::sin(g.th) * back,
                    body_r,
                ));
            }
        }
        out
    }

    /// The beads of a body or a husk along `pts`: `(x, z, radius)`, tapering to a tail tip over its last part.
    pub(super) fn beads(pts: &[[f64; 2]], hw: f64) -> Vec<(f64, f64, f64)> {
        let line = resample(pts, hw * 0.8);
        let total = length(&line).max(1e-6);
        let tail = (hw * 5.0).min(total * 0.5);
        let mut s = 0.0;
        let mut prev = line.first().copied().unwrap_or([0.0, 0.0]);
        line.iter()
            .map(|&q| {
                s += dist(prev, q);
                prev = q;
                let left = total - s;
                let taper = if left < tail { 0.35 + 0.65 * left / tail } else { 1.0 };
                (q[0], q[1], hw * 0.95 * taper)
            })
            .collect()
    }
}

impl Look for OphicleideLook {
    /// Its own panel on the VS card ([`crate::fighters::shared::panels::ophicleide`]).
    fn title_pattern(&self, base: &mut bf_picture::img::RgbF) {
        if self.form >= 2 {
            poster::still(base);
        } else {
            crate::fighters::shared::panels::ophicleide(base);
        }
    }

    fn title_own_panel(&self) -> bool {
        self.form >= 2
    }

    fn title_pattern_frames(&self) -> usize {
        if self.form >= 2 { poster::FRAMES } else { 0 }
    }

    fn title_pattern_frame(
        &self,
        base: &mut bf_picture::img::RgbF,
        _: &bf_picture::title::layout::Layout,
        i: usize,
        _: usize,
    ) {
        poster::panel(base, i);
    }

    /// It lies round its big ball there too.
    fn title_worn(&self, side: usize, r: f64) -> Option<[Img<u8>; 2]> {
        (self.form >= 2).then(|| poster::worn(side, r))
    }

    fn form(&mut self, form: i64) {
        self.form = form;
    }

    fn shards(&self) -> Vec<String> {
        [("brass", 5), ("key", 4), ("crook", 2)]
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    /// The snake does not break: it flops on its back.
    fn shatters(&self) -> bool {
        self.second.is_none()
    }

    fn spark_big(&self) -> &[&str] {
        if self.second.is_some() {
            return &["crack", "rip", "double", "bolt", "pop", "gorgon"];
        }
        &["butt", "constrict"]
    }

    fn flash_hits(&self) -> &[&str] {
        if self.second.is_some() {
            return &["bolt", "pop", "gorgon"];
        }
        DefaultLook.flash_hits()
    }

    fn fringe_hits(&self) -> &[&str] {
        if self.second.is_some() {
            return &["bolt", "gorgon"];
        }
        DefaultLook.fringe_hits()
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn cfg_summary(&self) -> Option<String> {
        Some(String::new())
    }

    /// Everything it shows is in the recording (its rows carry their own sizes), so the roster entry is not read.
    fn setup_as(&mut self, p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        self.k = k;
        // (EUPHONIUM copies a look for its own ball: no snake on that)
        self.second = (p.bold && p.rec.names[k] == "OPHICLEIDE" && p.rec.form(k) >= 2).then(|| Second::read(p, k));
        let ev = &p.rec.events;
        self.coils = state::coils(ev, k, p.t_ko);
        self.squeezes = ev
            .iter()
            .filter(|e| e.kind == "squeeze" && e.who() == Some(k) && matches!(e.fields.get(2), Some(Value::Int(1))))
            .map(|e| e.t)
            .collect();
        self.track.clear();
        if p.run.has("SERPENT") {
            for i in 0..p.run.nsim {
                let Some(frame) = p.run.nested("SERPENT", i) else {
                    continue;
                };
                for r in state::rows(frame, k) {
                    if let Row::Great {
                        going,
                        age,
                        p: at,
                        th,
                        r,
                    } = r
                    {
                        self.track.push(Head {
                            i,
                            going,
                            age,
                            p: at,
                            th,
                            r,
                        });
                    }
                }
            }
        }
    }

    /// A coiled enemy is squashed on every squeeze.
    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if let Some(s) = &self.second {
            return s.state(p, kk, st, t, phase);
        }
        if kk == self.k {
            return;
        }
        let Some(c) = state::coil_at(&self.coils, t) else {
            return;
        };
        let g = self.grip(c, t);
        if g > 0.0 {
            st.sx = Some(1.0 - 0.07 * g.min(1.0) - 0.9 * (g - 1.0).max(0.0));
            st.sy = Some(1.0 + 0.06 * g.min(1.0) + 1.0 * (g - 1.0).max(0.0));
        }
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if let Some(s) = &self.second {
            return s.shake(e);
        }
        match (e.kind.as_str(), how(e)) {
            ("hit", "butt") => Some(1.2),
            ("hit", "constrict") => Some(0.5),
            ("hit", "squeeze") => Some(0.3),
            ("hit", "coil") => Some(0.25),
            ("hit", "clap" | "husk") => Some(0.15),
            _ => None,
        }
    }

    fn spark(&self, p: &PictureCtx, e: &Event) -> Spark {
        if self.second.is_some() {
            return Second::spark(how(e));
        }
        let col = p.col[owner(e)];
        match how(e) {
            "butt" => (HOT, 14, 2.8, 0.3),
            "constrict" | "squeeze" => (BRASS.map(|c| c * 0.6 + 100.0), 8, 2.0, 0.2),
            "husk" => (HUSK, 4, 1.4, 0.12),
            _ => (col.map(|c| c * 0.5 + 120.0), 4, 1.6, 0.14),
        }
    }

    fn hit_glow(&self, _p: &PictureCtx, e: &Event) -> Option<(f64, f64)> {
        match how(e) {
            "clap" | "husk" => Some((4.0, 0.12)),
            "constrict" => Some((7.0, 0.2)),
            "butt" => Some((12.0, 0.3)),
            _ => None,
        }
    }

    fn fx_event(&self, p: &PictureCtx, fx: &mut Fx, e: &Event) {
        if e.kind != "hit" || owner(e) != self.k {
            return;
        }
        let at = |y: f64| to_world(e.f(5), e.f(6), y);
        match how(e) {
            // the keys biting: a small brass burst at the contact
            "clap" | "husk" => fx.bu.add(e.t, at(R * 0.5), BRASS, 0.5, None, true),
            // the loop pulling tight
            "constrict" => fx.bu.add(e.t, at(R), BRASS, 1.2, None, true),
            // the great head ramming the enemy: a flash, a burst and splinters of light
            "butt" => {
                fx.fl.add(e.t, at(R), HOT, 2.8, 1.0, 0.01, 0.35, 0.0);
                fx.bu.add(e.t, at(R), EYE, 1.8, None, true);
                let sparks = Emit {
                    n: Some(18),
                    spread: Some(180.0),
                    col: Some(vec![HOT, EYE, p.col[self.k]]),
                    ..Emit::default()
                };
                fx.pa.emit(e.t, at(R), "sparks", &sparks);
            }
            _ => {}
        }
    }

    fn ko_fx(&self, p: &PictureCtx, fx: &mut Fx, pos: V3) {
        if self.second.is_some() {
            return;
        }
        let sparks = Emit {
            n: Some(26),
            spread: Some(180.0),
            speed: Some((0.8, 2.2)),
            col: Some(vec![BRASS, PAD, p.col[self.k]]),
            ..Emit::default()
        };
        fx.pa.emit(p.t_ko, pos, "sparks", &sparks);
    }

    /// The body, the husks and the great serpent cast shadows.
    fn shadows_free(&self, p: &PictureCtx, f: &FrameCtx<'_>, spot: V3) -> Vec<Vec<(f64, f64)>> {
        if self.second.is_some() || !f.in_fight || f.fs[self.k].shattered {
            return Vec::new();
        }
        let mut beads: Vec<(f64, f64, f64)> = Vec::new();
        if let Some(b) = self.body_line(p, f.t) {
            beads.extend(Self::beads(&b.pts, b.hw).into_iter().step_by(2));
        }
        if let Some(g) = self.great_at(p, f.t).filter(|g| g.going) {
            beads.extend(Self::great_beads(&g).into_iter().step_by(2));
        }
        beads
            .iter()
            .map(|&(x, z, r)| {
                let c = to_world(x, z, r);
                let ring: Vec<V3> = (0..8)
                    .map(|n| {
                        let a = f64::from(n) * dmath::TAU / 8.0;
                        [c[0] + r * dmath::cos(a), c[1], c[2] + r * dmath::sin(a)]
                    })
                    .collect();
                proj_point(&ring, spot, 0.93)
            })
            .collect()
    }

    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &bf_picture::look::CanvasCtx<'_>) {
        if p.bold && self.second.is_none() {
            self.bold_canvas(p, ic, c);
        }
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, bf_picture::look::Payload)> {
        if let Some(s) = &self.second {
            return s.items(f);
        }
        if p.bold {
            return self.bold_items_free(p, f);
        }
        Vec::new()
    }

    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &bf_picture::look::Payload) {
        if let Some(s) = &self.second {
            return s.draw(p, f, fr, payload);
        }
        if p.bold {
            self.bold_draw_item(f, fr, payload);
        }
    }

    fn after_grade(
        &self,
        p: &PictureCtx,
        img: &mut bf_picture::look::Pic,
        f: &FrameCtx<'_>,
        drawn: &[bf_picture::look::DrawnBall],
    ) {
        if p.bold && self.second.is_none() {
            self.bold_after_grade(p, img, f, drawn);
        }
    }

    fn bold_status(&self, _p: &PictureCtx, t: f64) -> Vec<bf_picture::bold::Status> {
        self.bold_statuses(t)
    }

    fn bold_hit_size(
        &self,
        _p: &PictureCtx,
        e: &Event,
        by_damage: bf_picture::bold::HitSize,
    ) -> Option<bf_picture::bold::HitSize> {
        if self.second.is_some() {
            return Some(by_damage);
        }
        self.bold_hit(e, by_damage)
    }

    fn rope(&self, p: &PictureCtx, e: &Event) -> Option<f64> {
        self.second
            .as_ref()
            .and_then(|s| s.rope(e))
            .or_else(|| DefaultLook.rope(p, e))
    }

    fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, _depth: &Img<f32>) -> Vec<usize> {
        self.second.as_ref().map_or_else(Vec::new, |s| s.before_rings(p, f))
    }

    fn shadeless(&self, _p: &PictureCtx, kk: usize, st: &BallState) -> bool {
        self.second.as_ref().is_some_and(|s| s.shadeless(kk, st))
    }

    fn away(&self, p: &PictureCtx, t: f64) -> Option<f64> {
        self.second.as_ref().and_then(|s| s.away(p, t))
    }

    fn behind_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        if let Some(s) = &self.second {
            s.behind_ring(p, f, arr);
        }
    }

    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, _fr: &mut Frame, arr: &mut Img<f32>, _d: &mut Img<f32>) {
        if self.second.is_some() || p.bold || !f.in_fight || f.fs[self.k].shattered {
            return;
        }
        // the husks: a pale line that fades as their time runs out
        for (pts, _, left, clap) in self.husks(p, f.t) {
            line(arr, f.cam, &pts, R * 0.2, 6, HUSK, 0.3 + 0.5 * left);
            line(arr, f.cam, &pts, R * 0.2, 2, HOLLOW, 0.6);
            if clap {
                line(arr, f.cam, &pts, R * 0.2, 2, HOT, 0.9);
            }
        }
        // the body: brass, lit along its top, flashing as its keys clap
        if let Some(b) = self.body_line(p, f.t) {
            let me = p.run.p(f.i, self.k);
            let mut pts = vec![me];
            pts.extend(&b.pts);
            line(arr, f.cam, &pts[..2], R * 0.4, 2, BRASS_DK, 1.0);
            line(arr, f.cam, &b.pts, R * 0.4, 8, BRASS_DK, 1.0);
            line(arr, f.cam, &b.pts, R * 0.4, 4, BRASS, 1.0);
            if b.clap {
                line(arr, f.cam, &b.pts, R * 0.4, 2, HOT, 1.0);
            }
        }
        // a bite: the key that snapped out on its lever
        for (from, to, _) in self.snaps(p, f.t) {
            line(arr, f.cam, &[from, to], R * 0.7, 3, BRASS, 1.0);
            let s = wp(f.cam, &[[to[0], to[1], R * 0.7]])[0];
            disc(arr, s, 5.0, PAD);
        }
        // the great serpent: a thick black line with a head and two eyes
        if let Some(g) = self.great_at(p, f.t) {
            let px = |q: [f64; 2], y: f64, r: f64| {
                let s = wp(f.cam, &[[q[0], q[1], y]])[0];
                let depth = f.cam.depth(&[to_world(q[0], q[1], y)])[0];
                (s, py_max(2.0, r * f.cam.f / py_max(1e-6, depth)))
            };
            if g.going {
                line(arr, f.cam, &g.pts, g.r * 0.5, 16, WOOD, 1.0);
                line(arr, f.cam, &g.pts, g.r * 0.5, 2, BRASS_DK, 0.7);
            }
            let head = g.pts[0];
            let (s, rp) = px(head, g.r * 0.8, g.r);
            disc(arr, s, rp, WOOD);
            let (fx, fz) = (dmath::cos(g.th), dmath::sin(g.th));
            for side in [-1.0, 1.0] {
                let eye = [
                    head[0] + fx * g.r * 0.5 - fz * g.r * 0.45 * side,
                    head[1] + fz * g.r * 0.5 + fx * g.r * 0.45 * side,
                ];
                let (s, rp) = px(eye, g.r * 1.2, g.r * 0.16);
                disc(arr, s, rp, EYE);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_shard(
        &self,
        p: &PictureCtx,
        arr: &mut Img<f32>,
        cam: &Cam,
        kind: &str,
        pos: V3,
        rot: f64,
        size: f64,
        _curl: f64,
    ) {
        let (sx, sz) = (pos[0], pos[2]);
        let d = [dmath::cos(rot), dmath::sin(rot)];
        let nn = [-d[1], d[0]];
        let at = |q: [f64; 2]| to_world(q[0], q[1], pos[1]);
        let (ln, wd, col) = match kind {
            "brass" => (0.14, 0.07, p.col[self.k]),
            "key" => (0.07, 0.07, PAD),
            _ => (0.2, 0.02, BRASS),
        };
        let q4: Vec<V3> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|&(a1, a2)| {
                at([
                    sx + d[0] * ln * a1 * size / 0.1 + nn[0] * wd * a2,
                    sz + d[1] * ln * a1 * size / 0.1 + nn[1] * wd * a2,
                ])
            })
            .collect();
        let sp = ring::screen(cam, &q4);
        let shade_k = 0.75 + 0.25 * dmath::cos(rot * 2.0);
        ring::layer_blend(arr, &[sp], col.map(|c| np::clip(c * shade_k, 0.0, 255.0)), 1.0, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_rounded_and_sampled_again() {
        let corner = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
        let round = chaikin(&corner);
        assert_eq!((round[0], round[round.len() - 1]), ([0.0, 0.0], [1.0, 1.0]));
        assert!(!round.contains(&[1.0, 0.0]));
        let even = resample(&[[0.0, 0.0], [1.0, 0.0]], 0.25);
        assert_eq!(even.len(), 5);
        assert!((even[2][0] - 0.5).abs() < 1e-12);
        assert!(resample(&[], 0.2).is_empty());
        assert!((length(&corner) - 2.0).abs() < 1e-12);
    }

    #[test]
    fn a_body_tapers_to_its_tail_and_a_great_serpent_has_a_big_head() {
        let beads = OphicleideLook::beads(&[[0.0, 0.0], [3.0, 0.0]], 0.24);
        assert!(beads.len() > 10);
        assert!(beads[0].2 > beads[beads.len() - 1].2 * 2.0);
        let line: Vec<[f64; 2]> = (0..40).map(|n| [-f64::from(n) * 0.2, 0.0]).collect();
        let g = GreatLine {
            pts: line,
            th: 0.0,
            r: 0.9,
            going: true,
            age: 1.0,
        };
        let beads = OphicleideLook::great_beads(&g);
        assert_eq!(beads[0], (0.0, 0.0, 0.9));
        assert!(beads.len() > 10 && beads.iter().skip(1).all(|b| b.2 < 0.9));
        let waiting = GreatLine {
            pts: vec![[4.0, 0.0]],
            going: false,
            ..g
        };
        assert_eq!(OphicleideLook::great_beads(&waiting).len(), 6);
    }
}
