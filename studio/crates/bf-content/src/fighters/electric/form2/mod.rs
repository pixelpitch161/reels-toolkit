//! ELECTRIC, form 2: THE ONE WHO NEVER LOOKS BACK. A ball in sunglasses with the guitar's own neck over its shoulder. It sticks
//! a lightning bolt on its enemy like a fuse, turns its back, and does not look at the thunder. Its fight is
//! `bf_sim::brain::electric`; all that is drawn here comes from that brain's events ([`story`]) and from the times both read
//! ([`bf_core::thunder`]).
//!
//! Who stands in front of whom is here; how the Electric holds itself is in [`man`], the lightning in [`art`], the standard
//! attack in [`wait`].

use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W, ease};
use bf_picture::img::Img;
use bf_picture::look::{FrameCtx, GlassPx, Payload, Phase, Pic, Tint};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::sprite::{Mesh, render_sprite};

mod art;
mod finale;
mod ink;
mod man;
mod panel;
mod scene;
mod split;
mod square;
mod stilts;
pub(crate) mod story;
mod wait;

use finale::{End, Walk};
use ink::{BONE, Pen};
use man::{Cable, Glasses, Stance};
use scene::{Ball, Scene};
use story::{Story, does, doing};

/// What it hands the painter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    /// What lies on the floor, the light of a thunder on it, the cable.
    Floor,
    /// The burst and the stroke that runs up from it: behind both fighters.
    Thunder,
    /// The Electric's neck; its glasses.
    Neck,
    Face,
    /// The bolt in the headstock, or on the enemy.
    Fuse,
    /// The enemy as a black disc.
    Xray,
    /// Its glasses on the floor.
    Lost,
    /// DISTORTION's box, and the cube.
    Wardrobe,
    Dice,
    /// GUITAR SMASH's guitar, what is left of it, the strings, what comes out of the sky.
    Guitar,
    Broken,
    Strings,
    Sky,
    /// One of TAPPING's legs.
    Leg(usize),
    Over,
}

/// The look of the second form.
#[derive(Clone, Debug, Default)]
pub(super) struct Man {
    k: usize,
    st: Story,
    cable: Cable,
    /// The guitar's body, in line with the neck outside.
    body: Option<Mesh>,
    paint: split::Paint,
    /// How its fight ends.
    end: Option<End>,
}

impl Man {
    /// Reads fighter `k`'s fight, if it is one of this form's.
    pub(super) fn read(p: &PictureCtx, k: usize) -> Option<Box<Man>> {
        let g = &p.show.grid;
        let mut st = Story::of(&p.rec, k, g.t_fight, g.beat);
        if !p.bold || st.poses.is_empty() {
            return None;
        }
        st.over = p.t_ko + 1e-6;
        let mut m = Man {
            k,
            cable: Cable::default(),
            body: Some(man::body_of(&p.meshes[k])),
            paint: split::Paint::of(&p.meshes[k]),
            st,
            end: None,
        };
        if p.t_ko.is_finite() {
            // (from where both are drawn in the last moment)
            let from = [k, 1 - k].map(|kk| m.ball_at(p, kk, p.t_ko).place(p.p_ko[kk]));
            m.end = End::plan(p, k, from, m.at(p, p.t_ko, |s| wait::soot(s)));
        }
        m.cable = Cable::of(p, k, &m.st, m.end.as_ref());
        m.st.bolts.extend(m.end.as_ref().and_then(End::bolt));
        Some(Box::new(m))
    }

    fn scene<'a>(&'a self, p: &'a PictureCtx, f: &'a FrameCtx<'a>) -> Scene<'a> {
        let (me, foe) = (&f.fs[self.k], &f.fs[1 - self.k]);
        Scene {
            p,
            f: Some(f),
            cam: f.cam,
            k: self.k,
            t: p.fx_clock(f.t),
            beat: p.show.grid.beat,
            st: &self.st,
            paint: self.paint,
            me: me.p,
            foe: foe.p,
            me_z: me.lift,
            foe_z: foe.lift,
            rt: f.t,
            end: self.end(p, f.t),
        }
    }

    /// How it ends, once it has.
    fn end(&self, p: &PictureCtx, t: f64) -> Option<&End> {
        self.end.as_ref().filter(|_| t >= p.t_hs)
    }

