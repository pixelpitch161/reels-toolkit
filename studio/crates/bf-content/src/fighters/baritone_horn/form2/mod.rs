//! The Baritone Horn's second form in the picture: THE TOREADOR (design
//! `docs/studio/2026-12-23-baritone-horn-rework-design.md`). The bold look only, drawn from the `bh_*`, `bhp_*`, `bhl_*` and
//! `bhr_*` events alone. What each move draws is its own ([`Act`]: `ole.rs`, `fence.rs`, `bull.rs`, `rose.rs`), what everybody wears
//! is in `wear.rs`; here is who is in front of whom.

use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{BallSprite, CanvasCtx, DrawnBall, FrameCtx, Look, Payload, Phase, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};
use bf_picture::ui::DrawLog;

mod act;
mod beast;
mod bits;
mod bloom;
mod body;
mod bull;
mod canvas;
mod cape;
mod cloth;
mod draw;
mod fence;
mod finale;
mod floor;
mod ole;
mod rose;
mod temper;
mod wear;

use act::{Act, Ball, Poses, Scene};
use bull::Love;
use draw::{RING, ss};
use fence::Fence;
use ole::Ole;
use rose::Rose;
use wear::{Costume, Dress};

/// The enemy's glass when it is furious.
const RAGE: V3 = [255.0, 84.0, 62.0];

/// What it hands the painter.
enum What {
    /// Layer `.1` of its move `.0`.
    Act(usize, u32),
    /// What ball `.0` wears, behind it and in front of it.
    Wear(usize, bool),
}

/// The same with how deep it lies: what it covers is that deep then.
struct Item {
    what: What,
    dz: f64,
}

/// The second form's look.
#[derive(Default)]
pub(super) struct Form2 {
    /// Whether this fight has it.
    pub(super) on: bool,
    /// Its side.
    k: usize,
    poses: Poses,
    ole: Ole,
    fence: Fence,
    love: Love,
    rose: Rose,
}

impl Form2 {
    /// Its four moves, in the order they lie on each other.
    fn all(&self) -> [&dyn Act; 4] {
        [&self.rose, &self.ole, &self.fence, &self.love]
    }

    /// The moves that are on at `t`: from the bell until the hit that ends it, and then as long as each needs to clear away
    /// what it has in the ring ([`Act::lasts`]).
    fn acts(&self, p: &PictureCtx, t: f64) -> impl Iterator<Item = &dyn Act> {
        self.numbered(p, t).map(|(_, a)| a)
    }

    fn numbered(&self, p: &PictureCtx, t: f64) -> impl Iterator<Item = (usize, &dyn Act)> {
        let (from, hs) = (p.show.grid.t_fight, p.t_hs);
        self.all()
            .into_iter()
            .enumerate()
            .filter(move |(_, a)| t >= from && t < hs + a.lasts())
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
            pose: self.poses.at(f.t.min(p.t_ko)),
        }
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

    /// What the enemy wears at the scene's moment: its ladder's costume, as the move that has it says.
    fn costume(&self, s: &Scene<'_>) -> Costume {
        let base = self.ole.wears(s);
        self.acts(s.p, s.f.t).find_map(|a| a.costume(s, &base)).unwrap_or(base)
    }

    /// Draws what ball `kk` wears, behind it or in front of it.
    fn wear(&self, s: &Scene<'_>, kk: usize, front: bool, arr: &mut Img<f32>) {
        let st = &s.f.fs[kk];
        let own = kk == self.k;
        let (mut c, at) = if own { (s.me_px(), s.me) } else { (s.foe_px(), s.foe) };
        let r = (s.ball_r(at) + RING * 0.5) * st.scale;
        let k = (st.sx.unwrap_or(1.0), st.sy.unwrap_or(1.0));
        // (a squashed ball stays on the floor)
        c.1 += s.ball_r(at) * st.scale * (1.0 - k.1);
        if own {
            let d = self
                .acts(s.p, s.f.t)
                .find_map(|a| a.dress(s))
                .unwrap_or_else(Dress::default);
            let turn = self.ball_at(s.p, kk, s.f.t.min(s.p.t_ko)).turn;
            d.draw(arr, c, r, k, turn, front);
        } else {
            self.costume(s).draw(arr, c, r, k, front);
        }
    }

