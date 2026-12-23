//! BASS OBOE's look: the model as its ball, and every hook handed to the parts ([`Part`]) in one fixed order. While its
//! instrument is out (as the clock's hands, a lever, a blowpipe or an axe) the ball shows a silver hub and twelve pale
//! gold hour ticks instead. It shatters into lengths of dark blue tube, silver keys and cogs.

use std::sync::Arc;

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::bold::HitSize;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::{Img, RgbF};
use bf_picture::lighting::Lights;
use bf_picture::look::{BallSprite, CanvasCtx, FrameCtx, Look, Payload, Phase};
use bf_picture::np;
use bf_picture::raster::Frame;
use bf_picture::ring::state::BallState;
use bf_picture::ring::{self, PictureCtx};
use bf_picture::scene::{AP, to_world};

use super::age::Age;
use super::cel::Plane;
use super::closing::Closing;
use super::grain::Grain;
use super::part::Part;
use super::returns::Returns;
use super::works::Works;

/// Its shatter parts: the blued body, a key's silver, a cog's brass.
const TUBE: V3 = [58.0, 82.0, 176.0];
const KEY: V3 = [208.0, 221.0, 247.0];
const COG: V3 = [214.0, 166.0, 72.0];
/// Its ball's rim and glass tint: the steel blue of a polished midnight-blue body (its own colour is too dark to read
/// on a dark floor).
const RIM: V3 = [44.0, 58.0, 160.0];
/// How much further its instrument leans in the fight than on the VS card, in degrees: its HP is written over the foot of
/// the ball, and leaned like this its bell lies beside the number.
const LEAN: f64 = -36.0;
/// Its name on the HUD.
const HUD: [f64; 3] = [120.0, 142.0, 240.0];

/// Dims everything drawn so far that is not the canvas (the arena behind the ring) to `room` of its brightness; the
/// canvas is dimmed by its own light.
fn dim_hall(cam: &Cam, arr: &mut Img<f32>, room: f64) {
    let (w, room) = (arr.w, room as f32);
    let corners = [[-AP, -AP], [AP, -AP], [AP, AP], [-AP, AP]].map(|q| {
        let q = super::kit::xz(q);
        super::kit::px(cam, q[0], q[1], 0.0).0
    });
    let plane = Plane::new(cam, 0.0);
    let on = |x: usize, y: usize| {
        let q = plane.hit(x as i64, y as i64);
        let q = super::kit::ring(q[0], q[1]);
        q[0].abs() <= AP && q[1].abs() <= AP
    };
    for (y, row) in arr.data.chunks_exact_mut(w * 3).enumerate() {
        // where the canvas is on this row: its edge is sought round where its corners say
        let sides = (0..4).filter_map(|i| {
            let (a, b, v) = (corners[i], corners[(i + 1) % 4], y as f64);
            ((a.1 <= v) != (b.1 <= v)).then(|| a.0 + (v - a.1) * (b.0 - a.0) / (b.1 - a.1))
        });
        let (from, to) = sides.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
        let (mut a, mut b) = (w, w);
        if from <= to {
            let near = |x: f64| (x.clamp(0.0, w as f64)) as usize;
            (a, b) = (near(from - 3.0), near(to + 3.0));
            while a < b && !on(a, y) {
                a += 1;
            }
            while b > a && !on(b - 1, y) {
                b -= 1;
            }
        }
        row[..a * 3].iter_mut().for_each(|v| *v *= room);
        row[b * 3..].iter_mut().for_each(|v| *v *= room);
    }
}

/// Dims all the lights to a room `room` bright, half as much.
fn dim_lights(l: &mut Lights, room: f64) {
    let k = 0.5 + 0.5 * room;
    let dim = |c: V3| c.map(|c| c * k);
    l.amb = dim(l.amb);
    l.sky = dim(l.sky);
    for q in &mut l.keys {
        q.2 = dim(q.2);
    }
    for q in &mut l.fills {
        q.1 = dim(q.1);
    }
    for q in &mut l.points {
        q.1 = dim(q.1);
    }
}

/// One thing of a part's in the painter pass.
struct Item {
    part: usize,
    which: u32,
}

/// BASS OBOE's look.
#[derive(Clone, Debug, Default)]
pub struct BassOboeLook {
    /// Its side.
    k: usize,
    age: Age,
    closing: Closing,
    works: Works,
    returns: Returns,
    grain: Grain,
}

impl BassOboeLook {
    /// The parts, in the order their hooks are called.
    fn parts(&self) -> [&dyn Part; 5] {
        [&self.age, &self.closing, &self.works, &self.returns, &self.grain]
    }

