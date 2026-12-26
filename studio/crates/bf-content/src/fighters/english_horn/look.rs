//! ENGLISH HORN's look (a Studio fighter: no kit look to match). The ball is its model (a black-wood cor anglais with
//! pale mauve keywork, built from web photos). From the recorded `TUONELA` rows: black water runs across the floor
//! along a gentle curve and a white swan glides down it to strike, then swims home beside its fighter; RIVER OF
//! TUONELA is a dark river across the whole ring with its current running in it; STILL WATER is a black pool under
//! the enemy whose reflection bursts up out of it; NEITHER ENGLISH NOR A HORN stamps NOT ENGLISH and NOT A HORN on the
//! enemy in red while the horn flushes, then a giant pear bell, ALTO OBOE written on it, drops on the mark. It breaks
//! into wood, key and reed pieces.

use bf_core::dmath;
use bf_core::event::{Event, Value};
use bf_core::py::py_min;
use bf_core::roster::FighterCfg;
use bf_picture::bold::px::{self, Surface};
use bf_picture::camera::{Cam, V3};
use bf_picture::config;
use bf_picture::font;
use bf_picture::fx::Emit;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Fx, Look, Payload, Phase, Pic, Spark};
use bf_picture::np;
use bf_picture::raster::Frame;
use bf_picture::ring::state::BallState;
use bf_picture::ring::{self, PictureCtx};
use bf_picture::scene::{R_BALL as R, to_world};

use super::state;

/// The same moves with the bold effects.
#[path = "bold.rs"]
mod bold;

/// The black water of Tuonela.
const WATER: V3 = [16.0, 20.0, 34.0];
/// The cold sheen on it.
const SHEEN: V3 = [150.0, 182.0, 226.0];
/// The water on a dark floor ([`PictureCtx::dark_floor`]), where black would not show: a deep moonlit blue, with
/// the sheen along its shore as well.
const MOONLIT: V3 = [27.0, 43.0, 84.0];
/// How much of the sheen runs along the shore there.
const SHORE: f64 = 0.5;
/// The swan's white.
const SWAN: V3 = [246.0, 246.0, 252.0];
/// Its beak.
const BEAK: V3 = [236.0, 124.0, 40.0];
/// The pale mauve metal of its keys.
const KEY: V3 = [200.0, 168.0, 176.0];
/// The red of a rubber stamp, and of an embarrassed horn.
const STAMP: V3 = [228.0, 40.0, 40.0];
/// A bright flash.
const HOT: V3 = [255.0, 246.0, 226.0];
/// The swan's height on the water: its body, the top of its neck, its head.
const BODY_Y: f64 = 0.1;
const HEAD_Y: f64 = 0.4;
/// How far the swan swims from its fighter's centre when it is home.
const HOME: f64 = 0.85;
/// The bell's drop: how high it starts over the mark, and how long it takes to fall (seconds).
const DROP_Y: f64 = 3.2;
const FALL_S: f64 = 0.28;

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

/// One recorded row of `TUONELA`: `(owner, kind, a, b, c, d, e, f, g, h)`, as `bf_sim::kinds::tuonela` writes them.
/// Kind 0 the swan off its fighter (`a` 0 out, 1 striking, 2 home-bound; `b, c` where; `d` its heading; `e` the
/// strike 0 to 1); 1 its water (`a` how far it has run 0 to 1; a curve from `b, c` through `d, e` to `f, g`; `h` its
/// fade); 2 the river (through `b, c` along `d, e`, `f` its half width, `g` open 0 to 1, `h` fade); 3 the still
/// pool (`b, c` its centre, `d` its radius, `e` to the burst 0 to 1); 4 the joke (`a` stage, `b, c` the mark, `d, e`
/// the enemy, `f` stamps done, `g` 0 to 1 through the stage).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    owner: usize,
    kind: i64,
    v: [f64; 8],
}

