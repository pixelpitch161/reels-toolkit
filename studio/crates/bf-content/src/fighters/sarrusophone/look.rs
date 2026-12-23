//! SARRUSOPHONE's look: the T. rex round its ball. What it does is worked out once, in `track.rs`, from the fight's
//! events; a frame looks up its moment, plants the feet on the floor the camera shows, locks the teeth onto the enemy
//! when they are in it, and draws the skeleton (`rig.rs`) in parts sorted among the balls: what is behind the glass,
//! the tail, what is in front, the skull.

use std::sync::Arc;

use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::W;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Look, Payload, Phase};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};

use super::amber::{self, Block};
use super::canvas::Canvas;
use super::hatch::{self, Hatch};
use super::meteor::{self, Rock};
use super::props::{Prop, Props};
use super::rig::{self, Built, P3, Part, Stand, floor_z};
use super::track::{D, Sample, Track};

/// The fighter.
const NAME: &str = "SARRUSOPHONE";
/// A ball's radius in pixels when the rig is drawn at its own size.
pub(super) const RP: f64 = 21.6;

/// A part of the T. rex as a painter item.
struct RigItem {
    built: Arc<Built>,
    c: (f64, f64),
    part: Part,
    behind: Option<bool>,
    dz: f64,
}

/// Everything worked out once from the fight: its performance and its specials' scenes.
#[derive(Clone, Debug, Default)]
struct Show {
    track: Track,
    props: Props,
    eggs: Vec<Hatch>,
    blocks: Vec<Block>,
    rocks: Vec<Rock>,
    beat: f64,
}

/// The T. rex as this frame draws it: kept from one hook to the next.
struct Now {
    built: Arc<Built>,
    c: (f64, f64),
    /// Its parts, with their depths.
    parts: Vec<(f64, Part, Option<bool>)>,
    /// The middle of its mouth on the screen, if it has its skull on.
    mouth: Option<(f64, f64)>,
}

/// SARRUSOPHONE's look.
#[derive(Clone, Debug, Default)]
pub struct SarrusophoneLook {
    /// Its side.
    pub(super) k: usize,
    /// The show; none on another fighter's ball.
    show: Option<Arc<Show>>,
}

/// Where a point of the ring is on the screen, in pixels.
fn screen(cam: &Cam, q: [f64; 2], h: f64) -> (f64, f64) {
    cam.wp(&[to_world(q[0], q[1], h)])[0]
}

impl SarrusophoneLook {
    fn now(&self, t: f64) -> Option<&Sample> {
        self.show.as_ref()?.track.at(t)
    }

    /// The T. rex of this frame, built the first time it is asked for.
    fn rex<'a>(&self, f: &'a FrameCtx<'_>) -> Option<&'a Now> {
        self.show.as_ref()?;
        f.memo[self.k]
            .get_or_init(|| Box::new(self.make(f)))
            .downcast_ref::<Option<Now>>()?
            .as_ref()
    }

    fn make(&self, f: &FrameCtx<'_>) -> Option<Now> {
        let st = &f.fs[self.k];
        if st.shattered {
            return None;
        }
        let (built, c) = self.build(f, st)?;
        let dz = f.cam.depth(&[to_world(st.p[0], st.p[1], R)])[0] - st.air_bias;
        let foe = &f.fs[1 - self.k];
        let theirs = f
            .cam
            .depth(&[to_world(foe.p[0], foe.p[1], foe.paint_h.unwrap_or(R + foe.lift))])[0]
            - foe.air_bias;
        let m = self.now(f.t);
        let biting = m.is_some_and(|m| m.bite > 0.0);
        // the tail's own place, far or near
        let tail = built.tail.iter().map(|v| v[1]).sum::<f64>() / built.tail.len().max(1) as f64;
        let head = if biting {
            (dz - 0.03).min(theirs - 0.03)
        } else {
            dz - 0.03
        };
        let parts = vec![
            (dz + 0.02, Part::Body, Some(true)),
            (
                dz + (tail * 0.8).clamp(-0.9, 0.9) + if tail >= 0.0 { 0.03 } else { -0.02 },
                Part::Tail,
                None,
            ),
            (dz - 0.01, Part::Body, Some(false)),
            (head, Part::Head, None),
        ];
        let mouth = m.is_some_and(|m| m.head).then(|| {
            let (q, _) = built.on_screen(built.mouth);
            (c.0 + q.0, c.1 + q.1)
        });
        Some(Now {
            built: Arc::new(built),
            c,
            parts,
            mouth,
        })
    }

