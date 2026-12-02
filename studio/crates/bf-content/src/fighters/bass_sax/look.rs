//! BASS SAX's look (a Studio fighter: no kit look to match). The ball is its model (a navy bass saxophone built
//! from web photos). Its moves are drawn from the recorded `BUMPERS` rows: the key pads lie flat on the floor as
//! pop bumpers (a brass rim round a pale leather pad) and flash when they pop the enemy; a tossed pad hops out in an
//! arc; FLIPPERS are two brass key levers with pearl tips hinged on the ropes; MULTIBALL's pearls are small white
//! balls; under TILT three rows of chevrons run downhill and the floor's uphill side darkens. It breaks into pads,
//! pearls and springs.

use bf_core::dmath;
use bf_core::event::{Event, Value};
use bf_core::py::{py_max, py_min};
use bf_core::roster::FighterCfg;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::fx::Emit;
use bf_picture::img::Img;
use bf_picture::look::{FrameCtx, Fx, Look, Spark};
use bf_picture::np;
use bf_picture::raster::Frame;
use bf_picture::ring::{self, PictureCtx};
use bf_picture::scene::{R_BALL as R, to_world};

use super::state;
use crate::fighters::shared::reeds::{self, Num};

/// The same moves with the bold effects.
#[path = "bold.rs"]
mod bold;

/// The brass of a pad's rim and of the levers.
const BRASS: V3 = [227.0, 192.0, 106.0];
/// A pad's pale leather.
const PAD: V3 = [236.0, 222.0, 190.0];
/// A pearl button.
const PEARL: V3 = [246.0, 244.0, 236.0];
/// A bright flash.
const HOT: V3 = [255.0, 241.0, 201.0];
/// The TILT lamp's red.
const RED: V3 = [252.0, 40.0, 40.0];
/// How long a popped pad stays lit.
const LIT_S: f64 = 0.18;
/// How high a tossed pad hops, in ball radii.
const HOP: f64 = 1.3;
/// The height the levers and the pearls are drawn at.
const LEVER_Y: f64 = R * 0.5;

/// A hit's kind (`e[7]`), or `""`.
fn how(e: &Event) -> &str {
    match (e.kind.as_str(), e.fields.get(5)) {
        ("hit", Some(Value::Str(s))) => s,
        _ => "",
    }
}

/// A hit's sub-number (`e[8]`: for a bumper its chain number), or 0.
fn sub(e: &Event) -> i64 {
    match (e.kind.as_str(), e.fields.get(6)) {
        ("hit", Some(Value::Int(n))) => *n,
        _ => 0,
    }
}

/// The event's fighter as a side.
fn owner(e: &Event) -> usize {
    e.who().filter(|&k| k < 2).unwrap_or(0)
}

/// One recorded row: `(owner, kind, a, b, x0, z0, x1, z1)`. Kind 0 is a pad on the floor (`a` its radius, `b` the
/// seconds since it last popped, `x0, z0` where, `x1` its id, `z1` 1 while it sleeps); 1 a pad in the air (`a` how
/// far through its flight, `b` its radius, `x0, z0` where it is, `x1, z1` where it lands); 2 a lever (`a` its
/// angle, `b` its length, `x0, z0` its hinge, `x1` its rest angle, `z1` the share of the move left); 3 a pearl (`a`
/// its radius, `b` its speed over its first speed, `x0, z0` where, `x1, z1` its velocity); 4 a TILT (`a` 0 while it
/// winds up and 1 while the floor is tipped, `b` how far through that, `x0, z0` downhill, `x1, z1` the owner).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    owner: usize,
    kind: i64,
    a: f64,
    b: f64,
    x0: f64,
    z0: f64,
    x1: f64,
    z1: f64,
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
            b: f(3)?,
            x0: f(4)?,
            z0: f(5)?,
            x1: f(6)?,
            z1: f(7)?,
        })
    }

    /// A lever's tip.
    fn tip(&self) -> (f64, f64) {
        (
            self.x0 + self.b * dmath::cos(self.a),
            self.z0 + self.b * dmath::sin(self.a),
        )
    }
}