    fn walk(&self, p: &PictureCtx, t: f64) -> Option<&Walk> {
        match self.end(p, t) {
            Some(End::Won(w)) => Some(w),
            _ => None,
        }
    }

    /// Whether it shows the beaten enemy's end itself.
    pub(super) fn takes_ko(&self) -> bool {
        matches!(self.end, Some(End::Won(_)))
    }

    /// The jolts of its end, `(t, px)`, told once: with its first event.
    pub(super) fn jolts(&self, e: &Event) -> Vec<(f64, f64)> {
        let first = self.st.poses.first().is_some_and(|q| q.t == e.t);
        match &self.end {
            Some(end) if first && e.kind == "el_pose" && e.who() == Some(self.k) => end.jolts(self.st.beat),
            _ => Vec::new(),
        }
    }

    /// How ball `kk` is drawn at `t` (up to the K.O., the effects' clock is the picture's).
    fn ball_at(&self, p: &PictureCtx, kk: usize, t: f64) -> Ball {
        let cam = p.camera(t);
        let s = Scene {
            p,
            f: None,
            cam: &cam,
            k: self.k,
            t,
            beat: p.show.grid.beat,
            st: &self.st,
            paint: self.paint,
            me: scene::was(p, self.k, t),
            foe: scene::was(p, 1 - self.k, t),
            me_z: 0.0,
            foe_z: 0.0,
            rt: t,
            end: None,
        };
        if kk == self.k { self.me(&s) } else { self.foe(&s) }
    }

    fn me(&self, s: &Scene<'_>) -> Ball {
        let pose = self.st.pose(s.t);
        // a small hop with every step
        let hop = 2.0 * (4.0 * pose.step * (1.0 - pose.step)).max(0.0);
        let mut b = Ball::up(pose.me_z);
        b.off = (0.0, hop);
        // everything shakes at a thunder but the one who does not care
        if self.st.boom(s.t).is_some_and(|x| s.t - x.t < 0.5 && !x.on_me) {
            let (dx, dy) = s.p.shk.offset(s.t);
            b.off = (b.off.0 - dx, b.off.1 + dy);
        }
        if pose.doing == doing::CUBE {
            b = square::me(s, b);
        }
        if pose.doing == doing::LEGS {
            b = stilts::me(s, b);
        }
        if pose.doing == doing::SMASH {
            b = split::me(s, b);
        }
        b
    }

    fn foe(&self, s: &Scene<'_>) -> Ball {
        let pose = self.st.pose(s.t);
        match pose.does {
            does::BOX | does::CUBE => Ball::gone(),
            does::OVER | does::IN_IT => split::foe(s, Ball::up(pose.foe_z)),
            does::BETWEEN | does::SAT_ON => stilts::foe(s, Ball::up(pose.foe_z)),
            _ => {
                let (off, sy) = wait::frets(s);
                Ball {
                    off,
                    sy,
                    sx: 2.0 - sy,
                    ..Ball::up(pose.foe_z)
                }
            }
        }
    }