    /// The parts that are drawn in a frame, each with its number: all of them in the fight, after it the ones that last.
    fn drawn(&self, p: &PictureCtx, t: f64, in_fight: bool) -> impl Iterator<Item = (usize, &dyn Part)> {
        let after = t >= p.t_ko;
        self.parts()
            .into_iter()
            .enumerate()
            .filter(move |(_, q)| in_fight || (after && q.lasts(t)))
    }

    /// The enemy's glass and rim at `t`, from what they are without us.
    fn on_enemy(&self, t: f64, glass: V3, rim: V3) -> (V3, V3) {
        self.parts().iter().fold((glass, rim), |(g, r), q| q.glass(t, g, r))
    }

    /// How dark the room is at `t`: 1 as it is, 0 black.
    fn room(&self, t: f64) -> f64 {
        self.parts().iter().map(|q| q.room(t)).fold(1.0, f64::min)
    }

    /// Whether ball `kk` (its state `st`) is drawn over the front ropes at `t`.
    fn late(&self, kk: usize, st: &BallState, t: f64) -> bool {
        self.parts().iter().any(|q| q.late(kk == self.k, st.p, t))
    }

    /// The things of all parts among the balls.
    fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut out: Vec<(f64, Payload)> = Vec::new();
        for (part, q) in self.drawn(p, f.t, f.in_fight) {
            for (depth, which) in q.items(p, f) {
                out.push((depth, Box::new(Item { part, which })));
            }
        }
        out
    }

    /// Whether its instrument is out of the ball at `t`.
    fn out(&self, t: f64) -> bool {
        self.parts().iter().any(|q| q.out(t))
    }
}

impl Look for BassOboeLook {
    /// Its own panel on the VS card ([`crate::fighters::shared::panels::bass_oboe`]).
    fn title_pattern(&self, base: &mut RgbF) {
        crate::fighters::shared::panels::bass_oboe(base);
    }

    fn hud_colour(&self) -> Option<[f64; 3]> {
        Some(HUD)
    }

    /// Nor over the crowd: BASS OBOE WINS!
    fn wins_colour(&self) -> Option<[f64; 3]> {
        Some(HUD)
    }

    /// A long, slim instrument: its model fills the ball.
    fn sprite_k(&self) -> f64 {
        0.96
    }

    fn shards(&self) -> Vec<String> {
        [("tube", 6), ("key", 5), ("cog", 4)]
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        self.k = k;
        self.closing.read(p, k);
        self.works.read(p, k);
        self.returns.read(p, k);
        self.grain.read(p, k);
        // the enemy's age last: its beard follows what the others do to the enemy
        self.age.read(p, k);
        self.age
            .follow(p, &[&self.closing, &self.works, &self.returns, &self.grain]);
        let dust = self.age.dust();
        self.works.dusted(dust);
        self.returns.dusted(dust);
        self.grain.dusted(dust);
    }

    fn ball(&self, _p: &PictureCtx, kk: usize, _st: &BallState, t: f64, glass: V3, roll: f64) -> (V3, f64) {
        if kk == self.k {
            return (glass, roll + LEAN);
        }
        let (glass, _) = self.on_enemy(t, glass, glass);
        (glass, roll)
    }

    fn ball_tint(&self, _p: &PictureCtx, kk: usize, _st: &BallState, t: f64, col: V3) -> V3 {
        if kk == self.k {
            return RIM;
        }
        self.on_enemy(t, col, col).1
    }