impl Row {
    fn of(v: &Value) -> Option<Row> {
        let Value::List(r) = v else { return None };
        let n = |i: usize| match r.get(i) {
            Some(Value::Int(n)) => Some(*n),
            _ => None,
        };
        let mut out = [0.0; 8];
        for (j, x) in out.iter_mut().enumerate() {
            *x = match r.get(j + 2) {
                Some(Value::Float(x)) => *x,
                Some(Value::Int(n)) => *n as f64,
                _ => return None,
            };
        }
        Some(Row {
            owner: usize::try_from(n(0)?).ok()?,
            kind: n(1)?,
            v: out,
        })
    }
}

/// The water's quadratic curve from `a` through the control point `c` to `b`, at `u`.
fn curve(a: [f64; 2], c: [f64; 2], b: [f64; 2], u: f64) -> [f64; 2] {
    let w = 1.0 - u;
    [
        w * w * a[0] + 2.0 * w * u * c[0] + u * u * b[0],
        w * w * a[1] + 2.0 * w * u * c[1] + u * u * b[1],
    ]
}

/// The water's curve as 17 points, run out to the share `run`.
fn water_pts(r: &Row) -> Vec<[f64; 2]> {
    let (a, c, b) = ([r.v[1], r.v[2]], [r.v[3], r.v[4]], [r.v[5], r.v[6]]);
    let run = r.v[0].clamp(0.0, 1.0);
    (0..=16).map(|j| curve(a, c, b, run * f64::from(j) / 16.0)).collect()
}

/// How far `(x, z)` is from the polyline `pts`, and how far along it the nearest point lies (in ring units).
fn near(pts: &[[f64; 2]], x: f64, z: f64) -> (f64, f64) {
    let (mut best, mut along, mut walked) = (f64::INFINITY, 0.0, 0.0);
    for w in pts.windows(2) {
        let (vx, vz) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
        let len2 = vx * vx + vz * vz;
        let len = len2.sqrt();
        let u = if len2 > 0.0 {
            (((x - w[0][0]) * vx + (z - w[0][1]) * vz) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let d = dmath::hypot(x - w[0][0] - u * vx, z - w[0][1] - u * vz);
        if d < best {
            best = d;
            along = walked + u * len;
        }
        walked += len;
    }
    (best, along)
}

/// A unit vector along `d`, or `[1, 0]`.
fn unit(d: [f64; 2]) -> [f64; 2] {
    let n = dmath::hypot(d[0], d[1]);
    if n > 1e-9 { [d[0] / n, d[1] / n] } else { [1.0, 0.0] }
}

/// Where the swan swims when it is home: beside its fighter, on the side away from the enemy's line, kept inside
/// the ropes.
fn home_of(me: [f64; 2], enemy: [f64; 2]) -> [f64; 2] {
    let d = unit([enemy[0] - me[0], enemy[1] - me[1]]);
    let side = [-d[1], d[0]];
    let q = [
        me[0] + (side[0] - d[0] * 0.3) * HOME,
        me[1] + (side[1] - d[1] * 0.3) * HOME,
    ];
    [q[0].clamp(-2.85, 2.85), q[1].clamp(-2.85, 2.85)]
}

/// Writes `s` on the picture centred on `c`, `scale` pixels a font pixel, in `col` inside a dark outline, with
/// strength `a`, turned by `tilt` (a shear, pixels across per pixel down).
fn words<S: Surface + ?Sized>(img: &mut S, s: &str, scale: u32, c: (f64, f64), col: V3, a: f64, tilt: f64) {
    let m = font::text_mask(s, scale.max(1));
    let ring_m = font::dilate(&m, 1);
    let (x0, y0) = (c.0 - m.w as f64 / 2.0, c.1 - m.h as f64 / 2.0);
    let put = |img: &mut S, mask: &Img<u8>, off: f64, col: V3| {
        for y in 0..mask.h {
            for x in 0..mask.w {
                if mask.px(x, y)[0] != 0 {
                    let dy = y as f64 - mask.h as f64 / 2.0;
                    let sx = x0 + x as f64 - off + dy * tilt;
                    img.mix(sx.round() as i32, (y0 + y as f64 - off).round() as i32, col, a);
                }
            }
        }
    };
    put(img, &ring_m, 1.0, bf_picture::bold::INK);
    put(img, &m, 0.0, col);
}

/// ENGLISH HORN's look.
#[derive(Default)]
pub struct EnglishHornLook {
    k: usize,
    /// The roster numbers the moves read.
    nums: bold::Nums,
    glides: Vec<state::Glide>,
    stills: Vec<state::Still>,
    jokes: Vec<state::Joke>,
    rivers: Vec<state::River>,
}

impl std::fmt::Debug for EnglishHornLook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EnglishHornLook")
            .field("k", &self.k)
            .field("glides", &self.glides.len())
            .finish()
    }
}

