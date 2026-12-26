//! The BASS DRUM's second form in the picture: in a drum kit the bass drum is the KICK drum, so it kicks, and the enemy is the ball. Everything
//! is drawn from its `bd` events (`bf_sim::brain::bdrum`); a fight of its first form has none of them, and nothing here is asked.
//!
//! [`show`] reads the fight, [`body`] draws the footballer (legs, boots, face, gloves), [`goal`] the goal, [`play`] a kick's marks, the score and the
//! patches that make a football of the enemy.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use bf_core::event::Event;
use bf_picture::bold::HitSize;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::W;
use bf_picture::img::Img;
use bf_picture::look::{BallSprite, CanvasCtx, DrawnBall, FrameCtx, Payload, Phase, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};
use bf_picture::sprite::render_sprite_padded;

mod body;
pub(super) mod ends;
mod foul;
mod glass;
mod goal;
mod lay;
pub(super) mod panel;
mod play;
mod show;
mod spot;

use body::{Figure, Stance};
use lay::{Lay, P2, Rgb};
use show::{Do, Show};

/// How big the drum is in its ball (of the ball's radius), turned head on.
const BIG: f64 = 1.12;
/// The far edge of its head.
const HEAD_SHADE: Rgb = [198, 196, 198];
/// The turn that shows its head from the front.
const HEAD_ON: f64 = -30.0;

/// One of its things among the balls.
enum Item {
    Layer(Lay, f64),
}

/// A sprite of the drum and where its head is on it: the middle's place from the sprite's, and its half-axes, in pixels.
#[derive(Clone, Debug)]
struct Drum {
    sprite: Arc<Img<u8>>,
    head: (P2, f64, f64),
}

/// Everything of the second form, for one fight.
#[derive(Debug)]
pub(super) struct Kick {
    show: Show,
    drums: Mutex<BTreeMap<(u32, i32, i32), Drum>>,
}

/// How deep a ball is among the others.
fn deep(cam: &Cam, st: &BallState) -> f64 {
    let h = st.paint_h.unwrap_or(R + st.lift);
    cam.depth(&[to_world(st.p[0], st.p[1], h)])[0] - st.air_bias
}

impl Kick {
    /// The second form's show for fighter `k`, if it fights in that form (EUPHONIUM copies the look for its own ball: not that).
    pub fn read(p: &PictureCtx, k: usize) -> Option<Kick> {
        let mine =
            p.cfg[k].name == "BASS DRUM" && p.rec.events.iter().any(|e| e.kind == "bd_goal" && e.who() == Some(k));
        mine.then(|| Kick {
            show: Show::read(p, k),
            drums: Mutex::new(BTreeMap::new()),
        })
    }

    /// Whether it is still there when it has lost: it does not fly to pieces, it lies down (unless the winner's own ending has it).
    pub fn stays(&self, p: &PictureCtx) -> bool {
        !p.looks.get(p.win).is_some_and(|l| l.takes_ko())
    }

    fn mine(&self, k: usize) -> bool {
        k == self.show.k
    }

    /// The drum `r` pixels big, turned `yaw` from head on and `roll` in the picture's plane.
    fn drum(&self, r: u32, yaw: i32, roll: i32) -> Drum {
        let mut all = self.drums.lock().unwrap_or_else(|e| e.into_inner());
        all.entry((r, yaw, roll))
            .or_insert_with(|| {
                let half = (f64::from(r) * 1.05).round() as u32;
                let sprite = render_sprite_padded(
                    super::look::nomallet(),
                    r,
                    HEAD_ON + f64::from(yaw),
                    f64::from(roll),
                    half,
                );
                let head = head_on(&sprite);
                Drum {
                    sprite: Arc::new(sprite),
                    head,
                }
            })
            .clone()
    }

    /// Which drum the ball `st` shows at `t`.
    fn drum_now(&self, stance: &Stance, flip: bool, rp: f64) -> Drum {
        let r = (rp * BIG).round().clamp(8.0, 60.0) as u32;
        let yaw = if flip { 12 } else { -12 };
        let deg = if flip { -stance.deg } else { stance.deg };
        let roll = (deg / 10.0).round() as i32 * 10;
        self.drum(r, yaw, roll.rem_euclid(360))
    }

    // ------------------------------------------------------------ the balls

