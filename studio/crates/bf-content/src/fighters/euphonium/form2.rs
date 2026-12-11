//! EUPHONIUM's second form in the bold picture (the engine's `bf_sim::brain::euphonium`, design
//! `docs/studio/2026-12-09-euphonium-rework-design.md`): the looks Aedan picked for each of its attacks, drawn
//! only for a EUPHONIUM whose fight gives it form 2 ([`EuphoniumLook::form2`]). This file holds what the looks
//! share and reads the recording; `form2_comic.rs` draws the standard attack (the shell, its mark and lock, the
//! landing, the craters, the launch and the point-blank blast) in the comic-book look Aedan picked on 2026-12-11;
//! `form2_moves.rs` holds the marching band (full parade) and the big one (the great bell), `form2_switch.rs`
//! the switch (brass tubing) and its bomb.
//!
//! What it reads of the recording: `fx_shell` (how big a salvo's shell is: its landing mark, splash and slug
//! follow it), `fx_crater`, `fx_arc` (the blast out of the bell), `band` / `band_hit` / `fx_band_end`,
//! `switch_call` / `switch` / `switch_off`, `big_one` / `big_boom`.

use bf_core::dmath::{self, TAU};
use bf_core::event::{Event, Value};
use bf_picture::bold;
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;

use super::EuphoniumLook;

/// Fire, embers, white heat, soot and iron, as colours and as light.
pub(super) const FIRE: V3 = [255.0, 150.0, 40.0];
pub(super) const HOT: V3 = [255.0, 250.0, 226.0];
pub(super) const SOOT: V3 = [52.0, 40.0, 48.0];
pub(super) const RED: V3 = [255.0, 70.0, 48.0];
pub(super) const GOLD_L: V3 = [1.55, 1.2, 0.55];

/// A flat ring of radius `r` round the ring-frame point `(x, z)` at height `y`, on the screen.
pub(super) fn world_ring(cam: &Cam, x: f64, z: f64, y: f64, r: f64, n: u32) -> Vec<(f64, f64)> {
    (0..=n)
        .map(|i| {
            let a = f64::from(i) * TAU / f64::from(n);
            bold::at(cam, x + r * dmath::cos(a), z + r * dmath::sin(a), y)
        })
        .collect()
}

/// Whether a screen point is on one of the balls.
fn on_ball(drawn: &[DrawnBall], q: (f64, f64)) -> bool {
    drawn
        .iter()
        .any(|d| dmath::hypot(q.0 - d.s.0, q.1 - d.s.1) < d.rp * 0.96)
}

/// A line that lies on the floor: it is not drawn across the balls standing on it.
pub(super) fn floor_line(img: &mut Pic, drawn: &[DrawnBall], pts: &[(f64, f64)], w: f64, col: V3, a: f64, ink: bool) {
    let mut run: Vec<(f64, f64)> = Vec::new();
    let mut put = |run: &mut Vec<(f64, f64)>| {
        if run.len() > 1 {
            if ink {
                px::ink_polyline(img, run, w, col, a);
            } else {
                px::polyline(img, run, w, col, a);
            }
        }
        run.clear();
    };
    for pair in pts.windows(2) {
        // cut every stretch in four so a line stops close to a ball's edge
        for i in 0..4 {
            let w0 = f64::from(i) / 4.0;
            let q = (
                pair[0].0 + (pair[1].0 - pair[0].0) * w0,
                pair[0].1 + (pair[1].1 - pair[0].1) * w0,
            );
            if on_ball(drawn, q) {
                put(&mut run);
            } else {
                run.push(q);
            }
        }
    }
    if let Some(&last) = pts.last()
        && !on_ball(drawn, last)
    {
        run.push(last);
    }
    put(&mut run);
}

/// A number that stays the same for a spot on the floor.
pub(super) fn spot_seed(x: f64, z: f64) -> u64 {
    ((x * 1000.0).round() as i64 * 7919 + (z * 1000.0).round() as i64 * 104_729).unsigned_abs()
}

/// The fighter's events of the last `back` seconds.
pub(super) fn recent(p: &PictureCtx, k: usize, t: f64, back: f64) -> impl Iterator<Item = &Event> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
    p.rec.events[i0..i1].iter().filter(move |e| e.who() == Some(k))
}