    pub(super) fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, gl: f64) {
        if phase == Phase::Rev {
            return;
        }
        let b = if t < p.t_hs {
            self.ball_at(p, kk, t.min(p.t_ko))
        } else {
            if let Some(w) = self.walk(p, t) {
                self.walks(p, w, kk, st, t, gl);
            }
            return;
        };
        if b.hidden {
            st.vis = false;
            return;
        }
        let (q, h) = b.place(st.p);
        st.p = q;
        st.lift = st.lift.max(h);
        if (b.sx - 1.0).abs() > 1e-3 || (b.sy - 1.0).abs() > 1e-3 {
            st.sx = Some(b.sx);
            st.sy = Some(b.sy);
        }
        st.scale *= b.scale;
        st.air_bias = st.air_bias.max(b.near);
    }

    /// Both after a won fight; `gl` how far the ring has brought them home for the next one.
    fn walks(&self, p: &PictureCtx, w: &Walk, kk: usize, st: &mut BallState, t: f64, gl: f64) {
        let beat = self.st.beat;
        if kk != self.k {
            if t >= p.show.grid.t_glide - 0.12 {
                return;
            }
            st.vis = false;
            let Some((q, b)) = w.foe(t, beat) else { return };
            (st.p, st.lift) = b.place(q);
            (st.vis, st.scale, st.glow) = (true, 1.0, 0.0);
            (st.sx, st.sy) = (Some(b.sx), Some(b.sy));
            return;
        }
        // (the ring's own way to the middle is taken out)
        let (q, b) = w.me(t, beat);
        let (q, h) = b.place(q);
        let u = ease((t - p.t_hs) / 1.8);
        for (i, v) in st.p.iter_mut().enumerate() {
            *v += (q[i] - p.p_ko[kk][i] * (1.0 - u)) * (1.0 - gl);
        }
        st.lift = st.lift.max(h * (1.0 - gl));
    }

    /// The guitar stands upright in its ball, for its neck goes on outside.
    pub(super) fn roll(&self, kk: usize, roll: f64) -> f64 {
        if kk == self.k { 0.0 } else { roll }
    }

    pub(super) fn sprite(&self, r: u32) -> Option<Img<u8>> {
        self.body.as_ref().map(|m| render_sprite(m, r, 0.0, 0.0))
    }

    // -------------------------------------------------------------- the balls themselves

    /// A scene without a frame: enough for what depends only on the time.
    fn at<T>(&self, p: &PictureCtx, t: f64, f: impl FnOnce(&Scene<'_>) -> T) -> T {
        let cam = p.camera(t);
        let tc = p.fx_clock(t);
        f(&Scene {
            p,
            f: None,
            cam: &cam,
            k: self.k,
            t: tc,
            beat: p.show.grid.beat,
            st: &self.st,
            paint: self.paint,
            me: scene::was(p, self.k, tc),
            foe: scene::was(p, 1 - self.k, tc),
            me_z: 0.0,
            foe_z: 0.0,
            rt: t,
            end: self.end(p, t),
        })
    }

    fn soot(&self, p: &PictureCtx, t: f64) -> f64 {
        if t < p.show.grid.t_fight {
            return 0.0;
        }
        if t >= p.t_hs {
            return self
                .walk(p, t)
                .filter(|_| t < p.show.grid.t_reassemble)
                .map_or(0.0, |w| w.soot(t, self.st.beat));
        }
        self.at(p, t, |s| wait::soot(s))
    }

    /// The enemy's glass goes black from below.
    pub(super) fn ball_glass(&self, p: &PictureCtx, kk: usize, t: f64, px: &GlassPx, inner: &mut V3) {
        if kk == self.k {
            return;
        }
        wait::blacken(self.soot(p, t), px.dx, px.dy, px.x, inner);
    }

    /// And its instrument turns to bone where the black has reached it.
    pub(super) fn ball_lit<'a>(&'a self, p: &'a PictureCtx, kk: usize, t: f64) -> Option<Tint<'a>> {
        if kk == self.k {
            return None;
        }
        let level = self.soot(p, t);
        (level > 0.02).then(|| -> Tint<'a> {
            Box::new(move |lit: &mut Img<f32>| {
                let (w, h) = (lit.w, lit.h);
                let top = 0.5 * h as f64 + (1.02 - 2.05 * level) * 0.5 * h as f64 / 0.8;
                for y in 0..h {
                    if (y as f64) < top {
                        continue;
                    }
                    for x in 0..w {
                        let q = lit.px_mut(x, y);
                        let lum = (q[0] + q[1] + q[2]) / 3.0;
                        let c = if lum < 62.0 { [150.0, 166.0, 196.0] } else { BONE };
                        q.copy_from_slice(&c.map(|v| v as f32));
                    }
                }
            })
        })
    }

    pub(super) fn ball_after_sprite(
        &self,
        p: &PictureCtx,
        kk: usize,
        t: f64,
        arr: &mut Img<f32>,
        c: (f64, f64),
        r: f64,
    ) {
        if kk != self.k || t < p.show.grid.t_fight || t >= p.show.grid.t_glide {
            return;
        }
        let st = self.at(p, t, |s| man::stance(s));
        man::on_ball(arr, &st, c, r);
    }

    // -------------------------------------------------------------- the painter

    pub(super) fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let s = self.scene(p, f);
        if f.t < p.show.grid.t_fight {
            return Vec::new();
        }
        let (me, foe) = (&f.fs[self.k], &f.fs[1 - self.k]);
        let (mine, its) = (s.ball_deep(self.k), s.ball_deep(1 - self.k));
        let mut out = vec![
            (f64::MAX, Item::Floor),
            (mine.max(its) + 0.05, Item::Thunder),
            (f64::MIN, Item::Over),
        ];
        if me.vis && me.scale > 0.05 {
            out.push((mine + 0.02, Item::Neck));
            out.push((mine - 0.02, Item::Face));
        }
        let held = self.st.bolt(s.t).is_some_and(|q| q.plant.is_none_or(|x| x.t > s.t));
        out.push((
            if held && s.end.is_none() {
                mine - 0.03
            } else {
                its - 0.03
            },
            Item::Fuse,
        ));
        if foe.vis {
            out.push((its - 0.02, Item::Xray));
        }
        if s.end.is_none() {
            out.extend(square::deep(&s).map(|d| (d, Item::Wardrobe)));
            out.extend(square::cube_deep(&s).map(|d| (d, Item::Dice)));
            if s.st.split(s.t).is_some() {
                out.push((mine + 0.03, Item::Guitar));
                out.push((its + 0.04, Item::Strings));
                out.push((its.min(mine) - 0.05, Item::Broken));
                out.push((mine + 0.04, Item::Sky));
            }
            let legs = stilts::deep(&s);
            out.extend((0..2).filter_map(|i| legs[i].map(|d| (d, Item::Leg(i)))));
        }
        if let Glasses::Lying(q) = man::stance(&s).glasses {
            out.push((s.deep(q, 0.1), Item::Lost));
        }
        out.into_iter().map(|(d, i)| (d, Box::new(i) as Payload)).collect()
    }

    pub(super) fn draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let Some(&item) = payload.downcast_ref::<Item>() else {
            return;
        };
        let s = self.scene(p, f);
        let mut arr = fr.array();
        self.item(&s, item, &mut Pen::on(&mut arr, p.dark_floor() > 0.5));
        if item == Item::Floor {
            split::tear(&s, &mut arr);
        }
        if let (Item::Floor | Item::Over, Some(w)) = (item, self.walk(p, f.t)) {
            let up = item == Item::Over;
            finale::pieces(&s, w, &mut Pen::on(&mut arr, p.dark_floor() > 0.5), up);
            finale::parts(&s, w, &mut arr, up);
        }
        for (a, b) in arr.data.iter().zip(&mut fr.pil.data) {
            *b = *a as u8;
        }
    }

    fn item(&self, s: &Scene<'_>, item: Item, pen: &mut Pen<'_>) {
        let fights = s.end.is_none();
        let me: Stance = man::stance(s);
        let (won, lost) = match s.end {
            Some(End::Won(w)) => (Some(w), None),
            Some(End::Lost(l)) => (None, Some(l)),
            None => (None, None),
        };
        match item {
            Item::Floor => {
                wait::light(s, pen);
                wait::floor(s, pen);
                square::floor(s, pen);
                stilts::floor(s, pen);
                if fights {
                    stilts::shadow(s, pen);
                    wait::fallen(s, pen);
                }
                if lost.is_none() {
                    wait::long_shadow(s, pen);
                }
                if split::open(s) <= 0.0 {
                    self.cable.draw(s, pen, 1.0);
                }
            }
            Item::Thunder => wait::thunder(s, pen),
            Item::Neck => man::neck(pen, s.me_px(), &me, s.size(s.me)),
            Item::Face => {
                man::face(s, pen, &me);
                if let Some(w) = won {
                    finale::mirrored(s, w, pen, &me);
                }
            }
            Item::Fuse => match won {
                Some(w) => finale::fuse(s, w, pen),
                None if fights => wait::fuses(s, pen, &me),
                None => {}
            },
            Item::Xray => wait::xray(s, pen),
            Item::Wardrobe => square::wardrobe(s, pen),
            Item::Dice => square::dice(s, pen),
            Item::Leg(i) => stilts::leg(s, pen, i),
            Item::Guitar => split::guitar(s, pen, &self.paint),
            Item::Broken => split::broken(s, pen, &self.paint),
            Item::Strings => split::strings(s, pen),
            Item::Sky => split::sky(s, pen),
            Item::Lost => man::loose(s, pen, me.glasses),
            Item::Over => {
                wait::debris(s, pen);
                if let Some(w) = won {
                    finale::late(s, w, pen);
                }
                if let Some(l) = lost.filter(|_| me.glasses == Glasses::Worn) {
                    finale::worn(s, l, pen);
                }
                if fights {
                    wait::slams(s, pen);
                    square::over(s, pen);
                    stilts::over(s, pen);
                }
                if let Glasses::Flying(..) = me.glasses {
                    man::loose(s, pen, me.glasses);
                }
            }
        }
    }

    /// Its things that stand in front of a health ring.
    pub(super) fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<usize> {
        if f.t < p.show.grid.t_fight || f.t >= p.t_hs {
            return Vec::new();
        }
        let s = self.scene(p, f);
        let edge = p.dark_floor() > 0.5;
        let mut out = Vec::new();
        let (me, foe) = (&f.fs[self.k], &f.fs[1 - self.k]);
        let nearer = foe.vis && s.ball_deep(1 - self.k) < s.ball_deep(self.k);
        if me.vis && me.scale > 0.05 {
            let mut seen = Vec::new();
            self.item(&s, Item::Face, &mut Pen::noting(&mut seen, edge));
            // (what the other ball covers stays covered)
            let (c, r) = (s.foe_px(), 30.0 * s.size(s.foe));
            out.extend(seen.into_iter().filter(|&i| {
                let (x, y) = ((i % W) as f64 + 0.5 - c.0, (i / W) as f64 + 0.5 - c.1);
                !nearer || x * x + y * y > r * r
            }));
        }
        if me.vis && me.scale > 0.05 && nearer_me(me, foe, &s, self.k) {
            // its neck over the enemy, but behind its own ball
            let mut seen = Vec::new();
            self.item(&s, Item::Neck, &mut Pen::noting(&mut seen, edge));
            let (c, r) = (s.me_px(), 30.0 * s.size(s.me));
            out.extend(seen.into_iter().filter(|&i| {
                let (x, y) = ((i % W) as f64 + 0.5 - c.0, (i / W) as f64 + 0.5 - c.1);
                x * x + y * y > r * r
            }));
        }
        let stands = |d: Option<f64>, kk: usize| d.is_some_and(|d| f.fs[kk].vis && d < s.ball_deep(kk));
        let (w, d) = (square::deep(&s), square::cube_deep(&s));
        let l = stilts::deep(&s);
        for (item, there) in [
            (Item::Fuse, true),
            (Item::Xray, foe.vis),
            (Item::Wardrobe, stands(w, self.k) || stands(w, 1 - self.k)),
            (Item::Dice, stands(d, self.k) || stands(d, 1 - self.k)),
            (Item::Broken, s.st.split(s.t).is_some()),
            (Item::Leg(0), stands(l[0], 1 - self.k)),
            (Item::Leg(1), stands(l[1], 1 - self.k)),
            (Item::Over, true),
        ] {
            if !there {
                continue;
            }
            self.item(&s, item, &mut Pen::noting(&mut out, edge));
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// One of the parts it falls into.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn shard(
        &self,
        p: &PictureCtx,
        arr: &mut Img<f32>,
        cam: &Cam,
        kind: &str,
        pos: V3,
        rot: f64,
        size: f64,
        curl: f64,
    ) {
        let c = ink::px(cam, [pos[0], pos[2]], pos[1]);
        finale::shard(
            &mut Pen::on(arr, p.dark_floor() > 0.5),
            &self.paint,
            kind,
            c,
            rot,
            size,
            curl,
        );
    }

    /// GUITAR SMASH's dark: over the finished picture, under the health rings and the numbers.
    pub(super) fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>) {
        if f.t < p.show.grid.t_fight {
            return;
        }
        let s = self.scene(p, f);
        if let Some(End::Lost(l)) = s.end {
            return finale::far_flash(&s, l, img);
        }
        if s.end.is_some() || s.st.split(s.t).is_none() {
            return;
        }
        let edge = p.dark_floor() > 0.5;
        // what is its own light, but for what a ball covers of it
        let mut lit = vec![false; W * H];
        let covered = |lit: &mut Vec<bool>, kk: usize| {
            let (c, q) = if kk == self.k {
                (s.me_px(), s.me)
            } else {
                (s.foe_px(), s.foe)
            };
            let r = 23.5 * s.size(q);
            if f.fs[kk].vis {
                for (i, v) in lit.iter_mut().enumerate() {
                    let (x, y) = ((i % W) as f64 + 0.5 - c.0, (i / W) as f64 + 0.5 - c.1);
                    *v &= x * x + y * y > r * r;
                }
            }
        };
        let note = |lit: &mut Vec<bool>, item: Item| {
            let mut seen = Vec::new();
            self.item(&s, item, &mut Pen::noting(&mut seen, edge));
            for i in seen {
                lit[i] = true;
            }
        };
        for item in [Item::Thunder, Item::Strings] {
            note(&mut lit, item);
        }
        covered(&mut lit, 1 - self.k);
        for item in [Item::Guitar, Item::Sky, Item::Neck] {
            note(&mut lit, item);
        }
        covered(&mut lit, self.k);
        for item in [Item::Xray, Item::Broken, Item::Face, Item::Over] {
            note(&mut lit, item);
        }
        split::dark(&s, img, &lit, edge);
    }

    pub(super) fn ring_split(&self, p: &PictureCtx, t: f64) -> Option<(f64, f64)> {
        if t < p.show.grid.t_fight || t >= p.t_hs {
            return None;
        }
        self.at(p, t, |s| {
            let o = split::open(s);
            (o > 0.0).then(|| split::halves(s))
        })
    }

    /// The engine's own shadow is left out where a ball is not over the floor.
    pub(super) fn shadow_off(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        if t < p.show.grid.t_fight || t >= p.t_hs {
            return false;
        }
        let pose = self.st.pose(p.fx_clock(t));
        if kk == self.k {
            pose.doing == doing::LEGS && pose.me_z > 0.8
        } else {
            matches!(pose.does, does::OVER | does::IN_IT)
        }
    }

    /// Whether something of its stands over a ball's number.
    pub(super) fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        if t >= p.t_hs {
            return kk != self.k && t < p.show.grid.t_glide && self.takes_ko();
        }
        t >= p.show.grid.t_fight && self.at(p, t, |s| square::covers(s, kk))
    }

    // -------------------------------------------------------------- the ring and the arena

    pub(super) fn shake(&self, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        Some(match e.kind.as_str() {
            "el_thunder" if e.i(7) == 1 => 3.4,
            "el_thunder" => 2.4,
            "el_slam" => 0.9,
            "ela_clank" => 1.8,
            "ela_self" => 1.4,
            "ela_edge" | "ela_whump" => 1.1,
            "ela_pop" => 1.6,
            "elb_tap" => 0.7,
            "elb_sit" => 2.4,
            "elc_smash" => 4.0,
            "elc_string" => 0.8,
            "elc_clap" => 4.2,
            _ => return None,
        })
    }

    pub(super) fn rope(&self, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "el_thunder" => Some(0.8),
            "el_slam" | "ela_pop" => Some(1.0),
            "ela_clank" => Some(0.5),
            "elb_sit" => Some(0.7),
            "elc_smash" | "elc_clap" => Some(1.2),
            _ => None,
        }
    }
}