impl EnglishHornLook {
    /// Its rows of the recorded frame `i`.
    fn rows_at(&self, p: &PictureCtx, i: usize) -> Vec<Row> {
        if !p.run.has("TUONELA") {
            return Vec::new();
        }
        match p.run.nested("TUONELA", i) {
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

    /// Where ball `kk` stands at `t`, in the ring frame.
    fn pos(&self, p: &PictureCtx, kk: usize, t: f64) -> [f64; 2] {
        p.run.p(p.sim_i(py_min(t, p.t_ko)), kk)
    }

    /// The swan at `t`: where it is, its heading, and how far into its strike (0 when it is not striking).
    fn swan(&self, p: &PictureCtx, rows: &[Row], t: f64) -> ([f64; 2], f64, f64) {
        if let Some(r) = rows.iter().find(|r| r.kind == 0) {
            let strike = if r.v[0] == 1.0 { r.v[4] } else { 0.0 };
            return ([r.v[1], r.v[2]], r.v[3], strike);
        }
        let (me, en) = (self.pos(p, self.k, t), self.pos(p, 1 - self.k, t));
        let d = unit([en[0] - me[0], en[1] - me[1]]);
        (home_of(me, en), dmath::atan2(d[1], d[0]), 0.0)
    }

    /// The joke that is being played at `t`, until a little after its bell lands.
    fn joke_at(&self, t: f64) -> Option<&state::Joke> {
        self.jokes.iter().find(|j| j.t0 <= t && t < j.drop + 0.6)
    }

    /// How wet ball `kk` is at `t` in this side's water (0 dry, 1 deep in it).
    fn in_water(&self, rows: &[Row], at: [f64; 2]) -> bool {
        let wide = self.nums.wide * R;
        rows.iter().any(|r| match r.kind {
            1 => r.v[7] < 0.9 && near(&water_pts(r), at[0], at[1]).0 <= wide,
            2 => {
                let d = unit([r.v[3], r.v[4]]);
                let e = [at[0] - r.v[1], at[1] - r.v[2]];
                r.v[6] > 0.0 && (e[0] * d[1] - e[1] * d[0]).abs() <= r.v[5] * r.v[6].min(1.0) + 1e-9
            }
            3 => dmath::hypot(at[0] - r.v[1], at[1] - r.v[2]) <= r.v[3],
            _ => false,
        })
    }
}

impl Look for EnglishHornLook {
    /// Its own panel on the VS card ([`crate::fighters::shared::panels::english_horn`]).
    fn title_pattern(&self, base: &mut bf_picture::img::RgbF) {
        crate::fighters::shared::panels::english_horn(base);
    }

    fn shards(&self) -> Vec<String> {
        [("wood", 6), ("key", 3), ("reed", 2)]
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    fn spark_big(&self) -> &[&str] {
        &["reflection", "alto_oboe"]
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn cfg_summary(&self) -> Option<String> {
        Some(String::new())
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, cfg: &FighterCfg) {
        self.k = k;
        self.nums = bold::Nums::of(cfg);
        let ev = &p.rec.events;
        self.glides = state::glides(ev, k);
        self.stills = state::stills(ev, k);
        self.jokes = state::jokes(ev, k);
        self.rivers = state::rivers(ev, k, p.t_ko);
    }

    fn state(&self, _p: &PictureCtx, _kk: usize, _st: &mut BallState, _t: f64, _phase: Phase, _gl: f64) {}

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        match (e.kind.as_str(), how(e)) {
            ("hit", "alto_oboe") => Some(1.3),
            ("hit", "reflection") => Some(0.8),
            ("hit", "stamp") => Some(0.4),
            ("hit", "swan") => Some(0.25),
            ("hit", "cold") => Some(0.05),
            _ => None,
        }
    }

    fn spark(&self, p: &PictureCtx, e: &Event) -> Spark {
        let col = p.col[owner(e)];
        match how(e) {
            "alto_oboe" => (HOT, 14, 2.8, 0.3),
            "reflection" => (SHEEN, 10, 2.2, 0.24),
            "stamp" => (STAMP, 6, 1.8, 0.16),
            "swan" => (SWAN, 6, 1.8, 0.16),
            "cold" => (SHEEN, 2, 1.0, 0.1),
            _ => (col.map(|c| c * 0.5 + 120.0), 4, 1.6, 0.14),
        }
    }

    fn hit_glow(&self, _p: &PictureCtx, e: &Event) -> Option<(f64, f64)> {
        match how(e) {
            "swan" => Some((5.0, 0.14)),
            "reflection" => Some((8.0, 0.22)),
            "alto_oboe" => Some((12.0, 0.3)),
            _ => None,
        }
    }

    fn fx_setup(&self, p: &PictureCtx, fx: &mut Fx) {
        let col = p.col[self.k];
        // a strike that lands: a white splash where the swan's head came down
        for g in self
            .glides
            .iter()
            .filter(|g| g.landed == Some(true) && g.strike <= p.t_ko)
        {
            let at = self.pos(p, 1 - self.k, g.strike);
            fx.bu
                .add(g.strike, to_world(at[0], at[1], R * 0.6), SWAN, 0.9, None, true);
        }
        // the reflection bursts up out of the pool
        for s in self.stills.iter().filter(|s| s.burst <= p.t_ko) {
            let pos = to_world(s.c[0], s.c[1], R * 0.4);
            let big = if s.landed == Some(true) { 1.8 } else { 0.9 };
            fx.bu.add(s.burst, pos, SHEEN, big, None, true);
            let drops = Emit {
                n: Some(16),
                spread: Some(70.0),
                col: Some(vec![SHEEN, WATER.map(|c| c + 60.0), SWAN]),
                ..Emit::default()
            };
            fx.pa.emit(s.burst, pos, "sparks", &drops);
        }
        // the pear bell lands: a big flash and a burst of keys
        for j in &self.jokes {
            let Some((mark, landed)) = j.bell.filter(|_| j.drop <= p.t_ko) else {
                continue;
            };
            let pos = to_world(mark[0], mark[1], R);
            fx.fl.add(j.drop, pos, HOT, 3.0, 1.0, 0.01, 0.4, 0.0);
            fx.bu
                .add(j.drop, pos, if landed { STAMP } else { KEY }, 2.0, None, true);
            let sparks = Emit {
                n: Some(20),
                spread: Some(180.0),
                col: Some(vec![HOT, KEY, col]),
                ..Emit::default()
            };
            fx.pa.emit(j.drop, pos, "sparks", &sparks);
        }
    }

    fn fx_event(&self, p: &PictureCtx, fx: &mut Fx, e: &Event) {
        // a stamp coming down: a red burst on the enemy; a cold tick: a little splash
        if e.kind == "hit" && owner(e) == self.k && matches!(how(e), "stamp" | "cold") {
            let red = how(e) == "stamp";
            fx.bu.add(
                e.t,
                to_world(e.f(5), e.f(6), R * 0.7),
                if red { STAMP } else { SHEEN },
                if red { 0.7 } else { 0.35 },
                None,
                true,
            );
        }
        let _ = p;
    }

    fn ko_fx(&self, p: &PictureCtx, fx: &mut Fx, pos: V3) {
        let sparks = Emit {
            n: Some(26),
            spread: Some(180.0),
            speed: Some((0.8, 2.2)),
            col: Some(vec![KEY, SWAN, p.col[self.k]]),
            ..Emit::default()
        };
        fx.pa.emit(p.t_ko, pos, "sparks", &sparks);
    }

    /// NEITHER ENGLISH NOR A HORN: the horn flushes red from the wind-up to the bell, hottest at each stamp.
    fn ball_tint(&self, _p: &PictureCtx, kk: usize, _st: &BallState, t: f64, col: V3) -> V3 {
        if kk != self.k {
            return col;
        }
        match self.joke_at(t).filter(|j| t < j.drop) {
            Some(j) => {
                let near_stamp = j
                    .stamps
                    .iter()
                    .flatten()
                    .map(|&(ts, _)| (t - ts).abs())
                    .fold(1.0_f64, f64::min);
                let k = 0.4 + 0.25 * (1.0 - (near_stamp / 0.2).min(1.0)) + 0.08 * dmath::sin(t * 24.0);
                [0, 1, 2].map(|ch| col[ch] * (1.0 - k) + STAMP[ch] * k)
            }
            None => col,
        }
    }

    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if p.bold {
            self.bold_canvas(p, ic, c);
        }
    }

    /// The water, the river and the pool: black water painted over the lit floor, with its cold sheen running in it.
    fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        if !c.in_fight {
            return;
        }
        let rows = self.live(p, c.t);
        if !rows.iter().any(|r| (1..=3).contains(&r.kind)) {
            return;
        }
        let bayer = config::bayer_full();
        let t = c.t;
        let dark = p.dark_floor();
        let body: V3 = [0, 1, 2].map(|ch| WATER[ch] + (MOONLIT[ch] - WATER[ch]) * dark);
        // the sheen along the shore, `v` in from the water's edge (0) to where it is deep (1)
        let shore = |v: f64| if v < 0.8 { SHORE * dark } else { 0.0 };
        let wide = self.nums.wide * R;
        let curves: Vec<(Vec<[f64; 2]>, f64)> = rows
            .iter()
            .filter(|r| r.kind == 1)
            .map(|r| (water_pts(r), 1.0 - r.v[7]))
            .collect();
        for (j, out) in col.iter_mut().enumerate() {
            let (x, z) = (c.sxp[j], c.szp[j]);
            // how deep in the water (0 to 1) and the sheen's phase there
            let mut wet = 0.0_f64;
            let mut sheen = 0.0_f64;
            for (pts, k) in &curves {
                let (lo, hi) = pts.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), q| {
                    ([lo[0].min(q[0]), lo[1].min(q[1])], [hi[0].max(q[0]), hi[1].max(q[1])])
                });
                if x < lo[0] - wide || x > hi[0] + wide || z < lo[1] - wide || z > hi[1] + wide {
                    continue;
                }
                let (d, along) = near(pts, x, z);
                let v = (wide - d) / (wide * 0.35);
                if v > 0.0 {
                    wet = wet.max(v.min(1.0) * k);
                    let ph = dmath::sin(dmath::TAU * (along * 2.2 - t * 1.2) + d * 9.0);
                    sheen = sheen.max(if ph > 0.82 { 0.45 * k } else { 0.0 }).max(shore(v) * k);
                }
            }
            for r in rows.iter().filter(|r| r.kind == 2) {
                let d = unit([r.v[3], r.v[4]]);
                let e = [x - r.v[1], z - r.v[2]];
                let across = e[0] * d[1] - e[1] * d[0];
                let along = e[0] * d[0] + e[1] * d[1];
                let half = r.v[5] * bf_picture::bold::ease_out(r.v[6].clamp(0.0, 1.0));
                let v = (half - across.abs()) / (half * 0.3).max(1e-6);
                if v > 0.0 {
                    let k = 1.0 - r.v[7];
                    wet = wet.max(v.min(1.0) * k);
                    // the current: chevrons running downstream
                    let ph = dmath::sin(dmath::TAU * (along * 1.6 - across.abs() * 1.2 - t * 1.8));
                    sheen = sheen.max(if ph > 0.75 { 0.55 * k } else { 0.0 }).max(shore(v) * k);
                }
            }
            for r in rows.iter().filter(|r| r.kind == 3) {
                let rad = r.v[3] * bf_picture::bold::ease_out((r.v[4] / 0.15).clamp(0.0, 1.0));
                let d = dmath::hypot(x - r.v[1], z - r.v[2]);
                let v = (rad - d) / (rad * 0.25).max(1e-6);
                if v > 0.0 {
                    wet = wet.max(v.min(1.0));
                    // still rings, drawn in toward the middle as the burst comes
                    let ph = dmath::sin(dmath::TAU * (d * 3.0 + t * 0.6 + r.v[4] * 2.0));
                    sheen = sheen.max(if ph > 0.9 { 0.3 + 0.4 * r.v[4] } else { 0.0 }).max(shore(v));
                }
            }
            if wet <= 0.0 {
                continue;
            }
            let b = bayer.px(c.xs[j], c.ys[j])[0];
            let w = ((wet * 3.0 + b * 0.9).floor() / 3.0).min(1.0) * 0.9;
            let lit = np::clip(np::mean(&ic[j]), 0.45, 1.6);
            for ch in 0..3 {
                let water = body[ch] * lit + SHEEN[ch] * sheen * lit * 0.8;
                out[ch] = out[ch] * (1.0 - w) + water * w;
            }
        }
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        if !f.in_fight || f.fs[self.k].shattered {
            return Vec::new();
        }
        let rows = self.live(p, f.t);
        let (at, head, strike) = self.swan(p, &rows, f.t);
        let depth = f.cam.depth(&[to_world(at[0], at[1], BODY_Y)])[0];
        vec![(depth - 0.01, Box::new(Item::Swan(at, head, strike)))]
    }

    fn draw_item(&self, _p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        if let Some(&Item::Swan(at, head, strike)) = payload.downcast_ref::<Item>() {
            draw_swan(fr, f.cam, at, head, strike, f.t);
        }
    }

    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if !f.in_fight {
            return;
        }
        let t = f.t;
        // NEITHER ENGLISH NOR A HORN: the stamps on the enemy and the bell
        if let Some(j) = self.joke_at(t) {
            let enemy = drawn.iter().find(|d| d.k == 1 - self.k);
            for (n, s) in j.stamps.iter().enumerate() {
                let Some((ts, _)) = *s else { continue };
                let age = t - ts;
                if !(0.0..1.1).contains(&age) {
                    continue;
                }
                let Some(e) = enemy else { continue };
                let text = if n == 0 { "NOT ENGLISH" } else { "NOT A HORN" };
                // slams down big, then stays, then fades
                let scale = if age < 0.08 { 3 } else { 2 };
                let a = if age > 0.8 { 1.0 - (age - 0.8) / 0.3 } else { 1.0 };
                let tilt = if n == 0 { -0.18 } else { 0.18 };
                let c = (e.s.0, e.s.1 + e.rp * (0.4 - 1.6 * n as f64));
                let col = if (0.08..0.16).contains(&age) {
                    bf_picture::bold::WHITE
                } else {
                    STAMP
                };
                words(img, text, scale, c, col, a.clamp(0.0, 1.0), tilt);
            }
            if let Some((mark, landed)) = j.bell.or(Some((self.pos(p, 1 - self.k, t), false))) {
                let fall = ((t - (j.drop - FALL_S)) / FALL_S).clamp(0.0, 1.0);
                if t >= j.drop - FALL_S && t < j.drop + 0.5 {
                    let mark = if t < j.drop {
                        self.rows_mark(p, t).unwrap_or(mark)
                    } else {
                        mark
                    };
                    let y = if t < j.drop { DROP_Y * (1.0 - fall * fall) } else { 0.0 };
                    let squash = if t >= j.drop {
                        1.0 + 0.3 * (1.0 - ((t - j.drop) / 0.15).min(1.0))
                    } else {
                        1.0
                    };
                    let a = if t > j.drop + 0.3 {
                        1.0 - (t - j.drop - 0.3) / 0.2
                    } else {
                        1.0
                    };
                    draw_bell(img, f.cam, mark, y, squash, p.col[self.k], a.clamp(0.0, 1.0), landed);
                }
            }
        }
        if p.bold {
            self.bold_after_grade(p, img, f, drawn);
        }
    }

    fn bold_status(&self, p: &PictureCtx, t: f64) -> Vec<bf_picture::bold::Status> {
        self.bold_statuses(p, t)
    }

    fn bold_hit_size(
        &self,
        _p: &PictureCtx,
        e: &Event,
        by_damage: bf_picture::bold::HitSize,
    ) -> Option<bf_picture::bold::HitSize> {
        self.bold_hit(e, by_damage)
    }

    fn bold_banner(&self, p: &PictureCtx, name: &str, u: f64) -> Option<bf_picture::bold::BannerPlay> {
        self.bold_banner_play(p, name, u)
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
            "wood" => (0.16, 0.05, [40.0, 30.0, 36.0]),
            "key" => (0.08, 0.04, KEY),
            _ => (0.12, 0.03, [210.0, 180.0, 120.0]),
        };
        let _ = p;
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