/// The band on the march at a frame's time: its axis, its way, where the rank is, the lane left open, the
/// marchers' places across, and how old it is.
pub(super) struct Rank {
    pub axis: usize,
    pub way: f64,
    pub pos: f64,
    pub gap: f64,
    pub slots: Vec<f64>,
    pub age: f64,
    /// Where it set off, and how fast it marches.
    pub from: f64,
    pub speed: f64,
}

impl Rank {
    pub(super) fn at(&self, s: f64) -> [f64; 2] {
        let mut q = [0.0, 0.0];
        q[self.axis] = self.pos;
        q[1 - self.axis] = s;
        q
    }
}

/// How far from the middle a rank shows.
pub(super) fn scene_half() -> f64 {
    2.75
}

impl EuphoniumLook {
    /// Whether this fight's EUPHONIUM is the reworked one: a rework fight that gives it form 2 (the engine's
    /// `brain::euphonium::FORM`).
    pub(super) fn form2_setup(&mut self, p: &PictureCtx, k: usize) {
        let rules = &p.rec.rules;
        let form = match rules.get("forms") {
            Some(Value::List(forms)) => forms.get(k).cloned(),
            _ => None,
        };
        self.form2 = rules.get("rework") == Some(&Value::Int(1)) && form == Some(Value::Int(2));
    }

    /// The size of a salvo's shell (its splash and its style), when the engine sent one.
    pub(super) fn size(&self, salvo: i64) -> Option<(f64, i64)> {
        self.sizes
            .binary_search_by(|s| s.0.cmp(&salvo))
            .ok()
            .map(|i| (self.sizes[i].1, self.sizes[i].2))
    }

    /// A shell's splash: its own, or the roster's for its kind.
    pub(super) fn splash_of(&self, salvo: i64, kind: &str) -> f64 {
        self.size(salvo).map_or_else(|| self.splash(kind), |s| s.0)
    }

    /// The band, if it is on the march at `t`.
    pub(super) fn rank(&self, p: &PictureCtx, t: f64) -> Option<Rank> {
        let mut out = None;
        for e in recent(p, self.k, t, 4.0) {
            match e.kind.as_str() {
                "band" => {
                    let age = t - e.t;
                    out = Some(Rank {
                        axis: e.i(3).clamp(0, 1) as usize,
                        way: e.f(4),
                        pos: e.f(5) + e.f(4) * e.f(6) * age,
                        gap: e.f(7),
                        slots: (8..e.fields.len() + 2).map(|i| e.f(i)).collect(),
                        age,
                        from: e.f(5),
                        speed: e.f(6),
                    });
                }
                "fx_band_end" => out = None,
                _ => {}
            }
        }
        out.filter(|r| r.pos.abs() <= scene_half() + 0.2)
    }

    /// Whether a salvo is the big one.
    pub(super) fn giant(&self, salvo: i64) -> bool {
        self.size(salvo).is_some_and(|s| s.1 == 3)
    }

    /// The second form's marks on the floor: the band's and the switch's (the standard shell's marks, craters and
    /// scorch are drawn in the comic look under the balls, `comic_floor`).
    pub(super) fn form2_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if !self.form2 {
            return;
        }
        self.moves_canvas(p, ic, c);
        self.switch_canvas(p, ic, c);
    }

    /// The second form's marks over the picture: the band and the switch, the standard attack in the comic look,
    /// the big one's great bell in the air, the switch bomb and the big one's landing over everything.
    pub(super) fn form2_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if !self.form2 {
            return;
        }
        let t = f.t.min(p.t_ko);
        self.moves_ink(p, img, f, drawn);
        self.switch_ink(p, img, f, drawn);
        self.comic_ink(p, img, f, drawn);
        for sh in self.live_shells(p, t) {
            let s = (t - sh.t0) / (sh.t1 - sh.t0).max(1e-6);
            if self.giant(sh.salvo) && (0.0..1.0).contains(&s) && !sh.ts.is_some_and(|ts| t >= ts) {
                self.giant_shell(img, f.cam, &sh, t);
            }
        }
        self.switch_bombs(p, img, f, drawn);
        self.big_boom(p, img, f);
    }
}