    /// Everything it hands the painter, with how deep it lies.
    fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<Item> {
        let s = self.scene(p, f);
        let mut items: Vec<Item> = Vec::new();
        // (the painter keeps the order of what lies equally deep)
        for (i, a) in self.numbered(p, f.t) {
            for (dz, layer) in a.layers(&s) {
                items.push(Item {
                    what: What::Act(i, layer),
                    dz,
                });
            }
        }
        for kk in [self.k, 1 - self.k] {
            if f.fs[kk].vis {
                let d = Self::depth(f.cam, &f.fs[kk]);
                // (horns stick through a cape that lies over them)
                let over = if kk != self.k && s.pose.does == 3 { 0.045 } else { 0.02 };
                for (dz, front) in [(d + 0.02, false), (d - over, true)] {
                    items.push(Item {
                        what: What::Wear(kk, front),
                        dz,
                    });
                }
            }
        }
        items
    }

    /// To the next 6 degrees, as fine as a ball's instrument is drawn (each way it is turned is drawn once).
    fn whole(degrees: f64) -> f64 {
        (degrees / 6.0).round() * 6.0
    }

    fn degrees(turn: f64) -> f64 {
        Self::whole(turn.to_degrees())
    }

    /// How deep ball `kk` is painted.
    fn depth(cam: &Cam, st: &BallState) -> f64 {
        cam.depth(&[to_world(st.p[0], st.p[1], st.paint_h.unwrap_or(R + st.lift))])[0] - st.air_bias
    }
}

