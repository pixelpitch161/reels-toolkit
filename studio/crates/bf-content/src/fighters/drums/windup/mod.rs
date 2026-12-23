//! DRUMS' second form in the picture: THE WIND-UP DRUMMER, a toy monkey with two cymbals and a key in its back. Everything is drawn from its `dk` events
//! (`bf_sim::brain::drumkit`); a fight of its first form has none of them, and nothing here is asked.
//!
//! [`show`] reads the fight, [`monkey`] draws the toy as a [`monkey::Pose`] says, [`act`] says which pose that is, [`foe`] what the claps make of the enemy;
//! [`empty`], [`hat`] and [`applause`] are its specials, [`ends`] what comes before the bell and after the K.O., [`panel`] its VS card.

use std::sync::OnceLock;

use bf_core::event::Event;
use bf_picture::bold::HitSize;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::W;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Payload, Phase, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};

use crate::fighters::shared::lay::{Lay, P2, Rgb};

mod act;
mod applause;
mod empty;
mod ends;
mod foe;
mod hat;
pub(crate) mod monkey;
mod show;

use show::Show;

/// The light rim round it on a floor that is as dark as its edge.
const RIM: Rgb = [255, 226, 180];

/// One of its things among the balls.
struct Item(Lay, f64);

/// The toy on one frame: what is behind its ball, and what is before it.
struct Drawn {
    back: Lay,
    front: Lay,
    /// What is to be seen of the giant behind the ring, once the ropes are drawn.
    giant: OnceLock<Option<Lay>>,
}

/// Everything of the second form, for one fight.
#[derive(Clone, Debug)]
pub(super) struct Windup {
    show: Show,
}

/// How deep a ball is among the others.
fn deep(cam: &Cam, st: &BallState) -> f64 {
    let h = st.paint_h.unwrap_or(R + st.lift);
    cam.depth(&[to_world(st.p[0], st.p[1], h)])[0] - st.air_bias
}

impl Windup {
    /// The second form's show for fighter `k`, if it fights in that form.
    pub fn read(p: &PictureCtx, k: usize) -> Option<Windup> {
        let mine = p.cfg[k].name == "DRUMS" && super::when::second_form(&p.rec.events, k);
        mine.then(|| Windup { show: Show::read(p, k) })
    }

    fn mine(&self, k: usize) -> bool {
        k == self.show.k
    }

    // ------------------------------------------------------------ the balls

