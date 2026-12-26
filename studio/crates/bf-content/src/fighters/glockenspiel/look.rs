//! GLOCKENSPIEL's look: a ball with a mallet in it, striped, with a round brass head ([`super::stick`]), the steel bars of its RICOCHET
//! ([`super::ricochet`]) and its specials MAGIC BELLS ([`super::bells`]), JOUST ([`super::joust`]) and RING THE BELL
//! ([`super::tower`]), each read off the fight's events. It shatters into steel bars, bits of its case and brass corners.

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::bold::{BannerPlay, HitSize};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::{Img, RgbF};
use bf_picture::lighting::Lights;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Look, Payload, Phase, Pic};
use bf_picture::np;
use bf_picture::raster::Frame;
use bf_picture::ring::state::BallState;
use bf_picture::ring::{self, PictureCtx};
use bf_picture::scene::{R_BALL as R, to_world};
use bf_picture::title::layout::Layout;

use super::bells::Bells;
use super::joust::Joust;
use super::panel;
use super::ricochet::Ricochet;
use super::rooster::Rooster;
use super::scene::{Scene, StickAt};
use super::steel::{BRASS, SKY, add, world};
use super::stick::Stick;
use super::tower::Tower;

/// The dark wood of its case, and the steel of its bars.
const WOOD: V3 = [92.0, 52.0, 34.0];
const BAR: V3 = [210.0, 222.0, 234.0];

/// Its things among the balls.
enum Item {
    /// A bar of its ricochet (its place in the list).
    Bar(usize),
    /// The stick, this deep.
    Stick(f64),
    /// A thing of one of its specials.
    Scene(usize, u32),
}

/// GLOCKENSPIEL's look.
#[derive(Clone, Debug, Default)]
pub struct GlockenspielLook {
    /// Its side.
    k: usize,
    rico: Ricochet,
    stick: Stick,
    bells: Bells,
    joust: Joust,
    tower: Tower,
    rooster: Rooster,
}

impl GlockenspielLook {
    /// Its specials, in the order they are asked.
    fn scenes(&self) -> [&dyn Scene; 3] {
        [&self.bells, &self.joust, &self.tower]
    }

    /// Whether its stick is on the ball at `t`.
    fn has_stick(&self, t: f64) -> bool {
        !(self.scenes().iter()).any(|s| matches!(s.stick(t), Some(StickAt::Gone | StickAt::Lent(..))))
    }
}

impl Look for GlockenspielLook {
    /// Its shatter parts: steel bars, splinters of the case, brass corners.
    fn shards(&self) -> Vec<String> {
        [("bar", 7), ("wood", 5), ("brass", 3)]
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    /// Its name on the card: the pale blue of ringing steel, which reads on both colours of its cloth.
    fn title_name_colour(&self) -> Option<V3> {
        Some(SKY)
    }

    /// Its panel on the VS card ([`super::panel`]): the still card has the tune's first picture, the bold one plays it.
    fn title_pattern_with(&self, base: &mut RgbF, card: &Layout) {
        panel::draw(base, card, 0);
    }

    fn title_pattern_frames(&self) -> usize {
        panel::PICTURES
    }

    fn title_pattern_frame(&self, base: &mut RgbF, card: &Layout, i: usize, _n: usize) {
        panel::draw(base, card, i);
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        self.k = k;
        self.rico = Ricochet::read(p, k);
        self.bells = Bells::read(p, k);
        self.joust = Joust::read(p, k);
        self.tower = Tower::read(p, k);
        self.rooster = Rooster::read(p, k);
        self.stick = Stick::read(p, k, &self.rico, |t| self.scenes().iter().find_map(|s| s.stick(t)));
        self.stick.make_way(self.rooster.stay());
    }

    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        let mine = kk == self.k;
        match phase {
            Phase::Rev => {
                if mine {
                    let b = p.show.grid.beat_pulse(t, 0.1, 0.12);
                    st.sx = Some(1.0 + 0.05 * b);
                    st.sy = Some(1.0 - 0.06 * b);
                }
            }
            Phase::Fight => {
                let t = p.fx_clock(t);
                if mine && !self.scenes().iter().any(|s| s.on(t)) {
                    let (lift, sx, sy) = self.rico.pose(t);
                    st.lift = lift;
                    st.sx = Some(sx);
                    st.sy = Some(sy);
                    st.paint_h = Some(R);
                    if let Some((_, dig)) = self.rico.strike.own(t) {
                        st.p = add(st.p, dig);
                    }
                }
                if !mine {
                    self.rico.strike.enemy(st, t);
                }
                for s in self.scenes() {
                    s.state(mine, st, t);
                }
            }
            Phase::Tail => {
                // a ball that a special had hold of when the fight ended comes down
                for s in self.scenes() {
                    s.state(mine, st, p.fx_clock(t));
                }
                if mine {
                    self.rooster.state(st, t);
                }
            }
        }
    }