    /// The T. rex built for this frame, and where its ball's middle is.
    fn build(&self, f: &FrameCtx<'_>, st: &BallState) -> Option<(Built, (f64, f64))> {
        let m = self.now(f.t)?;
        let cam = f.cam;
        let w = to_world(st.p[0], st.p[1], R + st.lift);
        let c = cam.wp(&[w])[0];
        let s = R * cam.f / cam.depth(&[w])[0] * st.scale / RP;
        // how much higher something else holds it than it stands
        let hung = st.lift - m.lift.max(0.0);
        let mut stand = Stand::new();
        stand.pose = m.pose;
        stand.yaw = m.yaw;
        stand.skull_yaw = m.skull;
        stand.tail_yaw = m.tail;
        stand.bones = m.bones;
        stand.head = m.head;
        stand.skin = m.skin;
        stand.fire = m.fire;
        stand.rock = m.rock;
        stand.flash = m.flash;
        stand.glare = m.glare;
        // a point of the ring in the rig's space, from the ball's middle
        let place = |q: [f64; 2], h: f64| -> P3 {
            let e = screen(cam, q, h);
            let v = [q[0] - st.p[0], q[1] - st.p[1]];
            let y = -(v[0] * D[0] + v[1] * D[1]);
            [(e.0 - c.0) / (rig::P * s), y, floor_z(y, (e.1 - c.1) / s)]
        };
        for (j, &(q, h)) in m.feet.iter().enumerate() {
            stand.feet[j] = if hung.abs() > 0.12 {
                // off its feet: they run on in the air
                let a = f.t * 24.0 + if j == 0 { 0.0 } else { std::f64::consts::PI };
                let x = -0.35 + 0.35 * bf_core::dmath::cos(a);
                let v = rig::yawed([x, if j == 0 { 0.16 } else { -0.16 }, 0.0], m.yaw);
                [v[0], v[1], -0.86 + 0.18 * bf_core::dmath::sin(a)]
            } else {
                place(q, h)
            };
        }
        let mut b = Built::new(&stand, s);
        let foe = &f.fs[1 - self.k];
        if m.bite > 0.0 && m.head && foe.vis && !foe.shattered {
            // the middle of its mouth goes to the near side of the enemy's ball
            let e = place(foe.p, R + foe.lift);
            let v = rig::sub(e, b.neck);
            let far = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
            let rim = rig::add(e, rig::mul(v, -0.50 / far));
            let to = rig::sub(rim, rig::sub(b.mouth, b.neck));
            let pull = rig::sub(to, b.neck);
            let l = (pull[0] * pull[0] + pull[1] * pull[1] + pull[2] * pull[2]).sqrt();
            if l < 1.3 {
                stand.reach = Some((to, m.bite));
                b = Built::new(&stand, s);
            }
        }
        Some((b, c))
    }
}

