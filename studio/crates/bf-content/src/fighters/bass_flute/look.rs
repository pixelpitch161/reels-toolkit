//! BASS FLUTE's look: a rain-blue ball with a bass flute through it, long enough to stick out at both ends, and a bowler
//! hat on top. The flute is its umbrella (`kit.rs`); `hold.rs` says how it is held, `track.rs` what it is doing, and one
//! file a move draws the rest.

use std::any::Any;
use std::sync::Arc;

use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::bold::HitSize;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{BallSprite, CanvasCtx, DrawnBall, FrameCtx, Look, Payload, Phase};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::ui::DrawLog;

use super::hold::{self, Held, Lies};
use super::kit::{self, INK, Layer, Sheet, Sprites, outside};
use super::scene::Scene;
use super::track::{Mode, Track};
use super::{cloud, flight, hat, pop, storm, weather, wreck};

/// The flute as it is held now, and drawn: made once a frame.
struct Drawn {
    held: Held,
    flute: Option<Sheet>,
}

/// BASS FLUTE's look.
#[derive(Debug, Default)]
pub struct BassFluteLook {
    /// Its side.
    pub(super) k: usize,
    /// What it does, read off the fight's events.
    pub(super) tr: Track,
    /// Its flute at every size and turn.
    sprites: Arc<Sprites>,
}

impl BassFluteLook {
    fn scene<'a>(
        &'a self,
        p: &'a PictureCtx,
        cam: &'a Cam,
        t: f64,
        me: &'a BallState,
        foe: &'a BallState,
    ) -> Scene<'a> {
        Scene {
            p,
            k: self.k,
            tr: &self.tr,
            sprites: &self.sprites,
            cam,
            t,
            me,
            foe,
        }
    }

    fn frame<'a>(&'a self, p: &'a PictureCtx, f: &'a FrameCtx<'_>) -> Scene<'a> {
        self.scene(p, f.cam, f.t, &f.fs[self.k], &f.fs[1 - self.k])
    }

    /// How the umbrella is held, and the flute drawn on a sheet of its own; none when its ball is not there.
    fn draw(s: &Scene) -> Option<Drawn> {
        if s.me.shattered || !s.me.vis {
            return None;
        }
        let held = hold::at(s);
        let flute = held.flute.map(|f| {
            let mut sh = Sheet::new();
            f.draw(&mut sh, s.sprites, s.mesh());
            sh.outline(1, INK);
            sh
        });
        Some(Drawn { held, flute })
    }

    /// [`BassFluteLook::draw`] for the frame, made once.
    fn drawn<'a>(&self, s: &Scene, f: &'a FrameCtx<'_>) -> Option<&'a Drawn> {
        let slot: &Box<dyn Any + Send + Sync> = f.memo[self.k].get_or_init(|| Box::new(BassFluteLook::draw(s)));
        slot.downcast_ref::<Option<Drawn>>().and_then(Option::as_ref)
    }

    /// Whether it is the enemy's hit on it, or its own, of kind `how`.
    fn own(&self, e: &Event) -> bool {
        e.who() == Some(self.k)
    }
}

impl Look for BassFluteLook {
    /// Its own panel on the VS card ([`crate::fighters::shared::panels::bass_flute`]).
    fn title_pattern(&self, base: &mut bf_picture::img::RgbF) {
        crate::fighters::shared::panels::bass_flute(base);
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        self.k = k;
        self.tr = Track::read(p, k);
        self.sprites = Arc::new(Sprites::of(&p.meshes[k]));
    }

