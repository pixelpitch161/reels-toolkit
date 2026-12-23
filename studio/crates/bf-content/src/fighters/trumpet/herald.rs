//! The TRUMPET's second form, THE ROYAL TREATMENT (design `docs/studio/2026-12-23-trumpet-rework-design.md`): a herald honours
//! its enemy, and every honour flattens it. The yellow ball it always was, a white ostrich feather, a long straight trumpet with
//! a banner, and three valves that end in white gloves.
//!
//! What each move draws is its own ([`Act`]: `rugs.rs` its standard attack, `knight.rs`, `guard.rs`, `crown.rs`), the solid things
//! are in `solid.rs`, the flat ones in `gear.rs`, the carpets on the floor in `weave.rs`, what the enemy wears in `worn.rs`, the
//! end in `finale.rs`, the VS card in `card.rs`; here is who is in front of whom. `TrumpetLook` hands its frames over to
//! [`Herald`] when the recording is one of this form's.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_core::py::wrap_pi;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx, Payload, Phase};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};

mod act;
mod card;
mod crown;
mod finale;
mod gear;
mod guard;
/// The Vibraphone's drawing kit: pixels, polygons, puffs.
#[path = "../vibraphone/draw.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod kit;
mod knight;
/// The Alto Clarinet's painter of solids.
#[path = "../alto_clarinet/mesh.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod mesh;
mod rugs;
mod solid;
mod stamp;
mod tints;
mod weave;
mod worn;

use act::{Act, Ball, Glove, Hands, Poses, Scene, Sides, Solids, way, world};
use crown::Crowning;
use finale::Finale;
use gear::Feather;
use guard::Guard;
use kit::{dirv, lerp, ss};
use knight::Knight;
use mesh::{Mesh, add, mul};
use rugs::Rugs;
use stamp::Stamp;
use worn::{Wears, Worn};

/// What it hands the painter.
enum Item {
    /// On the floor, under everything: shadows, dust.
    Under,
    /// Every solid thing, and the flat ones, each behind what is nearer.
    Things,
    /// Over both balls.
    Over,
}

/// Everything of a frame that can stand in front of a ball: worked out once.
struct Front {
    solids: mesh::Sheet,
    /// From the farthest to the nearest.
    stamps: Vec<(f64, Stamp)>,
}

/// THE HERALD.
#[derive(Clone, Debug, Default)]
pub(super) struct Herald {
    /// Whether the recording is this form's.
    pub(super) on: bool,
    /// Its side.
    k: usize,
    poses: Poses,
    sides: Sides,
    rugs: Rugs,
    knight: Knight,
    guard: Guard,
    crowning: Crowning,
    worn: Worn,
}