/// The second form on the VS card, before there is a fight.
#[derive(Clone, Debug)]
pub(super) struct Card {
    body: Mesh,
    paint: split::Paint,
}

impl Card {
    pub(super) fn of(m: &Mesh) -> Card {
        Card {
            body: man::body_of(m),
            paint: split::Paint::of(m),
        }
    }

    pub(super) fn sprite(&self, r: u32) -> Img<u8> {
        render_sprite(&self.body, r, 0.0, 0.0)
    }

    pub(super) fn worn(&self, r: f64) -> [Img<u8>; 2] {
        panel::worn(r, &self.paint)
    }
}

pub(super) use panel::{FRAMES as WALL_FRAMES, across, seen_through, wall};

/// The parts it falls into when it has lost.
pub(super) fn shards() -> Vec<String> {
    finale::shards()
}

/// Whether a hit of this name has the usual star: those that are drawn here in their own way have none.
pub(super) fn pops(how: &str) -> bool {
    matches!(how, "plant" | "foot" | "tip" | "edge" | "string" | "rope_slam")
}

/// Whether the Electric's ball is painted over the enemy's.
fn nearer_me(me: &BallState, foe: &BallState, s: &Scene<'_>, k: usize) -> bool {
    me.vis && foe.vis && s.ball_deep(k) < s.ball_deep(1 - k)
}