    #[allow(clippy::too_many_arguments)]
    fn ball_after_sprite(
        &self,
        _p: &PictureCtx,
        kk: usize,
        _st: &BallState,
        t: f64,
        arr: &mut Img<f32>,
        s: (f64, f64),
        rp: f64,
    ) {
        if kk != self.k {
            for q in self.parts() {
                q.on_glass(t, arr, s, rp);
            }
        }
    }

    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if phase == Phase::Tail {
            for q in self.parts() {
                if kk == self.k {
                    q.own_end(p, st, t);
                } else {
                    q.foe_end(p, st, t);
                }
            }
        }
        if phase != Phase::Fight {
            return;
        }
        for q in self.parts() {
            let pose = if kk == self.k { q.own(t) } else { q.foe(t) };
            if let Some(pose) = pose {
                st.lift = st.lift.max(pose.lift);
                if pose.sx != 1.0 || pose.sy != 1.0 {
                    st.sx = Some(pose.sx);
                    st.sy = Some(pose.sy);
                }
                st.air_bias = st.air_bias.max(pose.bias);
                if pose.hidden {
                    st.vis = false;
                }
            }
            if kk != self.k {
                q.foe_state(p, st, t);
            }
        }
    }

    /// The enemy's end is part of its age: it dies at a hundred.
    fn takes_ko(&self) -> bool {
        self.parts().iter().any(|q| q.takes_ko())
    }

    fn squeezes_sprite(&self, _p: &PictureCtx, kk: usize, _st: &BallState, t: f64) -> bool {
        kk != self.k && self.parts().iter().any(|q| q.squeezes_foe(t))
    }

    fn bold_hit_size(&self, _p: &PictureCtx, e: &Event, by_damage: HitSize) -> Option<HitSize> {
        self.parts().iter().all(|q| q.pops(e)).then_some(by_damage)
    }

    fn hides_hp(&self, _p: &PictureCtx, kk: usize, t: f64) -> bool {
        kk != self.k && self.parts().iter().any(|q| q.hides_foe_hp(t))
    }

    /// While its instrument is out, the ball is empty.
    fn ball_sprite<'a>(
        &'a self,
        p: &'a PictureCtx,
        kk: usize,
        st: &BallState,
        t: f64,
        rp: f64,
        _yaw: f64,
    ) -> Option<BallSprite<'a>> {
        // (it keeps hold of THE WORKS' lever through the freeze after a K.O.)
        let out = if t < p.t_ko { self.out(t) } else { self.works.out(t) };
        if kk != self.k || st.shattered || !out {
            return None;
        }
        let r = np::clip((rp * self.sprite_k()).round(), 12.0, 30.0) as usize;
        Some(BallSprite {
            sprite: Arc::new(Img::new(2 * r + 7, 2 * r + 7, 4)),
            tint: None,
        })
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        self.parts().iter().find_map(|q| q.shake(e))
    }

    fn shake_more(&self, _p: &PictureCtx, e: &Event) -> Vec<(f64, f64)> {
        if e.who() != Some(self.k) {
            return Vec::new();
        }
        self.parts().iter().flat_map(|q| q.shake_more(e)).collect()
    }

    fn rope(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        self.parts().iter().find_map(|q| q.rope(e))
    }

    /// A dimmed room dims the balls and the ropes too, half as much, so they still read. What burns lights them.
    fn light(&self, p: &PictureCtx, l: &mut Lights, t: f64) {
        if t < p.show.grid.t_fight {
            return;
        }
        let room = self.room(t);
        if room < 1.0 {
            dim_lights(l, room);
        }
        for (at, light, far) in self.parts().iter().flat_map(|q| q.lamps(t)) {
            let r = super::kit::ring(at[0], at[1]);
            l.point(to_world(r[0], r[1], at[2]), light, far);
        }
    }

    fn canvas_albedo(&self, p: &PictureCtx, alb: &mut [V3], c: &CanvasCtx<'_>) {
        if c.in_fight {
            for q in self.parts() {
                q.albedo(p, alb, c);
            }
        }
    }

    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if c.in_fight {
            let room = self.room(c.t);
            if room < 1.0 {
                ic.iter_mut().for_each(|q| *q = q.map(|c| c * room));
            }
            for q in self.parts() {
                q.light(p, ic, c);
            }
        }
    }

    fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        for (_, q) in self.drawn(p, c.t, c.in_fight) {
            q.paint(p, col, ic, c);
        }
    }

    fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        if f.in_fight {
            let room = self.room(f.t);
            if room < 1.0 {
                dim_hall(f.cam, arr, room);
            }
        }
        for (_, q) in self.drawn(p, f.t, f.in_fight) {
            q.floor(p, f, arr);
        }
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let st = &f.fs[self.k];
        if st.vis && st.scale >= 0.05 && self.late(self.k, st, f.t) {
            return Vec::new();
        }
        self.items(p, f)
    }

    /// While its own ball is drawn over the front ropes, so is all that is drawn among the balls.
    fn items_ball(&self, p: &PictureCtx, f: &FrameCtx<'_>, st: &BallState) -> Vec<(f64, Payload)> {
        if self.late(self.k, st, f.t) {
            self.items(p, f)
        } else {
            Vec::new()
        }
    }

    fn ball_late(&self, _p: &PictureCtx, kk: usize, f: &FrameCtx<'_>, st: &BallState) -> bool {
        self.late(kk, st, f.t)
    }

    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        if let Some(it) = payload.downcast_ref::<Item>() {
            self.parts()[it.part].draw(p, f, fr, it.which);
        }
    }

    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        for (_, q) in self.drawn(p, f.t, f.in_fight) {
            q.over(p, f, fr, arr, depth);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_shard(
        &self,
        _p: &PictureCtx,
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
            "tube" => (0.17, 0.04, TUBE),
            "key" => (0.05, 0.05, KEY),
            _ => (0.08, 0.08, COG),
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