impl Look for Form2 {
    fn setup(&mut self, p: &PictureCtx, k: usize) {
        *self = Form2 { k, ..Form2::default() };
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            self.poses.read(e);
        }
        self.on = p.bold && self.poses.any();
        if !self.on {
            return;
        }
        let acts: [&mut dyn Act; 4] = [&mut self.rose, &mut self.ole, &mut self.fence, &mut self.love];
        for a in acts {
            for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
                a.read(e);
            }
            a.finish(p, k);
        }
    }

    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if phase == Phase::Tail && kk == p.win && t < p.t_hs + 0.5 {
            // whoever won was in the air: it comes down, it does not drop out of the picture
            let b = self.ball_at(p, kk, p.t_ko);
            let left = 1.0 - ss(p.t_hs, p.t_hs + 0.5, t);
            st.lift = st.lift.max(b.lift * left);
            st.sx = Some(1.0 + (b.sx - 1.0) * left);
            st.sy = Some(1.0 + (b.sy - 1.0) * left);
            if kk == self.k && b.near > 0.0 {
                st.paint_h = Some(R);
            }
            return;
        }
        if phase != Phase::Fight {
            return;
        }
        // (the K.O.'s freeze holds the last moment)
        let b = self.ball_at(p, kk, t.min(p.t_ko));
        if b.hidden {
            st.vis = false;
            return;
        }
        if b == Ball::up(0.0) {
            return;
        }
        st.lift = st.lift.max(b.lift);
        if (b.sx, b.sy) != (1.0, 1.0) {
            st.sx = Some(b.sx);
            st.sy = Some(b.sy);
        }
        st.scale *= b.scale;
        st.p = [st.p[0] + b.shift[0], st.p[1] + b.shift[1]];
        st.air_bias = st.air_bias.max(b.near);
        if kk == self.k && b.near > 0.0 {
            st.paint_h = Some(R);
        }
    }

    /// Who flies turns over.
    fn ball(&self, p: &PictureCtx, kk: usize, _st: &BallState, t: f64, glass: [f64; 3], roll: f64) -> ([f64; 3], f64) {
        if t < p.show.grid.t_fight || t >= p.t_hs {
            return (glass, roll);
        }
        let t = t.min(p.t_ko);
        let mut glass = glass;
        if kk != self.k {
            // (in flat steps, like everything here)
            let red = self.all().iter().map(|a| a.flush(p, t)).fold(0.0, f64::max);
            glass = draw::mix(glass, RAGE, 0.6 * (red * 4.0).round() / 4.0);
        }
        (glass, roll + Self::degrees(self.ball_at(p, kk, t).turn))
    }

    /// It looks where it likes: away from the cape, at the crowd, or it turns its back.
    fn ball_sprite<'a>(
        &'a self,
        p: &'a PictureCtx,
        kk: usize,
        _st: &BallState,
        t: f64,
        rp: f64,
        yaw: f64,
    ) -> Option<BallSprite<'a>> {
        if kk != self.k || t < p.show.grid.t_fight || t >= p.t_hs {
            return None;
        }
        let t = t.min(p.t_ko);
        let away = Self::whole(self.all().iter().map(|a| a.away(p, t)).sum());
        if away == 0.0 {
            return None;
        }
        let roll = p.view[kk].2 + Self::degrees(self.ball_at(p, kk, t).turn);
        Some(BallSprite {
            sprite: p.sprite(kk, rp * p.looks[kk].sprite_k(), yaw + away, roll),
            tint: None,
        })
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        self.all().iter().find_map(|a| a.shake(e))
    }

    fn rope(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.kind == "slam" {
            return Some(0.9);
        }
        if e.who() != Some(self.k) {
            return None;
        }
        self.all().iter().find_map(|a| a.rope(e))
    }

    fn rope_give(&self, p: &PictureCtx, s: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
        for a in self.acts(p, t) {
            a.rope_give(p, s, y, Self::clock(p, t), u, disp);
        }
    }

    fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        self.acts(p, t).any(|a| a.hides_hp(Self::clock(p, t), kk == self.k))
    }

    fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        let now = CanvasCtx {
            t: Self::clock(p, c.t),
            ..*c
        };
        for a in self.acts(p, c.t) {
            a.paint(p, self.k, col, ic, &now);
        }
    }

    fn canvas_hidden(&self, p: &PictureCtx, c: &CanvasCtx<'_>) -> bool {
        self.acts(p, c.t).any(|a| a.hides_floor(Self::clock(p, c.t)))
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let boxed = |i: Item| -> (f64, Payload) { (i.dz, Box::new(i)) };
        self.items(p, f).into_iter().map(boxed).collect()
    }

    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let Some(item) = payload.downcast_ref::<Item>() else {
            return;
        };
        let s = self.scene(p, f);
        let mut arr = fr.array();
        match item.what {
            What::Act(i, layer) => self.all()[i].draw(&s, layer, &mut arr),
            What::Wear(kk, front) => self.wear(&s, kk, front, &mut arr),
        }
        // (`Frame::set_array` without its way through `f64`: there are up to a dozen of these a frame)
        let deep = (item.dz.abs() < 1e6).then_some(item.dz as f32);
        for ((a, b), z) in arr
            .data
            .as_chunks::<3>()
            .0
            .iter()
            .zip(fr.pil.data.as_chunks_mut::<3>().0)
            .zip(&mut fr.dep.data)
        {
            let new = a.map(|v| v as u8);
            if new != *b {
                *b = new;
                if let Some(d) = deep {
                    *z = d;
                }
            }
        }
    }

    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, _fr: &mut Frame, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        if f.t < p.show.grid.t_fight {
            return;
        }
        let s = self.scene(p, f);
        for a in self.acts(p, f.t) {
            let Some(z) = a.over(&s) else { continue };
            let was = arr.clone();
            a.draw_over(&s, arr);
            for ((a, b), d) in arr
                .data
                .as_chunks::<3>()
                .0
                .iter()
                .zip(was.data.as_chunks::<3>().0)
                .zip(&mut depth.data)
            {
                if a != b {
                    *d = z as f32;
                }
            }
        }
    }

    fn shadows_free(&self, p: &PictureCtx, f: &FrameCtx<'_>, spot: V3) -> Vec<Vec<(f64, f64)>> {
        let s = self.scene(p, f);
        self.acts(p, f.t)
            .flat_map(|a| a.shadows(&s))
            .map(|q| bf_picture::shadows::proj_point(&q, spot, 0.93))
            .collect()
    }

    /// The end, over the finished ring, and what must shine through the low-health light.
    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if f.t < p.show.grid.t_fight {
            return;
        }
        let draw = |arr: &mut Img<f32>| {
            let s = self.scene(p, f);
            for a in self.acts(p, f.t) {
                a.after(&s, arr, drawn);
            }
        };
        match img {
            Pic::F32(arr) => draw(arr),
            Pic::F64(pic) => {
                // (the kit draws on the ring's own kind of picture)
                let mut arr = Img::<f32>::new(pic.w, pic.h, pic.c);
                for (a, b) in arr.data.iter_mut().zip(&pic.data) {
                    *a = *b as f32;
                }
                let was = arr.clone();
                draw(&mut arr);
                for ((a, w), b) in arr.data.iter().zip(&was.data).zip(&mut pic.data) {
                    if a != w {
                        *b = f64::from(*a);
                    }
                }
            }
        }
    }

    /// What sits on a ball or has it in its teeth: over its health ring, which is drawn after everything else.
    fn after_post(
        &self,
        p: &PictureCtx,
        img: &mut Img<u8>,
        _log: &mut DrawLog,
        f: &FrameCtx<'_>,
        _drawn: &[DrawnBall],
    ) {
        let t = Self::clock(p, f.t);
        if !self.acts(p, f.t).any(|a| a.tops(t)) {
            return;
        }
        let mut arr = Img::<f32>::new(img.w, img.h, img.c);
        for (a, b) in arr.data.iter_mut().zip(&img.data) {
            *a = f32::from(*b);
        }
        let s = self.scene(p, f);
        for a in self.acts(p, f.t).filter(|a| a.tops(t)) {
            a.top(&s, &mut arr);
        }
        for (a, b) in arr.data.iter().zip(&mut img.data) {
            // (a cast stops at 0 and 255 by itself)
            *b = (a + 0.5) as u8;
        }
    }

    /// Where what is worn, or a cape, stands in front of a health ring (the rings are drawn after everything else): where the
    /// depth is that of something of ours that is nearer than the ring's ball.
    fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, depth: &Img<f32>) -> Vec<usize> {
        let s = self.scene(p, f);
        let ours: Vec<f32> = self
            .items(p, f)
            .iter()
            .map(|i| i.dz)
            .chain(self.acts(p, f.t).filter_map(|a| a.over(&s)))
            .filter(|z| z.abs() < 1e6)
            .map(|z| z as f32)
            .collect();
        // each ball: its middle, how far its ring reaches, how deep it is
        let balls: Vec<(f64, f64, f64, f32)> = [(self.k, s.me_px(), s.me), (1 - self.k, s.foe_px(), s.foe)]
            .into_iter()
            .filter(|b| f.fs[b.0].vis)
            .map(|(kk, c, at)| {
                let st = &f.fs[kk];
                let r = s.ball_r(at) * st.scale;
                let y = c.1 + r * (1.0 - st.sy.unwrap_or(1.0));
                (c.0, y, r + 11.0, Self::depth(f.cam, st) as f32)
            })
            .collect();
        // (a ball's own flash is drawn with the rings)
        let hit = |e: &Event| e.kind == "hit" && (0.0..0.22).contains(&(f.t - e.t));
        let flash = p.rec.events.iter().any(hit) || f.t >= p.t_ko;
        let mut out = Vec::new();
        for &(cx, cy, r, d) in &balls {
            let (x0, x1) = (
                (cx - r).max(0.0) as usize,
                ((cx + r).max(0.0) as usize).min(depth.w - 1),
            );
            let (y0, y1) = (
                (cy - r).max(0.0) as usize,
                ((cy + r).max(0.0) as usize).min(depth.h - 1),
            );
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let z = depth.data[y * depth.w + x];
                    // (a nearer ball's ring goes over it)
                    let under = |b: &(f64, f64, f64, f32)| {
                        let (dx, dy) = (x as f64 + 0.5 - b.0, y as f64 + 0.5 - b.1);
                        b.3 < z && dx * dx + dy * dy < b.2 * b.2
                    };
                    // (the glass of a ball in front of it, too)
                    let glass = |b: &(f64, f64, f64, f32)| {
                        let (dx, dy) = (x as f64 + 0.5 - b.0, y as f64 + 0.5 - b.1);
                        b.3 < d && dx * dx + dy * dy < (b.2 - 11.0) * (b.2 - 11.0)
                    };
                    let front = z < d && ours.contains(&z) && !balls.iter().any(under);
                    if front || !flash && balls.iter().any(glass) {
                        out.push(y * depth.w + x);
                    }
                }
            }
        }
        out
    }
}
