//! BARITONE HORN's look (a Studio fighter: no kit look to match). The ball is its model (a wine-lacquered British
//! baritone built from web photos). Over the ring its three silver valve caps fly out from the recorded `TRIAD`
//! rows, land round the enemy and are joined by gold bars into a triangle; the chord flashes inside it when it
//! rings. INVERSION's caps streak through the middle to the far side; SUSPENSION's caps hold the enemy on three
//! strings that tighten until the chord resolves; NOT A EUPHONIUM is a rope of notes from the bell to the enemy
//! while the horn flushes red. It breaks into brass, cap and tube pieces.

use bf_core::dmath;
use bf_core::event::{Event, Value};
use bf_core::py::py_min;
use bf_core::roster::FighterCfg;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::fx::Emit;
use bf_picture::img::Img;
use bf_picture::look::{FrameCtx, Fx, Look, Phase, Spark};
use bf_picture::np;
use bf_picture::raster::Frame;
use bf_picture::ring::state::BallState;
use bf_picture::ring::{self, PictureCtx};
use bf_picture::scene::{R_BALL as R, to_world};

use super::state;
use crate::fighters::shared::reeds::{self, Num};

/// The same moves with the bold effects.
#[path = "bold.rs"]
mod bold;

/// The second form (THE TOREADOR), drawn from its events.
#[path = "form2/mod.rs"]
mod form2;

/// The silver of a valve cap.
const SILVER: V3 = [214.0, 220.0, 232.0];
/// The pearl of its button.
const PEARL: V3 = [250.0, 244.0, 230.0];
/// The gold of the bars that join the caps.
const GOLD: V3 = [255.0, 214.0, 96.0];
/// A bright flash.
const HOT: V3 = [255.0, 244.0, 214.0];
/// The red an insulted horn flushes.
const FLUSH: V3 = [236.0, 52.0, 44.0];
/// The toreador's own name on the HUD's dark plate and on the card, where wine cannot be read: the cape in the light.
const CAPE_LIT: V3 = [244.0, 76.0, 124.0];
/// And his WINS! over the crowd: the cape's gold hem.
const HEM: V3 = [255.0, 208.0, 84.0];
/// How high a cap flies at the top of its arc.
const ARC_Y: f64 = R * 1.5;
/// The height a planted cap sits at.
const CAP_Y: f64 = 0.08;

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

/// One recorded row: `(owner, kind, a, x0, z0, b, c, d)`. Kind 0 is a cap off the horn (`a` which, `x0, z0` where,
/// `b` how high in its arc, `c` 0 flying out, 1 planted, 2 flying home, 3 crossing); 1 the triangle (`a` 0
/// building, 1 closed, 2 holding, `x0, z0` its centre, `b` its size, `c` how far it is to ringing, `d` its mode);
/// 2 a string of a holding SUSPENSION (`a` which cap, `x0, z0` the cap, `b, c` the enemy, `d` its tension); 3 the
/// rope (`a` taps done, `x0, z0` the horn, `b, c` the enemy, `d` 0 winding up, 1 tapping, 2 before its last note).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    owner: usize,
    kind: i64,
    a: f64,
    x0: f64,
    z0: f64,
    b: f64,
    c: f64,
    d: f64,
}

impl Row {
    fn of(v: &Value) -> Option<Row> {
        let Value::List(r) = v else { return None };
        let f = |i: usize| match r.get(i) {
            Some(Value::Float(x)) => Some(*x),
            Some(Value::Int(n)) => Some(*n as f64),
            _ => None,
        };
        let n = |i: usize| match r.get(i) {
            Some(Value::Int(n)) => Some(*n),
            _ => None,
        };
        Some(Row {
            owner: usize::try_from(n(0)?).ok()?,
            kind: n(1)?,
            a: f(2)?,
            x0: f(3)?,
            z0: f(4)?,
            b: f(5)?,
            c: f(6)?,
            d: f(7)?,
        })
    }

    /// A cap that stands on the floor (planted, or crossing along it).
    fn down(&self) -> bool {
        self.kind == 0 && (self.c == 1.0 || self.c == 3.0)
    }
}

/// One triangle the horn played, from its events: what it announced, where its caps were sent, when it ended and
/// how.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Figure {
    t0: f64,
    /// 0 TRIAD, 1 INVERSION, 2 SUSPENSION.
    mode: i64,
    c: [f64; 2],
    /// Its corners' distance from the centre, in ring units.
    size: f64,
    /// Where each cap was sent (a figure called off early never sends them all).
    to: [Option<[f64; 2]>; 3],
    /// When it rang, resolved, missed or was called off.
    end: f64,
    /// Whether it rang (or resolved) and caught the enemy; `None` when it never rang.
    rang: Option<bool>,
}