impl Look for SarrusophoneLook {
    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        self.k = k;
        // (EUPHONIUM copies a look for its own ball: no skeleton round that)
        self.show = (p.cfg[k].name == NAME).then(|| {
            Arc::new(Show {
                track: Track::new(p, k),
                props: Props::read(p, k),
                eggs: hatch::read(p, k),
                blocks: amber::read(p, k),
                rocks: meteor::read(p, k),
                beat: p.show.grid.beat,
            })
        });
    }

    /// Its VS card's panel: a dinosaur trackway.
    fn title_pattern(&self, base: &mut bf_picture::img::RgbF) {
        crate::fighters::shared::panels::sarrusophone(base);
    }

    /// Bones, for its K.O.
    fn shards(&self) -> Vec<String> {
        [("bone", 9), ("rib", 4), ("skull", 1), ("tooth", 6)]
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    fn state(&self, _p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, _phase: Phase, _gl: f64) {
        if kk != self.k {
            if let Some(show) = &self.show
                && let Some(w) = show.eggs.iter().find_map(|e| e.stretch(t))
            {
                // between two sets of teeth
                st.sx = Some(1.0 + w);
                st.sy = Some(1.0 - 0.6 * w);
            }
            return;
        }
        if let Some(m) = self.now(t) {
            st.lift = st.lift.max(m.lift.max(0.0));
            st.paint_h = Some(R);
        }
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "sx_stomp" => Some(0.35),
            "sx_chomp" if e.i(3) != 0 => Some(0.9),
            "sx_swat" if e.i(3) != 0 => Some(1.0),
            "sx_twang" => Some(0.8),
            "sx_pop" => Some(1.4),
            "sx_amber" => Some(0.8),
            "sx_whack" => Some(1.6),
            "sx_rebound" | "sx_scoop" => Some(1.0),
            "sx_burst" => Some(1.8),
            "sx_catch" => Some(3.0),
            "sx_crunch" => Some(1.8),
            "sx_thump" => Some(1.0),
            "sx_roar" => Some(2.6),
            _ => None,
        }
    }

    fn canvas(&self, _p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let Some(show) = &self.show else { return };
        let (me, foe) = (c.fs[self.k].p, c.fs[1 - self.k].p);
        for b in &show.blocks {
            b.light(ic, c, foe);
        }
        for r in &show.rocks {
            r.light(ic, c, me);
        }
    }

    fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let Some(show) = &self.show else { return };
        if f.t >= p.show.grid.t_glide {
            return;
        }
        let (me, foe) = (f.fs[self.k].p, f.fs[1 - self.k].p);
        for r in &show.rocks {
            r.floor(f.cam, f.t, me, arr);
        }
        show.props.floor(f.cam, &show.track, f.t, arr);
        for b in &show.blocks {
            b.floor(f.cam, f.t, foe, p.t_hs, arr);
        }
        for e in &show.eggs {
            e.floor(f.cam, f.t, p.t_hs, me, foe, arr);
        }
    }

    fn items_ball(&self, _p: &PictureCtx, f: &FrameCtx<'_>, _st: &BallState) -> Vec<(f64, Payload)> {
        let Some(now) = self.rex(f) else {
            return Vec::new();
        };
        now.parts
            .iter()
            .map(|&(dz, part, behind)| {
                let it = RigItem {
                    built: Arc::clone(&now.built),
                    c: now.c,
                    part,
                    behind,
                    dz,
                };
                (dz, Box::new(it) as Payload)
            })
            .collect()
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let Some(show) = &self.show else {
            return Vec::new();
        };
        if f.t < p.show.grid.t_fight || f.t >= p.show.grid.t_glide {
            return Vec::new();
        }
        let mouth = self.rex(f).and_then(|n| n.mouth);
        let mut out: Vec<Prop> = show.props.items(p, self.k, &show.track, f);
        for e in &show.eggs {
            out.extend(e.items(f, self.k, p.t_hs));
        }
        for b in &show.blocks {
            out.extend(b.items(f, self.k, show.beat, mouth));
        }
        for r in &show.rocks {
            out.extend(r.items(f, self.k, mouth));
        }
        out.into_iter().map(|q| (q.z, Box::new(q) as Payload)).collect()
    }

    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, _fr: &mut Frame, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        if let Some(show) = &self.show
            && f.t < p.t_hs
        {
            show.props.whoosh(&show.track, f, self.k, arr, depth);
        }
    }

    fn glows(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, drawn: &[DrawnBall]) {
        let Some(show) = &self.show else { return };
        if f.t >= p.show.grid.t_glide {
            return;
        }
        let foe = f.fs[1 - self.k].p;
        for b in &show.blocks {
            if let Some((q, k)) = b.glow(f.t, foe) {
                let c = screen(f.cam, q, R);
                fr.glow(c.0, c.1, 58.0, [255.0, 170.0, 60.0], k);
            }
        }
        let mouth = self.rex(f).and_then(|n| n.mouth);
        if let Some(d) = drawn.iter().find(|d| d.k == self.k) {
            for r in &show.rocks {
                r.glows(f, fr, d.s, d.rp, mouth);
            }
        }
    }

    fn rope_give(&self, p: &PictureCtx, s: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
        if let Some(show) = &self.show {
            show.props.rope(p, s, y, t, u, disp);
        }
    }

    fn before_rings(&self, _p: &PictureCtx, f: &FrameCtx<'_>, depth: &Img<f32>) -> Vec<usize> {
        let Some(now) = self.rex(f) else {
            return Vec::new();
        };
        let ball = now.parts[0].0 - 0.02;
        let mut out = Vec::new();
        for &(dz, part, behind) in now.parts.iter().filter(|q| q.0 < ball) {
            let mut cv = Canvas::round(now.c, 110, 100);
            now.built.draw(&mut cv, now.c, part, behind, f.t);
            // what something nearer covers is not in front
            out.extend(
                cv.covers()
                    .into_iter()
                    .filter(|&i| depth.px(i % W, i / W)[0] >= dz as f32 - 1e-3),
            );
        }
        out
    }

    fn hud_alias(&self, p: &PictureCtx, t: f64) -> Option<&'static str> {
        let on = self.show.as_ref()?.rocks.iter().find_map(|r| r.roar)?;
        (t >= on && t < p.show.grid.t_glide).then_some(meteor::ALIVE)
    }

    fn draw_item(&self, _p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        if let Some(it) = payload.downcast_ref::<RigItem>() {
            let mut cv = Canvas::round(it.c, 110, 100);
            it.built.draw(&mut cv, it.c, it.part, it.behind, f.t);
            cv.lay(fr, it.dz);
        } else if let Some(q) = payload.downcast_ref::<Prop>() {
            if q.a >= 1.0 {
                q.cv.lay(fr, q.z);
            } else if q.a > 0.0 {
                q.cv.lay_glass(fr, q.z, q.a);
            }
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
        let c = cam.wp(&[to_world(pos[0], pos[2], pos[1])])[0];
        let (sn, cs) = (bf_core::dmath::sin(rot), bf_core::dmath::cos(rot));
        let k = size / 0.1;
        let mut cv = Canvas::round(c, 24, 24);
        match kind {
            "skull" => rig::draw_skull(&mut cv, c, 1.0, rot, rot * 0.3, 18.0, 0.0),
            _ => {
                let (l, r, knob) = match kind {
                    "rib" => (6.0, 1.3, 0.0),
                    "tooth" => (2.5, 0.9, 0.0),
                    _ => (7.0, 2.2, 1.4),
                };
                let (dx, dy) = (cs * l * k, sn * l * k);
                cv.rod(
                    (c.0 - dx, c.1 - dy),
                    (c.0 + dx, c.1 + dy),
                    r,
                    r * 0.8,
                    knob,
                    rig::BONE,
                    rig::OUT,
                );
            }
        }
        cv.lay_over(arr, 1.0);
    }
}