impl EnglishHornLook {
    /// Where the joke's mark is at `t` (it follows the enemy, then holds).
    fn rows_mark(&self, p: &PictureCtx, t: f64) -> Option<[f64; 2]> {
        self.live(p, t)
            .iter()
            .find(|r| r.kind == 4 && r.v[0] >= 2.0)
            .map(|r| [r.v[1], r.v[2]])
    }
}

/// A painter item of the look.
enum Item {
    /// The swan: where, its heading, how far into its strike.
    Swan([f64; 2], f64, f64),
}

/// The swan at `at` heading `head` (radians in the ring frame): a white body and tail on the water, an S-curved neck
/// and its head with an orange beak; `strike` lunges the neck forward and down.
fn draw_swan(fr: &mut Frame, cam: &Cam, at: [f64; 2], head: f64, strike: f64, t: f64) {
    use bf_picture::bold::{blob, thick_line};
    let d = [dmath::cos(head), dmath::sin(head)];
    let bob = 0.015 * dmath::sin(t * 5.0);
    let lunge = dmath::sin(dmath::PI * strike.clamp(0.0, 1.0));
    let pt = |fwd: f64, y: f64| to_world(at[0] + d[0] * fwd, at[1] + d[1] * fwd, y + bob);
    // the body: a tail, the back, the breast
    blob(fr, cam, pt(-0.2, BODY_Y + 0.02), 0.08, SWAN);
    blob(fr, cam, pt(-0.06, BODY_Y), 0.15, SWAN);
    blob(fr, cam, pt(0.08, BODY_Y), 0.13, SWAN);
    // the neck curves up from the breast; striking it reaches forward and down
    let reach = 0.12 + 0.3 * lunge;
    let top = HEAD_Y - 0.2 * lunge;
    let neck = [
        pt(0.12, BODY_Y + 0.06),
        pt(0.15 - 0.04 * (1.0 - lunge), BODY_Y + 0.18),
        pt(0.1 + reach * 0.6, top - 0.06),
        pt(0.1 + reach, top),
    ];
    thick_line(fr, cam, &neck, SWAN, 4);
    blob(fr, cam, pt(0.1 + reach, top), 0.06, SWAN);
    blob(fr, cam, pt(0.17 + reach, top - 0.02), 0.03, BEAK);
}