/// The triangles of side `k`, from its events.
fn figures(ev: &[Event], k: usize, t_end: f64) -> Vec<Figure> {
    let mut out: Vec<Figure> = Vec::new();
    let mut open = false;
    for e in ev.iter().filter(|e| e.who() == Some(k)) {
        match e.kind.as_str() {
            "triad" => {
                if let (true, Some(g)) = (open, out.last_mut()) {
                    g.end = e.t;
                }
                out.push(Figure {
                    t0: e.t,
                    mode: e.i(3),
                    c: [e.f(4), e.f(5)],
                    size: e.f(6) * R,
                    to: [None; 3],
                    end: t_end.max(e.t),
                    rang: None,
                });
                open = true;
            }
            "cap_pop" if open => {
                if let Some(g) = out.last_mut() {
                    g.to[usize::try_from(e.i(3)).unwrap_or(0).min(2)] = Some([e.f(4), e.f(5)]);
                }
            }
            "chord" | "resolve" if open => {
                if let Some(g) = out.last_mut() {
                    g.end = e.t;
                    g.rang = Some(e.i(3) == 1);
                }
                open = false;
            }
            "suspend" if open && e.i(3) != 1 => {
                if let Some(g) = out.last_mut() {
                    g.end = e.t;
                }
                open = false;
            }
            "rope_start" if open => {
                if let Some(g) = out.last_mut() {
                    g.end = e.t;
                }
                open = false;
            }
            _ => {}
        }
    }
    out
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
            let px = img.px_mut(x as usize, y as usize);
            if dd <= 0.3 {
                for (v, c) in px.iter_mut().zip(PEARL) {
                    *v = c as f32;
                }
            } else if dd <= 1.0 {
                for (v, c) in px.iter_mut().zip(col) {
                    *v = c as f32;
                }
            } else if dd <= 1.7 {
                for v in px.iter_mut() {
                    *v *= 0.45;
                }
            }
        }
    }
}

/// A line through ring points at height `y`, `width` pixels, blended in `col`.
fn line(img: &mut Img<f32>, cam: &Cam, pts: &[(f64, f64)], y: f64, width: u32, col: V3, alpha: f64) {
    let q: Vec<V3> = pts.iter().map(|&(x, z)| [x, z, y]).collect();
    let sp = wp(cam, &q);
    let mk = reeds::mask(&[], std::slice::from_ref(&sp), width);
    reeds::blend(img, &mk, col, Num::Py(alpha));
}

/// The points of a wavy line from `a` to `b`: `waves` waves of `amp` ring units across it, `phase` along.
fn wavy(a: (f64, f64), b: (f64, f64), amp: f64, waves: f64, phase: f64) -> Vec<(f64, f64)> {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let n = dmath::hypot(dx, dz).max(1e-9);
    (0..=24)
        .map(|j| {
            let u = f64::from(j) / 24.0;
            let off = amp * dmath::sin(dmath::PI * u) * dmath::sin(dmath::TAU * waves * u + phase);
            (a.0 + dx * u - dz / n * off, a.1 + dz * u + dx / n * off)
        })
        .collect()
}

/// BARITONE HORN's look.
#[derive(Default)]
pub struct BaritoneHornLook {
    k: usize,
    /// The roster numbers the bold moves read.
    nums: bold::Nums,
    /// Every triangle it played.
    figs: Vec<Figure>,
    /// Its SUSPENSIONs that caught the enemy.
    holds: Vec<state::Hold>,
    /// Its NOT A EUPHONIUMs.
    ropes: Vec<state::Rope>,
    /// When its ropes' last notes landed.
    lasts: Vec<f64>,
    /// The second form's look; it is not on in form 1's fights.
    form2: form2::Form2,
}

impl std::fmt::Debug for BaritoneHornLook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BaritoneHornLook")
            .field("k", &self.k)
            .field("figs", &self.figs.len())
            .finish()
    }
}

impl BaritoneHornLook {
    /// Its rows of the recorded frame `i`, from the recorded `TRIAD`.
    fn rows_at(&self, p: &PictureCtx, i: usize) -> Vec<Row> {
        if !p.run.has("TRIAD") {
            return Vec::new();
        }
        match p.run.nested("TRIAD", i) {
            Some(Value::List(rows)) => rows.iter().filter_map(Row::of).filter(|r| r.owner == self.k).collect(),
            _ => Vec::new(),
        }
    }