    pub fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, gl: f64) {
        let t = p.fx_clock(t);
        ends::state(&self.show, self.mine(kk), st, t, phase, gl);
        if self.mine(kk) {
            if !st.vis {
                return;
            }
            let b = act::body(&self.show, t);
            st.lift = b.lift;
            st.sx = Some(b.sx);
            st.sy = Some(b.sy);
            st.paint_h = Some(R);
            return;
        }
        if phase != Phase::Fight {
            return;
        }
        if let Some(z) = self.show.height(1, t) {
            st.lift = st.lift.max(z);
        }
        foe::state(&self.show, st, t);
        empty::state(&self.show, st, t);
        hat::state(&self.show, st, t);
    }

    /// How the kit in its ball is turned: with it, when it lies on its back.
    pub fn roll(&self, p: &PictureCtx, kk: usize, t: f64) -> f64 {
        if self.mine(kk) {
            (act::body(&self.show, p.fx_clock(t)).deg / 8.0).round() * 8.0
        } else {
            0.0
        }
    }

    /// Whether it shows the end of an enemy it has beaten itself: what is left of that is a cymbal.
    pub fn takes_ko(&self) -> bool {
        true
    }

    // ------------------------------------------------------------ its things among the balls

    /// Its toy on this frame, drawn once.
    fn toy<'a>(&self, p: &PictureCtx, f: &'a FrameCtx<'_>) -> &'a Drawn {
        let any = f.memo[self.show.k].get_or_init(|| {
            let t = p.fx_clock(f.t);
            let now = act::now(p, &self.show, f, t);
            let held = foe::held(&self.show, t);
            let between = if held { foe::draw(p, &self.show, f, t) } else { None };
            let [mut back, mut front] = now.pose.draw(now.c, now.s, between.as_ref());
            hat::tiny(p, &self.show, f, t, &now, &mut front);
            ends::things(p, &self.show, f, t, &now, [&mut back, &mut front]);
            if p.dark_floor() > 0.0 {
                back.edge(1, RIM);
                front.edge(1, RIM);
            }
            Box::new(Drawn {
                back,
                front,
                giant: OnceLock::new(),
            })
        });
        any.downcast_ref::<Drawn>().expect("nobody else writes its memo")
    }

    /// How deep what is behind its ball is, and what is before it: with the enemy in its hands it is in front of them too.
    fn depths(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> (f64, f64) {
        let t = p.fx_clock(f.t);
        let z = deep(f.cam, &f.fs[self.show.k]);
        let foe = deep(f.cam, &f.fs[1 - self.show.k]);
        let near = foe::held(&self.show, t)
            || self.show.clap(t, 0.3).is_some() || self.show.arming(t).is_some_and(|a| a.clap - t < 0.1);
        let front = if near { (z - 0.01).min(foe - 0.02) } else { z - 0.01 };
        (z + 0.02, front)
    }

    pub fn items_ball(&self, p: &PictureCtx, f: &FrameCtx<'_>, st: &BallState) -> Vec<(f64, Payload)> {
        if st.shattered || !st.vis {
            return Vec::new();
        }
        let toy = self.toy(p, f);
        let (back, front) = self.depths(p, f);
        [(&toy.back, back), (&toy.front, front)]
            .into_iter()
            .map(|(l, z)| (z, Box::new(Item(l.clone(), z)) as Payload))
            .collect()
    }

    pub fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let t = p.fx_clock(f.t);
        let show = &self.show;
        let mut out: Vec<(f64, Lay)> = Vec::new();
        let (me, foe) = (&f.fs[show.k], &f.fs[1 - show.k]);
        let z = deep(f.cam, foe);
        if let Some(l) = foe::bang(show, f, t) {
            out.push((z.max(deep(f.cam, me)) + 0.05, l));
        }
        if !foe::held(show, t)
            && let Some(l) = foe::draw(p, show, f, t)
        {
            out.push((z, l));
        }
        if let Some(l) = empty::bang(show, f, t) {
            out.push((z.max(deep(f.cam, me)) + 0.05, l));
        }
        if let Some(l) = ends::flies(p, show, f, t) {
            out.push((z.min(deep(f.cam, me)) - 0.05, l));
        }
        if let Some(l) = hat::bang(show, f, t) {
            out.push((z.max(deep(f.cam, me)) + 0.05, l));
        }
        if let Some(l) = empty::crown(show, f, t) {
            out.push((z - 0.03, l));
        }
        if let Some((q, l)) = empty::runs(show, f, t) {
            out.push((f.cam.depth(&[to_world(q[0], q[1], R)])[0].min(z - 0.02), l));
        }
        if let Some((q, l)) = foe::hoop(show, f, t) {
            out.push((f.cam.depth(&[to_world(q[0], q[1], R)])[0], l));
        }
        out.into_iter()
            .map(|(z, l)| (z, Box::new(Item(l, z)) as Payload))
            .collect()
    }

    pub fn draw_item(&self, fr: &mut Frame, payload: &Payload) {
        if let Some(Item(l, z)) = payload.downcast_ref::<Item>() {
            l.on_frame(fr, *z);
        }
    }

    pub fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let t = p.fx_clock(f.t);
        applause::floor(&self.show, f, t, arr);
        hat::floor(&self.show, f, t, arr);
        foe::floor(&self.show, f, t, arr);
        empty::floor(&self.show, f, t, arr);
    }

    pub fn canvas_hidden(&self, _p: &PictureCtx, _c: &CanvasCtx<'_>) -> bool {
        false
    }

    pub fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &Img<f32>) {
        let t = p.fx_clock(f.t);
        self.toy(p, f)
            .giant
            .get_or_init(|| applause::before_all(&self.show, f, t, arr));
    }

    pub fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, _drawn: &[DrawnBall]) {
        let t = p.fx_clock(f.t);
        if let Some(l) = self.toy(p, f).giant.get().and_then(Option::as_ref) {
            l.on(img, 0.9);
        }
        for l in foe::over(&self.show, f, t)
            .into_iter()
            .chain(empty::over(&self.show, f, t))
            .chain(hat::over(&self.show, f, t))
            .chain(applause::over(p, &self.show, f, t))
            .chain(ends::over(&self.show, f, t))
        {
            l.on(img, 1.0);
        }
    }

    pub fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        let t = p.fx_clock(t);
        let mine = self.mine(kk);
        !mine && empty::hides(&self.show, t) || mine && ends::hides(&self.show, t) || applause::hides(&self.show, mine, t)
    }

    /// What is in the enemy's glass, over its instrument.
    pub fn in_glass(&self, p: &PictureCtx, kk: usize, st: &BallState, t: f64, arr: &mut Img<f32>, s: P2, rp: f64) {
        if !self.mine(kk) {
            let t = p.fx_clock(t);
            empty::head(&self.show, t, arr, s, rp, st.sx.unwrap_or(1.0), st.sy.unwrap_or(1.0));
        }
    }

    /// Its head, its arms and its cymbals pass in front of the HP rings.
    pub fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, depth: &Img<f32>) -> Vec<usize> {
        let st = &f.fs[self.show.k];
        let t = p.fx_clock(f.t);
        let mut out = hat::covers(&self.show, f, t);
        out.extend(applause::covers(p, &self.show, f, t));
        if !st.vis || st.shattered {
            return out;
        }
        let toy = self.toy(p, f);
        let (back, front) = self.depths(p, f);
        for (l, z) in [(&toy.back, back), (&toy.front, front)] {
            out.extend(
                l.covers()
                    .into_iter()
                    .filter(|&i| depth.px(i % W, i / W)[0] >= z as f32 - 1e-3),
            );
        }
        out
    }

    /// Its standard attack has a name too: on its side's banner, once, as it claps for the first time (not when one of its specials has the banner).
    pub fn banner(&self, p: &PictureCtx) -> Vec<(f64, f64, String)> {
        const LONG: f64 = 1.6;
        let free = |t: f64| {
            !p.show.caps_ability[self.show.k]
                .iter()
                .any(|c| c.t0 - 1.0 < t + LONG && t < c.t1 + 0.1)
        };
        let first = self.show.claps.iter().map(|c| c.t).find(|&t| free(t));
        first.map_or_else(Vec::new, |t| vec![(t, t + LONG, "CLAP TRAP".to_string())])
    }

    // ------------------------------------------------------------ what its events do to the rest of the picture

    pub fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "dk_clap" => Some(match e.i(7) {
                0 => 0.0,
                1 | 2 => 1.8,
                _ => 1.1,
            }),
            "dk_stamp" => Some(0.9),
            "dk_topple" => Some(1.4),
            "dka_snap" => Some(if e.i(6) != 0 { 2.4 } else { 0.8 }),
            "dkb_hit" => Some(1.6),
            "dkb_boom" => Some(3.2),
            "dkc_crash" => Some(4.0),
            _ => None,
        }
    }

    pub fn hit_size(&self, e: &Event, by_damage: HitSize) -> Option<HitSize> {
        // (what it does itself has a star of its own, behind the enemy: one on top would hide what the cymbals have between them)
        (!matches!(
            e.s(7),
            "clap" | "soap" | "hat" | "bat" | "stamp" | "round" | "plop" | "tiny" | "snap" | "pop" | "stroke" | "tap" | "boom" | "crash"
        ))
        .then_some(by_damage)
    }

    pub fn canvas_paint(&self, _p: &PictureCtx, _col: &mut [V3], _ic: &[V3], _c: &CanvasCtx<'_>) {}
}

/// Where the ball of `st` is on the screen, and its radius in pixels.
#[allow(dead_code)]
fn ball(cam: &Cam, st: &BallState) -> (P2, f64) {
    (act::screen(cam, st.p, R + st.lift), monkey::RP * act::scale(cam, st))
}