/// The giant pear bell (`y` over the mark, squashed by `squash` as it lands): a pear of black wood with a mauve rim,
/// ALTO OBOE written on it.
#[allow(clippy::too_many_arguments)]
fn draw_bell(img: &mut Pic, cam: &Cam, mark: [f64; 2], y: f64, squash: f64, col: V3, a: f64, landed: bool) {
    let s = bf_picture::bold::at(cam, mark[0], mark[1], y + R * 1.2);
    let floor = bf_picture::bold::at(cam, mark[0], mark[1], 0.0);
    let depth = cam.depth(&[to_world(mark[0], mark[1], y)])[0].max(1e-6);
    let rp = (R * 1.5 * cam.f / depth).max(10.0);
    // its shadow grows on the floor as it falls
    let near_floor = (1.0 - y / DROP_Y).clamp(0.0, 1.0);
    px::disc(
        img,
        floor,
        rp * (0.5 + 0.6 * near_floor),
        [0.0, 0.0, 0.0],
        0.35 * near_floor * a,
    );
    if y > DROP_Y * 0.98 {
        return;
    }
    let (w, h) = (rp * squash, rp / squash);
    // the bulb, the narrower rim under it, the neck over it
    let bulb = (s.0, s.1 + h * 0.15);
    px::ink_disc(img, bulb, w, [34.0, 26.0, 32.0], a);
    px::disc(
        img,
        (bulb.0 - w * 0.35, bulb.1 - h * 0.35),
        w * 0.25,
        [90.0, 76.0, 86.0],
        0.6 * a,
    );
    px::ink_line(
        img,
        (s.0 - w * 0.55, bulb.1 + h * 0.85),
        (s.0 + w * 0.55, bulb.1 + h * 0.85),
        4.0,
        KEY,
        a,
    );
    px::ink_line(
        img,
        (s.0, bulb.1 - h * 0.9),
        (s.0, bulb.1 - h * 1.6),
        w * 0.35,
        [34.0, 26.0, 32.0],
        a,
    );
    px::ink_line(
        img,
        (s.0 - w * 0.2, bulb.1 - h * 0.95),
        (s.0 + w * 0.2, bulb.1 - h * 0.95),
        3.0,
        KEY,
        a,
    );
    let ink = if landed {
        bf_picture::bold::WHITE
    } else {
        col.map(|c| c * 0.4 + 150.0)
    };
    words(img, "ALTO", 2, (bulb.0, bulb.1 - h * 0.18), ink, a, 0.0);
    words(img, "OBOE", 2, (bulb.0, bulb.1 + h * 0.22), ink, a, 0.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recorded_row_reads() {
        let mut v = vec![Value::Int(1), Value::Int(2)];
        v.extend((0..8).map(|j| Value::Float(f64::from(j))));
        let r = Row::of(&Value::List(v)).expect("a row");
        assert_eq!((r.owner, r.kind), (1, 2));
        assert_eq!(r.v, [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]);
        assert!(Row::of(&Value::Int(3)).is_none());
    }

    #[test]
    fn the_water_runs_out_along_its_curve() {
        let mut v = vec![Value::Int(0), Value::Int(1), Value::Float(0.5)];
        v.extend([0.0, 0.0, 1.0, 1.0, 2.0, 0.0, 0.0].map(Value::Float));
        let r = Row::of(&Value::List(v)).expect("a row");
        let pts = water_pts(&r);
        assert_eq!(pts.len(), 17);
        assert_eq!(pts[0], [0.0, 0.0]);
        // half run out: it ends at the curve's middle
        assert_eq!(pts[16], curve([0.0, 0.0], [1.0, 1.0], [2.0, 0.0], 0.5));
        let (d, along) = near(&pts, pts[16][0], pts[16][1] + 0.2);
        assert!(d <= 0.2 + 1e-9 && along > 0.5);
        let q = home_of([0.0, 0.0], [1.0, 0.0]);
        assert!((dmath::hypot(q[0], q[1]) - HOME * dmath::hypot(1.0, 0.3)).abs() < 1e-9);
        let edge = home_of([2.9, 2.9], [0.0, 2.9]);
        assert!(edge[0] <= 2.85 && edge[1] <= 2.85);
    }
}