    pub fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, gl: f64) {
        let t = p.fx_clock(t);
        if self.mine(kk) {
            if phase == Phase::Tail && p.lose == kk && !self.stays(p) {
                return;
            }
            let s = Stance::of(&self.show, t);
            st.lift = s.lift;
            st.sx = Some(s.sx);
            st.sy = Some(s.sy);
            st.paint_h = Some(R);
            match phase {
                Phase::Fight => st.lift += self.show.height(0, t).unwrap_or(0.0),
                Phase::Tail => ends::state(&self.show, st, t, gl),
                Phase::Rev => {}
            }
            return;
        }
        if phase != Phase::Fight {
            return;
        }
        if let Some(z) = self.show.height(1, t) {
            st.lift = st.lift.max(z);
            if z > 0.05 {
                st.paint_h = Some(R);
            }
        }
        play::enemy(&self.show, st, t);
        glass::state(&self.show, st, t);
        spot::state(&self.show, st, t);
    }

    /// How the enemy's instrument is turned: it tumbles as it flies.
    pub fn roll(&self, kk: usize, t: f64) -> f64 {
        if self.mine(kk) {
            0.0
        } else {
            play::tumble(&self.show, t)
        }
    }

    fn figure(&self, f: &FrameCtx<'_>, t: f64) -> Figure {
        Figure::new(&self.show, f, Stance::of(&self.show, t), t)
    }

    fn flips(&self, p: &PictureCtx, t: f64) -> bool {
        // (the ball's hooks have no frame to ask: the same answer from the same numbers)
        let cam = p.camera(t);
        let fs = [0, 1].map(|b| p.run.p(p.sim_i(t), b));
        let me = fs[self.show.k];
        let foe = fs[1 - self.show.k];
        body::flips(&self.show, &cam, me, foe, t)
    }

    pub fn ball_sprite(&self, p: &PictureCtx, kk: usize, st: &BallState, t: f64, rp: f64) -> Option<BallSprite<'_>> {
        if !self.mine(kk) || st.shattered {
            return None;
        }
        let t = p.fx_clock(t);
        let d = self.drum_now(&Stance::of(&self.show, t), self.flips(p, t), rp);
        // (turned to us its white head is lit from the side: brighter, so that the face has something to stand on)
        Some(BallSprite {
            sprite: d.sprite,
            tint: Some(Box::new(|img: &mut Img<f32>| {
                for v in &mut img.data {
                    *v = (*v * 1.35).min(255.0);
                }
            })),
        })
    }

    /// Its face, on the head of the drum in the ball.
    #[allow(clippy::too_many_arguments)]
    pub fn face(&self, p: &PictureCtx, kk: usize, st: &BallState, t: f64, arr: &mut Img<f32>, s: P2, rp: f64) {
        if !self.mine(kk) || st.shattered {
            return;
        }
        let t = p.fx_clock(t);
        let stance = Stance::of(&self.show, t);
        let flip = self.flips(p, t);
        let d = self.drum_now(&stance, flip, rp);
        let k = rp / body::RP;
        let (sx, sy) = (st.sx.unwrap_or(1.0), st.sy.unwrap_or(1.0));
        let c = (s.0 + d.head.0.0 * sx, s.1 + d.head.0.1 * sy);
        let mut l = Lay::round(c, 30.0 * k, 30.0 * k);
        let look = body::looks(p, &self.show, &stance, t);
        let (rx, ry) = (d.head.1 * sx, d.head.2 * sy);
        if ends::bare(&self.show, t) {
            ends::undershirt(&mut l, s, (0.87 * rp * sx, 0.87 * rp * sy), k, stance.deg, flip, t);
        } else {
            l.oval(c, rx, ry, 0.0, HEAD_SHADE);
            l.oval((c.0 - 0.8, c.1 - 0.8), rx - 1.0, ry - 1.0, 0.0, body::HEAD);
            body::face(&mut l, c, k * 1.02, stance.deg, flip, stance.mood, look);
        }
        l.on(arr, 1.0);
    }

    // ------------------------------------------------------------ its things among the balls

    pub fn items_ball(&self, p: &PictureCtx, f: &FrameCtx<'_>, st: &BallState) -> Vec<(f64, Payload)> {
        if st.shattered || !st.vis {
            return Vec::new();
        }
        let g = self.figure(f, p.fx_clock(f.t));
        [true, false]
            .into_iter()
            .map(|back| {
                let z = self.depth(f, st, g.stance.act.what, back);
                (z, Box::new(Item::Layer(self.body(&g, p, f, back), z)) as Payload)
            })
            .collect()
    }

    /// What of it is behind its ball, or in front.
    fn body(&self, g: &Figure, p: &PictureCtx, f: &FrameCtx<'_>, back: bool) -> Lay {
        let mut l = g.draw(back);
        if !back && let Some(b) = glass::bulge(&self.show, p.fx_clock(f.t), g.c, g.s) {
            l.lay(&b);
        }
        if !back {
            let t = p.fx_clock(f.t);
            let head = 0.86 * body::RP * BIG * g.s;
            if let Some(b) = ends::skin(&self.show, g.c, g.s, (head, head), t) {
                // (the hand that whirls it is before it)
                if self.show.ends.shirt.is_some_and(|q| t < q.toss) {
                    l.lay_under(&b);
                } else {
                    l.lay(&b);
                }
            }
        }
        l
    }

    pub fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        let t = p.fx_clock(t);
        glass::hides(&self.show, t) || self.mine(kk) && ends::hides(&self.show, t)
    }

    /// Whether its ball is drawn after the front ropes: it stands outside them.
    pub fn late(&self, kk: usize, st: &BallState) -> bool {
        self.mine(kk) && spot::outside(st.p)
    }

    /// How deep what is behind its ball (`back`), or in front of it, is among the others. A boot that is at the enemy is in front of them
    /// too, wherever they are.
    fn depth(&self, f: &FrameCtx<'_>, st: &BallState, what: Do, back: bool) -> f64 {
        let z = deep(f.cam, st);
        if back {
            return z + 0.02;
        }
        let foe = deep(f.cam, &f.fs[1 - self.show.k]) - 0.02;
        if matches!(what, Do::Plant | Do::Kick | Do::Bicycle | Do::Slide) {
            (z - 0.01).min(foe)
        } else {
            z - 0.01
        }
    }

    /// How deep a goal's net and its posts are among the others: the posts before whoever is in the net, behind whoever is not.
    fn goal_depths(&self, f: &FrameCtx<'_>, g: &goal::GoalNow) -> (f64, f64) {
        let (mut back, mut front) = (g.depth(f.cam, 1.2), g.depth(f.cam, 0.0));
        for st in f.fs {
            let z = deep(f.cam, st);
            if goal::beyond(g.end, st.p) > -0.1 {
                (back, front) = (back.max(z + 0.05), front.min(z - 0.05));
            } else {
                front = front.max(z + 0.05);
            }
        }
        (back.max(front), front)
    }

    pub fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let t = p.fx_clock(f.t);
        let mut out: Vec<(f64, Lay)> = Vec::new();
        for g in play::goals(&self.show, t) {
            let (back, front) = self.goal_depths(f, &g);
            out.push((back, g.back(f.cam)));
            out.push((front, g.front(f.cam)));
        }
        for (q, l) in foul::moles(&self.show, f, t) {
            out.push((f.cam.depth(&[to_world(q[0], q[1], R)])[0], l));
        }
        let foe = &f.fs[1 - self.show.k];
        if foe.vis && !foe.shattered {
            let z = deep(f.cam, foe);
            for l in [play::bang(&self.show, f, t), spot::bang(&self.show, f, t)]
                .into_iter()
                .flatten()
            {
                out.push((z + 0.03, l));
            }
            if let Some(l) = play::patches(&self.show, f, foe, t) {
                out.push((z - 0.005, l));
            }
        }
        if let Some(l) = glass::burst(&self.show, f, t) {
            out.push((deep(f.cam, &f.fs[self.show.k]) + 0.04, l));
        }
        out.into_iter()
            .map(|(z, l)| (z, Box::new(Item::Layer(l, z)) as Payload))
            .collect()
    }

    pub fn draw_item(&self, fr: &mut Frame, payload: &Payload) {
        if let Some(Item::Layer(l, z)) = payload.downcast_ref::<Item>() {
            l.on_frame(fr, *z);
        }
    }

    pub fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let t = p.fx_clock(f.t);
        play::floor(&self.show, f, t, arr);
        foul::floor(&self.show, p, f, t, arr);
        glass::floor(&self.show, f, t, arr);
        spot::floor(&self.show, f, t, arr);
    }

    pub fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, _drawn: &[DrawnBall]) {
        let t = p.fx_clock(f.t);
        play::smear(&self.show, f, t, img);
        foul::over(&self.show, f, img, t);
        spot::over(&self.show, p, f, img, t);
    }

    pub fn after_post(&self, p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>) {
        let t = p.fx_clock(f.t);
        play::over(&self.show, p, img, t);
        glass::over(&self.show, p, f, img, t);
    }

    pub fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        spot::paint(&self.show, c, p.fx_clock(c.t), col, ic);
    }

    pub fn canvas_hidden(&self, p: &PictureCtx, c: &CanvasCtx<'_>) -> bool {
        spot::hides(&self.show, p.fx_clock(c.t))
    }

    /// Its legs, boots and gloves pass in front of the HP rings.
    pub fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, depth: &Img<f32>) -> Vec<usize> {
        let st = &f.fs[self.show.k];
        if !st.vis || st.shattered {
            return Vec::new();
        }
        let t = p.fx_clock(f.t);
        let g = self.figure(f, t);
        let deep = |back: bool| self.depth(f, st, g.stance.act.what, back);
        let mut out = Vec::new();
        let mut keep = |l: Lay, z: f64| {
            out.extend(
                l.covers()
                    .into_iter()
                    .filter(|&i| depth.px(i % W, i / W)[0] >= z as f32 - 1e-3),
            );
        };
        keep(self.body(&g, p, f, true), deep(true));
        keep(self.body(&g, p, f, false), deep(false));
        for g in play::goals(&self.show, t) {
            keep(g.front(f.cam), self.goal_depths(f, &g).1);
        }
        out.extend(foul::covers(&self.show, f, t));
        out
    }

    /// Its standard attack has a name too: on its side's banner, once, as the boot meets them for the first time (not when one of its specials
    /// has the banner).
    pub fn banner(&self, p: &PictureCtx) -> Vec<(f64, f64, String)> {
        const LONG: f64 = 1.6;
        let free = |t: f64| {
            !p.show.caps_ability[self.show.k]
                .iter()
                .any(|c| c.t0 - 1.0 < t + LONG && t < c.t1 + 0.1)
        };
        let first = self.show.kicks.iter().map(|k| k.t).find(|&t| free(t));
        first.map_or_else(Vec::new, |t| vec![(t, t + LONG, "KICK DRUM".to_string())])
    }

    // ------------------------------------------------------------ what its events do to the rest of the picture

    pub fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bd_kick" => Some(1.5),
            "bd_in" => Some(1.0),
            "bd_post" => Some(2.2),
            "bd_wide" => Some(1.0),
            "bd_bonk" => Some(1.2),
            "bdf_slap" => Some(if e.i(5) != 0 { 2.2 } else { 1.5 }),
            "bdh_boom" => Some(2.6),
            "bdh_splat" => Some(2.6),
            "bdh_land" => Some(1.2),
            "bds_gone" => Some(3.4),
            "bds_o" => Some(3.0),
            _ => None,
        }
    }

    pub fn hit_size(&self, e: &Event, by_damage: HitSize) -> Option<HitSize> {
        // the goal, the post and the big ones have their number under the score, where it covers nothing
        (!matches!(e.s(7), "net" | "post" | "splat" | "header" | "penalty" | "the_o")).then_some(by_damage)
    }
}

/// Where the white head is on a sprite of the drum.
fn head_on(s: &Img<u8>) -> (P2, f64, f64) {
    let (mut a, mut b) = ((i32::MAX, i32::MAX), (i32::MIN, i32::MIN));
    for y in 0..s.h {
        for x in 0..s.w {
            let p = s.px(x, y);
            // warm white: the chrome is blue, the hoop dark
            if p[3] > 0 && p[0] > 120 && p[0] > p[2] {
                a = (a.0.min(x as i32), a.1.min(y as i32));
                b = (b.0.max(x as i32), b.1.max(y as i32));
            }
        }
    }
    if a.0 > b.0 {
        return ((0.0, 0.0), 1.0, 1.0);
    }
    let m = 0.5 * s.w as f64;
    let mid = |p: i32, q: i32| 0.5 * f64::from(p + q + 1) - m;
    (
        (mid(a.0, b.0), mid(a.1, b.1)),
        0.5 * f64::from(b.0 - a.0 + 1),
        0.5 * f64::from(b.1 - a.1 + 1),
    )
}