    // ---------------------------------------------------------------- the balls

    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        let own = kk == self.k;
        match phase {
            Phase::Rev => {
                if own {
                    // a small bow on every other beat
                    let b = p.show.grid.beat_pulse(t, 0.08, 0.16);
                    st.sx = Some(1.0 + 0.03 * b);
                    st.sy = Some(1.0 - 0.05 * b);
                }
            }
            Phase::Fight if t < p.t_ko => {
                let (_, mode) = self.tr.mode(t);
                let mut shape = None;
                match mode {
                    Mode::Cloud(i) => shape = cloud::squash(&self.tr.clouds[i], !own, t),
                    Mode::Flight(i) => {
                        let f = &self.tr.flights[i];
                        flight::shift(f, own, st, t);
                        shape = flight::squash(f, !own, t);
                    }
                    Mode::Storm(i) => {
                        let q = &self.tr.storms[i];
                        if !own {
                            storm::shift(q, st, t);
                        }
                        shape = storm::squash(q, !own, t);
                    }
                    _ => {}
                }
                // a flight that was broken off still has them in the air for a moment
                if let Some(f) = self
                    .tr
                    .flights
                    .iter()
                    .find(|f| f.broke.is_some_and(|b| t >= b && t < b + 0.3))
                {
                    flight::shift(f, own, st, t);
                }
                let shape = shape.or_else(|| pop::squash(&self.tr.pops, !own, t));
                if let Some((x, y)) = shape {
                    st.sx = Some(x);
                    st.sy = Some(y);
                }
            }
            // a crash that ends the fight: the flute still has to come down; and it bows as it lifts its hat
            _ if own && p.win == self.k => {
                let (a, z) = hold::LIFTS;
                if let Some(q) = hold::turn(p, t).filter(|q| (a..z).contains(q)) {
                    let k = kit::ease((q - a) / 0.25) * (1.0 - kit::ease((q - z + 0.35) / 0.25));
                    st.sx = Some(1.0 + 0.07 * k);
                    st.sy = Some(1.0 - 0.1 * k);
                }
                if let Some(f) = self.tr.flights.last()
                    && let Some(up) = flight::sinks(f, p.t_ko, t)
                {
                    st.lift = up;
                    st.air_bias = 0.6;
                }
            }
            _ => {}
        }
    }

    /// The part of the flute inside the ball: the same flute that sticks out of it, cut to the glass.
    fn ball_sprite<'a>(
        &'a self,
        p: &'a PictureCtx,
        kk: usize,
        st: &BallState,
        t: f64,
        rp: f64,
        _yaw: f64,
    ) -> Option<BallSprite<'a>> {
        if kk != self.k {
            return None;
        }
        let cam = p.camera(t);
        let foe = p.fighter(1 - self.k, t);
        let s = self.scene(p, &cam, t, st, &foe);
        let d = BassFluteLook::draw(&s)?;
        let b = s.mine();
        let n = 2 * (rp.ceil().max(1.0) as usize) + 3;
        let mut out = Img::new(n, n, 4);
        if let Some(sh) = &d.flute {
            let (x0, y0) = (b.s.0.round() as i64 - n as i64 / 2, b.s.1.round() as i64 - n as i64 / 2);
            // (the ring draws a sprite a little brighter than it is)
            let k = 1.0 / (1.06 + 0.3 * st.glow) as f32;
            for y in 0..n {
                for x in 0..n {
                    let (px, py) = (x0 + x as i64, y0 + y as i64);
                    if !outside(Some((b.s, rp)), px, py)
                        && let Some(c) = sh.get(px, py)
                    {
                        out.px_mut(x, y)
                            .copy_from_slice(&[(c[0] * k) as u8, (c[1] * k) as u8, (c[2] * k) as u8, 255]);
                    }
                }
            }
        }
        Some(BallSprite {
            sprite: Arc::new(out),
            tint: None,
        })
    }

    /// The enemy gets wet: its glass goes the colour of rain.
    fn ball_tint(&self, _p: &PictureCtx, kk: usize, _st: &BallState, t: f64, col: V3) -> V3 {
        if kk == self.k {
            return col;
        }
        let k = self
            .tr
            .clouds
            .iter()
            .filter(|c| c.t <= t)
            .map(|c| cloud::soaked(c, t))
            .fold(0.0, f64::max);
        kit::mix(col, [40.0, 84.0, 150.0], 0.6 * k)
    }

    /// In the air they are drawn over the ropes.
    fn ball_late(&self, p: &PictureCtx, kk: usize, f: &FrameCtx<'_>, _st: &BallState) -> bool {
        if f.t >= p.t_ko {
            return false;
        }
        match self.tr.mode(f.t).1 {
            Mode::Flight(i) => flight::aloft(&self.tr.flights[i], f.t),
            Mode::Storm(i) => kk != self.k && storm::aloft(&self.tr.storms[i], f.t),
            _ => false,
        }
    }

    fn hides_hp(&self, _p: &PictureCtx, _kk: usize, t: f64) -> bool {
        self.tr.flights.iter().any(|f| f.t <= t && flight::away(f, t))
    }

    fn teleports(&self) -> bool {
        true
    }

    // ---------------------------------------------------------------- the hits

    fn hit_name(&self, _p: &PictureCtx, e: &Event) -> Option<&'static str> {
        (self.own(e) && e.kind == "hit" && e.s(7) == "bigpop").then_some("PARDON ME!")
    }

    /// The rain's ticks do not pop, nor what happens out of the picture.
    fn bold_hit_size(&self, _p: &PictureCtx, e: &Event, by_damage: HitSize) -> Option<HitSize> {
        let unseen = || self.tr.flights.iter().any(|f| f.t <= e.t && flight::away(f, e.t));
        if e.kind == "hit" && (e.s(7) == "rain" || e.s(7) == "clonk" && unseen()) {
            None
        } else {
            Some(by_damage)
        }
    }

    fn spark_big(&self) -> &[&str] {
        &["bigpop", "splash", "crash", "bloom"]
    }

    fn flash_hits(&self) -> &[&str] {
        &["bigpop", "crash", "bloom"]
    }

    fn fringe_hits(&self) -> &[&str] {
        &["bigpop", "crash", "bloom"]
    }

    fn quiet_hits(&self) -> &[&str] {
        &["rain"]
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if !self.own(e) {
            return None;
        }
        match e.kind.as_str() {
            "bf_pop" => Some(match (e.i(8) != 0, e.i(9) != 0) {
                (true, true) => 1.8,
                (true, false) => 0.8,
                (false, true) => 0.9,
                _ => 0.4,
            }),
            "bf_splash" => Some(1.5),
            "bf_clonk" => Some(1.6),
            "bf_crash" => Some(2.6),
            "bf_land" => Some(0.5),
            "bf_wall" => Some(1.6),
            "bf_slam" => Some(1.7),
            "bf_bloom" => Some(2.8),
            _ => None,
        }
    }

    fn rope(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if !self.own(e) {
            return None;
        }
        match e.kind.as_str() {
            "bf_pop" if e.i(8) != 0 => Some(0.9),
            "bf_zip" => Some(0.5),
            "bf_clonk" => Some(1.1),
            "bf_crash" => Some(1.2),
            "bf_slam" | "bf_bloom" => Some(1.3),
            "slam" => Some(0.9),
            _ => None,
        }
    }

    // ---------------------------------------------------------------- the floor

    fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], _ic: &[V3], c: &CanvasCtx<'_>) {
        if c.t >= p.show.grid.t_fight && c.t < p.t_hs {
            weather::canvas(&self.tr, self.k, col, c, p.dark_floor());
        }
    }

    fn paints_hall(&self) -> bool {
        true
    }

    fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        if f.t < p.show.grid.t_fight {
            return;
        }
        let s = self.frame(p, f);
        if f.t >= p.t_hs {
            // the sun, and the crowd under its umbrellas, outlast the fight
            weather::sky(&s, arr);
            weather::sun(&s, arr);
            return;
        }
        for q in self.tr.flights.iter().filter(|q| q.t <= f.t) {
            flight::floor(&s, q, arr);
        }
        pop::floor(&s, arr);
        for q in self.tr.storms.iter().filter(|q| q.t <= f.t) {
            storm::floor(&s, q, arr);
        }
        weather::mirror(&s, arr);
        weather::sky(&s, arr);
        weather::sun(&s, arr);
    }

    // ---------------------------------------------------------------- what stands and flies in the ring

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let s = self.frame(p, f);
        let mut out: Vec<Layer> = Vec::new();
        if let Some(d) = self.drawn(&s, f) {
            if let Some(sh) = &d.flute
                && d.held.lies != Lies::Over
            {
                let z = if d.held.lies == Lies::Under {
                    s.back() + 0.02
                } else {
                    s.own_z() + 0.02
                };
                out.push(Layer::new(z, sh.clone()));
            }
            if let Some(c) = d.held.canopy.as_ref().filter(|_| !d.held.covers) {
                let mut sh = Sheet::new();
                c.draw(&mut sh, s.cam);
                sh.outline(1, INK);
                out.push(Layer::new(d.held.canopy_z.unwrap_or(s.back()), sh));
            }
        }
        if f.t >= p.show.grid.t_fight && f.t < p.t_hs {
            pop::layers(&s, &mut out);
            weather::rain(&s, &mut out);
            for q in self.tr.clouds.iter().filter(|q| q.t <= f.t) {
                cloud::layers(&s, q, &mut out);
            }
            for q in self.tr.flights.iter().filter(|q| q.t <= f.t) {
                flight::layers(&s, q, &mut out);
            }
        }
        if f.t >= p.show.grid.t_fight {
            for q in self
                .tr
                .storms
                .iter()
                .filter(|q| q.t <= f.t && (f.t < p.t_hs || q.bloom.is_some()))
            {
                storm::layers(&s, q, &mut out);
            }
        }
        if s.me.shattered {
            wreck::layers(&s, &mut out);
        }
        if f.t >= p.t_hs && p.win == self.k {
            let mut sh = Sheet::new();
            hold::shaken(&s, &mut sh);
            sh.outline(1, INK);
            out.push(Layer::new(s.front() - 0.05, sh));
        }
        out.into_iter().map(|l| (l.z, Box::new(l) as Payload)).collect()
    }

    fn draw_item(&self, _p: &PictureCtx, _f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        if let Some(l) = payload.downcast_ref::<Layer>() {
            let mut arr = fr.array();
            l.sheet.lay(&mut arr, |x, y| l.keeps(x, y));
            fr.set_array(&arr, None);
        }
    }

    /// Over everything but the numbers: the J that has the enemy by the rim, the hat, the words.
    fn after_post(
        &self,
        p: &PictureCtx,
        img: &mut Img<u8>,
        _log: &mut DrawLog,
        f: &FrameCtx<'_>,
        _drawn: &[DrawnBall],
    ) {
        let s = self.frame(p, f);
        let b = s.mine();
        if let Some(d) = self.drawn(&s, f)
            && d.held.lies == Lies::Over
            && let Some(sh) = &d.flute
        {
            let hole = Some((b.s, b.rp + s.ring()));
            sh.lay_bytes(img, |x, y| outside(hole, x, y));
            if let Some(c) = d.held.canopy.as_ref().filter(|_| d.held.covers) {
                let mut sh = Sheet::new();
                c.draw(&mut sh, s.cam);
                sh.outline(1, INK);
                sh.lay_bytes(img, |x, y| outside(hole, x, y));
            }
        }
        if let Some((at, turn, on, size)) = hat::at(&s) {
            let mut sh = Sheet::new();
            let edge = if p.dark_floor() > 0.0 {
                [120.0, 150.0, 214.0]
            } else {
                INK
            };
            kit::hat(&mut sh, at, turn, size, edge);
            // what stands before its ball stands before its hat
            let e = s.theirs();
            let hole = (on && s.foe.vis && !s.foe.shattered && s.foe_z() < s.own_z()).then_some((e.s, e.rp + s.ring()));
            sh.lay_bytes(img, |x, y| outside(hole, x, y));
        }
        if f.t >= p.show.grid.t_fight && f.t < p.t_hs {
            let mut sh = Sheet::new();
            pop::marks(&s, &mut sh);
            for q in self.tr.clouds.iter().filter(|q| q.t <= f.t) {
                cloud::marks(&s, q, &mut sh);
            }
            for q in self.tr.flights.iter().filter(|q| q.t <= f.t) {
                flight::marks(&s, q, &mut sh);
            }
            for q in self.tr.storms.iter().filter(|q| q.t <= f.t) {
                storm::marks(&s, q, &mut sh);
            }
            sh.lay_bytes(img, |_, _| true);
        }
    }

    // ---------------------------------------------------------------- its K.O.

    /// The scraps of its umbrella (what is left of the rest is `wreck.rs`; the hat comes down by itself).
    fn shards(&self) -> Vec<String> {
        ["blue", "white", "red", "blue", "white", "blue"]
            .map(String::from)
            .to_vec()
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
        curl: f64,
    ) {
        wreck::scrap(arr, cam, kind, pos, rot, size, curl);
    }
}