impl Herald {
    pub(super) fn setup(p: &PictureCtx, k: usize) -> Herald {
        let mut me = Herald { k, ..Herald::default() };
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            me.poses.read(e);
        }
        if me.poses.is_empty() {
            return me;
        }
        me.on = true;
        me.sides = me.poses.sides();
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            me.worn.read(e);
        }
        let acts: [&mut dyn Act; 4] = [&mut me.crowning, &mut me.knight, &mut me.guard, &mut me.rugs];
        for a in acts {
            for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
                a.read(e);
            }
            a.finish(p, k);
        }
        me
    }

    /// Its moves, the ones that have the say first.
    fn all(&self) -> [&dyn Act; 4] {
        [&self.crowning, &self.knight, &self.guard, &self.rugs]
    }

    /// The moves that are on at `t`: from the bell until the hit that ends it, and then as long as each needs to clear away
    /// what it has in the ring ([`Act::lasts`]).
    fn acts(&self, p: &PictureCtx, t: f64) -> impl Iterator<Item = &dyn Act> {
        let (from, hs) = (p.show.grid.t_fight, p.t_hs);
        self.all().into_iter().filter(move |a| t >= from && t < hs + a.lasts())
    }

    /// The clock of its moves: it stands still while the picture is frozen on the K.O.
    fn clock(p: &PictureCtx, t: f64) -> f64 {
        p.fx_clock(t)
    }

    fn scene<'a>(&self, p: &'a PictureCtx, f: &'a FrameCtx<'a>) -> Scene<'a> {
        let (me, foe) = (&f.fs[self.k], &f.fs[1 - self.k]);
        Scene {
            p,
            f,
            k: self.k,
            t: Self::clock(p, f.t),
            beat: p.show.grid.beat,
            me: me.p,
            foe: foe.p,
            me_z: me.lift,
            foe_z: foe.lift,
            pose: {
                let mut pose = self.poses.at(f.t.min(p.t_ko));
                if let Some(end) = Finale::at(p, self.k, f.t) {
                    pose.th = end.looks(pose.th, f.t, self.had(p));
                }
                pose
            },
        }
    }

    /// Whether the enemy had the crown on when the fight was over.
    fn had(&self, p: &PictureCtx) -> bool {
        // (the knock that makes it fit may be the K.O.: the same moment, but for the last digits)
        self.worn.crowned(p.t_ko + 0.02)
    }

    /// What it does with its gloves and its trumpet.
    fn hands(&self, s: &Scene<'_>) -> Hands {
        if let Some(end) = Finale::at(s.p, self.k, s.f.t) {
            return end.hands(s.f.t);
        }
        self.acts(s.p, s.f.t).find_map(|a| a.hands(s)).unwrap_or_default()
    }

    /// How ball `kk` is drawn at `t`.
    fn ball_at(&self, p: &PictureCtx, kk: usize, t: f64) -> Ball {
        let own = kk == self.k;
        let pose = self.poses.at(t);
        self.all()
            .iter()
            .find_map(|a| a.ball(p, t, own, &pose))
            .unwrap_or_else(|| Ball::up(if own { pose.me_z } else { pose.foe_z }))
    }

    /// Whether the herald has its things about it, and how big they are (they come with it, and go with it).
    fn here(&self, s: &Scene<'_>) -> f64 {
        let grid = &s.p.show.grid;
        let st = &s.f.fs[self.k];
        if !st.vis || st.shattered || s.f.t < grid.t_fight - 0.8 || s.f.t > grid.t_glide {
            return 0.0;
        }
        st.scale
            * ss(grid.t_fight - 0.8, grid.t_fight - 0.5, s.f.t)
            * (1.0 - ss(grid.t_glide - 0.3, grid.t_glide, s.f.t))
    }

    /// Its trumpet, from the mouthpiece to the bell (world), as it holds it: `away` 1 is over its shoulder.
    fn horn(&self, s: &Scene<'_>, away: f64, k: f64) -> (V3, V3) {
        let d = dirv(s.pose.th);
        let stroll = 0.05 * dmath::sin(PI * s.t / s.beat);
        // it does not poke the enemy: it goes up when that is near
        let gap = [s.foe[0] - s.me[0], s.foe[1] - s.me[1]];
        let far = kit::dist((0.0, 0.0), (gap[0], gap[1]));
        let near = 1.0 - ss(2.3, 3.3, far);
        let up = lerp(0.06 + stroll, 0.95, near);
        let hand = |a: f64, h: f64| world([s.me[0] + d[0] * a, s.me[1] + d[1] * a], h + s.me_z);
        let long = 1.72 * k;
        let out = {
            let a = hand(lerp(0.52, 0.42, near), 0.86);
            let dir = add(mul(way(d), dmath::cos(up)), [0.0, dmath::sin(up), 0.0]);
            (a, add(a, mul(dir, long)))
        };
        if away <= 0.0 {
            return out;
        }
        // at its hip like a sword, always to the side we see, its bell behind it
        let side = self.side(s);
        let hip = {
            let at = world(s.me, 0.5 + s.me_z);
            let a = add(at, [0.42 * side, 0.0, 0.36]);
            let dir = mesh::unit([0.92 * side, 0.16, 0.12 + 0.6 * (1.0 - side.abs())]);
            (a, add(a, mul(dir, 0.86 * long)))
        };
        // (it swings over the top, it does not go through the ball)
        let u = away.clamp(0.0, 1.0);
        let a = add(mesh::lerp(out.0, hip.0, u), [0.0, 0.7 * dmath::sin(PI * u), 0.0]);
        let (d0, d1) = (mesh::unit(mesh::sub(out.1, out.0)), mesh::unit(mesh::sub(hip.1, hip.0)));
        let dir = mesh::unit(add(mesh::lerp(d0, d1, u), [0.0, 1.1 * dmath::sin(PI * u), 0.0]));
        let long = long * lerp(1.0, 0.86, u);
        (a, add(a, mul(dir, long)))
    }

    /// To which side its feather falls and the trumpet at its hip points: the one it does not look to (-1 left, 1 right). It
    /// makes up its mind only when it really looks the other way, and then takes a moment to go over.
    fn side(&self, s: &Scene<'_>) -> f64 {
        if s.f.t >= s.p.t_hs {
            let x = -1.6 * (dmath::cos(s.pose.th) - dmath::sin(s.pose.th));
            let was = self.sides.at(s.p.t_ko);
            let x = lerp(was, x, ss(s.p.t_hs, s.p.t_hs + 0.4, s.f.t)).clamp(-1.0, 1.0);
            return if x.abs() < 0.12 { 0.12_f64.copysign(x) } else { x };
        }
        self.sides.at(s.t.min(s.p.t_ko))
    }

    /// How deep it bows now.
    fn bow(&self, s: &Scene<'_>) -> f64 {
        Finale::at(s.p, self.k, s.f.t).map_or_else(|| self.rugs.bow(s.t), |end| end.bow(s.f.t))
    }

    /// Its feather.
    fn feather(&self, s: &Scene<'_>, k: f64) -> Feather {
        let st = &s.f.fs[self.k];
        let c = kit::px(s.cam(), st.p, R + st.lift);
        let r = s.ball_r(st.p) * st.scale;
        let side = self.side(s);
        let front = if side <= 0.0 { 1.0 } else { -1.0 };
        // the wind of its own walk
        let v = |t: f64| {
            let (a, b) = (s.was(self.k, t - 0.1), s.was(self.k, t));
            ((b[0] - a[0]) - (b[1] - a[1])) * std::f64::consts::FRAC_1_SQRT_2 / 0.1
        };
        let wind = if s.f.t < s.p.t_hs {
            0.5 * (v(s.t) + v(s.t - 0.08))
        } else {
            0.0
        };
        let bow = self.bow(s);
        let lean = self.turn(s.p, self.k, s.f.t);
        let (co, si) = (dmath::cos(0.8 * lean), dmath::sin(0.8 * lean));
        let (sx, sy) = (st.sx.unwrap_or(1.0), st.sy.unwrap_or(1.0));
        let up = 0.97 * r;
        Feather {
            at: (c.0 + up * sx * si, c.1 + r * (1.0 - sy) - up * sy * co),
            k,
            side: if side.abs() < 0.08 { 0.08 * -front } else { side },
            // (when it bows, the feather goes right over it, and its tip sweeps the floor)
            th: 0.8 * lean + 1.25 * bow * front + 0.05 * dmath::sin(PI * s.t / s.beat),
            blown: (-0.16 * wind).clamp(-0.7, 0.7) + 0.5 * bow * front + 0.07 * dmath::sin(2.7 * s.t),
            clasp: true,
        }
    }

    /// Everything that can stand in front of a ball.
    fn front(&self, s: &Scene<'_>) -> Front {
        let mut out = Solids::new(s.cam());
        let mut stamps: Vec<(f64, Stamp)> = Vec::new();
        for a in self.acts(s.p, s.f.t) {
            a.solids(s, &mut out);
            a.stamps(s, &mut stamps);
        }
        let here = self.here(s);
        let hands = self.hands(s);
        if here > 0.05 {
            self.gear(s, here, &hands, &mut out, &mut stamps);
        }
        // the enemy's honours
        let st = &s.f.fs[1 - self.k];
        let end = Finale::at(s.p, self.k, s.f.t);
        let mut wears = Wears::AsGiven;
        if let Some(end) = &end {
            let had = self.had(s.p);
            wears = end.wears(s.f.t, had);
            end.solids(s, &mut out);
            end.stamps(s, had, &mut stamps);
            for g in end.bring(s, had) {
                self.glove(s, &g, &mut out, &mut stamps);
            }
        }
        if s.f.in_fight || end.is_some() {
            let turn = self.turn(s.p, 1 - self.k, s.f.t);
            if let Some(w) = self.worn.draw(s, st, s.t, turn, wears) {
                stamps.push((Self::depth(s.cam(), st) - 0.75, w));
            }
        }
        stamps.sort_by(|a, b| b.0.total_cmp(&a.0));
        Front {
            solids: out.sheet,
            stamps,
        }
    }

    /// Its own things: the trumpet, the gloves, the feather.
    fn gear(&self, s: &Scene<'_>, k: f64, hands: &Hands, out: &mut Solids<'_>, stamps: &mut Vec<(f64, Stamp)>) {
        let st = &s.f.fs[self.k];
        let me = Self::depth(s.cam(), st);
        let (a, b) = self.horn(s, hands.away, k);
        let mut m = Mesh::new();
        solid::trumpet(&mut m, a, b, k);
        out.put(&m);
        let mut m = Mesh::new();
        let along = |u: f64| mesh::lerp(a, b, u);
        // the banner lags behind its walk
        let v = {
            let (p, q) = (s.was(self.k, s.t - 0.12), s.was(self.k, s.t));
            way([(p[0] - q[0]) * 1.4, (p[1] - q[1]) * 1.4])
        };
        solid::banner(&mut m, along(0.4), along(0.8), 0.78 * k, v, 4.2 * s.t);
        out.put(&m);
        if hands.away < 0.45 {
            // one hand on it
            let at = along(0.17);
            self.glove(
                s,
                &Glove {
                    at,
                    root: at,
                    r: 0.23 * k * (1.0 - ss(0.25, 0.45, hands.away)),
                    holds: Some(mesh::sub(b, a)),
                },
                out,
                stamps,
            );
        }
        for g in &hands.gloves {
            self.glove(s, g, out, stamps);
        }
        let f = self.feather(s, k);
        let mut w = Stamp::new(f.at, 62.0);
        f.draw(&mut w);
        stamps.push((me - 0.8, w));
    }

    /// One glove, with its rod and its cuff.
    fn glove(&self, s: &Scene<'_>, g: &Glove, out: &mut Solids<'_>, stamps: &mut Vec<(f64, Stamp)>) {
        let (c, z) = s.see(g.at);
        let r = g.r * s.unit(g.at);
        if r < 2.0 {
            return;
        }
        let mut w = Stamp::new(c, 3.0 * r + 8.0);
        let (o, _) = s.see(g.root);
        let far = kit::dist(o, c);
        let th = if far > 2.0 {
            dmath::atan2(c.1 - o.1, c.0 - o.0)
        } else {
            0.0
        };
        if mesh::len(mesh::sub(g.at, g.root)) > 0.05 {
            let mut m = Mesh::new();
            solid::rod(
                &mut m,
                g.root,
                g.at,
                0.075 * (0.4 + 0.6 * (g.r / 0.25).min(1.4)),
                tints::GOLD,
            );
            out.put(&m);
        }
        let back = kit::polar(c, th, -1.45 * r);
        let wrist = kit::polar(c, th, -0.8 * r);
        match g.holds {
            Some(d) => {
                let (e, _) = s.see(add(g.at, mul(mesh::unit(d), 0.3)));
                let along = dmath::atan2(e.1 - c.1, e.0 - c.0);
                if far <= 2.0 {
                    let q = (kit::polar(c, along, -1.5 * r), kit::polar(c, along, -0.85 * r));
                    gear::cuff(&mut w, q.0, q.1, 1.5 * r);
                } else {
                    gear::cuff(&mut w, back, wrist, 1.5 * r);
                }
                // (its fingers always look up)
                let along = if dmath::cos(along) < 0.0 { along + PI } else { along };
                gear::grip(&mut w, c, 0.95 * r, wrap_pi(along));
            }
            None => {
                gear::cuff(&mut w, back, wrist, 1.6 * r);
                gear::fist(&mut w, c, r, th);
            }
        }
        stamps.push((z - 0.12 - 1.1 * g.r, w));
    }

    fn memo<'a>(&self, s: &Scene<'a>) -> &'a Front {
        s.f.memo[self.k]
            .get_or_init(|| Box::new(self.front(s)))
            .downcast_ref::<Front>()
            .expect("only the herald writes its slot")
    }

    /// How deep ball `st` is.
    fn depth(cam: &Cam, st: &BallState) -> f64 {
        cam.depth(&[to_world(st.p[0], st.p[1], R + st.lift)])[0]
    }

    // ------------------------------------------------------------ the look's hooks

    pub(super) fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, gl: f64) {
        if phase == Phase::Tail && kk == p.win && t < p.t_hs + 0.5 {
            // whoever won was in the air: it comes down, it does not drop out of the picture
            let b = self.ball_at(p, kk, p.t_ko);
            let left = 1.0 - ss(p.t_hs, p.t_hs + 0.5, t);
            st.lift = st.lift.max(b.lift * left);
            st.sx = Some(1.0 + (b.sx - 1.0) * left);
            st.sy = Some(1.0 + (b.sy - 1.0) * left);
        }
        if phase == Phase::Tail
            && let Some(end) = Finale::at(p, self.k, t)
        {
            end.state(kk, st, t, gl);
        }
        if phase != Phase::Fight {
            return;
        }
        // (the K.O.'s freeze holds the last moment)
        let b = self.ball_at(p, kk, t.min(p.t_ko));
        if b == Ball::up(0.0) {
            return;
        }
        st.lift = st.lift.max(b.lift);
        if (b.sx, b.sy) != (1.0, 1.0) {
            st.sx = Some(b.sx);
            st.sy = Some(b.sy);
        }
        st.air_bias = st.air_bias.max(b.near);
    }

    /// Who flies turns over; who bows leans.
    pub(super) fn turn(&self, p: &PictureCtx, kk: usize, t: f64) -> f64 {
        if t < p.show.grid.t_fight {
            return 0.0;
        }
        if let Some(end) = Finale::at(p, self.k, t) {
            return end.turn(kk, t);
        }
        self.ball_at(p, kk, t.min(p.t_ko)).turn
    }

    /// Whose instrument is squeezed with its ball: the enemy's, by everything that is done to it.
    pub(super) fn squeezes(&self, kk: usize) -> bool {
        kk != self.k
    }

    pub(super) fn shake(&self, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        self.all().iter().find_map(|a| a.shake(e))
    }

    pub(super) fn rope(&self, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        self.all().iter().find_map(|a| a.rope(e))
    }

    pub(super) fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        Finale::at(p, self.k, t).is_some_and(|end| end.hides_hp(kk, t))
    }

    pub(super) fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        let now = CanvasCtx {
            t: Self::clock(p, c.t),
            ..*c
        };
        for a in self.acts(p, c.t) {
            a.paint(p, col, ic, &now);
        }
        if let Some(end) = Finale::at(p, self.k, c.t) {
            end.paint(col, ic, c);
        }
    }

    pub(super) fn items(&self, _p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        // (the things hide pixel by pixel behind what is nearer: they are drawn once both balls are there)
        let near =
            f.fs.iter()
                .filter(|st| st.vis)
                .map(|st| Self::depth(f.cam, st) - st.air_bias)
                .fold(f64::MAX, f64::min);
        let near = if near < f64::MAX { near - 0.02 } else { 0.0 };
        vec![
            (f64::MAX, Box::new(Item::Under)),
            (near, Box::new(Item::Things)),
            (f64::MIN, Box::new(Item::Over)),
        ]
    }

    pub(super) fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let Some(item) = payload.downcast_ref::<Item>() else {
            return;
        };
        let s = self.scene(p, f);
        match item {
            Item::Under => {
                let mut arr = fr.array();
                self.shadows(&s, &mut arr);
                for a in self.acts(p, f.t) {
                    a.under(&s, &mut arr);
                }
                if let Some(end) = Finale::at(p, self.k, f.t) {
                    end.under(&s, &mut arr);
                }
                write_back(&arr, fr);
            }
            Item::Things => {
                let front = self.memo(&s);
                front.solids.lay(fr);
                for (z, w) in &front.stamps {
                    w.lay(fr, *z);
                }
            }
            Item::Over => {
                let mut arr = fr.array();
                for a in self.acts(p, f.t) {
                    a.over(&s, &mut arr);
                }
                if let Some(end) = Finale::at(p, self.k, f.t) {
                    let (_, bell) = self.horn(&s, 0.0, 1.0);
                    end.over(&s, s.see(bell).0, &mut arr);
                }
                write_back(&arr, fr);
            }
        }
    }

    /// After the front ropes.
    pub(super) fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        if let Some(end) = Finale::at(p, self.k, f.t) {
            end.over_ring(&self.scene(p, f), self.had(p), arr);
        }
    }

    /// The shadow of its trumpet.
    fn shadows(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let k = self.here(s);
        if k < 0.3 {
            return;
        }
        let hands = self.hands(s);
        let (a, b) = self.horn(s, hands.away, k);
        let low = |q: V3| s.see([q[0] + 0.17 * q[1], 0.0, q[2] + 0.06 * q[1]]).0;
        let (p, q) = (low(a), low(b));
        let mut seen = vec![false; W * H];
        let mut dark = |x: i64, y: i64| {
            if x >= 0 && y >= 0 && x < W as i64 && y < H as i64 {
                seen[y as usize * W + x as usize] = true;
            }
        };
        kit::along(p, q, 3.2, |x, y, _, _| dark(x, y));
        kit::along(kit::lerp_p(p, q, 0.86), q, 11.0, |x, y, _, _| dark(x, y));
        for g in &hands.gloves {
            let r = 0.8 * g.r * s.unit(g.at);
            kit::round(low(g.at), r, 0.8 * r, |x, y, _| dark(x, y));
        }
        for (i, _) in seen.iter().enumerate().filter(|(_, s)| **s) {
            kit::dim(arr, (i % W) as i64, (i / W) as i64, 0.62);
        }
    }

    /// What of its things stands in front of the balls' health rings.
    pub(super) fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, depth: &Img<f32>) -> Vec<usize> {
        if f.t < p.show.grid.t_fight - 0.8 {
            return Vec::new();
        }
        let s = self.scene(p, f);
        let front = self.memo(&s);
        let mut fr = Frame::new([1.0, 2.0, 3.0]);
        fr.dep.data.copy_from_slice(&depth.data);
        let was = fr.dep.data.clone();
        front.solids.lay(&mut fr);
        for (z, w) in &front.stamps {
            w.lay(&mut fr, *z);
        }
        (0..W * H)
            .filter(|&i| fr.dep.data[i] != was[i] || fr.pil.data[3 * i..3 * i + 3] != [1, 2, 3])
            .collect()
    }
}

/// The VS card: its half of the wall, what its ball wears, what it does to the enemy's.
pub(super) use card::{panel, sticker, worn};

/// `Frame::set_array` without its way through `f64`.
fn write_back(arr: &Img<f32>, fr: &mut Frame) {
    for (a, b) in arr.data.iter().zip(&mut fr.pil.data) {
        *b = *a as u8;
    }
}