    /// The instrument tilts with its ball in the specials, and nods as the rooster crows.
    fn ball(&self, p: &PictureCtx, kk: usize, _st: &BallState, t: f64, glass: V3, roll: f64) -> (V3, f64) {
        if t < p.show.grid.t_fight {
            return (glass, roll);
        }
        let mine = kk == self.k;
        let more: f64 = self.scenes().iter().map(|s| s.roll(mine, p.fx_clock(t))).sum();
        let nod = if mine { self.rooster.nod(t) } else { 0.0 };
        (glass, roll + more + nod)
    }

    fn rope_press(&self, p: &PictureCtx, _s: usize, y: f64, t: f64, pts: &[[f64; 2]], yy: &mut [f64]) {
        if t >= p.show.grid.t_fight {
            for s in self.scenes() {
                s.press(y, p.fx_clock(t), pts, yy);
            }
        }
    }

    fn bold_banner(&self, _p: &PictureCtx, name: &str, u: f64) -> Option<BannerPlay> {
        /// From the ribbon's end to its last letter, and a letter's width, in pixels.
        const PAD: f64 = 28.0;
        const LETTER: f64 = 18.0;
        let off: f64 = self.scenes().iter().map(|s| s.ribbon(name, u)).sum();
        if off <= 0.0 {
            return None;
        }
        // out over its own side; the words stand still, and each goes as the ribbon slides away from under it
        let of = name.chars().count();
        let bare = (((off - PAD) / LETTER).ceil().max(0.0) as usize).min(of);
        let left = self.k == 0;
        Some(BannerPlay {
            hide: if left { 0 } else { bare },
            shake: if left { -off } else { off },
            stamp: None,
            more: Some(if left { (of - bare, of, None) } else { (of, of, None) }),
        })
    }

    fn bold_hit_size(&self, _p: &PictureCtx, e: &Event, by_damage: HitSize) -> Option<HitSize> {
        // its ricochet's blows, the lances' hits, the bell on the enemy's head, the crash under it and the shoe's kick have their own marks,
        // where they happen
        (!matches!(
            e.s(7),
            "ricochet" | "tap" | "lance" | "strike" | "corner" | "ding" | "bellfall" | "kick"
        ))
        .then_some(by_damage)
    }

    fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        let t = p.fx_clock(t);
        self.scenes().iter().any(|s| s.hides_hp(kk == self.k, t))
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        Ricochet::shake(e).or_else(|| self.scenes().iter().find_map(|s| s.shake(e)))
    }

    fn rope(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.kind == "slam" {
            return Some(0.9);
        }
        self.scenes().iter().find_map(|s| s.rope(e))
    }

    fn light(&self, p: &PictureCtx, l: &mut Lights, t: f64) {
        if t < p.show.grid.t_fight {
            return;
        }
        self.rooster.light(l, t);
        let t = p.fx_clock(t);
        for (q, k) in self.rico.flashes(t) {
            l.point(world(q, 0.5), SKY.map(|c| c / 255.0 * 1.5 * k), 1.0);
        }
        for s in self.scenes() {
            s.light(p, l, t);
        }
    }

    fn shadows_free(&self, p: &PictureCtx, f: &FrameCtx<'_>, spot: V3) -> Vec<Vec<(f64, f64)>> {
        let t = p.fx_clock(f.t);
        let mut out = Vec::new();
        let st = &f.fs[self.k];
        if st.vis && !st.shattered && self.has_stick(t) {
            out.extend(self.stick.shadow(st, spot, t));
        }
        if self.rooster.on(f.t) {
            out.push(self.rooster.shadow(spot, f.t));
        }
        if f.t >= p.show.grid.t_fight {
            out.extend(
                self.rico
                    .plates(t)
                    .iter()
                    .filter(|q| q.1.up > 0.9)
                    .map(|q| q.1.shadow(spot)),
            );
            for s in self.scenes() {
                out.extend(s.shadows(p, f, spot, t));
            }
        }
        out
    }

    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if c.t >= p.show.grid.t_fight {
            let t = p.fx_clock(c.t);
            self.rico.canvas(p, ic, c, t);
            for s in self.scenes() {
                s.canvas(p, ic, c, t);
            }
        }
    }

    fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], _ic: &[V3], c: &CanvasCtx<'_>) {
        if c.t >= p.show.grid.t_fight {
            let t = p.fx_clock(c.t);
            self.rico.paint(p, col, c, t);
            for s in self.scenes() {
                s.paint(p, col, c, t);
            }
        }
    }

    fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        if f.in_fight {
            let t = p.fx_clock(f.t);
            let st = &f.fs[self.k];
            self.rico.overlay(f, arr, t, st.p, st.lift);
            for s in self.scenes() {
                s.overlay(p, f, arr, t);
            }
        }
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let t = p.fx_clock(f.t);
        let mut out: Vec<(f64, Payload)> = Vec::new();
        let st = &f.fs[self.k];
        if st.vis && !st.shattered && self.has_stick(t) {
            // right behind its own ball
            let deep = |b: &BallState| {
                let h = b.paint_h.unwrap_or(R + b.lift);
                f.cam.depth(&[to_world(b.p[0], b.p[1], h)])[0] - b.air_bias + 0.02
            };
            let foe = &f.fs[1 - self.k];
            let mut z = deep(st);
            if let Some(b) = self.stick.landing(t) {
                // in front of what its head comes down on
                let on = (b.bar).map_or(deep(foe), |i| self.rico.bar_depth(f.cam, i, t));
                z = z.min(on - 0.08);
            } else if self.stick.over(st, foe.p, t) {
                z = z.max(deep(foe));
            }
            out.push((z, Box::new(Item::Stick(z))));
        }
        if f.t >= p.show.grid.t_fight {
            for (i, q) in self.rico.plates(t) {
                out.push((q.depth(f.cam), Box::new(Item::Bar(i))));
            }
            for (j, s) in self.scenes().iter().enumerate() {
                for (z, id) in s.items(p, f, t) {
                    out.push((z, Box::new(Item::Scene(j, id))));
                }
            }
        }
        out
    }

    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let t = p.fx_clock(f.t);
        match payload.downcast_ref::<Item>() {
            Some(Item::Bar(i)) => {
                if let Some((_, q)) = self.rico.plates(t).into_iter().find(|q| q.0 == *i) {
                    q.draw(p, f, fr);
                }
            }
            Some(Item::Stick(z)) => self.stick.draw(p, f, fr, &f.fs[self.k], *z, t),
            Some(Item::Scene(j, id)) => self.scenes()[*j].draw(p, f, fr, *id, t),
            None => {}
        }
    }

    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        if f.in_fight {
            let t = p.fx_clock(f.t);
            self.rico.over(f, fr, arr, t);
            self.stick.head_over(arr, f.cam, &f.fs[self.k], t);
            for s in self.scenes() {
                s.over(p, f, fr, arr, depth, t);
            }
        }
    }

    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if let Some(d) = drawn.iter().find(|d| d.k == self.k) {
            let st = &f.fs[self.k];
            let r = |k: Option<f64>| d.rp * k.unwrap_or(1.0) + 1.3;
            self.rooster.after(p, f, img, (d.s, (r(st.sx), r(st.sy))));
        }
        if f.in_fight {
            let t = p.fx_clock(f.t);
            self.rico.strike.flash(img, f.cam, t);
            if self.stick.landing(t).is_some_and(|b| b.bar.is_none()) {
                self.stick.head_over(img, f.cam, &f.fs[self.k], t);
            }
            self.rico.strike.words(img, p, f.cam, t);
            for s in self.scenes() {
                s.after(p, f, img, drawn, t);
            }
        }
    }

    fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, depth: &Img<f32>) -> Vec<usize> {
        if !f.in_fight {
            return Vec::new();
        }
        self.rico.strike.in_front(depth.w, depth.h, f.cam, p.fx_clock(f.t))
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
            "bar" => (0.2, 0.055, BAR),
            "wood" => (0.13, 0.05, WOOD),
            _ => (0.05, 0.05, BRASS),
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