/// How high a tossed pad is, `s` (0 to 1) through its flight.
fn hop(s: f64) -> f64 {
    R * HOP * dmath::sin(dmath::PI * s.clamp(0.0, 1.0))
}

/// Ring-frame points to the screen.
fn wp(cam: &Cam, pts: &[V3]) -> Vec<(f64, f64)> {
    let world: Vec<V3> = pts.iter().map(|q| to_world(q[0], q[1], q[2])).collect();
    cam.wp(&world)
}

/// A circle of radius `r` round `(x, z)` lying flat at height `y`, as screen points.
fn flat_circle(cam: &Cam, x: f64, z: f64, y: f64, r: f64) -> Vec<(f64, f64)> {
    let q: Vec<V3> = (0..16)
        .map(|j| {
            let a = f64::from(j) * dmath::TAU / 16.0;
            [x + r * dmath::cos(a), z + r * dmath::sin(a), y]
        })
        .collect();
    wp(cam, &q)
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
            if dd <= 0.35 {
                for (v, c) in px.iter_mut().zip(col) {
                    *v = (c * 1.25).min(255.0) as f32;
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

/// The radius in pixels of something `r` world units across at the ring point `(x, z)`, height `y`.
fn px_r(cam: &Cam, x: f64, z: f64, y: f64, r: f64) -> f64 {
    r * cam.f / py_max(1e-6, cam.depth(&[to_world(x, z, y)])[0])
}

/// One pad lying at height `y`: the brass rim, the leather (lit while it pops, dull while it sleeps).
#[allow(clippy::too_many_arguments)]
fn draw_pad(img: &mut Img<f32>, cam: &Cam, x: f64, z: f64, y: f64, r: f64, lit: f64, asleep: bool) {
    let rim = flat_circle(cam, x, z, y, r);
    let mk = reeds::mask(std::slice::from_ref(&rim), &[], 1);
    reeds::blend(img, &mk, BRASS, Num::Py(0.95));
    let top = flat_circle(cam, x, z, y, r * 0.72);
    let mk = reeds::mask(std::slice::from_ref(&top), &[], 1);
    let col = if lit > 0.0 {
        HOT
    } else if asleep {
        PAD.map(|c| c * 0.6)
    } else {
        PAD
    };
    reeds::blend(img, &mk, col, Num::Py(1.0));
    let mut edge = rim;
    edge.push(edge[0]);
    let mk = reeds::mask(&[], std::slice::from_ref(&edge), 1);
    reeds::blend(img, &mk, [40.0, 30.0, 20.0], Num::Py(0.8));
}

/// BASS SAX's look.
#[derive(Default)]
pub struct BassSaxLook {
    k: usize,
    /// Its TILTs.
    tilts: Vec<state::Tilt>,
    /// `(t, chain number, x, z)` of its pops.
    pops: Vec<(f64, i64, f64, f64)>,
    /// What the bold look works out from the recording (empty without the bold effects).
    bold: bold::Bold,
}

impl std::fmt::Debug for BassSaxLook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BassSaxLook")
            .field("k", &self.k)
            .field("pops", &self.pops.len())
            .field("tilts", &self.tilts.len())
            .finish()
    }
}

impl BassSaxLook {
    /// Its rows showing at `t`, from the recorded `BUMPERS`.
    fn live(&self, p: &PictureCtx, t: f64) -> Vec<Row> {
        if !(p.show.grid.t_fight <= t && t < p.t_hs) || !p.run.has("BUMPERS") {
            return Vec::new();
        }
        let i = p.sim_i(py_min(t, p.t_ko));
        match p.run.nested("BUMPERS", i) {
            Some(Value::List(rows)) => rows.iter().filter_map(Row::of).filter(|r| r.owner == self.k).collect(),
            _ => Vec::new(),
        }
    }
}

impl Look for BassSaxLook {
    /// Its own panel on the VS card ([`crate::fighters::shared::panels::bass_sax`]).
    fn title_pattern(&self, base: &mut bf_picture::img::RgbF) {
        crate::fighters::shared::panels::bass_sax(base);
    }

    fn shards(&self) -> Vec<String> {
        [("pad", 5), ("pearl", 3), ("spring", 3)]
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    fn spark_big(&self) -> &[&str] {
        &["tilt", "flipper"]
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn cfg_summary(&self) -> Option<String> {
        Some(String::new())
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, cfg: &FighterCfg) {
        self.k = k;
        let ev = &p.rec.events;
        self.tilts = state::tilts(ev, k, p.t_ko);
        self.pops = state::pops(ev, k);
        if p.bold {
            self.bold = Self::bold_setup(p, k, cfg);
        }
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        match (e.kind.as_str(), how(e)) {
            ("hit", "tilt") => Some(1.2),
            ("hit", "flipper") => Some(0.4),
            ("hit", "bumper") => Some(0.12 + 0.06 * (sub(e).clamp(1, 6) as f64)),
            ("hit", "pearl") => Some(0.1),
            _ => None,
        }
    }

    fn spark(&self, p: &PictureCtx, e: &Event) -> Spark {
        let col = p.col[owner(e)];
        match how(e) {
            "tilt" => (HOT, 14, 2.8, 0.3),
            "flipper" => (BRASS.map(|c| c * 0.6 + 100.0), 7, 2.0, 0.18),
            "pearl" => (PEARL, 3, 1.4, 0.1),
            _ => (col.map(|c| c * 0.5 + 120.0), 4, 1.6, 0.14),
        }
    }

    fn hit_glow(&self, _p: &PictureCtx, e: &Event) -> Option<(f64, f64)> {
        match how(e) {
            "bumper" => Some((4.0, 0.12)),
            "flipper" => Some((6.0, 0.18)),
            "tilt" => Some((12.0, 0.3)),
            _ => None,
        }
    }

    fn fx_setup(&self, p: &PictureCtx, fx: &mut Fx) {
        let col = p.col[self.k];
        // a landed slam: a flash and a burst where the enemy met the ropes
        for w in self.tilts.iter().filter(|w| w.landed && w.t_end <= p.t_ko) {
            let pos = to_world(w.at[0], w.at[1], R);
            fx.fl.add(w.t_end, pos, HOT, 3.0, 1.0, 0.01, 0.4, 0.0);
            fx.bu.add(w.t_end, pos, BRASS, 1.8, None, true);
            let sparks = Emit {
                n: Some(20),
                spread: Some(180.0),
                col: Some(vec![HOT, BRASS, col]),
                ..Emit::default()
            };
            fx.pa.emit(w.t_end, pos, "sparks", &sparks);
        }
    }

    fn fx_event(&self, p: &PictureCtx, fx: &mut Fx, e: &Event) {
        // a pop: a small burst on the pad
        if e.kind == "bumper_pop" && owner(e) == self.k {
            fx.bu.add(
                e.t,
                to_world(e.f(5), e.f(6), R * 0.3),
                p.col[self.k].map(|c| c * 0.4 + 140.0),
                0.45,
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
            col: Some(vec![PAD, BRASS, p.col[self.k]]),
            ..Emit::default()
        };
        fx.pa.emit(p.t_ko, pos, "sparks", &sparks);
    }

    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &bf_picture::look::CanvasCtx<'_>) {
        if p.bold {
            self.bold_canvas(p, ic, c);
        }
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, bf_picture::look::Payload)> {
        if p.bold {
            return self.bold_items_free(p, f);
        }
        Vec::new()
    }

    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &bf_picture::look::Payload) {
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
        if p.bold {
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
        self.bold_hit(e, by_damage)
    }

    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, _fr: &mut Frame, arr: &mut Img<f32>, _d: &mut Img<f32>) {
        if p.bold || !f.in_fight {
            return;
        }
        let rows = self.live(p, f.t);
        // TILT first, so the pads lie over its marks: the uphill half of the picture darkens a little and three
        // rows of chevrons run downhill
        if let Some(r) = rows.iter().find(|r| r.kind == 4 && r.a > 0.5) {
            let (dx, dz) = (r.x0, r.z0);
            let run = (f.t * 2.5).fract();
            for off in [-1.2, 0.0, 1.2] {
                for j in 0..4 {
                    let s = -2.0 + 1.2 * (f64::from(j) + run);
                    let (cx, cz) = (dx * s - dz * off, dz * s + dx * off);
                    let wing = |sign: f64| (cx - dx * 0.3 - dz * 0.3 * sign, cz - dz * 0.3 + dx * 0.3 * sign);
                    line(arr, f.cam, &[wing(1.0), (cx, cz), wing(-1.0)], 0.02, 2, RED, 0.55);
                }
            }
        }
        for r in &rows {
            match r.kind {
                0 => draw_pad(arr, f.cam, r.x0, r.z0, 0.03, r.a, LIT_S - r.b, r.z1 > 0.5),
                1 => draw_pad(arr, f.cam, r.x0, r.z0, 0.03 + hop(r.a), r.b, 0.0, false),
                2 => {
                    let tip = r.tip();
                    line(
                        arr,
                        f.cam,
                        &[(r.x0, r.z0), tip],
                        LEVER_Y,
                        5,
                        BRASS.map(|c| c * 0.45),
                        1.0,
                    );
                    line(arr, f.cam, &[(r.x0, r.z0), tip], LEVER_Y, 3, BRASS, 1.0);
                    let hp = wp(f.cam, &[[r.x0, r.z0, LEVER_Y]])[0];
                    disc(arr, hp, py_max(2.0, px_r(f.cam, r.x0, r.z0, LEVER_Y, 0.07)), BRASS);
                    let tp = wp(f.cam, &[[tip.0, tip.1, LEVER_Y]])[0];
                    disc(arr, tp, py_max(2.5, px_r(f.cam, tip.0, tip.1, LEVER_Y, 0.12)), PEARL);
                }
                3 => {
                    let sp = wp(f.cam, &[[r.x0, r.z0, LEVER_Y]])[0];
                    disc(arr, sp, py_max(2.5, px_r(f.cam, r.x0, r.z0, LEVER_Y, r.a)), PEARL);
                }
                _ => {}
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
        // a pad is a squat brass-rimmed plate, a pearl a small pale square, a spring a thin steel strip
        let (ln, wd, col) = match kind {
            "pad" => (0.1, 0.09, PAD),
            "pearl" => (0.05, 0.05, PEARL),
            _ => (0.2, 0.012, [190.0, 196.0, 210.0]),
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
        let col = if kind == "pad" && dmath::sin(rot * 3.0) > 0.4 {
            p.col[self.k]
        } else {
            col
        };
        ring::layer_blend(arr, &[sp], col.map(|c| np::clip(c * shade_k, 0.0, 255.0)), 1.0, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recorded_row_reads() {
        let v = Value::List(vec![
            Value::Int(1),
            Value::Int(2),
            Value::Float(0.0),
            Value::Float(2.0),
            Value::Float(-1.0),
            Value::Float(0.25),
            Value::Float(0.75),
            Value::Float(1.0),
        ]);
        let r = Row::of(&v).expect("a row");
        assert_eq!((r.owner, r.kind), (1, 2));
        assert_eq!((r.a, r.b, r.x0, r.z0, r.x1, r.z1), (0.0, 2.0, -1.0, 0.25, 0.75, 1.0));
        // a lever at angle 0 points along x
        assert_eq!(r.tip(), (1.0, 0.25));
        assert!(Row::of(&Value::Int(3)).is_none());
        assert_eq!(hop(0.0), 0.0);
        assert!((hop(0.5) - R * HOP).abs() < 1e-12 && hop(2.0).abs() < 1e-9);
    }
}