    /// Its rows showing at `t`.
    fn live(&self, p: &PictureCtx, t: f64) -> Vec<Row> {
        if !(p.show.grid.t_fight <= t && t < p.t_hs) {
            return Vec::new();
        }
        self.rows_at(p, p.sim_i(py_min(t, p.t_ko)))
    }

    /// The triangle that is being played at `t`.
    fn fig_at(&self, t: f64) -> Option<&Figure> {
        self.figs.iter().rev().find(|g| g.t0 <= t && t < g.end)
    }

    /// The corners of the triangle `g` at `t`: where its caps stand (a cap still in the air: where it was sent),
    /// and after it ended where they last stood. `None` when a cap was never sent.
    fn corners(&self, p: &PictureCtx, g: &Figure, t: f64) -> Option<[[f64; 2]; 3]> {
        let last = p.sim_i(py_min(g.end, p.t_ko)).saturating_sub(1);
        let i = p.sim_i(py_min(t, p.t_ko)).min(last);
        let rows = self.rows_at(p, i);
        let mut out = [[0.0; 2]; 3];
        for (j, q) in out.iter_mut().enumerate() {
            *q = rows
                .iter()
                .find(|r| r.down() && r.a as usize == j)
                .map(|r| [r.x0, r.z0])
                .or(g.to[j])?;
        }
        Some(out)
    }

    /// The rope that is out at `t` (from its start to its last note).
    fn rope_at(&self, t: f64) -> Option<&state::Rope> {
        self.ropes.iter().find(|r| r.t0 <= t && t < r.last)
    }

    /// Where ball `kk` is at `t`, in the world, `y` up.
    fn at(&self, p: &PictureCtx, kk: usize, t: f64, y: f64) -> V3 {
        let q = p.run.p(p.sim_i(py_min(t, p.t_ko)), kk);
        to_world(q[0], q[1], y)
    }
}

impl Look for BaritoneHornLook {
    /// Its own panel on the VS card ([`crate::fighters::shared::panels::baritone_horn`]).
    fn title_pattern(&self, base: &mut bf_picture::img::RgbF) {
        if self.form2.on {
            crate::fighters::shared::panels::baritone_cape(base);
        } else {
            crate::fighters::shared::panels::baritone_horn(base);
        }
    }

    /// Only from form 2 on: form 1 keeps its wine.
    fn hud_colour(&self) -> Option<[f64; 3]> {
        self.form2.on.then_some(CAPE_LIT)
    }

    fn wins_colour(&self) -> Option<[f64; 3]> {
        self.form2.on.then_some(HEM)
    }

    fn shards(&self) -> Vec<String> {
        [("brass", 6), ("cap", 3), ("tube", 2)]
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    fn spark_big(&self) -> &[&str] {
        &["suspension", "not_euph"]
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn cfg_summary(&self) -> Option<String> {
        Some(String::new())
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, cfg: &FighterCfg) {
        self.k = k;
        self.form2.setup(p, k);
        self.nums = bold::Nums::of(cfg);
        let ev = &p.rec.events;
        self.figs = figures(ev, k, p.t_ko);
        self.holds = state::holds(ev, k, p.t_ko);
        self.ropes = state::ropes(ev, k);
        self.lasts = ev
            .iter()
            .filter(|e| e.kind == "rope_end" && e.who() == Some(k) && e.i(3) == 1)
            .map(|e| e.t)
            .collect();
    }

    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, gl: f64) {
        if self.form2.on {
            self.form2.state(p, kk, st, t, phase, gl);
        }
    }

    fn ball(&self, p: &PictureCtx, kk: usize, st: &BallState, t: f64, glass: [f64; 3], roll: f64) -> ([f64; 3], f64) {
        if self.form2.on {
            return self.form2.ball(p, kk, st, t, glass, roll);
        }
        (glass, roll)
    }

    fn rope(&self, p: &PictureCtx, e: &Event) -> Option<f64> {
        if self.form2.on {
            return self.form2.rope(p, e);
        }
        bf_picture::look::DefaultLook.rope(p, e)
    }

    fn rope_give(&self, p: &PictureCtx, s: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
        if self.form2.on {
            self.form2.rope_give(p, s, y, t, u, disp);
        }
    }

    fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        self.form2.on && self.form2.hides_hp(p, kk, t)
    }

    fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &bf_picture::look::CanvasCtx<'_>) {
        if self.form2.on {
            self.form2.canvas_paint(p, col, ic, c);
        }
    }

    fn canvas_hidden(&self, p: &PictureCtx, c: &bf_picture::look::CanvasCtx<'_>) -> bool {
        self.form2.on && self.form2.canvas_hidden(p, c)
    }

    fn after_post(
        &self,
        p: &PictureCtx,
        img: &mut Img<u8>,
        log: &mut bf_picture::ui::DrawLog,
        f: &FrameCtx<'_>,
        drawn: &[bf_picture::look::DrawnBall],
    ) {
        if self.form2.on {
            self.form2.after_post(p, img, log, f, drawn);
        }
    }

    fn shadows_free(&self, p: &PictureCtx, f: &FrameCtx<'_>, spot: V3) -> Vec<Vec<(f64, f64)>> {
        if self.form2.on {
            return self.form2.shadows_free(p, f, spot);
        }
        Vec::new()
    }

    fn ball_sprite<'a>(
        &'a self,
        p: &'a PictureCtx,
        kk: usize,
        st: &BallState,
        t: f64,
        rp: f64,
        yaw: f64,
    ) -> Option<bf_picture::look::BallSprite<'a>> {
        if self.form2.on {
            return self.form2.ball_sprite(p, kk, st, t, rp, yaw);
        }
        None
    }

    fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, depth: &Img<f32>) -> Vec<usize> {
        if self.form2.on {
            return self.form2.before_rings(p, f, depth);
        }
        Vec::new()
    }

    fn shake(&self, p: &PictureCtx, e: &Event) -> Option<f64> {
        if self.form2.on {
            return self.form2.shake(p, e);
        }
        match (e.kind.as_str(), how(e)) {
            ("hit", "not_euph") => Some(1.2),
            ("hit", "suspension") => Some(0.7),
            ("hit", "chord") => Some(0.35),
            ("hit", "inversion") => Some(0.15),
            ("hit", "rope") => Some(0.08),
            _ => None,
        }
    }

    fn spark(&self, p: &PictureCtx, e: &Event) -> Spark {
        let col = p.col[owner(e)];
        match how(e) {
            "not_euph" => (HOT, 14, 2.8, 0.3),
            "suspension" => (GOLD, 10, 2.2, 0.24),
            "chord" => (GOLD.map(|c| c * 0.7 + 60.0), 6, 1.8, 0.18),
            "rope" | "suspend" => (SILVER, 2, 1.2, 0.1),
            _ => (col.map(|c| c * 0.5 + 120.0), 4, 1.6, 0.14),
        }
    }

    fn hit_glow(&self, _p: &PictureCtx, e: &Event) -> Option<(f64, f64)> {
        match how(e) {
            "chord" => Some((5.0, 0.14)),
            "suspension" => Some((8.0, 0.22)),
            "not_euph" => Some((12.0, 0.3)),
            _ => None,
        }
    }

    fn fx_setup(&self, p: &PictureCtx, fx: &mut Fx) {
        let col = p.col[self.k];
        // a chord that catches the enemy: a gold burst inside the triangle
        for g in self.figs.iter().filter(|g| g.rang == Some(true) && g.end <= p.t_ko) {
            let pos = to_world(g.c[0], g.c[1], R * 0.6);
            fx.bu
                .add(g.end, pos, GOLD, if g.mode == 2 { 1.8 } else { 1.2 }, None, true);
        }
        // the rope's last note: a big flash and a burst on the enemy
        for &t in self.lasts.iter().filter(|&&t| t <= p.t_ko) {
            let pos = self.at(p, 1 - self.k, t, R);
            fx.fl.add(t, pos, HOT, 3.0, 1.0, 0.01, 0.4, 0.0);
            fx.bu.add(t, pos, FLUSH, 2.0, None, true);
            let sparks = Emit {
                n: Some(20),
                spread: Some(180.0),
                col: Some(vec![HOT, GOLD, col]),
                ..Emit::default()
            };
            fx.pa.emit(t, pos, "sparks", &sparks);
        }
    }

    fn fx_event(&self, p: &PictureCtx, fx: &mut Fx, e: &Event) {
        // a crossing cap or a tap of the rope: a small silver burst where it touched
        if e.kind == "hit" && owner(e) == self.k && matches!(how(e), "inversion" | "rope") {
            fx.bu.add(
                e.t,
                to_world(e.f(5), e.f(6), R * 0.7),
                p.col[self.k].map(|c| c * 0.3 + 160.0),
                0.4,
                None,
                true,
            );
        }
    }

    fn ko_fx(&self, p: &PictureCtx, fx: &mut Fx, pos: V3) {
        let sparks = Emit {
            n: Some(26),
            spread: Some(180.0),
            speed: Some((0.8, 2.2)),
            col: Some(vec![GOLD, SILVER, p.col[self.k]]),
            ..Emit::default()
        };
        fx.pa.emit(p.t_ko, pos, "sparks", &sparks);
    }

    /// NOT A EUPHONIUM: the horn flushes red while its rope is out, pulsing as it winds up.
    fn ball_tint(&self, _p: &PictureCtx, kk: usize, _st: &BallState, t: f64, col: V3) -> V3 {
        if kk != self.k {
            return col;
        }
        match self.rope_at(t) {
            Some(r) => {
                let wind = ((t - r.t0) / (r.drill - r.t0).max(1e-6)).clamp(0.0, 1.0);
                let k = 0.35 + 0.3 * wind + 0.1 * dmath::sin(t * 30.0);
                [0, 1, 2].map(|ch| col[ch] * (1.0 - k) + FLUSH[ch] * k)
            }
            None => col,
        }
    }

    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &bf_picture::look::CanvasCtx<'_>) {
        if p.bold && !self.form2.on {
            self.bold_canvas(p, ic, c);
        }
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, bf_picture::look::Payload)> {
        if self.form2.on {
            return self.form2.items_free(p, f);
        }
        if p.bold {
            return self.bold_items_free(p, f);
        }
        Vec::new()
    }

    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &bf_picture::look::Payload) {
        if self.form2.on {
            return self.form2.draw_item(p, f, fr, payload);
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
        if self.form2.on {
            return self.form2.after_grade(p, img, f, drawn);
        }
        if p.bold {
            self.bold_after_grade(p, img, f, drawn);
        }
    }

    fn bold_status(&self, _p: &PictureCtx, t: f64) -> Vec<bf_picture::bold::Status> {
        self.bold_statuses(t)
    }

    fn bold_hit_size(
        &self,
        p: &PictureCtx,
        e: &Event,
        by_damage: bf_picture::bold::HitSize,
    ) -> Option<bf_picture::bold::HitSize> {
        if self.form2.on {
            return self.form2.bold_hit_size(p, e, by_damage);
        }
        self.bold_hit(e, by_damage)
    }

    fn bold_banner(&self, p: &PictureCtx, name: &str, u: f64) -> Option<bf_picture::bold::BannerPlay> {
        if self.form2.on {
            return None;
        }
        self.bold_banner_play(p, name, u)
    }

    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, d: &mut Img<f32>) {
        if self.form2.on {
            return self.form2.over_ring(p, f, fr, arr, d);
        }
        if p.bold || !f.in_fight {
            return;
        }
        let rows = self.live(p, f.t);
        // the bars that join the caps standing on the floor, brighter as the chord comes
        let charge = rows.iter().find(|r| r.kind == 1).map_or(0.0, |r| r.c);
        let down: Vec<(f64, f64)> = rows.iter().filter(|r| r.down()).map(|r| (r.x0, r.z0)).collect();
        if down.len() >= 2 {
            let mut pts = down.clone();
            if down.len() == 3 {
                pts.push(down[0]);
            }
            line(arr, f.cam, &pts, CAP_Y, 3, GOLD, 0.45 + 0.5 * charge);
            line(arr, f.cam, &pts, CAP_Y, 1, HOT, 0.6 + 0.4 * charge);
        }
        for r in &rows {
            match r.kind {
                // a string of SUSPENSION: slack at first, taut as the chord is about to resolve
                2 => {
                    let pts = wavy((r.x0, r.z0), (r.b, r.c), 0.12 * (1.0 - r.d), 2.0, f.t * 16.0);
                    line(arr, f.cam, &pts, R * 0.5, 1, HOT, 0.6 + 0.4 * r.d);
                }
                // the rope: winding up it reaches out from the bell, then it is a twisting line of notes
                3 => {
                    let reach = match self.rope_at(f.t) {
                        Some(q) if r.d == 0.0 => ((f.t - q.t0) / (q.drill - q.t0).max(1e-6)).clamp(0.0, 1.0),
                        _ => 1.0,
                    };
                    let tip = (r.x0 + (r.b - r.x0) * reach, r.z0 + (r.c - r.z0) * reach);
                    let pts = wavy((r.x0, r.z0), tip, 0.1, 4.0, f.t * 22.0);
                    line(
                        arr,
                        f.cam,
                        &pts,
                        R * 0.9,
                        3,
                        p.col[self.k].map(|c| c * 0.5 + 110.0),
                        0.9,
                    );
                    line(arr, f.cam, &pts, R * 0.9, 1, GOLD, 0.95);
                }
                _ => {}
            }
        }
        // the caps themselves, over everything of theirs
        for r in rows.iter().filter(|r| r.kind == 0) {
            let y = CAP_Y + ARC_Y * r.b;
            let s = wp(f.cam, &[[r.x0, r.z0, y]])[0];
            let depth = f.cam.depth(&[to_world(r.x0, r.z0, y)])[0];
            disc(arr, s, (0.13 * f.cam.f / depth.max(1e-6)).max(2.5), SILVER);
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
            "brass" => (0.14, 0.08, p.col[self.k]),
            "cap" => (0.07, 0.07, SILVER),
            _ => (0.2, 0.025, GOLD),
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

    fn ev(t: f64, kind: &str, data: Vec<Value>) -> Event {
        let mut fields = vec![Value::Int(0)];
        fields.extend(data);
        Event {
            t,
            kind: kind.to_string(),
            fields,
        }
    }

    #[test]
    fn a_recorded_row_reads() {
        let v = Value::List(vec![
            Value::Int(1),
            Value::Int(0),
            Value::Float(2.0),
            Value::Float(-1.0),
            Value::Float(0.25),
            Value::Float(0.5),
            Value::Float(3.0),
            Value::Float(0.0),
        ]);
        let r = Row::of(&v).expect("a row");
        assert_eq!((r.owner, r.kind), (1, 0));
        assert_eq!((r.a, r.x0, r.z0, r.b, r.c, r.d), (2.0, -1.0, 0.25, 0.5, 3.0, 0.0));
        assert!(r.down());
        assert!(Row::of(&Value::Int(3)).is_none());
    }

    #[test]
    fn a_figure_ends_when_it_rings_misses_or_is_called_off() {
        let f = Value::Float;
        let evs = [
            ev(1.0, "triad", vec![Value::Int(0), f(0.5), f(0.5), f(2.0), f(2.5)]),
            ev(1.0, "cap_pop", vec![Value::Int(0), f(1.0), f(0.0), f(1.2)]),
            ev(1.4, "cap_pop", vec![Value::Int(1), f(0.0), f(1.0), f(1.6)]),
            ev(1.8, "cap_pop", vec![Value::Int(2), f(-1.0), f(0.0), f(2.0)]),
            ev(2.5, "chord", vec![Value::Int(1), f(2.0), Value::Int(0)]),
            ev(3.0, "triad", vec![Value::Int(2), f(0.0), f(0.0), f(3.0), f(3.5)]),
            ev(3.5, "suspend", vec![Value::Int(0), f(4.5)]),
            ev(5.0, "triad", vec![Value::Int(0), f(0.0), f(0.0), f(2.0), f(6.5)]),
            ev(5.0, "cap_pop", vec![Value::Int(0), f(1.0), f(0.0), f(5.2)]),
            ev(5.5, "rope_start", vec![Value::Int(6), f(6.5), f(8.0)]),
        ];
        let g = figures(&evs, 0, 20.0);
        assert_eq!(g.len(), 3);
        assert_eq!((g[0].end, g[0].rang, g[0].size), (2.5, Some(true), 2.0 * R));
        assert_eq!(g[0].to, [Some([1.0, 0.0]), Some([0.0, 1.0]), Some([-1.0, 0.0])]);
        assert_eq!((g[1].mode, g[1].end, g[1].rang), (2, 3.5, None));
        assert_eq!((g[2].end, g[2].to[1]), (5.5, None));
        assert!(figures(&evs, 1, 20.0).is_empty());
    }

    #[test]
    fn a_wavy_line_starts_and_ends_on_its_ends() {
        let pts = wavy((0.0, 0.0), (2.0, 0.0), 0.3, 2.0, 1.0);
        assert_eq!(pts.len(), 25);
        assert!(pts[0].0.abs() < 1e-9 && pts[0].1.abs() < 1e-9);
        assert!((pts[24].0 - 2.0).abs() < 1e-9 && pts[24].1.abs() < 1e-9);
        assert!(pts.iter().any(|q| q.1.abs() > 0.05));
    }
}
